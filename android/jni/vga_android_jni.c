/* Native JNI bridge for Android (arm64-v8a, armeabi-v7a, x86_64).
 * Directly wraps the unified C core (DSP, decoders, coaching, 16-language i18n,
 * extended UI catalog, exporters, and 5-take session deep-clone helpers). */
#include <jni.h>
#include <locale.h>
#include <pthread.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <stdio.h>
#include <math.h>
#include <time.h>

#include "vga_i18n.h"
#include "vga_i18n_ext.h"
#include "vga_decoders.h"
#include "vga_dsp.h"
#include "vga_coaching.h"
#include "vga_export.h"
#include "vga_session.h"

static pthread_mutex_t g_mutex = PTHREAD_MUTEX_INITIALIZER;

static VgaResult g_res;
static int       g_has_result   = 0;
static double    g_last_proc_ms = 0.0;
static int       g_expected_seq = 0;

static int16_t  *g_play_pcm_raw   = NULL;
static int16_t  *g_play_pcm_boost = NULL;
static int       g_play_len       = 0;
static int       g_play_sr        = 44100;

static VgaAudioData g_cached_audio;
static int          g_has_cached_audio = 0;
static char         g_cached_fname[256];

/* 5-Slot Native C Session Take Ring so archived takes re-localize & export natively in C */
typedef struct {
    int       id;
    int       valid;
    VgaResult res;
    double    proc_ms;
} VgaJniTakeSlot;

static VgaJniTakeSlot g_jni_takes[VGA_MAX_SESSION_TAKES];
static int            g_next_take_id   = 1;
static int            g_next_take_ring = 0;

static double monotonic_ms(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (double)ts.tv_sec * 1000.0 + (double)ts.tv_nsec / 1e6;
}

static pthread_once_t g_loc_once     = PTHREAD_ONCE_INIT;
static locale_t       g_c_num_locale = (locale_t)0;

static void init_c_num_locale_once(void) {
    g_c_num_locale = newlocale(LC_NUMERIC_MASK, "C", (locale_t)0);
}

static locale_t vga_push_c_numeric_locale(void) {
    pthread_once(&g_loc_once, init_c_num_locale_once);
    return g_c_num_locale ? uselocale(g_c_num_locale) : (locale_t)0;
}

static void vga_pop_locale(locale_t prev) {
    if (prev != (locale_t)0) {
        uselocale(prev);
    }
}

JNIEXPORT jint JNICALL JNI_OnLoad(JavaVM *vm, void *reserved) {
    (void)vm; (void)reserved;
    setlocale(LC_NUMERIC, "C");
    return JNI_VERSION_1_6;
}

/* Convert standard UTF-8 (including 4-byte emoji/supplementary) safely to UTF-16 jstring. */
static jstring vga_jni_new_string(JNIEnv *env, const char *utf8) {
    if (!utf8) utf8 = "";
    const unsigned char *s = (const unsigned char *)utf8;
    size_t max_u16 = strlen(utf8) + 2U;
    jchar *u16 = (jchar *)malloc(max_u16 * sizeof(jchar));
    if (!u16) return (*env)->NewStringUTF(env, "");

    jsize n = 0;
    while (*s) {
        uint32_t cp = 0xFFFD;
        if (s[0] < 0x80) {
            cp = s[0];
            s += 1;
        } else if ((s[0] & 0xE0) == 0xC0 && (s[1] & 0xC0) == 0x80) {
            cp = ((uint32_t)(s[0] & 0x1F) << 6) | (uint32_t)(s[1] & 0x3F);
            if (cp < 0x80U) cp = 0xFFFD;
            s += 2;
        } else if ((s[0] & 0xF0) == 0xE0 && (s[1] & 0xC0) == 0x80 && (s[2] & 0xC0) == 0x80) {
            cp = ((uint32_t)(s[0] & 0x0F) << 12) | ((uint32_t)(s[1] & 0x3F) << 6) | (uint32_t)(s[2] & 0x3F);
            if (cp < 0x800U) cp = 0xFFFD;
            s += 3;
        } else if ((s[0] & 0xF8) == 0xF0 && (s[1] & 0xC0) == 0x80 && (s[2] & 0xC0) == 0x80 && (s[3] & 0xC0) == 0x80) {
            cp = ((uint32_t)(s[0] & 0x07) << 18) | ((uint32_t)(s[1] & 0x3F) << 12) |
                 ((uint32_t)(s[2] & 0x3F) << 6) | (uint32_t)(s[3] & 0x3F);
            if (cp < 0x10000U) cp = 0xFFFD;
            s += 4;
        } else {
            s += 1;
        }
        if (cp <= 0xFFFFU) {
            if (cp >= 0xD800U && cp <= 0xDFFFU) cp = 0xFFFD;
            u16[n++] = (jchar)cp;
        } else if (cp <= 0x10FFFFU) {
            uint32_t u = cp - 0x10000U;
            u16[n++] = (jchar)(0xD800U + (u >> 10));
            u16[n++] = (jchar)(0xDC00U + (u & 0x3FFU));
        } else {
            u16[n++] = 0xFFFD;
        }
    }
    jstring js = (*env)->NewString(env, u16, n);
    free(u16);
    return js;
}

