package com.n3k0ch1.vga;

import android.graphics.Color;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.ProgressBar;
import android.widget.ScrollView;
import android.widget.TextView;

import java.util.Locale;

import static com.n3k0ch1.vga.UiWidgets.*;

/** Modal Overlays: Export Sheet (Save + Share), Mandatory Startup Voice Identity Onboarding, Settings, and Help. */
final class ModalDialogsBuilder {
    private ModalDialogsBuilder() {}

    static View wrapModalOverlay(final MainActivity act, View modalContent, boolean bottomSheet) {
        final ThemePalette pal = act.pal;
        FrameLayout overlay = new FrameLayout(act);
        overlay.setLayoutParams(new FrameLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT
        ));
        overlay.setBackgroundColor(pal.overlayScrim);
        overlay.setPadding(act.insetLeft + pal.dp(12), act.insetTop + pal.dp(12),
                           act.insetRight + pal.dp(12), act.insetBottom + pal.dp(12));
        overlay.setOnClickListener(new View.OnClickListener() {
            @Override public void onClick(View v) {
                if (act.exportBusy) return;
                if (act.showOnboardingModal && !act.identityConfirmed) return;
                boolean wasSettings = act.showSettingsModal;
                act.showExportSheet = false;
                act.showOnboardingModal = false;
                act.showSettingsModal = false;
                act.showHelpModal = false;
                act.rebuildModalOverlay();
                if (wasSettings && act.pendingContentRefreshOnModalClose) {
                    act.pendingContentRefreshOnModalClose = false;
                    act.rebuildContent();
                }
            }
        });

