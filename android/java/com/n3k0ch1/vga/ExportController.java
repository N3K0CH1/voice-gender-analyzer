package com.n3k0ch1.vga;

import android.content.ActivityNotFoundException;
import android.content.ClipData;
import android.content.Context;
import android.content.Intent;
import android.net.Uri;
import android.os.Build;
import android.os.SystemClock;
import android.provider.DocumentsContract;
import android.widget.Toast;

import java.io.File;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import java.util.Locale;

/** Background Save & Share export orchestration across WAV, PNG Report Card, Markdown, and JSON. */
final class ExportController {
    static final int REQ_SAVE_WAV  = 2001;
    static final int REQ_SAVE_PNG  = 2002;
    static final int REQ_SAVE_MD   = 2003;
    static final int REQ_SAVE_JSON = 2004;

    private static final long SHARED_EXPORT_TTL_MS = 15L * 60_000L;

    private ExportController() {}

    /** Immutable UI-thread snapshot of all export inputs so background workers never read UI fields. */
    static final class ExportSnapshot {
        final int kind;
        final String mime;
        final String safeName;
        final boolean autoBoost;
        final AnalysisResult result;
        final boolean darkTheme;
        final String identity;
        final String lang;
        final String explMode;
        final String[] uiCopy;
        final String dateStr;
        final boolean isLatestNativeTake;
        final int nativeTakeId;

        ExportSnapshot(int kind, String mime, String safeName, boolean autoBoost, AnalysisResult result,
                       boolean darkTheme, String identity, String lang, String explMode,
                       String[] uiCopy, String dateStr, boolean isLatestNativeTake,
                       int nativeTakeId) {
            this.kind = kind;
            this.mime = mime;
            this.safeName = safeName;
            this.autoBoost = autoBoost;
            this.result = result;
            this.darkTheme = darkTheme;
            this.identity = identity;
            this.lang = lang;
            this.explMode = explMode;
            this.uiCopy = uiCopy;
            this.dateStr = dateStr;
            this.isLatestNativeTake = isLatestNativeTake;
            this.nativeTakeId = nativeTakeId;
        }
    }

    static final class ExportJob {
        final ExportSnapshot snap;
        private byte[] data;
        private Throwable error;
        private boolean done = false;

        ExportJob(ExportSnapshot snap) {
            this.snap = snap;
        }

        synchronized void complete(byte[] bytes, Throwable err) {
            this.data = bytes;
            this.error = err;
            this.done = true;
            notifyAll();
        }

        synchronized byte[] awaitBytes() throws Exception {
            long deadline = SystemClock.elapsedRealtime() + 15000L;
            while (!done) {
                long rem = deadline - SystemClock.elapsedRealtime();
                if (rem <= 0L) break;
                wait(rem);
            }
            if (error != null) {
                if (error instanceof Exception) throw (Exception) error;
                throw new RuntimeException(error);
            }
            return data;
        }
    }

    static String formatFallbackMarkdown(AnalysisResult r, String[] u, String dateStr) {
        if (r == null) return "";
        String na = (u != null && u.length > NativeBridge.U_NA) ? u[NativeBridge.U_NA] : "N/A";
        String appTitle = (u != null && u.length > NativeBridge.U_APP_TITLE) ? u[NativeBridge.U_APP_TITLE] : "Voice Gender Analyzer";
        String footer = (u != null && u.length > NativeBridge.U_RPT_FOOTER) ? u[NativeBridge.U_RPT_FOOTER] : NativeBridge.nativeGetVersion();
        StringBuilder sb = new StringBuilder(1024);
        sb.append("# ").append(appTitle).append("\n\n");
        sb.append("- **").append(u != null && u.length > NativeBridge.U_INPUT_WORD ? u[NativeBridge.U_INPUT_WORD] : "File").append(":** ").append(r.filename).append("\n");
        sb.append("- **").append(u != null && u.length > NativeBridge.U_RPT_DATE ? u[NativeBridge.U_RPT_DATE] : "Date").append(":** ").append(dateStr != null ? dateStr : "--").append("\n");
        sb.append(String.format(Locale.US, "- **%s** (%.1f%% F / %.1f%% M · %s)\n",
            r.verdict, r.femalePct, r.malePct, r.confidenceLabel));
        sb.append(String.format(Locale.US, "- **%s:** %.1f Hz (%s), P10–P90 %.0f–%.0f Hz\n",
            u != null && u.length > NativeBridge.U_COL_F0 ? u[NativeBridge.U_COL_F0] : "F0",
            r.f0Median, r.f0Note, r.f0P10, r.f0P90));
        sb.append("- **VTL:** ").append(Double.isNaN(r.vtlCm) ? na : String.format(Locale.US, "%.2f cm", r.vtlCm)).append("\n");
        sb.append("- **").append(u != null && u.length > NativeBridge.U_COL_FMT ? u[NativeBridge.U_COL_FMT] : "Formants").append(":** F1 ").append(UiWidgets.fmtHzOpt(r.f1Median, na))
          .append(" · F2 ").append(UiWidgets.fmtHzOpt(r.f2Median, na))
          .append(" · F3 ").append(UiWidgets.fmtHzOpt(r.f3Median, na))
          .append(" · F4 ").append(UiWidgets.fmtHzOpt(r.f4Median, na)).append("\n\n");
        if (r.beginnerSummary != null && !r.beginnerSummary.isEmpty()) {
            sb.append("## ").append(u != null && u.length > NativeBridge.U_SUMMARY_TITLE ? u[NativeBridge.U_SUMMARY_TITLE] : "Summary").append("\n")
              .append(r.beginnerSummary).append("\n\n");
        }
        sb.append("---\n*").append(footer).append("*\n");
        return sb.toString();
    }

