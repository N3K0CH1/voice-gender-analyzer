/* Voice Gender & Acoustic Analyzer — Native Linux x86_64 Desktop & CLI Entry Point
   Zero external hard dependencies (runtime dlopen X11 / Wayland / PangoCairo / PulseAudio / ALSA). */

#include "linux_wayland.h"

int main(int argc, char **argv) {
    int pre_self_test = 0;
    for (int i = 1; i < argc; ++i) {
        if (strcmp(argv[i], "--self-test-gui") == 0) pre_self_test = 1;
    }
    if (!pre_self_test) load_linux_settings();

    VgaCliArgs args;
    vga_parse_cli_args(argc, argv, &args);
    if (args.invalid_err) return 1;
    if (args.show_version) {
        printf("Voice Gender & Acoustic Analyzer %s (Author: N3K0CH1) [Native Linux x86_64]\n", VGA_APP_VERSION);
        return 0;
    }
    if (args.show_help) {
        vga_print_cli_usage(argv[0], "Native Linux Edition", 1);
        return 0;
    }
    if (args.cli_mode || args.json_mode) {
        return vga_run_cli_mode(&args);
    }

    enumerate_linux_audio_devices();
    if (!g_identity_confirmed && !args.self_test) {
        g_show_onboarding = 1;
    }

    int rc = -1;
    if (args.self_test) {
        rc = run_headless_self_test(args.input_path, args.dump_dir);
    } else if (args.prefer_wl || !getenv("DISPLAY") || !getenv("DISPLAY")[0]) {
        rc = run_wayland_gui(args.input_path, args.self_test, args.dump_dir);
        if (rc != 0 && getenv("DISPLAY") && getenv("DISPLAY")[0]) {
            g_running = 1;
            rc = run_x11_gui(args.input_path, args.self_test, args.dump_dir);
        }
    } else {
        rc = run_x11_gui(args.input_path, args.self_test, args.dump_dir);
        if (rc != 0 && getenv("WAYLAND_DISPLAY") && getenv("WAYLAND_DISPLAY")[0]) {
            g_running = 1;
            rc = run_wayland_gui(args.input_path, args.self_test, args.dump_dir);
        }
    }
    if (rc != 0) {
        fprintf(stderr, "Voice Gender & Acoustic Analyzer: no X11 or Wayland display server available (use --cli or --json for terminal mode).\n");
        return 1;
    }

    free(g_px);
    free(g_clip_text);
    free(g_fdlg.pending_export);
    free(g_live_pcm);
    vga_free_audio_data(&g_cached_audio);
    vga_session_free_all();
    free(g_play_pcm_raw);
    free(g_play_pcm_boost);
    vga_free_result(&g_res);
    invalidate_md_cache();
    free(g_sc);
    return 0;
}
