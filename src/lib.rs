//! The parts of PerfTray that do not call Windows, so that `cargo test` can check them.

pub mod cpu_usage;
pub mod overlay_layout;
