//! Platform identification. Window creation and event translation are delegated to winit.

/// Operating-system family detected at compile time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    /// Microsoft Windows.
    Windows,
    /// Linux and other Unix desktop environments.
    Linux,
    /// Apple macOS.
    MacOS,
    /// Any target not covered by the variants above.
    Other,
}

/// Return the target platform.
pub const fn current() -> Platform {
    if cfg!(target_os = "windows") { Platform::Windows }
    else if cfg!(target_os = "linux") { Platform::Linux }
    else if cfg!(target_os = "macos") { Platform::MacOS }
    else { Platform::Other }
}
