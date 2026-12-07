package com.n3k0ch1.vga;

/** JNI-backed 16-language extended UI string catalog sourced directly from core/vga_i18n_ext.h. */
public final class UiStrings {
    private static final int NUM_LANGS = 16;
    private static final String[][] EXT_CACHE = new String[NUM_LANGS][];

    private UiStrings() {}

    public static String normalizeLang(String lang) {
        try {
            String n = NativeBridge.nativeNormalizeLang(lang);
            return (n != null && !n.isEmpty()) ? n : "en";
        } catch (Throwable t) {
            return "en";
        }
    }

    public static int langIdx(String lang) {
        String n = normalizeLang(lang);
        switch (n) {
            case "de": return 1;
            case "es": return 2;
            case "fr": return 3;
            case "it": return 4;
            case "pt": return 5;
            case "nl": return 6;
            case "pl": return 7;
            case "ru": return 8;
            case "ja": return 9;
            case "zh": return 10;
            case "ko": return 11;
            case "tr": return 12;
            case "uk": return 13;
            case "sv": return 14;
            case "id": return 15;
            default:   return 0;
        }
    }

    private static synchronized String[] tableFor(int li) {
        if (li < 0 || li >= NUM_LANGS) li = 0;
        String[] cached = EXT_CACHE[li];
        if (cached != null) return cached;
        String[] codes = NativeBridge.nativeGetLangCodes();
        String code = (codes != null && li < codes.length) ? codes[li] : "en";
        String[] loaded = NativeBridge.nativeGetExtStrings(code);
        if (loaded != null) EXT_CACHE[li] = loaded;
        return loaded;
    }

    public static String get(String lang, int offset) {
        int li = langIdx(lang);
        String[] tbl = EXT_CACHE[li];
        if (tbl == null) tbl = tableFor(li);
        if (tbl != null && offset >= 0 && offset < tbl.length && tbl[offset] != null) {
            return tbl[offset];
        }
        return "";
    }