        FrameLayout.LayoutParams lp = new FrameLayout.LayoutParams(
            pal.dp(act.layout.modalMaxWidthDp), ViewGroup.LayoutParams.WRAP_CONTENT
        );
        lp.gravity = bottomSheet ? (Gravity.BOTTOM | Gravity.CENTER_HORIZONTAL) : Gravity.CENTER;
        modalContent.setLayoutParams(lp);
        modalContent.setElevation(pal.dp(12));
        modalContent.setOnClickListener(new View.OnClickListener() {
            @Override public void onClick(View v) { /* consume tap */ }
        });
        overlay.addView(modalContent);
        return overlay;
    }

    static View buildExportModal(final MainActivity act) {
        final ThemePalette pal = act.pal;
        final String[] ui = act.ui;
        LinearLayout card = makeCard(act, pal, 16f, pal.cardBg, pal.cardBorder, 16);
        card.addView(makeModalHeader(act, pal, act.lang, ui[NativeBridge.U_EXPORT_BTN], new Runnable() {
            @Override public void run() {
                if (!act.exportBusy) {
                    act.showExportSheet = false;
                    act.rebuildModalOverlay();
                }
            }
        }));
        addVSpace(act, pal, card, 8);
        card.addView(makeThinDivider(act, pal));
        addVSpace(act, pal, card, 10);

        if (act.currentResult != null) {
            LinearLayout ctxStrip = makeCard(act, pal, 10f, pal.sumBg, pal.sumBorder, 10);
            ctxStrip.setOrientation(LinearLayout.HORIZONTAL);
            ctxStrip.setGravity(Gravity.CENTER_VERTICAL);
            TextView ctxName = makeSingleLineText(act, pal,
                String.format(Locale.US, "%s · %.1f%% F / %.1f%% M",
                    act.currentResult.filename, act.currentResult.femalePct, act.currentResult.malePct),
                12f, true, pal.text);
            ctxName.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
            ctxStrip.addView(ctxName);
            if (act.isViewingLatestAudioTake() && NativeBridge.nativeHasAudio()) {
                addHSpace(act, pal, ctxStrip, 8);
                TextView boostBadge = makeSingleLineText(act, pal,
                    UiStrings.boostStatus(act.lang) + ": " + (act.autoBoost ? UiStrings.onWord(act.lang) : UiStrings.offWord(act.lang)),
                    10.5f, true, pal.mint);
                boostBadge.setPadding(pal.dp(8), pal.dp(3), pal.dp(8), pal.dp(3));
                boostBadge.setBackground(pal.roundRect(pal.pillBg, pal.sumBorder, 1f, 10f));
                ctxStrip.addView(boostBadge);
            }
            card.addView(ctxStrip);
            addVSpace(act, pal, card, 10);
        }

        if (act.exportBusy) {
            LinearLayout busyRow = makeCard(act, pal, 10f, pal.sumBg, pal.sumBorder, 10);
            busyRow.setOrientation(LinearLayout.HORIZONTAL);
            busyRow.setGravity(Gravity.CENTER_VERTICAL);
            ProgressBar pb = new ProgressBar(act, null, android.R.attr.progressBarStyleSmall);
            busyRow.addView(pb);
            addHSpace(act, pal, busyRow, 10);
            busyRow.addView(makeText(act, pal, UiStrings.exporting(act.lang), 12.5f, true, pal.mint));
            card.addView(busyRow);
            addVSpace(act, pal, card, 10);
        }

        ScrollView sv = new MaxHeightScrollView(act, pal.dp(Math.max(140, act.layout.heightDp - 190)));
        sv.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        ));
        LinearLayout list = new LinearLayout(act);
        list.setOrientation(LinearLayout.VERTICAL);

        if (act.isViewingLatestAudioTake() && NativeBridge.nativeHasAudio()) {
            list.addView(makeExportRow(act, ui[NativeBridge.U_EXP_AUDIO_T], ui[NativeBridge.U_EXP_AUDIO_S],
                ExportController.REQ_SAVE_WAV, "audio/wav", ".wav", pal.maleBg, pal.male));
            addVSpace(act, pal, list, 8);
        }
        list.addView(makeExportRow(act, ui[NativeBridge.U_EXP_IMG_T], ui[NativeBridge.U_EXP_IMG_S],
            ExportController.REQ_SAVE_PNG, "image/png", ".png", pal.femaleBg, pal.female));
        addVSpace(act, pal, list, 8);
        list.addView(makeExportRow(act, ui[NativeBridge.U_EXP_TXT_T], ui[NativeBridge.U_EXP_TXT_S],
            ExportController.REQ_SAVE_MD, "text/markdown", ".md", pal.greenBg, pal.green));
        addVSpace(act, pal, list, 8);
        list.addView(makeExportRow(act, ui[NativeBridge.U_EXP_JSON_T], ui[NativeBridge.U_EXP_JSON_S],
            ExportController.REQ_SAVE_JSON, "application/json", ".json", pal.purpleBg, pal.purpleTxt));

        sv.addView(list);
        card.addView(sv);
        return card;
    }

    private static View makeExportRow(final MainActivity act, String title, String sub, final int kind,
                                      final String mime, final String ext, int bg, int fg) {
        final ThemePalette pal = act.pal;
        LinearLayout row = makeCard(act, pal, 12f, pal.chartBg, pal.cardBorder, 12);
        row.setOrientation(act.layout.modalMaxWidthDp >= 440 ? LinearLayout.HORIZONTAL : LinearLayout.VERTICAL);
        row.setGravity(Gravity.CENTER_VERTICAL);

        LinearLayout info = new LinearLayout(act);
        info.setOrientation(LinearLayout.VERTICAL);
        info.addView(makeText(act, pal, title, 13.5f, true, pal.text));
        info.addView(makeText(act, pal, sub, 11.5f, false, fg));
        if (act.layout.modalMaxWidthDp >= 440) {
            info.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
            row.addView(info);
            addHSpace(act, pal, row, 8);
        } else {
            row.addView(info);
            addVSpace(act, pal, row, 8);
        }

        LinearLayout btns = new LinearLayout(act);
        btns.setOrientation(LinearLayout.HORIZONTAL);
        View saveBtn = makeButton(act, pal, UiStrings.save(act.lang), VgaIcons.ICON_SAVE,
            act.exportBusy ? pal.secBg : bg, pal.secHov, act.exportBusy ? pal.muted : fg,
            act.exportBusy ? pal.cardBorder : fg, 9f, false, new View.OnClickListener() {
                @Override public void onClick(View v) {
                    if (!act.exportBusy) ExportController.triggerSaveExport(act, kind, mime, ext);
                }
            });
        saveBtn.setEnabled(!act.exportBusy);
        btns.addView(saveBtn);
        addHSpace(act, pal, btns, 6);
        View shareBtn = makeButton(act, pal, UiStrings.share(act.lang), VgaIcons.ICON_SHARE,
            pal.secBg, pal.secHov, act.exportBusy ? pal.muted : pal.text, pal.cardBorder, 9f, false,
            new View.OnClickListener() {
                @Override public void onClick(View v) {
                    if (!act.exportBusy) ExportController.triggerShareExport(act, kind, mime, ext);
                }
            });
        shareBtn.setEnabled(!act.exportBusy);
        btns.addView(shareBtn);
        row.addView(btns);
        return row;
    }

    static View buildOnboardingModal(final MainActivity act) {
        final ThemePalette pal = act.pal;
        LinearLayout card = makeRadianceCard(act, pal, 20f, pal.cardBg, pal.cardBorder, 16, 1.12f);

        LinearLayout topBar = new LinearLayout(act);
        topBar.setOrientation(LinearLayout.HORIZONTAL);
        topBar.setGravity(Gravity.CENTER_VERTICAL);
        int curLi = 0;
        for (int i = 0; i < act.langCodes.length; ++i) {
            if (act.langCodes[i].equals(act.lang)) { curLi = i; break; }
        }
        final int curLiFinal = curLi;
        String langDisp = (curLi < act.langNames.length) ? (act.langNames[curLi] + "  ▾") : act.lang;
        View langBtn = makeButton(act, pal, langDisp, 0, pal.secBg, pal.secHov, pal.text, pal.cardBorder, 16f, false,
            new View.OnClickListener() {
                @Override public void onClick(View v) {
                    showStyledDropdown(act, v, act.langNames, curLiFinal, new IntConsumer() {
                        @Override public void accept(int idx) {
                            act.applyLanguageIndex(idx);
                        }
                    });
                }
            });
        topBar.addView(langBtn);
        View spacer = new View(act);
        spacer.setLayoutParams(new LinearLayout.LayoutParams(0, 1, 1f));
        topBar.addView(spacer);
        if (act.identityConfirmed) {
            View close = makeButton(act, pal, "✕", 0, pal.secBg, pal.secHov, pal.text, pal.cardBorder, 10f, true,
                new View.OnClickListener() {
                    @Override public void onClick(View v) {
                        act.showOnboardingModal = false;
                        act.rebuildModalOverlay();
                    }
                });
            close.setContentDescription(UiStrings.cancel(act.lang));
            topBar.addView(close);
        }
        card.addView(topBar);
        addVSpace(act, pal, card, 10);

        ScrollView sv = new MaxHeightScrollView(act, pal.dp(Math.max(160, Math.min(540, act.layout.heightDp - 190))));
        sv.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        ));
        LinearLayout body = new LinearLayout(act);
        body.setOrientation(LinearLayout.VERTICAL);
        body.setGravity(Gravity.CENTER_HORIZONTAL);

        body.addView(makeIconView(act, VgaIcons.ICON_BRAND, pal.dp(48), 0, 0));
        addVSpace(act, pal, body, 10);

        TextView titleTv = makeText(act, pal, UiStrings.onboardingTitle(act.lang), 18f, true, pal.text);
        titleTv.setGravity(Gravity.CENTER);
        body.addView(titleTv);
        addVSpace(act, pal, body, 6);

        TextView subTv = makeText(act, pal, UiStrings.onboardingSubtitle(act.lang), 12.5f, false, pal.muted);
        subTv.setGravity(Gravity.CENTER);
        subTv.setLineSpacing(pal.dp(3), 1.0f);
        body.addView(subTv);
        addVSpace(act, pal, body, 14);

        final String[] ids = { "female", "male", "nonbinary" };
        final String[] titles = {
            UiStrings.identityFemaleShort(act.lang),
            UiStrings.identityMaleShort(act.lang),
            UiStrings.identityNonbinaryShort(act.lang)
        };
        final String[] descs = {
            UiStrings.identityFemaleDesc(act.lang),
            UiStrings.identityMaleDesc(act.lang),
            UiStrings.identityNonbinaryDesc(act.lang)
        };
        final int[] accents = { pal.female, pal.male, pal.purpleTxt };
        final int[] selBgs = { pal.femaleBg, pal.maleBg, pal.purpleBg };

        for (int i = 0; i < 3; ++i) {
            final String iv = ids[i];
            boolean sel = act.identityConfirmed && iv.equals(act.identity);
            LinearLayout opt = makeCard(act, pal, 14f, sel ? selBgs[i] : pal.winBg, sel ? accents[i] : pal.cardBorder, 14);
            opt.setOrientation(LinearLayout.HORIZONTAL);
            opt.setGravity(Gravity.CENTER_VERTICAL);
            opt.setLayoutParams(new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
            ));
            opt.setBackground(pal.rippleRoundRect(sel ? selBgs[i] : pal.winBg, sel ? accents[i] : pal.cardBorder, sel ? 1.8f : 1f, 14f));

            View dot = new View(act);
            dot.setLayoutParams(new LinearLayout.LayoutParams(pal.dp(14), pal.dp(14)));
            dot.setBackground(pal.roundRect(accents[i], 0, 0f, 7f));
            opt.addView(dot);
            addHSpace(act, pal, opt, 12);

            LinearLayout txtCol = new LinearLayout(act);
            txtCol.setOrientation(LinearLayout.VERTICAL);
            txtCol.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
            txtCol.addView(makeText(act, pal, titles[i], 14.5f, true, pal.text));
            addVSpace(act, pal, txtCol, 2);
            TextView dTv = makeText(act, pal, descs[i], 12f, false, pal.muted);
            dTv.setLineSpacing(pal.dp(2), 1.0f);
            txtCol.addView(dTv);
            opt.addView(txtCol);

            if (sel) {
                addHSpace(act, pal, opt, 8);
                opt.addView(makeSingleLineText(act, pal, "✓", 14f, true, accents[i]));
            }

            opt.setOnClickListener(new View.OnClickListener() {
                @Override public void onClick(View v) {
                    act.identity = iv;
                    act.identityConfirmed = true;
                    act.showOnboardingModal = false;
                    act.activeLiveDrill = null;
                    act.savePrefs();
                    act.reformatCurrentResult();
                    act.rebuildUi();
                }
            });
            body.addView(opt);
            if (i < 2) addVSpace(act, pal, body, 10);
        }

        sv.addView(body);
        card.addView(sv);
        return card;
    }

    static View buildSettingsModal(final MainActivity act) {
        final ThemePalette pal = act.pal;
        final String[] ui = act.ui;
        LinearLayout card = makeCard(act, pal, 16f, pal.cardBg, pal.cardBorder, 16);
        card.addView(makeModalHeader(act, pal, act.lang, ui[NativeBridge.U_SET_TITLE], new Runnable() {
            @Override public void run() { act.closeSettingsModal(); }
        }));
        addVSpace(act, pal, card, 8);
        card.addView(makeThinDivider(act, pal));
        addVSpace(act, pal, card, 8);

        final MaxHeightScrollView sv = new MaxHeightScrollView(act, pal.dp(Math.max(140, Math.min(540, act.layout.heightDp - 230))));
        sv.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        ));
        act.activeSettingsScroll = sv;

        LinearLayout body = new LinearLayout(act);
        body.setOrientation(LinearLayout.VERTICAL);
        act.activeSettingsBody = body;
        populateSettingsBody(act, body, sv);

        sv.addView(body);
        if (act.settingsScrollY > 0) {
            restoreScrollBeforeDraw(sv, act.settingsScrollY);
        }
        card.addView(sv);

        addVSpace(act, pal, card, 8);
        card.addView(makeThinDivider(act, pal));
        addVSpace(act, pal, card, 10);
        LinearLayout ftrRow = new LinearLayout(act);
        ftrRow.setOrientation(LinearLayout.HORIZONTAL);
        ftrRow.setGravity(Gravity.CENTER_VERTICAL);
        View helpBtn = makeButton(act, pal, ui[NativeBridge.U_HELP_TITLE], VgaIcons.ICON_HELP,
            pal.secBg, pal.secHov, pal.text, pal.cardBorder, 10f, false,
            new View.OnClickListener() {
                @Override public void onClick(View v) {
                    act.showSettingsModal = false;
                    act.showHelpModal = true;
                    act.rebuildModalOverlay();
                }
            });
        View resetBtn = makeButton(act, pal, UiStrings.resetDefaults(act.lang), 0,
            pal.secBg, pal.secHov, pal.coral, pal.cardBorder, 10f, true,
            new View.OnClickListener() {
                @Override public void onClick(View v) { act.resetSettingsToDefaults(); }
            });
        if ((act.layout.modalMaxWidthDp / pal.fontScale) >= 340f) {
            helpBtn.setLayoutParams(new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT));
            resetBtn.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
            ftrRow.addView(helpBtn);
            addHSpace(act, pal, ftrRow, 8);
            ftrRow.addView(resetBtn);
            card.addView(ftrRow);
        } else {
            helpBtn.setLayoutParams(new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
            resetBtn.setLayoutParams(new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
            card.addView(helpBtn);
            addVSpace(act, pal, card, 8);
            card.addView(resetBtn);
        }
        return card;
    }

    static void populateSettingsBody(final MainActivity act, LinearLayout body, final StableScrollView sv) {
        final ThemePalette pal = act.pal;
        final String[] ui = act.ui;

        body.addView(makeText(act, pal, ui[NativeBridge.U_SET_GRP1], 13f, true, pal.mint));
        addVSpace(act, pal, body, 6);
        body.addView(makeText(act, pal, ui[NativeBridge.U_SET_LANG], 12f, true, pal.text));
        addVSpace(act, pal, body, 6);

        int curLangIdx = 0;
        for (int i = 0; i < act.langCodes.length; ++i) {
            if (act.langCodes[i].equals(act.lang)) { curLangIdx = i; break; }
        }
        final int curLangIdxFinal = curLangIdx;
        String curLangName = (curLangIdx < act.langNames.length) ? act.langNames[curLangIdx] : act.lang;
        LinearLayout langDropBtn = new LinearLayout(act);
        langDropBtn.setOrientation(LinearLayout.HORIZONTAL);
        langDropBtn.setGravity(Gravity.CENTER_VERTICAL);
        langDropBtn.setMinimumHeight(pal.dp(44));
        langDropBtn.setPadding(pal.dp(14), pal.dp(10), pal.dp(14), pal.dp(10));
        langDropBtn.setBackground(pal.rippleRoundRect(pal.secBg, pal.cardBorder, 1f, 10f));
        langDropBtn.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        TextView langDropTv = makeSingleLineText(act, pal, curLangName, 13f, true, pal.text);
        langDropTv.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        langDropBtn.addView(langDropTv);
        addHSpace(act, pal, langDropBtn, 8);
        langDropBtn.addView(makeSingleLineText(act, pal, "▾", 14f, true, pal.mint));
        langDropBtn.setOnClickListener(new View.OnClickListener() {
            @Override public void onClick(View v) {
                showStyledDropdown(act, v, act.langNames, curLangIdxFinal, new IntConsumer() {
                    @Override public void accept(int idx) {
                        if (idx >= 0 && idx < act.langCodes.length && !act.langCodes[idx].equals(act.lang)) {
                            act.settingsScrollY = sv.getEffectiveScrollY();
                            act.applyLanguageIndex(idx);
                        }
                    }
                });
            }
        });
        body.addView(langDropBtn);

        addVSpace(act, pal, body, 10);
        body.addView(makeText(act, pal, ui[NativeBridge.U_SET_THEME], 12f, true, pal.text));
        addVSpace(act, pal, body, 6);
        body.addView(makeSegmentedRow(act, pal, act.layout,
            new String[]{ ui[NativeBridge.U_SET_DARK], ui[NativeBridge.U_SET_LIGHT] },
            act.darkTheme ? 0 : 1,
            new IntConsumer() {
                @Override public void accept(int idx) {
                    boolean nextDark = (idx == 0);
                    if (nextDark == act.darkTheme) return;
                    act.settingsScrollY = sv.getEffectiveScrollY();
                    act.darkTheme = nextDark;
                    act.savePrefs();
                    act.rebuildUi();
                }
            }
        ));

        addVSpace(act, pal, body, 10);
        body.addView(makeText(act, pal, ui[NativeBridge.U_SET_EXPL], 12f, true, pal.text));
        addVSpace(act, pal, body, 6);
        final String[] eVals = { "beginner", "combined", "expert" };
        int eSel = "combined".equals(act.explMode) ? 1 : ("expert".equals(act.explMode) ? 2 : 0);
        body.addView(makeSegmentedRow(act, pal, act.layout,
            new String[]{ ui[NativeBridge.U_EXPL_BEG], ui[NativeBridge.U_EXPL_COMB], ui[NativeBridge.U_EXPL_EXP] },
            eSel,
            new IntConsumer() {
                @Override public void accept(int idx) {
                    if (eVals[idx].equals(act.explMode)) return;
                    act.explMode = eVals[idx];
                    act.savePrefs();
                    act.reformatCurrentResult();
                    act.refreshSettingsBodyInPlace(true);
                }
            }
        ));

        addVSpace(act, pal, body, 10);
        body.addView(makeText(act, pal, UiStrings.voiceIdentityTitle(act.lang), 12f, true, pal.text));
        addVSpace(act, pal, body, 6);
        final String[] idVals = { "female", "male", "nonbinary" };
        int idSel = "female".equals(act.identity) ? 0
            : ("male".equals(act.identity) ? 1 : ("nonbinary".equals(act.identity) ? 2 : -1));
        body.addView(makeSegmentedRow(act, pal, act.layout,
            new String[]{
                UiStrings.identityFemaleShort(act.lang),
                UiStrings.identityMaleShort(act.lang),
                UiStrings.identityNonbinaryShort(act.lang)
            },
            idSel,
            new IntConsumer() {
                @Override public void accept(int idx) {
                    if (idVals[idx].equals(act.identity) && act.identityConfirmed) return;
                    act.identity = idVals[idx];
                    act.identityConfirmed = true;
                    act.activeLiveDrill = null;
                    act.savePrefs();
                    act.reformatCurrentResult();
                    act.refreshSettingsBodyInPlace(true);
                }
            }
        ));

        addDivider(act, pal, body, 12);

        body.addView(makeText(act, pal, ui[NativeBridge.U_SET_GRP2], 13f, true, pal.mint));
        addVSpace(act, pal, body, 6);
        body.addView(makeText(act, pal, ui[NativeBridge.U_SET_MIC], 12f, true, pal.text));
        addVSpace(act, pal, body, 6);
        body.addView(makeSegmentedRow(act, pal, act.layout,
            new String[]{ UiStrings.micModeFilter(act.lang), UiStrings.micModeRaw(act.lang) },
            act.micMode,
            new IntConsumer() {
                @Override public void accept(int idx) {
                    if (idx == act.micMode) return;
                    act.micMode = idx;
                    act.savePrefs();
                    if (act.screenMode == MainActivity.ScreenMode.LIVE) act.pendingContentRefreshOnModalClose = true;
                    act.refreshSettingsBodyInPlace(false);
                }
            }
        ));
        addVSpace(act, pal, body, 4);
        body.addView(makeText(act, pal,
            act.micMode == 1 ? UiStrings.micModeHintRaw(act.lang) : UiStrings.micModeHintFilter(act.lang),
            11f, false, pal.muted));

        addVSpace(act, pal, body, 10);
        LinearLayout boostRow = new LinearLayout(act);
        boostRow.setOrientation(LinearLayout.HORIZONTAL);
        boostRow.setGravity(Gravity.CENTER_VERTICAL);
        TextView bLbl = makeText(act, pal, ui[NativeBridge.U_SET_BOOST], 12.5f, true, pal.text);
        bLbl.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        boostRow.addView(bLbl);
        boostRow.addView(makeButton(act, pal,
            act.autoBoost ? UiStrings.onWord(act.lang) : UiStrings.offWord(act.lang), 0,
            act.autoBoost ? pal.primaryBg : pal.secBg, pal.secHov,
            act.autoBoost ? Color.WHITE : pal.text, act.autoBoost ? 0 : pal.cardBorder, 16f, true,
            new View.OnClickListener() {
                @Override public void onClick(View v) {
                    act.autoBoost = !act.autoBoost;
                    act.savePrefs();
                    act.updatePlaybackUiInPlace();
                    act.refreshSettingsBodyInPlace(false);
                    act.refreshCachedPlaybackPcmAsync(true);
                }
            }));
        body.addView(boostRow);
        addVSpace(act, pal, body, 3);
        body.addView(makeText(act, pal, UiStrings.boostHint(act.lang), 11f, false, pal.muted));

        addDivider(act, pal, body, 12);

        body.addView(makeText(act, pal, ui[NativeBridge.U_SET_GRP3], 13f, true, pal.mint));
        addVSpace(act, pal, body, 6);
        body.addView(makeText(act, pal, ui[NativeBridge.U_SET_AUTO], 12f, true, pal.text));
        addVSpace(act, pal, body, 6);
        final int[] aVals = { 0, 10, 15, 30, 60 };
        int aSel = 0;
        for (int i = 0; i < aVals.length; ++i) if (act.autoStopSec == aVals[i]) aSel = i;
        body.addView(makeSegmentedRow(act, pal, act.layout,
            new String[]{ ui[NativeBridge.U_MANUAL], "10s", "15s", "30s", "60s" },
            aSel,
            new IntConsumer() {
                @Override public void accept(int idx) {
                    if (aVals[idx] == act.autoStopSec) return;
                    act.autoStopSec = aVals[idx];
                    act.savePrefs();
                    if (act.screenMode == MainActivity.ScreenMode.LIVE) act.pendingContentRefreshOnModalClose = true;
                    act.refreshSettingsBodyInPlace(false);
                }
            }
        ));

        addVSpace(act, pal, body, 10);
        body.addView(makeText(act, pal, ui[NativeBridge.U_SET_GATE], 12f, true, pal.text));
        body.addView(makeText(act, pal, ui[NativeBridge.U_SET_GATE_SUB], 11f, false, pal.muted));
        addVSpace(act, pal, body, 6);
        final int[] gKeys = { NativeBridge.U_GATE_0, NativeBridge.U_GATE_1, NativeBridge.U_GATE_2 };
        for (int i = 0; i < 3; ++i) {
            final int gi = i;
            boolean sel = (act.gateIdx == i);
            LinearLayout cardOpt = new LinearLayout(act);
            cardOpt.setOrientation(LinearLayout.HORIZONTAL);
            cardOpt.setGravity(Gravity.CENTER_VERTICAL);
            cardOpt.setMinimumHeight(pal.dp(44));
            cardOpt.setPadding(pal.dp(12), pal.dp(10), pal.dp(12), pal.dp(10));
            cardOpt.setBackground(pal.rippleRoundRect(
                sel ? pal.maleBg : pal.secBg,
                sel ? pal.primaryBg : pal.cardBorder,
                1f, 10f
            ));
            cardOpt.addView(makeSingleLineText(act, pal, sel ? "◉" : "○", 14f, true, sel ? pal.primaryBg : pal.muted));
            addHSpace(act, pal, cardOpt, 8);
            TextView lblTv = makeText(act, pal, ui[gKeys[i]], 12.5f, sel, sel ? pal.text : pal.muted);
            lblTv.setGravity(Gravity.START);
            lblTv.setLayoutParams(new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
            cardOpt.addView(lblTv);
            cardOpt.setOnClickListener(new View.OnClickListener() {
                @Override public void onClick(View v) {
                    if (act.gateIdx != gi && act.screenMode != MainActivity.ScreenMode.ANALYZING) {
                        final int prevGate = act.gateIdx;
                        act.gateIdx = gi;
                        act.savePrefs();
                        if (act.screenMode != MainActivity.ScreenMode.LIVE && !act.recorder.isRecording()
                                && NativeBridge.nativeHasResult() && NativeBridge.nativeHasAudio()) {
                            act.pendingContentRefreshOnModalClose = false;
                            act.showSettingsModal = false;
                            act.rebuildModalOverlay();
                            act.reanalyzeWithNewGate(prevGate);
                        } else {
                            act.refreshSettingsBodyInPlace(false);
                        }
                    }
                }
            });
            cardOpt.setLayoutParams(new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
            body.addView(cardOpt);
            if (i < 2) addVSpace(act, pal, body, 6);
        }
    }

    static View buildHelpModal(final MainActivity act) {
        final ThemePalette pal = act.pal;
        final String[] ui = act.ui;
        LinearLayout card = makeRadianceCard(act, pal, 18f, pal.cardBg, pal.cardBorder, 16, 0.95f);
        card.addView(makeModalHeader(act, pal, act.lang, ui[NativeBridge.U_HELP_TITLE], new Runnable() {
            @Override public void run() { act.showHelpModal = false; act.rebuildModalOverlay(); }
        }));
        addVSpace(act, pal, card, 8);
        card.addView(makeThinDivider(act, pal));
        addVSpace(act, pal, card, 10);

        ScrollView sv = new MaxHeightScrollView(act, pal.dp(Math.max(140, Math.min(500, act.layout.heightDp - 190))));
        sv.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        ));
        LinearLayout body = new LinearLayout(act);
        body.setOrientation(LinearLayout.VERTICAL);
        body.setGravity(Gravity.CENTER_HORIZONTAL);

        body.addView(makeIconView(act, VgaIcons.ICON_BRAND, pal.dp(54), 0, 0));
        addVSpace(act, pal, body, 8);
        TextView appT = makeText(act, pal, ui[NativeBridge.U_APP_TITLE], 16f, true, pal.text);
        appT.setGravity(Gravity.CENTER);
        body.addView(appT);
        addVSpace(act, pal, body, 4);
        TextView authT = makeText(act, pal, ui[NativeBridge.U_AUTHOR_BADGE], 12f, true, pal.mint);
        authT.setGravity(Gravity.CENTER);
        body.addView(authT);
        addVSpace(act, pal, body, 12);

        LinearLayout info = makeCard(act, pal, 12f, pal.chartBg, pal.cardBorder, 12);
        info.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        addKeyValRow(act, pal, info, ui[NativeBridge.U_HELP_APP_K], ui[NativeBridge.U_APP_TITLE]);
        addKeyValRow(act, pal, info, ui[NativeBridge.U_HELP_VER_K], NativeBridge.nativeGetVersion());
        addKeyValRow(act, pal, info, ui[NativeBridge.U_HELP_AUTH_K], "N3K0CH1");
        addKeyValRow(act, pal, info, ui[NativeBridge.U_HELP_ENG_K], ui[NativeBridge.U_HELP_ENG_V]);
        body.addView(info);
        addVSpace(act, pal, body, 12);

        LinearLayout guide = makeCard(act, pal, 12f, pal.sumBg, pal.sumBorder, 12);
        guide.setLayoutParams(new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        guide.addView(makeText(act, pal, ui[NativeBridge.U_HELP_GUIDE], 13.5f, true, pal.text));
        addVSpace(act, pal, guide, 6);
        final int[] gts = { NativeBridge.U_G1_T, NativeBridge.U_G2_T, NativeBridge.U_G3_T };
        final int[] gss = { NativeBridge.U_G1_S, NativeBridge.U_G2_S, NativeBridge.U_G3_S };
        for (int i = 0; i < 3; ++i) {
            guide.addView(makeText(act, pal, ui[gts[i]], 12.5f, true, pal.mint));
            String gSub = (i == 0) ? UiStrings.guideStep1Sub(act.lang) : ui[gss[i]];
            guide.addView(makeText(act, pal, gSub, 12f, false, pal.muted));
            if (i < 2) addVSpace(act, pal, guide, 6);
        }
        body.addView(guide);

        sv.addView(body);
        card.addView(sv);
        return card;
    }
}
