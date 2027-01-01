// Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0 (+ Section 7(b)/(c) Attribution Notice)
package com.n3k0ch1.vga;

import android.content.ContentProvider;
import android.content.ContentValues;
import android.content.Context;
import android.database.Cursor;
import android.database.MatrixCursor;
import android.net.Uri;
import android.os.ParcelFileDescriptor;
import android.provider.OpenableColumns;

import java.io.File;
import java.io.FileNotFoundException;
import java.io.IOException;
import java.util.List;
import java.util.Locale;

public final class VgaShareProvider extends ContentProvider {
    public static final String AUTHORITY = "com.n3k0ch1.voicegenderanalyzer.fileprovider";

    public static File getSharedExportsDir(Context ctx) {
        File dir = new File(ctx.getCacheDir(), "shared_exports");
        if (!dir.exists()) {
            dir.mkdirs();
        }
        return dir;
    }

    public static Uri uriForFile(String safeName) {
        return new Uri.Builder()
            .scheme("content")
            .authority(AUTHORITY)
            .appendPath("shared_exports")
            .appendPath(safeName)
            .build();
    }

    private File resolveSafeFile(Uri uri) throws FileNotFoundException {
        Context ctx = getContext();
        if (ctx == null || uri == null) throw new FileNotFoundException("Invalid URI");
        List<String> segs = uri.getPathSegments();
        if (segs == null || segs.size() != 2 || !"shared_exports".equals(segs.get(0))) {
            throw new FileNotFoundException("Forbidden path");
        }
        String name = segs.get(1);
        if (name == null || name.isEmpty() || name.contains("/") || name.contains("\\") || "..".equals(name)) {
            throw new FileNotFoundException("Invalid filename");
        }
        try {
            File baseDir = getSharedExportsDir(ctx).getCanonicalFile();
            File target = new File(baseDir, name).getCanonicalFile();
            File parent = target.getParentFile();
            if (parent == null || !parent.equals(baseDir) || !target.exists() || !target.isFile()) {
                throw new FileNotFoundException("Missing shared export file");
            }
            return target;
        } catch (IOException e) {
            throw new FileNotFoundException("IO error resolving file");
        }
    }

    @Override
    public boolean onCreate() {
        return true;
    }

    @Override
    public String getType(Uri uri) {
        String p = (uri != null && uri.getLastPathSegment() != null) ? uri.getLastPathSegment().toLowerCase(Locale.US) : "";
        if (p.endsWith(".wav")) return "audio/wav";
        if (p.endsWith(".png")) return "image/png";
        if (p.endsWith(".md")) return "text/markdown";
        if (p.endsWith(".txt")) return "text/plain";
        if (p.endsWith(".json")) return "application/json";
        return "application/octet-stream";
    }

    @Override
    public ParcelFileDescriptor openFile(Uri uri, String mode) throws FileNotFoundException {
        if (mode != null && !"r".equals(mode)) {
            throw new SecurityException("Read-only provider");
        }
        File f = resolveSafeFile(uri);
        return ParcelFileDescriptor.open(f, ParcelFileDescriptor.MODE_READ_ONLY);
    }

    @Override
    public Cursor query(Uri uri, String[] projection, String selection, String[] selectionArgs, String sortOrder) {
        String[] cols = (projection != null && projection.length > 0)
            ? projection
            : new String[] { OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE };
        File f;
        try {
            f = resolveSafeFile(uri);
        } catch (FileNotFoundException e) {
            return new MatrixCursor(cols, 0);
        }
        MatrixCursor mc = new MatrixCursor(cols, 1);
        Object[] row = new Object[cols.length];
        for (int i = 0; i < cols.length; ++i) {
            if (OpenableColumns.DISPLAY_NAME.equals(cols[i])) row[i] = f.getName();
            else if (OpenableColumns.SIZE.equals(cols[i])) row[i] = f.length();
        }
        mc.addRow(row);
        return mc;
    }

    @Override public Uri insert(Uri uri, ContentValues values) { throw new UnsupportedOperationException(); }
    @Override public int delete(Uri uri, String selection, String[] selectionArgs) { throw new UnsupportedOperationException(); }
    @Override public int update(Uri uri, ContentValues values, String selection, String[] selectionArgs) { throw new UnsupportedOperationException(); }
}
