// Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0 (+ Section 7(b)/(c) Attribution Notice)
package com.n3k0ch1.vga;

import android.Manifest;
import android.app.NativeActivity;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Looper;
import android.os.ParcelFileDescriptor;
import android.view.View;
import android.view.WindowManager;

import java.util.Locale;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicLong;

/**
 * Thin Android NativeActivity platform shim hosting the shared Rust + Slint (`libvga_native.so`) UI.
 * Supplies only Android OS services: SAF pickers, zero-copy detached FD handoff, MediaCodec fallback,
 * RECORD_AUDIO, cached AudioTrack playback, non-blocking Clipboard, SharedPreferences, API 33+
 * OnBackInvokedCallback, WakeLock, and ACTION_VIEW/ACTION_SEND intents.
 */
public class MainActivity extends NativeActivity {
    private static final String PREFS_NAME = "vga_slint_prefs";
    private static final String KEY_INI = "settings_ini";
    private static final int REQ_OPEN_AUDIO = 1001;
    private static final int REQ_PERM_MIC = 1002;

    private final AudioEngine.LiveRecorder recorder = new AudioEngine.LiveRecorder();
    private final AudioEngine.AudioPlayer player = new AudioEngine.AudioPlayer();
    private final AtomicLong loadSeq = new AtomicLong(0L);
    volatile ExportController.PendingSave pendingSave = null;
    private final Object intentLock = new Object();
    private boolean nativeLoopReady = false;
    private String pendingIntentUri = "";
    private volatile int pendingMicMode = 0;
    private volatile long pendingMicSeq = 0L;
    private volatile boolean liveMicWanted = false;
    private volatile boolean awaitingMicPermission = false;
    private volatile boolean activityPaused = false;
    private volatile boolean activityDestroyed = false;
    private Object backInvokedCallback = null;

    static {
        System.loadLibrary("vga_native");
    }

    // Native Rust callbacks implemented in crates/vga-android/src/bridge.rs
    static native void nativeOnUriSelected(String uriStr);
    static native void nativeOnAudioFd(String filename, String uriStr, int fd, long offset, long length);
    static native void nativeOnAudioBytes(String filename, String uriStr, byte[] bytes);
    static native void nativeOnAudioPcm(
        String filename, String uriStr, float[] pcm, int sr, int ch, int bitRate,
        double totalDurS, String fmtName, String codecName
    );
    static native void nativeOnAudioErrorCode(String code, String detail);
    static native void nativeOnLiveStarted(long seq, boolean osDenoised);
    static native void nativeOnLivePcmChunk(short[] samples, int count, int sampleRate);
    static native void nativeOnLiveErrorCode(long seq, String code, int errNum, String detail);
    static native void nativeOnExportResult(boolean ok, String msg);
    static native void nativeOnLifecyclePause();
    static native void nativeOnBackPressed();

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        setupEdgeToEdgeAndCutout();
        Intent launch = getIntent();
        if (savedInstanceState == null
                && (launch == null || (launch.getFlags() & Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY) == 0)) {
            captureIncomingIntent(launch, false);
        }
        super.onCreate(savedInstanceState);

