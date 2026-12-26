## Summary

<!-- Briefly describe what this PR changes and why. -->

## Verification Checklist

- [ ] `python3 scripts/gen_i18n.py --check` passes (if localization strings were edited)
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` passes with zero warnings
- [ ] `cargo test --workspace` and feature-matrix tests (`make test-core`) pass
- [ ] Preserves zero-`unsafe` invariants in `vga-tokens`, `vga-core`, `vga-icon`, `vga-charts`, and `vga-qa`
- [ ] Preserves 100% offline / zero-telemetry guarantees (no network access or Android `INTERNET` permissions)
- [ ] Preserves GNU GPL-3.0 licensing and `Copyright (C) 2026 N3K0CH1` attribution notices (`LICENSE` / `NOTICE`)
