package com.n3k0ch1.vga;

public final class NativeBridge {
    static {
        System.loadLibrary("vga_native");
    }

    // Exact 1:1 mirror of enum VgaUiKey in core/vga_i18n.h
    public static final int U_APP_TITLE = 0;
    public static final int U_OPEN_AUDIO = 1;
    public static final int U_LIVE_RECORD = 2;
    public static final int U_TAB_OVERVIEW = 3;
    public static final int U_TAB_COACHING = 4;
    public static final int U_TAB_PITCH = 5;
    public static final int U_TAB_FORMANTS = 6;
    public static final int U_TAB_DETAILS = 7;
    public static final int U_CHOOSE_FILE = 9;
    public static final int U_RECORD_LIVE = 10;
    public static final int U_ANALYZING = 11;
    public static final int U_LIVE_TITLE = 12;
    public static final int U_FEMALE_LIKELIHOOD = 14;
    public static final int U_MALE_LIKELIHOOD = 15;
    public static final int U_ELAPSED_WORD = 16;
    public static final int U_VOICED_WORD = 17;
    public static final int U_INPUT_WORD = 18;
    public static final int U_AUTOSTOP_FMT = 19;
    public static final int U_LISTENING = 20;
    public static final int U_LIVE_WAIT = 21;
    public static final int U_START_REC = 22;
    public static final int U_STOP_REEVAL = 23;
    public static final int U_BACK = 24;
    public static final int U_CHART_LIVE_F0 = 25;
    public static final int U_CHART_LIVE_PROB = 26;
    public static final int U_BAND_F = 27;
    public static final int U_BAND_N = 28;
    public static final int U_BAND_M = 29;
    public static final int U_NO_MIC = 30;
    public static final int U_SHORT_REC = 31;
    public static final int U_GAUGE_L = 32;
    public static final int U_GAUGE_M = 33;
    public static final int U_GAUGE_R = 34;
    public static final int U_SUMMARY_TITLE = 35;
    public static final int U_COACH_CALLOUT = 36;
    public static final int U_OPEN_COACHING = 37;
    public static final int U_RADAR_TITLE = 38;
    public static final int U_RADAR_SUB_F = 39;
    public static final int U_RADAR_SUB_M = 40;
    public static final int U_RADAR_SUB_NB = 41;
    public static final int U_AX_PITCH = 42;
    public static final int U_AX_VTL = 43;
    public static final int U_AX_VOWEL = 44;
    public static final int U_AX_SOFT = 45;
    public static final int U_AX_SIB = 46;
    public static final int U_MEASURED = 47;
    public static final int U_TYP_RANGE = 48;
    public static final int U_WEIGHT = 49;
    public static final int U_FEMALE_W = 54;
    public static final int U_MALE_W = 55;
    public static final int U_NEUTRAL_W = 56;
    public static final int U_OBS_TITLE = 57;
    public static final int U_OBS_CLEAN = 58;
    public static final int U_COACH_TITLE = 59;
    public static final int U_COACH_DESC = 60;
    public static final int U_ID_F = 61;
    public static final int U_ID_M = 62;
    public static final int U_ID_NB = 63;
    public static final int U_HIDE_TIPS = 64;
    public static final int U_LOCKED_MSG = 65;
    public static final int U_GOAL_F = 66;
    public static final int U_GOAL_M = 67;
    public static final int U_GOAL_NB = 68;
    public static final int U_DRILL_LBL = 69;
    public static final int U_PRACTICE_LIVE = 70;
    public static final int U_PRIO_HIGH = 71;
    public static final int U_PRIO_MED = 72;
    public static final int U_PRIO_STR = 73;
    public static final int U_CHART_PITCH_T = 74;
    public static final int U_YOUR_MEDIAN = 75;
    public static final int U_CHART_HIST = 76;
    public static final int U_TYP_MALE = 77;
    public static final int U_TYP_FEMALE = 78;
    public static final int U_CHART_VOWEL = 79;
    public static final int U_F2_AXIS = 80;
    public static final int U_CHART_RES = 81;
    public static final int U_VTL_SUB = 82;
    public static final int U_YOU_WORD = 83;
    public static final int U_COPY_REPORT = 84;
    public static final int U_COPIED = 85;
    public static final int U_DET_SEC1 = 86;
    public static final int U_DET_SEC2 = 87;
    public static final int U_DET_SEC3 = 88;
    public static final int U_DET_NOSEG = 89;
    public static final int U_COL_WIN = 90;
    public static final int U_COL_F0 = 91;
    public static final int U_COL_HNR = 92;
    public static final int U_COL_FMT = 93;
    public static final int U_COL_LOCF = 94;
    public static final int U_NA = 95;
    public static final int U_SET_TITLE = 98;
    public static final int U_SET_GRP1 = 99;
    public static final int U_SET_LANG = 100;
    public static final int U_SET_THEME = 101;
    public static final int U_SET_DARK = 102;
    public static final int U_SET_LIGHT = 103;
    public static final int U_SET_EXPL = 104;
    public static final int U_EXPL_COMB = 105;
    public static final int U_EXPL_BEG = 106;
    public static final int U_EXPL_EXP = 107;
    public static final int U_SET_GRP2 = 108;
    public static final int U_SET_MIC = 109;
    public static final int U_SET_BOOST = 111;
    public static final int U_SET_GRP3 = 114;
    public static final int U_SET_AUTO = 115;
    public static final int U_MANUAL = 116;
    public static final int U_SET_GATE = 117;
    public static final int U_SET_GATE_SUB = 118;
    public static final int U_GATE_0 = 119;
    public static final int U_GATE_1 = 120;
    public static final int U_GATE_2 = 121;
    public static final int U_HELP_TITLE = 123;
    public static final int U_AUTHOR_BADGE = 124;
    public static final int U_HELP_APP_K = 126;
    public static final int U_HELP_VER_K = 127;
    public static final int U_HELP_AUTH_K = 128;
    public static final int U_HELP_ENG_K = 129;
    public static final int U_HELP_ENG_V = 130;
    public static final int U_HELP_GUIDE = 131;
    public static final int U_G1_T = 132;
    public static final int U_G2_T = 134;
    public static final int U_G2_S = 135;
    public static final int U_G3_T = 136;
    public static final int U_G3_S = 137;
    public static final int U_EXPORT_BTN = 139;
    public static final int U_EXP_AUDIO_T = 140;
    public static final int U_EXP_AUDIO_S = 141;
    public static final int U_EXP_IMG_T = 142;
    public static final int U_EXP_IMG_S = 143;
    public static final int U_EXP_TXT_T = 144;
    public static final int U_EXP_TXT_S = 145;
    public static final int U_EXP_JSON_T = 146;
    public static final int U_EXP_JSON_S = 147;
    public static final int U_TOAST_SAVED_AUD = 148;
    public static final int U_TOAST_SAVED_IMG = 149;
    public static final int U_TOAST_SAVED_TXT = 150;
    public static final int U_TOAST_SAVED_JSON = 151;
    public static final int U_TOAST_SAVE_ERR = 152;
    public static final int U_TOAST_NEED_AUDIO = 153;
    public static final int U_TOAST_REANALYZING = 154;
    public static final int U_RPT_DATE = 156;
    public static final int U_RPT_FOOTER = 157;
    public static final int U_KEY_COUNT = 159;

