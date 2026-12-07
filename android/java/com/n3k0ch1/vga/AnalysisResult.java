package com.n3k0ch1.vga;

import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

import java.util.ArrayList;
import java.util.List;

public final class AnalysisResult {
    public static final class Pillar {
        public String id = "";
        public String name = "";
        public String shortName = "";
        public double scoreFemalePct = Double.NaN;
        public double weightPct = 0.0;
        public String status = "";
        public String measuredSummary = "";
        public String referenceNorms = "";
        public String interpretation = "";

        public boolean hasScore() {
            return !Double.isNaN(scoreFemalePct);
        }
    }

    public static final class CoachItem {
        public String key = "";
        public String priority = "";
        public String title = "";
        public String currentVsTarget = "";
        public String whatToDo = "";
        public String exerciseTitle = "";
        public String exerciseSteps = "";
        public int suggestedPromptIdx = 3;
    }

    public static final class TimelineSeg {
        public double tStart, tEnd, rms;
        public double f0Median = Double.NaN, hnrMedian = Double.NaN;
        public double f1 = Double.NaN, f2 = Double.NaN, f3 = Double.NaN, f4 = Double.NaN;
        public double localFemalePct = Double.NaN;
    }

    public String filename = "";
    public String formatName = "";
    public String codec = "";
    public double totalDurationS;
    public double analyzedDurationS;
    public int origSampleRate;
    public int origChannels;
    public int bitRate;
    public double origPeakDbfs;
    public double origRmsDbfs;
    public double clippedPct;
    public double snrDb;
    public int effectiveBandwidthHz;
    public double gainAppliedDb;
    public boolean noiseReduced;

    public String verdictCode = "";
    public String confidenceCode = "";
    public String verdict = "";
    public String confidenceLabel = "";
    public double femalePct;
    public double malePct;
    public int voicedFramesTotal;
    public int modalVoicedFrames;
    public int cleanVowelFrames;
    public double voicedDurationS;
    public double vocalFryPct;
    public int octaveCorrectionsCount;

    public double f0Median;
    public String f0Note = "--";
    public double f0Mean, f0StdHz, f0StdSt;
    public double f0P10, f0P25, f0P75, f0P90, f0Min, f0Max;
    public double jitterLocalPct, shimmerLocalPct;

    public double f1Median = Double.NaN, f2Median = Double.NaN, f3Median = Double.NaN, f4Median = Double.NaN;
    public double deltaFHz = Double.NaN, vtlCm = Double.NaN;
    public double f1OpenMedian = Double.NaN, f2FrontMedian = Double.NaN, f2P75 = Double.NaN;
    public double h1H2MedianDb = Double.NaN, h1H2MeanDb = Double.NaN, h1A3MedianDb = Double.NaN;
    public double hnrMedianDb = Double.NaN;
    public int sibilantFrames;
    public double sibilantCogHz = Double.NaN, sibilantPeakHz = Double.NaN;
    public double processingTimeMs;
    public String beginnerSummary = "";

    public final List<Pillar> pillars = new ArrayList<>();
    public final List<CoachItem> coaching = new ArrayList<>();
    public final List<String> warnings = new ArrayList<>();
    public final List<String> diagnostics = new ArrayList<>();
    public final List<TimelineSeg> segments = new ArrayList<>();

    public float[] pitchT = new float[0];
    public float[] pitchF0 = new float[0]; // NaN if unvoiced
    public float[] pitchRms = new float[0];
    public float[] vowelF1 = new float[0];
    public float[] vowelF2 = new float[0];
    public float[] modalF0Values = new float[0];

    public long analyzedEpochMs = System.currentTimeMillis();

    private static double optNan(JSONObject o, String k) {
        if (o == null || !o.has(k) || o.isNull(k)) return Double.NaN;
        return o.optDouble(k, Double.NaN);
    }

    public static AnalysisResult fromJson(String jsonStr) throws JSONException {
        return fromJson(jsonStr, null);
    }

