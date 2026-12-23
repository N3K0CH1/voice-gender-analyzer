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
import android.view.MotionEvent;
import android.view.View;

import java.util.Locale;

import static com.n3k0ch1.vga.ChartViews.*;

public final class LiveTransportViews {
    private LiveTransportViews() {}

    // -----------------------------------------------------------------------
    // 1. Welcome Animated Waveform Banner
    // -----------------------------------------------------------------------
    public static final class WelcomeWaveView extends View {
        private ThemePalette pal;
        private float phase = 0f;
        private boolean animating = false;
        private final Paint barP = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint waveP = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint glowP = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint blitP = new Paint(Paint.FILTER_BITMAP_FLAG);
        private final RectF tmpRect = new RectF();
        private final Path wavePath = new Path();
        private Bitmap cachedBgBmp = null;
        private int cachedBgW = -1, cachedBgH = -1;
        private boolean cachedGlowDark = false;
        private final Runnable ticker = new Runnable() {
            @Override
            public void run() {
                if (!animating) return;
                phase += 0.10f;
                invalidate();
                postDelayed(this, 33L);
            }
        };

        public WelcomeWaveView(Context ctx, ThemePalette pal) {
            super(ctx);
            this.pal = pal;
            barP.setStyle(Paint.Style.FILL);
            waveP.setStyle(Paint.Style.STROKE);
            waveP.setStrokeCap(Paint.Cap.ROUND);
            waveP.setStrokeJoin(Paint.Join.ROUND);
            glowP.setStyle(Paint.Style.FILL);
        }

        private void updateAnimationState() {
            boolean shouldRun = isAttachedToWindow()
                && getVisibility() == View.VISIBLE
                && getWindowVisibility() == View.VISIBLE;
            if (shouldRun && !animating) {
                animating = true;
                removeCallbacks(ticker);
                post(ticker);
            } else if (!shouldRun && animating) {
                animating = false;
                removeCallbacks(ticker);
            }
        }

        @Override
        protected void onAttachedToWindow() {
            super.onAttachedToWindow();
            updateAnimationState();
        }

        @Override
        protected void onDetachedFromWindow() {
            animating = false;
            removeCallbacks(ticker);
            cachedBgBmp = null;
            super.onDetachedFromWindow();
        }

        @Override
        protected void onVisibilityChanged(View changedView, int visibility) {
            super.onVisibilityChanged(changedView, visibility);
            updateAnimationState();
        }

        @Override
        protected void onWindowVisibilityChanged(int visibility) {
            super.onWindowVisibilityChanged(visibility);
            updateAnimationState();
        }

        @Override
        protected void onMeasure(int wSpec, int hSpec) {
            setMeasuredDimension(resolveSize(pal.dp(320), wSpec), resolveSize(pal.dp(116), hSpec));
        }

