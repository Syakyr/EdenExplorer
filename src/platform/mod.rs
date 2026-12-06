//! Compile-time OS backend selection.
//!
//! Every item here has the same signature on every target. The Windows
//! implementation lives in `windows.rs`, the Linux one in `linux.rs`, and
//! `cfg` picks one at build time. Code outside this module must call through
//! the facade and never name a `windows::` type, so new platform needs get
//! one function here instead of new `cfg` holes scattered through the GUI.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(windows)]
pub use windows::*;
