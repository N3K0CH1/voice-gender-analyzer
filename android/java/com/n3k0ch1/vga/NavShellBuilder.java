package com.n3k0ch1.vga;

import android.graphics.Color;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;

import java.util.Locale;

import static com.n3k0ch1.vga.UiWidgets.*;

/** Adaptive Navigation Chrome (Expanded Sidebar, Medium Nav Rail, Compact Top/Bottom Bars, Playback Strip). */
final class NavShellBuilder {
    private NavShellBuilder() {}

    static View buildExpandedSidebar(final MainActivity act) {
        final ThemePalette pal = act.pal;
        final LayoutClassifier layout = act.layout;
        final String[] ui = act.ui;

        LinearLayout bar = new LinearLayout(act);
        bar.setOrientation(LinearLayout.VERTICAL);
        bar.setLayoutParams(new LinearLayout.LayoutParams(
            pal.dp(layout.navChromeWidthDp) + act.insetLeft, ViewGroup.LayoutParams.MATCH_PARENT));
        bar.setBackgroundColor(pal.headerBg);
        bar.setElevation(pal.dp(3));
        bar.setPadding(act.insetLeft + pal.dp(14), act.insetTop + pal.dp(14), pal.dp(14), act.insetBottom + pal.dp(14));

        LinearLayout brand = new LinearLayout(act);
        brand.setOrientation(LinearLayout.HORIZONTAL);
        brand.setGravity(Gravity.CENTER_VERTICAL);
        brand.setPadding(0, 0, 0, pal.dp(12));
        brand.addView(makeIconView(act, VgaIcons.ICON_BRAND, pal.dp(34), 0, 0));
        LinearLayout bTxt = new LinearLayout(act);
        bTxt.setOrientation(LinearLayout.VERTICAL);
        bTxt.setPadding(pal.dp(10), 0, 0, 0);
        bTxt.addView(makeSingleLineText(act, pal, UiStrings.shortBrand(act.lang), 14.5f, true, pal.text));
        bTxt.addView(makeText(act, pal, NativeBridge.nativeGetVersion(), 11f, false, pal.muted));
        brand.addView(bTxt);
        bar.addView(brand);

        bar.addView(makeButton(act, pal, ui[NativeBridge.U_OPEN_AUDIO], VgaIcons.ICON_FOLDER,
            pal.primaryBg, Color.WHITE, 0, 10f, true, new View.OnClickListener() {
                @Override public void onClick(View v) { act.openFilePicker(); }
            }));
        addVSpace(act, pal, bar, 8);
        bar.addView(makeButton(act, pal, ui[NativeBridge.U_LIVE_RECORD], VgaIcons.ICON_MIC,
            act.screenMode == MainActivity.ScreenMode.LIVE ? pal.tabAct : pal.secBg,
            pal.text, pal.cardBorder, 10f, true,
            new View.OnClickListener() {
                @Override public void onClick(View v) { act.enterLiveMode(); }
            }));

        boolean busyLiveOrAnalyze = (act.screenMode == MainActivity.ScreenMode.LIVE
            || act.screenMode == MainActivity.ScreenMode.ANALYZING || act.recorder.isRecording());
        if (act.currentResult != null && !busyLiveOrAnalyze) {
            addVSpace(act, pal, bar, 10);
            LinearLayout mediaRow = new LinearLayout(act);
            mediaRow.setOrientation(LinearLayout.HORIZONTAL);
            if (act.isViewingLatestAudioTake()) {
                FrameLayout playBtn = makePlayIconButton(act, new View.OnClickListener() {
                    @Override public void onClick(View v) { act.togglePlayback(); }
                });
                mediaRow.addView(playBtn);
                addHSpace(act, pal, mediaRow, 8);
            }
            View expBtn = makeButton(act, pal, ui[NativeBridge.U_EXPORT_BTN], VgaIcons.ICON_EXPORT,
                pal.secBg, pal.text, pal.cardBorder, 10f, true, new View.OnClickListener() {
                    @Override public void onClick(View v) { act.showExportSheet = true; act.rebuildModalOverlay(); }
                });
            expBtn.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
            mediaRow.addView(expBtn);
            bar.addView(mediaRow);
        }

        addDivider(act, pal, bar, 12);

        ScrollView tabScroll = new ScrollView(act);
        tabScroll.setLayoutParams(new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f));
        LinearLayout tabList = new LinearLayout(act);
        tabList.setOrientation(LinearLayout.VERTICAL);
        final int[] tKeys = {
            NativeBridge.U_TAB_OVERVIEW, NativeBridge.U_TAB_COACHING,
            NativeBridge.U_TAB_PITCH, NativeBridge.U_TAB_FORMANTS, NativeBridge.U_TAB_DETAILS
        };
        final int[] tIcons = {
            VgaIcons.ICON_OVERVIEW, VgaIcons.ICON_COACH, VgaIcons.ICON_PITCH,
            VgaIcons.ICON_RESONANCE, VgaIcons.ICON_DETAILS
        };
        for (int i = 0; i < 5; ++i) {
            final int ti = i;
            boolean active = (act.screenMode == MainActivity.ScreenMode.RESULT && act.currentTab == i);
            final boolean enabled = (act.currentResult != null && !act.recorder.isRecording());
            int bg = active ? pal.tabAct : Color.TRANSPARENT;
            int fg = active ? pal.text : (enabled ? pal.muted : ThemePalette.withAlpha(pal.muted, 110));
            View row = makeNavRow(act, pal, ui[tKeys[i]], tIcons[i], active, enabled, bg, fg, new View.OnClickListener() {
                @Override public void onClick(View v) {
                    if (enabled) act.selectTab(ti);
                }
            });
            tabList.addView(row);
            addVSpace(act, pal, tabList, 4);
        }
        tabScroll.addView(tabList);
        bar.addView(tabScroll);

