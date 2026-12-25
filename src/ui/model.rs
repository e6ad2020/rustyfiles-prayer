//! Cross-platform Settings window draft state, hit-testing, and RTL/LTR layout engine.

use crate::config::{
    CalcMethod, Config, CountdownFormatPref, DockPositionPref, DockSlotPref, FontSizePref,
    HighLatPref, MadhabPref, MAX_OFFSET_MINUTES, PillIconPref, PillStylePref, PolarPref,
};
use crate::domain::cities::{City, search_cities};
use crate::domain::i18n::{UiLang, resolve_lang, ui_strings};
use crate::platform::geolocation::GeoResult;

pub const HEADER_H: f32 = 56.0;
pub const FOOTER_H: f32 = 56.0;
pub const PAD: f32 = 16.0;
pub const MAX_CITY_RESULTS: usize = 4;
const NOTIFY_BEFORE_STEPS: &[u8] = &[0, 5, 10, 15, 20, 30, 45, 60];
const SHOW_SECONDS_STEPS: &[u32] = &[0, 60, 300, 600];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextField {
    Search,
    Latitude,
    Longitude,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlId {
    SearchInput,
    CityPick(usize),
    LatInput,
    LonInput,
    LocateBtn,
    MethodPrev,
    MethodNext,
    MadhabShafi,
    MadhabHanafi,
    HighLatPrev,
    HighLatNext,
    PolarPrev,
    PolarNext,
    RamadanToggle,
    OffsetDec(usize),
    OffsetInc(usize),
    DockSlotRight,
    DockSlotLeft,
    DockPosPrev,
    DockPosNext,
    PillStylePrev,
    PillStyleNext,
    FontSizePrev,
    FontSizeNext,
    PillIconPrev,
    PillIconNext,
    CountdownFmtHm,
    CountdownFmtColon,
    ShowSecsPrev,
    ShowSecsNext,
    ShowSunriseToggle,
    ShowQiblaToggle,
    ShowPanelCountdownToggle,
    ShowPanelSubtitleToggle,
    ShowPanelBadgesToggle,
    Format24hToggle,
    LangCycle,
    NotifyToggle,
    NotifyBeforeDec,
    NotifyBeforeInc,
    AutostartToggle,
    CancelBtn,
    SaveBtn,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl RectF {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }

    /// Mirrors `x` horizontally inside `[origin_x, origin_x + total_w]` for Arabic RTL.
    pub fn mirror_in(self, origin_x: f32, total_w: f32, rtl: bool) -> Self {
        if !rtl {
            return self;
        }
        Self {
            x: origin_x + total_w - (self.x - origin_x) - self.w,
            ..self
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ClickOutcome {
    None,
    RequestLocation,
    Cancel,
    Save(Box<Config>),
}

pub struct SettingsDraft {
    pub config: Config,
    pub search_query: String,
    pub lat_input: String,
    pub lon_input: String,
    pub focused: Option<TextField>,
    pub city_results: Vec<&'static City>,
    /// `(message, is_error)`
    pub status_msg: Option<(String, bool)>,
    pub locating: bool,
    pub scroll_y: f32,
    pub hovered: Option<ControlId>,
    pub saved_feedback: bool,
    pub has_saved: bool,
}

impl SettingsDraft {
    pub fn new(mut config: Config) -> Self {
        if !config.show_pill_icon {
            config.pill_icon = PillIconPref::None;
        }
        let lat_input = format!("{:.4}", config.location.latitude);
        let lon_input = format!("{:.4}", config.location.longitude);
        let city_results = search_cities("", MAX_CITY_RESULTS);
        Self {
            config,
            search_query: String::new(),
            lat_input,
            lon_input,
            focused: Some(TextField::Search),
            city_results,
            status_msg: None,
            locating: false,
            scroll_y: 0.0,
            hovered: None,
            saved_feedback: false,
            has_saved: false,
        }
    }

    pub fn effective_lang(&self, look_lang: Option<&str>, cli_lang: Option<&str>) -> UiLang {
        resolve_lang(self.config.language_override.as_deref(), look_lang, cli_lang)
    }

    pub fn refresh_cities(&mut self) {
        self.city_results = search_cities(&self.search_query, MAX_CITY_RESULTS);
    }

    pub fn handle_char(&mut self, ch: char) {
        if ch.is_control() {
            return;
        }
        match self.focused {
            Some(TextField::Search) => {
                if self.search_query.chars().count() < 64 {
                    self.search_query.push(ch);
                    self.refresh_cities();
                    self.saved_feedback = false;
                }
            }
            Some(TextField::Latitude) => {
                if is_coord_char(ch) && self.lat_input.len() < 16 {
                    self.lat_input.push(ch);
                    self.saved_feedback = false;
                }
            }
            Some(TextField::Longitude) if is_coord_char(ch) && self.lon_input.len() < 16 => {
                self.lon_input.push(ch);
                self.saved_feedback = false;
            }
            _ => {}
        }
    }

    pub fn handle_backspace(&mut self) {
        match self.focused {
            Some(TextField::Search) => {
                if self.search_query.pop().is_some() {
                    self.saved_feedback = false;
                }
                self.refresh_cities();
            }
            Some(TextField::Latitude) => {
                if self.lat_input.pop().is_some() {
                    self.saved_feedback = false;
                }
            }
            Some(TextField::Longitude) if self.lon_input.pop().is_some() => {
                self.saved_feedback = false;
            }
            _ => {}
        }
    }

    pub fn handle_paste(&mut self, text: &str) {
        for ch in text.chars() {
            if matches!(ch, '\r' | '\n' | '\t') {
                continue;
            }
            self.handle_char(ch);
        }
    }

    pub fn apply_geolocation(&mut self, res: GeoResult, lang: UiLang) {
        let s = ui_strings(lang);
        self.locating = false;
        match res {
            GeoResult::Found(coords) => {
                let lat = coords.latitude();
                let lon = coords.longitude();
                self.config.location.latitude = lat;
                self.config.location.longitude = lon;
                self.config.location.city = format!("{lat:.2}, {lon:.2}");
                self.config.location.city_ar = None;
                self.config.location.country.clear();
                self.config.location.timezone = None;
                self.lat_input = format!("{lat:.2}");
                self.lon_input = format!("{lon:.2}");
                self.status_msg = Some((s.loc_updated.to_string(), false));
            }
            GeoResult::PermissionDenied => {
                self.status_msg = Some((s.loc_denied.to_string(), true));
            }
            GeoResult::Unavailable => {
                self.status_msg = Some((s.loc_unavailable.to_string(), true));
            }
        }
    }

    pub fn handle_click(&mut self, id: ControlId, lang: UiLang) -> ClickOutcome {
        if !matches!(id, ControlId::SaveBtn | ControlId::CancelBtn) {
            self.saved_feedback = false;
        }
        match id {
            ControlId::SearchInput => {
                self.focused = Some(TextField::Search);
            }
            ControlId::LatInput => {
                self.focused = Some(TextField::Latitude);
            }
            ControlId::LonInput => {
                self.focused = Some(TextField::Longitude);
            }
            ControlId::CityPick(i) => {
                if let Some(&city) = self.city_results.get(i) {
                    self.config.location.city = city.name_en.to_string();
                    self.config.location.city_ar = Some(city.name_ar.to_string());
                    self.config.location.country = city.country_en.to_string();
                    self.config.location.latitude = city.lat;
                    self.config.location.longitude = city.lon;
                    self.config.location.timezone = Some(city.tz.to_string());
                    self.config.method = city.default_method;
                    self.lat_input = format!("{:.4}", city.lat);
                    self.lon_input = format!("{:.4}", city.lon);
                    self.status_msg = None;
                }
            }
            ControlId::LocateBtn => {
                if !self.locating {
                    self.locating = true;
                    let s = ui_strings(lang);
                    self.status_msg = Some((s.locating.to_string(), false));
                    return ClickOutcome::RequestLocation;
                }
            }
            ControlId::MethodPrev => step_enum(&mut self.config.method, CalcMethod::ALL, false),
            ControlId::MethodNext => step_enum(&mut self.config.method, CalcMethod::ALL, true),
            ControlId::MadhabShafi => self.config.madhab = MadhabPref::Shafi,
            ControlId::MadhabHanafi => self.config.madhab = MadhabPref::Hanafi,
            ControlId::HighLatPrev => step_enum(&mut self.config.high_latitude_rule, HighLatPref::ALL, false),
            ControlId::HighLatNext => step_enum(&mut self.config.high_latitude_rule, HighLatPref::ALL, true),
            ControlId::PolarPrev => step_enum(&mut self.config.polar_circle_resolution, PolarPref::ALL, false),
            ControlId::PolarNext => step_enum(&mut self.config.polar_circle_resolution, PolarPref::ALL, true),
            ControlId::RamadanToggle => self.config.ramadan_umm_al_qura = !self.config.ramadan_umm_al_qura,
            ControlId::OffsetDec(i) => self.adjust_offset(i, -1),
            ControlId::OffsetInc(i) => self.adjust_offset(i, 1),
            ControlId::DockSlotRight => self.config.dock_slot = DockSlotPref::Right,
            ControlId::DockSlotLeft => self.config.dock_slot = DockSlotPref::Left,
            ControlId::DockPosPrev => step_enum(&mut self.config.dock_position, DockPositionPref::ALL, false),
            ControlId::DockPosNext => step_enum(&mut self.config.dock_position, DockPositionPref::ALL, true),
            ControlId::PillStylePrev => step_enum(&mut self.config.pill_style, PillStylePref::ALL, false),
            ControlId::PillStyleNext => step_enum(&mut self.config.pill_style, PillStylePref::ALL, true),
            ControlId::FontSizePrev => step_enum(&mut self.config.font_size, FontSizePref::ALL, false),
            ControlId::FontSizeNext => step_enum(&mut self.config.font_size, FontSizePref::ALL, true),
            ControlId::PillIconPrev => {
                step_enum(&mut self.config.pill_icon, PillIconPref::ALL, false);
                self.config.show_pill_icon = self.config.pill_icon != PillIconPref::None;
            }
            ControlId::PillIconNext => {
                step_enum(&mut self.config.pill_icon, PillIconPref::ALL, true);
                self.config.show_pill_icon = self.config.pill_icon != PillIconPref::None;
            }
            ControlId::CountdownFmtHm => self.config.countdown_format = CountdownFormatPref::Hm,
            ControlId::CountdownFmtColon => self.config.countdown_format = CountdownFormatPref::Colon,
            ControlId::ShowSecsPrev => self.step_show_seconds(false),
            ControlId::ShowSecsNext => self.step_show_seconds(true),
            ControlId::ShowSunriseToggle => self.config.show_sunrise = !self.config.show_sunrise,
            ControlId::ShowQiblaToggle => self.config.show_qibla = !self.config.show_qibla,
            ControlId::ShowPanelCountdownToggle => self.config.show_panel_countdown = !self.config.show_panel_countdown,
            ControlId::ShowPanelSubtitleToggle => self.config.show_panel_subtitle = !self.config.show_panel_subtitle,
            ControlId::ShowPanelBadgesToggle => self.config.show_panel_badges = !self.config.show_panel_badges,
            ControlId::Format24hToggle => self.config.time_format_24h = !self.config.time_format_24h,
            ControlId::LangCycle => {
                self.config.language_override = match self.config.language_override.as_deref() {
                    None => Some("en".to_string()),
                    Some("en") => Some("ar".to_string()),
                    _ => None,
                };
            }
            ControlId::NotifyToggle => self.config.notifications_enabled = !self.config.notifications_enabled,
            ControlId::NotifyBeforeDec => self.step_notify_before(false),
            ControlId::NotifyBeforeInc => self.step_notify_before(true),
            ControlId::AutostartToggle => self.config.start_with_windows = !self.config.start_with_windows,
            ControlId::CancelBtn => return ClickOutcome::Cancel,
            ControlId::SaveBtn => {
                let lat = self.lat_input.trim().parse::<f64>();
                let lon = self.lon_input.trim().parse::<f64>();
                if let (Ok(lat), Ok(lon)) = (lat, lon)
                    && lat.is_finite()
                    && lon.is_finite()
                    && lat.abs() <= 90.0
                    && lon.abs() <= 180.0
                {
                    let moved = (self.config.location.latitude - lat).abs() > 0.0005
                        || (self.config.location.longitude - lon).abs() > 0.0005;
                    self.config.location.latitude = lat;
                    self.config.location.longitude = lon;
                    if moved {
                        self.config.location.city = format!("{lat:.2}, {lon:.2}");
                        self.config.location.city_ar = None;
                        self.config.location.timezone = None;
                    }
                    self.status_msg = None;
                    self.saved_feedback = true;
                    self.has_saved = true;
                    return ClickOutcome::Save(Box::new(self.config.clone()));
                }
                let s = ui_strings(lang);
                self.status_msg = Some((s.coords_invalid.to_string(), true));
            }
        }
        ClickOutcome::None
    }

    pub fn offset_value(&self, index: usize) -> i16 {
        match index {
            0 => self.config.offsets.fajr,
            1 => self.config.offsets.sunrise,
            2 => self.config.offsets.dhuhr,
            3 => self.config.offsets.asr,
            4 => self.config.offsets.maghrib,
            _ => self.config.offsets.isha,
        }
    }

    fn adjust_offset(&mut self, index: usize, delta: i16) {
        let slot = match index {
            0 => &mut self.config.offsets.fajr,
            1 => &mut self.config.offsets.sunrise,
            2 => &mut self.config.offsets.dhuhr,
            3 => &mut self.config.offsets.asr,
            4 => &mut self.config.offsets.maghrib,
            _ => &mut self.config.offsets.isha,
        };
        *slot = slot.saturating_add(delta).clamp(-MAX_OFFSET_MINUTES, MAX_OFFSET_MINUTES);
    }

    fn step_notify_before(&mut self, forward: bool) {
        let cur = self.config.clamped_notify_before_mins();
        let idx = NOTIFY_BEFORE_STEPS
            .iter()
            .position(|&v| v >= cur)
            .unwrap_or(NOTIFY_BEFORE_STEPS.len() - 1);
        let next_idx = if forward {
            (idx + 1).min(NOTIFY_BEFORE_STEPS.len() - 1)
        } else {
            idx.saturating_sub(1)
        };
        self.config.notify_before_mins = NOTIFY_BEFORE_STEPS[next_idx];
    }

    fn step_show_seconds(&mut self, forward: bool) {
        let cur = self.config.show_seconds_under_secs;
        let idx = SHOW_SECONDS_STEPS
            .iter()
            .position(|&v| v >= cur)
            .unwrap_or(SHOW_SECONDS_STEPS.len() - 1);
        let next_idx = if forward {
            (idx + 1).min(SHOW_SECONDS_STEPS.len() - 1)
        } else {
            idx.saturating_sub(1)
        };
        self.config.show_seconds_under_secs = SHOW_SECONDS_STEPS[next_idx];
    }
}

fn is_coord_char(ch: char) -> bool {
    ch.is_ascii_digit() || ch == '.' || ch == '-'
}

fn step_enum<T: Copy + PartialEq>(current: &mut T, items: &[T], forward: bool) {
    let idx = items.iter().position(|x| x == current).unwrap_or(0);
    let next = if forward {
        (idx + 1) % items.len()
    } else if idx == 0 {
        items.len() - 1
    } else {
        idx - 1
    };
    *current = items[next];
}

#[derive(Clone, Debug)]
pub struct HitItem {
    pub id: ControlId,
    pub rect: RectF,
    pub in_scroll: bool,
}

#[derive(Clone, Debug)]
pub struct LayoutPlan {
    pub scroll_rect: RectF,
    pub max_scroll: f32,
    pub items: Vec<HitItem>,
    pub sec_location_y: f32,
    pub sec_calc_y: f32,
    pub sec_offsets_y: f32,
    pub sec_dock_y: f32,
    pub sec_flyout_y: f32,
    pub sec_display_y: f32,
    pub status_y: Option<f32>,
    pub content_x: f32,
    pub content_w: f32,
}

impl LayoutPlan {
    pub fn find(&self, id: ControlId) -> Option<RectF> {
        self.items.iter().find(|i| i.id == id).map(|i| i.rect)
    }

    pub fn hit_test(&self, px: f32, py: f32, scroll_y: f32) -> Option<ControlId> {
        for item in self.items.iter().rev() {
            if item.in_scroll {
                if !self.scroll_rect.contains(px, py) {
                    continue;
                }
                if item.rect.contains(px, py + scroll_y) {
                    return Some(item.id);
                }
            } else if item.rect.contains(px, py) {
                return Some(item.id);
            }
        }
        None
    }
}

/// Computes the deterministic LTR or mirrored RTL layout for the settings window.
pub fn build_layout(width: f32, height: f32, rtl: bool, draft: &SettingsDraft) -> LayoutPlan {
    let content_x = PAD;
    let content_w = (width - 2.0 * PAD).max(240.0);
    let scroll_rect = RectF::new(0.0, HEADER_H, width, (height - HEADER_H - FOOTER_H).max(80.0));
    let mut items = Vec::with_capacity(64);
    let mut push = |id: ControlId, rect: RectF, in_scroll: bool| {
        items.push(HitItem {
            id,
            rect: rect.mirror_in(content_x, content_w, rtl),
            in_scroll,
        });
    };

    let mut y = HEADER_H + 10.0;

    // --- Location ---
    let sec_location_y = y;
    y += 22.0;
    push(ControlId::SearchInput, RectF::new(content_x, y, content_w, 34.0), true);
    y += 40.0;

    for i in 0..draft.city_results.len() {
        push(ControlId::CityPick(i), RectF::new(content_x, y, content_w, 28.0), true);
        y += 32.0;
    }

    let half_w = (content_w - 8.0) / 2.0;
    push(ControlId::LatInput, RectF::new(content_x, y + 16.0, half_w, 32.0), true);
    push(ControlId::LonInput, RectF::new(content_x + half_w + 8.0, y + 16.0, half_w, 32.0), true);
    y += 56.0;

    push(ControlId::LocateBtn, RectF::new(content_x, y, content_w, 32.0), true);
    y += 38.0;

    let status_y = if draft.status_msg.is_some() {
        let sy = y;
        y += 22.0;
        Some(sy)
    } else {
        None
    };

    y += 10.0;
    // --- Calculation ---
    let sec_calc_y = y;
    y += 22.0;
    let ctrl_w = (content_w * 0.52).clamp(160.0, 260.0);
    let ctrl_x = content_x + content_w - ctrl_w;
    let btn_sq = 28.0;
    let seg_w = (ctrl_w - 6.0) / 2.0;

    // Method stepper
    push(ControlId::MethodPrev, RectF::new(ctrl_x, y, btn_sq, 30.0), true);
    push(ControlId::MethodNext, RectF::new(ctrl_x + ctrl_w - btn_sq, y, btn_sq, 30.0), true);
    y += 36.0;

    // Madhab segmented buttons
    push(ControlId::MadhabShafi, RectF::new(ctrl_x, y, seg_w, 30.0), true);
    push(ControlId::MadhabHanafi, RectF::new(ctrl_x + seg_w + 6.0, y, seg_w, 30.0), true);
    y += 36.0;

    // High-latitude stepper
    push(ControlId::HighLatPrev, RectF::new(ctrl_x, y, btn_sq, 30.0), true);
    push(ControlId::HighLatNext, RectF::new(ctrl_x + ctrl_w - btn_sq, y, btn_sq, 30.0), true);
    y += 36.0;

    // Polar circle stepper
    push(ControlId::PolarPrev, RectF::new(ctrl_x, y, btn_sq, 30.0), true);
    push(ControlId::PolarNext, RectF::new(ctrl_x + ctrl_w - btn_sq, y, btn_sq, 30.0), true);
    y += 36.0;

    // Ramadan Umm al-Qura toggle
    push(ControlId::RamadanToggle, RectF::new(ctrl_x, y, ctrl_w, 30.0), true);
    y += 42.0;

    // --- Offsets ---
    let sec_offsets_y = y;
    y += 22.0;
    let col_w = (content_w - 10.0) / 2.0;
    for i in 0..6 {
        let col = (i % 2) as f32;
        let row = (i / 2) as f32;
        let ox = content_x + col * (col_w + 10.0);
        let oy = y + row * 34.0;
        let step_x = ox + col_w - 92.0;
        push(ControlId::OffsetDec(i), RectF::new(step_x, oy, 26.0, 26.0), true);
        push(ControlId::OffsetInc(i), RectF::new(step_x + 66.0, oy, 26.0, 26.0), true);
    }
    y += 3.0 * 34.0 + 12.0;

    // --- Dock Placement & Pill ---
    let sec_dock_y = y;
    y += 22.0;
    push(ControlId::DockSlotRight, RectF::new(ctrl_x, y, seg_w, 30.0), true);
    push(ControlId::DockSlotLeft, RectF::new(ctrl_x + seg_w + 6.0, y, seg_w, 30.0), true);
    y += 36.0;
    push(ControlId::DockPosPrev, RectF::new(ctrl_x, y, btn_sq, 30.0), true);
    push(ControlId::DockPosNext, RectF::new(ctrl_x + ctrl_w - btn_sq, y, btn_sq, 30.0), true);
    y += 36.0;
    push(ControlId::PillStylePrev, RectF::new(ctrl_x, y, btn_sq, 30.0), true);
    push(ControlId::PillStyleNext, RectF::new(ctrl_x + ctrl_w - btn_sq, y, btn_sq, 30.0), true);
    y += 36.0;
    push(ControlId::FontSizePrev, RectF::new(ctrl_x, y, btn_sq, 30.0), true);
    push(ControlId::FontSizeNext, RectF::new(ctrl_x + ctrl_w - btn_sq, y, btn_sq, 30.0), true);
    y += 36.0;
    push(ControlId::PillIconPrev, RectF::new(ctrl_x, y, btn_sq, 30.0), true);
    push(ControlId::PillIconNext, RectF::new(ctrl_x + ctrl_w - btn_sq, y, btn_sq, 30.0), true);
    y += 36.0;
    push(ControlId::CountdownFmtHm, RectF::new(ctrl_x, y, seg_w, 30.0), true);
    push(ControlId::CountdownFmtColon, RectF::new(ctrl_x + seg_w + 6.0, y, seg_w, 30.0), true);
    y += 36.0;
    push(ControlId::ShowSecsPrev, RectF::new(ctrl_x, y, btn_sq, 30.0), true);
    push(ControlId::ShowSecsNext, RectF::new(ctrl_x + ctrl_w - btn_sq, y, btn_sq, 30.0), true);
    y += 42.0;

    // --- Flyout Panel ---
    let sec_flyout_y = y;
    y += 22.0;
    push(ControlId::ShowSunriseToggle, RectF::new(ctrl_x, y, ctrl_w, 30.0), true);
    y += 36.0;
    push(ControlId::ShowQiblaToggle, RectF::new(ctrl_x, y, ctrl_w, 30.0), true);
    y += 36.0;
    push(ControlId::ShowPanelCountdownToggle, RectF::new(ctrl_x, y, ctrl_w, 30.0), true);
    y += 36.0;
    push(ControlId::ShowPanelSubtitleToggle, RectF::new(ctrl_x, y, ctrl_w, 30.0), true);
    y += 36.0;
    push(ControlId::ShowPanelBadgesToggle, RectF::new(ctrl_x, y, ctrl_w, 30.0), true);
    y += 42.0;

    // --- Display & System ---
    let sec_display_y = y;
    y += 22.0;
    push(ControlId::Format24hToggle, RectF::new(ctrl_x, y, ctrl_w, 30.0), true);
    y += 36.0;
    push(ControlId::LangCycle, RectF::new(ctrl_x, y, ctrl_w, 30.0), true);
    y += 36.0;
    push(ControlId::NotifyToggle, RectF::new(ctrl_x, y, ctrl_w, 30.0), true);
    y += 36.0;
    push(ControlId::NotifyBeforeDec, RectF::new(ctrl_x, y, btn_sq, 30.0), true);
    push(ControlId::NotifyBeforeInc, RectF::new(ctrl_x + ctrl_w - btn_sq, y, btn_sq, 30.0), true);
    y += 36.0;
    push(ControlId::AutostartToggle, RectF::new(ctrl_x, y, ctrl_w, 30.0), true);
    y += 42.0;

    let content_bottom = y + 8.0;
    let visible_bottom = HEADER_H + scroll_rect.h;
    let max_scroll = (content_bottom - visible_bottom).max(0.0);

    // Sticky footer buttons (Cancel, Save)
    let fy = height - FOOTER_H + 11.0;
    let btn_w = 104.0;
    push(ControlId::CancelBtn, RectF::new(content_x + content_w - 2.0 * btn_w - 8.0, fy, btn_w, 34.0), false);
    push(ControlId::SaveBtn, RectF::new(content_x + content_w - btn_w, fy, btn_w, 34.0), false);

    LayoutPlan {
        scroll_rect,
        max_scroll,
        items,
        sec_location_y,
        sec_calc_y,
        sec_offsets_y,
        sec_dock_y,
        sec_flyout_y,
        sec_display_y,
        status_y,
        content_x,
        content_w,
    }
}
