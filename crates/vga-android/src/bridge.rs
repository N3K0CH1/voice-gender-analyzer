//! Thread-safe Android JNI bridge (`jni 0.22`) connecting `vga-android` (`libvga_native.so`)
//! to the thin `com.n3k0ch1.vga.MainActivity` OS service shim.
//! - Logs all JNI failures to Android logcat (`VgaNative`)
//! - Uses zero-allocation stack buffers (`[i16; 2048]`) on live PCM callbacks
//! - Supports detached `AssetFileDescriptor` FD transfer (avoiding 160–240 MB Java byte[] heap spikes)
//! - Caches `(pcmRaw, pcmBoost)` in Java `AudioPlayer` ONCE per loaded clip
//! - Preserves completed `ExportResult` toasts across Activity recreation.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use vga_app::LiveCaptureShared;

#[derive(Debug)]
pub enum AndroidEvent {
    UriSelected(String),
    #[cfg(unix)]
    AudioFd {
        filename: String,
        uri_str: String,
        fd: std::os::unix::io::OwnedFd,
        offset: u64,
        length: u64,
    },
    AudioBytes {
        filename: String,
        uri_str: String,
        bytes: Vec<u8>,
    },
    AudioPcm {
        filename: String,
        uri_str: String,
        pcm: Vec<f32>,
        sr: u32,
        ch: u32,
        bit_rate: u32,
        total_dur_s: f64,
        fmt_name: String,
        codec_name: String,
    },
    AudioErrorCode {
        code: String,
        detail: String,
    },
    LiveStarted {
        seq: u64,
        os_denoised: bool,
    },
    LiveErrorCode {
        seq: u64,
        code: String,
        err_num: i32,
        detail: String,
    },
    ExportResult {
        ok: bool,
        msg: String,
    },
    LifecyclePause {
        play_seq: u64,
        live_seq: u64,
    },
    BackPressed,
}

type EventWakeupFn = Box<dyn Fn() + Send + 'static>;

static EVENT_QUEUE: OnceLock<Mutex<VecDeque<AndroidEvent>>> = OnceLock::new();
static EVENT_WAKEUP: OnceLock<Mutex<Option<(u64, EventWakeupFn)>>> = OnceLock::new();
static WAKEUP_GEN: AtomicU64 = AtomicU64::new(0);
static LIVE_CAPTURE: OnceLock<Arc<LiveCaptureShared>> = OnceLock::new();
#[cfg(target_os = "android")]
static PLAY_ACTION_SEQ: AtomicU64 = AtomicU64::new(0);
#[cfg(target_os = "android")]
static LIVE_ACTION_SEQ: AtomicU64 = AtomicU64::new(0);

pub fn event_queue() -> &'static Mutex<VecDeque<AndroidEvent>> {
    EVENT_QUEUE.get_or_init(|| Mutex::new(VecDeque::with_capacity(16)))
}

pub fn live_capture_shared() -> Arc<LiveCaptureShared> {
    Arc::clone(LIVE_CAPTURE.get_or_init(|| Arc::new(LiveCaptureShared::new())))
}

pub fn set_event_wakeup(cb: EventWakeupFn) -> u64 {
    let token = WAKEUP_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    let slot = EVENT_WAKEUP.get_or_init(|| Mutex::new(None));
    if let Ok(mut guard) = slot.lock() {
        *guard = Some((token, cb));
    }
    token
}

pub fn clear_event_wakeup(token: u64) {
    if let Some(slot) = EVENT_WAKEUP.get() {
        if let Ok(mut guard) = slot.lock() {
            if guard.as_ref().is_some_and(|(cur, _)| *cur == token) {
                *guard = None;
            }
        }
    }
}

pub fn has_pending_events() -> bool {
    event_queue().lock().map(|q| !q.is_empty()).unwrap_or(false)
}