    static String buildMarkdownReport(int nativeTakeId, boolean isLatestNativeTake,
                                      String lang, String explMode, String identity, String dateStr,
                                      AnalysisResult fallbackRes, String[] fallbackUi) {
        String md = null;
        if (nativeTakeId > 0) {
            md = NativeBridge.nativeFormatTakeMarkdown(nativeTakeId, lang, explMode, identity, dateStr);
        } else if (isLatestNativeTake) {
            md = NativeBridge.nativeFormatMarkdown(lang, explMode, identity, dateStr);
        }
        if (md == null || md.isEmpty()) {
            md = formatFallbackMarkdown(fallbackRes, fallbackUi, dateStr);
        }
        return md;
    }

    static ExportSnapshot captureExportSnapshot(MainActivity act, int kind, String mime, String ext) {
        final String suffix = (kind == REQ_SAVE_WAV) ? "_audio" : "_report";
        final String safeName = act.baseExportStem() + suffix + ext;
        final String[] uiSnap = (act.ui != null)
            ? Arrays.copyOf(act.ui, act.ui.length)
            : new String[NativeBridge.U_KEY_COUNT];
        final boolean isLatest = act.isViewingLatestAudioTake();
        int takeId = 0;
        if (act.activeTakeIdx >= 0 && act.activeTakeIdx < act.sessionTakes.size()) {
            takeId = act.sessionTakes.get(act.activeTakeIdx).nativeTakeId;
        }
        return new ExportSnapshot(
            kind, mime, safeName, act.autoBoost, act.currentResult,
            act.darkTheme, act.identity, act.lang, act.explMode,
            uiSnap, act.formattedDateStr(), isLatest, takeId
        );
    }

    static byte[] buildExportBytesFromSnapshot(ExportSnapshot s) {
        if (s == null) return null;
        if (s.kind == REQ_SAVE_WAV) {
            return s.isLatestNativeTake ? NativeBridge.nativeEncodeWav(s.autoBoost) : null;
        } else if (s.kind == REQ_SAVE_PNG && s.result != null) {
            return ReportCardRenderer.renderPng(s.result, s.darkTheme, s.identity, s.lang, s.uiCopy, s.dateStr);
        } else if (s.kind == REQ_SAVE_MD && s.result != null) {
            String md = buildMarkdownReport(s.nativeTakeId, s.isLatestNativeTake,
                s.lang, s.explMode, s.identity, s.dateStr, s.result, s.uiCopy);
            return (md != null && !md.isEmpty()) ? md.getBytes(StandardCharsets.UTF_8) : null;
        } else if (s.kind == REQ_SAVE_JSON && s.result != null) {
            String js = null;
            if (s.nativeTakeId > 0) {
                js = NativeBridge.nativeFormatTakeJson(s.nativeTakeId, s.lang, s.explMode, s.identity);
            } else if (s.isLatestNativeTake) {
                js = NativeBridge.nativeFormatJson(s.lang, s.explMode, s.identity);
            }
            return (js != null && !js.isEmpty()) ? js.getBytes(StandardCharsets.UTF_8) : null;
        }
        return null;
    }

    static int savedToastKeyForKind(int kind) {
        if (kind == REQ_SAVE_WAV) return NativeBridge.U_TOAST_SAVED_AUD;
        if (kind == REQ_SAVE_PNG) return NativeBridge.U_TOAST_SAVED_IMG;
        if (kind == REQ_SAVE_MD) return NativeBridge.U_TOAST_SAVED_TXT;
        return NativeBridge.U_TOAST_SAVED_JSON;
    }

