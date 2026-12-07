package com.n3k0ch1.vga;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.DashPathEffect;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RadialGradient;
import android.graphics.RectF;
import android.graphics.Shader;
import android.graphics.Typeface;
import android.view.MotionEvent;
import android.view.View;

import java.util.Locale;

public final class ChartViews {
    static String hzToNote(double hz) {
        if (hz <= 16.0) return "--";
        final String[] notes = {"C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"};
        int midi = (int) Math.round(69.0 + 12.0 * (Math.log(hz / 440.0) / Math.log(2.0)));
        int ni = ((midi % 12) + 12) % 12;
        int oct = (midi / 12) - 1;
        return notes[ni] + oct;
    }

    static float clamp(float v, float lo, float hi) {
        return Math.max(lo, Math.min(hi, v));
    }

    static String ellipsizeText(String s, Paint p, float maxW) {
        if (s == null) return "";
        if (maxW <= 8f || p.measureText(s) <= maxW) return s;
        String ell = "…";
        int end = s.length();
        while (end > 1 && p.measureText(s.substring(0, end) + ell) > maxW) {
            end--;
            if (end > 1 && Character.isHighSurrogate(s.charAt(end - 1))) end--;
        }
        return s.substring(0, end) + ell;
    }

    private static float clampCenterTextX(float cx, String txt, Paint p, float minX, float maxX) {
        float hw = p.measureText(txt) * 0.5f;
        if (minX + hw >= maxX - hw) return (minX + maxX) * 0.5f;
        return clamp(cx, minX + hw, maxX - hw);
    }

    static Paint fillPaint(int col) {
        Paint p = new Paint(Paint.ANTI_ALIAS_FLAG);
        p.setStyle(Paint.Style.FILL);
        p.setColor(col);
        return p;
    }

    static Paint strokePaint(int col, float wPx) {
        Paint p = new Paint(Paint.ANTI_ALIAS_FLAG);
        p.setStyle(Paint.Style.STROKE);
        p.setColor(col);
        p.setStrokeWidth(wPx);
        p.setStrokeCap(Paint.Cap.ROUND);
        p.setStrokeJoin(Paint.Join.ROUND);
        return p;
    }

    static Paint textPaint(int col, float px, boolean bold, Paint.Align align) {
        Paint p = new Paint(Paint.ANTI_ALIAS_FLAG);
        p.setColor(col);
        p.setTextSize(px);
        p.setTypeface(bold ? Typeface.DEFAULT_BOLD : Typeface.DEFAULT);
        p.setTextAlign(align);
        return p;
    }

    public static void drawCardFrame(Canvas c, float x, float y, float w, float h, float r, int bg, int border) {
        RectF rf = new RectF(x, y, x + w, y + h);
        c.drawRoundRect(rf, r, r, fillPaint(bg));
        c.drawRoundRect(rf, r, r, strokePaint(border, Math.max(1f, r * 0.1f)));
    }

    public static void drawRadianceCardFrame(Canvas c, float x, float y, float w, float h, float r,
                                             int bg, int border, ThemePalette pal, float strength) {
        RectF rf = new RectF(x, y, x + w, y + h);
        int topC = pal.dark ? ThemePalette.blend(bg, 0xFFFFFFFF, 0.045f) : bg;
        int botC = pal.dark ? ThemePalette.blend(bg, 0xFF06080F, 0.18f) : ThemePalette.blend(bg, pal.winBg, 0.22f);
        Paint fp = new Paint(Paint.ANTI_ALIAS_FLAG);
        fp.setStyle(Paint.Style.FILL);
        fp.setShader(new LinearGradient(x, y, x, y + h, topC, botC, Shader.TileMode.CLAMP));
        c.drawRoundRect(rf, r, r, fp);

        if (strength > 0.01f && w > 24f && h > 20f) {
            float sw = Math.max(1f, r * 0.08f);
            RectF inner = new RectF(x + sw, y + sw, x + w - sw, y + h - sw);
            float ir = Math.max(0f, r - sw);
            float gradR = Math.max(w * 0.56f, 150f * pal.density);
            float offX = Math.min(w * 0.22f, 92f * pal.density);
            float offY = Math.min(h * 0.30f, 42f * pal.density);
            int aLR = Math.max(0, Math.min(255, Math.round((pal.dark ? 44f : 38f) * strength)));
            int aMid = Math.max(0, Math.min(255, Math.round((pal.dark ? 22f : 20f) * strength)));
            Paint gp = new Paint(Paint.ANTI_ALIAS_FLAG);
            gp.setStyle(Paint.Style.FILL);
            gp.setShader(new RadialGradient(x + offX, y + offY, gradR,
                new int[]{ ThemePalette.withAlpha(pal.femaleGlow, aLR), 0x00000000 }, null, Shader.TileMode.CLAMP));
            c.drawRoundRect(inner, ir, ir, gp);
            gp.setShader(new RadialGradient(x + w - offX, y + offY, gradR,
                new int[]{ ThemePalette.withAlpha(pal.maleGlow, aLR), 0x00000000 }, null, Shader.TileMode.CLAMP));
            c.drawRoundRect(inner, ir, ir, gp);
            gp.setShader(new RadialGradient(x + w * 0.5f, y + h - 8f * pal.density, gradR * 0.8f,
                new int[]{ ThemePalette.withAlpha(pal.irisGlow, aMid), 0x00000000 }, null, Shader.TileMode.CLAMP));
            c.drawRoundRect(inner, ir, ir, gp);

            float sheenH = Math.max(10f * pal.density, Math.min(h * 0.30f, 24f * pal.density));
            gp.setShader(new LinearGradient(x, y + sw, x, y + sw + sheenH,
                ThemePalette.withAlpha(0xFFFFFFFF, pal.dark ? 14 : 108), 0x00FFFFFF, Shader.TileMode.CLAMP));
            c.drawRoundRect(inner, ir, ir, gp);
        }
        float swB = Math.max(1f, r * 0.09f);
        c.drawRoundRect(rf, r, r, strokePaint(border, swB));
        float sx0 = x + Math.max(r * 0.68f, swB + 2f * pal.density);
        float sx1 = x + w - Math.max(r * 0.68f, swB + 2f * pal.density);
        if (sx1 > sx0 + 8f * pal.density) {
            int specPeak = ThemePalette.withAlpha(0xFFFFFFFF, pal.dark ? 68 : 220);
            Paint sp = strokePaint(specPeak, Math.max(1f, 1.2f * pal.density));
            sp.setShader(new LinearGradient(sx0, 0f, sx1, 0f,
                new int[]{ 0x00FFFFFF, specPeak, specPeak, 0x00FFFFFF },
                new float[]{ 0f, 0.22f, 0.78f, 1f }, Shader.TileMode.CLAMP));
            float sy = y + swB + 0.65f * pal.density;
            c.drawLine(sx0, sy, sx1, sy, sp);
        }
    }

    static void drawContrastNeedle(Canvas c, float cx, float top, float bottom, float halfW, float rad, float s, ThemePalette pal) {
        float haloPad = 1.2f * s;
        int haloCol = pal.dark ? Color.argb(180, 8, 10, 18) : Color.WHITE;
        c.drawRoundRect(new RectF(cx - halfW - haloPad, top - 0.9f * s, cx + halfW + haloPad, bottom + 0.9f * s),
            rad + haloPad, rad + haloPad, fillPaint(haloCol));
        c.drawRoundRect(new RectF(cx - halfW, top, cx + halfW, bottom),
            rad, rad, fillPaint(pal.needle));
    }

    private static void drawTooltip(Canvas c, float ax, float ay, float cw, float ch, float s,
                                    String l1, String l2, ThemePalette pal) {
        Paint p1 = textPaint(pal.text, 12f * s, true, Paint.Align.LEFT);
        Paint p2 = textPaint(pal.mint, 10.8f * s, true, Paint.Align.LEFT);
        float w1 = p1.measureText(l1);
        float w2 = (l2 != null && !l2.isEmpty()) ? p2.measureText(l2) : 0f;
        float bw = Math.max(154f * s, Math.max(w1, w2) + 24f * s);
        float bh = (l2 != null && !l2.isEmpty()) ? 45f * s : 28f * s;
        float bx = ax - bw * 0.5f;
        if (bx + bw > cw - 8f * s) bx = cw - bw - 8f * s;
        if (bx < 8f * s) bx = 8f * s;
        float aboveY = ay - bh - 28f * s;
        float by = (aboveY >= 6f * s)
            ? aboveY
            : clamp(ay + 24f * s, 6f * s, Math.max(6f * s, ch - bh - 6f * s));
        RectF shadowRf = new RectF(bx - 1f * s, by + 2.5f * s, bx + bw + 1f * s, by + bh + 3.5f * s);
        c.drawRoundRect(shadowRf, 9.5f * s, 9.5f * s, fillPaint(Color.argb(pal.dark ? 120 : 48, 0, 0, 0)));
        RectF cardRf = new RectF(bx, by, bx + bw, by + bh);
        c.drawRoundRect(cardRf, 9f * s, 9f * s, fillPaint(ThemePalette.withAlpha(pal.cardBg, 246)));
        c.drawRoundRect(cardRf, 9f * s, 9f * s, strokePaint(pal.mint, 1.4f * s));
        c.drawText(l1, bx + 12f * s, by + 17.5f * s, p1);
        if (l2 != null && !l2.isEmpty()) {
            c.drawText(l2, bx + 12f * s, by + 34.5f * s, p2);
        }
    }


    // -----------------------------------------------------------------------
    // 2. Smooth F->M Gradient Gauge Bar (Hero & Pillars)
    // -----------------------------------------------------------------------
    public static final class GaugeBarView extends View {
        private ThemePalette pal;
        private double pctFemale;
        private boolean hasValue = true;
        private boolean heroMode;
        private String lblL = "", lblM = "", lblR = "";

