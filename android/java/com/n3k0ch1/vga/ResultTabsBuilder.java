package com.n3k0ch1.vga;

import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.graphics.Color;
import android.text.TextUtils;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.widget.FrameLayout;
import android.widget.HorizontalScrollView;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.TextView;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Locale;

import static com.n3k0ch1.vga.UiWidgets.*;

/** All 5 Acoustic Result Tabs (Overview, Voice Coach, Pitch, Resonance, Details) + Session Delta Biofeedback. */
final class ResultTabsBuilder {
    private ResultTabsBuilder() {}

    static void populateResultScrollCol(final MainActivity act, LinearLayout col) {
        if (act.layout.useBottomNav && act.currentTab == 0) {
            col.addView(NavShellBuilder.buildCompactQuickActionsStrip(act));
            addVSpace(act, act.pal, col, 12);
        }
        if (act.currentTab == 0) buildOverviewTab(act, col);
        else if (act.currentTab == 1) buildCoachingTab(act, col);
        else if (act.currentTab == 2) buildPitchTab(act, col);
        else if (act.currentTab == 3) buildFormantsTab(act, col);
        else buildDetailsTab(act, col);
    }

    private static View buildSessionDeltaStrip(final MainActivity act, AnalysisResult r) {
        final ThemePalette pal = act.pal;
        LinearLayout box = new LinearLayout(act);
        box.setOrientation(LinearLayout.VERTICAL);
        box.setGravity(Gravity.CENTER_HORIZONTAL);
        box.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        box.setPadding(pal.dp(10), pal.dp(9), pal.dp(10), pal.dp(9));
        box.setBackground(pal.roundRect(pal.sumBg, pal.sumBorder, 1f, 14f));

        final int total = act.sessionTakes.size();
        final int curIdx = Math.max(0, Math.min(total - 1, act.activeTakeIdx));
        View switcherPill = NavShellBuilder.makeTakeSwitcherPill(act, false);

        if (curIdx <= 0) {
            LinearLayout baseRow = new LinearLayout(act);
            baseRow.setOrientation(LinearLayout.HORIZONTAL);
            baseRow.setGravity(Gravity.CENTER);
            baseRow.addView(switcherPill);
            addHSpace(act, pal, baseRow, 8);
            baseRow.addView(makeDeltaChip(act, pal, UiStrings.baselineTakeBadge(act.lang), pal.muted, pal.pillBg, pal.cardBorder));
            if (total > 1) {
                addHSpace(act, pal, baseRow, 8);
                TextView jumpLatest = makeSingleLineText(act, pal, UiStrings.latestTakeBtn(act.lang), 11f, true, Color.WHITE);
                jumpLatest.setGravity(Gravity.CENTER);
                jumpLatest.setMinimumHeight(pal.dp(32));
                jumpLatest.setPadding(pal.dp(10), pal.dp(5), pal.dp(10), pal.dp(5));
                jumpLatest.setBackground(pal.rippleRoundRect(pal.primaryBg, 0, 0f, 15f));
                jumpLatest.setOnClickListener(new View.OnClickListener() {
                    @Override public void onClick(View v) { act.selectSessionTake(total - 1); }
                });
                baseRow.addView(jumpLatest);
            }
            box.addView(baseRow);
            return box;
        }

        AnalysisResult prev = act.sessionTakes.get(curIdx - 1).result;
        boolean maleGoal = "male".equals(act.identity);
        boolean femGoal = "female".equals(act.identity);
        boolean nbGoal = "nonbinary".equals(act.identity);

        double dPct = maleGoal ? (r.malePct - prev.malePct) : (r.femalePct - prev.femalePct);
        String sPct = String.format(Locale.US, maleGoal ? "Δ %+.1f%% M" : "Δ %+.1f%% F", dPct);
        int pctFg, pctBg, pctBr;
        if (femGoal || maleGoal) {
            if (dPct >= 0.35) { pctFg = pal.green; pctBg = pal.greenBg; pctBr = pal.green; }
            else if (dPct <= -0.35) { pctFg = pal.overlap; pctBg = pal.overlapBg; pctBr = pal.overlap; }
            else { pctFg = pal.muted; pctBg = pal.pillBg; pctBr = pal.cardBorder; }
        } else if (nbGoal) {
            double curDist = Math.abs(r.femalePct - 50.0);
            double prevDist = Math.abs(prev.femalePct - 50.0);
            if (curDist <= prevDist - 0.35) { pctFg = pal.green; pctBg = pal.greenBg; pctBr = pal.green; }
            else { pctFg = pal.purpleTxt; pctBg = pal.purpleBg; pctBr = pal.purpleTxt; }
        } else {
            if (dPct >= 0.35) { pctFg = pal.female; pctBg = pal.femaleBg; pctBr = pal.female; }
            else if (dPct <= -0.35) { pctFg = pal.male; pctBg = pal.maleBg; pctBr = pal.male; }
            else { pctFg = pal.muted; pctBg = pal.pillBg; pctBr = pal.cardBorder; }
        }

        List<View> deltaPills = new ArrayList<>();
        deltaPills.add(makeDeltaChip(act, pal, sPct, pctFg, pctBg, pctBr));

        if (r.f0Median > 0.0 && prev.f0Median > 0.0) {
            double dF0 = r.f0Median - prev.f0Median;
            String sF0 = String.format(Locale.US, "F0 %+.0f Hz", dF0);
            boolean f0Good = (femGoal && dF0 >= 2.0)
                || (maleGoal && dF0 <= -2.0)
                || (nbGoal && Math.abs(r.f0Median - 160.0) <= Math.abs(prev.f0Median - 160.0) - 2.0);
            boolean f0Away = (femGoal && dF0 <= -3.0 && r.f0Median < 195.0)
                || (maleGoal && dF0 >= 3.0 && r.f0Median > 125.0)
                || (nbGoal && Math.abs(r.f0Median - 160.0) >= Math.abs(prev.f0Median - 160.0) + 4.0);
            int f0Fg = f0Good ? pal.green : (f0Away ? pal.overlap : pal.text);
            int f0Bg = f0Good ? pal.greenBg : (f0Away ? pal.overlapBg : pal.pillBg);
            int f0Br = f0Good ? pal.green : (f0Away ? pal.overlap : pal.cardBorder);
            deltaPills.add(makeDeltaChip(act, pal, sF0, f0Fg, f0Bg, f0Br));
        }

        if (!Double.isNaN(r.vtlCm) && !Double.isNaN(prev.vtlCm)) {
            double dVtl = r.vtlCm - prev.vtlCm;
            String vtlFmt = (Math.abs(dVtl) > 0.005 && Math.abs(dVtl) < 0.095) ? "VTL %+.2f cm" : "VTL %+.1f cm";
            String sVtl = String.format(Locale.US, vtlFmt, dVtl);
            boolean vtlGood = (femGoal && dVtl <= -0.08)
                || (maleGoal && dVtl >= 0.08)
                || (nbGoal && Math.abs(r.vtlCm - 15.85) <= Math.abs(prev.vtlCm - 15.85) - 0.08);
            boolean vtlAway = (femGoal && dVtl >= 0.15 && r.vtlCm > 15.4)
                || (maleGoal && dVtl <= -0.15 && r.vtlCm < 16.5);
            int vtlFg = vtlGood ? pal.green : (vtlAway ? pal.overlap : pal.text);
            int vtlBg = vtlGood ? pal.greenBg : (vtlAway ? pal.overlapBg : pal.pillBg);
            int vtlBr = vtlGood ? pal.green : (vtlAway ? pal.overlap : pal.cardBorder);
            deltaPills.add(makeDeltaChip(act, pal, sVtl, vtlFg, vtlBg, vtlBr));
        }

        String vsTxt = String.format(Locale.US, UiStrings.vsPrevTakeFmt(act.lang), curIdx);
        float effW = act.layout.contentWidthDp / pal.fontScale;

        if (effW >= 510f) {
            LinearLayout row = new LinearLayout(act);
            row.setOrientation(LinearLayout.HORIZONTAL);
            row.setGravity(Gravity.CENTER_VERTICAL);
            row.addView(switcherPill);
            addHSpace(act, pal, row, 8);
            row.addView(makeSingleLineText(act, pal, vsTxt, 10.5f, false, pal.muted));
            for (View dp : deltaPills) {
                addHSpace(act, pal, row, 6);
                row.addView(dp);
            }
            box.addView(row);
        } else {
            LinearLayout topRow = new LinearLayout(act);
            topRow.setOrientation(LinearLayout.HORIZONTAL);
            topRow.setGravity(Gravity.CENTER);
            if (curIdx > 0) {
                TextView prevArrow = makeSingleLineText(act, pal, "‹", 15f, true, pal.text);
                prevArrow.setGravity(Gravity.CENTER);
                prevArrow.setMinimumWidth(pal.dp(32));
                prevArrow.setMinimumHeight(pal.dp(32));
                prevArrow.setBackground(pal.rippleRoundRect(pal.secBg, pal.cardBorder, 1f, 10f));
                prevArrow.setOnClickListener(new View.OnClickListener() {
                    @Override public void onClick(View v) { act.selectSessionTake(curIdx - 1); }
                });
                topRow.addView(prevArrow);
                addHSpace(act, pal, topRow, 6);
            }
            topRow.addView(switcherPill);
            if (curIdx + 1 < total) {
                addHSpace(act, pal, topRow, 6);
                TextView nextArrow = makeSingleLineText(act, pal, "›", 15f, true, pal.text);
                nextArrow.setGravity(Gravity.CENTER);
                nextArrow.setMinimumWidth(pal.dp(32));
                nextArrow.setMinimumHeight(pal.dp(32));
                nextArrow.setBackground(pal.rippleRoundRect(pal.secBg, pal.cardBorder, 1f, 10f));
                nextArrow.setOnClickListener(new View.OnClickListener() {
                    @Override public void onClick(View v) { act.selectSessionTake(curIdx + 1); }
                });
                topRow.addView(nextArrow);
            }
            addHSpace(act, pal, topRow, 8);
            topRow.addView(makeSingleLineText(act, pal, vsTxt, 11f, true, pal.muted));
            box.addView(topRow);
            addVSpace(act, pal, box, 7);

            if (effW >= 305f || deltaPills.size() <= 2) {
                LinearLayout dRow = new LinearLayout(act);
                dRow.setOrientation(LinearLayout.HORIZONTAL);
                dRow.setGravity(Gravity.CENTER);
                for (int i = 0; i < deltaPills.size(); ++i) {
                    if (i > 0) addHSpace(act, pal, dRow, 6);
                    dRow.addView(deltaPills.get(i));
                }
                box.addView(dRow);
            } else {
                LinearLayout rA = new LinearLayout(act);
                rA.setOrientation(LinearLayout.HORIZONTAL);
                rA.setGravity(Gravity.CENTER);
                rA.addView(deltaPills.get(0));
                addHSpace(act, pal, rA, 6);
                rA.addView(deltaPills.get(1));
                box.addView(rA);
                addVSpace(act, pal, box, 5);
                box.addView(deltaPills.get(2));
            }
        }
        return box;
    }

