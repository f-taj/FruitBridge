//! What each operating system does in its own way. Every system offers the same
//! names, and nothing outside this folder asks which one it is.

/// For the emulator's ADB. On this port the user's own ADB does not meet it, and
/// without USB it cannot take the user's phone.
pub const PRIVATE_ADB: [(&str, &str); 4] = [("ANDROID_ADB_SERVER_PORT", "5039"), ("ADB_USB", "0"), ("ADB_LIBUSB", "0"), ("ADB_MDNS", "0")];

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::*;
