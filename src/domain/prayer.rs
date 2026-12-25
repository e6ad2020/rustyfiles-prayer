use adhan::{HighLatitudeRule, Parameters, PrayerTimes};
use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;

use crate::config::{CalcMethod, Config, HighLatPref, PrayerOffsets};
use crate::domain::i18n::{UiLang, format_local_time};

const DAY_SECS: i64 = 86_400;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrayerId {
    Fajr,
    Sunrise,
    Dhuhr,
    Asr,
    Maghrib,
    Isha,
}

impl PrayerId {
    pub const ALL: [PrayerId; 6] = [
        PrayerId::Fajr,
        PrayerId::Sunrise,
        PrayerId::Dhuhr,
        PrayerId::Asr,
        PrayerId::Maghrib,
        PrayerId::Isha,
    ];

    pub fn is_fard(self) -> bool {
        self != PrayerId::Sunrise
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrayerEntry {
    pub id: PrayerId,
    pub timestamp: Timestamp,
    pub local_time: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DailySchedule {
    pub date: Date,
    pub entries: Vec<PrayerEntry>,
    pub qibla_deg: f64,
}

impl DailySchedule {
    pub fn get(&self, id: PrayerId) -> Option<&PrayerEntry> {
        self.entries.iter().find(|e| e.id == id)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScheduleSnapshot {
    pub today: DailySchedule,
    pub current: Option<PrayerId>,
    pub next: Option<PrayerEntry>,
    pub next_is_tomorrow: bool,
    pub qibla_deg: f64,
}

pub fn resolve_timezone(cfg: &Config) -> TimeZone {
    if let Some(name) = cfg.location.timezone.as_deref() {
        let trimmed = name.trim();
        if !trimmed.is_empty()
            && let Ok(tz) = TimeZone::get(trimmed)
        {
            return tz;
        }
    }
    TimeZone::system()
}

pub fn qibla_bearing(latitude: f64, longitude: f64) -> f64 {
    adhan::qibla(latitude, longitude).rem_euclid(360.0)
}

pub fn build_parameters(cfg: &Config) -> Parameters {
    let mut params = Parameters::for_method(cfg.method.to_adhan());
    if cfg.method == CalcMethod::Other {
        params.fajr_angle = cfg.custom_fajr_angle.clamp(1.0, 30.0);
        params.isha_angle = cfg.custom_isha_angle.clamp(1.0, 30.0);
    }
    params.madhab = cfg.madhab.to_adhan();
    params.high_latitude_rule = match cfg.high_latitude_rule {
        HighLatPref::Auto => HighLatitudeRule::recommended(cfg.location.latitude.abs()),
        HighLatPref::MiddleOfTheNight => HighLatitudeRule::MiddleOfTheNight,
        HighLatPref::SeventhOfTheNight => HighLatitudeRule::SeventhOfTheNight,
        HighLatPref::TwilightAngle => HighLatitudeRule::TwilightAngle,
    };
    params.polar_circle_resolution = cfg.polar_circle_resolution.to_adhan();
    if cfg.ramadan_umm_al_qura && cfg.method == CalcMethod::UmmAlQura {
        params.isha_interval = 120.0;
    }
    params.fajr_minutes = PrayerOffsets::clamp_minutes(cfg.offsets.fajr);
    params.sunrise_minutes = PrayerOffsets::clamp_minutes(cfg.offsets.sunrise);
    params.dhuhr_minutes = PrayerOffsets::clamp_minutes(cfg.offsets.dhuhr);
    params.asr_minutes = PrayerOffsets::clamp_minutes(cfg.offsets.asr);
    params.maghrib_minutes = PrayerOffsets::clamp_minutes(cfg.offsets.maghrib);
    params.isha_minutes = PrayerOffsets::clamp_minutes(cfg.offsets.isha);
    params
}

fn utc_candidates(utc_midnight: i64, hms: (i64, u32, u32)) -> [i64; 3] {
    let base = utc_midnight + hms.0 * 3600 + i64::from(hms.1) * 60 + i64::from(hms.2);
    [base - DAY_SECS, base, base + DAY_SECS]
}

fn pick_closest(utc_midnight: i64, hms: (i64, u32, u32), anchor: i64) -> i64 {
    utc_candidates(utc_midnight, hms)
        .into_iter()
        .min_by_key(|c| (c - anchor).abs())
        .unwrap_or(anchor)
}

fn pick_at_or_before(utc_midnight: i64, hms: (i64, u32, u32), upper: i64) -> i64 {
    utc_candidates(utc_midnight, hms)
        .into_iter()
        .filter(|c| *c <= upper)
        .max()
        .unwrap_or_else(|| pick_closest(utc_midnight, hms, upper))
}

fn pick_at_or_after(utc_midnight: i64, hms: (i64, u32, u32), lower: i64) -> i64 {
    utc_candidates(utc_midnight, hms)
        .into_iter()
        .filter(|c| *c >= lower)
        .min()
        .unwrap_or_else(|| pick_closest(utc_midnight, hms, lower))
}

/// Reconstructs monotonic UTC `Timestamp`s for a local civil date from `adhan`'s mod-24h UTC tuples.
/// Anchoring around local noon keeps Tokyo (UTC+9), New York (UTC-4), and DST shifts accurate.
pub fn reconstruct_day_timestamps(
    date: Date,
    raw: &PrayerTimes,
    tz: &TimeZone,
) -> [(PrayerId, Option<Timestamp>); 6] {
    let utc_midnight = TimeZone::UTC
        .to_ambiguous_zoned(date.at(0, 0, 0, 0))
        .compatible()
        .map(|z| z.timestamp().as_second())
        .unwrap_or_default();
    let local_noon = tz
        .to_ambiguous_zoned(date.at(12, 0, 0, 0))
        .compatible()
        .map(|z| z.timestamp().as_second())
        .unwrap_or(utc_midnight + 12 * 3600);

    let dhuhr = raw.dhuhr.map(|t| pick_closest(utc_midnight, t, local_noon));
    let sunrise_upper = dhuhr.unwrap_or(local_noon);
    let sunrise = raw.sunrise.map(|t| {
        if dhuhr.is_some() {
            pick_at_or_before(utc_midnight, t, sunrise_upper)
        } else {
            pick_closest(utc_midnight, t, local_noon - 6 * 3600)
        }
    });
    let fajr = raw.fajr.map(|t| {
        let upper = sunrise.or(dhuhr).unwrap_or(local_noon - 6 * 3600);
        pick_at_or_before(utc_midnight, t, upper)
    });
    let asr = raw.asr.map(|t| {
        let lower = dhuhr.unwrap_or(local_noon);
        pick_at_or_after(utc_midnight, t, lower)
    });
    let maghrib = raw.maghrib.map(|t| {
        let lower = asr.or(dhuhr).unwrap_or(local_noon + 6 * 3600);
        pick_at_or_after(utc_midnight, t, lower)
    });
    let isha = raw.isha.map(|t| {
        let lower = maghrib.or(asr).or(dhuhr).unwrap_or(local_noon + 7 * 3600);
        pick_at_or_after(utc_midnight, t, lower)
    });

    let to_ts = |opt: Option<i64>| opt.and_then(|s| Timestamp::from_second(s).ok());
    [
        (PrayerId::Fajr, to_ts(fajr)),
        (PrayerId::Sunrise, to_ts(sunrise)),
        (PrayerId::Dhuhr, to_ts(dhuhr)),
        (PrayerId::Asr, to_ts(asr)),
        (PrayerId::Maghrib, to_ts(maghrib)),
        (PrayerId::Isha, to_ts(isha)),
    ]
}

pub fn compute_day_schedule(date: Date, cfg: &Config, lang: UiLang, tz: &TimeZone) -> DailySchedule {
    let params = build_parameters(cfg);
    let raw = adhan::prayer_times(
        i32::from(date.year()),
        u32::from(date.month() as u8),
        u32::from(date.day() as u8),
        cfg.location.latitude,
        cfg.location.longitude,
        &params,
    );
    let qibla_deg = qibla_bearing(cfg.location.latitude, cfg.location.longitude);
    let reconstructed = reconstruct_day_timestamps(date, &raw, tz);
    let mut entries = Vec::with_capacity(6);
    for (id, ts_opt) in reconstructed {
        if let Some(timestamp) = ts_opt {
            let local = timestamp.to_zoned(tz.clone());
            let local_time = format_local_time(local.hour() as u8, local.minute() as u8, cfg.time_format_24h, lang);
            entries.push(PrayerEntry { id, timestamp, local_time });
        }
    }
    DailySchedule { date, entries, qibla_deg }
}

pub fn compute_snapshot(now: Timestamp, cfg: &Config, lang: UiLang, tz: &TimeZone) -> ScheduleSnapshot {
    let today_date = now.to_zoned(tz.clone()).date();
    let today = compute_day_schedule(today_date, cfg, lang, tz);

    let eligible = |entry: &PrayerEntry| !cfg.skip_sunrise_countdown || entry.id.is_fard();

    let current = today
        .entries
        .iter()
        .rev()
        .find(|e| e.timestamp <= now)
        .map(|e| e.id)
        .or_else(|| {
            let yesterday_date = today_date.yesterday().ok()?;
            let yesterday = compute_day_schedule(yesterday_date, cfg, lang, tz);
            yesterday.get(PrayerId::Isha).map(|_| PrayerId::Isha)
        });

    let mut next = today.entries.iter().find(|e| eligible(e) && e.timestamp > now).cloned();
    let mut next_is_tomorrow = false;

    if next.is_none()
        && let Ok(tomorrow_date) = today_date.tomorrow()
    {
        let tomorrow = compute_day_schedule(tomorrow_date, cfg, lang, tz);
        next = tomorrow
            .entries
            .iter()
            .find(|e| eligible(e))
            .or_else(|| tomorrow.entries.first())
            .cloned();
        if next.is_some() {
            next_is_tomorrow = true;
        }
    }

    let qibla_deg = today.qibla_deg;
    ScheduleSnapshot {
        today,
        current,
        next,
        next_is_tomorrow,
        qibla_deg,
    }
}
