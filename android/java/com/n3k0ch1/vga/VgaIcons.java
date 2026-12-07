package com.n3k0ch1.vga;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.ColorFilter;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.PixelFormat;
import android.graphics.Rect;
import android.graphics.RectF;
import android.graphics.drawable.Drawable;
import android.util.LruCache;

public final class VgaIcons {
    public static final int ICON_OVERVIEW = 1;
    public static final int ICON_COACH = 2;
    public static final int ICON_PITCH = 3;
    public static final int ICON_RESONANCE = 4;
    public static final int ICON_DETAILS = 5;
    public static final int ICON_PLAY = 6;
    public static final int ICON_STOP = 7;
    public static final int ICON_SETTINGS = 8;
    public static final int ICON_MIC = 9;
    public static final int ICON_LOCK = 10;
    public static final int ICON_HELP = 11;
    public static final int ICON_EXPORT = 12;
    public static final int ICON_FOLDER = 13;
    public static final int ICON_SHARE = 14;
    public static final int ICON_SAVE = 15;
    public static final int ICON_COPY = 16;
    public static final int ICON_BRAND = 17;
    public static final int ICON_PAUSE = 18;
    public static final int ICON_SUN = 19;
    public static final int ICON_MOON = 20;
    public static final int ICON_GLOBE = 21;

    private static final LruCache<String, Bitmap> ICON_CACHE = new LruCache<String, Bitmap>(96);

    private static Bitmap getOrRenderBitmap(int iconId, int sizePx, int color, int bgCutout) {
        final int sz = Math.max(12, Math.min(512, sizePx));
        if (iconId == ICON_BRAND) {
            return getOrRenderBrandBitmap(sz);
        }
        final String key = iconId + ":" + sz + ":" + color + ":" + bgCutout;
        synchronized (ICON_CACHE) {
            Bitmap cached = ICON_CACHE.get(key);
            if (cached != null && !cached.isRecycled()) {
                return cached;
            }
        }
        Bitmap bmp = Bitmap.createBitmap(sz, sz, Bitmap.Config.ARGB_8888);
        Canvas c = new Canvas(bmp);
        float s = sz / 24.0f;
        c.scale(s, s);
        drawIcon24(c, iconId, color, bgCutout);
        synchronized (ICON_CACHE) {
            ICON_CACHE.put(key, bmp);
        }
        return bmp;
    }

    public static Drawable make(final int iconId, final int sizePx, final int color, final int bgCutout) {
        final int sz = Math.max(12, sizePx);
        final Bitmap bmp = getOrRenderBitmap(iconId, sz, color, bgCutout);
        return new Drawable() {
            private final Paint bmpPaint = new Paint(Paint.ANTI_ALIAS_FLAG | Paint.FILTER_BITMAP_FLAG);
            private final Rect dstRect = new Rect();

            @Override
            public int getIntrinsicWidth() { return sz; }

            @Override
            public int getIntrinsicHeight() { return sz; }

            @Override
            public void draw(Canvas canvas) {
                Rect b = getBounds();
                if (b.width() > 0 && b.height() > 0) {
                    dstRect.set(b);
                } else {
                    dstRect.set(0, 0, sz, sz);
                }
                canvas.drawBitmap(bmp, null, dstRect, bmpPaint);
            }

            @Override public void setAlpha(int alpha) { bmpPaint.setAlpha(Math.max(0, Math.min(255, alpha))); invalidateSelf(); }
            @Override public void setColorFilter(ColorFilter cf) { bmpPaint.setColorFilter(cf); invalidateSelf(); }
            @SuppressWarnings("deprecation")
            @Override public int getOpacity() { return PixelFormat.TRANSLUCENT; }
        };
    }

