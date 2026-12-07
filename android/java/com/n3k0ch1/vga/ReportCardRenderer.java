package com.n3k0ch1.vga;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.RadialGradient;
import android.graphics.RectF;
import android.graphics.Shader;
import android.text.StaticLayout;
import android.text.TextPaint;
import android.text.TextUtils;

import java.io.ByteArrayOutputStream;
import java.util.Locale;

import static com.n3k0ch1.vga.ChartViews.drawContrastNeedle;
import static com.n3k0ch1.vga.ChartViews.ellipsizeText;
import static com.n3k0ch1.vga.ChartViews.fillPaint;
import static com.n3k0ch1.vga.ChartViews.strokePaint;
import static com.n3k0ch1.vga.ChartViews.textPaint;
import static com.n3k0ch1.vga.UiWidgets.fmtHzOpt;

public final class ReportCardRenderer {
    public static final int REPORT_W = 1400;
    public static final int REPORT_H = 1540;

    private ReportCardRenderer() {}

    private static void roundRect(Canvas c, float x, float y, float w, float h, float r, int bg, int border, float bw) {
        RectF rf = new RectF(x, y, x + w, y + h);
        c.drawRoundRect(rf, r, r, fillPaint(bg));
        if (bw > 0f && border != 0) {
            c.drawRoundRect(rf, r, r, strokePaint(border, bw));
        }
    }