pub fn push_event(ev: AndroidEvent) {
    if let Ok(mut q) = event_queue().lock() {
        let is_audio = |e: &AndroidEvent| {
            matches!(
                e,
                AndroidEvent::AudioFd { .. }
                    | AndroidEvent::AudioBytes { .. }
                    | AndroidEvent::AudioPcm { .. }
                    | AndroidEvent::AudioErrorCode { .. }
            )
        };
        let pick_evict_idx = |q: &VecDeque<AndroidEvent>| -> usize {
            q.iter()
                .position(|e| {
                    matches!(
                        e,
                        AndroidEvent::BackPressed | AndroidEvent::LifecyclePause { .. }
                    )
                })
                .or_else(|| {
                    q.iter()
                        .position(|e| !is_audio(e) && !matches!(e, AndroidEvent::ExportResult { .. }))
                })
                .or_else(|| {
                    q.iter()
                        .position(|e| !matches!(e, AndroidEvent::ExportResult { .. }))
                })
                .unwrap_or(0)
        };
        let ev_is_audio = is_audio(&ev);
        let mut need_synthetic_audio_err = false;
        while q.len() >= 64 {
            // Prefer evicting non-terminal events first and preserve `ExportResult` toasts
            // whenever any non-export event can be evicted instead.
            let evict_idx = pick_evict_idx(&q);
            if let Some(evicted) = q.remove(evict_idx) {
                // `OwnedFd` inside any evicted `AudioFd` drops and closes automatically.
                if is_audio(&evicted) && !ev_is_audio && !q.iter().any(is_audio) {
                    need_synthetic_audio_err = true;
                }
            } else {
                break;
            }
        }
        if need_synthetic_audio_err {
            // Keep total queue length strictly <= 64 even when injecting a synthetic error.
            while q.len() >= 63 {
                let evict_idx = pick_evict_idx(&q);
                if q.remove(evict_idx).is_none() {
                    break;
                }
            }
            q.push_back(AndroidEvent::AudioErrorCode {
                code: "io".to_string(),
                detail: String::new(),
            });
        }
        q.push_back(ev);
    }
    if let Some(slot) = EVENT_WAKEUP.get() {
        if let Ok(guard) = slot.lock() {
            if let Some((_, ref wake)) = *guard {
                wake();
            }
        }
    }
}

pub fn drain_events() -> Vec<AndroidEvent> {
    if let Ok(mut q) = event_queue().lock() {
        q.drain(..).collect()
    } else {
        Vec::new()
    }
}

/// Clears stale Activity-instance events on `android_main` startup while preserving any
/// pending `ExportResult` toast produced during Activity recreation!
pub fn clear_stale_events_preserving_exports() {
    if let Ok(mut q) = event_queue().lock() {
        // Any discarded `AudioFd` closes cleanly via RAII `OwnedFd`.
        q.retain(|ev| matches!(ev, AndroidEvent::ExportResult { .. }));
    }
}

#[cfg(target_os = "android")]
pub fn log_android(prio: i32, msg: &str) {
    extern "C" {
        fn __android_log_write(
            prio: core::ffi::c_int,
            tag: *const core::ffi::c_char,
            text: *const core::ffi::c_char,
        ) -> core::ffi::c_int;
    }
    if let Ok(cmsg) = std::ffi::CString::new(msg) {
        unsafe {
            __android_log_write(prio, c"VgaNative".as_ptr(), cmsg.as_ptr());
        }
    }
}

#[cfg(target_os = "android")]
pub enum LiveMicStart {
    Started(u64),
    Rejected(u64),
    JniError,
}

#[cfg(target_os = "android")]
mod jni_impl {
    use super::*;
    use jni::objects::{
        Global, JByteArray, JClass, JFloatArray, JObject, JShortArray, JString, JValue,
    };
    use jni::sys::{jboolean, jdouble, jint, jlong, jsize};
    use jni::{jni_sig, jni_str, Env, EnvUnowned, JavaVM};
    use slint::android::AndroidApp;

    pub struct AndroidJniBridge {
        jvm: JavaVM,
        activity: Global<JObject<'static>>,
    }

    impl AndroidJniBridge {
        pub fn new(app: &AndroidApp) -> Option<Self> {
            let jvm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
            let res: jni::errors::Result<Global<JObject<'static>>> =
                jvm.attach_current_thread(|env| {
                    let raw = app.activity_as_ptr().cast();
                    let local = std::mem::ManuallyDrop::new(unsafe { JObject::from_raw(env, raw) });
                    let global = env.new_global_ref(&*local)?;
                    Ok(global)
                });
            match res {
                Ok(activity) => Some(Self { jvm, activity }),
                Err(e) => {
                    log_android(6, &format!("AndroidJniBridge::new failed: {e}"));
                    None
                }
            }
        }

