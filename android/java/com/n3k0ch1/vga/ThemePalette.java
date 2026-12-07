package com.n3k0ch1.vga;

import android.content.Context;
import android.content.res.ColorStateList;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.ColorFilter;
import android.graphics.LinearGradient;
import android.graphics.Outline;
import android.graphics.Paint;
import android.graphics.PixelFormat;
import android.graphics.RadialGradient;
import android.graphics.Rect;
import android.graphics.RectF;
import android.graphics.Shader;
import android.graphics.drawable.Drawable;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.RippleDrawable;
import android.util.DisplayMetrics;

public final class ThemePalette {
    public final boolean dark;
    public final float density;
    public final float fontScale;
    public final float layoutScale;

    public final int winBg;
    public final int headerBg;
    public final int headerLine;
    public final int cardBg;
    public final int cardBorder;
    public final int rowAlt;
    public final int pillBg;
    public final int sumBg;
    public final int sumBorder;
    public final int chartBg;
    public final int grid;
    public final int primaryBg;
    public final int primaryHov;
    public final int secBg;
    public final int secHov;
    public final int tabAct;
    public final int text;
    public final int muted;
    public final int female;
    public final int femaleGlow;
    public final int femaleBg;
    public final int male;
    public final int maleGlow;
    public final int maleBg;
    public final int irisGlow;
    public final int overlap;
    public final int overlapBg;
    public final int purpleBg;
    public final int purpleTxt;
    public final int mint;
    public final int green;
    public final int greenBg;
    public final int coral;
    public final int coralBg;
    public final int needle;
    public final int overlayScrim;

    public ThemePalette(Context ctx, boolean darkMode) {
        this(ctx.getResources().getDisplayMetrics().density, darkMode,
             clampFontScale(ctx.getResources().getConfiguration().fontScale));
    }

    private static float clampFontScale(float fs) {
        if (fs <= 0f) return 1.0f;
        if (fs < 0.85f) return 0.85f;
        if (fs > 1.50f) return 1.50f;
        return fs;
    }

    public static ThemePalette forBitmap1x(boolean darkMode) {
        return new ThemePalette(1.0f, darkMode, 1.0f);
    }

    private ThemePalette(float densityVal, boolean darkMode, float sysFontScale) {
        this.dark = darkMode;
        this.density = densityVal;
        this.fontScale = sysFontScale;
        this.layoutScale = 1.0f + Math.max(0.0f, this.fontScale - 1.0f) * 0.42f;

        if (darkMode) {
            winBg        = Color.rgb(13, 15, 23);
            headerBg     = Color.rgb(19, 22, 33);
            headerLine   = Color.rgb(43, 50, 70);
            cardBg       = Color.rgb(25, 29, 43);
            cardBorder   = Color.rgb(52, 60, 84);
            rowAlt       = Color.rgb(20, 24, 36);
            pillBg       = Color.rgb(34, 40, 58);
            sumBg        = Color.rgb(28, 32, 54);
            sumBorder    = Color.rgb(98, 96, 186);
            chartBg      = Color.rgb(16, 19, 29);
            grid         = Color.rgb(45, 53, 74);
            primaryBg    = Color.rgb(99, 102, 241);
            primaryHov   = Color.rgb(129, 140, 248);
            secBg        = Color.rgb(38, 44, 62);
            secHov       = Color.rgb(54, 61, 84);
            tabAct       = Color.rgb(42, 49, 70);
            text         = Color.rgb(242, 245, 252);
            muted        = Color.rgb(162, 172, 196);
            female       = Color.rgb(244, 114, 182);
            femaleGlow   = Color.rgb(244, 92, 174);
            femaleBg     = Color.rgb(78, 34, 64);
            male         = Color.rgb(88, 172, 254);
            maleGlow     = Color.rgb(56, 162, 255);
            maleBg       = Color.rgb(26, 56, 92);
            irisGlow     = Color.rgb(139, 92, 246);
            overlap      = Color.rgb(245, 176, 65);
            overlapBg    = Color.rgb(72, 54, 28);
            purpleBg     = Color.rgb(66, 42, 98);
            purpleTxt    = Color.rgb(198, 152, 252);
            mint         = Color.rgb(84, 220, 186);
            green        = Color.rgb(52, 211, 153);
            greenBg      = Color.rgb(24, 62, 52);
            coral        = Color.rgb(244, 76, 94);
            coralBg      = Color.rgb(78, 30, 38);
            needle       = Color.rgb(255, 255, 255);
            overlayScrim = Color.argb(192, 8, 10, 16);
        } else {
            winBg        = Color.rgb(242, 245, 253);
            headerBg     = Color.rgb(255, 255, 255);
            headerLine   = Color.rgb(218, 225, 241);
            cardBg       = Color.rgb(255, 255, 255);
            cardBorder   = Color.rgb(216, 223, 240);
            rowAlt       = Color.rgb(243, 246, 253);
            pillBg       = Color.rgb(236, 240, 250);
            sumBg        = Color.rgb(244, 243, 255);
            sumBorder    = Color.rgb(162, 158, 242);
            chartBg      = Color.rgb(249, 251, 255);
            grid         = Color.rgb(216, 223, 238);
            primaryBg    = Color.rgb(79, 70, 229);
            primaryHov   = Color.rgb(99, 102, 241);
            secBg        = Color.rgb(236, 240, 249);
            secHov       = Color.rgb(221, 227, 242);
            tabAct       = Color.rgb(234, 237, 252);
            text         = Color.rgb(20, 26, 43);
            muted        = Color.rgb(84, 95, 118);
            female       = Color.rgb(220, 38, 120);
            femaleGlow   = Color.rgb(246, 72, 158);
            femaleBg     = Color.rgb(254, 231, 243);
            male         = Color.rgb(34, 104, 226);
            maleGlow     = Color.rgb(58, 146, 255);
            maleBg       = Color.rgb(226, 240, 255);
            irisGlow     = Color.rgb(139, 92, 246);
            overlap      = Color.rgb(196, 116, 6);
            overlapBg    = Color.rgb(254, 243, 214);
            purpleBg     = Color.rgb(241, 232, 255);
            purpleTxt    = Color.rgb(124, 58, 237);
            mint         = Color.rgb(13, 148, 136);
            green        = Color.rgb(21, 128, 61);
            greenBg      = Color.rgb(214, 250, 231);
            coral        = Color.rgb(220, 38, 56);
            coralBg      = Color.rgb(254, 228, 234);
            needle       = Color.rgb(20, 26, 43);
            overlayScrim = Color.argb(148, 16, 20, 34);
        }
    }

