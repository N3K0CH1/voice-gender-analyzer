// Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0 (+ Section 7(b)/(c) Attribution Notice)
package com.n3k0ch1.vga;

import android.content.ActivityNotFoundException;
import android.content.ClipData;
import android.content.Context;
import android.content.Intent;
import android.net.Uri;
import android.os.Build;
import android.provider.DocumentsContract;

import java.io.File;

/**
 * Thin Android SAF Save + Share Sheet controller accepting rendered WAV/PNG/MD/JSON bytes from Rust.
 * Preserves Android 10+ MediaStore.Downloads fallback, 15-minute TTL cleanup of shared cache files,
 * and `isDestroyed()` guards across Activity recreation.
 */
final class ExportController {
    static final int REQ_SAVE_EXPORT = 2001;
    private static final long SHARED_EXPORT_TTL_MS = 15L * 60_000L;
    private static final Object SHARE_LOCK = new Object();
    private static volatile String lastErrMsg = "";

    static String fallbackErrMsg(String candidate) {
        if (candidate != null && !candidate.isEmpty()) return candidate;
        return (lastErrMsg != null) ? lastErrMsg : "";
    }

    static final class PendingSave {
        final byte[] data;
        final String filename;
        final String mime;
        final String okMsg;
        final String errMsg;

        PendingSave(byte[] data, String filename, String mime, String okMsg, String errMsg) {
            this.data = data;
            this.filename = filename;
            this.mime = mime;
            this.okMsg = okMsg;
            this.errMsg = errMsg;
        }
    }

    private ExportController() {}

    static String sanitizeFilename(String name) {
        if (name == null || name.trim().isEmpty()) return "voice_export.dat";
        StringBuilder sb = new StringBuilder(Math.min(name.length(), 128));
        for (int i = 0; i < name.length(); ++i) {
            char ch = name.charAt(i);
            if (ch < 0x20 || ch == 0x7F
                    || ch == '\u200E' || ch == '\u200F' || ch == '\u061C'
                    || (ch >= '\u202A' && ch <= '\u202E')
                    || (ch >= '\u2066' && ch <= '\u2069')) {
                continue;
            }
            if (ch == '/' || ch == '\\' || ch == ':' || ch == '*' || ch == '?'
                    || ch == '"' || ch == '<' || ch == '>' || ch == '|') {
                sb.append('_');
            } else {
                sb.append(ch);
            }
        }
        String s = sb.toString();
        while (s.contains("..")) {
            s = s.replace("..", "_");
        }
        int start = 0;
        int end = s.length();
        while (start < end && (s.charAt(start) == '.' || s.charAt(start) <= ' ')) start++;
        while (end > start && (s.charAt(end - 1) == '.' || s.charAt(end - 1) <= ' ')) end--;
        s = s.substring(start, end);
        if (s.isEmpty() || ".".equals(s)) return "voice_export.dat";
        if (s.length() > 128) {
            int dot = s.lastIndexOf('.');
            if (dot > 0 && s.length() - dot <= 12) {
                String ext = s.substring(dot);
                int stemLen = Math.max(1, 128 - ext.length());
                s = s.substring(0, Math.min(dot, stemLen)) + ext;
            } else {
                s = s.substring(0, 128);
            }
        }
        return s.isEmpty() ? "voice_export.dat" : s;
    }

    static void startSave(final MainActivity act, final PendingSave save) {
        if (save != null && save.errMsg != null && !save.errMsg.isEmpty()) {
            lastErrMsg = save.errMsg;
        }
        if (save == null || save.data == null || save.data.length == 0) {
            MainActivity.nativeOnExportResult(false, fallbackErrMsg(save != null ? save.errMsg : null));
            return;
        }
        if (act.pendingSave != null) {
            MainActivity.nativeOnExportResult(false, fallbackErrMsg(save.errMsg));
            return;
        }
        final String safeName = sanitizeFilename(save.filename);
        act.pendingSave = new PendingSave(save.data, safeName, save.mime, save.okMsg, save.errMsg);

        Intent i = new Intent(Intent.ACTION_CREATE_DOCUMENT);
        i.addCategory(Intent.CATEGORY_OPENABLE);
        i.setType(save.mime);
        i.putExtra(Intent.EXTRA_TITLE, safeName);
        try {
            act.startActivityForResult(i, REQ_SAVE_EXPORT);
        } catch (ActivityNotFoundException noSaf) {
            act.pendingSave = null;
            if (Build.VERSION.SDK_INT >= 29) {
                final Context appCtx = act.getApplicationContext();
                new Thread(new Runnable() {
                    @Override public void run() {
                        try {
                            AudioMediaHelper.saveToDownloadsMediaStore(appCtx, safeName, save.mime, save.data);
                            MainActivity.nativeOnExportResult(true, save.okMsg);
                        } catch (Throwable t) {
                            MainActivity.nativeOnExportResult(false, fallbackErrMsg(save.errMsg));
                        }
                    }
                }, "VgaSaveDownloads").start();
            } else {
                MainActivity.nativeOnExportResult(false, fallbackErrMsg(save.errMsg));
            }
        } catch (Exception e) {
            act.pendingSave = null;
            MainActivity.nativeOnExportResult(false, fallbackErrMsg(save.errMsg));
        }
    }