        public GaugeBarView(Context ctx, ThemePalette pal, double pctFemale, boolean hasValue,
                            boolean heroMode, String lblL, String lblM, String lblR) {
            super(ctx);
            this.pal = pal;
            this.pctFemale = pctFemale;
            this.hasValue = hasValue;
            this.heroMode = heroMode;
            this.lblL = lblL != null ? lblL : "";
            this.lblM = lblM != null ? lblM : "";
            this.lblR = lblR != null ? lblR : "";
        }

        public void update(double pctFemale, boolean hasValue) {
            this.pctFemale = pctFemale;
            this.hasValue = hasValue;
            invalidate();
        }

        @Override
        protected void onMeasure(int wSpec, int hSpec) {
            int h = heroMode ? pal.sdp(42) : pal.dp(20);
            setMeasuredDimension(resolveSize(pal.dp(320), wSpec), resolveSize(h, hSpec));
        }

        @Override
        protected void onDraw(Canvas c) {
            float w = getWidth(), s = pal.density;
            float barH = heroMode ? 14f * s : 9f * s;
            float barY = heroMode ? 4f * s : (getHeight() - barH) * 0.5f;
            float padX = 4f * s;
            float barW = Math.max(20f, w - 2f * padX);
            float rad = barH * 0.5f;

            if (!hasValue) {
                drawCardFrame(c, padX, barY, barW, barH, rad, pal.chartBg, pal.cardBorder);
                return;
            }

            int midL = ThemePalette.blend(pal.female, pal.overlap, 0.45f);
            int midR = ThemePalette.blend(pal.male, pal.overlap, 0.45f);
            Paint gp = fillPaint(pal.female);
            gp.setShader(new LinearGradient(
                padX, 0, padX + barW, 0,
                new int[]{ pal.female, midL, midR, pal.male },
                new float[]{ 0f, 0.42f, 0.58f, 1f },
                Shader.TileMode.CLAMP
            ));
            c.drawRoundRect(new RectF(padX, barY, padX + barW, barY + barH), rad, rad, gp);

            float cx = padX + barW * 0.5f;
            c.drawLine(cx, barY - 2f * s, cx, barY + barH + 2f * s, strokePaint(pal.muted, 1.2f * s));

            float t = clamp((float) ((100.0 - pctFemale) / 100.0), 0.01f, 0.99f);
            float nx = padX + t * barW;
            if (heroMode) {
                int thumbAcc = (pctFemale >= 58.0) ? pal.female : ((pctFemale <= 42.0) ? pal.male : pal.irisGlow);
                Paint hGlow = new Paint(Paint.ANTI_ALIAS_FLAG);
                hGlow.setStyle(Paint.Style.FILL);
                hGlow.setShader(new RadialGradient(nx, barY + barH * 0.5f, 18f * s,
                    new int[]{ ThemePalette.withAlpha(thumbAcc, 76), 0x00000000 }, null, Shader.TileMode.CLAMP));
                c.drawCircle(nx, barY + barH * 0.5f, 18f * s, hGlow);
                RectF outerT = new RectF(nx - 5.5f * s, barY - 4.5f * s, nx + 5.5f * s, barY + barH + 4.5f * s);
                c.drawRoundRect(outerT, 5.5f * s, 5.5f * s, fillPaint(pal.cardBg));
                c.drawRoundRect(outerT, 5.5f * s, 5.5f * s, strokePaint(thumbAcc, 2.0f * s));
                c.drawRoundRect(new RectF(nx - 1.8f * s, barY - 1f * s, nx + 1.8f * s, barY + barH + 1f * s),
                    1.8f * s, 1.8f * s, fillPaint(pal.needle));
            } else {
                float halfW = 2.8f * s;
                drawContrastNeedle(c, nx, barY - 3.5f * s, barY + barH + 3.5f * s, halfW, halfW * 0.8f, s, pal);
            }

            if (heroMode) {
                float ly = barY + barH + 15f * s * pal.layoutScale;
                float ts = pal.pxSp(10.5f);
                Paint pL = textPaint(pal.female, ts, false, Paint.Align.LEFT);
                Paint pM = textPaint(pal.muted, ts, false, Paint.Align.CENTER);
                Paint pR = textPaint(pal.male, ts, false, Paint.Align.RIGHT);
                String tL = lblL, tM = lblM, tR = lblR;
                if (pL.measureText(tL) + pM.measureText(tM) + pR.measureText(tR) > barW * 0.90f) {
                    tL = "100% F";
                    tM = "50%";
                    tR = "100% M";
                }
                c.drawText(tL, padX, ly, pL);
                c.drawText(tM, padX + barW * 0.5f, ly, pM);
                c.drawText(tR, padX + barW, ly, pR);
            }
        }
    }

    // -----------------------------------------------------------------------
    // 3. Identity-Aware 5-Pillar Pentagon Radar Chart
    // -----------------------------------------------------------------------
    public static final class RadarProfileView extends View {
        private ThemePalette pal;
        private AnalysisResult res;
        private String identity;
        private String[] ui;

        public RadarProfileView(Context ctx, ThemePalette pal, AnalysisResult res, String identity, String[] ui) {
            super(ctx);
            this.pal = pal;
            this.res = res;
            this.identity = identity;
            this.ui = ui;
        }

        @Override
        protected void onMeasure(int wSpec, int hSpec) {
            setMeasuredDimension(resolveSize(pal.dp(320), wSpec), resolveSize(pal.sdp(264), hSpec));
        }

        @Override
        protected void onDraw(Canvas c) {
            drawRadar(c, 0f, 0f, getWidth(), getHeight(), pal, res, identity, ui, true);
        }
    }