    public static void drawIcon24(Canvas c, int id, int col, int cutout) {
        Paint p = new Paint(Paint.ANTI_ALIAS_FLAG);
        p.setColor(col);

        if (id == ICON_OVERVIEW) {
            p.setStyle(Paint.Style.FILL);
            c.drawRoundRect(new RectF(3.5f, 3.5f, 10.5f, 10.5f), 2f, 2f, p);
            c.drawRoundRect(new RectF(13.5f, 3.5f, 20.5f, 10.5f), 2f, 2f, p);
            c.drawRoundRect(new RectF(3.5f, 13.5f, 10.5f, 20.5f), 2f, 2f, p);
            c.drawRoundRect(new RectF(13.5f, 13.5f, 20.5f, 20.5f), 2f, 2f, p);
        } else if (id == ICON_COACH) {
            p.setStyle(Paint.Style.FILL);
            Path path = new Path();
            for (int i = 0; i < 10; ++i) {
                double ang = -Math.PI * 0.5 + i * (Math.PI / 5.0);
                double rad = (i % 2 == 0) ? 9.5 : 4.2;
                float x = 12f + (float) (rad * Math.cos(ang));
                float y = 12.2f + (float) (rad * Math.sin(ang));
                if (i == 0) path.moveTo(x, y); else path.lineTo(x, y);
            }
            path.close();
            c.drawPath(path, p);
        } else if (id == ICON_PITCH) {
            p.setStyle(Paint.Style.STROKE);
            p.setStrokeWidth(2.3f);
            p.setStrokeCap(Paint.Cap.ROUND);
            p.setStrokeJoin(Paint.Join.ROUND);
            Path path = new Path();
            path.moveTo(3f, 13.5f);
            path.lineTo(7.5f, 6.5f);
            path.lineTo(13f, 17.5f);
            path.lineTo(17.5f, 8f);
            path.lineTo(21f, 13.5f);
            c.drawPath(path, p);
        } else if (id == ICON_RESONANCE) {
            p.setStyle(Paint.Style.STROKE);
            p.setStrokeWidth(2.2f);
            c.drawCircle(12f, 12f, 8f, p);
            p.setStyle(Paint.Style.FILL);
            c.drawCircle(12f, 12f, 3.3f, p);
        } else if (id == ICON_DETAILS) {
            p.setStyle(Paint.Style.STROKE);
            p.setStrokeWidth(2.3f);
            p.setStrokeCap(Paint.Cap.ROUND);
            c.drawLine(4.5f, 6.5f, 19.5f, 6.5f, p);
            c.drawLine(4.5f, 12f, 19.5f, 12f, p);
            c.drawLine(4.5f, 17.5f, 14.5f, 17.5f, p);
        } else if (id == ICON_PLAY) {
            p.setStyle(Paint.Style.FILL);
            Path path = new Path();
            path.moveTo(7f, 5f);
            path.lineTo(19f, 12f);
            path.lineTo(7f, 19f);
            path.close();
            c.drawPath(path, p);
        } else if (id == ICON_STOP) {
            p.setStyle(Paint.Style.FILL);
            c.drawRoundRect(new RectF(6f, 6f, 18f, 18f), 2.5f, 2.5f, p);
        } else if (id == ICON_SETTINGS) {
            p.setStyle(Paint.Style.STROKE);
            p.setStrokeWidth(2.6f);
            p.setStrokeCap(Paint.Cap.ROUND);
            for (int k = 0; k < 4; ++k) {
                double ang = k * (Math.PI / 4.0);
                float dx = (float) (8.6 * Math.cos(ang));
                float dy = (float) (8.6 * Math.sin(ang));
                c.drawLine(12f - dx, 12f - dy, 12f + dx, 12f + dy, p);
            }
            p.setStyle(Paint.Style.FILL);
            c.drawCircle(12f, 12f, 6.3f, p);
            p.setColor(cutout != 0 ? cutout : Color.rgb(38, 38, 43));
            c.drawCircle(12f, 12f, 2.8f, p);
        } else if (id == ICON_MIC) {
            p.setStyle(Paint.Style.FILL);
            c.drawRoundRect(new RectF(8.5f, 2.5f, 15.5f, 13.5f), 3.5f, 3.5f, p);
            p.setStyle(Paint.Style.STROKE);
            p.setStrokeWidth(2.1f);
            p.setStrokeCap(Paint.Cap.ROUND);
            c.drawArc(new RectF(5.5f, 6.5f, 18.5f, 17f), 0f, 180f, false, p);
            c.drawLine(12f, 17f, 12f, 21f, p);
            c.drawLine(8f, 21f, 16f, 21f, p);
        } else if (id == ICON_LOCK) {
            p.setStyle(Paint.Style.STROKE);
            p.setStrokeWidth(2.1f);
            c.drawArc(new RectF(7.5f, 3.5f, 16.5f, 13.5f), 180f, 180f, false, p);
            p.setStyle(Paint.Style.FILL);
            c.drawRoundRect(new RectF(5.5f, 10f, 18.5f, 20.5f), 3f, 3f, p);
        } else if (id == ICON_HELP) {
            p.setStyle(Paint.Style.STROKE);
            p.setStrokeWidth(1.9f);
            c.drawCircle(12f, 12f, 8.8f, p);
            p.setStyle(Paint.Style.FILL);
            p.setTextAlign(Paint.Align.CENTER);
            p.setTextSize(12.5f);
            p.setFakeBoldText(true);
            c.drawText("?", 12f, 16.4f, p);
        } else if (id == ICON_EXPORT) {
            p.setStyle(Paint.Style.STROKE);
            p.setStrokeWidth(2.1f);
            p.setStrokeCap(Paint.Cap.ROUND);
            p.setStrokeJoin(Paint.Join.ROUND);
            c.drawLine(5f, 15.5f, 5f, 19.5f, p);
            c.drawLine(5f, 19.5f, 19f, 19.5f, p);
            c.drawLine(19f, 19.5f, 19f, 15.5f, p);
            c.drawLine(12f, 15f, 12f, 4.5f, p);
            c.drawLine(8f, 8.5f, 12f, 4.5f, p);
            c.drawLine(16f, 8.5f, 12f, 4.5f, p);
        } else if (id == ICON_FOLDER) {
            p.setStyle(Paint.Style.FILL);
            Path path = new Path();
            path.moveTo(3f, 7f);
            path.lineTo(3f, 18.5f);
            path.lineTo(21f, 18.5f);
            path.lineTo(21f, 8.5f);
            path.lineTo(12f, 8.5f);
            path.lineTo(10f, 6f);
            path.lineTo(4.5f, 6f);
            path.close();
            c.drawPath(path, p);
        } else if (id == ICON_SHARE) {
            p.setStyle(Paint.Style.STROKE);
            p.setStrokeWidth(2.0f);
            c.drawLine(8.2f, 10.8f, 15.8f, 6.2f, p);
            c.drawLine(8.2f, 13.2f, 15.8f, 17.8f, p);
            p.setStyle(Paint.Style.FILL);
            c.drawCircle(6.2f, 12f, 2.7f, p);
            c.drawCircle(17.5f, 5.2f, 2.7f, p);
            c.drawCircle(17.5f, 18.8f, 2.7f, p);
        } else if (id == ICON_SAVE) {
            p.setStyle(Paint.Style.STROKE);
            p.setStrokeWidth(2.1f);
            p.setStrokeCap(Paint.Cap.ROUND);
            p.setStrokeJoin(Paint.Join.ROUND);
            c.drawLine(12f, 4.5f, 12f, 15.2f, p);
            c.drawLine(8f, 11.2f, 12f, 15.2f, p);
            c.drawLine(16f, 11.2f, 12f, 15.2f, p);
            c.drawLine(5f, 19.5f, 19f, 19.5f, p);
        } else if (id == ICON_COPY) {
            p.setStyle(Paint.Style.STROKE);
            p.setStrokeWidth(2.0f);
            c.drawRoundRect(new RectF(8.5f, 8.5f, 19f, 20f), 2f, 2f, p);
            c.drawRoundRect(new RectF(4.5f, 4f, 14.5f, 15.5f), 2f, 2f, p);
        } else if (id == ICON_BRAND) {
            drawAppBadge(c, 0f, 0f, 24f);
        } else if (id == ICON_PAUSE) {
            p.setStyle(Paint.Style.FILL);
            c.drawRoundRect(new RectF(6.5f, 5f, 10.5f, 19f), 1.8f, 1.8f, p);
            c.drawRoundRect(new RectF(13.5f, 5f, 17.5f, 19f), 1.8f, 1.8f, p);
        } else if (id == ICON_SUN) {
            p.setStyle(Paint.Style.FILL);
            c.drawCircle(12f, 12f, 4.4f, p);
            p.setStyle(Paint.Style.STROKE);
            p.setStrokeWidth(2.1f);
            p.setStrokeCap(Paint.Cap.ROUND);
            for (int k = 0; k < 8; ++k) {
                double ang = k * (Math.PI / 4.0);
                float cs = (float) Math.cos(ang), sn = (float) Math.sin(ang);
                c.drawLine(12f + 6.8f * cs, 12f + 6.8f * sn, 12f + 9.6f * cs, 12f + 9.6f * sn, p);
            }
        } else if (id == ICON_MOON) {
            p.setStyle(Paint.Style.FILL);
            c.drawCircle(11.3f, 12.4f, 7.6f, p);
            p.setColor(cutout != 0 ? cutout : Color.rgb(236, 240, 249));
            c.drawCircle(14.8f, 9.2f, 6.4f, p);
        } else if (id == ICON_GLOBE) {
            p.setStyle(Paint.Style.STROKE);
            p.setStrokeCap(Paint.Cap.ROUND);
            p.setStrokeWidth(1.95f);
            c.drawCircle(12f, 12f, 8.6f, p);
            p.setStrokeWidth(1.65f);
            c.drawOval(new RectF(8.1f, 3.5f, 15.9f, 20.5f), p);
            c.drawLine(3.6f, 12f, 20.4f, 12f, p);
            p.setStrokeWidth(1.35f);
            c.drawLine(5.4f, 7.8f, 18.6f, 7.8f, p);
            c.drawLine(5.4f, 16.2f, 18.6f, 16.2f, p);
        }
    }