        fn with_env<R>(
            &self,
            op: &str,
            f: impl FnOnce(&mut Env<'_>, &JObject<'_>) -> jni::errors::Result<R>,
        ) -> Option<R> {
            match self
                .jvm
                .attach_current_thread(|env| f(env, self.activity.as_obj()))
            {
                Ok(v) => Some(v),
                Err(e) => {
                    log_android(5, &format!("JNI {op} failed: {e}"));
                    None
                }
            }
        }

        pub fn open_audio_picker(&self) {
            let _ = self.with_env("openAudioPicker", |env, act| {
                env.call_method(act, jni_str!("openAudioPicker"), jni_sig!("()V"), &[])?;
                Ok(())
            });
        }

        pub fn load_uri_async(&self, uri_str: &str, force_mediacodec: bool) -> bool {
            self.with_env("loadUriAsync", |env, act| {
                let js = env.new_string(uri_str)?;
                let flag: jboolean = force_mediacodec;
                env.call_method(
                    act,
                    jni_str!("loadUriAsync"),
                    jni_sig!("(Ljava/lang/String;Z)V"),
                    &[JValue::Object(&js), JValue::Bool(flag)],
                )?;
                Ok(())
            })
            .is_some()
        }

        pub fn take_pending_intent_uri(&self) -> String {
            self.with_env("takePendingIntentUri", |env, act| {
                let obj = env
                    .call_method(
                        act,
                        jni_str!("takePendingIntentUri"),
                        jni_sig!("()Ljava/lang/String;"),
                        &[],
                    )?
                    .l()?;
                if obj.is_null() {
                    return Ok(String::new());
                }
                let js = JString::cast_local(env, obj)?;
                Ok(js.try_to_string(env).unwrap_or_default())
            })
            .unwrap_or_default()
        }

        /// Starts live mic capture. Returns `Started(seq)` on start, `Rejected` when Java
        /// rejected start cleanly (having already reported any error via `nativeOnLiveErrorCode`
        /// or paused state), or `JniError` when the JNI invocation itself failed.
        pub fn start_live_mic(&self, mic_mode: i32) -> LiveMicStart {
            let seq = LIVE_ACTION_SEQ.fetch_add(1, Ordering::SeqCst) + 1;
            match self.with_env("startLiveMic", |env, act| {
                let v = env
                    .call_method(
                        act,
                        jni_str!("startLiveMic"),
                        jni_sig!("(IJ)Z"),
                        &[JValue::Int(mic_mode as jint), JValue::Long(seq as jlong)],
                    )?
                    .z()?;
                Ok(v)
            }) {
                Some(true) => LiveMicStart::Started(seq),
                Some(false) => LiveMicStart::Rejected(seq),
                None => LiveMicStart::JniError,
            }
        }

        pub fn stop_live_mic(&self) {
            let _ = self.with_env("stopLiveMic", |env, act| {
                env.call_method(act, jni_str!("stopLiveMic"), jni_sig!("()V"), &[])?;
                Ok(())
            });
        }

        pub fn is_live_mic_active(&self) -> bool {
            self.with_env("isLiveMicActive", |env, act| {
                let v = env
                    .call_method(act, jni_str!("isLiveMicActive"), jni_sig!("()Z"), &[])?
                    .z()?;
                Ok(v)
            })
            .unwrap_or(false)
        }

        /// Upload raw + boosted PCM16 arrays ONCE per loaded result so subsequent play/boost
        /// toggles require zero JNI array allocations. Returns `true` only if JNI succeeded.
        pub fn set_playback_buffers(
            &self,
            pcm_raw: &[i16],
            pcm_boost: &[i16],
            sr: u32,
            use_boost: bool,
        ) -> bool {
            self.with_env("setPlaybackBuffers", |env, act| {
                let arr_raw = env.new_short_array(pcm_raw.len())?;
                arr_raw.set_region(env, 0, pcm_raw)?;
                let arr_boost = env.new_short_array(pcm_boost.len())?;
                arr_boost.set_region(env, 0, pcm_boost)?;
                env.call_method(
                    act,
                    jni_str!("setPlaybackBuffers"),
                    jni_sig!("([S[SIZ)V"),
                    &[
                        JValue::Object(&arr_raw),
                        JValue::Object(&arr_boost),
                        JValue::Int(sr as jint),
                        JValue::Bool(use_boost),
                    ],
                )?;
                Ok(())
            })
            .is_some()
        }

