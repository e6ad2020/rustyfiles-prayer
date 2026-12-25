use serde::{Deserialize, Serialize};

use crate::config::{APP_ID, Config, PillIconPref, PillStylePref};
use crate::domain::i18n::{
    self, UiLang, badge_next, badge_now, countdown_expired, countdown_prefix, countdown_units,
    footer_settings_label, panel_header, prayer_name, qibla_text, until_prayer,
};
use crate::domain::prayer::{PrayerId, ScheduleSnapshot};

pub const WIDGET_SCHEMA_VERSION: u32 = 1;
pub const DEFAULT_TTL_SECS: u64 = 120;
pub const DEFAULT_ORDER: i32 = 100;
pub const SHOW_SECONDS_UNDER_SECS: u32 = 60;
pub const MIN_WIDTH_UNITS: f32 = 98.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WidgetFileV1 {
    pub version: u32,
    pub id: String,
    pub pid: u32,
    pub pid_start_unix_ms: i64,
    pub updated_at_unix: i64,
    pub ttl_secs: u64,
    pub title: String,
    pub dir: String,
    pub slot: String,
    pub position: String,
    pub order: i32,
    pub pill: PillDto,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub panel: Option<PanelDto>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CountdownDto {
    pub target_unix: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expired_text: Option<String>,
    pub show_seconds_under_secs: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_h: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_m: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_s: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PillDto {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    pub icon_tint: String,
    pub primary_text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub countdown: Option<CountdownDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_width_units: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tooltip: Option<String>,
    pub text_size: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelRowDto {
    pub label: String,
    pub value: String,
    pub state: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub badge: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FooterActionDto {
    pub label: String,
    pub action: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelDto {
    pub header: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub countdown_label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub countdown_target_unix: Option<i64>,
    pub rows: Vec<PanelRowDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub footer_action: Option<FooterActionDto>,
    pub text_size: String,
}

/// Maps each prayer to an allowlisted `rf-core::dock_widget::WidgetIcon` name.
pub fn icon_for_prayer(id: PrayerId) -> &'static str {
    match id {
        PrayerId::Fajr => "cloud-moon",
        PrayerId::Sunrise => "sun-moon",
        PrayerId::Dhuhr => "sun",
        PrayerId::Asr => "cloud-sun",
        PrayerId::Maghrib => "sunset",
        PrayerId::Isha => "moon",
    }
}

pub fn build_widget_payload(
    snapshot: &ScheduleSnapshot,
    cfg: &Config,
    lang: UiLang,
    pid: u32,
    pid_start_unix_ms: i64,
    now_unix: i64,
) -> WidgetFileV1 {
    let header = panel_header(lang).to_string();
    let city = cfg.location.display_city(lang.is_ar());
    let method_name = cfg.method.short_name(lang.is_ar());
    let qibla = qibla_text(snapshot.qibla_deg, lang);
    let (unit_h, unit_m, unit_s) = countdown_units(lang);
    let text_size = cfg.font_size.as_wire_str().to_string();
    let width_scale = cfg.font_size.width_scale();

    let subtitle_full = if cfg.show_qibla {
        format!("{city} · {method_name} · {qibla}")
    } else {
        format!("{city} · {method_name}")
    };

    let (pill_icon, primary_text, countdown, min_width_units, tooltip, countdown_label, countdown_target_unix) =
        if let Some(next) = &snapshot.next {
            let next_name = prayer_name(next.id, lang);
            let full_primary = format!("{next_name} {}", next.local_time);
            let cd = CountdownDto {
                target_unix: next.timestamp.as_second(),
                prefix: Some(countdown_prefix(lang).to_string()),
                expired_text: Some(countdown_expired(lang).to_string()),
                show_seconds_under_secs: cfg.show_seconds_under_secs,
                format: Some(cfg.countdown_format.as_wire_str().to_string()),
                unit_h: Some(unit_h.to_string()),
                unit_m: Some(unit_m.to_string()),
                unit_s: Some(unit_s.to_string()),
            };
            let (primary, pill_cd, min_w) = match cfg.pill_style {
                PillStylePref::Full => (full_primary.clone(), Some(cd), MIN_WIDTH_UNITS),
                PillStylePref::NameAndTime => (full_primary.clone(), None, 90.0),
                PillStylePref::NameAndCountdown => (next_name.to_string(), Some(cd), 90.0),
                PillStylePref::CountdownOnly => (String::new(), Some(cd), 78.0),
            };
            let tip = if cfg.show_qibla {
                format!("{city} · {full_primary} · {qibla}")
            } else {
                format!("{city} · {full_primary}")
            };
            let label = until_prayer(next.id, snapshot.next_is_tomorrow, lang);
            (
                icon_for_prayer(next.id),
                primary,
                pill_cd,
                (min_w * width_scale).round(),
                Some(tip),
                cfg.show_panel_countdown.then_some(label),
                cfg.show_panel_countdown.then_some(next.timestamp.as_second()),
            )
        } else {
            let primary = header.clone();
            ("moon", primary, None, (MIN_WIDTH_UNITS * width_scale).round(), Some(subtitle_full.clone()), None, None)
        };

    let next_today_id = (!snapshot.next_is_tomorrow).then(|| snapshot.next.as_ref().map(|n| n.id)).flatten();
    let mut rows = Vec::with_capacity(snapshot.today.entries.len());
    for entry in &snapshot.today.entries {
        if entry.id == PrayerId::Sunrise && !cfg.show_sunrise {
            continue;
        }
        let is_next = next_today_id == Some(entry.id);
        let is_current = snapshot.current == Some(entry.id) && entry.timestamp.as_second() <= now_unix;
        let (state, badge) = if is_next {
            ("next", cfg.show_panel_badges.then(|| badge_next(lang).to_string()))
        } else if is_current && entry.id.is_fard() {
            ("current", cfg.show_panel_badges.then(|| badge_now(lang).to_string()))
        } else if entry.timestamp.as_second() < now_unix {
            ("passed", None)
        } else if !entry.id.is_fard() {
            ("muted", None)
        } else {
            ("normal", None)
        };
        rows.push(PanelRowDto {
            label: i18n::prayer_name(entry.id, lang).to_string(),
            value: entry.local_time.clone(),
            state: state.to_string(),
            badge,
        });
    }

    let resolved_icon = match cfg.effective_pill_icon() {
        PillIconPref::None => None,
        PillIconPref::StaticMoon => Some("moon".to_string()),
        PillIconPref::ByPrayer => Some(pill_icon.to_string()),
    };

    WidgetFileV1 {
        version: WIDGET_SCHEMA_VERSION,
        id: APP_ID.to_string(),
        pid,
        pid_start_unix_ms,
        updated_at_unix: now_unix,
        ttl_secs: DEFAULT_TTL_SECS,
        title: header.clone(),
        dir: if lang.is_ar() { "rtl" } else { "ltr" }.to_string(),
        slot: cfg.dock_slot.as_wire_str().to_string(),
        position: cfg.dock_position.as_wire_str().to_string(),
        order: DEFAULT_ORDER,
        pill: PillDto {
            icon: resolved_icon,
            icon_tint: "default".to_string(),
            primary_text,
            secondary_text: None,
            countdown,
            min_width_units: Some(min_width_units),
            tooltip,
            text_size: text_size.clone(),
        },
        panel: Some(PanelDto {
            header,
            subtitle: cfg.show_panel_subtitle.then_some(subtitle_full),
            countdown_label,
            countdown_target_unix,
            rows,
            footer_action: Some(FooterActionDto {
                label: footer_settings_label(lang).to_string(),
                action: "open_settings".to_string(),
            }),
            text_size,
        }),
    }
}
