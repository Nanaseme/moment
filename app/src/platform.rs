//! Small Win32 platform helpers (theme detection and the optional autostart entry).

use crate::storage::exe_path;
use std::ffi::c_void;
use windows::core::w;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey};
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegGetValueW, RegOpenKeyExW, RegSetValueExW,
    HKEY, HKEY_CURRENT_USER, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ, RRF_RT_REG_DWORD,
};

pub fn system_prefers_dark() -> bool {
    let mut value: u32 = 1;
    let mut size: u32 = std::mem::size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut value as *mut u32 as *mut c_void),
            Some(&mut size),
        )
    };
    status.0 == 0 && value == 0
}

const RUN_KEY: windows::core::PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const APP_NAME: windows::core::PCWSTR = w!("Moment");
pub const HOTKEY_ID: i32 = 1;

pub fn register_hotkey(hwnd: HWND, spec: &str) -> Result<(), String> {
    let (mods, vk) = crate::hotkey::parse(spec)
        .ok_or_else(|| "快捷键格式无效（需要至少一个修饰键 Ctrl/Alt/Shift/Win 加一个按键）".to_string())?;
    unsafe { RegisterHotKey(hwnd, HOTKEY_ID, crate::hotkey::register_flags(mods), vk) }
        .map_err(|e| format!("快捷键被其他程序占用或系统不允许（{e}）"))
}

pub fn unregister_hotkey(hwnd: HWND) {
    unsafe {
        let _ = UnregisterHotKey(hwnd, HOTKEY_ID);
    }
}

/// Replace the currently bound hotkey. On failure, restore the old binding so
/// the user never silently loses their show/hide shortcut.
pub fn change_hotkey(hwnd: HWND, old: &str, new: &str) -> Result<(), String> {
    unregister_hotkey(hwnd);
    match register_hotkey(hwnd, new) {
        Ok(()) => Ok(()),
        Err(e) => {
            let _ = register_hotkey(hwnd, old);
            Err(e)
        }
    }
}

pub fn set_autostart(enabled: bool) -> Result<(), String> {
    unsafe {
        let mut key = HKEY::default();
        let mut status = RegOpenKeyExW(HKEY_CURRENT_USER, RUN_KEY, 0, KEY_WRITE, &mut key);
        if status.0 != 0 {
            // The Run key is present on every normal Windows profile; create it
            // defensively if a restrictive profile removed it.
            status = RegCreateKeyExW(
                HKEY_CURRENT_USER,
                RUN_KEY,
                0,
                windows::core::PCWSTR::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_WRITE,
                None,
                &mut key,
                None,
            );
        }
        if status.0 != 0 {
            return Err(format!("打开启动项失败 ({})", status.0));
        }
        let result = if enabled {
            let exe = exe_path();
            let command = format!("\"{}\" --hidden", exe.display());
            let wide: Vec<u16> = command.encode_utf16().chain(std::iter::once(0)).collect();
            let bytes = std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * 2);
            let status = RegSetValueExW(key, APP_NAME, 0, REG_SZ, Some(bytes));
            if status.0 == 0 {
                Ok(())
            } else {
                Err(format!("写入启动项失败 ({})", status.0))
            }
        } else {
            let status = RegDeleteValueW(key, APP_NAME);
            // ERROR_FILE_NOT_FOUND (2) simply means it was already disabled.
            if status.0 == 0 || status.0 == 2 {
                Ok(())
            } else {
                Err(format!("删除启动项失败 ({})", status.0))
            }
        };
        let _ = RegCloseKey(key);
        result
    }
}
