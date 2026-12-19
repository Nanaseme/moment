#![windows_subsystem = "windows"]

mod app;
mod appicon;
mod gfx;
mod hotkey;
mod model;
mod platform;
mod sound;
mod storage;
mod theme;
mod ui;

use app::{Action, App, Point};
use gfx::Gfx;
use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicU32, Ordering};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{
    GetLastError, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM, ERROR_ALREADY_EXISTS,
};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
};
use windows::Win32::Graphics::Gdi::{BeginPaint, EndPaint, InvalidateRect, ScreenToClient, UpdateWindow, PAINTSTRUCT};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::ProcessStatus::EmptyWorkingSet;
use windows::Win32::System::Threading::{CreateMutexW, GetCurrentProcess};
use windows::Win32::UI::HiDpi::GetDpiForSystem;
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIM_ADD, NIM_DELETE,
    NIM_MODIFY, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
    DestroyWindow, DispatchMessageW, FindWindowW, GetClientRect, GetCursorPos,
    GetMessageW, GetWindowLongPtrW, KillTimer, LoadCursorW, LoadIconW, MessageBoxW,
    PostMessageW, PostQuitMessage, RegisterClassW, RegisterWindowMessageW, SendMessageW,
    SetForegroundWindow, SetProcessDPIAware,
    SetTimer, SetWindowLongPtrW, ShowWindow, SystemParametersInfoW, TrackPopupMenu, TranslateMessage,
    CS_DBLCLKS, GWLP_USERDATA, HTCAPTION, HTCLIENT, HWND_TOPMOST, IDC_ARROW,
    IDI_APPLICATION, MB_ICONERROR, MB_OK, MF_SEPARATOR, MF_STRING, MSG, SPI_GETWORKAREA,
    SW_SHOW, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, TPM_BOTTOMALIGN,
    TPM_LEFTALIGN, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_APP, WM_CHAR, WM_CLOSE, WM_DESTROY,
    WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEWHEEL, WM_NCHITTEST, WM_NULL,
    ICON_BIG, ICON_SMALL, WM_PAINT, WM_SETICON, WM_SETTINGCHANGE, WM_SIZE, WM_TIMER, WNDCLASSW,
    IsIconic, IsWindowVisible, WM_CAPTURECHANGED, WM_HOTKEY, WM_MOUSEMOVE, WM_SYSKEYDOWN, WS_EX_APPWINDOW,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_MINIMIZEBOX, WS_POPUP, WS_SYSMENU,
};

const MAIN_CLASS: PCWSTR = w!("MomentMainClass");
const POPUP_CLASS: PCWSTR = w!("MomentPopupClass");
const TRAY_CALLBACK: u32 = WM_APP + 1;
static TASKBAR_CREATED_MSG: AtomicU32 = AtomicU32::new(0);
const TIMER_ID: usize = 1;

pub fn debug_log(msg: &str) {
    if std::env::var_os("MOMENT_DEBUG_LOG").is_none() {
        return;
    }
    use std::io::Write;
    let path = storage::exe_directory().join("moment-debug.log");
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{}", msg);
    }
}

fn app_ptr(hwnd: HWND) -> Option<*mut App> {
    let p = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut App;
    (!p.is_null()).then_some(p)
}

fn client_design_point(app: &App, lparam: LPARAM) -> Point {
    let x = (lparam.0 as isize & 0xffff) as i16 as f32;
    let y = ((lparam.0 as isize >> 16) & 0xffff) as i16 as f32;
    Point { x: x / app.scale, y: y / app.scale }
}

fn paint_main(hwnd: HWND, app: &mut App) {
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let _hdc = BeginPaint(hwnd, &mut ps);
        if app.gfx.is_none() {
            match Gfx::new(app.scale) {
                Ok(g) => app.gfx = Some(g),
                Err(e) => {
                    debug_log(&format!("Gfx::new error: {e}"));
                    let _ = MessageBoxW(hwnd, &windows::core::HSTRING::from(e), w!("此刻"), MB_OK | MB_ICONERROR);
                    let _ = EndPaint(hwnd, &ps);
                    return;
                }
            }
        }
        if let Some(mut g) = app.gfx.take() {
            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);
            let wpx = (rc.right - rc.left).max(1) as u32;
            let hpx = (rc.bottom - rc.top).max(1) as u32;
            let began = g.begin_frame(ps.hdc, wpx, hpx, app.palette.main_bg);
            debug_log(&format!("begin_frame({wpx}x{hpx}, scale={}) = {began}", app.scale));
            if began {
                let hits = ui::draw_main(app, &g);
                app.hits = hits;
                let ended = g.end_frame();
                debug_log(&format!("end_frame = {ended}"));
            }
            app.gfx = Some(g);
        }
        let _ = EndPaint(hwnd, &ps);
    }
}

