// Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0 (+ Section 7(b)/(c) Attribution Notice)
package com.n3k0ch1.vga;

import android.content.ContentResolver;
import android.content.ContentValues;
import android.content.Context;
import android.content.pm.PackageManager;
import android.content.pm.ProviderInfo;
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
import android.os.SystemClock;
import android.provider.MediaStore;
import android.provider.OpenableColumns;
import android.system.ErrnoException;
import android.system.Os;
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

/**
 * Android URI security validation, zero-copy detached FD handoff to Rust,
 * MediaCodec fallback decoder (native sample rate -> Rust windowed-sinc resampling),
 * and buffered SAF / MediaStore export writers.
 */
public final class AudioMediaHelper {
    public static final int IO_BUFFER_BYTES = 131072; // 128 KB buffered I/O
    private static final int MAX_FILE_BYTES = 80 * 1024 * 1024;
    private static final int MAX_ANALYZE_SECONDS = 90;
    private static final int PCM_24BIT_PACKED = 21;
    private static final int PCM_32BIT = 22;

    public static final class ShortDecodeException extends IOException {
        public ShortDecodeException(String msg) { super(msg); }
    }

    public static final class DetachedFd {
        public final int fd;
        public final long offset;
        public final long length;

        public DetachedFd(int fd, long offset, long length) {
            this.fd = fd;
            this.offset = offset;
            this.length = length;
        }
    }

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

    private AudioMediaHelper() {}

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
        StringBuilder clean = new StringBuilder(Math.min(name.length(), 128));
        for (int i = 0; i < name.length() && clean.length() < 128; ++i) {
            char ch = name.charAt(i);
            if (ch < 0x20 || ch == 0x7F
                    || ch == '\u200E' || ch == '\u200F' || ch == '\u061C'
                    || (ch >= '\u202A' && ch <= '\u202E')
                    || (ch >= '\u2066' && ch <= '\u2069')) {
                continue;
            }
            clean.append(ch);
        }
        String safe = clean.toString().trim();
        return safe.isEmpty() ? "audio" : safe;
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

    public static String classifyUriErrorCode(Throwable t) {
        if (t instanceof ShortDecodeException) return "short";
        if (isPermissionDeniedError(t)) return "perm";
        if (isFileMissingError(t)) return "missing";
        return "io";
    }

