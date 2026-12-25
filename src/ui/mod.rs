pub mod model;
pub mod theme;

#[cfg(windows)]
pub mod win32;

#[cfg(windows)]
pub type DefaultSettingsHost = win32::Win32SettingsHost;

#[cfg(not(windows))]
pub type DefaultSettingsHost = crate::daemon::StubSettingsHost;

/// Enables Per-Monitor V2 DPI awareness before any window is created.
pub fn init_dpi_awareness() {
    #[cfg(windows)]
    win32::init_dpi_awareness();
}