        @Override
        protected void onDraw(Canvas c) {
            int iw = getWidth(), ih = getHeight();
            if (iw <= 4 || ih <= 4) return;
            float w = iw, h = ih, s = pal.density;
            if (cachedBgBmp == null || cachedBgBmp.isRecycled()
                    || iw != cachedBgW || ih != cachedBgH || pal.dark != cachedGlowDark) {
                cachedBgW = iw;
                cachedBgH = ih;
                cachedGlowDark = pal.dark;
                try {
                    Bitmap bg = Bitmap.createBitmap(iw, ih, Bitmap.Config.ARGB_8888);
                    Canvas bc = new Canvas(bg);
                    drawRadianceCardFrame(bc, 0, 0, w, h, 16f * s, pal.chartBg, pal.sumBorder, pal, 0.95f);
                    if (w > 20f && h > 20f) {
                        float r = Math.max(w * 0.45f, h * 0.8f);
                        glowP.setShader(new RadialGradient(
                            w * 0.5f, h * 0.5f, r,
                            new int[]{
                                ThemePalette.withAlpha(pal.primaryBg, pal.dark ? 56 : 38),
                                ThemePalette.withAlpha(pal.femaleGlow, pal.dark ? 30 : 26),
                                0x00000000
                            },
                            new float[]{ 0f, 0.55f, 1f },
                            Shader.TileMode.CLAMP
                        ));
                        tmpRect.set(2f * s, 2f * s, w - 2f * s, h - 2f * s);
                        bc.drawRoundRect(tmpRect, 14f * s, 14f * s, glowP);
                    }
                    cachedBgBmp = bg;
                } catch (Throwable ignored) {
                    cachedBgBmp = null;
                }
            }
            if (cachedBgBmp != null) {
                c.drawBitmap(cachedBgBmp, 0f, 0f, blitP);
            } else {
                drawRadianceCardFrame(c, 0, 0, w, h, 16f * s, pal.chartBg, pal.sumBorder, pal, 0.95f);
            }

            float pad = 16f * s;
            float plotW = Math.max(60f, w - 2f * pad);
            float midY = h * 0.5f;
            float amp = h * 0.36f;

            // Vertical acoustic spectrum bars matching paint_welcome
            int nBars = Math.max(18, Math.min(48, (int) (plotW / (10f * s))));
            for (int i = 0; i < nBars; ++i) {
                float u = (i + 0.5f) / nBars;
                float env = (float) Math.sin(u * Math.PI);
                float bh = (0.28f + 0.72f * Math.abs((float) Math.sin(u * 13.0 + phase * 1.4))) * amp * env;
                float bx = pad + u * plotW - 2.5f * s;
                int col = ThemePalette.blend(pal.female, ThemePalette.blend(pal.mint, pal.male, u), u);
                barP.setColor(ThemePalette.withAlpha(col, 108));
                tmpRect.set(bx, midY - bh, bx + 5f * s, midY + bh);
                c.drawRoundRect(tmpRect, 2.5f * s, 2.5f * s, barP);
            }

            // Three harmonic wave curves with soft glow
            final int[] cols = { pal.female, pal.mint, pal.male };
            final float[] freqs = { 2.4f, 3.3f, 4.1f };
            final float[] speeds = { 1.1f, -0.9f, 1.5f };
            for (int k = 0; k < 3; ++k) {
                wavePath.reset();
                int steps = 90;
                for (int i = 0; i <= steps; ++i) {
                    float u = (float) i / steps;
                    float env = (float) Math.sin(u * Math.PI);
                    float x = pad + u * plotW;
                    float y = midY + (float) Math.sin(u * Math.PI * freqs[k] + phase * speeds[k] + k * 1.2f) * amp * 0.72f * env;
                    if (i == 0) wavePath.moveTo(x, y); else wavePath.lineTo(x, y);
                }
                waveP.setStrokeWidth(5.0f * s);
                waveP.setColor(ThemePalette.withAlpha(cols[k], 52));
                c.drawPath(wavePath, waveP);
                waveP.setStrokeWidth(2.2f * s);
                waveP.setColor(ThemePalette.withAlpha(cols[k], 235));
                c.drawPath(wavePath, waveP);
            }
        }
    }


    // -----------------------------------------------------------------------
    // 4a. Pitch-Colored Mini Waveform Transport Scrubber
    // -----------------------------------------------------------------------
    public static final class TransportScrubberView extends View {
        private ThemePalette pal;
        private AnalysisResult res;
        private SeekListener seekListener;
        private float progressFrac = 0f;
        private double totalSec = 0.0;
        private boolean hasProgress = false;
        private float downX = -1f, downY = -1f;
        private boolean scrubbing = false;
        private boolean verticalCancelled = false;
        private final Paint barP = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint thumbP = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint thumbBorderP = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final RectF tmpR = new RectF();

        public TransportScrubberView(Context ctx, ThemePalette pal, AnalysisResult res) {
            super(ctx);
            this.pal = pal;
            this.res = res;
            barP.setStyle(Paint.Style.FILL);
            thumbP.setStyle(Paint.Style.FILL);
            thumbBorderP.setStyle(Paint.Style.STROKE);
        }

        public void setSeekListener(SeekListener l) {
            this.seekListener = l;
        }

        public void setProgress(double posSec, double totalSec, boolean activeOrPaused) {
            this.totalSec = totalSec;
            float f = (totalSec > 0.01) ? clamp((float) (posSec / totalSec), 0f, 1f) : 0f;
            boolean vis = activeOrPaused || posSec > 0.015;
            if (Math.abs(f - progressFrac) > 0.0005f || vis != hasProgress) {
                progressFrac = f;
                hasProgress = vis;
                invalidate();
            }
        }

        @Override
        protected void onMeasure(int wSpec, int hSpec) {
            setMeasuredDimension(resolveSize(pal.dp(180), wSpec), resolveSize(pal.dp(34), hSpec));
        }

