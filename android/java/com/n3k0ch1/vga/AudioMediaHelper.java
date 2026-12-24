package com.n3k0ch1.vga;

import android.content.ContentResolver;
import android.content.ContentValues;
import android.content.Context;
import android.content.res.AssetFileDescriptor;
import android.database.Cursor;
import android.media.AudioFormat;
import android.media.MediaCodec;
import android.media.MediaExtractor;
import android.media.MediaFormat;
import android.net.Uri;
import android.os.Build;
import android.os.Environment;
import android.os.ParcelFileDescriptor;
import android.provider.MediaStore;
import android.provider.OpenableColumns;
import android.system.ErrnoException;
import android.system.OsConstants;

import java.io.BufferedInputStream;
import java.io.BufferedOutputStream;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileNotFoundException;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.util.Arrays;
import java.util.Locale;

public final class AudioMediaHelper {
    public static final int IO_BUFFER_BYTES = 131072; // 128 KB buffered I/O (>= 64 KB)
    private static final int MAX_FILE_BYTES = 80 * 1024 * 1024;
    private static final int MAX_ANALYZE_SECONDS = 90;
    private static final int PCM_24BIT_PACKED = 21;
    private static final int PCM_32BIT = 22;

    public static final class DecodedPcm {
        public final float[] pcm;
        public final int sampleRate;
        public final int channels;
        public final int bitRate;
        public final double totalDurationS;
        public final String formatName;
        public final String codecName;

        public DecodedPcm(float[] pcm, int sampleRate, int channels, int bitRate,
                          double totalDurationS, String formatName, String codecName) {
            this.pcm = pcm;
            this.sampleRate = sampleRate;
            this.channels = channels;
            this.bitRate = bitRate;
            this.totalDurationS = totalDurationS;
            this.formatName = formatName;
            this.codecName = codecName;
        }
    }

    private static String codecNameFromMime(String mime) {
        if (mime == null) return "audio";
        if ("audio/mp4a-latm".equalsIgnoreCase(mime)) return "aac";
        if ("audio/opus".equalsIgnoreCase(mime)) return "opus";
        if ("audio/3gpp".equalsIgnoreCase(mime)) return "amr_nb";
        if ("audio/amr-wb".equalsIgnoreCase(mime)) return "amr_wb";
        if ("audio/mpeg".equalsIgnoreCase(mime)) return "mp3";
        if ("audio/flac".equalsIgnoreCase(mime)) return "flac";
        if ("audio/vorbis".equalsIgnoreCase(mime)) return "vorbis";
        if ("audio/raw".equalsIgnoreCase(mime)) return "pcm";
        return mime.replace("audio/", "");
    }

    /** Non-IPC immediate label safe to call on the UI thread before background ContentResolver query. */
    public static String quickUriLabel(Uri uri) {
        if (uri == null) return "audio";
        String seg = uri.getLastPathSegment();
        if (seg == null || seg.isEmpty()) return "audio";
        int slash = Math.max(seg.lastIndexOf('/'), seg.lastIndexOf('\\'));
        if (slash >= 0 && slash + 1 < seg.length()) seg = seg.substring(slash + 1);
        int colon = seg.lastIndexOf(':');
        if (colon >= 0 && colon + 1 < seg.length()) seg = seg.substring(colon + 1);
        return seg.isEmpty() ? "audio" : seg;
    }

    public static String resolveDisplayName(Context ctx, Uri uri) {
        if (uri == null) return "audio";
        try {
            validateReadableUri(ctx, uri);
        } catch (Throwable ignored) {
            return "audio";
        }
        String name = null;
        String scheme = uri.getScheme();
        if ("content".equalsIgnoreCase(scheme)) {
            try (Cursor c = ctx.getContentResolver().query(
                    uri, new String[]{OpenableColumns.DISPLAY_NAME}, null, null, null)) {
                if (c != null && c.moveToFirst()) {
                    int idx = c.getColumnIndex(OpenableColumns.DISPLAY_NAME);
                    if (idx >= 0) name = c.getString(idx);
                }
            } catch (Throwable ignored) {}
        } else if ("file".equalsIgnoreCase(scheme) || scheme == null) {
            String path = uri.getPath();
            if (path != null && !path.isEmpty()) {
                name = new File(path).getName();
            }
        }
        if (name == null || name.isEmpty()) {
            name = uri.getLastPathSegment();
        }
        if (name == null || name.isEmpty()) return "audio";
        int slash = Math.max(name.lastIndexOf('/'), name.lastIndexOf('\\'));
        if (slash >= 0 && slash + 1 < name.length()) name = name.substring(slash + 1);
        return name.isEmpty() ? "audio" : name;
    }

