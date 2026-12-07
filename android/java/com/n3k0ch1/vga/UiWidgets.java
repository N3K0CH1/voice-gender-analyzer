package com.n3k0ch1.vga;

import android.content.Context;
import android.graphics.Color;
import android.graphics.Rect;
import android.graphics.Typeface;
import android.graphics.drawable.ColorDrawable;
import android.text.TextUtils;
import android.util.DisplayMetrics;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.view.ViewTreeObserver;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.PopupWindow;
import android.widget.ScrollView;
import android.widget.TextView;

import java.util.Locale;

/** Shared Android UI primitives, rollover-safe formatters, scroll containers, and window-clamped dropdowns. */
final class UiWidgets {
    private UiWidgets() {}

    interface IntConsumer {
        void accept(int idx);
    }

    /** Integer-tenths rollover-safe M:SS.t formatter (59.96s -> "1:00.0", never "0:60.0"). */
    static String fmtMmSsTenths(double sec) {
        if (Double.isNaN(sec) || sec < 0.0) sec = 0.0;
        long tenths = Math.max(0L, Math.round(sec * 10.0));
        long mins = tenths / 600L;
        long remTenths = tenths % 600L;
        long secs = remTenths / 10L;
        long frac = remTenths % 10L;
        return String.format(Locale.US, "%d:%02d.%d", mins, secs, frac);
    }

    /** Integer-tenths rollover-safe MM:SS.t formatter (59.96s -> "01:00.0", never "00:60.0"). */
    static String fmtMm2SsTenths(double sec) {
        if (Double.isNaN(sec) || sec < 0.0) sec = 0.0;
        long tenths = Math.max(0L, Math.round(sec * 10.0));
        long mins = tenths / 600L;
        long remTenths = tenths % 600L;
        long secs = remTenths / 10L;
        long frac = remTenths % 10L;
        return String.format(Locale.US, "%02d:%02d.%d", mins, secs, frac);
    }

    static String formatCoachingCtaLabel(String base, String goalShort) {
        if (base == null) base = "";
        if (goalShort == null || goalShort.isEmpty()) return base;
        String t = base.trim();
        if (t.endsWith("→")) {
            String core = t.substring(0, t.length() - 1).trim();
            return core + " (" + goalShort + ") →";
        }
        if (t.endsWith("->")) {
            String core = t.substring(0, t.length() - 2).trim();
            return core + " (" + goalShort + ") ->";
        }
        return t + " (" + goalShort + ")";
    }

    static String fmtHzOpt(double hz, String na) {
        return (Double.isNaN(hz) || hz <= 0.0) ? na : Math.round(hz) + " Hz";
    }

    static String fmtHnrOpt(double hnr, String na) {
        return (Double.isNaN(hnr) || hnr <= -90.0) ? na : String.format(Locale.US, "%.1f dB", hnr);
    }

    /** Surrogate-pair-safe character truncation so UTF-16 supplementary codepoints are never split. */
    static String ellipsizeChars(String s, int maxUnits) {
        if (s == null || maxUnits <= 1 || s.length() <= maxUnits) return (s != null) ? s : "";
        int cut = maxUnits - 1;
        if (cut > 0 && cut < s.length() && Character.isLowSurrogate(s.charAt(cut))) {
            cut--;
        }
        return s.substring(0, Math.max(0, cut)) + "…";
    }

    static void restoreScrollBeforeDraw(final StableScrollView sv, final int targetY) {
        if (sv == null) return;
        sv.setPendingScrollY(Math.max(0, targetY));
        if (targetY <= 0) return;
        sv.getViewTreeObserver().addOnPreDrawListener(new ViewTreeObserver.OnPreDrawListener() {
            @Override
            public boolean onPreDraw() {
                if (sv.getViewTreeObserver().isAlive()) {
                    sv.getViewTreeObserver().removeOnPreDrawListener(this);
                }
                sv.applyClampedScroll(targetY);
                return true;
            }
        });
    }