        @Override
        public boolean onTouchEvent(MotionEvent ev) {
            int act = ev.getActionMasked();
            float s = pal.density;
            float padX = 6f * s;
            float w = Math.max(12f, getWidth() - 2f * padX);
            float tMax = (totalSec > 0.05) ? (float) totalSec : computePitchTMax(res);
            if (act == MotionEvent.ACTION_DOWN) {
                downX = ev.getX();
                downY = ev.getY();
                scrubbing = false;
                verticalCancelled = false;
                if (getParent() != null) getParent().requestDisallowInterceptTouchEvent(true);
                return true;
            } else if (act == MotionEvent.ACTION_MOVE) {
                if (verticalCancelled) return false;
                float dx = Math.abs(ev.getX() - downX);
                float dy = Math.abs(ev.getY() - downY);
                if (!scrubbing && dy > 10f * s && dy > dx * 1.3f) {
                    verticalCancelled = true;
                    if (getParent() != null) getParent().requestDisallowInterceptTouchEvent(false);
                    return false;
                }
                if (dx > 4f * s) scrubbing = true;
                if (scrubbing) {
                    float u = clamp((ev.getX() - padX) / w, 0f, 1f);
                    progressFrac = u;
                    hasProgress = true;
                    invalidate();
                    if (seekListener != null) seekListener.onSeek(u * tMax, true, false);
                }
                return true;
            } else if (act == MotionEvent.ACTION_UP) {
                if (getParent() != null) getParent().requestDisallowInterceptTouchEvent(false);
                if (verticalCancelled) {
                    verticalCancelled = false;
                    scrubbing = false;
                    return false;
                }
                boolean wasScrubbing = scrubbing;
                float u = clamp((ev.getX() - padX) / w, 0f, 1f);
                progressFrac = u;
                hasProgress = true;
                scrubbing = false;
                invalidate();
                if (seekListener != null) seekListener.onSeek(u * tMax, false, !wasScrubbing);
                return true;
            } else if (act == MotionEvent.ACTION_CANCEL) {
                if (getParent() != null) getParent().requestDisallowInterceptTouchEvent(false);
                scrubbing = false;
                verticalCancelled = false;
                return true;
            }
            return super.onTouchEvent(ev);
        }

        @Override
        protected void onDraw(Canvas c) {
            float w = getWidth(), h = getHeight(), s = pal.density;
            float padX = 6f * s;
            float sbW = Math.max(24f, w - 2f * padX);
            float midY = h * 0.5f;

            int nBars = Math.max(16, Math.min(88, (int) (sbW / (4.8f * s))));
            int nCurve = (res != null) ? Math.min(res.pitchF0.length, Math.min(res.pitchRms.length, res.pitchT.length)) : 0;
            float tMax = 0f;
            float maxRms = 0.05f;
            for (int i = 0; i < nCurve; ++i) {
                if (res.pitchRms[i] > maxRms) maxRms = res.pitchRms[i];
                if (res.pitchT[i] > tMax) tMax = res.pitchT[i];
            }
            if (tMax <= 0.01f && res != null && res.analyzedDurationS > 0.05) {
                tMax = (float) res.analyzedDurationS;
            }
            float[] binRms = new float[nBars];
            float[] binF0Sum = new float[nBars];
            int[] binF0Cnt = new int[nBars];
            if (nCurve > 0 && tMax > 0.01f) {
                for (int k = 0; k < nCurve; ++k) {
                    int b = (int) Math.floor((res.pitchT[k] / tMax) * nBars);
                    if (b < 0) b = 0;
                    if (b >= nBars) b = nBars - 1;
                    if (res.pitchRms[k] > binRms[b]) binRms[b] = res.pitchRms[k];
                    float fk = res.pitchF0[k];
                    if (!Float.isNaN(fk) && fk > 60f) {
                        binF0Sum[b] += fk;
                        binF0Cnt[b]++;
                    }
                }
            }

            for (int b = 0; b < nBars; ++b) {
                float u0 = (float) b / nBars;
                float u1 = (float) (b + 1) / nBars;
                float bx = padX + u0 * sbW + 0.8f * s;
                float bw = Math.max(1.8f * s, (u1 - u0) * sbW - 1.6f * s);

                float rVal = (nCurve > 0) ? (binRms[b] / maxRms) : 0.16f;
                float fVal = (binF0Cnt[b] > 0) ? (binF0Sum[b] / binF0Cnt[b]) : -1f;
                float bh = (3.5f + clamp(rVal, 0f, 1f) * 18.5f) * s;
                boolean played = hasProgress && (u0 <= progressFrac);
                int actC = (fVal >= 175f) ? pal.female
                    : ((fVal > 0f && fVal <= 150f) ? pal.male : (fVal > 0f ? pal.overlap : pal.mint));
                int idleC = ThemePalette.blend(pal.chartBg, fVal > 0f ? actC : pal.muted, 0.36f);
                barP.setColor(played ? actC : idleC);
                tmpR.set(bx, midY - bh * 0.5f, bx + bw, midY + bh * 0.5f);
                c.drawRoundRect(tmpR, 1.8f * s, 1.8f * s, barP);
            }

            if (hasProgress) {
                float sx = padX + progressFrac * sbW;
                thumbP.setColor(pal.needle);
                thumbBorderP.setColor(pal.mint);
                thumbBorderP.setStrokeWidth(1.3f * s);
                tmpR.set(sx - 2.4f * s, 3.5f * s, sx + 2.4f * s, h - 3.5f * s);
                c.drawRoundRect(tmpR, 2.4f * s, 2.4f * s, thumbP);
                c.drawRoundRect(tmpR, 2.4f * s, 2.4f * s, thumbBorderP);
            }
        }
    }