static void copy_jstring_utf8(JNIEnv *env, jstring js, char *out, size_t cap, const char *fallback) {
    if (!out || cap == 0) return;
    if (!js) {
        snprintf(out, cap, "%s", fallback ? fallback : "");
        return;
    }
    jsize u16_len = (*env)->GetStringLength(env, js);
    const jchar *u16 = (*env)->GetStringChars(env, js, NULL);
    if (!u16) {
        snprintf(out, cap, "%s", fallback ? fallback : "");
        return;
    }
    size_t pos = 0;
    for (jsize i = 0; i < u16_len && pos + 5 < cap; ++i) {
        uint32_t cp = u16[i];
        if (cp >= 0xD800U && cp <= 0xDBFFU && i + 1 < u16_len) {
            uint32_t lo = u16[i + 1];
            if (lo >= 0xDC00U && lo <= 0xDFFFU) {
                cp = 0x10000U + (((cp - 0xD800U) << 10) | (lo - 0xDC00U));
                i++;
            } else {
                cp = 0xFFFD;
            }
        } else if (cp >= 0xDC00U && cp <= 0xDFFFU) {
            cp = 0xFFFD;
        }
        if (cp < 0x80U) {
            out[pos++] = (char)(cp ? cp : '?');
        } else if (cp < 0x800U) {
            out[pos++] = (char)(0xC0U | (cp >> 6));
            out[pos++] = (char)(0x80U | (cp & 0x3FU));
        } else if (cp < 0x10000U) {
            out[pos++] = (char)(0xE0U | (cp >> 12));
            out[pos++] = (char)(0x80U | ((cp >> 6) & 0x3FU));
            out[pos++] = (char)(0x80U | (cp & 0x3FU));
        } else {
            out[pos++] = (char)(0xF0U | (cp >> 18));
            out[pos++] = (char)(0x80U | ((cp >> 12) & 0x3FU));
            out[pos++] = (char)(0x80U | ((cp >> 6) & 0x3FU));
            out[pos++] = (char)(0x80U | (cp & 0x3FU));
        }
    }
    out[pos] = '\0';
    (*env)->ReleaseStringChars(env, js, u16);
}

static jstring make_error_json_jstring(JNIEnv *env, const char *err_msg) {
    VgaStrBuf sb;
    vga_sb_init(&sb, 512);
    vga_sb_append(&sb, "{\"error\":");
    vga_sb_json_str(&sb, err_msg ? err_msg : "Unknown error");
    vga_sb_append(&sb, "}");
    jstring res = vga_jni_new_string(env, sb.data ? sb.data : "{\"error\":\"OOM\"}");
    free(sb.data);
    return res;
}

static void store_playback_and_cache_locked(VgaAudioData *audio, const char *fname) {
    free(g_play_pcm_raw);   g_play_pcm_raw = NULL;
    free(g_play_pcm_boost); g_play_pcm_boost = NULL;
    g_play_len = 0;

    if (audio && audio->x44 && audio->n44 > 0) {
        int16_t *raw = NULL, *bst = NULL;
        int out_n = 0;
        if (vga_build_playable_pcm16_pair(audio, 90, &raw, &bst, &out_n)) {
            g_play_pcm_raw = raw;
            g_play_pcm_boost = bst;
            g_play_len = out_n;
            g_play_sr = 44100;
        }
    }

    if (g_has_cached_audio) {
        vga_free_audio_data(&g_cached_audio);
        g_has_cached_audio = 0;
    }
    if (audio && audio->x44 && audio->n44 > 0 && audio->x16 && audio->n16 > 0) {
        g_cached_audio = *audio;
        memset(audio, 0, sizeof(*audio));
        g_has_cached_audio = 1;
        snprintf(g_cached_fname, sizeof(g_cached_fname), "%s", fname ? fname : "audio");
    }
}

static const VgaJniTakeSlot *find_take_slot_locked(int take_id) {
    if (take_id <= 0) return NULL;
    for (int i = 0; i < VGA_MAX_SESSION_TAKES; ++i) {
        if (g_jni_takes[i].valid && g_jni_takes[i].id == take_id) {
            return &g_jni_takes[i];
        }
    }
    return NULL;
}

static jstring finish_analysis_and_store(
    JNIEnv *env, VgaAudioData *audio, const char *fname, double gate_mult,
    const char *lang, const char *expl, const char *identity, double t0,
    int force_noise_reduced, int seq
) {
    char err[256] = "";
    VgaResult r;
    memset(&r, 0, sizeof(r));
    locale_t prev_an_loc = vga_push_c_numeric_locale();
    int an_ok = vga_analyze_audio(audio, fname, fname, gate_mult, &r, err, sizeof(err));
    vga_pop_locale(prev_an_loc);
    if (!an_ok) {
        return make_error_json_jstring(env, err[0] ? err : "Analysis failed.");
    }
    if (force_noise_reduced || strcmp(audio->codec, "pcm_live_dn") == 0) r.noise_reduced = 1;
    double proc_ms = monotonic_ms() - t0;

    pthread_mutex_lock(&g_mutex);
    if (seq > 0 && seq != g_expected_seq) {
        pthread_mutex_unlock(&g_mutex);
        vga_free_result(&r);
        return make_error_json_jstring(env, "CANCELLED");
    }
    store_playback_and_cache_locked(audio, fname);
    vga_free_result(&g_res);
    g_res = r;
    g_has_result = 1;
    g_last_proc_ms = proc_ms;

    locale_t prev_loc = vga_push_c_numeric_locale();
    char *json = vga_format_json(&g_res, lang, expl, identity, g_last_proc_ms, 1);
    vga_pop_locale(prev_loc);
    pthread_mutex_unlock(&g_mutex);

    jstring js = json ? vga_jni_new_string(env, json) : make_error_json_jstring(env, "JSON formatting failed.");
    free(json);
    return js;
}

JNIEXPORT void JNICALL
Java_com_n3k0ch1_vga_NativeBridge_nativeSetExpectedSeq(JNIEnv *env, jclass cls, jint jseq) {
    (void)env; (void)cls;
    pthread_mutex_lock(&g_mutex);
    g_expected_seq = (int)jseq;
    pthread_mutex_unlock(&g_mutex);
}

JNIEXPORT jstring JNICALL
Java_com_n3k0ch1_vga_NativeBridge_nativeGetVersion(JNIEnv *env, jclass cls) {
    (void)cls;
    return vga_jni_new_string(env, VGA_APP_VERSION);
}

