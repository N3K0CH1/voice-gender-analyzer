//! Linux runtime-`dlopen` Audio I/O Engine:
//! 1. **PulseAudio / PipeWire-Pulse FIRST** (`libpulse.so.0` + `libpulse-simple.so.0`):
//!    - Human-readable source/sink descriptions (e.g. "Blue Yeti", "Built-in Audio") via `pa_mainloop` with a 300 ms cap
//!    - Zero ALSA stderr spam, zero startup/language-switch stalls, works cleanly inside Flatpak / PipeWire sandboxes
//!    - Low-latency dedicated capture & playback threads via `pa_simple_new`/`read`/`write`
//! 2. **ALSA fallback** (`libasound.so.2`, also `dlopen`ed — ZERO `libasound.so.2` in `DT_NEEDED`!):
//!    - Silences ALSA stderr handler and opens `"default"` cleanly on pure-ALSA systems without PulseAudio/PipeWire.

use std::ffi::{c_char, c_int, c_uint, c_void, CStr, CString};
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::audio_core::{
    AudioDeviceList, AudioEngineBackend, LiveCaptureShared, PlaybackShared, LIVE_SR,
    PLAY_STATE_EOF, PLAY_STATE_STOPPED,
};

const PA_SAMPLE_FLOAT32LE: c_int = 5;
const PA_STREAM_PLAYBACK: c_int = 1;
const PA_STREAM_RECORD: c_int = 2;
const PA_CONTEXT_READY: c_int = 4;
const PA_CONTEXT_FAILED: c_int = 5;
const PA_CONTEXT_TERMINATED: c_int = 6;
const PA_CONTEXT_NOAUTOSPAWN: c_uint = 0x0001;
const PA_INVALID_INDEX: u32 = u32::MAX;
const PA_CHANNELS_MAX: usize = 32;

const SND_PCM_STREAM_PLAYBACK: c_int = 0;
const SND_PCM_STREAM_CAPTURE: c_int = 1;
const SND_PCM_NONBLOCK: c_int = 0x0001;
const SND_PCM_ACCESS_RW_INTERLEAVED: c_int = 3;
const SND_PCM_FORMAT_S16_LE: c_int = 2;