    public static boolean isPermissionDeniedError(Throwable t) {
        Throwable cur = t;
        int depth = 0;
        while (cur != null && depth++ < 8) {
            if (cur instanceof SecurityException) return true;
            if (cur instanceof ErrnoException) {
                int err = ((ErrnoException) cur).errno;
                if (err == OsConstants.EACCES || err == OsConstants.EPERM) return true;
            }
            String msg = cur.getMessage();
            if (msg != null) {
                String up = msg.toUpperCase(Locale.US);
                if (up.contains("EACCES") || up.contains("EPERM") || up.contains("PERMISSION DENI")) {
                    return true;
                }
            }
            cur = cur.getCause();
        }
        return false;
    }

    public static boolean isFileMissingError(Throwable t) {
        Throwable cur = t;
        int depth = 0;
        while (cur != null && depth++ < 8) {
            if (cur instanceof ErrnoException && ((ErrnoException) cur).errno == OsConstants.ENOENT) {
                return true;
            }
            String msg = cur.getMessage();
            if (msg != null) {
                String up = msg.toUpperCase(Locale.US);
                if (up.contains("ENOENT") || up.contains("NO SUCH FILE") || up.contains("FILE NOT FOUND")) {
                    return true;
                }
            }
            cur = cur.getCause();
        }
        return (t instanceof FileNotFoundException) && !isPermissionDeniedError(t);
    }

    public static String formatUriErrorForUser(Throwable t) {
        if (isPermissionDeniedError(t)) {
            return "Android blocked direct access to this file path. Please use Open Audio to pick it.";
        }
        if (isFileMissingError(t)) {
            return "Audio file could not be found or opened.";
        }
        String msg = (t != null) ? t.getMessage() : null;
        if (msg == null || msg.trim().isEmpty() || "null".equalsIgnoreCase(msg.trim())) {
            return "Audio file could not be read.";
        }
        return msg.trim();
    }

    private static boolean isInternalAuthority(Context ctx, String candidate) {
        if (candidate == null || candidate.isEmpty()) return false;
        String low = candidate.toLowerCase(Locale.US);
        int at = low.lastIndexOf('@');
        if (at >= 0) low = low.substring(at + 1);
        int colon = low.indexOf(':');
        if (colon >= 0) low = low.substring(0, colon);
        if (low.equals(VgaShareProvider.AUTHORITY.toLowerCase(Locale.US))) {
            return true;
        }
        if (ctx != null) {
            String pkg = ctx.getPackageName().toLowerCase(Locale.US);
            if (low.equals(pkg) || low.startsWith(pkg + ".")) {
                return true;
            }
        }
        return false;
    }

    private static boolean isPathEqualOrUnder(String path, String dir) {
        return path.equals(dir) || path.startsWith(dir + File.separator);
    }