        pub fn set_playback_boost(&self, use_boost: bool) {
            let _ = self.with_env("setPlaybackBoost", |env, act| {
                env.call_method(
                    act,
                    jni_str!("setPlaybackBoost"),
                    jni_sig!("(Z)V"),
                    &[JValue::Bool(use_boost)],
                )?;
                Ok(())
            });
        }

        pub fn clear_playback_buffers(&self) {
            let _ = self.with_env("clearPlaybackBuffers", |env, act| {
                env.call_method(
                    act,
                    jni_str!("clearPlaybackBuffers"),
                    jni_sig!("()V"),
                    &[],
                )?;
                Ok(())
            });
        }

        pub fn start_playback_from(&self, start_sec: f64) -> Option<u64> {
            let seq = PLAY_ACTION_SEQ.fetch_add(1, Ordering::SeqCst) + 1;
            let ok = self
                .with_env("startPlaybackFrom", |env, act| {
                    let v = env
                        .call_method(
                            act,
                            jni_str!("startPlaybackFrom"),
                            jni_sig!("(D)Z"),
                            &[JValue::Double(start_sec as jdouble)],
                        )?
                        .z()?;
                    Ok(v)
                })
                .unwrap_or(false);
            if ok {
                Some(seq)
            } else {
                None
            }
        }

        pub fn seek_playback(&self, sec: f64) -> bool {
            self.with_env("seekPlayback", |env, act| {
                let v = env
                    .call_method(
                        act,
                        jni_str!("seekPlayback"),
                        jni_sig!("(D)Z"),
                        &[JValue::Double(sec as jdouble)],
                    )?
                    .z()?;
                Ok(v)
            })
            .unwrap_or(false)
        }

        pub fn stop_playback(&self) {
            let _ = self.with_env("stopPlayback", |env, act| {
                env.call_method(act, jni_str!("stopPlayback"), jni_sig!("()V"), &[])?;
                Ok(())
            });
        }

        pub fn is_playback_active(&self) -> bool {
            self.with_env("isPlaybackActive", |env, act| {
                let v = env
                    .call_method(act, jni_str!("isPlaybackActive"), jni_sig!("()Z"), &[])?
                    .z()?;
                Ok(v)
            })
            .unwrap_or(false)
        }

        pub fn playback_pos_sec(&self) -> f64 {
            self.with_env("getPlaybackPosSec", |env, act| {
                env.call_method(act, jni_str!("getPlaybackPosSec"), jni_sig!("()D"), &[])?
                    .d()
            })
            .unwrap_or(0.0)
        }

        pub fn save_export(
            &self,
            data: &[u8],
            filename: &str,
            mime: &str,
            ok_msg: &str,
            err_msg: &str,
        ) -> bool {
            self.with_env("saveExport", |env, act| {
                let arr = env.byte_array_from_slice(data)?;
                let jname = env.new_string(filename)?;
                let jmime = env.new_string(mime)?;
                let jok = env.new_string(ok_msg)?;
                let jerr = env.new_string(err_msg)?;
                env.call_method(
                    act,
                    jni_str!("saveExport"),
                    jni_sig!(
                        "([BLjava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"
                    ),
                    &[
                        JValue::Object(&arr),
                        JValue::Object(&jname),
                        JValue::Object(&jmime),
                        JValue::Object(&jok),
                        JValue::Object(&jerr),
                    ],
                )?;
                Ok(())
            })
            .is_some()
        }

        pub fn share_export(
            &self,
            data: &[u8],
            filename: &str,
            mime: &str,
            title: &str,
            err_msg: &str,
        ) -> bool {
            self.with_env("shareExport", |env, act| {
                let arr = env.byte_array_from_slice(data)?;
                let jname = env.new_string(filename)?;
                let jmime = env.new_string(mime)?;
                let jtitle = env.new_string(title)?;
                let jerr = env.new_string(err_msg)?;
                env.call_method(
                    act,
                    jni_str!("shareExport"),
                    jni_sig!(
                        "([BLjava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"
                    ),
                    &[
                        JValue::Object(&arr),
                        JValue::Object(&jname),
                        JValue::Object(&jmime),
                        JValue::Object(&jtitle),
                        JValue::Object(&jerr),
                    ],
                )?;
                Ok(())
            })
            .is_some()
        }