JNIEXPORT jstring JNICALL
Java_com_n3k0ch1_vga_NativeBridge_nativeNormalizeLang(JNIEnv *env, jclass cls, jstring jlang) {
    (void)cls;
    char lang[32];
    copy_jstring_utf8(env, jlang, lang, sizeof(lang), "en");
    /* Support legacy Android Java Locale 'in' -> Indonesian 'id' */
    if (strncmp(lang, "in", 2) == 0 && (lang[2] == '\0' || lang[2] == '-' || lang[2] == '_')) {
        return vga_jni_new_string(env, "id");
    }
    int li = vga_lang_idx(lang);
    return vga_jni_new_string(env, VGA_LANG_CODES[li]);
}

JNIEXPORT jobjectArray JNICALL
Java_com_n3k0ch1_vga_NativeBridge_nativeGetLangCodes(JNIEnv *env, jclass cls) {
    (void)cls;
    jclass strCls = (*env)->FindClass(env, "java/lang/String");
    if (!strCls) return NULL;
    jobjectArray arr = (*env)->NewObjectArray(env, VGA_NUM_LANGS, strCls, NULL);
    if (!arr) { (*env)->DeleteLocalRef(env, strCls); return NULL; }
    for (int i = 0; i < VGA_NUM_LANGS; ++i) {
        jstring s = vga_jni_new_string(env, VGA_LANG_CODES[i]);
        if (!s || (*env)->ExceptionCheck(env)) {
            if (s) (*env)->DeleteLocalRef(env, s);
            (*env)->DeleteLocalRef(env, arr);
            (*env)->DeleteLocalRef(env, strCls);
            return NULL;
        }
        (*env)->SetObjectArrayElement(env, arr, i, s);
        (*env)->DeleteLocalRef(env, s);
    }
    (*env)->DeleteLocalRef(env, strCls);
    return arr;
}

JNIEXPORT jobjectArray JNICALL
Java_com_n3k0ch1_vga_NativeBridge_nativeGetLangNames(JNIEnv *env, jclass cls) {
    (void)cls;
    jclass strCls = (*env)->FindClass(env, "java/lang/String");
    if (!strCls) return NULL;
    jobjectArray arr = (*env)->NewObjectArray(env, VGA_NUM_LANGS, strCls, NULL);
    if (!arr) { (*env)->DeleteLocalRef(env, strCls); return NULL; }
    for (int i = 0; i < VGA_NUM_LANGS; ++i) {
        jstring s = vga_jni_new_string(env, VGA_LANG_NAMES[i]);
        if (!s || (*env)->ExceptionCheck(env)) {
            if (s) (*env)->DeleteLocalRef(env, s);
            (*env)->DeleteLocalRef(env, arr);
            (*env)->DeleteLocalRef(env, strCls);
            return NULL;
        }
        (*env)->SetObjectArrayElement(env, arr, i, s);
        (*env)->DeleteLocalRef(env, s);
    }
    (*env)->DeleteLocalRef(env, strCls);
    return arr;
}

JNIEXPORT jobjectArray JNICALL
Java_com_n3k0ch1_vga_NativeBridge_nativeGetUiStrings(JNIEnv *env, jclass cls, jstring jlang) {
    (void)cls;
    char lang[32];
    copy_jstring_utf8(env, jlang, lang, sizeof(lang), "en");
    if (strncmp(lang, "in", 2) == 0 && (lang[2] == '\0' || lang[2] == '-' || lang[2] == '_')) {
        snprintf(lang, sizeof(lang), "id");
    }
    int li = vga_lang_idx(lang);

    jclass strCls = (*env)->FindClass(env, "java/lang/String");
    if (!strCls) return NULL;
    jobjectArray arr = (*env)->NewObjectArray(env, U_KEY_COUNT, strCls, NULL);
    if (!arr) { (*env)->DeleteLocalRef(env, strCls); return NULL; }
    for (int i = 0; i < U_KEY_COUNT; ++i) {
        jstring s = vga_jni_new_string(env, vga_ui(li, i));
        if (!s || (*env)->ExceptionCheck(env)) {
            if (s) (*env)->DeleteLocalRef(env, s);
            (*env)->DeleteLocalRef(env, arr);
            (*env)->DeleteLocalRef(env, strCls);
            return NULL;
        }
        (*env)->SetObjectArrayElement(env, arr, i, s);
        (*env)->DeleteLocalRef(env, s);
    }
    (*env)->DeleteLocalRef(env, strCls);
    return arr;
}

JNIEXPORT jobjectArray JNICALL
Java_com_n3k0ch1_vga_NativeBridge_nativeGetExtStrings(JNIEnv *env, jclass cls, jstring jlang) {
    (void)cls;
    char lang[32];
    copy_jstring_utf8(env, jlang, lang, sizeof(lang), "en");
    if (strncmp(lang, "in", 2) == 0 && (lang[2] == '\0' || lang[2] == '-' || lang[2] == '_')) {
        snprintf(lang, sizeof(lang), "id");
    }
    int li = vga_lang_idx(lang);

    jclass strCls = (*env)->FindClass(env, "java/lang/String");
    if (!strCls) return NULL;
    const int n_ext = (int)X_AND_KEY_COUNT;
    jobjectArray arr = (*env)->NewObjectArray(env, n_ext, strCls, NULL);
    if (!arr) { (*env)->DeleteLocalRef(env, strCls); return NULL; }
    for (int i = 0; i < n_ext; ++i) {
        jstring s = vga_jni_new_string(env, vga_ext_str(li, (int)X_AND_FIRST_KEY + i));
        if (!s || (*env)->ExceptionCheck(env)) {
            if (s) (*env)->DeleteLocalRef(env, s);
            (*env)->DeleteLocalRef(env, arr);
            (*env)->DeleteLocalRef(env, strCls);
            return NULL;
        }
        (*env)->SetObjectArrayElement(env, arr, i, s);
        (*env)->DeleteLocalRef(env, s);
    }
    (*env)->DeleteLocalRef(env, strCls);
    return arr;
}