    // -----------------------------------------------------------------------
    // 8. Real-Time Microphone Studio Signal Meter (Zero-Allocation 25 Hz VU)
    // -----------------------------------------------------------------------
    public static final class MicLevelBarView extends View {
        private final ThemePalette pal;
        private float level = 0f;
        private float peakHold = 0f;
        private boolean clipping = false;
        private boolean active = false;

        private final Paint zonePaint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint tickPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint fillGradPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint specLinePaint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint peakPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final RectF fillRf = new RectF();
        private final RectF peakRf = new RectF();
        private int cachedGradW = -1;

        public MicLevelBarView(Context ctx, ThemePalette pal) {
            super(ctx);
            this.pal = pal;
            zonePaint.setStyle(Paint.Style.FILL);
            tickPaint.setStyle(Paint.Style.STROKE);
            tickPaint.setStrokeCap(Paint.Cap.ROUND);
            fillGradPaint.setStyle(Paint.Style.FILL);
            specLinePaint.setStyle(Paint.Style.STROKE);
            specLinePaint.setStrokeCap(Paint.Cap.ROUND);
            peakPaint.setStyle(Paint.Style.FILL);
        }

        public void setLevel(double rms, boolean recordingActive) {
            setLevel(rms, rms * 1.414, recordingActive);
        }

        public void setLevel(double rms, double peak, boolean recordingActive) {
            this.active = recordingActive;
            if (!recordingActive) {
                this.level = 0f;
                this.peakHold = 0f;
                this.clipping = false;
                invalidate();
                return;
            }
            float rawTarget = ChartViews.clamp((float) Math.sqrt(Math.max(0.0, rms) * 14.5), 0f, 1f);
            float pkTarget = ChartViews.clamp((float) (Math.max(0.0, peak) * 1.04), 0f, 1f);
            float target = Math.max(rawTarget, pkTarget * 0.88f);
            if (target >= this.level) {
                this.level = this.level + (target - this.level) * 0.65f;
            } else {
                this.level = Math.max(target, this.level * 0.82f);
            }
            this.clipping = (peak >= 0.94 || target >= 0.92f);
            if (target >= this.peakHold) {
                this.peakHold = target;
            } else {
                this.peakHold = Math.max(this.level, this.peakHold * 0.93f);
            }
            invalidate();
        }

        @Override
        protected void onSizeChanged(int w, int h, int oldw, int oldh) {
            super.onSizeChanged(w, h, oldw, oldh);
            cachedGradW = -1;
        }

        @Override
        protected void onMeasure(int wSpec, int hSpec) {
            setMeasuredDimension(resolveSize(pal.dp(320), wSpec), resolveSize(pal.dp(18), hSpec));
        }