    static void showStyledDropdown(final MainActivity act, View anchor, final String[] items,
                                   final int selectedIdx, final IntConsumer onSelect) {
        act.dismissDropdownPopup();
        if (anchor == null || items == null || items.length == 0
                || act.isFinishing() || act.isDestroyed() || anchor.getWindowToken() == null) {
            return;
        }

        final ThemePalette pal = act.pal;
        DisplayMetrics dm = act.getResources().getDisplayMetrics();
        View rootView = anchor.getRootView();
        int winW = (rootView != null && rootView.getWidth() > 0) ? rootView.getWidth() : dm.widthPixels;
        int marginPx = pal.dp(12);
        int maxScreenW = Math.max(pal.dp(180), winW - marginPx * 2);
        int desiredW = Math.max(anchor.getWidth(), pal.dp(282));
        int popW = Math.min(maxScreenW, desiredW);
        int maxH = pal.dp(Math.min(340, Math.max(180, act.layout.heightDp - 110)));

        LinearLayout outer = new LinearLayout(act);
        outer.setOrientation(LinearLayout.VERTICAL);
        outer.setBackground(pal.studioCard(pal.cardBg, pal.primaryBg, 1.2f, 14f));
        outer.setElevation(pal.dp(12));
        int pad = pal.dp(8);
        outer.setPadding(pad, pad, pad, pad);

        MaxHeightScrollView sv = new MaxHeightScrollView(act, maxH);
        sv.setClipToPadding(true);
        sv.setVerticalScrollBarEnabled(false);
        sv.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        LinearLayout list = new LinearLayout(act);
        list.setOrientation(LinearLayout.VERTICAL);
        list.setPadding(0, pal.dp(2), 0, pal.dp(2));

        final PopupWindow popup = new PopupWindow(outer, popW, ViewGroup.LayoutParams.WRAP_CONTENT, true);
        popup.setOutsideTouchable(true);
        popup.setBackgroundDrawable(new ColorDrawable(Color.TRANSPARENT));
        popup.setElevation(pal.dp(12));

        for (int i = 0; i < items.length; ++i) {
            final int idx = i;
            boolean sel = (i == selectedIdx);
            LinearLayout row = new LinearLayout(act);
            row.setOrientation(LinearLayout.HORIZONTAL);
            row.setGravity(Gravity.CENTER_VERTICAL);
            row.setMinimumHeight(pal.dp(40));
            row.setPadding(pal.dp(12), pal.dp(8), pal.dp(12), pal.dp(8));
            row.setBackground(pal.rippleRoundRect(
                sel ? pal.tabAct : Color.TRANSPARENT,
                sel ? pal.primaryBg : 0,
                sel ? 1f : 0f, 10f
            ));
            TextView tv = makeSingleLineText(act, pal, items[i], 13f, sel, sel ? pal.text : pal.muted);
            tv.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
            row.addView(tv);
            if (sel) {
                addHSpace(act, pal, row, 8);
                row.addView(makeSingleLineText(act, pal, "✓", 13.5f, true, pal.mint));
            }
            row.setOnClickListener(new View.OnClickListener() {
                @Override public void onClick(View v) {
                    popup.dismiss();
                    onSelect.accept(idx);
                }
            });
            list.addView(row);
            if (i + 1 < items.length) addVSpace(act, pal, list, 2);
        }

        sv.addView(list);
        outer.addView(sv);
        popup.setOnDismissListener(new PopupWindow.OnDismissListener() {
            @Override public void onDismiss() {
                if (act.activeDropdownPopup == popup) act.activeDropdownPopup = null;
            }
        });
        act.activeDropdownPopup = popup;
        try {
            int[] loc = new int[2];
            anchor.getLocationInWindow(loc);
            int xOff = 0;
            if (loc[0] + xOff + popW > winW - marginPx) {
                xOff = (winW - marginPx) - (loc[0] + popW);
            }
            if (loc[0] + xOff < marginPx) {
                xOff = marginPx - loc[0];
            }
            popup.showAsDropDown(anchor, xOff, pal.dp(4));
        } catch (Exception ignored) {
            act.activeDropdownPopup = null;
        }
    }

    static LinearLayout makeCard(Context ctx, ThemePalette pal, float radiusDp, int bg, int border, int padDp) {
        LinearLayout ll = new LinearLayout(ctx);
        ll.setOrientation(LinearLayout.VERTICAL);
        ll.setBackground(pal.studioCard(bg, border, border != 0 ? 1f : 0f, radiusDp));
        ll.setElevation(pal.dp(pal.dark ? 2 : 3));
        int p = pal.dp(padDp);
        ll.setPadding(p, p, p, p);
        return ll;
    }

    static LinearLayout makeRadianceCard(Context ctx, ThemePalette pal, float radiusDp, int bg, int border, int padDp, float strength) {
        LinearLayout ll = new LinearLayout(ctx);
        ll.setOrientation(LinearLayout.VERTICAL);
        ll.setBackground(pal.radianceCard(bg, border, border != 0 ? 1f : 0f, radiusDp, strength));
        ll.setElevation(pal.dp(pal.dark ? 3 : 4));
        int p = pal.dp(padDp);
        ll.setPadding(p, p, p, p);
        return ll;
    }

