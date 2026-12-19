//! Durable data model, local-time helpers and reminder scheduling rules.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use windows::Win32::System::SystemInformation::GetLocalTime;

pub const APP_VERSION: u32 = 4;
pub const MINUTES_PER_DAY: i64 = 1440;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Date {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl Date {
    pub fn new(year: i32, month: u32, day: u32) -> Self {
        Self { year, month, day }
    }

    pub fn today() -> Self {
        let st = unsafe { GetLocalTime() };
        Self { year: st.wYear as i32, month: st.wMonth as u32, day: st.wDay as u32 }
    }

    pub fn valid(self) -> bool {
        if self.month < 1 || self.month > 12 || self.day < 1 || self.year < 1 {
            return false;
        }
        self.day <= days_in_month(self.year, self.month)
    }

    /// Days since 1970-01-01 (proleptic Gregorian calendar).
    pub fn days_since_epoch(self) -> i64 {
        let y = if self.month <= 2 { self.year as i64 - 1 } else { self.year as i64 };
        let m = self.month as i64;
        let d = self.day as i64;
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let mp = m + if m > 2 { -3 } else { 9 };
        let doy = (153 * mp + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146097 + doe - 719468
    }

    pub fn from_days(days: i64) -> Self {
        let z = days + 719468;
        let era = if z >= 0 { z } else { z - 146096 } / 146097;
        let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = mp + if mp < 10 { 3 } else { -9 };
        let year = y + if m <= 2 { 1 } else { 0 };
        Self { year: year as i32, month: m as u32, day: d as u32 }
    }

    pub fn add_days(self, delta: i64) -> Self {
        Self::from_days(self.days_since_epoch() + delta)
    }

    /// Monday = 0, Sunday = 6.
    pub fn weekday_index(self) -> usize {
        // 1970-01-01 was a Thursday (index 3 when Monday is 0).
        (self.days_since_epoch() + 3).rem_euclid(7) as usize
    }

    pub fn key(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    pub fn month_day(self) -> String {
        format!("{}月{}日", self.month, self.day)
    }

    pub fn full_label(self) -> String {
        format!("{}年{}月{}日", self.year, self.month, self.day)
    }

    pub fn weekday_label(self) -> &'static str {
        WEEKDAY_FULL[self.weekday_index()]
    }

    pub fn weekday_short(self) -> &'static str {
        WEEKDAY_SHORT[self.weekday_index()]
    }

    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim().replace('/', "-").replace('.', "-");
        let parts: Vec<&str> = s.split('-').filter(|p| !p.is_empty()).collect();
        if parts.len() != 3 {
            return None;
        }
        let year: i32 = parts[0].parse().ok()?;
        let month: u32 = parts[1].parse().ok()?;
        let day: u32 = parts[2].parse().ok()?;
        let date = Self::new(year, month, day);
        date.valid().then_some(date)
    }

    /// A compact label for a date relative to a reference "today".
    pub fn relative_label(self, today: Self) -> String {
        let diff = self.days_since_epoch() - today.days_since_epoch();
        match diff {
            0 => "今天".to_string(),
            1 => "明天".to_string(),
            -1 => "昨天".to_string(),
            _ => self.weekday_short().to_string(),
        }
    }
}

pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => if is_leap_year(year) { 29 } else { 28 },
        _ => 0,
    }
}

pub const WEEKDAY_FULL: [&str; 7] = ["星期一", "星期二", "星期三", "星期四", "星期五", "星期六", "星期日"];
pub const WEEKDAY_SHORT: [&str; 7] = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];
pub const WEEKDAY_CH: [&str; 7] = ["一", "二", "三", "四", "五", "六", "日"];

pub fn format_time(minute: u16) -> String {
    format!("{:02}:{:02}", minute / 60, minute % 60)
}