fn paint_popup(hwnd: HWND, app: &mut App) {
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let _hdc = BeginPaint(hwnd, &mut ps);
        if app.popup_gfx.is_none() {
            match Gfx::new(app.scale) {
                Ok(g) => app.popup_gfx = Some(g),
                Err(_) => {
                    let _ = EndPaint(hwnd, &ps);
                    return;
                }
            }
        }
        if let Some(mut g) = app.popup_gfx.take() {
            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);
            let wpx = (rc.right - rc.left).max(1) as u32;
            let hpx = (rc.bottom - rc.top).max(1) as u32;
            if g.begin_frame(ps.hdc, wpx, hpx, app.palette.surface) {
                let hits = ui::draw_popup(app, &g);
                app.popup_hits = hits;
                g.end_frame();
            }
            app.popup_gfx = Some(g);
        }
        let _ = EndPaint(hwnd, &ps);
    }
}

fn show_tray_menu(hwnd: HWND) {
    unsafe {
        let Ok(menu) = CreatePopupMenu() else { return };
        let _ = AppendMenuW(menu, MF_STRING, 1, w!("打开此刻"));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(menu, MF_STRING, 2, w!("退出此刻"));
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let ret = TrackPopupMenu(menu, TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_BOTTOMALIGN | TPM_LEFTALIGN, pt.x, pt.y, 0, hwnd, None);
        let _ = PostMessageW(hwnd, WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
        match ret.0 as usize {
            1 => {
                if let Some(p) = app_ptr(hwnd) {
                    let app = &mut *p;
                    app.show_main();
                }
            }
            2 => {
                let _ = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
            }
            _ => {}
        }
    }
}

fn tray_data(app: &App) -> NOTIFYICONDATAW {
    let mut nid = NOTIFYICONDATAW::default();
    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = app.hwnd;
    nid.uID = 1;
    nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.uCallbackMessage = TRAY_CALLBACK;
    nid.hIcon = app.hicon.unwrap_or_default();
    let tip: Vec<u16> = "此刻 — 提醒与每日清单".encode_utf16().collect();
    for (i, ch) in tip.into_iter().take(127).enumerate() {
        nid.szTip[i] = ch;
    }
    nid
}

fn add_tray_icon(app: &mut App) {
    let mut nid = tray_data(app);
    nid.uCallbackMessage = TRAY_CALLBACK;
    unsafe {
        if Shell_NotifyIconW(NIM_ADD, &nid).as_bool() {
            app.tray_added = true;
        }
    }
}

fn remove_tray_icon(app: &mut App) {
    if !app.tray_added {
        return;
    }
    let mut nid = NOTIFYICONDATAW::default();
    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = app.hwnd;
    nid.uID = 1;
    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
    }
    app.tray_added = false;
}

/// Friendly first-run pointer: Windows 11 puts new tray icons in the hidden
/// overflow by default, so tell the user where the clock tile went.
pub(crate) fn tray_balloon(app: &App, title: &str, body: &str) -> bool {
    if !app.tray_added {
        return false;
    }
    let mut nid = NOTIFYICONDATAW::default();
    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = app.hwnd;
    nid.uID = 1;
    nid.uFlags = NIF_INFO;
    nid.dwInfoFlags = NIIF_INFO;
    for (i, ch) in title.encode_utf16().take(63).enumerate() {
        nid.szInfoTitle[i] = ch;
    }
    for (i, ch) in body.encode_utf16().take(255).enumerate() {
        nid.szInfo[i] = ch;
    }
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &nid).as_bool() }
}

