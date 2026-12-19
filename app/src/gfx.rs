//! Thin Direct2D + DirectWrite drawing layer. All coordinates are design pixels
//! (the 1528 × 930 layout); the render target DPI applies the window scale.

use crate::theme::Color;
use std::cell::RefCell;
use std::collections::HashMap;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Gdi::HDC;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_IGNORE, D2D1_COLOR_F, D2D1_GRADIENT_STOP, D2D1_PIXEL_FORMAT, D2D_POINT_2F,
    D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1DCRenderTarget, ID2D1Factory, ID2D1SolidColorBrush,
    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_ELLIPSE,
    D2D1_ROUNDED_RECT,
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP,
    D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES, D2D1_RENDER_TARGET_PROPERTIES,
    D2D1_RENDER_TARGET_TYPE_DEFAULT,
    D2D1_TEXT_ANTIALIAS_MODE_DEFAULT,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL,
    DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_PARAGRAPH_ALIGNMENT_FAR, DWRITE_PARAGRAPH_ALIGNMENT_NEAR, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_TRIMMING,
    DWRITE_TRIMMING_GRANULARITY_CHARACTER, DWRITE_WORD_WRAPPING_NO_WRAP, DWRITE_WORD_WRAPPING_WRAP,
    IDWriteFactory, IDWriteTextFormat,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM};