    public static void drawRadar(Canvas c, float x, float y, float w, float h, ThemePalette pal,
                                 AnalysisResult res, String identity, String[] ui, boolean drawCard) {
        if (res == null || ui == null || ui.length < NativeBridge.U_KEY_COUNT) return;
        float s = pal.density;
        float fs = Math.min(1.22f, pal.fontScale);
        if (drawCard) drawRadianceCardFrame(c, x, y, w, h, 14f * s, pal.cardBg, pal.cardBorder, pal, 0.72f);

        int mode = res.getEffectiveProfileMode(identity);
        int polyCol = (mode == 1) ? pal.male
            : ((mode == 2) ? (pal.dark ? 0xFF8B5CF6 : 0xFF7C3AED) : pal.female);

        Paint titleP = textPaint(pal.text, 13.5f * s * fs, true, Paint.Align.CENTER);
        c.drawText(ellipsizeText(ui[NativeBridge.U_RADAR_TITLE], titleP, w - 20f * s),
            x + w * 0.5f, y + 22f * s, titleP);
        String sub = (mode == 1) ? ui[NativeBridge.U_RADAR_SUB_M]
            : ((mode == 2) ? ui[NativeBridge.U_RADAR_SUB_NB] : ui[NativeBridge.U_RADAR_SUB_F]);
        Paint subP = textPaint(pal.muted, 11f * s * fs, false, Paint.Align.CENTER);
        c.drawText(ellipsizeText(sub, subP, w - 20f * s), x + w * 0.5f, y + 40f * s, subP);

        float cx = x + w * 0.5f;
        float cy = y + 58f * s + (h - 78f * s) * 0.52f;
        float rad = Math.min((w - 176f * s * Math.max(1.0f, fs)) * 0.39f, (h - 124f * s) * 0.40f);
        rad = Math.max(34f * s, rad);

        float[] rx = new float[5], ry = new float[5], vals = new float[5];
        boolean[] valid = new boolean[5];
        for (int k = 0; k < 5 && k < res.pillars.size(); ++k) {
            AnalysisResult.Pillar p = res.pillars.get(k);
            valid[k] = p.hasScore();
            double pf = valid[k] ? (p.scoreFemalePct / 100.0) : 0.0;
            double v = 0.0;
            if (valid[k]) {
                if (mode == 1) v = 1.0 - pf;
                else if (mode == 2) v = Math.max(0.0, 1.0 - Math.abs(pf - 0.5) * 2.0);
                else v = pf;
            }
            vals[k] = (float) v;
            float rv = valid[k] ? Math.max(0.10f, (float) v) : 0.08f;
            double ang = -Math.PI * 0.5 + k * (2.0 * Math.PI / 5.0);
            rx[k] = cx + (float) (rad * rv * Math.cos(ang));
            ry[k] = cy + (float) (rad * rv * Math.sin(ang));
        }

        // Grid rings
        Paint gridP = strokePaint(pal.grid, 1f * s);
        for (int ring = 1; ring <= 4; ++ring) {
            float rf = rad * (ring * 0.25f);
            gridP.setColor(ring == 4 ? pal.muted : pal.grid);
            Path gp = new Path();
            for (int k = 0; k < 5; ++k) {
                double ang = -Math.PI * 0.5 + k * (2.0 * Math.PI / 5.0);
                float vx = cx + (float) (rf * Math.cos(ang));
                float vy = cy + (float) (rf * Math.sin(ang));
                if (k == 0) gp.moveTo(vx, vy); else gp.lineTo(vx, vy);
            }
            gp.close();
            c.drawPath(gp, gridP);
        }
        gridP.setColor(pal.grid);
        for (int k = 0; k < 5; ++k) {
            double ang = -Math.PI * 0.5 + k * (2.0 * Math.PI / 5.0);
            c.drawLine(cx, cy, cx + (float) (rad * Math.cos(ang)), cy + (float) (rad * Math.sin(ang)), gridP);
        }

        // Ambient radial glow + polygon fill + dual-pass glowing stroke + vertices
        int glowCol = (mode == 1) ? pal.maleGlow : ((mode == 2) ? pal.irisGlow : pal.femaleGlow);
        Paint rgP = new Paint(Paint.ANTI_ALIAS_FLAG);
        rgP.setStyle(Paint.Style.FILL);
        rgP.setShader(new RadialGradient(
            cx, cy, rad * 1.32f,
            new int[]{ ThemePalette.withAlpha(glowCol, pal.dark ? 48 : 54), 0x00000000 },
            new float[]{ 0f, 1f },
            Shader.TileMode.CLAMP
        ));
        c.drawCircle(cx, cy, rad * 1.32f, rgP);

        Path poly = new Path();
        for (int k = 0; k < 5; ++k) {
            if (k == 0) poly.moveTo(rx[k], ry[k]); else poly.lineTo(rx[k], ry[k]);
        }
        poly.close();
        c.drawPath(poly, fillPaint(ThemePalette.withAlpha(polyCol, 72)));
        c.drawPath(poly, strokePaint(ThemePalette.withAlpha(polyCol, 68), 5.2f * s));
        c.drawPath(poly, strokePaint(polyCol, 2.3f * s));
        for (int k = 0; k < 5; ++k) {
            if (valid[k]) {
                c.drawCircle(rx[k], ry[k], 6.4f * s, fillPaint(ThemePalette.withAlpha(polyCol, 68)));
                c.drawCircle(rx[k], ry[k], 3.8f * s, fillPaint(pal.needle));
                c.drawCircle(rx[k], ry[k], 3.8f * s, strokePaint(polyCol, 1.8f * s));
            } else {
                c.drawCircle(rx[k], ry[k], 3.4f * s, fillPaint(pal.muted));
            }
        }

        // Axis labels with card-boundary clamping (2-line for sides)
        final int[] axKeys = {
            NativeBridge.U_AX_PITCH, NativeBridge.U_AX_VTL,
            NativeBridge.U_AX_VOWEL, NativeBridge.U_AX_SOFT, NativeBridge.U_AX_SIB
        };
        float axScale = Math.min(1.12f, fs);
        Paint lp = textPaint(pal.text, 10f * s * axScale, true, Paint.Align.CENTER);
        Paint vpLbl = textPaint(polyCol, 9.5f * s * axScale, true, Paint.Align.CENTER);
        float lineGap = 12f * s * axScale;
        for (int k = 0; k < 5; ++k) {
            double ang = -Math.PI * 0.5 + k * (2.0 * Math.PI / 5.0);
            String pctStr = valid[k] ? String.format(Locale.US, "%.0f%%", vals[k] * 100.0) : "--";
            float dist = rad + 15f * s;
            float lx = cx + (float) (dist * Math.cos(ang));
            float ly = cy + (float) (dist * Math.sin(ang));
            if (k == 0) {
                lp.setTextAlign(Paint.Align.CENTER);
                String lbl = ellipsizeText(ui[axKeys[0]] + " " + pctStr, lp, w - 16f * s);
                lx = clampCenterTextX(lx, lbl, lp, x + 8f * s, x + w - 8f * s);
                ly = Math.max(y + 56f * s, ly - 4f * s);
                c.drawText(lbl, lx, ly, lp);
            } else {
                String axName = ui[axKeys[k]];
                vpLbl.setColor(valid[k] ? polyCol : pal.muted);
                if (k == 1 || k == 2) {
                    lp.setTextAlign(Paint.Align.LEFT);
                    vpLbl.setTextAlign(Paint.Align.LEFT);
                    lx = clamp(lx + 2f * s, x + 8f * s, x + w - 24f * s);
                    float maxAvail = Math.max(20f * s, (x + w - 8f * s) - lx);
                    axName = ellipsizeText(axName, lp, maxAvail);
                    ly = clamp(ly + (k == 2 ? 4f * s : -4f * s), y + 58f * s, Math.max(y + 58f * s, y + h - 8f * s - lineGap));
                } else {
                    lp.setTextAlign(Paint.Align.RIGHT);
                    vpLbl.setTextAlign(Paint.Align.RIGHT);
                    lx = clamp(lx - 2f * s, x + 24f * s, x + w - 8f * s);
                    float maxAvail = Math.max(20f * s, lx - (x + 8f * s));
                    axName = ellipsizeText(axName, lp, maxAvail);
                    ly = clamp(ly + (k == 3 ? 4f * s : -4f * s), y + 58f * s, Math.max(y + 58f * s, y + h - 8f * s - lineGap));
                }
                c.drawText(axName, lx, ly, lp);
                c.drawText(pctStr, lx, ly + lineGap, vpLbl);
            }
        }
    }

    /** Disambiguates horizontal chart scrubbing from parent vertical scrolling. */
    private static final class ChartTouchTracker {
        float x = -1f, y = -1f;
        private float downX = -1f, downY = -1f;
        private boolean scrubbing = false;

        /** Returns 1 for consumed, 0 for pass-to-parent false, or -1 for super.onTouchEvent. */
        int onTouch(View v, MotionEvent ev, float density) {
            int act = ev.getActionMasked();
            if (act == MotionEvent.ACTION_DOWN) {
                downX = ev.getX();
                downY = ev.getY();
                scrubbing = false;
                x = downX;
                y = downY;
                v.invalidate();
                return 1;
            } else if (act == MotionEvent.ACTION_MOVE) {
                float dx = Math.abs(ev.getX() - downX);
                float dy = Math.abs(ev.getY() - downY);
                float slop = 8f * density;
                if (!scrubbing) {
                    if (dy > slop && dy > dx * 1.15f) {
                        if (v.getParent() != null) v.getParent().requestDisallowInterceptTouchEvent(false);
                        x = y = -1f;
                        v.invalidate();
                        return 0;
                    } else if (dx > slop && dx >= dy) {
                        scrubbing = true;
                        if (v.getParent() != null) v.getParent().requestDisallowInterceptTouchEvent(true);
                    }
                }
                x = ev.getX();
                y = ev.getY();
                v.invalidate();
                return 1;
            } else if (act == MotionEvent.ACTION_UP) {
                if (v.getParent() != null) v.getParent().requestDisallowInterceptTouchEvent(false);
                scrubbing = false;
                return 1;
            } else if (act == MotionEvent.ACTION_CANCEL) {
                if (v.getParent() != null) v.getParent().requestDisallowInterceptTouchEvent(false);
                scrubbing = false;
                x = y = -1f;
                v.invalidate();
                return 1;
            }
            return -1;
        }
    }

    public interface SeekListener {
        void onSeek(double timeSec, boolean isDragging, boolean startIfPaused);
    }

    public static float computePitchTMax(AnalysisResult res) {
        if (res == null) return 1f;
        int nPts = Math.min(res.pitchT.length, Math.min(res.pitchF0.length, res.pitchRms.length));
        float curveEnd = (nPts > 0) ? res.pitchT[nPts - 1] : 0f;
        float dur = (res.analyzedDurationS > 0.05 && !Double.isNaN(res.analyzedDurationS))
            ? (float) res.analyzedDurationS : curveEnd;
        return Math.max(0.5f, Math.max(dur, curveEnd));
    }


    // -----------------------------------------------------------------------
    // 4b. Interactive Pitch Over Time Chart (with Live Playhead & Tap/Drag Seek)
    // -----------------------------------------------------------------------
    public static final class PitchTimelineView extends View {
        private ThemePalette pal;
        private AnalysisResult res;
        private String[] ui;
        private String lang = "en";
        private SeekListener seekListener;
        private double playheadSec = -1.0;
        private boolean showPlayhead = false;
        private boolean activePlaying = false;
        private float touchX = -1f, touchY = -1f;
        private float downX = -1f, downY = -1f;
        private boolean scrubbing = false;
        private Bitmap cachedBaseBmp = null;
        private final Paint bmpBlitPaint = new Paint(Paint.FILTER_BITMAP_FLAG);

        public PitchTimelineView(Context ctx, ThemePalette pal, AnalysisResult res, String[] ui) {
            super(ctx);
            this.pal = pal;
            this.res = res;
            this.ui = ui;
        }

        public void setLang(String lang) {
            this.lang = (lang != null) ? lang : "en";
        }

        public void setSeekListener(SeekListener listener) {
            this.seekListener = listener;
        }

        public void setPlayhead(double sec, boolean visible) {
            setPlayhead(sec, visible, true);
        }

        public void setPlayhead(double sec, boolean visible, boolean playingNow) {
            if (Math.abs(sec - this.playheadSec) > 0.008 || visible != this.showPlayhead || playingNow != this.activePlaying) {
                this.playheadSec = sec;
                this.showPlayhead = visible;
                this.activePlaying = playingNow;
                invalidate();
            }
        }

        @Override
        protected void onSizeChanged(int w, int h, int oldw, int oldh) {
            super.onSizeChanged(w, h, oldw, oldh);
            cachedBaseBmp = null;
        }

        @Override
        protected void onDetachedFromWindow() {
            cachedBaseBmp = null;
            super.onDetachedFromWindow();
        }

        @Override
        protected void onMeasure(int wSpec, int hSpec) {
            setMeasuredDimension(resolveSize(pal.dp(320), wSpec), resolveSize(pal.sdp(300), hSpec));
        }

