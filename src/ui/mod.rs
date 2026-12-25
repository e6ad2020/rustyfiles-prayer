pub mod model;
pub mod theme;

#[cfg(windows)]
pub mod win32;

#[cfg(windows)]
pub type DefaultSettingsHost = win32::Win32SettingsHost;

#[cfg(not(windows))]
pub type DefaultSettingsHost = crate::daemon::StubSettingsHost;