    static TextView makeText(Context ctx, ThemePalette pal, String s, float spBase, boolean bold, int col) {
        TextView tv = new TextView(ctx);
        tv.setText(s != null ? s : "");
        tv.setTextSize(TypedValue.COMPLEX_UNIT_SP, pal.sp(spBase));
        tv.setTypeface(bold ? Typeface.DEFAULT_BOLD : Typeface.DEFAULT);
        tv.setTextColor(col);
        return tv;
    }

    static TextView makeSingleLineText(Context ctx, ThemePalette pal, String s, float spBase, boolean bold, int col) {
        TextView tv = makeText(ctx, pal, s, spBase, bold, col);
        tv.setSingleLine(true);
        tv.setEllipsize(TextUtils.TruncateAt.END);
        return tv;
    }

    static TextView makeMonoText(Context ctx, ThemePalette pal, String s, float spBase, boolean bold, int col) {
        TextView tv = new TextView(ctx);
        tv.setText(s != null ? s : "");
        tv.setTextSize(TypedValue.COMPLEX_UNIT_SP, pal.sp(spBase));
        tv.setTypeface(Typeface.MONOSPACE, bold ? Typeface.BOLD : Typeface.NORMAL);
        tv.setTextColor(col);
        return tv;
    }

    static ImageView makeIconView(Context ctx, int iconId, int sizePx, int col, int cutout) {
        ImageView iv = new ImageView(ctx);
        iv.setImageDrawable(VgaIcons.make(iconId, sizePx, col, cutout));
        iv.setLayoutParams(new LinearLayout.LayoutParams(sizePx, sizePx));
        return iv;
    }

    static View makeIconBtn(Context ctx, ThemePalette pal, int iconId, int fg, int bg, int border,
                            String desc, View.OnClickListener onClick) {
        FrameLayout btn = new FrameLayout(ctx);
        int sz = pal.dp(40);
        btn.setLayoutParams(new LinearLayout.LayoutParams(sz, sz));
        btn.setBackground(pal.rippleRoundRect(bg, border, border != 0 ? 1f : 0f, 10f));
        if (desc != null && !desc.isEmpty()) btn.setContentDescription(desc);
        ImageView iv = makeIconView(ctx, iconId, pal.dp(18), fg, bg);
        FrameLayout.LayoutParams lp = new FrameLayout.LayoutParams(pal.dp(18), pal.dp(18));
        lp.gravity = Gravity.CENTER;
        iv.setLayoutParams(lp);
        btn.addView(iv);
        btn.setOnClickListener(onClick);
        return btn;
    }

    static View makeCompactHdrIconBtn(Context ctx, ThemePalette pal, int iconId, int fg, int bg, int border,
                                      int szDp, String desc, View.OnClickListener onClick) {
        FrameLayout btn = new FrameLayout(ctx);
        int sz = pal.dp(szDp);
        int icSz = pal.dp(szDp >= 38 ? 18 : 16);
        btn.setLayoutParams(new LinearLayout.LayoutParams(sz, sz));
        btn.setBackground(pal.rippleRoundRect(bg, border, border != 0 ? 1f : 0f, 10f));
        if (desc != null && !desc.isEmpty()) btn.setContentDescription(desc);
        ImageView iv = makeIconView(ctx, iconId, icSz, fg, bg);
        FrameLayout.LayoutParams lp = new FrameLayout.LayoutParams(icSz, icSz);
        lp.gravity = Gravity.CENTER;
        iv.setLayoutParams(lp);
        btn.addView(iv);
        btn.setOnClickListener(onClick);
        return btn;
    }

    static View makeButton(Context ctx, ThemePalette pal, String label, int iconId, int bg, int bgHov,
                           int fg, int border, float radDp, boolean bold, View.OnClickListener onClick) {
        LinearLayout btn = new LinearLayout(ctx);
        btn.setOrientation(LinearLayout.HORIZONTAL);
        btn.setGravity(Gravity.CENTER);
        btn.setMinimumHeight(pal.dp(42));
        btn.setMinimumWidth(pal.dp(42));
        btn.setPadding(pal.dp(12), pal.dp(8), pal.dp(12), pal.dp(8));
        btn.setBackground(pal.rippleRoundRect(bg, border, border != 0 ? 1f : 0f, radDp));
        if (iconId > 0) {
            btn.addView(makeIconView(ctx, iconId, pal.dp(16), fg, bg));
            addHSpace(ctx, pal, btn, 7);
        }
        TextView tv = makeSingleLineText(ctx, pal, label, 12.5f, bold, fg);
        btn.addView(tv);
        btn.setOnClickListener(onClick);
        return btn;
    }

