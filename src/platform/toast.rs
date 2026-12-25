//! Optional Windows Toast notifications using a per-user `HKCU\Software\Classes\AppUserModelId` entry.

pub const TOAST_AUMID: &str = "rustyfiles.prayer";
pub const TOAST_GROUP: &str = "rustyfiles-prayer";

/// Escapes XML text and drops control characters other than tab.
pub fn escape_xml(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\t' => out.push(c),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

/// Builds a `ToastGeneric` XML payload with escaped title and body.
pub fn build_toast_xml(title: &str, body: &str) -> String {
    format!(
        r#"<toast><visual><binding template="ToastGeneric"><text>{}</text><text>{}</text></binding></visual></toast>"#,
        escape_xml(title),
        escape_xml(body)
    )
}

#[cfg(windows)]
pub fn ensure_aumid_registered() {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    use windows::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ,
        RegCloseKey, RegCreateKeyExW, RegSetValueExW,
    };
    use windows::core::w;

    let mut hkey = HKEY::default();
    // SAFETY: static null-terminated UTF-16 key name under HKCU\Software\Classes\AppUserModelId.
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            w!("Software\\Classes\\AppUserModelId\\rustyfiles.prayer"),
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
        return;
    }
    let name: Vec<u16> = OsStr::new("Prayer Times").encode_wide().chain(Some(0)).collect();
    let bytes = unsafe {
        std::slice::from_raw_parts(
            name.as_ptr() as *const u8,
            name.len() * std::mem::size_of::<u16>(),
        )
    };
    unsafe {
        let _ = RegSetValueExW(hkey, w!("DisplayName"), None, REG_SZ, Some(bytes));
        let _ = RegCloseKey(hkey);
    }
}

#[cfg(windows)]
pub fn unregister_aumid() {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RegDeleteTreeW};
    use windows::core::w;

    // SAFETY: static null-terminated UTF-16 subkey; ignores missing key.
    unsafe {
        let _ = RegDeleteTreeW(
            HKEY_CURRENT_USER,
            w!("Software\\Classes\\AppUserModelId\\rustyfiles.prayer"),
        );
    }
}

#[cfg(not(windows))]
pub fn unregister_aumid() {}

#[cfg(windows)]
pub fn show_toast(tag: &str, title: &str, body: &str) -> bool {
    use windows::Data::Xml::Dom::XmlDocument;
    use windows::UI::Notifications::{
        NotificationSetting, ToastNotification, ToastNotificationManager,
    };
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
    use windows::core::HSTRING;

    let xml = build_toast_xml(title, body);
    let tag = tag.to_string();
    std::thread::scope(|scope| {
        scope
            .spawn(move || {
                // SAFETY: initialized on dedicated MTA worker thread so WinRT never pumps UI messages.
                unsafe {
                    let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                }
                ensure_aumid_registered();
                let Ok(notifier) =
                    ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(TOAST_AUMID))
                else {
                    return false;
                };
                if !notifier.Setting().is_ok_and(|s| s == NotificationSetting::Enabled) {
                    return false;
                }
                let Ok(doc) = XmlDocument::new() else { return false };
                if doc.LoadXml(&HSTRING::from(xml)).is_err() {
                    return false;
                }
                let Ok(n) = ToastNotification::CreateToastNotification(&doc) else {
                    return false;
                };
                let _ = n.SetTag(&HSTRING::from(tag));
                let _ = n.SetGroup(&HSTRING::from(TOAST_GROUP));
                notifier.Show(&n).is_ok()
            })
            .join()
            .unwrap_or(false)
    })
}

#[cfg(not(windows))]
pub fn show_toast(_tag: &str, _title: &str, _body: &str) -> bool {
    false
}