pub fn parse_time(s: &str) -> Option<u16> {
    let s = s.trim().replace('：', ":");
    let (h, m) = s.split_once(':')?;
    if h.is_empty() || m.is_empty() || h.len() > 2 || m.len() > 2 {
        return None;
    }
    let h: u16 = h.parse().ok()?;
    let m: u16 = m.parse().ok()?;
    if h > 23 || m > 59 {
        return None;
    }
    Some(h * 60 + m)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Now {
    pub date: Date,
    pub minute: u16,
    pub second: u16,
}

impl Now {
    pub fn local() -> Self {
        let st = unsafe { GetLocalTime() };
        Self {
            date: Date::new(st.wYear as i32, st.wMonth as u32, st.wDay as u32),
            minute: st.wHour * 60 + st.wMinute,
            second: st.wSecond,
        }
    }

    pub fn abs_minute(self) -> i64 {
        self.date.days_since_epoch() * MINUTES_PER_DAY + self.minute as i64
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    Light,
    Dark,
    System,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: ThemeMode,
    pub accent: u8,
    pub animations: bool,
    pub sound_enabled: bool,
    pub volume: u8,
    pub show_yesterday: bool,
    pub missed_grace: bool,
    pub autostart: bool,
    pub hotkey: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Light,
            accent: 0,
            animations: true,
            sound_enabled: true,
            volume: 64,
            show_yesterday: true,
            missed_grace: true,
            autostart: false,
            hotkey: crate::hotkey::DEFAULT_SPEC.to_string(),
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum IconKind {
    Droplet,
    Activity,
    Eye,
    Bell,
    Ticket,
    Book,
    Gift,
    Folder,
    Calendar,
    Cup,
    Music,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Period {
    pub start: u16,
    pub end: u16,
}

impl Period {
    pub fn new(start: u16, end: u16) -> Self {
        Self { start, end }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Preset {
    pub id: u64,
    pub name: String,
    pub message: String,
    pub enabled: bool,
    /// Monday first.
    pub weekdays: [bool; 7],
    pub periods: Vec<Period>,
    pub interval_min: u16,
    pub sound: u8,
    pub tone: u8,
    pub icon: IconKind,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OnceStatus {
    Pending,
    Handled,
    Missed,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OneTime {
    pub id: u64,
    pub title: String,
    pub note: String,
    pub date: Date,
    pub minute: u16,
    pub status: OnceStatus,
    #[serde(default)]
    pub settled_at: Option<i64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Task {
    pub id: u64,
    pub text: String,
    pub important: bool,
    pub done: bool,
    #[serde(default)]
    pub completed_at: Option<i64>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DayTasks {
    #[serde(default)]
    pub tasks: Vec<Task>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct AppData {
    pub version: u32,
    pub next_id: u64,
    pub settings: Settings,
    pub presets: Vec<Preset>,
    pub once: Vec<OneTime>,
    pub days: BTreeMap<String, DayTasks>,
}

impl Default for AppData {
    fn default() -> Self {
        Self::fresh()
    }
}

impl AppData {
    pub fn fresh() -> Self {
        let mut data = Self {
            version: APP_VERSION,
            next_id: 1,
            settings: Settings::default(),
            presets: Vec::new(),
            once: Vec::new(),
            days: BTreeMap::new(),
        };
        data.presets = default_presets(&mut data.next_id);
        data
    }

    pub fn allocate_id(&mut self) -> u64 {
        let id = self.next_id.max(1);
        self.next_id = id + 1;
        id
    }

    pub fn preset(&self, id: u64) -> Option<&Preset> {
        self.presets.iter().find(|p| p.id == id)
    }

    pub fn preset_mut(&mut self, id: u64) -> Option<&mut Preset> {
        self.presets.iter_mut().find(|p| p.id == id)
    }

    pub fn day(&self, date: Date) -> Option<&DayTasks> {
        self.days.get(&date.key())
    }

    pub fn day_mut(&mut self, date: Date) -> &mut DayTasks {
        self.days.entry(date.key()).or_default()
    }

    pub fn once(&self, id: u64) -> Option<&OneTime> {
        self.once.iter().find(|o| o.id == id)
    }

    pub fn once_mut(&mut self, id: u64) -> Option<&mut OneTime> {
        self.once.iter_mut().find(|o| o.id == id)
    }

    pub fn enabled_preset_count(&self) -> usize {
        self.presets.iter().filter(|p| p.enabled).count()
    }

    pub fn upcoming_once(&self) -> Vec<&OneTime> {
        let mut v: Vec<&OneTime> = self.once.iter().filter(|o| o.status == OnceStatus::Pending).collect();
        v.sort_by_key(|o| (o.date, o.minute, o.id));
        v
    }
}

/// Built-in presets. Intervals follow the researched defaults:
/// hydration ~once an hour, sitting break every 30–45 min (we pick 45),
/// and the AAO 20-20-20 rule for eyes.
pub fn default_presets(next_id: &mut u64) -> Vec<Preset> {
    let periods = vec![Period::new(9 * 60, 12 * 60), Period::new(14 * 60, 18 * 60)];
    let weekdays = [true, true, true, true, true, false, false];
    let mut alloc = || {
        let id = *next_id;
        *next_id += 1;
        id
    };
    vec![
        Preset {
            id: alloc(),
            name: "喝水提醒".into(),
            message: "喝几口温水，给身体补一点水分。".into(),
            enabled: true,
            weekdays,
            periods: periods.clone(),
            interval_min: 60,
            sound: 0,
            tone: 5,
            icon: IconKind::Cup,
        },
        Preset {
            id: alloc(),
            name: "久坐拉伸".into(),
            message: "起来走一走，伸展一下肩颈。".into(),
            enabled: true,
            weekdays,
            periods: periods.clone(),
            interval_min: 45,
            sound: 2,
            tone: 2,
            icon: IconKind::Activity,
        },
        Preset {
            id: alloc(),
            name: "护眼休息".into(),
            message: "看向约 6 米外的远处，让眼睛休息 20 秒。".into(),
            enabled: true,
            weekdays,
            periods,
            interval_min: 20,
            sound: 1,
            tone: 1,
            icon: IconKind::Eye,
        },
    ]
}

/// Upgrade data written by older builds in place. Version 2 replaces the old
/// teardrop/orange water preset with a blue glass-of-water identity.
pub fn migrate(data: &mut AppData) -> bool {
    let from = data.version;
    if data.version < 2 {
        for preset in data.presets.iter_mut() {
            if preset.id == 1 && preset.icon == IconKind::Droplet {
                preset.icon = IconKind::Cup;
                preset.tone = 3;
            }
        }
        data.version = 2;
    }
    if data.version < 3 {
        for preset in data.presets.iter_mut() {
            if preset.id == 1 && preset.icon == IconKind::Cup {
                // Version 3 gives the water preset the requested pale-blue
                // reminder colour (#DDF2FD) instead of the saturated blue.
                preset.tone = 5;
            }
        }
        data.version = 3;
    }
    if data.version < 4 {
        if data.settings.hotkey.trim().is_empty() {
            data.settings.hotkey = crate::hotkey::DEFAULT_SPEC.to_string();
        }
        data.version = 4;
    }
    data.version != from
}

pub fn validate_preset(preset: &Preset) -> Result<(), String> {
    if preset.name.trim().is_empty() {
        return Err("请填写预设名称".into());
    }
    if preset.name.chars().count() > 24 {
        return Err("预设名称请控制在 24 个字以内".into());
    }
    if preset.message.trim().is_empty() {
        return Err("请填写提醒文案".into());
    }
    if preset.message.chars().count() > 80 {
        return Err("提醒文案请控制在 80 个字以内".into());
    }
    if !preset.weekdays.iter().any(|x| *x) {
        return Err("至少选择一个重复星期".into());
    }
    if preset.periods.is_empty() {
        return Err("至少保留一个提醒时间段".into());
    }
    if preset.interval_min == 0 || preset.interval_min > 720 {
        return Err("提醒间隔需要在 1–720 分钟之间".into());
    }
    let mut periods = preset.periods.clone();
    for p in &periods {
        if p.end <= p.start || p.end >= 1440 {
            return Err("时间段需满足：结束时间晚于开始时间".into());
        }
    }
    periods.sort_by_key(|p| p.start);
    for pair in periods.windows(2) {
        if pair[1].start < pair[0].end {
            return Err("提醒时间段不能互相重叠".into());
        }
    }
    Ok(())
}

pub fn validate_once(title: &str, note: &str, date: Date, minute: u16) -> Result<(), String> {
    let title = title.trim();
    if title.is_empty() {
        return Err("请填写提醒内容".into());
    }
    if title.chars().count() > 40 {
        return Err("提醒内容请控制在 40 个字以内".into());
    }
    if note.chars().count() > 120 {
        return Err("备注请控制在 120 个字以内".into());
    }
    if !date.valid() {
        return Err("日期格式不正确，请使用 YYYY-MM-DD".into());
    }
    if minute >= 1440 {
        return Err("时间格式不正确，请使用 HH:MM".into());
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Occurrence {
    pub date: Date,
    pub minute: u16,
}

impl Occurrence {
    pub fn abs_minute(self) -> i64 {
        self.date.days_since_epoch() * MINUTES_PER_DAY + self.minute as i64
    }
}

/// Slots of one preset on one local date, sorted ascending. End points are inclusive.
pub fn slots_on_date(preset: &Preset, date: Date) -> Vec<u16> {
    if preset.interval_min == 0 || !preset.weekdays[date.weekday_index()] {
        return Vec::new();
    }
    let mut out = Vec::new();
    for p in &preset.periods {
        if p.end < p.start || p.end >= 1440 {
            continue;
        }
        let mut t = p.start;
        loop {
            out.push(t);
            match t.checked_add(preset.interval_min) {
                Some(n) if n <= p.end => t = n,
                _ => break,
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// First trigger strictly after `now`.
pub fn next_occurrence(preset: &Preset, now: Now) -> Option<Occurrence> {
    if !preset.enabled {
        return None;
    }
    for offset in 0..=14i64 {
        let date = now.date.add_days(offset);
        for minute in slots_on_date(preset, date) {
            if offset == 0 && minute <= now.minute {
                continue;
            }
            return Some(Occurrence { date, minute });
        }
    }
    None
}

/// True when `minute` is exactly one of the slots of `preset` on `date`.
pub fn is_due_slot(preset: &Preset, date: Date, minute: u16) -> bool {
    if !preset.enabled || preset.interval_min == 0 || !preset.weekdays[date.weekday_index()] {
        return false;
    }
    preset.periods.iter().any(|p| {
        minute >= p.start && minute <= p.end && (minute - p.start) % preset.interval_min == 0
    })
}

/// Number of occurrences in one selected weekday.
pub fn occurrences_per_active_day(preset: &Preset) -> usize {
    preset
        .periods
        .iter()
        .map(|p| {
            if p.end < p.start || preset.interval_min == 0 {
                0
            } else {
                ((p.end - p.start) / preset.interval_min) as usize + 1
            }
        })
        .sum()
}

pub fn occurrences_per_week(preset: &Preset) -> usize {
    let days = preset.weekdays.iter().filter(|x| **x).count();
    days * occurrences_per_active_day(preset)
}

pub fn weekday_summary(weekdays: &[bool; 7]) -> String {
    let active: Vec<usize> = (0..7).filter(|i| weekdays[*i]).collect();
    if active.len() == 5 && active == vec![0, 1, 2, 3, 4] {
        return "工作日".into();
    }
    if active.len() == 2 && active == vec![5, 6] {
        return "周末".into();
    }
    if active.len() == 7 {
        return "每天".into();
    }
    if active.is_empty() {
        return "未选择".into();
    }
    active.iter().map(|i| WEEKDAY_CH[*i]).collect::<Vec<_>>().join("、")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_round_trip_and_weekday() {
        let d = Date::new(2026, 12, 19);
        assert_eq!(d.weekday_index(), 5); // Saturday
        assert_eq!(d.weekday_label(), "星期六");
        assert_eq!(Date::from_days(d.days_since_epoch()), d);
        assert_eq!(d.add_days(1), Date::new(2026, 12, 20));
        assert_eq!(Date::new(2024, 2, 29).valid(), true);
        assert_eq!(Date::new(2026, 2, 29).valid(), false);
        assert_eq!(Date::parse("2026/12/19"), Some(d));
    }

    #[test]
    fn time_parse_and_format() {
        assert_eq!(parse_time("9:05"), Some(545));
        assert_eq!(parse_time("23：59"), Some(1439));
        assert_eq!(parse_time("24:00"), None);
        assert_eq!(format_time(540), "09:00");
    }

    #[test]
    fn builtin_defaults_are_three_and_workday_only() {
        let data = AppData::fresh();
        assert_eq!(data.presets.len(), 3);
        assert_eq!(data.presets.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), vec!["喝水提醒", "久坐拉伸", "护眼休息"]);
        for p in &data.presets {
            assert_eq!(p.weekdays, [true, true, true, true, true, false, false]);
            assert_eq!(p.periods, vec![Period::new(540, 720), Period::new(840, 1080)]);
            assert_eq!(validate_preset(p), Ok(()));
        }
        assert_eq!(occurrences_per_active_day(&data.presets[0]), 9);
        assert_eq!(occurrences_per_active_day(&data.presets[1]), 11);
        assert_eq!(occurrences_per_active_day(&data.presets[2]), 23);
        assert_eq!(occurrences_per_week(&data.presets[0]), 45);
    }

    #[test]
    fn slots_and_next_occurrence_work() {
        let data = AppData::fresh();
        let water = &data.presets[0];
        let saturday = Date::new(2026, 12, 19);
        assert!(slots_on_date(water, saturday).is_empty());
        let monday = Date::new(2026, 12, 21);
        let slots = slots_on_date(water, monday);
        assert_eq!(slots, vec![540, 600, 660, 720, 840, 900, 960, 1020, 1080]);
        let now = Now { date: saturday, minute: 20 * 60 + 25, second: 0 };
        assert_eq!(next_occurrence(water, now), Some(Occurrence { date: monday, minute: 540 }));
        assert!(is_due_slot(water, monday, 540));
        assert!(is_due_slot(water, monday, 1080));
        assert!(!is_due_slot(water, monday, 1081));
        assert!(!is_due_slot(water, monday, 750));
        let eye = &data.presets[2];
        assert_eq!(slots_on_date(eye, monday).last().copied(), Some(1080));
        assert_eq!(slots_on_date(eye, monday).len(), 23);
    }

    #[test]
    fn validation_catches_overlap_and_empty_weekdays() {
        let mut p = AppData::fresh().presets.remove(0);
        p.periods = vec![Period::new(540, 660), Period::new(600, 720)];
        assert!(validate_preset(&p).is_err());
        p.periods = vec![Period::new(540, 720)];
        p.weekdays = [false; 7];
        assert!(validate_preset(&p).is_err());
    }

    #[test]
    fn old_water_preset_migrates_to_blue_glass() {
        let mut data = AppData::fresh();
        assert_eq!(data.presets[0].icon, IconKind::Cup);
        assert_eq!(data.presets[0].tone, 5);
        data.version = 1;
        data.presets[0].icon = IconKind::Droplet;
        data.presets[0].tone = 0;
        assert!(migrate(&mut data));
        assert_eq!(data.version, APP_VERSION);
        assert_eq!(data.settings.hotkey, crate::hotkey::DEFAULT_SPEC);
        assert_eq!(data.presets[0].icon, IconKind::Cup);
        assert_eq!(data.presets[0].tone, 5);
        assert_eq!(data.presets[1].icon, IconKind::Activity);
        assert!(!migrate(&mut data));
    }
}