    static View makeNavRow(Context ctx, ThemePalette pal, String label, int iconId, boolean active,
                           boolean enabled, int bg, int fg, View.OnClickListener onClick) {
        LinearLayout row = new LinearLayout(ctx);
        row.setOrientation(LinearLayout.HORIZONTAL);
        row.setGravity(Gravity.CENTER_VERTICAL);
        row.setMinimumHeight(pal.dp(42));
        row.setPadding(pal.dp(12), pal.dp(8), pal.dp(12), pal.dp(8));
        row.setBackground(active
            ? pal.roundRect(bg, pal.primaryBg, 1f, 10f)
            : pal.rippleRoundRect(bg, 0, 0f, 10f));
        row.addView(makeIconView(ctx, iconId, pal.dp(18), active ? pal.primaryBg : fg, pal.headerBg));
        addHSpace(ctx, pal, row, 10);
        row.addView(makeSingleLineText(ctx, pal, label, 13f, active, active ? pal.text : fg));
        row.setEnabled(enabled);
        row.setOnClickListener(onClick);
        return row;
    }

    static View makeRailItem(Context ctx, ThemePalette pal, String label, int iconId, boolean active,
                             boolean enabled, View.OnClickListener onClick) {
        LinearLayout item = new LinearLayout(ctx);
        item.setOrientation(LinearLayout.VERTICAL);
        item.setGravity(Gravity.CENTER);
        item.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        item.setPadding(pal.dp(4), pal.dp(8), pal.dp(4), pal.dp(8));
        item.setBackground(active ? pal.roundRect(pal.tabAct, pal.primaryBg, 1f, 10f)
            : pal.rippleRoundRect(Color.TRANSPARENT, 0, 0f, 10f));
        int fg = active ? pal.text : (enabled ? pal.muted : ThemePalette.withAlpha(pal.muted, 100));
        item.addView(makeIconView(ctx, iconId, pal.dp(18), active ? pal.primaryBg : fg, pal.headerBg));
        addVSpace(ctx, pal, item, 3);
        TextView tv = makeSingleLineText(ctx, pal, label, 9.5f, active, fg);
        tv.setGravity(Gravity.CENTER);
        item.addView(tv);
        item.setEnabled(enabled);
        item.setOnClickListener(onClick);
        return item;
    }

    static View makeModalHeader(Context ctx, ThemePalette pal, String lang, String title, final Runnable onClose) {
        LinearLayout h = new LinearLayout(ctx);
        h.setOrientation(LinearLayout.HORIZONTAL);
        h.setGravity(Gravity.CENTER_VERTICAL);
        TextView tv = makeText(ctx, pal, title, 16.5f, true, pal.text);
        tv.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        h.addView(tv);
        View close = makeButton(ctx, pal, "✕", 0, pal.secBg, pal.secHov, pal.text, pal.cardBorder, 10f, true,
            new View.OnClickListener() {
                @Override public void onClick(View v) { onClose.run(); }
            });
        close.setContentDescription(UiStrings.cancel(lang));
        h.addView(close);
        return h;
    }