    public int dp(float v) {
        return Math.round(v * density);
    }

    public int sdp(float v) {
        return Math.round(v * density * layoutScale);
    }

    public float sp(float baseSp) {
        return baseSp;
    }

    public float pxSp(float baseSp) {
        return baseSp * fontScale * density;
    }

    public static int blend(int c1, int c2, float t) {
        if (t <= 0f) return c1;
        if (t >= 1f) return c2;
        int r = Math.round(Color.red(c1) + (Color.red(c2) - Color.red(c1)) * t);
        int g = Math.round(Color.green(c1) + (Color.green(c2) - Color.green(c1)) * t);
        int b = Math.round(Color.blue(c1) + (Color.blue(c2) - Color.blue(c1)) * t);
        return Color.rgb(r, g, b);
    }

    public static int withAlpha(int color, int alpha) {
        return Color.argb(alpha, Color.red(color), Color.green(color), Color.blue(color));
    }

    public GradientDrawable roundRect(int fill, int stroke, float strokeDp, float radiusDp) {
        GradientDrawable d = new GradientDrawable();
        d.setShape(GradientDrawable.RECTANGLE);
        d.setColor(fill);
        d.setCornerRadius(dp(radiusDp));
        if (strokeDp > 0 && stroke != 0) {
            d.setStroke(Math.max(1, dp(strokeDp)), stroke);
        }
        return d;
    }

    public Drawable rippleRoundRect(int fill, int stroke, float strokeDp, float radiusDp) {
        GradientDrawable base = roundRect(fill, stroke, strokeDp, radiusDp);
        int rcol = dark ? Color.argb(46, 255, 255, 255) : Color.argb(32, 0, 0, 0);
        return new RippleDrawable(ColorStateList.valueOf(rcol), base, base);
    }

    public GradientDrawable studioCard(int fill, int stroke, float strokeDp, float radiusDp) {
        int topC = dark ? blend(fill, Color.WHITE, 0.045f) : fill;
        int botC = dark ? blend(fill, Color.BLACK, 0.14f) : blend(fill, winBg, 0.25f);
        GradientDrawable d = new GradientDrawable(
            GradientDrawable.Orientation.TOP_BOTTOM,
            new int[] { topC, botC }
        );
        d.setShape(GradientDrawable.RECTANGLE);
        d.setCornerRadius(dp(radiusDp));
        if (strokeDp > 0 && stroke != 0) {
            d.setStroke(Math.max(1, dp(strokeDp)), stroke);
        }
        return d;
    }