#[repr(C)]
#[derive(Clone, Copy)]
struct PaSampleSpec {
    format: c_int,
    rate: u32,
    channels: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct PaChannelMap {
    channels: u8,
    map: [c_int; PA_CHANNELS_MAX],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct PaCVolume {
    channels: u8,
    values: [u32; PA_CHANNELS_MAX],
}

#[repr(C)]
struct PaSourceInfoPrefix {
    name: *const c_char,
    index: u32,
    description: *const c_char,
    sample_spec: PaSampleSpec,
    channel_map: PaChannelMap,
    owner_module: u32,
    volume: PaCVolume,
    mute: c_int,
    monitor_of_sink: u32,
}

#[repr(C)]
struct PaSinkInfoPrefix {
    name: *const c_char,
    index: u32,
    description: *const c_char,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct PaBufferAttr {
    maxlength: u32,
    tlength: u32,
    prebuf: u32,
    minreq: u32,
    fragsize: u32,
}

type PaSourceInfoCb = extern "C" fn(*mut c_void, *const PaSourceInfoPrefix, c_int, *mut c_void);
type PaSinkInfoCb = extern "C" fn(*mut c_void, *const PaSinkInfoPrefix, c_int, *mut c_void);

struct PulseLib {
    // libpulse.so.0 (introspection)
    mainloop_new: unsafe extern "C" fn() -> *mut c_void,
    mainloop_free: unsafe extern "C" fn(*mut c_void),
    mainloop_get_api: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    mainloop_prepare: unsafe extern "C" fn(*mut c_void, c_int) -> c_int,
    mainloop_poll: unsafe extern "C" fn(*mut c_void) -> c_int,
    mainloop_dispatch: unsafe extern "C" fn(*mut c_void) -> c_int,
    context_new: unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_void,
    context_connect:
        unsafe extern "C" fn(*mut c_void, *const c_char, c_uint, *const c_void) -> c_int,
    context_disconnect: unsafe extern "C" fn(*mut c_void),
    context_unref: unsafe extern "C" fn(*mut c_void),
    context_get_state: unsafe extern "C" fn(*mut c_void) -> c_int,
    context_get_source_info_list:
        unsafe extern "C" fn(*mut c_void, PaSourceInfoCb, *mut c_void) -> *mut c_void,
    context_get_sink_info_list:
        unsafe extern "C" fn(*mut c_void, PaSinkInfoCb, *mut c_void) -> *mut c_void,
    operation_cancel: unsafe extern "C" fn(*mut c_void),
    operation_unref: unsafe extern "C" fn(*mut c_void),
    // libpulse-simple.so.0 (streaming)
    simple_new: unsafe extern "C" fn(
        *const c_char,
        *const c_char,
        c_int,
        *const c_char,
        *const c_char,
        *const PaSampleSpec,
        *const c_void,
        *const PaBufferAttr,
        *mut c_int,
    ) -> *mut c_void,
    simple_read: unsafe extern "C" fn(*mut c_void, *mut c_void, usize, *mut c_int) -> c_int,
    simple_write: unsafe extern "C" fn(*mut c_void, *const c_void, usize, *mut c_int) -> c_int,
    simple_drain: unsafe extern "C" fn(*mut c_void, *mut c_int) -> c_int,
    simple_flush: unsafe extern "C" fn(*mut c_void, *mut c_int) -> c_int,
    simple_free: unsafe extern "C" fn(*mut c_void),
}

// SAFETY: PulseLib only stores resolved function pointers from permanently loaded shared objects.
unsafe impl Send for PulseLib {}
unsafe impl Sync for PulseLib {}

struct AlsaLib {
    pcm_open: unsafe extern "C" fn(*mut *mut c_void, *const c_char, c_int, c_int) -> c_int,
    pcm_close: unsafe extern "C" fn(*mut c_void) -> c_int,
    pcm_set_params:
        unsafe extern "C" fn(*mut c_void, c_int, c_int, c_uint, c_uint, c_int, c_uint) -> c_int,
    pcm_wait: unsafe extern "C" fn(*mut c_void, c_int) -> c_int,
    pcm_readi: unsafe extern "C" fn(*mut c_void, *mut c_void, libc::c_ulong) -> libc::c_long,
    pcm_writei: unsafe extern "C" fn(*mut c_void, *const c_void, libc::c_ulong) -> libc::c_long,
    pcm_recover: unsafe extern "C" fn(*mut c_void, c_int, c_int) -> c_int,
    pcm_prepare: unsafe extern "C" fn(*mut c_void) -> c_int,
    pcm_drop: unsafe extern "C" fn(*mut c_void) -> c_int,
    pcm_drain: unsafe extern "C" fn(*mut c_void) -> c_int,
    pcm_state: unsafe extern "C" fn(*mut c_void) -> c_int,
}

const SND_PCM_STATE_DRAINING: c_int = 5;

unsafe impl Send for AlsaLib {}
unsafe impl Sync for AlsaLib {}

unsafe fn load_sym<T: Copy>(handle: *mut c_void, name: &[u8]) -> Option<T> {
    const {
        assert!(std::mem::size_of::<T>() == std::mem::size_of::<*mut c_void>());
        assert!(std::mem::align_of::<T>() == std::mem::align_of::<*mut c_void>());
    }
    let ptr = unsafe { libc::dlsym(handle, name.as_ptr() as *const c_char) };
    if ptr.is_null() {
        None
    } else {
        Some(unsafe { std::mem::transmute_copy(&ptr) })
    }
}

// SAFETY: ALSA's `snd_lib_error_handler_t` is variadic (`..., const char *fmt, ...`).
// On Linux SysV ABI (x86_64/aarch64), the caller cleans the stack and a non-variadic callee
// that ignores trailing varargs has an identical calling convention for the fixed prefix.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
extern "C" fn alsa_silent_error_handler(
    _file: *const c_char,
    _line: c_int,
    _func: *const c_char,
    _err: c_int,
    _fmt: *const c_char,
) {
}

fn pulse_lib() -> Option<&'static PulseLib> {
    static PULSE: OnceLock<Option<PulseLib>> = OnceLock::new();
    PULSE
        .get_or_init(|| unsafe {
            let h_pa = libc::dlopen(c"libpulse.so.0".as_ptr(), libc::RTLD_LAZY | libc::RTLD_LOCAL);
            if h_pa.is_null() {
                return None;
            }
            let h_ps = libc::dlopen(
                c"libpulse-simple.so.0".as_ptr(),
                libc::RTLD_LAZY | libc::RTLD_LOCAL,
            );
            if h_ps.is_null() {
                libc::dlclose(h_pa);
                return None;
            }
            let loaded = (|| -> Option<PulseLib> {
                Some(PulseLib {
                    mainloop_new: load_sym(h_pa, b"pa_mainloop_new\0")?,
                    mainloop_free: load_sym(h_pa, b"pa_mainloop_free\0")?,
                    mainloop_get_api: load_sym(h_pa, b"pa_mainloop_get_api\0")?,
                    mainloop_prepare: load_sym(h_pa, b"pa_mainloop_prepare\0")?,
                    mainloop_poll: load_sym(h_pa, b"pa_mainloop_poll\0")?,
                    mainloop_dispatch: load_sym(h_pa, b"pa_mainloop_dispatch\0")?,
                    context_new: load_sym(h_pa, b"pa_context_new\0")?,
                    context_connect: load_sym(h_pa, b"pa_context_connect\0")?,
                    context_disconnect: load_sym(h_pa, b"pa_context_disconnect\0")?,
                    context_unref: load_sym(h_pa, b"pa_context_unref\0")?,
                    context_get_state: load_sym(h_pa, b"pa_context_get_state\0")?,
                    context_get_source_info_list: load_sym(
                        h_pa,
                        b"pa_context_get_source_info_list\0",
                    )?,
                    context_get_sink_info_list: load_sym(h_pa, b"pa_context_get_sink_info_list\0")?,
                    operation_cancel: load_sym(h_pa, b"pa_operation_cancel\0")?,
                    operation_unref: load_sym(h_pa, b"pa_operation_unref\0")?,
                    simple_new: load_sym(h_ps, b"pa_simple_new\0")?,
                    simple_read: load_sym(h_ps, b"pa_simple_read\0")?,
                    simple_write: load_sym(h_ps, b"pa_simple_write\0")?,
                    simple_drain: load_sym(h_ps, b"pa_simple_drain\0")?,
                    simple_flush: load_sym(h_ps, b"pa_simple_flush\0")?,
                    simple_free: load_sym(h_ps, b"pa_simple_free\0")?,
                })
            })();
            if loaded.is_none() {
                libc::dlclose(h_ps);
                libc::dlclose(h_pa);
            }
            loaded
        })
        .as_ref()
}

fn alsa_lib() -> Option<&'static AlsaLib> {
    static ALSA: OnceLock<Option<AlsaLib>> = OnceLock::new();
    ALSA.get_or_init(|| unsafe {
        let h = libc::dlopen(
            c"libasound.so.2".as_ptr(),
            libc::RTLD_LAZY | libc::RTLD_LOCAL,
        );
        if h.is_null() {
            return None;
        }
        let loaded = (|| -> Option<AlsaLib> {
            Some(AlsaLib {
                pcm_open: load_sym(h, b"snd_pcm_open\0")?,
                pcm_close: load_sym(h, b"snd_pcm_close\0")?,
                pcm_set_params: load_sym(h, b"snd_pcm_set_params\0")?,
                pcm_wait: load_sym(h, b"snd_pcm_wait\0")?,
                pcm_readi: load_sym(h, b"snd_pcm_readi\0")?,
                pcm_writei: load_sym(h, b"snd_pcm_writei\0")?,
                pcm_recover: load_sym(h, b"snd_pcm_recover\0")?,
                pcm_prepare: load_sym(h, b"snd_pcm_prepare\0")?,
                pcm_drop: load_sym(h, b"snd_pcm_drop\0")?,
                pcm_drain: load_sym(h, b"snd_pcm_drain\0")?,
                pcm_state: load_sym(h, b"snd_pcm_state\0")?,
            })
        })();
        if loaded.is_none() {
            libc::dlclose(h);
        } else {
            #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
            if let Some(set_err) = load_sym::<unsafe extern "C" fn(*const c_void) -> c_int>(
                h,
                b"snd_lib_error_set_handler\0",
            ) {
                let _ = set_err(alsa_silent_error_handler as *const c_void);
            }
        }
        loaded
    })
    .as_ref()
}

struct EnumCollector {
    names: Vec<String>,
    ids: Vec<String>,
    done: bool,
}

extern "C" fn pa_source_cb(
    _ctx: *mut c_void,
    info: *const PaSourceInfoPrefix,
    eol: c_int,
    userdata: *mut c_void,
) {
    if userdata.is_null() {
        return;
    }
    let col = unsafe { &mut *(userdata as *mut EnumCollector) };
    if eol != 0 || info.is_null() {
        col.done = true;
        return;
    }
    let inf = unsafe { &*info };
    // Skip loopback monitor sources so only real microphones appear in Input list
    if inf.monitor_of_sink != PA_INVALID_INDEX {
        return;
    }
    if col.ids.len() >= 16 || inf.name.is_null() {
        return;
    }
    let id = unsafe { CStr::from_ptr(inf.name) }
        .to_string_lossy()
        .trim()
        .to_string();
    if id.is_empty() || col.ids.contains(&id) {
        return;
    }
    let desc = if !inf.description.is_null() {
        unsafe { CStr::from_ptr(inf.description) }
            .to_string_lossy()
            .trim()
            .to_string()
    } else {
        id.clone()
    };
    let label = if desc.is_empty() { id.clone() } else { desc };
    col.names.push(label);
    col.ids.push(id);
}

extern "C" fn pa_sink_cb(
    _ctx: *mut c_void,
    info: *const PaSinkInfoPrefix,
    eol: c_int,
    userdata: *mut c_void,
) {
    if userdata.is_null() {
        return;
    }
    let col = unsafe { &mut *(userdata as *mut EnumCollector) };
    if eol != 0 || info.is_null() {
        col.done = true;
        return;
    }
    let inf = unsafe { &*info };
    if col.ids.len() >= 16 || inf.name.is_null() {
        return;
    }
    let id = unsafe { CStr::from_ptr(inf.name) }
        .to_string_lossy()
        .trim()
        .to_string();
    if id.is_empty() || col.ids.contains(&id) {
        return;
    }
    let desc = if !inf.description.is_null() {
        unsafe { CStr::from_ptr(inf.description) }
            .to_string_lossy()
            .trim()
            .to_string()
    } else {
        id.clone()
    };
    let label = if desc.is_empty() { id.clone() } else { desc };
    col.names.push(label);
    col.ids.push(id);
}

fn enumerate_pulse_devices(sys_default_label: &str) -> Option<AudioDeviceList> {
    let pa = pulse_lib()?;
    unsafe {
        let ml = (pa.mainloop_new)();
        if ml.is_null() {
            return None;
        }
        let api = (pa.mainloop_get_api)(ml);
        let ctx = (pa.context_new)(api, c"VoiceGenderAnalyzer".as_ptr());
        if ctx.is_null() {
            (pa.mainloop_free)(ml);
            return None;
        }

        // Heap-allocate collectors via raw pointers and access them strictly through raw pointers
        // until pa_context_disconnect / pa_context_unref / pa_mainloop_free all return, eliminating
        // any Stacked/Tree Borrows aliasing UB between mainloop callbacks and poll-loop reads.
        let src_ptr = Box::into_raw(Box::new(EnumCollector {
            names: vec![sys_default_label.to_string()],
            ids: vec![String::new()],
            done: false,
        }));
        let snk_ptr = Box::into_raw(Box::new(EnumCollector {
            names: vec![sys_default_label.to_string()],
            ids: vec![String::new()],
            done: false,
        }));
        let mut connected = false;
        if (pa.context_connect)(ctx, ptr::null(), PA_CONTEXT_NOAUTOSPAWN, ptr::null()) >= 0 {
            let deadline = Instant::now() + Duration::from_millis(300);
            let mut ready = false;
            while Instant::now() < deadline {
                let st = (pa.context_get_state)(ctx);
                if st == PA_CONTEXT_READY {
                    ready = true;
                    break;
                }
                if st == PA_CONTEXT_FAILED || st == PA_CONTEXT_TERMINATED {
                    break;
                }
                if (pa.mainloop_prepare)(ml, 15_000) < 0 {
                    break;
                }
                if (pa.mainloop_poll)(ml) < 0 {
                    break;
                }
                if (pa.mainloop_dispatch)(ml) < 0 {
                    break;
                }
            }

            if ready {
                connected = true;
                let list_deadline = Instant::now() + Duration::from_millis(300);
                let op_src = (pa.context_get_source_info_list)(
                    ctx,
                    pa_source_cb,
                    src_ptr as *mut c_void,
                );
                if op_src.is_null() {
                    (*src_ptr).done = true;
                }
                let op_snk = (pa.context_get_sink_info_list)(
                    ctx,
                    pa_sink_cb,
                    snk_ptr as *mut c_void,
                );
                if op_snk.is_null() {
                    (*snk_ptr).done = true;
                }
                while (!(*src_ptr).done || !(*snk_ptr).done) && Instant::now() < list_deadline {
                    let st = (pa.context_get_state)(ctx);
                    if st == PA_CONTEXT_FAILED || st == PA_CONTEXT_TERMINATED {
                        break;
                    }
                    if (pa.mainloop_prepare)(ml, 15_000) < 0 {
                        break;
                    }
                    if (pa.mainloop_poll)(ml) < 0 {
                        break;
                    }
                    if (pa.mainloop_dispatch)(ml) < 0 {
                        break;
                    }
                }
                if !op_src.is_null() {
                    (pa.operation_cancel)(op_src);
                    (pa.operation_unref)(op_src);
                }
                if !op_snk.is_null() {
                    (pa.operation_cancel)(op_snk);
                    (pa.operation_unref)(op_snk);
                }
            }
            (pa.context_disconnect)(ctx);
        }

        (pa.context_unref)(ctx);
        (pa.mainloop_free)(ml);
        let src_col = Box::from_raw(src_ptr);
        let snk_col = Box::from_raw(snk_ptr);
        if connected {
            Some(AudioDeviceList {
                input_names: src_col.names,
                input_ids: src_col.ids,
                output_names: snk_col.names,
                output_ids: snk_col.ids,
            })
        } else {
            None
        }
    }
}

pub fn enumerate_devices(sys_default_label: &str) -> AudioDeviceList {
    if let Some(list) = enumerate_pulse_devices(sys_default_label) {
        return list;
    }
    AudioDeviceList::default_only(sys_default_label)
}

pub fn default_device_list(sys_default_label: &str) -> AudioDeviceList {
    AudioDeviceList::default_only(sys_default_label)
}

struct SendPtr(*mut c_void);
unsafe impl Send for SendPtr {}

pub struct AudioEngine {
    capture_stop: Arc<AtomicBool>,
    capture_thread: Option<JoinHandle<()>>,
    capture_detached: bool,
    pub capture: Arc<LiveCaptureShared>,
    play_thread: Option<JoinHandle<()>>,
    pub playback: Option<Arc<PlaybackShared>>,
}

impl Default for AudioEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for AudioEngine {
    fn drop(&mut self) {
        self.stop_capture();
        self.stop_playback();
    }
}

impl AudioEngine {
    pub fn new() -> Self {
        Self {
            capture_stop: Arc::new(AtomicBool::new(false)),
            capture_thread: None,
            capture_detached: false,
            capture: Arc::new(LiveCaptureShared::new()),
            play_thread: None,
            playback: None,
        }
    }