        @Override
        public boolean onTouchEvent(MotionEvent ev) {
            int act = ev.getActionMasked();
            float s = pal.density;
            float ml = 54f * s, mr = 16f * s;
            float px0 = ml;
            float pw = Math.max(40f, getWidth() - ml - mr);
            float tMax = computePitchTMax(res);
            float slop = 8f * s;

            if (act == MotionEvent.ACTION_DOWN) {
                downX = ev.getX();
                downY = ev.getY();
                scrubbing = false;
                touchX = downX;
                touchY = downY;
                invalidate();
                return true;
            } else if (act == MotionEvent.ACTION_MOVE) {
                float dx = Math.abs(ev.getX() - downX);
                float dy = Math.abs(ev.getY() - downY);
                if (!scrubbing) {
                    if (dy > slop && dy > dx * 1.15f) {
                        if (getParent() != null) getParent().requestDisallowInterceptTouchEvent(false);
                        touchX = touchY = -1f;
                        invalidate();
                        return false;
                    } else if (dx > slop && dx >= dy) {
                        scrubbing = true;
                        if (getParent() != null) getParent().requestDisallowInterceptTouchEvent(true);
                    }
                }
                touchX = ev.getX();
                touchY = ev.getY();
                if (scrubbing && seekListener != null) {
                    double sec = clamp((ev.getX() - px0) / pw, 0f, 1f) * tMax;
                    playheadSec = sec;
                    showPlayhead = true;
                    seekListener.onSeek(sec, true, false);
                }
                invalidate();
                return true;
            } else if (act == MotionEvent.ACTION_UP) {
                if (getParent() != null) getParent().requestDisallowInterceptTouchEvent(false);
                boolean wasScrubbing = scrubbing;
                boolean isTap = !wasScrubbing
                    && Math.abs(ev.getX() - downX) <= slop * 1.5f
                    && Math.abs(ev.getY() - downY) <= slop * 1.5f
                    && ev.getX() >= px0 - 16f * s && ev.getX() <= px0 + pw + 16f * s;
                if ((wasScrubbing || isTap) && seekListener != null) {
                    double sec = clamp((ev.getX() - px0) / pw, 0f, 1f) * tMax;
                    playheadSec = sec;
                    showPlayhead = true;
                    seekListener.onSeek(sec, false, isTap);
                }
                scrubbing = false;
                touchX = touchY = -1f;
                invalidate();
                return true;
            } else if (act == MotionEvent.ACTION_CANCEL) {
                if (getParent() != null) getParent().requestDisallowInterceptTouchEvent(false);
                scrubbing = false;
                touchX = touchY = -1f;
                invalidate();
                return true;
            }
            return super.onTouchEvent(ev);
        }

