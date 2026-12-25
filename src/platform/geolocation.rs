//! Opt-in local Windows Geolocation (`0.01°` rounded, never called on startup, zero network).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoundedCoords {
    lat_centi: i32,
    lon_centi: i32,
}

impl RoundedCoords {
    /// Rounds degrees immediately to two decimals (~1.1 km). Rejects non-finite or out-of-range inputs.
    pub fn from_degrees(lat: f64, lon: f64) -> Option<Self> {
        if !lat.is_finite() || !lon.is_finite() || lat.abs() > 90.0 || lon.abs() > 180.0 {
            return None;
        }
        Some(Self {
            lat_centi: (lat * 100.0).round() as i32,
            lon_centi: (lon * 100.0).round() as i32,
        })
    }

    pub fn latitude(&self) -> f64 {
        f64::from(self.lat_centi) / 100.0
    }

    pub fn longitude(&self) -> f64 {
        f64::from(self.lon_centi) / 100.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeoResult {
    Found(RoundedCoords),
    PermissionDenied,
    Unavailable,
}

/// Returns true if any Windows location consent registry value explicitly says `"Deny"`.
pub fn is_consent_denied(user: Option<&str>, machine: Option<&str>, desktop_apps: Option<&str>) -> bool {
    let denied = |v: Option<&str>| v.is_some_and(|s| s.trim().eq_ignore_ascii_case("Deny"));
    denied(user) || denied(machine) || denied(desktop_apps)
}

#[cfg(windows)]
pub fn request_location_blocking() -> GeoResult {
    use std::sync::mpsc;
    use std::time::Duration;

    use windows::Devices::Geolocation::{Geolocator, PositionAccuracy, PositionStatus};
    use windows::Foundation::TimeSpan;
    use windows::Win32::Foundation::E_ACCESSDENIED;
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
    use windows::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW,
    };
    use windows::core::{PCWSTR, w};

    const LOCATE_TIMEOUT: Duration = Duration::from_secs(10);
    const MAX_POSITION_AGE: Duration = Duration::from_secs(15 * 60);

    fn read_reg_string(root: HKEY, subkey: PCWSTR, value: PCWSTR) -> Option<String> {
        let mut buf = [0u16; 64];
        let mut bytes = (buf.len() * std::mem::size_of::<u16>()) as u32;
        // SAFETY: buffer is stack-allocated and size matches bytes.
        let status = unsafe {
            RegGetValueW(
                root,
                subkey,
                value,
                RRF_RT_REG_SZ,
                None,
                Some(buf.as_mut_ptr() as *mut _),
                Some(&mut bytes),
            )
        };
        if status.is_err() {
            return None;
        }
        let units = (bytes as usize) / 2;
        let trimmed = buf[..units.min(buf.len())]
            .iter()
            .copied()
            .take_while(|&c| c != 0)
            .collect::<Vec<u16>>();
        Some(String::from_utf16_lossy(&trimmed))
    }

    let user = read_reg_string(
        HKEY_CURRENT_USER,
        w!("Software\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\location"),
        w!("Value"),
    );
    let machine = read_reg_string(
        HKEY_LOCAL_MACHINE,
        w!("Software\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\location"),
        w!("Value"),
    );
    let desktop = read_reg_string(
        HKEY_CURRENT_USER,
        w!("Software\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\location\\NonPackaged"),
        w!("Value"),
    );
    if is_consent_denied(user.as_deref(), machine.as_deref(), desktop.as_deref()) {
        return GeoResult::PermissionDenied;
    }

    let (tx, rx) = mpsc::channel();
    let spawned = std::thread::Builder::new().name("prayer-geo".into()).spawn(move || {
        // SAFETY: initialized on this dedicated worker thread in MTA mode.
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let res = (|| {
            let locator = Geolocator::new().map_err(|_| GeoResult::Unavailable)?;
            let _ = locator.SetDesiredAccuracy(PositionAccuracy::Default);
            let ticks = |d: Duration| TimeSpan { Duration: (d.as_nanos() / 100) as i64 };
            let op = locator
                .GetGeopositionAsyncWithAgeAndTimeout(ticks(MAX_POSITION_AGE), ticks(LOCATE_TIMEOUT))
                .map_err(|e| {
                    if e.code() == E_ACCESSDENIED {
                        GeoResult::PermissionDenied
                    } else {
                        GeoResult::Unavailable
                    }
                })?;
            match op.join() {
                Ok(pos) => {
                    let pt = pos
                        .Coordinate()
                        .and_then(|c| c.Point())
                        .and_then(|p| p.Position())
                        .ok()
                        .and_then(|b| RoundedCoords::from_degrees(b.Latitude, b.Longitude));
                    match pt {
                        Some(coords) => Ok(GeoResult::Found(coords)),
                        None => Err(GeoResult::Unavailable),
                    }
                }
                Err(e) if e.code() == E_ACCESSDENIED => Err(GeoResult::PermissionDenied),
                Err(_) => {
                    if locator.LocationStatus().is_ok_and(|s| s == PositionStatus::Disabled) {
                        Err(GeoResult::PermissionDenied)
                    } else {
                        Err(GeoResult::Unavailable)
                    }
                }
            }
        })();
        let out = res.unwrap_or_else(|e| e);
        let _ = tx.send(out);
    });
    if spawned.is_err() {
        return GeoResult::Unavailable;
    }
    rx.recv_timeout(Duration::from_secs(15)).unwrap_or(GeoResult::Unavailable)
}

#[cfg(not(windows))]
pub fn request_location_blocking() -> GeoResult {
    GeoResult::Unavailable
}