    public Drawable rippleStudioCard(int fill, int stroke, float strokeDp, float radiusDp) {
        GradientDrawable base = studioCard(fill, stroke, strokeDp, radiusDp);
        int rcol = dark ? Color.argb(46, 255, 255, 255) : Color.argb(32, 0, 0, 0);
        return new RippleDrawable(ColorStateList.valueOf(rcol), base, base);
    }

    public Drawable auroraWindowBg() {
        return new Drawable() {
            private final Paint baseP = new Paint();
            private final Paint gLP = new Paint(Paint.ANTI_ALIAS_FLAG);
            private final Paint gRP = new Paint(Paint.ANTI_ALIAS_FLAG);
            private final Paint gMP = new Paint(Paint.ANTI_ALIAS_FLAG);
            private int cw = -1, ch = -1;

            @Override
            public void draw(Canvas c) {
                Rect b = getBounds();
                int w = b.width(), h = b.height();
                if (w <= 0 || h <= 0) return;
                baseP.setColor(winBg);
                c.drawRect(b, baseP);
                if (w != cw || h != ch) {
                    cw = w;
                    ch = h;
                    float rad = Math.max(w * 0.62f, 220f * density);
                    int aLR = dark ? 28 : 28;
                    int aMid = dark ? 18 : 18;
                    gLP.setShader(new RadialGradient(b.left + w * 0.14f, b.top + h * 0.16f, rad,
                        new int[]{ withAlpha(femaleGlow, aLR), 0x00000000 }, null, Shader.TileMode.CLAMP));
                    gRP.setShader(new RadialGradient(b.left + w * 0.86f, b.top + h * 0.16f, rad,
                        new int[]{ withAlpha(maleGlow, aLR), 0x00000000 }, null, Shader.TileMode.CLAMP));
                    gMP.setShader(new RadialGradient(b.left + w * 0.50f, b.bottom - h * 0.08f, rad,
                        new int[]{ withAlpha(irisGlow, aMid), 0x00000000 }, null, Shader.TileMode.CLAMP));
                }
                c.drawRect(b, gLP);
                c.drawRect(b, gRP);
                c.drawRect(b, gMP);
            }

            @Override public void setAlpha(int alpha) {}
            @Override public void setColorFilter(ColorFilter cf) {}
            @Override public int getOpacity() { return PixelFormat.OPAQUE; }
        };
    }

