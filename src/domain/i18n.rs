use super::prayer::PrayerId;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UiLang {
    #[default]
    En,
    Ar,
}

impl UiLang {
    pub fn from_code(code: &str) -> Self {
        let lower = code.trim().to_ascii_lowercase();
        if lower == "ar" || lower.starts_with("ar-") || lower.starts_with("ar_") {
            UiLang::Ar
        } else {
            UiLang::En
        }
    }

    pub fn is_ar(self) -> bool {
        self == UiLang::Ar
    }
}

/// Priority: explicit config override -> live `look.json` language -> `--lang` CLI flag -> English.
pub fn resolve_lang(override_lang: Option<&str>, look_lang: Option<&str>, cli_lang: Option<&str>) -> UiLang {
    for candidate in [override_lang, look_lang, cli_lang].into_iter().flatten() {
        let trimmed = candidate.trim();
        if !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case("system") {
            return UiLang::from_code(trimmed);
        }
    }
    UiLang::En
}

pub fn prayer_name(id: PrayerId, lang: UiLang) -> &'static str {
    match (id, lang) {
        (PrayerId::Fajr, UiLang::En) => "Fajr",
        (PrayerId::Sunrise, UiLang::En) => "Sunrise",
        (PrayerId::Dhuhr, UiLang::En) => "Dhuhr",
        (PrayerId::Asr, UiLang::En) => "Asr",
        (PrayerId::Maghrib, UiLang::En) => "Maghrib",
        (PrayerId::Isha, UiLang::En) => "Isha",
        (PrayerId::Fajr, UiLang::Ar) => "الفجر",
        (PrayerId::Sunrise, UiLang::Ar) => "الشروق",
        (PrayerId::Dhuhr, UiLang::Ar) => "الظهر",
        (PrayerId::Asr, UiLang::Ar) => "العصر",
        (PrayerId::Maghrib, UiLang::Ar) => "المغرب",
        (PrayerId::Isha, UiLang::Ar) => "العشاء",
    }
}

pub fn panel_header(lang: UiLang) -> &'static str {
    match lang {
        UiLang::En => "Prayer Times",
        UiLang::Ar => "مواقيت الصلاة",
    }
}

pub fn badge_now(lang: UiLang) -> &'static str {
    match lang {
        UiLang::En => "Now",
        UiLang::Ar => "الآن",
    }
}

pub fn badge_next(lang: UiLang) -> &'static str {
    match lang {
        UiLang::En => "Next",
        UiLang::Ar => "التالي",
    }
}

pub fn countdown_prefix(lang: UiLang) -> &'static str {
    match lang {
        UiLang::En => "in ",
        UiLang::Ar => "بعد ",
    }
}

pub fn countdown_expired(lang: UiLang) -> &'static str {
    match lang {
        UiLang::En => "Now",
        UiLang::Ar => "الآن",
    }
}

pub fn until_prayer(id: PrayerId, tomorrow: bool, lang: UiLang) -> String {
    let name = prayer_name(id, lang);
    match (lang, tomorrow) {
        (UiLang::En, false) => format!("Until {name}"),
        (UiLang::En, true) => format!("Until {name} (tomorrow)"),
        (UiLang::Ar, false) => format!("المتبقي حتى {name}"),
        (UiLang::Ar, true) => format!("المتبقي حتى {name} (غداً)"),
    }
}

pub fn qibla_text(bearing_deg: f64, lang: UiLang) -> String {
    let normalized = bearing_deg.rem_euclid(360.0);
    match lang {
        UiLang::En => format!("Qibla {normalized:.0}°"),
        UiLang::Ar => format!("القبلة \u{200E}{normalized:.0}°"),
    }
}

pub fn countdown_units(lang: UiLang) -> (&'static str, &'static str, &'static str) {
    match lang {
        UiLang::En => ("h", "m", "s"),
        UiLang::Ar => ("س", "د", "ث"),
    }
}

