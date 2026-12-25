use serde::{Deserialize, Serialize};

use crate::config::{APP_ID, Config};
use crate::domain::i18n::{
    self, UiLang, badge_next, badge_now, countdown_expired, countdown_prefix, footer_settings_label,
    panel_header, prayer_name, qibla_text, until_prayer,
};
use crate::domain::prayer::{PrayerId, ScheduleSnapshot};

pub const WIDGET_SCHEMA_VERSION: u32 = 1;
pub const DEFAULT_TTL_SECS: u64 = 120;
pub const DEFAULT_ORDER: i32 = 100;
pub const SHOW_SECONDS_UNDER_SECS: u32 = 60;
pub const MIN_WIDTH_UNITS: f32 = 92.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WidgetFileV1 {
    pub version: u32,
    pub id: String,
    pub pid: u32,
    pub pid_start_unix_ms: i64,
    pub updated_at_unix: i64,
    pub ttl_secs: u64,
    pub title: String,
    pub slot: String,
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
}

/// Maps each prayer to an allowlisted `rf-core::dock_widget::WidgetIcon` name.
pub fn icon_for_prayer(id: PrayerId) -> &'static str {
    match id {
        PrayerId::Fajr | PrayerId::Isha => "moon",
        PrayerId::Sunrise => "sun-moon",
        PrayerId::Dhuhr | PrayerId::Asr => "sun",
        PrayerId::Maghrib => "sunset",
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

    let (pill_icon, primary_text, countdown, tooltip, countdown_label, countdown_target_unix) =
        if let Some(next) = &snapshot.next {
            let next_name = prayer_name(next.id, lang);
            let primary = format!("{next_name} {}", next.local_time);
            let cd = CountdownDto {
                target_unix: next.timestamp.as_second(),
                prefix: Some(countdown_prefix(lang).to_string()),
                expired_text: Some(countdown_expired(lang).to_string()),
                show_seconds_under_secs: SHOW_SECONDS_UNDER_SECS,
            };
            let tip = format!("{city} · {primary} · {qibla}");
            let label = until_prayer(next.id, snapshot.next_is_tomorrow, lang);
            (
                icon_for_prayer(next.id),
                primary,
                Some(cd),
                Some(tip),
                Some(label),
                Some(next.timestamp.as_second()),
            )
        } else {
            let primary = header.clone();
            let tip = format!("{city} · {method_name} · {qibla}");
            ("moon", primary, None, Some(tip), None, None)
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
            ("next", Some(badge_next(lang).to_string()))
        } else if is_current && entry.id.is_fard() {
            ("current", Some(badge_now(lang).to_string()))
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

    WidgetFileV1 {
        version: WIDGET_SCHEMA_VERSION,
        id: APP_ID.to_string(),
        pid,
        pid_start_unix_ms,
        updated_at_unix: now_unix,
        ttl_secs: DEFAULT_TTL_SECS,
        title: header.clone(),
        slot: "right".to_string(),
        order: DEFAULT_ORDER,
        pill: PillDto {
            icon: Some(pill_icon.to_string()),
            icon_tint: "default".to_string(),
            primary_text,
            secondary_text: None,
            countdown,
            min_width_units: Some(MIN_WIDTH_UNITS),
            tooltip,
        },
        panel: Some(PanelDto {
            header,
            subtitle: Some(format!("{city} · {method_name} · {qibla}")),
            countdown_label,
            countdown_target_unix,
            rows,
            footer_action: Some(FooterActionDto {
                label: footer_settings_label(lang).to_string(),
                action: "open_settings".to_string(),
            }),
        }),
    }
}