    static void triggerSaveExport(final MainActivity act, final int kind, final String mime, final String ext) {
        long nowMs = SystemClock.elapsedRealtime();
        if (act.safPickerOpen && (nowMs - act.lastExportLaunchMs) > 120_000L) {
            act.safPickerOpen = false;
        }
        if (act.exportBusy || act.safPickerOpen || (nowMs - act.lastExportLaunchMs) < 750L) return;
        if (kind == REQ_SAVE_WAV && (!act.isViewingLatestAudioTake() || !NativeBridge.nativeHasAudio())) {
            Toast.makeText(act, act.ui[NativeBridge.U_TOAST_NEED_AUDIO], Toast.LENGTH_SHORT).show();
            return;
        }
        if (kind != REQ_SAVE_WAV && act.currentResult == null) {
            Toast.makeText(act, act.ui[NativeBridge.U_TOAST_NEED_AUDIO], Toast.LENGTH_SHORT).show();
            return;
        }
        act.lastExportLaunchMs = nowMs;

        final ExportSnapshot snap = captureExportSnapshot(act, kind, mime, ext);
        final ExportJob job = new ExportJob(snap);
        act.pendingExportJob = job;

        new Thread(new Runnable() {
            @Override
            public void run() {
                try {
                    byte[] bytes = buildExportBytesFromSnapshot(snap);
                    if (bytes == null || bytes.length == 0) {
                        job.complete(null, new IllegalStateException("Empty export data"));
                    } else {
                        job.complete(bytes, null);
                    }
                } catch (Throwable t) {
                    job.complete(null, t);
                }
            }
        }, "VgaPrecomputeSave").start();

        Intent i = new Intent(Intent.ACTION_CREATE_DOCUMENT);
        i.addCategory(Intent.CATEGORY_OPENABLE);
        i.setType(snap.mime);
        i.putExtra(Intent.EXTRA_TITLE, snap.safeName);
        try {
            act.safPickerOpen = true;
            act.startActivityForResult(i, kind);
        } catch (ActivityNotFoundException noSaf) {
            act.safPickerOpen = false;
            act.pendingExportJob = null;
            if (Build.VERSION.SDK_INT >= 29) {
                final Context appCtx = act.getApplicationContext();
                act.exportBusy = true;
                act.rebuildModalOverlay();
                new Thread(new Runnable() {
                    @Override public void run() {
                        boolean ok = false;
                        try {
                            byte[] payload = job.awaitBytes();
                            if (payload != null && payload.length > 0) {
                                AudioMediaHelper.saveToDownloadsMediaStore(appCtx, snap.safeName, snap.mime, payload);
                                ok = true;
                            }
                        } catch (Throwable ignored) {}
                        final boolean success = ok;
                        act.runOnUiThread(new Runnable() {
                            @Override public void run() {
                                act.exportBusy = false;
                                if (act.isFinishing() || act.isDestroyed()) return;
                                if (success) {
                                    Toast.makeText(act, act.ui[savedToastKeyForKind(kind)], Toast.LENGTH_SHORT).show();
                                    act.showExportSheet = false;
                                } else {
                                    Toast.makeText(act, act.ui[NativeBridge.U_TOAST_SAVE_ERR], Toast.LENGTH_LONG).show();
                                }
                                act.rebuildModalOverlay();
                            }
                        });
                    }
                }, "VgaSaveDownloads").start();
            } else {
                Toast.makeText(act, act.ui[NativeBridge.U_TOAST_SAVE_ERR], Toast.LENGTH_SHORT).show();
            }
        } catch (Exception e) {
            act.safPickerOpen = false;
            act.pendingExportJob = null;
            Toast.makeText(act, act.ui[NativeBridge.U_TOAST_SAVE_ERR], Toast.LENGTH_SHORT).show();
        }
    }

