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
 * Preserves Android 10+ MediaStore.Downloads fallback and 15-minute TTL cleanup of shared cache files.
 */
final class ExportController {
    static final int REQ_SAVE_EXPORT = 2001;
    private static final long SHARED_EXPORT_TTL_MS = 15L * 60_000L;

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
        String s = name.replace('/', '_').replace('\\', '_').replace("..", "_").trim();
        return s.isEmpty() ? "voice_export.dat" : s;
    }

    static void startSave(final MainActivity act, final PendingSave save) {
        if (save == null || save.data == null || save.data.length == 0) {
            MainActivity.nativeOnExportResult(false, save != null ? save.errMsg : "Export failed");
            return;
        }
        if (act.pendingSave != null) {
            MainActivity.nativeOnExportResult(false, save.errMsg);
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
                            MainActivity.nativeOnExportResult(false, save.errMsg);
                        }
                    }
                }, "VgaSaveDownloads").start();
            } else {
                MainActivity.nativeOnExportResult(false, save.errMsg);
            }
        } catch (Exception e) {
            act.pendingSave = null;
            MainActivity.nativeOnExportResult(false, save.errMsg);
        }
    }

    static void handleSaveResult(final MainActivity act, final Uri uri) {
        final PendingSave save = act.pendingSave;
        act.pendingSave = null;
        if (uri == null) return;
        final Context appCtx = act.getApplicationContext();
        if (save == null) {
            new Thread(new Runnable() {
                @Override public void run() {
                    try { DocumentsContract.deleteDocument(appCtx.getContentResolver(), uri); } catch (Throwable ignored) {}
                    MainActivity.nativeOnExportResult(false, "Export expired; please try again.");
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
                    MainActivity.nativeOnExportResult(false, save.errMsg);
                }
            }
        }, "VgaWriteExport").start();
    }

    static void shareBytes(final MainActivity act, final byte[] data, final String filename,
                           final String mime, final String chooserTitle, final String errMsg) {
        if (data == null || data.length == 0) {
            MainActivity.nativeOnExportResult(false, errMsg);
            return;
        }
        final String safeName = sanitizeFilename(filename);
        final Context appCtx = act.getApplicationContext();
        new Thread(new Runnable() {
            @Override public void run() {
                try {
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
                    final Uri uri = VgaShareProvider.uriForFile(safeName);
                    act.runOnUiThread(new Runnable() {
                        @Override public void run() {
                            if (act.isFinishing() || act.isDestroyed()) {
                                MainActivity.nativeOnExportResult(false, errMsg);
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
                                MainActivity.nativeOnExportResult(false, errMsg);
                            }
                        }
                    });
                } catch (Throwable t) {
                    MainActivity.nativeOnExportResult(false, errMsg);
                }
            }
        }, "VgaShareWorker").start();
    }
}