fn handle_hotkey_capture(app: &mut App, vk: usize) {
    if vk == 0x1B {
        app.cancel_hotkey_capture();
        return;
    }
    if let Some(label) = crate::hotkey::capture_label(vk as u32) {
        app.apply_hotkey_label(label);
    }
}

unsafe extern "system" fn main_wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT => {
            if let Some(p) = app_ptr(hwnd) {
                paint_main(hwnd, &mut *p);
            } else {
                let mut ps = PAINTSTRUCT::default();
                let _ = BeginPaint(hwnd, &mut ps);
                let _ = EndPaint(hwnd, &ps);
            }
            LRESULT(0)
        }
        WM_SIZE => {
            if let Some(p) = app_ptr(hwnd) {
                let app = &mut *p;
                if let Some(g) = app.gfx.as_mut() {
                    g.release_target();
                }
                let _ = InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            if let Some(p) = app_ptr(hwnd) {
                let app = &mut *p;
                app.popup_pressed = None;
                app.now = model::Now::local();
                let pt = client_design_point(app, lparam);
                app.on_click(pt);
                if app.volume_dragging {
                    unsafe { SetCapture(hwnd); }
                }
                app.idle_trimmed = false;
                let _ = InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            if let Some(p) = app_ptr(hwnd) {
                let app = &mut *p;
                if app.volume_dragging {
                    let pt = client_design_point(app, lparam);
                    let v = ui::settings_volume_from_x(app, pt.x);
                    if v != app.data.settings.volume {
                        app.data.settings.volume = v;
                        app.idle_trimmed = false;
                        let _ = InvalidateRect(hwnd, None, false);
                    }
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if let Some(p) = app_ptr(hwnd) {
                let app = &mut *p;
                if app.volume_dragging {
                    app.volume_dragging = false;
                    unsafe { let _ = ReleaseCapture(); }
                    app.save();
                    app.sync_timer();
                }
            }
            LRESULT(0)
        }
        WM_CAPTURECHANGED => {
            if let Some(p) = app_ptr(hwnd) {
                let app = &mut *p;
                app.volume_dragging = false;
            }
            LRESULT(0)
        }
        WM_HOTKEY => {
            if wparam.0 as i32 == crate::platform::HOTKEY_ID {
                if let Some(p) = app_ptr(hwnd) {
                    let app = &mut *p;
                    if IsWindowVisible(hwnd).as_bool() && !IsIconic(hwnd).as_bool() {
                        app.hide_to_tray();
                    } else {
                        app.show_main();
                    }
                    app.idle_trimmed = false;
                    let _ = InvalidateRect(hwnd, None, false);
                }
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            if let Some(p) = app_ptr(hwnd) {
                let app = &mut *p;
                let mut pt = POINT { x: (lparam.0 as isize & 0xffff) as i16 as i32, y: ((lparam.0 as isize >> 16) & 0xffff) as i16 as i32 };
                let _ = ScreenToClient(hwnd, &mut pt);
                let d = Point { x: pt.x as f32 / app.scale, y: pt.y as f32 / app.scale };
                let delta = ((wparam.0 >> 16) & 0xffff) as i16 as i32;
                let changed = match app.page {
                    app::Page::Today => ui::today_wheel_at(app, delta, d),
                    app::Page::Presets => ui::presets_wheel_at(app, delta, d),
                    app::Page::Once => ui::once_wheel_at(app, delta, d),
                    _ => false,
                };
                if changed {
                    app.idle_trimmed = false;
                    let _ = InvalidateRect(hwnd, None, false);
                }
            }
            LRESULT(0)
        }
        WM_CHAR => {
            if let Some(p) = app_ptr(hwnd) {
                let app = &mut *p;
                if let Some(ch) = char::from_u32(wparam.0 as u32) {
                    app.on_char(ch);
                    app.idle_trimmed = false;
                    let _ = InvalidateRect(hwnd, None, false);
                }
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            if let Some(p) = app_ptr(hwnd) {
                let app = &mut *p;
                if app.hotkey_capture {
                    handle_hotkey_capture(app, wparam.0);
                    app.idle_trimmed = false;
                    let _ = InvalidateRect(hwnd, None, false);
                    return LRESULT(0);
                }
                if wparam.0 == 0x1B {
                    app.on_escape();
                    app.idle_trimmed = false;
                    let _ = InvalidateRect(hwnd, None, false);
                }
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_SYSKEYDOWN => {
            if let Some(p) = app_ptr(hwnd) {
                let app = &mut *p;
                if app.hotkey_capture {
                    handle_hotkey_capture(app, wparam.0);
                    app.idle_trimmed = false;
                    let _ = InvalidateRect(hwnd, None, false);
                    return LRESULT(0);
                }
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_TIMER => {
            if wparam.0 == TIMER_ID {
                if let Some(p) = app_ptr(hwnd) {
                    let app = &mut *p;
                    if !app.tray_added {
                        add_tray_icon(app);
                    }
                    let before_minute = app.now.abs_minute();
                    let before_pop_len = app.active_popups.len();
                    let before_visible = app.popup_visible;
                    let before_anim = app.page_anim_start.is_some()
                        || app.popup_anim_start.is_some()
                        || app.toast.is_some();
                    app.on_timer();
                    let after_anim = app.page_anim_start.is_some()
                        || app.popup_anim_start.is_some()
                        || app.toast.is_some();
                    let changed = app.now.abs_minute() != before_minute
                        || before_pop_len != app.active_popups.len()
                        || before_visible != app.popup_visible
                        || before_anim
                        || after_anim;
                    if changed {
                        app.idle_trimmed = false;
                        let _ = InvalidateRect(hwnd, None, false);
                        if app.popup_visible > 0 {
                            let _ = InvalidateRect(app.popup_hwnd, None, false);
                        }
                    } else if !app.idle_trimmed {
                        // Direct2D and DirectWrite keep sizeable caches after a frame. Returning
                        // those clean pages to the OS while idle keeps the tray footprint tiny;
                        // the next interaction simply faults them back in.
                        unsafe {
                            let _ = EmptyWorkingSet(GetCurrentProcess());
                        }
                        app.idle_trimmed = true;
                    }
                }
            }
            LRESULT(0)
        }
        WM_NCHITTEST => {
            if let Some(p) = app_ptr(hwnd) {
                let app = &*p;
                let mut pt = POINT { x: (lparam.0 as isize & 0xffff) as i16 as i32, y: ((lparam.0 as isize >> 16) & 0xffff) as i16 as i32 };
                let _ = ScreenToClient(hwnd, &mut pt);
                let x = pt.x as f32 / app.scale;
                let y = pt.y as f32 / app.scale;
                let controls_left = 1528.0 - 20.0 - 35.0 - 7.0 - 35.0 - 4.0;
                if y >= 0.0 && y < 50.0 && !(x >= controls_left && y >= 14.0) {
                    return LRESULT(HTCAPTION as isize);
                }
                if y >= 0.0 && y < 82.0 && x >= 0.0 && x < 236.0 {
                    return LRESULT(HTCAPTION as isize);
                }
            }
            LRESULT(HTCLIENT as isize)
        }
        WM_SETTINGCHANGE => {
            if let Some(p) = app_ptr(hwnd) {
                let app = &mut *p;
                app.rebuild_palette();
                let _ = InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            if let Some(p) = app_ptr(hwnd) {
                let app = &mut *p;
                let _ = KillTimer(hwnd, TIMER_ID);
                crate::platform::unregister_hotkey(hwnd);
                remove_tray_icon(app);
                app.sound.stop();
                if !app.popup_hwnd.0.is_null() {
                    let _ = DestroyWindow(app.popup_hwnd);
                }
            }
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => {
            if msg != 0 && msg == TASKBAR_CREATED_MSG.load(Ordering::Relaxed) {
                if let Some(p) = app_ptr(hwnd) {
                    let app = &mut *p;
                    app.tray_added = false;
                    add_tray_icon(app);
                }
                return LRESULT(0);
            }
            if msg == TRAY_CALLBACK {
                let event = (lparam.0 as u32) & 0xffff;
                if event == WM_LBUTTONUP || event == 0x0203 {
                    if let Some(p) = app_ptr(hwnd) {
                        let app = &mut *p;
                        app.show_main();
                        let _ = InvalidateRect(hwnd, None, false);
                    }
                } else if event == 0x0205 || event == 0x0204 {
                    show_tray_menu(hwnd);
                }
                return LRESULT(0);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
    }
}

unsafe extern "system" fn popup_wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT => {
            if let Some(p) = app_ptr(hwnd) {
                paint_popup(hwnd, &mut *p);
            } else {
                let mut ps = PAINTSTRUCT::default();
                let _ = BeginPaint(hwnd, &mut ps);
                let _ = EndPaint(hwnd, &ps);
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if let Some(p) = app_ptr(hwnd) {
                let app = &mut *p;
                let pt = client_design_point(app, lparam);
                app.on_popup_click(pt);
                app.idle_trimmed = false;
                let _ = InvalidateRect(hwnd, None, false);
                let _ = InvalidateRect(app.hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => LRESULT(0),
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn message_box_error(text: &str) {
    unsafe {
        let _ = MessageBoxW(None, &windows::core::HSTRING::from(text), w!("此刻"), MB_OK | MB_ICONERROR);
    }
}

fn work_area() -> RECT {
    let mut wa = RECT::default();
    unsafe {
        let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut wa as *mut RECT as *mut c_void), windows::Win32::UI::WindowsAndMessaging::SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0));
    }
    if wa.right <= wa.left || wa.bottom <= wa.top {
        wa = RECT { left: 0, top: 0, right: 1920, bottom: 1040 };
    }
    wa
}

fn main() {
    unsafe {
        let _ = SetProcessDPIAware();
    }
    let args: Vec<String> = std::env::args().collect();
    let hidden = args.iter().any(|a| a == "--hidden");
    let demo_popup = args.iter().any(|a| a == "--demo-popup");
    let page_arg = args.iter().find_map(|a| a.strip_prefix("--page=").map(|s| s.to_string()));

    let store = match storage::Store::beside_exe() {
        Ok(s) => s,
        Err(e) => {
            message_box_error(&e);
            return;
        }
    };
    let (data, notice) = match store.load_or_init() {
        Ok(x) => x,
        Err(e) => {
            message_box_error(&e);
            return;
        }
    };

    unsafe {
        let Ok(mutex) = CreateMutexW(None, true, w!("Local\\MomentReminderSingleInstance")) else { return };
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if let Ok(existing) = FindWindowW(MAIN_CLASS, PCWSTR::null()) {
                let _ = ShowWindow(existing, SW_SHOW);
                let _ = SetForegroundWindow(existing);
            }
            return;
        }
        std::mem::forget(mutex);

        let hmodule = match GetModuleHandleW(None) {
            Ok(h) => h,
            Err(e) => {
                message_box_error(&format!("无法取得程序模块：{e}"));
                return;
            }
        };
        let hinstance = HINSTANCE(hmodule.0);
        let hicon = appicon::create_app_icon().or_else(|| LoadIconW(None, IDI_APPLICATION).ok());
        let hcursor = LoadCursorW(None, IDC_ARROW).unwrap_or_default();
        let wc = WNDCLASSW {
            style: CS_DBLCLKS,
            lpfnWndProc: Some(main_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: hicon.unwrap_or_default(),
            hCursor: hcursor,
            hbrBackground: windows::Win32::Graphics::Gdi::HBRUSH::default(),
            lpszMenuName: PCWSTR::null(),
            lpszClassName: MAIN_CLASS,
        };
        if RegisterClassW(&wc) == 0 {
            message_box_error("无法注册主窗口类。");
            return;
        }
        let popup_wc = WNDCLASSW { lpfnWndProc: Some(popup_wnd_proc), lpszClassName: POPUP_CLASS, ..wc.clone() };
        if RegisterClassW(&popup_wc) == 0 {
            message_box_error("无法注册提醒弹窗类。");
            return;
        }
        let wa = work_area();
        let dpi = GetDpiForSystem().max(96) as f32;
        let mut scale = (dpi / 96.0).min(1.6);
        let fit_w = (wa.right - wa.left) as f32 - 36.0;
        let fit_h = (wa.bottom - wa.top) as f32 - 36.0;
        scale = scale.min(fit_w / 1528.0).min(fit_h / 930.0).max(0.55);
        let win_w = (1528.0 * scale).round() as i32;
        let win_h = (930.0 * scale).round() as i32;
        let win_x = wa.left + ((wa.right - wa.left) - win_w) / 2;
        let win_y = wa.top + ((wa.bottom - wa.top) - win_h) / 2;
        // WS_EX_APPWINDOW gives the open window a real taskbar button / Task
        // Manager "Apps" entry; hiding it via — still removes it from the bar.
        let main_hwnd = match CreateWindowExW(
            WS_EX_APPWINDOW,
            MAIN_CLASS,
            w!("此刻"),
            WS_POPUP | WS_MINIMIZEBOX | WS_SYSMENU,
            win_x,
            win_y,
            win_w,
            win_h,
            None,
            None,
            hinstance,
            None,
        ) {
            Ok(h) => h,
            Err(e) => {
                message_box_error(&format!("无法创建主窗口：{e}"));
                return;
            }
        };
        if let Some(ic) = hicon {
            let _ = SendMessageW(main_hwnd, WM_SETICON, WPARAM(ICON_BIG as usize), LPARAM(ic.0 as isize));
            let _ = SendMessageW(main_hwnd, WM_SETICON, WPARAM(ICON_SMALL as usize), LPARAM(ic.0 as isize));
        }
        let corner = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(main_hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &corner as *const _ as *const c_void, size_of::<u32>() as u32);
        let popup_hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            POPUP_CLASS,
            w!("此刻 · 提醒"),
            WS_POPUP,
            0,
            0,
            10,
            10,
            None,
            None,
            hinstance,
            None,
        )
        .unwrap_or_default();
        let hotkey_spec = data.settings.hotkey.clone();
        let hotkey_registered = crate::platform::register_hotkey(main_hwnd, &hotkey_spec).is_ok();

        let mut app = Box::new(App::new(data, store, main_hwnd, popup_hwnd, hinstance, hicon, scale, wa, notice));
        let app_ptr = app.as_mut() as *mut App;
        SetWindowLongPtrW(main_hwnd, GWLP_USERDATA, app_ptr as isize);
        if !popup_hwnd.0.is_null() {
            SetWindowLongPtrW(popup_hwnd, GWLP_USERDATA, app_ptr as isize);
        }
        if let Some(n) = app.startup_notice.take() {
            app.toast(n);
        }
        if !hotkey_registered {
            app.toast(format!("快捷键 {} 注册失败，可能被其他程序占用；可在设置中修改", hotkey_spec));
        }
        app.sync_autostart();
        add_tray_icon(&mut app);
        TASKBAR_CREATED_MSG.store(RegisterWindowMessageW(w!("TaskbarCreated")), Ordering::Relaxed);
        app.started_hidden = hidden;
        // Optional developer switches help test individual screens without changing the shipped UI.
        match page_arg.as_deref() {
            Some("overview") => { app.page = app::Page::Overview; }
            Some("presets") => { app.page = app::Page::Presets; }
            Some("once") => { app.page = app::Page::Once; }
            Some("settings") => { app.page = app::Page::Settings; }
            Some("editor") => { app.open_preset(app.data.presets.first().map(|p| p.id).unwrap_or(0)); }
            Some("new-preset") => { app.start_new_preset(app::Page::Presets); }
            _ => {}
        }
        if demo_popup {
            app.add_demo_popups();
        }
        if !hidden {
            let _ = ShowWindow(main_hwnd, SW_SHOW);
            let _ = SetForegroundWindow(main_hwnd);
            let _ = UpdateWindow(main_hwnd);
        }
        if hidden && app.tray_added {
            let _ = tray_balloon(
                &app,
                "此刻已在后台运行",
                "提醒会按时弹出。点击任务栏右下角的 ^，可在隐藏图标中找到此刻。",
            );
            app.tray_hint_shown = true;
        }
        let _ = SetTimer(main_hwnd, TIMER_ID, 500, None);
        // First scheduler pass (also catches a reminder due in the current minute).
        app.on_timer();
        let _ = InvalidateRect(main_hwnd, None, false);

        let mut msg = MSG::default();
        loop {
            let ret = GetMessageW(&mut msg, None, 0, 0);
            if ret.0 <= 0 {
                break;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        drop(app);
    }
}
