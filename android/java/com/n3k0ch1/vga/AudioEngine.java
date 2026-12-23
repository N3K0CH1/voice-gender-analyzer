package com.n3k0ch1.vga;

import android.content.Context;
import android.media.AudioAttributes;
import android.media.AudioFocusRequest;
import android.media.AudioFormat;
import android.media.AudioManager;
import android.media.AudioRecord;
import android.media.AudioTrack;
import android.media.MediaRecorder;
import android.media.audiofx.AcousticEchoCanceler;
import android.media.audiofx.NoiseSuppressor;
import android.os.Build;

import java.util.Arrays;
import java.util.Locale;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicInteger;

public final class AudioEngine {
    private AudioEngine() {}

    public static final class LiveRecorder {
        public interface Callback {
            void onSnapshot(double[] snap13, double[] pitchHist, int nHist, double[] probHist, int sr);
            void onError(String message);
            void onAutoStopTriggered();
        }

        private final AtomicBoolean active = new AtomicBoolean(false);
        private final AtomicInteger sessionGen = new AtomicInteger(0);
        private final Object recordLock = new Object();
        private AudioRecord activeRecord;
        private volatile Thread thread;
        private volatile Thread evalThread;
        private short[] pcmBuf = new short[0];
        private int pcmLen = 0;
        private int sampleRate = 44100;
        private volatile float fastRms = 0f;
        private volatile float fastPeak = 0f;

        public float getFastRms() {
            return active.get() ? fastRms : 0f;
        }

        public float getFastPeak() {
            return active.get() ? fastPeak : 0f;
        }

        public boolean start(
            final int micMode,
            final double noiseGateMult,
            final int autoStopSec,
            final String langCode,
            final Callback cb
        ) {
            final String safeLang = (langCode != null) ? langCode : "en";
            if (active.get()) return false;
            joinThreads();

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
                    int mb = AudioRecord.getMinBufferSize(r, AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_16BIT);
                    if (mb <= 0) continue;
                    // Generous ~2.0-second kernel ring buffer so OS scheduling never drops mic samples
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
                if (cb != null) cb.onError(UiStrings.errMicInit(safeLang));
                return false;
            }