JNIEXPORT jobjectArray JNICALL
Java_com_n3k0ch1_vga_NativeBridge_nativeGetPassages(JNIEnv *env, jclass cls, jstring jlang) {
    (void)cls;
    char lang[32];
    copy_jstring_utf8(env, jlang, lang, sizeof(lang), "en");
    if (strncmp(lang, "in", 2) == 0 && (lang[2] == '\0' || lang[2] == '-' || lang[2] == '_')) {
        snprintf(lang, sizeof(lang), "id");
    }

    jclass strCls = (*env)->FindClass(env, "java/lang/String");
    if (!strCls) return NULL;
    jobjectArray arr = (*env)->NewObjectArray(env, 8, strCls, NULL);
    if (!arr) { (*env)->DeleteLocalRef(env, strCls); return NULL; }
    for (int i = 0; i < 4; ++i) {
        jstring st = vga_jni_new_string(env, vga_get_passage_title(lang, i));
        if (!st || (*env)->ExceptionCheck(env)) {
            if (st) (*env)->DeleteLocalRef(env, st);
            (*env)->DeleteLocalRef(env, arr);
            (*env)->DeleteLocalRef(env, strCls);
            return NULL;
        }
        (*env)->SetObjectArrayElement(env, arr, i * 2, st);
        (*env)->DeleteLocalRef(env, st);

        jstring sb = vga_jni_new_string(env, vga_get_passage_body(lang, i));
        if (!sb || (*env)->ExceptionCheck(env)) {
            if (sb) (*env)->DeleteLocalRef(env, sb);
            (*env)->DeleteLocalRef(env, arr);
            (*env)->DeleteLocalRef(env, strCls);
            return NULL;
        }
        (*env)->SetObjectArrayElement(env, arr, i * 2 + 1, sb);
        (*env)->DeleteLocalRef(env, sb);
    }
    (*env)->DeleteLocalRef(env, strCls);
    return arr;
}

JNIEXPORT jstring JNICALL
Java_com_n3k0ch1_vga_NativeBridge_nativeAnalyzeEncodedBytes(
    JNIEnv *env, jclass cls, jint jseq, jbyteArray jdata, jstring jfname,
    jdouble jgate, jstring jlang, jstring jexpl, jstring jid
) {
    (void)cls;
    if (!jdata) return make_error_json_jstring(env, "Empty audio buffer.");

    char fname[256], lang[32], expl[24], id[24];
    copy_jstring_utf8(env, jfname, fname, sizeof(fname), "audio");
    copy_jstring_utf8(env, jlang, lang, sizeof(lang), "en");
    copy_jstring_utf8(env, jexpl, expl, sizeof(expl), "beginner");
    copy_jstring_utf8(env, jid, id, sizeof(id), "");

    jsize len = (*env)->GetArrayLength(env, jdata);
    if (len <= 0) return make_error_json_jstring(env, "Empty audio file.");
    jbyte *bytes = (*env)->GetByteArrayElements(env, jdata, NULL);
    if (!bytes) return make_error_json_jstring(env, "Out of memory reading audio bytes.");

    double t0 = monotonic_ms();
    VgaAudioData audio;
    char err[256] = "";
    locale_t prev_dec_loc = vga_push_c_numeric_locale();
    int ok = vga_decode_memory_file((const uint8_t *)bytes, (size_t)len, fname, &audio, err, sizeof(err));
    vga_pop_locale(prev_dec_loc);
    (*env)->ReleaseByteArrayElements(env, jdata, bytes, JNI_ABORT);

    if (!ok) {
        if (strstr(err, "Unsupported audio format") != NULL) {
            return make_error_json_jstring(env, "UNSUPPORTED_CONTAINER");
        }
        return make_error_json_jstring(env, err[0] ? err : "Decode failed.");
    }

    jstring res = finish_analysis_and_store(
        env, &audio, fname,
        (double)jgate > 0.1 ? (double)jgate : 1.0, lang, expl, id, t0, 0, (int)jseq
    );

    vga_free_audio_data(&audio);
    return res;
}

JNIEXPORT jstring JNICALL
Java_com_n3k0ch1_vga_NativeBridge_nativeAnalyzePcm(
    JNIEnv *env, jclass cls, jint jseq, jfloatArray jpcm, jint jsr, jint jch, jint jbitrate, jdouble jtotalDurS,
    jstring jfname, jstring jfmt, jstring jcodec,
    jdouble jgate, jstring jlang, jstring jexpl, jstring jid
) {
    (void)cls;
    if (!jpcm) return make_error_json_jstring(env, "Empty PCM buffer.");

    char fname[256], fmt[32], codec[32], lang[32], expl[24], id[24];
    copy_jstring_utf8(env, jfname, fname, sizeof(fname), "recording.wav");
    copy_jstring_utf8(env, jfmt, fmt, sizeof(fmt), "pcm");
    copy_jstring_utf8(env, jcodec, codec, sizeof(codec), "pcm_f32");
    copy_jstring_utf8(env, jlang, lang, sizeof(lang), "en");
    copy_jstring_utf8(env, jexpl, expl, sizeof(expl), "beginner");
    copy_jstring_utf8(env, jid, id, sizeof(id), "");

    jsize n = (*env)->GetArrayLength(env, jpcm);
    if (n <= 0 || jsr < 4000 || jsr > 384000) return make_error_json_jstring(env, "Recording is too short or invalid sample rate.");
    jfloat *pcm_copy = (jfloat *)malloc((size_t)n * sizeof(jfloat));
    if (!pcm_copy) return make_error_json_jstring(env, "Out of memory allocating PCM buffer.");
    (*env)->GetFloatArrayRegion(env, jpcm, 0, n, pcm_copy);
    if ((*env)->ExceptionCheck(env)) {
        free(pcm_copy);
        return NULL;
    }

    int is_live_pcm = (strcmp(fmt, "live_wav") == 0);
    int live_dn = 0;
    if (is_live_pcm) {
        live_dn = vga_denoise_live_pcm_f32(pcm_copy, (int)n, (int)jsr);
        snprintf(fmt, sizeof(fmt), "wav");
    }

    double t0 = monotonic_ms();
    VgaAudioData audio;
    char err[256] = "";
    int ch = ((int)jch > 0) ? (int)jch : 1;
    int br = ((int)jbitrate > 0) ? (int)jbitrate : 0;
    double tot_dur = ((double)jtotalDurS > 0.0) ? (double)jtotalDurS : ((double)n / (double)jsr);
    locale_t prev_prep_loc = vga_push_c_numeric_locale();
    int ok = vga_prepare_audio_from_pcm(
        pcm_copy, (int)n, (int)jsr, ch, br, tot_dur,
        fmt, live_dn ? "pcm_live_dn" : codec, &audio, err, sizeof(err)
    );
    vga_pop_locale(prev_prep_loc);
    free(pcm_copy);
    if (!ok) {
        return make_error_json_jstring(env, err[0] ? err : "Audio preparation failed.");
    }

    jstring res = finish_analysis_and_store(
        env, &audio, fname,
        (double)jgate > 0.1 ? (double)jgate : 1.0, lang, expl, id, t0, live_dn, (int)jseq
    );

    vga_free_audio_data(&audio);
    return res;
}