    static void triggerShareExport(final MainActivity act, final int kind, final String mime, final String ext) {
        long nowMs = SystemClock.elapsedRealtime();
        if (act.safPickerOpen && (nowMs - act.lastExportLaunchMs) > 120_000L) {
            act.safPickerOpen = false;
        }
        if (act.exportBusy || act.safPickerOpen || (nowMs - act.lastExportLaunchMs) < 500L) return;
        act.lastExportLaunchMs = nowMs;
        final Context appCtx = act.getApplicationContext();
        final ExportSnapshot snap = captureExportSnapshot(act, kind, mime, ext);
        act.exportBusy = true;
        act.rebuildModalOverlay();

        new Thread(new Runnable() {
            @Override
            public void run() {
                try {
                    final byte[] data = buildExportBytesFromSnapshot(snap);
                    if (data == null || data.length == 0) {
                        act.runOnUiThread(new Runnable() {
                            @Override public void run() {
                                act.exportBusy = false;
                                if (act.isFinishing() || act.isDestroyed()) return;
                                act.rebuildModalOverlay();
                                Toast.makeText(act, act.ui[NativeBridge.U_TOAST_NEED_AUDIO], Toast.LENGTH_SHORT).show();
                            }
                        });
                        return;
                    }
                    File dir = VgaShareProvider.getSharedExportsDir(appCtx);
                    long wallNow = System.currentTimeMillis();
                    File[] oldFiles = dir.listFiles();
                    if (oldFiles != null) {
                        for (File f : oldFiles) {
                            if (!f.getName().equals(snap.safeName)
                                    && (wallNow - f.lastModified()) > SHARED_EXPORT_TTL_MS) {
                                f.delete();
                            }
                        }
                    }
                    File out = new File(dir, snap.safeName);
                    AudioMediaHelper.writeBytesToFile(out, data);
                    final Uri uri = VgaShareProvider.uriForFile(snap.safeName);
                    act.runOnUiThread(new Runnable() {
                        @Override public void run() {
                            act.exportBusy = false;
                            if (act.isFinishing() || act.isDestroyed()) return;
                            act.showExportSheet = false;
                            act.rebuildModalOverlay();
                            try {
                                Intent share = new Intent(Intent.ACTION_SEND);
                                share.setType(snap.mime);
                                share.putExtra(Intent.EXTRA_STREAM, uri);
                                share.putExtra(Intent.EXTRA_SUBJECT, act.ui[NativeBridge.U_APP_TITLE]);
                                share.setClipData(ClipData.newRawUri("Export", uri));
                                share.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
                                act.startActivity(Intent.createChooser(share, act.ui[NativeBridge.U_EXPORT_BTN]));
                            } catch (Exception e) {
                                Toast.makeText(act, act.ui[NativeBridge.U_TOAST_SAVE_ERR] + ": " + e.getMessage(), Toast.LENGTH_LONG).show();
                            }
                        }
                    });
                } catch (final Throwable t) {
                    act.runOnUiThread(new Runnable() {
                        @Override public void run() {
                            act.exportBusy = false;
                            if (act.isFinishing() || act.isDestroyed()) return;
                            act.rebuildModalOverlay();
                            Toast.makeText(act, act.ui[NativeBridge.U_TOAST_SAVE_ERR] + ": " + t.getMessage(), Toast.LENGTH_LONG).show();
                        }
                    });
                }
            }
        }, "VgaShareWorker").start();
    }

    static void handleExportActivityResult(final MainActivity act, final int reqCode, final Uri uri) {
        final ExportJob job = act.pendingExportJob;
        act.pendingExportJob = null;
        final Context appCtx = act.getApplicationContext();
        final String fbMime = (reqCode == REQ_SAVE_WAV) ? "audio/wav"
            : (reqCode == REQ_SAVE_PNG) ? "image/png"
            : (reqCode == REQ_SAVE_MD) ? "text/markdown" : "application/json";
        final String fbExt = (reqCode == REQ_SAVE_WAV) ? ".wav"
            : (reqCode == REQ_SAVE_PNG) ? ".png"
            : (reqCode == REQ_SAVE_MD) ? ".md" : ".json";
        final ExportSnapshot fallbackSnap = (job != null && job.snap.kind == reqCode)
            ? job.snap
            : captureExportSnapshot(act, reqCode, fbMime, fbExt);
        act.exportBusy = true;
        act.rebuildModalOverlay();
        new Thread(new Runnable() {
            @Override public void run() {
                boolean ok = false;
                try {
                    byte[] payload = (job != null && job.snap.kind == reqCode)
                        ? job.awaitBytes()
                        : buildExportBytesFromSnapshot(fallbackSnap);
                    if (payload == null || payload.length == 0) {
                        throw new IllegalStateException("Empty export payload");
                    }
                    AudioMediaHelper.writeBytesToUri(appCtx, uri, payload);
                    ok = true;
                } catch (Throwable ignored) {
                    if (uri != null) {
                        try { DocumentsContract.deleteDocument(appCtx.getContentResolver(), uri); } catch (Throwable ignoredDel) {}
                    }
                } finally {
                    final boolean success = ok;
                    act.runOnUiThread(new Runnable() {
                        @Override public void run() {
                            act.exportBusy = false;
                            if (act.isFinishing() || act.isDestroyed()) return;
                            if (success) {
                                Toast.makeText(act, act.ui[savedToastKeyForKind(reqCode)], Toast.LENGTH_SHORT).show();
                                act.showExportSheet = false;
                            } else {
                                Toast.makeText(act, act.ui[NativeBridge.U_TOAST_SAVE_ERR], Toast.LENGTH_LONG).show();
                            }
                            act.rebuildModalOverlay();
                        }
                    });
                }
            }
        }, "VgaWriteExport").start();
    }
}
