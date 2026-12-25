//! Optional Windows autostart management (`HKCU\...\Run\rustyfiles-prayer`, OFF by default).

use std::path::Path;

pub const RUN_VALUE_NAME: &str = "rustyfiles-prayer";

pub fn format_run_command(exe: &Path) -> String {
    format!("\"{}\"", exe.display())
}

pub fn sync_autostart(enabled: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;

        use windows::Win32::System::Registry::{
            HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ,
            RegCloseKey, RegCreateKeyExW, RegDeleteKeyValueW, RegSetValueExW,
        };
        use windows::core::w;

        let run_key = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
        let val_name = w!("rustyfiles-prayer");

        if !enabled {
            // SAFETY: static null-terminated UTF-16 strings; missing value is ignored cleanly.
            unsafe {
                let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, run_key, val_name);
            }
            return Ok(());
        }

        let exe = std::env::current_exe().map_err(|e| format!("current_exe failed: {e}"))?;
        let cmd = format_run_command(&exe);
        let wide: Vec<u16> = OsStr::new(&cmd).encode_wide().chain(Some(0)).collect();
        let bytes = unsafe {
            std::slice::from_raw_parts(
                wide.as_ptr() as *const u8,
                wide.len() * std::mem::size_of::<u16>(),
            )
        };

        let mut hkey = HKEY::default();
        // SAFETY: creating/opening HKCU Run key with KEY_SET_VALUE and writing UTF-16 REG_SZ.
        let status = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                run_key,
                None,
                None,
                REG_OPTION_NON_VOLATILE,
                KEY_SET_VALUE,
                None,
                &mut hkey,
                None,
            )
        };
        if status.is_err() {
            return Err(format!("RegCreateKeyExW failed: {status:?}"));
        }
        let set_status = unsafe { RegSetValueExW(hkey, val_name, None, REG_SZ, Some(bytes)) };
        unsafe {
            let _ = RegCloseKey(hkey);
        }
        if set_status.is_err() {
            return Err(format!("RegSetValueExW failed: {set_status:?}"));
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = enabled;
        Ok(())
    }
}
