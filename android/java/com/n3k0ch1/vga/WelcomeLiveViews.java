package com.n3k0ch1.vga;

import android.graphics.Color;
import android.graphics.Typeface;
import android.text.TextUtils;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowManager;
import android.widget.LinearLayout;
import android.widget.ProgressBar;
import android.widget.TextView;

import java.util.Locale;

import static com.n3k0ch1.vga.UiWidgets.*;

/** Welcome Screen, Analyzing Progress Screen, Active Coaching Drill Card, and Live Studio View. */
final class WelcomeLiveViews {
    private WelcomeLiveViews() {}

    static View buildAnalyzingView(final MainActivity act) {
        final ThemePalette pal = act.pal;
        LinearLayout box = new LinearLayout(act);
        box.setOrientation(LinearLayout.VERTICAL);
        box.setGravity(Gravity.CENTER);
        box.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
        box.setPadding(pal.dp(20), pal.dp(20), pal.dp(20), pal.dp(20));

        LinearLayout card = makeRadianceCard(act, pal, 20f, pal.cardBg, pal.cardBorder, 22, 1.05f);
        card.setGravity(Gravity.CENTER_HORIZONTAL);
        int maxCardW = pal.dp(420);
        card.setLayoutParams(new LinearLayout.LayoutParams(
            act.layout.contentWidthDp > 440 ? maxCardW : ViewGroup.LayoutParams.MATCH_PARENT,
            ViewGroup.LayoutParams.WRAP_CONTENT
        ));

        LiveTransportViews.WelcomeWaveView wave = new LiveTransportViews.WelcomeWaveView(act, pal);
        wave.setLayoutParams(new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, pal.dp(92)));
        card.addView(wave);
        addVSpace(act, pal, card, 14);

        ProgressBar pb = new ProgressBar(act);
        pb.setIndeterminate(true);
        pb.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        card.addView(pb);
        addVSpace(act, pal, card, 14);

        TextView t = makeText(act, pal, act.ui[NativeBridge.U_ANALYZING], 17.5f, true, pal.text);
        t.setGravity(Gravity.CENTER);
        card.addView(t);
        if (act.analyzingLabel != null && !act.analyzingLabel.isEmpty()) {
            addVSpace(act, pal, card, 8);
            card.addView(makeInfoPill(act, pal, act.analyzingLabel, pal.mint));
        }