pub fn footer_settings_label(lang: UiLang) -> &'static str {
    match lang {
        UiLang::En => "Open Settings",
        UiLang::Ar => "فتح الإعدادات",
    }
}

pub fn format_local_time(hour: u8, minute: u8, format_24h: bool, lang: UiLang) -> String {
    if format_24h {
        format!("{hour:02}:{minute:02}")
    } else {
        let is_pm = hour >= 12;
        let h12 = match hour % 12 {
            0 => 12,
            h => h,
        };
        let suffix = match (lang, is_pm) {
            (UiLang::En, false) => "AM",
            (UiLang::En, true) => "PM",
            (UiLang::Ar, false) => "ص",
            (UiLang::Ar, true) => "م",
        };
        format!("{h12}:{minute:02} {suffix}")
    }
}

pub fn toast_at_prayer(id: PrayerId, local_time: &str, lang: UiLang) -> (String, String) {
    let name = prayer_name(id, lang);
    match lang {
        UiLang::En => (format!("{name} prayer"), format!("It is time for {name} ({local_time}).")),
        UiLang::Ar => (format!("صلاة {name}"), format!("حان الآن موعد صلاة {name} ({local_time}).")),
    }
}

pub fn toast_pre_prayer(id: PrayerId, mins: u8, local_time: &str, lang: UiLang) -> (String, String) {
    let name = prayer_name(id, lang);
    match lang {
        UiLang::En => (format!("{name} in {mins} min"), format!("{name} starts at {local_time}.")),
        UiLang::Ar => (format!("{name} بعد {mins} دقيقة"), format!("يبدأ وقت {name} الساعة {local_time}.")),
    }
}

pub struct UiStrings {
    pub title: &'static str,
    pub subtitle: &'static str,
    pub sec_location: &'static str,
    pub search_placeholder: &'static str,
    pub latitude: &'static str,
    pub longitude: &'static str,
    pub use_windows_loc: &'static str,
    pub locating: &'static str,
    pub loc_updated: &'static str,
    pub loc_denied: &'static str,
    pub loc_unavailable: &'static str,
    pub coords_invalid: &'static str,
    pub sec_calculation: &'static str,
    pub method: &'static str,
    pub madhab: &'static str,
    pub high_lat: &'static str,
    pub polar: &'static str,
    pub ramadan_uq: &'static str,
    pub sec_offsets: &'static str,
    pub sec_dock_pill: &'static str,
    pub dock_island: &'static str,
    pub dock_position: &'static str,
    pub pill_style: &'static str,
    pub font_size: &'static str,
    pub show_pill_icon: &'static str,
    pub countdown_style: &'static str,
    pub show_seconds: &'static str,
    pub seconds_off: &'static str,
    pub sec_flyout: &'static str,
    pub show_sunrise: &'static str,
    pub show_qibla: &'static str,
    pub show_panel_countdown: &'static str,
    pub show_panel_subtitle: &'static str,
    pub show_panel_badges: &'static str,
    pub sec_display: &'static str,
    pub time_24h: &'static str,
    pub language: &'static str,
    pub lang_auto: &'static str,
    pub notify_toggle: &'static str,
    pub notify_before: &'static str,
    pub notify_off_mins: &'static str,
    pub autostart: &'static str,
    pub on: &'static str,
    pub off: &'static str,
    pub cancel: &'static str,
    pub close: &'static str,
    pub saved_ok: &'static str,
    pub save: &'static str,
}