    /** Enforce strict URI confinement against confused-deputy reads of app-private files or own provider. */
    private static void validateReadableUri(Context ctx, Uri uri) throws IOException {
        if (uri == null) throw new FileNotFoundException("Empty audio URI.");
        String scheme = uri.getScheme();
        if ("content".equalsIgnoreCase(scheme)) {
            if (isInternalAuthority(ctx, uri.getAuthority()) || isInternalAuthority(ctx, uri.getHost())) {
                throw new SecurityException("Access to internal app provider URI is not allowed.");
            }
            return;
        }
        if ("file".equalsIgnoreCase(scheme) || (scheme == null && uri.getPath() != null && uri.getPath().startsWith("/"))) {
            String path = uri.getPath();
            if (path == null || path.trim().isEmpty()) {
                throw new FileNotFoundException("Empty file URI path.");
            }
            File canon = new File(path).getCanonicalFile();
            String cp = canon.getPath();
            if (isPathEqualOrUnder(cp, "/proc")
                    || isPathEqualOrUnder(cp, "/sys")
                    || isPathEqualOrUnder(cp, "/dev")) {
                throw new SecurityException("Access to system pseudo-filesystem path is not allowed.");
            }
            // Reject all Android app-private sandbox trees including Android 11+ bind-mount aliases
            if (isPathEqualOrUnder(cp, "/data/data")
                    || isPathEqualOrUnder(cp, "/data/user")
                    || isPathEqualOrUnder(cp, "/data/user_de")
                    || isPathEqualOrUnder(cp, "/data_mirror")) {
                throw new SecurityException("Access to app-private sandbox file is not allowed.");
            }
            if (ctx != null) {
                File dataDir = (Build.VERSION.SDK_INT >= 24)
                    ? ctx.getDataDir()
                    : (ctx.getFilesDir() != null ? ctx.getFilesDir().getParentFile() : null);
                if (dataDir != null) {
                    String dp = dataDir.getCanonicalFile().getPath();
                    if (isPathEqualOrUnder(cp, dp)) {
                        throw new SecurityException("Access to app-private sandbox file is not allowed.");
                    }
                }
                if (Build.VERSION.SDK_INT >= 24) {
                    try {
                        Context deCtx = ctx.createDeviceProtectedStorageContext();
                        File deDir = (deCtx != null) ? deCtx.getDataDir() : null;
                        if (deDir != null && isPathEqualOrUnder(cp, deDir.getCanonicalFile().getPath())) {
                            throw new SecurityException("Access to app-private sandbox file is not allowed.");
                        }
                    } catch (Throwable ignored) {}
                }
            }
            return;
        }
        throw new IOException("Unsupported URI scheme: " + scheme);
    }

    private static File resolveLocalFileUri(Context ctx, Uri uri) throws IOException {
        validateReadableUri(ctx, uri);
        String path = (uri != null) ? uri.getPath() : null;
        if (path == null || path.trim().isEmpty()) {
            throw new FileNotFoundException("Empty file URI path.");
        }
        File f = new File(path).getCanonicalFile();
        if (!f.exists()) {
            // Throw explicit EACCES if existing parent directory cannot be traversed under Scoped Storage
            File parent = f.getParentFile();
            if (parent != null && parent.exists() && (!parent.canExecute() && !parent.canRead())) {
                throw new SecurityException("EACCES: Direct file path blocked by Android Scoped Storage");
            }
            throw new FileNotFoundException("ENOENT: File does not exist: " + f.getName());
        }
        if (!f.isFile()) {
            throw new IOException("Selected path is not a regular audio file.");
        }
        if (!f.canRead()) {
            throw new SecurityException("EACCES: Permission denied reading file path");
        }
        return f;
    }

    public static InputStream openUriInputStream(Context ctx, Uri uri) throws IOException {
        validateReadableUri(ctx, uri);
        String scheme = uri.getScheme();
        if ("file".equalsIgnoreCase(scheme) || (scheme == null && uri.getPath() != null && uri.getPath().startsWith("/"))) {
            File f = resolveLocalFileUri(ctx, uri);
            return new FileInputStream(f);
        }
        if ("content".equalsIgnoreCase(scheme)) {
            InputStream is = ctx.getContentResolver().openInputStream(uri);
            if (is == null) throw new FileNotFoundException("Could not open audio stream.");
            return is;
        }
        throw new IOException("Unsupported URI scheme: " + scheme);
    }

