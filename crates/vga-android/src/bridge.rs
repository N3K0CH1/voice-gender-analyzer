//! Thread-safe Android JNI bridge (`jni 0.22`) connecting Rust + Slint (`libvga_native.so`)
//! to the thin `com.n3k0ch1.vga.MainActivity` OS service shim.

use std::collections::VecDeque;
#[cfg(target_os = "android")]
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use vga_app::LiveCaptureShared;

#[derive(Debug)]
pub enum AndroidEvent {
    UriSelected(String),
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
    AudioError(String),
    LiveError(String),
    ExportResult {
        ok: bool,
        msg: String,
    },
    LifecyclePause(u64),
}

static EVENT_QUEUE: OnceLock<Mutex<VecDeque<AndroidEvent>>> = OnceLock::new();
static LIVE_CAPTURE: OnceLock<Arc<LiveCaptureShared>> = OnceLock::new();
#[cfg(target_os = "android")]
static AUDIO_ACTION_SEQ: AtomicU64 = AtomicU64::new(0);

pub fn event_queue() -> &'static Mutex<VecDeque<AndroidEvent>> {
    EVENT_QUEUE.get_or_init(|| Mutex::new(VecDeque::with_capacity(16)))
}

pub fn live_capture_shared() -> Arc<LiveCaptureShared> {
    Arc::clone(LIVE_CAPTURE.get_or_init(|| Arc::new(LiveCaptureShared::new())))
}

pub fn push_event(ev: AndroidEvent) {
    if let Ok(mut q) = event_queue().lock() {
        if q.len() >= 64 {
            q.pop_front();
        }
        q.push_back(ev);
    }
}

pub fn drain_events() -> Vec<AndroidEvent> {
    if let Ok(mut q) = event_queue().lock() {
        q.drain(..).collect()
    } else {
        Vec::new()
    }
}

#[cfg(target_os = "android")]
mod jni_impl {
    use super::*;
    use jni::objects::{Global, JByteArray, JClass, JFloatArray, JObject, JShortArray, JString, JValue};
    use jni::sys::{jboolean, jdouble, jint};
    use jni::{jni_sig, jni_str, Env, EnvUnowned, JavaVM};
    use slint::android::AndroidApp;

    pub struct AndroidHost {
        jvm: JavaVM,
        activity: Global<JObject<'static>>,
    }

    impl AndroidHost {
        pub fn new(app: &AndroidApp) -> Option<Self> {
            let jvm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
            let res: jni::errors::Result<Global<JObject<'static>>> =
                jvm.attach_current_thread(|env| {
                    let raw = app.activity_as_ptr().cast();
                    let local = unsafe { JObject::from_raw(env, raw) };
                    let global = env.new_global_ref(&local)?;
                    // Do not delete local ref owned by NativeActivity
                    std::mem::forget(local);
                    Ok(global)
                });
            res.ok().map(|activity| Self { jvm, activity })
        }

        fn with_env<R>(&self, f: impl FnOnce(&mut Env<'_>, &JObject<'_>) -> jni::errors::Result<R>) -> Option<R> {
            self.jvm.attach_current_thread(|env| f(env, self.activity.as_obj())).ok()
        }

        pub fn open_audio_picker(&self) {
            let _ = self.with_env(|env, act| {
                env.call_method(act, jni_str!("openAudioPicker"), jni_sig!("()V"), &[])?;
                Ok(())
            });
        }