        pub fn copy_to_clipboard(&self, text: &str) -> bool {
            self.with_env("copyToClipboard", |env, act| {
                let js = env.new_string(text)?;
                let ok = env
                    .call_method(
                        act,
                        jni_str!("copyToClipboard"),
                        jni_sig!("(Ljava/lang/String;)Z"),
                        &[JValue::Object(&js)],
                    )?
                    .z()?;
                Ok(ok)
            })
            .unwrap_or(false)
        }

        pub fn load_prefs_ini(&self) -> String {
            self.with_env("loadPrefsIni", |env, act| {
                let obj = env
                    .call_method(
                        act,
                        jni_str!("loadPrefsIni"),
                        jni_sig!("()Ljava/lang/String;"),
                        &[],
                    )?
                    .l()?;
                if obj.is_null() {
                    return Ok(String::new());
                }
                let js = JString::cast_local(env, obj)?;
                Ok(js.try_to_string(env).unwrap_or_default())
            })
            .unwrap_or_default()
        }

        pub fn save_prefs_ini(&self, ini: &str) {
            let _ = self.with_env("savePrefsIni", |env, act| {
                let js = env.new_string(ini)?;
                env.call_method(
                    act,
                    jni_str!("savePrefsIni"),
                    jni_sig!("(Ljava/lang/String;)V"),
                    &[JValue::Object(&js)],
                )?;
                Ok(())
            });
        }

        pub fn move_task_to_back(&self) {
            let _ = self.with_env("moveTaskToBackOnUi", |env, act| {
                env.call_method(act, jni_str!("moveTaskToBackOnUi"), jni_sig!("()V"), &[])?;
                Ok(())
            });
        }

        pub fn set_system_bars_theme(&self, dark: bool) {
            let _ = self.with_env("setSystemBarsTheme", |env, act| {
                env.call_method(
                    act,
                    jni_str!("setSystemBarsTheme"),
                    jni_sig!("(Z)V"),
                    &[JValue::Bool(dark)],
                )?;
                Ok(())
            });
        }
    }

    // ---- Native JNI callbacks invoked by MainActivity.java ----