    static View makeSegmentedRow(Context ctx, ThemePalette pal, LayoutClassifier layout,
                                 String[] labels, int selectedIdx, final IntConsumer onSelect) {
        float effModalW = layout.modalMaxWidthDp / pal.fontScale;
        int perRow = labels.length;
        if (labels.length >= 5 && effModalW < 420f) {
            perRow = (effModalW < 280f) ? 2 : 3;
        } else if (labels.length >= 3 && effModalW < 330f) {
            perRow = (effModalW < 230f) ? 1 : 2;
        }
        boolean allowWrap = (effModalW / Math.max(1, perRow)) < 120f;
        LinearLayout outer = new LinearLayout(ctx);
        outer.setOrientation(LinearLayout.VERTICAL);
        for (int r = 0; r < labels.length; r += perRow) {
            LinearLayout row = new LinearLayout(ctx);
            row.setOrientation(LinearLayout.HORIZONTAL);
            row.setBaselineAligned(false);
            for (int c = 0; c < perRow; ++c) {
                int i = r + c;
                if (i < labels.length) {
                    final int idx = i;
                    final boolean sel = (i == selectedIdx);
                    View b;
                    if (allowWrap) {
                        LinearLayout wrapBtn = new LinearLayout(ctx);
                        wrapBtn.setOrientation(LinearLayout.HORIZONTAL);
                        wrapBtn.setGravity(Gravity.CENTER);
                        wrapBtn.setMinimumHeight(pal.dp(42));
                        wrapBtn.setPadding(pal.dp(8), pal.dp(8), pal.dp(8), pal.dp(8));
                        wrapBtn.setBackground(pal.rippleRoundRect(
                            sel ? pal.primaryBg : pal.secBg, sel ? 0 : pal.cardBorder, sel ? 0f : 1f, 8f));
                        TextView tv = makeText(ctx, pal, labels[i], 12f, sel, sel ? Color.WHITE : pal.text);
                        tv.setGravity(Gravity.CENTER);
                        tv.setMaxLines(2);
                        tv.setEllipsize(TextUtils.TruncateAt.END);
                        wrapBtn.addView(tv);
                        wrapBtn.setOnClickListener(new View.OnClickListener() {
                            @Override public void onClick(View v) { onSelect.accept(idx); }
                        });
                        b = wrapBtn;
                    } else {
                        b = makeButton(ctx, pal, labels[i], 0,
                            sel ? pal.primaryBg : pal.secBg, pal.secHov,
                            sel ? Color.WHITE : pal.text, sel ? 0 : pal.cardBorder, 8f, sel,
                            new View.OnClickListener() {
                                @Override public void onClick(View v) { onSelect.accept(idx); }
                            });
                    }
                    b.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
                    row.addView(b);
                } else {
                    View sp = new View(ctx);
                    sp.setLayoutParams(new LinearLayout.LayoutParams(0, 1, 1f));
                    row.addView(sp);
                }
                if (c < perRow - 1) addHSpace(ctx, pal, row, 6);
            }
            outer.addView(row);
            if (r + perRow < labels.length) addVSpace(ctx, pal, outer, 6);
        }
        return outer;
    }

    static void addMetricGrid(Context ctx, ThemePalette pal, LayoutClassifier layout,
                              LinearLayout parent, String[][] items) {
        float effW = layout.contentWidthDp / pal.fontScale;
        int cols = (layout.fourColMetrics && effW >= 640f) ? 4 : ((layout.twoColMetrics && effW >= 310f) ? 2 : 1);
        final int[] accCols = { pal.female, pal.primaryBg, pal.mint, pal.male };
        for (int i = 0; i < items.length; i += cols) {
            LinearLayout row = new LinearLayout(ctx);
            row.setOrientation(LinearLayout.HORIZONTAL);
            row.setBaselineAligned(false);
            row.setLayoutParams(new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
            for (int c = 0; c < cols; ++c) {
                int idx = i + c;
                if (idx < items.length) {
                    LinearLayout card = makeCard(ctx, pal, 12f, pal.cardBg, pal.cardBorder, 12);
                    card.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
                    if (cols > 1) card.setMinimumHeight(pal.sdp(78));
                    int acc = accCols[idx % accCols.length];
                    View topBar = new View(ctx);
                    topBar.setLayoutParams(new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, pal.dp(3)));
                    topBar.setBackground(pal.roundRect(acc, 0, 0f, 2f));
                    card.addView(topBar);
                    addVSpace(ctx, pal, card, 7);
                    card.addView(makeText(ctx, pal, items[idx][0], 11f, false, pal.muted));
                    addVSpace(ctx, pal, card, 3);
                    card.addView(makeText(ctx, pal, items[idx][1], 13.5f, true, pal.text));
                    row.addView(card);
                } else {
                    View sp = new View(ctx);
                    sp.setLayoutParams(new LinearLayout.LayoutParams(0, 1, 1f));
                    row.addView(sp);
                }
                if (c < cols - 1) addHSpace(ctx, pal, row, 8);
            }
            parent.addView(row);
            if (i + cols < items.length) addVSpace(ctx, pal, parent, 8);
        }
    }