    pub fn start_capture(&mut self, device_id: Option<&str>) -> Result<(), String> {
        self.stop_capture();
        if self.capture_detached {
            // Allocate a fresh SPSC ring whenever a previous producer timed out during teardown so
            // any stalled thread can never race with the new session's single-producer atomics.
            self.capture = Arc::new(LiveCaptureShared::new());
            self.capture_detached = false;
        } else {
            self.capture.reset();
        }
        self.capture_stop = Arc::new(AtomicBool::new(false));
        self.capture.active.store(true, Ordering::Release);

        // 1. Try PulseAudio / PipeWire-Pulse first
        if let Some(pa) = pulse_lib() {
            let dev_c = device_id.and_then(|s| CString::new(s).ok());
            let dev_ptr = dev_c.as_ref().map(|c| c.as_ptr()).unwrap_or(ptr::null());
            let spec = PaSampleSpec {
                format: PA_SAMPLE_FLOAT32LE,
                rate: LIVE_SR,
                channels: 1,
            };
            let attr = PaBufferAttr {
                maxlength: u32::MAX,
                tlength: u32::MAX,
                prebuf: u32::MAX,
                minreq: u32::MAX,
                fragsize: (LIVE_SR * 4) / 50,
            };
            let mut err: c_int = 0;
            let mut raw = unsafe {
                (pa.simple_new)(
                    ptr::null(),
                    c"VoiceGenderAnalyzer".as_ptr(),
                    PA_STREAM_RECORD,
                    dev_ptr,
                    c"Live Voice Analysis".as_ptr(),
                    &spec,
                    ptr::null(),
                    &attr,
                    &mut err,
                )
            };
            if raw.is_null() && !dev_ptr.is_null() {
                err = 0;
                raw = unsafe {
                    (pa.simple_new)(
                        ptr::null(),
                        c"VoiceGenderAnalyzer".as_ptr(),
                        PA_STREAM_RECORD,
                        ptr::null(),
                        c"Live Voice Analysis".as_ptr(),
                        &spec,
                        ptr::null(),
                        &attr,
                        &mut err,
                    )
                };
            }
            if !raw.is_null() {
                let handle = SendPtr(raw);
                let stop_flag = Arc::clone(&self.capture_stop);
                let shared = Arc::clone(&self.capture);
                let jh = std::thread::spawn(move || {
                    let h = handle;
                    let mut buf = [0.0f32; 512];
                    let mut rd_err: c_int = 0;
                    while !stop_flag.load(Ordering::Acquire) {
                        let rc = unsafe {
                            (pa.simple_read)(
                                h.0,
                                buf.as_mut_ptr() as *mut c_void,
                                std::mem::size_of_val(&buf),
                                &mut rd_err,
                            )
                        };
                        if rc < 0 || stop_flag.load(Ordering::Acquire) {
                            break;
                        }
                        shared.push_block(&buf, LIVE_SR);
                    }
                    if !stop_flag.load(Ordering::Acquire) {
                        shared.active.store(false, Ordering::Release);
                    }
                    unsafe {
                        (pa.simple_free)(h.0);
                    }
                });
                self.capture_thread = Some(jh);
                return Ok(());
            }
        }

        // 2. Fallback to runtime-dlopen ALSA ("default") in non-blocking mode + 40 ms snd_pcm_wait poll
        if let Some(alsa) = alsa_lib() {
            let mut pcm: *mut c_void = ptr::null_mut();
            let rc = unsafe {
                (alsa.pcm_open)(
                    &mut pcm,
                    c"default".as_ptr(),
                    SND_PCM_STREAM_CAPTURE,
                    SND_PCM_NONBLOCK,
                )
            };
            if rc >= 0 && !pcm.is_null() {
                let set_rc = unsafe {
                    (alsa.pcm_set_params)(
                        pcm,
                        SND_PCM_FORMAT_S16_LE,
                        SND_PCM_ACCESS_RW_INTERLEAVED,
                        1,
                        LIVE_SR,
                        1,
                        40_000,
                    )
                };
                if set_rc >= 0 {
                    let handle = SendPtr(pcm);
                    let stop_flag = Arc::clone(&self.capture_stop);
                    let shared = Arc::clone(&self.capture);
                    let jh = std::thread::spawn(move || {
                        let h = handle;
                        let mut raw_i16 = [0i16; 512];
                        let mut mono_f32 = [0.0f32; 512];
                        while !stop_flag.load(Ordering::Acquire) {
                            let n = unsafe {
                                (alsa.pcm_readi)(
                                    h.0,
                                    raw_i16.as_mut_ptr() as *mut c_void,
                                    raw_i16.len() as libc::c_ulong,
                                )
                            };
                            if n == 0 || n == -(libc::EAGAIN as libc::c_long) {
                                let w = unsafe { (alsa.pcm_wait)(h.0, 40) };
                                if w < 0 {
                                    let rec = unsafe { (alsa.pcm_recover)(h.0, w, 1) };
                                    if rec < 0 {
                                        break;
                                    }
                                }
                                continue;
                            }
                            if n < 0 {
                                let rec = unsafe { (alsa.pcm_recover)(h.0, n as c_int, 1) };
                                if rec < 0 {
                                    break;
                                }
                                continue;
                            }
                            if stop_flag.load(Ordering::Acquire) {
                                break;
                            }
                            let got = (n as usize).min(raw_i16.len());
                            for i in 0..got {
                                mono_f32[i] = raw_i16[i] as f32 / 32768.0;
                            }
                            shared.push_block(&mono_f32[..got], LIVE_SR);
                        }
                        if !stop_flag.load(Ordering::Acquire) {
                            shared.active.store(false, Ordering::Release);
                        }
                        unsafe {
                            let _ = (alsa.pcm_drop)(h.0);
                            let _ = (alsa.pcm_close)(h.0);
                        }
                    });
                    self.capture_thread = Some(jh);
                    return Ok(());
                }
                unsafe {
                    let _ = (alsa.pcm_close)(pcm);
                }
            }
        }

        self.capture.active.store(false, Ordering::Release);
        Err("No PulseAudio/PipeWire or ALSA microphone input available.".to_string())
    }

