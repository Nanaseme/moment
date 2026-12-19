//! Runtime-generated 64 px app icon: the warm rounded tile and alarm-clock
//! mark from the sidebar, in a form usable by the window/taskbar and the tray.
//! Keeping it generated means no resource compiler is needed for the build.

use std::ffi::c_void;
use std::mem::size_of;
use windows::Win32::Foundation::BOOL;
use windows::Win32::Graphics::Gdi::{
    CreateBitmap, CreateDIBSection, DeleteObject, GetDC, ReleaseDC, BITMAPINFO, BITMAPINFOHEADER,
    BI_RGB, DIB_RGB_COLORS,
};
use windows::Win32::UI::WindowsAndMessaging::{CreateIconIndirect, ICONINFO, HICON};

const N: usize = 64;

fn inside_round(x: f32, y: f32, cx: f32, cy: f32, half: f32, r: f32) -> bool {
    let dx = (x - cx).abs();
    let dy = (y - cy).abs();
    if dx > half || dy > half {
        return false;
    }
    if dx <= half - r || dy <= half - r {
        return true;
    }
    let ox = dx - (half - r);
    let oy = dy - (half - r);
    ox * ox + oy * oy <= r * r
}

fn seg_dist(x: f32, y: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let vx = bx - ax;
    let vy = by - ay;
    let t = (((x - ax) * vx + (y - ay) * vy) / (vx * vx + vy * vy)).clamp(0.0, 1.0);
    ((x - (ax + vx * t)).powi(2) + (y - (ay + vy * t)).powi(2)).sqrt()
}

fn is_mark(x: f32, y: f32) -> bool {
    // Ring.
    if (((x - 32.0).powi(2) + (y - 33.5).powi(2)).sqrt() - 13.2).abs() <= 3.6 * 0.5 {
        return true;
    }
    // Clock hands.
    if seg_dist(x, y, 32.0, 26.0, 32.0, 34.0) <= 3.6 * 0.5 {
        return true;
    }
    if seg_dist(x, y, 32.0, 34.0, 38.8, 39.0) <= 3.6 * 0.5 {
        return true;
    }
    // Two little alarm-clock ears.
    if seg_dist(x, y, 22.3, 22.7, 18.8, 19.2) <= 3.4 * 0.5 {
        return true;
    }
    if seg_dist(x, y, 41.7, 22.7, 45.2, 19.2) <= 3.4 * 0.5 {
        return true;
    }
    false
}

fn mix(a: (f32, f32, f32), b: (f32, f32, f32), t: f32) -> (f32, f32, f32) {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, a.2 + (b.2 - a.2) * t)
}

/// Straight-alpha RGBA rendering of the same mark at an arbitrary size, used
/// by the build helper that generates the Explorer .ico resource.
pub fn render_rgba(size: usize) -> Vec<u8> {
    let size = size.max(1);
    let mut out = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let mut inside = 0u32;
            let mut mark = 0u32;
            for sy in 0..4 {
                for sx in 0..4 {
                    let qx = (x as f32 + (sx as f32 + 0.5) / 4.0) * 64.0 / size as f32;
                    let qy = (y as f32 + (sy as f32 + 0.5) / 4.0) * 64.0 / size as f32;
                    if inside_round(qx, qy, 32.0, 32.0, 32.0, 14.0) {
                        inside += 1;
                        if is_mark(qx, qy) {
                            mark += 1;
                        }
                    }
                }
            }
            if inside == 0 {
                continue;
            }
            let tx = (x as f32 + 0.5) / size as f32;
            let ty = (y as f32 + 0.5) / size as f32;
            let mut rgb = mix((0.965, 0.467, 0.259), (0.894, 0.353, 0.145), (tx + ty) * 0.5);
            if mark > 0 {
                let f = (mark as f32 / inside as f32).clamp(0.0, 1.0).powf(0.65);
                rgb = mix(rgb, (1.0, 0.985, 0.965), f);
            }
            let i = (y * size + x) * 4;
            out[i] = (rgb.0.clamp(0.0, 1.0) * 255.0) as u8;
            out[i + 1] = (rgb.1.clamp(0.0, 1.0) * 255.0) as u8;
            out[i + 2] = (rgb.2.clamp(0.0, 1.0) * 255.0) as u8;
            out[i + 3] = ((inside as f32 / 16.0) * 255.0) as u8;
        }
    }
    out
}