    static void buildOverviewTab(final MainActivity act, LinearLayout col) {
        final ThemePalette pal = act.pal;
        final LayoutClassifier layout = act.layout;
        final String[] ui = act.ui;
        final AnalysisResult r = act.currentResult;

        LinearLayout hero = makeRadianceCard(act, pal, 16f, pal.cardBg, pal.cardBorder, 16, 1.25f);
        View accent = new View(act);
        accent.setLayoutParams(new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, pal.dp(4)));
        accent.setBackground(pal.f2mGradient(2f));
        hero.addView(accent);
        addVSpace(act, pal, hero, 12);

        boolean compactHero = (layout.contentWidthDp / pal.fontScale) < 520f;
        LinearLayout topScores = new LinearLayout(act);
        topScores.setOrientation(LinearLayout.HORIZONTAL);
        topScores.setGravity(Gravity.CENTER_VERTICAL);

        LinearLayout fBox = new LinearLayout(act);
        fBox.setOrientation(LinearLayout.VERTICAL);
        fBox.addView(makeText(act, pal, String.format(Locale.US, "%.1f%%", r.femalePct), 28f, true, pal.female));
        fBox.addView(makeText(act, pal, ui[NativeBridge.U_FEMALE_LIKELIHOOD], 10.5f, false, pal.muted));

        int vc = (r.femalePct >= 60.0) ? pal.female : ((r.malePct >= 60.0) ? pal.male : pal.overlap);
        int vbg = (r.femalePct >= 60.0) ? pal.femaleBg : ((r.malePct >= 60.0) ? pal.maleBg : pal.overlapBg);
        LinearLayout midBox = new LinearLayout(act);
        midBox.setOrientation(LinearLayout.VERTICAL);
        midBox.setGravity(Gravity.CENTER);
        midBox.setPadding(pal.dp(8), 0, pal.dp(8), 0);

        TextView vPill = makeText(act, pal, r.verdict, 12f, true, vc);
        vPill.setMaxLines(2);
        vPill.setEllipsize(TextUtils.TruncateAt.END);
        vPill.setGravity(Gravity.CENTER);
        vPill.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        vPill.setPadding(pal.dp(14), pal.dp(5), pal.dp(14), pal.dp(5));
        vPill.setBackground(pal.roundRect(vbg, vc, 1f, 20f));
        midBox.addView(vPill);
        addVSpace(act, pal, midBox, 4);
        TextView confTv = makeText(act, pal, r.confidenceLabel, 11.5f, false, pal.muted);
        confTv.setGravity(Gravity.CENTER);
        confTv.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        midBox.addView(confTv);

        LinearLayout mBox = new LinearLayout(act);
        mBox.setOrientation(LinearLayout.VERTICAL);
        mBox.setGravity(Gravity.END);
        TextView mValTv = makeText(act, pal, String.format(Locale.US, "%.1f%%", r.malePct), 28f, true, pal.male);
        mValTv.setGravity(Gravity.END);
        mValTv.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        TextView mLblTv = makeText(act, pal, ui[NativeBridge.U_MALE_LIKELIHOOD], 10.5f, false, pal.muted);
        mLblTv.setGravity(Gravity.END);
        mLblTv.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        mBox.addView(mValTv);
        mBox.addView(mLblTv);