        @Override
        protected void onDraw(Canvas c) {
            int wi = getWidth();
            float w = wi, h = getHeight(), s = pal.density;
            if (w <= 8f || h <= 4f) return;
            float barH = Math.max(8f * s, h - 4f * s);
            float by = (h - barH) * 0.5f;
            float rad = barH * 0.5f;

            ChartViews.drawCardFrame(c, 0f, by, w, barH, rad, pal.chartBg, pal.cardBorder);

            float xQuiet = w * 0.14f;
            float xHot = w * 0.85f;
            zonePaint.setColor(ThemePalette.withAlpha(pal.mint, pal.dark ? 16 : 20));
            c.drawRect(xQuiet, by + 1.5f * s, xHot, by + barH - 1.5f * s, zonePaint);
            zonePaint.setColor(ThemePalette.withAlpha(pal.coral, pal.dark ? 22 : 24));
            c.drawRect(xHot, by + 1.5f * s, w - rad * 0.6f, by + barH - 1.5f * s, zonePaint);

            tickPaint.setStrokeWidth(1f * s);
            tickPaint.setColor(ThemePalette.withAlpha(pal.muted, pal.dark ? 56 : 70));
            for (int t = 1; t < 12; ++t) {
                float tx = w * (t / 12f);
                c.drawLine(tx, by + 2.2f * s, tx, by + barH - 2.2f * s, tickPaint);
            }
            tickPaint.setStrokeWidth(1.2f * s);
            tickPaint.setColor(ThemePalette.withAlpha(pal.muted, 110));
            c.drawLine(xQuiet, by + 1f * s, xQuiet, by + barH - 1f * s, tickPaint);
            tickPaint.setColor(ThemePalette.withAlpha(pal.coral, 130));
            c.drawLine(xHot, by + 1f * s, xHot, by + barH - 1f * s, tickPaint);

            if (!active) return;

            if (level > 0.008f) {
                if (cachedGradW != wi) {
                    fillGradPaint.setShader(new LinearGradient(
                        0f, 0f, w, 0f,
                        new int[]{ pal.mint, pal.green, pal.overlap, pal.coral },
                        new float[]{ 0f, 0.56f, 0.82f, 0.96f },
                        Shader.TileMode.CLAMP
                    ));
                    cachedGradW = wi;
                }
                float fillW = ChartViews.clamp(w * level, barH * 0.65f, w - 1f * s);
                fillRf.set(1f * s, by + 1f * s, fillW, by + barH - 1f * s);
                c.drawRoundRect(fillRf, rad, rad, fillGradPaint);
                if (fillW > rad * 2f) {
                    specLinePaint.setStrokeWidth(1f * s);
                    specLinePaint.setColor(ThemePalette.withAlpha(Color.WHITE, pal.dark ? 78 : 135));
                    c.drawLine(rad, by + 2.2f * s, fillW - rad * 0.6f, by + 2.2f * s, specLinePaint);
                }
            }
            if (peakHold > 0.03f) {
                float px = ChartViews.clamp(w * peakHold, 2.5f * s, w - 3f * s);
                peakPaint.setColor((clipping || peakHold >= 0.88f) ? pal.coral : pal.needle);
                peakRf.set(px - 1.6f * s, by - 0.5f * s, px + 1.6f * s, by + barH + 0.5f * s);
                c.drawRoundRect(peakRf, 1.6f * s, 1.6f * s, peakPaint);
            }
        }
    }

    // -----------------------------------------------------------------------
    // 9. Real-Time Live Recording Dual Charts (with Voice Goal Target Zone)
    // -----------------------------------------------------------------------
    public static final class LiveChartsView extends View {
        private ThemePalette pal;
        private String[] ui;
        private String identity = "";
        private String lang = "en";
        private double[] pitchHist = new double[0];
        private double[] probHist = new double[0];
        private int nHist = 0;
        private double curF0 = -1.0, medF0 = -1.0, vtlCm = -1.0;

        public LiveChartsView(Context ctx, ThemePalette pal, String[] ui, String identity, String lang) {
            super(ctx);
            this.pal = pal;
            this.ui = ui;
            this.identity = identity != null ? identity : "";
            this.lang = lang != null ? lang : "en";
        }

        public void setGoal(String identity, String lang) {
            this.identity = identity != null ? identity : "";
            this.lang = lang != null ? lang : "en";
            invalidate();
        }

        public void update(double[] snap13, double[] pitchHist, int nHist, double[] probHist, String[] ui) {
            this.ui = ui;
            if (snap13 != null && snap13.length >= 9) {
                this.curF0 = snap13[3];
                this.medF0 = snap13[4];
                this.vtlCm = snap13[8];
            }
            this.pitchHist = pitchHist != null ? pitchHist : new double[0];
            this.probHist = probHist != null ? probHist : new double[0];
            this.nHist = nHist;
            invalidate();
        }

