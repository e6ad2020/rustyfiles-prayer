use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use jiff::Timestamp;

use crate::cli::CliOptions;
use crate::config::{Config, config_path};
use crate::domain::i18n::{self, resolve_lang};
use crate::domain::prayer::{ScheduleSnapshot, compute_snapshot, resolve_timezone};
use crate::ipc::look::{LookFile, read_look, resolve_addons_root_from_env, resolve_look_path_from_env};
use crate::ipc::publisher::WidgetPublisher;
use crate::ipc::widget::build_widget_payload;
use crate::platform::{InstanceCommand, autostart, current_pid, current_process_start_unix_ms, toast};

pub mod notify;

use notify::{NotificationTracker, NotifyKind};

pub const HEARTBEAT_SECS: u64 = 60;

/// Computes the wall-clock-aligned sleep duration: `min(next_event - now + 1, heartbeat_secs)`,
/// clamped to `1..=heartbeat_secs`.
pub fn next_wakeup_duration(now_unix: i64, next_prayer_unix: Option<i64>, heartbeat_secs: u64) -> Duration {
    let hb = heartbeat_secs.max(1);
    let secs = match next_prayer_unix {
        Some(target) => {
            let delta = target.saturating_sub(now_unix).saturating_add(1);
            if delta <= 1 {
                1
            } else {
                (delta as u64).min(hb)
            }
        }
        None => hb,
    };
    Duration::from_secs(secs)
}

/// Phase 5 hook for opening the native Win32 + Direct2D/DirectWrite + `rf-glass` settings window.
pub trait SettingsHost {
    fn open_settings(
        &mut self,
        config: &mut Config,
        look: Option<&LookFile>,
        look_path: Option<&Path>,
        cli_theme: Option<&str>,
        cli_lang: Option<&str>,
        on_save: &mut dyn FnMut(&Config),
    ) -> bool;
}

#[derive(Default)]
pub struct StubSettingsHost;

impl SettingsHost for StubSettingsHost {
    fn open_settings(
        &mut self,
        _config: &mut Config,
        _look: Option<&LookFile>,
        _look_path: Option<&Path>,
        _cli_theme: Option<&str>,
        _cli_lang: Option<&str>,
        _on_save: &mut dyn FnMut(&Config),
    ) -> bool {
        eprintln!("rustyfiles-prayer: settings UI is available on Windows");
        false
    }
}

struct CleanupGuard<'a>(&'a WidgetPublisher);

impl Drop for CleanupGuard<'_> {
    fn drop(&mut self) {
        self.0.cleanup();
    }
}

pub fn build_now_snapshot(
    cfg: &Config,
    opts: &CliOptions,
    look: Option<&LookFile>,
    now: Timestamp,
) -> (ScheduleSnapshot, crate::domain::i18n::UiLang, crate::ipc::widget::WidgetFileV1, Option<i64>) {
    let lang = resolve_lang(
        cfg.language_override.as_deref(),
        look.and_then(|l| l.language.as_deref()),
        opts.lang.as_deref(),
    );
    let tz = resolve_timezone(cfg);
    let snapshot = compute_snapshot(now, cfg, lang, &tz);
    let next_unix = snapshot.next.as_ref().map(|n| n.timestamp.as_second());
    let payload = build_widget_payload(
        &snapshot,
        cfg,
        lang,
        current_pid(),
        current_process_start_unix_ms(),
        now.as_second(),
    );
    (snapshot, lang, payload, next_unix)
}

pub fn build_now_payload(
    cfg: &Config,
    opts: &CliOptions,
    look: Option<&LookFile>,
    now: Timestamp,
) -> (crate::ipc::widget::WidgetFileV1, Option<i64>) {
    let (_, _, payload, next_unix) = build_now_snapshot(cfg, opts, look, now);
    (payload, next_unix)
}

