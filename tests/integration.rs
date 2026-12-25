use std::path::{Path, PathBuf};
use std::time::Duration;

use jiff::Timestamp;
use jiff::civil::date;
use jiff::tz::TimeZone;
use rustyfiles_prayer::cli::CliOptions;
use rustyfiles_prayer::config::{
    APP_ID, CalcMethod, Config, HighLatPref, LocationConfig, MadhabPref, PolarPref, PrayerOffsets,
};
use rustyfiles_prayer::daemon::{HEARTBEAT_SECS, next_wakeup_duration};
use rustyfiles_prayer::domain::cities::{normalize_search_text, search_cities};
use rustyfiles_prayer::domain::i18n::{UiLang, format_local_time, resolve_lang};
use rustyfiles_prayer::domain::prayer::{
    PrayerId, compute_day_schedule, compute_snapshot, qibla_bearing,
};
use rustyfiles_prayer::ipc::look::{resolve_addons_root, resolve_look_path};
use rustyfiles_prayer::ipc::publisher::WidgetPublisher;
use rustyfiles_prayer::ipc::widget::{DEFAULT_TTL_SECS, WIDGET_SCHEMA_VERSION, build_widget_payload};
use rustyfiles_prayer::platform::InstanceCommand;

fn city_cfg(city: &str, city_ar: &str, country: &str, lat: f64, lon: f64, tz: &str, method: CalcMethod) -> Config {
    Config {
        location: LocationConfig {
            city: city.to_string(),
            city_ar: Some(city_ar.to_string()),
            country: country.to_string(),
            latitude: lat,
            longitude: lon,
            timezone: Some(tz.to_string()),
        },
        method,
        ..Config::default()
    }
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rustyfiles-prayer-test-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn cairo_egyptian_winter_summer_and_dst_offset() {
    let cfg = city_cfg("Cairo", "القاهرة", "Egypt", 30.0444, 31.2357, "Africa/Cairo", CalcMethod::Egyptian);
    let tz = TimeZone::get("Africa/Cairo").unwrap();

    // Winter (UTC+2)
    let winter = compute_day_schedule(date(2026, 1, 15), &cfg, UiLang::En, &tz);
    assert_eq!(winter.entries.len(), 6);
    for pair in winter.entries.windows(2) {
        assert!(pair[0].timestamp < pair[1].timestamp, "winter times must be strictly increasing");
    }
    let winter_dhuhr = winter.get(PrayerId::Dhuhr).unwrap().timestamp.to_zoned(tz.clone());
    assert_eq!(winter_dhuhr.offset().seconds(), 2 * 3600);
    assert_eq!(winter_dhuhr.hour(), 12);

    // Pre-DST vs Post-DST in Egypt (last Friday of April 2026 = Apr 24)
    let pre_dst = compute_day_schedule(date(2026, 4, 23), &cfg, UiLang::En, &tz);
    let post_dst = compute_day_schedule(date(2026, 4, 25), &cfg, UiLang::En, &tz);
    let pre_offset = pre_dst.get(PrayerId::Dhuhr).unwrap().timestamp.to_zoned(tz.clone()).offset().seconds();
    let post_offset = post_dst.get(PrayerId::Dhuhr).unwrap().timestamp.to_zoned(tz.clone()).offset().seconds();
    assert_eq!(pre_offset, 2 * 3600);
    assert_eq!(post_offset, 3 * 3600);

    // Summer (UTC+3): Dhuhr shifts to ~13:00 local wall time
    let summer = compute_day_schedule(date(2026, 7, 15), &cfg, UiLang::En, &tz);
    assert_eq!(summer.entries.len(), 6);
    let summer_dhuhr = summer.get(PrayerId::Dhuhr).unwrap().timestamp.to_zoned(tz.clone());
    assert_eq!(summer_dhuhr.offset().seconds(), 3 * 3600);
    assert_eq!(summer_dhuhr.hour(), 13);
}

#[test]
fn makkah_umm_al_qura_normal_and_ramadan_isha_interval() {
    let mut cfg = city_cfg("Makkah", "مكة المكرمة", "Saudi Arabia", 21.4225, 39.8262, "Asia/Riyadh", CalcMethod::UmmAlQura);
    let tz = TimeZone::get("Asia/Riyadh").unwrap();

    let normal = compute_day_schedule(date(2026, 10, 21), &cfg, UiLang::En, &tz);
    let normal_diff = normal.get(PrayerId::Isha).unwrap().timestamp.as_second()
        - normal.get(PrayerId::Maghrib).unwrap().timestamp.as_second();
    assert_eq!(normal_diff, 90 * 60);

    cfg.ramadan_umm_al_qura = true;
    let ramadan = compute_day_schedule(date(2026, 10, 21), &cfg, UiLang::En, &tz);
    let ramadan_diff = ramadan.get(PrayerId::Isha).unwrap().timestamp.as_second()
        - ramadan.get(PrayerId::Maghrib).unwrap().timestamp.as_second();
    assert_eq!(ramadan_diff, 120 * 60);
}

#[test]
fn london_mwl_shafi_vs_hanafi_and_bst() {
    let mut cfg = city_cfg("London", "لندن", "United Kingdom", 51.5072, -0.1276, "Europe/London", CalcMethod::MuslimWorldLeague);
    cfg.high_latitude_rule = HighLatPref::Auto;
    let tz = TimeZone::get("Europe/London").unwrap();

    let shafi = compute_day_schedule(date(2026, 6, 21), &cfg, UiLang::En, &tz);
    assert_eq!(shafi.entries.len(), 6);
    assert_eq!(shafi.get(PrayerId::Dhuhr).unwrap().timestamp.to_zoned(tz.clone()).offset().seconds(), 3600);

    cfg.madhab = MadhabPref::Hanafi;
    let hanafi = compute_day_schedule(date(2026, 6, 21), &cfg, UiLang::En, &tz);
    let shafi_asr = shafi.get(PrayerId::Asr).unwrap().timestamp;
    let hanafi_asr = hanafi.get(PrayerId::Asr).unwrap().timestamp;
    assert!(hanafi_asr > shafi_asr, "Hanafi Asr must be strictly later than Shafi Asr");
}

#[test]
fn tromso_polar_midsummer_resolved_and_unresolved() {
    let mut cfg = city_cfg("Tromsø", "ترومسو", "Norway", 69.6492, 18.9553, "Europe/Oslo", CalcMethod::MuslimWorldLeague);
    let tz = TimeZone::get("Europe/Oslo").unwrap();

    cfg.polar_circle_resolution = PolarPref::AqrabYaum;
    let resolved = compute_day_schedule(date(2026, 6, 21), &cfg, UiLang::En, &tz);
    assert_eq!(resolved.entries.len(), 6, "AqrabYaum should resolve all 6 entries at Tromsø midsummer");
    for pair in resolved.entries.windows(2) {
        assert!(pair[0].timestamp <= pair[1].timestamp);
    }

    cfg.polar_circle_resolution = PolarPref::Unresolved;
    let unresolved = compute_day_schedule(date(2026, 6, 21), &cfg, UiLang::En, &tz);
    assert!(unresolved.entries.len() < 6, "Unresolved leaves polar-circle twilight times absent");
    assert!(unresolved.get(PrayerId::Dhuhr).is_some(), "Dhuhr should still compute");
}

#[test]
fn utc_midnight_crossings_stay_ordered_tokyo_and_new_york() {
    // Tokyo UTC+9: Fajr in summer falls on previous UTC date (~17:30 UTC).
    let tokyo = city_cfg("Tokyo", "طوكيو", "Japan", 35.6762, 139.6503, "Asia/Tokyo", CalcMethod::MuslimWorldLeague);
    let tokyo_tz = TimeZone::get("Asia/Tokyo").unwrap();
    let t_sched = compute_day_schedule(date(2026, 6, 21), &tokyo, UiLang::En, &tokyo_tz);
    assert_eq!(t_sched.entries.len(), 6);
    for pair in t_sched.entries.windows(2) {
        assert!(pair[0].timestamp < pair[1].timestamp, "Tokyo times must stay strictly ordered");
    }
    assert_eq!(t_sched.get(PrayerId::Fajr).unwrap().timestamp.to_zoned(tokyo_tz.clone()).date(), date(2026, 6, 21));

    // New York UTC-4: Isha in summer falls on next UTC date (~02:00 UTC).
    let ny = city_cfg("New York", "نيويورك", "United States", 40.7128, -74.0060, "America/New_York", CalcMethod::NorthAmerica);
    let ny_tz = TimeZone::get("America/New_York").unwrap();
    let n_sched = compute_day_schedule(date(2026, 6, 21), &ny, UiLang::En, &ny_tz);
    assert_eq!(n_sched.entries.len(), 6);
    for pair in n_sched.entries.windows(2) {
        assert!(pair[0].timestamp < pair[1].timestamp, "New York times must stay strictly ordered");
    }
    assert_eq!(n_sched.get(PrayerId::Isha).unwrap().timestamp.to_zoned(ny_tz.clone()).date(), date(2026, 6, 21));
}

#[test]
fn post_isha_rollover_selects_tomorrows_fajr() {
    let cfg = city_cfg("Cairo", "القاهرة", "Egypt", 30.0444, 31.2357, "Africa/Cairo", CalcMethod::Egyptian);
    let tz = TimeZone::get("Africa/Cairo").unwrap();
    let today = compute_day_schedule(date(2026, 12, 24), &cfg, UiLang::En, &tz);
    let isha_ts = today.get(PrayerId::Isha).unwrap().timestamp;
    let after_isha = Timestamp::from_second(isha_ts.as_second() + 600).unwrap();

    let snap = compute_snapshot(after_isha, &cfg, UiLang::En, &tz);
    assert_eq!(snap.current, Some(PrayerId::Isha));
    assert!(snap.next_is_tomorrow);
    let next = snap.next.unwrap();
    assert_eq!(next.id, PrayerId::Fajr);
    assert_eq!(next.timestamp.to_zoned(tz.clone()).date(), date(2026, 12, 25));

    // Pre-Fajr on the next morning: Fajr is next, and tonight's future Isha must stay normal.
    let before_fajr = Timestamp::from_second(next.timestamp.as_second() - 3600).unwrap();
    let pre_snap = compute_snapshot(before_fajr, &cfg, UiLang::En, &tz);
    assert_eq!(pre_snap.current, Some(PrayerId::Isha));
    let payload = build_widget_payload(&pre_snap, &cfg, UiLang::En, 1, 1, before_fajr.as_second());
    let rows = &payload.panel.unwrap().rows;
    assert_eq!(rows[0].state, "next");
    assert_eq!(rows[5].state, "normal");
    assert_eq!(rows[5].badge, None);
}

#[test]
fn offsets_and_qibla_bearing_are_accurate() {
    let base_cfg = city_cfg("Cairo", "القاهرة", "Egypt", 30.0444, 31.2357, "Africa/Cairo", CalcMethod::Egyptian);
    let mut offset_cfg = base_cfg.clone();
    offset_cfg.offsets = PrayerOffsets { fajr: 5, maghrib: -3, ..PrayerOffsets::default() };
    let tz = TimeZone::get("Africa/Cairo").unwrap();

    let base = compute_day_schedule(date(2026, 3, 10), &base_cfg, UiLang::En, &tz);
    let shifted = compute_day_schedule(date(2026, 3, 10), &offset_cfg, UiLang::En, &tz);
    assert_eq!(
        shifted.get(PrayerId::Fajr).unwrap().timestamp.as_second()
            - base.get(PrayerId::Fajr).unwrap().timestamp.as_second(),
        5 * 60
    );
    assert_eq!(
        shifted.get(PrayerId::Maghrib).unwrap().timestamp.as_second()
            - base.get(PrayerId::Maghrib).unwrap().timestamp.as_second(),
        -3 * 60
    );

    let cairo_qibla = qibla_bearing(30.0444, 31.2357);
    assert!((cairo_qibla - 136.1).abs() < 0.5, "unexpected Cairo qibla: {cairo_qibla}");
    let jakarta_qibla = qibla_bearing(-6.2, 106.8);
    assert!((jakarta_qibla - 295.15).abs() < 0.5, "unexpected Jakarta qibla: {jakarta_qibla}");
}

#[test]
fn offline_city_search_handles_english_arabic_and_normalization() {
    assert_eq!(normalize_search_text("مكّةَ المكرّمة"), "مكه المكرمه");
    assert_eq!(normalize_search_text("أسيوط"), "اسيوط");
    assert_eq!(normalize_search_text("Tromsø"), "tromso");

    assert_eq!(search_cities("cairo", 3)[0].name_en, "Cairo");
    assert_eq!(search_cities("القاهرة", 3)[0].name_en, "Cairo");
    assert_eq!(search_cities("القاهره", 3)[0].name_en, "Cairo");
    assert_eq!(search_cities("اسيوط", 3)[0].name_en, "Asyut");
    assert_eq!(search_cities("مكّة", 3)[0].name_en, "Makkah");
    assert_eq!(search_cities("الرياض", 3)[0].name_en, "Riyadh");
    assert_eq!(search_cities("london", 3)[0].name_en, "London");
    assert_eq!(search_cities("tromso", 3)[0].name_en, "Tromsø");
    assert!(!search_cities("", 5).is_empty());
}

#[test]
fn cli_parser_supports_addon_flags_and_ignores_unknown() {
    let opts = CliOptions::parse([
        "--theme",
        "dark",
        "--lang=ar",
        "--settings",
        "--dock-action",
        "refresh",
        "--future-flag",
        "value",
        "positional",
        "--quit",
        "--uninstall",
    ]);
    assert_eq!(opts.theme.as_deref(), Some("dark"));
    assert_eq!(opts.lang.as_deref(), Some("ar"));
    assert!(opts.open_settings);
    assert_eq!(opts.dock_action.as_deref(), Some("refresh"));
    assert!(opts.quit);
    assert!(opts.uninstall);

    assert_eq!(resolve_lang(None, Some("ar-EG"), Some("en")), UiLang::Ar);
    assert_eq!(resolve_lang(Some("en"), Some("ar"), None), UiLang::En);
    assert_eq!(format_local_time(15, 7, false, UiLang::En), "3:07 PM");
    assert_eq!(format_local_time(0, 5, false, UiLang::Ar), "12:05 ص");
    assert_eq!(format_local_time(15, 7, true, UiLang::En), "15:07");
}

#[test]
fn config_roundtrip_and_atomic_publisher_cleanup() {
    let dir = temp_dir("config-pub");
    let cfg_file = dir.join("config.toml");
    let mut cfg = Config {
        method: CalcMethod::UmmAlQura,
        ramadan_umm_al_qura: true,
        madhab: MadhabPref::Hanafi,
        ..Config::default()
    };
    cfg.offsets.fajr = 2;
    cfg.save_to(&cfg_file).unwrap();
    let loaded = Config::load_from(&cfg_file);
    assert_eq!(loaded, cfg);

    let tz = TimeZone::get("Africa/Cairo").unwrap();
    let now = Timestamp::from_second(1_798_100_000).unwrap();
    let snap = compute_snapshot(now, &cfg, UiLang::En, &tz);
    let payload = build_widget_payload(&snap, &cfg, UiLang::En, 4242, 1_798_099_000_000, now.as_second());

    let publisher = WidgetPublisher::from_addons_root(&dir);
    publisher.publish(&payload).unwrap();
    assert!(publisher.target_path().is_file());
    assert!(!publisher.tmp_path().exists(), ".tmp must not remain after atomic rename");

    publisher.cleanup();
    assert!(!publisher.target_path().exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn widget_payload_matches_v1_contract_in_english_and_arabic() {
    const ALLOWED_ICONS: &[&str] = &[
        "moon", "sun", "sunset", "sun-moon", "cloud-sun", "cloud-moon", "clock", "timer",
        "bell", "bell-off", "calendar", "calendar-clock", "sparkles", "star", "puzzle",
    ];
    const ALLOWED_STATES: &[&str] = &["normal", "passed", "current", "next", "muted"];

    let cfg = city_cfg("Cairo", "القاهرة", "Egypt", 30.0444, 31.2357, "Africa/Cairo", CalcMethod::Egyptian);
    let tz = TimeZone::get("Africa/Cairo").unwrap();
    let midday = tz.to_ambiguous_zoned(date(2026, 12, 24).at(13, 30, 0, 0)).compatible().unwrap().timestamp();
    let snap = compute_snapshot(midday, &cfg, UiLang::En, &tz);

    for (lang, expected_header, expected_footer) in [
        (UiLang::En, "Prayer Times", "Open Settings"),
        (UiLang::Ar, "مواقيت الصلاة", "فتح الإعدادات"),
    ] {
        let payload = build_widget_payload(&snap, &cfg, lang, 1234, 1_798_000_000_000, midday.as_second());
        let bytes = serde_json::to_vec(&payload).unwrap();
        assert!(bytes.len() <= 16 * 1024, "payload exceeds 16 KiB limit");

        let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(v["version"], WIDGET_SCHEMA_VERSION);
        assert_eq!(v["id"], APP_ID);
        assert_eq!(v["pid"], 1234);
        assert_eq!(v["ttl_secs"], DEFAULT_TTL_SECS);
        assert_eq!(v["slot"], "right");
        assert!(ALLOWED_ICONS.contains(&v["pill"]["icon"].as_str().unwrap()));
        assert!(v["pill"]["countdown"]["target_unix"].as_i64().unwrap() > midday.as_second());

        let panel = &v["panel"];
        assert_eq!(panel["header"], expected_header);
        assert_eq!(panel["footer_action"]["label"], expected_footer);
        assert_eq!(panel["footer_action"]["action"], "open_settings");
        let rows = panel["rows"].as_array().unwrap();
        assert_eq!(rows.len(), 6);
        for row in rows {
            assert!(ALLOWED_STATES.contains(&row["state"].as_str().unwrap()));
        }
    }
}

#[test]
fn wakeup_look_resolution_and_command_codec() {
    assert_eq!(next_wakeup_duration(100, Some(110), HEARTBEAT_SECS), Duration::from_secs(11));
    assert_eq!(next_wakeup_duration(100, Some(500), HEARTBEAT_SECS), Duration::from_secs(60));
    assert_eq!(next_wakeup_duration(100, Some(90), HEARTBEAT_SECS), Duration::from_secs(1));
    assert_eq!(next_wakeup_duration(100, None, HEARTBEAT_SECS), Duration::from_secs(60));

    let look = resolve_look_path(
        None,
        Some(Path::new("/addons/rustyfiles-prayer/0.1.0/rustyfiles-prayer.exe")),
        None,
    );
    assert_eq!(look, Some(PathBuf::from("/addons/look.json")));
    assert_eq!(
        resolve_addons_root(Some(Path::new("/custom/look.json")), None, None),
        Some(PathBuf::from("/custom"))
    );

    assert_eq!(InstanceCommand::parse(&InstanceCommand::OpenSettings.encode()), Some(InstanceCommand::OpenSettings));
    assert_eq!(InstanceCommand::parse(&InstanceCommand::Quit.encode()), Some(InstanceCommand::Quit));
    assert_eq!(
        InstanceCommand::parse(&InstanceCommand::CustomAction("refresh".into()).encode()),
        Some(InstanceCommand::CustomAction("refresh".into()))
    );
    assert_eq!(InstanceCommand::parse("unknown\n"), None);
}

#[test]
fn notification_tracker_schedules_deduplicates_and_skips_stale() {
    use rustyfiles_prayer::daemon::notify::{GRACE_WINDOW_SECS, NotificationTracker, NotifyKind, plan_alerts};

    let mut cfg = city_cfg("Cairo", "القاهرة", "Egypt", 30.0444, 31.2357, "Africa/Cairo", CalcMethod::Egyptian);
    let tz = TimeZone::get("Africa/Cairo").unwrap();
    let dhuhr_day = date(2026, 12, 24);
    let sched = compute_day_schedule(dhuhr_day, &cfg, UiLang::En, &tz);
    let dhuhr_ts = sched.get(PrayerId::Dhuhr).unwrap().timestamp.as_second();
    let now = Timestamp::from_second(dhuhr_ts - 1200).unwrap();
    let snap = compute_snapshot(now, &cfg, UiLang::En, &tz);

    // Off by default -> zero alerts.
    assert!(plan_alerts(&snap, &cfg).is_empty());

    // Enable with 10-minute pre-prayer reminder.
    cfg.notifications_enabled = true;
    cfg.notify_before_mins = 10;
    let mut tracker = NotificationTracker::default();

    let (due_early, next_early) = tracker.poll_due(dhuhr_ts - 1200, &snap, &cfg);
    assert!(due_early.is_empty());
    assert_eq!(next_early, Some(dhuhr_ts - 600));

    // Pre-prayer alert fires once and deduplicates.
    let (due_pre, next_after_pre) = tracker.poll_due(dhuhr_ts - 600, &snap, &cfg);
    assert_eq!(due_pre.len(), 1);
    assert_eq!(due_pre[0].prayer, PrayerId::Dhuhr);
    assert_eq!(due_pre[0].kind, NotifyKind::PrePrayer(10));
    assert_eq!(next_after_pre, Some(dhuhr_ts));

    let (due_dup, _) = tracker.poll_due(dhuhr_ts - 595, &snap, &cfg);
    assert!(due_dup.is_empty());

    // At-prayer fires inside grace window.
    let (due_at, _) = tracker.poll_due(dhuhr_ts + 5, &snap, &cfg);
    assert_eq!(due_at.len(), 1);
    assert_eq!(due_at[0].kind, NotifyKind::AtPrayer);

    // Stale past alerts (> GRACE_WINDOW_SECS) do not fire on fresh startup.
    let mut fresh = NotificationTracker::default();
    let (due_stale, _) = fresh.poll_due(dhuhr_ts + GRACE_WINDOW_SECS + 10, &snap, &cfg);
    assert!(due_stale.is_empty());
}

#[test]
fn geolocation_toast_xml_and_autostart_helpers() {
    use rustyfiles_prayer::platform::autostart::format_run_command;
    use rustyfiles_prayer::platform::geolocation::{RoundedCoords, is_consent_denied};
    use rustyfiles_prayer::platform::toast::{build_toast_xml, escape_xml};

    let c = RoundedCoords::from_degrees(30.04449, 31.23571).unwrap();
    assert_eq!(c.latitude(), 30.04);
    assert_eq!(c.longitude(), 31.24);
    assert!(RoundedCoords::from_degrees(95.0, 31.0).is_none());
    assert!(RoundedCoords::from_degrees(f64::NAN, 31.0).is_none());

    assert!(!is_consent_denied(Some("Allow"), Some("Allow"), Some("Allow")));
    assert!(is_consent_denied(Some("Allow"), Some("Allow"), Some("Deny")));
    assert!(is_consent_denied(Some("deny"), None, None));

    assert_eq!(escape_xml("a & <b> \"c\" 'd'\u{0}"), "a &amp; &lt;b&gt; &quot;c&quot; &apos;d&apos;");
    let xml = build_toast_xml("صلاة العصر", "حان الآن <العصر> & الدعاء");
    assert!(xml.contains("صلاة العصر"));
    assert!(xml.contains("&lt;العصر&gt; &amp; الدعاء"));

    assert_eq!(
        format_run_command(Path::new(r"C:\Program Files\rustyfiles-prayer\rustyfiles-prayer.exe")),
        r#""C:\Program Files\rustyfiles-prayer\rustyfiles-prayer.exe""#
    );
}

#[test]
fn theme_from_look_handles_hex_materials_and_premultiplied_wash() {
    use rustyfiles_prayer::ipc::look::{LookColors, LookFile, LookGlass};
    use rustyfiles_prayer::ui::theme::{BackdropMaterial, ColorRgba, UiTheme};

    assert_eq!(ColorRgba::parse_hex("#29F7FF").unwrap().a, 1.0);
    let c = ColorRgba::parse_hex("#FFFFFF80").unwrap().premultiplied();
    assert!((c.r - c.a).abs() < 1e-4);

    let look = LookFile {
        version: 1,
        theme: Some("dark".into()),
        language: Some("ar".into()),
        material: Some("glass".into()),
        text_percent: Some(112),
        glass: Some(LookGlass { frost: 50, tint: 50, refraction: 50, saturation: 50, surface: 60 }),
        colors: LookColors {
            accent: Some("#FFAA00".into()),
            ..LookColors::default()
        },
        ..LookFile::default()
    };
    let theme = UiTheme::from_look(Some(&look), None);
    assert!(theme.dark);
    assert_eq!(theme.material, BackdropMaterial::Glass);
    assert!((theme.text_scale - 1.12).abs() < 1e-4);

    let wash_glass = theme.effective_window_wash(true, false);
    let wash_acrylic = theme.effective_window_wash(false, true);
    let wash_solid = theme.effective_window_wash(false, false);
    assert!(wash_glass.a < wash_solid.a);
    assert!(wash_acrylic.a < wash_solid.a);
    assert_eq!(wash_solid.a, 1.0);
}

#[test]
fn settings_draft_arabic_input_city_pick_validation_and_rtl_layout() {
    use rustyfiles_prayer::platform::geolocation::{GeoResult, RoundedCoords};
    use rustyfiles_prayer::ui::model::{ClickOutcome, ControlId, SettingsDraft, TextField, build_layout};

    let cfg = Config {
        notifications_enabled: true,
        notify_before_mins: 15,
        start_with_windows: true,
        ..Config::default()
    };
    let dir = temp_dir("phase5-cfg");
    let path = dir.join("config.toml");
    cfg.save_to(&path).unwrap();
    let loaded = Config::load_from(&path);
    assert!(loaded.notifications_enabled);
    assert_eq!(loaded.notify_before_mins, 15);
    assert!(loaded.start_with_windows);
    let _ = std::fs::remove_dir_all(&dir);

    let mut draft = SettingsDraft::new(Config::default());
    draft.focused = Some(TextField::Search);
    for ch in "اسيوط".chars() {
        draft.handle_char(ch);
    }
    assert_eq!(draft.city_results[0].name_en, "Asyut");
    draft.handle_backspace();
    assert_eq!(draft.search_query, "اسيو");
    draft.handle_paste("ط\n");
    assert_eq!(draft.search_query, "اسيوط");

    assert_eq!(draft.handle_click(ControlId::CityPick(0), UiLang::Ar), ClickOutcome::None);
    assert_eq!(draft.config.location.city, "Asyut");

    // Validation catches bad coordinates before saving.
    draft.lat_input = "999".into();
    assert_eq!(draft.handle_click(ControlId::SaveBtn, UiLang::En), ClickOutcome::None);
    assert!(draft.status_msg.as_ref().is_some_and(|(_, err)| *err));

    // Geolocation updates rounded coords or shows clear error when denied.
    draft.apply_geolocation(GeoResult::PermissionDenied, UiLang::En);
    assert!(draft.status_msg.as_ref().is_some_and(|(m, err)| *err && m.contains("permission")));

    draft.apply_geolocation(GeoResult::Found(RoundedCoords::from_degrees(31.201, 29.919).unwrap()), UiLang::En);
    assert_eq!(draft.lat_input, "31.20");
    assert_eq!(draft.lon_input, "29.92");

    // Toggles, steppers, and save.
    draft.handle_click(ControlId::MadhabHanafi, UiLang::En);
    draft.handle_click(ControlId::OffsetInc(0), UiLang::En);
    draft.handle_click(ControlId::NotifyToggle, UiLang::En);
    draft.handle_click(ControlId::NotifyBeforeInc, UiLang::En);
    draft.handle_click(ControlId::AutostartToggle, UiLang::En);
    assert!(!draft.saved_feedback);
    assert!(!draft.has_saved);
    let saved = match draft.handle_click(ControlId::SaveBtn, UiLang::En) {
        ClickOutcome::Save(c) => *c,
        other => panic!("expected Save, got {other:?}"),
    };
    assert!(draft.saved_feedback);
    assert!(draft.has_saved);
    draft.handle_click(ControlId::OffsetInc(0), UiLang::En);
    assert!(!draft.saved_feedback);
    assert!(draft.has_saved);
    assert_eq!(saved.madhab, MadhabPref::Hanafi);
    assert_eq!(saved.offsets.fajr, 1);
    assert!(saved.notifications_enabled);
    assert_eq!(saved.notify_before_mins, 5);
    assert!(saved.start_with_windows);

    // RTL layout mirrors Save/Cancel buttons horizontally relative to LTR.
    let ltr = build_layout(520.0, 660.0, false, &draft);
    let rtl = build_layout(520.0, 660.0, true, &draft);
    let save_ltr = ltr.find(ControlId::SaveBtn).unwrap();
    let save_rtl = rtl.find(ControlId::SaveBtn).unwrap();
    assert!(save_ltr.x > 300.0);
    assert!(save_rtl.x < 100.0);
    assert_eq!(ltr.hit_test(save_ltr.x + 10.0, save_ltr.y + 10.0, 0.0), Some(ControlId::SaveBtn));
    assert_eq!(rtl.hit_test(save_rtl.x + 10.0, save_rtl.y + 10.0, 0.0), Some(ControlId::SaveBtn));
}

#[test]
fn dock_placement_and_display_controls_round_trip_and_drive_payload() {
    use rustyfiles_prayer::config::{CountdownFormatPref, DockPositionPref, DockSlotPref, FontSizePref, PillIconPref, PillStylePref};
    use rustyfiles_prayer::domain::i18n::{qibla_text, ui_strings};
    use rustyfiles_prayer::ipc::widget::icon_for_prayer;
    use rustyfiles_prayer::ui::model::{ControlId, SettingsDraft, build_layout};

    // Old config TOML missing new fields loads cleanly with safe defaults.
    let legacy: Config = toml::from_str(
        r#"
method = "egyptian"
show_sunrise = true
time_format_24h = false
"#,
    )
    .expect("legacy TOML parses");
    assert_eq!(legacy.dock_slot, DockSlotPref::Right);
    assert_eq!(legacy.dock_position, DockPositionPref::Before);
    assert_eq!(legacy.font_size, FontSizePref::Normal);
    assert!(legacy.show_pill_icon);
    assert_eq!(legacy.pill_icon, PillIconPref::ByPrayer);
    assert_eq!(legacy.pill_style, PillStylePref::Full);
    assert_eq!(legacy.countdown_format, CountdownFormatPref::Hm);
    assert_eq!(legacy.show_seconds_under_secs, 60);
    assert!(legacy.show_qibla);
    assert!(legacy.show_panel_countdown);
    assert!(legacy.show_panel_subtitle);
    assert!(legacy.show_panel_badges);

    // Legacy show_pill_icon = false resolves to PillIconPref::None.
    let legacy_no_icon = Config { show_pill_icon: false, ..Config::default() };
    assert_eq!(legacy_no_icon.effective_pill_icon(), PillIconPref::None);
    assert_eq!(SettingsDraft::new(legacy_no_icon).config.pill_icon, PillIconPref::None);

    // All 6 prayers have distinct allowlisted icons.
    let all_icons = [
        icon_for_prayer(PrayerId::Fajr),
        icon_for_prayer(PrayerId::Sunrise),
        icon_for_prayer(PrayerId::Dhuhr),
        icon_for_prayer(PrayerId::Asr),
        icon_for_prayer(PrayerId::Maghrib),
        icon_for_prayer(PrayerId::Isha),
    ];
    assert_eq!(all_icons, ["cloud-moon", "sun-moon", "sun", "cloud-sun", "sunset", "moon"]);

    // Arabic bidi markers protect degrees and signs from splitting.
    assert!(qibla_text(136.0, UiLang::Ar).contains("\u{200E}136°"));
    let ar_ui = ui_strings(UiLang::Ar);
    assert!(ar_ui.ramadan_uq.contains("\u{200E}+30"));

    // Click through all new controls in SettingsDraft and verify TOML round-trip.
    let mut draft = SettingsDraft::new(city_cfg(
        "Cairo",
        "القاهرة",
        "Egypt",
        30.0444,
        31.2357,
        "Africa/Cairo",
        CalcMethod::Egyptian,
    ));
    draft.handle_click(ControlId::DockPosPrev, UiLang::Ar);
    assert_eq!(draft.config.dock_position, DockPositionPref::Start);
    assert_eq!(draft.config.dock_position.as_wire_str(), "start");
    draft.handle_click(ControlId::DockPosNext, UiLang::Ar);
    assert_eq!(draft.config.dock_position, DockPositionPref::Before);
    draft.handle_click(ControlId::DockPosNext, UiLang::Ar);
    assert_eq!(draft.config.dock_position, DockPositionPref::After);
    draft.handle_click(ControlId::DockSlotLeft, UiLang::Ar);
    draft.handle_click(ControlId::FontSizeNext, UiLang::Ar);
    assert_eq!(draft.config.font_size, FontSizePref::Large);
    draft.handle_click(ControlId::FontSizeNext, UiLang::Ar);
    assert_eq!(draft.config.font_size, FontSizePref::Xlarge);
    draft.handle_click(ControlId::PillIconNext, UiLang::Ar);
    assert_eq!(draft.config.pill_icon, PillIconPref::StaticMoon);
    draft.handle_click(ControlId::PillIconNext, UiLang::Ar);
    assert_eq!(draft.config.pill_icon, PillIconPref::None);
    assert!(!draft.config.show_pill_icon);
    draft.handle_click(ControlId::CountdownFmtColon, UiLang::Ar);
    draft.handle_click(ControlId::ShowSecsNext, UiLang::Ar);
    draft.handle_click(ControlId::ShowSunriseToggle, UiLang::Ar);
    draft.handle_click(ControlId::ShowQiblaToggle, UiLang::Ar);
    draft.handle_click(ControlId::ShowPanelCountdownToggle, UiLang::Ar);
    draft.handle_click(ControlId::ShowPanelSubtitleToggle, UiLang::Ar);
    draft.handle_click(ControlId::ShowPanelBadgesToggle, UiLang::Ar);

    let toml_text = toml::to_string_pretty(&draft.config).expect("serialize");
    let reloaded: Config = toml::from_str(&toml_text).expect("deserialize");
    assert_eq!(reloaded, draft.config);

    // Verify all new controls exist and hit-test cleanly in both LTR and RTL.
    for rtl in [false, true] {
        let plan = build_layout(520.0, 660.0, rtl, &draft);
        assert!(plan.max_scroll > 0.0, "scrollbar should be active when content overflows");
        for id in [
            ControlId::DockSlotLeft,
            ControlId::DockPosPrev,
            ControlId::DockPosNext,
            ControlId::PillStyleNext,
            ControlId::FontSizePrev,
            ControlId::FontSizeNext,
            ControlId::PillIconPrev,
            ControlId::PillIconNext,
            ControlId::CountdownFmtColon,
            ControlId::ShowSecsNext,
            ControlId::ShowSunriseToggle,
            ControlId::ShowQiblaToggle,
            ControlId::ShowPanelCountdownToggle,
            ControlId::ShowPanelSubtitleToggle,
            ControlId::ShowPanelBadgesToggle,
        ] {
            let r = plan.find(id).expect("control rect present");
            let hit_y = r.y - plan.scroll_rect.y + 4.0;
            let scroll = (hit_y).max(0.0).min(plan.max_scroll);
            let screen_y = r.y - scroll + r.h / 2.0;
            assert_eq!(plan.hit_test(r.x + r.w / 2.0, screen_y, scroll), Some(id), "rtl={rtl} {id:?}");
        }
    }

    // Verify payload reflects every style and toggle.
    let tz = TimeZone::get("Africa/Cairo").unwrap();
    let now = Timestamp::from_second(1_766_656_800).unwrap();
    let snap = compute_snapshot(now, &draft.config, UiLang::Ar, &tz);

    let p_custom = build_widget_payload(&snap, &draft.config, UiLang::Ar, 42, 1000, now.as_second());
    assert_eq!(p_custom.dir, "rtl");
    assert_eq!(p_custom.slot, "left");
    assert_eq!(p_custom.position, "after");
    assert_eq!(p_custom.pill.icon, None);
    assert_eq!(p_custom.pill.text_size, "xlarge");
    let cd = p_custom.pill.countdown.as_ref().unwrap();
    assert_eq!(cd.format.as_deref(), Some("colon"));
    assert_eq!(cd.unit_h.as_deref(), Some("س"));
    assert_eq!(cd.unit_m.as_deref(), Some("د"));
    assert_eq!(cd.unit_s.as_deref(), Some("ث"));
    assert_eq!(cd.show_seconds_under_secs, 300);
    let panel = p_custom.panel.as_ref().unwrap();
    assert_eq!(panel.text_size, "xlarge");
    assert_eq!(panel.subtitle, None);
    assert_eq!(panel.countdown_label, None);
    assert_eq!(panel.countdown_target_unix, None);
    assert_eq!(panel.rows.len(), 5, "sunrise hidden");
    assert!(panel.rows.iter().all(|r| r.badge.is_none()), "badges hidden");
    assert!(!p_custom.pill.tooltip.as_deref().unwrap_or("").contains("القبلة"), "qibla hidden");

    let cfg_moon = Config { pill_icon: PillIconPref::StaticMoon, ..Config::default() };
    assert_eq!(build_widget_payload(&snap, &cfg_moon, UiLang::En, 42, 1000, now.as_second()).pill.icon.as_deref(), Some("moon"));

    let cfg_by_prayer = Config { pill_icon: PillIconPref::ByPrayer, ..Config::default() };
    let expected_icon = icon_for_prayer(snap.next.as_ref().unwrap().id);
    assert_eq!(build_widget_payload(&snap, &cfg_by_prayer, UiLang::En, 42, 1000, now.as_second()).pill.icon.as_deref(), Some(expected_icon));

    let cfg_start_normal = Config { dock_position: DockPositionPref::Start, font_size: FontSizePref::Normal, ..Config::default() };
    let cfg_start_large = Config { dock_position: DockPositionPref::Start, font_size: FontSizePref::Large, ..Config::default() };
    let cfg_start_xlarge = Config { dock_position: DockPositionPref::Start, font_size: FontSizePref::Xlarge, ..Config::default() };
    let p_n = build_widget_payload(&snap, &cfg_start_normal, UiLang::En, 42, 1000, now.as_second());
    let p_l = build_widget_payload(&snap, &cfg_start_large, UiLang::En, 42, 1000, now.as_second());
    let p_x = build_widget_payload(&snap, &cfg_start_xlarge, UiLang::En, 42, 1000, now.as_second());
    assert_eq!(p_n.position, "start");
    assert!(p_n.pill.min_width_units.unwrap() < p_l.pill.min_width_units.unwrap());
    assert!(p_l.pill.min_width_units.unwrap() < p_x.pill.min_width_units.unwrap());

    let cfg_time = Config { pill_style: PillStylePref::NameAndTime, ..Config::default() };
    let p_time = build_widget_payload(&snap, &cfg_time, UiLang::En, 42, 1000, now.as_second());
    assert_eq!(p_time.dir, "ltr");
    assert!(p_time.pill.countdown.is_none());
    assert!(!p_time.pill.primary_text.is_empty());

    let cfg_name_cd = Config { pill_style: PillStylePref::NameAndCountdown, ..Config::default() };
    let p_name_cd = build_widget_payload(&snap, &cfg_name_cd, UiLang::En, 42, 1000, now.as_second());
    assert!(p_name_cd.pill.countdown.is_some());
    assert!(!p_name_cd.pill.primary_text.contains(':'));

    let cfg_cd_only = Config { pill_style: PillStylePref::CountdownOnly, ..Config::default() };
    let p_cd_only = build_widget_payload(&snap, &cfg_cd_only, UiLang::En, 42, 1000, now.as_second());
    assert!(p_cd_only.pill.primary_text.is_empty());
    assert!(p_cd_only.pill.countdown.is_some());
}