    public static ParcelFileDescriptor openUriFileDescriptor(Context ctx, Uri uri) throws IOException {
        validateReadableUri(ctx, uri);
        String scheme = uri.getScheme();
        if ("file".equalsIgnoreCase(scheme) || (scheme == null && uri.getPath() != null && uri.getPath().startsWith("/"))) {
            File f = resolveLocalFileUri(ctx, uri);
            return ParcelFileDescriptor.open(f, ParcelFileDescriptor.MODE_READ_ONLY);
        }
        if ("content".equalsIgnoreCase(scheme)) {
            ParcelFileDescriptor pfd = ctx.getContentResolver().openFileDescriptor(uri, "r");
            if (pfd == null) throw new FileNotFoundException("Cannot open file descriptor for media decode.");
            return pfd;
        }
        throw new IOException("Unsupported URI scheme: " + scheme);
    }

    private static long queryUriExactLength(Context ctx, Uri uri) {
        if (uri == null) return -1L;
        try {
            validateReadableUri(ctx, uri);
        } catch (Throwable ignored) {
            return -1L;
        }
        String scheme = uri.getScheme();
        if ("file".equalsIgnoreCase(scheme) || scheme == null) {
            String p = uri.getPath();
            if (p != null) {
                long len = new File(p).length();
                if (len > 0L) return len;
            }
        } else if ("content".equalsIgnoreCase(scheme)) {
            try (AssetFileDescriptor afd = ctx.getContentResolver().openAssetFileDescriptor(uri, "r")) {
                if (afd != null && afd.getLength() > 0L) {
                    return afd.getLength();
                }
            } catch (Throwable ignored) {}
            try (Cursor c = ctx.getContentResolver().query(
                    uri, new String[]{OpenableColumns.SIZE}, null, null, null)) {
                if (c != null && c.moveToFirst()) {
                    int idx = c.getColumnIndex(OpenableColumns.SIZE);
                    if (idx >= 0 && !c.isNull(idx)) {
                        long sz = c.getLong(idx);
                        if (sz > 0L) return sz;
                    }
                }
            } catch (Throwable ignored) {}
        }
        return -1L;
    }

    /** Writes an entire byte[] payload using a >= 64 KB BufferedOutputStream in 64 KB chunks. */
    public static void writeBytesBuffered(OutputStream rawOut, byte[] data) throws IOException {
        if (rawOut == null) throw new IOException("Null output stream");
        if (data == null) return;
        BufferedOutputStream bos = (rawOut instanceof BufferedOutputStream)
            ? (BufferedOutputStream) rawOut
            : new BufferedOutputStream(rawOut, IO_BUFFER_BYTES);
        int off = 0;
        final int step = 65536;
        while (off < data.length) {
            int n = Math.min(step, data.length - off);
            bos.write(data, off, n);
            off += n;
        }
        bos.flush();
    }

    public static void writeBytesToFile(File outFile, byte[] data) throws IOException {
        File parent = outFile.getParentFile();
        if (parent != null && !parent.exists()) {
            parent.mkdirs();
        }
        File tmp = File.createTempFile("vga_exp_", ".tmp", parent);
        boolean renamed = false;
        try {
            try (FileOutputStream fos = new FileOutputStream(tmp);
                 BufferedOutputStream bos = new BufferedOutputStream(fos, IO_BUFFER_BYTES)) {
                writeBytesBuffered(bos, data);
            }
            if (outFile.exists() && !outFile.delete()) {
                // Fallback direct overwrite if delete blocked
                try (FileOutputStream fos = new FileOutputStream(outFile);
                     BufferedOutputStream bos = new BufferedOutputStream(fos, IO_BUFFER_BYTES)) {
                    writeBytesBuffered(bos, data);
                }
                renamed = true;
            } else {
                renamed = tmp.renameTo(outFile);
                if (!renamed) {
                    try (FileOutputStream fos = new FileOutputStream(outFile);
                         BufferedOutputStream bos = new BufferedOutputStream(fos, IO_BUFFER_BYTES)) {
                        writeBytesBuffered(bos, data);
                    }
                    renamed = true;
                }
            }
        } finally {
            if (tmp.exists()) {
                tmp.delete();
            }
        }
    }