    pub fn stop_capture(&mut self) {
        self.capture.active.store(false, Ordering::Release);
        self.capture_stop.store(true, Ordering::SeqCst);
        if let Some(jh) = self.capture_thread.take() {
            let deadline = Instant::now() + Duration::from_millis(150);
            while !jh.is_finished() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(5));
            }
            if jh.is_finished() {
                let _ = jh.join();
            } else {
                self.capture_detached = true;
            }
        }
    }

    pub fn is_capturing(&self) -> bool {
        self.capture.active.load(Ordering::Acquire)
            && self
                .capture_thread
                .as_ref()
                .is_some_and(|jh| !jh.is_finished())
    }

    pub fn start_playback(
        &mut self,
        device_id: Option<&str>,
        pcm_raw: Arc<Vec<i16>>,
        pcm_boost: Arc<Vec<i16>>,
        src_sr: u32,
        start_sec: f64,
        use_boost: bool,
    ) -> Result<(), String> {
        self.stop_playback();
        if pcm_raw.is_empty() || src_sr == 0 {
            return Err("No audio loaded for playback.".to_string());
        }

        let start_idx = ((start_sec.max(0.0) * src_sr as f64).round() as usize)
            .min(pcm_raw.len().saturating_sub(1));
        let pb = Arc::new(PlaybackShared::new(
            pcm_raw, pcm_boost, src_sr, start_idx, use_boost,
        ));
        let step = src_sr as f64 / LIVE_SR as f64;

        // 1. Try PulseAudio / PipeWire-Pulse first
        if let Some(pa) = pulse_lib() {
            let dev_c = device_id.and_then(|s| CString::new(s).ok());
            let dev_ptr = dev_c.as_ref().map(|c| c.as_ptr()).unwrap_or(ptr::null());
            let spec = PaSampleSpec {
                format: PA_SAMPLE_FLOAT32LE,
                rate: LIVE_SR,
                channels: 1,
            };
            let attr = PaBufferAttr {
                maxlength: u32::MAX,
                tlength: (LIVE_SR * 4) / 25, // ~40 ms low-latency playback buffer
                prebuf: u32::MAX,
                minreq: u32::MAX,
                fragsize: u32::MAX,
            };
            let mut err: c_int = 0;
            let mut raw = unsafe {
                (pa.simple_new)(
                    ptr::null(),
                    c"VoiceGenderAnalyzer".as_ptr(),
                    PA_STREAM_PLAYBACK,
                    dev_ptr,
                    c"Audio Playback".as_ptr(),
                    &spec,
                    ptr::null(),
                    &attr,
                    &mut err,
                )
            };
            if raw.is_null() && !dev_ptr.is_null() {
                err = 0;
                raw = unsafe {
                    (pa.simple_new)(
                        ptr::null(),
                        c"VoiceGenderAnalyzer".as_ptr(),
                        PA_STREAM_PLAYBACK,
                        ptr::null(),
                        c"Audio Playback".as_ptr(),
                        &spec,
                        ptr::null(),
                        &attr,
                        &mut err,
                    )
                };
            }
            if !raw.is_null() {
                let handle = SendPtr(raw);
                let shared = Arc::clone(&pb);
                let jh = std::thread::spawn(move || {
                    let h = handle;
                    let mut frac_pos = start_idx as f64;
                    let mut buf = [0.0f32; 512];
                    let mut wr_err: c_int = 0;
                    loop {
                        if shared.is_stopped() {
                            let _ = unsafe { (pa.simple_flush)(h.0, &mut wr_err) };
                            break;
                        }
                        if shared.is_eof() {
                            let _ = unsafe { (pa.simple_drain)(h.0, &mut wr_err) };
                            match shared.play_state.compare_exchange(
                                PLAY_STATE_EOF,
                                PLAY_STATE_STOPPED,
                                Ordering::SeqCst,
                                Ordering::Acquire,
                            ) {
                                Ok(_) => break,
                                Err(cur) if cur < PLAY_STATE_STOPPED => continue,
                                Err(_) => break,
                            }
                        }
                        shared.fill_f32_block(&mut buf, &mut frac_pos, step);
                        let rc = unsafe {
                            (pa.simple_write)(
                                h.0,
                                buf.as_ptr() as *const c_void,
                                std::mem::size_of_val(&buf),
                                &mut wr_err,
                            )
                        };
                        if rc < 0 {
                            shared.stop();
                            break;
                        }
                    }
                    unsafe {
                        (pa.simple_free)(h.0);
                    }
                });
                self.play_thread = Some(jh);
                self.playback = Some(pb);
                return Ok(());
            }
        }

        // 2. Fallback to runtime-dlopen ALSA ("default") in non-blocking mode + 40 ms wait
        if let Some(alsa) = alsa_lib() {
            let mut pcm: *mut c_void = ptr::null_mut();
            let rc = unsafe {
                (alsa.pcm_open)(
                    &mut pcm,
                    c"default".as_ptr(),
                    SND_PCM_STREAM_PLAYBACK,
                    SND_PCM_NONBLOCK,
                )
            };
            if rc >= 0 && !pcm.is_null() {
                let set_rc = unsafe {
                    (alsa.pcm_set_params)(
                        pcm,
                        SND_PCM_FORMAT_S16_LE,
                        SND_PCM_ACCESS_RW_INTERLEAVED,
                        1,
                        LIVE_SR,
                        1,
                        40_000,
                    )
                };
                if set_rc >= 0 {
                    let handle = SendPtr(pcm);
                    let shared = Arc::clone(&pb);
                    let jh = std::thread::spawn(move || {
                        let h = handle;
                        let mut frac_pos = start_idx as f64;
                        let mut buf = [0i16; 512];
                        loop {
                            if shared.is_stopped() {
                                unsafe {
                                    let _ = (alsa.pcm_drop)(h.0);
                                }
                                break;
                            }
                            if shared.is_eof() {
                                // In SND_PCM_NONBLOCK mode, snd_pcm_drain() transitions to
                                // SND_PCM_STATE_DRAINING and returns -EAGAIN immediately; poll
                                // boundedly until drained while staying responsive to stop/seek.
                                let drc = unsafe { (alsa.pcm_drain)(h.0) };
                                if drc == -libc::EAGAIN {
                                    let drain_deadline =
                                        Instant::now() + Duration::from_millis(300);
                                    while Instant::now() < drain_deadline {
                                        if shared.is_stopped()
                                            || shared.play_state.load(Ordering::Acquire)
                                                < PLAY_STATE_EOF
                                        {
                                            unsafe {
                                                let _ = (alsa.pcm_drop)(h.0);
                                            }
                                            break;
                                        }
                                        if unsafe { (alsa.pcm_state)(h.0) }
                                            != SND_PCM_STATE_DRAINING
                                        {
                                            break;
                                        }
                                        let wt0 = Instant::now();
                                        let _ = unsafe { (alsa.pcm_wait)(h.0, 20) };
                                        if wt0.elapsed() < Duration::from_millis(2) {
                                            std::thread::sleep(Duration::from_millis(5));
                                        }
                                    }
                                }
                                match shared.play_state.compare_exchange(
                                    PLAY_STATE_EOF,
                                    PLAY_STATE_STOPPED,
                                    Ordering::SeqCst,
                                    Ordering::Acquire,
                                ) {
                                    Ok(_) => break,
                                    Err(cur) if cur < PLAY_STATE_STOPPED => {
                                        // snd_pcm_drain/drop transitions PCM to SETUP; re-prepare before writing again
                                        if unsafe { (alsa.pcm_prepare)(h.0) } < 0 {
                                            shared.stop();
                                            break;
                                        }
                                        continue;
                                    }
                                    Err(_) => break,
                                }
                            }
                            shared.fill_i16_block(&mut buf, &mut frac_pos, step);
                            let mut off = 0usize;
                            while off < buf.len() && !shared.is_stopped() {
                                let wr = unsafe {
                                    (alsa.pcm_writei)(
                                        h.0,
                                        buf[off..].as_ptr() as *const c_void,
                                        (buf.len() - off) as libc::c_ulong,
                                    )
                                };
                                if wr == 0 || wr == -(libc::EAGAIN as libc::c_long) {
                                    let w = unsafe { (alsa.pcm_wait)(h.0, 40) };
                                    if w < 0 {
                                        let rec = unsafe { (alsa.pcm_recover)(h.0, w, 1) };
                                        if rec < 0 {
                                            shared.stop();
                                            break;
                                        }
                                    }
                                } else if wr < 0 {
                                    let rec = unsafe { (alsa.pcm_recover)(h.0, wr as c_int, 1) };
                                    if rec < 0 {
                                        shared.stop();
                                        break;
                                    }
                                } else {
                                    off += wr as usize;
                                }
                            }
                        }
                        unsafe {
                            let _ = (alsa.pcm_close)(h.0);
                        }
                    });
                    self.play_thread = Some(jh);
                    self.playback = Some(pb);
                    return Ok(());
                }
                unsafe {
                    let _ = (alsa.pcm_close)(pcm);
                }
            }
        }

        Err("No PulseAudio/PipeWire or ALSA audio output available.".to_string())
    }

    pub fn stop_playback(&mut self) {
        if let Some(ref pb) = self.playback {
            pb.stop();
        }
        if let Some(jh) = self.play_thread.take() {
            let deadline = Instant::now() + Duration::from_millis(150);
            while !jh.is_finished() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(5));
            }
            if jh.is_finished() {
                let _ = jh.join();
            }
        }
        self.playback = None;
    }

    pub fn set_boost_live(&self, use_boost: bool) {
        if let Some(ref pb) = self.playback {
            pb.set_boost_live(use_boost);
        }
    }

    pub fn seek_playback_sec(&self, sec: f64) -> bool {
        self.playback
            .as_ref()
            .map(|p| p.seek_sec(sec))
            .unwrap_or(false)
    }

    pub fn is_playing(&self) -> bool {
        // Keep `true` across natural EOF while the playback thread drains PulseAudio/ALSA hardware
        // buffers; the thread transitions `PLAY_STATE_EOF -> PLAY_STATE_STOPPED` right after drain.
        self.playback.as_ref().is_some_and(|p| !p.is_stopped())
            && self.play_thread.as_ref().is_some_and(|jh| !jh.is_finished())
    }

    pub fn playback_pos_sec(&self) -> Option<f64> {
        self.playback.as_ref()?.pos_sec()
    }
}

