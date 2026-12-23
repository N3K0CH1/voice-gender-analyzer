//! Android JNI Bridge (`libvga_native.so`) — 100% 1:1 Rust Drop-In Replacement for `vga_android_jni.c`.
//! Exposes all 26 `com.n3k0ch1.vga.NativeBridge` native methods backed by unified `vga-core`.
//! Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0 (+ Section 7(b)/(c) Attribution Notice).

#![allow(non_snake_case)]

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use jni::objects::{
    JByteArray, JClass, JDoubleArray, JFloatArray, JIntArray, JObject, JShortArray, JString,
};
use jni::sys::{
    jboolean, jbyteArray, jdouble, jdoubleArray, jint, jobjectArray, jshortArray, jstring,
    JNI_FALSE, JNI_TRUE,
};
use jni::JNIEnv;

use vga_core::{
    analyze_audio, build_playable_pcm16_pair, count_voiced_sec_i16, decode_memory_file,
    denoise_live_pcm_f32, encode_png_bgra_mem, encode_wav_pcm16_mem, eval_live_buffer, ext_str,
    format_json, format_markdown_ex, get_passage_body, get_passage_title, lang_idx,
    prepare_audio_from_pcm, ui_str, AudioData, VgaResult, U_KEY_COUNT, VGA_APP_VERSION,
    VGA_LANG_CODES, VGA_LANG_NAMES, VGA_MAX_SESSION_TAKES, X_EXT_COUNT,
};

struct TakeSlot {
    id: i32,
    res: VgaResult,
    proc_ms: f64,
}

struct PendingAnalysis {
    seq: i32,
    res: VgaResult,
    proc_ms: f64,
    play_pcm_raw: Vec<i16>,
    play_pcm_boost: Vec<i16>,
    play_sr: u32,
    cached_audio: Option<AudioData>,
    cached_fname: String,
    update_audio: bool,
}

struct JniState {
    res: Option<VgaResult>,
    last_proc_ms: f64,
    expected_seq: i32,
    play_pcm_raw: Vec<i16>,
    play_pcm_boost: Vec<i16>,
    play_sr: u32,
    cached_audio: Option<AudioData>,
    cached_fname: String,
    pending: Option<PendingAnalysis>,
    takes: [Option<TakeSlot>; VGA_MAX_SESSION_TAKES],
    next_take_id: i32,
    next_take_ring: usize,
}

impl Default for JniState {
    fn default() -> Self {
        Self {
            res: None,
            last_proc_ms: 0.0,
            expected_seq: 0,
            play_pcm_raw: Vec::new(),
            play_pcm_boost: Vec::new(),
            play_sr: 44100,
            cached_audio: None,
            cached_fname: String::new(),
            pending: None,
            takes: std::array::from_fn(|_| None),
            next_take_id: 1,
            next_take_ring: 0,
        }
    }
}

static STATE: OnceLock<Mutex<JniState>> = OnceLock::new();

