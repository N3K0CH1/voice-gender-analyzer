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
import android.view.WindowManager;

import java.util.Locale;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicBoolean;

/**
 * Thin Android NativeActivity platform shim hosting the Rust + Slint (`libvga_native.so`) UI.
 * All UI rendering, DSP, coaching, chart rendering, and 1400x1540 PNG report generation run in Rust;
 * this class supplies only Android OS services (SAF pickers, MediaCodec fallback, RECORD_AUDIO,
 * AudioTrack/AudioRecord, Clipboard, SharedPreferences, WakeLock, and ACTION_VIEW/ACTION_SEND intents).
 */
public class MainActivity extends NativeActivity {
    private static final String PREFS_NAME = "vga_slint_prefs";
    private static final String KEY_INI = "settings_ini";
    private static final int REQ_OPEN_AUDIO = 1001;
    private static final int REQ_PERM_MIC = 1002;

    private final AudioEngine.LiveRecorder recorder = new AudioEngine.LiveRecorder();
    private final AudioEngine.AudioPlayer player = new AudioEngine.AudioPlayer();
    volatile ExportController.PendingSave pendingSave = null;
    private final Object intentLock = new Object();
    private boolean nativeLoopReady = false;
    private String pendingIntentUri = "";
    private volatile int pendingMicMode = 0;
    private volatile boolean liveMicWanted = false;
    private volatile boolean awaitingMicPermission = false;
    private volatile boolean activityPaused = false;
    private volatile boolean activityDestroyed = false;

    // Ensure ART binds Java `native` methods on MainActivity's ClassLoader to libvga_native.so
    // (NativeActivity.onCreate() loads it via internal dlopen without registering it on the ClassLoader).
    static {
        System.loadLibrary("vga_native");
    }