    public static native void nativeSetExpectedSeq(int seq);
    public static native String nativeGetVersion();
    public static native String nativeNormalizeLang(String lang);
    public static native String[] nativeGetLangCodes();
    public static native String[] nativeGetLangNames();
    public static native String[] nativeGetUiStrings(String lang);
    public static native String[] nativeGetExtStrings(String lang);
    public static native String[] nativeGetPassages(String lang);
    public static native String nativeAnalyzeEncodedBytes(
        int seq, byte[] data, String filename, double noiseGateMult, String lang, String explMode, String identity
    );
    public static native String nativeAnalyzePcm(
        int seq, float[] pcm, int sampleRate, int channels, int bitRate, double totalDurationS,
        String filename, String formatName, String codecName,
        double noiseGateMult, String lang, String explMode, String identity
    );
    public static native String nativeReanalyzeCached(
        int seq, double noiseGateMult, String lang, String explMode, String identity
    );
    public static native int nativeSaveCurrentToTakeSlot(int existingTakeId);
    public static native String nativeReformatTake(
        int takeId, String lang, String explMode, String identity, boolean includeArrays
    );
    public static native String nativeReformatResult(String lang, String explMode, String identity);
    public static native double[] nativeEvalLiveBuffer(short[] pcm16, int count, int sampleRate, double noiseGateMult);
    public static native double nativeCountVoicedSec(short[] pcm16, int count, int sampleRate, double refPeak, double noiseGateMult);
    public static native short[] nativeGetPlaybackPcm(boolean autoBoost);
    public static native int nativeGetPlaybackSampleRate();
    public static native byte[] nativeEncodeWav(boolean autoBoost);
    public static native byte[] nativeEncodePngArgb(int[] argbPixels, int width, int height);
    public static native String nativeFormatTakeMarkdown(int takeId, String lang, String explMode, String identity, String dateStr);
    public static native String nativeFormatMarkdown(String lang, String explMode, String identity, String dateStr);
    public static native String nativeFormatTakeJson(int takeId, String lang, String explMode, String identity);
    public static native String nativeFormatJson(String lang, String explMode, String identity);
    public static native boolean nativeHasAudio();
    public static native boolean nativeHasResult();
}