impl AudioEngineBackend for AudioEngine {
    fn capture_shared(&self) -> Arc<LiveCaptureShared> {
        Arc::clone(&self.capture)
    }

    fn start_capture(&mut self, device_id: Option<&str>) -> Result<(), String> {
        AudioEngine::start_capture(self, device_id)
    }

    fn stop_capture(&mut self) {
        AudioEngine::stop_capture(self);
    }

    fn is_capturing(&self) -> bool {
        AudioEngine::is_capturing(self)
    }

    fn start_playback(
        &mut self,
        device_id: Option<&str>,
        pcm_raw: Arc<Vec<i16>>,
        pcm_boost: Arc<Vec<i16>>,
        src_sr: u32,
        start_sec: f64,
        use_boost: bool,
    ) -> Result<(), String> {
        AudioEngine::start_playback(
            self, device_id, pcm_raw, pcm_boost, src_sr, start_sec, use_boost,
        )
    }

    fn stop_playback(&mut self) {
        AudioEngine::stop_playback(self);
    }

    fn set_boost_live(&self, use_boost: bool) {
        AudioEngine::set_boost_live(self, use_boost);
    }

    fn seek_playback_sec(&self, sec: f64) -> bool {
        AudioEngine::seek_playback_sec(self, sec)
    }

    fn is_playing(&self) -> bool {
        AudioEngine::is_playing(self)
    }

    fn playback_pos_sec(&self) -> Option<f64> {
        AudioEngine::playback_pos_sec(self)
    }
}