pub fn ui_strings(lang: UiLang) -> UiStrings {
    match lang {
        UiLang::En => UiStrings {
            title: "Prayer Times Settings",
            subtitle: "Offline calculation · Zero telemetry",
            sec_location: "Location",
            search_placeholder: "Search city (English or Arabic)…",
            latitude: "Latitude",
            longitude: "Longitude",
            use_windows_loc: "Use Windows Location (offline)",
            locating: "Requesting location…",
            loc_updated: "Location updated (rounded to 0.01°)",
            loc_denied: "Windows location permission is disabled",
            loc_unavailable: "Could not get a location right now",
            coords_invalid: "Latitude must be -90..90 and longitude -180..180",
            sec_calculation: "Calculation",
            method: "Method",
            madhab: "Asr Madhab",
            high_lat: "High Latitude",
            polar: "Polar Circle",
            ramadan_uq: "Ramadan +30m (Umm al-Qura)",
            sec_offsets: "Offsets (minutes)",
            sec_dock_pill: "Dock Placement & Pill",
            dock_island: "Dock island",
            dock_position: "Position",
            pill_style: "Pill content",
            font_size: "Font size",
            show_pill_icon: "Pill icon",
            countdown_style: "Countdown format",
            show_seconds: "Show seconds under",
            seconds_off: "Never",
            sec_flyout: "Flyout Panel",
            show_sunrise: "Show Sunrise",
            show_qibla: "Show Qibla bearing",
            show_panel_countdown: "Show countdown card",
            show_panel_subtitle: "Show location subtitle",
            show_panel_badges: "Show Now/Next badges",
            sec_display: "System & Preferences",
            time_24h: "24-hour clock",
            language: "Language",
            lang_auto: "Auto (follow rustyfiles)",
            notify_toggle: "Prayer notifications",
            notify_before: "Remind before",
            notify_off_mins: "At time",
            autostart: "Start with Windows",
            on: "On",
            off: "Off",
            cancel: "Cancel",
            close: "Close",
            saved_ok: "Saved",
            save: "Save",
        },
        UiLang::Ar => UiStrings {
            title: "إعدادات مواقيت الصلاة",
            subtitle: "حساب محلي دون إنترنت · بدون أي تتبّع",
            sec_location: "الموقع",
            search_placeholder: "ابحث عن مدينة (عربي أو إنجليزي)…",
            latitude: "خط العرض",
            longitude: "خط الطول",
            use_windows_loc: "استخدام موقع ويندوز (محلياً)",
            locating: "جارٍ تحديد الموقع…",
            loc_updated: "تم تحديث الموقع (مقرّب لأقرب \u{200E}0.01°)",
            loc_denied: "إذن الموقع معطّل في إعدادات ويندوز",
            loc_unavailable: "تعذّر الحصول على الموقع الآن",
            coords_invalid: "خط العرض بين \u{200E}-90 و90 وخط الطول بين \u{200E}-180 و180",
            sec_calculation: "طريقة الحساب",
            method: "الهيئة",
            madhab: "مذهب العصر",
            high_lat: "خطوط العرض العليا",
            polar: "الدائرة القطبية",
            ramadan_uq: "رمضان (\u{200E}+30 دقيقة · أم القرى)",
            sec_offsets: "تعديل الدقائق",
            sec_dock_pill: "موضع الشريط ومظهره",
            dock_island: "جزيرة الشريط",
            dock_position: "الترتيب",
            pill_style: "محتوى الشريط",
            font_size: "حجم الخط",
            show_pill_icon: "أيقونة الشريط",
            countdown_style: "شكل العدّاد",
            show_seconds: "إظهار الثواني قبل",
            seconds_off: "أبداً",
            sec_flyout: "اللوحة المنبثقة",
            show_sunrise: "إظهار الشروق",
            show_qibla: "إظهار اتجاه القبلة",
            show_panel_countdown: "إظهار بطاقة العدّاد",
            show_panel_subtitle: "إظهار الموقع والهيئة",
            show_panel_badges: "إظهار شارات الآن/التالي",
            sec_display: "النظام والتفضيلات",
            time_24h: "نظام 24 ساعة",
            language: "اللغة",
            lang_auto: "تلقائي (يتبع rustyfiles)",
            notify_toggle: "تنبيهات الصلاة",
            notify_before: "تنبيه قبل الوقت",
            notify_off_mins: "عند الوقت",
            autostart: "التشغيل مع ويندوز",
            on: "مفعّل",
            off: "معطّل",
            cancel: "إلغاء",
            close: "إغلاق",
            saved_ok: "تم الحفظ",
            save: "حفظ",
        },
    }
}
