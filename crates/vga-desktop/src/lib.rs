//! Library modules for `vga-desktop` (CLI parser, OS platform helpers, headless GUI self-test)
//! Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0 (+ Section 7(b)/(c) Attribution Notice)
//!
//! Exposed cleanly so `cargo test --workspace` tests Desktop platform & CLI invariants directly.

pub mod cli;
pub mod gpu_renderer;
pub mod platform;
pub mod self_test;