    public static void writeBytesToUri(Context ctx, Uri uri, byte[] data) throws IOException {
        ContentResolver cr = ctx.getContentResolver();
        OutputStream raw = null;
        try {
            raw = cr.openOutputStream(uri, "wt");
        } catch (Throwable ignored) {
            raw = null;
        }
        if (raw == null) {
            raw = cr.openOutputStream(uri);
        }
        if (raw == null) {
            throw new IOException("Cannot open destination URI for writing.");
        }
        try (OutputStream base = raw;
             BufferedOutputStream bos = new BufferedOutputStream(base, IO_BUFFER_BYTES)) {
            writeBytesBuffered(bos, data);
        }
    }

    /** Permissionless Android 10+ (API 29+) MediaStore Downloads fallback when SAF picker is absent. */
    public static Uri saveToDownloadsMediaStore(Context ctx, String displayName, String mimeType, byte[] data) throws IOException {
        if (Build.VERSION.SDK_INT < 29) {
            throw new IOException("MediaStore.Downloads requires Android 10+.");
        }
        ContentResolver cr = ctx.getContentResolver();
        ContentValues cv = new ContentValues();
        cv.put(MediaStore.MediaColumns.DISPLAY_NAME, displayName);
        cv.put(MediaStore.MediaColumns.MIME_TYPE, mimeType);
        cv.put(MediaStore.MediaColumns.RELATIVE_PATH, Environment.DIRECTORY_DOWNLOADS);
        cv.put(MediaStore.MediaColumns.IS_PENDING, 1);

        Uri itemUri = cr.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, cv);
        if (itemUri == null) {
            throw new IOException("Could not create Downloads entry.");
        }
        boolean ok = false;
        try {
            writeBytesToUri(ctx, itemUri, data);
            ContentValues done = new ContentValues();
            done.put(MediaStore.MediaColumns.IS_PENDING, 0);
            cr.update(itemUri, done, null, null);
            ok = true;
            return itemUri;
        } finally {
            if (!ok) {
                try { cr.delete(itemUri, null, null); } catch (Throwable ignored) {}
            }
        }
    }

    private static boolean containsAscii(byte[] buf, int len, String needle) {
        int nLen = needle.length();
        if (len < nLen) return false;
        for (int i = 0; i <= len - nLen; ++i) {
            boolean match = true;
            for (int j = 0; j < nLen; ++j) {
                if ((buf[i + j] & 0xFF) != (needle.charAt(j) & 0xFF)) {
                    match = false;
                    break;
                }
            }
            if (match) return true;
        }
        return false;
    }

    /**
     * Sniffs the first 128 header bytes without loading the whole file into memory.
     * Throws IOException/SecurityException immediately if the URI itself cannot be opened (e.g. EACCES).
     */
    public static boolean probeNativeContainer(Context ctx, Uri uri) throws IOException {
        try (InputStream is = openUriInputStream(ctx, uri)) {
            byte[] hdr = new byte[128];
            int off = 0;
            while (off < hdr.length) {
                int r = is.read(hdr, off, hdr.length - off);
                if (r <= 0) break;
                off += r;
            }
            if (off >= 12 && hdr[0] == 'R' && hdr[1] == 'I' && hdr[2] == 'F' && hdr[3] == 'F'
                    && hdr[8] == 'W' && hdr[9] == 'A' && hdr[10] == 'V' && hdr[11] == 'E') {
                return true;
            }
            if (off >= 4 && hdr[0] == 'f' && hdr[1] == 'L' && hdr[2] == 'a' && hdr[3] == 'C') {
                return true;
            }
            if (off >= 4 && hdr[0] == 'O' && hdr[1] == 'g' && hdr[2] == 'g' && hdr[3] == 'S') {
                if (containsAscii(hdr, off, "OpusHead")) return false;
                return containsAscii(hdr, off, "vorbis");
            }
            if (off >= 3 && hdr[0] == 'I' && hdr[1] == 'D' && hdr[2] == '3') {
                return off >= 10 && (hdr[3] == 2 || hdr[3] == 3 || hdr[3] == 4);
            }
            if (off >= 4 && (hdr[0] & 0xFF) == 0xFF && (hdr[1] & 0xE0) == 0xE0) {
                int ver = (hdr[1] >> 3) & 0x03;
                int lyr = (hdr[1] >> 1) & 0x03;
                int br  = (hdr[2] >> 4) & 0x0F;
                int sri = (hdr[2] >> 2) & 0x03;
                if (ver != 1 && lyr != 0 && br != 0 && br != 15 && sri != 3) {
                    return true;
                }
            }
            return false;
        }
    }

    public static byte[] readUriBytes(Context ctx, Uri uri) throws IOException {
        validateReadableUri(ctx, uri);
        long exactLen = queryUriExactLength(ctx, uri);
        if (exactLen > MAX_FILE_BYTES) {
            throw new IOException("Audio file is larger than 80 MB limit.");
        }
        int sizeHint = (exactLen > 0L)
            ? (int) Math.max(65536L, Math.min((long) MAX_FILE_BYTES, exactLen))
            : 131072;
        try (InputStream raw = openUriInputStream(ctx, uri);
             BufferedInputStream bis = new BufferedInputStream(raw, IO_BUFFER_BYTES)) {
            ByteArrayOutputStream bos = new ByteArrayOutputStream(sizeHint);
            byte[] buf = new byte[IO_BUFFER_BYTES];
            int total = 0;
            int n;
            while ((n = bis.read(buf)) > 0) {
                total += n;
                if (total > MAX_FILE_BYTES) {
                    throw new IOException("Audio file is larger than 80 MB limit.");
                }
                bos.write(buf, 0, n);
            }
            return bos.toByteArray();
        }
    }

    public static DecodedPcm decodeWithMediaCodec(Context ctx, Uri uri, String extHint, String langCode) throws Exception {
        validateReadableUri(ctx, uri);
        MediaExtractor extractor = new MediaExtractor();
        MediaCodec codec = null;
        AssetFileDescriptor afd = null;
        ParcelFileDescriptor pfd = null;
        try {
            String scheme = (uri != null) ? uri.getScheme() : null;
            if ("content".equalsIgnoreCase(scheme)) {
                afd = ctx.getContentResolver().openAssetFileDescriptor(uri, "r");
                if (afd == null) {
                    throw new FileNotFoundException("Cannot open asset descriptor for media decode.");
                }
                if (afd.getDeclaredLength() < 0L) {
                    extractor.setDataSource(afd.getFileDescriptor());
                } else {
                    extractor.setDataSource(afd.getFileDescriptor(), afd.getStartOffset(), afd.getDeclaredLength());
                }
            } else {
                pfd = openUriFileDescriptor(ctx, uri);
                extractor.setDataSource(pfd.getFileDescriptor());
            }

            int trackIdx = -1;
            MediaFormat format = null;
            String mime = "";
            for (int i = 0; i < extractor.getTrackCount(); ++i) {
                MediaFormat mf = extractor.getTrackFormat(i);
                String m = mf.getString(MediaFormat.KEY_MIME);
                if (m != null && m.startsWith("audio/")) {
                    trackIdx = i;
                    format = mf;
                    mime = m;
                    break;
                }
            }
            if (trackIdx < 0 || format == null) {
                throw new IOException("No audio track found in selected file.");
            }
            extractor.selectTrack(trackIdx);

            int sampleRate = 44100;
            try {
                if (format.containsKey(MediaFormat.KEY_SAMPLE_RATE)) {
                    sampleRate = format.getInteger(MediaFormat.KEY_SAMPLE_RATE);
                }
            } catch (Throwable ignored) {}
            sampleRate = Math.max(4000, Math.min(384000, sampleRate));
            int channels = 1;
            try {
                if (format.containsKey(MediaFormat.KEY_CHANNEL_COUNT)) {
                    channels = format.getInteger(MediaFormat.KEY_CHANNEL_COUNT);
                }
            } catch (Throwable ignored) {}
            channels = Math.max(1, Math.min(32, channels));
            int bitRate = 0;
            try {
                if (format.containsKey(MediaFormat.KEY_BIT_RATE)) {
                    bitRate = Math.max(0, format.getInteger(MediaFormat.KEY_BIT_RATE));
                }
            } catch (Throwable ignored) {}
            double totalDurS = 0.0;
            try {
                if (format.containsKey(MediaFormat.KEY_DURATION)) {
                    totalDurS = Math.max(0.0, format.getLong(MediaFormat.KEY_DURATION) / 1_000_000.0);
                }
            } catch (Throwable ignored) {}
            String codecName = codecNameFromMime(mime);

            codec = MediaCodec.createDecoderByType(mime);
            codec.configure(format, null, null, 0);
            codec.start();

            int decim = (sampleRate > 48000) ? ((sampleRate + 47999) / 48000) : 1;
            int effSr = Math.max(4000, (int) Math.round((double) sampleRate / (double) decim));
            int maxSamples = Math.max(44100, effSr * MAX_ANALYZE_SECONDS);
            float[] out = new float[Math.min(maxSamples, Math.min(effSr * 16, 44100 * 16))];
            int outLen = 0;
            double decimAcc = 0.0;
            int decimCount = 0;
            int pcmEncoding = AudioFormat.ENCODING_PCM_16BIT;
            boolean sawInputEos = false;
            boolean sawOutputEos = false;
            MediaCodec.BufferInfo info = new MediaCodec.BufferInfo();
            long startMs = System.currentTimeMillis();
            int idleIters = 0;

            while (!sawOutputEos && outLen < maxSamples) {
                if (System.currentTimeMillis() - startMs > 25000L) {
                    break;
                }
                if (!sawInputEos) {
                    int inIdx = codec.dequeueInputBuffer(10000);
                    if (inIdx >= 0) {
                        ByteBuffer inBuf = codec.getInputBuffer(inIdx);
                        int sampleSize = (inBuf != null) ? extractor.readSampleData(inBuf, 0) : -1;
                        if (sampleSize < 0) {
                            codec.queueInputBuffer(inIdx, 0, 0, 0, MediaCodec.BUFFER_FLAG_END_OF_STREAM);
                            sawInputEos = true;
                        } else {
                            codec.queueInputBuffer(inIdx, 0, sampleSize, Math.max(0L, extractor.getSampleTime()), 0);
                            extractor.advance();
                        }
                    }
                }

                int outIdx = codec.dequeueOutputBuffer(info, 10000);
                if (outIdx == MediaCodec.INFO_TRY_AGAIN_LATER) {
                    idleIters++;
                    if (sawInputEos && idleIters > 200) {
                        break;
                    }
                } else if (outIdx == MediaCodec.INFO_OUTPUT_FORMAT_CHANGED) {
                    idleIters = 0;
                    MediaFormat of = codec.getOutputFormat();
                    if (outLen == 0 && of.containsKey(MediaFormat.KEY_SAMPLE_RATE)) {
                        sampleRate = Math.max(4000, Math.min(384000, of.getInteger(MediaFormat.KEY_SAMPLE_RATE)));
                        decim = (sampleRate > 48000) ? ((sampleRate + 47999) / 48000) : 1;
                        effSr = Math.max(4000, (int) Math.round((double) sampleRate / (double) decim));
                        maxSamples = Math.max(44100, effSr * MAX_ANALYZE_SECONDS);
                        decimAcc = 0.0;
                        decimCount = 0;
                    }
                    if (of.containsKey(MediaFormat.KEY_CHANNEL_COUNT)) {
                        try {
                            channels = Math.max(1, Math.min(32, of.getInteger(MediaFormat.KEY_CHANNEL_COUNT)));
                        } catch (Throwable ignored) {}
                    }
                    if (Build.VERSION.SDK_INT >= 24 && of.containsKey(MediaFormat.KEY_PCM_ENCODING)) {
                        try {
                            pcmEncoding = of.getInteger(MediaFormat.KEY_PCM_ENCODING);
                        } catch (Throwable ignored) {}
                    }
                } else if (outIdx < 0) {
                    idleIters++;
                    if (idleIters > 200) break;
                } else {
                    idleIters = 0;
                    ByteBuffer outBuf = codec.getOutputBuffer(outIdx);
                    if (outBuf != null && info.size > 0 && info.offset >= 0 && info.offset <= outBuf.capacity()) {
                        long endLim = (long) info.offset + (long) info.size;
                        int safeLimit = (int) Math.min((long) outBuf.capacity(), endLim);
                        outBuf.clear();
                        outBuf.limit(safeLimit);
                        outBuf.position(info.offset);
                        ByteBuffer dup = outBuf.slice().order(ByteOrder.LITTLE_ENDIAN);
                        int ch = Math.max(1, channels);
                        int bytesPerSample;
                        if (pcmEncoding == AudioFormat.ENCODING_PCM_FLOAT) {
                            bytesPerSample = 4;
                        } else if (pcmEncoding == AudioFormat.ENCODING_PCM_8BIT) {
                            bytesPerSample = 1;
                        } else if (pcmEncoding == PCM_24BIT_PACKED) {
                            bytesPerSample = 3;
                        } else if (pcmEncoding == PCM_32BIT) {
                            bytesPerSample = 4;
                        } else {
                            bytesPerSample = 2;
                        }
                        int frameBytes = bytesPerSample * ch;
                        int frames = dup.remaining() / frameBytes;
                        int maxEmit = (decim <= 1) ? frames : ((decimCount + frames) / decim);
                        int toEmit = Math.min(maxEmit, maxSamples - outLen);
                        if (toEmit > 0 && outLen + toEmit > out.length) {
                            int newCap = Math.min(maxSamples, Math.max(outLen + toEmit, out.length * 2));
                            out = Arrays.copyOf(out, Math.max(newCap, outLen + toEmit));
                        }
                        for (int f = 0; f < frames && outLen < maxSamples; ++f) {
                            if (dup.remaining() < frameBytes) break;
                            double acc = 0.0;
                            for (int c = 0; c < ch; ++c) {
                                if (pcmEncoding == AudioFormat.ENCODING_PCM_FLOAT) {
                                    acc += dup.getFloat();
                                } else if (pcmEncoding == AudioFormat.ENCODING_PCM_8BIT) {
                                    acc += ((dup.get() & 0xFF) - 128) / 128.0;
                                } else if (pcmEncoding == PCM_24BIT_PACKED) {
                                    int b0 = dup.get() & 0xFF;
                                    int b1 = dup.get() & 0xFF;
                                    int b2 = dup.get();
                                    int v = b0 | (b1 << 8) | (b2 << 16);
                                    acc += v / 8388608.0;
                                } else if (pcmEncoding == PCM_32BIT) {
                                    acc += dup.getInt() / 2147483648.0;
                                } else {
                                    acc += dup.getShort() / 32768.0;
                                }
                            }
                            double mono = acc / ch;
                            if (decim <= 1) {
                                out[outLen++] = (float) mono;
                            } else {
                                decimAcc += mono;
                                decimCount++;
                                if (decimCount >= decim) {
                                    out[outLen++] = (float) (decimAcc / decimCount);
                                    decimAcc = 0.0;
                                    decimCount = 0;
                                }
                            }
                        }
                    }
                    codec.releaseOutputBuffer(outIdx, false);
                    if ((info.flags & MediaCodec.BUFFER_FLAG_END_OF_STREAM) != 0) {
                        sawOutputEos = true;
                    }
                }
            }

            if (outLen < effSr / 4) {
                throw new IOException("Audio clip is too short or silent to decode.");
            }
            String fmtName = (extHint != null && !extHint.isEmpty()) ? extHint : codecName;
            double durOut = (totalDurS > 0.0) ? totalDurS : ((double) outLen / (double) effSr);
            return new DecodedPcm(
                Arrays.copyOf(out, outLen), effSr, channels, bitRate, durOut, fmtName, codecName
            );
        } finally {
            if (codec != null) {
                try { codec.stop(); } catch (Exception ignored) {}
                try { codec.release(); } catch (Exception ignored) {}
            }
            try { extractor.release(); } catch (Exception ignored) {}
            if (afd != null) { try { afd.close(); } catch (Exception ignored) {} }
            if (pfd != null) { try { pfd.close(); } catch (Exception ignored) {} }
        }
    }

}