        addDivider(act, pal, bar, 10);

        int curSideLi = 0;
        for (int i = 0; i < act.langCodes.length; ++i) {
            if (act.langCodes[i].equals(act.lang)) { curSideLi = i; break; }
        }
        final int curSideLiFinal = curSideLi;
        String sideLangName = (curSideLi < act.langNames.length ? act.langNames[curSideLi] : act.lang.toUpperCase(Locale.US)) + "  ▾";
        bar.addView(makeNavRow(act, pal, sideLangName, VgaIcons.ICON_GLOBE, false, true,
            Color.TRANSPARENT, pal.mint, new View.OnClickListener() {
                @Override public void onClick(View v) {
                    showStyledDropdown(act, v, act.langNames, curSideLiFinal, new IntConsumer() {
                        @Override public void accept(int idx) {
                            act.applyLanguageIndex(idx);
                        }
                    });
                }
            }));
        addVSpace(act, pal, bar, 4);
        bar.addView(makeNavRow(act, pal, act.darkTheme ? ui[NativeBridge.U_SET_LIGHT] : ui[NativeBridge.U_SET_DARK],
            act.darkTheme ? VgaIcons.ICON_SUN : VgaIcons.ICON_MOON, false, true,
            Color.TRANSPARENT, act.darkTheme ? pal.overlap : pal.primaryBg, new View.OnClickListener() {
                @Override public void onClick(View v) { act.toggleThemeQuick(); }
            }));
        addVSpace(act, pal, bar, 4);
        bar.addView(makeNavRow(act, pal, ui[NativeBridge.U_HELP_TITLE], VgaIcons.ICON_HELP, false, true,
            Color.TRANSPARENT, pal.muted, new View.OnClickListener() {
                @Override public void onClick(View v) { act.showHelpModal = true; act.rebuildModalOverlay(); }
            }));
        addVSpace(act, pal, bar, 4);
        bar.addView(makeNavRow(act, pal, ui[NativeBridge.U_SET_TITLE], VgaIcons.ICON_SETTINGS, false, true,
            Color.TRANSPARENT, pal.muted, new View.OnClickListener() {
                @Override public void onClick(View v) { act.showSettingsModal = true; act.rebuildModalOverlay(); }
            }));
        return bar;
    }

    private static void addRailTabItems(final MainActivity act, LinearLayout list, int spaceDp) {
        final int[] tKeys = {
            NativeBridge.U_TAB_OVERVIEW, NativeBridge.U_TAB_COACHING,
            NativeBridge.U_TAB_PITCH, NativeBridge.U_TAB_FORMANTS, NativeBridge.U_TAB_DETAILS
        };
        final int[] tIcons = {
            VgaIcons.ICON_OVERVIEW, VgaIcons.ICON_COACH, VgaIcons.ICON_PITCH,
            VgaIcons.ICON_RESONANCE, VgaIcons.ICON_DETAILS
        };
        for (int i = 0; i < 5; ++i) {
            final int ti = i;
            boolean active = (act.screenMode == MainActivity.ScreenMode.RESULT && act.currentTab == i);
            final boolean enabled = (act.currentResult != null && !act.recorder.isRecording());
            list.addView(makeRailItem(act, act.pal, act.ui[tKeys[i]], tIcons[i], active, enabled, new View.OnClickListener() {
                @Override public void onClick(View v) {
                    if (enabled) act.selectTab(ti);
                }
            }));
            addVSpace(act, act.pal, list, spaceDp);
        }
    }

    static View buildMediumNavRail(final MainActivity act) {
        final ThemePalette pal = act.pal;
        final LayoutClassifier layout = act.layout;
        final String[] ui = act.ui;
        boolean compactHeight = (layout.heightDp < 540);
        LinearLayout rail = new LinearLayout(act);
        rail.setOrientation(LinearLayout.VERTICAL);
        rail.setGravity(Gravity.CENTER_HORIZONTAL);
        if (compactHeight) {
            rail.setLayoutParams(new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
            rail.setPadding(act.insetLeft + pal.dp(6), act.insetTop + pal.dp(8), pal.dp(6), act.insetBottom + pal.dp(8));
        } else {
            rail.setLayoutParams(new LinearLayout.LayoutParams(
                pal.dp(layout.navChromeWidthDp) + act.insetLeft, ViewGroup.LayoutParams.MATCH_PARENT));
            rail.setBackgroundColor(pal.headerBg);
            rail.setElevation(pal.dp(3));
            rail.setPadding(act.insetLeft + pal.dp(6), act.insetTop + pal.dp(10), pal.dp(6), act.insetBottom + pal.dp(10));
        }

        rail.addView(makeIconView(act, VgaIcons.ICON_BRAND, pal.dp(compactHeight ? 30 : 34), 0, 0));
        addVSpace(act, pal, rail, compactHeight ? 6 : 10);
        rail.addView(makeIconBtn(act, pal, VgaIcons.ICON_FOLDER, Color.WHITE, pal.primaryBg, 0, ui[NativeBridge.U_OPEN_AUDIO],
            new View.OnClickListener() {
                @Override public void onClick(View v) { act.openFilePicker(); }
            }));
        addVSpace(act, pal, rail, compactHeight ? 4 : 6);
        rail.addView(makeIconBtn(act, pal, VgaIcons.ICON_MIC, pal.text,
            act.screenMode == MainActivity.ScreenMode.LIVE ? pal.tabAct : pal.secBg,
            pal.cardBorder, ui[NativeBridge.U_LIVE_RECORD], new View.OnClickListener() {
                @Override public void onClick(View v) { act.enterLiveMode(); }
            }));
        addDivider(act, pal, rail, compactHeight ? 6 : 8);

        if (compactHeight) {
            addRailTabItems(act, rail, 3);
        } else {
            ScrollView sc = new ScrollView(act);
            sc.setLayoutParams(new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f));
            LinearLayout list = new LinearLayout(act);
            list.setOrientation(LinearLayout.VERTICAL);
            list.setGravity(Gravity.CENTER_HORIZONTAL);
            addRailTabItems(act, list, 4);
            sc.addView(list);
            rail.addView(sc);
        }

        addDivider(act, pal, rail, 6);
        rail.addView(makeIconBtn(act, pal, act.darkTheme ? VgaIcons.ICON_SUN : VgaIcons.ICON_MOON,
            act.darkTheme ? pal.overlap : pal.primaryBg, pal.secBg, pal.cardBorder,
            act.darkTheme ? ui[NativeBridge.U_SET_LIGHT] : ui[NativeBridge.U_SET_DARK],
            new View.OnClickListener() {
                @Override public void onClick(View v) { act.toggleThemeQuick(); }
            }));
        addVSpace(act, pal, rail, compactHeight ? 4 : 6);
        rail.addView(makeIconBtn(act, pal, VgaIcons.ICON_HELP, pal.muted, pal.secBg, pal.cardBorder, ui[NativeBridge.U_HELP_TITLE],
            new View.OnClickListener() {
                @Override public void onClick(View v) { act.showHelpModal = true; act.rebuildModalOverlay(); }
            }));
        addVSpace(act, pal, rail, compactHeight ? 4 : 6);
        rail.addView(makeIconBtn(act, pal, VgaIcons.ICON_SETTINGS, pal.muted, pal.secBg, pal.cardBorder, ui[NativeBridge.U_SET_TITLE],
            new View.OnClickListener() {
                @Override public void onClick(View v) { act.showSettingsModal = true; act.rebuildModalOverlay(); }
            }));

        if (compactHeight) {
            ScrollView outer = new ScrollView(act);
            outer.setLayoutParams(new LinearLayout.LayoutParams(
                pal.dp(layout.navChromeWidthDp) + act.insetLeft, ViewGroup.LayoutParams.MATCH_PARENT));
            outer.setBackgroundColor(pal.headerBg);
            outer.setElevation(pal.dp(3));
            outer.setVerticalScrollBarEnabled(false);
            outer.setFillViewport(true);
            outer.addView(rail);
            return outer;
        }
        return rail;
    }

    static View makeQuickLangBtn(final MainActivity act, boolean ultraCompact, int heightDp) {
        final ThemePalette pal = act.pal;
        int curLi = 0;
        for (int i = 0; i < act.langCodes.length; ++i) {
            if (act.langCodes[i].equals(act.lang)) { curLi = i; break; }
        }
        final int curLiFinal = curLi;
        String curName = (curLi < act.langNames.length) ? act.langNames[curLi] : act.lang;
        String codeUp = act.lang.toUpperCase(Locale.US);

        LinearLayout pill = new LinearLayout(act);
        pill.setOrientation(LinearLayout.HORIZONTAL);
        pill.setGravity(Gravity.CENTER);
        int hPx = pal.dp(heightDp);
        pill.setMinimumHeight(hPx);
        pill.setMinimumWidth(hPx);
        int padH = pal.dp(ultraCompact ? 7 : 9);
        pill.setPadding(padH, 0, padH, 0);
        pill.setLayoutParams(new LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, hPx));
        pill.setBackground(pal.rippleRoundRect(pal.secBg, pal.cardBorder, 1f, 10f));
        pill.setContentDescription(act.ui[NativeBridge.U_SET_LANG] + ": " + curName);

        if (!ultraCompact) {
            pill.addView(makeIconView(act, VgaIcons.ICON_GLOBE, pal.dp(15), pal.mint, pal.secBg));
            addHSpace(act, pal, pill, 4);
        }
        pill.addView(makeSingleLineText(act, pal, ultraCompact ? codeUp : (codeUp + " ▾"),
            ultraCompact ? 11f : 11.5f, true, pal.text));
        pill.setOnClickListener(new View.OnClickListener() {
            @Override public void onClick(View v) {
                showStyledDropdown(act, v, act.langNames, curLiFinal, new IntConsumer() {
                    @Override public void accept(int idx) {
                        act.applyLanguageIndex(idx);
                    }
                });
            }
        });
        return pill;
    }

    static View makeTakeSwitcherPill(final MainActivity act, boolean compactStrip) {
        final ThemePalette pal = act.pal;
        final int total = act.sessionTakes.size();
        final int curIdx = Math.max(0, Math.min(total - 1, act.activeTakeIdx));
        String label = String.format(Locale.US, UiStrings.takePillFmt(act.lang), curIdx + 1, total) + "  ▾";

        LinearLayout pill = new LinearLayout(act);
        pill.setOrientation(LinearLayout.HORIZONTAL);
        pill.setGravity(Gravity.CENTER_VERTICAL);
        int hDp = compactStrip ? 32 : 34;
        pill.setMinimumHeight(pal.dp(hDp));
        pill.setPadding(pal.dp(compactStrip ? 10 : 12), pal.dp(5), pal.dp(compactStrip ? 10 : 12), pal.dp(5));
        pill.setBackground(pal.rippleRoundRect(pal.purpleBg, pal.purpleTxt, 1.1f, 16f));
        pill.setContentDescription(label);
        pill.addView(makeSingleLineText(act, pal, label, compactStrip ? 10.5f : 11.5f, true, pal.text));
        pill.setOnClickListener(new View.OnClickListener() {
            @Override public void onClick(View v) {
                String[] items = new String[total];
                for (int i = 0; i < total; ++i) {
                    AnalysisResult sr = act.sessionTakes.get(i).result;
                    String fn = (sr.filename != null && !sr.filename.isEmpty()) ? sr.filename : "audio";
                    if (fn.length() > 22) fn = ellipsizeChars(fn, 21);
                    items[i] = String.format(Locale.US, "#%d · %s · %.1f%% F · %.0f Hz",
                        i + 1, fn, sr.femalePct, sr.f0Median);
                }
                showStyledDropdown(act, v, items, curIdx, new IntConsumer() {
                    @Override public void accept(int idx) {
                        act.selectSessionTake(idx);
                    }
                });
            }
        });
        return pill;
    }

    static View makeVoiceGoalChip(final MainActivity act, final boolean compactLabel, final boolean enabled) {
        final ThemePalette pal = act.pal;
        final String id = act.identity;
        final String lang = act.lang;
        final int goalCol = "female".equals(id) ? pal.female
            : ("male".equals(id) ? pal.male
            : ("nonbinary".equals(id) ? pal.purpleTxt : pal.muted));
        final int goalBg = "female".equals(id) ? pal.femaleBg
            : ("male".equals(id) ? pal.maleBg
            : ("nonbinary".equals(id) ? pal.purpleBg : pal.pillBg));
        String goalName = "female".equals(id) ? UiStrings.identityFemaleShort(lang)
            : ("male".equals(id) ? UiStrings.identityMaleShort(lang)
            : ("nonbinary".equals(id) ? UiStrings.identityNonbinaryShort(lang) : act.ui[NativeBridge.U_NA]));
        final int curIdx = "female".equals(id) ? 0 : ("male".equals(id) ? 1 : ("nonbinary".equals(id) ? 2 : -1));

        LinearLayout pill = new LinearLayout(act);
        pill.setOrientation(LinearLayout.HORIZONTAL);
        pill.setGravity(Gravity.CENTER_VERTICAL);
        pill.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        pill.setMinimumHeight(pal.dp(compactLabel ? 32 : 36));
        pill.setPadding(pal.dp(compactLabel ? 11 : 14), pal.dp(compactLabel ? 5 : 6),
                        pal.dp(compactLabel ? 11 : 14), pal.dp(compactLabel ? 5 : 6));
        pill.setBackground(enabled
            ? pal.rippleRoundRect(goalBg, goalCol, 1.15f, 18f)
            : pal.roundRect(goalBg, goalCol, 1f, 18f));
        View dot = new View(act);
        int dotPx = pal.dp(compactLabel ? 7 : 8);
        dot.setLayoutParams(new LinearLayout.LayoutParams(dotPx, dotPx));
        dot.setBackground(pal.roundRect(goalCol, 0, 0f, dotPx * 0.5f));
        pill.addView(dot);
        addHSpace(act, pal, pill, compactLabel ? 6 : 8);
        String txt = compactLabel
            ? (goalName + "  ▾")
            : (UiStrings.voiceGoalLabel(lang) + ": " + goalName + "  ▾");
        pill.addView(makeSingleLineText(act, pal, txt, compactLabel ? 11.2f : 12f, true, pal.text));
        pill.setContentDescription(UiStrings.voiceGoalLabel(lang) + ": " + goalName);
        if (enabled) {
            pill.setOnClickListener(new View.OnClickListener() {
                @Override public void onClick(View v) {
                    final String[] idVals = { "female", "male", "nonbinary" };
                    final String[] idLabels = {
                        UiStrings.identityFemaleShort(act.lang),
                        UiStrings.identityMaleShort(act.lang),
                        UiStrings.identityNonbinaryShort(act.lang)
                    };
                    showStyledDropdown(act, v, idLabels, curIdx, new IntConsumer() {
                        @Override public void accept(int idx) {
                            if (idx >= 0 && idx < idVals.length && (!idVals[idx].equals(act.identity) || !act.identityConfirmed)) {
                                act.identity = idVals[idx];
                                act.identityConfirmed = true;
                                act.activeLiveDrill = null;
                                act.savePrefs();
                                act.reformatCurrentResult();
                                if (act.liveChartsView != null) {
                                    act.liveChartsView.setGoal(act.identity, act.lang);
                                }
                                if (act.screenMode == MainActivity.ScreenMode.RESULT && act.currentResult != null) {
                                    act.refreshResultTabInPlace();
                                } else {
                                    act.rebuildContent();
                                }
                            }
                        }
                    });
                }
            });
        }
        return pill;
    }

    static View buildCompactTopBar(final MainActivity act) {
        final ThemePalette pal = act.pal;
        final LayoutClassifier layout = act.layout;
        final String[] ui = act.ui;

        LinearLayout top = new LinearLayout(act);
        top.setOrientation(LinearLayout.VERTICAL);
        top.setBackgroundColor(pal.headerBg);
        top.setElevation(pal.dp(3));

        boolean hasResHdr = (act.currentResult != null && act.screenMode == MainActivity.ScreenMode.RESULT);
        boolean deepDiveTab = (hasResHdr && act.currentTab != 0);
        boolean tightWidth = (layout.widthDp < 430);
        int btnSzDp = deepDiveTab ? (layout.widthDp < 375 ? 33 : (tightWidth ? 35 : 38)) : 38;
        int gapDp = deepDiveTab ? (layout.widthDp < 375 ? 3 : 4) : 5;

        LinearLayout row = new LinearLayout(act);
        row.setOrientation(LinearLayout.HORIZONTAL);
        row.setGravity(Gravity.CENTER_VERTICAL);
        row.setPadding(act.insetLeft + pal.dp(deepDiveTab ? 10 : 12), act.insetTop + pal.dp(8),
                       act.insetRight + pal.dp(deepDiveTab ? 8 : 10), pal.dp(8));

        row.addView(makeIconView(act, VgaIcons.ICON_BRAND, pal.dp(deepDiveTab && tightWidth ? 28 : 32), 0, 0));

        LinearLayout titles = new LinearLayout(act);
        titles.setOrientation(LinearLayout.VERTICAL);
        titles.setPadding(pal.dp(deepDiveTab ? 8 : 10), 0, pal.dp(6), 0);
        titles.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        boolean useShortBrand = hasResHdr || ((layout.widthDp / pal.fontScale) < 480f);
        titles.addView(makeSingleLineText(act, pal,
            useShortBrand ? UiStrings.shortBrand(act.lang) : ui[NativeBridge.U_APP_TITLE],
            deepDiveTab ? 13.8f : 14.5f, true, pal.text));
        if (hasResHdr) {
            titles.addView(makeSingleLineText(act, pal,
                String.format(Locale.US, "%s · %.1f%% F / %.1f%% M",
                    act.currentResult.filename, act.currentResult.femalePct, act.currentResult.malePct),
                deepDiveTab ? 10.8f : 11.5f, false, pal.muted));
        }
        row.addView(titles);

        if (deepDiveTab) {
            row.addView(makeCompactHdrIconBtn(act, pal, VgaIcons.ICON_FOLDER, Color.WHITE, pal.primaryBg, 0, btnSzDp,
                ui[NativeBridge.U_OPEN_AUDIO], new View.OnClickListener() {
                    @Override public void onClick(View v) { act.openFilePicker(); }
                }));
            addHSpace(act, pal, row, gapDp);
            row.addView(makeCompactHdrIconBtn(act, pal, VgaIcons.ICON_MIC, pal.mint, pal.secBg, pal.cardBorder, btnSzDp,
                ui[NativeBridge.U_LIVE_RECORD], new View.OnClickListener() {
                    @Override public void onClick(View v) { act.enterLiveMode(); }
                }));
            addHSpace(act, pal, row, gapDp);
        }

        if (hasResHdr) {
            row.addView(makeCompactHdrIconBtn(act, pal, VgaIcons.ICON_EXPORT, pal.text, pal.secBg, pal.cardBorder, btnSzDp,
                ui[NativeBridge.U_EXPORT_BTN], new View.OnClickListener() {
                    @Override public void onClick(View v) { act.showExportSheet = true; act.rebuildModalOverlay(); }
                }));
            addHSpace(act, pal, row, gapDp);
        }

        row.addView(makeQuickLangBtn(act, deepDiveTab && tightWidth, btnSzDp));
        addHSpace(act, pal, row, gapDp);

        row.addView(makeCompactHdrIconBtn(act, pal, act.darkTheme ? VgaIcons.ICON_SUN : VgaIcons.ICON_MOON,
            act.darkTheme ? pal.overlap : pal.primaryBg, pal.secBg, pal.cardBorder, btnSzDp,
            act.darkTheme ? ui[NativeBridge.U_SET_LIGHT] : ui[NativeBridge.U_SET_DARK],
            new View.OnClickListener() {
                @Override public void onClick(View v) { act.toggleThemeQuick(); }
            }));

        if (!deepDiveTab || layout.widthDp >= 450) {
            addHSpace(act, pal, row, gapDp);
            row.addView(makeCompactHdrIconBtn(act, pal, VgaIcons.ICON_HELP, pal.text, pal.secBg, pal.cardBorder, btnSzDp,
                ui[NativeBridge.U_HELP_TITLE], new View.OnClickListener() {
                    @Override public void onClick(View v) { act.showHelpModal = true; act.rebuildModalOverlay(); }
                }));
        }

        addHSpace(act, pal, row, gapDp);
        row.addView(makeCompactHdrIconBtn(act, pal, VgaIcons.ICON_SETTINGS, pal.text, pal.secBg, pal.cardBorder, btnSzDp,
            ui[NativeBridge.U_SET_TITLE], new View.OnClickListener() {
                @Override public void onClick(View v) { act.showSettingsModal = true; act.rebuildModalOverlay(); }
            }));

        top.addView(row);
        View line = new View(act);
        line.setLayoutParams(new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, Math.max(1, pal.dp(1))));
        line.setBackgroundColor(pal.headerLine);
        top.addView(line);
        return top;
    }

    static View buildCompactBottomNav(final MainActivity act) {
        final ThemePalette pal = act.pal;
        final String[] ui = act.ui;
        LinearLayout wrap = new LinearLayout(act);
        wrap.setOrientation(LinearLayout.VERTICAL);
        wrap.setBackgroundColor(pal.headerBg);
        wrap.setElevation(pal.dp(4));

        View topLine = new View(act);
        topLine.setLayoutParams(new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, Math.max(1, pal.dp(1))));
        topLine.setBackgroundColor(pal.headerLine);
        wrap.addView(topLine);

        LinearLayout nav = new LinearLayout(act);
        nav.setOrientation(LinearLayout.HORIZONTAL);
        nav.setPadding(act.insetLeft + pal.dp(4), pal.dp(4), act.insetRight + pal.dp(4), act.insetBottom + pal.dp(6));

        final int[] tKeys = {
            NativeBridge.U_TAB_OVERVIEW, NativeBridge.U_TAB_COACHING,
            NativeBridge.U_TAB_PITCH, NativeBridge.U_TAB_FORMANTS, NativeBridge.U_TAB_DETAILS
        };
        final int[] tIcons = {
            VgaIcons.ICON_OVERVIEW, VgaIcons.ICON_COACH, VgaIcons.ICON_PITCH,
            VgaIcons.ICON_RESONANCE, VgaIcons.ICON_DETAILS
        };
        for (int i = 0; i < 5; ++i) {
            final int ti = i;
            boolean active = (act.currentTab == i);
            LinearLayout item = new LinearLayout(act);
            item.setOrientation(LinearLayout.VERTICAL);
            item.setGravity(Gravity.CENTER);
            item.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
            item.setPadding(pal.dp(2), pal.dp(6), pal.dp(2), pal.dp(6));
            if (active) {
                item.setBackground(pal.roundRect(pal.tabAct, pal.primaryBg, 1f, 10f));
            }
            item.setOnClickListener(new View.OnClickListener() {
                @Override public void onClick(View v) { act.selectTab(ti); }
            });
            item.addView(makeIconView(act, tIcons[i], pal.dp(18), active ? pal.primaryBg : pal.muted, pal.headerBg));
            addVSpace(act, pal, item, 2);
            TextView lbl = makeSingleLineText(act, pal, ui[tKeys[i]], 10f, active, active ? pal.text : pal.muted);
            lbl.setGravity(Gravity.CENTER);
            item.addView(lbl);
            nav.addView(item);
        }
        wrap.addView(nav);
        return wrap;
    }

    private static FrameLayout makePlayIconButton(final MainActivity act, View.OnClickListener onClick) {
        final ThemePalette pal = act.pal;
        FrameLayout btn = new FrameLayout(act);
        int sz = pal.dp(40);
        btn.setLayoutParams(new LinearLayout.LayoutParams(sz, sz));
        int bg = act.isPlaying ? pal.coral : pal.secBg;
        int br = act.isPlaying ? pal.coral : pal.cardBorder;
        int fg = act.isPlaying ? Color.WHITE : pal.text;
        btn.setBackground(pal.rippleRoundRect(bg, br, 1f, 10f));
        btn.setContentDescription(act.isPlaying ? UiStrings.pause(act.lang) : UiStrings.play(act.lang));
        ImageView iv = makeIconView(act, act.isPlaying ? VgaIcons.ICON_PAUSE : VgaIcons.ICON_PLAY, pal.dp(18), fg, bg);
        FrameLayout.LayoutParams lp = new FrameLayout.LayoutParams(pal.dp(18), pal.dp(18));
        lp.gravity = Gravity.CENTER;
        iv.setLayoutParams(lp);
        btn.addView(iv);
        btn.setOnClickListener(onClick);
        act.playToggleBtn = btn;
        act.playToggleIcon = iv;
        act.playToggleLabel = null;
        return btn;
    }

    static View buildPlaybackBarStrip(final MainActivity act) {
        final ThemePalette pal = act.pal;
        final LayoutClassifier layout = act.layout;

        LinearLayout bar = new LinearLayout(act);
        bar.setOrientation(LinearLayout.VERTICAL);
        bar.setBackgroundColor(pal.headerBg);
        int pL = layout.useBottomNav ? act.insetLeft + pal.dp(12) : pal.dp(14);
        int pR = layout.useSidebar ? pal.dp(14) : act.insetRight + pal.dp(12);

        LinearLayout inner = new LinearLayout(act);
        inner.setOrientation(LinearLayout.HORIZONTAL);
        inner.setGravity(Gravity.CENTER_VERTICAL);
        inner.setPadding(pL, pal.dp(7), pR, pal.dp(7));

        boolean multiTakes = (act.sessionTakes.size() >= 2);
        if (!act.isViewingLatestAudioTake() && multiTakes) {
            inner.addView(makeTakeSwitcherPill(act, true));
            addHSpace(act, pal, inner, 8);
            String fnArch = (act.currentResult != null && act.currentResult.filename != null && !act.currentResult.filename.isEmpty())
                ? (UiStrings.archivedTakeHint(act.lang) + " · " + act.currentResult.filename)
                : UiStrings.archivedTakeHint(act.lang);
            TextView archTv = makeSingleLineText(act, pal, fnArch, 11.2f, false, pal.muted);
            archTv.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
            inner.addView(archTv);
            addHSpace(act, pal, inner, 8);
            TextView latestBtn = makeSingleLineText(act, pal, UiStrings.latestTakeBtn(act.lang), 11f, true, Color.WHITE);
            latestBtn.setGravity(Gravity.CENTER);
            latestBtn.setMinimumHeight(pal.dp(32));
            latestBtn.setPadding(pal.dp(11), pal.dp(5), pal.dp(11), pal.dp(5));
            latestBtn.setBackground(pal.rippleRoundRect(pal.primaryBg, 0, 0f, 15f));
            latestBtn.setOnClickListener(new View.OnClickListener() {
                @Override public void onClick(View v) {
                    act.selectSessionTake(act.sessionTakes.size() - 1);
                }
            });
            inner.addView(latestBtn);

            bar.addView(inner);
            View botLineArch = new View(act);
            botLineArch.setLayoutParams(new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, Math.max(1, pal.dp(1))));
            botLineArch.setBackgroundColor(pal.headerLine);
            bar.addView(botLineArch);
            return bar;
        }

        FrameLayout pBtn = new FrameLayout(act);
        int pSz = pal.dp(36);
        pBtn.setLayoutParams(new LinearLayout.LayoutParams(pSz, pSz));
        int pBg = act.isPlaying ? pal.coral : pal.primaryBg;
        pBtn.setBackground(pal.rippleRoundRect(pBg, 0, 0f, 18f));
        pBtn.setContentDescription(act.isPlaying ? UiStrings.pause(act.lang) : UiStrings.play(act.lang));
        ImageView pIc = makeIconView(act, act.isPlaying ? VgaIcons.ICON_PAUSE : VgaIcons.ICON_PLAY, pal.dp(17), Color.WHITE, pBg);
        FrameLayout.LayoutParams pLp = new FrameLayout.LayoutParams(pal.dp(17), pal.dp(17));
        pLp.gravity = Gravity.CENTER;
        pIc.setLayoutParams(pLp);
        pBtn.addView(pIc);
        pBtn.setOnClickListener(new View.OnClickListener() {
            @Override public void onClick(View v) { act.togglePlayback(); }
        });
        act.stripPlayBtn = pBtn;
        act.stripPlayIcon = pIc;
        inner.addView(pBtn);
        addHSpace(act, pal, inner, 8);

        LiveTransportViews.TransportScrubberView scrub = new LiveTransportViews.TransportScrubberView(act, pal, act.currentResult);
        scrub.setLayoutParams(new LinearLayout.LayoutParams(0, pal.dp(34), 1f));
        scrub.setSeekListener(new ChartViews.SeekListener() {
            @Override
            public void onSeek(double timeSec, boolean isDragging, boolean startIfPaused) {
                act.handleTimelineOrScrubberSeek(timeSec, isDragging, startIfPaused);
            }
        });
        act.transportScrubberView = scrub;
        inner.addView(scrub);
        addHSpace(act, pal, inner, 8);

        double tot = act.getEffectivePlayTotalSec();
        double cur = act.isPlaying ? act.player.getCurrentPositionSec() : act.lastPausedSec;
        act.playbackTimeTv = makeMonoText(act, pal, fmtMmSsTenths(cur) + " / " + fmtMmSsTenths(tot),
            10.5f, true, act.isPlaying ? pal.mint : pal.muted);
        inner.addView(act.playbackTimeTv);

        float effStripW = layout.contentWidthDp / pal.fontScale;
        if (multiTakes && act.currentTab != 0) {
            addHSpace(act, pal, inner, 8);
            inner.addView(makeTakeSwitcherPill(act, true));
        }
        if ((!multiTakes || act.currentTab == 0 || effStripW >= 520f) && effStripW >= 340f) {
            addHSpace(act, pal, inner, 8);
            LinearLayout bPill = new LinearLayout(act);
            bPill.setOrientation(LinearLayout.HORIZONTAL);
            bPill.setGravity(Gravity.CENTER);
            bPill.setMinimumHeight(pal.dp(32));
            bPill.setPadding(pal.dp(10), pal.dp(5), pal.dp(10), pal.dp(5));
            bPill.setBackground(pal.rippleRoundRect(
                act.autoBoost ? pal.greenBg : pal.secBg,
                act.autoBoost ? pal.green : pal.cardBorder, 1f, 14f
            ));
            TextView bTv = makeSingleLineText(act, pal,
                UiStrings.boostStatus(act.lang) + ": " + (act.autoBoost ? UiStrings.onWord(act.lang) : UiStrings.offWord(act.lang)),
                10f, true, act.autoBoost ? pal.green : pal.muted
            );
            bPill.addView(bTv);
            bPill.setOnClickListener(new View.OnClickListener() {
                @Override public void onClick(View v) {
                    act.autoBoost = !act.autoBoost;
                    act.savePrefs();
                    act.updatePlaybackUiInPlace();
                    act.refreshCachedPlaybackPcmAsync(true);
                }
            });
            act.stripBoostBtn = bPill;
            act.stripBoostTv = bTv;
            inner.addView(bPill);
        }

        bar.addView(inner);
        View botLine = new View(act);
        botLine.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, Math.max(1, pal.dp(1))));
        botLine.setBackgroundColor(pal.headerLine);
        bar.addView(botLine);

        return bar;
    }

    static View buildMainPane(final MainActivity act, boolean withTopStatusBar) {
        final ThemePalette pal = act.pal;
        final LayoutClassifier layout = act.layout;
        final String[] ui = act.ui;

        LinearLayout pane = new LinearLayout(act);
        pane.setOrientation(LinearLayout.VERTICAL);
        pane.setLayoutParams(new LinearLayout.LayoutParams(
            layout.useBottomNav ? ViewGroup.LayoutParams.MATCH_PARENT : 0,
            layout.useBottomNav ? 0 : ViewGroup.LayoutParams.MATCH_PARENT,
            1f
        ));
        if (!withTopStatusBar && !layout.useBottomNav) {
            pane.setPadding(0, act.insetTop, act.insetRight, 0);
        }

        if (withTopStatusBar) {
            LinearLayout subBar = new LinearLayout(act);
            subBar.setOrientation(LinearLayout.HORIZONTAL);
            subBar.setGravity(Gravity.CENTER_VERTICAL);
            subBar.setBackgroundColor(pal.headerBg);
            subBar.setElevation(pal.dp(2));
            subBar.setPadding(pal.dp(16), act.insetTop + pal.dp(8), act.insetRight + pal.dp(16), pal.dp(8));
            String headerText = (act.currentResult != null && act.screenMode == MainActivity.ScreenMode.RESULT)
                ? String.format(Locale.US, "%s  ·  %.1f%% F / %.1f%% M",
                    act.currentResult.filename, act.currentResult.femalePct, act.currentResult.malePct)
                : ui[NativeBridge.U_APP_TITLE];
            TextView tv = makeSingleLineText(act, pal, headerText, 14f, true, pal.text);
            tv.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
            subBar.addView(tv);
            addHSpace(act, pal, subBar, 8);
            subBar.addView(makeQuickLangBtn(act, false, 38));
            boolean subBusy = (act.screenMode == MainActivity.ScreenMode.LIVE
                || act.screenMode == MainActivity.ScreenMode.ANALYZING || act.recorder.isRecording());
            if (act.currentResult != null && !subBusy) {
                addHSpace(act, pal, subBar, 8);
                if (act.screenMode != MainActivity.ScreenMode.RESULT && act.isViewingLatestAudioTake()) {
                    LinearLayout pBtn = new LinearLayout(act);
                    pBtn.setOrientation(LinearLayout.HORIZONTAL);
                    pBtn.setGravity(Gravity.CENTER);
                    pBtn.setMinimumHeight(pal.dp(38));
                    pBtn.setPadding(pal.dp(12), pal.dp(6), pal.dp(12), pal.dp(6));
                    int pBg = act.isPlaying ? pal.coral : pal.secBg;
                    int pFg = act.isPlaying ? Color.WHITE : pal.text;
                    pBtn.setBackground(pal.rippleRoundRect(pBg, act.isPlaying ? pal.coral : pal.cardBorder, 1f, 9f));
                    ImageView pIc = makeIconView(act, act.isPlaying ? VgaIcons.ICON_PAUSE : VgaIcons.ICON_PLAY, pal.dp(16), pFg, pBg);
                    pBtn.addView(pIc);
                    addHSpace(act, pal, pBtn, 7);
                    TextView pLbl = makeSingleLineText(act, pal,
                        act.isPlaying ? UiStrings.pause(act.lang) : UiStrings.play(act.lang), 12.5f, false, pFg);
                    pBtn.addView(pLbl);
                    pBtn.setOnClickListener(new View.OnClickListener() {
                        @Override public void onClick(View v) { act.togglePlayback(); }
                    });
                    act.playToggleBtn = pBtn;
                    act.playToggleIcon = pIc;
                    act.playToggleLabel = pLbl;
                    subBar.addView(pBtn);
                    addHSpace(act, pal, subBar, 8);
                }
                subBar.addView(makeButton(act, pal, ui[NativeBridge.U_EXPORT_BTN], VgaIcons.ICON_EXPORT,
                    pal.secBg, pal.text, pal.cardBorder, 9f, false, new View.OnClickListener() {
                        @Override public void onClick(View v) { act.showExportSheet = true; act.rebuildModalOverlay(); }
                    }));
            }
            pane.addView(subBar);
        }

        if (act.currentResult != null && act.screenMode == MainActivity.ScreenMode.RESULT) {
            pane.addView(buildPlaybackBarStrip(act));
        }

        boolean compactHasBottomNav = (layout.useBottomNav && act.screenMode == MainActivity.ScreenMode.RESULT && act.currentResult != null);
        int svL = layout.useBottomNav ? act.insetLeft : 0;
        int svR = layout.useSidebar ? 0 : act.insetRight;
        int svB = compactHasBottomNav ? 0 : act.insetBottom;

        if (act.screenMode == MainActivity.ScreenMode.ANALYZING) {
            View av = WelcomeLiveViews.buildAnalyzingView(act);
            av.setPadding(pal.dp(24) + svL, pal.dp(24), pal.dp(24) + svR, pal.dp(24) + act.insetBottom);
            pane.addView(av);
            return pane;
        }

        final StableScrollView sv = new StableScrollView(act);
        sv.setLayoutParams(new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f));
        sv.setFillViewport(true);
        sv.setClipToPadding(false);
        sv.setPadding(svL, 0, svR, svB);
        act.activeMainScroll = sv;
        act.activeScrollMode = act.screenMode;
        act.activeScrollTab = act.currentTab;

        LinearLayout centerWrap = new LinearLayout(act);
        centerWrap.setOrientation(LinearLayout.VERTICAL);
        centerWrap.setGravity(Gravity.CENTER_HORIZONTAL);
        int pad = layout.sizeClass == LayoutClassifier.SizeClass.COMPACT ? pal.dp(12) : pal.dp(18);
        centerWrap.setPadding(pad, pad, pad, pad + pal.dp(12));

        LinearLayout col = new LinearLayout(act);
        col.setOrientation(LinearLayout.VERTICAL);
        int maxPx = pal.dp(layout.contentMaxWidthDp);
        col.setLayoutParams(new LinearLayout.LayoutParams(
            layout.contentWidthDp > layout.contentMaxWidthDp ? maxPx : ViewGroup.LayoutParams.MATCH_PARENT,
            ViewGroup.LayoutParams.WRAP_CONTENT
        ));
        act.activeScrollCol = col;

        if (act.screenMode == MainActivity.ScreenMode.WELCOME) {
            WelcomeLiveViews.buildWelcomeContent(act, col);
        } else if (act.screenMode == MainActivity.ScreenMode.LIVE) {
            WelcomeLiveViews.buildLiveContent(act, col);
        } else if (act.screenMode == MainActivity.ScreenMode.RESULT && act.currentResult != null) {
            ResultTabsBuilder.populateResultScrollCol(act, col);
        }

        centerWrap.addView(col);
        sv.addView(centerWrap);
        if (act.screenMode == MainActivity.ScreenMode.RESULT && act.currentResult != null && act.tabScrollY[act.currentTab] > 0) {
            restoreScrollBeforeDraw(sv, act.tabScrollY[act.currentTab]);
        } else if (act.screenMode == MainActivity.ScreenMode.LIVE && act.liveScrollY > 0) {
            restoreScrollBeforeDraw(sv, act.liveScrollY);
        }
        pane.addView(sv);
        return pane;
    }

    static View buildCompactQuickActionsStrip(final MainActivity act) {
        final ThemePalette pal = act.pal;
        final String[] ui = act.ui;
        boolean wrap = (act.layout.contentWidthDp / pal.fontScale) < 280f;
        LinearLayout outer = new LinearLayout(act);
        outer.setOrientation(LinearLayout.VERTICAL);

        View openBtn = makeButton(act, pal, ui[NativeBridge.U_OPEN_AUDIO], VgaIcons.ICON_FOLDER,
            pal.primaryBg, Color.WHITE, 0, 12f, true, new View.OnClickListener() {
                @Override public void onClick(View v) { act.openFilePicker(); }
            });
        View liveBtn = makeButton(act, pal, ui[NativeBridge.U_LIVE_RECORD], VgaIcons.ICON_MIC,
            pal.secBg, pal.text, pal.cardBorder, 12f, true, new View.OnClickListener() {
                @Override public void onClick(View v) { act.enterLiveMode(); }
            });

        if (wrap) {
            openBtn.setLayoutParams(new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
            liveBtn.setLayoutParams(new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
            outer.addView(openBtn);
            addVSpace(act, pal, outer, 8);
            outer.addView(liveBtn);
        } else {
            LinearLayout strip = new LinearLayout(act);
            strip.setOrientation(LinearLayout.HORIZONTAL);
            strip.setGravity(Gravity.CENTER_VERTICAL);
            openBtn.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
            liveBtn.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
            strip.addView(openBtn);
            addHSpace(act, pal, strip, 8);
            strip.addView(liveBtn);
            outer.addView(strip);
        }
        return outer;
    }
}