fn lock_state() -> std::sync::MutexGuard<'static, JniState> {
    STATE
        .get_or_init(|| Mutex::new(JniState::default()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

fn jstr_to_string(env: &mut JNIEnv, js: &JString, fallback: &str) -> String {
    if js.is_null() {
        return fallback.to_string();
    }
    match env.get_string(js) {
        Ok(s) => {
            let owned: String = s.into();
            owned
        }
        Err(_) => {
            let _ = env.exception_clear();
            fallback.to_string()
        }
    }
}

fn new_jstring_raw(env: &mut JNIEnv, s: &str) -> jstring {
    match env.new_string(s) {
        Ok(js) => js.into_raw(),
        Err(_) => {
            let _ = env.exception_clear();
            ptr::null_mut()
        }
    }
}

fn json_escape_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn make_error_json(env: &mut JNIEnv, msg: &str, kind: Option<&str>) -> jstring {
    let body = match kind {
        Some(k) if !k.is_empty() => format!(
            "{{\"error\":{},\"error_kind\":{}}}",
            json_escape_str(msg),
            json_escape_str(k)
        ),
        _ => format!("{{\"error\":{}}}", json_escape_str(msg)),
    };
    new_jstring_raw(env, &body)
}

fn make_string_array(env: &mut JNIEnv, items: &[&str]) -> jobjectArray {
    let Ok(str_cls) = env.find_class("java/lang/String") else {
        let _ = env.exception_clear();
        return ptr::null_mut();
    };
    let Ok(arr) = env.new_object_array(items.len() as i32, &str_cls, JObject::null()) else {
        let _ = env.exception_clear();
        return ptr::null_mut();
    };
    for (i, &s) in items.iter().enumerate() {
        let Ok(js) = env.new_string(s) else {
            let _ = env.exception_clear();
            return ptr::null_mut();
        };
        if env.set_object_array_element(&arr, i as i32, &js).is_err() {
            let _ = env.exception_clear();
            return ptr::null_mut();
        }
        let _ = env.delete_local_ref(js);
    }
    arr.into_raw()
}

#[allow(clippy::too_many_arguments)]
fn finish_analysis_and_store(
    env: &mut JNIEnv,
    audio: AudioData,
    fname: &str,
    gate_mult: f64,
    lang: &str,
    expl: &str,
    identity: &str,
    t0: Instant,
    force_noise_reduced: bool,
    seq: i32,
) -> jstring {
    let mut res = match analyze_audio(&audio, fname, fname, gate_mult) {
        Ok(r) => r,
        Err(e) => return make_error_json(env, &e, None),
    };
    if force_noise_reduced {
        res.noise_reduced = true;
    }
    let proc_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let playable = build_playable_pcm16_pair(&audio, 90);

    let json = {
        let mut st = lock_state();
        if seq > 0 && seq != st.expected_seq {
            return make_error_json(env, "CANCELLED", None);
        }
        let (play_pcm_raw, play_pcm_boost) = playable.unwrap_or_default();
        let out = format_json(&res, lang, expl, identity, proc_ms, true);
        if seq > 0 {
            // Stage until UI thread atomically confirms via nativeCommitAnalysis(seq)
            st.pending = Some(PendingAnalysis {
                seq,
                res,
                proc_ms,
                play_pcm_raw,
                play_pcm_boost,
                play_sr: 44100,
                cached_audio: Some(audio),
                cached_fname: fname.to_string(),
                update_audio: true,
            });
        } else {
            st.play_pcm_raw = play_pcm_raw;
            st.play_pcm_boost = play_pcm_boost;
            st.play_sr = 44100;
            st.cached_audio = Some(audio);
            st.cached_fname = fname.to_string();
            st.last_proc_ms = proc_ms;
            st.res = Some(res);
        }
        out
    };
    new_jstring_raw(env, &json)
}

#[no_mangle]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeSetExpectedSeq(
    _env: JNIEnv,
    _cls: JClass,
    jseq: jint,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let mut st = lock_state();
        st.expected_seq = jseq;
        if st.pending.as_ref().is_some_and(|p| p.seq != jseq) {
            st.pending = None;
        }
    }));
}

#[no_mangle]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeCommitAnalysis(
    _env: JNIEnv,
    _cls: JClass,
    jseq: jint,
) -> jboolean {
    catch_unwind(AssertUnwindSafe(|| {
        let mut st = lock_state();
        if jseq <= 0 || jseq != st.expected_seq {
            return JNI_FALSE;
        }
        let matches = st.pending.as_ref().is_some_and(|p| p.seq == jseq);
        if !matches {
            return JNI_FALSE;
        }
        if let Some(p) = st.pending.take() {
            if p.update_audio {
                st.play_pcm_raw = p.play_pcm_raw;
                st.play_pcm_boost = p.play_pcm_boost;
                st.play_sr = p.play_sr;
                st.cached_audio = p.cached_audio;
                st.cached_fname = p.cached_fname;
            }
            st.last_proc_ms = p.proc_ms;
            st.res = Some(p.res);
            return JNI_TRUE;
        }
        JNI_FALSE
    }))
    .unwrap_or(JNI_FALSE)
}

