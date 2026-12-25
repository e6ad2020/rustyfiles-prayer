//! Zero-polling prayer and pre-prayer notification scheduler driven by the daemon loop.

use std::collections::HashSet;

use crate::config::Config;
use crate::domain::prayer::{PrayerId, ScheduleSnapshot};

/// Maximum delay after a scheduled time during which a missed alert still fires.
pub const GRACE_WINDOW_SECS: i64 = 90;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotifyKind {
    PrePrayer(u8),
    AtPrayer,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingAlert {
    pub key: String,
    pub prayer: PrayerId,
    pub kind: NotifyKind,
    pub fire_at_unix: i64,
    pub local_time: String,
}

fn prayer_tag(id: PrayerId) -> &'static str {
    match id {
        PrayerId::Fajr => "fajr",
        PrayerId::Sunrise => "sunrise",
        PrayerId::Dhuhr => "dhuhr",
        PrayerId::Asr => "asr",
        PrayerId::Maghrib => "maghrib",
        PrayerId::Isha => "isha",
    }
}

/// Plans all fard prayer alerts (and optional pre-prayer reminders) for the active snapshot.
pub fn plan_alerts(snapshot: &ScheduleSnapshot, cfg: &Config) -> Vec<PendingAlert> {
    if !cfg.notifications_enabled {
        return Vec::new();
    }
    let pre_mins = cfg.clamped_notify_before_mins();
    let mut alerts = Vec::with_capacity(snapshot.today.entries.len() * 2 + 2);
    let mut push_entry = |id: PrayerId, ts: i64, local_time: &str| {
        if !id.is_fard() {
            return;
        }
        let tag = prayer_tag(id);
        alerts.push(PendingAlert {
            key: format!("{tag}-at-{ts}"),
            prayer: id,
            kind: NotifyKind::AtPrayer,
            fire_at_unix: ts,
            local_time: local_time.to_string(),
        });
        if pre_mins > 0 {
            let fire_at = ts.saturating_sub(i64::from(pre_mins) * 60);
            alerts.push(PendingAlert {
                key: format!("{tag}-pre{pre_mins}-{ts}"),
                prayer: id,
                kind: NotifyKind::PrePrayer(pre_mins),
                fire_at_unix: fire_at,
                local_time: local_time.to_string(),
            });
        }
    };

    for entry in &snapshot.today.entries {
        push_entry(entry.id, entry.timestamp.as_second(), &entry.local_time);
    }
    if snapshot.next_is_tomorrow
        && let Some(next) = &snapshot.next
    {
        push_entry(next.id, next.timestamp.as_second(), &next.local_time);
    }
    alerts
}

#[derive(Default)]
pub struct NotificationTracker {
    fired: HashSet<String>,
}

impl NotificationTracker {
    /// Returns alerts due right now (within `GRACE_WINDOW_SECS` and not yet fired)
    /// plus the earliest upcoming alert timestamp for daemon sleep alignment.
    pub fn poll_due(
        &mut self,
        now_unix: i64,
        snapshot: &ScheduleSnapshot,
        cfg: &Config,
    ) -> (Vec<PendingAlert>, Option<i64>) {
        let alerts = plan_alerts(snapshot, cfg);
        let mut due = Vec::new();
        let mut next_alert: Option<i64> = None;
        for alert in &alerts {
            if alert.fire_at_unix <= now_unix {
                let age = now_unix.saturating_sub(alert.fire_at_unix);
                if age <= GRACE_WINDOW_SECS && self.fired.insert(alert.key.clone()) {
                    due.push(alert.clone());
                }
            } else if !self.fired.contains(&alert.key) {
                next_alert = Some(match next_alert {
                    Some(prev) => prev.min(alert.fire_at_unix),
                    None => alert.fire_at_unix,
                });
            }
        }
        if self.fired.len() > 64 {
            let active: HashSet<&str> = alerts.iter().map(|a| a.key.as_str()).collect();
            self.fired.retain(|k| active.contains(k.as_str()));
        }
        (due, next_alert)
    }
}