            final AudioRecord rec = ar;
            NoiseSuppressor localNs = null;
            AcousticEchoCanceler localAec = null;
            if (micMode == 0) {
                try {
                    int sid = rec.getAudioSessionId();
                    if (sid != AudioManager.AUDIO_SESSION_ID_GENERATE) {
                        if (NoiseSuppressor.isAvailable()) {
                            NoiseSuppressor ns = NoiseSuppressor.create(sid);
                            if (ns != null) {
                                ns.setEnabled(true);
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
            final AtomicBoolean sessionActive = new AtomicBoolean(true);
            final int sr = chosenSr;
            final int readChunk = Math.max(1024, sr / 20); // ~50ms low-latency capture chunks
            final int myGen;
            try {
                short[] newBuf = new short[sr * 60]; // Pre-allocate 60s to avoid mid-speech GC/realloc
                synchronized (this) {
                    if (active.get()) {
                        if (sessionNs != null) { try { sessionNs.release(); } catch (Throwable ignored) {} }
                        if (sessionAec != null) { try { sessionAec.release(); } catch (Throwable ignored) {} }
                        try { rec.release(); } catch (Exception ignored) {}
                        return false;
                    }
                    myGen = sessionGen.incrementAndGet();
                    synchronized (recordLock) {
                        this.activeRecord = rec;
                    }
                    this.sampleRate = sr;
                    this.pcmBuf = newBuf;
                    this.pcmLen = 0;
                    this.fastRms = 0f;
                    this.fastPeak = 0f;
                    active.set(true);
                }
            } catch (Throwable oom) {
                if (sessionNs != null) { try { sessionNs.release(); } catch (Throwable ignored) {} }
                if (sessionAec != null) { try { sessionAec.release(); } catch (Throwable ignored) {} }
                try { rec.release(); } catch (Exception ignored) {}
                if (cb != null) cb.onError(UiStrings.errMicInit(safeLang));
                return false;
            }

            // 1. Dedicated Real-Time Audio Capture Thread (ZERO JNI DSP or UI work — never drops samples)
            final Thread capThread = new Thread(new Runnable() {
                @Override
                public void run() {
                    try {
                        android.os.Process.setThreadPriority(android.os.Process.THREAD_PRIORITY_URGENT_AUDIO);
                    } catch (Throwable ignored) {}

                    final int maxCap = sr * 90;
                    short[] chunk = new short[readChunk];

                    try {
                        synchronized (recordLock) {
                            if (activeRecord != rec || !active.get() || !sessionActive.get() || sessionGen.get() != myGen) {
                                return;
                            }
                            rec.startRecording();
                        }
                        if (rec.getRecordingState() != AudioRecord.RECORDSTATE_RECORDING) {
                            sessionActive.set(false);
                            if (sessionGen.get() == myGen) {
                                active.set(false);
                                if (cb != null) cb.onError(UiStrings.errMicStart(safeLang));
                            }
                            return;
                        }
                        while (active.get() && sessionActive.get() && sessionGen.get() == myGen) {
                            int n = rec.read(chunk, 0, chunk.length);
                            if (sessionGen.get() != myGen) break;
                            if (n > 0) {
                                double sumSq = 0.0;
                                float pk = 0f;
                                for (int i = 0; i < n; ++i) {
                                    float fv = chunk[i] * (1.0f / 32768.0f);
                                    float av = Math.abs(fv);
                                    if (av > pk) pk = av;
                                    sumSq += (double) fv * (double) fv;
                                }
                                int curLen = 0;
                                boolean stillMine;
                                synchronized (LiveRecorder.this) {
                                    stillMine = (sessionGen.get() == myGen && active.get() && sessionActive.get());
                                    if (stillMine) {
                                        fastRms = (float) Math.sqrt(sumSq / n);
                                        fastPeak = pk;
                                        if (pcmLen + n > pcmBuf.length && pcmBuf.length < maxCap) {
                                            int nextCap = Math.min(maxCap, Math.max(pcmBuf.length * 2, pcmLen + n));
                                            pcmBuf = Arrays.copyOf(pcmBuf, nextCap);
                                        }
                                        int canCopy = Math.min(n, pcmBuf.length - pcmLen);
                                        if (canCopy > 0) {
                                            System.arraycopy(chunk, 0, pcmBuf, pcmLen, canCopy);
                                            pcmLen += canCopy;
                                        }
                                        curLen = pcmLen;
                                    }
                                }
                                if (!stillMine) break;
                                if (curLen >= maxCap || (autoStopSec > 0 && curLen >= sr * autoStopSec)) {
                                    sessionActive.set(false);
                                    if (sessionGen.get() == myGen && active.compareAndSet(true, false)) {
                                        if (cb != null) cb.onAutoStopTriggered();
                                    }
                                    break;
                                }
                            } else if (n < 0) {
                                if (sessionGen.get() == myGen && active.compareAndSet(true, false) && cb != null) {
                                    cb.onError(String.format(Locale.US, UiStrings.errMicReadFmt(safeLang), n));
                                }
                                break;
                            }
                        }
                    } catch (Throwable t) {
                        sessionActive.set(false);
                        if (sessionGen.get() == myGen && active.compareAndSet(true, false) && cb != null) {
                            cb.onError("Live recording error: " + t.getMessage());
                        }
                    } finally {
                        sessionActive.set(false);
                        if (sessionGen.get() == myGen) {
                            active.set(false);
                            fastRms = 0f;
                            fastPeak = 0f;
                        }
                        synchronized (recordLock) {
                            if (activeRecord == rec) {
                                activeRecord = null;
                            }
                            try { rec.stop(); } catch (Exception ignored) {}
                            if (sessionNs != null) {
                                try { sessionNs.release(); } catch (Throwable ignored) {}
                            }
                            if (sessionAec != null) {
                                try { sessionAec.release(); } catch (Throwable ignored) {}
                            }
                            try { rec.release(); } catch (Exception ignored) {}
                        }
                    }
                }
            }, "VgaLiveCapture");

            // 2. Decoupled Asynchronous Live-Preview DSP Thread (analyzes rolling 3.0s window off the capture path)
            final Thread analyzerThread = new Thread(new Runnable() {
                @Override
                public void run() {
                    try {
                        android.os.Process.setThreadPriority(
                            android.os.Process.THREAD_PRIORITY_DEFAULT + android.os.Process.THREAD_PRIORITY_LESS_FAVORABLE
                        );
                    } catch (Throwable ignored) {}

                    final int hopNative = Math.max(1, (int) Math.round(sr * 0.020));
                    final int lookahead = (int) Math.ceil(sr * (580.0 / 16000.0));
                    final int tailMax = sr * 3;
                    double[] pitchHist = new double[240];
                    double[] probHist = new double[240];
                    Arrays.fill(pitchHist, Double.NaN);
                    Arrays.fill(probHist, 50.0);
                    int histLen = 0;
                    double cumulativeVoicedS = 0.0;
                    int countedUpTo = 0;
                    int lastSeenLen = 0;
                    boolean hadVoicedSpeech = false;
                    double lastVoicedFemPct = 50.0;
                    double lastVoicedMalePct = 50.0;
                    double lastVoicedMedF0 = -1.0;
                    double lastVoicedVtlCm = -1.0;

                    while (active.get() && sessionActive.get() && sessionGen.get() == myGen) {
                        long tStartMs = System.currentTimeMillis();
                        int curLen = 0;
                        int tailStart = 0;
                        short[] copyForEval = null;
                        short[] deltaSlice = null;

                        synchronized (LiveRecorder.this) {
                            if (sessionGen.get() != myGen) break;
                            curLen = pcmLen;
                            if (curLen >= sr / 8 && curLen > lastSeenLen) {
                                lastSeenLen = curLen;
                                tailStart = Math.max(0, curLen - tailMax);
                                copyForEval = Arrays.copyOfRange(pcmBuf, tailStart, curLen);
                                if (tailStart == 0) {
                                    countedUpTo = Math.max(0, ((curLen - lookahead) / hopNative) * hopNative);
                                } else {
                                    int kFrames = (curLen - lookahead - countedUpTo) / hopNative;
                                    if (kFrames > 0) {
                                        int deltaEnd = countedUpTo + kFrames * hopNative + lookahead;
                                        if (deltaEnd <= curLen) {
                                            deltaSlice = Arrays.copyOfRange(pcmBuf, countedUpTo, deltaEnd);
                                            countedUpTo += kFrames * hopNative;
                                        }
                                    }
                                }
                            }
                        }

                        if (copyForEval != null && active.get() && sessionGen.get() == myGen) {
                            double[] snap = NativeBridge.nativeEvalLiveBuffer(
                                copyForEval, copyForEval.length, sr, noiseGateMult
                            );
                            if (snap != null && snap.length >= 2) {
                                snap[0] = (double) curLen / (double) sr;
                                if (tailStart == 0) {
                                    cumulativeVoicedS = snap[1];
                                } else {
                                    if (deltaSlice != null) {
                                        double tailPeak = 1e-6;
                                        for (int i = 0; i < copyForEval.length; ++i) {
                                            double av = Math.abs(copyForEval[i] / 32768.0);
                                            if (av > tailPeak) tailPeak = av;
                                        }
                                        cumulativeVoicedS += NativeBridge.nativeCountVoicedSec(
                                            deltaSlice, deltaSlice.length, sr, tailPeak, noiseGateMult
                                        );
                                    }
                                    snap[1] = cumulativeVoicedS;
                                }
                            }
                            if (snap != null && snap.length >= 13) {
                                if (snap[12] > 0.5) {
                                    hadVoicedSpeech = true;
                                    lastVoicedFemPct = snap[10];
                                    lastVoicedMalePct = snap[11];
                                    if (snap[4] > 0.0) lastVoicedMedF0 = snap[4];
                                    if (snap[8] > 0.0) lastVoicedVtlCm = snap[8];
                                } else if (hadVoicedSpeech) {
                                    snap[10] = lastVoicedFemPct;
                                    snap[11] = lastVoicedMalePct;
                                    if (snap[4] <= 0.0 && lastVoicedMedF0 > 0.0) snap[4] = lastVoicedMedF0;
                                    if (snap[8] <= 0.0 && lastVoicedVtlCm > 0.0) snap[8] = lastVoicedVtlCm;
                                }
                            }
                            double f0 = (snap != null && snap.length > 3) ? snap[3] : -1.0;
                            double pf = (snap != null && snap.length > 10) ? snap[10] : 50.0;
                            if (histLen < 240) {
                                pitchHist[histLen] = (f0 > 0.0) ? f0 : Double.NaN;
                                probHist[histLen] = pf;
                                histLen++;
                            } else {
                                System.arraycopy(pitchHist, 1, pitchHist, 0, 239);
                                System.arraycopy(probHist, 1, probHist, 0, 239);
                                pitchHist[239] = (f0 > 0.0) ? f0 : Double.NaN;
                                probHist[239] = pf;
                            }
                            if (active.get() && sessionActive.get() && sessionGen.get() == myGen && cb != null && snap != null) {
                                cb.onSnapshot(
                                    snap,
                                    Arrays.copyOf(pitchHist, histLen), histLen,
                                    Arrays.copyOf(probHist, histLen), sr
                                );
                            }
                        }

                        long elapsedMs = System.currentTimeMillis() - tStartMs;
                        long sleepMs = Math.max(25L, 140L - elapsedMs);
                        if (!active.get() || !sessionActive.get() || sessionGen.get() != myGen) break;
                        try {
                            Thread.sleep(sleepMs);
                        } catch (InterruptedException ie) {
                            break;
                        }
                    }
                }
            }, "VgaLiveAnalyzer");

            synchronized (this) {
                thread = capThread;
                evalThread = analyzerThread;
            }
            capThread.start();
            analyzerThread.start();
            return true;
        }

        private void stopActiveRecordNow() {
            synchronized (recordLock) {
                if (activeRecord != null) {
                    try {
                        activeRecord.stop();
                    } catch (Throwable ignored) {}
                }
            }
        }

        private void joinThreads() {
            Thread capT;
            Thread evT;
            synchronized (this) {
                capT = thread;
                evT = evalThread;
            }
            stopActiveRecordNow();
            if (evT != null && evT != Thread.currentThread()) evT.interrupt();
            if (capT != null && capT != Thread.currentThread()) {
                try { capT.join(450); } catch (InterruptedException ignored) { Thread.currentThread().interrupt(); }
            }
            if (evT != null && evT != Thread.currentThread()) {
                try { evT.join(250); } catch (InterruptedException ignored) { Thread.currentThread().interrupt(); }
            }
            synchronized (this) {
                if (thread == capT && (capT == null || !capT.isAlive())) thread = null;
                if (evalThread == evT && (evT == null || !evT.isAlive())) evalThread = null;
            }
        }

        public void stopAndDiscard() {
            sessionGen.incrementAndGet();
            active.set(false);
            joinThreads();
            synchronized (this) {
                pcmBuf = new short[0];
                pcmLen = 0;
            }
        }

        public AudioMediaHelper.DecodedPcm stopAndExtract() {
            sessionGen.incrementAndGet();
            active.set(false);
            joinThreads();
            synchronized (this) {
                float[] flt = new float[pcmLen];
                for (int i = 0; i < pcmLen; ++i) {
                    flt[i] = pcmBuf[i] / 32768.0f;
                }
                int sr = sampleRate;
                pcmBuf = new short[0];
                pcmLen = 0;
                double durS = (sr > 0) ? ((double) flt.length / (double) sr) : 0.0;
                return new AudioMediaHelper.DecodedPcm(flt, sr, 1, sr * 16, durS, "live_wav", "pcm_s16");
            }
        }

        public boolean isRecording() {
            return active.get();
        }
    }

    public static final class AudioPlayer {
        public interface CompletionListener {
            void onFinished(boolean naturalEnd);
        }

        private final Object trackLock = new Object();
        private final AtomicBoolean playing = new AtomicBoolean(false);
        private final AtomicInteger sessionSeq = new AtomicInteger(0);
        private final AtomicInteger pendingSeekSample = new AtomicInteger(-1);
        private volatile AudioTrack activeTrack;
        private volatile short[] activePcm;
        private volatile int activeSr = 44100;
        private volatile int totalSamples = 0;
        private volatile int anchorSample = 0;
        private volatile long headBaseFrames = 0L;
        private volatile long fallbackAnchorNs = 0L;
        private volatile Thread thread;

        public void updatePcmSource(short[] pcm) {
            if (pcm != null && pcm.length == totalSamples) {
                double curSec = getCurrentPositionSec();
                activePcm = pcm;
                if (playing.get()) {
                    seekToSec(curSec);
                }
            }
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

        public void seekToSec(double targetSec) {
            int n = totalSamples;
            int sr = activeSr;
            if (n <= 0 || sr <= 0) return;
            int sIdx = (int) Math.round(targetSec * sr);
            if (sIdx < 0) sIdx = 0;
            if (sIdx >= n) sIdx = n - 1;
            if (!playing.get()) {
                anchorSample = sIdx;
                return;
            }
            pendingSeekSample.set(sIdx);
            synchronized (trackLock) {
                trackLock.notifyAll();
            }
        }

        @SuppressWarnings("deprecation")
        public void playFrom(final Context ctx, final short[] pcm, final int sampleRate,
                             final double startSec, final CompletionListener onDone) {
            stop();
            if (pcm == null || pcm.length == 0 || sampleRate <= 0) {
                if (onDone != null) onDone.onFinished(true);
                return;
            }
            final int mySession = sessionSeq.incrementAndGet();
            final int pcmLen = pcm.length;
            int initSample = (int) Math.round(startSec * sampleRate);
            if (initSample < 0) initSample = 0;
            if (initSample >= pcmLen) initSample = 0;

            activePcm = pcm;
            activeSr = sampleRate;
            totalSamples = pcmLen;
            anchorSample = initSample;
            pendingSeekSample.set(-1);
            fallbackAnchorNs = 0L;
            playing.set(true);

            final int startOff = initSample;
            final Thread playThread = new Thread(new Runnable() {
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
                    AudioFocusRequest focusReq = null;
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
                        int targetB = ((sampleRate * 80) / 100) * 2; // ~800ms deep ring buffer for zero-underrun playback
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
                        if (track.getState() != AudioTrack.STATE_INITIALIZED) {
                            return;
                        }
                        if (!playing.get() || mySession != sessionSeq.get()) {
                            return;
                        }
                        if (am != null) {
                            try {
                                if (Build.VERSION.SDK_INT >= 26) {
                                    focusReq = new AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN_TRANSIENT)
                                        .setAudioAttributes(attrs)
                                        .setOnAudioFocusChangeListener(focusListener)
                                        .build();
                                    focusGranted = (am.requestAudioFocus(focusReq) == AudioManager.AUDIOFOCUS_REQUEST_GRANTED);
                                } else {
                                    focusGranted = (am.requestAudioFocus(focusListener, AudioManager.STREAM_MUSIC,
                                        AudioManager.AUDIOFOCUS_GAIN_TRANSIENT) == AudioManager.AUDIOFOCUS_REQUEST_GRANTED);
                                }
                            } catch (Exception ignored) {}
                        }

                        int off = startOff;
                        final int chunkSamples = 4096;
                        synchronized (trackLock) {
                            if (!playing.get() || mySession != sessionSeq.get()) {
                                return;
                            }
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
                                    if (!playing.get() || mySession != sessionSeq.get()) {
                                        break;
                                    }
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
                                long drainStartMs = System.currentTimeMillis();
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
                                    if (System.currentTimeMillis() - drainStartMs >= maxDrainMs) break;
                                    synchronized (trackLock) {
                                        if (!playing.get() || mySession != sessionSeq.get() || pendingSeekSample.get() >= 0) {
                                            continue;
                                        }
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
                                    if (!playing.get() || mySession != sessionSeq.get() || pendingSeekSample.get() >= 0) {
                                        continue;
                                    }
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
                                if (Build.VERSION.SDK_INT >= 26 && focusReq != null) {
                                    am.abandonAudioFocusRequest(focusReq);
                                } else {
                                    am.abandonAudioFocus(focusListener);
                                }
                            } catch (Exception ignored) {}
                        }
                        if (onDone != null && mySession == sessionSeq.get()) {
                            onDone.onFinished(naturalEnd);
                        }
                    }
                }
            }, "VgaAudioPlayer");
            synchronized (this) {
                thread = playThread;
            }
            playThread.start();
        }

        public void stop() {
            double curPos = getCurrentPositionSec();
            int sr = activeSr;
            int n = totalSamples;
            sessionSeq.incrementAndGet();
            playing.set(false);
            pendingSeekSample.set(-1);
            if (sr > 0 && n > 0) {
                anchorSample = Math.max(0, Math.min(n - 1, (int) Math.round(curPos * sr)));
            }
            synchronized (trackLock) {
                trackLock.notifyAll();
            }
            Thread tThread;
            synchronized (this) {
                tThread = thread;
            }
            if (tThread != null && tThread != Thread.currentThread()) {
                tThread.interrupt();
                try { tThread.join(450); } catch (InterruptedException ignored) { Thread.currentThread().interrupt(); }
                synchronized (this) {
                    if (thread == tThread && !tThread.isAlive()) thread = null;
                }
            }
        }

        public void resetPosition() {
            anchorSample = 0;
            pendingSeekSample.set(-1);
        }

        public boolean isPlaying() {
            return playing.get();
        }
    }
}