        pub fn load_uri_async(&self, uri_str: &str, force_mediacodec: bool) -> bool {
            self.with_env(|env, act| {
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
            self.with_env(|env, act| {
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

        pub fn start_live_mic(&self, mic_mode: i32) -> Option<u64> {
            let seq = AUDIO_ACTION_SEQ.fetch_add(1, Ordering::SeqCst) + 1;
            let ok = self
                .with_env(|env, act| {
                    let v = env
                        .call_method(
                            act,
                            jni_str!("startLiveMic"),
                            jni_sig!("(I)Z"),
                            &[JValue::Int(mic_mode as jint)],
                        )?
                        .z()?;
                    Ok(v)
                })
                .unwrap_or(false);
            if ok { Some(seq) } else { None }
        }

        pub fn stop_live_mic(&self) {
            let _ = self.with_env(|env, act| {
                env.call_method(act, jni_str!("stopLiveMic"), jni_sig!("()V"), &[])?;
                Ok(())
            });
        }

        pub fn is_live_mic_active(&self) -> bool {
            self.with_env(|env, act| {
                let v = env
                    .call_method(act, jni_str!("isLiveMicActive"), jni_sig!("()Z"), &[])?
                    .z()?;
                Ok(v)
            })
            .unwrap_or(false)
        }

        pub fn start_playback(&self, pcm: &[i16], sr: u32, start_sec: f64) -> Option<u64> {
            let seq = AUDIO_ACTION_SEQ.fetch_add(1, Ordering::SeqCst) + 1;
            let ok = self
                .with_env(|env, act| {
                    let arr = env.new_short_array(pcm.len())?;
                    arr.set_region(env, 0, pcm)?;
                    let v = env
                        .call_method(
                            act,
                            jni_str!("startPlayback"),
                            jni_sig!("([SID)Z"),
                            &[
                                JValue::Object(&arr),
                                JValue::Int(sr as jint),
                                JValue::Double(start_sec as jdouble),
                            ],
                        )?
                        .z()?;
                    Ok(v)
                })
                .unwrap_or(false);
            if ok { Some(seq) } else { None }
        }

        pub fn update_playback_pcm(&self, pcm: &[i16]) {
            let _ = self.with_env(|env, act| {
                let arr = env.new_short_array(pcm.len())?;
                arr.set_region(env, 0, pcm)?;
                env.call_method(
                    act,
                    jni_str!("updatePlaybackPcm"),
                    jni_sig!("([S)V"),
                    &[JValue::Object(&arr)],
                )?;
                Ok(())
            });
        }

        pub fn seek_playback(&self, sec: f64) {
            let _ = self.with_env(|env, act| {
                env.call_method(
                    act,
                    jni_str!("seekPlayback"),
                    jni_sig!("(D)V"),
                    &[JValue::Double(sec as jdouble)],
                )?;
                Ok(())
            });
        }

        pub fn stop_playback(&self) {
            let _ = self.with_env(|env, act| {
                env.call_method(act, jni_str!("stopPlayback"), jni_sig!("()V"), &[])?;
                Ok(())
            });
        }

        pub fn is_playback_active(&self) -> bool {
            self.with_env(|env, act| {
                let v = env
                    .call_method(act, jni_str!("isPlaybackActive"), jni_sig!("()Z"), &[])?
                    .z()?;
                Ok(v)
            })
            .unwrap_or(false)
        }

        pub fn playback_pos_sec(&self) -> f64 {
            self.with_env(|env, act| {
                env.call_method(act, jni_str!("getPlaybackPosSec"), jni_sig!("()D"), &[])?
                    .d()
            })
            .unwrap_or(0.0)
        }

        pub fn save_export(&self, data: &[u8], filename: &str, mime: &str, ok_msg: &str, err_msg: &str) {
            let _ = self.with_env(|env, act| {
                let arr = env.byte_array_from_slice(data)?;
                let jname = env.new_string(filename)?;
                let jmime = env.new_string(mime)?;
                let jok = env.new_string(ok_msg)?;
                let jerr = env.new_string(err_msg)?;
                env.call_method(
                    act,
                    jni_str!("saveExport"),
                    jni_sig!("([BLjava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"),
                    &[
                        JValue::Object(&arr),
                        JValue::Object(&jname),
                        JValue::Object(&jmime),
                        JValue::Object(&jok),
                        JValue::Object(&jerr),
                    ],
                )?;
                Ok(())
            });
        }

        pub fn share_export(&self, data: &[u8], filename: &str, mime: &str, title: &str, err_msg: &str) {
            let _ = self.with_env(|env, act| {
                let arr = env.byte_array_from_slice(data)?;
                let jname = env.new_string(filename)?;
                let jmime = env.new_string(mime)?;
                let jtitle = env.new_string(title)?;
                let jerr = env.new_string(err_msg)?;
                env.call_method(
                    act,
                    jni_str!("shareExport"),
                    jni_sig!("([BLjava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"),
                    &[
                        JValue::Object(&arr),
                        JValue::Object(&jname),
                        JValue::Object(&jmime),
                        JValue::Object(&jtitle),
                        JValue::Object(&jerr),
                    ],
                )?;
                Ok(())
            });
        }

        pub fn copy_to_clipboard(&self, text: &str) -> bool {
            self.with_env(|env, act| {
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
            self.with_env(|env, act| {
                let obj = env
                    .call_method(act, jni_str!("loadPrefsIni"), jni_sig!("()Ljava/lang/String;"), &[])?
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
            let _ = self.with_env(|env, act| {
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
    }

    // ---- Native JNI callbacks invoked by MainActivity.java ----

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_n3k0ch1_vga_MainActivity_nativeOnUriSelected<'local>(
        mut unowned: EnvUnowned<'local>,
        _class: JClass<'local>,
        uri_str: JString<'local>,
    ) {
        let _ = unowned.with_env(|env| -> jni::errors::Result<()> {
            let uri = uri_str.try_to_string(env).unwrap_or_default();
            if !uri.is_empty() {
                push_event(AndroidEvent::UriSelected(uri));
            }
            Ok(())
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_n3k0ch1_vga_MainActivity_nativeOnAudioBytes<'local>(
        mut unowned: EnvUnowned<'local>,
        _class: JClass<'local>,
        filename: JString<'local>,
        uri_str: JString<'local>,
        bytes: JByteArray<'local>,
    ) {
        let delivered = std::sync::atomic::AtomicBool::new(false);
        let _ = unowned.with_env(|env| -> jni::errors::Result<()> {
            let fname = filename.try_to_string(env).unwrap_or_else(|_| "audio".to_string());
            let uri = uri_str.try_to_string(env).unwrap_or_default();
            let raw = env.convert_byte_array(&bytes)?;
            push_event(AndroidEvent::AudioBytes {
                filename: fname,
                uri_str: uri,
                bytes: raw,
            });
            delivered.store(true, std::sync::atomic::Ordering::Release);
            Ok(())
        });
        if !delivered.load(std::sync::atomic::Ordering::Acquire) {
            push_event(AndroidEvent::AudioError(
                "Could not transfer audio data.".to_string(),
            ));
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_n3k0ch1_vga_MainActivity_nativeOnAudioPcm<'local>(
        mut unowned: EnvUnowned<'local>,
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
        let _ = unowned.with_env(|env| -> jni::errors::Result<()> {
            let fname = filename.try_to_string(env).unwrap_or_else(|_| "audio".to_string());
            let uri = uri_str.try_to_string(env).unwrap_or_default();
            let fmt_s = fmt_name.try_to_string(env).unwrap_or_else(|_| "media".to_string());
            let codec_s = codec_name.try_to_string(env).unwrap_or_else(|_| "pcm".to_string());
            let n = pcm_arr.len(env)?.min(48_000 * 95);
            let mut pcm = vec![0.0f32; n];
            if n > 0 {
                pcm_arr.get_region(env, 0, &mut pcm)?;
            }
            push_event(AndroidEvent::AudioPcm {
                filename: fname,
                uri_str: uri,
                pcm,
                sr: sr.max(4000) as u32,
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
            delivered.store(true, std::sync::atomic::Ordering::Release);
            Ok(())
        });
        if !delivered.load(std::sync::atomic::Ordering::Acquire) {
            push_event(AndroidEvent::AudioError(
                "Could not transfer decoded PCM audio.".to_string(),
            ));
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_n3k0ch1_vga_MainActivity_nativeOnAudioError<'local>(
        mut unowned: EnvUnowned<'local>,
        _class: JClass<'local>,
        msg: JString<'local>,
    ) {
        let _ = unowned.with_env(|env| -> jni::errors::Result<()> {
            let s = msg.try_to_string(env).unwrap_or_else(|_| "Could not load audio.".to_string());
            push_event(AndroidEvent::AudioError(s));
            Ok(())
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_n3k0ch1_vga_MainActivity_nativeOnLivePcmChunk<'local>(
        mut unowned: EnvUnowned<'local>,
        _class: JClass<'local>,
        samples: JShortArray<'local>,
        count: jint,
        sample_rate: jint,
    ) {
        let _ = unowned.with_env(|env| -> jni::errors::Result<()> {
            let len = samples.len(env)?;
            let take = (count.max(0) as usize).min(len).min(16384);
            if take == 0 {
                return Ok(());
            }
            let mut raw_i16 = vec![0i16; take];
            samples.get_region(env, 0, &mut raw_i16)?;
            let mono_f32: Vec<f32> = raw_i16.iter().map(|&v| v as f32 / 32768.0).collect();
            live_capture_shared().push_block(&mono_f32, sample_rate.max(8000) as u32);
            Ok(())
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_n3k0ch1_vga_MainActivity_nativeOnLiveError<'local>(
        mut unowned: EnvUnowned<'local>,
        _class: JClass<'local>,
        msg: JString<'local>,
    ) {
        let _ = unowned.with_env(|env| -> jni::errors::Result<()> {
            let s = msg.try_to_string(env).unwrap_or_else(|_| "Microphone error.".to_string());
            push_event(AndroidEvent::LiveError(s));
            Ok(())
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_n3k0ch1_vga_MainActivity_nativeOnExportResult<'local>(
        mut unowned: EnvUnowned<'local>,
        _class: JClass<'local>,
        ok: jboolean,
        msg: JString<'local>,
    ) {
        let _ = unowned.with_env(|env| -> jni::errors::Result<()> {
            let s = msg.try_to_string(env).unwrap_or_default();
            push_event(AndroidEvent::ExportResult {
                ok,
                msg: s,
            });
            Ok(())
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_n3k0ch1_vga_MainActivity_nativeOnLifecyclePause<'local>(
        _unowned: EnvUnowned<'local>,
        _class: JClass<'local>,
    ) {
        push_event(AndroidEvent::LifecyclePause(
            AUDIO_ACTION_SEQ.load(Ordering::SeqCst),
        ));
    }
}

#[cfg(target_os = "android")]
pub use jni_impl::AndroidHost;
