// Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0 (+ Section 7(b)/(c) Attribution Notice)
package com.n3k0ch1.vga;

import android.content.Context;
import android.media.AudioAttributes;
import android.media.AudioFormat;
import android.media.AudioManager;
import android.media.AudioRecord;
import android.media.AudioTrack;
import android.media.MediaRecorder;
import android.media.audiofx.AcousticEchoCanceler;
import android.media.audiofx.NoiseSuppressor;
import android.os.Build;
import android.os.Looper;

import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.ThreadFactory;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicInteger;

/**
 * Hardened Android Audio I/O engine backing the Rust + Slint UI:
 * - Offloads blocking AudioRecord/AudioTrack joins onto a dedicated single-thread control executor
 *   so Android's Main UI thread (onPause/onStop/onDestroy) never stalls.
 * - LiveRecorder reports whether OS NoiseSuppressor attached (`osDenoised`) so Rust avoids double-denoising.
 * - AudioPlayer caches both raw and boosted PCM16 buffers in Java ONCE per clip (zero JNI copy on play/boost).
 */
public final class AudioEngine {
    /**
     * API 26+ AudioFocusRequest helper isolated in its own inner class so API 24-25 ART
     * never tries to resolve android.media.AudioFocusRequest while verifying audio threads.
     */
    private static final class Api26FocusHelper {
        static Object request(AudioManager am, int focusGain, AudioAttributes attrs,
                              AudioManager.OnAudioFocusChangeListener listener) {
            android.media.AudioFocusRequest req =
                new android.media.AudioFocusRequest.Builder(focusGain)
                    .setAudioAttributes(attrs)
                    .setOnAudioFocusChangeListener(listener)
                    .build();
            return (am.requestAudioFocus(req) == AudioManager.AUDIOFOCUS_REQUEST_GRANTED)
                ? req : null;
        }

        static void abandon(AudioManager am, Object token) {
            if (token instanceof android.media.AudioFocusRequest) {
                am.abandonAudioFocusRequest((android.media.AudioFocusRequest) token);
            }
        }
    }

    @SuppressWarnings("deprecation")
    private static boolean requestLegacyFocus(AudioManager am, int focusGain,
                                              AudioManager.OnAudioFocusChangeListener listener) {
        return am.requestAudioFocus(listener, AudioManager.STREAM_MUSIC, focusGain)
            == AudioManager.AUDIOFOCUS_REQUEST_GRANTED;
    }

    @SuppressWarnings("deprecation")
    private static void abandonLegacyFocus(AudioManager am,
                                           AudioManager.OnAudioFocusChangeListener listener) {
        am.abandonAudioFocus(listener);
    }

    private static final ExecutorService CTL_EXEC = Executors.newSingleThreadExecutor(new ThreadFactory() {
        @Override
        public Thread newThread(Runnable r) {
            Thread t = new Thread(r, "VgaAudioCtl");
            t.setDaemon(true);
            return t;
        }
    });

    private AudioEngine() {}

    static void runCtlAsync(Runnable r) {
        try {
            CTL_EXEC.execute(r);
        } catch (Throwable ignored) {}
    }

    public static final class LiveRecorder {
        public interface ChunkSink {
            void onStarted(boolean osDenoised);
            void onPcmChunk(short[] samples, int count, int sampleRate);
            void onErrorCode(String code, int errNum, String detail);
        }

        private final AtomicBoolean active = new AtomicBoolean(false);
        private final AtomicInteger sessionGen = new AtomicInteger(0);
        private final Object recordLock = new Object();
        private volatile boolean pausedFlag = false;
        private AudioRecord activeRecord;
        private volatile Thread thread;

        public void setPaused(boolean paused) {
            final AudioRecord oldRec;
            final Thread oldThread;
            synchronized (this) {
                pausedFlag = paused;
                if (paused) {
                    sessionGen.incrementAndGet();
                    active.set(false);
                    oldThread = thread;
                    thread = null;
                    synchronized (recordLock) {
                        oldRec = activeRecord;
                        activeRecord = null;
                    }
                } else {
                    oldRec = null;
                    oldThread = null;
                }
            }
            if (paused) {
                if (Looper.myLooper() == Looper.getMainLooper()) {
                    runCtlAsync(new Runnable() {
                        @Override public void run() { joinThread(oldRec, oldThread); }
                    });
                } else {
                    joinThread(oldRec, oldThread);
                }
            }
        }