    public static String welcomeDesc(String lang) { return get(lang, 0); }
    public static String guideStep1Sub(String lang) { return get(lang, 1); }
    public static String offlinePill(String lang) { return get(lang, 2); }
    public static String formatsPill(String lang) { return get(lang, 3); }
    public static String pillarsPill(String lang) { return get(lang, 4); }
    public static String shortBrand(String lang) { return get(lang, 5); }
    public static String play(String lang) { return get(lang, 6); }
    public static String stop(String lang) { return get(lang, 7); }
    public static String pause(String lang) { return get(lang, 8); }
    public static String tapPitchTimelineHint(String lang) { return get(lang, 9); }
    public static String pausedInspectFmt(String lang) { return get(lang, 10); }
    public static String unreadableUriError(String lang) { return get(lang, 11); }
    public static String missingUriError(String lang) { return get(lang, 12); }
    public static String playFromFmt(String lang) { return get(lang, 13); }
    public static String tapSegmentHint(String lang) { return get(lang, 14); }
    public static String save(String lang) { return get(lang, 15); }
    public static String share(String lang) { return get(lang, 16); }
    public static String cancel(String lang) { return get(lang, 17); }
    public static String showTips(String lang) { return get(lang, 18); }
    public static String resetDefaults(String lang) { return get(lang, 19); }
    public static String resetDone(String lang) { return get(lang, 20); }
    public static String exporting(String lang) { return get(lang, 21); }
    public static String saving(String lang) { return get(lang, 22); }
    public static String micLevel(String lang) { return get(lang, 23); }
    public static String leftSuffix(String lang) { return get(lang, 24); }
    public static String recordingBadge(String lang) { return get(lang, 25); }
    public static String micQuiet(String lang) { return get(lang, 26); }
    public static String micGood(String lang) { return get(lang, 27); }
    public static String micLoud(String lang) { return get(lang, 28); }
    public static String discardedToast(String lang) { return get(lang, 29); }
    public static String metricMedianPitch(String lang) { return get(lang, 30); }
    public static String metricIntonation(String lang) { return get(lang, 31); }
    public static String metricSpan(String lang) { return get(lang, 32); }
    public static String metricJitterFry(String lang) { return get(lang, 33); }
    public static String metricF1F2(String lang) { return get(lang, 34); }
    public static String metricF3F4(String lang) { return get(lang, 35); }
    public static String metricVtl(String lang) { return get(lang, 36); }
    public static String metricH1H2Hnr(String lang) { return get(lang, 37); }
    public static String detFormat(String lang) { return get(lang, 38); }
    public static String detDuration(String lang) { return get(lang, 39); }
    public static String detSignal(String lang) { return get(lang, 40); }
    public static String detFrames(String lang) { return get(lang, 41); }
    public static String detVowelFrames(String lang) { return get(lang, 42); }
    public static String micModeFilter(String lang) { return get(lang, 43); }
    public static String micModeRaw(String lang) { return get(lang, 44); }
    public static String micModeHintFilter(String lang) { return get(lang, 45); }
    public static String micModeHintRaw(String lang) { return get(lang, 46); }
    public static String boostHint(String lang) { return get(lang, 47); }
    public static String onWord(String lang) { return get(lang, 48); }
    public static String offWord(String lang) { return get(lang, 49); }
    public static String activeDrillTitle(String lang) { return get(lang, 50); }
    public static String tapChartHint(String lang) { return get(lang, 51); }
    public static String openF1Fmt(String lang) { return get(lang, 52); }
    public static String vowelF1TipFmt(String lang) { return get(lang, 53); }
    public static String vowelF2TipFmt(String lang) { return get(lang, 54); }
    public static String histFramesFmt(String lang) { return get(lang, 55); }
    public static String recordingNotice(String lang) { return get(lang, 56); }
    public static String modeSwitchedToast(String lang) { return get(lang, 57); }
    public static String boostStatus(String lang) { return get(lang, 58); }
    public static String livePitchLabel(String lang) { return get(lang, 59); }
    public static String liveVtlLabel(String lang) { return get(lang, 60); }
    public static String onboardingTitle(String lang) { return get(lang, 61); }
    public static String onboardingSubtitle(String lang) { return get(lang, 62); }
    public static String identityFemaleShort(String lang) { return get(lang, 63); }
    public static String identityFemaleDesc(String lang) { return get(lang, 64); }
    public static String identityMaleShort(String lang) { return get(lang, 65); }
    public static String identityMaleDesc(String lang) { return get(lang, 66); }
    public static String identityNonbinaryShort(String lang) { return get(lang, 67); }
    public static String identityNonbinaryDesc(String lang) { return get(lang, 68); }
    public static String voiceGoalLabel(String lang) { return get(lang, 69); }
    public static String voiceIdentityTitle(String lang) { return get(lang, 70); }
    public static String noiseFilterLabel(String lang) { return get(lang, 71); }
    public static String noiseReducedBadge(String lang) { return get(lang, 72); }
    public static String takePillFmt(String lang) { return get(lang, 73); }
    public static String baselineTakeBadge(String lang) { return get(lang, 74); }
    public static String vsPrevTakeFmt(String lang) { return get(lang, 75); }
    public static String archivedTakeHint(String lang) { return get(lang, 76); }
    public static String latestTakeBtn(String lang) { return get(lang, 77); }
    public static String liveTargetBandFmt(String lang) { return get(lang, 78); }
    public static String liveInTargetBadge(String lang) { return get(lang, 79); }
    public static String medShort(String lang) { return get(lang, 80); }
    public static String errMicInit(String lang) { return get(lang, 81); }
    public static String errMicStart(String lang) { return get(lang, 82); }
    public static String errMicReadFmt(String lang) { return get(lang, 83); }
    public static String errNoPicker(String lang) { return get(lang, 84); }
    public static String errDecodeShort(String lang) { return get(lang, 85); }
}