        @Override
        protected void onDraw(Canvas c) {
            int w = getWidth();
            int h = getHeight();
            if (w <= 2 || h <= 2) return;
            if (cachedBaseBmp == null || cachedBaseBmp.isRecycled()
                    || cachedBaseBmp.getWidth() != w || cachedBaseBmp.getHeight() != h) {
                try {
                    Bitmap bmp = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888);
                    drawPitchTimelineBase(new Canvas(bmp), 0f, 0f, w, h, pal, res, ui);
                    cachedBaseBmp = bmp;
                } catch (Throwable ignored) {
                    cachedBaseBmp = null;
                }
            }
            if (cachedBaseBmp != null) {
                c.drawBitmap(cachedBaseBmp, 0f, 0f, bmpBlitPaint);
            } else {
                drawPitchTimelineBase(c, 0f, 0f, w, h, pal, res, ui);
            }
            drawPitchTimelineOverlay(c, 0f, 0f, w, h, pal, res, touchX, touchY,
                playheadSec, showPlayhead, activePlaying, lang);
        }
    }

    public static void drawPitchTimeline(Canvas c, float x, float y, float w, float h, ThemePalette pal,
                                         AnalysisResult res, String[] ui, float touchX, float touchY) {
        drawPitchTimeline(c, x, y, w, h, pal, res, ui, touchX, touchY, -1.0, false, "en");
    }

    public static void drawPitchTimeline(Canvas c, float x, float y, float w, float h, ThemePalette pal,
                                         AnalysisResult res, String[] ui, float touchX, float touchY,
                                         double playheadSec, boolean showPlayhead, String lang) {
        drawPitchTimelineBase(c, x, y, w, h, pal, res, ui);
        drawPitchTimelineOverlay(c, x, y, w, h, pal, res, touchX, touchY, playheadSec, showPlayhead, true, lang);
    }

    private static void drawPitchTimelineBase(Canvas c, float x, float y, float w, float h, ThemePalette pal,
                                              AnalysisResult res, String[] ui) {
        if (res == null || ui == null || ui.length < NativeBridge.U_KEY_COUNT) return;
        float s = pal.density;
        float fs = Math.min(1.25f, pal.fontScale);
        drawRadianceCardFrame(c, x, y, w, h, 12f * s, pal.chartBg, pal.cardBorder, pal, 0.48f);

        float ml = 54f * s, mr = 16f * s, mt = 36f * s, mb = 30f * s;
        float px0 = x + ml, py0 = y + mt, pw = Math.max(40f, w - ml - mr), ph = Math.max(40f, h - mt - mb);
        float fLo = 60f, fHi = 340f;
        int nPts = Math.min(res.pitchT.length, Math.min(res.pitchF0.length, res.pitchRms.length));
        float tMax = computePitchTMax(res);

        Paint titleP = textPaint(pal.text, 12.5f * s * fs, true, Paint.Align.LEFT);
        c.drawText(ellipsizeText(ui[NativeBridge.U_CHART_PITCH_T], titleP, pw), px0, y + 22f * s, titleP);

        final float[] bandLo = { 85f, 150f, 175f };
        final float[] bandHi = { 150f, 175f, 260f };
        final int[] bandFg = { pal.male, pal.overlap, pal.female };
        final int[] bandLbl = { NativeBridge.U_BAND_M, NativeBridge.U_BAND_N, NativeBridge.U_BAND_F };
        Paint bf = fillPaint(pal.male);
        for (int b = 0; b < 3; ++b) {
            float y1 = py0 + ph * (1f - (bandHi[b] - fLo) / (fHi - fLo));
            float y2 = py0 + ph * (1f - (bandLo[b] - fLo) / (fHi - fLo));
            bf.setColor(ThemePalette.withAlpha(bandFg[b], pal.dark ? 33 : 28));
            c.drawRect(px0, y1, px0 + pw, y2, bf);
        }

        // Speaker P25-P75 interquartile band
        if (res.f0P75 > res.f0P25 + 1.5 && res.f0P25 >= fLo && res.f0P75 <= fHi) {
            float y75 = py0 + ph * (1f - ((float) res.f0P75 - fLo) / (fHi - fLo));
            float y25 = py0 + ph * (1f - ((float) res.f0P25 - fLo) / (fHi - fLo));
            bf.setColor(ThemePalette.withAlpha(pal.mint, pal.dark ? 26 : 20));
            c.drawRect(px0, y75, px0 + pw, y25, bf);
        }

        Paint gp = strokePaint(pal.grid, 1f * s);
        Paint ap = textPaint(pal.muted, 10f * s * fs, false, Paint.Align.RIGHT);
        for (int fg = 80; fg <= 320; fg += 40) {
            float yg = py0 + ph * (1f - (fg - fLo) / (fHi - fLo));
            c.drawLine(px0, yg, px0 + pw, yg, gp);
            c.drawText(fg + " Hz", px0 - 6f * s, yg + 3.5f * s, ap);
        }

        Paint blp = textPaint(pal.male, 10f * s * fs, false, Paint.Align.LEFT);
        float yg120 = py0 + ph * (1f - (120f - fLo) / (fHi - fLo));
        for (int b = 0; b < 3; ++b) {
            float y1 = py0 + ph * (1f - (bandHi[b] - fLo) / (fHi - fLo));
            float y2 = py0 + ph * (1f - (bandLo[b] - fLo) / (fHi - fLo));
            blp.setColor(bandFg[b]);
            float lblY;
            if (b == 0) {
                lblY = Math.min(y1 + 21f * s * fs, yg120 - 4.5f * s);
            } else if (b == 1) {
                lblY = (y1 + y2) * 0.5f + 3.6f * s * fs;
            } else {
                lblY = y1 + 12f * s * fs;
            }
            c.drawText(ellipsizeText(ui[bandLbl[b]], blp, pw - 12f * s), px0 + 6f * s, lblY, blp);
        }

        ap.setTextAlign(Paint.Align.CENTER);
        double tStep = (tMax <= 16.0) ? 2.0 : ((tMax <= 35.0) ? 5.0 : 10.0);
        for (double tc = 0.0; tc <= tMax + 0.01; tc += tStep) {
            float xt = px0 + pw * (float) (tc / tMax);
            c.drawLine(xt, py0, xt, py0 + ph, gp);
            c.drawText(String.format(Locale.US, "%.0fs", tc), xt, py0 + ph + 16f * s, ap);
        }

        // Smooth RMS loudness silhouette along bottom
        if (nPts > 1) {
            Path envPath = new Path();
            Path envLine = new Path();
            float firstX = px0 + pw * clamp(res.pitchT[0] / tMax, 0f, 1f);
            float lastX = firstX;
            envPath.moveTo(firstX, py0 + ph);
            for (int i = 0; i < nPts; ++i) {
                float tx = px0 + pw * clamp(res.pitchT[i] / tMax, 0f, 1f);
                float rh = clamp(res.pitchRms[i] * 3.1f, 0f, 1f) * (ph * 0.25f);
                float ey = py0 + ph - rh;
                envPath.lineTo(tx, ey);
                if (i == 0) envLine.moveTo(tx, ey); else envLine.lineTo(tx, ey);
                lastX = tx;
            }
            envPath.lineTo(lastX, py0 + ph);
            envPath.close();
            c.drawPath(envPath, fillPaint(ThemePalette.withAlpha(pal.mint, pal.dark ? 36 : 28)));
            c.drawPath(envLine, strokePaint(ThemePalette.withAlpha(pal.mint, 115), 1.3f * s));
        }

        // Dual-pass glowing Pitch F0 contour
        Paint glowP = strokePaint(pal.female, 5.2f * s);
        Paint pp = strokePaint(pal.female, 2.4f * s);
        Paint dotFillP = fillPaint(pal.female);
        float prevX = 0f, prevY = 0f, prevT = -1f;
        boolean hasPrev = false;

        for (int i = 0; i < nPts; ++i) {
            float f0 = res.pitchF0[i];
            if (Float.isNaN(f0) || f0 < fLo || f0 > fHi) {
                hasPrev = false;
                continue;
            }
            float t = res.pitchT[i];
            float cxp = px0 + pw * clamp(t / tMax, 0f, 1f);
            float cyp = py0 + ph * (1f - (f0 - fLo) / (fHi - fLo));
            int col = (f0 >= 170f) ? pal.female : ((f0 <= 150f) ? pal.male : pal.overlap);
            if (hasPrev && (t - prevT) < 0.20f) {
                glowP.setColor(ThemePalette.withAlpha(col, 52));
                c.drawLine(prevX, prevY, cxp, cyp, glowP);
                pp.setColor(col);
                c.drawLine(prevX, prevY, cxp, cyp, pp);
            } else {
                dotFillP.setColor(col);
                c.drawCircle(cxp, cyp, 2.4f * s, dotFillP);
            }
            prevX = cxp; prevY = cyp; prevT = t; hasPrev = true;
        }

        if (res.f0Median >= fLo && res.f0Median <= fHi) {
            float ym = py0 + ph * (1f - ((float) res.f0Median - fLo) / (fHi - fLo));
            Paint dp = strokePaint(pal.text, 1.4f * s);
            dp.setPathEffect(new DashPathEffect(new float[]{6f * s, 5f * s}, 0f));
            c.drawLine(px0, ym, px0 + pw, ym, dp);
            Paint mp = textPaint(pal.text, 10.5f * s * fs, true, Paint.Align.RIGHT);
            String mlbl = ellipsizeText(
                String.format(Locale.US, "%s: %.1f Hz (%s)", ui[NativeBridge.U_YOUR_MEDIAN], res.f0Median, res.f0Note),
                mp, pw - 16f * s);
            float tw = mp.measureText(mlbl);
            float boxH = 16f * s * fs;
            float boxTop = clamp(ym - boxH - 2f * s, py0 + 2f * s, Math.max(py0 + 2f * s, py0 + ph - boxH - 2f * s));
            c.drawRoundRect(new RectF(px0 + pw - tw - 12f * s, boxTop, px0 + pw - 1f * s, boxTop + boxH),
                4f * s, 4f * s, fillPaint(ThemePalette.withAlpha(pal.chartBg, 215)));
            c.drawText(mlbl, px0 + pw - 6f * s, boxTop + boxH - 3.5f * s, mp);
        }
    }

    private static void drawPitchTimelineOverlay(Canvas c, float x, float y, float w, float h, ThemePalette pal,
                                                 AnalysisResult res, float touchX, float touchY,
                                                 double playheadSec, boolean showPlayhead, boolean activePlaying, String lang) {
        if (res == null) return;
        float s = pal.density;
        float fs = Math.min(1.25f, pal.fontScale);
        float ml = 54f * s, mr = 16f * s, mt = 36f * s, mb = 30f * s;
        float px0 = x + ml, py0 = y + mt, pw = Math.max(40f, w - ml - mr), ph = Math.max(40f, h - mt - mb);
        float fLo = 60f, fHi = 340f;
        int nPts = Math.min(res.pitchT.length, Math.min(res.pitchF0.length, res.pitchRms.length));
        float tMax = computePitchTMax(res);

        // Live Playback Playhead + Translucent Progress Wash + Active F0 Halo + Timestamp Pill
        if (showPlayhead && playheadSec >= 0.0) {
            float pxf = px0 + pw * clamp((float) (playheadSec / tMax), 0f, 1f);
            if (pxf > px0 + 1f) {
                c.drawRect(px0, py0, pxf, py0 + ph, fillPaint(ThemePalette.withAlpha(pal.mint, pal.dark ? 14 : 19)));
                float trail = Math.min(18f * s, pxf - px0);
                if (trail > 2f) {
                    c.drawRect(pxf - trail, py0, pxf, py0 + ph, fillPaint(ThemePalette.withAlpha(pal.mint, pal.dark ? 13 : 17)));
                }
            }
            c.drawLine(pxf, py0, pxf, py0 + ph, strokePaint(ThemePalette.withAlpha(pal.mint, 76), 5.6f * s));
            c.drawLine(pxf, py0, pxf, py0 + ph, strokePaint(pal.mint, 2.0f * s));

            int nearPlay = -1;
            float bestDt = 0.08f;
            for (int i = 0; i < nPts; ++i) {
                float dt = Math.abs(res.pitchT[i] - (float) playheadSec);
                if (dt < bestDt) { bestDt = dt; nearPlay = i; }
            }
            String sym = activePlaying ? "▶" : "❚❚";
            String phLbl;
            if (nearPlay >= 0 && !Float.isNaN(res.pitchF0[nearPlay])
                    && res.pitchF0[nearPlay] >= fLo && res.pitchF0[nearPlay] <= fHi) {
                float pf0 = res.pitchF0[nearPlay];
                float pyf = py0 + ph * (1f - (pf0 - fLo) / (fHi - fLo));
                c.drawCircle(pxf, pyf, 8.2f * s, fillPaint(ThemePalette.withAlpha(pal.mint, 80)));
                c.drawCircle(pxf, pyf, 4.6f * s, fillPaint(pal.cardBg));
                c.drawCircle(pxf, pyf, 4.6f * s, strokePaint(pal.mint, 2.2f * s));
                phLbl = String.format(Locale.US, "%s %.2fs · %.0f Hz (%s)", sym, playheadSec, pf0, hzToNote(pf0));
            } else {
                phLbl = String.format(Locale.US, "%s %.2fs", sym, playheadSec);
            }
            Paint pillTxtP = textPaint(pal.mint, 10.5f * s * fs, true, Paint.Align.CENTER);
            float plw = Math.max(66f * s, pillTxtP.measureText(phLbl) + 18f * s);
            float plh = 20f * s * Math.max(1f, fs * 0.92f);
            float plx = clamp(pxf - plw * 0.5f, px0, Math.max(px0, px0 + pw - plw));
            float ply = py0 + 3f * s;
            drawCardFrame(c, plx, ply, plw, plh, plh * 0.5f, pal.cardBg, pal.mint);
            Paint.FontMetrics fm = pillTxtP.getFontMetrics();
            c.drawText(phLbl, plx + plw * 0.5f, ply + plh * 0.5f - (fm.ascent + fm.descent) * 0.5f, pillTxtP);
        }

        // Interactive Touch / Drag Scrub Guide & Tooltip
        boolean hvIn = (touchX >= px0 - 12f * s && touchX <= px0 + pw + 12f * s
            && touchY >= py0 - 12f * s && touchY <= py0 + ph + 12f * s);
        if (hvIn) {
            float hx = clamp(touchX, px0, px0 + pw);
            float hvT = ((hx - px0) / pw) * tMax;
            Paint scrubP = strokePaint(pal.primaryBg, 1.5f * s);
            scrubP.setPathEffect(new DashPathEffect(new float[]{5f * s, 4f * s}, 0f));
            c.drawLine(hx, py0, hx, py0 + ph, scrubP);

            int nearIdx = -1;
            float bestDt = 0.08f;
            for (int i = 0; i < nPts; ++i) {
                float dt = Math.abs(res.pitchT[i] - hvT);
                if (dt < bestDt) { bestDt = dt; nearIdx = i; }
            }
            float tipY = clamp(touchY, py0, py0 + ph);
            String l1;
            if (nearIdx >= 0 && !Float.isNaN(res.pitchF0[nearIdx])
                    && res.pitchF0[nearIdx] >= fLo && res.pitchF0[nearIdx] <= fHi) {
                float f0 = res.pitchF0[nearIdx];
                tipY = py0 + ph * (1f - (f0 - fLo) / (fHi - fLo));
                c.drawCircle(hx, tipY, 5.2f * s, fillPaint(pal.needle));
                c.drawCircle(hx, tipY, 5.2f * s, strokePaint(pal.primaryBg, 2f * s));
                l1 = String.format(Locale.US, "t = %.2fs  |  %.1f Hz (%s)", hvT, f0, hzToNote(f0));
            } else {
                l1 = String.format(Locale.US, "t = %.2fs", hvT);
            }
            String safeLang = (lang != null) ? lang : "en";
            String l2 = activePlaying
                ? String.format(Locale.US, UiStrings.playFromFmt(safeLang), hvT)
                : String.format(Locale.US, UiStrings.pausedInspectFmt(safeLang), hvT);
            drawTooltip(c, hx, tipY, x + w, y + h, s, l1, l2, pal);
        }
    }

    // -----------------------------------------------------------------------
    // 5. Interactive Pitch Distribution Histogram
    // -----------------------------------------------------------------------
    public static final class PitchHistogramView extends View {
        private ThemePalette pal;
        private AnalysisResult res;
        private String[] ui;
        private String lang = "en";
        private final ChartTouchTracker touch = new ChartTouchTracker();

        public PitchHistogramView(Context ctx, ThemePalette pal, AnalysisResult res, String[] ui) {
            this(ctx, pal, res, ui, "en");
        }

        public PitchHistogramView(Context ctx, ThemePalette pal, AnalysisResult res, String[] ui, String lang) {
            super(ctx);
            this.pal = pal;
            this.res = res;
            this.ui = ui;
            this.lang = (lang != null) ? lang : "en";
        }

        @Override
        protected void onMeasure(int wSpec, int hSpec) {
            setMeasuredDimension(resolveSize(pal.dp(320), wSpec), resolveSize(pal.sdp(290), hSpec));
        }

        @Override
        public boolean onTouchEvent(MotionEvent ev) {
            int r = touch.onTouch(this, ev, pal.density);
            return (r >= 0) ? (r == 1) : super.onTouchEvent(ev);
        }

        @Override
        protected void onDraw(Canvas c) {
            drawPitchHistogram(c, 0f, 0f, getWidth(), getHeight(), pal, res, ui, touch.x, touch.y, lang);
        }
    }

    public static void drawPitchHistogram(Canvas c, float x, float y, float w, float h, ThemePalette pal,
                                          AnalysisResult res, String[] ui, float touchX, float touchY) {
        drawPitchHistogram(c, x, y, w, h, pal, res, ui, touchX, touchY, "en");
    }

    public static void drawPitchHistogram(Canvas c, float x, float y, float w, float h, ThemePalette pal,
                                          AnalysisResult res, String[] ui, float touchX, float touchY, String lang) {
        if (res == null || ui == null || ui.length < NativeBridge.U_KEY_COUNT) return;
        float s = pal.density;
        float fs = Math.min(1.25f, pal.fontScale);
        drawRadianceCardFrame(c, x, y, w, h, 12f * s, pal.chartBg, pal.cardBorder, pal, 0.48f);

        float ml = 20f * s, mr = 18f * s, mt = 48f * s, mb = 32f * s;
        float px0 = x + ml, py0 = y + mt, pw = Math.max(40f, w - ml - mr), ph = Math.max(40f, h - mt - mb);
        final float fMin = 60f, fMax = 320f;
        final int nBins = 32;
        final float bwHz = (fMax - fMin) / nBins;
        int[] counts = new int[nBins];
        int maxC = 1, totC = 0;
        for (float f0 : res.modalF0Values) {
            int b = (int) ((f0 - fMin) / bwHz);
            if (b >= 0 && b < nBins) {
                counts[b]++;
                totC++;
                if (counts[b] > maxC) maxC = counts[b];
            }
        }
        if (totC == 0) totC = 1;

        Paint titleP = textPaint(pal.text, 12.5f * s * fs, true, Paint.Align.LEFT);
        c.drawText(ellipsizeText(ui[NativeBridge.U_CHART_HIST], titleP, pw), px0, y + 21f * s, titleP);
        String p10s = String.format(Locale.US, "P10–P90: %.0f–%.0f Hz", res.f0P10, res.f0P90);
        c.drawText(p10s, px0, y + 37f * s,
            textPaint(pal.mint, 10.5f * s * fs, true, Paint.Align.LEFT));

        Paint gp = strokePaint(pal.grid, 1f * s);
        Paint ap = textPaint(pal.muted, 10f * s * fs, false, Paint.Align.CENTER);
        int fgStep = (pw < 200f * s) ? 80 : 40;
        for (int fg = 80; fg <= 320; fg += 40) {
            float xg = px0 + pw * ((fg - fMin) / (fMax - fMin));
            c.drawLine(xg, py0, xg, py0 + ph, gp);
        }

        int hvBin = -1;
        if (touchX >= px0 && touchX <= px0 + pw && touchY >= py0 && touchY <= py0 + ph) {
            float fHv = fMin + ((touchX - px0) / pw) * (fMax - fMin);
            hvBin = Math.max(0, Math.min(nBins - 1, (int) ((fHv - fMin) / bwHz)));
        }

        Paint bp = fillPaint(pal.female);
        for (int i = 0; i < nBins; ++i) {
            if (counts[i] == 0 && i != hvBin) continue;
            float fc = fMin + (i + 0.5f) * bwHz;
            int col = (fc >= 170f) ? pal.female : ((fc <= 150f) ? pal.male : pal.overlap);
            bp.setColor(ThemePalette.blend(pal.chartBg, col, (i == hvBin) ? 0.85f : 0.50f));
            float bx1 = px0 + pw * ((i * bwHz) / (fMax - fMin)) + 1f * s;
            float bx2 = px0 + pw * (((i + 1) * bwHz) / (fMax - fMin)) - 1f * s;
            if (bx2 < bx1 + 2f * s) bx2 = bx1 + 2f * s;
            float bh = ((float) counts[i] / maxC) * (ph * 0.85f);
            if (bh > 1f) c.drawRoundRect(new RectF(bx1, py0 + ph - bh, bx2, py0 + ph), 4f * s, 4f * s, bp);
        }

        // Gaussian reference overlays
        final float[] mus = { 120f, 212f }, sds = { 18f, 22f };
        final int[] cols = { pal.male, pal.female };
        final int[] lbls = { NativeBridge.U_TYP_MALE, NativeBridge.U_TYP_FEMALE };
        Paint cp = strokePaint(pal.male, 2f * s);
        Paint refLblP = textPaint(pal.male, 10f * s * fs, true, Paint.Align.CENTER);
        for (int k = 0; k < 2; ++k) {
            cp.setColor(cols[k]);
            Path curve = new Path();
            for (int px = 0; px <= 65; ++px) {
                float u = px / 65f;
                float f = fMin + u * (fMax - fMin);
                float z = (f - mus[k]) / sds[k];
                float g = (float) Math.exp(-0.5 * z * z);
                float gx = px0 + u * pw;
                float gy = py0 + ph - g * ph * 0.86f;
                if (px == 0) curve.moveTo(gx, gy); else curve.lineTo(gx, gy);
            }
            c.drawPath(curve, cp);
            refLblP.setColor(cols[k]);
            String rTxt = ellipsizeText(ui[lbls[k]], refLblP, pw * 0.44f);
            float lx = clampCenterTextX(px0 + pw * ((mus[k] - fMin) / (fMax - fMin)),
                rTxt, refLblP, px0 + 4f * s, px0 + pw - 4f * s);
            c.drawText(rTxt, lx, py0 + 14f * s, refLblP);
        }

        for (int fg = 80; fg <= 320; fg += fgStep) {
            float xg = px0 + pw * ((fg - fMin) / (fMax - fMin));
            String tickTxt = (fg == 320) ? "320 Hz" : String.valueOf(fg);
            float tx = clampCenterTextX(xg, tickTxt, ap, px0, x + w - 4f * s);
            c.drawText(tickTxt, tx, py0 + ph + 16f * s, ap);
        }

        if (res.f0Median >= fMin && res.f0Median <= fMax) {
            float xm = px0 + pw * (((float) res.f0Median - fMin) / (fMax - fMin));
            c.drawLine(xm, py0 + 18f * s, xm, py0 + ph, strokePaint(pal.dark ? Color.argb(150, 0, 0, 0) : Color.WHITE, 4.2f * s));
            c.drawLine(xm, py0 + 18f * s, xm, py0 + ph, strokePaint(pal.needle, 2f * s));
        }

        if (hvBin >= 0) {
            float bLo = fMin + hvBin * bwHz;
            String l1 = String.format(Locale.US, "%.0f–%.0f Hz (%s)", bLo, bLo + bwHz, hzToNote(bLo + bwHz * 0.5f));
            String l2 = String.format(Locale.US, UiStrings.histFramesFmt(lang != null ? lang : "en"),
                counts[hvBin], 100.0 * counts[hvBin] / totC);
            drawTooltip(c, touchX, touchY, x + w, y + h, s, l1, l2, pal);
        }
    }

    // -----------------------------------------------------------------------
    // 6. Interactive Vowel Space Map (F1 vs F2)
    // -----------------------------------------------------------------------
    public static final class VowelSpaceView extends View {
        private ThemePalette pal;
        private AnalysisResult res;
        private String[] ui;
        private String lang = "en";
        private final ChartTouchTracker touch = new ChartTouchTracker();

        public VowelSpaceView(Context ctx, ThemePalette pal, AnalysisResult res, String[] ui) {
            this(ctx, pal, res, ui, "en");
        }

        public VowelSpaceView(Context ctx, ThemePalette pal, AnalysisResult res, String[] ui, String lang) {
            super(ctx);
            this.pal = pal;
            this.res = res;
            this.ui = ui;
            this.lang = (lang != null) ? lang : "en";
        }

        @Override
        protected void onMeasure(int wSpec, int hSpec) {
            setMeasuredDimension(resolveSize(pal.dp(320), wSpec), resolveSize(pal.sdp(320), hSpec));
        }

        @Override
        public boolean onTouchEvent(MotionEvent ev) {
            int r = touch.onTouch(this, ev, pal.density);
            return (r >= 0) ? (r == 1) : super.onTouchEvent(ev);
        }

        @Override
        protected void onDraw(Canvas c) {
            drawVowelSpace(c, 0f, 0f, getWidth(), getHeight(), pal, res, ui, touch.x, touch.y, lang);
        }
    }

    public static void drawVowelSpace(Canvas c, float x, float y, float w, float h, ThemePalette pal,
                                      AnalysisResult res, String[] ui, float touchX, float touchY) {
        drawVowelSpace(c, x, y, w, h, pal, res, ui, touchX, touchY, "en");
    }

    public static void drawVowelSpace(Canvas c, float x, float y, float w, float h, ThemePalette pal,
                                      AnalysisResult res, String[] ui, float touchX, float touchY, String lang) {
        if (res == null || ui == null || ui.length < NativeBridge.U_KEY_COUNT) return;
        float s = pal.density;
        float fs = Math.min(1.25f, pal.fontScale);
        drawRadianceCardFrame(c, x, y, w, h, 12f * s, pal.chartBg, pal.cardBorder, pal, 0.48f);

        float ml = 46f * s, mr = 18f * s, mt = 36f * s, mb = 38f * s;
        float px0 = x + ml, py0 = y + mt, pw = Math.max(40f, w - ml - mr), ph = Math.max(40f, h - mt - mb);
        final float f1Min = 200f, f1Max = 950f, f2Min = 750f, f2Max = 2600f;

        Paint titleP = textPaint(pal.text, 12.5f * s * fs, true, Paint.Align.LEFT);
        c.drawText(ellipsizeText(ui[NativeBridge.U_CHART_VOWEL], titleP, pw), px0, y + 22f * s, titleP);

        Paint gp = strokePaint(pal.grid, 1f * s);
        Paint ap = textPaint(pal.muted, 10f * s * fs, false, Paint.Align.RIGHT);
        for (int f1g = 300; f1g <= 900; f1g += 200) {
            float yg = py0 + ((clamp(f1g, f1Min, f1Max) - f1Min) / (f1Max - f1Min)) * ph;
            c.drawLine(px0, yg, px0 + pw, yg, gp);
            c.drawText(String.valueOf(f1g), px0 - 6f * s, yg + 3.5f * s, ap);
        }
        ap.setTextAlign(Paint.Align.CENTER);
        final int[] f2gs = { 1000, 1400, 1800, 2200, 2500 };
        for (int f2g : f2gs) {
            float xg = px0 + (1f - (clamp(f2g, f2Min, f2Max) - f2Min) / (f2Max - f2Min)) * pw;
            c.drawLine(xg, py0, xg, py0 + ph, gp);
            c.drawText(String.valueOf(f2g), xg, py0 + ph + 14f * s, ap);
        }
        c.drawText(ellipsizeText(ui[NativeBridge.U_F2_AXIS], ap, w - 16f * s), px0 + pw * 0.5f, y + h - 8f * s, ap);

        // Reference Male & Female vowel triangles
        float[][] mPts = {{2250, 280}, {1200, 680}, {920, 310}};
        float[][] fPts = {{2600, 320}, {1400, 800}, {1020, 350}};
        for (int pass = 0; pass < 2; ++pass) {
            float[][] pts = (pass == 0) ? mPts : fPts;
            int col = (pass == 0) ? pal.male : pal.female;
            Path tri = new Path();
            for (int i = 0; i < 3; ++i) {
                float vx = px0 + (1f - (clamp(pts[i][0], f2Min, f2Max) - f2Min) / (f2Max - f2Min)) * pw;
                float vy = py0 + ((clamp(pts[i][1], f1Min, f1Max) - f1Min) / (f1Max - f1Min)) * ph;
                if (i == 0) tri.moveTo(vx, vy); else tri.lineTo(vx, vy);
            }
            tri.close();
            c.drawPath(tri, fillPaint(ThemePalette.withAlpha(col, 36)));
            c.drawPath(tri, strokePaint(col, 1.8f * s));
        }

        boolean hvIn = (touchX >= px0 && touchX <= px0 + pw && touchY >= py0 && touchY <= py0 + ph);
        int bestI = -1;
        float bestD = 1e9f;
        int nV = Math.min(res.vowelF1.length, res.vowelF2.length);
        Paint dotP = fillPaint(ThemePalette.withAlpha(pal.mint, 195));
        for (int i = 0; i < nV; ++i) {
            float vx = px0 + (1f - (clamp(res.vowelF2[i], f2Min, f2Max) - f2Min) / (f2Max - f2Min)) * pw;
            float vy = py0 + ((clamp(res.vowelF1[i], f1Min, f1Max) - f1Min) / (f1Max - f1Min)) * ph;
            c.drawCircle(vx, vy, 3.0f * s, dotP);
            if (hvIn) {
                float d = (vx - touchX) * (vx - touchX) + (vy - touchY) * (vy - touchY);
                if (d < bestD) { bestD = d; bestI = i; }
            }
        }

        // Draw corner vowel pills (/i/, /a/, /u/) & Typical M/F legend ABOVE scatter dots so dense points never obscure them
        Paint vpLbl = textPaint(pal.text, 10f * s * fs, true, Paint.Align.CENTER);
        Paint.FontMetrics vpFm = vpLbl.getFontMetrics();
        final String[] vGlyphs = { "/i/", "/a/", "/u/" };
        final float[] vF2s = { 2460f, 1420f, 980f };
        final float[] vF1s = { 255f, 790f, 330f };
        Paint pillBgP = fillPaint(ThemePalette.withAlpha(pal.cardBg, 228));
        Paint pillBrP = strokePaint(pal.cardBorder, 1f * s);
        for (int k = 0; k < 3; ++k) {
            float cxV = px0 + (1f - (vF2s[k] - f2Min) / (f2Max - f2Min)) * pw;
            float cyV = (k == 0) ? (py0 + 12f * s) : (py0 + ((vF1s[k] - f1Min) / (f1Max - f1Min)) * ph);
            float kw = Math.max(22f * s, vpLbl.measureText(vGlyphs[k]) + 10f * s);
            float kh = 16.5f * s * Math.max(1f, fs * 0.9f);
            float kx = clamp(cxV - kw * 0.5f, px0 + 2f * s, Math.max(px0 + 2f * s, px0 + pw - kw - 2f * s));
            float ky = clamp(cyV - kh * 0.5f, py0 + 2f * s, Math.max(py0 + 2f * s, py0 + ph - kh - 2f * s));
            RectF krf = new RectF(kx, ky, kx + kw, ky + kh);
            c.drawRoundRect(krf, kh * 0.5f, kh * 0.5f, pillBgP);
            c.drawRoundRect(krf, kh * 0.5f, kh * 0.5f, pillBrP);
            c.drawText(vGlyphs[k], kx + kw * 0.5f, ky + kh * 0.5f - (vpFm.ascent + vpFm.descent) * 0.5f, vpLbl);
        }

        Paint legM = textPaint(pal.male, 10f * s * fs, true, Paint.Align.LEFT);
        Paint legF = textPaint(pal.female, 10f * s * fs, true, Paint.Align.LEFT);
        String sTypM = ui[NativeBridge.U_TYP_MALE];
        String sTypF = ui[NativeBridge.U_TYP_FEMALE];
        float legW = Math.min(pw - 12f * s, Math.max(legM.measureText(sTypM), legF.measureText(sTypF)) + 16f * s);
        float legH = 32f * s * Math.max(1f, fs * 0.92f);
        float legX = px0 + 5f * s;
        float legY = Math.max(py0 + 4f * s, py0 + ph - legH - 5f * s);
        RectF legRf = new RectF(legX, legY, legX + legW, legY + legH);
        c.drawRoundRect(legRf, 7f * s, 7f * s, pillBgP);
        c.drawRoundRect(legRf, 7f * s, 7f * s, pillBrP);
        c.drawText(ellipsizeText(sTypM, legM, legW - 12f * s), legX + 8f * s, legY + legH * 0.40f, legM);
        c.drawText(ellipsizeText(sTypF, legF, legW - 12f * s), legX + 8f * s, legY + legH * 0.84f, legF);

        if (nV == 0) {
            Paint emptyP = textPaint(pal.muted, 11.5f * s * fs, true, Paint.Align.CENTER);
            String msg = ellipsizeText(ui[NativeBridge.U_NA] + " · " + ui[NativeBridge.U_DET_NOSEG], emptyP, pw - 28f * s);
            float bw = Math.min(pw - 16f * s, emptyP.measureText(msg) + 22f * s);
            float bh = 28f * s * Math.max(1f, fs * 0.85f);
            float bx = px0 + (pw - bw) * 0.5f;
            float by = py0 + (ph - bh) * 0.5f;
            drawCardFrame(c, bx, by, bw, bh, 8f * s, ThemePalette.withAlpha(pal.cardBg, 230), pal.cardBorder);
            Paint.FontMetrics fm = emptyP.getFontMetrics();
            float ty = by + bh * 0.5f - (fm.ascent + fm.descent) * 0.5f;
            c.drawText(msg, bx + bw * 0.5f, ty, emptyP);
        }

        String safeLang = (lang != null) ? lang : "en";
        if (!Double.isNaN(res.f1OpenMedian) && !Double.isNaN(res.f2Median)) {
            float mx = px0 + (1f - (clamp((float) res.f2Median, f2Min, f2Max) - f2Min) / (f2Max - f2Min)) * pw;
            float my = py0 + ((clamp((float) res.f1OpenMedian, f1Min, f1Max) - f1Min) / (f1Max - f1Min)) * ph;
            c.drawCircle(mx, my, 8.2f * s, fillPaint(ThemePalette.withAlpha(pal.mint, 85)));
            c.drawCircle(mx, my, 5.5f * s, fillPaint(pal.needle));
            c.drawCircle(mx, my, 5.5f * s, strokePaint(pal.mint, 2.1f * s));
            String openLbl = String.format(Locale.US, UiStrings.openF1Fmt(safeLang), res.f1OpenMedian);
            Paint openP = textPaint(pal.text, 10.2f * s * fs, true, Paint.Align.CENTER);
            Paint.FontMetrics ofm = openP.getFontMetrics();
            float ow = Math.min(pw - 8f * s, openP.measureText(openLbl) + 14f * s);
            float oh = 18.5f * s * Math.max(1f, fs * 0.92f);
            float ox = clamp(mx - ow * 0.5f, px0 + 3f * s, Math.max(px0 + 3f * s, px0 + pw - ow - 3f * s));
            float oy = (my - oh - 9f * s >= py0 + 3f * s)
                ? (my - oh - 9f * s)
                : Math.min(py0 + ph - oh - 3f * s, my + 9f * s);
            RectF orf = new RectF(ox, oy, ox + ow, oy + oh);
            c.drawRoundRect(orf, oh * 0.5f, oh * 0.5f, fillPaint(ThemePalette.withAlpha(pal.cardBg, 242)));
            c.drawRoundRect(orf, oh * 0.5f, oh * 0.5f, strokePaint(pal.mint, 1.3f * s));
            c.drawText(ellipsizeText(openLbl, openP, ow - 8f * s),
                ox + ow * 0.5f, oy + oh * 0.5f - (ofm.ascent + ofm.descent) * 0.5f, openP);
        }

        if (hvIn && bestI >= 0 && bestD < 2000f * s * s) {
            float vx = px0 + (1f - (clamp(res.vowelF2[bestI], f2Min, f2Max) - f2Min) / (f2Max - f2Min)) * pw;
            float vy = py0 + ((clamp(res.vowelF1[bestI], f1Min, f1Max) - f1Min) / (f1Max - f1Min)) * ph;
            c.drawCircle(vx, vy, 6f * s, fillPaint(pal.mint));
            c.drawCircle(vx, vy, 6f * s, strokePaint(pal.needle, 2f * s));
            drawTooltip(c, vx, vy, x + w, y + h, s,
                String.format(Locale.US, UiStrings.vowelF1TipFmt(safeLang), res.vowelF1[bestI]),
                String.format(Locale.US, UiStrings.vowelF2TipFmt(safeLang), res.vowelF2[bestI]), pal);
        }
    }

    // -----------------------------------------------------------------------
    // 7. Interactive Formant Ladder (F1-F4) & Estimated Vocal Tract Length
    // -----------------------------------------------------------------------
    public static final class FormantLadderView extends View {
        private ThemePalette pal;
        private AnalysisResult res;
        private String[] ui;
        private final ChartTouchTracker touch = new ChartTouchTracker();

        public FormantLadderView(Context ctx, ThemePalette pal, AnalysisResult res, String[] ui) {
            super(ctx);
            this.pal = pal;
            this.res = res;
            this.ui = ui;
        }

        @Override
        protected void onMeasure(int wSpec, int hSpec) {
            setMeasuredDimension(resolveSize(pal.dp(320), wSpec), resolveSize(pal.sdp(340), hSpec));
        }

        @Override
        public boolean onTouchEvent(MotionEvent ev) {
            int r = touch.onTouch(this, ev, pal.density);
            return (r >= 0) ? (r == 1) : super.onTouchEvent(ev);
        }

        @Override
        protected void onDraw(Canvas c) {
            drawVtlLadder(c, 0f, 0f, getWidth(), getHeight(), pal, res, ui, touch.x, touch.y);
        }
    }

    public static void drawVtlLadder(Canvas c, float x, float y, float w, float h, ThemePalette pal,
                                     AnalysisResult res, String[] ui, float touchX, float touchY) {
        if (res == null || ui == null || ui.length < NativeBridge.U_KEY_COUNT) return;
        float s = pal.density;
        float fs = Math.min(1.25f, pal.fontScale);
        drawRadianceCardFrame(c, x, y, w, h, 12f * s, pal.chartBg, pal.cardBorder, pal, 0.48f);

        float ml = 48f * s, mr = 20f * s, mt = 38f * s;
        float px0 = x + ml, pw = Math.max(40f, w - ml - mr);
        Paint titleP = textPaint(pal.text, 12.5f * s * fs, true, Paint.Align.LEFT);
        c.drawText(ellipsizeText(ui[NativeBridge.U_CHART_RES], titleP, w - ml - mr), px0, y + 22f * s, titleP);

        final String[] ids = { "F1", "F2", "F3", "F4" };
        final double[] mns = { 500.0, 1420.0, 2480.0, 3480.0 };
        final double[] fns = { 620.0, 1720.0, 2900.0, 4050.0 };
        final double[] spks = { res.f1Median, res.f2Median, res.f3Median, res.f4Median };
        final double[] tops = { 1000.0, 2600.0, 3500.0, 4700.0 };

        float ladderH = Math.max(125f * s, (h - 150f * s));
        float step = ladderH / 4f;
        int hvRow = -1;

        Paint mp = textPaint(pal.male, 9.5f * s * fs, false, Paint.Align.RIGHT);
        Paint fp = textPaint(pal.female, 9.5f * s * fs, false, Paint.Align.LEFT);
        for (int i = 0; i < 4; ++i) {
            float ry = y + mt + i * step + step * 0.5f;
            if (touchX >= px0 - 20f * s && touchX <= px0 + pw && Math.abs(touchY - ry) <= step * 0.48f) {
                hvRow = i;
                drawCardFrame(c, px0 - 6f * s, ry - 18f * s, pw + 12f * s, 36f * s, 6f * s,
                    ThemePalette.blend(pal.chartBg, pal.grid, 0.45f), pal.grid);
            }
            c.drawText(ids[i], px0 - 28f * s, ry + 4f * s, textPaint(pal.text, 12f * s * fs, true, Paint.Align.LEFT));
            c.drawLine(px0, ry, px0 + pw, ry, strokePaint(pal.grid, 3f * s));

            float xm = px0 + (float) (mns[i] / tops[i]) * pw;
            float xf = px0 + (float) (fns[i] / tops[i]) * pw;
            c.drawCircle(xm, ry, 4.8f * s, fillPaint(pal.male));
            String mTxt = "M:" + Math.round(mns[i]);
            float mX = Math.max(px0 + mp.measureText(mTxt), xm - 7f * s);
            c.drawText(mTxt, mX, ry - 8f * s, mp);
            c.drawCircle(xf, ry, 4.8f * s, fillPaint(pal.female));
            String fTxt = "F:" + Math.round(fns[i]);
            float fX = Math.min(px0 + pw - fp.measureText(fTxt), xf + 7f * s);
            c.drawText(fTxt, fX, ry - 8f * s, fp);

            if (!Double.isNaN(spks[i]) && spks[i] > 0.0) {
                float xs = px0 + clamp((float) (spks[i] / tops[i]), 0.02f, 0.98f) * pw;
                c.drawCircle(xs, ry, 8.5f * s, fillPaint(ThemePalette.withAlpha(pal.mint, 90)));
                c.drawCircle(xs, ry, 4.8f * s, fillPaint(pal.needle));
                Paint yP = textPaint(pal.mint, 10f * s * fs, true, Paint.Align.CENTER);
                String yLbl = ellipsizeText(ui[NativeBridge.U_YOU_WORD] + ": " + Math.round(spks[i]) + " Hz", yP, pw - 8f * s);
                float yx = clampCenterTextX(xs, yLbl, yP, px0, px0 + pw);
                c.drawText(yLbl, yx, ry + 17f * s, yP);
            }
        }

        // Vocal Tract Length scale bar
        float vy = y + mt + ladderH + 22f * s;
        Paint vSubP = textPaint(pal.text, 12f * s * fs, true, Paint.Align.LEFT);
        c.drawText(ellipsizeText(ui[NativeBridge.U_VTL_SUB], vSubP, w - ml - mr), px0, vy - 10f * s, vSubP);
        final float vLo = 13.0f, vHi = 19.0f;
        float x135 = px0 + clamp((13.5f - vLo) / (vHi - vLo), 0f, 1f) * pw;
        float x154 = px0 + clamp((15.4f - vLo) / (vHi - vLo), 0f, 1f) * pw;
        float x163 = px0 + clamp((16.3f - vLo) / (vHi - vLo), 0f, 1f) * pw;
        float x185 = px0 + clamp((18.5f - vLo) / (vHi - vLo), 0f, 1f) * pw;
        c.drawRect(x135, vy, x154, vy + 14f * s, fillPaint(ThemePalette.blend(pal.chartBg, pal.female, 0.38f)));
        c.drawRect(x154, vy, x163, vy + 14f * s, fillPaint(ThemePalette.blend(pal.chartBg, pal.overlap, 0.38f)));
        c.drawRect(x163, vy, x185, vy + 14f * s, fillPaint(ThemePalette.blend(pal.chartBg, pal.male, 0.38f)));

        Paint vp = textPaint(pal.muted, 9.5f * s * fs, false, Paint.Align.CENTER);
        for (int i = 0; i < 6; ++i) {
            float cm = 13.5f + i;
            float xc = px0 + clamp((cm - vLo) / (vHi - vLo), 0f, 1f) * pw;
            String tStr = (i == 5) ? String.format(Locale.US, "%.1f cm", cm) : String.format(Locale.US, "%.1f", cm);
            c.drawText(tStr, clampCenterTextX(xc, tStr, vp, px0, x + w - 6f * s), vy + 28f * s, vp);
        }
        if (!Double.isNaN(res.vtlCm) && res.vtlCm > 0.0) {
            float xv = px0 + clamp(((float) res.vtlCm - vLo) / (vHi - vLo), 0f, 1f) * pw;
            drawContrastNeedle(c, xv, vy - 3f * s, vy + 17f * s, 3f * s, 2f * s, s, pal);
            String vtlStr = String.format(Locale.US, "%.2f cm", res.vtlCm);
            Paint vtlP = textPaint(pal.mint, 11f * s * fs, true, Paint.Align.CENTER);
            float vtx = clampCenterTextX(xv, vtlStr, vtlP, px0, px0 + pw);
            c.drawText(vtlStr, vtx, vy + 43f * s, vtlP);
        }

        if (hvRow >= 0) {
            String l1 = !Double.isNaN(spks[hvRow]) && spks[hvRow] > 0
                ? String.format(Locale.US, "%s: %.0f Hz", ids[hvRow], spks[hvRow])
                : ids[hvRow] + ": " + ui[NativeBridge.U_NA];
            String l2 = String.format(Locale.US, "F ~%.0f Hz  |  M ~%.0f Hz", fns[hvRow], mns[hvRow]);
            drawTooltip(c, touchX, touchY, x + w, y + h, s, l1, l2, pal);
        }
    }

}