JNIEXPORT jstring JNICALL
Java_com_n3k0ch1_vga_NativeBridge_nativeReanalyzeCached(
    JNIEnv *env, jclass cls, jint jseq, jdouble jgate, jstring jlang, jstring jexpl, jstring jid
) {
    (void)cls;
    char lang[32], expl[24], id[24];
    copy_jstring_utf8(env, jlang, lang, sizeof(lang), "en");
    copy_jstring_utf8(env, jexpl, expl, sizeof(expl), "beginner");
    copy_jstring_utf8(env, jid, id, sizeof(id), "");

    VgaAudioData local_audio;
    char local_fname[256];
    int was_noise_reduced = 0;
    pthread_mutex_lock(&g_mutex);
    if (!g_has_cached_audio || !g_cached_audio.x16 || g_cached_audio.n16 <= 0) {
        pthread_mutex_unlock(&g_mutex);
        return make_error_json_jstring(env, "No cached audio to re-analyze.");
    }
    was_noise_reduced = (g_has_result && g_res.noise_reduced) || (strcmp(g_cached_audio.codec, "pcm_live_dn") == 0);
    int cloned = vga_clone_audio_data(&g_cached_audio, &local_audio);
    snprintf(local_fname, sizeof(local_fname), "%s", g_cached_fname);
    pthread_mutex_unlock(&g_mutex);

    if (!cloned) {
        vga_free_audio_data(&local_audio);
        return make_error_json_jstring(env, "Out of memory cloning cached audio.");
    }

    double t0 = monotonic_ms();
    char err[256] = "";
    VgaResult r;
    memset(&r, 0, sizeof(r));
    locale_t prev_re_loc = vga_push_c_numeric_locale();
    int ok = vga_analyze_audio(&local_audio, local_fname, local_fname,
                               (double)jgate > 0.1 ? (double)jgate : 1.0, &r, err, sizeof(err));
    vga_pop_locale(prev_re_loc);
    vga_free_audio_data(&local_audio);
    if (!ok) {
        return make_error_json_jstring(env, err[0] ? err : "Re-analysis failed.");
    }
    if (was_noise_reduced) r.noise_reduced = 1;
    double proc_ms = monotonic_ms() - t0;

    pthread_mutex_lock(&g_mutex);
    if ((int)jseq > 0 && (int)jseq != g_expected_seq) {
        pthread_mutex_unlock(&g_mutex);
        vga_free_result(&r);
        return make_error_json_jstring(env, "CANCELLED");
    }
    vga_free_result(&g_res);
    g_res = r;
    g_has_result = 1;
    g_last_proc_ms = proc_ms;

    locale_t prev_loc = vga_push_c_numeric_locale();
    char *json = vga_format_json(&g_res, lang, expl, id, g_last_proc_ms, 1);
    vga_pop_locale(prev_loc);
    pthread_mutex_unlock(&g_mutex);

    jstring js = json ? vga_jni_new_string(env, json) : make_error_json_jstring(env, "JSON formatting failed.");
    free(json);
    return js;
}

/* 5-Slot Native C Session Take Ring Methods */
JNIEXPORT jint JNICALL
Java_com_n3k0ch1_vga_NativeBridge_nativeSaveCurrentToTakeSlot(JNIEnv *env, jclass cls, jint jexistingId) {
    (void)env; (void)cls;
    pthread_mutex_lock(&g_mutex);
    if (!g_has_result) {
        pthread_mutex_unlock(&g_mutex);
        return 0;
    }
    int slot = -1;
    int tid = (int)jexistingId;
    if (tid > 0) {
        for (int i = 0; i < VGA_MAX_SESSION_TAKES; ++i) {
            if (g_jni_takes[i].valid && g_jni_takes[i].id == tid) {
                slot = i;
                break;
            }
        }
    }
    if (slot < 0) {
        slot = g_next_take_ring;
        g_next_take_ring = (g_next_take_ring + 1) % VGA_MAX_SESSION_TAKES;
        tid = g_next_take_id++;
    }
    VgaResult cloned;
    if (!vga_clone_result(&g_res, &cloned)) {
        pthread_mutex_unlock(&g_mutex);
        return 0;
    }
    if (g_jni_takes[slot].valid) {
        vga_free_result(&g_jni_takes[slot].res);
    }
    g_jni_takes[slot].id = tid;
    g_jni_takes[slot].valid = 1;
    g_jni_takes[slot].res = cloned;
    g_jni_takes[slot].proc_ms = g_last_proc_ms;
    pthread_mutex_unlock(&g_mutex);
    return (jint)tid;
}