        public boolean start(final Context ctx, final int micMode, final ChunkSink sink) {
            final AudioRecord prevRec;
            final Thread prevThread;
            synchronized (this) {
                if (pausedFlag || active.get()) return false;
                prevThread = thread;
                thread = null;
                synchronized (recordLock) {
                    prevRec = activeRecord;
                    activeRecord = null;
                }
            }
            joinThread(prevRec, prevThread);
            if (pausedFlag) return false;
            final int startGen = sessionGen.get();

            int[] rates = new int[]{44100, 48000, 16000};
            AudioRecord ar = null;
            int chosenSr = 44100;

            int source = MediaRecorder.AudioSource.VOICE_RECOGNITION;
            if (micMode == 1) {
                source = (Build.VERSION.SDK_INT >= 24)
                    ? MediaRecorder.AudioSource.UNPROCESSED
                    : MediaRecorder.AudioSource.MIC;
            }
            int[] sourcesToTry = (source != MediaRecorder.AudioSource.MIC)
                ? new int[]{source, MediaRecorder.AudioSource.MIC}
                : new int[]{MediaRecorder.AudioSource.MIC};

            outerLoop:
            for (int srcCandidate : sourcesToTry) {
                for (int r : rates) {
                    int mb = AudioRecord.getMinBufferSize(
                        r, AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_16BIT
                    );
                    if (mb <= 0) continue;
                    int[] bufCandidates = new int[]{
                        Math.max(mb * 6, r * 4),
                        Math.max(mb * 3, r)
                    };
                    for (int bufSz : bufCandidates) {
                        try {
                            AudioRecord candidate = new AudioRecord(
                                srcCandidate, r, AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_16BIT, bufSz
                            );
                            if (candidate.getState() == AudioRecord.STATE_INITIALIZED) {
                                ar = candidate;
                                chosenSr = r;
                                break outerLoop;
                            }
                            candidate.release();
                        } catch (Exception ignored) {}
                    }
                }
            }

            if (ar == null) {
                if (sink != null) sink.onErrorCode("mic_init", 0, "");
                return false;
            }

            final AudioRecord rec = ar;
            NoiseSuppressor localNs = null;
            AcousticEchoCanceler localAec = null;
            boolean osDenoised = false;
            if (micMode == 0) {
                try {
                    int sid = rec.getAudioSessionId();
                    if (sid != AudioManager.AUDIO_SESSION_ID_GENERATE) {
                        if (NoiseSuppressor.isAvailable()) {
                            NoiseSuppressor ns = NoiseSuppressor.create(sid);
                            if (ns != null) {
                                if (ns.setEnabled(true) == 0 && ns.getEnabled()) {
                                    osDenoised = true;
                                }
                                localNs = ns;
                            }
                        }
                        if (AcousticEchoCanceler.isAvailable()) {
                            AcousticEchoCanceler aec = AcousticEchoCanceler.create(sid);
                            if (aec != null) {
                                aec.setEnabled(true);
                                localAec = aec;
                            }
                        }
                    }
                } catch (Throwable ignored) {}
            }

            final NoiseSuppressor sessionNs = localNs;
            final AcousticEchoCanceler sessionAec = localAec;
            final boolean reportedOsDenoised = osDenoised;
            final int sr = chosenSr;
            final int readChunk = Math.max(512, sr / 40); // ~25 ms low-latency chunks
            final int myGen;
            synchronized (this) {
                if (pausedFlag || active.get() || sessionGen.get() != startGen) {
                    if (sessionNs != null) { try { sessionNs.release(); } catch (Throwable ignored) {} }
                    if (sessionAec != null) { try { sessionAec.release(); } catch (Throwable ignored) {} }
                    try { rec.release(); } catch (Exception ignored) {}
                    return false;
                }
                myGen = sessionGen.incrementAndGet();
                synchronized (recordLock) {
                    this.activeRecord = rec;
                }
                active.set(true);

                try {
                    final Thread capThread = new Thread(new Runnable() {
                        @Override
                        public void run() {
                            try {
                                android.os.Process.setThreadPriority(android.os.Process.THREAD_PRIORITY_URGENT_AUDIO);
                            } catch (Throwable ignored) {}
                            short[] chunk = new short[readChunk];
                            AudioManager am = (ctx != null)
                                ? (AudioManager) ctx.getApplicationContext().getSystemService(Context.AUDIO_SERVICE)
                                : null;
                            Object focusToken = null;
                            boolean focusGranted = false;
                            final AudioManager.OnAudioFocusChangeListener focusListener = new AudioManager.OnAudioFocusChangeListener() {
                                @Override
                                public void onAudioFocusChange(int focusChange) {
                                    // Best-effort pause of background media only; never kill user recording on ducking.
                                }
                            };
                            try {
                                if (am != null) {
                                    try {
                                        if (Build.VERSION.SDK_INT >= 26) {
                                            AudioAttributes attrs = new AudioAttributes.Builder()
                                                .setUsage(AudioAttributes.USAGE_VOICE_COMMUNICATION)
                                                .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH)
                                                .build();
                                            focusToken = Api26FocusHelper.request(
                                                am, AudioManager.AUDIOFOCUS_GAIN_TRANSIENT_EXCLUSIVE, attrs, focusListener
                                            );
                                            focusGranted = (focusToken != null);
                                        } else {
                                            focusGranted = requestLegacyFocus(
                                                am, AudioManager.AUDIOFOCUS_GAIN_TRANSIENT_EXCLUSIVE, focusListener
                                            );
                                        }
                                    } catch (Throwable ignored) {}
                                }
                                synchronized (recordLock) {
                                    if (activeRecord != rec || !active.get() || sessionGen.get() != myGen) {
                                        return;
                                    }
                                    rec.startRecording();
                                }
                                if (rec.getRecordingState() != AudioRecord.RECORDSTATE_RECORDING) {
                                    if (sessionGen.get() == myGen) {
                                        active.set(false);
                                        if (sink != null) sink.onErrorCode("mic_start", 0, "");
                                    }
                                    return;
                                }
                                if (sessionGen.get() == myGen && active.get() && sink != null) {
                                    sink.onStarted(reportedOsDenoised);
                                }
                                while (active.get() && sessionGen.get() == myGen) {
                                    int n = rec.read(chunk, 0, chunk.length);
                                    if (sessionGen.get() != myGen || !active.get()) break;
                                    if (n > 0) {
                                        if (sink != null) sink.onPcmChunk(chunk, n, sr);
                                    } else if (n < 0) {
                                        if (sessionGen.get() == myGen && active.compareAndSet(true, false) && sink != null) {
                                            sink.onErrorCode("mic_read", n, "");
                                        }
                                        break;
                                    }
                                }
                            } catch (Throwable t) {
                                if (sessionGen.get() == myGen && active.compareAndSet(true, false) && sink != null) {
                                    String msg = (t.getMessage() != null) ? t.getMessage() : "";
                                    sink.onErrorCode("mic_start", 0, msg);
                                }
                            } finally {
                                if (sessionGen.get() == myGen) {
                                    active.set(false);
                                }
                                synchronized (recordLock) {
                                    if (activeRecord == rec) {
                                        activeRecord = null;
                                    }
                                    try { rec.stop(); } catch (Exception ignored) {}
                                    if (sessionNs != null) { try { sessionNs.release(); } catch (Throwable ignored) {} }
                                    if (sessionAec != null) { try { sessionAec.release(); } catch (Throwable ignored) {} }
                                    try { rec.release(); } catch (Exception ignored) {}
                                }
                                if (am != null && focusGranted) {
                                    try {
                                        if (Build.VERSION.SDK_INT >= 26 && focusToken != null) {
                                            Api26FocusHelper.abandon(am, focusToken);
                                        } else {
                                            abandonLegacyFocus(am, focusListener);
                                        }
                                    } catch (Throwable ignored) {}
                                }
                            }
                        }
                    }, "VgaLiveCapture");
                    thread = capThread;
                    capThread.start();
                } catch (Throwable t) {
                    active.set(false);
                    thread = null;
                    synchronized (recordLock) {
                        if (activeRecord == rec) {
                            activeRecord = null;
                        }
                        if (sessionNs != null) { try { sessionNs.release(); } catch (Throwable ignored) {} }
                        if (sessionAec != null) { try { sessionAec.release(); } catch (Throwable ignored) {} }
                        try { rec.release(); } catch (Exception ignored) {}
                    }
                    return false;
                }
            }
            return true;
        }

