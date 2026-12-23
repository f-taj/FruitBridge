//! What each operating system does in its own way. Every system offers the same
//! names, and nothing outside this folder asks which one it is.
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::*;