JNIEXPORT void JNICALL
Java_com_n3k0ch1_vga_NativeBridge_nativeClearTakeSlots(JNIEnv *env, jclass cls) {
    (void)env; (void)cls;
    pthread_mutex_lock(&g_mutex);
    for (int i = 0; i < VGA_MAX_SESSION_TAKES; ++i) {
        if (g_jni_takes[i].valid) {
            vga_free_result(&g_jni_takes[i].res);
        }
        memset(&g_jni_takes[i], 0, sizeof(g_jni_takes[i]));
    }
    g_next_take_ring = 0;
    pthread_mutex_unlock(&g_mutex);
}

JNIEXPORT jstring JNICALL
Java_com_n3k0ch1_vga_NativeBridge_nativeReformatTake(
    JNIEnv *env, jclass cls, jint jtakeId, jstring jlang, jstring jexpl, jstring jid, jboolean jincludeArrays
) {
    (void)cls;
    char lang[32], expl[24], id[24];
    copy_jstring_utf8(env, jlang, lang, sizeof(lang), "en");
    copy_jstring_utf8(env, jexpl, expl, sizeof(expl), "beginner");
    copy_jstring_utf8(env, jid, id, sizeof(id), "");

    pthread_mutex_lock(&g_mutex);
    const VgaJniTakeSlot *slot = find_take_slot_locked((int)jtakeId);
    const VgaResult *target = slot ? &slot->res : (g_has_result ? &g_res : NULL);
    double pms = slot ? slot->proc_ms : g_last_proc_ms;
    if (!target) {
        pthread_mutex_unlock(&g_mutex);
        return NULL;
    }
    locale_t prev_loc = vga_push_c_numeric_locale();
    char *json = vga_format_json(target, lang, expl, id, pms, jincludeArrays ? 1 : 0);
    vga_pop_locale(prev_loc);
    pthread_mutex_unlock(&g_mutex);

    if (!json) return NULL;
    jstring js = vga_jni_new_string(env, json);
    free(json);
    return js;
}

JNIEXPORT jstring JNICALL
Java_com_n3k0ch1_vga_NativeBridge_nativeReformatResult(
    JNIEnv *env, jclass cls, jstring jlang, jstring jexpl, jstring jid
) {
    return Java_com_n3k0ch1_vga_NativeBridge_nativeReformatTake(env, cls, 0, jlang, jexpl, jid, JNI_TRUE);
}

JNIEXPORT jdoubleArray JNICALL
Java_com_n3k0ch1_vga_NativeBridge_nativeEvalLiveBuffer(
    JNIEnv *env, jclass cls, jshortArray jpcm16, jint count, jint jsr, jdouble jgate
) {
    (void)cls;
    jdouble out_vals[13];
    memset(out_vals, 0, sizeof(out_vals));
    out_vals[3] = -1.0; out_vals[4] = -1.0;
    out_vals[5] = -1.0; out_vals[6] = -1.0; out_vals[7] = -1.0; out_vals[8] = -1.0;
    out_vals[9] = -1.0; out_vals[10] = 50.0; out_vals[11] = 50.0;

    if (jpcm16 && count > 0 && jsr >= 4000 && jsr <= 384000) {
        jsize arr_len = (*env)->GetArrayLength(env, jpcm16);
        int n = (count < (int)arr_len) ? (int)count : (int)arr_len;
        if (n > 0) {
            int sr = (int)jsr;
            int max_tail = sr * 10;
            int tail_n = (n > max_tail) ? max_tail : n;
            int tail_off = n - tail_n;
            jshort *raw = (jshort *)malloc((size_t)tail_n * sizeof(jshort));
            float *flt = (float *)malloc((size_t)tail_n * sizeof(float));
            if (raw && flt) {
                (*env)->GetShortArrayRegion(env, jpcm16, tail_off, tail_n, raw);
                if ((*env)->ExceptionCheck(env)) {
                    free(raw);
                    free(flt);
                    return NULL;
                }
                for (int i = 0; i < tail_n; ++i) flt[i] = (float)raw[i] / 32768.0f;
                VgaLiveSnapshot snap;
                vga_eval_live_buffer(flt, tail_n, sr, (double)jgate > 0.1 ? (double)jgate : 1.0, &snap);
                if (n > tail_n && snap.elapsed_s > 0.0) {
                    double full_elapsed = (double)n / (double)sr;
                    snap.voiced_s = full_elapsed * (snap.voiced_s / snap.elapsed_s);
                    snap.elapsed_s = full_elapsed;
                }
                out_vals[0]  = snap.elapsed_s;
                out_vals[1]  = snap.voiced_s;
                out_vals[2]  = snap.level_rms;
                out_vals[3]  = snap.cur_f0;
                out_vals[4]  = snap.f0_median;
                out_vals[5]  = snap.f1;
                out_vals[6]  = snap.f2;
                out_vals[7]  = snap.f3;
                out_vals[8]  = snap.vtl_cm;
                out_vals[9]  = snap.cur_female_pct;
                out_vals[10] = snap.overall_female_pct;
                out_vals[11] = snap.overall_male_pct;
                out_vals[12] = (double)snap.voiced_count;
            }
            free(raw);
            free(flt);
        }
    }

    jdoubleArray res = (*env)->NewDoubleArray(env, 13);
    if (res) (*env)->SetDoubleArrayRegion(env, res, 0, 13, out_vals);
    return res;
}