use windows::Foundation::Numerics::Matrix3x2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FontChoice {
    YaHei,
    Numeric,
    Icons,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum VAlign {
    Top,
    Center,
    Bottom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct FormatKey {
    font: u8,
    size_cent: u32,
    weight: u16,
    halign: u8,
    valign: u8,
    wrap: bool,
}

pub struct Gfx {
    d2d: ID2D1Factory,
    dwrite: IDWriteFactory,
    rt: Option<ID2D1DCRenderTarget>,
    scale: f32,
    formats: RefCell<HashMap<FormatKey, IDWriteTextFormat>>,
}

fn d2d_color(c: Color) -> D2D1_COLOR_F {
    D2D1_COLOR_F { r: c.r, g: c.g, b: c.b, a: c.a }
}

fn rect_f(x: f32, y: f32, w: f32, h: f32) -> D2D_RECT_F {
    D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h }
}

fn rounded(x: f32, y: f32, w: f32, h: f32, radius: f32) -> D2D1_ROUNDED_RECT {
    let r = radius.max(0.0).min(w * 0.5).min(h * 0.5);
    D2D1_ROUNDED_RECT { rect: rect_f(x, y, w, h), radiusX: r, radiusY: r }
}

impl Gfx {
    pub fn new(scale: f32) -> Result<Self, String> {
        unsafe {
            let d2d: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)
                .map_err(|e| format!("Direct2D 初始化失败：{e}"))?;
            let dwrite: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)
                .map_err(|e| format!("DirectWrite 初始化失败：{e}"))?;
            Ok(Self {
                d2d,
                dwrite,
                rt: None,
                scale,
                formats: RefCell::new(HashMap::new()),
            })
        }
    }

    pub fn scale(&self) -> f32 {
        self.scale
    }

    pub fn release_target(&mut self) {
        self.rt = None;
    }

    /// Translate all following drawing calls. `draw_main` uses this only for
    /// the content area while the sidebar is collapsed; hit rectangles use the
    /// same offset so pointer input stays aligned.
    pub fn set_translation(&self, dx: f32, dy: f32) {
        if let Some(rt) = self.rt.as_ref() {
            let matrix = Matrix3x2 { M11: 1.0, M12: 0.0, M21: 0.0, M22: 1.0, M31: dx, M32: dy };
            unsafe { rt.SetTransform(&matrix); }
        }
    }

    pub fn reset_transform(&self) {
        self.set_translation(0.0, 0.0);
    }

    pub fn ensure_target(&mut self) -> bool {
        if self.rt.is_none() {
            let props = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_IGNORE },
                dpiX: 96.0 * self.scale,
                dpiY: 96.0 * self.scale,
                ..Default::default()
            };
            match unsafe { self.d2d.CreateDCRenderTarget(&props) } {
                Ok(rt) => {
                    self.rt = Some(rt);
                }
                Err(e) => {
                    crate::debug_log(&format!("CreateDCRenderTarget error: {e}"));
                    return false;
                }
            }
        }
        true
    }

    pub fn begin_frame(&mut self, hdc: HDC, px_w: u32, px_h: u32, clear: Color) -> bool {
        if !self.ensure_target() {
            return false;
        }
        if let Some(rt) = self.rt.as_ref() {
            let subrect = RECT { left: 0, top: 0, right: px_w.max(1) as i32, bottom: px_h.max(1) as i32 };
            if let Err(e) = unsafe { rt.BindDC(hdc, &subrect) } {
                crate::debug_log(&format!("BindDC error: {e}"));
                return false;
            }
            unsafe {
                rt.BeginDraw();
                let _ = rt.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
                let _ = rt.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_DEFAULT);
                let _ = rt.Clear(Some(&d2d_color(clear)));
            }
            true
        } else {
            false
        }
    }

    pub fn end_frame(&mut self) -> bool {
        if let Some(rt) = self.rt.as_ref() {
            let res = unsafe { rt.EndDraw(None, None) };
            let ok = res.is_ok();
            if let Err(e) = &res {
                crate::debug_log(&format!("EndDraw error: {e}"));
            }
            if !ok {
                // The most common EndDraw error is a lost device surface.
                self.rt = None;
            }
            ok
        } else {
            false
        }
    }

    fn brush(&self, color: Color) -> Option<ID2D1SolidColorBrush> {
        let rt = self.rt.as_ref()?;
        unsafe { rt.CreateSolidColorBrush(&d2d_color(color), None).ok() }
    }

    pub fn fill_rect(&self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let Some(rt) = self.rt.as_ref() else { return };
        let Some(b) = self.brush(color) else { return };
        let r = rect_f(x, y, w, h);
        unsafe {
            rt.FillRectangle(&r, &b);
        }
    }

    pub fn stroke_rect(&self, x: f32, y: f32, w: f32, h: f32, color: Color, width: f32) {
        let Some(rt) = self.rt.as_ref() else { return };
        let Some(b) = self.brush(color) else { return };
        let r = rect_f(x, y, w, h);
        unsafe {
            rt.DrawRectangle(&r, &b, width, None);
        }
    }

    pub fn fill_round(&self, x: f32, y: f32, w: f32, h: f32, radius: f32, color: Color) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let Some(rt) = self.rt.as_ref() else { return };
        let Some(b) = self.brush(color) else { return };
        let rr = rounded(x, y, w, h, radius);
        unsafe {
            rt.FillRoundedRectangle(&rr, &b);
        }
    }

    pub fn stroke_round(&self, x: f32, y: f32, w: f32, h: f32, radius: f32, color: Color, width: f32) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let Some(rt) = self.rt.as_ref() else { return };
        let Some(b) = self.brush(color) else { return };
        let rr = rounded(x, y, w, h, radius);
        unsafe {
            rt.DrawRoundedRectangle(&rr, &b, width, None);
        }
    }

    /// Soft card elevation made from a few translucent rounded rectangles.
    pub fn soft_shadow(&self, x: f32, y: f32, w: f32, h: f32, radius: f32, dark: bool) {
        let base = if dark { 0.18 } else { 0.055 };
        self.fill_round(x + 2.0, y + 9.0, w - 4.0, h, radius, Color::black(base * 0.35));
        self.fill_round(x + 1.0, y + 4.0, w - 2.0, h, radius, Color::black(base * 0.45));
    }

    pub fn fill_circle(&self, cx: f32, cy: f32, r: f32, color: Color) {
        let Some(rt) = self.rt.as_ref() else { return };
        let Some(b) = self.brush(color) else { return };
        let e = D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r, radiusY: r };
        unsafe {
            rt.FillEllipse(&e, &b);
        }
    }

    pub fn stroke_circle(&self, cx: f32, cy: f32, r: f32, color: Color, width: f32) {
        let Some(rt) = self.rt.as_ref() else { return };
        let Some(b) = self.brush(color) else { return };
        let e = D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r, radiusY: r };
        unsafe {
            rt.DrawEllipse(&e, &b, width, None);
        }
    }

    pub fn line(&self, x1: f32, y1: f32, x2: f32, y2: f32, color: Color, width: f32) {
        let Some(rt) = self.rt.as_ref() else { return };
        let Some(b) = self.brush(color) else { return };
        unsafe {
            rt.DrawLine(D2D_POINT_2F { x: x1, y: y1 }, D2D_POINT_2F { x: x2, y: y2 }, &b, width, None);
        }
    }

    pub fn polyline(&self, points: &[(f32, f32)], color: Color, width: f32) {
        for pair in points.windows(2) {
            self.line(pair[0].0, pair[0].1, pair[1].0, pair[1].1, color, width);
        }
    }

    /// Draws a circular arc from `start` radians (0 = 3 o'clock) for `sweep` radians.
    pub fn arc(&self, cx: f32, cy: f32, r: f32, start: f32, sweep: f32, color: Color, width: f32) {
        if sweep.abs() < 0.0001 {
            return;
        }
        let steps = ((sweep.abs() * r / 2.0).ceil() as usize).clamp(12, 96);
        let mut prev = (cx + r * start.cos(), cy + r * start.sin());
        for i in 1..=steps {
            let a = start + sweep * i as f32 / steps as f32;
            let p = (cx + r * a.cos(), cy + r * a.sin());
            self.line(prev.0, prev.1, p.0, p.1, color, width);
            prev = p;
        }
    }

    pub fn ring(&self, cx: f32, cy: f32, r: f32, color: Color, width: f32) {
        self.stroke_circle(cx, cy, r, color, width);
    }

    pub fn gradient_round(
        &self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
        c1: Color,
        c2: Color,
        diagonal: bool,
    ) {
        let Some(rt) = self.rt.as_ref() else { return };
        let stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(c1) },
            D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(c2) },
        ];
        let collection = match unsafe { rt.CreateGradientStopCollection(&stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) } {
            Ok(c) => c,
            Err(_) => {
                self.fill_round(x, y, w, h, radius, c1);
                return;
            }
        };
        let props = if diagonal {
            D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: D2D_POINT_2F { x, y },
                endPoint: D2D_POINT_2F { x: x + w, y: y + h },
            }
        } else {
            D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: D2D_POINT_2F { x: x + w * 0.5, y },
                endPoint: D2D_POINT_2F { x: x + w * 0.5, y: y + h },
            }
        };
        if let Ok(b) = unsafe { rt.CreateLinearGradientBrush(&props, None, &collection) } {
            let rr = rounded(x, y, w, h, radius);
            unsafe {
                rt.FillRoundedRectangle(&rr, &b);
            }
        } else {
            self.fill_round(x, y, w, h, radius, c1);
        }
    }

    pub fn push_clip(&self, x: f32, y: f32, w: f32, h: f32) {
        let Some(rt) = self.rt.as_ref() else { return };
        let r = rect_f(x, y, w.max(0.0), h.max(0.0));
        unsafe {
            let _ = rt.PushAxisAlignedClip(&r, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        }
    }

    pub fn pop_clip(&self) {
        let Some(rt) = self.rt.as_ref() else { return };
        unsafe {
            rt.PopAxisAlignedClip();
        }
    }

    fn font_name(font: FontChoice) -> PCWSTR {
        match font {
            FontChoice::YaHei => w!("Microsoft YaHei UI"),
            FontChoice::Numeric => w!("Bahnschrift"),
            FontChoice::Icons => w!("Segoe MDL2 Assets"),
        }
    }

    fn format_for(&self, font: FontChoice, size: f32, weight: u16, align: Align, valign: VAlign, wrap: bool) -> Option<IDWriteTextFormat> {
        let key = FormatKey {
            font: font as u8,
            size_cent: (size * 100.0).round().max(1.0) as u32,
            weight,
            halign: match align { Align::Left => 0, Align::Center => 1, Align::Right => 2 },
            valign: match valign { VAlign::Top => 0, VAlign::Center => 1, VAlign::Bottom => 2 },
            wrap,
        };
        if let Some(f) = self.formats.borrow().get(&key) {
            return Some(f.clone());
        }
        let dwrite_weight = DWRITE_FONT_WEIGHT(weight as i32);
        let tf = unsafe {
            self.dwrite
                .CreateTextFormat(
                    Self::font_name(font),
                    None,
                    dwrite_weight,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    key.size_cent as f32 / 100.0,
                    w!("zh-CN"),
                )
                .ok()?
        };
        unsafe {
            let _ = tf.SetTextAlignment(match align {
                Align::Left => DWRITE_TEXT_ALIGNMENT_LEADING,
                Align::Center => DWRITE_TEXT_ALIGNMENT_CENTER,
                Align::Right => DWRITE_TEXT_ALIGNMENT_TRAILING,
            });
            let _ = tf.SetParagraphAlignment(match valign {
                VAlign::Top => DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
                VAlign::Center => DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                VAlign::Bottom => DWRITE_PARAGRAPH_ALIGNMENT_FAR,
            });
            let _ = tf.SetWordWrapping(if wrap { DWRITE_WORD_WRAPPING_WRAP } else { DWRITE_WORD_WRAPPING_NO_WRAP });
        }
        self.formats.borrow_mut().insert(key, tf.clone());
        Some(tf)
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_text_internal(
        &self,
        text: &str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        size: f32,
        color: Color,
        weight: u16,
        align: Align,
        font: FontChoice,
        valign: VAlign,
        wrap: bool,
        trim: bool,
    ) {
        if text.is_empty() || w <= 0.0 || h <= 0.0 {
            return;
        }
        let Some(rt) = self.rt.as_ref() else { return };
        let Some(tf) = self.format_for(font, size, weight, align, valign, wrap) else { return };
        let Some(brush) = self.brush(color) else { return };
        let wide: Vec<u16> = text.encode_utf16().collect();
        let rect = rect_f(x, y, w, h);
        if trim {
            if let Ok(layout) = unsafe { self.dwrite.CreateTextLayout(&wide, &tf, w, h) } {
                if let Ok(sign) = unsafe { self.dwrite.CreateEllipsisTrimmingSign(&tf) } {
                    let trimming = DWRITE_TRIMMING {
                        granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                        delimiter: 0,
                        delimiterCount: 0,
                    };
                    unsafe {
                        let _ = layout.SetTrimming(&trimming, &sign);
                        let _ = rt.DrawTextLayout(D2D_POINT_2F { x, y }, &layout, &brush, D2D1_DRAW_TEXT_OPTIONS_CLIP);
                    }
                }
            }
        } else {
            unsafe {
                rt.DrawText(&wide, &tf, &rect, &brush, D2D1_DRAW_TEXT_OPTIONS_CLIP, windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL);
            }
        }
    }

    /// Single-line regular text, vertically centred in the rectangle.
    #[allow(clippy::too_many_arguments)]
    pub fn text(&self, text: &str, x: f32, y: f32, w: f32, h: f32, size: f32, color: Color, weight: u16, align: Align) {
        self.draw_text_internal(text, x, y, w, h, size, color, weight, align, FontChoice::YaHei, VAlign::Center, false, false);
    }

    /// Single-line regular text, top-aligned in the rectangle.
    #[allow(clippy::too_many_arguments)]
    pub fn text_top(&self, text: &str, x: f32, y: f32, w: f32, h: f32, size: f32, color: Color, weight: u16, align: Align) {
        self.draw_text_internal(text, x, y, w, h, size, color, weight, align, FontChoice::YaHei, VAlign::Top, false, false);
    }

    /// Single-line Bahnschrift numeric/display text.
    #[allow(clippy::too_many_arguments)]
    pub fn num(&self, text: &str, x: f32, y: f32, w: f32, h: f32, size: f32, color: Color, weight: u16, align: Align) {
        self.draw_text_internal(text, x, y, w, h, size, color, weight, align, FontChoice::Numeric, VAlign::Center, false, false);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn num_top(&self, text: &str, x: f32, y: f32, w: f32, h: f32, size: f32, color: Color, weight: u16, align: Align) {
        self.draw_text_internal(text, x, y, w, h, size, color, weight, align, FontChoice::Numeric, VAlign::Top, false, false);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn text_trim(&self, text: &str, x: f32, y: f32, w: f32, h: f32, size: f32, color: Color, weight: u16, align: Align) {
        self.draw_text_internal(text, x, y, w, h, size, color, weight, align, FontChoice::YaHei, VAlign::Center, false, true);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn text_trim_top(&self, text: &str, x: f32, y: f32, w: f32, h: f32, size: f32, color: Color, weight: u16, align: Align) {
        self.draw_text_internal(text, x, y, w, h, size, color, weight, align, FontChoice::YaHei, VAlign::Top, false, true);
    }

    /// Wrapped, top-aligned paragraph text.
    #[allow(clippy::too_many_arguments)]
    pub fn text_wrap(&self, text: &str, x: f32, y: f32, w: f32, h: f32, size: f32, color: Color, weight: u16, align: Align) {
        self.draw_text_internal(text, x, y, w, h, size, color, weight, align, FontChoice::YaHei, VAlign::Top, true, false);
    }

    /// Wrapped multi-line message centered both ways (used by popup cards).
    #[allow(clippy::too_many_arguments)]
    pub fn text_wrap_center(&self, text: &str, x: f32, y: f32, w: f32, h: f32, size: f32, color: Color, weight: u16, align: Align) {
        self.draw_text_internal(text, x, y, w, h, size, color, weight, align, FontChoice::YaHei, VAlign::Center, true, false);
    }

    /// Segoe MDL2 Assets glyph, centered in the given rectangle.
    pub fn glyph(&self, code: &str, x: f32, y: f32, w: f32, h: f32, size: f32, color: Color) {
        self.draw_text_internal(code, x, y, w, h, size, color, 500, Align::Center, FontChoice::Icons, VAlign::Center, false, false);
    }
}

/// Standard icon-font glyphs (Segoe MDL2 Assets, present on Windows 10/11).
pub mod glyph {
    pub const ADD: &str = "\u{E710}";
    pub const REMOVE: &str = "\u{E738}";
    pub const CANCEL: &str = "\u{E711}";
    pub const CHECK: &str = "\u{E73E}";
    pub const CHEVRON_LEFT: &str = "\u{E76B}";
    pub const CHEVRON_RIGHT: &str = "\u{E76C}";
    pub const CHEVRON_DOWN: &str = "\u{E70D}";
    pub const CHEVRON_UP: &str = "\u{E70E}";
    pub const SETTINGS: &str = "\u{E713}";
    pub const CALENDAR: &str = "\u{E787}";
    pub const CLOCK: &str = "\u{E823}";
    pub const DELETE: &str = "\u{E74D}";
    pub const EDIT: &str = "\u{E70F}";
    pub const VOLUME: &str = "\u{E767}";
    pub const MUTE: &str = "\u{E74F}";
    pub const PLAY: &str = "\u{E768}";
    pub const PAUSE: &str = "\u{E769}";
    pub const STAR: &str = "\u{E734}";
    pub const STAR_FILL: &str = "\u{E735}";
    pub const HISTORY: &str = "\u{E81C}";
    pub const FOLDER: &str = "\u{E8B7}";
    pub const INFO: &str = "\u{E946}";
    pub const POWER: &str = "\u{E7E8}";
    pub const MORE: &str = "\u{E712}";
    pub const SEARCH: &str = "\u{E721}";
    pub const HOME: &str = "\u{E80F}";
    pub const REFRESH: &str = "\u{E72C}";
    pub const SHEILD: &str = "\u{E83D}";
    pub const GRID: &str = "\u{E80A}";
}