        public void reset() {
            nHist = 0;
            curF0 = medF0 = vtlCm = -1.0;
            invalidate();
        }

        @Override
        protected void onMeasure(int wSpec, int hSpec) {
            setMeasuredDimension(resolveSize(pal.dp(320), wSpec), resolveSize(pal.sdp(396), hSpec));
        }

        @Override
        protected void onDraw(Canvas c) {
            if (ui == null || ui.length < NativeBridge.U_KEY_COUNT) return;
            float w = getWidth(), h = getHeight(), s = pal.density;
            float fs = Math.min(1.22f, pal.fontScale);
            float gap = 12f * s;
            float topH = (h - gap) * 0.57f;
            float botY = topH + gap, botH = h - botY;
            int n = Math.min(nHist, Math.min(pitchHist.length, probHist.length));

            int goalMode = "female".equals(identity) ? 2 : ("male".equals(identity) ? 0 : ("nonbinary".equals(identity) ? 1 : -1));

            // Card 1: Real-time Pitch F0
            drawRadianceCardFrame(c, 0, 0, w, topH, 12f * s, pal.chartBg, pal.cardBorder, pal, 0.48f);
            float ml = 50f * s, mr = 14f * s, mb = 14f * s;
            float pw = Math.max(40f, w - ml - mr);
            String titleStr = ui[NativeBridge.U_CHART_LIVE_F0];
            String rInfo = (curF0 > 0 ? String.format(Locale.US, "%.0f Hz", curF0) : "--")
                + (medF0 > 0 ? String.format(Locale.US, " | %s %.0f", UiStrings.medShort(lang), medF0) : "")
                + (vtlCm > 0 ? String.format(Locale.US, " | %.1fcm", vtlCm) : "");
            Paint tPaint = textPaint(pal.text, 12f * s * fs, true, Paint.Align.LEFT);
            Paint rPaint = textPaint(pal.mint, 11f * s * fs, true, Paint.Align.RIGHT);
            boolean twoLineHdr = (tPaint.measureText(titleStr) + rPaint.measureText(rInfo) > pw - 8f * s);
            float mt = twoLineHdr ? 44f * s : 30f * s;
            float px0 = ml, py0 = mt, ph = Math.max(40f, topH - mt - mb);
            if (twoLineHdr) {
                c.drawText(ellipsizeText(titleStr, tPaint, pw), px0, 18f * s, tPaint);
                rPaint.setTextAlign(Paint.Align.LEFT);
                c.drawText(ellipsizeText(rInfo, rPaint, pw), px0, 34f * s, rPaint);
            } else {
                c.drawText(titleStr, px0, 20f * s, tPaint);
                c.drawText(rInfo, px0 + pw, 20f * s, rPaint);
            }

            final float fLo = 65f, fHi = 330f;
            final float[] bLo = { 85f, 150f, 175f }, bHi = { 150f, 175f, 260f };
            final int[] bFg = { pal.male, pal.overlap, pal.female };
            final int[] bKey = { NativeBridge.U_BAND_M, NativeBridge.U_BAND_N, NativeBridge.U_BAND_F };
            for (int b = 0; b < 3; ++b) {
                float y1 = py0 + ph * (1f - (bHi[b] - fLo) / (fHi - fLo));
                float y2 = py0 + ph * (1f - (bLo[b] - fLo) / (fHi - fLo));
                float bandAlpha = (goalMode >= 0 && goalMode != b) ? 0.075f : 0.13f;
                c.drawRect(px0, y1, px0 + pw, y2, fillPaint(ThemePalette.blend(pal.chartBg, bFg[b], bandAlpha)));
            }

            Paint gp = strokePaint(pal.grid, 1f * s);
            Paint ap = textPaint(pal.muted, 9.5f * s * fs, false, Paint.Align.RIGHT);
            for (int fg = 80; fg <= 320; fg += 60) {
                float yg = py0 + ph * (1f - (fg - fLo) / (fHi - fLo));
                c.drawLine(px0, yg, px0 + pw, yg, gp);
                c.drawText(String.valueOf(fg), px0 - 6f * s, yg + 3.5f * s, ap);
            }

            for (int b = 0; b < 3; ++b) {
                float y1 = py0 + ph * (1f - (bHi[b] - fLo) / (fHi - fLo));
                float y2 = py0 + ph * (1f - (bLo[b] - fLo) / (fHi - fLo));
                Paint bp = textPaint((goalMode >= 0 && goalMode != b)
                    ? ThemePalette.withAlpha(bFg[b], 175) : bFg[b], 9.5f * s * fs, b == goalMode, Paint.Align.LEFT);
                float baseY;
                if (b == 0) {
                    baseY = y2 - 5.5f * s;
                } else if (b == 1) {
                    baseY = (y1 + y2) * 0.5f + (goalMode == 2 ? 4.6f : 3.2f) * s * fs;
                } else {
                    baseY = y1 + 11.5f * s * fs;
                }
                float bandMaxW = (goalMode == b) ? (pw * 0.36f) : (pw * 0.48f);
                c.drawText(ellipsizeText(ui[bKey[b]], bp, bandMaxW), px0 + 7f * s, baseY, bp);
            }

            // Highlight active Voice Goal target pitch band
            if (goalMode >= 0) {
                float tLoHz = (goalMode == 2) ? 175f : ((goalMode == 0) ? 85f : 145f);
                float tHiHz = (goalMode == 2) ? 255f : ((goalMode == 0) ? 145f : 180f);
                int tCol = (goalMode == 2) ? pal.female : ((goalMode == 0) ? pal.male : pal.purpleTxt);
                String rangeStr = String.format(Locale.US, "%.0f–%.0f", tLoHz, tHiHz);

                float ty1 = py0 + ph * (1f - (tHiHz - fLo) / (fHi - fLo));
                float ty2 = py0 + ph * (1f - (tLoHz - fLo) / (fHi - fLo));
                double refLiveF0 = (curF0 > 0.0) ? curF0 : medF0;
                boolean inTarget = (refLiveF0 >= tLoHz && refLiveF0 <= tHiHz);

                Paint tgtFill = new Paint(Paint.ANTI_ALIAS_FLAG);
                tgtFill.setStyle(Paint.Style.FILL);
                tgtFill.setShader(new LinearGradient(px0, 0f, px0 + pw, 0f,
                    ThemePalette.withAlpha(tCol, pal.dark ? (inTarget ? 72 : 52) : (inTarget ? 58 : 42)),
                    ThemePalette.withAlpha(tCol, pal.dark ? 26 : 20),
                    Shader.TileMode.CLAMP));
                c.drawRect(px0, ty1, px0 + pw, ty2, tgtFill);

                // Glowing left accent rail on the target band
                c.drawRoundRect(new RectF(px0, ty1, px0 + 3.5f * s, ty2), 2f * s, 2f * s,
                    fillPaint(inTarget ? pal.mint : tCol));

                Paint tgtRail = strokePaint(ThemePalette.withAlpha(inTarget ? pal.mint : tCol, 215), 1.45f * s);
                tgtRail.setPathEffect(new DashPathEffect(new float[]{ 5.5f * s, 4f * s }, 0f));
                c.drawLine(px0, ty1, px0 + pw, ty1, tgtRail);
                c.drawLine(px0, ty2, px0 + pw, ty2, tgtRail);

                // Target zone pill badge on right edge of target band
                String pillTxt = inTarget
                    ? UiStrings.liveInTargetBadge(lang)
                    : String.format(Locale.US, UiStrings.liveTargetBandFmt(lang), rangeStr);
                int pillFg = inTarget ? pal.mint : tCol;
                Paint pillP = textPaint(pillFg, 9.5f * s * fs, true, Paint.Align.CENTER);
                pillTxt = ellipsizeText(pillTxt, pillP, pw * 0.56f);
                float plW = Math.max(54f * s, pillP.measureText(pillTxt) + 16f * s);
                float plH = 16.5f * s * Math.max(1f, fs * 0.90f);
                float plX = Math.max(px0 + 4f * s, px0 + pw - plW - 4f * s);
                float plY = clamp(ty1 + 3f * s, py0 + 2f * s, Math.max(py0 + 2f * s, py0 + ph - plH - 2f * s));
                RectF plRf = new RectF(plX, plY, plX + plW, plY + plH);
                c.drawRoundRect(plRf, plH * 0.5f, plH * 0.5f, fillPaint(ThemePalette.withAlpha(pal.cardBg, 234)));
                c.drawRoundRect(plRf, plH * 0.5f, plH * 0.5f, strokePaint(pillFg, 1.2f * s));
                Paint.FontMetrics pfm = pillP.getFontMetrics();
                c.drawText(pillTxt, plX + plW * 0.5f, plY + plH * 0.5f - (pfm.ascent + pfm.descent) * 0.5f, pillP);
            }

            if (n > 1) {
                Paint glowLp = strokePaint(pal.female, 5.0f * s);
                Paint lp = strokePaint(pal.female, 2.4f * s);
                int denom = Math.max(80, n - 1);
                float ox = 0f, oy = 0f;
                boolean hasPrev = false;
                for (int i = 0; i < n; ++i) {
                    double f0 = pitchHist[i];
                    if (Double.isNaN(f0) || f0 < fLo || f0 > fHi) {
                        hasPrev = false;
                        continue;
                    }
                    float gx = px0 + pw * ((float) i / denom);
                    float gy = py0 + ph * (1f - ((float) f0 - fLo) / (fHi - fLo));
                    int col = (f0 >= 175.0) ? pal.female : ((f0 <= 150.0) ? pal.male : pal.overlap);
                    if (hasPrev) {
                        glowLp.setColor(ThemePalette.withAlpha(col, 52));
                        c.drawLine(ox, oy, gx, gy, glowLp);
                        lp.setColor(col);
                        c.drawLine(ox, oy, gx, gy, lp);
                    }
                    c.drawCircle(gx, gy, 2.5f * s, fillPaint(col));
                    ox = gx; oy = gy; hasPrev = true;
                }
            }

            // Card 2: Real-time % Female vs % Male Trend
            drawRadianceCardFrame(c, 0, botY, w, botH, 12f * s, pal.chartBg, pal.cardBorder, pal, 0.48f);
            float py1 = botY + 28f * s, ph1 = Math.max(36f, botH - 38f * s);
            Paint p2t = textPaint(pal.text, 12f * s * fs, true, Paint.Align.LEFT);
            c.drawText(ellipsizeText(ui[NativeBridge.U_CHART_LIVE_PROB], p2t, pw), px0, botY + 19f * s, p2t);

            c.drawRect(px0, py1, px0 + pw, py1 + ph1 * 0.5f, fillPaint(ThemePalette.blend(pal.chartBg, pal.female, 0.08f)));
            c.drawRect(px0, py1 + ph1 * 0.5f, px0 + pw, py1 + ph1, fillPaint(ThemePalette.blend(pal.chartBg, pal.male, 0.08f)));
            c.drawLine(px0, py1 + ph1 * 0.5f, px0 + pw, py1 + ph1 * 0.5f, gp);
            if (goalMode == 2 || goalMode == 0) {
                float tgtPct = (goalMode == 2) ? 0.65f : 0.35f;
                float ty = py1 + ph1 * (1f - tgtPct);
                Paint tgP = strokePaint(ThemePalette.withAlpha(goalMode == 2 ? pal.female : pal.male, 150), 1.2f * s);
                tgP.setPathEffect(new DashPathEffect(new float[]{ 4.5f * s, 4f * s }, 0f));
                c.drawLine(px0, ty, px0 + pw, ty, tgP);
            } else if (goalMode == 1) {
                float tyA = py1 + ph1 * (1f - 0.62f);
                float tyB = py1 + ph1 * (1f - 0.38f);
                c.drawRect(px0, tyA, px0 + pw, tyB, fillPaint(ThemePalette.withAlpha(pal.purpleTxt, pal.dark ? 28 : 22)));
            }
            c.drawText("100% F", px0 - 6f * s, py1 + 10f * s, ap);
            c.drawText("50%", px0 - 6f * s, py1 + ph1 * 0.5f + 3f * s, ap);
            c.drawText("100% M", px0 - 6f * s, py1 + ph1, ap);

            if (n >= 1) {
                Paint tp = strokePaint(pal.female, 2.3f * s);
                int denom = Math.max(80, n - 1);
                float ox = 0f, oy = 0f;
                for (int i = 0; i < n; ++i) {
                    float gx = px0 + pw * ((float) i / denom);
                    float pct = clamp((float) probHist[i], 0f, 100f);
                    float gy = py1 + ph1 * (1f - pct / 100f);
                    int col = (pct >= 58f) ? pal.female : ((pct <= 42f) ? pal.male : pal.overlap);
                    if (i > 0) {
                        tp.setColor(col);
                        c.drawLine(ox, oy, gx, gy, tp);
                    }
                    if (i == n - 1) {
                        c.drawCircle(gx, gy, 3.4f * s, fillPaint(col));
                    }
                    ox = gx; oy = gy;
                }
            }
        }
    }
}