    static void addKeyValRow(Context ctx, ThemePalette pal, LinearLayout parent, String k, String v) {
        LinearLayout row = new LinearLayout(ctx);
        row.setOrientation(LinearLayout.HORIZONTAL);
        row.setPadding(0, pal.dp(4), 0, pal.dp(4));
        TextView tk = makeText(ctx, pal, k, 12f, false, pal.muted);
        tk.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 0.9f));
        TextView tv = makeText(ctx, pal, v, 12.5f, true, pal.text);
        tv.setGravity(Gravity.END);
        tv.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1.3f));
        row.addView(tk);
        addHSpace(ctx, pal, row, 8);
        row.addView(tv);
        parent.addView(row);
    }

    static void addVSpace(Context ctx, ThemePalette pal, ViewGroup p, int dpVal) {
        View v = new View(ctx);
        v.setLayoutParams(new LinearLayout.LayoutParams(1, pal.dp(dpVal)));
        p.addView(v);
    }

    static void addHSpace(Context ctx, ThemePalette pal, ViewGroup p, int dpVal) {
        View v = new View(ctx);
        v.setLayoutParams(new LinearLayout.LayoutParams(pal.dp(dpVal), 1));
        p.addView(v);
    }

    static View makeThinDivider(Context ctx, ThemePalette pal) {
        View line = new View(ctx);
        line.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, Math.max(1, pal.dp(1))));
        line.setBackgroundColor(pal.cardBorder);
        return line;
    }

    static void addDivider(Context ctx, ThemePalette pal, ViewGroup p, int marginDp) {
        addVSpace(ctx, pal, p, marginDp);
        p.addView(makeThinDivider(ctx, pal));
        addVSpace(ctx, pal, p, marginDp);
    }

    static TextView makeInfoPill(Context ctx, ThemePalette pal, String txt, int fgCol) {
        TextView tv = makeSingleLineText(ctx, pal, txt, 11.5f, true, fgCol);
        tv.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        tv.setGravity(Gravity.CENTER);
        tv.setPadding(pal.dp(10), pal.dp(5), pal.dp(10), pal.dp(5));
        tv.setBackground(pal.roundRect(pal.pillBg, pal.cardBorder, 1f, 16f));
        return tv;
    }

    static View makeDeltaChip(Context ctx, ThemePalette pal, String txt, int fgCol, int bgCol, int borderCol) {
        TextView tv = makeSingleLineText(ctx, pal, txt, 11.2f, true, fgCol);
        tv.setGravity(Gravity.CENTER);
        tv.setPadding(pal.dp(10), pal.dp(5), pal.dp(10), pal.dp(5));
        tv.setBackground(pal.roundRect(bgCol, borderCol, 1f, 14f));
        return tv;
    }

    /**
     * ScrollView subclass that prevents GrapheneOS / AOSP focus-restoration scroll jumps
     * and applies saved scroll positions synchronously inside onLayout before the first draw.
     */
    static class StableScrollView extends ScrollView {
        private int pendingScrollY = -1;

        StableScrollView(Context ctx) {
            super(ctx);
            setFocusable(false);
            setFocusableInTouchMode(false);
        }

        void setPendingScrollY(int targetY) {
            this.pendingScrollY = Math.max(0, targetY);
            super.setScrollY(this.pendingScrollY);
        }

        int getEffectiveScrollY() {
            if (pendingScrollY >= 0 && !isLaidOut()) {
                return pendingScrollY;
            }
            return getScrollY();
        }

        void applyClampedScroll(int targetY) {
            int maxScroll = 0;
            if (getChildCount() > 0) {
                int availH = Math.max(0, getHeight() - getPaddingTop() - getPaddingBottom());
                maxScroll = Math.max(0, getChildAt(0).getHeight() - availH);
            }
            super.scrollTo(0, Math.min(Math.max(0, targetY), maxScroll));
        }

        @Override
        protected void onLayout(boolean changed, int l, int t, int r, int b) {
            super.onLayout(changed, l, t, r, b);
            if (pendingScrollY >= 0) {
                int y = pendingScrollY;
                pendingScrollY = -1;
                applyClampedScroll(y);
            }
        }

        @Override
        protected int computeScrollDeltaToGetChildRectOnScreen(Rect rect) {
            return 0;
        }

        @Override
        public void requestChildFocus(View child, View focused) {
            // Suppress ScrollView auto-scrolling to focused children after popup/modal dismissal
        }
    }

    static final class MaxHeightScrollView extends StableScrollView {
        private final int maxHeightPx;

        MaxHeightScrollView(Context ctx, int maxHeightPx) {
            super(ctx);
            this.maxHeightPx = Math.max(100, maxHeightPx);
        }

        @Override
        protected void onMeasure(int widthMeasureSpec, int heightMeasureSpec) {
            int bounded = MeasureSpec.makeMeasureSpec(maxHeightPx, MeasureSpec.AT_MOST);
            super.onMeasure(widthMeasureSpec, bounded);
        }
    }
}