        if (compactHero) {
            fBox.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
            mBox.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
            topScores.addView(fBox);
            topScores.addView(mBox);
            hero.addView(topScores);
            addVSpace(act, pal, hero, 8);
            midBox.setLayoutParams(new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
            hero.addView(midBox);
        } else {
            topScores.addView(fBox);
            midBox.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
            topScores.addView(midBox);
            topScores.addView(mBox);
            hero.addView(topScores);
        }
        addVSpace(act, pal, hero, 10);

        hero.addView(new ChartViews.GaugeBarView(
            act, pal, r.femalePct, true, true,
            ui[NativeBridge.U_GAUGE_L], ui[NativeBridge.U_GAUGE_M], ui[NativeBridge.U_GAUGE_R]
        ));
        addVSpace(act, pal, hero, 8);
        if (r.filename != null && !r.filename.isEmpty()) {
            TextView fnTv = makeSingleLineText(act, pal, r.filename, 11.5f, false, pal.muted);
            fnTv.setGravity(Gravity.CENTER);
            hero.addView(fnTv);
            addVSpace(act, pal, hero, 6);
        }
        double dispHeroDur = (r.analyzedDurationS > 0.05) ? r.analyzedDurationS : r.totalDurationS;
        String chipDur = String.format(Locale.US, "%.1fs · %s %.1fs",
            dispHeroDur, ui[NativeBridge.U_VOICED_WORD], r.voicedDurationS);
        String chipF0  = String.format(Locale.US, "F0 %.0f Hz (%s)", r.f0Median, r.f0Note);
        String chipSnr = String.format(Locale.US, "SNR %.1f dB", r.snrDb);
        if ((layout.contentWidthDp / pal.fontScale) >= 470f) {
            LinearLayout metaRow = new LinearLayout(act);
            metaRow.setOrientation(LinearLayout.HORIZONTAL);
            metaRow.setGravity(Gravity.CENTER);
            metaRow.addView(makeInfoPill(act, pal, chipDur, pal.text));
            addHSpace(act, pal, metaRow, 6);
            metaRow.addView(makeInfoPill(act, pal, chipF0, pal.mint));
            addHSpace(act, pal, metaRow, 6);
            metaRow.addView(makeInfoPill(act, pal, chipSnr, pal.muted));
            hero.addView(metaRow);
        } else {
            LinearLayout metaWrap = new LinearLayout(act);
            metaWrap.setOrientation(LinearLayout.VERTICAL);
            metaWrap.setGravity(Gravity.CENTER_HORIZONTAL);
            metaWrap.addView(makeInfoPill(act, pal, chipDur, pal.text));
            addVSpace(act, pal, metaWrap, 6);
            LinearLayout r2 = new LinearLayout(act);
            r2.setOrientation(LinearLayout.HORIZONTAL);
            r2.setGravity(Gravity.CENTER);
            r2.addView(makeInfoPill(act, pal, chipF0, pal.mint));
            addHSpace(act, pal, r2, 6);
            r2.addView(makeInfoPill(act, pal, chipSnr, pal.muted));
            metaWrap.addView(r2);
            hero.addView(metaWrap);
        }

        if (act.sessionTakes.size() >= 2) {
            addVSpace(act, pal, hero, 10);
            hero.addView(buildSessionDeltaStrip(act, r));
        }

        col.addView(hero);
        addVSpace(act, pal, col, 12);

        if (!r.warnings.isEmpty()) {
            LinearLayout warnBox = makeCard(act, pal, 12f, pal.overlapBg, pal.overlap, 12);
            warnBox.addView(makeText(act, pal, UiStrings.recordingNotice(act.lang), 13f, true, pal.overlap));
            addVSpace(act, pal, warnBox, 4);
            for (String w : r.warnings) {
                warnBox.addView(makeText(act, pal, "⚠ " + w, 12f, false, pal.text));
                addVSpace(act, pal, warnBox, 2);
            }
            col.addView(warnBox);
            addVSpace(act, pal, col, 12);
        }

        LinearLayout sumCard = makeCard(act, pal, 14f, pal.sumBg, pal.sumBorder, 14);
        boolean wideSumHdr = (layout.contentWidthDp / pal.fontScale) >= 520f;
        LinearLayout sumHdr = new LinearLayout(act);
        sumHdr.setOrientation(wideSumHdr ? LinearLayout.HORIZONTAL : LinearLayout.VERTICAL);
        sumHdr.setGravity(wideSumHdr ? Gravity.CENTER_VERTICAL : Gravity.START);
        TextView sumTitle = makeText(act, pal, ui[NativeBridge.U_SUMMARY_TITLE], 14.5f, true, pal.text);
        if (wideSumHdr) {
            sumTitle.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
            sumHdr.addView(sumTitle);
            addHSpace(act, pal, sumHdr, 8);
        } else {
            sumHdr.addView(sumTitle);
            addVSpace(act, pal, sumHdr, 6);
        }

        LinearLayout sumChips = new LinearLayout(act);
        sumChips.setOrientation(LinearLayout.HORIZONTAL);
        sumChips.setGravity(Gravity.CENTER_VERTICAL);
        sumChips.addView(NavShellBuilder.makeVoiceGoalChip(act, true, true));
        addHSpace(act, pal, sumChips, 6);

        int mKey = "combined".equals(act.explMode) ? NativeBridge.U_EXPL_COMB
            : ("expert".equals(act.explMode) ? NativeBridge.U_EXPL_EXP : NativeBridge.U_EXPL_BEG);
        final int curModeIdx = "combined".equals(act.explMode) ? 1 : ("expert".equals(act.explMode) ? 2 : 0);
        TextView modeChip = makeSingleLineText(act, pal, ui[mKey] + "  ▾", 11.2f, true, pal.mint);
        modeChip.setMaxWidth(pal.dp(Math.max(115, Math.min(180, layout.contentWidthDp - 170))));
        modeChip.setMinimumHeight(pal.dp(32));
        modeChip.setGravity(Gravity.CENTER);
        modeChip.setPadding(pal.dp(11), pal.dp(5), pal.dp(11), pal.dp(5));
        modeChip.setBackground(pal.rippleRoundRect(pal.pillBg, pal.sumBorder, 1f, 16f));
        modeChip.setOnClickListener(new View.OnClickListener() {
            @Override public void onClick(View v) {
                final String[] modeVals = { "beginner", "combined", "expert" };
                final String[] modeLabels = {
                    act.ui[NativeBridge.U_EXPL_BEG],
                    act.ui[NativeBridge.U_EXPL_COMB],
                    act.ui[NativeBridge.U_EXPL_EXP]
                };
                showStyledDropdown(act, v, modeLabels, curModeIdx, new IntConsumer() {
                    @Override public void accept(int idx) {
                        if (idx >= 0 && idx < modeVals.length && !modeVals[idx].equals(act.explMode)) {
                            act.explMode = modeVals[idx];
                            act.savePrefs();
                            act.reformatCurrentResult();
                            act.refreshResultTabInPlace();
                        }
                    }
                });
            }
        });
        sumChips.addView(modeChip);
        sumHdr.addView(sumChips);
        sumCard.addView(sumHdr);
        addVSpace(act, pal, sumCard, 8);
        TextView sumBody = makeText(act, pal, r.beginnerSummary, 13f, false, pal.text);
        sumBody.setLineSpacing(pal.dp(3), 1.0f);
        sumCard.addView(sumBody);

        LinearLayout coachCta = makeCard(act, pal, 12f, pal.cardBg, pal.cardBorder, 12);
        LinearLayout ctaRow = new LinearLayout(act);
        ctaRow.setOrientation(layout.contentWidthDp >= 440 ? LinearLayout.HORIZONTAL : LinearLayout.VERTICAL);
        ctaRow.setGravity(Gravity.CENTER_VERTICAL);
        TextView ctaMsg = makeText(act, pal, ui[NativeBridge.U_COACH_CALLOUT], 12.5f, false, pal.text);
        if (layout.contentWidthDp >= 440) {
            ctaMsg.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
            ctaRow.addView(ctaMsg);
            addHSpace(act, pal, ctaRow, 10);
        } else {
            ctaRow.addView(ctaMsg);
            addVSpace(act, pal, ctaRow, 8);
        }
        String goalShort = "female".equals(act.identity) ? UiStrings.identityFemaleShort(act.lang)
            : ("male".equals(act.identity) ? UiStrings.identityMaleShort(act.lang)
            : ("nonbinary".equals(act.identity) ? UiStrings.identityNonbinaryShort(act.lang) : ""));
        String ctaLabel = formatCoachingCtaLabel(ui[NativeBridge.U_OPEN_COACHING], goalShort);
        ctaRow.addView(makeButton(act, pal, ctaLabel, VgaIcons.ICON_COACH,
            pal.primaryBg, pal.primaryHov, Color.WHITE, 0, 10f, false, new View.OnClickListener() {
                @Override public void onClick(View v) { act.selectTab(1); }
            }));
        coachCta.addView(ctaRow);

        ChartViews.RadarProfileView radar = new ChartViews.RadarProfileView(act, pal, r, act.identity, ui);

        if (layout.twoColOverview) {
            LinearLayout row2 = new LinearLayout(act);
            row2.setOrientation(LinearLayout.HORIZONTAL);
            LinearLayout left = new LinearLayout(act);
            left.setOrientation(LinearLayout.VERTICAL);
            left.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1.35f));
            left.addView(sumCard);
            addVSpace(act, pal, left, 10);
            left.addView(coachCta);