    public Drawable radianceCard(final int fill, final int stroke, final float strokeDp,
                                 final float radiusDp, final float strength) {
        final float radPx = dp(radiusDp);
        final float swPx = (strokeDp > 0f && stroke != 0) ? Math.max(1f, dp(strokeDp)) : 0f;
        final int topC = dark ? blend(fill, Color.WHITE, 0.05f) : fill;
        final int botC = dark ? blend(fill, Color.BLACK, 0.18f) : blend(fill, winBg, 0.22f);
        return new Drawable() {
            private final Paint fillP = new Paint(Paint.ANTI_ALIAS_FLAG);
            private final Paint gLP = new Paint(Paint.ANTI_ALIAS_FLAG);
            private final Paint gRP = new Paint(Paint.ANTI_ALIAS_FLAG);
            private final Paint gMP = new Paint(Paint.ANTI_ALIAS_FLAG);
            private final Paint sheenP = new Paint(Paint.ANTI_ALIAS_FLAG);
            private final Paint specP = new Paint(Paint.ANTI_ALIAS_FLAG);
            private final Paint borderP = new Paint(Paint.ANTI_ALIAS_FLAG);
            private final RectF rf = new RectF();
            private final RectF rfInner = new RectF();
            private int cw = -1, ch = -1;

            {
                fillP.setStyle(Paint.Style.FILL);
                gLP.setStyle(Paint.Style.FILL);
                gRP.setStyle(Paint.Style.FILL);
                gMP.setStyle(Paint.Style.FILL);
                sheenP.setStyle(Paint.Style.FILL);
                specP.setStyle(Paint.Style.STROKE);
                specP.setStrokeCap(Paint.Cap.ROUND);
                specP.setStrokeWidth(Math.max(1f, 1.25f * density));
                borderP.setStyle(Paint.Style.STROKE);
                borderP.setStrokeWidth(swPx);
                borderP.setColor(stroke);
            }

            @Override
            public void draw(Canvas c) {
                Rect b = getBounds();
                int w = b.width(), h = b.height();
                if (w <= 2 || h <= 2) return;
                float inset = swPx * 0.5f;
                rf.set(b.left + inset, b.top + inset, b.right - inset, b.bottom - inset);
                rfInner.set(b.left + swPx, b.top + swPx, b.right - swPx, b.bottom - swPx);
                float sx0 = b.left + Math.max(radPx * 0.68f, swPx + 2f * density);
                float sx1 = b.right - Math.max(radPx * 0.68f, swPx + 2f * density);
                if (w != cw || h != ch) {
                    cw = w;
                    ch = h;
                    fillP.setShader(new LinearGradient(0f, b.top, 0f, b.bottom, topC, botC, Shader.TileMode.CLAMP));
                    float gradRad = Math.max(w * 0.56f, 150f * density);
                    float offX = Math.min(w * 0.22f, 96f * density);
                    float offY = Math.min(h * 0.32f, 44f * density);
                    int aLR = Math.max(0, Math.min(255, Math.round((dark ? 48f : 40f) * strength)));
                    int aMid = Math.max(0, Math.min(255, Math.round((dark ? 24f : 20f) * strength)));
                    gLP.setShader(new RadialGradient(b.left + offX, b.top + offY, gradRad,
                        new int[]{ withAlpha(femaleGlow, aLR), 0x00000000 }, null, Shader.TileMode.CLAMP));
                    gRP.setShader(new RadialGradient(b.right - offX, b.top + offY, gradRad,
                        new int[]{ withAlpha(maleGlow, aLR), 0x00000000 }, null, Shader.TileMode.CLAMP));
                    gMP.setShader(new RadialGradient(b.left + w * 0.5f, b.bottom - 10f * density, gradRad * 0.85f,
                        new int[]{ withAlpha(irisGlow, aMid), 0x00000000 }, null, Shader.TileMode.CLAMP));
                    float sheenH = Math.max(12f * density, Math.min(h * 0.34f, 28f * density));
                    sheenP.setShader(new LinearGradient(0f, b.top + swPx, 0f, b.top + swPx + sheenH,
                        withAlpha(Color.WHITE, dark ? 15 : 115), 0x00FFFFFF, Shader.TileMode.CLAMP));
                    if (sx1 > sx0 + 4f) {
                        int specPeak = withAlpha(Color.WHITE, dark ? 72 : 228);
                        specP.setShader(new LinearGradient(sx0, 0f, sx1, 0f,
                            new int[]{ 0x00FFFFFF, specPeak, specPeak, 0x00FFFFFF },
                            new float[]{ 0f, 0.22f, 0.78f, 1f }, Shader.TileMode.CLAMP));
                    }
                }
                c.drawRoundRect(rf, radPx, radPx, fillP);
                if (rfInner.width() > 4f && rfInner.height() > 4f) {
                    float ir = Math.max(0f, radPx - swPx);
                    if (strength > 0.01f) {
                        c.drawRoundRect(rfInner, ir, ir, gLP);
                        c.drawRoundRect(rfInner, ir, ir, gRP);
                        c.drawRoundRect(rfInner, ir, ir, gMP);
                    }
                    c.drawRoundRect(rfInner, ir, ir, sheenP);
                }
                if (swPx > 0f) {
                    c.drawRoundRect(rf, radPx, radPx, borderP);
                }
                if (sx1 > sx0 + 6f * density) {
                    float sy = b.top + swPx + density * 0.70f;
                    c.drawLine(sx0, sy, sx1, sy, specP);
                }
            }

            @Override
            public void getOutline(Outline outline) {
                Rect b = getBounds();
                if (!b.isEmpty()) {
                    outline.setRoundRect(b, radPx);
                    outline.setAlpha(dark ? 0.45f : 0.26f);
                }
            }

            @Override public void setAlpha(int alpha) {}
            @Override public void setColorFilter(ColorFilter cf) {}
            @Override public int getOpacity() { return PixelFormat.TRANSLUCENT; }
        };
    }

    public Drawable rippleRadianceCard(int fill, int stroke, float strokeDp, float radiusDp, float strength) {
        Drawable content = radianceCard(fill, stroke, strokeDp, radiusDp, strength);
        GradientDrawable mask = roundRect(Color.WHITE, 0, 0f, radiusDp);
        int rcol = dark ? Color.argb(46, 255, 255, 255) : Color.argb(32, 0, 0, 0);
        return new RippleDrawable(ColorStateList.valueOf(rcol), content, mask);
    }

    public GradientDrawable f2mGradient(float radiusDp) {
        int midL = blend(female, overlap, 0.45f);
        int midR = blend(male, overlap, 0.45f);
        GradientDrawable d = new GradientDrawable(
            GradientDrawable.Orientation.LEFT_RIGHT,
            new int[] { female, midL, midR, male }
        );
        d.setCornerRadius(dp(radiusDp));
        return d;
    }
}