pub fn run_daemon(
    opts: &CliOptions,
    rx: mpsc::Receiver<InstanceCommand>,
    settings_host: &mut impl SettingsHost,
) {
    let cfg_path: Option<PathBuf> = config_path();
    let mut pending_first_run = cfg_path.as_deref().is_some_and(|p| !p.exists()) && !opts.open_settings;
    let mut cfg = cfg_path.as_deref().map(Config::load_from).unwrap_or_default();
    let look_path = resolve_look_path_from_env();
    let Some(addons_root) = resolve_addons_root_from_env() else {
        eprintln!("rustyfiles-prayer: could not resolve rustyfiles addons root");
        return;
    };
    let publisher = WidgetPublisher::from_addons_root(&addons_root);
    let _cleanup = CleanupGuard(&publisher);
    let mut notifier = NotificationTracker::default();

    loop {
        let look = look_path.as_deref().and_then(read_look);
        let now = Timestamp::now();
        let (snapshot, lang, payload, next_unix) = build_now_snapshot(&cfg, opts, look.as_ref(), now);
        if let Err(e) = publisher.publish(&payload) {
            eprintln!("rustyfiles-prayer: failed to publish widget JSON: {e}");
        }
        let (due, next_alert_unix) = notifier.poll_due(now.as_second(), &snapshot, &cfg);
        for alert in due {
            let (title, body) = match alert.kind {
                NotifyKind::AtPrayer => i18n::toast_at_prayer(alert.prayer, &alert.local_time, lang),
                NotifyKind::PrePrayer(mins) => i18n::toast_pre_prayer(alert.prayer, mins, &alert.local_time, lang),
            };
            let _ = toast::show_toast(&alert.key, &title, &body);
        }

        if pending_first_run {
            pending_first_run = false;
            if settings_host.open_settings(
                &mut cfg,
                look.as_ref(),
                look_path.as_deref(),
                opts.theme.as_deref(),
                opts.lang.as_deref(),
                &mut |updated| publish_saved(updated, cfg_path.as_deref(), opts, look_path.as_deref(), &publisher),
            ) {
                continue;
            }
        }

        let earliest = [next_unix, next_alert_unix].into_iter().flatten().min();
        let wait = next_wakeup_duration(now.as_second(), earliest, HEARTBEAT_SECS);
        match rx.recv_timeout(wait) {
            Ok(InstanceCommand::OpenSettings) => {
                settings_host.open_settings(
                    &mut cfg,
                    look.as_ref(),
                    look_path.as_deref(),
                    opts.theme.as_deref(),
                    opts.lang.as_deref(),
                    &mut |updated| publish_saved(updated, cfg_path.as_deref(), opts, look_path.as_deref(), &publisher),
                );
            }
            Ok(InstanceCommand::CustomAction(slug)) => {
                if slug == "open_settings" {
                    settings_host.open_settings(
                        &mut cfg,
                        look.as_ref(),
                        look_path.as_deref(),
                        opts.theme.as_deref(),
                        opts.lang.as_deref(),
                        &mut |updated| publish_saved(updated, cfg_path.as_deref(), opts, look_path.as_deref(), &publisher),
                    );
                } else if slug == "refresh" {
                    continue;
                }
            }
            Ok(InstanceCommand::Quit) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
    }
}

fn publish_saved(
    cfg: &Config,
    cfg_path: Option<&Path>,
    opts: &CliOptions,
    look_path: Option<&Path>,
    publisher: &WidgetPublisher,
) {
    save_and_sync(cfg, cfg_path);
    let look = look_path.and_then(read_look);
    let (_, _, payload, _) = build_now_snapshot(cfg, opts, look.as_ref(), Timestamp::now());
    if let Err(e) = publisher.publish(&payload) {
        eprintln!("rustyfiles-prayer: failed to publish widget JSON: {e}");
    }
}

fn save_and_sync(cfg: &Config, cfg_path: Option<&Path>) {
    if let Some(path) = cfg_path
        && let Err(e) = cfg.save_to(path)
    {
        eprintln!("rustyfiles-prayer: failed to save config: {e}");
    }
    if let Err(e) = autostart::sync_autostart(cfg.start_with_windows) {
        eprintln!("rustyfiles-prayer: failed to update autostart entry: {e}");
    }
}