JNIEXPORT jdouble JNICALL
Java_com_n3k0ch1_vga_NativeBridge_nativeCountVoicedSec(
    JNIEnv *env, jclass cls, jshortArray jpcm16, jint count, jint jsr, jdouble jrefPeak, jdouble jgate
) {
    (void)cls;
    if (!jpcm16 || count <= 0 || jsr < 4000 || jsr > 384000) return 0.0;
    jsize arr_len = (*env)->GetArrayLength(env, jpcm16);
    int n = (count < (int)arr_len) ? (int)count : (int)arr_len;
    if (n <= 0) return 0.0;

    jshort *raw = (jshort *)malloc((size_t)n * sizeof(jshort));
    float *flt = (float *)malloc((size_t)n * sizeof(float));
    if (!raw || !flt) { free(raw); free(flt); return 0.0; }
    (*env)->GetShortArrayRegion(env, jpcm16, 0, n, raw);
    if ((*env)->ExceptionCheck(env)) { free(raw); free(flt); return 0.0; }

    double mean = 0.0;
    for (int i = 0; i < n; ++i) mean += (double)raw[i] / 32768.0;
    mean /= (double)n;
    double max_abs = (isfinite((double)jrefPeak) && (double)jrefPeak > 1e-6) ? (double)jrefPeak : 1e-6;
    for (int i = 0; i < n; ++i) {
        double v = (double)raw[i] / 32768.0 - mean;
        flt[i] = (float)v;
        double av = fabs(v);
        if (av > max_abs) max_abs = av;
    }
    free(raw);
    if (max_abs < 0.0025) {
        free(flt);
        return 0.0;
    }

    int win_n = 0;
    double *x = vga_resample_sinc(flt, n, (int)jsr, 16000, &win_n);
    free(flt);
    if (!x || win_n < 581) {
        free(x);
        return 0.0;
    }

    vga_butterworth_hp70_f64(x, win_n, 16000);
    double filt_max = 0.0;
    for (int i = 0; i < win_n; ++i) {
        double av = fabs(x[i]);
        if (av > filt_max) filt_max = av;
    }
    double ref_pk = (isfinite((double)jrefPeak) && (double)jrefPeak > 1e-6) ? (double)jrefPeak : 0.0;
    if (filt_max < 0.0025 && ref_pk < 0.0025) { free(x); return 0.0; }
    if (filt_max < 1e-9) { free(x); return 0.0; }

    double norm_ref = filt_max;
    int *vhist = (int *)calloc(256, sizeof(int));
    if (vhist) {
        for (int i = 0; i < win_n; ++i) {
            int b = (int)((fabs(x[i]) / filt_max) * 255.0);
            if (b < 0) b = 0;
            if (b > 255) b = 255;
            vhist[b]++;
        }
        int tgt_c = (int)(0.995 * (double)win_n);
        int cum = 0, pbin = 255;
        for (int b = 0; b < 256; ++b) {
            cum += vhist[b];
            if (cum >= tgt_c) { pbin = b; break; }
        }
        free(vhist);
        double p995 = filt_max * ((double)(pbin + 1) / 256.0);
        norm_ref = fmax(p995, 0.30 * filt_max);
    }
    if (ref_pk > 0.0 && norm_ref < 0.35 * ref_pk) norm_ref = 0.35 * ref_pk;
    if (norm_ref < 0.0025) { free(x); return 0.0; }
    double sc = 0.85 / norm_ref;
    if (sc > 25.0) sc = 25.0;
    for (int i = 0; i < win_n; ++i) x[i] = vga_soft_limit_095(x[i] * sc);

    int hop = 320, w = 320, tau_min = 36, tau_max = 260;
    int nf = (win_n - w - tau_max) / hop;
    if (nf <= 0) { free(x); return 0.0; }

    double *f0 = (double *)malloc((size_t)nf * sizeof(double));
    double *ap = (double *)malloc((size_t)nf * sizeof(double));
    double *hnr = (double *)malloc((size_t)nf * sizeof(double));
    double *rms = (double *)malloc((size_t)nf * sizeof(double));
    double *zcr = (double *)malloc((size_t)nf * sizeof(double));
    uint8_t *lv_flag = (uint8_t *)calloc((size_t)nf, 1);
    int nv = 0;
    if (f0 && ap && hnr && rms && zcr && lv_flag) {
        vga_yin_pitch_track(x, win_n, 16000, hop, w, tau_min, tau_max, f0, ap, hnr, rms, zcr, nf);
        double live_p95 = 0.1, noise_rms = 0.0;
        double *rs = (double *)malloc((size_t)nf * sizeof(double));
        if (rs) {
            memcpy(rs, rms, (size_t)nf * sizeof(double));
            qsort(rs, (size_t)nf, sizeof(double), vga_cmp_double_asc);
            live_p95 = vga_percentile_sorted(rs, nf, 0.95);
            noise_rms = vga_percentile_sorted(rs, nf, 0.10);
            free(rs);
        }
        if (noise_rms > 0.18 * live_p95) noise_rms = 0.18 * live_p95;
        double gm = vga_clamp(((double)jgate > 0.1) ? (double)jgate : 1.0, 0.70, 1.45);
        double ng_clip = (gm < 1.3) ? gm : 1.3;
        double eth = fmax(0.015 * gm, 0.08 * live_p95 * ng_clip);
        double eth_n = 1.85 * noise_rms * gm;
        if (eth_n > eth) eth = eth_n;
        for (int i = 0; i < nf; ++i) {
            if (rms[i] >= eth && zcr[i] < 0.35 && ap[i] < 0.18 && hnr[i] >= 2.0 && f0[i] > 65.0) {
                if (f0[i] < 140.0 && i * hop + w <= win_n &&
                    vga_frame_diff_ratio_f64(x, i * hop, w) < 0.060) {
                    continue;
                }
                lv_flag[i] = 1;
            }
        }
        if (nf >= 3) {
            for (int i = 0; i < nf; ++i) {
                if (!lv_flag[i]) continue;
                int left_on = (i > 0 && lv_flag[i - 1]);
                int right_on = (i + 1 < nf && lv_flag[i + 1]);
                if (!left_on && !right_on) lv_flag[i] = 0;
            }
        }
        for (int i = 0; i < nf; ++i) {
            if (lv_flag[i]) nv++;
        }
    }
    free(x); free(f0); free(ap); free(hnr); free(rms); free(zcr); free(lv_flag);
    return (double)nv * 0.020;
}