    public static AnalysisResult fromJson(String jsonStr, AnalysisResult reuseArraysFrom) throws JSONException {
        if (jsonStr == null || jsonStr.isEmpty()) {
            throw new JSONException("Empty analysis response.");
        }
        JSONObject root = new JSONObject(jsonStr);
        if (root.has("error")) {
            throw new JSONException(root.getString("error"));
        }
        AnalysisResult r = new AnalysisResult();
        JSONObject md = root.optJSONObject("metadata");
        if (md != null) {
            r.filename = md.optString("filename", "audio");
            r.formatName = md.optString("format_name", "audio");
            r.codec = md.optString("codec", "pcm");
            r.totalDurationS = md.optDouble("total_duration_s", 0.0);
            r.analyzedDurationS = md.optDouble("analyzed_duration_s", 0.0);
            r.origSampleRate = md.optInt("orig_sample_rate", 44100);
            r.origChannels = md.optInt("orig_channels", 1);
            r.bitRate = md.optInt("bit_rate", 0);
            r.origPeakDbfs = md.optDouble("orig_peak_dbfs", 0.0);
            r.origRmsDbfs = md.optDouble("orig_rms_dbfs", 0.0);
            r.clippedPct = md.optDouble("clipped_pct", 0.0);
            r.snrDb = md.optDouble("snr_db", 0.0);
            r.effectiveBandwidthHz = md.optInt("effective_bandwidth_hz", 0);
            r.gainAppliedDb = md.optDouble("gain_applied_db", 0.0);
            r.noiseReduced = md.optBoolean("noise_reduced", false);
        }

        r.verdictCode = root.optString("verdict_code", "");
        r.confidenceCode = root.optString("confidence_code", "");
        r.verdict = root.optString("verdict", "");
        r.confidenceLabel = root.optString("confidence_label", "");
        r.femalePct = root.optDouble("female_pct", 50.0);
        r.malePct = root.optDouble("male_pct", 50.0);
        r.voicedFramesTotal = root.optInt("voiced_frames_total", 0);
        r.modalVoicedFrames = root.optInt("modal_voiced_frames", 0);
        r.cleanVowelFrames = root.optInt("clean_vowel_frames", 0);
        r.voicedDurationS = root.optDouble("voiced_duration_s", 0.0);
        r.vocalFryPct = root.optDouble("vocal_fry_pct", 0.0);
        r.octaveCorrectionsCount = root.optInt("octave_corrections_count", 0);

        r.f0Median = root.optDouble("f0_median", 0.0);
        r.f0Note = root.optString("f0_note", "--");
        r.f0Mean = root.optDouble("f0_mean", 0.0);
        r.f0StdHz = root.optDouble("f0_std_hz", 0.0);
        r.f0StdSt = root.optDouble("f0_std_st", 0.0);
        r.f0P10 = root.optDouble("f0_p10", 0.0);
        r.f0P25 = root.optDouble("f0_p25", 0.0);
        r.f0P75 = root.optDouble("f0_p75", 0.0);
        r.f0P90 = root.optDouble("f0_p90", 0.0);
        r.f0Min = root.optDouble("f0_min", 0.0);
        r.f0Max = root.optDouble("f0_max", 0.0);
        r.jitterLocalPct = root.optDouble("jitter_local_pct", 0.0);
        r.shimmerLocalPct = root.optDouble("shimmer_local_pct", 0.0);

        r.f1Median = optNan(root, "f1_median");
        r.f2Median = optNan(root, "f2_median");
        r.f3Median = optNan(root, "f3_median");
        r.f4Median = optNan(root, "f4_median");
        r.deltaFHz = optNan(root, "delta_f_hz");
        r.vtlCm = optNan(root, "vtl_cm");
        r.f1OpenMedian = optNan(root, "f1_open_median");
        r.f2FrontMedian = optNan(root, "f2_front_median");
        r.f2P75 = optNan(root, "f2_p75");
        r.h1H2MedianDb = optNan(root, "h1_h2_median_db");
        r.h1H2MeanDb = optNan(root, "h1_h2_mean_db");
        r.h1A3MedianDb = optNan(root, "h1_a3_median_db");
        r.hnrMedianDb = optNan(root, "hnr_median_db");
        r.sibilantFrames = root.optInt("sibilant_frames", 0);
        r.sibilantCogHz = optNan(root, "sibilant_cog_hz");
        r.sibilantPeakHz = optNan(root, "sibilant_peak_hz");
        r.processingTimeMs = root.optDouble("processing_time_ms", 0.0);
        r.beginnerSummary = root.optString("beginner_summary", "");

        JSONArray pa = root.optJSONArray("pillars");
        if (pa != null) {
            for (int i = 0; i < pa.length(); ++i) {
                JSONObject po = pa.getJSONObject(i);
                Pillar p = new Pillar();
                p.id = po.optString("pillar_id", "");
                p.name = po.optString("name", "");
                p.shortName = po.optString("short_name", "");
                p.scoreFemalePct = optNan(po, "score_female_pct");
                p.weightPct = po.optDouble("weight_pct", 0.0);
                p.status = po.optString("status", "");
                p.measuredSummary = po.optString("measured_summary", "");
                p.referenceNorms = po.optString("reference_norms", "");
                p.interpretation = po.optString("interpretation", "");
                r.pillars.add(p);
            }
        }

        JSONArray ca = root.optJSONArray("coaching");
        if (ca != null) {
            for (int i = 0; i < ca.length(); ++i) {
                JSONObject co = ca.getJSONObject(i);
                CoachItem c = new CoachItem();
                c.key = co.optString("key", "");
                c.priority = co.optString("priority", "");
                c.title = co.optString("title", "");
                c.currentVsTarget = co.optString("current_vs_target", "");
                c.whatToDo = co.optString("what_to_do", "");
                c.exerciseTitle = co.optString("exercise_title", "");
                c.exerciseSteps = co.optString("exercise_steps", "");
                c.suggestedPromptIdx = co.optInt("suggested_prompt_idx", 3);
                r.coaching.add(c);
            }
        }

        JSONArray wa = root.optJSONArray("warnings");
        if (wa != null) {
            for (int i = 0; i < wa.length(); ++i) r.warnings.add(wa.getString(i));
        }

        JSONArray da = root.optJSONArray("diagnostics");
        if (da != null) {
            for (int i = 0; i < da.length(); ++i) r.diagnostics.add(da.getString(i));
        }

        JSONArray sa = root.optJSONArray("timeline_segments");
        if (sa != null) {
            for (int i = 0; i < sa.length(); ++i) {
                JSONObject so = sa.getJSONObject(i);
                TimelineSeg s = new TimelineSeg();
                s.tStart = so.optDouble("t_start", 0.0);
                s.tEnd = so.optDouble("t_end", 0.0);
                s.rms = so.optDouble("rms", 0.0);
                s.f0Median = optNan(so, "f0_median");
                s.hnrMedian = optNan(so, "hnr_median");
                s.f1 = optNan(so, "f1");
                s.f2 = optNan(so, "f2");
                s.f3 = optNan(so, "f3");
                s.f4 = optNan(so, "f4");
                s.localFemalePct = optNan(so, "local_female_pct");
                r.segments.add(s);
            }
        }

        if (reuseArraysFrom != null
                && reuseArraysFrom.voicedFramesTotal == r.voicedFramesTotal
                && reuseArraysFrom.pitchT.length > 0) {
            r.pitchT = reuseArraysFrom.pitchT;
            r.pitchF0 = reuseArraysFrom.pitchF0;
            r.pitchRms = reuseArraysFrom.pitchRms;
            r.vowelF1 = reuseArraysFrom.vowelF1;
            r.vowelF2 = reuseArraysFrom.vowelF2;
            r.modalF0Values = reuseArraysFrom.modalF0Values;
            return r;
        }

        JSONArray pc = root.optJSONArray("pitch_curve");
        if (pc != null) {
            int n = pc.length();
            r.pitchT = new float[n];
            r.pitchF0 = new float[n];
            r.pitchRms = new float[n];
            for (int i = 0; i < n; ++i) {
                JSONArray row = pc.getJSONArray(i);
                r.pitchT[i] = (float) row.optDouble(0, 0.0);
                r.pitchF0[i] = row.isNull(1) ? Float.NaN : (float) row.optDouble(1, 0.0);
                r.pitchRms[i] = (float) row.optDouble(2, 0.0);
            }
        }

        JSONArray vp = root.optJSONArray("vowel_points");
        if (vp != null) {
            int n = vp.length();
            r.vowelF1 = new float[n];
            r.vowelF2 = new float[n];
            for (int i = 0; i < n; ++i) {
                JSONArray row = vp.getJSONArray(i);
                r.vowelF1[i] = (float) row.optDouble(0, 0.0);
                r.vowelF2[i] = (float) row.optDouble(1, 0.0);
            }
        }

        JSONArray mf = root.optJSONArray("modal_f0_values");
        if (mf != null) {
            int n = mf.length();
            r.modalF0Values = new float[n];
            for (int i = 0; i < n; ++i) {
                r.modalF0Values[i] = (float) mf.optDouble(i, 0.0);
            }
        }
        return r;
    }

    /** 0 = female, 1 = male, 2 = nonbinary (mirrors get_effective_profile_mode in vga_ui_core.h) */
    public int getEffectiveProfileMode(String identity) {
        if ("female".equals(identity)) return 0;
        if ("male".equals(identity)) return 1;
        if ("nonbinary".equals(identity)) return 2;
        if (malePct >= 55.0) return 1;
        if (femalePct >= 55.0) return 0;
        return 2;
    }
}