        private void joinThread(final AudioRecord recToStop, final Thread capT) {
            if (recToStop != null) {
                synchronized (recordLock) {
                    if (capT == null || capT.isAlive()) {
                        try { recToStop.stop(); } catch (Throwable ignored) {}
                    }
                }
            }
            if (capT != null && capT != Thread.currentThread()) {
                try { capT.join(250L); } catch (InterruptedException ignored) { Thread.currentThread().interrupt(); }
            }
            synchronized (this) {
                if (thread == capT && (capT == null || !capT.isAlive())) thread = null;
            }
        }

        public void stop() {
            final AudioRecord oldRec;
            final Thread oldThread;
            synchronized (this) {
                sessionGen.incrementAndGet();
                active.set(false);
                oldThread = thread;
                thread = null;
                synchronized (recordLock) {
                    oldRec = activeRecord;
                    activeRecord = null;
                }
            }
            if (Looper.myLooper() == Looper.getMainLooper()) {
                runCtlAsync(new Runnable() {
                    @Override public void run() { joinThread(oldRec, oldThread); }
                });
            } else {
                joinThread(oldRec, oldThread);
            }
        }

        public boolean isRecording() {
            return active.get();
        }
    }

    public static final class AudioPlayer {
        private final Object lifecycleLock = new Object();
        private final Object trackLock = new Object();
        private final AtomicBoolean playing = new AtomicBoolean(false);
        private final AtomicInteger sessionSeq = new AtomicInteger(0);
        private final AtomicInteger pendingSeekSample = new AtomicInteger(-1);
        private volatile boolean pausedFlag = false;
        private volatile AudioTrack activeTrack;
        private volatile short[] cachedRaw;
        private volatile short[] cachedBoost;
        private volatile boolean cachedUseBoost = true;
        private volatile short[] activePcm;
        private volatile int activeSr = 44100;
        private volatile int totalSamples = 0;
        private volatile int anchorSample = 0;
        private volatile long headBaseFrames = 0L;
        private volatile long fallbackAnchorNs = 0L;
        private volatile Thread thread;

        /** Cache both raw & boosted PCM16 arrays once per loaded clip (zero JNI copy on play/boost). */
        public void setBuffers(short[] raw, short[] boost, int sampleRate, boolean useBoost) {
            stop();
            synchronized (lifecycleLock) {
                cachedRaw = raw;
                cachedBoost = (boost != null && raw != null && boost.length == raw.length) ? boost : raw;
                cachedUseBoost = useBoost;
                activeSr = (sampleRate > 0) ? sampleRate : 44100;
                activePcm = useBoost ? cachedBoost : cachedRaw;
                totalSamples = (activePcm != null) ? activePcm.length : 0;
                anchorSample = 0;
                pendingSeekSample.set(-1);
            }
        }

        public void setBoost(boolean useBoost) {
            boolean shouldSeek = false;
            double curSec = 0.0;
            synchronized (lifecycleLock) {
                cachedUseBoost = useBoost;
                short[] next = useBoost ? cachedBoost : cachedRaw;
                if (next != null && next.length == totalSamples) {
                    curSec = getCurrentPositionSec();
                    activePcm = next;
                    shouldSeek = playing.get();
                }
            }
            if (shouldSeek) {
                seekToSec(curSec);
            }
        }

        public void clearBuffers() {
            stop();
            synchronized (lifecycleLock) {
                cachedRaw = null;
                cachedBoost = null;
                activePcm = null;
                totalSamples = 0;
                anchorSample = 0;
            }
        }

        public boolean playCachedFrom(final Context ctx, final double startSec) {
            final short[] src;
            final int sr;
            synchronized (lifecycleLock) {
                src = cachedUseBoost ? cachedBoost : cachedRaw;
                sr = activeSr;
            }
            if (src == null || src.length == 0 || sr <= 0) return false;
            return playFrom(ctx, src, sr, startSec);
        }

        private int computeCurrentPlayedSample(AudioTrack t, int n, int sr) {
            int pend = pendingSeekSample.get();
            if (pend >= 0) {
                return Math.max(0, Math.min(n - 1, pend));
            }
            int anch = anchorSample;
            if (t != null) {
                long head = 0L;
                try { head = t.getPlaybackHeadPosition() & 0xFFFFFFFFL; } catch (Exception ignored) {}
                long adv = Math.max(0L, head - headBaseFrames);
                if (adv > 0L) {
                    return (int) Math.max(0L, Math.min((long) (n - 1), (long) anch + adv));
                }
                long ns0 = fallbackAnchorNs;
                double wall = (ns0 > 0L) ? Math.max(0.0, (System.nanoTime() - ns0) * 1e-9) : 0.0;
                if (wall > 0.06 && sr > 0) {
                    return Math.max(0, Math.min(n - 1, anch + (int) Math.round(wall * sr)));
                }
            }
            return Math.max(0, Math.min(n - 1, anch));
        }

        public double getCurrentPositionSec() {
            int n = totalSamples;
            int sr = activeSr;
            if (n <= 0 || sr <= 0) return 0.0;
            int pend = pendingSeekSample.get();
            if (pend >= 0) {
                return Math.max(0.0, Math.min((double) n / (double) sr, (double) pend / (double) sr));
            }
            AudioTrack t = activeTrack;
            if (playing.get() && t != null) {
                int sIdx = computeCurrentPlayedSample(t, n, sr);
                return Math.max(0.0, Math.min((double) n / (double) sr, (double) sIdx / (double) sr));
            }
            return Math.max(0.0, Math.min((double) n / (double) sr, (double) anchorSample / (double) sr));
        }

        public boolean seekToSec(double targetSec) {
            int n = totalSamples;
            int sr = activeSr;
            if (n <= 0 || sr <= 0 || activePcm == null) return false;
            int sIdx = (int) Math.round(targetSec * sr);
            if (sIdx < 0) sIdx = 0;
            if (sIdx >= n) sIdx = n - 1;
            if (!playing.get()) {
                anchorSample = sIdx;
                return false;
            }
            pendingSeekSample.set(sIdx);
            synchronized (trackLock) {
                trackLock.notifyAll();
            }
            return true;
        }

        public void setPaused(boolean paused) {
            final Thread t;
            synchronized (lifecycleLock) {
                pausedFlag = paused;
                t = paused ? stopLocked() : null;
            }
            if (t != null) {
                if (Looper.myLooper() == Looper.getMainLooper()) {
                    runCtlAsync(new Runnable() {
                        @Override public void run() { joinPlayThread(t); }
                    });
                } else {
                    joinPlayThread(t);
                }
            }
        }

        @SuppressWarnings("deprecation")
        public boolean playFrom(final Context ctx, final short[] pcm, final int sampleRate, final double startSec) {
            stop();
            if (pausedFlag || pcm == null || pcm.length == 0 || sampleRate <= 0) return false;

            final int pcmLen = pcm.length;
            int initSample = (int) Math.round(startSec * sampleRate);
            if (initSample < 0) initSample = 0;
            if (initSample >= pcmLen) initSample = 0;
            final int startOff = initSample;
            final int mySession;
            final Thread playThread;

            synchronized (lifecycleLock) {
                if (pausedFlag) return false;
                mySession = sessionSeq.incrementAndGet();
                activePcm = pcm;
                activeSr = sampleRate;
                totalSamples = pcmLen;
                anchorSample = initSample;
                pendingSeekSample.set(-1);
                fallbackAnchorNs = 0L;
                playing.set(true);

                playThread = new Thread(new Runnable() {
                    @Override
                    public void run() {
                        try {
                            android.os.Process.setThreadPriority(android.os.Process.THREAD_PRIORITY_URGENT_AUDIO);
                        } catch (Throwable ignored) {}

                        AudioTrack track = null;
                        boolean naturalEnd = false;
                        AudioManager am = (ctx != null)
                            ? (AudioManager) ctx.getApplicationContext().getSystemService(Context.AUDIO_SERVICE)
                            : null;
                        Object focusToken = null;
                        boolean focusGranted = false;
                        final AudioManager.OnAudioFocusChangeListener focusListener = new AudioManager.OnAudioFocusChangeListener() {
                            @Override
                            public void onAudioFocusChange(int focusChange) {
                                if ((focusChange == AudioManager.AUDIOFOCUS_LOSS
                                        || focusChange == AudioManager.AUDIOFOCUS_LOSS_TRANSIENT)
                                        && mySession == sessionSeq.get()) {
                                    synchronized (trackLock) {
                                        AudioTrack t = activeTrack;
                                        if (t != null && pcmLen > 0) {
                                            anchorSample = computeCurrentPlayedSample(t, pcmLen, sampleRate);
                                        }
                                        playing.set(false);
                                        trackLock.notifyAll();
                                    }
                                }
                            }
                        };
                        try {
                            int minB = AudioTrack.getMinBufferSize(
                                sampleRate, AudioFormat.CHANNEL_OUT_MONO, AudioFormat.ENCODING_PCM_16BIT
                            );
                            if (minB <= 0) minB = 8192;
                            int targetB = ((sampleRate * 80) / 100) * 2;
                            int bufB = Math.max(minB * 6, Math.max(65536, targetB));
                            bufB = (bufB + 1) & ~1;
                            final int bufSamples = bufB / 2;

                            AudioAttributes attrs = new AudioAttributes.Builder()
                                .setUsage(AudioAttributes.USAGE_MEDIA)
                                .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
                                .build();
                            AudioFormat af = new AudioFormat.Builder()
                                .setSampleRate(sampleRate)
                                .setChannelMask(AudioFormat.CHANNEL_OUT_MONO)
                                .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                                .build();
                            track = new AudioTrack(
                                attrs, af, bufB, AudioTrack.MODE_STREAM, AudioManager.AUDIO_SESSION_ID_GENERATE
                            );
                            if (track.getState() != AudioTrack.STATE_INITIALIZED) return;
                            if (!playing.get() || mySession != sessionSeq.get()) return;

                            if (am != null) {
                                try {
                                    if (Build.VERSION.SDK_INT >= 26) {
                                        focusToken = Api26FocusHelper.request(
                                            am, AudioManager.AUDIOFOCUS_GAIN_TRANSIENT, attrs, focusListener
                                        );
                                        focusGranted = (focusToken != null);
                                    } else {
                                        focusGranted = requestLegacyFocus(
                                            am, AudioManager.AUDIOFOCUS_GAIN_TRANSIENT, focusListener
                                        );
                                    }
                                } catch (Exception ignored) {}
                            }

                            int off = startOff;
                            final int chunkSamples = 4096;
                            synchronized (trackLock) {
                                if (!playing.get() || mySession != sessionSeq.get()) return;
                                activeTrack = track;
                                anchorSample = off;
                                headBaseFrames = track.getPlaybackHeadPosition() & 0xFFFFFFFFL;
                                int primeGoal = Math.min(bufSamples, pcmLen - off);
                                int primed = 0;
                                short[] initSrc = activePcm;
                                while (primed < primeGoal && off < pcmLen && initSrc != null && initSrc.length >= pcmLen) {
                                    int pc = Math.min(chunkSamples, Math.min(primeGoal - primed, pcmLen - off));
                                    int pw = track.write(initSrc, off, pc, AudioTrack.WRITE_NON_BLOCKING);
                                    if (pw <= 0) break;
                                    off += pw;
                                    primed += pw;
                                }
                                fallbackAnchorNs = System.nanoTime();
                                if (playing.get() && mySession == sessionSeq.get()) {
                                    track.play();
                                }
                            }

                            final long maxDrainMs = Math.max(1200L, (bufSamples * 1000L) / Math.max(1, sampleRate) + 400L);
                            while (playing.get() && mySession == sessionSeq.get()) {
                                int seek = pendingSeekSample.get();
                                if (seek >= 0) {
                                    try { track.pause(); } catch (Exception ignored) {}
                                    try { track.flush(); } catch (Exception ignored) {}
                                    off = Math.max(0, Math.min(pcmLen - 1, seek));
                                    synchronized (trackLock) {
                                        if (!playing.get() || mySession != sessionSeq.get()) break;
                                        anchorSample = off;
                                        headBaseFrames = track.getPlaybackHeadPosition() & 0xFFFFFFFFL;
                                        fallbackAnchorNs = System.nanoTime();
                                        pendingSeekSample.compareAndSet(seek, -1);
                                    }
                                    int primeGoal = Math.min(bufSamples, pcmLen - off);
                                    int primed = 0;
                                    short[] sSrc = activePcm;
                                    while (primed < primeGoal && off < pcmLen && sSrc != null && sSrc.length >= pcmLen) {
                                        int pc = Math.min(chunkSamples, Math.min(primeGoal - primed, pcmLen - off));
                                        int pw = track.write(sSrc, off, pc, AudioTrack.WRITE_NON_BLOCKING);
                                        if (pw <= 0) break;
                                        off += pw;
                                        primed += pw;
                                    }
                                    if (playing.get() && mySession == sessionSeq.get()) {
                                        try { track.play(); } catch (Exception ignored) {}
                                    }
                                    continue;
                                }

                                if (off >= pcmLen) {
                                    long drainStartMs = android.os.SystemClock.elapsedRealtime();
                                    boolean seekedDuringDrain = false;
                                    while (playing.get() && mySession == sessionSeq.get()) {
                                        if (pendingSeekSample.get() >= 0) {
                                            seekedDuringDrain = true;
                                            break;
                                        }
                                        long head = 0L;
                                        try { head = track.getPlaybackHeadPosition() & 0xFFFFFFFFL; } catch (Exception ignored) {}
                                        long played = (long) anchorSample + Math.max(0L, head - headBaseFrames);
                                        if (played >= pcmLen) break;
                                        if (android.os.SystemClock.elapsedRealtime() - drainStartMs >= maxDrainMs) break;
                                        synchronized (trackLock) {
                                            if (!playing.get() || mySession != sessionSeq.get() || pendingSeekSample.get() >= 0) continue;
                                            try { trackLock.wait(15L); } catch (InterruptedException ie) { break; }
                                        }
                                    }
                                    if (seekedDuringDrain) continue;
                                    naturalEnd = playing.get() && (mySession == sessionSeq.get());
                                    break;
                                }

                                short[] src = activePcm;
                                if (src == null || src.length < pcmLen) break;
                                int cnt = Math.min(chunkSamples, pcmLen - off);
                                int written = track.write(src, off, cnt, AudioTrack.WRITE_NON_BLOCKING);
                                if (written > 0) {
                                    off += written;
                                } else if (written < 0) {
                                    break;
                                } else if (pendingSeekSample.get() >= 0) {
                                    continue;
                                } else if (!playing.get() || mySession != sessionSeq.get()) {
                                    break;
                                } else {
                                    synchronized (trackLock) {
                                        if (!playing.get() || mySession != sessionSeq.get() || pendingSeekSample.get() >= 0) continue;
                                        try { trackLock.wait(10L); } catch (InterruptedException ie) { break; }
                                    }
                                }
                            }
                        } catch (Throwable ignored) {
                        } finally {
                            synchronized (trackLock) {
                                if (track != null && !naturalEnd && mySession == sessionSeq.get() && pcmLen > 0 && playing.get()) {
                                    anchorSample = computeCurrentPlayedSample(track, pcmLen, sampleRate);
                                }
                                if (activeTrack == track) {
                                    activeTrack = null;
                                }
                                if (track != null) {
                                    try { track.pause(); } catch (Exception ignored) {}
                                    try { track.flush(); } catch (Exception ignored) {}
                                    try { track.release(); } catch (Exception ignored) {}
                                }
                            }
                            if (mySession == sessionSeq.get()) {
                                if (naturalEnd) anchorSample = 0;
                                fallbackAnchorNs = 0L;
                                playing.set(false);
                            }
                            if (am != null && focusGranted) {
                                try {
                                    if (Build.VERSION.SDK_INT >= 26 && focusToken != null) {
                                        Api26FocusHelper.abandon(am, focusToken);
                                    } else {
                                        abandonLegacyFocus(am, focusListener);
                                    }
                                } catch (Exception ignored) {}
                            }
                        }
                    }
                }, "VgaAudioPlayer");

                try {
                    thread = playThread;
                    playThread.start();
                } catch (Throwable t) {
                    playing.set(false);
                    if (thread == playThread) thread = null;
                    return false;
                }
            }
            return true;
        }

        private Thread stopLocked() {
            int sr = activeSr;
            int n = totalSamples;
            if (sr > 0 && n > 0 && playing.get()) {
                AudioTrack tr = activeTrack;
                anchorSample = computeCurrentPlayedSample(tr, n, sr);
            }
            sessionSeq.incrementAndGet();
            playing.set(false);
            pendingSeekSample.set(-1);
            synchronized (trackLock) {
                trackLock.notifyAll();
            }
            return thread;
        }

        private void joinPlayThread(Thread t) {
            if (t != null && t != Thread.currentThread()) {
                try { t.join(200L); } catch (InterruptedException ignored) { Thread.currentThread().interrupt(); }
            }
            synchronized (lifecycleLock) {
                if (thread == t && (t == null || !t.isAlive())) thread = null;
            }
        }

        public void stop() {
            final Thread t;
            synchronized (lifecycleLock) {
                t = stopLocked();
            }
            if (Looper.myLooper() == Looper.getMainLooper()) {
                runCtlAsync(new Runnable() {
                    @Override public void run() { joinPlayThread(t); }
                });
            } else {
                joinPlayThread(t);
            }
        }

        public boolean isPlaying() {
            return playing.get();
        }
    }
}