    private static double clamp01(double v) {
        return v < 0.0 ? 0.0 : (v > 1.0 ? 1.0 : v);
    }

    private static double sdRRect(double px, double py, double cx, double cy, double hx, double hy, double rad) {
        double qx = Math.abs(px - cx) - hx + rad;
        double qy = Math.abs(py - cy) - hy + rad;
        double ox = Math.max(qx, 0.0);
        double oy = Math.max(qy, 0.0);
        return Math.hypot(ox, oy) + Math.min(Math.max(qx, qy), 0.0) - rad;
    }

    private static Bitmap getOrRenderBrandBitmap(int sizePx) {
        final int sz = Math.max(12, Math.min(384, sizePx));
        final String key = "brand:" + sz;
        synchronized (ICON_CACHE) {
            Bitmap cached = ICON_CACHE.get(key);
            if (cached != null && !cached.isRecycled()) {
                return cached;
            }
        }

        final boolean showArcs = (sz >= 26);
        final double[][] barsArc = {
            {18.6, 2.20,  6.8, 255,154,212, 236, 64,150, 255, 77,166},
            {25.3, 2.20, 13.4, 245,182,255, 168, 85,247, 192,110,255},
            {32.0, 2.45, 19.2, 245,255,252,  45,212,191,  89,232,198},
            {38.7, 2.20, 13.4, 172,220,255,  99,102,241,  96,165,250},
            {45.4, 2.20,  6.8, 132,216,255,  37,104,238,  56,189,248}
        };
        final double[] smX = {14.0, 23.0, 32.0, 41.0, 50.0};
        final double[] smHw = {2.15, 2.15, 2.35, 2.15, 2.15};
        final double[] smHh = {7.5, 14.5, 20.5, 14.5, 7.5};

        final int ss = (sz <= 80) ? 2 : 1;
        final double invSs2 = 1.0 / (double) (ss * ss);
        final double pxScale = (sz * ss) / 64.0;
        final double aa = 0.85 / pxScale;
        final double halfAng = 0.52;
        final double scX = Math.cos(halfAng);
        final double scY = Math.sin(halfAng);

        final int[] pixels = new int[sz * sz];
        for (int py = 0; py < sz; ++py) {
            for (int px = 0; px < sz; ++px) {
                double accR = 0.0, accG = 0.0, accB = 0.0, accA = 0.0;
                for (int sy = 0; sy < ss; ++sy) {
                    double y = (py * ss + sy + 0.5) / pxScale;
                    for (int sx = 0; sx < ss; ++sx) {
                        double x = (px * ss + sx + 0.5) / pxScale;
                        double dOuter = sdRRect(x, y, 32.0, 32.0, 29.8, 29.8, 15.0);
                        double cov = clamp01(0.5 - dOuter / (2.0 * aa));
                        if (cov <= 0.001) continue;

                        double vy = clamp01(y / 64.0);
                        double cr = 22.0 + (10.0 - 22.0) * vy;
                        double cg = 26.0 + (12.0 - 26.0) * vy;
                        double cb = 46.0 + (22.0 - 46.0) * vy;

                        double dp = 1.0 - clamp01(Math.hypot(x - 11.5, y - 13.0) / 43.0);
                        double dbRad = 1.0 - clamp01(Math.hypot(x - 52.5, y - 51.0) / 43.0);
                        double dc = 1.0 - clamp01(Math.hypot(x - 32.0, y - 32.0) / 26.0);
                        double aP = dp * dp * 0.64;
                        cr = 255.0 - (255.0 - cr) * (1.0 - (255.0 / 255.0) * aP);
                        cg = 255.0 - (255.0 - cg) * (1.0 - (72.0 / 255.0) * aP);
                        cb = 255.0 - (255.0 - cb) * (1.0 - (160.0 / 255.0) * aP);
                        double aB = dbRad * dbRad * 0.64;
                        cr = 255.0 - (255.0 - cr) * (1.0 - (48.0 / 255.0) * aB);
                        cg = 255.0 - (255.0 - cg) * (1.0 - (164.0 / 255.0) * aB);
                        cb = 255.0 - (255.0 - cb) * (1.0 - (255.0 / 255.0) * aB);
                        double aC = dc * dc * 0.24;
                        cr = 255.0 - (255.0 - cr) * (1.0 - (139.0 / 255.0) * aC);
                        cg = 255.0 - (255.0 - cg) * (1.0 - (110.0 / 255.0) * aC);
                        cb = 255.0 - (255.0 - cb) * (1.0 - (255.0 / 255.0) * aC);

                        double dRing = Math.abs(Math.hypot(x - 32.0, y - 32.0) - 24.4);
                        if (dRing < 1.0) {
                            double aR = (1.0 - dRing) * 0.08;
                            cr = 255.0 - (255.0 - cr) * (1.0 - (220.0 / 255.0) * aR);
                            cg = 255.0 - (255.0 - cg) * (1.0 - (232.0 / 255.0) * aR);
                            cb = 255.0 - (255.0 - cb) * (1.0 - aR);
                        }

                        if (showArcs) {
                            for (int sIdx = 0; sIdx < 2; ++sIdx) {
                                double side = (sIdx == 0) ? -1.0 : 1.0;
                                double dx = (x - 32.0) * side;
                                double dy = Math.abs(y - 32.0);
                                double ang = Math.atan2(dy, dx);
                                double uArc, dArc;
                                if (ang <= halfAng) {
                                    uArc = ang / halfAng;
                                    double ht = 1.30 * (1.0 - 0.38 * uArc * uArc);
                                    dArc = Math.abs(Math.hypot(dx, dy) - 24.4) - ht;
                                } else {
                                    uArc = 1.0;
                                    double ht = 1.30 * 0.62;
                                    dArc = Math.hypot(dx - 24.4 * scX, dy - 24.4 * scY) - ht;
                                }
                                if (dArc < 5.5) {
                                    double u2 = uArc * uArc;
                                    double aglow = Math.exp(-Math.max(0.0, dArc) * 0.62) * 0.26 * (1.0 - 0.35 * u2);
                                    double acov = clamp01(0.5 - dArc / (2.0 * aa)) * (1.0 - 0.12 * u2);
                                    if (sIdx == 0) {
                                        cr = 255.0 - (255.0 - cr) * (1.0 - aglow);
                                        cg = 255.0 - (255.0 - cg) * (1.0 - (77.0 / 255.0) * aglow);
                                        cb = 255.0 - (255.0 - cb) * (1.0 - (166.0 / 255.0) * aglow);
                                        if (acov > 0.0) {
                                            double ar = 255.0 + (246.0 - 255.0) * u2;
                                            double ag = 192.0 + (88.0 - 192.0) * u2;
                                            double ab = 228.0 + (170.0 - 228.0) * u2;
                                            cr = cr * (1.0 - acov) + ar * acov;
                                            cg = cg * (1.0 - acov) + ag * acov;
                                            cb = cb * (1.0 - acov) + ab * acov;
                                        }
                                    } else {
                                        cr = 255.0 - (255.0 - cr) * (1.0 - (56.0 / 255.0) * aglow);
                                        cg = 255.0 - (255.0 - cg) * (1.0 - (189.0 / 255.0) * aglow);
                                        cb = 255.0 - (255.0 - cb) * (1.0 - (248.0 / 255.0) * aglow);
                                        if (acov > 0.0) {
                                            double ar = 188.0 + (52.0 - 188.0) * u2;
                                            double ag = 234.0 + (164.0 - 234.0) * u2;
                                            double ab = 255.0;
                                            cr = cr * (1.0 - acov) + ar * acov;
                                            cg = cg * (1.0 - acov) + ag * acov;
                                            cb = cb * (1.0 - acov) + ab * acov;
                                        }
                                    }
                                }
                            }
                        }

                        for (int i = 0; i < 5; ++i) {
                            double bx = showArcs ? barsArc[i][0] : smX[i];
                            double bhw = showArcs ? barsArc[i][1] : smHw[i];
                            double bhh = showArcs ? barsArc[i][2] : smHh[i];
                            double db = sdRRect(x, y, bx, 32.0, bhw, bhh, bhw);
                            if (db < 6.5) {
                                double bglow = Math.exp(-Math.max(0.0, db) * 0.55) * 0.28;
                                cr = 255.0 - (255.0 - cr) * (1.0 - (barsArc[i][9] / 255.0) * bglow);
                                cg = 255.0 - (255.0 - cg) * (1.0 - (barsArc[i][10] / 255.0) * bglow);
                                cb = 255.0 - (255.0 - cb) * (1.0 - (barsArc[i][11] / 255.0) * bglow);
                                double bcov = clamp01(0.5 - db / (2.0 * aa));
                                if (bcov > 0.0) {
                                    double bt = clamp01((y - (32.0 - bhh)) / (2.0 * bhh));
                                    double br = barsArc[i][3] + (barsArc[i][6] - barsArc[i][3]) * bt;
                                    double bg = barsArc[i][4] + (barsArc[i][7] - barsArc[i][4]) * bt;
                                    double bb = barsArc[i][5] + (barsArc[i][8] - barsArc[i][5]) * bt;
                                    double gleam = (1.0 - clamp01(bt / 0.35)) * (1.0 - clamp01(Math.abs(x - bx) / bhw) * 0.5) * 0.28;
                                    br = br * (1.0 - gleam) + 255.0 * gleam;
                                    bg = bg * (1.0 - gleam) + 255.0 * gleam;
                                    bb = bb * (1.0 - gleam) + 255.0 * gleam;
                                    cr = cr * (1.0 - bcov) + br * bcov;
                                    cg = cg * (1.0 - bcov) + bg * bcov;
                                    cb = cb * (1.0 - bcov) + bb * bcov;
                                }
                            }
                        }

                        double bwHalf = (sz >= 32) ? 0.72 : 1.15;
                        double dRim = Math.abs(dOuter + bwHalf) - bwHalf;
                        double rimCov = clamp01(0.5 - dRim / (2.0 * aa));
                        if (rimCov > 0.0) {
                            double gt = clamp01(((x - 3.0) + (y - 3.0) * 0.85) / 106.0);
                            double rr, rg, rb;
                            if (gt < 0.5) {
                                double u = gt * 2.0;
                                rr = 252.0 + (148.0 - 252.0) * u;
                                rg = 96.0 + (112.0 - 96.0) * u;
                                rb = 174.0 + (255.0 - 174.0) * u;
                            } else {
                                double u = (gt - 0.5) * 2.0;
                                rr = 148.0 + (62.0 - 148.0) * u;
                                rg = 112.0 + (182.0 - 112.0) * u;
                                rb = 255.0;
                            }
                            double topSpec = (1.0 - clamp01((y - 2.2) / 12.0)) * 0.38;
                            rr = rr * (1.0 - topSpec) + 255.0 * topSpec;
                            rg = rg * (1.0 - topSpec) + 255.0 * topSpec;
                            rb = rb * (1.0 - topSpec) + 255.0 * topSpec;
                            double aRim = rimCov * 0.88;
                            cr = cr * (1.0 - aRim) + rr * aRim;
                            cg = cg * (1.0 - aRim) + rg * aRim;
                            cb = cb * (1.0 - aRim) + rb * aRim;
                        }

                        accR += cr * cov;
                        accG += cg * cov;
                        accB += cb * cov;
                        accA += cov;
                    }
                }
                if (accA > 0.002) {
                    int sr = Math.max(0, Math.min(255, (int) Math.round(accR / accA)));
                    int sg = Math.max(0, Math.min(255, (int) Math.round(accG / accA)));
                    int sb = Math.max(0, Math.min(255, (int) Math.round(accB / accA)));
                    int sa = Math.max(0, Math.min(255, (int) Math.round(accA * invSs2 * 255.0)));
                    pixels[py * sz + px] = Color.argb(sa, sr, sg, sb);
                }
            }
        }

        Bitmap bmp = Bitmap.createBitmap(pixels, sz, sz, Bitmap.Config.ARGB_8888);
        synchronized (ICON_CACHE) {
            ICON_CACHE.put(key, bmp);
        }
        return bmp;
    }

    public static void drawAppBadge(Canvas c, float x, float y, float sz) {
        int isz = Math.max(12, Math.round(sz));
        Bitmap bmp = getOrRenderBrandBitmap(isz);
        Paint p = new Paint(Paint.ANTI_ALIAS_FLAG | Paint.FILTER_BITMAP_FLAG);
        c.drawBitmap(bmp, null, new RectF(x, y, x + sz, y + sz), p);
    }
}
