//! Global show/hide hotkey parsing and capture helpers.
//!
//! The persisted form is a human-readable string such as `Ctrl+Alt+E`.
//! `parse` converts it to the Win32 modifier flags + virtual key used by
//! RegisterHotKey; `capture_label` is used while the settings button is
//! recording a new combination.

use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN,
    VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};

pub const DEFAULT_SPEC: &str = "Ctrl+Alt+E";

fn key_name(vk: u32) -> Option<String> {
    if (0x41..=0x5A).contains(&vk) {
        return Some((vk as u8 as char).to_string());
    }
    if (0x30..=0x39).contains(&vk) {
        return Some((vk as u8 as char).to_string());
    }
    if (0x70..=0x87).contains(&vk) {
        return Some(format!("F{}", vk - 0x6F));
    }
    let name = match vk {
        0x20 => "SPACE",
        0x09 => "TAB",
        0x0D => "ENTER",
        0x1B => "ESC",
        0x24 => "HOME",
        0x23 => "END",
        0x21 => "PGUP",
        0x22 => "PGDN",
        0x2D => "INSERT",
        0x2E => "DELETE",
        0x25 => "LEFT",
        0x26 => "UP",
        0x27 => "RIGHT",
        0x28 => "DOWN",
        _ => return None,
    };
    Some(name.to_string())
}

fn key_vk(name: &str) -> Option<u32> {
    let upper = name.to_ascii_uppercase();
    if upper.len() == 1 {
        let c = upper.as_bytes()[0];
        if c.is_ascii_alphanumeric() {
            return Some(c as u32);
        }
    }
    if let Some(n) = upper.strip_prefix('F') {
        if let Ok(num) = n.parse::<u32>() {
            if (1..=24).contains(&num) {
                return Some(0x6F + num);
            }
        }
    }
    Some(match upper.as_str() {
        "SPACE" => 0x20,
        "TAB" => 0x09,
        "ENTER" => 0x0D,
        "ESC" => 0x1B,
        "HOME" => 0x24,
        "END" => 0x23,
        "PGUP" => 0x21,
        "PGDN" => 0x22,
        "INSERT" => 0x2D,
        "DELETE" => 0x2E,
        "LEFT" => 0x25,
        "UP" => 0x26,
        "RIGHT" => 0x27,
        "DOWN" => 0x28,
        _ => return None,
    })
}

pub fn parse(spec: &str) -> Option<(HOT_KEY_MODIFIERS, u32)> {
    let parts: Vec<&str> = spec.split('+').map(str::trim).filter(|p| !p.is_empty()).collect();
    if parts.len() < 2 {
        return None;
    }
    let vk = key_vk(parts.last()?)?;
    let mut mods = HOT_KEY_MODIFIERS(0);
    for part in &parts[..parts.len() - 1] {
        match part.to_ascii_uppercase().as_str() {
            "CTRL" | "CONTROL" => mods.0 |= MOD_CONTROL.0,
            "ALT" => mods.0 |= MOD_ALT.0,
            "SHIFT" => mods.0 |= MOD_SHIFT.0,
            "WIN" | "WINDOWS" | "META" | "SUPER" => mods.0 |= MOD_WIN.0,
            _ => return None,
        }
    }
    if mods.0 == 0 {
        return None;
    }
    Some((mods, vk))
}

pub fn label(mods: HOT_KEY_MODIFIERS, vk: u32) -> Option<String> {
    let key = key_name(vk)?;
    let mut parts = Vec::new();
    if mods.0 & MOD_CONTROL.0 != 0 {
        parts.push("Ctrl".to_string());
    }
    if mods.0 & MOD_ALT.0 != 0 {
        parts.push("Alt".to_string());
    }
    if mods.0 & MOD_SHIFT.0 != 0 {
        parts.push("Shift".to_string());
    }
    if mods.0 & MOD_WIN.0 != 0 {
        parts.push("Win".to_string());
    }
    if parts.is_empty() {
        return None;
    }
    parts.push(key);
    Some(parts.join("+"))
}

/// Read the modifier state during WM_KEYDOWN / WM_SYSKEYDOWN while capturing.
pub fn capture_label(vk: u32) -> Option<String> {
    // Ignore the modifier keys themselves (zero-argument key_name below
    // returns None for them).
    let held = |k: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY| unsafe {
        (GetKeyState(k.0 as i32) as u16 & 0x8000) != 0
    };
    let mut mods = HOT_KEY_MODIFIERS(0);
    if held(VK_CONTROL) {
        mods.0 |= MOD_CONTROL.0;
    }
    if held(VK_MENU) {
        mods.0 |= MOD_ALT.0;
    }
    if held(VK_SHIFT) {
        mods.0 |= MOD_SHIFT.0;
    }
    if held(VK_LWIN) || held(VK_RWIN) {
        mods.0 |= MOD_WIN.0;
    }
    label(mods, vk)
}

pub fn register_flags(mods: HOT_KEY_MODIFIERS) -> HOT_KEY_MODIFIERS {
    HOT_KEY_MODIFIERS(mods.0 | MOD_NOREPEAT.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_hotkey_roundtrips() {
        let (mods, vk) = parse(DEFAULT_SPEC).expect("default parses");
        assert_eq!(label(mods, vk).as_deref(), Some(DEFAULT_SPEC));
        assert!(mods.0 & MOD_CONTROL.0 != 0);
        assert!(mods.0 & MOD_ALT.0 != 0);
    }

    #[test]
    fn combos_and_function_keys_parse() {
        assert_eq!(key_vk("F12"), Some(0x7B));
        assert_eq!(key_name(0x7B).as_deref(), Some("F12"));
        assert!(parse("Ctrl+Shift+Space").is_some());
        assert!(parse("Super+X").is_some());
        assert!(parse("E").is_none());
        assert!(parse("Ctrl+Bogus").is_none());
        assert!(parse("Ctrl+Alt+E").is_some());
    }
}