        box.addView(card);
        return box;
    }

    static void buildWelcomeContent(final MainActivity act, LinearLayout col) {
        final ThemePalette pal = act.pal;
        final LayoutClassifier layout = act.layout;
        final String[] ui = act.ui;

        col.setGravity(Gravity.CENTER_HORIZONTAL);

        LinearLayout hero = makeRadianceCard(act, pal, 22f, pal.cardBg, pal.cardBorder, 20, 1.22f);
        hero.setGravity(Gravity.CENTER_HORIZONTAL);
        hero.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));

        View accent = new View(act);
        accent.setLayoutParams(new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, pal.dp(3)));
        accent.setBackground(pal.f2mGradient(2f));
        hero.addView(accent);
        addVSpace(act, pal, hero, 14);

        LiveTransportViews.WelcomeWaveView wave = new LiveTransportViews.WelcomeWaveView(act, pal);
        wave.setLayoutParams(new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, pal.dp(116)));
        hero.addView(wave);
        addVSpace(act, pal, hero, 16);

        TextView title = makeText(act, pal, ui[NativeBridge.U_APP_TITLE], 22f, true, pal.text);
        title.setGravity(Gravity.CENTER);
        hero.addView(title);
        addVSpace(act, pal, hero, 8);

        TextView desc = makeText(act, pal, UiStrings.welcomeDesc(act.lang), 13.5f, false, pal.muted);
        desc.setGravity(Gravity.CENTER);
        desc.setLineSpacing(pal.dp(4), 1.0f);
        hero.addView(desc);
        addVSpace(act, pal, hero, 20);

        boolean wideCta = (layout.contentWidthDp / pal.fontScale) >= 480f;
        LinearLayout ctaRow = new LinearLayout(act);
        ctaRow.setOrientation(wideCta ? LinearLayout.HORIZONTAL : LinearLayout.VERTICAL);
        ctaRow.setGravity(Gravity.CENTER);
        ctaRow.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));

        View chooseBtn = makeButton(act, pal, ui[NativeBridge.U_CHOOSE_FILE], VgaIcons.ICON_FOLDER,
            pal.primaryBg, pal.primaryHov, Color.WHITE, 0, 22f, true, new View.OnClickListener() {
                @Override public void onClick(View v) { act.openFilePicker(); }
            });
        View recBtn = makeButton(act, pal, ui[NativeBridge.U_RECORD_LIVE], VgaIcons.ICON_MIC,
            pal.secBg, pal.secHov, pal.text, pal.cardBorder, 22f, true, new View.OnClickListener() {
                @Override public void onClick(View v) { act.enterLiveMode(); }
            });

        if (wideCta) {
            chooseBtn.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
            recBtn.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
            ctaRow.addView(chooseBtn);
            addHSpace(act, pal, ctaRow, 12);
            ctaRow.addView(recBtn);
        } else {
            chooseBtn.setLayoutParams(new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
            recBtn.setLayoutParams(new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
            ctaRow.addView(chooseBtn);
            addVSpace(act, pal, ctaRow, 10);
            ctaRow.addView(recBtn);
        }
        hero.addView(ctaRow);
        addVSpace(act, pal, hero, 16);

        hero.addView(NavShellBuilder.makeVoiceGoalChip(act, false, true));

        col.addView(hero);
        addVSpace(act, pal, col, 14);

        float effW = layout.contentWidthDp / pal.fontScale;
        boolean widePills = effW >= 440f;
        LinearLayout pillsBox = new LinearLayout(act);
        pillsBox.setGravity(Gravity.CENTER);
        if (widePills) {
            pillsBox.setOrientation(LinearLayout.HORIZONTAL);
            pillsBox.addView(makeInfoPill(act, pal, UiStrings.offlinePill(act.lang), pal.mint));
            addHSpace(act, pal, pillsBox, 8);
            pillsBox.addView(makeInfoPill(act, pal, UiStrings.formatsPill(act.lang), pal.male));
            addHSpace(act, pal, pillsBox, 8);
            pillsBox.addView(makeInfoPill(act, pal, UiStrings.pillarsPill(act.lang), pal.female));
        } else if (effW >= 250f) {
            pillsBox.setOrientation(LinearLayout.VERTICAL);
            LinearLayout r1 = new LinearLayout(act);
            r1.setOrientation(LinearLayout.HORIZONTAL);
            r1.setGravity(Gravity.CENTER);
            r1.addView(makeInfoPill(act, pal, UiStrings.offlinePill(act.lang), pal.mint));
            addHSpace(act, pal, r1, 8);
            r1.addView(makeInfoPill(act, pal, UiStrings.formatsPill(act.lang), pal.male));
            pillsBox.addView(r1);
            addVSpace(act, pal, pillsBox, 8);
            pillsBox.addView(makeInfoPill(act, pal, UiStrings.pillarsPill(act.lang), pal.female));
        } else {
            pillsBox.setOrientation(LinearLayout.VERTICAL);
            pillsBox.addView(makeInfoPill(act, pal, UiStrings.offlinePill(act.lang), pal.mint));
            addVSpace(act, pal, pillsBox, 6);
            pillsBox.addView(makeInfoPill(act, pal, UiStrings.formatsPill(act.lang), pal.male));
            addVSpace(act, pal, pillsBox, 6);
            pillsBox.addView(makeInfoPill(act, pal, UiStrings.pillarsPill(act.lang), pal.female));
        }
        col.addView(pillsBox);
    }

    private static View makePromptGridChip(final MainActivity act, int idx, boolean selected, View.OnClickListener onClick) {
        final ThemePalette pal = act.pal;
        LinearLayout chip = new LinearLayout(act);
        chip.setOrientation(LinearLayout.HORIZONTAL);
        chip.setGravity(Gravity.CENTER);
        chip.setMinimumHeight(pal.sdp(46));
        chip.setPadding(pal.dp(10), pal.dp(8), pal.dp(10), pal.dp(8));
        chip.setBackground(pal.rippleRoundRect(
            selected ? pal.primaryBg : pal.secBg,
            selected ? 0 : pal.cardBorder,
            selected ? 0f : 1f, 12f
        ));
        TextView tv = makeText(act, pal, act.passages[idx * 2], 11.5f, selected, selected ? Color.WHITE : pal.text);
        tv.setGravity(Gravity.CENTER);
        tv.setMaxLines(2);
        tv.setEllipsize(TextUtils.TruncateAt.END);
        chip.addView(tv);
        chip.setOnClickListener(onClick);
        act.livePromptChips[idx] = chip;
        act.livePromptChipTvs[idx] = tv;
        return chip;
    }

    static void selectPromptInPlace(final MainActivity act, int pi) {
        final ThemePalette pal = act.pal;
        act.promptIdx = pi;
        for (int i = 0; i < 4; ++i) {
            boolean sel = (i == pi);
            if (act.livePromptChips[i] != null) {
                act.livePromptChips[i].setBackground(pal.rippleRoundRect(
                    sel ? pal.primaryBg : pal.secBg, sel ? 0 : pal.cardBorder, sel ? 0f : 1f, 12f));
            }
            if (act.livePromptChipTvs[i] != null) {
                act.livePromptChipTvs[i].setTextColor(sel ? Color.WHITE : pal.text);
                act.livePromptChipTvs[i].setTypeface(sel ? Typeface.DEFAULT_BOLD : Typeface.DEFAULT);
            }
        }
        if (act.livePromptBodyTv != null) {
            act.livePromptBodyTv.setText(act.passages[pi * 2 + 1]);
        }
    }

    private static View buildActiveDrillCard(final MainActivity act) {
        final ThemePalette pal = act.pal;
        final AnalysisResult.CoachItem d = act.activeLiveDrill;
        LinearLayout card = makeCard(act, pal, 14f, pal.sumBg, pal.sumBorder, 12);
        LinearLayout top = new LinearLayout(act);
        top.setOrientation(LinearLayout.HORIZONTAL);
        top.setGravity(Gravity.CENTER_VERTICAL);
        String drillName = (d.exerciseTitle != null && !d.exerciseTitle.isEmpty()
            && !d.exerciseTitle.equalsIgnoreCase(act.ui[NativeBridge.U_DRILL_LBL]))
            ? d.exerciseTitle : d.title;
        TextView ttl = makeText(act, pal, UiStrings.activeDrillTitle(act.lang) + ": " + drillName, 13.5f, true, pal.text);
        ttl.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        top.addView(ttl);
        addHSpace(act, pal, top, 8);
        TextView cls = makeSingleLineText(act, pal, "✕", 13f, true, pal.text);
        cls.setContentDescription(UiStrings.cancel(act.lang));
        cls.setPadding(pal.dp(10), pal.dp(4), pal.dp(10), pal.dp(4));
        cls.setBackground(pal.rippleRoundRect(pal.secBg, pal.cardBorder, 1f, 8f));
        cls.setOnClickListener(new View.OnClickListener() {
            @Override public void onClick(View v) {
                act.activeLiveDrill = null;
                act.rebuildContent();
            }
        });
        top.addView(cls);
        card.addView(top);
        if (d.currentVsTarget != null && !d.currentVsTarget.isEmpty()) {
            addVSpace(act, pal, card, 4);
            card.addView(makeText(act, pal, d.currentVsTarget, 12f, true, pal.mint));
        }
        if (d.exerciseSteps != null && !d.exerciseSteps.isEmpty()) {
            addVSpace(act, pal, card, 4);
            TextView steps = makeText(act, pal, d.exerciseSteps, 12f, false, pal.text);
            steps.setLineSpacing(pal.dp(2), 1.0f);
            card.addView(steps);
        }
        return card;
    }

    static void buildLiveContent(final MainActivity act, LinearLayout col) {
        final ThemePalette pal = act.pal;
        final LayoutClassifier layout = act.layout;
        final String[] ui = act.ui;
        final boolean activeRec = act.recorder.isRecording();

        View drillCard = (act.activeLiveDrill != null) ? buildActiveDrillCard(act) : null;

        LinearLayout promptCard = makeCard(act, pal, 14f, pal.cardBg, pal.cardBorder, 14);
        boolean wideLiveHdr = (layout.contentWidthDp / pal.fontScale) >= 520f;
        LinearLayout hdrRow = new LinearLayout(act);
        hdrRow.setOrientation(wideLiveHdr ? LinearLayout.HORIZONTAL : LinearLayout.VERTICAL);
        hdrRow.setGravity(wideLiveHdr ? Gravity.CENTER_VERTICAL : Gravity.START);
        TextView pTitle = makeText(act, pal, ui[NativeBridge.U_LIVE_TITLE], 15f, true, pal.text);
        if (wideLiveHdr) {
            pTitle.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
            hdrRow.addView(pTitle);
            addHSpace(act, pal, hdrRow, 8);
        } else {
            hdrRow.addView(pTitle);
            addVSpace(act, pal, hdrRow, 6);
        }
        LinearLayout liveChips = new LinearLayout(act);
        liveChips.setOrientation(LinearLayout.HORIZONTAL);
        liveChips.setGravity(Gravity.CENTER_VERTICAL);
        liveChips.addView(NavShellBuilder.makeVoiceGoalChip(act, true, !activeRec));
        addHSpace(act, pal, liveChips, 6);
        String micTag = (act.micMode == 1) ? UiStrings.micModeRaw(act.lang) : UiStrings.micModeFilter(act.lang);
        String autoTag = (act.autoStopSec > 0) ? (act.autoStopSec + "s") : ui[NativeBridge.U_MANUAL];
        TextView cfgPill = makeSingleLineText(act, pal, micTag + " · " + autoTag, 11f, true, pal.mint);
        cfgPill.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        cfgPill.setMaxWidth(pal.dp(Math.max(120, Math.min(210, layout.contentWidthDp - 165))));
        cfgPill.setMinimumHeight(pal.dp(32));
        cfgPill.setGravity(Gravity.CENTER);
        cfgPill.setPadding(pal.dp(10), pal.dp(5), pal.dp(10), pal.dp(5));
        cfgPill.setBackground(pal.rippleRoundRect(pal.pillBg, pal.cardBorder, 1f, 16f));
        cfgPill.setOnClickListener(new View.OnClickListener() {
            @Override public void onClick(View v) {
                if (!act.recorder.isRecording()) {
                    act.showSettingsModal = true;
                    act.rebuildModalOverlay();
                }
            }
        });
        liveChips.addView(cfgPill);
        hdrRow.addView(liveChips);
        promptCard.addView(hdrRow);
        addVSpace(act, pal, promptCard, 10);

        boolean fourAcross = (!layout.splitLiveMode && (layout.contentWidthDp / pal.fontScale) >= 640f);
        if (fourAcross) {
            LinearLayout pRow = new LinearLayout(act);
            pRow.setOrientation(LinearLayout.HORIZONTAL);
            pRow.setBaselineAligned(false);
            for (int i = 0; i < 4; ++i) {
                final int pi = i;
                View chip = makePromptGridChip(act, i, act.promptIdx == i, new View.OnClickListener() {
                    @Override public void onClick(View v) { selectPromptInPlace(act, pi); }
                });
                chip.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
                pRow.addView(chip);
                if (i < 3) addHSpace(act, pal, pRow, 8);
            }
            promptCard.addView(pRow);
        } else {
            for (int r = 0; r < 2; ++r) {
                LinearLayout pRow = new LinearLayout(act);
                pRow.setOrientation(LinearLayout.HORIZONTAL);
                pRow.setBaselineAligned(false);
                for (int c = 0; c < 2; ++c) {
                    final int pi = r * 2 + c;
                    View chip = makePromptGridChip(act, pi, act.promptIdx == pi, new View.OnClickListener() {
                        @Override public void onClick(View v) { selectPromptInPlace(act, pi); }
                    });
                    chip.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
                    pRow.addView(chip);
                    if (c == 0) addHSpace(act, pal, pRow, 8);
                }
                promptCard.addView(pRow);
                if (r == 0) addVSpace(act, pal, promptCard, 8);
            }
        }
        addVSpace(act, pal, promptCard, 12);

        act.livePromptBodyTv = makeText(act, pal, act.passages[act.promptIdx * 2 + 1], 16f, false, pal.text);
        act.livePromptBodyTv.setLineSpacing(pal.dp(5), 1.0f);
        promptCard.addView(act.livePromptBodyTv);

        LinearLayout ctrlCard = makeRadianceCard(act, pal, 16f, pal.cardBg, pal.cardBorder, 14, 1.12f);
        View liveAccent = new View(act);
        liveAccent.setLayoutParams(new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, pal.dp(3)));
        liveAccent.setBackground(pal.f2mGradient(2f));
        ctrlCard.addView(liveAccent);
        addVSpace(act, pal, ctrlCard, 10);
        LinearLayout scoresRow = new LinearLayout(act);
        scoresRow.setOrientation(LinearLayout.HORIZONTAL);
        scoresRow.setGravity(Gravity.CENTER_VERTICAL);

        LinearLayout fCol = new LinearLayout(act);
        fCol.setOrientation(LinearLayout.VERTICAL);
        fCol.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        act.liveFemaleTv = makeText(act, pal, "--%", 26f, true, pal.female);
        act.liveFemaleTv.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        fCol.addView(act.liveFemaleTv);
        TextView fLbl = makeText(act, pal, ui[NativeBridge.U_FEMALE_LIKELIHOOD], 10.5f, false, pal.muted);
        fLbl.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        fCol.addView(fLbl);
        scoresRow.addView(fCol);

        LinearLayout mCol = new LinearLayout(act);
        mCol.setOrientation(LinearLayout.VERTICAL);
        mCol.setGravity(Gravity.END);
        mCol.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        act.liveMaleTv = makeText(act, pal, "--%", 26f, true, pal.male);
        act.liveMaleTv.setGravity(Gravity.END);
        act.liveMaleTv.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        mCol.addView(act.liveMaleTv);
        TextView mLbl = makeText(act, pal, ui[NativeBridge.U_MALE_LIKELIHOOD], 10.5f, false, pal.muted);
        mLbl.setGravity(Gravity.END);
        mLbl.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        mCol.addView(mLbl);
        scoresRow.addView(mCol);
        ctrlCard.addView(scoresRow);
        addVSpace(act, pal, ctrlCard, 6);

        act.liveGaugeBar = new ChartViews.GaugeBarView(act, pal, 50.0, false, false, "", "", "");
        ctrlCard.addView(act.liveGaugeBar);
        addVSpace(act, pal, ctrlCard, 8);

        boolean wideLivePills = (layout.contentWidthDp / pal.fontScale) >= 300f;
        LinearLayout liveMetricsRow = new LinearLayout(act);
        liveMetricsRow.setOrientation(wideLivePills ? LinearLayout.HORIZONTAL : LinearLayout.VERTICAL);
        liveMetricsRow.setGravity(Gravity.CENTER);
        act.livePitchPillTv = makeInfoPill(act, pal, UiStrings.livePitchLabel(act.lang) + ": --", pal.mint);
        act.liveVtlPillTv   = makeInfoPill(act, pal, UiStrings.liveVtlLabel(act.lang) + ": --", pal.text);
        liveMetricsRow.addView(act.livePitchPillTv);
        if (wideLivePills) addHSpace(act, pal, liveMetricsRow, 8);
        else addVSpace(act, pal, liveMetricsRow, 6);
        liveMetricsRow.addView(act.liveVtlPillTv);
        ctrlCard.addView(liveMetricsRow);
        addVSpace(act, pal, ctrlCard, 10);

        LinearLayout lvlHdr = new LinearLayout(act);
        lvlHdr.setOrientation(LinearLayout.HORIZONTAL);
        lvlHdr.setGravity(Gravity.CENTER_VERTICAL);
        TextView lvlTitle = makeText(act, pal, UiStrings.micLevel(act.lang), 11f, true, pal.muted);
        lvlTitle.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        lvlHdr.addView(lvlTitle);
        act.liveLevelStateTv = makeText(act, pal, activeRec ? UiStrings.micQuiet(act.lang) : "--", 11f, true, pal.muted);
        lvlHdr.addView(act.liveLevelStateTv);
        ctrlCard.addView(lvlHdr);
        addVSpace(act, pal, ctrlCard, 4);
        act.liveLevelBar = new LiveTransportViews.MicLevelBarView(act, pal);
        act.liveLevelBar.setLevel(0.0, activeRec);
        ctrlCard.addView(act.liveLevelBar);
        addVSpace(act, pal, ctrlCard, 8);

        act.liveMetaTv = makeText(act, pal, String.format(Locale.US, "%s 00:00.0  ·  %s 0.0s",
            ui[NativeBridge.U_ELAPSED_WORD], ui[NativeBridge.U_VOICED_WORD]), 11.5f, false, pal.muted);
        act.liveMetaTv.setGravity(Gravity.CENTER);
        ctrlCard.addView(act.liveMetaTv);
        addVSpace(act, pal, ctrlCard, 5);

        LinearLayout stRow = new LinearLayout(act);
        stRow.setOrientation(LinearLayout.HORIZONTAL);
        stRow.setGravity(Gravity.CENTER);
        act.liveRecDot = new View(act);
        int dotSz = pal.dp(8);
        LinearLayout.LayoutParams dotLp = new LinearLayout.LayoutParams(dotSz, dotSz);
        dotLp.rightMargin = pal.dp(7);
        act.liveRecDot.setLayoutParams(dotLp);
        act.liveRecDot.setBackground(pal.roundRect(pal.coral, 0, 0f, 4f));
        act.liveRecDot.setVisibility(activeRec ? View.VISIBLE : View.GONE);
        stRow.addView(act.liveRecDot);
        act.liveStatusTv = makeText(act, pal, activeRec ? ui[NativeBridge.U_LISTENING] : ui[NativeBridge.U_LIVE_WAIT],
            12.5f, true, activeRec ? pal.mint : pal.muted);
        act.liveStatusTv.setGravity(Gravity.CENTER);
        stRow.addView(act.liveStatusTv);
        ctrlCard.addView(stRow);
        addVSpace(act, pal, ctrlCard, 12);

        if (!activeRec) {
            act.liveStartBtn = makeButton(act, pal, ui[NativeBridge.U_START_REC], VgaIcons.ICON_MIC,
                pal.primaryBg, pal.primaryHov, Color.WHITE, 0, 20f, true, new View.OnClickListener() {
                    @Override public void onClick(View v) { if (!act.recorder.isRecording()) act.toggleLiveRecording(); }
                });
            act.liveStopBtn = null;
        } else {
            act.liveStartBtn = null;
            act.liveStopBtn = makeButton(act, pal, ui[NativeBridge.U_STOP_REEVAL], VgaIcons.ICON_STOP,
                pal.coral, pal.coral, Color.WHITE, pal.coral, 20f, true, new View.OnClickListener() {
                    @Override public void onClick(View v) { if (act.recorder.isRecording()) act.toggleLiveRecording(); }
                });
        }
        View primaryBtn = activeRec ? act.liveStopBtn : act.liveStartBtn;

        View backBtn = makeButton(act, pal, activeRec ? UiStrings.cancel(act.lang) : ui[NativeBridge.U_BACK], 0,
            pal.secBg, pal.secHov, pal.text, pal.cardBorder, 20f, false, new View.OnClickListener() {
                @Override public void onClick(View v) {
                    if (act.recorder.isRecording()) {
                        act.discardLiveRecordingAndReset();
                    } else {
                        act.getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
                        act.screenMode = (act.currentResult != null)
                            ? MainActivity.ScreenMode.RESULT
                            : MainActivity.ScreenMode.WELCOME;
                        act.rebuildContent();
                    }
                }
            });

        LinearLayout btnRow = new LinearLayout(act);
        btnRow.setOrientation(LinearLayout.VERTICAL);
        if (layout.contentWidthDp >= 440 && !layout.splitLiveMode) {
            LinearLayout hRow = new LinearLayout(act);
            hRow.setOrientation(LinearLayout.HORIZONTAL);
            primaryBtn.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1.5f));
            backBtn.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 0.9f));
            hRow.addView(primaryBtn);
            addHSpace(act, pal, hRow, 8);
            hRow.addView(backBtn);
            btnRow.addView(hRow);
        } else {
            primaryBtn.setLayoutParams(new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
            backBtn.setLayoutParams(new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
            btnRow.addView(primaryBtn);
            addVSpace(act, pal, btnRow, 8);
            btnRow.addView(backBtn);
        }
        ctrlCard.addView(btnRow);

        act.liveChartsView = new LiveTransportViews.LiveChartsView(act, pal, ui, act.identity, act.lang);

        if (layout.splitLiveMode) {
            LinearLayout split = new LinearLayout(act);
            split.setOrientation(LinearLayout.HORIZONTAL);
            LinearLayout left = new LinearLayout(act);
            left.setOrientation(LinearLayout.VERTICAL);
            left.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
            if (drillCard != null) {
                left.addView(drillCard);
                addVSpace(act, pal, left, 10);
            }
            left.addView(promptCard);
            addVSpace(act, pal, left, 12);
            left.addView(ctrlCard);

            LinearLayout right = new LinearLayout(act);
            right.setOrientation(LinearLayout.VERTICAL);
            right.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1.15f));
            right.addView(act.liveChartsView);

            split.addView(left);
            addHSpace(act, pal, split, 14);
            split.addView(right);
            col.addView(split);
        } else {
            if (drillCard != null) {
                col.addView(drillCard);
                addVSpace(act, pal, col, 10);
            }
            col.addView(promptCard);
            addVSpace(act, pal, col, 12);
            col.addView(ctrlCard);
            addVSpace(act, pal, col, 12);
            col.addView(act.liveChartsView);
        }
    }
}