        // Register Android 13+ (API 33+) predictive-back handler via isolated helper (ART-safe on API 24-32)
        if (Build.VERSION.SDK_INT >= 33) {
            backInvokedCallback = Api33BackHelper.register(this);
        }
    }

    @SuppressWarnings("deprecation")
    private void setupEdgeToEdgeAndCutout() {
        try {
            getWindow().addFlags(WindowManager.LayoutParams.FLAG_DRAWS_SYSTEM_BAR_BACKGROUNDS);
            if (Build.VERSION.SDK_INT >= 30) {
                Api30SystemBarsHelper.setupEdgeToEdge(this);
            } else {
                if (Build.VERSION.SDK_INT >= 28) {
                    Api28CutoutHelper.setupShortEdges(this);
                }
                if (Build.VERSION.SDK_INT >= 29) {
                    Api29ContrastHelper.disableBarContrastScrims(this);
                }
                View decor = getWindow().getDecorView();
                int flags = decor.getSystemUiVisibility()
                    | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                    | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                    | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION;
                decor.setSystemUiVisibility(flags);
            }
        } catch (Throwable ignored) {}
    }

    boolean isNativeLoopReady() {
        synchronized (intentLock) {
            return nativeLoopReady;
        }
    }

    /** Isolated API 33+ helper so API 24-32 ART never resolves android.window.OnBackInvoked*. */
    private static final class Api33BackHelper {
        static Object register(final MainActivity act) {
            try {
                android.window.OnBackInvokedCallback cb = new android.window.OnBackInvokedCallback() {
                    @Override
                    public void onBackInvoked() {
                        if (act.isNativeLoopReady()) {
                            try {
                                MainActivity.nativeOnBackPressed();
                                return;
                            } catch (UnsatisfiedLinkError ignored) {}
                        }
                        if (!act.isFinishing() && !act.isDestroyed()) {
                            act.moveTaskToBack(true);
                        }
                    }
                };
                // Use PRIORITY_OVERLAY so our callback runs ahead of Slint's PRIORITY_DEFAULT
                // back callback (which otherwise shadows ours on Android 14/15 and calls finish()).
                act.getOnBackInvokedDispatcher().registerOnBackInvokedCallback(
                    android.window.OnBackInvokedDispatcher.PRIORITY_OVERLAY, cb
                );
                return cb;
            } catch (Throwable ignored) {
                return null;
            }
        }

        static void unregister(final MainActivity act, final Object cb) {
            if (cb == null) return;
            try {
                act.getOnBackInvokedDispatcher().unregisterOnBackInvokedCallback(
                    (android.window.OnBackInvokedCallback) cb
                );
            } catch (Throwable ignored) {}
        }
    }

    @SuppressWarnings("deprecation")
    @Override
    public void onBackPressed() {
        boolean ready;
        synchronized (intentLock) {
            ready = nativeLoopReady;
        }
        if (ready) {
            try {
                nativeOnBackPressed();
                return;
            } catch (UnsatisfiedLinkError ignored) {}
        }
        super.onBackPressed();
    }

    public void moveTaskToBackOnUi() {
        runOnUiThread(new Runnable() {
            @Override public void run() {
                if (!isFinishing() && !isDestroyed()) {
                    moveTaskToBack(true);
                }
            }
        });
    }

    private volatile boolean lastSystemBarsDark = true;

    @Override
    public void onAttachedToWindow() {
        super.onAttachedToWindow();
        applySystemBarsNow(lastSystemBarsDark);
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            applySystemBarsNow(lastSystemBarsDark);
        }
    }

    /** Synchronizes Android status & navigation bar icon contrast with Studio Dark / Porcelain Light. */
    public void setSystemBarsTheme(final boolean dark) {
        lastSystemBarsDark = dark;
        runOnUiThread(new Runnable() {
            @Override public void run() {
                applySystemBarsNow(dark);
            }
        });
    }

    private void applySystemBarsNow(boolean dark) {
        if (isFinishing() || isDestroyed()) return;
        try {
            getWindow().setBackgroundDrawable(
                new android.graphics.drawable.ColorDrawable(dark ? 0xFF08090D : 0xFFF6F4EE)
            );
        } catch (Throwable ignored) {}
        if (Build.VERSION.SDK_INT >= 30) {
            Api30SystemBarsHelper.apply(MainActivity.this, dark);
        } else {
            applyLegacySystemBars(dark);
        }
    }

    @SuppressWarnings("deprecation")
    private void applyLegacySystemBars(boolean dark) {
        try {
            getWindow().addFlags(WindowManager.LayoutParams.FLAG_DRAWS_SYSTEM_BAR_BACKGROUNDS);
            View decor = getWindow().getDecorView();
            int flags = decor.getSystemUiVisibility()
                | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION;
            int lightFlags = View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR;
            if (Build.VERSION.SDK_INT >= 26) {
                lightFlags |= View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR;
            } else {
                // API 24-25 lack LIGHT_NAVIGATION_BAR; add dark scrim in Light mode so white nav icons stay readable
                getWindow().setNavigationBarColor(dark ? android.graphics.Color.TRANSPARENT : 0xB3000000);
            }
            if (dark) {
                flags &= ~lightFlags;
            } else {
                flags |= lightFlags;
            }
            decor.setSystemUiVisibility(flags);
        } catch (Throwable ignored) {}
    }

    /** Isolated API 28+ cutout helper (ART-safe on API 24-27). */
    private static final class Api28CutoutHelper {
        static void setupShortEdges(final MainActivity act) {
            try {
                WindowManager.LayoutParams lp = act.getWindow().getAttributes();
                lp.layoutInDisplayCutoutMode =
                    WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
                act.getWindow().setAttributes(lp);
            } catch (Throwable ignored) {}
        }
    }

    /** Isolated API 29+ system-bar contrast scrim helper (ART-safe on API 24-28). */
    private static final class Api29ContrastHelper {
        @SuppressWarnings("deprecation")
        static void disableBarContrastScrims(final MainActivity act) {
            try {
                act.getWindow().setStatusBarContrastEnforced(false);
                act.getWindow().setNavigationBarContrastEnforced(false);
            } catch (Throwable ignored) {}
        }
    }

    /** Isolated API 30+ helper so API 24-29 ART never resolves WindowInsetsController. */
    private static final class Api30SystemBarsHelper {
        @SuppressWarnings("deprecation")
        static void setupEdgeToEdge(final MainActivity act) {
            try {
                act.getWindow().setDecorFitsSystemWindows(false);
                act.getWindow().setStatusBarContrastEnforced(false);
                act.getWindow().setNavigationBarContrastEnforced(false);
                WindowManager.LayoutParams lp = act.getWindow().getAttributes();
                lp.layoutInDisplayCutoutMode =
                    WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS;
                act.getWindow().setAttributes(lp);
            } catch (Throwable ignored) {}
        }

        static void apply(final MainActivity act, final boolean dark) {
            try {
                // Ensure DecorView exists before requesting WindowInsetsController on cold start
                act.getWindow().getDecorView();
                android.view.WindowInsetsController ctrl = act.getWindow().getInsetsController();
                if (ctrl == null) return;
                int mask = android.view.WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
                    | android.view.WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
                ctrl.setSystemBarsAppearance(dark ? 0 : mask, mask);
            } catch (Throwable ignored) {}
        }
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        setIntent(intent);
        captureIncomingIntent(intent, true);
    }

    @SuppressWarnings("deprecation")
    private void captureIncomingIntent(Intent intent, boolean dispatchNow) {
        if (intent == null) return;
        String action = intent.getAction();
        Uri uri = null;
        if (Intent.ACTION_VIEW.equals(action)) {
            uri = intent.getData();
        } else if (Intent.ACTION_SEND.equals(action)) {
            try {
                if (Build.VERSION.SDK_INT >= 33) {
                    uri = intent.getParcelableExtra(Intent.EXTRA_STREAM, Uri.class);
                } else {
                    Object extra = intent.getParcelableExtra(Intent.EXTRA_STREAM);
                    if (extra instanceof Uri) {
                        uri = (Uri) extra;
                    }
                }
            } catch (Throwable ignored) {
                uri = null;
            }
        }
        if (uri == null) return;
        String uriStr = uri.toString();
        boolean sendNative;
        synchronized (intentLock) {
            if (dispatchNow && nativeLoopReady) {
                sendNative = true;
            } else {
                pendingIntentUri = uriStr;
                sendNative = false;
            }
        }
        if (sendNative) {
            try {
                nativeOnUriSelected(uriStr);
            } catch (UnsatisfiedLinkError ignored) {
                synchronized (intentLock) {
                    pendingIntentUri = uriStr;
                }
            }
        }
    }

    public String takePendingIntentUri() {
        synchronized (intentLock) {
            nativeLoopReady = true;
            String u = pendingIntentUri;
            pendingIntentUri = "";
            return (u != null) ? u : "";
        }
    }

    public void openAudioPicker() {
        runOnUiThread(new Runnable() {
            @Override public void run() {
                if (isFinishing() || isDestroyed()) return;
                Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
                intent.addCategory(Intent.CATEGORY_OPENABLE);
                intent.setType("*/*");
                intent.putExtra(Intent.EXTRA_MIME_TYPES, new String[]{
                    "audio/*", "video/*", "application/ogg"
                });
                try {
                    startActivityForResult(intent, REQ_OPEN_AUDIO);
                } catch (Exception e) {
                    nativeOnAudioErrorCode("no_picker", "");
                }
            }
        });
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (resultCode != RESULT_OK || data == null || data.getData() == null) {
            if (requestCode == ExportController.REQ_SAVE_EXPORT) {
                ExportController.PendingSave dropped = pendingSave;
                pendingSave = null;
                // Keep normal user Cancel (`RESULT_CANCELED`) silent (matching Desktop);
                // only report an error if SAF returned RESULT_OK without a destination URI.
                if (resultCode == RESULT_OK && dropped != null) {
                    nativeOnExportResult(false, ExportController.fallbackErrMsg(dropped.errMsg));
                }
            }
            return;
        }
        Uri uri = data.getData();
        if (requestCode == REQ_OPEN_AUDIO) {
            String uriStr = uri.toString();
            boolean sendNative;
            synchronized (intentLock) {
                sendNative = nativeLoopReady;
                if (!sendNative) {
                    pendingIntentUri = uriStr;
                }
            }
            if (sendNative) {
                try {
                    nativeOnUriSelected(uriStr);
                } catch (UnsatisfiedLinkError ignored) {
                    synchronized (intentLock) {
                        pendingIntentUri = uriStr;
                    }
                }
            }
        } else if (requestCode == ExportController.REQ_SAVE_EXPORT) {
            ExportController.handleSaveResult(this, uri);
        }
    }

    public void loadUriAsync(final String uriStr, final boolean forceMediaCodec) {
        if (uriStr == null || uriStr.isEmpty() || activityDestroyed) return;
        final long mySeq = loadSeq.incrementAndGet();
        final Context appCtx = getApplicationContext();
        try {
            new Thread(new Runnable() {
                @Override public void run() {
                    try {
                        Uri uri = Uri.parse(uriStr);
                        String displayName = AudioMediaHelper.resolveDisplayName(appCtx, uri);
                        String extHint = "";
                        int dot = displayName.lastIndexOf('.');
                        if (dot >= 0 && dot + 1 < displayName.length()) {
                            extHint = displayName.substring(dot + 1).toLowerCase(Locale.US);
                        }
                        if (!forceMediaCodec) {
                            AudioMediaHelper.DetachedFd dfd = AudioMediaHelper.openDetachedAudioFd(appCtx, uri);
                            if (dfd != null) {
                                if (activityDestroyed || loadSeq.get() != mySeq) {
                                    try { ParcelFileDescriptor.adoptFd(dfd.fd).close(); } catch (Throwable ignored) {}
                                    return;
                                }
                                try {
                                    nativeOnAudioFd(displayName, uriStr, dfd.fd, dfd.offset, dfd.length);
                                } catch (UnsatisfiedLinkError ule) {
                                    // Rust was never entered, so Java still owns the detached FD.
                                    try { ParcelFileDescriptor.adoptFd(dfd.fd).close(); } catch (Throwable ignored) {}
                                    throw ule;
                                }
                                return;
                            }
                            byte[] bytes = AudioMediaHelper.readUriBytes(appCtx, uri);
                            if (activityDestroyed || loadSeq.get() != mySeq) return;
                            nativeOnAudioBytes(displayName, uriStr, bytes);
                        } else {
                            AudioMediaHelper.DecodedPcm dec = AudioMediaHelper.decodeWithMediaCodec(
                                appCtx, uri, extHint
                            );
                            if (activityDestroyed || loadSeq.get() != mySeq) return;
                            nativeOnAudioPcm(
                                displayName, uriStr, dec.pcm, dec.sampleRate, dec.channels,
                                dec.bitRate, dec.totalDurationS, dec.formatName, dec.codecName
                            );
                        }
                    } catch (Throwable t) {
                        if (!activityDestroyed && loadSeq.get() == mySeq) {
                            nativeOnAudioErrorCode(
                                AudioMediaHelper.classifyUriErrorCode(t),
                                AudioMediaHelper.formatUriErrorDetail(t)
                            );
                        }
                    }
                }
            }, "VgaUriLoader").start();
        } catch (Throwable t) {
            if (!activityDestroyed && loadSeq.get() == mySeq) {
                nativeOnAudioErrorCode(
                    AudioMediaHelper.classifyUriErrorCode(t),
                    AudioMediaHelper.formatUriErrorDetail(t)
                );
            }
        }
    }

    public boolean startLiveMic(final int micMode, final long seq) {
        if (activityPaused || activityDestroyed || isFinishing() || isDestroyed()) {
            liveMicWanted = false;
            awaitingMicPermission = false;
            return false;
        }
        pendingMicMode = micMode;
        pendingMicSeq = seq;
        liveMicWanted = true;
        if (Build.VERSION.SDK_INT >= 23
                && checkSelfPermission(Manifest.permission.RECORD_AUDIO) != PackageManager.PERMISSION_GRANTED) {
            awaitingMicPermission = true;
            runOnUiThread(new Runnable() {
                @Override public void run() {
                    if (!liveMicWanted || activityPaused) {
                        awaitingMicPermission = false;
                        liveMicWanted = false;
                        return;
                    }
                    if (activityDestroyed || isFinishing() || isDestroyed()) {
                        awaitingMicPermission = false;
                        liveMicWanted = false;
                        nativeOnLiveErrorCode(seq, "mic_perm", 0, "");
                        return;
                    }
                    try {
                        requestPermissions(new String[]{ Manifest.permission.RECORD_AUDIO }, REQ_PERM_MIC);
                    } catch (Throwable t) {
                        awaitingMicPermission = false;
                        liveMicWanted = false;
                        nativeOnLiveErrorCode(seq, "mic_perm", 0, "");
                    }
                }
            });
            return true;
        }
        return startLiveMicAuthorized(micMode, seq);
    }

    private boolean startLiveMicAuthorized(final int micMode, final long seq) {
        if (!liveMicWanted || activityPaused || activityDestroyed || isFinishing() || isDestroyed()) {
            liveMicWanted = false;
            setKeepScreenOn(false);
            return false;
        }
        setKeepScreenOn(true);
        final AtomicBoolean errReported = new AtomicBoolean(false);
        boolean ok = recorder.start(getApplicationContext(), micMode, new AudioEngine.LiveRecorder.ChunkSink() {
            @Override public void onStarted(boolean osDenoised) {
                nativeOnLiveStarted(seq, osDenoised);
            }
            @Override public void onPcmChunk(short[] samples, int count, int sampleRate) {
                nativeOnLivePcmChunk(samples, count, sampleRate);
            }
            @Override public void onErrorCode(String code, int errNum, String detail) {
                errReported.set(true);
                final boolean wasWanted = liveMicWanted;
                liveMicWanted = false;
                setKeepScreenOn(false);
                if (wasWanted && !activityPaused && !activityDestroyed) {
                    nativeOnLiveErrorCode(seq, code, errNum, detail != null ? detail : "");
                }
            }
        });
        if (ok && (!liveMicWanted || activityPaused || activityDestroyed || isFinishing() || isDestroyed())) {
            liveMicWanted = false;
            recorder.stop();
            setKeepScreenOn(false);
            return false;
        }
        if (!ok) {
            final boolean stillWanted = liveMicWanted;
            liveMicWanted = false;
            setKeepScreenOn(false);
            if (stillWanted && !activityPaused && !activityDestroyed && !errReported.get()) {
                nativeOnLiveErrorCode(seq, "mic_start", 0, "");
            }
            return false;
        }
        return true;
    }

    @Override
    public void onRequestPermissionsResult(int requestCode, String[] permissions, int[] grantResults) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults);
        if (requestCode == REQ_PERM_MIC) {
            awaitingMicPermission = false;
            if (!liveMicWanted) {
                return;
            }
            final long seq = pendingMicSeq;
            if (grantResults != null && grantResults.length > 0
                    && grantResults[0] == PackageManager.PERMISSION_GRANTED) {
                final int mode = pendingMicMode;
                AudioEngine.runCtlAsync(new Runnable() {
                    @Override public void run() {
                        startLiveMicAuthorized(mode, seq);
                    }
                });
            } else {
                liveMicWanted = false;
                nativeOnLiveErrorCode(seq, "mic_perm", 0, "");
            }
        }
    }

    public void stopLiveMic() {
        liveMicWanted = false;
        awaitingMicPermission = false;
        recorder.stop();
        setKeepScreenOn(false);
    }

    public boolean isLiveMicActive() {
        return recorder.isRecording();
    }

    private void setKeepScreenOn(final boolean on) {
        runOnUiThread(new Runnable() {
            @Override public void run() {
                if (isFinishing() || isDestroyed()) return;
                if (on && liveMicWanted && !activityPaused && !activityDestroyed) {
                    getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
                } else {
                    getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
                }
            }
        });
    }

    public void setPlaybackBuffers(final short[] pcmRaw, final short[] pcmBoost, final int sr, final boolean useBoost) {
        player.setBuffers(pcmRaw, pcmBoost, sr, useBoost);
    }

    public void setPlaybackBoost(final boolean useBoost) {
        player.setBoost(useBoost);
    }

    public void clearPlaybackBuffers() {
        player.clearBuffers();
    }

    public boolean startPlaybackFrom(final double startSec) {
        if (activityPaused || activityDestroyed || isFinishing() || isDestroyed()) {
            return false;
        }
        return player.playCachedFrom(getApplicationContext(), startSec);
    }

    public boolean seekPlayback(final double sec) {
        return player.seekToSec(sec);
    }

    public void stopPlayback() {
        player.stop();
    }

    public boolean isPlaybackActive() {
        return player.isPlaying();
    }

    public double getPlaybackPosSec() {
        return player.getCurrentPositionSec();
    }

    public void saveExport(final byte[] data, final String filename, final String mime,
                           final String okMsg, final String errMsg) {
        runOnUiThread(new Runnable() {
            @Override public void run() {
                if (isFinishing() || isDestroyed()) {
                    nativeOnExportResult(false, ExportController.fallbackErrMsg(errMsg));
                    return;
                }
                ExportController.startSave(
                    MainActivity.this,
                    new ExportController.PendingSave(data, filename, mime, okMsg, errMsg)
                );
            }
        });
    }

    public void shareExport(final byte[] data, final String filename, final String mime,
                            final String title, final String errMsg) {
        ExportController.shareBytes(this, data, filename, mime, title, errMsg);
    }

    /** Non-blocking clipboard write (never stalls Slint thread with a CountDownLatch). */
    public boolean copyToClipboard(final String text) {
        if (text == null || activityDestroyed) return false;
        if (Looper.myLooper() == Looper.getMainLooper()) {
            return copyToClipboardOnMain(text);
        }
        runOnUiThread(new Runnable() {
            @Override public void run() {
                if (!isDestroyed()) {
                    copyToClipboardOnMain(text);
                }
            }
        });
        return true;
    }

    private boolean copyToClipboardOnMain(String text) {
        try {
            ClipboardManager cm = (ClipboardManager) getSystemService(Context.CLIPBOARD_SERVICE);
            if (cm == null) return false;
            cm.setPrimaryClip(ClipData.newPlainText("Voice Gender Report", text));
            return true;
        } catch (Throwable t) {
            return false;
        }
    }

    public String loadPrefsIni() {
        try {
            SharedPreferences sp = getSharedPreferences(PREFS_NAME, MODE_PRIVATE);
            String ini = sp.getString(KEY_INI, "");
            return (ini != null) ? ini : "";
        } catch (Throwable t) {
            return "";
        }
    }

    public void savePrefsIni(final String ini) {
        if (ini == null) return;
        try {
            SharedPreferences sp = getSharedPreferences(PREFS_NAME, MODE_PRIVATE);
            sp.edit().putString(KEY_INI, ini).apply();
        } catch (Throwable ignored) {}
    }

    @Override
    protected void onResume() {
        super.onResume();
        activityPaused = false;
        player.setPaused(false);
        recorder.setPaused(false);
    }

    @Override
    protected void onPause() {
        super.onPause();
        player.setPaused(true);
        if (awaitingMicPermission) {
            return;
        }
        activityPaused = true;
        liveMicWanted = false;
        recorder.setPaused(true);
        setKeepScreenOn(false);
        try {
            nativeOnLifecyclePause();
        } catch (UnsatisfiedLinkError ignored) {}
    }

    @Override
    protected void onStop() {
        super.onStop();
        boolean notifyPause = awaitingMicPermission || liveMicWanted;
        activityPaused = true;
        liveMicWanted = false;
        awaitingMicPermission = false;
        player.setPaused(true);
        recorder.setPaused(true);
        setKeepScreenOn(false);
        if (notifyPause) {
            try {
                nativeOnLifecyclePause();
            } catch (UnsatisfiedLinkError ignored) {}
        }
    }

    @Override
    protected void onDestroy() {
        synchronized (intentLock) {
            nativeLoopReady = false;
        }
        if (Build.VERSION.SDK_INT >= 33 && backInvokedCallback != null) {
            Api33BackHelper.unregister(this, backInvokedCallback);
            backInvokedCallback = null;
        }
        activityDestroyed = true;
        activityPaused = true;
        liveMicWanted = false;
        awaitingMicPermission = false;
        pendingSave = null;
        loadSeq.incrementAndGet();
        player.setPaused(true);
        recorder.setPaused(true);
        super.onDestroy();
        player.clearBuffers();
    }
}