pub fn create_app_icon() -> Option<HICON> {
    unsafe {
        let hdc = GetDC(None);
        let mut bmi = BITMAPINFO::default();
        bmi.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: N as i32,
            biHeight: -(N as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        let Ok(hbm_color) = CreateDIBSection(hdc, &bmi, DIB_RGB_COLORS, &mut bits, None, 0) else {
            let _ = ReleaseDC(None, hdc);
            return None;
        };
        if bits.is_null() {
            let _ = DeleteObject(hbm_color);
            let _ = ReleaseDC(None, hdc);
            return None;
        }
        let pixels = std::slice::from_raw_parts_mut(bits as *mut u32, N * N);
        let mut opaque = vec![false; N * N];
        for y in 0..N {
            for x in 0..N {
                let px = x as f32 + 0.5;
                let py = y as f32 + 0.5;
                let mut inside = 0u32;
                let mut mark = 0u32;
                for sy in 0..4 {
                    for sx in 0..4 {
                        let qx = x as f32 + (sx as f32 + 0.5) / 4.0;
                        let qy = y as f32 + (sy as f32 + 0.5) / 4.0;
                        if inside_round(qx, qy, 32.0, 32.0, 32.0, 14.0) {
                            inside += 1;
                            if is_mark(qx, qy) {
                                mark += 1;
                            }
                        }
                    }
                }
                if inside < 8 {
                    pixels[y * N + x] = 0;
                    continue;
                }
                opaque[y * N + x] = true;
                let t = (px + py) / (2.0 * N as f32);
                let mut rgb = mix((0.965, 0.467, 0.259), (0.894, 0.353, 0.145), t);
                if mark as f32 > inside as f32 * 0.36 {
                    rgb = mix(rgb, (1.0, 0.985, 0.965), (mark as f32 / inside as f32).clamp(0.0, 1.0).powf(0.65));
                }
                let r = (rgb.0.clamp(0.0, 1.0) * 255.0) as u32;
                let g = (rgb.1.clamp(0.0, 1.0) * 255.0) as u32;
                let b = (rgb.2.clamp(0.0, 1.0) * 255.0) as u32;
                pixels[y * N + x] = (0xffu32 << 24) | (r << 16) | (g << 8) | b;
            }
        }

        // Monochrome AND mask for legacy contexts: 1 = transparent.
        let mut mask = vec![0u8; N * 8];
        for y in 0..N {
            for x in 0..N {
                if !opaque[y * N + x] {
                    mask[y * 8 + x / 8] |= 0x80 >> (x % 8);
                }
            }
        }
        let hbm_mask = CreateBitmap(N as i32, N as i32, 1, 1, Some(mask.as_ptr() as *const c_void));
        let info = ICONINFO {
            fIcon: BOOL(1),
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: hbm_mask,
            hbmColor: hbm_color,
        };
        let icon = CreateIconIndirect(&info).ok();
        let _ = DeleteObject(hbm_color);
        let _ = DeleteObject(hbm_mask);
        let _ = ReleaseDC(None, hdc);
        icon
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_pixel_shape_has_transparent_corners_and_a_visible_mark() {
        assert!(!inside_round(1.0, 1.0, 32.0, 32.0, 32.0, 14.0));
        assert!(inside_round(32.0, 32.0, 32.0, 32.0, 32.0, 14.0));
        assert!(is_mark(32.0, 33.5 - 13.2));
        assert!(!is_mark(5.0, 5.0));
        assert!(create_app_icon().is_some());
    }

    #[test]
    #[ignore]
    fn export_app_icon_rgba() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("appicon-256.rgba");
        let data = render_rgba(256);
        assert_eq!(data.len(), 256 * 256 * 4);
        std::fs::write(path, data).unwrap();
    }
}