            radar.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
            row2.addView(left);
            addHSpace(act, pal, row2, 12);
            row2.addView(radar);
            col.addView(row2);
        } else {
            col.addView(sumCard);
            addVSpace(act, pal, col, 10);
            col.addView(radar);
            addVSpace(act, pal, col, 10);
            col.addView(coachCta);
        }
        addVSpace(act, pal, col, 12);

        int prof = r.getEffectiveProfileMode(act.identity);
        List<View> ovCards = new ArrayList<>();
        for (int i = 0; i < r.pillars.size(); ++i) {
            ovCards.add(buildPillarCard(act, i, r.pillars.get(i), prof));
        }
        ovCards.add(buildObservationsCard(act, r));

        if (layout.twoColOverview) {
            for (int i = 0; i < ovCards.size(); i += 2) {
                LinearLayout pair = new LinearLayout(act);
                pair.setOrientation(LinearLayout.HORIZONTAL);
                pair.setBaselineAligned(false);
                View c1 = ovCards.get(i);
                c1.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
                pair.addView(c1);
                addHSpace(act, pal, pair, 12);
                if (i + 1 < ovCards.size()) {
                    View c2 = ovCards.get(i + 1);
                    c2.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
                    pair.addView(c2);
                } else {
                    View sp = new View(act);
                    sp.setLayoutParams(new LinearLayout.LayoutParams(0, 1, 1f));
                    pair.addView(sp);
                }
                col.addView(pair);
                if (i + 2 < ovCards.size()) addVSpace(act, pal, col, 12);
            }
        } else {
            for (int i = 0; i < ovCards.size(); ++i) {
                col.addView(ovCards.get(i));
                if (i + 1 < ovCards.size()) addVSpace(act, pal, col, 10);
            }
        }
    }

    private static View buildPillarCard(final MainActivity act, final int idx, AnalysisResult.Pillar p, int prof) {
        final ThemePalette pal = act.pal;
        final String[] ui = act.ui;
        String pStr;
        int pCol = pal.muted;
        if (!p.hasScore()) {
            pStr = ui[NativeBridge.U_NA];
        } else {
            double shown = (prof == 1) ? (100.0 - p.scoreFemalePct)
                : ((prof == 2) ? Math.max(0.0, 100.0 - Math.abs(p.scoreFemalePct - 50.0) * 2.0) : p.scoreFemalePct);
            String wLbl = (prof == 1) ? ui[NativeBridge.U_MALE_W]
                : ((prof == 2) ? ui[NativeBridge.U_NEUTRAL_W] : ui[NativeBridge.U_FEMALE_W]);
            pStr = String.format(Locale.US, "%.0f%% %s", shown, wLbl);
            pCol = (p.scoreFemalePct >= 62.0) ? pal.female : ((p.scoreFemalePct <= 38.0) ? pal.male : pal.purpleTxt);
        }

        LinearLayout outer = new LinearLayout(act);
        outer.setOrientation(LinearLayout.HORIZONTAL);
        outer.setBackground(pal.rippleRadianceCard(pal.cardBg, pal.cardBorder, 1f, 14f, 0.38f));
        outer.setElevation(pal.dp(pal.dark ? 2 : 3));
        int pad = pal.dp(14);
        outer.setPadding(pad, pad, pad, pad);
        final int targetTab = (idx == 0) ? 2 : ((idx == 1 || idx == 2) ? 3 : 4);
        final int targetTabKey = (idx == 0) ? NativeBridge.U_TAB_PITCH
            : ((idx == 1 || idx == 2) ? NativeBridge.U_TAB_FORMANTS : NativeBridge.U_TAB_DETAILS);
        outer.setContentDescription(p.name + " · " + ui[targetTabKey]);
        outer.setOnClickListener(new View.OnClickListener() {
            @Override public void onClick(View v) { act.selectTab(targetTab); }
        });

        View strip = new View(act);
        LinearLayout.LayoutParams sLp = new LinearLayout.LayoutParams(pal.dp(4), ViewGroup.LayoutParams.MATCH_PARENT);
        sLp.rightMargin = pal.dp(12);
        strip.setLayoutParams(sLp);
        strip.setBackground(pal.roundRect(pCol, 0, 0f, 2f));
        outer.addView(strip);

        LinearLayout pc = new LinearLayout(act);
        pc.setOrientation(LinearLayout.VERTICAL);
        pc.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        LinearLayout head = new LinearLayout(act);
        head.setOrientation(LinearLayout.HORIZONTAL);
        head.setGravity(Gravity.CENTER_VERTICAL);
        TextView pName = makeText(act, pal, p.name, 14.5f, true, pal.text);
        pName.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        head.addView(pName);

        addHSpace(act, pal, head, 8);
        LinearLayout rCol = new LinearLayout(act);
        rCol.setOrientation(LinearLayout.VERTICAL);
        rCol.setGravity(Gravity.END);
        TextView pValTv = makeText(act, pal, pStr + "  ›", 13f, true, pCol);
        pValTv.setGravity(Gravity.END);
        rCol.addView(pValTv);
        if (p.weightPct > 0.0) {
            TextView wTv = makeSingleLineText(act, pal, ui[NativeBridge.U_WEIGHT] + ": " + Math.round(p.weightPct) + "%", 10.5f, false, pal.muted);
            wTv.setGravity(Gravity.END);
            rCol.addView(wTv);
        }
        head.addView(rCol);
        pc.addView(head);
        addVSpace(act, pal, pc, 6);

        pc.addView(new ChartViews.GaugeBarView(act, pal, p.scoreFemalePct, p.hasScore(), false, "", "", ""));
        addVSpace(act, pal, pc, 6);

        pc.addView(makeText(act, pal, ui[NativeBridge.U_MEASURED] + ": " + p.measuredSummary, 12.5f, true, pal.text));
        if (!p.referenceNorms.isEmpty()) {
            addVSpace(act, pal, pc, 3);
            pc.addView(makeText(act, pal, ui[NativeBridge.U_TYP_RANGE] + ": " + p.referenceNorms, 11.5f, false, pal.muted));
        }
        if (!p.interpretation.isEmpty()) {
            addVSpace(act, pal, pc, 4);
            pc.addView(makeText(act, pal, p.interpretation, 12.5f, false, pal.muted));
        }
        outer.addView(pc);
        return outer;
    }

    private static View buildObservationsCard(MainActivity act, AnalysisResult r) {
        final ThemePalette pal = act.pal;
        final String[] ui = act.ui;
        LinearLayout obs = makeCard(act, pal, 12f, pal.cardBg, pal.cardBorder, 14);
        obs.addView(makeText(act, pal, ui[NativeBridge.U_OBS_TITLE], 14f, true, pal.text));
        addVSpace(act, pal, obs, 6);
        if (r.warnings.isEmpty() && r.diagnostics.isEmpty()) {
            obs.addView(makeText(act, pal, "• " + ui[NativeBridge.U_OBS_CLEAN], 12.5f, false, pal.green));
        } else {
            for (String w : r.warnings) {
                obs.addView(makeText(act, pal, "⚠ " + w, 12.5f, false, pal.overlap));
                addVSpace(act, pal, obs, 3);
            }
            for (String d : r.diagnostics) {
                obs.addView(makeText(act, pal, "• " + d, 12.5f, false, pal.muted));
                addVSpace(act, pal, obs, 3);
            }
        }
        return obs;
    }

    static void buildCoachingTab(final MainActivity act, LinearLayout col) {
        final ThemePalette pal = act.pal;
        final LayoutClassifier layout = act.layout;
        final String[] ui = act.ui;
        final AnalysisResult r = act.currentResult;

        LinearLayout headerCard = makeRadianceCard(act, pal, 16f, pal.cardBg, pal.cardBorder, 14, 0.90f);
        headerCard.addView(makeText(act, pal, ui[NativeBridge.U_COACH_TITLE], 16f, true, pal.text));
        addVSpace(act, pal, headerCard, 4);
        headerCard.addView(makeText(act, pal, ui[NativeBridge.U_COACH_DESC], 12.5f, false, pal.muted));
        addVSpace(act, pal, headerCard, 12);

        boolean wideIds = (layout.contentWidthDp / pal.fontScale) >= 540f;
        LinearLayout idRow = new LinearLayout(act);
        idRow.setOrientation(wideIds ? LinearLayout.HORIZONTAL : LinearLayout.VERTICAL);
        final String[] ids = { "female", "male", "nonbinary" };
        final int[] idKeys = { NativeBridge.U_ID_F, NativeBridge.U_ID_M, NativeBridge.U_ID_NB };
        for (int i = 0; i < 3; ++i) {
            final String iv = ids[i];
            boolean sel = iv.equals(act.identity);
            int bg = sel ? (i == 0 ? pal.femaleBg : (i == 1 ? pal.maleBg : pal.purpleBg)) : pal.secBg;
            int fg = sel ? (i == 0 ? pal.female : (i == 1 ? pal.male : pal.purpleTxt)) : pal.text;
            int br = sel ? fg : pal.cardBorder;
            View b = makeButton(act, pal, ui[idKeys[i]], 0, bg, pal.secHov, fg, br, 10f, true, new View.OnClickListener() {
                @Override public void onClick(View v) {
                    act.identity = iv;
                    act.identityConfirmed = true;
                    act.savePrefs();
                    act.reformatCurrentResult();
                    act.refreshResultTabInPlace();
                }
            });
            if (wideIds) {
                b.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
                idRow.addView(b);
                if (i < 2) addHSpace(act, pal, idRow, 8);
            } else {
                b.setLayoutParams(new LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
                idRow.addView(b);
                if (i < 2) addVSpace(act, pal, idRow, 8);
            }
        }
        headerCard.addView(idRow);

        if (!act.identity.isEmpty()) {
            addVSpace(act, pal, headerCard, 10);
            int gKey = "female".equals(act.identity) ? NativeBridge.U_GOAL_F
                : ("male".equals(act.identity) ? NativeBridge.U_GOAL_M : NativeBridge.U_GOAL_NB);
            boolean wideGoal = (layout.contentWidthDp / pal.fontScale) >= 460f;
            LinearLayout goalRow = new LinearLayout(act);
            goalRow.setOrientation(wideGoal ? LinearLayout.HORIZONTAL : LinearLayout.VERTICAL);
            goalRow.setGravity(wideGoal ? Gravity.CENTER_VERTICAL : Gravity.START);
            TextView gTv = makeText(act, pal, ui[gKey], 12.5f, true, pal.mint);
            if (wideGoal) {
                gTv.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
                goalRow.addView(gTv);
                addHSpace(act, pal, goalRow, 10);
            } else {
                goalRow.addView(gTv);
                addVSpace(act, pal, goalRow, 8);
            }
            goalRow.addView(makeButton(act, pal,
                ui[NativeBridge.U_HIDE_TIPS],
                0, pal.pillBg, pal.secHov, pal.text, pal.cardBorder, 14f, false,
                new View.OnClickListener() {
                    @Override public void onClick(View v) {
                        act.identity = "";
                        act.activeLiveDrill = null;
                        act.savePrefs();
                        act.reformatCurrentResult();
                        act.refreshResultTabInPlace();
                    }
                }));
            headerCard.addView(goalRow);
        }
        col.addView(headerCard);
        addVSpace(act, pal, col, 12);

        if (act.identity.isEmpty()) {
            LinearLayout locked = makeCard(act, pal, 14f, pal.cardBg, pal.cardBorder, 20);
            locked.setGravity(Gravity.CENTER_HORIZONTAL);
            locked.addView(makeIconView(act, VgaIcons.ICON_LOCK, pal.dp(34), pal.muted, pal.cardBg));
            addVSpace(act, pal, locked, 10);
            TextView lm = makeText(act, pal, ui[NativeBridge.U_LOCKED_MSG], 13.5f, false, pal.muted);
            lm.setGravity(Gravity.CENTER);
            locked.addView(lm);
            col.addView(locked);
            return;
        }

        for (int i = 0; i < r.coaching.size(); i += (layout.twoColCoaching ? 2 : 1)) {
            if (layout.twoColCoaching) {
                LinearLayout pair = new LinearLayout(act);
                pair.setOrientation(LinearLayout.HORIZONTAL);
                View c1 = buildSingleCoachCard(act, r.coaching.get(i));
                c1.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
                pair.addView(c1);
                addHSpace(act, pal, pair, 12);
                if (i + 1 < r.coaching.size()) {
                    View c2 = buildSingleCoachCard(act, r.coaching.get(i + 1));
                    c2.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
                    pair.addView(c2);
                } else {
                    View spacer = new View(act);
                    spacer.setLayoutParams(new LinearLayout.LayoutParams(0, 1, 1f));
                    pair.addView(spacer);
                }
                col.addView(pair);
            } else {
                col.addView(buildSingleCoachCard(act, r.coaching.get(i)));
            }
            addVSpace(act, pal, col, 10);
        }
    }

    private static View buildSingleCoachCard(final MainActivity act, final AnalysisResult.CoachItem item) {
        final ThemePalette pal = act.pal;
        final String[] ui = act.ui;
        boolean isHigh = "high".equalsIgnoreCase(item.priority);
        boolean isStr = "strength".equalsIgnoreCase(item.priority);
        int pBg = isHigh ? pal.coralBg : (isStr ? pal.greenBg : pal.overlapBg);
        int pFg = isHigh ? pal.coral : (isStr ? pal.green : pal.overlap);
        String pTxt = isHigh ? ui[NativeBridge.U_PRIO_HIGH]
            : (isStr ? ui[NativeBridge.U_PRIO_STR] : ui[NativeBridge.U_PRIO_MED]);

        LinearLayout outer = new LinearLayout(act);
        outer.setOrientation(LinearLayout.HORIZONTAL);
        outer.setBackground(pal.studioCard(pal.cardBg, pal.cardBorder, 1f, 14f));
        outer.setElevation(pal.dp(pal.dark ? 2 : 3));
        int pad = pal.dp(14);
        outer.setPadding(pad, pad, pad, pad);

        View strip = new View(act);
        LinearLayout.LayoutParams sLp = new LinearLayout.LayoutParams(pal.dp(4), ViewGroup.LayoutParams.MATCH_PARENT);
        sLp.rightMargin = pal.dp(12);
        strip.setLayoutParams(sLp);
        strip.setBackground(pal.roundRect(pFg, 0, 0f, 2f));
        outer.addView(strip);

        LinearLayout c = new LinearLayout(act);
        c.setOrientation(LinearLayout.VERTICAL);
        c.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        LinearLayout top = new LinearLayout(act);
        top.setOrientation(LinearLayout.HORIZONTAL);
        top.setGravity(Gravity.CENTER_VERTICAL);
        TextView title = makeText(act, pal, item.title, 14.5f, true, pal.text);
        title.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        top.addView(title);
        addHSpace(act, pal, top, 8);
        TextView badge = makeText(act, pal, pTxt, 11f, true, pFg);
        badge.setPadding(pal.dp(8), pal.dp(3), pal.dp(8), pal.dp(3));
        badge.setBackground(pal.roundRect(pBg, pFg, 1f, 12f));
        top.addView(badge);
        c.addView(top);
        addVSpace(act, pal, c, 7);

        String cvt = item.currentVsTarget != null ? item.currentVsTarget : "";
        int arrowIdx = cvt.indexOf("→");
        int arrowLen = 1;
        if (arrowIdx < 0) {
            arrowIdx = cvt.indexOf("->");
            arrowLen = 2;
        }
        if (arrowIdx > 0 && arrowIdx + arrowLen < cvt.length()) {
            String curPart = cvt.substring(0, arrowIdx).trim();
            String tgtPart = cvt.substring(arrowIdx + arrowLen).trim();
            boolean horizPills = ((curPart.length() + tgtPart.length()) <= 38)
                && ((act.layout.contentWidthDp / pal.fontScale) >= 340f);
            LinearLayout cvtBox = new LinearLayout(act);
            cvtBox.setOrientation(horizPills ? LinearLayout.HORIZONTAL : LinearLayout.VERTICAL);
            cvtBox.setGravity(horizPills ? Gravity.CENTER_VERTICAL : Gravity.START);

            TextView curPill = makeText(act, pal, curPart, 11.5f, true, pal.text);
            curPill.setPadding(pal.dp(9), pal.dp(4), pal.dp(9), pal.dp(4));
            curPill.setBackground(pal.roundRect(pal.secBg, pal.cardBorder, 1f, 9f));
            cvtBox.addView(curPill);

            if (horizPills) {
                addHSpace(act, pal, cvtBox, 6);
                cvtBox.addView(makeSingleLineText(act, pal, "→", 13f, true, pal.mint));
                addHSpace(act, pal, cvtBox, 6);
            } else {
                addVSpace(act, pal, cvtBox, 4);
            }

            TextView tgtPill = makeText(act, pal, (horizPills ? "" : "→ ") + tgtPart, 11.5f, true, pal.mint);
            tgtPill.setPadding(pal.dp(9), pal.dp(4), pal.dp(9), pal.dp(4));
            tgtPill.setBackground(pal.roundRect(pal.sumBg, pal.sumBorder, 1f, 9f));
            cvtBox.addView(tgtPill);
            c.addView(cvtBox);
        } else if (!cvt.isEmpty()) {
            c.addView(makeText(act, pal, cvt, 12.5f, true, pal.mint));
        }
        addVSpace(act, pal, c, 6);
        c.addView(makeText(act, pal, item.whatToDo, 12.5f, false, pal.muted));
        addVSpace(act, pal, c, 8);

        LinearLayout exBox = makeCard(act, pal, 10f, pal.sumBg, pal.sumBorder, 10);
        String exHdr = (item.exerciseTitle == null || item.exerciseTitle.isEmpty()
            || item.exerciseTitle.equalsIgnoreCase(ui[NativeBridge.U_DRILL_LBL]))
            ? ui[NativeBridge.U_DRILL_LBL]
            : (ui[NativeBridge.U_DRILL_LBL] + ": " + item.exerciseTitle);
        exBox.addView(makeText(act, pal, exHdr, 12.5f, true, pal.text));
        addVSpace(act, pal, exBox, 4);
        exBox.addView(makeText(act, pal, item.exerciseSteps, 12f, false, pal.muted));
        c.addView(exBox);
        addVSpace(act, pal, c, 10);

        c.addView(makeButton(act, pal, ui[NativeBridge.U_PRACTICE_LIVE], VgaIcons.ICON_MIC,
            pal.primaryBg, pal.primaryHov, Color.WHITE, 0, 10f, false, new View.OnClickListener() {
                @Override public void onClick(View v) {
                    act.activeLiveDrill = item;
                    act.promptIdx = Math.max(0, Math.min(3, item.suggestedPromptIdx));
                    act.enterLiveMode();
                }
            }));
        outer.addView(c);
        return outer;
    }

    static void buildPitchTab(final MainActivity act, LinearLayout col) {
        final ThemePalette pal = act.pal;
        final AnalysisResult r = act.currentResult;
        addMetricGrid(act, pal, act.layout, col, new String[][]{
            {UiStrings.metricMedianPitch(act.lang), String.format(Locale.US, "%.1f Hz (%s)", r.f0Median, r.f0Note)},
            {UiStrings.metricIntonation(act.lang), String.format(Locale.US, "±%.1f Hz (%.2f st)", r.f0StdHz, r.f0StdSt)},
            {UiStrings.metricSpan(act.lang), String.format(Locale.US, "%.0f – %.0f Hz", r.f0P10, r.f0P90)},
            {UiStrings.metricJitterFry(act.lang), String.format(Locale.US, "%.2f%% / %.1f%%", r.jitterLocalPct, r.vocalFryPct)}
        });
        addVSpace(act, pal, col, 12);

        ChartViews.PitchTimelineView timeline = new ChartViews.PitchTimelineView(act, pal, r, act.ui);
        timeline.setLang(act.lang);
        timeline.setSeekListener(new ChartViews.SeekListener() {
            @Override
            public void onSeek(double timeSec, boolean isDragging, boolean startIfPaused) {
                act.handleTimelineOrScrubberSeek(timeSec, isDragging, startIfPaused);
            }
        });
        act.activePitchTimelineView = timeline;

        ChartViews.PitchHistogramView hist = new ChartViews.PitchHistogramView(act, pal, r, act.ui, act.lang);

        if (act.layout.twoColCharts) {
            LinearLayout row = new LinearLayout(act);
            row.setOrientation(LinearLayout.HORIZONTAL);
            timeline.setLayoutParams(new LinearLayout.LayoutParams(0, pal.sdp(310), 1.25f));
            hist.setLayoutParams(new LinearLayout.LayoutParams(0, pal.sdp(310), 1f));
            row.addView(timeline);
            addHSpace(act, pal, row, 12);
            row.addView(hist);
            col.addView(row);
        } else {
            col.addView(timeline);
            addVSpace(act, pal, col, 12);
            col.addView(hist);
        }
        act.syncPlayheadWidgets();
        addVSpace(act, pal, col, 8);
        TextView hint = makeText(act, pal, UiStrings.tapPitchTimelineHint(act.lang), 11.5f, true, pal.mint);
        hint.setGravity(Gravity.CENTER);
        col.addView(hint);
    }

    static void buildFormantsTab(final MainActivity act, LinearLayout col) {
        final ThemePalette pal = act.pal;
        final AnalysisResult r = act.currentResult;
        String naS = act.ui[NativeBridge.U_NA];
        addMetricGrid(act, pal, act.layout, col, new String[][]{
            {UiStrings.metricF1F2(act.lang), fmtHzOpt(r.f1Median, naS) + " / " + fmtHzOpt(r.f2Median, naS)},
            {UiStrings.metricF3F4(act.lang), fmtHzOpt(r.f3Median, naS) + " / " + fmtHzOpt(r.f4Median, naS)},
            {UiStrings.metricVtl(act.lang), Double.isNaN(r.vtlCm) ? naS : String.format(Locale.US, "%.2f cm", r.vtlCm)},
            {UiStrings.metricH1H2Hnr(act.lang), (Double.isNaN(r.h1H2MedianDb) ? naS : String.format(Locale.US, "%+.2f dB", r.h1H2MedianDb))
                + " / " + fmtHnrOpt(r.hnrMedianDb, naS)}
        });
        addVSpace(act, pal, col, 12);

        ChartViews.VowelSpaceView vMap = new ChartViews.VowelSpaceView(act, pal, r, act.ui, act.lang);
        ChartViews.FormantLadderView ladder = new ChartViews.FormantLadderView(act, pal, r, act.ui);

        if (act.layout.twoColCharts) {
            LinearLayout row = new LinearLayout(act);
            row.setOrientation(LinearLayout.HORIZONTAL);
            vMap.setLayoutParams(new LinearLayout.LayoutParams(0, pal.sdp(340), 1f));
            ladder.setLayoutParams(new LinearLayout.LayoutParams(0, pal.sdp(340), 1f));
            row.addView(vMap);
            addHSpace(act, pal, row, 12);
            row.addView(ladder);
            col.addView(row);
        } else {
            col.addView(vMap);
            addVSpace(act, pal, col, 12);
            col.addView(ladder);
        }
        addVSpace(act, pal, col, 6);
        TextView hint = makeText(act, pal, UiStrings.tapChartHint(act.lang), 11.5f, false, pal.muted);
        hint.setGravity(Gravity.CENTER);
        col.addView(hint);
    }

    private static View makeTableCell(Context ctx, ThemePalette pal, String txt, int widthPx,
                                      float spBase, boolean bold, int col, int align) {
        TextView tv = makeSingleLineText(ctx, pal, txt, spBase, bold, col);
        tv.setGravity(align | Gravity.CENTER_VERTICAL);
        tv.setPadding(pal.dp(4), 0, pal.dp(4), 0);
        tv.setLayoutParams(new LinearLayout.LayoutParams(widthPx, ViewGroup.LayoutParams.WRAP_CONTENT));
        return tv;
    }

    static void buildDetailsTab(final MainActivity act, LinearLayout col) {
        final ThemePalette pal = act.pal;
        final LayoutClassifier layout = act.layout;
        final String[] ui = act.ui;
        final AnalysisResult r = act.currentResult;
        String naS = ui[NativeBridge.U_NA];

        LinearLayout actionCard = makeCard(act, pal, 12f, pal.cardBg, pal.cardBorder, 14);
        LinearLayout topRow = new LinearLayout(act);
        topRow.setOrientation(layout.contentWidthDp >= 480 ? LinearLayout.HORIZONTAL : LinearLayout.VERTICAL);
        topRow.setGravity(Gravity.CENTER_VERTICAL);
        TextView h = makeText(act, pal, ui[NativeBridge.U_DET_SEC1], 14.5f, true, pal.text);
        if (layout.contentWidthDp >= 480) {
            h.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
            topRow.addView(h);
        } else {
            topRow.addView(h);
            addVSpace(act, pal, topRow, 8);
        }

        LinearLayout cBtn = new LinearLayout(act);
        cBtn.setOrientation(LinearLayout.HORIZONTAL);
        cBtn.setGravity(Gravity.CENTER);
        cBtn.setMinimumHeight(pal.dp(42));
        cBtn.setPadding(pal.dp(12), pal.dp(8), pal.dp(12), pal.dp(8));
        int cBg = act.copiedBanner ? pal.greenBg : pal.secBg;
        int cFg = act.copiedBanner ? pal.green : pal.text;
        int cBr = act.copiedBanner ? pal.green : pal.cardBorder;
        cBtn.setBackground(pal.rippleRoundRect(cBg, cBr, 1f, 10f));
        ImageView cIc = makeIconView(act, VgaIcons.ICON_COPY, pal.dp(16), cFg, cBg);
        cBtn.addView(cIc);
        addHSpace(act, pal, cBtn, 7);
        TextView cLbl = makeSingleLineText(act, pal,
            act.copiedBanner ? ui[NativeBridge.U_COPIED] : ui[NativeBridge.U_COPY_REPORT],
            12.5f, true, cFg);
        cBtn.addView(cLbl);
        act.copyBtn = cBtn;
        act.copyBtnIcon = cIc;
        act.copyBtnLabel = cLbl;
        cBtn.setOnClickListener(new View.OnClickListener() {
            @Override public void onClick(View v) {
                final String langSnap = act.lang;
                final String explSnap = act.explMode;
                final String idSnap = act.identity;
                final String dateSnap = act.formattedDateStr();
                final boolean isLatest = act.isViewingLatestAudioTake();
                final int takeIdSnap = (act.activeTakeIdx >= 0 && act.activeTakeIdx < act.sessionTakes.size())
                    ? act.sessionTakes.get(act.activeTakeIdx).nativeTakeId : 0;
                final AnalysisResult resSnap = act.currentResult;
                final String[] uiSnap = (act.ui != null) ? Arrays.copyOf(act.ui, act.ui.length) : null;
                new Thread(new Runnable() {
                    @Override public void run() {
                        String genMd = null;
                        if (takeIdSnap > 0) {
                            genMd = NativeBridge.nativeFormatTakeMarkdown(takeIdSnap, langSnap, explSnap, idSnap, dateSnap);
                        } else if (isLatest) {
                            genMd = NativeBridge.nativeFormatMarkdown(langSnap, explSnap, idSnap, dateSnap);
                        }
                        if (genMd == null || genMd.isEmpty()) {
                            genMd = ExportController.formatFallbackMarkdown(resSnap, uiSnap, dateSnap);
                        }
                        final String md = genMd;
                        if (md == null || md.isEmpty()) return;
                        act.runOnUiThread(new Runnable() {
                            @Override public void run() {
                                if (act.isFinishing() || act.isDestroyed()) return;
                                ClipboardManager cm = (ClipboardManager) act.getSystemService(Context.CLIPBOARD_SERVICE);
                                if (cm != null) cm.setPrimaryClip(ClipData.newPlainText("Voice Analysis Report", md));
                                act.copiedBanner = true;
                                if (act.copyBtn != null) {
                                    act.copyBtn.setBackground(act.pal.rippleRoundRect(act.pal.greenBg, act.pal.green, 1f, 10f));
                                }
                                if (act.copyBtnIcon != null) {
                                    act.copyBtnIcon.setImageDrawable(VgaIcons.make(
                                        VgaIcons.ICON_COPY, act.pal.dp(16), act.pal.green, act.pal.greenBg));
                                }
                                if (act.copyBtnLabel != null) {
                                    act.copyBtnLabel.setText(act.ui[NativeBridge.U_COPIED]);
                                    act.copyBtnLabel.setTextColor(act.pal.green);
                                }
                            }
                        });
                    }
                }, "VgaCopyMarkdown").start();
            }
        });
        topRow.addView(cBtn);
        actionCard.addView(topRow);
        addVSpace(act, pal, actionCard, 10);

        addKeyValRow(act, pal, actionCard, UiStrings.detFormat(act.lang),
            String.format(Locale.US, "%s / %s (%d Hz, %d ch)", r.formatName, r.codec, r.origSampleRate, r.origChannels));
        String detDurVal = (r.totalDurationS > r.analyzedDurationS + 0.5)
            ? String.format(Locale.US, "%.2fs / %.2fs (%s %.2fs / %d %s)",
                r.analyzedDurationS, r.totalDurationS, ui[NativeBridge.U_VOICED_WORD],
                r.voicedDurationS, r.voicedFramesTotal, UiStrings.detFrames(act.lang))
            : String.format(Locale.US, "%.2fs (%s %.2fs / %d %s)",
                r.analyzedDurationS > 0.05 ? r.analyzedDurationS : r.totalDurationS,
                ui[NativeBridge.U_VOICED_WORD], r.voicedDurationS,
                r.voicedFramesTotal, UiStrings.detFrames(act.lang));
        addKeyValRow(act, pal, actionCard, UiStrings.detDuration(act.lang), detDurVal);
        addKeyValRow(act, pal, actionCard, UiStrings.detSignal(act.lang),
            String.format(Locale.US, "SNR %.1f dB | BW ~%d Hz | %+.1f dB",
                r.snrDb, r.effectiveBandwidthHz, r.gainAppliedDb));
        if (r.noiseReduced) {
            addKeyValRow(act, pal, actionCard, UiStrings.noiseFilterLabel(act.lang), UiStrings.noiseReducedBadge(act.lang));
        }
        col.addView(actionCard);
        addVSpace(act, pal, col, 10);

        LinearLayout mCard = makeCard(act, pal, 12f, pal.cardBg, pal.cardBorder, 14);
        mCard.addView(makeText(act, pal, ui[NativeBridge.U_DET_SEC2], 14.5f, true, pal.text));
        addVSpace(act, pal, mCard, 8);
        addKeyValRow(act, pal, mCard, ui[NativeBridge.U_COL_F0],
            String.format(Locale.US, "Med %.1f Hz (%s) | Mean %.1f Hz | IQR %.1f–%.1f Hz",
                r.f0Median, r.f0Note, r.f0Mean, r.f0P25, r.f0P75));
        addKeyValRow(act, pal, mCard, ui[NativeBridge.U_COL_FMT],
            String.format(Locale.US, "F1 %s · F2 %s · F3 %s · F4 %s",
                fmtHzOpt(r.f1Median, naS), fmtHzOpt(r.f2Median, naS),
                fmtHzOpt(r.f3Median, naS), fmtHzOpt(r.f4Median, naS)));
        addKeyValRow(act, pal, mCard, ui[NativeBridge.U_AX_VTL], Double.isNaN(r.vtlCm) ? naS
            : String.format(Locale.US, "%.2f cm (ΔF %s)", r.vtlCm, fmtHzOpt(r.deltaFHz, naS)));
        addKeyValRow(act, pal, mCard, ui[NativeBridge.U_AX_SOFT], (Double.isNaN(r.h1H2MedianDb) ? naS
            : String.format(Locale.US, "H1–H2 %+.2f dB", r.h1H2MedianDb)) + " | HNR " + fmtHnrOpt(r.hnrMedianDb, naS));
        addKeyValRow(act, pal, mCard, ui[NativeBridge.U_AX_SIB], Double.isNaN(r.sibilantCogHz) ? naS
            : String.format(Locale.US, "CoG %.0f Hz · Peak %.0f Hz [%d]",
                r.sibilantCogHz, r.sibilantPeakHz, r.sibilantFrames));
        col.addView(mCard);
        addVSpace(act, pal, col, 10);

        LinearLayout segCard = makeCard(act, pal, 12f, pal.cardBg, pal.cardBorder, 14);
        segCard.addView(makeText(act, pal, ui[NativeBridge.U_DET_SEC3], 14.5f, true, pal.text));
        if (!r.segments.isEmpty()) {
            addVSpace(act, pal, segCard, 3);
            segCard.addView(makeText(act, pal, UiStrings.tapSegmentHint(act.lang), 11.5f, false, pal.mint));
        }
        addVSpace(act, pal, segCard, 8);
        if (r.segments.isEmpty()) {
            segCard.addView(makeText(act, pal, ui[NativeBridge.U_DET_NOSEG], 12.5f, false, pal.muted));
        } else {
            HorizontalScrollView hScroll = new HorizontalScrollView(act);
            hScroll.setLayoutParams(new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
            LinearLayout tbl = new LinearLayout(act);
            tbl.setOrientation(LinearLayout.VERTICAL);
            tbl.setLayoutParams(new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT));

            int wWin = pal.sdp(108), wF0 = pal.sdp(94), wHnr = pal.sdp(110), wFmt = pal.sdp(202), wPct = pal.sdp(118);
            int baseW = wWin + wF0 + wHnr + wFmt + wPct;
            int outerPadDp = (layout.sizeClass == LayoutClassifier.SizeClass.COMPACT) ? 72 : 84;
            int availPx = pal.dp(Math.max(240, Math.min(layout.contentMaxWidthDp, layout.contentWidthDp) - outerPadDp));
            if (availPx > baseW) {
                double mul = (double) availPx / baseW;
                wWin = (int) Math.round(wWin * mul);
                wF0  = (int) Math.round(wF0  * mul);
                wHnr = (int) Math.round(wHnr * mul);
                wFmt = (int) Math.round(wFmt * mul);
                wPct = Math.max(pal.sdp(118), availPx - (wWin + wF0 + wHnr + wFmt));
            }
            int padH = pal.dp(10), padV = pal.dp(7);

            LinearLayout hdrRow = new LinearLayout(act);
            hdrRow.setOrientation(LinearLayout.HORIZONTAL);
            hdrRow.setLayoutParams(new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT));
            hdrRow.setPadding(padH, padV, padH, padV);
            hdrRow.setBackground(pal.roundRect(pal.headerBg, pal.cardBorder, 1f, 8f));
            hdrRow.addView(makeTableCell(act, pal, ui[NativeBridge.U_COL_WIN], wWin, 11.5f, true, pal.text, Gravity.START));
            hdrRow.addView(makeTableCell(act, pal, ui[NativeBridge.U_COL_F0], wF0, 11.5f, true, pal.text, Gravity.END));
            hdrRow.addView(makeTableCell(act, pal, ui[NativeBridge.U_COL_HNR], wHnr, 11.5f, true, pal.text, Gravity.END));
            hdrRow.addView(makeTableCell(act, pal, ui[NativeBridge.U_COL_FMT], wFmt, 11.5f, true, pal.text, Gravity.CENTER_HORIZONTAL));
            hdrRow.addView(makeTableCell(act, pal, ui[NativeBridge.U_COL_LOCF], wPct, 11.5f, true, pal.text, Gravity.END));
            tbl.addView(hdrRow);
            addVSpace(act, pal, tbl, 3);

            for (int si = 0; si < r.segments.size(); ++si) {
                AnalysisResult.TimelineSeg seg = r.segments.get(si);
                final double seekT = seg.tStart;
                LinearLayout row = new LinearLayout(act);
                row.setOrientation(LinearLayout.HORIZONTAL);
                row.setGravity(Gravity.CENTER_VERTICAL);
                row.setMinimumHeight(pal.dp(38));
                row.setLayoutParams(new LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT));
                row.setPadding(padH, padV, padH, padV);
                row.setBackground(pal.rippleRoundRect(si % 2 == 1 ? pal.rowAlt : Color.TRANSPARENT, 0, 0f, 6f));
                row.setContentDescription(String.format(Locale.US, UiStrings.playFromFmt(act.lang), seg.tStart));
                row.setOnClickListener(new View.OnClickListener() {
                    @Override public void onClick(View v) {
                        act.handleTimelineOrScrubberSeek(seekT, false, true);
                    }
                });

                String winS = String.format(Locale.US, "▶ %.1f–%.1fs", seg.tStart, seg.tEnd);
                String f0s = Double.isNaN(seg.f0Median) ? "--" : String.format(Locale.US, "%.1f Hz", seg.f0Median);
                String hnrs = fmtHnrOpt(seg.hnrMedian, "--");
                String fmts = String.format(Locale.US, "%s / %s / %s / %s",
                    Double.isNaN(seg.f1) ? "-" : String.valueOf(Math.round(seg.f1)),
                    Double.isNaN(seg.f2) ? "-" : String.valueOf(Math.round(seg.f2)),
                    Double.isNaN(seg.f3) ? "-" : String.valueOf(Math.round(seg.f3)),
                    Double.isNaN(seg.f4) ? "-" : String.valueOf(Math.round(seg.f4)));
                String lfp = Double.isNaN(seg.localFemalePct) ? "--" : String.format(Locale.US, "%.0f%% F", seg.localFemalePct);
                int pctCol = Double.isNaN(seg.localFemalePct) ? pal.muted
                    : (seg.localFemalePct >= 60.0 ? pal.female
                    : (seg.localFemalePct <= 40.0 ? pal.male : pal.purpleTxt));

                row.addView(makeTableCell(act, pal, winS, wWin, 11.5f, true, pal.mint, Gravity.START));
                row.addView(makeTableCell(act, pal, f0s, wF0, 11.5f, true, pal.text, Gravity.END));
                row.addView(makeTableCell(act, pal, hnrs, wHnr, 11.5f, false, pal.muted, Gravity.END));
                row.addView(makeTableCell(act, pal, fmts, wFmt, 11f, false, pal.muted, Gravity.CENTER_HORIZONTAL));
                row.addView(makeTableCell(act, pal, lfp, wPct, 11.5f, true, pctCol, Gravity.END));
                tbl.addView(row);
            }
            hScroll.addView(tbl);
            segCard.addView(hScroll);
        }
        col.addView(segCard);
    }
}