    // Native Rust callbacks implemented in crates/vga-android/src/bridge.rs
    static native void nativeOnUriSelected(String uriStr);
    static native void nativeOnAudioBytes(String filename, String uriStr, byte[] bytes);
    static native void nativeOnAudioPcm(
        String filename, String uriStr, float[] pcm, int sr, int ch, int bitRate,
        double totalDurS, String fmtName, String codecName
    );
    static native void nativeOnAudioError(String msg);
    static native void nativeOnLivePcmChunk(short[] samples, int count, int sampleRate);
    static native void nativeOnLiveError(String msg);
    static native void nativeOnExportResult(boolean ok, String msg);
    static native void nativeOnLifecyclePause();

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        if (Build.VERSION.SDK_INT >= 30) {
            WindowManager.LayoutParams lp = getWindow().getAttributes();
            lp.layoutInDisplayCutoutMode =
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS;
            getWindow().setAttributes(lp);
        }
        // Capture incoming VIEW/SEND intent BEFORE super.onCreate spawns android_main,
        // and skip replayed intents from Recents history or state restoration.
        Intent launch = getIntent();
        if (savedInstanceState == null
                && (launch == null || (launch.getFlags() & Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY) == 0)) {
            captureIncomingIntent(launch, false);
        }
        super.onCreate(savedInstanceState);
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
            if (Build.VERSION.SDK_INT >= 33) {
                uri = intent.getParcelableExtra(Intent.EXTRA_STREAM, Uri.class);
            } else {
                uri = intent.getParcelableExtra(Intent.EXTRA_STREAM);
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
                    nativeOnAudioError("No file picker available on this device.");
                }
            }
        });
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (resultCode != RESULT_OK || data == null || data.getData() == null) {
            if (requestCode == ExportController.REQ_SAVE_EXPORT) {
                pendingSave = null;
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
                        boolean tryNative = !forceMediaCodec && AudioMediaHelper.probeNativeContainer(appCtx, uri);
                        if (tryNative) {
                            byte[] bytes = AudioMediaHelper.readUriBytes(appCtx, uri);
                            if (activityDestroyed) return;
                            nativeOnAudioBytes(displayName, uriStr, bytes);
                        } else {
                            AudioMediaHelper.DecodedPcm dec = AudioMediaHelper.decodeWithMediaCodec(
                                appCtx, uri, extHint, "en"
                            );
                            if (activityDestroyed) return;
                            nativeOnAudioPcm(
                                displayName, uriStr, dec.pcm, dec.sampleRate, dec.channels,
                                dec.bitRate, dec.totalDurationS, dec.formatName, dec.codecName
                            );
                        }
                    } catch (Throwable t) {
                        if (!activityDestroyed) {
                            nativeOnAudioError(AudioMediaHelper.formatUriErrorForUser(t));
                        }
                    }
                }
            }, "VgaUriLoader").start();
        } catch (Throwable t) {
            if (!activityDestroyed) {
                nativeOnAudioError(AudioMediaHelper.formatUriErrorForUser(t));
            }
        }
    }

    public boolean startLiveMic(final int micMode) {
        if (activityPaused || activityDestroyed || isFinishing() || isDestroyed()) {
            liveMicWanted = false;
            awaitingMicPermission = false;
            return false;
        }
        pendingMicMode = micMode;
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
                        nativeOnLiveError("Microphone permission request cancelled.");
                        return;
                    }
                    try {
                        requestPermissions(new String[]{ Manifest.permission.RECORD_AUDIO }, REQ_PERM_MIC);
                    } catch (Throwable t) {
                        awaitingMicPermission = false;
                        liveMicWanted = false;
                        nativeOnLiveError("Could not request microphone permission.");
                    }
                }
            });
            return true;
        }
        return startLiveMicAuthorized(micMode);
    }

    private boolean startLiveMicAuthorized(final int micMode) {
        if (!liveMicWanted || activityPaused || activityDestroyed || isFinishing() || isDestroyed()) {
            liveMicWanted = false;
            setKeepScreenOn(false);
            return false;
        }
        setKeepScreenOn(true);
        final AtomicBoolean errReported = new AtomicBoolean(false);
        boolean ok = recorder.start(micMode, new AudioEngine.LiveRecorder.ChunkSink() {
            @Override public void onPcmChunk(short[] samples, int count, int sampleRate) {
                nativeOnLivePcmChunk(samples, count, sampleRate);
            }
            @Override public void onError(String message) {
                errReported.set(true);
                setKeepScreenOn(false);
                if (liveMicWanted && !activityPaused && !activityDestroyed) {
                    nativeOnLiveError(message != null ? message : "Microphone error");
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
                nativeOnLiveError("Could not start microphone capture.");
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
            if (grantResults != null && grantResults.length > 0
                    && grantResults[0] == PackageManager.PERMISSION_GRANTED) {
                startLiveMicAuthorized(pendingMicMode);
            } else {
                liveMicWanted = false;
                nativeOnLiveError("Microphone permission is required for Live Voice Analysis.");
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

    public boolean startPlayback(final short[] pcm, final int sr, final double startSec) {
        if (activityPaused || activityDestroyed || isFinishing() || isDestroyed()) {
            return false;
        }
        return player.playFrom(getApplicationContext(), pcm, sr, startSec);
    }

    public void updatePlaybackPcm(final short[] pcm) {
        player.updatePcmSource(pcm);
    }

    public void seekPlayback(final double sec) {
        player.seekToSec(sec);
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
                if (isFinishing() || isDestroyed()) return;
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

    public boolean copyToClipboard(final String text) {
        if (text == null) return false;
        if (Looper.myLooper() == Looper.getMainLooper()) {
            return copyToClipboardOnMain(text);
        }
        final AtomicBoolean result = new AtomicBoolean(false);
        final CountDownLatch latch = new CountDownLatch(1);
        runOnUiThread(new Runnable() {
            @Override public void run() {
                try {
                    result.set(copyToClipboardOnMain(text));
                } finally {
                    latch.countDown();
                }
            }
        });
        try {
            latch.await(1500L, TimeUnit.MILLISECONDS);
        } catch (InterruptedException ignored) {
            Thread.currentThread().interrupt();
        }
        return result.get();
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
        // Do not abort pending Live start when paused purely by the Android RECORD_AUDIO permission dialog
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
        // Also cancel pending permission-dialog Live start if the user backgrounds the app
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
        activityDestroyed = true;
        activityPaused = true;
        liveMicWanted = false;
        awaitingMicPermission = false;
        player.setPaused(true);
        recorder.setPaused(true);
        super.onDestroy();
        // Final sweep after super.onDestroy() ensures android_main has exited with no leaked audio handles
        player.setPaused(true);
        recorder.setPaused(true);
    }
}