    static void handleSaveResult(final MainActivity act, final Uri uri) {
        final PendingSave save = act.pendingSave;
        act.pendingSave = null;
        if (uri == null) return;
        final Context appCtx = act.getApplicationContext();
        if (save == null) {
            final String err = fallbackErrMsg(null);
            new Thread(new Runnable() {
                @Override public void run() {
                    try { DocumentsContract.deleteDocument(appCtx.getContentResolver(), uri); } catch (Throwable ignored) {}
                    // Rust preserves ExportResult across Activity recreation (and localizes empty msg)
                    MainActivity.nativeOnExportResult(false, err);
                }
            }, "VgaCleanOrphanExport").start();
            return;
        }
        new Thread(new Runnable() {
            @Override public void run() {
                try {
                    AudioMediaHelper.writeBytesToUri(appCtx, uri, save.data);
                    MainActivity.nativeOnExportResult(true, save.okMsg);
                } catch (Throwable t) {
                    try { DocumentsContract.deleteDocument(appCtx.getContentResolver(), uri); } catch (Throwable ignored) {}
                    MainActivity.nativeOnExportResult(false, fallbackErrMsg(save.errMsg));
                }
            }
        }, "VgaWriteExport").start();
    }

    static void shareBytes(final MainActivity act, final byte[] data, final String filename,
                           final String mime, final String chooserTitle, final String errMsg) {
        if (errMsg != null && !errMsg.isEmpty()) {
            lastErrMsg = errMsg;
        }
        if (data == null || data.length == 0) {
            MainActivity.nativeOnExportResult(false, fallbackErrMsg(errMsg));
            return;
        }
        final String safeName = sanitizeFilename(filename);
        final Context appCtx = act.getApplicationContext();
        new Thread(new Runnable() {
            @Override public void run() {
                try {
                    synchronized (SHARE_LOCK) {
                        File dir = VgaShareProvider.getSharedExportsDir(appCtx);
                        long wallNow = System.currentTimeMillis();
                        File[] oldFiles = dir.listFiles();
                        if (oldFiles != null) {
                            for (File f : oldFiles) {
                                if (!f.getName().equals(safeName)
                                        && (wallNow - f.lastModified()) > SHARED_EXPORT_TTL_MS) {
                                    f.delete();
                                }
                            }
                        }
                        File out = new File(dir, safeName);
                        AudioMediaHelper.writeBytesToFile(out, data);
                    }
                    if (act.isDestroyed()) {
                        MainActivity.nativeOnExportResult(false, fallbackErrMsg(errMsg));
                        return;
                    }
                    final Uri uri = VgaShareProvider.uriForFile(safeName);
                    act.runOnUiThread(new Runnable() {
                        @Override public void run() {
                            if (act.isFinishing() || act.isDestroyed()) {
                                MainActivity.nativeOnExportResult(false, fallbackErrMsg(errMsg));
                                return;
                            }
                            try {
                                Intent share = new Intent(Intent.ACTION_SEND);
                                share.setType(mime);
                                share.putExtra(Intent.EXTRA_STREAM, uri);
                                share.putExtra(Intent.EXTRA_SUBJECT, safeName);
                                share.setClipData(ClipData.newRawUri("Export", uri));
                                share.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
                                act.startActivity(Intent.createChooser(share, chooserTitle));
                            } catch (Exception e) {
                                MainActivity.nativeOnExportResult(false, fallbackErrMsg(errMsg));
                            }
                        }
                    });
                } catch (Throwable t) {
                    MainActivity.nativeOnExportResult(false, fallbackErrMsg(errMsg));
                }
            }
        }, "VgaShareWorker").start();
    }
}
