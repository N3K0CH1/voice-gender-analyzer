package com.n3k0ch1.vga;

import java.util.Locale;
import java.util.concurrent.atomic.AtomicReferenceArray;

/** JNI-backed 16-language extended UI string catalog sourced directly from core/vga_i18n_ext.h. */
public final class UiStrings {
    private static final int NUM_LANGS = 16;
    private static final String[] LANG_CODES = {
        "en", "de", "es", "fr", "it", "pt", "nl", "pl",
        "ru", "ja", "zh", "ko", "tr", "uk", "sv", "id"
    };
    private static final AtomicReferenceArray<String[]> EXT_CACHE = new AtomicReferenceArray<>(NUM_LANGS);

    private static final class LangCache {
        final String raw;
        final int idx;
        LangCache(String raw, int idx) {
            this.raw = raw;
            this.idx = idx;
        }
    }
    private static volatile LangCache sLastLang = new LangCache("en", 0);

    private UiStrings() {}

    public static int langIdx(String lang) {
        if (lang == null || lang.isEmpty()) return 0;
        LangCache cached = sLastLang;
        if (lang == cached.raw || lang.equals(cached.raw)) return cached.idx;
        int end = 0;
        int n = lang.length();
        while (end < n && end < 7) {
            char c = lang.charAt(end);
            if (c == '_' || c == '-' || c == '.' || c == '@') break;
            end++;
        }
        String sub = lang.substring(0, end).toLowerCase(Locale.ROOT);
        int idx = 0;
        if ("in".equals(sub)) {
            idx = 15;
        } else if ("ua".equals(sub)) {
            idx = 13;
        } else {
            for (int i = 0; i < NUM_LANGS; ++i) {
                if (LANG_CODES[i].equals(sub)) { idx = i; break; }
            }
        }
        sLastLang = new LangCache(lang, idx);
        return idx;
    }

    public static String normalizeLang(String lang) {
        return LANG_CODES[langIdx(lang)];
    }

    private static synchronized String[] tableFor(int li) {
        if (li < 0 || li >= NUM_LANGS) li = 0;
        String[] cached = EXT_CACHE.get(li);
        if (cached != null) return cached;
        String[] loaded = NativeBridge.nativeGetExtStrings(LANG_CODES[li]);
        if (loaded != null) EXT_CACHE.set(li, loaded);
        return loaded;
    }

    public static String get(String lang, int keyIdx) {
        int li = langIdx(lang);
        String[] tbl = EXT_CACHE.get(li);
        if (tbl == null) tbl = tableFor(li);
        if (tbl != null && keyIdx >= 0 && keyIdx < tbl.length && tbl[keyIdx] != null) {
            return tbl[keyIdx];
        }
        return "";
    }

