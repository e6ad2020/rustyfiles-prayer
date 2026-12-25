use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const APP_ID: &str = "rustyfiles-prayer";
pub const CONFIG_FILE_NAME: &str = "config.toml";
pub const MAX_OFFSET_MINUTES: i16 = 60;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CalcMethod {
    MuslimWorldLeague,
    #[default]
    Egyptian,
    Karachi,
    UmmAlQura,
    Dubai,
    MoonsightingCommittee,
    NorthAmerica,
    Kuwait,
    Qatar,
    Singapore,
    Tehran,
    Turkey,
    Other,
}

impl CalcMethod {
    pub const ALL: &'static [CalcMethod] = &[
        CalcMethod::Egyptian,
        CalcMethod::MuslimWorldLeague,
        CalcMethod::UmmAlQura,
        CalcMethod::Karachi,
        CalcMethod::NorthAmerica,
        CalcMethod::Dubai,
        CalcMethod::Kuwait,
        CalcMethod::Qatar,
        CalcMethod::MoonsightingCommittee,
        CalcMethod::Singapore,
        CalcMethod::Tehran,
        CalcMethod::Turkey,
        CalcMethod::Other,
    ];

    pub fn all() -> &'static [CalcMethod] {
        Self::ALL
    }

    pub fn to_adhan(self) -> adhan::Method {
        match self {
            CalcMethod::MuslimWorldLeague => adhan::Method::MuslimWorldLeague,
            CalcMethod::Egyptian => adhan::Method::Egyptian,
            CalcMethod::Karachi => adhan::Method::Karachi,
            CalcMethod::UmmAlQura => adhan::Method::UmmAlQura,
            CalcMethod::Dubai => adhan::Method::Dubai,
            CalcMethod::MoonsightingCommittee => adhan::Method::MoonsightingCommittee,
            CalcMethod::NorthAmerica => adhan::Method::NorthAmerica,
            CalcMethod::Kuwait => adhan::Method::Kuwait,
            CalcMethod::Qatar => adhan::Method::Qatar,
            CalcMethod::Singapore => adhan::Method::Singapore,
            CalcMethod::Tehran => adhan::Method::Tehran,
            CalcMethod::Turkey => adhan::Method::Turkey,
            CalcMethod::Other => adhan::Method::Other,
        }
    }

    pub fn short_name(self, ar: bool) -> &'static str {
        if ar {
            match self {
                CalcMethod::MuslimWorldLeague => "رابطة العالم الإسلامي",
                CalcMethod::Egyptian => "الهيئة المصرية",
                CalcMethod::Karachi => "كراتشي",
                CalcMethod::UmmAlQura => "أم القرى",
                CalcMethod::Dubai => "دبي",
                CalcMethod::MoonsightingCommittee => "لجنة رؤية الهلال",
                CalcMethod::NorthAmerica => "إيسنا",
                CalcMethod::Kuwait => "الكويت",
                CalcMethod::Qatar => "قطر",
                CalcMethod::Singapore => "سنغافورة",
                CalcMethod::Tehran => "طهران",
                CalcMethod::Turkey => "ديانت تركيا",
                CalcMethod::Other => "مخصص",
            }
        } else {
            match self {
                CalcMethod::MuslimWorldLeague => "MWL",
                CalcMethod::Egyptian => "Egyptian",
                CalcMethod::Karachi => "Karachi",
                CalcMethod::UmmAlQura => "Umm al-Qura",
                CalcMethod::Dubai => "Dubai",
                CalcMethod::MoonsightingCommittee => "Moonsighting",
                CalcMethod::NorthAmerica => "ISNA",
                CalcMethod::Kuwait => "Kuwait",
                CalcMethod::Qatar => "Qatar",
                CalcMethod::Singapore => "Singapore",
                CalcMethod::Tehran => "Tehran",
                CalcMethod::Turkey => "Diyanet",
                CalcMethod::Other => "Custom",
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MadhabPref {
    #[default]
    Shafi,
    Hanafi,
}

impl MadhabPref {
    pub fn to_adhan(self) -> adhan::Madhab {
        match self {
            MadhabPref::Shafi => adhan::Madhab::Shafi,
            MadhabPref::Hanafi => adhan::Madhab::Hanafi,
        }
    }

    pub fn label(self, ar: bool) -> &'static str {
        match (self, ar) {
            (MadhabPref::Shafi, false) => "Shafi",
            (MadhabPref::Hanafi, false) => "Hanafi",
            (MadhabPref::Shafi, true) => "الشافعي",
            (MadhabPref::Hanafi, true) => "الحنفي",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HighLatPref {
    #[default]
    Auto,
    MiddleOfTheNight,
    SeventhOfTheNight,
    TwilightAngle,
}

impl HighLatPref {
    pub const ALL: &'static [HighLatPref] = &[
        HighLatPref::Auto,
        HighLatPref::MiddleOfTheNight,
        HighLatPref::SeventhOfTheNight,
        HighLatPref::TwilightAngle,
    ];

    pub fn all() -> &'static [HighLatPref] {
        Self::ALL
    }

    pub fn label(self, ar: bool) -> &'static str {
        match (self, ar) {
            (HighLatPref::Auto, false) => "Auto",
            (HighLatPref::MiddleOfTheNight, false) => "Middle of Night",
            (HighLatPref::SeventhOfTheNight, false) => "1/7 of Night",
            (HighLatPref::TwilightAngle, false) => "Twilight Angle",
            (HighLatPref::Auto, true) => "تلقائي",
            (HighLatPref::MiddleOfTheNight, true) => "منتصف الليل",
            (HighLatPref::SeventhOfTheNight, true) => "سُبع الليل",
            (HighLatPref::TwilightAngle, true) => "زاوية الشفق",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PolarPref {
    #[default]
    AqrabYaum,
    AqrabBalad,
    Unresolved,
}

impl PolarPref {
    pub const ALL: &'static [PolarPref] = &[
        PolarPref::AqrabYaum,
        PolarPref::AqrabBalad,
        PolarPref::Unresolved,
    ];

    pub fn all() -> &'static [PolarPref] {
        Self::ALL
    }

    pub fn to_adhan(self) -> adhan::PolarCircleResolution {
        match self {
            PolarPref::AqrabYaum => adhan::PolarCircleResolution::AqrabYaum,
            PolarPref::AqrabBalad => adhan::PolarCircleResolution::AqrabBalad,
            PolarPref::Unresolved => adhan::PolarCircleResolution::Unresolved,
        }
    }

    pub fn label(self, ar: bool) -> &'static str {
        match (self, ar) {
            (PolarPref::AqrabYaum, false) => "Nearest Day",
            (PolarPref::AqrabBalad, false) => "Nearest Latitude",
            (PolarPref::Unresolved, false) => "Leave Empty",
            (PolarPref::AqrabYaum, true) => "أقرب يوم",
            (PolarPref::AqrabBalad, true) => "أقرب بلد",
            (PolarPref::Unresolved, true) => "ترك فارغاً",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PrayerOffsets {
    pub fajr: i16,
    pub sunrise: i16,
    pub dhuhr: i16,
    pub asr: i16,
    pub maghrib: i16,
    pub isha: i16,
}

impl PrayerOffsets {
    pub fn clamp_minutes(v: i16) -> f64 {
        v.clamp(-MAX_OFFSET_MINUTES, MAX_OFFSET_MINUTES) as f64
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LocationConfig {
    pub city: String,
    pub city_ar: Option<String>,
    pub country: String,
    pub latitude: f64,
    pub longitude: f64,
    pub timezone: Option<String>,
}

impl Default for LocationConfig {
    fn default() -> Self {
        Self {
            city: "Cairo".to_string(),
            city_ar: Some("القاهرة".to_string()),
            country: "Egypt".to_string(),
            latitude: 30.0444,
            longitude: 31.2357,
            timezone: None,
        }
    }
}

impl LocationConfig {
    pub fn display_city(&self, ar: bool) -> &str {
        if ar
            && let Some(name_ar) = self.city_ar.as_deref()
            && !name_ar.trim().is_empty()
        {
            return name_ar;
        }
        &self.city
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DockSlotPref {
    #[default]
    Right,
    Left,
}

impl DockSlotPref {
    pub fn as_wire_str(self) -> &'static str {
        match self {
            DockSlotPref::Right => "right",
            DockSlotPref::Left => "left",
        }
    }

    pub fn label(self, ar: bool) -> &'static str {
        match (self, ar) {
            (DockSlotPref::Right, false) => "Right Island",
            (DockSlotPref::Left, false) => "Left Island",
            (DockSlotPref::Right, true) => "الجزيرة اليمنى",
            (DockSlotPref::Left, true) => "الجزيرة اليسرى",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DockPositionPref {
    Start,
    #[default]
    Before,
    After,
}

impl DockPositionPref {
    pub const ALL: &'static [DockPositionPref] = &[
        DockPositionPref::Start,
        DockPositionPref::Before,
        DockPositionPref::After,
    ];

    pub fn as_wire_str(self) -> &'static str {
        match self {
            DockPositionPref::Start => "start",
            DockPositionPref::Before => "before",
            DockPositionPref::After => "after",
        }
    }

    pub fn label(self, slot: DockSlotPref, ar: bool) -> &'static str {
        match (slot, self, ar) {
            (DockSlotPref::Right, DockPositionPref::Start, false) => "Far left of island",
            (DockSlotPref::Right, DockPositionPref::Before, false) => "Before Clock",
            (DockSlotPref::Right, DockPositionPref::After, false) => "After Clock",
            (DockSlotPref::Left, DockPositionPref::Start, false) => "After Search",
            (DockSlotPref::Left, DockPositionPref::Before, false) => "Before Weather",
            (DockSlotPref::Left, DockPositionPref::After, false) => "After Weather",
            (DockSlotPref::Right, DockPositionPref::Start, true) => "أقصى يسار الجزيرة",
            (DockSlotPref::Right, DockPositionPref::Before, true) => "قبل الساعة",
            (DockSlotPref::Right, DockPositionPref::After, true) => "بعد الساعة",
            (DockSlotPref::Left, DockPositionPref::Start, true) => "بعد البحث",
            (DockSlotPref::Left, DockPositionPref::Before, true) => "قبل الطقس",
            (DockSlotPref::Left, DockPositionPref::After, true) => "بعد الطقس",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FontSizePref {
    #[default]
    Normal,
    Large,
    Xlarge,
}

impl FontSizePref {
    pub const ALL: &'static [FontSizePref] = &[
        FontSizePref::Normal,
        FontSizePref::Large,
        FontSizePref::Xlarge,
    ];

    pub fn as_wire_str(self) -> &'static str {
        match self {
            FontSizePref::Normal => "normal",
            FontSizePref::Large => "large",
            FontSizePref::Xlarge => "xlarge",
        }
    }

    pub fn width_scale(self) -> f32 {
        match self {
            FontSizePref::Normal => 1.0,
            FontSizePref::Large => 1.15,
            FontSizePref::Xlarge => 1.30,
        }
    }

    pub fn label(self, ar: bool) -> &'static str {
        match (self, ar) {
            (FontSizePref::Normal, false) => "Normal",
            (FontSizePref::Large, false) => "Large",
            (FontSizePref::Xlarge, false) => "Extra Large",
            (FontSizePref::Normal, true) => "عادي",
            (FontSizePref::Large, true) => "كبير",
            (FontSizePref::Xlarge, true) => "كبير جداً",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PillIconPref {
    #[default]
    ByPrayer,
    StaticMoon,
    None,
}

impl PillIconPref {
    pub const ALL: &'static [PillIconPref] = &[
        PillIconPref::ByPrayer,
        PillIconPref::StaticMoon,
        PillIconPref::None,
    ];

    pub fn label(self, ar: bool) -> &'static str {
        match (self, ar) {
            (PillIconPref::ByPrayer, false) => "By prayer",
            (PillIconPref::StaticMoon, false) => "Static moon",
            (PillIconPref::None, false) => "No icon",
            (PillIconPref::ByPrayer, true) => "حسب الصلاة",
            (PillIconPref::StaticMoon, true) => "هلال ثابت",
            (PillIconPref::None, true) => "بدون أيقونة",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PillStylePref {
    #[default]
    Full,
    NameAndTime,
    NameAndCountdown,
    CountdownOnly,
}

impl PillStylePref {
    pub const ALL: &'static [PillStylePref] = &[
        PillStylePref::Full,
        PillStylePref::NameAndTime,
        PillStylePref::NameAndCountdown,
        PillStylePref::CountdownOnly,
    ];

    pub fn label(self, ar: bool) -> &'static str {
        match (self, ar) {
            (PillStylePref::Full, false) => "Name + Time + Timer",
            (PillStylePref::NameAndTime, false) => "Name + Time",
            (PillStylePref::NameAndCountdown, false) => "Name + Timer",
            (PillStylePref::CountdownOnly, false) => "Timer Only",
            (PillStylePref::Full, true) => "الاسم + الوقت + العدّاد",
            (PillStylePref::NameAndTime, true) => "الاسم + الوقت",
            (PillStylePref::NameAndCountdown, true) => "الاسم + العدّاد",
            (PillStylePref::CountdownOnly, true) => "العدّاد فقط",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CountdownFormatPref {
    #[default]
    Hm,
    Colon,
}

impl CountdownFormatPref {
    pub fn as_wire_str(self) -> &'static str {
        match self {
            CountdownFormatPref::Hm => "hm",
            CountdownFormatPref::Colon => "colon",
        }
    }

    pub fn label(self, ar: bool) -> &'static str {
        match (self, ar) {
            (CountdownFormatPref::Hm, false) => "5h 24m",
            (CountdownFormatPref::Colon, false) => "05:24",
            (CountdownFormatPref::Hm, true) => "5س 24د",
            (CountdownFormatPref::Colon, true) => "05:24",
        }
    }
}

fn default_true() -> bool {
    true
}

fn default_show_seconds() -> u32 {
    60
}

fn default_custom_fajr_angle() -> f64 {
    18.0
}

fn default_custom_isha_angle() -> f64 {
    17.0
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub location: LocationConfig,
    pub method: CalcMethod,
    #[serde(default = "default_custom_fajr_angle")]
    pub custom_fajr_angle: f64,
    #[serde(default = "default_custom_isha_angle")]
    pub custom_isha_angle: f64,
    pub madhab: MadhabPref,
    pub high_latitude_rule: HighLatPref,
    pub polar_circle_resolution: PolarPref,
    pub ramadan_umm_al_qura: bool,
    pub offsets: PrayerOffsets,
    #[serde(default = "default_true")]
    pub time_format_24h: bool,
    #[serde(default)]
    pub dock_slot: DockSlotPref,
    #[serde(default)]
    pub dock_position: DockPositionPref,
    #[serde(default = "default_true")]
    pub show_pill_icon: bool,
    #[serde(default)]
    pub pill_icon: PillIconPref,
    #[serde(default)]
    pub pill_style: PillStylePref,
    #[serde(default)]
    pub font_size: FontSizePref,
    #[serde(default)]
    pub countdown_format: CountdownFormatPref,
    #[serde(default = "default_show_seconds")]
    pub show_seconds_under_secs: u32,
    #[serde(default = "default_true")]
    pub show_sunrise: bool,
    #[serde(default = "default_true")]
    pub show_qibla: bool,
    #[serde(default = "default_true")]
    pub show_panel_countdown: bool,
    #[serde(default = "default_true")]
    pub show_panel_subtitle: bool,
    #[serde(default = "default_true")]
    pub show_panel_badges: bool,
    #[serde(default = "default_true")]
    pub skip_sunrise_countdown: bool,
    pub notifications_enabled: bool,
    pub notify_before_mins: u8,
    pub start_with_windows: bool,
    pub language_override: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            location: LocationConfig::default(),
            method: CalcMethod::default(),
            custom_fajr_angle: default_custom_fajr_angle(),
            custom_isha_angle: default_custom_isha_angle(),
            madhab: MadhabPref::default(),
            high_latitude_rule: HighLatPref::default(),
            polar_circle_resolution: PolarPref::default(),
            ramadan_umm_al_qura: false,
            offsets: PrayerOffsets::default(),
            time_format_24h: true,
            dock_slot: DockSlotPref::default(),
            dock_position: DockPositionPref::default(),
            show_pill_icon: true,
            pill_icon: PillIconPref::default(),
            pill_style: PillStylePref::default(),
            font_size: FontSizePref::default(),
            countdown_format: CountdownFormatPref::default(),
            show_seconds_under_secs: default_show_seconds(),
            show_sunrise: true,
            show_qibla: true,
            show_panel_countdown: true,
            show_panel_subtitle: true,
            show_panel_badges: true,
            skip_sunrise_countdown: true,
            notifications_enabled: false,
            notify_before_mins: 0,
            start_with_windows: false,
            language_override: None,
        }
    }
}

impl Config {
    pub fn clamped_notify_before_mins(&self) -> u8 {
        self.notify_before_mins.min(60)
    }

    pub fn effective_pill_icon(&self) -> PillIconPref {
        if !self.show_pill_icon {
            PillIconPref::None
        } else {
            self.pill_icon
        }
    }
}

/// Resolves the user config path outside the add-on installation folder (`docs/addons.md`).
pub fn config_path() -> Option<PathBuf> {
    if let Some(override_path) = std::env::var_os("RUSTYFILES_PRAYER_CONFIG")
        && !override_path.is_empty()
    {
        return Some(PathBuf::from(override_path));
    }
    #[cfg(windows)]
    {
        std::env::var_os("APPDATA")
            .filter(|v| !v.is_empty())
            .map(|base| PathBuf::from(base).join(APP_ID).join(CONFIG_FILE_NAME))
    }
    #[cfg(not(windows))]
    {
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
            return Some(PathBuf::from(xdg).join(APP_ID).join(CONFIG_FILE_NAME));
        }
        std::env::var_os("HOME")
            .filter(|v| !v.is_empty())
            .map(|home| PathBuf::from(home).join(".config").join(APP_ID).join(CONFIG_FILE_NAME))
    }
}

impl Config {
    /// Loads config from `path`, falling back cleanly to `Config::default()` if absent or malformed.
    pub fn load_from(path: &Path) -> Self {
        let Ok(raw) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        toml::from_str(&raw).unwrap_or_default()
    }

    /// Saves config atomically via `<path>.tmp` -> flush -> rename.
    pub fn save_to(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)?;
        }
        let body = toml::to_string_pretty(self)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        let tmp_name = format!(
            "{}.tmp",
            path.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| CONFIG_FILE_NAME.to_string())
        );
        let tmp_path = path.with_file_name(tmp_name);
        {
            let mut file = std::fs::File::create(&tmp_path)?;
            file.write_all(body.as_bytes())?;
            file.flush()?;
        }
        std::fs::rename(&tmp_path, path)
    }
}