    fn run_jni_cb<'local>(
        mut unowned: EnvUnowned<'local>,
        op: &str,
        f: impl FnOnce(&mut Env<'local>) -> jni::errors::Result<()>,
    ) {
        let outcome = unowned
            .with_env(|env| -> jni::errors::Result<()> {
                let res = f(env);
                if env.exception_check() {
                    env.exception_clear();
                }
                if let Err(ref e) = res {
                    log_android(5, &format!("JNI callback {op} failed: {e}"));
                }
                res
            })
            .into_outcome();
        if let jni::Outcome::Panic(_) = outcome {
            log_android(6, &format!("JNI callback {op} panicked!"));
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_n3k0ch1_vga_MainActivity_nativeOnUriSelected<'local>(
        unowned: EnvUnowned<'local>,
        _class: JClass<'local>,
        uri_str: JString<'local>,
    ) {
        run_jni_cb(unowned, "nativeOnUriSelected", |env| {
            let uri = uri_str.try_to_string(env).unwrap_or_default();
            if !uri.is_empty() {
                push_event(AndroidEvent::UriSelected(uri));
            }
            Ok(())
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_n3k0ch1_vga_MainActivity_nativeOnAudioFd<'local>(
        unowned: EnvUnowned<'local>,
        _class: JClass<'local>,
        filename: JString<'local>,
        uri_str: JString<'local>,
        fd: jint,
        offset: jlong,
        length: jlong,
    ) {
        use std::os::unix::io::{FromRawFd, OwnedFd};

        if fd < 0 {
            log_android(5, "JNI callback nativeOnAudioFd received negative fd");
            push_event(AndroidEvent::AudioErrorCode {
                code: "io".to_string(),
                detail: String::new(),
            });
            return;
        }
        // SAFETY: Java transferred exclusive ownership via `ParcelFileDescriptor.detachFd()`.
        // Wrap immediately into RAII `OwnedFd` so any JNI failure closes it automatically.
        let mut fd_slot = Some(unsafe { OwnedFd::from_raw_fd(fd) });
        let delivered = std::sync::atomic::AtomicBool::new(false);
        run_jni_cb(unowned, "nativeOnAudioFd", |env| {
            let fname = filename
                .try_to_string(env)
                .unwrap_or_else(|_| "audio".to_string());
            let uri = uri_str.try_to_string(env).unwrap_or_default();
            if let Some(owned_fd) = fd_slot.take() {
                push_event(AndroidEvent::AudioFd {
                    filename: fname,
                    uri_str: uri,
                    fd: owned_fd,
                    offset: offset.max(0) as u64,
                    length: if length < 0 { u64::MAX } else { length as u64 },
                });
                delivered.store(true, Ordering::Release);
            }
            Ok(())
        });
        if !delivered.load(Ordering::Acquire) {
            push_event(AndroidEvent::AudioErrorCode {
                code: "io".to_string(),
                detail: String::new(),
            });
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_n3k0ch1_vga_MainActivity_nativeOnAudioBytes<'local>(
        unowned: EnvUnowned<'local>,
        _class: JClass<'local>,
        filename: JString<'local>,
        uri_str: JString<'local>,
        bytes: JByteArray<'local>,
    ) {
        let delivered = std::sync::atomic::AtomicBool::new(false);
        run_jni_cb(unowned, "nativeOnAudioBytes", |env| {
            let fname = filename
                .try_to_string(env)
                .unwrap_or_else(|_| "audio".to_string());
            let uri = uri_str.try_to_string(env).unwrap_or_default();
            let raw = env.convert_byte_array(&bytes)?;
            push_event(AndroidEvent::AudioBytes {
                filename: fname,
                uri_str: uri,
                bytes: raw,
            });
            delivered.store(true, Ordering::Release);
            Ok(())
        });
        if !delivered.load(Ordering::Acquire) {
            push_event(AndroidEvent::AudioErrorCode {
                code: "io".to_string(),
                detail: String::new(),
            });
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_n3k0ch1_vga_MainActivity_nativeOnAudioPcm<'local>(
        unowned: EnvUnowned<'local>,
        _class: JClass<'local>,
        filename: JString<'local>,
        uri_str: JString<'local>,
        pcm_arr: JFloatArray<'local>,
        sr: jint,
        ch: jint,
        bit_rate: jint,
        total_dur_s: jdouble,
        fmt_name: JString<'local>,
        codec_name: JString<'local>,
    ) {
        let delivered = std::sync::atomic::AtomicBool::new(false);
        run_jni_cb(unowned, "nativeOnAudioPcm", |env| {
            let fname = filename
                .try_to_string(env)
                .unwrap_or_else(|_| "audio".to_string());
            let uri = uri_str.try_to_string(env).unwrap_or_default();
            let fmt_s = fmt_name
                .try_to_string(env)
                .unwrap_or_else(|_| "media".to_string());
            let codec_s = codec_name
                .try_to_string(env)
                .unwrap_or_else(|_| "pcm".to_string());
            // MediaCodec decimates >48 kHz on the fly, keeping peak buffer <= 48 kHz * 95s (~18 MB).
            // Clamp sample rate once so buffer cap and stored `sr` always agree.
            let clamped_sr = sr.clamp(4000, 48_000);
            let max_len = (clamped_sr as usize).saturating_mul(95);
            let n = pcm_arr.len(env)?.min(max_len);
            let mut pcm = vec![0.0f32; n];
            if n > 0 {
                pcm_arr.get_region(env, 0, &mut pcm)?;
            }
            push_event(AndroidEvent::AudioPcm {
                filename: fname,
                uri_str: uri,
                pcm,
                sr: clamped_sr as u32,
                ch: ch.max(1) as u32,
                bit_rate: bit_rate.max(0) as u32,
                total_dur_s: if total_dur_s.is_finite() && total_dur_s > 0.0 {
                    total_dur_s
                } else {
                    0.0
                },
                fmt_name: fmt_s,
                codec_name: codec_s,
            });
            delivered.store(true, Ordering::Release);
            Ok(())
        });
        if !delivered.load(Ordering::Acquire) {
            push_event(AndroidEvent::AudioErrorCode {
                code: "io".to_string(),
                detail: String::new(),
            });
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_n3k0ch1_vga_MainActivity_nativeOnAudioErrorCode<'local>(
        unowned: EnvUnowned<'local>,
        _class: JClass<'local>,
        code: JString<'local>,
        detail: JString<'local>,
    ) {
        run_jni_cb(unowned, "nativeOnAudioErrorCode", |env| {
            let c = code.try_to_string(env).unwrap_or_else(|_| "io".to_string());
            let d = detail.try_to_string(env).unwrap_or_default();
            push_event(AndroidEvent::AudioErrorCode { code: c, detail: d });
            Ok(())
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_n3k0ch1_vga_MainActivity_nativeOnLiveStarted<'local>(
        _unowned: EnvUnowned<'local>,
        _class: JClass<'local>,
        seq: jlong,
        os_denoised: jboolean,
    ) {
        let resolved_seq = if seq > 0 {
            seq as u64
        } else {
            LIVE_ACTION_SEQ.load(Ordering::SeqCst)
        };
        push_event(AndroidEvent::LiveStarted {
            seq: resolved_seq,
            os_denoised,
        });
    }

    /// Zero-allocation real-time live PCM ingest using fixed 2048-sample stack buffers.
    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_n3k0ch1_vga_MainActivity_nativeOnLivePcmChunk<'local>(
        unowned: EnvUnowned<'local>,
        _class: JClass<'local>,
        samples: JShortArray<'local>,
        count: jint,
        sample_rate: jint,
    ) {
        run_jni_cb(unowned, "nativeOnLivePcmChunk", |env| {
            let len = samples.len(env)?;
            let total = (count.max(0) as usize).min(len).min(16384);
            if total == 0 {
                return Ok(());
            }
            let cap = live_capture_shared();
            let sr = sample_rate.max(8000) as u32;
            let mut raw_i16 = [0i16; 2048];
            let mut mono_f32 = [0.0f32; 2048];
            let mut off = 0usize;
            while off < total {
                let n = (total - off).min(raw_i16.len());
                samples.get_region(env, off as jsize, &mut raw_i16[..n])?;
                for i in 0..n {
                    mono_f32[i] = raw_i16[i] as f32 / 32768.0;
                }
                cap.push_block(&mono_f32[..n], sr);
                off += n;
            }
            Ok(())
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_n3k0ch1_vga_MainActivity_nativeOnLiveErrorCode<'local>(
        unowned: EnvUnowned<'local>,
        _class: JClass<'local>,
        seq: jlong,
        code: JString<'local>,
        err_num: jint,
        detail: JString<'local>,
    ) {
        run_jni_cb(unowned, "nativeOnLiveErrorCode", |env| {
            let c = code.try_to_string(env).unwrap_or_default();
            let d = detail.try_to_string(env).unwrap_or_default();
            let resolved_seq = if seq > 0 {
                seq as u64
            } else {
                LIVE_ACTION_SEQ.load(Ordering::SeqCst)
            };
            push_event(AndroidEvent::LiveErrorCode {
                seq: resolved_seq,
                code: c,
                err_num,
                detail: d,
            });
            Ok(())
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_n3k0ch1_vga_MainActivity_nativeOnExportResult<'local>(
        unowned: EnvUnowned<'local>,
        _class: JClass<'local>,
        ok: jboolean,
        msg: JString<'local>,
    ) {
        run_jni_cb(unowned, "nativeOnExportResult", |env| {
            let s = msg.try_to_string(env).unwrap_or_default();
            push_event(AndroidEvent::ExportResult { ok, msg: s });
            Ok(())
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_n3k0ch1_vga_MainActivity_nativeOnLifecyclePause<'local>(
        _unowned: EnvUnowned<'local>,
        _class: JClass<'local>,
    ) {
        push_event(AndroidEvent::LifecyclePause {
            play_seq: PLAY_ACTION_SEQ.load(Ordering::SeqCst),
            live_seq: LIVE_ACTION_SEQ.load(Ordering::SeqCst),
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_n3k0ch1_vga_MainActivity_nativeOnBackPressed<'local>(
        _unowned: EnvUnowned<'local>,
        _class: JClass<'local>,
    ) {
        push_event(AndroidEvent::BackPressed);
    }
}

#[cfg(target_os = "android")]
pub use jni_impl::AndroidJniBridge;