#[no_mangle]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeGetVersion(
    mut env: JNIEnv,
    _cls: JClass,
) -> jstring {
    catch_unwind(AssertUnwindSafe(|| new_jstring_raw(&mut env, VGA_APP_VERSION)))
        .unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeNormalizeLang(
    mut env: JNIEnv,
    _cls: JClass,
    jlang: JString,
) -> jstring {
    catch_unwind(AssertUnwindSafe(|| {
        let lang = jstr_to_string(&mut env, &jlang, "en");
        let li = lang_idx(&lang);
        new_jstring_raw(&mut env, VGA_LANG_CODES[li])
    }))
    .unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeGetLangCodes(
    mut env: JNIEnv,
    _cls: JClass,
) -> jobjectArray {
    catch_unwind(AssertUnwindSafe(|| make_string_array(&mut env, &VGA_LANG_CODES)))
        .unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeGetLangNames(
    mut env: JNIEnv,
    _cls: JClass,
) -> jobjectArray {
    catch_unwind(AssertUnwindSafe(|| make_string_array(&mut env, &VGA_LANG_NAMES)))
        .unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeGetUiStrings(
    mut env: JNIEnv,
    _cls: JClass,
    jlang: JString,
) -> jobjectArray {
    catch_unwind(AssertUnwindSafe(|| {
        let lang = jstr_to_string(&mut env, &jlang, "en");
        let li = lang_idx(&lang);
        let items: Vec<&'static str> = (0..U_KEY_COUNT).map(|k| ui_str(li, k)).collect();
        make_string_array(&mut env, &items)
    }))
    .unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeGetExtStrings(
    mut env: JNIEnv,
    _cls: JClass,
    jlang: JString,
) -> jobjectArray {
    catch_unwind(AssertUnwindSafe(|| {
        let lang = jstr_to_string(&mut env, &jlang, "en");
        let li = lang_idx(&lang);
        let items: Vec<&'static str> = (0..X_EXT_COUNT).map(|k| ext_str(li, k)).collect();
        make_string_array(&mut env, &items)
    }))
    .unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeGetPassages(
    mut env: JNIEnv,
    _cls: JClass,
    jlang: JString,
) -> jobjectArray {
    catch_unwind(AssertUnwindSafe(|| {
        let lang = jstr_to_string(&mut env, &jlang, "en");
        let mut items = Vec::with_capacity(8);
        for i in 0..4 {
            items.push(get_passage_title(&lang, i));
            items.push(get_passage_body(&lang, i));
        }
        make_string_array(&mut env, &items)
    }))
    .unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeAnalyzeEncodedBytes(
    mut env: JNIEnv,
    _cls: JClass,
    jseq: jint,
    jdata: JByteArray,
    jfname: JString,
    jgate: jdouble,
    jlang: JString,
    jexpl: JString,
    jid: JString,
) -> jstring {
    catch_unwind(AssertUnwindSafe(|| {
        if jdata.is_null() {
            return make_error_json(&mut env, "Empty audio buffer.", None);
        }
        let fname = jstr_to_string(&mut env, &jfname, "audio");
        let lang = jstr_to_string(&mut env, &jlang, "en");
        let expl = jstr_to_string(&mut env, &jexpl, "beginner");
        let id = jstr_to_string(&mut env, &jid, "");

        let bytes = match env.convert_byte_array(&jdata) {
            Ok(b) if !b.is_empty() => b,
            Ok(_) => return make_error_json(&mut env, "Empty audio file.", None),
            Err(_) => {
                let _ = env.exception_clear();
                return make_error_json(&mut env, "Out of memory reading audio bytes.", None);
            }
        };

        let t0 = Instant::now();
        let audio = match decode_memory_file(&bytes, &fname) {
            Ok(a) => a,
            Err(e) => {
                if e.contains("Unsupported audio format") {
                    return make_error_json(&mut env, "UNSUPPORTED_CONTAINER", Some("decode"));
                }
                return make_error_json(&mut env, &e, Some("decode"));
            }
        };

        let gate = if jgate.is_finite() && jgate > 0.1 {
            jgate
        } else {
            1.0
        };
        finish_analysis_and_store(
            &mut env, audio, &fname, gate, &lang, &expl, &id, t0, false, jseq,
        )
    }))
    .unwrap_or(ptr::null_mut())
}

#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeAnalyzePcm(
    mut env: JNIEnv,
    _cls: JClass,
    jseq: jint,
    jpcm: JFloatArray,
    jsr: jint,
    jch: jint,
    jbitrate: jint,
    jtotal_dur_s: jdouble,
    jfname: JString,
    jfmt: JString,
    jcodec: JString,
    jgate: jdouble,
    jlang: JString,
    jexpl: JString,
    jid: JString,
) -> jstring {
    catch_unwind(AssertUnwindSafe(|| {
        if jpcm.is_null() {
            return make_error_json(&mut env, "Empty PCM buffer.", None);
        }
        let fname = jstr_to_string(&mut env, &jfname, "recording.wav");
        let mut fmt = jstr_to_string(&mut env, &jfmt, "pcm");
        let codec = jstr_to_string(&mut env, &jcodec, "pcm_f32");
        let lang = jstr_to_string(&mut env, &jlang, "en");
        let expl = jstr_to_string(&mut env, &jexpl, "beginner");
        let id = jstr_to_string(&mut env, &jid, "");

        let Ok(len) = env.get_array_length(&jpcm) else {
            let _ = env.exception_clear();
            return make_error_json(&mut env, "Invalid PCM buffer.", None);
        };
        if len <= 0 || !(4000..=384_000).contains(&jsr) {
            return make_error_json(
                &mut env,
                "Recording is too short or invalid sample rate.",
                None,
            );
        }

        let mut pcm_copy = vec![0.0f32; len as usize];
        if env.get_float_array_region(&jpcm, 0, &mut pcm_copy).is_err() {
            let _ = env.exception_clear();
            return ptr::null_mut();
        }

        let sr = jsr as u32;
        let mut live_dn = false;
        if fmt == "live_wav" {
            live_dn = denoise_live_pcm_f32(&mut pcm_copy, sr);
            fmt = "wav".to_string();
        }

        let t0 = Instant::now();
        let ch = if jch > 0 { jch as u32 } else { 1 };
        let br = if jbitrate > 0 { jbitrate as u32 } else { 0 };
        let tot_dur = if jtotal_dur_s.is_finite() && jtotal_dur_s > 0.0 {
            jtotal_dur_s
        } else {
            pcm_copy.len() as f64 / sr as f64
        };
        let eff_codec = if live_dn {
            "pcm_live_dn"
        } else {
            codec.as_str()
        };
        let audio = match prepare_audio_from_pcm(&pcm_copy, sr, ch, br, tot_dur, &fmt, eff_codec) {
            Ok(a) => a,
            Err(e) => return make_error_json(&mut env, &e, None),
        };

        let gate = if jgate.is_finite() && jgate > 0.1 {
            jgate
        } else {
            1.0
        };
        finish_analysis_and_store(
            &mut env, audio, &fname, gate, &lang, &expl, &id, t0, live_dn, jseq,
        )
    }))
    .unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeReanalyzeCached(
    mut env: JNIEnv,
    _cls: JClass,
    jseq: jint,
    jgate: jdouble,
    jlang: JString,
    jexpl: JString,
    jid: JString,
) -> jstring {
    catch_unwind(AssertUnwindSafe(|| {
        let lang = jstr_to_string(&mut env, &jlang, "en");
        let expl = jstr_to_string(&mut env, &jexpl, "beginner");
        let id = jstr_to_string(&mut env, &jid, "");

        let (local_audio, local_fname, was_noise_reduced) = {
            let st = lock_state();
            let Some(ref ca) = st.cached_audio else {
                return make_error_json(&mut env, "No cached audio to re-analyze.", None);
            };
            if ca.x16.is_empty() {
                return make_error_json(&mut env, "No cached audio to re-analyze.", None);
            }
            let was_dn = st.res.as_ref().map(|r| r.noise_reduced).unwrap_or(false);
            (ca.clone(), st.cached_fname.clone(), was_dn)
        };

        let t0 = Instant::now();
        let gate = if jgate.is_finite() && jgate > 0.1 {
            jgate
        } else {
            1.0
        };
        let mut res = match analyze_audio(&local_audio, &local_fname, &local_fname, gate) {
            Ok(r) => r,
            Err(e) => return make_error_json(&mut env, &e, None),
        };
        if was_noise_reduced {
            res.noise_reduced = true;
        }
        let proc_ms = t0.elapsed().as_secs_f64() * 1000.0;

        let json = {
            let mut st = lock_state();
            if jseq > 0 && jseq != st.expected_seq {
                return make_error_json(&mut env, "CANCELLED", None);
            }
            let out = format_json(&res, &lang, &expl, &id, proc_ms, true);
            if jseq > 0 {
                st.pending = Some(PendingAnalysis {
                    seq: jseq,
                    res,
                    proc_ms,
                    play_pcm_raw: Vec::new(),
                    play_pcm_boost: Vec::new(),
                    play_sr: st.play_sr,
                    cached_audio: None,
                    cached_fname: String::new(),
                    update_audio: false,
                });
            } else {
                st.last_proc_ms = proc_ms;
                st.res = Some(res);
            }
            out
        };
        new_jstring_raw(&mut env, &json)
    }))
    .unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeSaveCurrentToTakeSlot(
    _env: JNIEnv,
    _cls: JClass,
    jexisting_id: jint,
) -> jint {
    catch_unwind(AssertUnwindSafe(|| {
        let mut st = lock_state();
        let Some(ref cur) = st.res else {
            return 0;
        };
        let cloned = cur.clone();
        let proc_ms = st.last_proc_ms;

        let mut found_slot: Option<usize> = None;
        if jexisting_id > 0 {
            for (i, slot) in st.takes.iter().enumerate() {
                if slot.as_ref().map(|s| s.id) == Some(jexisting_id) {
                    found_slot = Some(i);
                    break;
                }
            }
        }
        let (slot_idx, tid) = if let Some(si) = found_slot {
            (si, jexisting_id)
        } else {
            let si = st.next_take_ring;
            st.next_take_ring = (st.next_take_ring + 1) % VGA_MAX_SESSION_TAKES;
            let tid = st.next_take_id;
            st.next_take_id = st.next_take_id.wrapping_add(1).max(1);
            (si, tid)
        };
        st.takes[slot_idx] = Some(TakeSlot {
            id: tid,
            res: cloned,
            proc_ms,
        });
        tid
    }))
    .unwrap_or(0)
}

fn reformat_take_inner(
    env: &mut JNIEnv,
    take_id: i32,
    lang: &str,
    expl: &str,
    id: &str,
    include_arrays: bool,
) -> jstring {
    let json = {
        let st = lock_state();
        let target: Option<(&VgaResult, f64)> = if take_id > 0 {
            st.takes
                .iter()
                .flatten()
                .find(|s| s.id == take_id)
                .map(|s| (&s.res, s.proc_ms))
        } else {
            st.res.as_ref().map(|r| (r, st.last_proc_ms))
        };
        let Some((res, pms)) = target else {
            return ptr::null_mut();
        };
        format_json(res, lang, expl, id, pms, include_arrays)
    };
    new_jstring_raw(env, &json)
}

#[no_mangle]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeReformatTake(
    mut env: JNIEnv,
    _cls: JClass,
    jtake_id: jint,
    jlang: JString,
    jexpl: JString,
    jid: JString,
    jinclude_arrays: jboolean,
) -> jstring {
    catch_unwind(AssertUnwindSafe(|| {
        let lang = jstr_to_string(&mut env, &jlang, "en");
        let expl = jstr_to_string(&mut env, &jexpl, "beginner");
        let id = jstr_to_string(&mut env, &jid, "");
        reformat_take_inner(&mut env, jtake_id, &lang, &expl, &id, jinclude_arrays != 0)
    }))
    .unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeReformatResult(
    mut env: JNIEnv,
    _cls: JClass,
    jlang: JString,
    jexpl: JString,
    jid: JString,
) -> jstring {
    catch_unwind(AssertUnwindSafe(|| {
        let lang = jstr_to_string(&mut env, &jlang, "en");
        let expl = jstr_to_string(&mut env, &jexpl, "beginner");
        let id = jstr_to_string(&mut env, &jid, "");
        reformat_take_inner(&mut env, 0, &lang, &expl, &id, true)
    }))
    .unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeEvalLiveBuffer(
    env: JNIEnv,
    _cls: JClass,
    jpcm16: JShortArray,
    count: jint,
    jsr: jint,
    jgate: jdouble,
) -> jdoubleArray {
    catch_unwind(AssertUnwindSafe(|| {
        let mut out_vals: [f64; 13] = [
            0.0, 0.0, 0.0, -1.0, -1.0, -1.0, -1.0, -1.0, -1.0, -1.0, 50.0, 50.0, 0.0,
        ];

        if !jpcm16.is_null() && count > 0 && (4000..=384_000).contains(&jsr) {
            match env.get_array_length(&jpcm16) {
                Ok(arr_len) => {
                    let n = (count.min(arr_len)).max(0) as usize;
                    if n > 0 {
                        let mut raw = vec![0i16; n];
                        if env.get_short_array_region(&jpcm16, 0, &mut raw).is_err() {
                            let _ = env.exception_clear();
                            return ptr::null_mut();
                        }
                        let flt: Vec<f32> = raw.iter().map(|&s| s as f32 / 32768.0).collect();
                        let gate = if jgate.is_finite() && jgate > 0.1 {
                            jgate
                        } else {
                            1.0
                        };
                        let snap = eval_live_buffer(&flt, jsr as u32, gate);
                        out_vals[0] = snap.elapsed_s;
                        out_vals[1] = snap.voiced_s;
                        out_vals[2] = snap.level_rms;
                        out_vals[3] = snap.cur_f0;
                        out_vals[4] = snap.f0_median;
                        out_vals[5] = snap.f1;
                        out_vals[6] = snap.f2;
                        out_vals[7] = snap.f3;
                        out_vals[8] = snap.vtl_cm;
                        out_vals[9] = snap.cur_female_pct;
                        out_vals[10] = snap.overall_female_pct;
                        out_vals[11] = snap.overall_male_pct;
                        out_vals[12] = snap.voiced_count as f64;
                    }
                }
                Err(_) => {
                    let _ = env.exception_clear();
                    return ptr::null_mut();
                }
            }
        }

        let Ok(arr): Result<JDoubleArray, _> = env.new_double_array(13) else {
            let _ = env.exception_clear();
            return ptr::null_mut();
        };
        if env.set_double_array_region(&arr, 0, &out_vals).is_err() {
            let _ = env.exception_clear();
            return ptr::null_mut();
        }
        arr.into_raw()
    }))
    .unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeCountVoicedSec(
    env: JNIEnv,
    _cls: JClass,
    jpcm16: JShortArray,
    count: jint,
    jsr: jint,
    jref_peak: jdouble,
    jgate: jdouble,
) -> jdouble {
    catch_unwind(AssertUnwindSafe(|| {
        if jpcm16.is_null() || count <= 0 || !(4000..=384_000).contains(&jsr) {
            return 0.0;
        }
        let arr_len = match env.get_array_length(&jpcm16) {
            Ok(l) => l,
            Err(_) => {
                let _ = env.exception_clear();
                return 0.0;
            }
        };
        let n = (count.min(arr_len)).max(0) as usize;
        if n == 0 {
            return 0.0;
        }
        let mut raw = vec![0i16; n];
        if env.get_short_array_region(&jpcm16, 0, &mut raw).is_err() {
            let _ = env.exception_clear();
            return 0.0;
        }
        count_voiced_sec_i16(&raw, jsr as u32, jref_peak, jgate)
    }))
    .unwrap_or(0.0)
}

#[no_mangle]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeGetPlaybackPcm(
    env: JNIEnv,
    _cls: JClass,
    jboost: jboolean,
) -> jshortArray {
    catch_unwind(AssertUnwindSafe(|| {
        let data = {
            let st = lock_state();
            let src = if jboost != 0 {
                &st.play_pcm_boost
            } else {
                &st.play_pcm_raw
            };
            if src.is_empty() {
                return ptr::null_mut();
            }
            src.clone()
        };
        if data.len() > i32::MAX as usize {
            return ptr::null_mut();
        }
        let Ok(arr) = env.new_short_array(data.len() as i32) else {
            let _ = env.exception_clear();
            return ptr::null_mut();
        };
        if env.set_short_array_region(&arr, 0, &data).is_err() {
            let _ = env.exception_clear();
            return ptr::null_mut();
        }
        arr.into_raw()
    }))
    .unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeGetPlaybackSampleRate(
    _env: JNIEnv,
    _cls: JClass,
) -> jint {
    catch_unwind(AssertUnwindSafe(|| lock_state().play_sr as jint)).unwrap_or(44100)
}

#[no_mangle]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeEncodeWav(
    env: JNIEnv,
    _cls: JClass,
    jboost: jboolean,
) -> jbyteArray {
    catch_unwind(AssertUnwindSafe(|| {
        let wav = {
            let st = lock_state();
            let src = if jboost != 0 {
                &st.play_pcm_boost
            } else {
                &st.play_pcm_raw
            };
            if src.is_empty() || st.play_sr == 0 {
                return ptr::null_mut();
            }
            encode_wav_pcm16_mem(src, st.play_sr)
        };
        let Some(bytes) = wav else {
            return ptr::null_mut();
        };
        if bytes.len() > i32::MAX as usize {
            return ptr::null_mut();
        }
        match env.byte_array_from_slice(&bytes) {
            Ok(a) => a.into_raw(),
            Err(_) => {
                let _ = env.exception_clear();
                ptr::null_mut()
            }
        }
    }))
    .unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeEncodePngArgb(
    env: JNIEnv,
    _cls: JClass,
    jpixels: JIntArray,
    jw: jint,
    jh: jint,
) -> jbyteArray {
    catch_unwind(AssertUnwindSafe(|| {
        if jpixels.is_null() || jw <= 0 || jh <= 0 || jw > 8192 || jh > 8192 {
            return ptr::null_mut();
        }
        let Some(expected) = (jw as usize).checked_mul(jh as usize) else {
            return ptr::null_mut();
        };
        let arr_len = match env.get_array_length(&jpixels) {
            Ok(l) => l,
            Err(_) => {
                let _ = env.exception_clear();
                return ptr::null_mut();
            }
        };
        if arr_len < 0 || (arr_len as usize) < expected {
            return ptr::null_mut();
        }
        let mut raw = vec![0i32; expected];
        if env.get_int_array_region(&jpixels, 0, &mut raw).is_err() {
            let _ = env.exception_clear();
            return ptr::null_mut();
        }
        let u32_px: Vec<u32> = raw.into_iter().map(|v| v as u32).collect();
        let Some(png) = encode_png_bgra_mem(&u32_px, jw as u32, jh as u32) else {
            return ptr::null_mut();
        };
        if png.len() > i32::MAX as usize {
            return ptr::null_mut();
        }
        match env.byte_array_from_slice(&png) {
            Ok(a) => a.into_raw(),
            Err(_) => {
                let _ = env.exception_clear();
                ptr::null_mut()
            }
        }
    }))
    .unwrap_or(ptr::null_mut())
}

fn format_take_md_inner(
    env: &mut JNIEnv,
    take_id: i32,
    lang: &str,
    expl: &str,
    id: &str,
    date_str: &str,
) -> jstring {
    let md = {
        let st = lock_state();
        let target: Option<(&VgaResult, f64)> = if take_id > 0 {
            st.takes
                .iter()
                .flatten()
                .find(|s| s.id == take_id)
                .map(|s| (&s.res, s.proc_ms))
        } else {
            st.res.as_ref().map(|r| (r, st.last_proc_ms))
        };
        let Some((res, pms)) = target else {
            return ptr::null_mut();
        };
        format_markdown_ex(res, lang, expl, id, pms, date_str)
    };
    new_jstring_raw(env, &md)
}

#[no_mangle]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeFormatTakeMarkdown(
    mut env: JNIEnv,
    _cls: JClass,
    jtake_id: jint,
    jlang: JString,
    jexpl: JString,
    jid: JString,
    jdate: JString,
) -> jstring {
    catch_unwind(AssertUnwindSafe(|| {
        let lang = jstr_to_string(&mut env, &jlang, "en");
        let expl = jstr_to_string(&mut env, &jexpl, "beginner");
        let id = jstr_to_string(&mut env, &jid, "");
        let date_str = jstr_to_string(&mut env, &jdate, "");
        format_take_md_inner(&mut env, jtake_id, &lang, &expl, &id, &date_str)
    }))
    .unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeFormatMarkdown(
    mut env: JNIEnv,
    _cls: JClass,
    jlang: JString,
    jexpl: JString,
    jid: JString,
    jdate: JString,
) -> jstring {
    catch_unwind(AssertUnwindSafe(|| {
        let lang = jstr_to_string(&mut env, &jlang, "en");
        let expl = jstr_to_string(&mut env, &jexpl, "beginner");
        let id = jstr_to_string(&mut env, &jid, "");
        let date_str = jstr_to_string(&mut env, &jdate, "");
        format_take_md_inner(&mut env, 0, &lang, &expl, &id, &date_str)
    }))
    .unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeFormatTakeJson(
    mut env: JNIEnv,
    _cls: JClass,
    jtake_id: jint,
    jlang: JString,
    jexpl: JString,
    jid: JString,
) -> jstring {
    catch_unwind(AssertUnwindSafe(|| {
        let lang = jstr_to_string(&mut env, &jlang, "en");
        let expl = jstr_to_string(&mut env, &jexpl, "beginner");
        let id = jstr_to_string(&mut env, &jid, "");
        reformat_take_inner(&mut env, jtake_id, &lang, &expl, &id, false)
    }))
    .unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeFormatJson(
    mut env: JNIEnv,
    _cls: JClass,
    jlang: JString,
    jexpl: JString,
    jid: JString,
) -> jstring {
    catch_unwind(AssertUnwindSafe(|| {
        let lang = jstr_to_string(&mut env, &jlang, "en");
        let expl = jstr_to_string(&mut env, &jexpl, "beginner");
        let id = jstr_to_string(&mut env, &jid, "");
        reformat_take_inner(&mut env, 0, &lang, &expl, &id, false)
    }))
    .unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeHasAudio(
    _env: JNIEnv,
    _cls: JClass,
) -> jboolean {
    catch_unwind(AssertUnwindSafe(|| {
        let st = lock_state();
        if !st.play_pcm_raw.is_empty() {
            JNI_TRUE
        } else {
            JNI_FALSE
        }
    }))
    .unwrap_or(JNI_FALSE)
}

#[no_mangle]
pub extern "system" fn Java_com_n3k0ch1_vga_NativeBridge_nativeHasResult(
    _env: JNIEnv,
    _cls: JClass,
) -> jboolean {
    catch_unwind(AssertUnwindSafe(|| {
        let st = lock_state();
        if st.res.is_some() {
            JNI_TRUE
        } else {
            JNI_FALSE
        }
    }))
    .unwrap_or(JNI_FALSE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_jni_lang_and_catalog_counts() {
        assert_eq!(VGA_LANG_CODES.len(), 16);
        assert_eq!(U_KEY_COUNT, 159);
        assert_eq!(X_EXT_COUNT, 127);
        assert_eq!(VGA_APP_VERSION, "v2.0.0");
    }
}