    public static byte[] renderPng(AnalysisResult res, boolean darkMode, String identity,
                                   String lang, String[] ui, String dateStr) {
        ThemePalette pal = ThemePalette.forBitmap1x(darkMode);
        Bitmap bmp = Bitmap.createBitmap(REPORT_W, REPORT_H, Bitmap.Config.ARGB_8888);
        try {
            Canvas c = new Canvas(bmp);
            c.drawColor(pal.winBg);
            {
                Paint auP = new Paint(Paint.ANTI_ALIAS_FLAG);
                auP.setStyle(Paint.Style.FILL);
                int aLR = pal.dark ? 28 : 26;
                auP.setShader(new RadialGradient(REPORT_W * 0.16f, 180f, 520f,
                    new int[]{ ThemePalette.withAlpha(pal.femaleGlow, aLR), 0x00000000 }, null, Shader.TileMode.CLAMP));
                c.drawRect(0f, 0f, REPORT_W, REPORT_H, auP);
                auP.setShader(new RadialGradient(REPORT_W * 0.84f, 180f, 520f,
                    new int[]{ ThemePalette.withAlpha(pal.maleGlow, aLR), 0x00000000 }, null, Shader.TileMode.CLAMP));
                c.drawRect(0f, 0f, REPORT_W, REPORT_H, auP);
            }

            float mx = 32f, mw = REPORT_W - 64f, y = 22f;

            // 1. Header Strip
            ChartViews.drawRadianceCardFrame(c, mx, y, mw, 74f, 14f, pal.headerBg, pal.cardBorder, pal, 0.55f);
            VgaIcons.drawAppBadge(c, mx + 14f, y + 13f, 48f);
            Paint titleP = textPaint(pal.text, 19f, true, Paint.Align.LEFT);
            c.drawText(ellipsizeText(ui[NativeBridge.U_APP_TITLE], titleP, mw * 0.45f), mx + 74f, y + 32f, titleP);
            Paint subP = textPaint(pal.muted, 13f, false, Paint.Align.LEFT);
            String fnSafe = (res.filename != null && !res.filename.isEmpty()) ? res.filename : "audio";
            String verStr = NativeBridge.nativeGetVersion();
            String goalPart = "";
            if ("female".equals(identity)) goalPart = "  ·  " + UiStrings.voiceGoalLabel(lang) + ": " + UiStrings.identityFemaleShort(lang);
            else if ("male".equals(identity)) goalPart = "  ·  " + UiStrings.voiceGoalLabel(lang) + ": " + UiStrings.identityMaleShort(lang);
            else if ("nonbinary".equals(identity)) goalPart = "  ·  " + UiStrings.voiceGoalLabel(lang) + ": " + UiStrings.identityNonbinaryShort(lang);
            String sub = ellipsizeText(verStr + "  ·  " + fnSafe + goalPart, subP, mw * 0.48f);
            c.drawText(sub, mx + 74f, y + 55f, subP);

            Paint dbP = textPaint(pal.mint, 14f, true, Paint.Align.RIGHT);
            String dbadge = ellipsizeText(ui[NativeBridge.U_RPT_DATE] + ": " + ((dateStr != null && !dateStr.isEmpty()) ? dateStr : "--"), dbP, mw * 0.42f);
            c.drawText(dbadge, mx + mw - 18f, y + 32f, dbP);
            Paint mrP = textPaint(pal.muted, 13f, false, Paint.Align.RIGHT);
            String metaR = ellipsizeText(String.format(Locale.US, "%.1fs (%s %.1fs)  |  %d Hz  |  SNR %.1f dB",
                res.analyzedDurationS, ui[NativeBridge.U_VOICED_WORD], res.voicedDurationS, res.origSampleRate, res.snrDb), mrP, mw * 0.44f);
            c.drawText(metaR, mx + mw - 18f, y + 55f, mrP);
            y += 86f;

            // 2. Verdict Hero Card
            float vh = 136f;
            ChartViews.drawRadianceCardFrame(c, mx, y, mw, vh, 14f, pal.cardBg, pal.cardBorder, pal, 1.15f);
            Paint gradP = fillPaint(pal.female);
            int midL = ThemePalette.blend(pal.female, pal.overlap, 0.45f);
            int midR = ThemePalette.blend(pal.male, pal.overlap, 0.45f);
            gradP.setShader(new LinearGradient(mx + 12f, 0, mx + mw - 12f, 0,
                new int[]{pal.female, midL, midR, pal.male}, new float[]{0f, 0.42f, 0.58f, 1f}, Shader.TileMode.CLAMP));
            c.drawRoundRect(new RectF(mx + 12f, y + 1f, mx + mw - 12f, y + 4f), 2f, 2f, gradP);

            Paint flP = textPaint(pal.muted, 11.5f, false, Paint.Align.LEFT);
            Paint mlP = textPaint(pal.muted, 11.5f, false, Paint.Align.RIGHT);
            c.drawText(String.format(Locale.US, "%.1f%%", res.femalePct), mx + 24f, y + 48f,
                textPaint(pal.female, 32f, true, Paint.Align.LEFT));
            c.drawText(ellipsizeText(ui[NativeBridge.U_FEMALE_LIKELIHOOD], flP, 215f), mx + 24f, y + 68f, flP);
            c.drawText(String.format(Locale.US, "%.1f%%", res.malePct), mx + mw - 24f, y + 48f,
                textPaint(pal.male, 32f, true, Paint.Align.RIGHT));
            c.drawText(ellipsizeText(ui[NativeBridge.U_MALE_LIKELIHOOD], mlP, 215f), mx + mw - 24f, y + 68f, mlP);

            int vc = (res.femalePct >= 60.0) ? pal.female : ((res.malePct >= 60.0) ? pal.male : pal.overlap);
            int vbg = (res.femalePct >= 60.0) ? pal.femaleBg : ((res.malePct >= 60.0) ? pal.maleBg : pal.overlapBg);
            Paint vp = textPaint(vc, 12.5f, true, Paint.Align.CENTER);
            Paint cp = textPaint(pal.muted, 13.5f, false, Paint.Align.LEFT);
            String vTxt = ellipsizeText(res.verdict != null ? res.verdict : "", vp, 280f);
            String confStr = ellipsizeText("·  " + (res.confidenceLabel != null ? res.confidenceLabel : ""), cp, 240f);
            float pw = Math.max(136f, vp.measureText(vTxt) + 32f);
            float cw = cp.measureText(confStr);
            float px0 = mx + mw * 0.5f - (pw + 10f + cw) * 0.5f;
            roundRect(c, px0, y + 18f, pw, 26f, 13f, vbg, vc, 1f);
            c.drawText(vTxt, px0 + pw * 0.5f, y + 35.5f, vp);
            c.drawText(confStr, px0 + pw + 10f, y + 35.5f, cp);

            String vtlPart = Double.isNaN(res.vtlCm) ? ui[NativeBridge.U_NA] : String.format(Locale.US, "%.2f cm", res.vtlCm);
            Paint smP = textPaint(pal.muted, 12f, false, Paint.Align.CENTER);
            String subMeta = ellipsizeText(String.format(Locale.US, "F0 %.1f Hz (%s)  |  VTL %s  |  SNR %.1f dB",
                res.f0Median, res.f0Note, vtlPart, res.snrDb), smP, mw - 440f);
            c.drawText(subMeta, mx + mw * 0.5f, y + 64f, smP);

            float bx = mx + 24f, bw = mw - 48f, by = y + 84f, bh = 16f;
            c.drawRoundRect(new RectF(bx, by, bx + bw, by + bh), 8f, 8f, gradP);
            c.drawLine(bx + bw * 0.5f, by - 2f, bx + bw * 0.5f, by + bh + 2f, strokePaint(pal.muted, 1f));
            float t = (float) Math.max(0.005, Math.min(0.995, (100.0 - res.femalePct) / 100.0));
            float nx = bx + t * bw;
            drawContrastNeedle(c, nx, by - 4f, by + bh + 4f, 4f, 3f, 1f, pal);
            c.drawText(ui[NativeBridge.U_GAUGE_L], bx, by + 32f, textPaint(pal.female, 11.5f, false, Paint.Align.LEFT));
            c.drawText(ui[NativeBridge.U_GAUGE_M], bx + bw * 0.5f, by + 32f, textPaint(pal.muted, 11.5f, false, Paint.Align.CENTER));
            c.drawText(ui[NativeBridge.U_GAUGE_R], bx + bw, by + 32f, textPaint(pal.male, 11.5f, false, Paint.Align.RIGHT));
            y += vh + 12f;

            // 3. Overview Row: Summary + 5-Pillar Bars (Left) & Radar (Right)
            float rw = 340f, lw = mw - rw - 14f;
            String begSum = res.beginnerSummary != null ? res.beginnerSummary : "";
            TextPaint tp = new TextPaint(Paint.ANTI_ALIAS_FLAG);
            tp.setColor(pal.text);
            tp.setTextSize(11.3f);
            StaticLayout sl = StaticLayout.Builder.obtain(
                begSum, 0, begSum.length(), tp, (int) (lw - 32f)
            ).setLineSpacing(1.5f, 1.0f).setMaxLines(7).setEllipsize(TextUtils.TruncateAt.END).setEllipsizedWidth((int) (lw - 32f)).build();
            float sumH = Math.max(116f, Math.min(146f, sl.getHeight() + 40f));
            float ovH = Math.max(304f, sumH + 10f + 160f);

            ChartViews.drawRadar(c, mx + mw - rw, y, rw, ovH, pal, res, identity, ui, true);

            roundRect(c, mx, y, lw, sumH, 14f, pal.sumBg, pal.sumBorder, 1f);
            c.drawText(ui[NativeBridge.U_SUMMARY_TITLE], mx + 16f, y + 22f, textPaint(pal.text, 13.5f, true, Paint.Align.LEFT));
            c.save();
            c.translate(mx + 16f, y + 29f);
            sl.draw(c);
            c.restore();

            float pilY = y + sumH + 10f, pilH = ovH - sumH - 10f;
            float rowStep = Math.max(26f, (pilH - 16f) / 5f);
            roundRect(c, mx, pilY, lw, pilH, 14f, pal.cardBg, pal.cardBorder, 1f);
            int prof = res.getEffectiveProfileMode(identity);
            Paint nameP = textPaint(pal.text, 12.5f, true, Paint.Align.LEFT);
            Paint measP = textPaint(pal.muted, 11.5f, false, Paint.Align.LEFT);
            Paint gBar = fillPaint(pal.female);
            for (int i = 0; i < 5 && i < res.pillars.size(); ++i) {
                AnalysisResult.Pillar p = res.pillars.get(i);
                float ry = pilY + 8f + i * rowStep;
                c.drawText(ellipsizeText(p.shortName, nameP, 180f), mx + 16f, ry + 14f, nameP);
                c.drawText(ellipsizeText(p.measuredSummary, measP, lw - 552f), mx + 206f, ry + 14f, measP);

                float mbx = mx + lw - 332f, mbw = 172f;
                if (p.hasScore()) {
                    gBar.setShader(new LinearGradient(mbx, 0, mbx + mbw, 0,
                        new int[]{pal.female, midL, midR, pal.male}, new float[]{0f, 0.42f, 0.58f, 1f}, Shader.TileMode.CLAMP));
                    c.drawRoundRect(new RectF(mbx, ry + 6f, mbx + mbw, ry + 14f), 4f, 4f, gBar);
                    float pt = (float) Math.max(0.02, Math.min(0.98, (100.0 - p.scoreFemalePct) / 100.0));
                    float tx = mbx + pt * mbw;
                    drawContrastNeedle(c, tx, ry + 4f, ry + 16f, 3f, 2f, 1f, pal);
                } else {
                    roundRect(c, mbx, ry + 6f, mbw, 8f, 4f, pal.chartBg, pal.cardBorder, 1f);
                }
                String pstr;
                if (!p.hasScore()) pstr = ui[NativeBridge.U_NA];
                else if (prof == 1) pstr = String.format(Locale.US, "%.0f%% %s", 100.0 - p.scoreFemalePct, ui[NativeBridge.U_MALE_W]);
                else if (prof == 2) pstr = String.format(Locale.US, "%.0f%% %s", Math.max(0.0, 100.0 - Math.abs(p.scoreFemalePct - 50.0) * 2.0), ui[NativeBridge.U_NEUTRAL_W]);
                else pstr = String.format(Locale.US, "%.0f%% %s", p.scoreFemalePct, ui[NativeBridge.U_FEMALE_W]);
                int tc = !p.hasScore() ? pal.muted : (p.scoreFemalePct >= 62.0 ? pal.female : (p.scoreFemalePct <= 38.0 ? pal.male : pal.purpleTxt));
                Paint pp = textPaint(tc, 11.5f, true, Paint.Align.RIGHT);
                c.drawText(ellipsizeText(pstr, pp, 140f), mx + lw - 14f, ry + 14f, pp);
            }
            y += ovH + 12f;

            // 4. Pitch Graphics Row
            float ptW = 720f, phW = mw - ptW - 14f, row4H = 328f;
            ChartViews.drawPitchTimeline(c, mx, y, ptW, row4H, pal, res, ui, -1f, -1f, -1.0, false, lang);
            ChartViews.drawPitchHistogram(c, mx + ptW + 14f, y, phW, row4H, pal, res, ui, -1f, -1f, lang);
            y += row4H + 12f;

            // 5. Resonance Row
            float vw = (mw - 14f) * 0.5f, row5H = 402f;
            ChartViews.drawVowelSpace(c, mx, y, vw, row5H, pal, res, ui, -1f, -1f, lang);
            ChartViews.drawVtlLadder(c, mx + vw + 14f, y, mw - vw - 14f, row5H, pal, res, ui, -1f, -1f);
            y += row5H + 12f;

            // 6. 4-Card Summary Acoustic Metrics Strip & Footer
            float gap = 16f, mcw = (mw - 3f * gap) / 4f, mch = 148f;
            String naS = ui[NativeBridge.U_NA];
            String hnrS = (Double.isNaN(res.hnrMedianDb) || res.hnrMedianDb <= -90.0)
                ? naS : String.format(Locale.US, "%.1f dB", res.hnrMedianDb);
            String[] titles = {
                ui[NativeBridge.U_AX_PITCH], ui[NativeBridge.U_AX_VTL],
                ui[NativeBridge.U_AX_SOFT], ui[NativeBridge.U_DET_SEC1].replaceFirst("^1\\.\\s+", "")
            };
            String[][] lines = {
                {
                    String.format(Locale.US, "%s: %.1f Hz (%s)", ui[NativeBridge.U_YOUR_MEDIAN], res.f0Median, res.f0Note),
                    String.format(Locale.US, "Ø / SD: %.1f Hz / ±%.1f Hz", res.f0Mean, res.f0StdHz),
                    String.format(Locale.US, "P10–P90: %.0f–%.0f Hz", res.f0P10, res.f0P90),
                    String.format(Locale.US, "P25–P75: %.1f–%.1f Hz", res.f0P25, res.f0P75)
                },
                {
                    "F1 / F2: " + fmtHzOpt(res.f1Median, naS) + " / " + fmtHzOpt(res.f2Median, naS),
                    "F3 / F4: " + fmtHzOpt(res.f3Median, naS) + " / " + fmtHzOpt(res.f4Median, naS),
                    "VTL / ΔF: " + (Double.isNaN(res.vtlCm) ? naS : String.format(Locale.US, "%.2f cm", res.vtlCm))
                        + " | " + fmtHzOpt(res.deltaFHz, naS),
                    UiStrings.detVowelFrames(lang) + ": " + res.cleanVowelFrames
                },
                {
                    "H1–H2: " + (Double.isNaN(res.h1H2MedianDb) ? naS : String.format(Locale.US, "%+.2f dB", res.h1H2MedianDb)),
                    "HNR: " + hnrS,
                    ui[NativeBridge.U_AX_SIB] + ": " + fmtHzOpt(res.sibilantCogHz, naS) + " (" + res.sibilantFrames + ")",
                    String.format(Locale.US, "%s: %.2f%% / %.1f%%", UiStrings.metricJitterFry(lang), res.jitterLocalPct, res.vocalFryPct)
                },
                {
                    String.format(Locale.US, "%s / %s · %d Hz", res.formatName, res.codec, res.origSampleRate),
                    String.format(Locale.US, "%s: %.2fs (%s %.2fs)", UiStrings.detDuration(lang),
                        res.analyzedDurationS, ui[NativeBridge.U_VOICED_WORD], res.voicedDurationS),
                    String.format(Locale.US, "SNR / BW: %.1f dB | ~%d Hz", res.snrDb, res.effectiveBandwidthHz),
                    String.format(Locale.US, "Peak / RMS: %.1f / %.1f dBFS", res.origPeakDbfs, res.origRmsDbfs)
                }
            };

            Paint mTitleP = textPaint(pal.text, 13.5f, true, Paint.Align.LEFT);
            Paint mLine1P = textPaint(pal.text, 12f, false, Paint.Align.LEFT);
            Paint mLineP = textPaint(pal.muted, 11.5f, false, Paint.Align.LEFT);
            final int[] accRep = { pal.female, pal.primaryBg, pal.mint, pal.male };
            for (int i = 0; i < 4; ++i) {
                float cx = mx + i * (mcw + gap);
                roundRect(c, cx, y, mcw, mch, 12f, pal.cardBg, pal.cardBorder, 1f);
                c.drawRoundRect(new RectF(cx + 14f, y + 1f, cx + mcw - 14f, y + 4f), 2f, 2f, fillPaint(accRep[i]));
                c.drawText(ellipsizeText(titles[i], mTitleP, mcw - 28f), cx + 14f, y + 26f, mTitleP);
                c.drawLine(cx + 14f, y + 36f, cx + mcw - 14f, y + 36f, strokePaint(pal.cardBorder, 1f));
                for (int r = 0; r < 4; ++r) {
                    Paint p = (r == 0) ? mLine1P : mLineP;
                    c.drawText(ellipsizeText(lines[i][r], p, mcw - 28f), cx + 14f, y + 58f + r * 22f, p);
                }
            }
            y += 162f;

            c.drawText(ui[NativeBridge.U_RPT_FOOTER], mx + 6f, y + 14f, textPaint(pal.muted, 12f, false, Paint.Align.LEFT));
            c.drawText(dbadge, mx + mw - 6f, y + 14f, textPaint(pal.muted, 12f, false, Paint.Align.RIGHT));

            try {
                int[] px = new int[REPORT_W * REPORT_H];
                bmp.getPixels(px, 0, REPORT_W, 0, 0, REPORT_W, REPORT_H);
                byte[] png = NativeBridge.nativeEncodePngArgb(px, REPORT_W, REPORT_H);
                if (png != null && png.length > 0) {
                    return png;
                }
            } catch (Throwable ignored) {}
            ByteArrayOutputStream bos = new ByteArrayOutputStream(262144);
            bmp.compress(Bitmap.CompressFormat.PNG, 100, bos);
            return bos.toByteArray();
        } finally {
            bmp.recycle();
        }
    }
}