    public static String formatUriErrorDetail(Throwable t) {
        String msg = (t != null) ? t.getMessage() : null;
        if (msg == null || msg.trim().isEmpty() || "null".equalsIgnoreCase(msg.trim())) {
            return "";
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

    @SuppressWarnings("deprecation")
    private static ProviderInfo resolveProviderCompat(PackageManager pm, String authority) {
        if (Build.VERSION.SDK_INT >= 33) {
            return pm.resolveContentProvider(authority, PackageManager.ComponentInfoFlags.of(0L));
        }
        return pm.resolveContentProvider(authority, 0);
    }

    /** Enforce strict URI confinement against confused-deputy reads of app-private files or own provider. */
    private static void validateReadableUri(Context ctx, Uri uri) throws IOException {
        if (uri == null) throw new FileNotFoundException("Empty audio URI.");
        String rawStr = uri.toString();
        if (rawStr != null && rawStr.indexOf('\0') >= 0) {
            throw new SecurityException("Null byte in URI is not allowed.");
        }
        String scheme = uri.getScheme();
        if ("content".equalsIgnoreCase(scheme)) {
            String auth = uri.getAuthority();
            if (isInternalAuthority(ctx, auth) || isInternalAuthority(ctx, uri.getHost())) {
                throw new SecurityException("Access to internal app provider URI is not allowed.");
            }
            if (ctx != null && auth != null && !auth.isEmpty()) {
                int at = auth.lastIndexOf('@');
                String bareAuth = (at >= 0) ? auth.substring(at + 1) : auth;
                try {
                    PackageManager pm = ctx.getPackageManager();
                    if (pm != null) {
                        ProviderInfo pi = resolveProviderCompat(pm, bareAuth);
                        if (pi != null && ctx.getPackageName().equals(pi.packageName)) {
                            throw new SecurityException("Access to own package content provider is not allowed.");
                        }
                    }
                } catch (SecurityException se) {
                    throw se;
                } catch (Throwable ignored) {}
            }
            return;
        }
        if ("file".equalsIgnoreCase(scheme) || (scheme == null && uri.getPath() != null && uri.getPath().startsWith("/"))) {
            String path = uri.getPath();
            if (path == null || path.trim().isEmpty()) {
                throw new FileNotFoundException("Empty file URI path.");
            }
            if (path.indexOf('\0') >= 0) {
                throw new SecurityException("Null byte in file URI path is not allowed.");
            }
            File canon = new File(path).getCanonicalFile();
            String cp = canon.getPath();
            if (isPathEqualOrUnder(cp, "/proc")
                    || isPathEqualOrUnder(cp, "/sys")
                    || isPathEqualOrUnder(cp, "/dev")) {
                throw new SecurityException("Access to system pseudo-filesystem path is not allowed.");
            }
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
                    } catch (SecurityException se) {
                        throw se;
                    } catch (Throwable ignored) {}
                }
                File[] extFiles = ctx.getExternalFilesDirs(null);
                if (extFiles != null) {
                    for (File ef : extFiles) {
                        if (ef != null && isPathEqualOrUnder(cp, ef.getCanonicalFile().getPath())) {
                            throw new SecurityException("Access to app-private external files is not allowed.");
                        }
                    }
                }
                File[] extCaches = ctx.getExternalCacheDirs();
                if (extCaches != null) {
                    for (File ec : extCaches) {
                        if (ec != null && isPathEqualOrUnder(cp, ec.getCanonicalFile().getPath())) {
                            throw new SecurityException("Access to app-private external cache is not allowed.");
                        }
                    }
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

    /**
     * Opens a seekable kernel FD for direct zero-Java-heap handoff to Rust (`File::from_raw_fd`).
     * Returns `null` only for non-seekable/pipe content providers so callers can fall back to `readUriBytes`.
     * Throws immediately on security or missing-file errors.
     */
    public static DetachedFd openDetachedAudioFd(Context ctx, Uri uri) throws IOException {
        validateReadableUri(ctx, uri);
        String scheme = uri.getScheme();
        if ("file".equalsIgnoreCase(scheme) || (scheme == null && uri.getPath() != null && uri.getPath().startsWith("/"))) {
            File f = resolveLocalFileUri(ctx, uri);
            ParcelFileDescriptor pfd = ParcelFileDescriptor.open(f, ParcelFileDescriptor.MODE_READ_ONLY);
            try {
                int fd = pfd.detachFd();
                return new DetachedFd(fd, 0L, f.length());
            } catch (Throwable t) {
                try { pfd.close(); } catch (Throwable ignored) {}
                if (t instanceof IOException) throw (IOException) t;
                throw new IOException(t.getMessage(), t);
            }
        }
        if ("content".equalsIgnoreCase(scheme)) {
            AssetFileDescriptor afd;
            try {
                afd = ctx.getContentResolver().openAssetFileDescriptor(uri, "r");
            } catch (Throwable t) {
                if (isPermissionDeniedError(t)) {
                    if (t instanceof SecurityException) throw (SecurityException) t;
                    if (t instanceof IOException) throw (IOException) t;
                    throw new SecurityException(t.getMessage(), t);
                }
                // Virtual SAF providers may reject openAssetFileDescriptor; fall back to readUriBytes.
                return null;
            }
            if (afd == null) {
                return null;
            }
            try {
                ParcelFileDescriptor pfd = afd.getParcelFileDescriptor();
                if (pfd == null) {
                    afd.close();
                    return null;
                }
                // Verify kernel FD is genuinely seekable (reject pipes / sockets cleanly).
                try {
                    Os.lseek(pfd.getFileDescriptor(), 0L, OsConstants.SEEK_CUR);
                } catch (ErrnoException nonSeekable) {
                    afd.close();
                    return null;
                }
                long declLen = afd.getDeclaredLength();
                long statLen = pfd.getStatSize();
                // Pipes / virtual streams report statSize < 0 and declaredLength < 0
                if (declLen < 0L && statLen < 0L) {
                    afd.close();
                    return null;
                }
                long off = Math.max(0L, afd.getStartOffset());
                long len = (declLen >= 0L) ? declLen : Math.max(0L, statLen - off);
                int fd = pfd.detachFd();
                // Note: pfd.detachFd() transfers ownership of the underlying native FD to Rust;
                // do NOT call afd.close() afterwards because AssetFileDescriptor owns pfd.
                return new DetachedFd(fd, off, len);
            } catch (Throwable t) {
                try { afd.close(); } catch (Throwable ignored) {}
                if (isPermissionDeniedError(t)) {
                    if (t instanceof SecurityException) throw (SecurityException) t;
                    if (t instanceof IOException) throw (IOException) t;
                    throw new SecurityException(t.getMessage(), t);
                }
                return null;
            }
        }
        throw new IOException("Unsupported URI scheme: " + scheme);
    }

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
        try {
            try (FileOutputStream fos = new FileOutputStream(tmp);
                 BufferedOutputStream bos = new BufferedOutputStream(fos, IO_BUFFER_BYTES)) {
                writeBytesBuffered(bos, data);
            }
            // Atomic POSIX rename replaces outFile without an empty/missing window
            if (!tmp.renameTo(outFile)) {
                try (FileOutputStream fos = new FileOutputStream(outFile);
                     BufferedOutputStream bos = new BufferedOutputStream(fos, IO_BUFFER_BYTES)) {
                    writeBytesBuffered(bos, data);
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

    public static byte[] readUriBytes(Context ctx, Uri uri) throws IOException {
        validateReadableUri(ctx, uri);
        try (InputStream raw = openUriInputStream(ctx, uri);
             BufferedInputStream bis = new BufferedInputStream(raw, IO_BUFFER_BYTES)) {
            ByteArrayOutputStream bos = new ByteArrayOutputStream(131072);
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

    /**
     * Decodes container audio via Android MediaCodec, keeping <=48 kHz streams at native rate
     * and boxcar pre-decimating >48 kHz hi-res streams (2x/4x/8x up to 384 kHz) on the fly so
     * output stays <= 48 kHz before Rust `vga-core` performs anti-aliased windowed-sinc conditioning.
     */
    public static DecodedPcm decodeWithMediaCodec(Context ctx, Uri uri, String extHint) throws Exception {
        validateReadableUri(ctx, uri);
        MediaExtractor extractor = new MediaExtractor();
        MediaCodec codec = null;
        AssetFileDescriptor afd = null;
        ParcelFileDescriptor pfd = null;
        File tempSpool = null;
        try {
            String scheme = (uri != null) ? uri.getScheme() : null;
            if ("content".equalsIgnoreCase(scheme)) {
                boolean dataSourceSet = false;
                try {
                    afd = ctx.getContentResolver().openAssetFileDescriptor(uri, "r");
                    if (afd != null) {
                        // API 24+ native overload preserves startOffset even when declaredLength < 0
                        extractor.setDataSource(afd);
                        dataSourceSet = true;
                    }
                } catch (Throwable t) {
                    if (isPermissionDeniedError(t)) {
                        throw t;
                    }
                    if (afd != null) {
                        try { afd.close(); } catch (Throwable ignored) {}
                        afd = null;
                    }
                }
                if (!dataSourceSet) {
                    // Release potentially tainted extractor before retrying on spooled file
                    try { extractor.release(); } catch (Exception ignored) {}
                    extractor = new MediaExtractor();
                    // Stream bounded content directly into private cache file (~128 KB RAM, single temp file)
                    tempSpool = File.createTempFile("vga_mc_", ".tmp", ctx.getCacheDir());
                    try (InputStream raw = openUriInputStream(ctx, uri);
                         BufferedInputStream bis = new BufferedInputStream(raw, IO_BUFFER_BYTES);
                         FileOutputStream fos = new FileOutputStream(tempSpool);
                         BufferedOutputStream bos = new BufferedOutputStream(fos, IO_BUFFER_BYTES)) {
                        byte[] copyBuf = new byte[IO_BUFFER_BYTES];
                        int total = 0;
                        int n;
                        while ((n = bis.read(copyBuf)) > 0) {
                            total += n;
                            if (total > MAX_FILE_BYTES) {
                                throw new IOException("Audio file is larger than 80 MB limit.");
                            }
                            bos.write(copyBuf, 0, n);
                        }
                        bos.flush();
                    }
                    pfd = ParcelFileDescriptor.open(tempSpool, ParcelFileDescriptor.MODE_READ_ONLY);
                    extractor.setDataSource(pfd.getFileDescriptor());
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

            // Decimate >48 kHz streams on the fly (2x for 88.2/96 kHz, 4x for 176.4/192 kHz,
            // 8x for 352.8/384 kHz) so MediaCodec output stays <= 48 kHz (<= 17.3 MB peak heap).
            int decimate = (sampleRate > 192000) ? 8 : ((sampleRate > 96000) ? 4 : ((sampleRate > 48000) ? 2 : 1));
            int outSampleRate = (int) Math.round((double) sampleRate / decimate);
            int maxSamples = Math.max(44100, outSampleRate * MAX_ANALYZE_SECONDS);
            float[] out = new float[Math.min(maxSamples, Math.min(outSampleRate * 16, 48000 * 16))];
            int outLen = 0;
            // Polarity-inverted stereo (R ~= -L) probe over the first ~2 s of active output samples
            int stereoProbeLimit = outSampleRate * 2;
            float[] stereoDiffBuf = (channels == 2) ? new float[Math.min(maxSamples, stereoProbeLimit)] : null;
            int stereoDiffLen = 0;
            boolean stereoProbeStarted = false;
            int stereoProbeStart = 0;
            boolean stereoDecided = (channels != 2);
            boolean stereoFlipRight = false;
            double stereoSumL2 = 0.0, stereoSumR2 = 0.0, stereoSumLR = 0.0, stereoSumSum2 = 0.0;
            double decSumAcc = 0.0;
            double decDiffAcc = 0.0;
            int decCount = 0;

            int pcmEncoding = AudioFormat.ENCODING_PCM_16BIT;
            boolean sawInputEos = false;
            boolean sawOutputEos = false;
            MediaCodec.BufferInfo info = new MediaCodec.BufferInfo();
            long startMs = SystemClock.elapsedRealtime();
            int idleIters = 0;

            while (!sawOutputEos && outLen < maxSamples) {
                if (SystemClock.elapsedRealtime() - startMs > 25000L) {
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
                    if (outLen == 0 && decCount == 0 && of.containsKey(MediaFormat.KEY_SAMPLE_RATE)) {
                        try {
                            sampleRate = Math.max(4000, Math.min(384000, of.getInteger(MediaFormat.KEY_SAMPLE_RATE)));
                            decimate = (sampleRate > 192000) ? 8 : ((sampleRate > 96000) ? 4 : ((sampleRate > 48000) ? 2 : 1));
                            outSampleRate = (int) Math.round((double) sampleRate / decimate);
                            maxSamples = Math.max(44100, outSampleRate * MAX_ANALYZE_SECONDS);
                            stereoProbeLimit = outSampleRate * 2;
                        } catch (Throwable ignored) {}
                    }
                    if (of.containsKey(MediaFormat.KEY_CHANNEL_COUNT)) {
                        try {
                            int nextChannels = Math.max(1, Math.min(32, of.getInteger(MediaFormat.KEY_CHANNEL_COUNT)));
                            if (nextChannels != 2 && !stereoDecided && outLen > 0) {
                                // Finalize any collected stereo probe span before switching to non-stereo
                                stereoDecided = true;
                                if (stereoProbeStarted && stereoDiffBuf != null && stereoDiffLen > 0) {
                                    double maxE = Math.max(stereoSumL2, stereoSumR2);
                                    if (maxE > 1e-6
                                            && stereoSumSum2 < 0.04 * maxE
                                            && stereoSumLR < -0.70 * Math.sqrt(stereoSumL2 * stereoSumR2)) {
                                        int patchN = Math.min(stereoDiffLen, Math.max(0, outLen - stereoProbeStart));
                                        if (patchN > 0) {
                                            System.arraycopy(stereoDiffBuf, 0, out, stereoProbeStart, patchN);
                                        }
                                    }
                                }
                                stereoDiffBuf = null;
                            }
                            channels = nextChannels;
                        } catch (Throwable ignored) {}
                    }
                    if (outLen == 0 && decCount == 0) {
                        stereoDecided = (channels != 2);
                        stereoFlipRight = false;
                        stereoProbeStarted = false;
                        stereoProbeStart = 0;
                        stereoDiffLen = 0;
                        stereoDiffBuf = (channels == 2)
                            ? new float[Math.min(maxSamples, stereoProbeLimit)] : null;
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
                    boolean isCodecConfig = (info.flags & MediaCodec.BUFFER_FLAG_CODEC_CONFIG) != 0;
                    ByteBuffer outBuf = isCodecConfig ? null : codec.getOutputBuffer(outIdx);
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
                        int maxOutAdd = (decCount + frames) / decimate;
                        int toEmitOut = Math.min(maxOutAdd, maxSamples - outLen);
                        if (toEmitOut > 0 && outLen + toEmitOut > out.length) {
                            int newCap = Math.min(maxSamples, Math.max(outLen + toEmitOut, out.length * 2));
                            out = Arrays.copyOf(out, Math.max(newCap, outLen + toEmitOut));
                        }
                        for (int f = 0; f < frames && outLen < maxSamples; ++f) {
                            if (dup.remaining() < frameBytes) break;
                            double monoFrame;
                            double diffFrame = 0.0;
                            if (ch == 2) {
                                double l = readPcmSample(dup, pcmEncoding);
                                double r = readPcmSample(dup, pcmEncoding);
                                if (!stereoDecided) {
                                    if (!stereoProbeStarted && (l * l + r * r) > 1e-6) {
                                        stereoProbeStarted = true;
                                        stereoProbeStart = outLen;
                                    }
                                    if (stereoProbeStarted) {
                                        stereoSumL2 += l * l;
                                        stereoSumR2 += r * r;
                                        stereoSumLR += l * r;
                                        double s = l + r;
                                        stereoSumSum2 += s * s;
                                        diffFrame = 0.5 * (l - r);
                                    }
                                }
                                monoFrame = stereoFlipRight ? (0.5 * (l - r)) : (0.5 * (l + r));
                            } else {
                                double acc = 0.0;
                                for (int c = 0; c < ch; ++c) {
                                    acc += readPcmSample(dup, pcmEncoding);
                                }
                                monoFrame = acc / ch;
                            }
                            decSumAcc += monoFrame;
                            if (!stereoDecided && ch == 2 && stereoProbeStarted) {
                                decDiffAcc += diffFrame;
                            }
                            decCount++;
                            if (decCount >= decimate) {
                                out[outLen++] = (float) (decSumAcc / decimate);
                                if (!stereoDecided && stereoProbeStarted && stereoDiffBuf != null && stereoDiffLen < stereoDiffBuf.length) {
                                    stereoDiffBuf[stereoDiffLen++] = (float) (decDiffAcc / decimate);
                                    if (stereoDiffLen >= stereoDiffBuf.length) {
                                        stereoDecided = true;
                                        double maxE = Math.max(stereoSumL2, stereoSumR2);
                                        if (maxE > 1e-6
                                                && stereoSumSum2 < 0.04 * maxE
                                                && stereoSumLR < -0.70 * Math.sqrt(stereoSumL2 * stereoSumR2)) {
                                            stereoFlipRight = true;
                                            int patchN = Math.min(stereoDiffLen, Math.max(0, outLen - stereoProbeStart));
                                            if (patchN > 0) {
                                                System.arraycopy(stereoDiffBuf, 0, out, stereoProbeStart, patchN);
                                            }
                                        }
                                        stereoDiffBuf = null;
                                    }
                                }
                                decSumAcc = 0.0;
                                decDiffAcc = 0.0;
                                decCount = 0;
                            }
                        }
                    }
                    codec.releaseOutputBuffer(outIdx, false);
                    if ((info.flags & MediaCodec.BUFFER_FLAG_END_OF_STREAM) != 0) {
                        sawOutputEos = true;
                    }
                }
            }

            if (!stereoDecided && stereoProbeStarted && stereoDiffBuf != null && stereoDiffLen > 0) {
                double maxE = Math.max(stereoSumL2, stereoSumR2);
                if (maxE > 1e-6
                        && stereoSumSum2 < 0.04 * maxE
                        && stereoSumLR < -0.70 * Math.sqrt(stereoSumL2 * stereoSumR2)) {
                    int patchN = Math.min(stereoDiffLen, Math.max(0, outLen - stereoProbeStart));
                    if (patchN > 0) {
                        System.arraycopy(stereoDiffBuf, 0, out, stereoProbeStart, patchN);
                    }
                }
                stereoDiffBuf = null;
            }

            if (outLen < outSampleRate / 4) {
                throw new ShortDecodeException("Audio clip is too short or silent to decode.");
            }
            String fmtName = (extHint != null && !extHint.isEmpty()) ? extHint : codecName;
            double durOut = (totalDurS > 0.0) ? totalDurS : ((double) outLen / (double) outSampleRate);
            float[] finalPcm = (outLen == out.length) ? out : Arrays.copyOf(out, outLen);
            return new DecodedPcm(
                finalPcm, outSampleRate, channels, bitRate, durOut, fmtName, codecName
            );
        } finally {
            if (codec != null) {
                try { codec.stop(); } catch (Exception ignored) {}
                try { codec.release(); } catch (Exception ignored) {}
            }
            if (extractor != null) {
                try { extractor.release(); } catch (Exception ignored) {}
            }
            if (afd != null) { try { afd.close(); } catch (Exception ignored) {} }
            if (pfd != null) { try { pfd.close(); } catch (Exception ignored) {} }
            if (tempSpool != null && tempSpool.exists()) {
                try { tempSpool.delete(); } catch (Throwable ignored) {}
            }
        }
    }

    private static double readPcmSample(ByteBuffer dup, int pcmEncoding) {
        double v;
        if (pcmEncoding == AudioFormat.ENCODING_PCM_FLOAT) {
            float fv = dup.getFloat();
            v = Float.isFinite(fv) ? fv : 0.0;
        } else if (pcmEncoding == AudioFormat.ENCODING_PCM_8BIT) {
            v = ((dup.get() & 0xFF) - 128) / 128.0;
        } else if (pcmEncoding == PCM_24BIT_PACKED) {
            int b0 = dup.get() & 0xFF;
            int b1 = dup.get() & 0xFF;
            int b2 = dup.get();
            int iv = b0 | (b1 << 8) | (b2 << 16);
            v = iv / 8388608.0;
        } else if (pcmEncoding == PCM_32BIT) {
            v = dup.getInt() / 2147483648.0;
        } else {
            v = dup.getShort() / 32768.0;
        }
        return Math.max(-1.0, Math.min(1.0, v));
    }
}
