package com.n3k0ch1.vga;

import android.Manifest;
import android.app.Activity;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.content.res.Configuration;
import android.graphics.Color;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.util.DisplayMetrics;
import android.view.Choreographer;
import android.view.View;
import android.view.ViewGroup;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.PopupWindow;
import android.widget.TextView;
import android.widget.Toast;

import org.json.JSONObject;

import java.text.SimpleDateFormat;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Date;
import java.util.List;
import java.util.Locale;
import java.util.concurrent.atomic.AtomicInteger;

public class MainActivity extends Activity {
    private static final String PREFS = "vga_android_prefs";
    private static final int REQ_OPEN_AUDIO = 1001;
    private static final int REQ_PERM_MIC = 1002;
    static final int MAX_SESSION_TAKES = 5;

    enum ScreenMode { WELCOME, LIVE, ANALYZING, RESULT }

    static final class SessionTake {
        int nativeTakeId;
        AnalysisResult result;
        boolean isLatestNativeAudio;

        SessionTake(int nativeTakeId, AnalysisResult result, boolean isLatestNativeAudio) {
            this.nativeTakeId = nativeTakeId;
            this.result = result;
            this.isLatestNativeAudio = isLatestNativeAudio;
        }
    }

    private SharedPreferences prefs;
    String[] langCodes = new String[]{ "en" };
    String[] langNames = new String[]{ "English" };
    String[] ui = new String[NativeBridge.U_KEY_COUNT];
    String[] passages = new String[8];

    // Persisted settings
    String lang = "en";
    boolean darkTheme = true;
    String explMode = "beginner";
    String identity = "";
    int gateIdx = 1;
    int autoStopSec = 0;
    boolean autoBoost = true;
    int micMode = 0;

    // Runtime UI & analysis state
    ScreenMode screenMode = ScreenMode.WELCOME;
    int currentTab = 0;
    int promptIdx = 3;
    boolean showExportSheet = false;
    boolean showSettingsModal = false;
    boolean showHelpModal = false;
    boolean showOnboardingModal = false;
    boolean identityConfirmed = false;
    boolean copiedBanner = false;
    AnalysisResult.CoachItem activeLiveDrill = null;

    AnalysisResult currentResult = null;
    final List<SessionTake> sessionTakes = new ArrayList<>();
    int activeTakeIdx = -1;
    private short[] latestNativePlayPcm = null;
    private int latestNativePlaySr = 44100;
    private boolean latestNativePlayBoost = true;

    String analyzingLabel = "";
    ExportController.ExportJob pendingExportJob = null;
    boolean safPickerOpen = false;
    long lastExportLaunchMs = 0L;
    private static final AtomicInteger ANALYSIS_SEQ = new AtomicInteger(0);
    private int ownAnalysisSeq = 0;
    private final AtomicInteger liveSessionSeq = new AtomicInteger(0);
    private final AtomicInteger boostFetchSeq = new AtomicInteger(0);
    private final AtomicInteger playFetchSeq = new AtomicInteger(0);
    private final AtomicInteger playUiSeq = new AtomicInteger(0);
    private boolean activityStarted = false;
    volatile boolean exportBusy = false;

    // Live audio & playback engines
    final AudioEngine.LiveRecorder recorder = new AudioEngine.LiveRecorder();
    final AudioEngine.AudioPlayer player = new AudioEngine.AudioPlayer();
    boolean isPlaying = false;
    short[] cachedPlayPcm = null;
    int cachedPlaySr = 44100;
    double lastPausedSec = 0.0;
    private long lastDragSeekMs = 0L;
    private boolean choreoActive = false;
    PopupWindow activeDropdownPopup = null;
    private double lastLiveVoicedS = 0.0;
    private int pendingRevertGateIdx = -1;

    // Live UI handles updated without full rebuild
    TextView liveFemaleTv, liveMaleTv, liveMetaTv, liveStatusTv, livePromptBodyTv, liveLevelStateTv;
    TextView livePitchPillTv, liveVtlPillTv;
    ChartViews.GaugeBarView liveGaugeBar;
    LiveTransportViews.MicLevelBarView liveLevelBar;
    LiveTransportViews.LiveChartsView liveChartsView;
    View liveRecDot;
    final View[] livePromptChips = new View[4];
    final TextView[] livePromptChipTvs = new TextView[4];

    // Playback / Copy / Scroll handles updated in-place
    View playToggleBtn;
    ImageView playToggleIcon;
    TextView playToggleLabel, playbackTimeTv;
    View stripPlayBtn, stripBoostBtn;
    ImageView stripPlayIcon;
    TextView stripBoostTv;
    LiveTransportViews.TransportScrubberView transportScrubberView;
    ChartViews.PitchTimelineView activePitchTimelineView;
    View copyBtn;
    ImageView copyBtnIcon;
    TextView copyBtnLabel;

    UiWidgets.StableScrollView activeMainScroll;
    ScreenMode activeScrollMode;
    int activeScrollTab = -1;
    LinearLayout activeScrollCol;
    final int[] tabScrollY = new int[]{ 0, 0, 0, 0, 0 };
    int liveScrollY = 0;
    UiWidgets.StableScrollView activeSettingsScroll;
    LinearLayout activeSettingsBody;
    int settingsScrollY = 0;
    boolean pendingContentRefreshOnModalClose = false;
    private Boolean lastAppliedDarkBars = null;
    private int lastAppliedStatusCol = 0;
    private int lastAppliedNavCol = 0;

    // Root containers (content layer + independent modal overlay layer)
    private FrameLayout rootOverlayFrame;
    private FrameLayout contentHost;
    private FrameLayout modalHost;
    ThemePalette pal;
    LayoutClassifier layout;
    int insetLeft, insetTop, insetRight, insetBottom;

    private long lastChoreoSyncNs = 0L;
    private final Choreographer.FrameCallback playbackFrameCallback = new Choreographer.FrameCallback() {
        @Override
        public void doFrame(long frameTimeNanos) {
            if (!isPlaying || !player.isPlaying()) {
                choreoActive = false;
                return;
            }
            if (frameTimeNanos - lastChoreoSyncNs >= 30_000_000L) {
                lastChoreoSyncNs = frameTimeNanos;
                syncPlayheadWidgets();
            }
            Choreographer.getInstance().postFrameCallback(this);
        }
    };

    private boolean liveMeterTickerActive = false;
    private final Runnable liveMeterRunnable = new Runnable() {
        @Override
        public void run() {
            if (!liveMeterTickerActive || screenMode != ScreenMode.LIVE || !recorder.isRecording()) {
                liveMeterTickerActive = false;
                return;
            }
            float fRms = recorder.getFastRms();
            float fPk = recorder.getFastPeak();
            if (liveLevelBar != null) {
                liveLevelBar.setLevel(fRms, fPk, true);
            }
            if (liveLevelStateTv != null && pal != null) {
                updateMicLevelLabel(fRms, fPk);
            }
            if (rootOverlayFrame != null) {
                rootOverlayFrame.postDelayed(this, 45L);
            } else {
                liveMeterTickerActive = false;
            }
        }
    };

    static double gateMultiplier(int idx) {
        if (idx == 0) return 0.70;
        if (idx == 2) return 1.45;
        return 1.00;
    }

    private int startOwnAnalysisSeq() {
        int seq = ANALYSIS_SEQ.incrementAndGet();
        ownAnalysisSeq = seq;
        NativeBridge.nativeSetExpectedSeq(seq);
        return seq;
    }