JNIEXPORT jshortArray JNICALL
Java_com_n3k0ch1_vga_NativeBridge_nativeGetPlaybackPcm(JNIEnv *env, jclass cls, jboolean jboost) {
    (void)cls;
    pthread_mutex_lock(&g_mutex);
    const int16_t *src = jboost ? g_play_pcm_boost : g_play_pcm_raw;
    int len = g_play_len;
    if (!src || len <= 0) {
        pthread_mutex_unlock(&g_mutex);
        return NULL;
    }
    jshortArray arr = (*env)->NewShortArray(env, len);
    if (arr) (*env)->SetShortArrayRegion(env, arr, 0, len, (const jshort *)src);
    pthread_mutex_unlock(&g_mutex);
    return arr;
}

JNIEXPORT jint JNICALL
Java_com_n3k0ch1_vga_NativeBridge_nativeGetPlaybackSampleRate(JNIEnv *env, jclass cls) {
    (void)env; (void)cls;
    pthread_mutex_lock(&g_mutex);
    int sr = g_play_sr;
    pthread_mutex_unlock(&g_mutex);
    return sr;
}

JNIEXPORT jbyteArray JNICALL
Java_com_n3k0ch1_vga_NativeBridge_nativeEncodeWav(JNIEnv *env, jclass cls, jboolean jboost) {
    (void)cls;
    pthread_mutex_lock(&g_mutex);
    const int16_t *src = jboost ? g_play_pcm_boost : g_play_pcm_raw;
    int len = g_play_len;
    int sr = g_play_sr;
    if (!src || len <= 0 || sr <= 0) {
        pthread_mutex_unlock(&g_mutex);
        return NULL;
    }
    size_t wav_len = 0;
    uint8_t *wav = vga_encode_wav_pcm16_mem(src, len, sr, &wav_len);
    pthread_mutex_unlock(&g_mutex);

    if (!wav || wav_len == 0 || wav_len > 0x7FFFFFFFU) { free(wav); return NULL; }
    jbyteArray arr = (*env)->NewByteArray(env, (jsize)wav_len);
    if (arr) (*env)->SetByteArrayRegion(env, arr, 0, (jsize)wav_len, (const jbyte *)wav);
    free(wav);
    return arr;
}

JNIEXPORT jstring JNICALL
Java_com_n3k0ch1_vga_NativeBridge_nativeFormatTakeMarkdown(
    JNIEnv *env, jclass cls, jint jtakeId, jstring jlang, jstring jexpl, jstring jid, jstring jdate
) {
    (void)cls;
    char lang[32], expl[24], id[24], dstr[64];
    copy_jstring_utf8(env, jlang, lang, sizeof(lang), "en");
    copy_jstring_utf8(env, jexpl, expl, sizeof(expl), "beginner");
    copy_jstring_utf8(env, jid, id, sizeof(id), "");
    copy_jstring_utf8(env, jdate, dstr, sizeof(dstr), "");

    pthread_mutex_lock(&g_mutex);
    const VgaJniTakeSlot *slot = find_take_slot_locked((int)jtakeId);
    const VgaResult *target = slot ? &slot->res : (g_has_result ? &g_res : NULL);
    double pms = slot ? slot->proc_ms : g_last_proc_ms;
    if (!target) {
        pthread_mutex_unlock(&g_mutex);
        return NULL;
    }
    locale_t prev_loc = vga_push_c_numeric_locale();
    char *md = vga_format_markdown_ex(target, lang, expl, id, pms, dstr);
    vga_pop_locale(prev_loc);
    pthread_mutex_unlock(&g_mutex);

    if (!md) return NULL;
    jstring js = vga_jni_new_string(env, md);
    free(md);
    return js;
}

JNIEXPORT jstring JNICALL
Java_com_n3k0ch1_vga_NativeBridge_nativeFormatMarkdown(
    JNIEnv *env, jclass cls, jstring jlang, jstring jexpl, jstring jid, jstring jdate
) {
    return Java_com_n3k0ch1_vga_NativeBridge_nativeFormatTakeMarkdown(env, cls, 0, jlang, jexpl, jid, jdate);
}

JNIEXPORT jstring JNICALL
Java_com_n3k0ch1_vga_NativeBridge_nativeFormatTakeJson(
    JNIEnv *env, jclass cls, jint jtakeId, jstring jlang, jstring jexpl, jstring jid
) {
    return Java_com_n3k0ch1_vga_NativeBridge_nativeReformatTake(env, cls, jtakeId, jlang, jexpl, jid, JNI_FALSE);
}

JNIEXPORT jstring JNICALL
Java_com_n3k0ch1_vga_NativeBridge_nativeFormatJson(
    JNIEnv *env, jclass cls, jstring jlang, jstring jexpl, jstring jid
) {
    return Java_com_n3k0ch1_vga_NativeBridge_nativeReformatTake(env, cls, 0, jlang, jexpl, jid, JNI_FALSE);
}

JNIEXPORT jboolean JNICALL
Java_com_n3k0ch1_vga_NativeBridge_nativeHasAudio(JNIEnv *env, jclass cls) {
    (void)env; (void)cls;
    pthread_mutex_lock(&g_mutex);
    int has = (g_play_pcm_raw != NULL && g_play_len > 0);
    pthread_mutex_unlock(&g_mutex);
    return has ? JNI_TRUE : JNI_FALSE;
}

JNIEXPORT jboolean JNICALL
Java_com_n3k0ch1_vga_NativeBridge_nativeHasResult(JNIEnv *env, jclass cls) {
    (void)env; (void)cls;
    pthread_mutex_lock(&g_mutex);
    int has = g_has_result;
    pthread_mutex_unlock(&g_mutex);
    return has ? JNI_TRUE : JNI_FALSE;
}
