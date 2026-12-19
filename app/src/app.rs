//! Application state, interaction dispatch and the lightweight reminder scheduler.

use crate::gfx::Gfx;
use crate::model::*;
use crate::sound::{SoundKind, SoundPlayer};
use crate::storage::Store;
use crate::theme::Palette;
use std::collections::HashSet;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{CombineRgn, CreateRoundRectRgn, DeleteObject, InvalidateRect, SetWindowRgn, RGN_OR};
use windows::Win32::UI::WindowsAndMessaging::{
    PostMessageW, SetForegroundWindow, SetTimer, SetWindowPos, ShowWindow,
    HWND_TOPMOST, SW_HIDE, SW_RESTORE, SW_SHOW, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_SHOWWINDOW, WM_CLOSE,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    pub fn contains(&self, p: Point) -> bool {
        p.x >= self.x && p.x <= self.x + self.w && p.y >= self.y && p.y <= self.y + self.h
    }
    pub fn inset(&self, d: f32) -> Self {
        Self { x: self.x + d, y: self.y + d, w: self.w - d * 2.0, h: self.h - d * 2.0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Page {
    Today,
    Overview,
    Presets,
    Editor,
    Once,
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    None,
    TaskInput,
    EditorName,
    EditorMessage,
    EditorSegStart(usize),
    EditorSegEnd(usize),
    EditorInterval,
    OnceDate,
    OnceTime,
    OnceTitle,
    OnceNote,
}

impl Focus {
    pub fn is_editor(self) -> bool {
        matches!(
            self,
            Focus::EditorName
                | Focus::EditorMessage
                | Focus::EditorSegStart(_)
                | Focus::EditorSegEnd(_)
                | Focus::EditorInterval
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiscardTarget {
    Back,
    Page(Page),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TimeTarget {
    OnceTime,
    EditorSegStart(usize),
    EditorSegEnd(usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimePicker {
    pub target: TimeTarget,
    pub hour: u8,
    pub minute: u8,
    pub minutes_expanded: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Modal {
    DeletePreset(u64),
    DeleteOnce(u64),
    DiscardDraft(DiscardTarget),
    Completed(Date),
    History,
    TimePicker(TimePicker),
}

#[derive(Clone, Debug)]
pub struct DraftPeriod {
    pub start: String,
    pub end: String,
}

#[derive(Clone, Debug)]
pub struct DraftPreset {
    pub name: String,
    pub message: String,
    pub enabled: bool,
    pub weekdays: [bool; 7],
    pub periods: Vec<DraftPeriod>,
    pub interval_text: String,
    pub sound: u8,
    pub tone: u8,
    pub icon: IconKind,
}

impl DraftPreset {
    pub fn from_preset(p: &Preset) -> Self {
        Self {
            name: p.name.clone(),
            message: p.message.clone(),
            enabled: p.enabled,
            weekdays: p.weekdays,
            periods: p.periods.iter().map(|p| DraftPeriod { start: format_time(p.start), end: format_time(p.end) }).collect(),
            interval_text: p.interval_min.to_string(),
            sound: p.sound,
            tone: p.tone,
            icon: p.icon,
        }
    }

    pub fn new(data: &AppData) -> Self {
        Self {
            name: String::new(),
            message: String::new(),
            enabled: true,
            weekdays: [true, true, true, true, true, false, false],
            periods: vec![
                DraftPeriod { start: "09:00".into(), end: "12:00".into() },
                DraftPeriod { start: "14:00".into(), end: "18:00".into() },
            ],
            interval_text: "30".into(),
            sound: 0,
            tone: 6,
            icon: IconKind::Bell,
        }
    }

    pub fn to_preset(&self, id: u64) -> Result<Preset, String> {
        let interval: u16 = self.interval_text.trim().parse().map_err(|_| "提醒间隔需要填写 1–720 的整数".to_string())?;
        let mut periods = Vec::new();
        for (i, p) in self.periods.iter().enumerate() {
            let start = parse_time(&p.start).ok_or_else(|| format!("第 {} 个时间段的开始时间格式不正确，请用 HH:MM", i + 1))?;
            let end = parse_time(&p.end).ok_or_else(|| format!("第 {} 个时间段的结束时间格式不正确，请用 HH:MM", i + 1))?;
            periods.push(Period::new(start, end));
        }
        let preset = Preset {
            id,
            name: self.name.trim().to_string(),
            message: self.message.trim().to_string(),
            enabled: self.enabled,
            weekdays: self.weekdays,
            periods,
            interval_min: interval,
            sound: self.sound.min(3),
            tone: self.tone,
            icon: self.icon,
        };
        validate_preset(&preset)?;
        Ok(preset)
    }
}

#[derive(Clone, Debug)]
pub struct EditorState {
    pub editing_id: Option<u64>,
    pub draft: DraftPreset,
    pub dirty: bool,
    pub return_page: Page,
    pub sound_menu: bool,
    pub error: Option<String>,
}

#[derive(Clone, Debug)]
pub struct OnceEditor {
    pub editing_id: Option<u64>,
    pub date_text: String,
    pub time_text: String,
    pub title: String,
    pub note: String,
    pub dirty: bool,
}

impl OnceEditor {
    pub fn new_draft(now: Now) -> Self {
        let mut date = now.date;
        let mut minute = ((now.minute / 60) + 1) * 60;
        if minute >= 23 * 60 + 50 {
            date = date.add_days(1);
            minute = 9 * 60;
        }
        Self {
            editing_id: None,
            date_text: date.key(),
            time_text: format_time(minute),
            title: String::new(),
            note: String::new(),
            dirty: false,
        }
    }

    pub fn from_once(o: &OneTime) -> Self {
        Self {
            editing_id: Some(o.id),
            date_text: o.date.key(),
            time_text: format_time(o.minute),
            title: o.title.clone(),
            note: o.note.clone(),
            dirty: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopupSource {
    Recurring(u64),
    Once(u64),
}

#[derive(Clone, Debug)]
pub struct Popup {
    pub source: PopupSource,
    pub title: String,
    pub message: String,
    pub kicker: String,
    pub meta: String,
    pub sub: String,
    pub time: String,
    pub tone: u8,
    pub icon: IconKind,
    pub snooze_min: u32,
    pub late: bool,
}

#[derive(Clone, Debug)]
pub struct SnoozedEvent {
    pub due_abs: i64,
    pub popup: Popup,
}

#[derive(Clone, Debug)]
pub struct Toast {
    pub text: String,
    pub until: Instant,
}

#[derive(Clone, Copy, Debug)]
pub struct CalendarState {
    pub year: i32,
    pub month: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Nav(Page),
    Minimize,
    Close,
    DatePrev,
    DateNext,
    GoToday,
    DateTitle,
    CalendarPrev,
    CalendarNext,
    CalendarPick(Date),
    TaskStar(u64),
    TaskDone(u64),
    CompletedToggle,
    YesterdayToggle,
    YesterdayStar(u64),
    YesterdayDone(u64),
    YesterdayMove(u64),
    MoveAllYesterday,
    NextReminderOpen,
    ViewAllAgenda,
    OverviewNewMenu,
    OverviewNewPreset,
    OverviewNewOnce,
    OverviewFilter(u8),
    TogglePreset(u64),
    OpenPreset(u64),
    OpenOnce(u64),
    OverviewHistory,
    NewPreset,
    AddTask,
    DeletePreset(u64),
    Focus(Focus),
    EditorBack,
    EditorSave,
    EditorDelete,
    EditorWeekday(usize),
    EditorQuick(u8),
    EditorSegDelete(usize),
    EditorAddSeg,
    EditorIntervalMinus,
    EditorIntervalPlus,
    EditorSoundOpen,
    EditorSoundPreview,
    EditorSoundPick(u8),
    EditorPickIcon(IconKind),
    EditorPickTone(u8),
    EditorToggleEnabled,
    ToggleSidebar,
    OnceFilter(Date),
    OnceNew,
    OnceSave,
    OnceDelete(u64),
    OnceHistory,
    SettingsTheme(ThemeMode),
    SettingsAccent(u8),
    SettingsAnimations,
    SettingsSound,
    SettingsVolume(u8),
    SettingsYesterday,
    SettingsMissed,
    SettingsAutostart,
    SettingsOpenData,
    SettingsPreviewReminder,
    SettingsPreviewTasks,
    SettingsHotkeyEdit,
    TimePickerOpen(TimeTarget),
    TimePickerHour(u8),
    TimePickerMinute(u8),
    TimePickerMinutesToggle,
    TimePickerNow,
    TimePickerConfirm,
    TimePickerCancel,
    ModalCancel,
    ModalConfirm,
    UndoTask(u64),
    Noop,
}

#[derive(Clone, Debug)]
pub struct Hit {
    pub rect: Rect,
    pub action: Action,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopupAction {
    Primary(usize),
    Snooze(usize),
    Close(usize),
    Body(usize),
}

#[derive(Clone, Debug)]
pub struct PopupHit {
    pub rect: Rect,
    pub action: PopupAction,
}

pub enum NextItem {
    Preset(u64, Occurrence),
    Once(u64),
}

pub struct App {
    pub data: AppData,
    pub store: Store,
    pub now: Now,
    pub palette: Palette,
    pub hwnd: HWND,
    pub popup_hwnd: HWND,
    pub hinstance: windows::Win32::Foundation::HINSTANCE,
    pub hicon: Option<windows::Win32::UI::WindowsAndMessaging::HICON>,
    pub scale: f32,
    pub work_area: RECT,
    pub gfx: Option<Gfx>,
    pub popup_gfx: Option<Gfx>,
    pub page: Page,
    pub sidebar_collapsed: bool,
    pub volume_dragging: bool,
    pub hotkey_capture: bool,
    pub view_date: Date,
    pub task_input: String,
    pub focus: Focus,
    pub replace_next: bool,
    pub today_scroll: f32,
    pub presets_scroll: f32,
    pub once_scroll: f32,
    pub yesterday_expanded: bool,
    pub editor: Option<EditorState>,
    pub once_editor: OnceEditor,
    pub once_error: Option<String>,
    pub once_filter: Option<Date>,
    pub overview_filter: u8,
    pub modal: Option<Modal>,
    pub overview_menu: bool,
    pub calendar: Option<CalendarState>,
    pub toast: Option<Toast>,
    pub startup_notice: Option<String>,
    pub hits: Vec<Hit>,
    pub popup_hits: Vec<PopupHit>,
    pub popup_pressed: Option<usize>,
    pub active_popups: Vec<Popup>,
    pub snoozed: Vec<SnoozedEvent>,
    pub notified_once: HashSet<u64>,
    pub last_tick_abs: i64,
    pub popup_anim_start: Option<Instant>,
    pub popup_target_x: i32,
    pub popup_target_y: i32,
    pub popup_visible: usize,
    pub page_anim_start: Option<Instant>,
    pub sound: SoundPlayer,
    pub tray_added: bool,
    pub started_hidden: bool,
    pub idle_trimmed: bool,
    pub tray_hint_shown: bool,
}

impl App {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        data: AppData,
        store: Store,
        hwnd: HWND,
        popup_hwnd: HWND,
        hinstance: windows::Win32::Foundation::HINSTANCE,
        hicon: Option<windows::Win32::UI::WindowsAndMessaging::HICON>,
        scale: f32,
        work_area: RECT,
        startup_notice: Option<String>,
    ) -> Self {
        let now = Now::local();
        let dark = effective_dark(&data.settings);
        let palette = Palette::build(dark, data.settings.accent);
        let last_tick_abs = now.abs_minute() - 1;
        let once_editor = OnceEditor::new_draft(now);
        Self {
            data,
            store,
            now,
            palette,
            hwnd,
            popup_hwnd,
            hinstance,
            hicon,
            scale,
            work_area,
            gfx: None,
            popup_gfx: None,
            page: Page::Today,
            sidebar_collapsed: false,
            volume_dragging: false,
            hotkey_capture: false,
            view_date: now.date,
            task_input: String::new(),
            focus: Focus::None,
            replace_next: false,
            today_scroll: 0.0,
            presets_scroll: 0.0,
            once_scroll: 0.0,
            yesterday_expanded: false,
            editor: None,
            once_editor,
            once_error: None,
            once_filter: None,
            overview_filter: 0,
            modal: None,
            overview_menu: false,
            calendar: None,
            toast: None,
            startup_notice,
            hits: Vec::new(),
            popup_hits: Vec::new(),
            popup_pressed: None,
            active_popups: Vec::new(),
            snoozed: Vec::new(),
            notified_once: HashSet::new(),
            last_tick_abs,
            popup_anim_start: None,
            popup_target_x: 0,
            popup_target_y: 0,
            popup_visible: 0,
            page_anim_start: None,
            sound: SoundPlayer::new(),
            tray_added: false,
            started_hidden: false,
            idle_trimmed: false,
            tray_hint_shown: false,
        }
    }

    pub fn rebuild_palette(&mut self) {
        let dark = effective_dark(&self.data.settings);
        self.palette = Palette::build(dark, self.data.settings.accent);
    }

    pub fn toast(&mut self, text: impl Into<String>) {
        self.toast = Some(Toast { text: text.into(), until: Instant::now() + Duration::from_millis(2600) });
    }

    pub fn sfx(&mut self, kind: SoundKind) {
        let enabled = self.data.settings.sound_enabled;
        let volume = self.data.settings.volume;
        self.sound.play(kind, enabled, volume);
    }

    /// Persist after a data mutation; reports failure in-app rather than silently losing data.
    pub fn save(&mut self) -> bool {
        match self.store.save(&self.data) {
            Ok(()) => true,
            Err(e) => {
                self.toast(format!("保存失败：{e}"));
                self.sfx(SoundKind::Error);
                false
            }
        }
    }

    pub fn sync_timer(&self) {
        let fast = self.popup_anim_start.is_some()
            || self.page_anim_start.is_some()
            || self.toast.as_ref().is_some_and(|t| Instant::now() < t.until);
        let ms = if fast { 30 } else { 500 };
        unsafe {
            let _ = SetTimer(self.hwnd, 1, ms, None);
        }
    }

    pub fn on_timer(&mut self) {
        self.now = Now::local();
        let now_abs = self.now.abs_minute();
        if now_abs > self.last_tick_abs {
            self.process_recurring_current();
            self.last_tick_abs = now_abs;
        } else if now_abs < self.last_tick_abs {
            self.last_tick_abs = now_abs - 1;
        }
        self.process_once_due(now_abs);
        self.process_snoozed(now_abs);
        if let Some(t) = &self.toast {
            if Instant::now() >= t.until {
                self.toast = None;
            }
        }
        if let Some(anim) = self.page_anim_start {
            if anim.elapsed() >= Duration::from_millis(210) {
                self.page_anim_start = None;
            }
        }
        self.update_popup_animation();
        self.sync_popup_window();
        self.sync_timer();
    }

    fn push_popup(&mut self, p: Popup, play_sound: bool) {
        self.active_popups.push(p.clone());
        if play_sound {
            let idx = match &p.source {
                PopupSource::Recurring(id) => self.data.preset(*id).map(|x| x.sound).unwrap_or(0),
                PopupSource::Once(_) => 0,
            };
            self.sfx(SoundKind::Reminder(idx));
        }
    }

    fn process_recurring_current(&mut self) {
        let date = self.now.date;
        let minute = self.now.minute;
        let due: Vec<u64> = self
            .data
            .presets
            .iter()
            .filter(|p| is_due_slot(p, date, minute))
            .map(|p| p.id)
            .collect();
        let mut fired = false;
        for id in due {
            if self.active_popups.iter().any(|p| p.source == PopupSource::Recurring(id)) {
                // A previous occurrence of the same preset is still on screen.
                // Keep it uncluttered; the new occurrence is represented by updating its footer.
                continue;
            }
            if let Some(p) = self.data.preset(id).cloned() {
                let next = next_occurrence(&p, self.now);
                let sub = if let Some(next) = next {
                    let day = if next.date == self.now.date { String::new() } else { format!("{} ", next.date.weekday_short()) };
                    format!("{} · 下一次 {}{}", weekday_summary(&p.weekdays), day, format_time(next.minute))
                } else {
                    weekday_summary(&p.weekdays)
                };
                let popup = Popup {
                    source: PopupSource::Recurring(id),
                    title: p.name.clone(),
                    message: p.message.clone(),
                    kicker: "周期提醒".into(),
                    meta: format!("{} · 每 {} 分钟", weekday_summary(&p.weekdays), p.interval_min),
                    sub,
                    time: format_time(minute),
                    tone: p.tone,
                    icon: p.icon,
                    snooze_min: 10,
                    late: false,
                };
                self.push_popup(popup, !fired);
                fired = true;
            }
        }
    }

    fn process_once_due(&mut self, now_abs: i64) {
        let grace = self.data.settings.missed_grace;
        let mut updates: Vec<(u64, OnceStatus)> = Vec::new();
        let mut to_fire: Vec<Popup> = Vec::new();
        for o in &self.data.once {
            if o.status != OnceStatus::Pending || self.notified_once.contains(&o.id) {
                continue;
            }
            let due = o.date.days_since_epoch() * MINUTES_PER_DAY + o.minute as i64;
            if now_abs < due {
                continue;
            }
            let late_by = now_abs - due;
            if late_by == 0 || (grace && late_by <= 5) {
                if self.active_popups.iter().any(|p| p.source == PopupSource::Once(o.id)) {
                    self.notified_once.insert(o.id);
                    continue;
                }
                let has_note = !o.note.trim().is_empty();
                let message = if has_note {
                    o.note.clone()
                } else if late_by > 0 {
                    "这条提醒已经错过，现在补发一次。".to_string()
                } else {
                    "到时间了，记得处理这件事。".to_string()
                };
                let subtitle = format!("{} · {}", o.date.month_day(), o.date.weekday_short());
                to_fire.push(Popup {
                    source: PopupSource::Once(o.id),
                    title: o.title.clone(),
                    message,
                    kicker: "一次性提醒".into(),
                    meta: if late_by > 0 { "已错过 · 补发一次".into() } else { "只提醒这一次".into() },
                    sub: subtitle,
                    time: format_time(o.minute),
                    tone: 0,
                    icon: IconKind::Ticket,
                    snooze_min: 5,
                    late: late_by > 0,
                });
                self.notified_once.insert(o.id);
            } else if late_by > 0 {
                updates.push((o.id, OnceStatus::Missed));
            }
        }
        let mut fired = false;
        for p in to_fire {
            self.push_popup(p, !fired);
            fired = true;
        }
        if !updates.is_empty() {
            for (id, st) in updates {
                if let Some(o) = self.data.once_mut(id) {
                    o.status = st;
                    o.settled_at = Some(now_abs);
                }
            }
            self.save();
        }
    }

    fn process_snoozed(&mut self, now_abs: i64) {
        let mut due = Vec::new();
        let mut rest = Vec::new();
        for ev in self.snoozed.drain(..) {
            if ev.due_abs <= now_abs {
                if now_abs - ev.due_abs <= 15 {
                    due.push(ev.popup);
                }
            } else {
                rest.push(ev);
            }
        }
        self.snoozed = rest;
        for p in due {
            let valid = match p.source {
                PopupSource::Recurring(id) => self.data.preset(id).is_some_and(|x| x.enabled),
                PopupSource::Once(id) => self.data.once(id).is_some_and(|o| o.status == OnceStatus::Pending),
            };
            if valid && !self.active_popups.iter().any(|x| x.source == p.source) {
                self.push_popup(p, true);
            }
        }
    }

    pub fn next_item(&self) -> Option<NextItem> {
        let mut best: Option<NextItem> = None;
        for p in &self.data.presets {
            if let Some(occ) = next_occurrence(p, self.now) {
                let abs = occ.abs_minute();
                let replace = match &best {
                    None => true,
                    Some(NextItem::Preset(_, b)) => abs < b.abs_minute(),
                    Some(NextItem::Once(id)) => self.data.once(*id).is_some_and(|o| abs < o.date.days_since_epoch() * MINUTES_PER_DAY + o.minute as i64),
                };
                if replace {
                    best = Some(NextItem::Preset(p.id, occ));
                }
            }
        }
        for o in self.data.upcoming_once() {
            let abs = o.date.days_since_epoch() * MINUTES_PER_DAY + o.minute as i64;
            let replace = match &best {
                None => true,
                Some(NextItem::Preset(_, b)) => abs < b.abs_minute(),
                Some(NextItem::Once(id)) => self.data.once(*id).is_some_and(|x| {
                    abs < x.date.days_since_epoch() * MINUTES_PER_DAY + x.minute as i64
                }),
            };
            if replace {
                best = Some(NextItem::Once(o.id));
            }
        }
        best
    }

    pub fn yesterday(&self) -> Date {
        self.now.date.add_days(-1)
    }

    pub fn yesterday_unfinished(&self) -> Vec<Task> {
        self.data.day(self.yesterday()).map(|d| d.tasks.iter().filter(|t| !t.done).cloned().collect()).unwrap_or_default()
    }

    pub fn today_unfinished(&self, date: Date) -> Vec<Task> {
        self.data.day(date).map(|d| d.tasks.iter().filter(|t| !t.done).cloned().collect()).unwrap_or_default()
    }

    pub fn today_completed(&self, date: Date) -> Vec<Task> {
        self.data.day(date).map(|d| d.tasks.iter().filter(|t| t.done).cloned().collect()).unwrap_or_default()
    }

    pub fn apply_nav(&mut self, target: Page) {
        if target != Page::Editor {
            self.editor = None;
        }
        if target == Page::Today && self.page != Page::Today {
            // Clicking the Today entry is an explicit "back to today".
        }
        if target == Page::Once && self.page != Page::Once {
            self.once_editor = OnceEditor::new_draft(self.now);
            self.once_filter = None;
        }
        self.page = target;
        self.focus = Focus::None;
        self.replace_next = false;
        self.modal = None;
        self.overview_menu = false;
        self.calendar = None;
        self.page_anim_start = Some(Instant::now());
        self.today_scroll = 0.0;
    }

    pub fn navigate(&mut self, target: Page) {
        if target == self.page && self.modal.is_none() {
            if target == Page::Today {
                self.view_date = self.now.date;
                self.yesterday_expanded = false;
                self.today_scroll = 0.0;
            }
            return;
        }
        if self.page == Page::Editor && self.editor.as_ref().is_some_and(|e| e.dirty) && target != Page::Editor {
            self.modal = Some(Modal::DiscardDraft(DiscardTarget::Page(target)));
            return;
        }
        if target == Page::Today {
            self.view_date = self.now.date;
            self.yesterday_expanded = false;
        }
        if target == Page::Presets && self.page != Page::Presets {
            self.presets_scroll = 0.0;
        }
        if target == Page::Once && self.page != Page::Once {
            self.once_scroll = 0.0;
        }
        self.apply_nav(target);
    }

    pub fn open_preset(&mut self, id: u64) {
        let Some(p) = self.data.preset(id).cloned() else { return };
        let return_page = if self.page == Page::Editor { Page::Presets } else { self.page };
        self.editor = Some(EditorState {
            editing_id: Some(id),
            draft: DraftPreset::from_preset(&p),
            dirty: false,
            return_page,
            sound_menu: false,
            error: None,
        });
        self.page = Page::Editor;
        self.focus = Focus::None;
        self.modal = None;
        self.calendar = None;
        self.overview_menu = false;
        self.page_anim_start = Some(Instant::now());
    }

    pub fn start_new_preset(&mut self, return_page: Page) {
        self.editor = Some(EditorState {
            editing_id: None,
            draft: DraftPreset::new(&self.data),
            dirty: false,
            return_page,
            sound_menu: false,
            error: None,
        });
        self.page = Page::Editor;
        self.focus = Focus::EditorName;
        self.replace_next = false;
        self.modal = None;
        self.overview_menu = false;
        self.calendar = None;
        self.page_anim_start = Some(Instant::now());
    }

    pub fn open_once_edit(&mut self, id: u64) {
        let Some(o) = self.data.once(id).cloned() else { return };
        self.once_editor = OnceEditor::from_once(&o);
        self.page = Page::Once;
        self.focus = Focus::None;
        self.modal = None;
        self.overview_menu = false;
        self.calendar = None;
        self.page_anim_start = Some(Instant::now());
    }

    pub fn show_main(&mut self) {
        self.idle_trimmed = false;
        self.volume_dragging = false;
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(self.hwnd);
            let _ = InvalidateRect(self.hwnd, None, false);
        }
    }

    pub fn hide_to_tray(&mut self) {
        if let Some(g) = self.gfx.as_mut() {
            g.release_target();
        }
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
            let _ = windows::Win32::System::ProcessStatus::EmptyWorkingSet(
                windows::Win32::System::Threading::GetCurrentProcess(),
            );
        }
        self.idle_trimmed = true;
        self.volume_dragging = false;
        if !self.tray_hint_shown && self.tray_added {
            let _ = crate::tray_balloon(
                self,
                "此刻还在后台运行",
                "提醒会继续。点击任务栏右下角的 ^，在隐藏图标中可以找到此刻；把它拖到任务栏即可固定显示。设置里可以修改“显示 / 隐藏快捷键”。",
            );
            self.tray_hint_shown = true;
        }
    }

    pub fn begin_hotkey_capture(&mut self) {
        if self.hotkey_capture {
            return;
        }
        // Temporarily release the existing binding so the user can also press
        // the current combination again (or a combination that would otherwise
        // be swallowed by our own WM_HOTKEY handler).
        crate::platform::unregister_hotkey(self.hwnd);
        self.hotkey_capture = true;
        self.focus = Focus::None;
        self.volume_dragging = false;
        self.toast("请按下新的快捷键组合；Esc 或点击鼠标取消");
        self.sync_timer();
    }

    pub fn cancel_hotkey_capture(&mut self) {
        if !self.hotkey_capture {
            return;
        }
        self.hotkey_capture = false;
        let old = self.data.settings.hotkey.clone();
        if let Err(e) = crate::platform::register_hotkey(self.hwnd, &old) {
            self.toast(format!("无法恢复原快捷键 {}：{e}", old));
            self.sfx(SoundKind::Error);
        } else {
            self.toast("已取消快捷键修改");
        }
        self.sync_timer();
    }

    pub fn apply_hotkey_label(&mut self, label: String) {
        if !self.hotkey_capture {
            return;
        }
        self.hotkey_capture = false;
        let old = self.data.settings.hotkey.clone();
        match crate::platform::change_hotkey(self.hwnd, &old, &label) {
            Ok(()) => {
                self.data.settings.hotkey = label.clone();
                self.save();
                self.toast(format!("显示 / 隐藏快捷键已改为 {}", label));
            }
            Err(e) => {
                self.toast(format!("无法设置 {}：{e}", label));
                self.sfx(SoundKind::Error);
            }
        }
        self.sync_timer();
    }

    pub fn set_focus(&mut self, f: Focus) {
        self.focus = f;
        self.replace_next = matches!(
            f,
            Focus::EditorSegStart(_) | Focus::EditorSegEnd(_) | Focus::EditorInterval | Focus::OnceDate | Focus::OnceTime
        );
    }

    fn add_task(&mut self) {
        let text = self.task_input.trim().to_string();
        if text.is_empty() {
            self.sfx(SoundKind::Error);
            return;
        }
        let id = self.data.allocate_id();
        let date = self.view_date;
        self.data.day_mut(date).tasks.push(Task { id, text, important: false, done: false, completed_at: None });
        self.task_input.clear();
        self.today_scroll = 0.0;
        self.save();
        self.sfx(SoundKind::Add);
    }

    fn task_date_for_modal(&self) -> Option<Date> {
        match self.modal {
            Some(Modal::Completed(d)) => Some(d),
            _ => None,
        }
    }

    fn move_yesterday_task(&mut self, id: u64) -> bool {
        let y = self.yesterday();
        let Some(pos) = self.data.day(y).and_then(|d| d.tasks.iter().position(|t| t.id == id)) else { return false };
        if self.data.day(y).is_some_and(|d| d.tasks[pos].done) {
            return false;
        }
        let mut task = self.data.day_mut(y).tasks.remove(pos);
        task.done = false;
        task.completed_at = None;
        let today = self.now.date;
        self.data.day_mut(today).tasks.push(task);
        true
    }

    fn discard_editor_and_go(&mut self, target: DiscardTarget) {
        let back_to = self.editor.as_ref().map(|e| e.return_page).unwrap_or(Page::Presets);
        self.editor = None;
        match target {
            DiscardTarget::Back => self.apply_nav(back_to),
            DiscardTarget::Page(p) => {
                if p == Page::Today {
                    self.view_date = self.now.date;
                    self.yesterday_expanded = false;
                }
                self.apply_nav(p);
            }
        }
    }

    fn confirm_modal(&mut self) {
        let Some(modal) = self.modal.take() else { return };
        match modal {
            Modal::DeletePreset(id) => {
                let name = self.data.preset(id).map(|p| p.name.clone()).unwrap_or_default();
                let was_editing = self.editor.as_ref().is_some_and(|e| e.editing_id == Some(id));
                let back_to = self.editor.as_ref().map(|e| e.return_page).unwrap_or(Page::Presets);
                self.data.presets.retain(|p| p.id != id);
                self.active_popups.retain(|p| p.source != PopupSource::Recurring(id));
                self.snoozed.retain(|s| s.popup.source != PopupSource::Recurring(id));
                self.save();
                if was_editing {
                    self.editor = None;
                    self.apply_nav(back_to);
                }
                self.sfx(SoundKind::Delete);
                self.toast(format!("已删除预设「{}」", name));
                self.sync_popup_window();
            }
            Modal::DeleteOnce(id) => {
                let title = self.data.once(id).map(|o| o.title.clone()).unwrap_or_default();
                self.data.once.retain(|o| o.id != id);
                self.active_popups.retain(|p| p.source != PopupSource::Once(id));
                self.snoozed.retain(|s| s.popup.source != PopupSource::Once(id));
                self.notified_once.remove(&id);
                if self.once_editor.editing_id == Some(id) {
                    self.once_editor = OnceEditor::new_draft(self.now);
                }
                self.save();
                self.sfx(SoundKind::Delete);
                self.toast(format!("已删除提醒「{}」", title));
                self.sync_popup_window();
            }
            Modal::DiscardDraft(target) => {
                self.discard_editor_and_go(target);
            }
            Modal::Completed(_) | Modal::History | Modal::TimePicker(_) => {}
        }
    }

    fn dismiss_or_unfocus(&mut self) {
        if self.modal.is_some() {
            self.modal = None;
        } else if self.calendar.is_some() {
            self.calendar = None;
        } else if self.overview_menu {
            self.overview_menu = false;
        } else if self.editor.as_ref().is_some_and(|e| e.sound_menu) {
            if let Some(ed) = self.editor.as_mut() {
                ed.sound_menu = false;
            }
        } else if self.focus != Focus::None {
            self.focus = Focus::None;
            self.replace_next = false;
        }
    }

    pub fn on_click(&mut self, pt: Point) {
        self.now = Now::local();
        if self.hotkey_capture {
            self.cancel_hotkey_capture();
            self.sync_timer();
            return;
        }
        let hit = self.hits.iter().rev().find(|h| h.rect.contains(pt)).cloned();
        self.volume_dragging = false;
        if let Some(hit) = hit {
            if matches!(hit.action, Action::SettingsVolume(_)) {
                self.volume_dragging = true;
            }
            self.handle_action(hit.action);
        } else {
            self.dismiss_or_unfocus();
        }
        self.sync_timer();
    }

    fn save_editor_form(&mut self) {
        let Some(ed) = self.editor.as_ref() else { return };
        let editing_id = ed.editing_id;
        let return_page = ed.return_page;
        let draft = ed.draft.clone();
        let candidate_id = editing_id.unwrap_or(0);
        let mut preset = match draft.to_preset(candidate_id) {
            Ok(p) => p,
            Err(msg) => {
                if let Some(ed) = self.editor.as_mut() {
                    ed.error = Some(msg.clone());
                }
                self.toast(msg);
                self.sfx(SoundKind::Error);
                return;
            }
        };
        let is_new = editing_id.is_none();
        if is_new {
            preset.id = self.data.allocate_id();
            self.data.presets.push(preset);
        } else if let Some(existing) = self.data.preset_mut(candidate_id) {
            *existing = preset;
        } else {
            self.toast("这个预设已经不存在了");
            self.editor = None;
            self.apply_nav(return_page);
            return;
        }
        self.save();
        self.editor = None;
        self.apply_nav(return_page);
        self.toast(if is_new { "已保存新预设" } else { "已保存修改" });
        self.sfx(SoundKind::Complete);
    }

    fn save_once_form(&mut self) {
        self.once_error = None;
        let date_text = self.once_editor.date_text.trim().to_string();
        let time_text = self.once_editor.time_text.trim().to_string();
        let title = self.once_editor.title.trim().to_string();
        let note = self.once_editor.note.trim().to_string();
        let Some(date) = Date::parse(&date_text) else {
            self.once_error = Some("日期格式不正确，请用 YYYY-MM-DD，例如 2026-12-21".into());
            self.toast(self.once_error.clone().unwrap());
            self.sfx(SoundKind::Error);
            return;
        };
        let Some(minute) = parse_time(&time_text) else {
            self.once_error = Some("时间格式不正确，请用 HH:MM，例如 09:30".into());
            self.toast(self.once_error.clone().unwrap());
            self.sfx(SoundKind::Error);
            return;
        };
        if let Err(msg) = validate_once(&title, &note, date, minute) {
            self.once_error = Some(msg.clone());
            self.toast(msg);
            self.sfx(SoundKind::Error);
            return;
        }
        let when = date.days_since_epoch() * MINUTES_PER_DAY + minute as i64;
        if when < self.now.abs_minute() {
            let msg = "这个时间已经过去啦，请重新选择日期或时间".to_string();
            self.once_error = Some(msg.clone());
            self.toast(msg);
            self.sfx(SoundKind::Error);
            return;
        }
        let editing_id = self.once_editor.editing_id;
        if let Some(id) = editing_id {
            if let Some(o) = self.data.once_mut(id) {
                o.title = title;
                o.note = note;
                o.date = date;
                o.minute = minute;
                o.status = OnceStatus::Pending;
                o.settled_at = None;
            }
            self.active_popups.retain(|p| p.source != PopupSource::Once(id));
            self.snoozed.retain(|s| s.popup.source != PopupSource::Once(id));
            self.notified_once.remove(&id);
        } else {
            let id = self.data.allocate_id();
            self.data.once.push(OneTime {
                id,
                title,
                note,
                date,
                minute,
                status: OnceStatus::Pending,
                settled_at: None,
            });
        }
        self.save();
        self.once_editor = OnceEditor::new_draft(self.now);
        self.once_error = None;
        self.once_filter = None;
        self.once_scroll = 0.0;
        self.focus = Focus::None;
        self.sfx(SoundKind::Add);
        self.toast(if editing_id.is_some() { "已保存修改" } else { "已添加到提醒" });
        self.sync_popup_window();
    }

    fn adjust_interval(&mut self, delta: i32) {
        if let Some(ed) = self.editor.as_mut() {
            let current: i32 = ed.draft.interval_text.trim().parse().unwrap_or(30);
            let next = (current + delta).clamp(5, 720);
            ed.draft.interval_text = next.to_string();
            ed.dirty = true;
            ed.error = None;
        }
    }

    fn action_open_next(&mut self) {
        match self.next_item() {
            Some(NextItem::Preset(id, _)) => self.open_preset(id),
            Some(NextItem::Once(id)) => self.open_once_edit(id),
            None => self.toast("今天没有更多提醒啦"),
        }
    }

    pub fn handle_action(&mut self, action: Action) {
        match action {
            Action::Nav(p) => {
                self.navigate(p);
            }
            Action::Minimize => {
                self.hide_to_tray();
            }
            Action::Close => {
                unsafe {
                    let _ = PostMessageW(self.hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
                }
            }
            Action::DatePrev => {
                self.view_date = self.view_date.add_days(-1);
                self.today_scroll = 0.0;
                self.yesterday_expanded = false;
                self.focus = Focus::None;
            }
            Action::DateNext => {
                self.view_date = self.view_date.add_days(1);
                self.today_scroll = 0.0;
                self.yesterday_expanded = false;
                self.focus = Focus::None;
            }
            Action::GoToday => {
                self.view_date = self.now.date;
                self.today_scroll = 0.0;
                self.yesterday_expanded = false;
                self.focus = Focus::None;
            }
            Action::DateTitle => {
                self.calendar = if self.calendar.is_some() {
                    None
                } else {
                    Some(CalendarState { year: self.view_date.year, month: self.view_date.month })
                };
            }
            Action::CalendarPrev => {
                if let Some(c) = self.calendar.as_mut() {
                    if c.month == 1 {
                        c.month = 12;
                        c.year -= 1;
                    } else {
                        c.month -= 1;
                    }
                }
            }
            Action::CalendarNext => {
                if let Some(c) = self.calendar.as_mut() {
                    if c.month == 12 {
                        c.month = 1;
                        c.year += 1;
                    } else {
                        c.month += 1;
                    }
                }
            }
            Action::CalendarPick(date) => {
                self.view_date = date;
                self.calendar = None;
                self.today_scroll = 0.0;
                self.yesterday_expanded = false;
                self.focus = Focus::None;
            }
            Action::Focus(f) => self.set_focus(f),
            Action::TaskStar(id) => {
                let date = self.view_date;
                let mut sound = false;
                if let Some(task) = self.data.day_mut(date).tasks.iter_mut().find(|t| t.id == id) {
                    task.important = !task.important;
                    sound = true;
                }
                if sound {
                    self.today_scroll = self.today_scroll.max(0.0);
                    self.save();
                    self.sfx(SoundKind::Star);
                }
            }
            Action::TaskDone(id) => {
                let date = self.view_date;
                let now_abs = self.now.abs_minute();
                let mut sound = false;
                if let Some(task) = self.data.day_mut(date).tasks.iter_mut().find(|t| t.id == id) {
                    if !task.done {
                        task.done = true;
                        task.completed_at = Some(now_abs);
                        sound = true;
                    }
                }
                if sound {
                    self.save();
                    self.sfx(SoundKind::Complete);
                }
            }
            Action::CompletedToggle => {
                self.focus = Focus::None;
                self.modal = Some(Modal::Completed(self.view_date));
            }
            Action::YesterdayToggle => {
                if self.view_date == self.now.date
                    && self.data.settings.show_yesterday
                    && !self.yesterday_unfinished().is_empty()
                {
                    self.yesterday_expanded = !self.yesterday_expanded;
                    self.today_scroll = 0.0;
                    self.focus = Focus::None;
                }
            }
            Action::YesterdayStar(id) => {
                let y = self.yesterday();
                let mut sound = false;
                if let Some(task) = self.data.day_mut(y).tasks.iter_mut().find(|t| t.id == id) {
                    task.important = !task.important;
                    sound = true;
                }
                if sound {
                    self.save();
                    self.sfx(SoundKind::Star);
                }
            }
            Action::YesterdayDone(id) => {
                let y = self.yesterday();
                let now_abs = self.now.abs_minute();
                let mut sound = false;
                if let Some(task) = self.data.day_mut(y).tasks.iter_mut().find(|t| t.id == id) {
                    if !task.done {
                        task.done = true;
                        task.completed_at = Some(now_abs);
                        sound = true;
                    }
                }
                if sound {
                    if self.yesterday_unfinished().is_empty() {
                        self.yesterday_expanded = false;
                    }
                    self.save();
                    self.sfx(SoundKind::Complete);
                }
            }
            Action::YesterdayMove(id) => {
                if self.move_yesterday_task(id) {
                    if self.yesterday_unfinished().is_empty() {
                        self.yesterday_expanded = false;
                    }
                    self.save();
                    self.toast("已移到今天");
                }
            }
            Action::MoveAllYesterday => {
                let ids: Vec<u64> = self.yesterday_unfinished().iter().map(|t| t.id).collect();
                let mut moved = 0;
                for id in ids {
                    if self.move_yesterday_task(id) {
                        moved += 1;
                    }
                }
                if moved > 0 {
                    self.yesterday_expanded = false;
                    self.save();
                    self.toast(format!("已将 {} 项移到今天", moved));
                }
            }
            Action::NextReminderOpen => self.action_open_next(),
            Action::ViewAllAgenda => self.navigate(Page::Overview),
            Action::OverviewNewMenu => {
                self.overview_menu = !self.overview_menu;
                self.calendar = None;
            }
            Action::OverviewNewPreset => {
                self.overview_menu = false;
                self.start_new_preset(Page::Overview);
            }
            Action::OverviewNewOnce => {
                self.overview_menu = false;
                self.navigate(Page::Once);
                self.once_editor = OnceEditor::new_draft(self.now);
                self.once_error = None;
                self.set_focus(Focus::OnceTitle);
            }
            Action::OverviewFilter(i) => {
                if i <= 2 {
                    self.overview_filter = i;
                }
            }
            Action::TogglePreset(id) => {
                let mut new_state = false;
                let mut name = String::new();
                if let Some(p) = self.data.preset_mut(id) {
                    p.enabled = !p.enabled;
                    new_state = p.enabled;
                    name = p.name.clone();
                }
                self.save();
                self.sfx(if new_state { SoundKind::ToggleOn } else { SoundKind::ToggleOff });
                self.toast(format!("{}「{}」", if new_state { "已启用" } else { "已暂停" }, name));
            }
            Action::OpenPreset(id) => self.open_preset(id),
            Action::OpenOnce(id) => self.open_once_edit(id),
            Action::OverviewHistory => {
                self.modal = Some(Modal::History);
            }
            Action::NewPreset => self.start_new_preset(Page::Presets),
            Action::AddTask => self.add_task(),
            Action::DeletePreset(id) => {
                self.modal = Some(Modal::DeletePreset(id));
                self.editor.as_mut().map(|e| e.sound_menu = false);
            }
            Action::EditorBack => {
                let Some(ed) = self.editor.as_ref() else { return };
                if ed.dirty {
                    self.modal = Some(Modal::DiscardDraft(DiscardTarget::Back));
                } else {
                    let rp = ed.return_page;
                    self.editor = None;
                    self.apply_nav(rp);
                }
            }
            Action::EditorSave => self.save_editor_form(),
            Action::EditorDelete => {
                if let Some(id) = self.editor.as_ref().and_then(|e| e.editing_id) {
                    self.modal = Some(Modal::DeletePreset(id));
                }
            }
            Action::EditorWeekday(i) => {
                if let Some(ed) = self.editor.as_mut() {
                    if i < 7 {
                        ed.draft.weekdays[i] = !ed.draft.weekdays[i];
                        ed.dirty = true;
                        ed.error = None;
                    }
                }
            }
            Action::EditorQuick(k) => {
                if let Some(ed) = self.editor.as_mut() {
                    ed.draft.weekdays = match k {
                        0 => [true, true, true, true, true, false, false],
                        1 => [false, false, false, false, false, true, true],
                        _ => [true, true, true, true, true, true, true],
                    };
                    ed.dirty = true;
                    ed.error = None;
                }
            }
            Action::EditorSegDelete(i) => {
                if let Some(ed) = self.editor.as_mut() {
                    if i < ed.draft.periods.len() {
                        ed.draft.periods.remove(i);
                        ed.dirty = true;
                        ed.error = None;
                    }
                }
                self.focus = Focus::None;
                self.sfx(SoundKind::Delete);
            }
            Action::EditorAddSeg => {
                if self.editor.as_ref().is_some_and(|e| e.draft.periods.len() >= 5) {
                    self.toast("最多支持 5 个时间段");
                    self.sfx(SoundKind::Error);
                    return;
                }
                let mut idx = 0;
                if let Some(ed) = self.editor.as_mut() {
                    ed.draft.periods.push(DraftPeriod { start: "09:00".into(), end: "10:00".into() });
                    idx = ed.draft.periods.len() - 1;
                    ed.dirty = true;
                    ed.error = None;
                }
                self.set_focus(Focus::EditorSegStart(idx));
                self.sfx(SoundKind::Add);
            }
            Action::EditorIntervalMinus => self.adjust_interval(-5),
            Action::EditorIntervalPlus => self.adjust_interval(5),
            Action::EditorSoundOpen => {
                if let Some(ed) = self.editor.as_mut() {
                    ed.sound_menu = !ed.sound_menu;
                }
            }
            Action::EditorSoundPreview => {
                let sound = self.editor.as_ref().map(|e| e.draft.sound).unwrap_or(0);
                self.sfx(SoundKind::Reminder(sound));
            }
            Action::EditorSoundPick(i) => {
                let i = i.min(3);
                if let Some(ed) = self.editor.as_mut() {
                    ed.draft.sound = i;
                    ed.dirty = true;
                    ed.error = None;
                    ed.sound_menu = false;
                }
                self.sfx(SoundKind::Reminder(i));
            }
            Action::EditorPickIcon(icon) => {
                if let Some(ed) = self.editor.as_mut() {
                    ed.draft.icon = icon;
                    ed.dirty = true;
                    ed.error = None;
                }
            }
            Action::EditorPickTone(i) => {
                if i < crate::theme::TONE_COUNT as u8 {
                    if let Some(ed) = self.editor.as_mut() {
                        ed.draft.tone = i;
                        ed.dirty = true;
                        ed.error = None;
                    }
                }
            }
            Action::EditorToggleEnabled => {
                let mut on = false;
                if let Some(ed) = self.editor.as_mut() {
                    ed.draft.enabled = !ed.draft.enabled;
                    on = ed.draft.enabled;
                    ed.dirty = true;
                    ed.error = None;
                }
                self.sfx(if on { SoundKind::ToggleOn } else { SoundKind::ToggleOff });
            }
            Action::ToggleSidebar => {
                self.sidebar_collapsed = !self.sidebar_collapsed;
                self.page_anim_start = Some(Instant::now());
            }
            Action::OnceFilter(date) => {
                if self.once_filter == Some(date) {
                    self.once_filter = None;
                } else {
                    self.once_filter = Some(date);
                }
            }
            Action::OnceNew => {
                self.once_editor = OnceEditor::new_draft(self.now);
                self.once_error = None;
                self.focus = Focus::OnceTitle;
                self.replace_next = false;
            }
            Action::OnceSave => self.save_once_form(),
            Action::OnceDelete(id) => {
                self.modal = Some(Modal::DeleteOnce(id));
            }
            Action::OnceHistory => {
                self.modal = Some(Modal::History);
            }
            Action::SettingsTheme(mode) => {
                self.data.settings.theme = mode;
                self.rebuild_palette();
                self.save();
            }
            Action::SettingsAccent(i) => {
                self.data.settings.accent = i.min((crate::theme::ACCENT_COUNT - 1) as u8);
                self.rebuild_palette();
                self.save();
            }
            Action::SettingsAnimations => {
                self.data.settings.animations = !self.data.settings.animations;
                let on = self.data.settings.animations;
                if !self.data.settings.animations {
                    self.page_anim_start = None;
                    self.popup_anim_start = None;
                }
                self.save();
                self.sfx(if on { SoundKind::ToggleOn } else { SoundKind::ToggleOff });
            }
            Action::SettingsSound => {
                let was = self.data.settings.sound_enabled;
                if was {
                    self.sfx(SoundKind::ToggleOff);
                }
                self.data.settings.sound_enabled = !was;
                let on = self.data.settings.sound_enabled;
                self.save();
                if on {
                    self.sfx(SoundKind::ToggleOn);
                }
            }
            Action::SettingsVolume(v) => {
                self.data.settings.volume = v.min(100);
                self.save();
            }
            Action::SettingsYesterday => {
                self.data.settings.show_yesterday = !self.data.settings.show_yesterday;
                let on = self.data.settings.show_yesterday;
                if !on {
                    self.yesterday_expanded = false;
                }
                self.save();
                self.sfx(if on { SoundKind::ToggleOn } else { SoundKind::ToggleOff });
            }
            Action::SettingsMissed => {
                self.data.settings.missed_grace = !self.data.settings.missed_grace;
                let on = self.data.settings.missed_grace;
                self.save();
                self.sfx(if on { SoundKind::ToggleOn } else { SoundKind::ToggleOff });
            }
            Action::SettingsAutostart => {
                let want = !self.data.settings.autostart;
                match crate::platform::set_autostart(want) {
                    Ok(()) => {
                        self.data.settings.autostart = want;
                        self.save();
                        self.sfx(if want { SoundKind::ToggleOn } else { SoundKind::ToggleOff });
                        self.toast(if want { "已开启开机自动启动" } else { "已关闭开机自动启动" });
                    }
                    Err(e) => {
                        self.toast(format!("无法修改开机启动项：{e}"));
                        self.sfx(SoundKind::Error);
                    }
                }
            }
            Action::SettingsOpenData => {
                if let Err(e) = std::process::Command::new("explorer.exe").arg(&self.store.data_dir).spawn() {
                    self.toast(format!("无法打开数据文件夹：{e}"));
                    self.sfx(SoundKind::Error);
                }
            }
            Action::SettingsPreviewReminder => self.sfx(SoundKind::Reminder(0)),
            Action::SettingsPreviewTasks => {
                let enabled = self.data.settings.sound_enabled;
                let volume = self.data.settings.volume;
                self.sound.preview_task_actions(enabled, volume);
            }
            Action::SettingsHotkeyEdit => self.begin_hotkey_capture(),
            Action::TimePickerOpen(target) => {
                let current = match target {
                    TimeTarget::OnceTime => parse_time(self.once_editor.time_text.trim()),
                    TimeTarget::EditorSegStart(i) => self
                        .editor
                        .as_ref()
                        .and_then(|e| e.draft.periods.get(i))
                        .and_then(|p| parse_time(p.start.trim())),
                    TimeTarget::EditorSegEnd(i) => self
                        .editor
                        .as_ref()
                        .and_then(|e| e.draft.periods.get(i))
                        .and_then(|p| parse_time(p.end.trim())),
                };
                let minute = current.unwrap_or(9 * 60);
                self.focus = Focus::None;
                self.modal = Some(Modal::TimePicker(TimePicker {
                    target,
                    hour: (minute / 60).min(23) as u8,
                    minute: (minute % 60) as u8,
                    minutes_expanded: false,
                }));
            }
            Action::TimePickerHour(h) => {
                if let Some(Modal::TimePicker(mut tp)) = self.modal {
                    tp.hour = h.min(23);
                    self.modal = Some(Modal::TimePicker(tp));
                }
            }
            Action::TimePickerMinute(m) => {
                if let Some(Modal::TimePicker(mut tp)) = self.modal {
                    tp.minute = m.min(59);
                    self.modal = Some(Modal::TimePicker(tp));
                }
            }
            Action::TimePickerMinutesToggle => {
                if let Some(Modal::TimePicker(mut tp)) = self.modal {
                    tp.minutes_expanded = !tp.minutes_expanded;
                    self.modal = Some(Modal::TimePicker(tp));
                }
            }
            Action::TimePickerNow => {
                if let Some(Modal::TimePicker(mut tp)) = self.modal {
                    tp.hour = (self.now.minute / 60).min(23) as u8;
                    tp.minute = (self.now.minute % 60) as u8;
                    self.modal = Some(Modal::TimePicker(tp));
                }
            }
            Action::TimePickerConfirm => {
                if let Some(Modal::TimePicker(tp)) = self.modal.take() {
                    let text = format_time(tp.hour as u16 * 60 + tp.minute as u16);
                    match tp.target {
                        TimeTarget::OnceTime => {
                            self.once_editor.time_text = text;
                            self.once_error = None;
                        }
                        TimeTarget::EditorSegStart(i) => {
                            if let Some(ed) = self.editor.as_mut() {
                                if let Some(seg) = ed.draft.periods.get_mut(i) {
                                    seg.start = text;
                                    ed.dirty = true;
                                    ed.error = None;
                                }
                            }
                        }
                        TimeTarget::EditorSegEnd(i) => {
                            if let Some(ed) = self.editor.as_mut() {
                                if let Some(seg) = ed.draft.periods.get_mut(i) {
                                    seg.end = text;
                                    ed.dirty = true;
                                    ed.error = None;
                                }
                            }
                        }
                    }
                }
            }
            Action::TimePickerCancel => {
                self.modal = None;
            }
            Action::ModalCancel => {
                self.modal = None;
            }
            Action::ModalConfirm => self.confirm_modal(),
            Action::UndoTask(id) => {
                if let Some(date) = self.task_date_for_modal() {
                    let now_abs = self.now.abs_minute();
                    if let Some(task) = self.data.day_mut(date).tasks.iter_mut().find(|t| t.id == id) {
                        if task.done {
                            task.done = false;
                            task.completed_at = None;
                            let _ = now_abs;
                            self.save();
                        }
                    }
                }
            }
            Action::Noop => {}
        }
    }

    pub fn on_char(&mut self, ch: char) {
        if self.hotkey_capture {
            return;
        }
        if ch == '\u{8}' {
            self.backspace();
            return;
        }
        if ch == '\r' || ch == '\n' {
            match self.focus {
                Focus::TaskInput => self.add_task(),
                Focus::OnceTitle => self.save_once_form(),
                Focus::EditorName => self.set_focus(Focus::EditorMessage),
                _ => {}
            }
            return;
        }
        if ch.is_control() {
            return;
        }
        let accept = match self.focus {
            Focus::EditorInterval => ch.is_ascii_digit(),
            Focus::EditorSegStart(_) | Focus::EditorSegEnd(_) | Focus::OnceTime => ch.is_ascii_digit() || ch == ':' || ch == '：',
            Focus::OnceDate => ch.is_ascii_digit() || matches!(ch, '-' | '/' | '.'),
            Focus::None => false,
            _ => true,
        };
        if !accept {
            return;
        }
        let ch = if ch == '：' { ':' } else { ch };
        let replace = self.replace_next;
        let focus = self.focus;
        let mut changed = false;
        match focus {
            Focus::TaskInput => {
                if self.task_input.chars().count() < 120 {
                    self.task_input.push(ch);
                    changed = true;
                }
            }
            Focus::EditorName => {
                if let Some(ed) = self.editor.as_mut() {
                    if replace { ed.draft.name.clear(); }
                    if ed.draft.name.chars().count() < 24 {
                        ed.draft.name.push(ch);
                        ed.dirty = true;
                        ed.error = None;
                        changed = true;
                    }
                }
            }
            Focus::EditorMessage => {
                if let Some(ed) = self.editor.as_mut() {
                    if replace { ed.draft.message.clear(); }
                    if ed.draft.message.chars().count() < 80 {
                        ed.draft.message.push(ch);
                        ed.dirty = true;
                        ed.error = None;
                        changed = true;
                    }
                }
            }
            Focus::EditorInterval => {
                if let Some(ed) = self.editor.as_mut() {
                    if replace {
                        ed.draft.interval_text.clear();
                    }
                    if ed.draft.interval_text.len() < 3 {
                        ed.draft.interval_text.push(ch);
                        ed.dirty = true;
                        ed.error = None;
                        changed = true;
                    }
                }
            }
            Focus::EditorSegStart(i) | Focus::EditorSegEnd(i) => {
                if let Some(ed) = self.editor.as_mut() {
                    if let Some(seg) = ed.draft.periods.get_mut(i) {
                        let is_start = matches!(focus, Focus::EditorSegStart(_));
                        let target = if is_start { &mut seg.start } else { &mut seg.end };
                        if replace { target.clear(); }
                        if target.len() < 5 {
                            target.push(ch);
                            ed.dirty = true;
                            ed.error = None;
                            changed = true;
                        }
                    }
                }
            }
            Focus::OnceDate => {
                if replace { self.once_editor.date_text.clear(); }
                if self.once_editor.date_text.len() < 10 {
                    self.once_editor.date_text.push(ch);
                    self.once_editor.dirty = true;
                    self.once_error = None;
                    changed = true;
                }
            }
            Focus::OnceTime => {
                if replace { self.once_editor.time_text.clear(); }
                if self.once_editor.time_text.len() < 5 {
                    self.once_editor.time_text.push(ch);
                    self.once_editor.dirty = true;
                    self.once_error = None;
                    changed = true;
                }
            }
            Focus::OnceTitle => {
                if self.once_editor.title.chars().count() < 40 {
                    self.once_editor.title.push(ch);
                    self.once_editor.dirty = true;
                    self.once_error = None;
                    changed = true;
                }
            }
            Focus::OnceNote => {
                if self.once_editor.note.chars().count() < 120 {
                    self.once_editor.note.push(ch);
                    self.once_editor.dirty = true;
                    self.once_error = None;
                    changed = true;
                }
            }
            Focus::None => {}
        }
        if changed {
            if replace {
                self.replace_next = false;
            }
        }
    }

    fn backspace(&mut self) {
        let focus = self.focus;
        let replace = self.replace_next;
        match focus {
            Focus::TaskInput => {
                self.task_input.pop();
            }
            Focus::EditorName => {
                if let Some(ed) = self.editor.as_mut() {
                    if replace { ed.draft.name.clear(); } else { ed.draft.name.pop(); }
                    ed.dirty = true;
                }
            }
            Focus::EditorMessage => {
                if let Some(ed) = self.editor.as_mut() {
                    if replace { ed.draft.message.clear(); } else { ed.draft.message.pop(); }
                    ed.dirty = true;
                }
            }
            Focus::EditorInterval => {
                if let Some(ed) = self.editor.as_mut() {
                    if replace { ed.draft.interval_text.clear(); } else { ed.draft.interval_text.pop(); }
                    ed.dirty = true;
                }
            }
            Focus::EditorSegStart(i) | Focus::EditorSegEnd(i) => {
                if let Some(ed) = self.editor.as_mut() {
                    if let Some(seg) = ed.draft.periods.get_mut(i) {
                        let target = if matches!(focus, Focus::EditorSegStart(_)) { &mut seg.start } else { &mut seg.end };
                        if replace { target.clear(); } else { target.pop(); }
                        ed.dirty = true;
                    }
                }
            }
            Focus::OnceDate => {
                if replace { self.once_editor.date_text.clear(); } else { self.once_editor.date_text.pop(); }
                self.once_editor.dirty = true;
            }
            Focus::OnceTime => {
                if replace { self.once_editor.time_text.clear(); } else { self.once_editor.time_text.pop(); }
                self.once_editor.dirty = true;
            }
            Focus::OnceTitle => {
                self.once_editor.title.pop();
                self.once_editor.dirty = true;
            }
            Focus::OnceNote => {
                self.once_editor.note.pop();
                self.once_editor.dirty = true;
            }
            Focus::None => {}
        }
        self.replace_next = false;
    }

    pub fn on_escape(&mut self) {
        if self.hotkey_capture {
            self.cancel_hotkey_capture();
            self.sync_timer();
            return;
        }
        if self.modal.is_some() || self.calendar.is_some() || self.overview_menu {
            self.dismiss_or_unfocus();
        } else if let Some(ed) = self.editor.as_mut() {
            if ed.sound_menu {
                ed.sound_menu = false;
            } else if self.focus != Focus::None {
                self.focus = Focus::None;
            } else if self.page == Page::Editor {
                self.handle_action(Action::EditorBack);
            }
        } else {
            self.focus = Focus::None;
        }
        self.sync_timer();
    }

    fn remove_popup_and_resolve(&mut self, index: usize) {
        if index >= self.active_popups.len() {
            return;
        }
        let p = self.active_popups.remove(index);
        if let PopupSource::Once(id) = p.source {
            let now_abs = self.now.abs_minute();
            if let Some(o) = self.data.once_mut(id) {
                o.status = OnceStatus::Handled;
                o.settled_at = Some(now_abs);
            }
            self.notified_once.remove(&id);
            self.save();
        }
        self.sync_popup_window();
    }

    fn snooze_popup(&mut self, index: usize) {
        if index >= self.active_popups.len() {
            return;
        }
        let p = self.active_popups.remove(index);
        let due = self.now.abs_minute() + p.snooze_min as i64;
        self.snoozed.push(SnoozedEvent { due_abs: due, popup: p.clone() });
        self.toast(format!("已稍后 {} 分钟提醒", p.snooze_min));
        self.sync_popup_window();
    }

    fn popup_body(&mut self, index: usize) {
        if index >= self.active_popups.len() {
            return;
        }
        let source = self.active_popups[index].source;
        match source {
            PopupSource::Recurring(id) => self.open_preset(id),
            PopupSource::Once(id) => self.open_once_edit(id),
        }
        self.show_main();
    }

    pub fn on_popup_click(&mut self, pt: Point) {
        self.now = Now::local();
        let hit = self.popup_hits.iter().rev().find(|h| h.rect.contains(pt)).cloned();
        if let Some(hit) = hit {
            match hit.action {
                PopupAction::Primary(i) | PopupAction::Close(i) => self.remove_popup_and_resolve(i),
                PopupAction::Snooze(i) => self.snooze_popup(i),
                PopupAction::Body(i) => self.popup_body(i),
            }
            self.sync_timer();
        }
    }

    pub fn update_popup_animation(&mut self) {
        if let Some(start) = self.popup_anim_start {
            if start.elapsed() >= Duration::from_millis(290) {
                self.popup_anim_start = None;
            }
        }
    }

    fn popup_region(&self, visible: usize, w_px: i32) -> windows::Win32::Graphics::Gdi::HRGN {
        use windows::Win32::Graphics::Gdi::HRGN;
        let mut total = HRGN::default();
        for i in 0..visible {
            let top = (i as f32 * (POPUP_CARD_H + POPUP_GAP) * self.scale).round() as i32;
            let bottom = ((i as f32 * (POPUP_CARD_H + POPUP_GAP) + POPUP_CARD_H) * self.scale).round() as i32;
            let r = ((27.0 * self.scale).round() as i32).max(2);
            let piece = unsafe { CreateRoundRectRgn(-1, top, w_px + 1, bottom, r * 2, r * 2) };
            if i == 0 {
                total = piece;
            } else {
                unsafe {
                    let _ = CombineRgn(total, total, piece, RGN_OR);
                    let _ = DeleteObject(piece);
                }
            }
        }
        total
    }

    pub fn sync_popup_window(&mut self) {
        if self.popup_hwnd.0.is_null() {
            return;
        }
        let work_h = (self.work_area.bottom - self.work_area.top) as f32;
        let max_visible = ((work_h - 52.0 * self.scale) / (POPUP_CARD_H * self.scale)).floor().max(1.0) as usize;
        let visible = self.active_popups.len().min(max_visible);
        if visible == 0 {
            if self.popup_visible > 0 || self.popup_anim_start.is_some() {
                if let Some(g) = self.popup_gfx.as_mut() {
                    g.release_target();
                }
                unsafe {
                    let _ = ShowWindow(self.popup_hwnd, SW_HIDE);
                }
            }
            self.popup_visible = 0;
            self.popup_anim_start = None;
            return;
        }
        let w_px = (POPUP_WIDTH * self.scale).round() as i32;
        let h_design = visible as f32 * POPUP_CARD_H + (visible.saturating_sub(1)) as f32 * POPUP_GAP;
        let h_px = (h_design * self.scale).round() as i32;
        let target_x = self.work_area.right - w_px - (22.0 * self.scale).round() as i32;
        let target_y = self.work_area.bottom - h_px - (22.0 * self.scale).round() as i32;
        let changed = self.popup_visible != visible
            || self.popup_target_x != target_x
            || self.popup_target_y != target_y;
        if changed {
            let region = self.popup_region(visible, w_px);
            let region_result = unsafe { SetWindowRgn(self.popup_hwnd, region, true) };
            if region_result == 0 {
                unsafe {
                    let _ = DeleteObject(region);
                }
            }
            if self.popup_visible == 0 {
                self.popup_anim_start = if self.data.settings.animations { Some(Instant::now()) } else { None };
            }
            self.popup_visible = visible;
            self.popup_target_x = target_x;
            self.popup_target_y = target_y;
        }
        let mut offset = 0.0f32;
        if let Some(start) = self.popup_anim_start {
            let t = (start.elapsed().as_secs_f32() / 0.27).clamp(0.0, 1.0);
            // easeOutBack gives the gentle iOS-like settle at the end.
            let c1 = 1.35f32;
            let c3 = c1 + 1.0;
            let p = t - 1.0;
            let eased = 1.0 + c3 * p * p * p + c1 * p * p;
            offset = (1.0 - eased) * 32.0 * self.scale;
        }
        unsafe {
            let _ = SetWindowPos(
                self.popup_hwnd,
                HWND_TOPMOST,
                target_x + offset.round() as i32,
                target_y,
                w_px,
                h_px,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            let _ = InvalidateRect(self.popup_hwnd, None, false);
        }
    }

    pub fn sync_autostart(&mut self) {
        if self.data.settings.autostart {
            let _ = crate::platform::set_autostart(true);
        }
    }

    pub fn add_demo_popups(&mut self) {
        if let Some(p) = self.data.presets.first().cloned() {
            let next = next_occurrence(&p, self.now);
            let popup = Popup {
                source: PopupSource::Recurring(p.id),
                title: p.name.clone(),
                message: p.message.clone(),
                kicker: "周期提醒".into(),
                meta: format!("{} · 每 {} 分钟", weekday_summary(&p.weekdays), p.interval_min),
                sub: next.map(|n| format!("下一次 {}{}", if n.date == self.now.date { String::new() } else { format!("{} ", n.date.weekday_short()) }, format_time(n.minute))).unwrap_or_default(),
                time: format_time(self.now.minute),
                tone: p.tone,
                icon: p.icon,
                snooze_min: 10,
                late: false,
            };
            self.active_popups.push(popup);
        }
        if let Some(o) = self.data.upcoming_once().first().cloned() {
            let popup = Popup {
                source: PopupSource::Once(o.id),
                title: o.title.clone(),
                message: if o.note.trim().is_empty() { "到时间了，记得处理这件事。".into() } else { o.note.clone() },
                kicker: "一次性提醒".into(),
                meta: "只提醒这一次".into(),
                sub: "提前打开页面，准备好需要的东西。".into(),
                time: format_time(self.now.minute),
                tone: 0,
                icon: IconKind::Ticket,
                snooze_min: 5,
                late: false,
            };
            self.active_popups.push(popup);
        }
        self.sync_popup_window();
    }
}

pub const POPUP_WIDTH: f32 = 425.0;
pub const POPUP_CARD_H: f32 = 208.0;
pub const POPUP_GAP: f32 = 13.0;

fn effective_dark(settings: &Settings) -> bool {
    match settings.theme {
        ThemeMode::Light => false,
        ThemeMode::Dark => true,
        ThemeMode::System => crate::platform::system_prefers_dark(),
    }
}