    private void cancelOwnAnalysisIfActive() {
        int mySeq = ownAnalysisSeq;
        ownAnalysisSeq = 0;
        if (mySeq > 0 && ANALYSIS_SEQ.compareAndSet(mySeq, mySeq + 1)) {
            NativeBridge.nativeSetExpectedSeq(mySeq + 1);
        }
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        prefs = getSharedPreferences(PREFS, MODE_PRIVATE);

        try {
            langCodes = NativeBridge.nativeGetLangCodes();
            langNames = NativeBridge.nativeGetLangNames();
        } catch (Throwable t) {
            Toast.makeText(this, "Native engine load error: " + t.getMessage(), Toast.LENGTH_LONG).show();
            finish();
            return;
        }

        loadPrefs();
        if (savedInstanceState != null) {
            currentTab = Math.max(0, Math.min(4, savedInstanceState.getInt("current_tab", 0)));
            promptIdx = Math.max(0, Math.min(3, savedInstanceState.getInt("prompt_idx", 3)));
            int[] savedTabs = savedInstanceState.getIntArray("tab_scroll_y");
            if (savedTabs != null && savedTabs.length == tabScrollY.length) {
                System.arraycopy(savedTabs, 0, tabScrollY, 0, tabScrollY.length);
            }
            liveScrollY = Math.max(0, savedInstanceState.getInt("live_scroll_y", 0));
            lastPausedSec = Math.max(0.0, savedInstanceState.getDouble("last_paused_sec", 0.0));
            showSettingsModal = savedInstanceState.getBoolean("show_settings", false);
            showHelpModal = savedInstanceState.getBoolean("show_help", false);
            showExportSheet = savedInstanceState.getBoolean("show_export", false);
        }
        if (!identityConfirmed) {
            showOnboardingModal = true;
        }
        reloadLocalizedStrings();
        if (currentResult == null && NativeBridge.nativeHasResult()) {
            reformatCurrentResult();
            refreshCachedPlaybackPcmAsync(false);
            if (currentResult != null) {
                screenMode = ScreenMode.RESULT;
            }
        }
        // After process death, prevent opening an empty Export sheet if native result/audio was cleared
        if (currentResult == null && !NativeBridge.nativeHasAudio()) {
            showExportSheet = false;
        }

        if (Build.VERSION.SDK_INT >= 30) {
            setDecorFitsSystemWindowsCompat(getWindow());
        }
        if (Build.VERSION.SDK_INT >= 28) {
            WindowManager.LayoutParams lp = getWindow().getAttributes();
            lp.layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
            getWindow().setAttributes(lp);
        }

        rootOverlayFrame = new FrameLayout(this);
        rootOverlayFrame.setFitsSystemWindows(false);
        contentHost = new FrameLayout(this);
        contentHost.setLayoutParams(new FrameLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT
        ));
        modalHost = new FrameLayout(this);
        modalHost.setLayoutParams(new FrameLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT
        ));
        rootOverlayFrame.addView(contentHost);
        rootOverlayFrame.addView(modalHost);

        rootOverlayFrame.setOnApplyWindowInsetsListener(new View.OnApplyWindowInsetsListener() {
            @SuppressWarnings("deprecation")
            @Override
            public WindowInsets onApplyWindowInsets(View v, WindowInsets insets) {
                int nl, nt, nr, nb;
                if (Build.VERSION.SDK_INT >= 30) {
                    android.graphics.Insets ins = insets.getInsets(
                        WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout()
                    );
                    nl = ins.left;
                    nt = ins.top;
                    nr = ins.right;
                    nb = ins.bottom;
                } else {
                    nl = insets.getSystemWindowInsetLeft();
                    nt = insets.getSystemWindowInsetTop();
                    nr = insets.getSystemWindowInsetRight();
                    nb = insets.getSystemWindowInsetBottom();
                }
                if (nl != insetLeft || nt != insetTop || nr != insetRight || nb != insetBottom) {
                    insetLeft = nl;
                    insetTop = nt;
                    insetRight = nr;
                    insetBottom = nb;
                    rebuildUi();
                }
                return insets;
            }
        });

        setContentView(rootOverlayFrame);
        rebuildUi();
        if (savedInstanceState == null) {
            handleIncomingIntent(getIntent());
        }
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        setIntent(intent);
        handleIncomingIntent(intent);
    }

    @Override
    protected void onSaveInstanceState(Bundle outState) {
        preserveScrollAcrossRebuild();
        outState.putInt("current_tab", currentTab);
        outState.putInt("prompt_idx", promptIdx);
        outState.putIntArray("tab_scroll_y", tabScrollY);
        outState.putInt("live_scroll_y", liveScrollY);
        outState.putDouble("last_paused_sec", isPlaying ? player.getCurrentPositionSec() : lastPausedSec);
        outState.putBoolean("show_settings", showSettingsModal);
        outState.putBoolean("show_help", showHelpModal);
        outState.putBoolean("show_export", showExportSheet && !exportBusy);
        super.onSaveInstanceState(outState);
    }

    @Override
    public void onConfigurationChanged(Configuration newConfig) {
        super.onConfigurationChanged(newConfig);
        lastAppliedDarkBars = null;
        rebuildUi();
    }

    @Override
    protected void onStart() {
        super.onStart();
        activityStarted = true;
    }

    @Override
    protected void onPause() {
        super.onPause();
        dismissDropdownPopup();
    }

    @Override
    protected void onStop() {
        super.onStop();
        activityStarted = false;
        playFetchSeq.incrementAndGet();
        playUiSeq.incrementAndGet();
        dismissDropdownPopup();
        stopLiveMeterTicker();
        if (isPlaying || player.isPlaying()) {
            pauseOrStopPlayback(false);
            updatePlaybackUiInPlace();
            syncPlayheadWidgets();
        }
        if (recorder.isRecording() && !isChangingConfigurations()) {
            if (!isFinishing() && lastLiveVoicedS >= 1.0) {
                stopLiveRecordingAndAnalyze();
            } else {
                discardLiveRecordingAndExit();
            }
        }
    }

    @Override
    protected void onDestroy() {
        activityStarted = false;
        cancelOwnAnalysisIfActive();
        boostFetchSeq.incrementAndGet();
        playFetchSeq.incrementAndGet();
        playUiSeq.incrementAndGet();
        dismissDropdownPopup();
        stopLiveMeterTicker();
        stopPlaybackTicker();
        recorder.stopAndDiscard();
        player.stop();
        super.onDestroy();
    }

    @SuppressWarnings("deprecation")
    private static void setDecorFitsSystemWindowsCompat(Window w) {
        if (w != null && Build.VERSION.SDK_INT >= 30) {
            w.setDecorFitsSystemWindows(false);
        }
    }

    @SuppressWarnings("deprecation")
    @Override
    public void onBackPressed() {
        if (activeDropdownPopup != null && activeDropdownPopup.isShowing()) {
            dismissDropdownPopup();
            return;
        }
        if (showExportSheet) { if (!exportBusy) { showExportSheet = false; rebuildModalOverlay(); } return; }
        if (showOnboardingModal) {
            if (identityConfirmed) {
                showOnboardingModal = false;
                rebuildModalOverlay();
            } else {
                finish();
            }
            return;
        }
        if (showSettingsModal) { closeSettingsModal(); return; }
        if (showHelpModal) { closeHelpModal(); return; }
        if (screenMode == ScreenMode.ANALYZING) {
            cancelOwnAnalysisIfActive();
            if (pendingRevertGateIdx >= 0 && pendingRevertGateIdx <= 2) {
                gateIdx = pendingRevertGateIdx;
                pendingRevertGateIdx = -1;
                savePrefs();
            }
            screenMode = (currentResult != null) ? ScreenMode.RESULT : ScreenMode.WELCOME;
            rebuildContent();
            return;
        }
        if (screenMode == ScreenMode.LIVE) {
            if (recorder.isRecording()) {
                if (lastLiveVoicedS >= 1.0) {
                    stopLiveRecordingAndAnalyze();
                } else {
                    discardLiveRecordingAndExit();
                }
            } else {
                screenMode = (currentResult != null) ? ScreenMode.RESULT : ScreenMode.WELCOME;
                rebuildContent();
            }
            return;
        }
        super.onBackPressed();
    }

    private void loadPrefs() {
        String sysLang = UiStrings.normalizeLang(Locale.getDefault().toString());
        String chosenDefault = "en";
        for (String c : langCodes) {
            if (c.equals(sysLang)) { chosenDefault = c; break; }
        }
        String rawSaved = prefs.getString("lang", chosenDefault);
        String savedLang = UiStrings.normalizeLang(rawSaved);
        lang = chosenDefault;
        for (String c : langCodes) {
            if (c.equals(savedLang)) { lang = savedLang; break; }
        }
        darkTheme = prefs.getBoolean("dark", true);
        String savedExpl = prefs.getString("expl", "beginner");
        explMode = ("beginner".equals(savedExpl) || "combined".equals(savedExpl) || "expert".equals(savedExpl))
            ? savedExpl : "beginner";
        String savedId = prefs.getString("identity", "");
        identity = ("female".equals(savedId) || "male".equals(savedId) || "nonbinary".equals(savedId))
            ? savedId : "";
        identityConfirmed = prefs.contains("identity_confirmed")
            ? prefs.getBoolean("identity_confirmed", false)
            : !identity.isEmpty();
        int savedGate = prefs.getInt("gate_idx", 1);
        gateIdx = (savedGate >= 0 && savedGate <= 2) ? savedGate : 1;
        int savedAuto = prefs.getInt("auto_stop", 0);
        autoStopSec = (savedAuto == 0 || savedAuto == 10 || savedAuto == 15 || savedAuto == 30 || savedAuto == 60)
            ? savedAuto : 0;
        autoBoost = prefs.getBoolean("auto_boost", true);
        int savedMic = prefs.getInt("mic_mode", 0);
        micMode = (savedMic == 0 || savedMic == 1) ? savedMic : 0;
    }

    void savePrefs() {
        prefs.edit()
            .putString("lang", lang)
            .putBoolean("dark", darkTheme)
            .putString("expl", explMode)
            .putString("identity", identity)
            .putBoolean("identity_confirmed", identityConfirmed)
            .putInt("gate_idx", gateIdx)
            .putInt("auto_stop", autoStopSec)
            .putBoolean("auto_boost", autoBoost)
            .putInt("mic_mode", micMode)
            .apply();
    }

    void reloadLocalizedStrings() {
        ui = NativeBridge.nativeGetUiStrings(lang);
        passages = NativeBridge.nativeGetPassages(lang);
    }

    void applyLanguageIndex(int idx) {
        if (idx >= 0 && idx < langCodes.length && !langCodes[idx].equals(lang)) {
            lang = langCodes[idx];
            savePrefs();
            reloadLocalizedStrings();
            reformatCurrentResult();
            rebuildUi();
        }
    }

    @SuppressWarnings("deprecation")
    private void updateWindowSystemBars() {
        Window w = getWindow();
        if (w == null || pal == null || layout == null) return;
        int statusCol = pal.headerBg;
        int navCol = (layout.useBottomNav && screenMode == ScreenMode.RESULT) ? pal.headerBg : pal.winBg;
        boolean themeSame = (lastAppliedDarkBars != null && lastAppliedDarkBars.booleanValue() == darkTheme);
        if (themeSame && statusCol == lastAppliedStatusCol && navCol == lastAppliedNavCol) {
            return;
        }
        lastAppliedDarkBars = Boolean.valueOf(darkTheme);
        lastAppliedStatusCol = statusCol;
        lastAppliedNavCol = navCol;

        w.addFlags(WindowManager.LayoutParams.FLAG_DRAWS_SYSTEM_BAR_BACKGROUNDS);
        w.setStatusBarColor(statusCol);
        w.setNavigationBarColor(navCol);

        if (Build.VERSION.SDK_INT >= 30) {
            WindowInsetsController wic = w.getInsetsController();
            if (wic != null) {
                int mask = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
                    | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
                wic.setSystemBarsAppearance(!darkTheme ? mask : 0, mask);
            }
        } else {
            @SuppressWarnings("deprecation")
            View decor = w.getDecorView();
            @SuppressWarnings("deprecation")
            int flags = decor.getSystemUiVisibility();
            int mask = View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR;
            if (Build.VERSION.SDK_INT >= 26) {
                mask |= View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR;
            }
            if (!darkTheme) {
                flags |= mask;
            } else {
                flags &= ~mask;
            }
            decor.setSystemUiVisibility(flags);
        }
    }

    private void computeMetricsAndClassifier() {
        DisplayMetrics dm = getResources().getDisplayMetrics();
        float d = dm.density > 0 ? dm.density : 1f;
        int wPx = dm.widthPixels;
        int hPx = dm.heightPixels;
        if (Build.VERSION.SDK_INT >= 30 && getWindowManager() != null) {
            android.graphics.Rect wb = getWindowManager().getCurrentWindowMetrics().getBounds();
            if (wb.width() > 0 && wb.height() > 0) {
                wPx = wb.width();
                hPx = wb.height();
            }
        }
        int availW = Math.max(240, Math.round((wPx - insetLeft - insetRight) / d));
        int availH = Math.max(240, Math.round((hPx - insetTop - insetBottom) / d));
        pal = new ThemePalette(this, darkTheme);
        layout = LayoutClassifier.classify(availW, availH);
        updateWindowSystemBars();
    }

    private void startLiveMeterTicker() {
        if (!liveMeterTickerActive && rootOverlayFrame != null) {
            liveMeterTickerActive = true;
            rootOverlayFrame.removeCallbacks(liveMeterRunnable);
            rootOverlayFrame.post(liveMeterRunnable);
        }
    }

    private void stopLiveMeterTicker() {
        liveMeterTickerActive = false;
        if (rootOverlayFrame != null) {
            rootOverlayFrame.removeCallbacks(liveMeterRunnable);
        }
    }

    private void updateMicLevelLabel(double rms, double peak) {
        if (liveLevelStateTv == null || pal == null) return;
        float norm = Math.max((float) Math.sqrt(Math.max(0.0, rms) * 14.5), (float) (peak * 0.92));
        double dbfs = (rms > 1e-5) ? (20.0 * Math.log10(rms)) : -60.0;
        if (dbfs < -60.0) dbfs = -60.0;
        if (dbfs > 0.0) dbfs = 0.0;
        String dbStr = String.format(Locale.US, " · %.0f dB", dbfs);
        if (peak >= 0.94 || norm >= 0.85f) {
            liveLevelStateTv.setText(UiStrings.micLoud(lang) + dbStr);
            liveLevelStateTv.setTextColor(pal.coral);
        } else if (norm < 0.14f) {
            liveLevelStateTv.setText(UiStrings.micQuiet(lang) + dbStr);
            liveLevelStateTv.setTextColor(pal.overlap);
        } else {
            liveLevelStateTv.setText(UiStrings.micGood(lang) + dbStr);
            liveLevelStateTv.setTextColor(pal.mint);
        }
    }

    // -----------------------------------------------------------------------
    // File / Intent / Recording / Analysis / Playback Workflows
    // -----------------------------------------------------------------------
    private void handleIncomingIntent(Intent intent) {
        if (intent == null) return;
        if ((intent.getFlags() & Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY) != 0) return;
        String act = intent.getAction();
        Uri target = null;
        if (Intent.ACTION_VIEW.equals(act)) {
            try {
                target = intent.getData();
                if (target == null && intent.getClipData() != null && intent.getClipData().getItemCount() > 0) {
                    target = intent.getClipData().getItemAt(0).getUri();
                }
            } catch (Throwable ignored) {
                target = null;
            }
        } else if (Intent.ACTION_SEND.equals(act)) {
            try {
                if (Build.VERSION.SDK_INT >= 33) {
                    target = intent.getParcelableExtra(Intent.EXTRA_STREAM, Uri.class);
                } else {
                    @SuppressWarnings("deprecation")
                    Object extraObj = intent.getParcelableExtra(Intent.EXTRA_STREAM);
                    target = (extraObj instanceof Uri) ? (Uri) extraObj : null;
                }
                if (target == null && intent.getClipData() != null && intent.getClipData().getItemCount() > 0) {
                    target = intent.getClipData().getItemAt(0).getUri();
                }
            } catch (Throwable ignored) {
                target = null;
            }
        }
        if (target != null) {
            intent.setAction(null);
            stopLiveMeterTicker();
            if (identityConfirmed) {
                showOnboardingModal = false;
            }
            showSettingsModal = false;
            showHelpModal = false;
            showExportSheet = false;
            if (activeDropdownPopup != null) {
                try { activeDropdownPopup.dismiss(); } catch (Throwable ignored) {}
                activeDropdownPopup = null;
            }
            pendingRevertGateIdx = -1;
            rebuildModalOverlay();
            loadAndAnalyzeUri(target);
        }
    }

    void openFilePicker() {
        if (screenMode == ScreenMode.ANALYZING) return;
        stopPlayback();
        Intent i = new Intent(Intent.ACTION_OPEN_DOCUMENT);
        i.addCategory(Intent.CATEGORY_OPENABLE);
        i.setType("*/*");
        i.putExtra(Intent.EXTRA_MIME_TYPES, new String[]{
            "audio/*", "video/*", "application/ogg"
        });
        try {
            startActivityForResult(i, REQ_OPEN_AUDIO);
        } catch (Exception e) {
            Toast.makeText(this, UiStrings.errNoPicker(lang), Toast.LENGTH_SHORT).show();
        }
    }

    void enterLiveMode() {
        if (screenMode == ScreenMode.ANALYZING || screenMode == ScreenMode.LIVE) return;
        playFetchSeq.incrementAndGet();
        stopPlayback();
        updatePlaybackUiInPlace();
        if (screenMode != ScreenMode.LIVE) {
            preserveScrollAcrossRebuild();
            activeMainScroll = null;
            activeScrollMode = null;
            activeScrollTab = -1;
            liveScrollY = 0;
        }
        if (checkSelfPermission(Manifest.permission.RECORD_AUDIO) != PackageManager.PERMISSION_GRANTED) {
            requestPermissions(new String[]{ Manifest.permission.RECORD_AUDIO }, REQ_PERM_MIC);
            return;
        }
        screenMode = ScreenMode.LIVE;
        rebuildContent();
    }

    void toggleLiveRecording() {
        if (recorder.isRecording()) {
            stopLiveRecordingAndAnalyze();
        } else {
            if (checkSelfPermission(Manifest.permission.RECORD_AUDIO) != PackageManager.PERMISSION_GRANTED) {
                requestPermissions(new String[]{ Manifest.permission.RECORD_AUDIO }, REQ_PERM_MIC);
                return;
            }
            lastLiveVoicedS = 0.0;
            if (liveChartsView != null) liveChartsView.reset();
            getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
            final int myLiveSession = liveSessionSeq.incrementAndGet();
            boolean ok = recorder.start(micMode, gateMultiplier(gateIdx), autoStopSec, lang, new AudioEngine.LiveRecorder.Callback() {
                @Override
                public void onSnapshot(final double[] snap, final double[] pHist, final int nHist,
                                       final double[] prHist, final int sr) {
                    runOnUiThread(new Runnable() {
                        @Override
                        public void run() {
                            if (isFinishing() || isDestroyed()) return;
                            if (myLiveSession == liveSessionSeq.get()) {
                                updateLiveReadout(snap, pHist, nHist, prHist, sr);
                            }
                        }
                    });
                }

                @Override
                public void onError(final String message) {
                    runOnUiThread(new Runnable() {
                        @Override
                        public void run() {
                            if (isFinishing() || isDestroyed() || myLiveSession != liveSessionSeq.get()) return;
                            liveSessionSeq.incrementAndGet();
                            getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
                            Toast.makeText(MainActivity.this, message, Toast.LENGTH_LONG).show();
                            rebuildContent();
                        }
                    });
                }

                @Override
                public void onAutoStopTriggered() {
                    runOnUiThread(new Runnable() {
                        @Override
                        public void run() {
                            if (isFinishing() || isDestroyed()) return;
                            if (myLiveSession == liveSessionSeq.get() && screenMode == ScreenMode.LIVE) {
                                stopLiveRecordingAndAnalyze();
                            }
                        }
                    });
                }
            });
            if (ok) {
                rebuildContent();
                startLiveMeterTicker();
            } else {
                getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
            }
        }
    }

    private void updateLiveReadout(double[] snap, double[] pHist, int nHist, double[] prHist, int sr) {
        if (screenMode != ScreenMode.LIVE || snap == null || snap.length < 13) return;
        double elapsed = snap[0];
        double voicedS = snap[1];
        double levelRms = snap[2];
        double curF0 = snap[3];
        double medF0 = snap[4];
        double vtlCm = snap[8];
        double pf = snap[10];
        double pm = snap[11];
        lastLiveVoicedS = voicedS;

        if (liveFemaleTv != null) liveFemaleTv.setText(String.format(Locale.US, "%.1f%%", pf));
        if (liveMaleTv != null) liveMaleTv.setText(String.format(Locale.US, "%.1f%%", pm));
        if (livePitchPillTv != null) {
            double showF0 = (curF0 > 0.0) ? curF0 : medF0;
            livePitchPillTv.setText(showF0 > 0.0
                ? String.format(Locale.US, "%s: %.0f Hz", UiStrings.livePitchLabel(lang), showF0)
                : (UiStrings.livePitchLabel(lang) + ": --"));
        }
        if (liveVtlPillTv != null) {
            liveVtlPillTv.setText(vtlCm > 0.0
                ? String.format(Locale.US, "%s: %.2f cm", UiStrings.liveVtlLabel(lang), vtlCm)
                : (UiStrings.liveVtlLabel(lang) + ": --"));
        }
        if (liveGaugeBar != null) liveGaugeBar.update(pf, true);
        if (!liveMeterTickerActive) {
            if (liveLevelBar != null) liveLevelBar.setLevel(levelRms, true);
            updateMicLevelLabel(levelRms, levelRms * 1.414);
        }
        if (liveMetaTv != null) {
            String autoPart = (autoStopSec > 0)
                ? "  ·  " + String.format(Locale.US, ui[NativeBridge.U_AUTOSTOP_FMT], autoStopSec)
                : "";
            liveMetaTv.setText(String.format(Locale.US, "%s %s  ·  %s %.1fs  ·  %d Hz%s",
                ui[NativeBridge.U_ELAPSED_WORD], UiWidgets.fmtMm2SsTenths(elapsed),
                ui[NativeBridge.U_VOICED_WORD], voicedS, sr, autoPart));
        }
        if (liveRecDot != null) {
            liveRecDot.setVisibility(View.VISIBLE);
            liveRecDot.setAlpha(((int) (elapsed * 2.5) % 2 == 0) ? 1.0f : 0.35f);
        }
        if (liveStatusTv != null) {
            if (autoStopSec > 0) {
                double rem = Math.max(0.0, autoStopSec - elapsed);
                liveStatusTv.setText(String.format(Locale.US, "%s  ·  %.1fs %s",
                    ui[NativeBridge.U_LISTENING], rem, UiStrings.leftSuffix(lang)));
            } else {
                liveStatusTv.setText(ui[NativeBridge.U_LISTENING]);
            }
        }
        if (liveChartsView != null) liveChartsView.update(snap, pHist, nHist, prHist, ui);
    }

    void discardLiveRecordingAndReset() {
        liveSessionSeq.incrementAndGet();
        stopLiveMeterTicker();
        recorder.stopAndDiscard();
        getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        lastLiveVoicedS = 0.0;
        if (liveChartsView != null) liveChartsView.reset();
        Toast.makeText(this, UiStrings.discardedToast(lang), Toast.LENGTH_SHORT).show();
        rebuildContent();
    }

    private void discardLiveRecordingAndExit() {
        liveSessionSeq.incrementAndGet();
        stopLiveMeterTicker();
        recorder.stopAndDiscard();
        getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        lastLiveVoicedS = 0.0;
        screenMode = (currentResult != null) ? ScreenMode.RESULT : ScreenMode.WELCOME;
        Toast.makeText(this, UiStrings.discardedToast(lang), Toast.LENGTH_SHORT).show();
        rebuildContent();
    }

    private static boolean jsonHasTopError(String json) {
        if (json == null || json.isEmpty()) return true;
        try {
            JSONObject obj = new JSONObject(json);
            return obj.has("error") && !obj.isNull("error");
        } catch (Exception ignored) {
            return true;
        }
    }

    private static boolean jsonIsCancelled(String json) {
        if (json == null || json.isEmpty()) return false;
        try {
            JSONObject obj = new JSONObject(json);
            return "CANCELLED".equals(obj.optString("error", ""));
        } catch (Exception ignored) {
            return false;
        }
    }

    private static boolean jsonNeedsMediaCodecFallback(String json) {
        if (json == null || json.isEmpty()) return true;
        try {
            JSONObject obj = new JSONObject(json);
            return "UNSUPPORTED_CONTAINER".equals(obj.optString("error", ""))
                || "decode".equals(obj.optString("error_kind", ""));
        } catch (Exception ignored) {
            return false;
        }
    }

    private static String makeErrorJson(String msg) {
        try {
            return new JSONObject().put("error", msg != null ? msg : "Analysis failed.").toString();
        } catch (Exception ignored) {
            return "{\"error\":\"Analysis failed.\"}";
        }
    }

    private void stopLiveRecordingAndAnalyze() {
        liveSessionSeq.incrementAndGet();
        stopLiveMeterTicker();
        getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        final AudioMediaHelper.DecodedPcm rec = recorder.stopAndExtract();
        lastLiveVoicedS = 0.0;
        if (rec.pcm == null || rec.pcm.length < rec.sampleRate / 3) {
            Toast.makeText(this, ui[NativeBridge.U_SHORT_REC], Toast.LENGTH_LONG).show();
            rebuildContent();
            return;
        }
        final int seq = startOwnAnalysisSeq();
        final String fname = "live_recording_" + new SimpleDateFormat("yyyyMMdd_HHmmss", Locale.US).format(new Date()) + ".wav";
        final boolean boostSnap = autoBoost;
        final String langSnap = lang;
        final String explSnap = explMode;
        final String idSnap = identity;
        final double gateSnap = gateMultiplier(gateIdx);
        screenMode = ScreenMode.ANALYZING;
        analyzingLabel = fname;
        rebuildContent();

        new Thread(new Runnable() {
            @Override
            public void run() {
                String json;
                try {
                    json = NativeBridge.nativeAnalyzePcm(
                        seq, rec.pcm, rec.sampleRate, rec.channels, rec.bitRate, rec.totalDurationS,
                        fname, rec.formatName, rec.codecName,
                        gateSnap, langSnap, explSnap, idSnap
                    );
                } catch (Throwable t) {
                    String msg = (t.getMessage() != null && !t.getMessage().isEmpty())
                        ? t.getMessage()
                        : "Live analysis failed.";
                    json = makeErrorJson(msg);
                }
                finishAnalysisOnUi(json, seq, true, null, 44100, -1, false, 0L, langSnap, explSnap, idSnap, boostSnap);
            }
        }, "VgaAnalyzeLive").start();
    }

    private void loadAndAnalyzeUri(final Uri uri) {
        boostFetchSeq.incrementAndGet();
        playFetchSeq.incrementAndGet();
        stopPlayback();
        if (recorder.isRecording()) {
            liveSessionSeq.incrementAndGet();
            recorder.stopAndDiscard();
            getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
            lastLiveVoicedS = 0.0;
        }
        activeLiveDrill = null;
        final int seq = startOwnAnalysisSeq();
        final String quickName = AudioMediaHelper.quickUriLabel(uri);
        final boolean boostSnap = autoBoost;
        final String langSnap = lang;
        final String explSnap = explMode;
        final String idSnap = identity;
        final double gateSnap = gateMultiplier(gateIdx);
        screenMode = ScreenMode.ANALYZING;
        analyzingLabel = quickName;
        rebuildContent();

        new Thread(new Runnable() {
            @Override
            public void run() {
                String json;
                try {
                    final String fname = AudioMediaHelper.resolveDisplayName(MainActivity.this, uri);
                    String ext = "";
                    int dot = fname.lastIndexOf('.');
                    if (dot >= 0 && dot + 1 < fname.length()) ext = fname.substring(dot + 1).toLowerCase(Locale.US);
                    boolean tryNative = AudioMediaHelper.probeNativeContainer(MainActivity.this, uri);
                    if (tryNative) {
                        byte[] raw = null;
                        boolean overLimit = false;
                        try {
                            raw = AudioMediaHelper.readUriBytes(MainActivity.this, uri);
                        } catch (java.io.IOException ioe) {
                            if (ioe.getMessage() != null && ioe.getMessage().contains("80 MB")) {
                                overLimit = true;
                            } else {
                                throw ioe;
                            }
                        }
                        if (overLimit) {
                            AudioMediaHelper.DecodedPcm dec = AudioMediaHelper.decodeWithMediaCodec(MainActivity.this, uri, ext, langSnap);
                            json = NativeBridge.nativeAnalyzePcm(
                                seq, dec.pcm, dec.sampleRate, dec.channels, dec.bitRate, dec.totalDurationS,
                                fname, dec.formatName, dec.codecName,
                                gateSnap, langSnap, explSnap, idSnap
                            );
                        } else {
                            json = NativeBridge.nativeAnalyzeEncodedBytes(
                                seq, raw, fname, gateSnap, langSnap, explSnap, idSnap
                            );
                            if (jsonIsCancelled(json)) {
                                finishAnalysisOnUi(json, seq, true, null, 44100, -1, false, 0L, langSnap, explSnap, idSnap, boostSnap);
                                return;
                            }
                            if (seq == ANALYSIS_SEQ.get() && jsonNeedsMediaCodecFallback(json)) {
                                String prevJson = json;
                                try {
                                    AudioMediaHelper.DecodedPcm dec = AudioMediaHelper.decodeWithMediaCodec(MainActivity.this, uri, ext, langSnap);
                                    json = NativeBridge.nativeAnalyzePcm(
                                        seq, dec.pcm, dec.sampleRate, dec.channels, dec.bitRate, dec.totalDurationS,
                                        fname, dec.formatName, dec.codecName,
                                        gateSnap, langSnap, explSnap, idSnap
                                    );
                                } catch (Throwable fallbackErr) {
                                    if (prevJson != null && jsonHasTopError(prevJson)) {
                                        try {
                                            String prevErr = new JSONObject(prevJson).optString("error", "");
                                            if (!"UNSUPPORTED_CONTAINER".equals(prevErr)) {
                                                json = prevJson;
                                            } else {
                                                throw fallbackErr;
                                            }
                                        } catch (Exception ignoredParse) {
                                            throw fallbackErr;
                                        }
                                    } else {
                                        throw fallbackErr;
                                    }
                                }
                            }
                        }
                    } else {
                        AudioMediaHelper.DecodedPcm dec = AudioMediaHelper.decodeWithMediaCodec(MainActivity.this, uri, ext, langSnap);
                        json = NativeBridge.nativeAnalyzePcm(
                            seq, dec.pcm, dec.sampleRate, dec.channels, dec.bitRate, dec.totalDurationS,
                            fname, dec.formatName, dec.codecName,
                            gateSnap, langSnap, explSnap, idSnap
                        );
                    }
                } catch (Throwable t) {
                    String friendly = AudioMediaHelper.formatUriErrorForUser(t, langSnap);
                    json = makeErrorJson(friendly);
                }
                finishAnalysisOnUi(json, seq, true, null, 44100, -1, false, 0L, langSnap, explSnap, idSnap, boostSnap);
            }
        }, "VgaAnalyzeFile").start();
    }

    boolean isViewingLatestAudioTake() {
        if (sessionTakes.isEmpty() || activeTakeIdx < 0 || activeTakeIdx >= sessionTakes.size()) {
            return true;
        }
        return sessionTakes.get(activeTakeIdx).isLatestNativeAudio;
    }

    void selectSessionTake(int idx) {
        if (idx < 0 || idx >= sessionTakes.size() || idx == activeTakeIdx) return;
        preserveScrollAcrossRebuild();
        stopPlayback();
        activeTakeIdx = idx;
        SessionTake chosen = sessionTakes.get(idx);
        currentResult = chosen.result;
        copiedBanner = false;
        lastPausedSec = 0.0;
        if (chosen.isLatestNativeAudio) {
            if (latestNativePlayPcm != null && latestNativePlayBoost == autoBoost) {
                cachedPlayPcm = latestNativePlayPcm;
                cachedPlaySr = latestNativePlaySr;
            } else {
                cachedPlayPcm = null;
                refreshCachedPlaybackPcmAsync(false);
            }
        } else {
            cachedPlayPcm = null;
        }
        rebuildContent();
    }

    private void finishAnalysisOnUi(final String json, final int seq, final boolean resetTab,
                                    final short[] preloadedPcm, final int preloadedSr,
                                    final int revertGateIdxOnErr, final boolean keepNoiseReduced,
                                    final long keepEpochMs, final String langSnap, final String explSnap,
                                    final String idSnap, final boolean boostSnap) {
        runOnUiThread(new Runnable() {
            @Override
            public void run() {
                if (isFinishing() || isDestroyed()) return;
                if (seq != ANALYSIS_SEQ.get()) {
                    if (seq == ownAnalysisSeq) {
                        ownAnalysisSeq = 0;
                        if (pendingRevertGateIdx >= 0 && pendingRevertGateIdx <= 2) {
                            gateIdx = pendingRevertGateIdx;
                            savePrefs();
                        }
                        pendingRevertGateIdx = -1;
                        if (screenMode == ScreenMode.ANALYZING) {
                            screenMode = (currentResult != null) ? ScreenMode.RESULT : ScreenMode.WELCOME;
                            rebuildContent();
                        }
                    }
                    return;
                }
                if (seq == ownAnalysisSeq) {
                    ownAnalysisSeq = 0;
                }
                if (jsonIsCancelled(json)) {
                    if (pendingRevertGateIdx >= 0 && pendingRevertGateIdx <= 2) {
                        gateIdx = pendingRevertGateIdx;
                        savePrefs();
                    }
                    pendingRevertGateIdx = -1;
                    if (screenMode == ScreenMode.ANALYZING) {
                        screenMode = (currentResult != null) ? ScreenMode.RESULT : ScreenMode.WELCOME;
                        rebuildContent();
                    }
                    return;
                }
                try {
                    AnalysisResult r = AnalysisResult.fromJson(json);
                    if (!NativeBridge.nativeCommitAnalysis(seq)) {
                        return;
                    }
                    if (!resetTab) {
                        if (keepNoiseReduced) r.noiseReduced = true;
                        if (keepEpochMs > 0L) r.analyzedEpochMs = keepEpochMs;
                    }
                    if (resetTab) {
                        for (SessionTake st : sessionTakes) {
                            st.isLatestNativeAudio = false;
                        }
                        if (sessionTakes.size() >= MAX_SESSION_TAKES) {
                            sessionTakes.remove(0);
                        }
                        int tid = NativeBridge.nativeSaveCurrentToTakeSlot(0);
                        sessionTakes.add(new SessionTake(tid, r, true));
                        activeTakeIdx = sessionTakes.size() - 1;
                    } else {
                        int latestIdx = -1;
                        for (int i = sessionTakes.size() - 1; i >= 0; --i) {
                            if (sessionTakes.get(i).isLatestNativeAudio) { latestIdx = i; break; }
                        }
                        if (latestIdx >= 0) {
                            SessionTake st = sessionTakes.get(latestIdx);
                            st.nativeTakeId = NativeBridge.nativeSaveCurrentToTakeSlot(st.nativeTakeId);
                            st.result = r;
                            activeTakeIdx = latestIdx;
                        } else {
                            int tid = NativeBridge.nativeSaveCurrentToTakeSlot(0);
                            sessionTakes.add(new SessionTake(tid, r, true));
                            activeTakeIdx = sessionTakes.size() - 1;
                        }
                    }
                    currentResult = r;
                    if (preloadedPcm != null && preloadedPcm.length > 0) {
                        latestNativePlayPcm = preloadedPcm;
                        latestNativePlaySr = preloadedSr;
                        latestNativePlayBoost = boostSnap;
                        cachedPlayPcm = preloadedPcm;
                        cachedPlaySr = preloadedSr;
                    } else if (resetTab || cachedPlayPcm == null || latestNativePlayBoost != autoBoost) {
                        if (resetTab) {
                            latestNativePlayPcm = null;
                            cachedPlayPcm = null;
                        }
                        refreshCachedPlaybackPcmAsync(false);
                    }
                    if (resetTab) {
                        activeMainScroll = null;
                        activeScrollMode = null;
                        activeScrollTab = -1;
                        currentTab = 0;
                        Arrays.fill(tabScrollY, 0);
                        lastPausedSec = 0.0;
                    } else {
                        double tot = getEffectivePlayTotalSec();
                        if (lastPausedSec >= tot - 0.05) lastPausedSec = 0.0;
                        if (activeLiveDrill != null && activeLiveDrill.key != null) {
                            AnalysisResult.CoachItem updated = null;
                            for (AnalysisResult.CoachItem ci : r.coaching) {
                                if (activeLiveDrill.key.equals(ci.key)) {
                                    updated = ci;
                                    break;
                                }
                            }
                            activeLiveDrill = updated;
                        }
                    }
                    screenMode = ScreenMode.RESULT;
                    pendingRevertGateIdx = -1;
                    copiedBanner = false;
                    if (!lang.equals(langSnap) || !explMode.equals(explSnap) || !identity.equals(idSnap)) {
                        reformatCurrentResult();
                    }
                    if (autoBoost != boostSnap) {
                        refreshCachedPlaybackPcmAsync(false);
                    }
                } catch (Exception e) {
                    pendingRevertGateIdx = -1;
                    if (revertGateIdxOnErr >= 0 && revertGateIdxOnErr <= 2) {
                        gateIdx = revertGateIdxOnErr;
                        savePrefs();
                    }
                    Toast.makeText(MainActivity.this, e.getMessage(), Toast.LENGTH_LONG).show();
                    screenMode = (currentResult != null) ? ScreenMode.RESULT : ScreenMode.WELCOME;
                }
                rebuildContent();
            }
        });
    }

    private void refreshArchivedTakeUiLabelsFallback(AnalysisResult ar) {
        if (ar == null || ui == null || ui.length < NativeBridge.U_KEY_COUNT) return;
        final int[] axKeys = {
            NativeBridge.U_AX_PITCH, NativeBridge.U_AX_VTL,
            NativeBridge.U_AX_VOWEL, NativeBridge.U_AX_SOFT, NativeBridge.U_AX_SIB
        };
        for (int i = 0; i < ar.pillars.size() && i < axKeys.length; ++i) {
            ar.pillars.get(i).shortName = ui[axKeys[i]];
        }
    }

    void reformatCurrentResult() {
        if (!NativeBridge.nativeHasResult() && sessionTakes.isEmpty()) return;
        try {
            if (sessionTakes.isEmpty() && NativeBridge.nativeHasResult()) {
                String json = NativeBridge.nativeReformatResult(lang, explMode, identity);
                if (json != null) {
                    AnalysisResult r = AnalysisResult.fromJson(json, currentResult);
                    int tid = NativeBridge.nativeSaveCurrentToTakeSlot(0);
                    sessionTakes.add(new SessionTake(tid, r, true));
                    activeTakeIdx = 0;
                    currentResult = r;
                }
                return;
            }
            for (SessionTake st : sessionTakes) {
                AnalysisResult prev = st.result;
                long ts = (prev != null) ? prev.analyzedEpochMs : System.currentTimeMillis();
                boolean prevNr = (prev != null) && prev.noiseReduced;
                boolean needArrays = (prev == null || prev.pitchT == null || prev.pitchT.length == 0);
                String tJson = null;
                if (st.nativeTakeId > 0) {
                    tJson = NativeBridge.nativeReformatTake(st.nativeTakeId, lang, explMode, identity, needArrays);
                } else if (st.isLatestNativeAudio && NativeBridge.nativeHasResult()) {
                    tJson = NativeBridge.nativeReformatResult(lang, explMode, identity);
                }
                if (tJson != null) {
                    AnalysisResult upd = AnalysisResult.fromJson(tJson, prev);
                    upd.analyzedEpochMs = ts;
                    if (prevNr) upd.noiseReduced = true;
                    st.result = upd;
                } else {
                    refreshArchivedTakeUiLabelsFallback(st.result);
                }
            }
            if (activeTakeIdx >= 0 && activeTakeIdx < sessionTakes.size()) {
                currentResult = sessionTakes.get(activeTakeIdx).result;
            }
            if (activeLiveDrill != null && activeLiveDrill.key != null && currentResult != null) {
                AnalysisResult.CoachItem updated = null;
                for (AnalysisResult.CoachItem ci : currentResult.coaching) {
                    if (activeLiveDrill.key.equals(ci.key)) {
                        updated = ci;
                        break;
                    }
                }
                activeLiveDrill = updated;
            }
        } catch (Exception ignored) {}
    }

    void reanalyzeWithNewGate(final int prevGateIdx) {
        if (screenMode == ScreenMode.ANALYZING || screenMode == ScreenMode.LIVE
                || recorder.isRecording() || !isViewingLatestAudioTake()
                || !NativeBridge.nativeHasResult() || !NativeBridge.nativeHasAudio()) {
            return;
        }
        preserveScrollAcrossRebuild();
        stopPlayback();
        final int seq = startOwnAnalysisSeq();
        final boolean prevNoiseRed = (currentResult != null) && currentResult.noiseReduced;
        final long prevEpoch = (currentResult != null) ? currentResult.analyzedEpochMs : System.currentTimeMillis();
        final boolean boostSnap = autoBoost;
        final String langSnap = lang;
        final String explSnap = explMode;
        final String idSnap = identity;
        final double gateSnap = gateMultiplier(gateIdx);
        Toast.makeText(this, ui[NativeBridge.U_TOAST_REANALYZING], Toast.LENGTH_SHORT).show();
        pendingRevertGateIdx = prevGateIdx;
        analyzingLabel = (currentResult != null) ? currentResult.filename : "";
        screenMode = ScreenMode.ANALYZING;
        rebuildContent();
        new Thread(new Runnable() {
            @Override
            public void run() {
                String json;
                try {
                    json = NativeBridge.nativeReanalyzeCached(
                        seq, gateSnap, langSnap, explSnap, idSnap
                    );
                } catch (Throwable t) {
                    String msg = (t.getMessage() != null && !t.getMessage().isEmpty())
                        ? t.getMessage()
                        : "Re-analysis failed.";
                    json = makeErrorJson(msg);
                }
                finishAnalysisOnUi(json, seq, false, null, cachedPlaySr, prevGateIdx, prevNoiseRed, prevEpoch, langSnap, explSnap, idSnap, boostSnap);
            }
        }, "VgaReanalyzeGate").start();
    }

    private void fetchPlaybackPcmAndRun(final Runnable onReady) {
        final int myPlaySeq = playFetchSeq.incrementAndGet();
        final int myCacheSeq = boostFetchSeq.incrementAndGet();
        final boolean boostSnap = autoBoost;
        new Thread(new Runnable() {
            @Override
            public void run() {
                if (!NativeBridge.nativeHasAudio()) return;
                final short[] pcm = NativeBridge.nativeGetPlaybackPcm(boostSnap);
                final int sr = NativeBridge.nativeGetPlaybackSampleRate();
                runOnUiThread(new Runnable() {
                    @Override public void run() {
                        if (isFinishing() || isDestroyed()) return;
                        if (myCacheSeq == boostFetchSeq.get() && boostSnap == autoBoost) {
                            latestNativePlayPcm = pcm;
                            latestNativePlaySr = (sr > 0) ? sr : 44100;
                            latestNativePlayBoost = boostSnap;
                            if (isViewingLatestAudioTake()) {
                                cachedPlayPcm = pcm;
                                cachedPlaySr = latestNativePlaySr;
                                if (isPlaying && player.isPlaying() && pcm != null) {
                                    player.updatePcmSource(pcm);
                                } else if (!isPlaying) {
                                    syncPlayheadWidgets();
                                }
                            }
                        }
                        if (myPlaySeq == playFetchSeq.get() && boostSnap == autoBoost
                                && isViewingLatestAudioTake() && pcm != null && pcm.length > 0 && onReady != null) {
                            onReady.run();
                        }
                    }
                });
            }
        }, "VgaFetchPcmRun").start();
    }

    void refreshCachedPlaybackPcmAsync(final boolean hotSwapPlayer) {
        final int mySeq = boostFetchSeq.incrementAndGet();
        final boolean boostSnap = autoBoost;
        new Thread(new Runnable() {
            @Override
            public void run() {
                if (!NativeBridge.nativeHasAudio()) {
                    runOnUiThread(new Runnable() {
                        @Override public void run() {
                            if (!isFinishing() && !isDestroyed() && mySeq == boostFetchSeq.get()) {
                                latestNativePlayPcm = null;
                                cachedPlayPcm = null;
                            }
                        }
                    });
                    return;
                }
                final short[] pcm = NativeBridge.nativeGetPlaybackPcm(boostSnap);
                final int sr = NativeBridge.nativeGetPlaybackSampleRate();
                runOnUiThread(new Runnable() {
                    @Override
                    public void run() {
                        if (isFinishing() || isDestroyed() || mySeq != boostFetchSeq.get() || boostSnap != autoBoost) return;
                        latestNativePlayPcm = pcm;
                        latestNativePlaySr = (sr > 0) ? sr : 44100;
                        latestNativePlayBoost = boostSnap;
                        if (isViewingLatestAudioTake()) {
                            cachedPlayPcm = pcm;
                            cachedPlaySr = latestNativePlaySr;
                            if (hotSwapPlayer && pcm != null) {
                                player.updatePcmSource(pcm);
                            } else if (!isPlaying) {
                                syncPlayheadWidgets();
                            }
                        }
                    }
                });
            }
        }, "VgaFetchPcm").start();
    }

    double getEffectivePlayTotalSec() {
        if (cachedPlayPcm != null && cachedPlayPcm.length > 0 && cachedPlaySr > 0) {
            return (double) cachedPlayPcm.length / (double) cachedPlaySr;
        }
        if (currentResult != null && currentResult.analyzedDurationS > 0.05) {
            return currentResult.analyzedDurationS;
        }
        return 0.0;
    }

    private void startPlaybackTicker() {
        if (!choreoActive) {
            choreoActive = true;
            lastChoreoSyncNs = 0L;
            Choreographer.getInstance().postFrameCallback(playbackFrameCallback);
        }
    }

    private void stopPlaybackTicker() {
        if (choreoActive) {
            choreoActive = false;
            Choreographer.getInstance().removeFrameCallback(playbackFrameCallback);
        }
    }

    private void startPlaybackAt(final double startSec) {
        if (!activityStarted || screenMode != ScreenMode.RESULT || recorder.isRecording()) return;
        if (!isViewingLatestAudioTake()) {
            Toast.makeText(this, UiStrings.archivedTakeHint(lang), Toast.LENGTH_SHORT).show();
            return;
        }
        if (cachedPlayPcm == null || cachedPlayPcm.length == 0 || latestNativePlayBoost != autoBoost) {
            if (!NativeBridge.nativeHasAudio()) {
                Toast.makeText(this, ui[NativeBridge.U_TOAST_NEED_AUDIO], Toast.LENGTH_SHORT).show();
                return;
            }
            fetchPlaybackPcmAndRun(new Runnable() {
                @Override public void run() { startPlaybackAt(startSec); }
            });
            return;
        }
        final int myPlayUiSeq = playUiSeq.incrementAndGet();
        double tot = getEffectivePlayTotalSec();
        double clSec = Math.max(0.0, Math.min(Math.max(0.0, tot - 0.02), startSec));
        lastPausedSec = clSec;
        isPlaying = true;
        updatePlaybackUiInPlace();
        syncPlayheadWidgets();
        startPlaybackTicker();

        player.playFrom(MainActivity.this, cachedPlayPcm, cachedPlaySr, clSec,
            new AudioEngine.AudioPlayer.CompletionListener() {
                @Override
                public void onFinished(final boolean naturalEnd) {
                    runOnUiThread(new Runnable() {
                        @Override public void run() {
                            if (isFinishing() || isDestroyed() || myPlayUiSeq != playUiSeq.get()) return;
                            if (!player.isPlaying()) {
                                stopPlaybackTicker();
                                isPlaying = false;
                                if (naturalEnd) {
                                    lastPausedSec = 0.0;
                                } else {
                                    double totS = getEffectivePlayTotalSec();
                                    double curS = player.getCurrentPositionSec();
                                    lastPausedSec = (curS > 0.02 && curS < totS - 0.08) ? curS : 0.0;
                                }
                                updatePlaybackUiInPlace();
                                syncPlayheadWidgets();
                            }
                        }
                    });
                }
            });
    }

    void handleTimelineOrScrubberSeek(final double targetSec, final boolean isDragging, final boolean startIfPaused) {
        if (!isViewingLatestAudioTake()) {
            double totEst = getEffectivePlayTotalSec();
            lastPausedSec = Math.max(0.0, Math.min(Math.max(0.0, totEst - 0.02), targetSec));
            syncPlayheadWidgets();
            if (startIfPaused) {
                Toast.makeText(this, UiStrings.archivedTakeHint(lang), Toast.LENGTH_SHORT).show();
            }
            return;
        }
        // Handle active playback seeks directly (35ms throttled) without cancelling in-flight boost hot-swap
        if (isPlaying && player.isPlaying()) {
            double tot = getEffectivePlayTotalSec();
            double clSec = Math.max(0.0, Math.min(Math.max(0.0, tot - 0.02), targetSec));
            lastPausedSec = clSec;
            long now = System.currentTimeMillis();
            if (!isDragging || (now - lastDragSeekMs) >= 35L) {
                lastDragSeekMs = now;
                player.seekToSec(clSec);
            }
            if (playbackTimeTv != null) {
                playbackTimeTv.setText(UiWidgets.fmtMmSsTenths(clSec) + " / " + UiWidgets.fmtMmSsTenths(tot));
            }
            if (transportScrubberView != null) {
                transportScrubberView.setProgress(clSec, tot, true);
            }
            if (activePitchTimelineView != null) {
                activePitchTimelineView.setPlayhead(clSec, true, true);
            }
            return;
        }
        if (cachedPlayPcm == null || cachedPlayPcm.length == 0 || latestNativePlayBoost != autoBoost) {
            if (!startIfPaused) {
                double totEst = getEffectivePlayTotalSec();
                lastPausedSec = Math.max(0.0, Math.min(Math.max(0.0, totEst - 0.02), targetSec));
                syncPlayheadWidgets();
                return;
            }
            fetchPlaybackPcmAndRun(new Runnable() {
                @Override public void run() { handleTimelineOrScrubberSeek(targetSec, isDragging, startIfPaused); }
            });
            return;
        }

        double tot = getEffectivePlayTotalSec();
        double clSec = Math.max(0.0, Math.min(Math.max(0.0, tot - 0.02), targetSec));
        lastPausedSec = clSec;

        if (isDragging || !startIfPaused) {
            syncPlayheadWidgets();
        } else {
            startPlaybackAt(clSec);
        }
    }

    private void pauseOrStopPlayback(boolean resetPosition) {
        playFetchSeq.incrementAndGet();
        playUiSeq.incrementAndGet();
        stopPlaybackTicker();
        double cur = isPlaying ? player.getCurrentPositionSec() : lastPausedSec;
        double tot = getEffectivePlayTotalSec();
        player.stop();
        isPlaying = false;
        if (resetPosition) {
            lastPausedSec = 0.0;
            player.resetPosition();
        } else {
            lastPausedSec = (cur > 0.02 && cur < tot - 0.08) ? cur : 0.0;
        }
    }

    void togglePlayback() {
        if (isPlaying) {
            pauseOrStopPlayback(false);
            updatePlaybackUiInPlace();
            syncPlayheadWidgets();
            return;
        }
        double tot = getEffectivePlayTotalSec();
        double resume = (lastPausedSec > 0.02 && lastPausedSec < tot - 0.08) ? lastPausedSec : 0.0;
        startPlaybackAt(resume);
    }

    private void stopPlayback() {
        pauseOrStopPlayback(true);
    }

    void updatePlaybackUiInPlace() {
        if (pal == null) return;
        String actDesc = isPlaying ? UiStrings.pause(lang) : UiStrings.play(lang);
        int actIcon = isPlaying ? VgaIcons.ICON_PAUSE : VgaIcons.ICON_PLAY;

        if (playToggleBtn != null) {
            playToggleBtn.setContentDescription(actDesc);
            if (playToggleLabel != null) {
                playToggleBtn.setBackground(pal.rippleRoundRect(isPlaying ? pal.coral : pal.secBg,
                    isPlaying ? pal.coral : pal.cardBorder, 1f, 9f));
                playToggleLabel.setText(actDesc);
                playToggleLabel.setTextColor(isPlaying ? Color.WHITE : pal.text);
            } else {
                playToggleBtn.setBackground(pal.rippleRoundRect(isPlaying ? pal.coral : pal.secBg,
                    isPlaying ? pal.coral : pal.cardBorder, 1f, 10f));
            }
        }
        if (playToggleIcon != null) {
            playToggleIcon.setImageDrawable(VgaIcons.make(
                actIcon,
                pal.dp(playToggleLabel != null ? 16 : 18),
                isPlaying ? Color.WHITE : pal.text,
                isPlaying ? pal.coral : pal.secBg
            ));
        }
        if (stripPlayBtn != null) {
            stripPlayBtn.setContentDescription(actDesc);
            int sbg = isPlaying ? pal.coral : pal.primaryBg;
            stripPlayBtn.setBackground(pal.rippleRoundRect(sbg, 0, 0f, 18f));
            if (stripPlayIcon != null) {
                stripPlayIcon.setImageDrawable(VgaIcons.make(actIcon, pal.dp(17), Color.WHITE, sbg));
            }
        }
        if (playbackTimeTv != null) {
            playbackTimeTv.setTextColor(isPlaying ? pal.mint : pal.muted);
        }
        if (stripBoostBtn != null && stripBoostTv != null) {
            stripBoostBtn.setBackground(pal.rippleRoundRect(
                autoBoost ? pal.greenBg : pal.secBg,
                autoBoost ? pal.green : pal.cardBorder, 1f, 14f
            ));
            stripBoostTv.setText(UiStrings.boostStatus(lang) + ": "
                + (autoBoost ? UiStrings.onWord(lang) : UiStrings.offWord(lang)));
            stripBoostTv.setTextColor(autoBoost ? pal.green : pal.muted);
        }
    }

    void syncPlayheadWidgets() {
        double tot = getEffectivePlayTotalSec();
        double cur = isPlaying ? player.getCurrentPositionSec() : lastPausedSec;
        if (cur > tot) cur = tot;
        boolean vis = isPlaying || cur > 0.015;
        if (playbackTimeTv != null) {
            playbackTimeTv.setText(UiWidgets.fmtMmSsTenths(cur) + " / " + UiWidgets.fmtMmSsTenths(tot));
            playbackTimeTv.setTextColor(isPlaying ? pal.mint : pal.muted);
        }
        if (transportScrubberView != null) {
            transportScrubberView.setProgress(cur, tot, vis);
        }
        if (activePitchTimelineView != null) {
            activePitchTimelineView.setPlayhead(cur, vis, isPlaying);
        }
    }

    String baseExportStem() {
        String fn = (currentResult != null && !currentResult.filename.isEmpty()) ? currentResult.filename : "voice_analysis";
        int dot = fn.lastIndexOf('.');
        if (dot > 0) fn = fn.substring(0, dot);
        fn = fn.replaceAll("[^A-Za-z0-9._-]", "_").replaceFirst("^\\.+", "");
        if (fn.length() > 96) fn = fn.substring(0, 96);
        if (fn.isEmpty()) fn = "voice_analysis";
        return fn;
    }

    String formattedDateStr() {
        long ms = (currentResult != null) ? currentResult.analyzedEpochMs : System.currentTimeMillis();
        return new SimpleDateFormat("yyyy-MM-dd HH:mm:ss", Locale.US).format(new Date(ms));
    }

    @Override
    protected void onActivityResult(final int reqCode, int resCode, Intent data) {
        super.onActivityResult(reqCode, resCode, data);
        if (reqCode >= ExportController.REQ_SAVE_WAV && reqCode <= ExportController.REQ_SAVE_JSON) {
            safPickerOpen = false;
        }
        if (resCode != RESULT_OK || data == null || data.getData() == null) {
            pendingExportJob = null;
            return;
        }
        final Uri uri = data.getData();
        if (reqCode == REQ_OPEN_AUDIO) {
            loadAndAnalyzeUri(uri);
        } else if (reqCode >= ExportController.REQ_SAVE_WAV && reqCode <= ExportController.REQ_SAVE_JSON) {
            ExportController.handleExportActivityResult(this, reqCode, uri);
        }
    }

    @Override
    public void onRequestPermissionsResult(int reqCode, String[] perms, int[] grants) {
        super.onRequestPermissionsResult(reqCode, perms, grants);
        if (reqCode == REQ_PERM_MIC) {
            if (grants.length > 0 && grants[0] == PackageManager.PERMISSION_GRANTED) {
                screenMode = ScreenMode.LIVE;
                rebuildContent();
            } else {
                Toast.makeText(this, ui[NativeBridge.U_NO_MIC], Toast.LENGTH_LONG).show();
            }
        }
    }

    // -----------------------------------------------------------------------
    // UI Lifecycle & Modal / Content Rebuilders
    // -----------------------------------------------------------------------
    void dismissDropdownPopup() {
        if (activeDropdownPopup != null) {
            try {
                if (activeDropdownPopup.isShowing()) activeDropdownPopup.dismiss();
            } catch (Exception ignored) {}
            activeDropdownPopup = null;
        }
    }

    private void preserveScrollAcrossRebuild() {
        if (activeMainScroll != null && activeScrollMode != null) {
            int curY = activeMainScroll.getEffectiveScrollY();
            if (activeScrollMode == ScreenMode.RESULT && currentResult != null
                    && activeScrollTab >= 0 && activeScrollTab < tabScrollY.length) {
                tabScrollY[activeScrollTab] = curY;
            } else if (activeScrollMode == ScreenMode.LIVE) {
                liveScrollY = curY;
            }
        }
        if (activeSettingsScroll != null && showSettingsModal) {
            settingsScrollY = activeSettingsScroll.getEffectiveScrollY();
        }
    }

    void refreshResultTabInPlace() {
        if (screenMode != ScreenMode.RESULT || currentResult == null
                || activeMainScroll == null || activeScrollCol == null) {
            rebuildContent();
            return;
        }
        final UiWidgets.StableScrollView sv = activeMainScroll;
        final int keepY = sv.getEffectiveScrollY();
        tabScrollY[currentTab] = keepY;
        activePitchTimelineView = null;
        copyBtn = null;
        copyBtnIcon = null;
        copyBtnLabel = null;
        activeScrollCol.removeAllViews();
        ResultTabsBuilder.populateResultScrollCol(this, activeScrollCol);
        UiWidgets.restoreScrollBeforeDraw(sv, keepY);
        syncPlayheadWidgets();
    }

    void closeSettingsModal() {
        showSettingsModal = false;
        rebuildModalOverlay();
        if (pendingContentRefreshOnModalClose) {
            pendingContentRefreshOnModalClose = false;
            rebuildContent();
        }
    }

    void closeHelpModal() {
        showHelpModal = false;
        rebuildModalOverlay();
        if (pendingContentRefreshOnModalClose) {
            pendingContentRefreshOnModalClose = false;
            rebuildContent();
        }
    }

    void refreshSettingsBodyInPlace(boolean refreshResultBehind) {
        if (!showSettingsModal || activeSettingsScroll == null || activeSettingsBody == null) {
            rebuildUi();
            return;
        }
        final UiWidgets.StableScrollView sv = activeSettingsScroll;
        final int keepY = sv.getEffectiveScrollY();
        settingsScrollY = keepY;
        activeSettingsBody.removeAllViews();
        ModalDialogsBuilder.populateSettingsBody(this, activeSettingsBody, sv);
        UiWidgets.restoreScrollBeforeDraw(sv, keepY);
        if (refreshResultBehind) {
            if (screenMode == ScreenMode.RESULT && currentResult != null
                    && activeMainScroll != null && activeScrollCol != null) {
                refreshResultTabInPlace();
            } else {
                pendingContentRefreshOnModalClose = true;
            }
        }
    }

    void resetSettingsToDefaults() {
        final int prevGate = gateIdx;
        boolean gateChanged = (gateIdx != 1);
        boolean boostChanged = (!autoBoost);
        darkTheme = true;
        explMode = "beginner";
        micMode = 0;
        autoBoost = true;
        autoStopSec = 0;
        activeLiveDrill = null;
        gateIdx = 1;
        settingsScrollY = 0;
        savePrefs();
        Toast.makeText(this, UiStrings.resetDone(lang), Toast.LENGTH_SHORT).show();
        if (gateChanged && screenMode != ScreenMode.ANALYZING && screenMode != ScreenMode.LIVE
                && !recorder.isRecording() && isViewingLatestAudioTake()
                && NativeBridge.nativeHasResult() && NativeBridge.nativeHasAudio()) {
            if (boostChanged) {
                cachedPlayPcm = null;
                latestNativePlayPcm = null;
            }
            reformatCurrentResult();
            computeMetricsAndClassifier();
            if (rootOverlayFrame != null) rootOverlayFrame.setBackgroundColor(pal.winBg);
            showSettingsModal = false;
            rebuildModalOverlay();
            reanalyzeWithNewGate(prevGate);
        } else {
            if (boostChanged) {
                refreshCachedPlaybackPcmAsync(true);
            }
            reformatCurrentResult();
            rebuildUi();
        }
    }

    void toggleThemeQuick() {
        preserveScrollAcrossRebuild();
        darkTheme = !darkTheme;
        savePrefs();
        rebuildUi();
    }

    void selectTab(int ti) {
        if (recorder.isRecording()) return;
        if (currentTab == ti && screenMode == ScreenMode.RESULT) return;
        if (screenMode == ScreenMode.ANALYZING) {
            cancelOwnAnalysisIfActive();
            if (pendingRevertGateIdx >= 0 && pendingRevertGateIdx <= 2) {
                gateIdx = pendingRevertGateIdx;
                savePrefs();
            }
            pendingRevertGateIdx = -1;
        }
        if (activeMainScroll != null && screenMode == ScreenMode.RESULT) {
            tabScrollY[currentTab] = activeMainScroll.getEffectiveScrollY();
            activeMainScroll = null;
        }
        screenMode = ScreenMode.RESULT;
        currentTab = ti;
        rebuildContent();
    }

    void rebuildUi() {
        dismissDropdownPopup();
        preserveScrollAcrossRebuild();
        pendingContentRefreshOnModalClose = false;
        computeMetricsAndClassifier();
        rootOverlayFrame.setBackgroundColor(pal.winBg);
        rebuildContent();
        rebuildModalOverlay();
    }

    void rebuildContent() {
        if (pal == null || layout == null) computeMetricsAndClassifier();
        preserveScrollAcrossRebuild();
        contentHost.removeAllViews();
        contentHost.setBackground(pal.auroraWindowBg());
        activeMainScroll = null;
        activeScrollMode = null;
        activeScrollTab = -1;
        activeScrollCol = null;
        playToggleBtn = null;
        playToggleIcon = null;
        playToggleLabel = null;
        playbackTimeTv = null;
        stripPlayBtn = null;
        stripPlayIcon = null;
        stripBoostBtn = null;
        stripBoostTv = null;
        transportScrubberView = null;
        activePitchTimelineView = null;
        copyBtn = null;
        copyBtnIcon = null;
        copyBtnLabel = null;
        Arrays.fill(livePromptChips, null);
        Arrays.fill(livePromptChipTvs, null);
        liveFemaleTv = null;
        liveMaleTv = null;
        liveMetaTv = null;
        liveStatusTv = null;
        livePromptBodyTv = null;
        liveLevelBar = null;
        liveLevelStateTv = null;
        liveRecDot = null;
        livePitchPillTv = null;
        liveVtlPillTv = null;
        liveGaugeBar = null;
        liveChartsView = null;

        LinearLayout shell = new LinearLayout(this);
        shell.setLayoutParams(new FrameLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT
        ));
        shell.setPadding(0, 0, 0, 0);

        if (layout.useSidebar) {
            shell.setOrientation(LinearLayout.HORIZONTAL);
            shell.addView(NavShellBuilder.buildExpandedSidebar(this));
            shell.addView(NavShellBuilder.buildMainPane(this, false));
        } else if (layout.useNavRail) {
            shell.setOrientation(LinearLayout.HORIZONTAL);
            shell.addView(NavShellBuilder.buildMediumNavRail(this));
            shell.addView(NavShellBuilder.buildMainPane(this, true));
        } else {
            shell.setOrientation(LinearLayout.VERTICAL);
            shell.addView(NavShellBuilder.buildCompactTopBar(this));
            shell.addView(NavShellBuilder.buildMainPane(this, false));
            if (screenMode == ScreenMode.RESULT && currentResult != null) {
                shell.addView(NavShellBuilder.buildCompactBottomNav(this));
            }
        }

        contentHost.addView(shell);
        syncPlayheadWidgets();
        if (isPlaying && player.isPlaying()) startPlaybackTicker();
        updateWindowSystemBars();
    }

    void rebuildModalOverlay() {
        dismissDropdownPopup();
        if (pal == null || layout == null) computeMetricsAndClassifier();
        if (activeSettingsScroll != null && showSettingsModal) {
            settingsScrollY = activeSettingsScroll.getEffectiveScrollY();
        }
        modalHost.removeAllViews();
        activeSettingsScroll = null;
        activeSettingsBody = null;
        if (!showSettingsModal) {
            settingsScrollY = 0;
        }

        if (showExportSheet) {
            modalHost.addView(ModalDialogsBuilder.wrapModalOverlay(
                this, ModalDialogsBuilder.buildExportModal(this),
                layout.sizeClass == LayoutClassifier.SizeClass.COMPACT));
        } else if (showOnboardingModal) {
            modalHost.addView(ModalDialogsBuilder.wrapModalOverlay(
                this, ModalDialogsBuilder.buildOnboardingModal(this), false));
        } else if (showSettingsModal) {
            modalHost.addView(ModalDialogsBuilder.wrapModalOverlay(
                this, ModalDialogsBuilder.buildSettingsModal(this), false));
        } else if (showHelpModal) {
            modalHost.addView(ModalDialogsBuilder.wrapModalOverlay(
                this, ModalDialogsBuilder.buildHelpModal(this), false));
        }
        boolean modalVisible = showExportSheet || showOnboardingModal || showSettingsModal || showHelpModal;
        if (contentHost != null) {
            contentHost.setImportantForAccessibility(modalVisible
                ? View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS
                : View.IMPORTANT_FOR_ACCESSIBILITY_AUTO);
            contentHost.setDescendantFocusability(modalVisible
                ? ViewGroup.FOCUS_BLOCK_DESCENDANTS
                : ViewGroup.FOCUS_AFTER_DESCENDANTS);
        }
    }
}