    public static String welcomeDesc(String lang) { return get(lang, 75); } // X_AND_WELCOME_DESC
    public static String guideStep1Sub(String lang) { return get(lang, 76); } // X_AND_GUIDE_STEP1_SUB
    public static String offlinePill(String lang) { return get(lang, 9); } // DS_TRUST_OFFLINE
    public static String formatsPill(String lang) { return get(lang, 77); } // X_AND_FORMATS_PILL
    public static String pillarsPill(String lang) { return get(lang, 11); } // DS_TRUST_PILLARS
    public static String shortBrand(String lang) { return get(lang, 78); } // X_AND_SHORT_BRAND
    public static String play(String lang) { return get(lang, 32); } // DS_PLAY_BTN
    public static String pause(String lang) { return get(lang, 31); } // DS_PAUSE_BTN
    public static String tapPitchTimelineHint(String lang) { return get(lang, 79); } // X_AND_TAP_PITCH_TIMELINE_HINT
    public static String pausedInspectFmt(String lang) { return get(lang, 80); } // X_AND_PAUSED_INSPECT_FMT
    public static String unreadableUriError(String lang) { return get(lang, 81); } // X_AND_UNREADABLE_URI_ERROR
    public static String missingUriError(String lang) { return get(lang, 82); } // X_AND_MISSING_URI_ERROR
    public static String playFromFmt(String lang) { return get(lang, 83); } // X_AND_PLAY_FROM_FMT
    public static String tapSegmentHint(String lang) { return get(lang, 84); } // X_AND_TAP_SEGMENT_HINT
    public static String save(String lang) { return get(lang, 17); } // DS_SAVE
    public static String share(String lang) { return get(lang, 85); } // X_AND_SHARE
    public static String cancel(String lang) { return get(lang, 5); } // DS_CANCEL
    public static String resetDefaults(String lang) { return get(lang, 86); } // X_AND_RESET_DEFAULTS
    public static String resetDone(String lang) { return get(lang, 4); } // DS_RESET_TOAST
    public static String exporting(String lang) { return get(lang, 87); } // X_AND_EXPORTING
    public static String micLevel(String lang) { return get(lang, 88); } // X_AND_MIC_LEVEL
    public static String leftSuffix(String lang) { return get(lang, 89); } // X_AND_LEFT_SUFFIX
    public static String micQuiet(String lang) { return get(lang, 90); } // X_AND_MIC_QUIET
    public static String micGood(String lang) { return get(lang, 91); } // X_AND_MIC_GOOD
    public static String micLoud(String lang) { return get(lang, 92); } // X_AND_MIC_LOUD
    public static String discardedToast(String lang) { return get(lang, 93); } // X_AND_DISCARDED_TOAST
    public static String metricMedianPitch(String lang) { return get(lang, 94); } // X_AND_METRIC_MEDIAN_PITCH
    public static String metricIntonation(String lang) { return get(lang, 95); } // X_AND_METRIC_INTONATION
    public static String metricSpan(String lang) { return get(lang, 96); } // X_AND_METRIC_SPAN
    public static String metricJitterFry(String lang) { return get(lang, 97); } // X_AND_METRIC_JITTER_FRY
    public static String metricF1F2(String lang) { return get(lang, 98); } // X_AND_METRIC_F1_F2
    public static String metricF3F4(String lang) { return get(lang, 99); } // X_AND_METRIC_F3_F4
    public static String metricVtl(String lang) { return get(lang, 100); } // X_AND_METRIC_VTL
    public static String metricH1H2Hnr(String lang) { return get(lang, 101); } // X_AND_METRIC_H1_H2_HNR
    public static String detFormat(String lang) { return get(lang, 61); } // X_DET_KEY_0
    public static String detDuration(String lang) { return get(lang, 102); } // X_AND_DET_DURATION
    public static String detSignal(String lang) { return get(lang, 103); } // X_AND_DET_SIGNAL
    public static String detFrames(String lang) { return get(lang, 104); } // X_AND_DET_FRAMES
    public static String detVowelFrames(String lang) { return get(lang, 105); } // X_AND_DET_VOWEL_FRAMES
    public static String micModeFilter(String lang) { return get(lang, 106); } // X_AND_MIC_MODE_FILTER
    public static String micModeRaw(String lang) { return get(lang, 107); } // X_AND_MIC_MODE_RAW
    public static String micModeHintFilter(String lang) { return get(lang, 108); } // X_AND_MIC_MODE_HINT_FILTER
    public static String micModeHintRaw(String lang) { return get(lang, 109); } // X_AND_MIC_MODE_HINT_RAW
    public static String boostHint(String lang) { return get(lang, 110); } // X_AND_BOOST_HINT
    public static String onWord(String lang) { return get(lang, 111); } // X_AND_ON_WORD
    public static String offWord(String lang) { return get(lang, 112); } // X_AND_OFF_WORD
    public static String activeDrillTitle(String lang) { return get(lang, 0); } // DS_ACTIVE_DRILL
    public static String tapChartHint(String lang) { return get(lang, 113); } // X_AND_TAP_CHART_HINT
    public static String openF1Fmt(String lang) { return get(lang, 114); } // X_AND_OPEN_F1_FMT
    public static String vowelF1TipFmt(String lang) { return get(lang, 38); } // DS_VOWEL_F1_FMT
    public static String vowelF2TipFmt(String lang) { return get(lang, 39); } // DS_VOWEL_F2_FMT
    public static String histFramesFmt(String lang) { return get(lang, 36); } // DS_HIST_FRAMES_FMT
    public static String recordingNotice(String lang) { return get(lang, 115); } // X_AND_RECORDING_NOTICE
    public static String boostStatus(String lang) { return get(lang, 116); } // X_AND_BOOST_STATUS
    public static String livePitchLabel(String lang) { return get(lang, 1); } // DS_LIVE_PITCH
    public static String liveVtlLabel(String lang) { return get(lang, 2); } // DS_LIVE_RES
    public static String onboardingTitle(String lang) { return get(lang, 18); } // DS_ONB_TITLE
    public static String onboardingSubtitle(String lang) { return get(lang, 19); } // DS_ONB_SUB
    public static String identityFemaleShort(String lang) { return get(lang, 20); } // DS_ONB_FEMALE
    public static String identityFemaleDesc(String lang) { return get(lang, 21); } // DS_ONB_FEMALE_DESC
    public static String identityMaleShort(String lang) { return get(lang, 22); } // DS_ONB_MALE
    public static String identityMaleDesc(String lang) { return get(lang, 23); } // DS_ONB_MALE_DESC
    public static String identityNonbinaryShort(String lang) { return get(lang, 24); } // DS_ONB_NB
    public static String identityNonbinaryDesc(String lang) { return get(lang, 25); } // DS_ONB_NB_DESC
    public static String voiceGoalLabel(String lang) { return get(lang, 26); } // DS_GOAL_LBL
    public static String voiceIdentityTitle(String lang) { return get(lang, 27); } // DS_SET_IDENTITY
    public static String noiseFilterLabel(String lang) { return get(lang, 28); } // DS_NOISE_FILTER_ON
    public static String noiseReducedBadge(String lang) { return get(lang, 117); } // X_AND_NOISE_REDUCED_BADGE
    public static String takePillFmt(String lang) { return get(lang, 47); } // DS_TAKE_CHIP_FMT
    public static String baselineTakeBadge(String lang) { return get(lang, 49); } // DS_TAKE_BASELINE
    public static String vsPrevTakeFmt(String lang) { return get(lang, 50); } // DS_VS_TAKE_FMT
    public static String archivedTakeHint(String lang) { return get(lang, 118); } // X_AND_ARCHIVED_TAKE_HINT
    public static String latestTakeBtn(String lang) { return get(lang, 119); } // X_AND_LATEST_TAKE_BTN
    public static String liveTargetBandFmt(String lang) { return get(lang, 120); } // X_AND_LIVE_TARGET_BAND_FMT
    public static String liveInTargetBadge(String lang) { return get(lang, 121); } // X_AND_LIVE_IN_TARGET_BADGE
    public static String medShort(String lang) { return get(lang, 60); } // DS_LIVE_MED
    public static String errMicInit(String lang) { return get(lang, 122); } // X_AND_ERR_MIC_INIT
    public static String errMicStart(String lang) { return get(lang, 123); } // X_AND_ERR_MIC_START
    public static String errMicReadFmt(String lang) { return get(lang, 124); } // X_AND_ERR_MIC_READ_FMT
    public static String errNoPicker(String lang) { return get(lang, 125); } // X_AND_ERR_NO_PICKER
    public static String errDecodeShort(String lang) { return get(lang, 126); } // X_AND_ERR_DECODE_SHORT
}
