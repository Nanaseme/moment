//! All custom-drawn screens. Each draw returns hit rectangles in design pixels.

use crate::app::*;
use crate::gfx::{glyph, Align, Gfx};
use crate::model::*;
use crate::theme::Color;
use std::f32::consts::{PI, TAU};

const W: f32 = 1528.0;
const H: f32 = 930.0;
const SB: f32 = 236.0;
const CX: f32 = 284.0;
const CW: f32 = 1196.0;
const TOP: f32 = 53.0;
const BOTTOM: f32 = 892.0;
const TODAY_TOP: f32 = 199.0;
const TODAY_H: f32 = BOTTOM - TODAY_TOP;
const RIGHT_W: f32 = 404.0;
const LEFT_W: f32 = CW - RIGHT_W - 24.0;
const RIGHT_X: f32 = CX + LEFT_W + 24.0;
const SCW: f32 = 86.0; // icon-only rail width when the sidebar is collapsed
const CONTENT_SHIFT: f32 = (SB - SCW) * 0.5; // keep the content centred in the remaining width

fn h(hits: &mut Vec<Hit>, x: f32, y: f32, w: f32, h: f32, action: Action) {
    hits.push(Hit { rect: Rect::new(x, y, w, h), action });
}

fn h_clip(hits: &mut Vec<Hit>, x: f32, y: f32, w: f32, h: f32, view: Rect, action: Action) {
    let l = x.max(view.x);
    let t = y.max(view.y);
    let r = (x + w).min(view.x + view.w);
    let b = (y + h).min(view.y + view.h);
    if r > l + 2.0 && b > t + 2.0 {
        hits.push(Hit { rect: Rect::new(l, t, r - l, b - t), action });
    }
}

fn clamp_alpha(c: Color, a: f32) -> Color {
    c.alpha(a)
}

fn text_w(text: &str, size: f32) -> f32 {
    text.chars()
        .map(|c| if c.is_ascii() { if c.is_ascii_digit() { size * 0.55 } else { size * 0.52 } } else { size })
        .sum()
}

fn draw_card(g: &Gfx, app: &App, x: f32, y: f32, w: f32, h: f32, radius: f32) {
    g.soft_shadow(x, y, w, h, radius, app.palette.dark);
    g.fill_round(x, y, w, h, radius, app.palette.surface);
    g.stroke_round(x, y, w, h, radius, app.palette.line, 1.0);
}

fn draw_switch(g: &Gfx, x: f32, y: f32, on: bool, on_color: Color, off_color: Color) {
    g.fill_round(x, y, 48.0, 28.0, 14.0, if on { on_color } else { off_color });
    let knob_x = if on { x + 23.0 } else { x + 3.0 };
    g.fill_circle(knob_x + 11.0, y + 14.5, 10.5, Color::white(1.0));
}

fn draw_chevron(g: &Gfx, cx: f32, cy: f32, size: f32, direction: u8, color: Color) {
    let a = size * 0.5;
    let b = size * 0.26;
    match direction {
        0 => g.polyline(&[(cx - a, cy - b), (cx, cy + b), (cx + a, cy - b)], color, 1.8),
        1 => g.polyline(&[(cx - a, cy + b), (cx, cy - b), (cx + a, cy + b)], color, 1.8),
        2 => g.polyline(&[(cx - b, cy - a), (cx + b, cy), (cx - b, cy + a)], color, 1.8),
        _ => g.polyline(&[(cx + b, cy - a), (cx - b, cy), (cx + b, cy + a)], color, 1.8),
    }
}

fn draw_check(g: &Gfx, cx: f32, cy: f32, size: f32, color: Color, width: f32) {
    g.polyline(&[(cx - size * 0.42, cy), (cx - size * 0.08, cy + size * 0.33), (cx + size * 0.46, cy - size * 0.36)], color, width);
}

fn draw_plus(g: &Gfx, cx: f32, cy: f32, size: f32, color: Color, width: f32) {
    g.line(cx - size * 0.5, cy, cx + size * 0.5, cy, color, width);
    g.line(cx, cy - size * 0.5, cx, cy + size * 0.5, color, width);
}

fn draw_clock_icon(g: &Gfx, cx: f32, cy: f32, r: f32, color: Color, width: f32) {
    g.stroke_circle(cx, cy, r, color, width);
    g.line(cx, cy, cx, cy - r * 0.48, color, width);
    g.line(cx, cy, cx + r * 0.4, cy + r * 0.22, color, width);
}

fn draw_icon_kind(g: &Gfx, kind: IconKind, cx: f32, cy: f32, size: f32, color: Color) {
    let s = size;
    match kind {
        IconKind::Droplet => {
            // Layered circles form a soft teardrop.
            let n = 24;
            for i in 0..n {
                let t = i as f32 / (n - 1) as f32;
                let y = cy - s * 0.45 + t * s * 0.82;
                let radius = (s * 0.045 + (t * PI * 0.5).sin() * s * 0.29).max(0.5);
                g.fill_circle(cx, y, radius, color);
            }
        }
        IconKind::Eye => {
            let mut upper = Vec::new();
            let mut lower = Vec::new();
            for i in 0..=16 {
                let t = i as f32 / 16.0;
                let x = cx - s * 0.48 + s * 0.96 * t;
                let bend = (PI * t).sin() * s * 0.29;
                upper.push((x, cy - bend));
                lower.push((x, cy + bend));
            }
            g.polyline(&upper, color, 2.0);
            g.polyline(&lower, color, 2.0);
            g.fill_circle(cx, cy, s * 0.16, color);
        }
        IconKind::Activity => {
            g.polyline(
                &[
                    (cx - s * 0.46, cy),
                    (cx - s * 0.24, cy),
                    (cx - s * 0.07, cy + s * 0.34),
                    (cx + s * 0.10, cy - s * 0.36),
                    (cx + s * 0.25, cy + s * 0.2),
                    (cx + s * 0.37, cy),
                    (cx + s * 0.46, cy),
                ],
                color,
                2.1,
            );
        }
        IconKind::Bell => {
            g.stroke_circle(cx, cy - s * 0.42, s * 0.07, color, 1.8);
            g.arc(cx, cy - s * 0.08, s * 0.31, PI, PI, color, 2.0);
            g.line(cx - s * 0.31, cy - s * 0.08, cx - s * 0.37, cy + s * 0.27, color, 2.0);
            g.line(cx + s * 0.31, cy - s * 0.08, cx + s * 0.37, cy + s * 0.27, color, 2.0);
            g.line(cx - s * 0.37, cy + s * 0.27, cx + s * 0.37, cy + s * 0.27, color, 2.0);
            g.fill_circle(cx, cy + s * 0.38, s * 0.075, color);
        }
        IconKind::Ticket => {
            g.stroke_round(cx - s * 0.45, cy - s * 0.3, s * 0.9, s * 0.6, s * 0.11, color, 2.0);
            let mut y = cy - s * 0.2;
            while y < cy + s * 0.24 {
                g.line(cx + s * 0.12, y, cx + s * 0.12, (y + s * 0.08).min(cy + s * 0.23), color, 1.6);
                y += s * 0.15;
            }
        }
        IconKind::Book => {
            g.polyline(&[(cx, cy - s * 0.3), (cx - s * 0.2, cy - s * 0.37), (cx - s * 0.44, cy - s * 0.3), (cx - s * 0.44, cy + s * 0.29), (cx - s * 0.2, cy + s * 0.22), (cx, cy + s * 0.33)], color, 2.0);
            g.polyline(&[(cx, cy - s * 0.3), (cx + s * 0.2, cy - s * 0.37), (cx + s * 0.44, cy - s * 0.3), (cx + s * 0.44, cy + s * 0.29), (cx + s * 0.2, cy + s * 0.22), (cx, cy + s * 0.33)], color, 2.0);
        }
        IconKind::Gift => {
            g.stroke_round(cx - s * 0.4, cy - s * 0.12, s * 0.8, s * 0.5, s * 0.05, color, 2.0);
            g.line(cx - s * 0.47, cy - s * 0.12, cx + s * 0.47, cy - s * 0.12, color, 2.0);
            g.line(cx, cy - s * 0.12, cx, cy + s * 0.38, color, 2.0);
            g.stroke_circle(cx - s * 0.18, cy - s * 0.27, s * 0.15, color, 1.8);
            g.stroke_circle(cx + s * 0.18, cy - s * 0.27, s * 0.15, color, 1.8);
        }
        IconKind::Folder => {
            g.polyline(&[(cx - s * 0.45, cy - s * 0.22), (cx - s * 0.45, cy + s * 0.3), (cx + s * 0.45, cy + s * 0.3), (cx + s * 0.45, cy - s * 0.15), (cx - s * 0.12, cy - s * 0.15), (cx - s * 0.23, cy - s * 0.33), (cx - s * 0.45, cy - s * 0.33), (cx - s * 0.45, cy - s * 0.22)], color, 2.0);
        }
        IconKind::Calendar => {
            g.stroke_round(cx - s * 0.4, cy - s * 0.31, s * 0.8, s * 0.7, s * 0.09, color, 2.0);
            g.line(cx - s * 0.4, cy - s * 0.11, cx + s * 0.4, cy - s * 0.11, color, 1.8);
            g.line(cx - s * 0.2, cy - s * 0.42, cx - s * 0.2, cy - s * 0.27, color, 1.8);
            g.line(cx + s * 0.2, cy - s * 0.42, cx + s * 0.2, cy - s * 0.27, color, 1.8);
        }
        IconKind::Cup => {
            // A tapered glass of water: rim, waterline wave, and two bubbles.
            let top = cy - s * 0.43;
            let bottom = cy + s * 0.43;
            let top_half = s * 0.31;
            let bottom_half = s * 0.235;
            g.line(cx - top_half, top, cx - bottom_half, bottom, color, 1.9);
            g.line(cx + top_half, top, cx + bottom_half, bottom, color, 1.9);
            g.line(cx - bottom_half, bottom, cx + bottom_half, bottom, color, 1.9);
            let water_y = cy + s * 0.01;
            let water_half = top_half + (bottom_half - top_half) * 0.5;
            let mut wave = Vec::with_capacity(17);
            for i in 0..=16 {
                let t = i as f32 / 16.0;
                let x = cx + (-water_half + 2.0 * water_half * t);
                let y = water_y + (t * TAU * 1.35).sin() * s * 0.028;
                wave.push((x, y));
            }
            g.polyline(&wave, color, 1.7);
            g.stroke_circle(cx - s * 0.105, cy + s * 0.20, s * 0.048, color, 1.5);
            g.fill_circle(cx + s * 0.10, cy + s * 0.30, s * 0.030, color);
        }
        IconKind::Music => {
            // A pair of bright eighth notes.
            g.fill_circle(cx - s * 0.20, cy + s * 0.27, s * 0.15, color);
            g.fill_circle(cx + s * 0.24, cy + s * 0.17, s * 0.15, color);
            g.line(cx - s * 0.06, cy + s * 0.24, cx - s * 0.06, cy - s * 0.35, color, 2.2);
            g.line(cx + s * 0.38, cy + s * 0.14, cx + s * 0.38, cy - s * 0.42, color, 2.2);
            g.line(cx - s * 0.06, cy - s * 0.35, cx + s * 0.38, cy - s * 0.42, color, 2.5);
        }
    }
}

const PICKER_ICONS: [IconKind; 10] = [
    IconKind::Cup,
    IconKind::Activity,
    IconKind::Eye,
    IconKind::Bell,
    IconKind::Book,
    IconKind::Gift,
    IconKind::Calendar,
    IconKind::Folder,
    IconKind::Ticket,
    IconKind::Music,
];

fn draw_repeat_icon(g: &Gfx, cx: f32, cy: f32, s: f32, color: Color) {
    g.polyline(&[(cx - s * 0.36, cy - s * 0.18), (cx + s * 0.33, cy - s * 0.18), (cx + s * 0.18, cy - s * 0.34)], color, 1.8);
    g.line(cx - s * 0.3, cy - s * 0.18, cx - s * 0.3, cy - s * 0.02, color, 1.8);
    g.polyline(&[(cx + s * 0.36, cy + s * 0.18), (cx - s * 0.33, cy + s * 0.18), (cx - s * 0.18, cy + s * 0.34)], color, 1.8);
    g.line(cx + s * 0.3, cy + s * 0.18, cx + s * 0.3, cy + s * 0.02, color, 1.8);
}

fn draw_overview_icon(g: &Gfx, x: f32, y: f32, color: Color) {
    g.stroke_round(x, y, 8.0, 9.0, 2.0, color, 1.8);
    g.stroke_round(x + 11.0, y, 8.0, 5.0, 2.0, color, 1.8);
    g.stroke_round(x + 11.0, y + 8.0, 8.0, 9.0, 2.0, color, 1.8);
    g.stroke_round(x, y + 12.0, 8.0, 5.0, 2.0, color, 1.8);
}

fn draw_brand_icon(g: &Gfx, cx: f32, cy: f32, color: Color) {
    g.stroke_circle(cx, cy + 1.0, 7.4, color, 1.9);
    g.line(cx, cy - 3.4, cx, cy + 1.1, color, 1.9);
    g.line(cx, cy + 1.1, cx + 3.1, cy + 2.9, color, 1.9);
    g.line(cx - 4.6, cy - 7.6, cx - 6.4, cy - 9.4, color, 1.9);
    g.line(cx + 4.6, cy - 7.6, cx + 6.4, cy - 9.4, color, 1.9);
}

fn draw_sidebar(app: &App, g: &Gfx, hits: &mut Vec<Hit>) {
    let p = &app.palette;
    if app.sidebar_collapsed {
        g.fill_rect(0.0, 0.0, SCW, H, p.sidebar);
        g.line(SCW - 1.0, 0.0, SCW - 1.0, H, p.line, 1.0);
        g.gradient_round(22.0, 30.0, 42.0, 42.0, 14.0, p.hero1, p.hero2, true);
        draw_brand_icon(g, 43.0, 51.0, Color::white(0.98));
        let active = if app.page == Page::Editor { Page::Presets } else { app.page };
        let pages = [Page::Today, Page::Overview, Page::Presets, Page::Once];
        let mut y = 132.0;
        for (i, page) in pages.iter().enumerate() {
            let is_active = active == *page;
            if is_active {
                g.fill_round(19.0, y, 48.0, 49.0, 16.0, p.accent_soft);
            }
            let color = if is_active { p.accent_strong } else { p.ink_soft };
            match i {
                0 => { g.glyph(glyph::HOME, 33.0, y + 14.0, 20.0, 20.0, 18.0, color); }
                1 => draw_overview_icon(g, 33.5, y + 15.0, color),
                2 => draw_repeat_icon(g, 43.0, y + 24.5, 19.0, color),
                _ => { g.glyph(glyph::CALENDAR, 33.0, y + 14.0, 20.0, 20.0, 18.0, color); }
            }
            h(hits, 13.0, y, 60.0, 49.0, Action::Nav(*page));
            y += 56.0;
        }
        let sy = H - 22.0 - 16.0 - 49.0;
        let is_active = app.page == Page::Settings;
        if is_active {
            g.fill_round(19.0, sy, 48.0, 49.0, 16.0, p.accent_soft);
        }
        let color = if is_active { p.accent_strong } else { p.ink_soft };
        g.glyph(glyph::SETTINGS, 33.0, sy + 14.0, 20.0, 20.0, 18.0, color);
        h(hits, 13.0, sy, 60.0, 49.0, Action::Nav(Page::Settings));
        let ty = sy - 40.0;
        draw_chevron(g, 43.0, ty + 17.0, 10.0, 2, p.ink_muted);
        h(hits, 13.0, ty, 60.0, 35.0, Action::ToggleSidebar);
        return;
    }
    g.fill_rect(0.0, 0.0, SB, H, p.sidebar);
    g.line(SB - 1.0, 0.0, SB - 1.0, H, p.line, 1.0);

    g.gradient_round(26.0, 30.0, 42.0, 42.0, 14.0, p.hero1, p.hero2, true);
    // The clock rim is white on the warm brand tile.
    g.stroke_circle(47.0, 52.0, 7.4, Color::white(0.98), 1.9);
    g.line(47.0, 47.6, 47.0, 52.1, Color::white(0.98), 1.9);
    g.line(47.0, 52.1, 50.1, 53.9, Color::white(0.98), 1.9);
    g.line(42.4, 43.4, 40.6, 41.6, Color::white(0.98), 1.9);
    g.line(51.6, 43.4, 53.4, 41.6, Color::white(0.98), 1.9);

    g.text("此刻", 80.0, 31.0, 100.0, 29.0, 22.0, p.ink, 700, Align::Left);
    g.num("MOMENT", 81.0, 57.0, 100.0, 12.0, 8.5, p.ink_muted, 600, Align::Left);
    g.text_top("工作台", 29.0, 108.0, 120.0, 16.0, 10.5, p.ink_faint, 700, Align::Left);

    let active = if app.page == Page::Editor { Page::Presets } else { app.page };
    let once_count = app.data.upcoming_once().len();
    let all_count = app.data.presets.len() + once_count;
    let entries: [(&str, Page, Option<usize>); 4] = [
        ("今日", Page::Today, None),
        ("提醒看板", Page::Overview, Some(all_count)),
        ("周期提醒", Page::Presets, Some(app.data.presets.len())),
        ("一次性提醒", Page::Once, Some(once_count)),
    ];
    let mut y = 132.0;
    for (i, (label, page, count)) in entries.iter().enumerate() {
        let is_active = active == *page;
        let x = 18.0;
        if is_active {
            g.fill_round(x, y, 200.0, 49.0, 16.0, p.accent_soft);
        }
        let color = if is_active { p.accent_strong } else { p.ink_soft };
        match i {
            0 => { g.glyph(glyph::HOME, x + 11.0, y + 14.0, 20.0, 20.0, 18.0, color); }
            1 => draw_overview_icon(g, x + 14.0, y + 14.0, color),
            2 => draw_repeat_icon(g, x + 22.0, y + 24.0, 19.0, color),
            _ => { g.glyph(glyph::CALENDAR, x + 11.0, y + 14.0, 20.0, 20.0, 18.0, color); }
        }
        g.text(label, x + 43.0, y, 110.0, 49.0, 15.0, color, 600, Align::Left);
        if let Some(n) = count {
            let pill_bg = if is_active { Color::white(if p.dark { 0.09 } else { 0.78 }) } else { p.surface };
            let pill_text = if is_active { p.accent_strong } else { p.ink_muted };
            g.fill_round(x + 162.0, y + 13.0, 26.0, 22.0, 11.0, pill_bg);
            g.num(&n.to_string(), x + 162.0, y + 13.0, 26.0, 22.0, 12.0, pill_text, 600, Align::Center);
        }
        h(hits, x, y, 200.0, 49.0, Action::Nav(*page));
        y += 56.0;
    }

    // Settings sits at the bottom; the "local mode" card was intentionally removed.
    let sy = H - 22.0 - 16.0 - 49.0;
    let is_active = app.page == Page::Settings;
    if is_active {
        g.fill_round(18.0, sy, 200.0, 49.0, 16.0, p.accent_soft);
    }
    let color = if is_active { p.accent_strong } else { p.ink_soft };
    g.glyph(glyph::SETTINGS, 29.0, sy + 14.0, 20.0, 20.0, 18.0, color);
    g.text("设置", 61.0, sy, 120.0, 49.0, 15.0, color, 600, Align::Left);
    h(hits, 18.0, sy, 200.0, 49.0, Action::Nav(Page::Settings));
    let ty = sy - 40.0;
    draw_chevron(g, 39.0, ty + 17.0, 9.0, 3, p.ink_muted);
    g.text("收起侧栏", 54.0, ty, 120.0, 34.0, 12.0, p.ink_muted, 500, Align::Left);
    h(hits, 18.0, ty, 200.0, 35.0, Action::ToggleSidebar);
}

fn draw_window_controls(app: &App, g: &Gfx, hits: &mut Vec<Hit>) {
    let p = &app.palette;
    let close_x = W - 20.0 - 35.0;
    let min_x = close_x - 7.0 - 35.0;
    let y = 19.0;
    g.line(min_x + 11.0, y + 15.0, min_x + 24.0, y + 15.0, p.ink_muted, 1.7);
    g.line(close_x + 11.0, y + 10.0, close_x + 24.0, y + 23.0, p.ink_muted, 1.7);
    g.line(close_x + 24.0, y + 10.0, close_x + 11.0, y + 23.0, p.ink_muted, 1.7);
    h(hits, min_x - 3.0, y - 3.0, 41.0, 35.0, Action::Minimize);
    h(hits, close_x - 3.0, y - 3.0, 41.0, 35.0, Action::Close);
}

pub fn draw_main(app: &App, g: &Gfx) -> Vec<Hit> {
    let p = &app.palette;
    let sbw = if app.sidebar_collapsed { SCW } else { SB };
    let dx = if app.sidebar_collapsed { -CONTENT_SHIFT } else { 0.0 };
    g.fill_rect(0.0, 0.0, W, H, p.main_bg);
    // A soft warm light in the upper-right corner of the main surface.
    g.fill_circle(W - 40.0, 8.0, 230.0, p.accent.alpha(if p.dark { 0.055 } else { 0.035 }));
    g.fill_rect(0.0, 0.0, sbw, H, p.sidebar);
    g.line(sbw - 1.0, 0.0, sbw - 1.0, H, p.line, 1.0);
    let mut hits = Vec::new();
    draw_sidebar(app, g, &mut hits);
    draw_window_controls(app, g, &mut hits);
    let page_start = hits.len();
    if dx != 0.0 {
        g.set_translation(dx, 0.0);
    }
    match app.page {
        Page::Today => draw_today(app, g, &mut hits),
        Page::Overview => draw_overview(app, g, &mut hits),
        Page::Presets => draw_presets(app, g, &mut hits),
        Page::Editor => draw_editor(app, g, &mut hits),
        Page::Once => draw_once(app, g, &mut hits),
        Page::Settings => draw_settings(app, g, &mut hits),
    }
    if dx != 0.0 {
        g.reset_transform();
        for hit in &mut hits[page_start..] {
            hit.rect.x += dx;
        }
    }
    // A short warm fade gives page changes a soft, iOS-like transition without moving hit targets.
    if app.data.settings.animations {
        if let Some(start) = app.page_anim_start {
            let t = (start.elapsed().as_secs_f32() / 0.21).clamp(0.0, 1.0);
            let alpha = (1.0 - t) * (1.0 - t) * 0.82;
            if alpha > 0.01 {
                g.fill_rect(sbw, 0.0, W - sbw, H, p.main_bg.alpha(alpha));
            }
        }
    }
    // Menus and popovers replace the clickable layer so an outside click simply closes them.
    if app.modal.is_some() {
        let mut mh = Vec::new();
        draw_modal(app, g, &mut mh);
        if dx != 0.0 { g.set_translation(dx, 0.0); }
        draw_toast(app, g);
        if dx != 0.0 { g.reset_transform(); }
        return mh;
    }
    if let Some(cal) = app.calendar {
        let mut ch = Vec::new();
        if dx != 0.0 { g.set_translation(dx, 0.0); }
        draw_calendar(app, g, cal, &mut ch);
        if dx != 0.0 {
            for hit in &mut ch { hit.rect.x += dx; }
        }
        draw_toast(app, g);
        if dx != 0.0 { g.reset_transform(); }
        return ch;
    }
    if app.overview_menu {
        let mut mh = Vec::new();
        if dx != 0.0 { g.set_translation(dx, 0.0); }
        let x = W - 48.0 - 48.0 - 206.0;
        let y = 154.0;
        g.soft_shadow(x, y, 206.0, 104.0, 18.0, p.dark);
        g.fill_round(x, y, 206.0, 104.0, 18.0, p.surface);
        g.stroke_round(x, y, 206.0, 104.0, 18.0, p.line, 1.0);
        g.text("＋  新建周期预设", x + 14.0, y + 12.0, 178.0, 32.0, 13.0, p.ink, 600, Align::Left);
        g.text("◷  新建一次性提醒", x + 14.0, y + 56.0, 178.0, 32.0, 13.0, p.ink, 600, Align::Left);
        h(&mut mh, x + 6.0, y + 8.0, 194.0, 40.0, Action::OverviewNewPreset);
        h(&mut mh, x + 6.0, y + 52.0, 194.0, 40.0, Action::OverviewNewOnce);
        if dx != 0.0 {
            for hit in &mut mh { hit.rect.x += dx; }
        }
        draw_toast(app, g);
        if dx != 0.0 { g.reset_transform(); }
        return mh;
    }
    if let Some(ed) = app.editor.as_ref() {
        if ed.sound_menu {
            let mut mh = Vec::new();
            if dx != 0.0 { g.set_translation(dx, 0.0); }
            let x = CX + 185.0;
            let y = 586.0;
            g.soft_shadow(x, y, 196.0, 176.0, 16.0, p.dark);
            g.fill_round(x, y, 196.0, 176.0, 16.0, p.surface);
            g.stroke_round(x, y, 196.0, 176.0, 16.0, p.line, 1.0);
            let names = ["清泉 · 轻铃声", "风铃 · 清亮铃声", "轻敲 · 木质短音", "书页 · 柔和翻页"];
            for i in 0..4 {
                let ry = y + 8.0 + i as f32 * 40.0;
                if ed.draft.sound as usize == i {
                    g.fill_round(x + 6.0, ry, 184.0, 36.0, 12.0, p.accent_soft);
                }
                g.text(names[i], x + 18.0, ry, 160.0, 36.0, 12.0, if ed.draft.sound as usize == i { p.accent_strong } else { p.ink_soft }, 600, Align::Left);
                h(&mut mh, x + 6.0, ry, 184.0, 36.0, Action::EditorSoundPick(i as u8));
            }
            if dx != 0.0 {
                for hit in &mut mh { hit.rect.x += dx; }
            }
            draw_toast(app, g);
            if dx != 0.0 { g.reset_transform(); }
            return mh;
        }
    }
    if dx != 0.0 { g.set_translation(dx, 0.0); }
    draw_toast(app, g);
    if dx != 0.0 { g.reset_transform(); }
    hits
}

fn draw_toast(app: &App, g: &Gfx) {
    let Some(t) = app.toast.as_ref() else { return };
    if std::time::Instant::now() >= t.until {
        return;
    }
    let p = &app.palette;
    let width = (text_w(&t.text, 13.0) + 44.0).clamp(160.0, 720.0);
    let x = 236.0 + (W - 236.0 - width) * 0.5;
    let y = H - 74.0;
    g.soft_shadow(x, y, width, 40.0, 20.0, p.dark);
    g.fill_round(x, y, width, 40.0, 20.0, p.accent_strong);
    g.text_trim(&t.text, x + 16.0, y, width - 32.0, 40.0, 13.0, Color::white(1.0), 600, Align::Center);
}

fn greeting(app: &App) -> &'static str {
    let hour = app.now.minute / 60;
    match hour {
        0..=4 => "夜深了",
        5..=8 => "早上好",
        9..=11 => "上午好",
        12..=13 => "中午好",
        14..=17 => "下午好",
        18..=22 => "晚上好",
        _ => "夜深了",
    }
}

fn eta_long(app: &App, abs: i64) -> String {
    let diff = abs - app.now.abs_minute();
    if diff <= 0 {
        return "就是现在".into();
    }
    if diff < 60 {
        return format!("还有 {} 分钟", diff);
    }
    let date = Date::from_days(abs.div_euclid(MINUTES_PER_DAY));
    if date == app.now.date {
        let hours = diff / 60;
        let mins = diff % 60;
        if hours < 8 {
            if mins == 0 {
                format!("还有 {} 小时", hours)
            } else {
                format!("还有 {} 小时 {} 分钟", hours, mins)
            }
        } else {
            format!("今天 {}", format_time(abs.rem_euclid(MINUTES_PER_DAY) as u16))
        }
    } else if date == app.now.date.add_days(1) {
        format!("明天 {}", format_time(abs.rem_euclid(MINUTES_PER_DAY) as u16))
    } else {
        format!("{} {}", date.relative_label(app.now.date), format_time(abs.rem_euclid(MINUTES_PER_DAY) as u16))
    }
}

fn eta_short(app: &App, abs: i64) -> String {
    let diff = abs - app.now.abs_minute();
    if diff <= 0 {
        "现在".into()
    } else if diff < 60 {
        format!("{} 分钟后", diff)
    } else {
        let date = Date::from_days(abs.div_euclid(MINUTES_PER_DAY));
        if date == app.now.date {
            format!("{} 小时后", (diff + 59) / 60)
        } else {
            date.relative_label(app.now.date)
        }
    }
}

struct HeroInfo {
    action: Action,
    title: String,
    message: String,
    time: String,
    day: String,
    eta: String,
    meta1: String,
    meta2: String,
    tone: u8,
    icon: IconKind,
}

fn current_hero(app: &App) -> Option<HeroInfo> {
    match app.next_item()? {
        NextItem::Preset(id, occ) => {
            let pr = app.data.preset(id)?;
            let period = pr.periods.iter().find(|p| occ.minute >= p.start && occ.minute <= p.end).map(|p| format!("{}–{}", format_time(p.start), format_time(p.end))).unwrap_or_default();
            let abs = occ.abs_minute();
            Some(HeroInfo {
                action: Action::OpenPreset(id),
                title: pr.name.clone(),
                message: pr.message.clone(),
                time: format_time(occ.minute),
                day: if occ.date == app.now.date { "今天".into() } else { occ.date.weekday_short().into() },
                eta: eta_long(app, abs),
                meta1: format!("{} · 每 {} 分钟", weekday_summary(&pr.weekdays), pr.interval_min),
                meta2: period,
                tone: pr.tone,
                icon: pr.icon,
            })
        }
        NextItem::Once(id) => {
            let o = app.data.once(id)?;
            let abs = o.date.days_since_epoch() * MINUTES_PER_DAY + o.minute as i64;
            Some(HeroInfo {
                action: Action::OpenOnce(id),
                title: o.title.clone(),
                message: if o.note.trim().is_empty() { "时间到了，记得处理这件事。".into() } else { o.note.clone() },
                time: format_time(o.minute),
                day: if o.date == app.now.date { "今天".into() } else { o.date.relative_label(app.now.date) },
                eta: eta_long(app, abs),
                meta1: "仅此一次".into(),
                meta2: format!("{} · {}", o.date.month_day(), o.date.weekday_short()),
                tone: 0,
                icon: IconKind::Ticket,
            })
        }
    }
}

struct AgendaEntry {
    source: PopupSource,
    abs: i64,
    title: String,
    meta: String,
    time: String,
    eta: String,
    tone: u8,
    icon: IconKind,
}

fn agenda_entries(app: &App, limit: usize) -> Vec<AgendaEntry> {
    let mut out = Vec::new();
    for pr in &app.data.presets {
        if let Some(occ) = next_occurrence(pr, app.now) {
            out.push(AgendaEntry {
                source: PopupSource::Recurring(pr.id),
                abs: occ.abs_minute(),
                title: pr.name.clone(),
                meta: format!("周期提醒 · {}", weekday_summary(&pr.weekdays)),
                time: format_time(occ.minute),
                eta: eta_short(app, occ.abs_minute()),
                tone: pr.tone,
                icon: pr.icon,
            });
        }
    }
    for o in app.data.upcoming_once() {
        let abs = o.date.days_since_epoch() * MINUTES_PER_DAY + o.minute as i64;
        out.push(AgendaEntry {
            source: PopupSource::Once(o.id),
            abs,
            title: o.title.clone(),
            meta: "一次性提醒 · 仅此一次".into(),
            time: format_time(o.minute),
            eta: eta_short(app, abs),
            tone: 0,
            icon: IconKind::Ticket,
        });
    }
    out.sort_by_key(|e| (e.abs, match e.source { PopupSource::Recurring(id) => id, PopupSource::Once(id) => id + 1_000_000 }));
    out.truncate(limit);
    out
}

pub struct TodayMetrics {
    pub card: Rect,
    pub input_y: f32,
    pub yesterday_y: f32,
    pub yesterday_visible: bool,
    pub scroll_top: f32,
    pub scroll_bottom: f32,
    pub scroll_h: f32,
    pub content_h: f32,
    pub max_scroll: f32,
    pub yesterday_count: usize,
    pub today_count: usize,
}

pub fn today_metrics(app: &App) -> TodayMetrics {
    let card = Rect::new(CX, TODAY_TOP, LEFT_W, TODAY_H);
    let input_y = card.y + 70.0;
    let yesterday_y = input_y + 55.0 + 14.0;
    let yest_unfinished = app.yesterday_unfinished();
    let yesterday_visible = app.view_date == app.now.date && app.data.settings.show_yesterday && !yest_unfinished.is_empty();
    let yesterday_count = if yesterday_visible && app.yesterday_expanded { yest_unfinished.len() } else { 0 };
    let today_count = app.today_unfinished(app.view_date).len();
    let scroll_top = if yesterday_visible { yesterday_y + 48.0 + 12.0 } else { input_y + 55.0 + 14.0 };
    let completed_y = card.y + card.h - 23.0 - 46.0;
    let scroll_bottom = completed_y - 12.0;
    let scroll_h = (scroll_bottom - scroll_top).max(0.0);
    let mut content_h = 0.0;
    if yesterday_count > 0 {
        content_h += yesterday_count as f32 * 58.0;
        if today_count > 0 {
            content_h += 34.0;
        }
    }
    if today_count > 0 {
        content_h += today_count as f32 * 59.0 + (today_count.saturating_sub(1)) as f32 * 10.0;
    }
    TodayMetrics {
        card,
        input_y,
        yesterday_y,
        yesterday_visible,
        scroll_top,
        scroll_bottom,
        scroll_h,
        content_h,
        max_scroll: (content_h - scroll_h).max(0.0),
        yesterday_count,
        today_count,
    }
}

pub fn today_wheel_at(app: &mut App, delta: i32, pt: Point) -> bool {
    if app.page != Page::Today {
        return false;
    }
    let m = today_metrics(app);
    if !m.card.contains(pt) || m.max_scroll <= 0.0 {
        return false;
    }
    let step = -(delta as f32 / 120.0) * 52.0;
    let next = (app.today_scroll + step).clamp(0.0, m.max_scroll);
    if (next - app.today_scroll).abs() > 0.01 {
        app.today_scroll = next;
        true
    } else {
        false
    }
}

fn draw_today(app: &App, g: &Gfx, hits: &mut Vec<Hit>) {
    let p = &app.palette;
    let d = app.view_date;
    let today = d == app.now.date;
    let is_past = d < app.now.date;

    // Eyebrow
    g.fill_circle(CX + 3.0, TOP + 7.0, 3.0, p.accent);
    let tag = if today { "今天" } else if is_past { "回顾" } else { "计划" };
    g.text(tag, CX + 12.0, TOP - 2.0, 70.0, 18.0, 11.5, p.accent_strong, 700, Align::Left);
    g.fill_circle(CX + 53.0, TOP + 7.0, 1.5, p.accent_strong.alpha(0.45));
    g.text(&format!("{} 年", d.year), CX + 62.0, TOP - 2.0, 100.0, 18.0, 11.5, p.ink_muted, 500, Align::Left);

    // Big date + weekday + day navigation
    g.num(&d.month_day(), CX, 70.0, 243.0, 70.0, 60.0, p.ink, 700, Align::Left);
    let badge_x = CX + 242.0;
    g.fill_round(badge_x, 96.0, 86.0, 34.0, 17.0, p.accent_soft);
    g.text(d.weekday_label(), badge_x, 96.0, 86.0, 34.0, 17.0, p.accent_strong, 700, Align::Center);
    h(hits, CX, 72.0, 240.0, 68.0, Action::DateTitle);
    h(hits, badge_x, 94.0, 88.0, 38.0, Action::DateTitle);
    let nav_x = badge_x + 86.0 + 14.0;
    let nav_y = 98.0;
    let nav_bg = p.surface;
    g.fill_round(nav_x, nav_y, 34.0, 34.0, 12.0, nav_bg);
    g.stroke_round(nav_x, nav_y, 34.0, 34.0, 12.0, p.line, 1.0);
    draw_chevron(g, nav_x + 17.0, nav_y + 17.0, 11.0, 3, p.ink_soft);
    h(hits, nav_x, nav_y, 34.0, 34.0, Action::DatePrev);
    let pill_x = nav_x + 39.0;
    g.fill_round(pill_x, nav_y, 64.0, 34.0, 12.0, p.accent_softer);
    g.stroke_round(pill_x, nav_y, 64.0, 34.0, 12.0, p.accent_line, 1.0);
    g.glyph(glyph::CALENDAR, pill_x + 7.0, nav_y + 8.0, 17.0, 17.0, 13.0, p.accent_strong);
    g.text("今天", pill_x + 25.0, nav_y, 39.0, 34.0, 12.0, p.accent_strong, 700, Align::Left);
    h(hits, pill_x, nav_y, 64.0, 34.0, Action::GoToday);
    let next_x = pill_x + 69.0;
    g.fill_round(next_x, nav_y, 34.0, 34.0, 12.0, nav_bg);
    g.stroke_round(next_x, nav_y, 34.0, 34.0, 12.0, p.line, 1.0);
    draw_chevron(g, next_x + 17.0, nav_y + 17.0, 11.0, 2, p.ink_soft);
    h(hits, next_x, nav_y, 34.0, 34.0, Action::DateNext);

    // Greeting
    let text = if today {
        let today_unf = app.today_unfinished(d);
        let imp = today_unf.iter().filter(|t| t.important).count();
        if today_unf.is_empty() {
            format!("{}，今天还没有待办，想到什么就记下来吧。", greeting(app))
        } else if imp > 0 {
            format!("{}，今天有 {} 件重要任务，慢慢来。", greeting(app), imp)
        } else {
            format!("{}，今天有 {} 件待办，按自己的节奏来。", greeting(app), today_unf.len())
        }
    } else if is_past {
        format!("正在回顾 {} 的清单。", d.full_label())
    } else {
        format!("提前安排 {} 的清单。", d.full_label())
    };
    g.text(&text, CX, 158.0, 690.0, 22.0, 15.0, p.ink_soft, 500, Align::Left);

    // Time + today's progress pills
    let status_right = W - 48.0 - 48.0;
    let sy = 114.0;
    let progress_w = 148.0;
    let px = status_right - progress_w;
    let clock_w = 116.0;
    let ckx = px - 10.0 - clock_w;
    g.soft_shadow(ckx, sy, clock_w, 58.0, 20.0, p.dark);
    g.fill_round(ckx, sy, clock_w, 58.0, 20.0, p.surface);
    g.stroke_round(ckx, sy, clock_w, 58.0, 20.0, p.line, 1.0);
    draw_clock_icon(g, ckx + 25.0, sy + 29.0, 8.5, p.ink_muted, 1.7);
    g.num(&format_time(app.now.minute), ckx + 42.0, sy, 70.0, 58.0, 25.0, p.ink, 600, Align::Left);
    g.soft_shadow(px, sy, progress_w, 58.0, 20.0, p.dark);
    g.fill_round(px, sy, progress_w, 58.0, 20.0, p.surface);
    g.stroke_round(px, sy, progress_w, 58.0, 20.0, p.line, 1.0);
    let today_tasks = app.data.day(app.now.date).map(|x| x.tasks.as_slice()).unwrap_or(&[]);
    let done_count = today_tasks.iter().filter(|t| t.done).count();
    let total_count = today_tasks.len();
    let ratio = if total_count > 0 { done_count as f32 / total_count as f32 } else { 0.0 };
    let (rcx, rcy) = (px + 30.0, sy + 29.0);
    g.stroke_circle(rcx, rcy, 17.0, p.surface_soft, 4.0);
    if ratio > 0.0 {
        g.arc(rcx, rcy, 17.0, -PI / 2.0, TAU * ratio, p.accent, 4.0);
    }
    g.num(&format!("{}/{}", done_count, total_count), rcx - 20.0, rcy - 10.0, 40.0, 20.0, 10.5, p.ink_soft, 600, Align::Center);
    g.text("今日进度", px + 56.0, sy + 11.0, 90.0, 17.0, 12.0, p.ink, 700, Align::Left);
    g.text(&format!("已完成 {} 项", done_count), px + 56.0, sy + 28.0, 95.0, 17.0, 10.3, p.ink_muted, 500, Align::Left);

    // ---------------- today's task card ----------------
    let m = today_metrics(app);
    let card = m.card;
    draw_card(g, app, card.x, card.y, card.w, card.h, 28.0);
    let inner_x = card.x + 27.0;
    let inner_w = card.w - 54.0;
    let head_y = card.y + 22.0;
    g.text("今日清单", inner_x, head_y, 100.0, 32.0, 21.0, p.ink, 700, Align::Left);
    let badge_text = if m.today_count == 0 { "全部完成".to_string() } else { format!("{} 项待完成", m.today_count) };
    let bw = text_w(&badge_text, 11.5) + 22.0;
    let bx = inner_x + 96.0;
    g.fill_round(bx, head_y + 4.0, bw, 25.0, 12.5, p.surface_soft);
    g.text(&badge_text, bx, head_y + 4.0, bw, 25.0, 11.5, p.ink_soft, 600, Align::Center);
    g.glyph(glyph::STAR, inner_x + inner_w - 180.0, head_y + 8.0, 15.0, 17.0, 12.0, p.ink_muted);
    g.text("标星的任务排在最前", inner_x + inner_w - 161.0, head_y, 161.0, 32.0, 11.5, p.ink_muted, 500, Align::Right);

    // Add-task field
    let add = Rect::new(inner_x, m.input_y, inner_w, 55.0);
    g.fill_round(add.x, add.y, add.w, add.h, 18.0, p.input_bg);
    g.stroke_round(add.x, add.y, add.w, add.h, 18.0, if app.focus == Focus::TaskInput { p.accent.alpha(0.65) } else { p.accent_line }, if app.focus == Focus::TaskInput { 1.4 } else { 1.0 });
    h(hits, add.x, add.y, add.w, add.h, Action::Focus(Focus::TaskInput));
    let plus = Rect::new(add.x + 10.0, add.y + 10.5, 34.0, 34.0);
    g.gradient_round(plus.x, plus.y, plus.w, plus.h, 12.0, p.hero1, p.hero2, false);
    draw_plus(g, plus.x + 17.0, plus.y + 17.0, 13.0, Color::white(1.0), 2.0);
    h(hits, plus.x - 2.0, plus.y - 2.0, plus.w + 4.0, plus.h + 4.0, Action::Focus(Focus::TaskInput));
    let plus_hit_index = hits.len() - 1;
    // The plus has its own action, added after the text focus region.
    hits[plus_hit_index].action = Action::Focus(Focus::TaskInput); // overwritten below with AddTask through separate region
    // We cannot invoke add through Focus, so add a dedicated small hit at the end.
    let task_text_x = add.x + 54.0;
    let key_rect = Rect::new(add.x + add.w - 59.0, add.y + 15.0, 48.0, 25.0);
    if app.task_input.is_empty() && app.focus != Focus::TaskInput {
        g.text("添加一条今天要做的事…", task_text_x, add.y, key_rect.x - task_text_x - 6.0, add.h, 14.0, p.ink_faint, 500, Align::Left);
    } else if !app.task_input.is_empty() {
        g.text_trim(&app.task_input, task_text_x, add.y, key_rect.x - task_text_x - 6.0, add.h, 14.2, p.ink, 500, Align::Left);
    }
    if app.focus == Focus::TaskInput {
        let cx = task_text_x + text_w(&app.task_input, 14.2) + 1.5;
        g.line(cx, add.y + 18.0, cx, add.y + 37.0, p.accent_strong, 1.6);
    }
    g.fill_round(key_rect.x, key_rect.y, key_rect.w, key_rect.h, 8.0, p.surface);
    g.stroke_round(key_rect.x, key_rect.y, key_rect.w, key_rect.h, 8.0, p.line, 1.0);
    g.num("Enter", key_rect.x, key_rect.y, key_rect.w, key_rect.h, 10.3, p.ink_muted, 600, Align::Center);
    hits.push(Hit { rect: Rect::new(add.x, add.y, add.w, add.h), action: Action::AddTask });
    // A click on the text area should focus, not add. Put a focus hit after the add task region;
    // the dedicated plus/key regions are re-added last so they still add immediately.
    h(hits, task_text_x - 8.0, add.y + 4.0, key_rect.x - task_text_x, add.h - 8.0, Action::Focus(Focus::TaskInput));
    h(hits, plus.x - 2.0, plus.y - 2.0, plus.w + 4.0, plus.h + 4.0, Action::AddTask);
    h(hits, key_rect.x, key_rect.y, key_rect.w, key_rect.h, Action::AddTask);
    let _ = plus_hit_index;

    // Yesterday's collapsed incoming list
    if m.yesterday_visible {
        let yr = Rect::new(inner_x, m.yesterday_y, inner_w, 48.0);
        g.fill_round(yr.x, yr.y, yr.w, yr.h, 16.0, p.surface_soft);
        g.stroke_round(yr.x, yr.y, yr.w, yr.h, 16.0, p.line_strong, 1.0);
        g.glyph(glyph::HISTORY, yr.x + 10.0, yr.y + 9.0, 30.0, 30.0, 16.0, p.ink_muted);
        g.text("昨日未完成", yr.x + 46.0, yr.y, 80.0, yr.h, 13.0, p.ink_soft, 700, Align::Left);
        let yc = app.yesterday_unfinished().len();
        g.fill_round(yr.x + 127.0, yr.y + 13.5, 23.0, 21.0, 10.5, p.accent_soft);
        g.num(&yc.to_string(), yr.x + 127.0, yr.y + 13.5, 23.0, 21.0, 11.5, p.accent_strong, 600, Align::Center);
        g.text(if app.yesterday_expanded { "已展开，点一下收起" } else { "已折叠，点开查看" }, yr.x + 157.0, yr.y, 240.0, yr.h, 11.5, p.ink_muted, 500, Align::Left);
        draw_chevron(g, yr.x + yr.w - 22.0, yr.y + 24.0, 11.0, if app.yesterday_expanded { 1 } else { 0 }, p.ink_muted);
        h(hits, yr.x, yr.y, yr.w, yr.h, Action::YesterdayToggle);
        if app.yesterday_expanded {
            let abx = yr.x + yr.w - 42.0 - 92.0;
            g.fill_round(abx, yr.y + 10.0, 92.0, 28.0, 10.0, p.accent_softer);
            g.text("全部移到今天", abx, yr.y + 10.0, 92.0, 28.0, 10.6, p.accent_strong, 700, Align::Center);
            h(hits, abx, yr.y + 8.0, 92.0, 32.0, Action::MoveAllYesterday);
        }
    }

    // ---------------- scrollable tasks ----------------
    let scroll = app.today_scroll.clamp(0.0, m.max_scroll);
    let clip_x = card.x + 19.0;
    let clip_w = card.w - 38.0;
    g.push_clip(clip_x, m.scroll_top, clip_w, m.scroll_h);
    let row_x = card.x + 27.0;
    let row_w = card.w - 54.0;
    let mut cy = m.scroll_top - scroll;
    let y_unfinished = if app.yesterday_expanded { app.yesterday_unfinished() } else { Vec::new() };
    let mut y_tasks = y_unfinished.clone();
    y_tasks.sort_by(|a, b| b.important.cmp(&a.important));
    for task in &y_tasks {
        let ry = cy;
        if ry + 50.0 > m.scroll_top - 1.0 && ry < m.scroll_bottom + 1.0 {
            let rr = Rect::new(row_x, ry, row_w, 50.0);
            g.fill_round(rr.x, rr.y, rr.w, rr.h, 16.0, p.surface_soft);
            let check_x = rr.x + rr.w - 12.0 - 34.0;
            let star_x = check_x - 7.0 - 35.0;
            let move_x = star_x - 8.0 - 66.0;
            let tw = (move_x - (rr.x + 16.0) - 6.0).max(30.0);
            g.text_trim(&task.text, rr.x + 16.0, rr.y, tw, rr.h, 13.5, p.ink_soft, 500, Align::Left);
            g.fill_round(move_x, rr.y + 11.0, 66.0, 28.0, 10.0, p.surface);
            g.stroke_round(move_x, rr.y + 11.0, 66.0, 28.0, 10.0, p.line, 1.0);
            g.text("移到今天", move_x, rr.y + 11.0, 66.0, 28.0, 10.6, p.accent_strong, 600, Align::Center);
            g.glyph(if task.important { glyph::STAR_FILL } else { glyph::STAR }, star_x, rr.y + 7.5, 35.0, 35.0, 19.0, if task.important { p.accent } else { p.ink_faint });
            g.stroke_circle(check_x + 17.0, rr.y + 25.0, 17.0, p.check_border, 1.8);
            g.glyph(glyph::CHECK, check_x + 5.0, rr.y + 13.0, 24.0, 24.0, 15.0, p.ink_faint);
            if ry + 25.0 >= m.scroll_top && ry + 25.0 <= m.scroll_bottom {
                h(hits, move_x, rr.y + 8.0, 66.0, 34.0, Action::YesterdayMove(task.id));
                h(hits, star_x, rr.y + 5.0, 38.0, 40.0, Action::YesterdayStar(task.id));
                h(hits, check_x - 2.0, rr.y + 6.0, 38.0, 38.0, Action::YesterdayDone(task.id));
            }
        }
        cy += 58.0;
    }
    let mut tasks = app.today_unfinished(app.view_date);
    tasks.sort_by(|a, b| b.important.cmp(&a.important));
    if !y_tasks.is_empty() && !tasks.is_empty() {
        cy += 14.0;
        g.fill_circle(row_x + 4.0, cy + 9.0, 2.5, p.accent);
        g.text("今天", row_x + 12.0, cy, 100.0, 18.0, 11.0, p.accent_strong, 700, Align::Left);
        cy += 20.0;
    }
    for task in &tasks {
        let ry = cy;
        if ry + 59.0 > m.scroll_top - 1.0 && ry < m.scroll_bottom + 1.0 {
            let rr = Rect::new(row_x, ry, row_w, 59.0);
            if task.important {
                g.fill_round(rr.x, rr.y, rr.w, rr.h, 18.0, p.accent_softer);
                g.stroke_round(rr.x, rr.y, rr.w, rr.h, 18.0, p.accent_line, 1.0);
            } else {
                g.fill_round(rr.x, rr.y, rr.w, rr.h, 18.0, if p.dark { Color::rgb(0x2f2925) } else { p.surface_soft });
            }
            let check_x = rr.x + rr.w - 12.0 - 34.0;
            let star_x = check_x - 8.0 - 35.0;
            let tw = (star_x - (rr.x + 18.0) - 8.0).max(30.0);
            g.text_trim(&task.text, rr.x + 18.0, rr.y, tw, rr.h, 15.5, p.ink, if task.important { 700 } else { 500 }, Align::Left);
            if task.important {
                g.fill_round(star_x, rr.y + 12.0, 35.0, 35.0, 12.0, p.accent.alpha(if p.dark { 0.10 } else { 0.085 }));
            }
            g.glyph(if task.important { glyph::STAR_FILL } else { glyph::STAR }, star_x, rr.y + 12.0, 35.0, 35.0, 19.0, if task.important { p.accent } else { p.ink_faint });
            g.stroke_circle(check_x + 17.0, rr.y + 29.5, 17.0, p.check_border, 1.8);
            g.glyph(glyph::CHECK, check_x + 5.0, rr.y + 17.5, 24.0, 24.0, 15.0, p.ink_faint);
            if ry + 30.0 >= m.scroll_top && ry + 30.0 <= m.scroll_bottom {
                h(hits, star_x - 2.0, rr.y + 8.0, 39.0, 43.0, Action::TaskStar(task.id));
                h(hits, check_x - 2.0, rr.y + 10.0, 38.0, 40.0, Action::TaskDone(task.id));
            }
        }
        cy += 69.0;
    }
    if tasks.is_empty() && y_tasks.is_empty() {
        g.text("今天还没有待办，先添加一条吧。", row_x + 4.0, m.scroll_top + 14.0, row_w - 8.0, 30.0, 13.0, p.ink_muted, 500, Align::Left);
    }
    g.pop_clip();
    // If content is taller than the viewport, show a small scroll hint at the bottom right.
    if m.max_scroll > 0.0 {
        let track_h = m.scroll_h - 8.0;
        let thumb_h = (track_h * m.scroll_h / m.content_h).clamp(28.0, track_h);
        let ty = m.scroll_top + 4.0 + (m.max_scroll - scroll) / m.max_scroll * (track_h - thumb_h);
        g.fill_round(card.x + card.w - 13.0, m.scroll_top + 4.0, 4.0, track_h, 2.0, p.line);
        g.fill_round(card.x + card.w - 13.0, ty, 4.0, thumb_h, 2.0, p.ink_faint.alpha(0.65));
    }

    // Completed summary row
    let completed = app.today_completed(app.view_date).len();
    let cr = Rect::new(inner_x, card.y + card.h - 23.0 - 46.0, inner_w, 46.0);
    g.fill_round(cr.x, cr.y, cr.w, cr.h, 15.0, p.sage_soft);
    g.fill_circle(cr.x + 24.0, cr.y + 23.0, 14.0, p.sage);
    draw_check(g, cr.x + 24.0, cr.y + 23.0, 14.0, Color::white(1.0), 2.2);
    g.text("已完成", cr.x + 46.0, cr.y, 55.0, cr.h, 13.0, p.ink_soft, 700, Align::Left);
    g.num(&format!("{} 项", completed), cr.x + 94.0, cr.y, 55.0, cr.h, 12.0, p.ink_muted, 600, Align::Left);
    g.text("展开查看", cr.x + cr.w - 94.0, cr.y, 64.0, cr.h, 11.5, p.ink_muted, 500, Align::Right);
    draw_chevron(g, cr.x + cr.w - 17.0, cr.y + 23.0, 10.0, 0, p.ink_muted);
    h(hits, cr.x, cr.y, cr.w, cr.h, Action::CompletedToggle);

    // ---------------- right column: next reminder + upcoming agenda ----------------
    let nx = RIGHT_X;
    let ny = TODAY_TOP;
    let nh = 309.0;
    if let Some(hero) = current_hero(app) {
        let tone = p.tone(hero.tone);
        g.soft_shadow(nx, ny, RIGHT_W, nh, 28.0, p.dark);
        g.fill_round(nx, ny, RIGHT_W, nh, 28.0, tone.pc_soft);
        // Decorative light rings kept fully inside the card.
        g.stroke_circle(nx + RIGHT_W - 62.0, ny + 52.0, 44.0, tone.pc_strong.alpha(0.16), 1.0);
        g.stroke_circle(nx + RIGHT_W - 62.0, ny + 52.0, 69.0, tone.pc_strong.alpha(0.08), 1.0);
        g.fill_round(nx + 24.0, ny + 22.0, 120.0, 30.0, 15.0, tone.pc_strong.alpha(0.12));
        draw_icon_kind(g, IconKind::Bell, nx + 42.0, ny + 37.0, 15.0, tone.pc_strong);
        g.text("下一次提醒", nx + 55.0, ny + 22.0, 92.0, 30.0, 11.5, tone.pc_strong, 700, Align::Left);
        g.text_trim(&hero.eta, nx + RIGHT_W - 24.0 - 140.0, ny + 22.0, 140.0, 30.0, 11.5, tone.pc_strong, 600, Align::Right);
        let tile = Rect::new(nx + 24.0, ny + 73.0, 58.0, 58.0);
        g.fill_round(tile.x, tile.y, tile.w, tile.h, 19.0, p.surface.alpha(0.55));
        draw_icon_kind(g, hero.icon, tile.x + 29.0, tile.y + 29.0, 29.0, tone.pc_strong);
        g.text_trim(&hero.title, nx + 96.0, ny + 71.0, RIGHT_W - 120.0, 32.0, 24.0, p.ink, 700, Align::Left);
        g.text_trim(&hero.message, nx + 96.0, ny + 104.0, RIGHT_W - 120.0, 20.0, 12.5, p.ink_soft, 500, Align::Left);
        g.num(&hero.time, nx + 24.0, ny + nh - 92.0, 150.0, 56.0, 45.0, p.ink, 600, Align::Left);
        let tw = text_w(&hero.time, 45.0);
        g.text(&hero.day, nx + 24.0 + tw + 8.0, ny + nh - 66.0, 46.0, 22.0, 11.5, tone.pc_strong, 600, Align::Left);
        g.text_trim(&hero.meta1, nx + RIGHT_W - 24.0 - 186.0, ny + nh - 78.0, 186.0, 18.0, 11.4, p.ink_soft, 500, Align::Right);
        g.text_trim(&hero.meta2, nx + RIGHT_W - 24.0 - 186.0, ny + nh - 57.0, 186.0, 18.0, 11.4, p.ink_soft, 500, Align::Right);
        h(hits, nx, ny, RIGHT_W, nh, hero.action);
    } else {
        g.fill_round(nx, ny, RIGHT_W, nh, 28.0, p.accent_soft);
        g.text("下一次提醒", nx + 25.0, ny + 28.0, 180.0, 28.0, 17.0, p.accent_strong, 700, Align::Left);
        g.text("今天没有更多提醒了。", nx + 25.0, ny + 92.0, RIGHT_W - 50.0, 32.0, 20.0, p.ink, 700, Align::Left);
        g.text("可以新建一个周期预设或一次性提醒。", nx + 25.0, ny + 132.0, RIGHT_W - 50.0, 24.0, 12.5, p.ink_soft, 500, Align::Left);
    }

    let ay = ny + nh + 19.0;
    let ah = TODAY_H - nh - 19.0;
    draw_card(g, app, nx, ay, RIGHT_W, ah, 28.0);
    g.text("接下来", nx + 24.0, ay + 19.0, 140.0, 30.0, 18.0, p.ink, 700, Align::Left);
    g.text("查看全部", nx + RIGHT_W - 24.0 - 86.0, ay + 19.0, 64.0, 30.0, 12.0, p.accent_strong, 600, Align::Right);
    draw_chevron(g, nx + RIGHT_W - 30.0, ay + 34.0, 9.0, 2, p.accent_strong);
    h(hits, nx + RIGHT_W - 24.0 - 88.0, ay + 14.0, 88.0, 40.0, Action::ViewAllAgenda);
    let entries = agenda_entries(app, 4);
    if entries.is_empty() {
        g.text("这里会列出你接下来的提醒。", nx + 24.0, ay + 92.0, RIGHT_W - 48.0, 30.0, 12.5, p.ink_muted, 500, Align::Left);
    }
    let mut ry = ay + 57.0;
    for (i, e) in entries.iter().enumerate() {
        let tone = p.tone(e.tone);
        let rr = Rect::new(nx + 20.0, ry, RIGHT_W - 40.0, 61.0);
        g.fill_round(rr.x + 4.0, ry + 11.0, 39.0, 39.0, 13.0, tone.pc_soft);
        draw_icon_kind(g, e.icon, rr.x + 23.5, ry + 30.5, 20.0, tone.pc_strong);
        g.text_trim(&e.title, rr.x + 55.0, ry + 4.0, 200.0, 27.0, 14.5, p.ink, 700, Align::Left);
        g.text_trim(&e.meta, rr.x + 55.0, ry + 29.0, 210.0, 21.0, 11.0, p.ink_muted, 500, Align::Left);
        g.num(&e.time, nx + RIGHT_W - 24.0 - 70.0, ry + 5.0, 70.0, 26.0, 16.0, p.ink, 600, Align::Right);
        g.text(&e.eta, nx + RIGHT_W - 24.0 - 92.0, ry + 29.0, 92.0, 21.0, 10.5, tone.pc_strong, 600, Align::Right);
        if i + 1 < entries.len() {
            g.line(nx + 24.0, ry + 61.0, nx + RIGHT_W - 24.0, ry + 61.0, p.line, 1.0);
        }
        let action = match e.source {
            PopupSource::Recurring(id) => Action::OpenPreset(id),
            PopupSource::Once(id) => Action::OpenOnce(id),
        };
        h(hits, nx + 20.0, ry, RIGHT_W - 40.0, 61.0, action);
        ry += 61.0;
    }
}

fn draw_overview(app: &App, g: &Gfx, hits: &mut Vec<Hit>) {
    let p = &app.palette;
    g.fill_circle(CX + 3.0, TOP + 7.0, 3.0, p.accent);
    g.text("提醒看板", CX + 12.0, TOP - 2.0, 100.0, 18.0, 11.5, p.accent_strong, 700, Align::Left);
    g.fill_circle(CX + 64.0, TOP + 7.0, 1.5, p.accent_strong.alpha(0.45));
    g.text("ALL REMINDERS", CX + 73.0, TOP - 2.0, 160.0, 18.0, 11.0, p.ink_muted, 500, Align::Left);
    g.text("提醒看板", CX, 68.0, 400.0, 58.0, 44.0, p.ink, 700, Align::Left);
    let pending = app.data.upcoming_once();
    let handled = app.data.once.iter().filter(|o| o.status == OnceStatus::Handled).count();
    let missed = app.data.once.iter().filter(|o| o.status == OnceStatus::Missed).count();
    g.text(&format!("一共 {} 个提醒：{} 个周期预设，{} 个即将到来的一次性提醒。点开任意一条即可查看或编辑。", app.data.presets.len() + pending.len(), app.data.presets.len(), pending.len()), CX, 126.0, 880.0, 22.0, 14.0, p.ink_soft, 500, Align::Left);

    let bx = W - 96.0 - 148.0;
    let by = 132.0;
    g.soft_shadow(bx, by, 148.0, 46.0, 16.0, p.dark);
    g.gradient_round(bx, by, 148.0, 46.0, 16.0, p.hero1, p.hero2, false);
    draw_plus(g, bx + 22.0, by + 23.0, 13.0, Color::white(1.0), 2.0);
    g.text("新建提醒", bx + 36.0, by, 90.0, 46.0, 14.0, Color::white(1.0), 700, Align::Left);
    draw_chevron(g, bx + 127.0, by + 23.0, 8.0, 0, Color::white(0.84));
    h(hits, bx, by, 148.0, 46.0, Action::OverviewNewMenu);

    let top = 190.0;
    let total_h = BOTTOM - top;
    let lw = 699.0;
    let rx = CX + lw + 18.0;
    let rw = CW - lw - 18.0;
    draw_card(g, app, CX, top, lw, total_h, 28.0);
    let ix = CX + 20.0;
    let iy = top + 20.0;
    g.fill_round(ix, iy, 30.0, 30.0, 10.0, p.accent_soft);
    draw_repeat_icon(g, ix + 15.0, iy + 15.0, 17.0, p.accent_strong);
    g.text("周期提醒", ix + 40.0, iy, 100.0, 30.0, 18.0, p.ink, 700, Align::Left);
    g.fill_round(ix + 118.0, iy + 3.5, 23.0, 23.0, 11.5, p.surface_soft);
    g.num(&app.data.presets.len().to_string(), ix + 118.0, iy + 3.5, 23.0, 23.0, 12.0, p.ink_soft, 600, Align::Center);
    let all = app.data.presets.len();
    let running = app.data.enabled_preset_count();
    let paused = all - running;
    let filter_labels = [format!("全部 {}", all), format!("运行中 {}", running), format!("已暂停 {}", paused)];
    let filter_w = [72.0f32, 82.0, 82.0];
    let filter_total: f32 = filter_w.iter().sum::<f32>() + 6.0;
    let fx = CX + lw - 20.0 - filter_total;
    g.fill_round(fx, iy + 0.5, filter_total, 33.0, 11.0, p.surface_soft);
    let mut fpx = fx + 3.0;
    for i in 0..3 {
        let active = app.overview_filter as usize == i;
        if active {
            g.fill_round(fpx, iy + 3.5, filter_w[i], 27.0, 9.0, p.surface);
        }
        g.text(&filter_labels[i], fpx, iy + 3.5, filter_w[i], 27.0, 10.5, if active { p.accent_strong } else { p.ink_muted }, 600, Align::Center);
        h(hits, fpx, iy + 2.0, filter_w[i], 30.0, Action::OverviewFilter(i as u8));
        fpx += filter_w[i];
    }

    let mut filtered: Vec<&Preset> = app.data.presets.iter().filter(|pr| match app.overview_filter {
        1 => pr.enabled,
        2 => !pr.enabled,
        _ => true,
    }).collect();
    let list_top = top + 65.0;
    let list_bottom = BOTTOM - 46.0;
    let list_h = list_bottom - list_top;
    let shown_count = filtered.len().min(5);
    let row_gap = 8.0;
    let row_h = if shown_count > 0 {
        ((list_h - row_gap * (shown_count.saturating_sub(1)) as f32) / shown_count as f32).clamp(92.0, 164.0)
    } else { 0.0 };
    if filtered.is_empty() {
        let msg = if app.overview_filter == 0 { "还没有周期预设。点左下角新建一个，或者先到「周期提醒」看看。" } else { "这个筛选下暂时没有预设。" };
        g.text(msg, ix + 10.0, top + 240.0, lw - 60.0, 30.0, 13.0, p.ink_muted, 500, Align::Center);
    }
    let mut ry = list_top;
    for pr in filtered.iter().take(shown_count) {
        let tone = p.tone(pr.tone);
        let rr = Rect::new(CX + 20.0, ry, lw - 40.0, row_h);
        g.fill_round(rr.x, rr.y, rr.w, rr.h, 18.0, p.surface_soft);
        let dim = if pr.enabled { 1.0 } else { 0.50 };
        let cy = rr.y + row_h * 0.5;
        g.fill_round(rr.x + 14.0, cy - 21.0, 42.0, 42.0, 14.0, tone.pc_soft.alpha(dim));
        draw_icon_kind(g, pr.icon, rr.x + 35.0, cy, 22.0, tone.pc_strong.alpha(dim));
        let top_line = cy - 28.0;
        let main_x = rr.x + 68.0;
        let chev_x = rr.x + rr.w - 17.0;
        let sw_x = chev_x - 7.0 - 44.0;
        let next_right = sw_x - 12.0;
        let next_x = next_right - 102.0;
        let main_w = (next_x - main_x - 12.0).max(100.0);
        g.text_trim(&pr.name, main_x, top_line, main_w, 23.0, 15.5, p.ink.alpha(dim), 700, Align::Left);
        let mut px = main_x + text_w(&pr.name, 15.5).min(main_w * 0.6) + 8.0;
        let day_label = weekday_summary(&pr.weekdays);
        let day_w = text_w(&day_label, 9.8) + 16.0;
        g.fill_round(px, top_line + 1.0, day_w, 21.0, 7.0, p.surface.alpha(dim));
        g.stroke_round(px, top_line + 1.0, day_w, 21.0, 7.0, p.line.alpha(dim), 1.0);
        g.text(&day_label, px, top_line + 1.0, day_w, 21.0, 9.8, p.ink_soft.alpha(dim), 600, Align::Center);
        px += day_w + 6.0;
        let int_label = format!("每 {} 分钟", pr.interval_min);
        let int_w = text_w(&int_label, 9.8) + 16.0;
        if px + int_w < next_x - 4.0 {
            g.fill_round(px, top_line + 1.0, int_w, 21.0, 7.0, tone.pc_soft.alpha(dim));
            g.stroke_round(px, top_line + 1.0, int_w, 21.0, 7.0, tone.pc_line.alpha(dim), 1.0);
            g.text(&int_label, px, top_line + 1.0, int_w, 21.0, 9.8, tone.pc_strong.alpha(dim), 600, Align::Center);
        }
        g.text_trim(&pr.message, main_x, top_line + 25.0, main_w, 16.0, 10.8, p.ink_muted.alpha(dim), 500, Align::Left);
        let times = pr.periods.iter().map(|x| format!("{}–{}", format_time(x.start), format_time(x.end))).collect::<Vec<_>>().join(" · ");
        g.text_trim(&times, main_x, top_line + 42.0, main_w, 16.0, 11.3, p.ink_soft.alpha(dim), 600, Align::Left);
        let occ = next_occurrence(pr, app.now);
        g.text(if pr.enabled { "下一次" } else { "状态" }, next_x, top_line + 1.0, 102.0, 12.0, 9.3, p.ink_muted.alpha(dim), 700, Align::Right);
        if let Some(o) = occ {
            g.num(&format_time(o.minute), next_x, top_line + 12.0, 102.0, 27.0, 24.0, p.ink.alpha(dim), 600, Align::Right);
            let next_sub = if o.date == app.now.date {
                format!("今天 · {}", eta_short(app, o.abs_minute()))
            } else {
                o.date.relative_label(app.now.date)
            };
            g.text(&next_sub, next_x, top_line + 40.0, 102.0, 15.0, 9.7, tone.pc_strong.alpha(dim), 600, Align::Right);
        } else if pr.enabled {
            g.num("—", next_x, top_line + 12.0, 102.0, 27.0, 24.0, p.ink_muted, 600, Align::Right);
            g.text("暂无可用时间段", next_x, top_line + 40.0, 102.0, 15.0, 9.5, p.ink_muted, 500, Align::Right);
        } else {
            g.text("已暂停", next_x, top_line + 14.0, 102.0, 22.0, 13.0, p.ink_muted.alpha(dim), 600, Align::Right);
            g.text("开启后按计划提醒", next_x, top_line + 40.0, 102.0, 15.0, 9.4, p.ink_muted, 500, Align::Right);
        }
        draw_switch(g, sw_x, cy - 13.0, pr.enabled, tone.pc, p.switch_off);
        if pr.enabled {
            g.glyph(glyph::CHEVRON_RIGHT, chev_x - 7.0, cy - 11.0, 18.0, 22.0, 12.0, p.ink_faint);
        }
        h(hits, rr.x, rr.y, rr.w, rr.h, Action::OpenPreset(pr.id));
        h(hits, sw_x - 3.0, cy - 19.0, 52.0, 38.0, Action::TogglePreset(pr.id));
        ry += row_h + row_gap;
    }
    let more_presets = filtered.len().saturating_sub(shown_count);
    let add_y = BOTTOM - 33.0;
    draw_plus(g, CX + 29.0, add_y + 9.0, 10.0, p.accent_strong, 1.8);
    g.text("新建周期预设", CX + 41.0, add_y - 2.0, 130.0, 22.0, 11.5, p.accent_strong, 700, Align::Left);
    h(hits, CX + 20.0, add_y - 7.0, 130.0, 30.0, Action::NewPreset);
    let hint = if more_presets > 0 { format!("还有 {} 个预设，请到「周期提醒」查看全部", more_presets) } else { "点击任意预设，查看或编辑详情".into() };
    g.text(&hint, CX + lw - 260.0, add_y - 2.0, 240.0, 22.0, 10.5, p.ink_muted, 500, Align::Right);

    // Right column: tone-coloured "next" card + one-time list.
    let nh = 155.0;
    g.soft_shadow(rx, top, rw, nh, 27.0, p.dark);
    let hero_now = current_hero(app);
    let hero_tone = hero_now.as_ref().map(|h| h.tone).unwrap_or(0);
    let hero_tone_color = p.tone(hero_tone);
    g.fill_round(rx, top, rw, nh, 27.0, hero_tone_color.pc_soft);
    g.stroke_circle(rx + rw - 62.0, top + 52.0, 44.0, hero_tone_color.pc_strong.alpha(0.16), 1.0);
    g.stroke_circle(rx + rw - 62.0, top + 52.0, 69.0, hero_tone_color.pc_strong.alpha(0.08), 1.0);
    if let Some(hero) = hero_now {
        g.fill_circle(rx + 26.0, top + 30.0, 3.0, hero_tone_color.pc_strong);
        g.text("下一次提醒", rx + 37.0, top + 20.0, 170.0, 22.0, 11.0, hero_tone_color.pc_strong, 700, Align::Left);
        g.fill_round(rx + rw - 108.0, top + 17.0, 84.0, 26.0, 13.0, hero_tone_color.pc_strong.alpha(0.12));
        g.text_trim(&hero.eta, rx + rw - 108.0, top + 17.0, 84.0, 26.0, 9.6, hero_tone_color.pc_strong, 600, Align::Center);
        g.fill_round(rx + 22.0, top + 61.0, 44.0, 44.0, 15.0, p.surface.alpha(0.55));
        draw_icon_kind(g, hero.icon, rx + 44.0, top + 83.0, 23.0, hero_tone_color.pc_strong);
        g.text_trim(&hero.title, rx + 77.0, top + 57.0, 240.0, 27.0, 19.0, p.ink, 700, Align::Left);
        g.text_trim(&hero.meta1, rx + 77.0, top + 82.0, 240.0, 18.0, 10.2, p.ink_soft, 500, Align::Left);
        g.num(&hero.time, rx + rw - 140.0, top + 58.0, 118.0, 42.0, 34.0, p.ink, 600, Align::Right);
        g.text(&hero.day, rx + rw - 140.0, top + 101.0, 118.0, 15.0, 9.5, hero_tone_color.pc_strong, 600, Align::Right);
        h(hits, rx, top, rw, nh, hero.action);
    } else {
        g.text("下一次提醒", rx + 22.0, top + 20.0, 200.0, 22.0, 11.0, hero_tone_color.pc_strong, 700, Align::Left);
        g.text("暂无即将到来的提醒", rx + 22.0, top + 68.0, rw - 44.0, 30.0, 19.0, p.ink, 700, Align::Left);
    }

    let oy = top + nh + 16.0;
    let oh = BOTTOM - oy;
    draw_card(g, app, rx, oy, rw, oh, 28.0);
    let blue = p.tones[3];
    g.fill_round(rx + 18.0, oy + 18.0, 30.0, 30.0, 10.0, blue.pc_soft);
    g.glyph(glyph::CALENDAR, rx + 25.0, oy + 25.0, 16.0, 16.0, 14.0, blue.pc_strong);
    g.text("一次性提醒", rx + 56.0, oy + 18.0, 110.0, 30.0, 18.0, p.ink, 700, Align::Left);
    g.fill_round(rx + 166.0, oy + 21.5, 23.0, 23.0, 11.5, p.surface_soft);
    g.num(&pending.len().to_string(), rx + 166.0, oy + 21.5, 23.0, 23.0, 12.0, p.ink_soft, 600, Align::Center);
    let hist = format!("已处理 {} · 已错过 {}", handled, missed);
    g.text(&hist, rx + rw - 24.0 - 118.0, oy + 18.0, 118.0, 30.0, 10.0, p.ink_muted, 500, Align::Right);
    draw_chevron(g, rx + rw - 25.0, oy + 33.0, 8.0, 2, p.ink_muted);
    h(hits, rx + rw - 24.0 - 132.0, oy + 14.0, 132.0, 38.0, Action::OverviewHistory);
    let row_top = oy + 58.0;
    let row_bottom = oy + oh - 15.0;
    let one_gap = 7.0;
    let one_h = 62.0;
    let max_rows = (((row_bottom - row_top) + one_gap) / (one_h + one_gap)).floor().max(1.0) as usize;
    let overflow = pending.len().saturating_sub(max_rows);
    let visible = pending.len().min(if overflow > 0 { max_rows.saturating_sub(1).max(1) } else { max_rows });
    if pending.is_empty() {
        g.text("还没有一次性提醒", rx + 24.0, oy + 170.0, rw - 48.0, 30.0, 17.0, p.ink, 700, Align::Center);
        g.text("重要时刻，只提醒这一次。", rx + 24.0, oy + 204.0, rw - 48.0, 24.0, 12.0, p.ink_muted, 500, Align::Center);
        let cbx = rx + rw * 0.5 - 74.0;
        g.fill_round(cbx, oy + 248.0, 148.0, 40.0, 14.0, p.accent_softer);
        g.text("＋ 新建一条", cbx, oy + 248.0, 148.0, 40.0, 12.5, p.accent_strong, 700, Align::Center);
        h(hits, cbx, oy + 248.0, 148.0, 40.0, Action::OverviewNewOnce);
    }
    let mut yy = row_top;
    for o in pending.iter().take(visible) {
        let rel = o.date.relative_label(app.now.date);
        let is_today = o.date == app.now.date;
        if is_today {
            g.fill_round(rx + 18.0, yy, rw - 36.0, one_h, 16.0, p.accent_softer);
            g.stroke_round(rx + 18.0, yy, rw - 36.0, one_h, 16.0, p.accent_line, 1.0);
        } else {
            g.fill_round(rx + 18.0, yy, rw - 36.0, one_h, 16.0, p.surface_soft);
        }
        g.fill_round(rx + 28.0, yy + 14.5, 33.0, 33.0, 12.0, p.tones[0].pc_soft);
        draw_icon_kind(g, IconKind::Ticket, rx + 44.5, yy + 31.0, 18.0, p.tones[0].pc_strong);
        g.text(&rel, rx + 71.0, yy + 12.0, 50.0, 13.0, 9.3, if is_today { p.accent_strong } else { p.ink_muted }, 600, Align::Left);
        g.num(&format_time(o.minute), rx + 71.0, yy + 25.0, 54.0, 25.0, 17.0, p.ink, 600, Align::Left);
        g.text_trim(&o.title, rx + 128.0, yy + 9.0, rw - 128.0 - 18.0 - 30.0, 24.0, 13.0, p.ink, 700, Align::Left);
        g.text_trim(&format!("{} · {}", o.date.month_day(), o.date.weekday_short()), rx + 128.0, yy + 33.0, rw - 128.0 - 18.0 - 14.0, 18.0, 9.6, p.ink_muted, 500, Align::Left);
        draw_chevron(g, rx + rw - 33.0, yy + 31.0, 8.0, 2, p.ink_faint);
        h(hits, rx + 18.0, yy, rw - 36.0, one_h, Action::OpenOnce(o.id));
        yy += one_h + one_gap;
    }
    if overflow > 0 {
        g.text(&format!("还有 {} 条，到「一次性提醒」查看全部", overflow), rx + 24.0, oy + oh - 34.0, rw - 48.0, 20.0, 10.3, p.ink_muted, 500, Align::Right);
        h(hits, rx + 24.0, oy + oh - 38.0, rw - 48.0, 27.0, Action::Nav(Page::Once));
    }
}
fn draw_presets(app: &App, g: &Gfx, hits: &mut Vec<Hit>) {
    let p = &app.palette;
    g.fill_circle(CX + 3.0, TOP + 7.0, 3.0, p.accent);
    g.text("周期提醒", CX + 12.0, TOP - 2.0, 100.0, 18.0, 11.5, p.accent_strong, 700, Align::Left);
    g.fill_circle(CX + 64.0, TOP + 7.0, 1.5, p.accent_strong.alpha(0.45));
    g.text("REPEATED", CX + 73.0, TOP - 2.0, 160.0, 18.0, 11.0, p.ink_muted, 500, Align::Left);
    g.text("周期提醒", CX, 68.0, 400.0, 58.0, 44.0, p.ink, 700, Align::Left);
    g.text("把重复的小事交给此刻：选好星期、时间段与间隔，到点轻轻提醒你。", CX, 126.0, 760.0, 22.0, 14.0, p.ink_soft, 500, Align::Left);
    let bx = W - 96.0 - 152.0;
    let by = 132.0;
    g.soft_shadow(bx, by, 152.0, 46.0, 16.0, p.dark);
    g.gradient_round(bx, by, 152.0, 46.0, 16.0, p.hero1, p.hero2, false);
    draw_plus(g, bx + 26.0, by + 23.0, 13.0, Color::white(1.0), 2.0);
    g.text("新建预设", bx + 40.0, by, 100.0, 46.0, 14.0, Color::white(1.0), 700, Align::Left);
    h(hits, bx, by, 152.0, 46.0, Action::NewPreset);

    let view = Rect::new(CX - 2.0, 190.0, CW + 4.0, BOTTOM - 190.0);
    let gap = 18.0;
    let tile_w = (CW - gap) / 2.0;
    let tile_h = 342.0;
    let total_tiles = app.data.presets.len() + 1;
    let rows = (total_tiles + 1) / 2;
    let content_h = rows as f32 * tile_h + (rows.saturating_sub(1)) as f32 * gap;
    let max_scroll = (content_h - view.h).max(0.0);
    let scroll = app.presets_scroll.clamp(0.0, max_scroll);
    g.push_clip(view.x, view.y, view.w, view.h);
    for (i, pr) in app.data.presets.iter().enumerate() {
        let col = i % 2;
        let row = i / 2;
        let x = CX + col as f32 * (tile_w + gap);
        let y = view.y + row as f32 * (tile_h + gap) - scroll;
        if y + tile_h < view.y || y > view.y + view.h {
            continue;
        }
        draw_preset_tile(app, g, hits, pr, x, y, tile_w, tile_h, view);
    }
    // The "+" tile occupies the next slot, completing the default 2×2 grid.
    let ai = app.data.presets.len();
    let ax = CX + (ai % 2) as f32 * (tile_w + gap);
    let ay = view.y + (ai / 2) as f32 * (tile_h + gap) - scroll;
    if ay + tile_h >= view.y && ay <= view.y + view.h {
        g.fill_round(ax, ay, tile_w, tile_h, 28.0, p.surface.alpha(0.72));
        g.stroke_round(ax, ay, tile_w, tile_h, 28.0, p.line_strong, 1.2);
        let cx = ax + tile_w * 0.5;
        let cy = ay + tile_h * 0.5 - 22.0;
        g.fill_circle(cx, cy, 30.0, p.accent_soft);
        draw_plus(g, cx, cy, 18.0, p.accent_strong, 2.2);
        g.text("新建周期预设", ax, cy + 46.0, tile_w, 30.0, 18.0, p.ink, 700, Align::Center);
        g.text("添加一个新的提醒节奏", ax, cy + 80.0, tile_w, 22.0, 12.5, p.ink_muted, 500, Align::Center);
        h_clip(hits, ax, ay, tile_w, tile_h, view, Action::NewPreset);
    }
    g.pop_clip();
    if max_scroll > 0.0 {
        let track_h = view.h - 20.0;
        let thumb_h = (track_h * view.h / content_h).clamp(44.0, track_h);
        let ty = view.y + 10.0 + (scroll / max_scroll) * (track_h - thumb_h);
        g.fill_round(CX + CW - 4.0, view.y + 10.0, 4.0, track_h, 2.0, p.line);
        g.fill_round(CX + CW - 4.0, ty, 4.0, thumb_h, 2.0, p.ink_faint.alpha(0.6));
    }
}

fn sound_name(i: u8) -> &'static str {
    match i {
        0 => "清泉",
        1 => "风铃",
        2 => "轻敲",
        3 => "书页",
        _ => "清泉",
    }
}

fn preset_next_text(app: &App, pr: &Preset) -> String {
    if !pr.enabled {
        return "已暂停 · 开启后按计划提醒".into();
    }
    match next_occurrence(pr, app.now) {
        Some(o) => {
            let day = if o.date == app.now.date { "今天".to_string() } else { o.date.relative_label(app.now.date) };
            format!("下次 · {} {}", day, format_time(o.minute))
        }
        None => "暂无可用时间段".into(),
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_preset_tile(app: &App, g: &Gfx, hits: &mut Vec<Hit>, pr: &Preset, x: f32, y: f32, w: f32, h: f32, view: Rect) {
    let p = &app.palette;
    let tone = p.tone(pr.tone);
    let dim = if pr.enabled { 1.0 } else { 0.50 };
    g.soft_shadow(x, y, w, h, 28.0, p.dark);
    g.fill_round(x, y, w, h, 28.0, p.surface);
    g.stroke_round(x, y, w, h, 28.0, p.line, 1.0);
    h_clip(hits, x, y, w, h, view, Action::OpenPreset(pr.id));
    // Header
    g.fill_round(x + 26.0, y + 25.0, 50.0, 50.0, 16.0, tone.pc_soft.alpha(dim));
    draw_icon_kind(g, pr.icon, x + 51.0, y + 50.0, 25.0, tone.pc_strong.alpha(dim));
    g.text_trim(&pr.name, x + 89.0, y + 22.0, w - 180.0, 28.0, 19.0, p.ink.alpha(dim), 700, Align::Left);
    let desc = format!("每 {} 分钟 · {}", pr.interval_min, if pr.icon == IconKind::Droplet || pr.icon == IconKind::Cup { "喝一杯水" } else if pr.icon == IconKind::Eye { "眺望 20 秒" } else if pr.icon == IconKind::Activity { "起来动一动" } else { "到点提醒" });
    g.text_trim(&desc, x + 89.0, y + 51.0, w - 180.0, 20.0, 12.5, p.ink_soft.alpha(dim), 500, Align::Left);
    let sw_x = x + w - 26.0 - 48.0;
    draw_switch(g, sw_x, y + 34.0, pr.enabled, tone.pc, p.switch_off);
    h_clip(hits, sw_x - 4.0, y + 29.0, 56.0, 38.0, view, Action::TogglePreset(pr.id));
    // Weekday row
    let row1 = y + 92.0;
    g.text("重复星期", x + 26.0, row1, 52.0, 28.0, 11.0, p.ink_muted.alpha(dim), 600, Align::Left);
    let dx = x + 88.0;
    for i in 0..7 {
        let cx = dx + 14.0 + i as f32 * 34.0;
        let on = pr.weekdays[i];
        if on {
            g.fill_circle(cx, row1 + 14.0, 14.0, tone.pc_soft.alpha(dim));
        } else {
            g.fill_circle(cx, row1 + 14.0, 14.0, p.surface_soft);
        }
        g.text(WEEKDAY_CH[i], cx - 14.0, row1, 28.0, 28.0, 11.5, if on { tone.pc_strong.alpha(dim) } else { p.ink_faint.alpha(dim) }, 700, Align::Center);
    }
    g.text(&weekday_summary(&pr.weekdays), dx + 246.0, row1, 90.0, 28.0, 11.0, p.ink_muted.alpha(dim), 500, Align::Left);
    // Time segments row
    let row2 = y + 132.0;
    g.text("时间段", x + 26.0, row2, 52.0, 28.0, 11.0, p.ink_muted.alpha(dim), 600, Align::Left);
    let mut cx = dx;
    let available_right = x + w - 26.0;
    let mut drawn = 0;
    for seg in &pr.periods {
        let txt = format!("{}–{}", format_time(seg.start), format_time(seg.end));
        let cw = text_w(&txt, 12.0) + 20.0;
        if cx + cw > available_right - 4.0 || drawn == 3 {
            break;
        }
        g.fill_round(cx, row2, cw, 28.0, 10.0, p.surface_soft.alpha(dim));
        g.num(&txt, cx, row2, cw, 28.0, 12.0, p.ink_soft.alpha(dim), 600, Align::Center);
        cx += cw + 6.0;
        drawn += 1;
    }
    if pr.periods.len() > drawn {
        g.text(&format!("+{}", pr.periods.len() - drawn), cx + 4.0, row2, 40.0, 28.0, 11.0, p.ink_muted, 600, Align::Left);
    }
    // Message strip
    let my = y + 175.0;
    g.fill_round(x + 26.0, my, w - 52.0, 37.0, 14.0, p.surface_soft);
    g.fill_circle(x + 38.0, my + 18.5, 5.5, tone.pc_soft.alpha(dim));
    g.fill_circle(x + 38.0, my + 18.5, 2.0, tone.pc.alpha(dim));
    g.text_trim(&pr.message, x + 49.0, my, w - 88.0, 37.0, 12.0, p.ink_soft.alpha(dim), 500, Align::Left);
    // Footer
    let line_y = y + h - 51.0;
    g.line(x + 26.0, line_y, x + w - 26.0, line_y, p.line, 1.0);
    let fy = y + h - 38.0;
    if pr.enabled {
        draw_icon_kind(g, IconKind::Bell, x + 34.0, fy + 11.0, 13.0, tone.pc_strong.alpha(dim));
    } else {
        g.line(x + 31.0, fy + 4.0, x + 31.0, fy + 18.0, tone.pc_strong.alpha(dim), 2.0);
        g.line(x + 37.0, fy + 4.0, x + 37.0, fy + 18.0, tone.pc_strong.alpha(dim), 2.0);
    }
    g.text_trim(&preset_next_text(app, pr), x + 47.0, fy, 230.0, 22.0, 11.5, if pr.enabled { tone.pc_strong.alpha(dim) } else { p.ink_muted }, 600, Align::Left);
    let del_x = x + w - 26.0 - 48.0;
    let edit_x = del_x - 10.0 - 50.0;
    let sound_x = edit_x - 8.0 - 66.0;
    g.glyph(glyph::VOLUME, sound_x - 2.0, fy - 1.0, 16.0, 22.0, 12.0, p.ink_muted);
    g.text(sound_name(pr.sound), sound_x + 15.0, fy, 52.0, 22.0, 11.0, p.ink_muted, 500, Align::Left);
    g.text("编辑", edit_x, fy, 32.0, 22.0, 12.0, p.ink_soft.alpha(dim), 600, Align::Left);
    draw_chevron(g, edit_x + 38.0, fy + 11.0, 8.0, 2, p.ink_soft.alpha(dim));
    g.glyph(glyph::DELETE, del_x - 2.0, fy - 1.0, 16.0, 22.0, 12.5, p.danger);
    g.text("删除", del_x + 15.0, fy, 35.0, 22.0, 11.5, p.danger, 600, Align::Left);
    h_clip(hits, edit_x - 5.0, fy - 4.0, 58.0, 30.0, view, Action::OpenPreset(pr.id));
    h_clip(hits, del_x - 6.0, fy - 4.0, 58.0, 30.0, view, Action::DeletePreset(pr.id));
}

pub fn presets_wheel_at(app: &mut App, delta: i32, pt: Point) -> bool {
    if app.page != Page::Presets || pt.x < CX || pt.x > CX + CW || pt.y < 190.0 || pt.y > BOTTOM {
        return false;
    }
    let total_tiles = app.data.presets.len() + 1;
    let rows = (total_tiles + 1) / 2;
    let content_h = rows as f32 * 342.0 + (rows.saturating_sub(1)) as f32 * 18.0;
    let max_scroll = (content_h - (BOTTOM - 190.0)).max(0.0);
    if max_scroll <= 0.0 {
        return false;
    }
    let step = -(delta as f32 / 120.0) * 78.0;
    let next = (app.presets_scroll + step).clamp(0.0, max_scroll);
    if (next - app.presets_scroll).abs() > 0.01 {
        app.presets_scroll = next;
        true
    } else {
        false
    }
}
fn draw_editor(app: &App, g: &Gfx, hits: &mut Vec<Hit>) {
    let p = &app.palette;
    let Some(ed) = app.editor.as_ref() else { return };
    let draft = &ed.draft;
    let tone = p.tone(draft.tone);
    let editing = ed.editing_id.is_some();
    let return_label = match ed.return_page {
        Page::Overview => "提醒看板",
        Page::Presets => "周期提醒",
        Page::Today => "今日",
        Page::Once => "一次性提醒",
        _ => "返回",
    };
    // Back line + page heading
    g.line(CX + 4.0, 65.0, CX + 10.0, 60.0, p.ink_muted, 1.6);
    g.line(CX + 4.0, 65.0, CX + 10.0, 70.0, p.ink_muted, 1.6);
    g.text(&format!("返回{}", return_label), CX + 16.0, 52.0, 180.0, 26.0, 12.0, p.ink_muted, 600, Align::Left);
    h(hits, CX, 47.0, 180.0, 32.0, Action::EditorBack);
    g.fill_circle(CX + 3.0, 87.0, 3.0, p.accent);
    g.text("周期提醒", CX + 12.0, 78.0, 80.0, 18.0, 11.5, p.accent_strong, 700, Align::Left);
    g.fill_circle(CX + 61.0, 87.0, 1.5, p.accent_strong.alpha(0.45));
    g.text(if editing { "编辑预设" } else { "新建预设" }, CX + 70.0, 78.0, 100.0, 18.0, 11.0, p.ink_muted, 500, Align::Left);
    g.fill_round(CX, 103.0, 48.0, 48.0, 15.0, tone.pc_soft);
    draw_icon_kind(g, draft.icon, CX + 24.0, 127.0, 25.0, tone.pc_strong);
    let title = if draft.name.trim().is_empty() { if editing { "未命名预设" } else { "新建周期预设" } } else { &draft.name };
    g.text_trim(title, CX + 61.0, 97.0, 680.0, 54.0, 42.0, p.ink, 700, Align::Left);
    g.text(if editing { "把提醒调成你舒服的节奏，保存后立即生效。" } else { "给新的提醒节奏起个名字，保存后开始生效。" }, CX + 61.0, 151.0, 780.0, 22.0, 14.0, p.ink_soft, 500, Align::Left);
    let pill_x = W - 96.0 - 148.0;
    let pill_y = 116.0;
    g.fill_round(pill_x, pill_y, 148.0, 44.0, 16.0, p.surface);
    g.stroke_round(pill_x, pill_y, 148.0, 44.0, 16.0, p.line, 1.0);
    g.text(if draft.enabled { "已启用" } else { "已停用" }, pill_x + 15.0, pill_y, 70.0, 44.0, 12.5, p.ink_soft, 600, Align::Left);
    draw_switch(g, pill_x + 148.0 - 14.0 - 48.0, pill_y + 8.0, draft.enabled, tone.pc, p.switch_off);
    h(hits, pill_x, pill_y, 148.0, 44.0, Action::EditorToggleEnabled);

    let top = 186.0;
    let card_h = BOTTOM - top;
    let lw = 784.0;
    let rx = CX + lw + 22.0;
    draw_card(g, app, CX, top, lw, card_h, 28.0);
    draw_card(g, app, rx, top, 390.0, card_h, 28.0);
    let fx = CX + 28.0;
    let fw = lw - 56.0;
    let field_x = CX + 117.0;
    let field_w = CX + lw - 28.0 - field_x;
    let mut y = top + 22.0;
    // Name + message
    g.text("预设名称", fx, y, 74.0, 43.0, 11.5, p.ink_muted, 600, Align::Left);
    let f = Rect::new(field_x, y, field_w, 43.0);
    let focus_name = app.focus == Focus::EditorName;
    g.fill_round(f.x, f.y, f.w, f.h, 14.0, p.input_bg);
    g.stroke_round(f.x, f.y, f.w, f.h, 14.0, if focus_name { tone.pc.alpha(0.65) } else { p.line }, if focus_name { 1.4 } else { 1.0 });
    g.glyph(glyph::EDIT, f.x + 12.0, f.y + 13.0, 16.0, 16.0, 13.0, p.ink_muted);
    if draft.name.is_empty() && !focus_name {
        g.text("给预设起个名字", f.x + 38.0, f.y, f.w - 52.0, f.h, 13.5, p.ink_faint, 500, Align::Left);
    } else if !draft.name.is_empty() {
        g.text_trim(&draft.name, f.x + 38.0, f.y, f.w - 52.0, f.h, 14.0, p.ink, 500, Align::Left);
    }
    if focus_name {
        let cx = f.x + 38.0 + text_w(&draft.name, 14.0) + 1.5;
        g.line(cx, f.y + 12.0, cx, f.y + 31.0, tone.pc_strong, 1.6);
    }
    h(hits, f.x, f.y, f.w, f.h, Action::Focus(Focus::EditorName));
    y += 53.0;
    g.text("提醒内容", fx, y, 74.0, 43.0, 11.5, p.ink_muted, 600, Align::Left);
    let f = Rect::new(field_x, y, field_w, 43.0);
    let focus_msg = app.focus == Focus::EditorMessage;
    g.fill_round(f.x, f.y, f.w, f.h, 14.0, p.input_bg);
    g.stroke_round(f.x, f.y, f.w, f.h, 14.0, if focus_msg { tone.pc.alpha(0.65) } else { p.line }, if focus_msg { 1.4 } else { 1.0 });
    if draft.message.is_empty() && !focus_msg {
        g.text("接下来想对自己说什么？", f.x + 14.0, f.y, f.w - 28.0, f.h, 13.5, p.ink_faint, 500, Align::Left);
    } else if !draft.message.is_empty() {
        g.text_trim(&draft.message, f.x + 14.0, f.y, f.w - 28.0, f.h, 14.0, p.ink, 500, Align::Left);
    }
    if focus_msg {
        let cx = f.x + 14.0 + text_w(&draft.message, 14.0) + 1.5;
        g.line(cx, f.y + 12.0, cx, f.y + 31.0, tone.pc_strong, 1.6);
    }
    h(hits, f.x, f.y, f.w, f.h, Action::Focus(Focus::EditorMessage));
    y += 43.0 + 17.0;
    g.line(fx, y, fx + fw, y, p.line, 1.0);
    y += 15.0;
    // Weekdays
    g.text("重复星期", fx, y, 74.0, 31.0, 11.5, p.ink_muted, 600, Align::Left);
    let days_x = field_x;
    for i in 0..7 {
        let cx = days_x + 15.5 + i as f32 * 37.0;
        let on = draft.weekdays[i];
        g.fill_circle(cx, y + 15.5, 15.5, if on { tone.pc_soft } else { p.surface_soft });
        if on { g.stroke_circle(cx, y + 15.5, 15.5, tone.pc_line, 1.0); }
        g.text(WEEKDAY_CH[i], cx - 15.5, y, 31.0, 31.0, 12.0, if on { tone.pc_strong } else { p.ink_muted }, 700, Align::Center);
        h(hits, cx - 17.0, y - 1.0, 34.0, 33.0, Action::EditorWeekday(i));
    }
    let qx = days_x + 7.0 * 37.0 + 2.0;
    let quick_w = [54.0f32, 44.0, 44.0];
    let quick_total: f32 = quick_w.iter().sum::<f32>() + 6.0;
    g.fill_round(qx, y + 1.0, quick_total, 29.0, 10.0, p.surface_soft);
    let active_quick = if draft.weekdays == [true, true, true, true, true, false, false] { Some(0) } else if draft.weekdays == [false, false, false, false, false, true, true] { Some(1) } else if draft.weekdays == [true; 7] { Some(2) } else { None };
    let mut qpx = qx + 3.0;
    for i in 0..3 {
        if active_quick == Some(i) {
            g.fill_round(qpx, y + 4.0, quick_w[i], 23.0, 8.0, p.surface);
        }
        let label = ["工作日", "周末", "每天"][i];
        g.text(label, qpx, y + 4.0, quick_w[i], 23.0, 10.5, if active_quick == Some(i) { tone.pc_strong } else { p.ink_muted }, 600, Align::Center);
        h(hits, qpx, y + 2.0, quick_w[i], 27.0, Action::EditorQuick(i as u8));
        qpx += quick_w[i];
    }
    y += 31.0 + 17.0;
    g.line(fx, y, fx + fw, y, p.line, 1.0);
    y += 15.0;
    g.text("提醒时间段", fx, y, 160.0, 24.0, 15.0, p.ink, 700, Align::Left);
    g.text("每段独立计时 · 点击时间可选择", fx + fw - 330.0, y, 330.0, 24.0, 11.0, p.ink_muted, 500, Align::Right);
    y += 29.0;
    for (i, seg) in draft.periods.iter().enumerate() {
        let sr = Rect::new(field_x, y, field_w, 43.0);
        let fs = app.focus == Focus::EditorSegStart(i);
        let fe = app.focus == Focus::EditorSegEnd(i);
        g.fill_round(sr.x, sr.y, sr.w, sr.h, 14.0, p.input_bg);
        if fs {
            g.stroke_round(sr.x + 1.0, sr.y + 1.0, sr.w * 0.42, sr.h - 2.0, 12.0, tone.pc.alpha(0.65), 1.3);
        } else if fe {
            g.stroke_round(sr.x + sr.w * 0.43, sr.y + 1.0, sr.w * 0.45, sr.h - 2.0, 12.0, tone.pc.alpha(0.65), 1.3);
        } else {
            g.stroke_round(sr.x, sr.y, sr.w, sr.h, 14.0, p.line, 1.0);
        }
        draw_clock_icon(g, sr.x + 24.0, sr.y + 21.5, 8.0, p.ink_muted, 1.6);
        if seg.start.is_empty() { if !fs { g.text("HH:MM", sr.x + 42.0, sr.y, 120.0, sr.h, 16.0, p.ink_faint, 500, Align::Left); } }
        else { g.num(&seg.start, sr.x + 42.0, sr.y, 120.0, sr.h, 16.0, p.ink, 600, Align::Left); }
        g.line(sr.x + 227.0, sr.y + 21.5, sr.x + 260.0, sr.y + 21.5, p.ink_faint, 1.7);
        if seg.end.is_empty() { if !fe { g.text("HH:MM", sr.x + 279.0, sr.y, 120.0, sr.h, 16.0, p.ink_faint, 500, Align::Left); } }
        else { g.num(&seg.end, sr.x + 279.0, sr.y, 120.0, sr.h, 16.0, p.ink, 600, Align::Left); }
        if fs {
            let cx = sr.x + 42.0 + text_w(&seg.start, 16.0) + 2.0;
            g.line(cx, sr.y + 11.0, cx, sr.y + 32.0, tone.pc_strong, 1.6);
        }
        if fe {
            let cx = sr.x + 279.0 + text_w(&seg.end, 16.0) + 2.0;
            g.line(cx, sr.y + 11.0, cx, sr.y + 32.0, tone.pc_strong, 1.6);
        }
        let trash_x = sr.x + sr.w - 42.0;
        g.glyph(glyph::DELETE, trash_x + 3.0, sr.y + 8.0, 24.0, 26.0, 15.0, p.ink_muted);
        h(hits, sr.x + 6.0, sr.y + 3.0, 260.0, 37.0, Action::TimePickerOpen(TimeTarget::EditorSegStart(i)));
        h(hits, sr.x + 270.0, sr.y + 3.0, 318.0, 37.0, Action::TimePickerOpen(TimeTarget::EditorSegEnd(i)));
        h(hits, trash_x, sr.y + 4.0, 36.0, 35.0, Action::EditorSegDelete(i));
        y += 51.0;
    }
    let plus_w = 122.0;
    g.fill_round(field_x, y, plus_w, 30.0, 10.0, p.accent_softer);
    g.stroke_round(field_x, y, plus_w, 30.0, 10.0, p.accent_line, 1.0);
    draw_plus(g, field_x + 17.0, y + 15.0, 10.0, p.accent_strong, 1.6);
    g.text("添加时间段", field_x + 29.0, y, 90.0, 30.0, 11.5, p.accent_strong, 700, Align::Left);
    h(hits, field_x, y, plus_w, 30.0, Action::EditorAddSeg);
    y += 30.0 + 17.0;
    g.line(fx, y, fx + fw, y, p.line, 1.0);
    y += 15.0;
    // Interval
    g.text("提醒间隔", fx, y, 74.0, 32.0, 11.5, p.ink_muted, 600, Align::Left);
    g.fill_round(field_x, y, 32.0, 32.0, 11.0, p.surface_soft);
    g.line(field_x + 10.0, y + 16.0, field_x + 22.0, y + 16.0, p.ink_soft, 1.7);
    h(hits, field_x, y, 32.0, 32.0, Action::EditorIntervalMinus);
    let val = Rect::new(field_x + 40.0, y, 116.0, 32.0);
    let focus_int = app.focus == Focus::EditorInterval;
    g.fill_round(val.x, val.y, val.w, val.h, 11.0, p.input_bg);
    g.stroke_round(val.x, val.y, val.w, val.h, 11.0, if focus_int { tone.pc.alpha(0.65) } else { p.line }, if focus_int { 1.3 } else { 1.0 });
    g.text("每", val.x + 12.0, y, 18.0, 32.0, 13.0, p.ink_soft, 600, Align::Left);
    g.num(if draft.interval_text.is_empty() { "—" } else { &draft.interval_text }, val.x + 31.0, y, 48.0, 32.0, 16.0, if focus_int { tone.pc_strong } else { tone.pc_strong }, 600, Align::Center);
    g.text("分钟", val.x + 82.0, y, 30.0, 32.0, 12.5, p.ink_soft, 600, Align::Left);
    if focus_int {
        let cx = val.x + 31.0 + 24.0 + text_w(&draft.interval_text, 16.0) * 0.5 + 4.0;
        g.line(cx, y + 8.0, cx, y + 24.0, tone.pc_strong, 1.6);
    }
    h(hits, val.x + 5.0, y, val.w - 10.0, 32.0, Action::Focus(Focus::EditorInterval));
    let plus_x = val.x + val.w + 8.0;
    g.fill_round(plus_x, y, 32.0, 32.0, 11.0, p.surface_soft);
    draw_plus(g, plus_x + 16.0, y + 16.0, 12.0, p.ink_soft, 1.7);
    h(hits, plus_x, y, 32.0, 32.0, Action::EditorIntervalPlus);
    g.text("在每个时间段内循环提醒", plus_x + 42.0, y, 260.0, 32.0, 10.5, p.ink_muted, 500, Align::Left);
    y += 42.0;
    // Sound
    g.text("提示音", fx, y, 74.0, 35.0, 11.5, p.ink_muted, 600, Align::Left);
    let sbox = Rect::new(field_x, y, 182.0, 35.0);
    g.fill_round(sbox.x, sbox.y, sbox.w, sbox.h, 12.0, p.surface_soft);
    g.fill_circle(sbox.x + 20.0, y + 17.5, 12.0, p.accent);
    g.glyph(glyph::PLAY, sbox.x + 14.0, y + 11.0, 13.0, 13.0, 10.0, Color::white(1.0));
    g.text(&format!("{} · 轻铃声", sound_name(draft.sound)), sbox.x + 40.0, y, 120.0, 35.0, 12.0, p.ink_soft, 600, Align::Left);
    draw_chevron(g, sbox.x + sbox.w - 18.0, y + 17.5, 8.0, 0, p.ink_muted);
    h(hits, sbox.x, y, 38.0, 35.0, Action::EditorSoundPreview);
    h(hits, sbox.x + 38.0, y, sbox.w - 38.0, 35.0, Action::EditorSoundOpen);
    g.text("点击试听", field_x + 196.0, y, 100.0, 35.0, 10.5, p.ink_soft, 500, Align::Left);
    // Footer actions (anchored to the bottom of the card)
    let actions_y = BOTTOM - 20.0 - 41.0;
    let line_y = actions_y - 14.0;
    g.line(fx, line_y, fx + fw, line_y, p.line, 1.0);
    if let Some(msg) = ed.error.as_ref() {
        g.text_trim(msg, fx, line_y - 27.0, 520.0, 22.0, 11.5, p.danger, 600, Align::Left);
    }
    if editing {
        g.glyph(glyph::DELETE, fx - 1.0, actions_y + 9.0, 18.0, 22.0, 14.0, p.danger);
        g.text("删除预设", fx + 20.0, actions_y, 94.0, 41.0, 12.5, p.danger, 600, Align::Left);
        h(hits, fx - 6.0, actions_y, 110.0, 41.0, Action::EditorDelete);
    }
    let save_w = 104.0;
    let cancel_w = 70.0;
    let save_x = fx + fw - save_w;
    let cancel_x = save_x - 8.0 - cancel_w;
    g.fill_round(cancel_x, actions_y, cancel_w, 41.0, 14.0, p.surface_soft);
    g.text("取消", cancel_x, actions_y, cancel_w, 41.0, 13.0, p.ink_soft, 700, Align::Center);
    h(hits, cancel_x, actions_y, cancel_w, 41.0, Action::EditorBack);
    g.gradient_round(save_x, actions_y, save_w, 41.0, 14.0, p.hero1, p.hero2, false);
    g.text(if editing { "保存修改" } else { "保存预设" }, save_x, actions_y, save_w, 41.0, 13.0, Color::white(1.0), 700, Align::Center);
    h(hits, save_x, actions_y, save_w, 41.0, Action::EditorSave);

    // ---------------- Live preview ----------------
    let prx = rx + 26.0;
    let pry = top + 25.0;
    let prw = 390.0 - 52.0;
    g.fill_circle(prx + 3.0, pry + 7.0, 2.5, p.accent);
    g.text("LIVE PREVIEW · 实时预览", prx + 11.0, pry - 2.0, 320.0, 18.0, 11.0, p.accent_strong, 700, Align::Left);
    g.text("下一次提醒", prx, pry + 36.0, 300.0, 22.0, 14.0, p.ink_soft, 600, Align::Left);
    // Best-effort preview from the draft, even before saving.
    let mut periods = Vec::new();
    for seg in &draft.periods {
        if let (Some(st), Some(en)) = (parse_time(&seg.start), parse_time(&seg.end)) {
            if en > st && en < 1440 {
                periods.push(Period::new(st, en));
            }
        }
    }
    let interval = draft.interval_text.trim().parse::<u16>().unwrap_or(0);
    let pv = Preset {
        id: 0,
        name: draft.name.clone(),
        message: draft.message.clone(),
        enabled: true,
        weekdays: draft.weekdays,
        periods: periods.clone(),
        interval_min: interval,
        sound: draft.sound,
        tone: draft.tone,
        icon: draft.icon,
    };
    let next = if interval > 0 && !periods.is_empty() && draft.weekdays.iter().any(|b| *b) {
        next_occurrence(&pv, app.now)
    } else { None };
    let big_time = next.map(|n| format_time(n.minute)).unwrap_or_else(|| "—".into());
    g.num(&big_time, prx, pry + 59.0, 220.0, 70.0, 61.0, p.ink, 600, Align::Left);
    if let Some(n) = next {
        let eta = eta_long(app, n.abs_minute());
        let ew = text_w(&eta, 11.5) + 20.0;
        g.fill_round(prx + text_w(&big_time, 61.0) + 10.0, pry + 88.0, ew.min(126.0), 24.0, 12.0, p.accent_soft);
        g.text_trim(&eta, prx + text_w(&big_time, 61.0) + 10.0, pry + 88.0, ew.min(126.0), 24.0, 11.0, p.accent_strong, 700, Align::Center);
    }
    let bx_y = pry + 148.0;
    g.fill_round(prx, bx_y, prw, 62.0, 17.0, p.accent_softer);
    g.stroke_round(prx, bx_y, prw, 62.0, 17.0, p.accent_line, 1.0);
    g.fill_round(prx + 12.0, bx_y + 13.0, 35.0, 35.0, 12.0, p.accent_soft);
    draw_icon_kind(g, draft.icon, prx + 29.5, bx_y + 30.5, 19.0, tone.pc_strong);
    let pv_name = if draft.name.trim().is_empty() { "新的周期提醒" } else { draft.name.trim() };
    let pv_msg = if draft.message.trim().is_empty() { "保存后，这里会显示提醒文案。" } else { draft.message.trim() };
    g.text_trim(pv_name, prx + 58.0, bx_y + 9.0, prw - 72.0, 21.0, 13.5, p.ink, 700, Align::Left);
    g.text_trim(pv_msg, prx + 58.0, bx_y + 30.0, prw - 72.0, 20.0, 10.5, p.ink_muted, 500, Align::Left);
    let rule_y = bx_y + 82.0;
    g.line(prx, rule_y, prx + prw, rule_y, p.line, 1.0);
    g.text("每天的时间段", prx, rule_y + 14.0, 180.0, 22.0, 12.0, p.ink_soft, 700, Align::Left);
    let counts: Vec<usize> = periods.iter().map(|seg| if interval > 0 { ((seg.end - seg.start) / interval) as usize + 1 } else { 0 }).collect();
    let total: usize = counts.iter().sum();
    g.text(&format!("{} 段 · 共 {} 次", periods.len(), if interval > 0 { total } else { 0 }), prx + prw - 160.0, rule_y + 14.0, 160.0, 22.0, 11.0, p.ink_muted, 500, Align::Right);
    let max_count = counts.iter().copied().max().unwrap_or(1).max(1);
    let mut sy = rule_y + 46.0;
    for (i, seg) in periods.iter().take(5).enumerate() {
        let label = format!("{}–{}", format_time(seg.start), format_time(seg.end));
        g.num(&label, prx, sy, 100.0, 22.0, 12.0, p.ink_soft, 600, Align::Left);
        g.fill_round(prx + 106.0, sy + 9.0, 152.0, 5.0, 2.5, p.surface_soft);
        let ratio = counts.get(i).copied().unwrap_or(0) as f32 / max_count as f32;
        if ratio > 0.0 {
            g.fill_round(prx + 106.0, sy + 9.0, 152.0 * ratio, 5.0, 2.5, p.accent);
        }
        g.text(&format!("{} 次", counts.get(i).copied().unwrap_or(0)), prx + prw - 50.0, sy, 50.0, 22.0, 11.0, p.ink_muted, 600, Align::Right);
        sy += 29.0;
    }
    if periods.is_empty() {
        g.text("填写有效的开始/结束时间后，这里会出现预览。", prx, sy + 2.0, prw, 40.0, 11.0, p.ink_muted, 500, Align::Left);
    }
    // Icon + colour pickers live in the preview column so the form keeps its
    // height even when five time segments are used.
    let picker_y = sy + 8.0;
    g.text("图标与颜色", prx, picker_y, 180.0, 18.0, 10.5, p.ink_muted, 700, Align::Left);
    g.text(crate::theme::tone_name(draft.tone), prx + prw - 130.0, picker_y, 130.0, 18.0, 10.5, tone.pc_strong, 600, Align::Right);
    let icon_y = picker_y + 20.0;
    let icon_gap = (prw - PICKER_ICONS.len() as f32 * 28.0) / (PICKER_ICONS.len() - 1) as f32;
    for (i, icon_kind) in PICKER_ICONS.iter().enumerate() {
        let ix = prx + i as f32 * (28.0 + icon_gap);
        let selected = draft.icon == *icon_kind;
        g.fill_round(ix, icon_y, 28.0, 28.0, 9.0, if selected { tone.pc_soft } else { p.surface_soft });
        if selected {
            g.stroke_round(ix, icon_y, 28.0, 28.0, 9.0, tone.pc, 1.4);
        }
        draw_icon_kind(g, *icon_kind, ix + 14.0, icon_y + 14.0, 17.0, if selected { tone.pc_strong } else { p.ink_soft });
        h(hits, ix, icon_y, 28.0, 28.0, Action::EditorPickIcon(*icon_kind));
    }
    let color_label_y = icon_y + 34.0;
    g.text("颜色", prx, color_label_y, 50.0, 17.0, 10.5, p.ink_muted, 700, Align::Left);
    g.text("点击选择", prx + prw - 90.0, color_label_y, 90.0, 17.0, 9.8, p.ink_faint, 500, Align::Right);
    let cols = 5usize;
    let cell_w = prw / cols as f32;
    let row_h = 31.0;
    let color_y = color_label_y + 19.0;
    for i in 0..crate::theme::TONE_COUNT {
        let col = i % cols;
        let row = i / cols;
        let cx = prx + col as f32 * cell_w + cell_w * 0.5;
        let cy = color_y + row as f32 * row_h + row_h * 0.5;
        let sw = p.tone(i as u8).pc_soft;
        let selected = draft.tone as usize == i;
        g.fill_circle(cx, cy, 12.0, sw);
        g.stroke_circle(cx, cy, 12.0, p.line_strong, 1.0);
        if selected {
            g.stroke_circle(cx, cy, 15.2, p.ink_soft, 1.7);
            draw_check(g, cx, cy, 11.5, if sw.luminance() > 0.55 { Color::rgb(0x2c2622) } else { Color::white(1.0) }, 2.0);
        }
        h(hits, prx + col as f32 * cell_w, color_y + row as f32 * row_h, cell_w, row_h, Action::EditorPickTone(i as u8));
    }
}
fn draw_once(app: &App, g: &Gfx, hits: &mut Vec<Hit>) {
    let p = &app.palette;
    g.fill_circle(CX + 3.0, TOP + 7.0, 3.0, p.accent);
    g.text("一次性提醒", CX + 12.0, TOP - 2.0, 110.0, 18.0, 11.5, p.accent_strong, 700, Align::Left);
    g.fill_circle(CX + 77.0, TOP + 7.0, 1.5, p.accent_strong.alpha(0.45));
    g.text("ONE-TIME", CX + 86.0, TOP - 2.0, 160.0, 18.0, 11.0, p.ink_muted, 500, Align::Left);
    g.text("一次性提醒", CX, 68.0, 400.0, 58.0, 44.0, p.ink, 700, Align::Left);
    g.text("只此一次的重要时刻，提前安放好，到点由此刻提醒你。", CX, 126.0, 760.0, 22.0, 14.0, p.ink_soft, 500, Align::Left);

    let top = 190.0;
    let card_h = BOTTOM - top;
    let lw = 768.0;
    let rx = CX + lw + 24.0;
    draw_card(g, app, CX, top, lw, card_h, 28.0);
    draw_card(g, app, rx, top, RIGHT_W, card_h, 28.0);
    let ix = CX + 28.0;
    let iw = lw - 56.0;

    let pending_all = app.data.upcoming_once();
    let pending: Vec<&OneTime> = pending_all.iter().copied().filter(|o| app.once_filter.map_or(true, |d| d == o.date)).collect();
    let filtered_count = pending.len();
    let nearest = pending.first().copied();
    g.text("即将到来", ix, top + 23.0, 150.0, 28.0, 20.0, p.ink, 700, Align::Left);
    let summary = if let Some(o) = nearest {
        let rel = o.date.relative_label(app.now.date);
        format!("{} 个提醒 · 最近的{} {} {}", filtered_count, if rel == "今天" { "在" } else { "" }, rel, format_time(o.minute))
    } else if app.once_filter.is_some() {
        "这一天没有一次性提醒".to_string()
    } else {
        "还没有一次性提醒".to_string()
    };
    g.fill_circle(ix + iw - text_w(&summary, 11.0) - 12.0, top + 38.0, 2.5, if filtered_count > 0 { p.accent } else { p.ink_faint });
    g.text(&summary, ix + iw - 260.0, top + 23.0, 252.0, 28.0, 11.0, p.ink_muted, 500, Align::Right);

    // 7-day strip
    let sy = top + 64.0;
    let cell_gap = 7.0;
    let cell_w = (iw - cell_gap * 6.0) / 7.0;
    for i in 0..7i64 {
        let date = app.now.date.add_days(i);
        let cx0 = ix + i as f32 * (cell_w + cell_gap);
        let cell = Rect::new(cx0, sy, cell_w, 62.0);
        let selected = app.once_filter == Some(date) || (app.once_filter.is_none() && date == app.now.date);
        g.fill_round(cell.x, cell.y, cell.w, cell.h, 15.0, if selected { p.accent_soft } else { p.surface_soft });
        if selected { g.stroke_round(cell.x, cell.y, cell.w, cell.h, 15.0, p.accent_line, 1.0); }
        let base = if selected { p.accent_strong } else { p.ink_muted };
        g.text(&WEEKDAY_CH[date.weekday_index()].to_string(), cell.x, sy + 3.0, cell.w, 20.0, 10.0, base, 600, Align::Center);
        g.num(&date.day.to_string(), cell.x, sy + 14.0, cell.w, 28.0, 20.0, if selected { p.accent_strong } else { p.ink_soft }, 600, Align::Center);
        let has = app.data.once.iter().any(|o| o.status == OnceStatus::Pending && o.date == date);
        g.fill_circle(cell.x + cell.w * 0.5, sy + 49.0, 2.0, if has { if selected { p.accent_strong } else { p.accent } } else { Color { a: 0.0, ..p.accent } });
        h(hits, cell.x, cell.y, cell.w, cell.h, Action::OnceFilter(date));
    }

    let list_top = sy + 62.0 + 14.0;
    let history_y = top + card_h - 21.0 - 42.0;
    let list_bottom = history_y - 12.0;
    let list_h = list_bottom - list_top;
    let mut content_h = 0.0f32;
    if !pending.is_empty() {
        content_h = 120.0 + if pending.len() > 1 { 34.0 + (pending.len() - 1) as f32 * 69.0 } else { 0.0 };
    }
    let max_scroll = (content_h - list_h).max(0.0);
    let scroll = app.once_scroll.clamp(0.0, max_scroll);
    g.push_clip(CX + 20.0, list_top, lw - 40.0, list_h);
    let mut cy = list_top - scroll;
    if pending.is_empty() {
        g.fill_round(ix, list_top + 46.0, iw, 240.0, 24.0, p.surface_soft);
        g.fill_circle(ix + iw * 0.5, list_top + 112.0, 32.0, p.accent_soft);
        g.glyph(glyph::CALENDAR, ix + iw * 0.5 - 16.0, list_top + 96.0, 32.0, 32.0, 26.0, p.accent_strong);
        let (t1, t2) = if app.once_filter.is_some() {
            ("这一天没有一次性提醒", "换一天看看，或取消筛选查看全部。")
        } else {
            ("把重要的那一刻交给这里", "在右侧填写日期、时间与提醒内容，它只会提醒这一次。")
        };
        g.text(t1, ix, list_top + 164.0, iw, 30.0, 18.0, p.ink, 700, Align::Center);
        g.text(t2, ix + 30.0, list_top + 200.0, iw - 60.0, 22.0, 12.0, p.ink_muted, 500, Align::Center);
        if app.once_filter.is_some() {
            let bx = ix + iw * 0.5 - 58.0;
            g.fill_round(bx, list_top + 240.0, 116.0, 34.0, 12.0, p.surface);
            g.text("查看全部", bx, list_top + 240.0, 116.0, 34.0, 11.5, p.accent_strong, 700, Align::Center);
            if let Some(f) = app.once_filter {
                h(hits, bx, list_top + 240.0, 116.0, 34.0, Action::OnceFilter(f));
            }
        }
    } else {
        let first = pending[0];
        let hero = Rect::new(ix, cy, iw, 120.0);
        if hero.y + hero.h > list_top && hero.y < list_bottom {
            g.gradient_round(hero.x, hero.y, hero.w, hero.h, 22.0, p.accent_softer, p.surface_soft, true);
            g.stroke_round(hero.x, hero.y, hero.w, hero.h, 22.0, p.accent_line, 1.0);
            let rel = first.date.relative_label(app.now.date);
            let tag_w = text_w(&rel, 10.5) + 18.0;
            g.fill_round(hero.x + 20.0, hero.y + 20.0, tag_w, 23.0, 8.0, p.accent);
            g.text(&rel, hero.x + 20.0, hero.y + 20.0, tag_w, 23.0, 10.5, Color::white(1.0), 700, Align::Center);
            g.num(&format_time(first.minute), hero.x + 20.0, hero.y + 48.0, 112.0, 42.0, 36.0, p.ink, 600, Align::Left);
            g.text(&format!("{} · {}", first.date.month_day(), first.date.weekday_short()), hero.x + 20.0, hero.y + 88.0, 124.0, 17.0, 10.5, p.ink_muted, 500, Align::Left);
            g.line(hero.x + 128.0, hero.y + 22.0, hero.x + 128.0, hero.y + 98.0, p.accent_line, 1.0);
            let tx = hero.x + 144.0;
            let abs = first.date.days_since_epoch() * MINUTES_PER_DAY + first.minute as i64;
            let tag = "一次性提醒";
            g.fill_round(tx, hero.y + 18.0, 80.0, 23.0, 999.0, p.accent_soft);
            g.text(tag, tx, hero.y + 18.0, 80.0, 23.0, 10.2, p.accent_strong, 700, Align::Center);
            g.text(&eta_short(app, abs), tx + 88.0, hero.y + 18.0, 100.0, 23.0, 10.5, p.accent_strong, 600, Align::Left);
            g.text_trim(&first.title, tx, hero.y + 46.0, hero.w - 162.0, 30.0, 21.5, p.ink, 700, Align::Left);
            let msg = if first.note.trim().is_empty() { "时间到了，记得处理这件事。" } else { first.note.trim() };
            g.text_trim(msg, tx, hero.y + 80.0, hero.w - 162.0, 22.0, 12.0, p.ink_soft, 500, Align::Left);
            g.text("删除", hero.x + hero.w - 58.0, hero.y + 15.0, 38.0, 25.0, 10.8, p.danger, 600, Align::Right);
            if hero.y + hero.h > list_top && hero.y < list_bottom {
                let view = Rect::new(CX + 20.0, list_top, lw - 40.0, list_h);
                h_clip(hits, hero.x, hero.y, hero.w, hero.h, view, Action::OpenOnce(first.id));
                h_clip(hits, hero.x + hero.w - 66.0, hero.y + 12.0, 52.0, 30.0, view, Action::OnceDelete(first.id));
            }
        }
        cy += 120.0;
        if pending.len() > 1 {
            g.text("接下来", ix, cy + 8.0, 160.0, 20.0, 10.5, p.ink_muted, 700, Align::Left);
            cy += 34.0;
            let tones = [1u8, 3, 2, 4, 0];
            for (j, o) in pending.iter().skip(1).enumerate() {
                let rr = Rect::new(ix, cy, iw, 69.0);
                if cy + 69.0 > list_top - 1.0 && cy < list_bottom + 1.0 {
                    let tone = p.tone(tones[(o.id as usize + j) % tones.len()]);
                    let abs = o.date.days_since_epoch() * MINUTES_PER_DAY + o.minute as i64;
                    g.fill_round(rr.x, rr.y + 9.0, 42.0, 42.0, 14.0, tone.pc_soft);
                    let icon = if j % 2 == 0 { IconKind::Calendar } else { IconKind::Ticket };
                    draw_icon_kind(g, icon, rr.x + 21.0, rr.y + 30.0, 21.0, tone.pc_strong);
                    g.text_trim(&o.title, rr.x + 56.0, rr.y + 9.0, iw - 56.0 - 158.0, 24.0, 14.5, p.ink, 700, Align::Left);
                    g.text(&format!("{} · {} · 仅此一次", o.date.month_day(), o.date.weekday_short()), rr.x + 56.0, rr.y + 34.0, iw - 56.0 - 152.0, 18.0, 11.0, p.ink_muted, 500, Align::Left);
                    g.num(&format_time(o.minute), ix + iw - 108.0, rr.y + 10.0, 72.0, 25.0, 18.0, p.ink, 600, Align::Right);
                    g.text(&eta_short(app, abs), ix + iw - 142.0, rr.y + 35.0, 100.0, 18.0, 10.5, tone.pc_strong, 600, Align::Right);
                    g.line(rr.x, rr.y + 68.0, rr.x + rr.w, rr.y + 68.0, p.line, 1.0);
                    g.glyph(glyph::DELETE, ix + iw - 30.0, rr.y + 21.0, 19.0, 19.0, 14.0, p.ink_muted);
                    let view = Rect::new(CX + 20.0, list_top, lw - 40.0, list_h);
                    h_clip(hits, rr.x, rr.y, rr.w, 69.0, view, Action::OpenOnce(o.id));
                    h_clip(hits, ix + iw - 38.0, rr.y + 13.0, 32.0, 32.0, view, Action::OnceDelete(o.id));
                }
                cy += 69.0;
            }
        }
    }
    g.pop_clip();
    if max_scroll > 0.0 {
        let track_h = list_h - 8.0;
        let thumb_h = (track_h * list_h / content_h).clamp(34.0, track_h);
        let ty = list_top + 4.0 + (scroll / max_scroll) * (track_h - thumb_h);
        g.fill_round(CX + lw - 12.0, list_top + 4.0, 4.0, track_h, 2.0, p.line);
        g.fill_round(CX + lw - 12.0, ty, 4.0, thumb_h, 2.0, p.ink_faint.alpha(0.6));
    }

    // History summary
    let hr = Rect::new(ix, history_y, iw, 42.0);
    g.fill_round(hr.x, hr.y, hr.w, hr.h, 14.0, p.surface_soft);
    g.glyph(glyph::HISTORY, hr.x + 10.0, hr.y + 10.0, 22.0, 22.0, 15.0, p.ink_muted);
    g.text("已处理与已错过", hr.x + 39.0, hr.y, 140.0, hr.h, 12.0, p.ink_soft, 600, Align::Left);
    let handled = app.data.once.iter().filter(|o| o.status == OnceStatus::Handled).count();
    let missed = app.data.once.iter().filter(|o| o.status == OnceStatus::Missed).count();
    let counts = format!("已处理 {}   已错过 {}", handled, missed);
    g.text(&counts, hr.x + hr.w - 168.0, hr.y, 140.0, hr.h, 11.0, p.ink_muted, 500, Align::Right);
    draw_chevron(g, hr.x + hr.w - 18.0, hr.y + 21.0, 9.0, 0, p.ink_muted);
    h(hits, hr.x, hr.y, hr.w, hr.h, Action::OnceHistory);

    // ---------------- right: create/edit form ----------------
    let fx = rx + 26.0;
    let fw = RIGHT_W - 52.0;
    let editing = app.once_editor.editing_id;
    g.text(if editing.is_some() { "编辑一次性提醒" } else { "新建一次性提醒" }, fx, top + 22.0, 260.0, 30.0, 19.0, p.ink, 700, Align::Left);
    if editing.is_some() {
        g.text("＋ 新建一条", rx + RIGHT_W - 26.0 - 78.0, top + 24.0, 78.0, 26.0, 11.0, p.accent_strong, 600, Align::Right);
        h(hits, rx + RIGHT_W - 26.0 - 86.0, top + 19.0, 86.0, 32.0, Action::OnceNew);
    } else {
        g.fill_round(rx + RIGHT_W - 26.0 - 31.0, top + 21.0, 31.0, 31.0, 11.0, p.accent_soft);
        draw_plus(g, rx + RIGHT_W - 26.0 - 15.5, top + 36.5, 12.0, p.accent_strong, 1.8);
    }
    let field = |g: &Gfx, y: f32, h: f32, focus: bool, icon_code: Option<&str>, color: Color| -> Rect {
        let r = Rect::new(fx, y, fw, h);
        g.fill_round(r.x, r.y, r.w, r.h, 15.0, p.input_bg);
        g.stroke_round(r.x, r.y, r.w, r.h, 15.0, if focus { p.accent.alpha(0.65) } else { p.line }, if focus { 1.4 } else { 1.0 });
        if let Some(code) = icon_code {
            g.glyph(code, r.x + 11.0, r.y + (h - 18.0) * 0.5, 18.0, 18.0, 15.0, p.ink_muted);
        }
        let _ = color;
        r
    };
    // Date
    g.text("日期", fx, top + 61.0, 100.0, 16.0, 11.0, p.ink_muted, 600, Align::Left);
    let fy = top + 81.0;
    let date_focus = app.focus == Focus::OnceDate;
    let r = field(g, fy, 48.0, date_focus, Some(glyph::CALENDAR), p.ink);
    if app.once_editor.date_text.is_empty() { if !date_focus { g.text("YYYY-MM-DD", fx + 39.0, r.y, 194.0, r.h, 13.5, p.ink_faint, 500, Align::Left); } }
    else { g.text_trim(&app.once_editor.date_text, fx + 39.0, r.y, 194.0, r.h, 13.5, p.ink, 500, Align::Left); }
    let parsed_date = Date::parse(&app.once_editor.date_text);
    let date_aux = parsed_date.map(|d| format!("{} · {}", d.relative_label(app.now.date), d.weekday_short())).unwrap_or_else(|| "年-月-日".into());
    g.text(&date_aux, r.x + r.w - 102.0, r.y, 90.0, r.h, 10.5, p.ink_muted, 500, Align::Right);
    if date_focus {
        let cx = fx + 39.0 + text_w(&app.once_editor.date_text, 13.5) + 1.5;
        g.line(cx, r.y + 15.0, cx, r.y + 33.0, p.accent_strong, 1.6);
    }
    h(hits, r.x, r.y, r.w, r.h, Action::Focus(Focus::OnceDate));
    // Time
    let ty_label = top + 143.0;
    g.text("时间", fx, ty_label, 100.0, 16.0, 11.0, p.ink_muted, 600, Align::Left);
    let ty = top + 163.0;
    let time_focus = app.focus == Focus::OnceTime;
    let r = field(g, ty, 48.0, time_focus, Some(glyph::CLOCK), p.ink);
    g.num(&app.once_editor.time_text, fx + 39.0, r.y, 150.0, r.h, 19.0, if app.once_editor.time_text.is_empty() { p.ink_faint } else { p.ink }, 600, Align::Left);
    g.text("点击选择", r.x + r.w - 92.0, r.y, 78.0, r.h, 10.5, p.ink_muted, 500, Align::Right);
    if time_focus {
        let cx = fx + 39.0 + text_w(&app.once_editor.time_text, 19.0) + 1.5;
        g.line(cx, r.y + 14.0, cx, r.y + 34.0, p.accent_strong, 1.6);
    }
    h(hits, r.x, r.y, r.w, r.h, Action::TimePickerOpen(TimeTarget::OnceTime));
    // Title
    let ti_label = top + 225.0;
    g.text("提醒内容", fx, ti_label, 120.0, 16.0, 11.0, p.ink_muted, 600, Align::Left);
    let ti_y = top + 245.0;
    let title_focus = app.focus == Focus::OnceTitle;
    let r = field(g, ti_y, 48.0, title_focus, None, p.ink);
    draw_icon_kind(g, IconKind::Bell, fx + 20.0, r.y + 24.0, 15.0, p.ink_muted);
    if app.once_editor.title.is_empty() && !title_focus {
        g.text("例如：演唱会门票开抢", fx + 39.0, r.y, fw - 52.0, r.h, 13.5, p.ink_faint, 500, Align::Left);
    } else if !app.once_editor.title.is_empty() {
        g.text_trim(&app.once_editor.title, fx + 39.0, r.y, fw - 52.0, r.h, 13.5, p.ink, 600, Align::Left);
    }
    if title_focus {
        let cx = fx + 39.0 + text_w(&app.once_editor.title, 13.5) + 1.5;
        g.line(cx, r.y + 15.0, cx, r.y + 33.0, p.accent_strong, 1.6);
    }
    h(hits, r.x, r.y, r.w, r.h, Action::Focus(Focus::OnceTitle));
    // Note
    let nt_label = top + 307.0;
    g.text("备注（可选）", fx, nt_label, 140.0, 16.0, 11.0, p.ink_muted, 600, Align::Left);
    let nt_y = top + 327.0;
    let note_focus = app.focus == Focus::OnceNote;
    let nr = Rect::new(fx, nt_y, fw, 72.0);
    g.fill_round(nr.x, nr.y, nr.w, nr.h, 15.0, p.input_bg);
    g.stroke_round(nr.x, nr.y, nr.w, nr.h, 15.0, if note_focus { p.accent.alpha(0.65) } else { p.line }, if note_focus { 1.4 } else { 1.0 });
    if app.once_editor.note.is_empty() && !note_focus {
        g.text_wrap("提前准备什么？写在这里…", fx + 13.0, nr.y + 11.0, fw - 26.0, 50.0, 12.5, p.ink_faint, 500, Align::Left);
    } else if !app.once_editor.note.is_empty() {
        g.text_wrap(&app.once_editor.note, fx + 13.0, nr.y + 11.0, fw - 26.0, 54.0, 12.5, p.ink_soft, 500, Align::Left);
    }
    h(hits, nr.x, nr.y, nr.w, nr.h, Action::Focus(Focus::OnceNote));
    // Rule notice + channels
    let no_y = top + 413.0;
    g.fill_round(fx, no_y, fw, 58.0, 14.0, p.surface_soft);
    g.fill_circle(fx + 19.0, no_y + 19.0, 7.5, p.surface);
    g.text("i", fx + 11.5, no_y + 9.0, 15.0, 20.0, 11.0, p.ink_muted, 700, Align::Center);
    let notice = if app.data.settings.missed_grace {
        "只提醒这一次。到期时右下角弹出卡片；如果错过不超过 5 分钟，会补发一次并标记「已错过」。可在设置中关闭补发。"
    } else {
        "只提醒这一次。到期时右下角弹出卡片；错过补发当前已关闭，过期后会直接记为已错过，不再弹窗。可在设置中开启。"
    };
    g.text_wrap(notice, fx + 33.0, no_y + 9.0, fw - 46.0, 45.0, 10.5, p.ink_muted, 500, Align::Left);
    let ch_y = no_y + 68.0;
    let chip_texts = ["右下角卡片", "清泉提示音", "仅存本机"];
    let mut chx = fx;
    for (i, text) in chip_texts.iter().enumerate() {
        let cw = text_w(text, 10.5) + 22.0;
        g.fill_round(chx, ch_y, cw, 29.0, 10.0, p.surface_soft);
        g.fill_circle(chx + 12.0, ch_y + 14.5, 2.4, if i == 0 { p.accent } else if i == 1 { p.tones[1].pc } else { p.sage });
        g.text(text, chx + 18.0, ch_y, cw - 22.0, 29.0, 10.5, p.ink_soft, 600, Align::Left);
        chx += cw + 6.0;
    }
    if let Some(err) = app.once_error.as_ref() {
        g.text_trim(err, fx, ch_y + 36.0, fw, 18.0, 10.5, p.danger, 600, Align::Left);
    }
    let btn_y = top + card_h - 22.0 - 48.0;
    if let Some(id) = editing {
        g.glyph(glyph::DELETE, fx - 2.0, btn_y + 13.0, 18.0, 22.0, 14.0, p.danger);
        g.text("删除提醒", fx + 19.0, btn_y, 86.0, 48.0, 12.0, p.danger, 600, Align::Left);
        h(hits, fx - 6.0, btn_y, 98.0, 48.0, Action::OnceDelete(id));
        let sx = fx + 102.0;
        let sw = fw - 102.0;
        g.gradient_round(sx, btn_y, sw, 48.0, 16.0, p.hero1, p.hero2, false);
        g.text("保存修改", sx, btn_y, sw, 48.0, 14.0, Color::white(1.0), 700, Align::Center);
        h(hits, sx, btn_y, sw, 48.0, Action::OnceSave);
    } else {
        g.gradient_round(fx, btn_y, fw, 48.0, 16.0, p.hero1, p.hero2, false);
        draw_plus(g, fx + fw * 0.5 - 48.0, btn_y + 24.0, 12.0, Color::white(1.0), 1.8);
        g.text("添加到提醒", fx + fw * 0.5 - 34.0, btn_y, 120.0, 48.0, 14.0, Color::white(1.0), 700, Align::Left);
        h(hits, fx, btn_y, fw, 48.0, Action::OnceSave);
    }
}

pub fn once_wheel_at(app: &mut App, delta: i32, pt: Point) -> bool {
    if app.page != Page::Once || pt.x < CX || pt.x > CX + 768.0 || pt.y < 330.0 || pt.y > 820.0 {
        return false;
    }
    let pending = app.data.upcoming_once().iter().filter(|o| app.once_filter.map_or(true, |d| d == o.date)).count();
    let content_h = if pending == 0 { 0.0 } else { 120.0 + if pending > 1 { 34.0 + (pending - 1) as f32 * 69.0 } else { 0.0 } };
    let list_h = (190.0 + 702.0 - 21.0 - 42.0 - 12.0) - 330.0;
    let max_scroll = (content_h - list_h).max(0.0);
    if max_scroll <= 0.0 {
        return false;
    }
    let step = -(delta as f32 / 120.0) * 60.0;
    let next = (app.once_scroll + step).clamp(0.0, max_scroll);
    if (next - app.once_scroll).abs() > 0.01 {
        app.once_scroll = next;
        true
    } else {
        false
    }
}
fn value_pill(g: &Gfx, p: &crate::theme::Palette, x: f32, y: f32, w: f32, text: &str, good: bool) {
    g.fill_round(x, y, w, 29.0, 10.0, if good { p.sage_soft } else { p.surface_soft });
    g.text(text, x, y, w, 29.0, 11.0, if good { p.sage } else { p.ink_soft }, 600, Align::Center);
}

fn draw_settings(app: &App, g: &Gfx, hits: &mut Vec<Hit>) {
    let p = &app.palette;
    let st = &app.data.settings;
    g.fill_circle(CX + 3.0, TOP + 7.0, 3.0, p.accent);
    g.text("设置", CX + 12.0, TOP - 2.0, 80.0, 18.0, 11.5, p.accent_strong, 700, Align::Left);
    g.fill_circle(CX + 48.0, TOP + 7.0, 1.5, p.accent_strong.alpha(0.45));
    g.text("PREFERENCES", CX + 57.0, TOP - 2.0, 160.0, 18.0, 11.0, p.ink_muted, 500, Align::Left);
    g.text("设置", CX, 68.0, 300.0, 58.0, 44.0, p.ink, 700, Align::Left);
    g.text("让提醒更合你的习惯，也把数据留在自己的目录里。", CX, 126.0, 800.0, 22.0, 14.0, p.ink_soft, 500, Align::Left);

    let top = 190.0;
    let col_gap = 20.0;
    let col_w = (CW - col_gap) / 2.0;
    let rx = CX + col_w + col_gap;
    // Left column: appearance
    let a = Rect::new(CX, top, col_w, 204.0);
    draw_card(g, app, a.x, a.y, a.w, a.h, 28.0);
    g.fill_round(a.x + 23.0, a.y + 16.0, 28.0, 28.0, 10.0, p.accent_soft);
    g.fill_circle(a.x + 37.0, a.y + 30.0, 5.0, p.accent_strong);
    for k in 0..8 {
        let ang = k as f32 * TAU / 8.0;
        g.line(a.x + 37.0 + ang.cos() * 8.4, a.y + 30.0 + ang.sin() * 8.4, a.x + 37.0 + ang.cos() * 10.6, a.y + 30.0 + ang.sin() * 10.6, p.accent_strong, 1.5);
    }
    g.text("外观与动效", a.x + 59.0, a.y + 15.0, 240.0, 30.0, 15.0, p.ink, 700, Align::Left);
    // Theme row
    let r1 = a.y + 52.0;
    g.line(a.x + 23.0, r1, a.x + a.w - 23.0, r1, p.line, 1.0);
    g.text("主题", a.x + 23.0, r1 + 9.0, 100.0, 30.0, 13.0, p.ink, 600, Align::Left);
    let seg_w = [58.0f32, 58.0, 86.0];
    let seg_total = seg_w.iter().sum::<f32>() + 6.0;
    let seg_x = a.x + a.w - 23.0 - seg_total;
    g.fill_round(seg_x, r1 + 9.0, seg_total, 36.0, 12.0, p.surface_soft);
    let modes = [ThemeMode::Light, ThemeMode::Dark, ThemeMode::System];
    let names = ["浅色", "深色", "跟随系统"];
    let mut sx = seg_x + 3.0;
    for i in 0..3 {
        let active = st.theme == modes[i];
        if active { g.fill_round(sx, r1 + 12.0, seg_w[i], 30.0, 9.0, p.surface); }
        g.text(names[i], sx, r1 + 12.0, seg_w[i], 30.0, 11.0, if active { p.accent_strong } else { p.ink_muted }, 600, Align::Center);
        h(hits, sx, r1 + 10.0, seg_w[i], 34.0, Action::SettingsTheme(modes[i]));
        sx += seg_w[i];
    }
    // Accent row
    let r2 = r1 + 41.0;
    g.line(a.x + 23.0, r2, a.x + a.w - 23.0, r2, p.line, 1.0);
    g.text("强调色", a.x + 23.0, r2 + 9.0, 120.0, 30.0, 13.0, p.ink, 600, Align::Left);
    let accent_count = crate::theme::ACCENT_COUNT as u8;
    let accent_pitch = 25.0;
    let accent_start = a.x + a.w - 23.0 - 12.5 - (accent_count - 1) as f32 * accent_pitch;
    for i in 0..accent_count {
        let cx = accent_start + i as f32 * accent_pitch;
        let c = crate::theme::accent_swatch(p.dark, i);
        let selected = st.accent.min(accent_count - 1) == i;
        g.fill_circle(cx, r2 + 24.0, 8.5, c);
        g.stroke_circle(cx, r2 + 24.0, 8.5, p.line_strong, 1.0);
        if selected {
            g.stroke_circle(cx, r2 + 24.0, 11.8, p.ink_soft, 1.7);
            draw_check(g, cx, r2 + 24.0, 9.5, if c.luminance() > 0.55 { Color::rgb(0x2c2622) } else { Color::white(1.0) }, 1.8);
        }
        h(hits, cx - 12.0, r2 + 8.0, 24.0, 32.0, Action::SettingsAccent(i));
    }
    // Animation row
    let r3 = r2 + 41.0;
    g.line(a.x + 23.0, r3, a.x + a.w - 23.0, r3, p.line, 1.0);
    g.text("界面动效", a.x + 23.0, r3 + 6.0, 300.0, 23.0, 13.0, p.ink, 600, Align::Left);
    g.text("卡片回弹、淡入淡出与轻量过渡", a.x + 23.0, r3 + 25.0, 350.0, 16.0, 10.8, p.ink_muted, 500, Align::Left);
    let sw_x = a.x + a.w - 23.0 - 48.0;
    draw_switch(g, sw_x, r3 + 9.0, st.animations, p.accent, p.switch_off);
    h(hits, sw_x - 5.0, r3 + 4.0, 58.0, 38.0, Action::SettingsAnimations);

    // Card B: card & reminders
    let b = Rect::new(CX, a.y + a.h + 14.0, col_w, 196.0);
    draw_card(g, app, b.x, b.y, b.w, b.h, 28.0);
    g.fill_round(b.x + 23.0, b.y + 16.0, 28.0, 28.0, 10.0, p.accent_soft);
    g.glyph(glyph::CALENDAR, b.x + 29.0, b.y + 22.0, 16.0, 16.0, 14.0, p.accent_strong);
    g.text("卡片与提醒", b.x + 59.0, b.y + 15.0, 240.0, 30.0, 15.0, p.ink, 700, Align::Left);
    let br = b.y + 52.0;
    g.text("显示「昨日未完成」", b.x + 23.0, br, 330.0, 20.0, 13.0, p.ink, 600, Align::Left);
    g.text("折叠在今日清单顶部，没有时隐藏；关闭后不再展示。", b.x + 23.0, br + 20.0, 450.0, 17.0, 10.8, p.ink_muted, 500, Align::Left);
    draw_switch(g, b.x + b.w - 23.0 - 48.0, br + 7.0, st.show_yesterday, p.accent, p.switch_off);
    h(hits, b.x + b.w - 23.0 - 53.0, br + 2.0, 58.0, 38.0, Action::SettingsYesterday);
    let br2 = br + 44.0;
    g.line(b.x + 23.0, br2, b.x + b.w - 23.0, br2, p.line, 1.0);
    g.text("一次性提醒 · 错过补发", b.x + 23.0, br2 + 5.0, 330.0, 20.0, 13.0, p.ink, 600, Align::Left);
    g.text("错过 5 分钟内会补弹并标记「已错过」；关闭后不再补弹。", b.x + 23.0, br2 + 25.0, 450.0, 17.0, 10.8, p.ink_muted, 500, Align::Left);
    draw_switch(g, b.x + b.w - 23.0 - 48.0, br2 + 12.0, st.missed_grace, p.accent, p.switch_off);
    h(hits, b.x + b.w - 23.0 - 53.0, br2 + 7.0, 58.0, 38.0, Action::SettingsMissed);
    let br3 = br2 + 44.0;
    g.line(b.x + 23.0, br3, b.x + b.w - 23.0, br3, p.line, 1.0);
    g.text("完成任务之后", b.x + 23.0, br3 + 5.0, 330.0, 20.0, 13.0, p.ink, 600, Align::Left);
    g.text("自动离开未完成区域，折叠进底部的「已完成」。", b.x + 23.0, br3 + 25.0, 430.0, 17.0, 10.8, p.ink_muted, 500, Align::Left);
    value_pill(g, p, b.x + b.w - 23.0 - 88.0, br3 + 11.0, 88.0, "自动折叠", true);

    // Card C: startup and background
    let c = Rect::new(CX, b.y + b.h + 14.0, col_w, BOTTOM - (b.y + b.h + 14.0));
    draw_card(g, app, c.x, c.y, c.w, c.h, 28.0);
    g.fill_round(c.x + 23.0, c.y + 16.0, 28.0, 28.0, 10.0, p.accent_soft);
    g.glyph(glyph::POWER, c.x + 29.0, c.y + 22.0, 16.0, 16.0, 14.0, p.accent_strong);
    g.text("启动与后台", c.x + 59.0, c.y + 15.0, 240.0, 30.0, 15.0, p.ink, 700, Align::Left);
    let cr = c.y + 52.0;
    g.text("开机自动启动", c.x + 23.0, cr, 260.0, 20.0, 13.0, p.ink, 600, Align::Left);
    g.text("登录 Windows 后自动在托盘后台运行。", c.x + 23.0, cr + 20.0, 400.0, 17.0, 10.8, p.ink_muted, 500, Align::Left);
    draw_switch(g, c.x + c.w - 23.0 - 48.0, cr + 7.0, st.autostart, p.accent, p.switch_off);
    h(hits, c.x + c.w - 23.0 - 53.0, cr + 2.0, 58.0, 38.0, Action::SettingsAutostart);
    let cr2 = cr + 54.0;
    g.line(c.x + 23.0, cr2, c.x + c.w - 23.0, cr2, p.line, 1.0);
    g.text("点 × 关闭窗口", c.x + 23.0, cr2 + 7.0, 300.0, 20.0, 13.0, p.ink, 600, Align::Left);
    g.text("完全退出，结束所有线程并释放内存。", c.x + 23.0, cr2 + 27.0, 400.0, 17.0, 10.8, p.ink_muted, 500, Align::Left);
    value_pill(g, p, c.x + c.w - 23.0 - 90.0, cr2 + 16.0, 90.0, "完全退出", false);
    let cr3 = cr2 + 56.0;
    g.line(c.x + 23.0, cr3, c.x + c.w - 23.0, cr3, p.line, 1.0);
    g.text("点 — 最小化", c.x + 23.0, cr3 + 7.0, 300.0, 20.0, 13.0, p.ink, 600, Align::Left);
    g.text("隐藏到托盘，定时提醒仍在后台继续。", c.x + 23.0, cr3 + 27.0, 400.0, 17.0, 10.8, p.ink_muted, 500, Align::Left);
    value_pill(g, p, c.x + c.w - 23.0 - 90.0, cr3 + 16.0, 90.0, "继续提醒", true);
    let cr4 = cr3 + 53.0;
    g.line(c.x + 23.0, cr4, c.x + c.w - 23.0, cr4, p.line, 1.0);
    g.text("显示 / 隐藏快捷键", c.x + 23.0, cr4 + 4.0, 300.0, 20.0, 13.0, p.ink, 600, Align::Left);
    let hk_desc = if app.hotkey_capture {
        "按住 Ctrl / Alt / Shift / Win 再按一个键；Esc 取消"
    } else {
        "点击右侧按钮，可重新设置显示 / 隐藏的全局快捷键"
    };
    g.text(hk_desc, c.x + 23.0, cr4 + 24.0, 390.0, 17.0, 10.3, if app.hotkey_capture { p.accent_strong } else { p.ink_muted }, 600, Align::Left);
    let hk_w = 156.0;
    let hk_x = c.x + c.w - 23.0 - hk_w;
    let hk_y = cr4 + 14.0;
    if app.hotkey_capture {
        g.fill_round(hk_x, hk_y, hk_w, 29.0, 10.0, p.accent_softer);
        g.stroke_round(hk_x, hk_y, hk_w, 29.0, 10.0, p.accent_line, 1.2);
        g.text("请按新组合键…", hk_x, hk_y, hk_w, 29.0, 11.0, p.accent_strong, 700, Align::Center);
    } else {
        g.fill_round(hk_x, hk_y, hk_w, 29.0, 10.0, p.surface_soft);
        g.text(&st.hotkey.to_uppercase(), hk_x, hk_y, hk_w, 29.0, 11.0, p.ink_soft, 700, Align::Center);
    }
    h(hits, hk_x, hk_y, hk_w, 29.0, Action::SettingsHotkeyEdit);

    // Right column: sound
    let s = Rect::new(rx, top, col_w, 342.0);
    draw_card(g, app, s.x, s.y, s.w, s.h, 28.0);
    g.fill_round(s.x + 23.0, s.y + 16.0, 28.0, 28.0, 10.0, p.accent_soft);
    g.glyph(glyph::VOLUME, s.x + 29.0, s.y + 22.0, 16.0, 16.0, 14.0, p.accent_strong);
    g.text("提示音", s.x + 59.0, s.y + 15.0, 240.0, 30.0, 15.0, p.ink, 700, Align::Left);
    let sr = s.y + 52.0;
    g.text("界面提示音", s.x + 23.0, sr, 300.0, 20.0, 13.0, p.ink, 600, Align::Left);
    g.text("不同操作使用不同的短音色，提醒卡片更明显。", s.x + 23.0, sr + 20.0, 440.0, 17.0, 10.8, p.ink_muted, 500, Align::Left);
    draw_switch(g, s.x + s.w - 23.0 - 48.0, sr + 7.0, st.sound_enabled, p.accent, p.switch_off);
    h(hits, s.x + s.w - 23.0 - 53.0, sr + 2.0, 58.0, 38.0, Action::SettingsSound);
    let vr = s.y + 112.0;
    g.glyph(glyph::VOLUME, s.x + 23.0, vr + 6.0, 18.0, 18.0, 14.0, p.ink_muted);
    let track_x = s.x + 49.0;
    let value_x = s.x + s.w - 23.0 - 38.0;
    let track_w = value_x - 14.0 - track_x;
    let track_y = vr + 15.0;
    g.fill_round(track_x, track_y - 3.5, track_w, 7.0, 3.5, p.surface_soft);
    let fill_w = track_w * st.volume.min(100) as f32 / 100.0;
    if fill_w > 0.0 { g.fill_round(track_x, track_y - 3.5, fill_w, 7.0, 3.5, p.accent); }
    g.fill_circle(track_x + fill_w, track_y, 8.5, p.surface);
    g.stroke_circle(track_x + fill_w, track_y, 8.5, p.line_strong, 1.0);
    g.num(&format!("{}%", st.volume), value_x, vr, 40.0, 30.0, 12.0, p.ink_soft, 600, Align::Right);
    for v in 0..=100u8 {
        let x0 = track_x + track_w * v as f32 / 100.0;
        let x1 = track_x + track_w * (v as f32 + 1.0) / 100.0;
        h(hits, x0, vr + 2.0, (x1 - x0).max(1.0), 28.0, Action::SettingsVolume(v));
    }
    let rline = s.y + 152.0;
    g.line(s.x + 23.0, rline, s.x + s.w - 23.0, rline, p.line, 1.0);
    let row_a = s.y + 160.0;
    g.fill_round(s.x + 23.0, row_a + 8.0, 34.0, 34.0, 12.0, p.accent_soft);
    draw_icon_kind(g, IconKind::Bell, s.x + 40.0, row_a + 25.0, 17.0, p.accent_strong);
    g.text("提醒弹出", s.x + 68.0, row_a + 4.0, 220.0, 22.0, 12.0, p.ink, 600, Align::Left);
    g.text("清泉 · 柔和上升的轻铃声", s.x + 68.0, row_a + 25.0, 260.0, 18.0, 10.5, p.ink_muted, 500, Align::Left);
    let bars_a = [5.0f32, 10.0, 17.0, 11.0, 22.0, 13.0, 18.0, 7.0];
    let wave_x = s.x + s.w - 23.0 - 30.0 - 12.0 - 48.0;
    for (i, bh) in bars_a.iter().enumerate() {
        g.fill_round(wave_x + i as f32 * 5.5, row_a + 25.0 - bh * 0.5, 2.2, *bh, 1.1, p.accent);
    }
    g.fill_circle(s.x + s.w - 23.0 - 15.0, row_a + 25.0, 15.0, p.accent_soft);
    g.glyph(glyph::PLAY, s.x + s.w - 23.0 - 20.0, row_a + 20.0, 10.0, 10.0, 8.0, p.accent_strong);
    h(hits, s.x + s.w - 23.0 - 35.0, row_a + 5.0, 40.0, 40.0, Action::SettingsPreviewReminder);
    let row_b = row_a + 50.0;
    g.fill_round(s.x + 23.0, row_b + 8.0, 34.0, 34.0, 12.0, p.tones[1].pc_soft);
    draw_icon_kind(g, IconKind::Activity, s.x + 40.0, row_b + 25.0, 17.0, p.tones[1].pc_strong);
    g.text("任务操作", s.x + 68.0, row_b + 4.0, 220.0, 22.0, 12.0, p.ink, 600, Align::Left);
    g.text("添加 / 标星 / 完成 / 删除，各有独立短音", s.x + 68.0, row_b + 25.0, 280.0, 18.0, 10.5, p.ink_muted, 500, Align::Left);
    let bars_b = [6.0f32, 13.0, 8.0, 18.0, 10.0, 14.0, 7.0];
    for (i, bh) in bars_b.iter().enumerate() {
        g.fill_round(wave_x + i as f32 * 5.5, row_b + 25.0 - bh * 0.5, 2.2, *bh, 1.1, p.tones[1].pc);
    }
    g.fill_circle(s.x + s.w - 23.0 - 15.0, row_b + 25.0, 15.0, p.tones[1].pc_soft);
    g.glyph(glyph::PLAY, s.x + s.w - 23.0 - 20.0, row_b + 20.0, 10.0, 10.0, 8.0, p.tones[1].pc_strong);
    h(hits, s.x + s.w - 23.0 - 35.0, row_b + 5.0, 40.0, 40.0, Action::SettingsPreviewTasks);
    let note_y = s.y + s.h - 48.0;
    g.line(s.x + 23.0, note_y, s.x + s.w - 23.0, note_y, p.line, 1.0);
    g.fill_circle(s.x + 31.0, note_y + 22.0, 6.0, p.surface);
    g.text("i", s.x + 25.0, note_y + 14.0, 12.0, 16.0, 9.5, p.ink_muted, 700, Align::Center);
    g.text("可随时静音；所有提示音都随程序存放在安装目录，不联网加载。", s.x + 43.0, note_y + 11.0, s.w - 68.0, 22.0, 10.5, p.ink_muted, 500, Align::Left);

    // Right column: data storage
    let d = Rect::new(rx, s.y + s.h + 14.0, col_w, BOTTOM - (s.y + s.h + 14.0));
    draw_card(g, app, d.x, d.y, d.w, d.h, 28.0);
    g.fill_round(d.x + 23.0, d.y + 16.0, 28.0, 28.0, 10.0, p.accent_soft);
    draw_icon_kind(g, IconKind::Folder, d.x + 37.0, d.y + 30.0, 17.0, p.accent_strong);
    g.text("数据存储", d.x + 59.0, d.y + 15.0, 240.0, 30.0, 15.0, p.ink, 700, Align::Left);
    let pbox = Rect::new(d.x + 23.0, d.y + 50.0, d.w - 46.0, 52.0);
    g.fill_round(pbox.x, pbox.y, pbox.w, pbox.h, 15.0, p.surface_soft);
    g.fill_round(pbox.x + 11.0, pbox.y + 10.5, 31.0, 31.0, 10.0, p.accent_soft);
    draw_icon_kind(g, IconKind::Folder, pbox.x + 26.5, pbox.y + 26.0, 16.0, p.accent_strong);
    let open_w = 82.0;
    g.text_trim(&app.store.display_dir(), pbox.x + 51.0, pbox.y + 7.0, pbox.w - 51.0 - open_w - 20.0, 22.0, 10.6, p.ink, 600, Align::Left);
    g.text("设置 · 任务 · 提醒记录 · 日志 · 备份", pbox.x + 51.0, pbox.y + 26.0, pbox.w - 51.0 - 8.0, 18.0, 10.0, p.ink_muted, 500, Align::Left);
    g.fill_round(pbox.x + pbox.w - 12.0 - open_w, pbox.y + 11.0, open_w, 29.0, 10.0, p.surface);
    g.stroke_round(pbox.x + pbox.w - 12.0 - open_w, pbox.y + 11.0, open_w, 29.0, 10.0, p.line, 1.0);
    g.text("打开文件夹", pbox.x + pbox.w - 12.0 - open_w, pbox.y + 11.0, open_w, 29.0, 10.5, p.ink_soft, 600, Align::Center);
    h(hits, pbox.x + pbox.w - 12.0 - open_w, pbox.y + 11.0, open_w, 29.0, Action::SettingsOpenData);
    let dr1 = pbox.y + pbox.h + 8.0;
    g.text("数据位置", d.x + 23.0, dr1, 300.0, 20.0, 13.0, p.ink, 600, Align::Left);
    g.text("不写入 AppData、Temp 或文档目录，也不会在别处新建文件夹。", d.x + 23.0, dr1 + 20.0, 420.0, 17.0, 10.5, p.ink_muted, 500, Align::Left);
    value_pill(g, p, d.x + d.w - 23.0 - 90.0, dr1 + 8.0, 90.0, "随程序目录", false);
    let dr2 = dr1 + 49.0;
    g.line(d.x + 23.0, dr2 - 3.0, d.x + d.w - 23.0, dr2 - 3.0, p.line, 1.0);
    g.text("备份与迁移", d.x + 23.0, dr2 + 6.0, 300.0, 20.0, 13.0, p.ink, 600, Align::Left);
    g.text("复制整个安装文件夹，就能带走全部数据。", d.x + 23.0, dr2 + 26.0, 420.0, 17.0, 10.5, p.ink_muted, 500, Align::Left);
    value_pill(g, p, d.x + d.w - 23.0 - 64.0, dr2 + 13.0, 64.0, "便携", false);
    let dn_y = d.y + d.h - 22.0 - 62.0;
    g.fill_round(d.x + 23.0, dn_y, d.w - 46.0, 62.0, 13.0, p.sage_soft);
    g.fill_circle(d.x + 42.0, dn_y + 26.0, 8.0, p.sage);
    draw_check(g, d.x + 42.0, dn_y + 26.0, 11.0, Color::white(1.0), 1.8);
    g.text_wrap("所有产生的文件都在安装目录内。即使程序装在 C 盘，也只在 C 盘的安装目录里存放，不会另选系统目录。", d.x + 60.0, dn_y + 13.0, d.w - 99.0, 44.0, 10.8, p.ink_soft, 500, Align::Left);
}
/// During a slider drag only the horizontal position matters, so this accepts
/// any y (and includes the collapsed-sidebar offset).
pub fn settings_volume_from_x(app: &App, screen_x: f32) -> u8 {
    let x = screen_x + if app.sidebar_collapsed { CONTENT_SHIFT } else { 0.0 };
    let col_w = (CW - 20.0) / 2.0;
    let s_x = CX + col_w + 20.0;
    let track_x = s_x + 49.0;
    let value_x = s_x + col_w - 23.0 - 38.0;
    let track_w = value_x - 14.0 - track_x;
    (((x - track_x) / track_w).clamp(0.0, 1.0) * 100.0).round() as u8
}

fn draw_modal(app: &App, g: &Gfx, hits: &mut Vec<Hit>) {
    let p = &app.palette;
    let Some(modal) = app.modal else { return };
    g.fill_rect(0.0, 0.0, W, H, Color::black(if p.dark { 0.56 } else { 0.46 }));
    match modal {
        Modal::DeletePreset(id) => {
            let Some(pr) = app.data.preset(id) else {
                h(hits, 0.0, 0.0, W, H, Action::ModalCancel);
                return;
            };
            let w = 486.0;
            let hh = 386.0;
            let x = (W - w) * 0.5;
            let y = (H - hh) * 0.5;
            g.soft_shadow(x, y, w, hh, 29.0, p.dark);
            g.fill_round(x, y, w, hh, 29.0, p.surface);
            g.stroke_round(x, y, w, hh, 29.0, p.line, 1.0);
            g.fill_circle(x + w - 37.0, y + 37.0, 15.0, p.surface_soft);
            g.line(x + w - 43.0, y + 31.0, x + w - 31.0, y + 43.0, p.ink_muted, 1.6);
            g.line(x + w - 31.0, y + 31.0, x + w - 43.0, y + 43.0, p.ink_muted, 1.6);
            h(hits, x + w - 55.0, y + 20.0, 38.0, 36.0, Action::ModalCancel);
            g.fill_round(x + 28.0, y + 28.0, 48.0, 48.0, 16.0, p.danger_soft);
            g.glyph(glyph::DELETE, x + 40.0, y + 40.0, 24.0, 24.0, 19.0, p.danger);
            g.text(&format!("删除「{}」？", pr.name), x + 28.0, y + 91.0, w - 56.0, 32.0, 23.0, p.ink, 700, Align::Left);
            g.text_wrap("删除后，这个预设将不再提醒。它的星期、时间段、间隔、提醒文案，以及尚未触发的稍后提醒都会被移除。", x + 28.0, y + 130.0, w - 56.0, 48.0, 13.0, p.ink_soft, 400, Align::Left);
            let tone = p.tone(pr.tone);
            g.fill_round(x + 28.0, y + 184.0, w - 56.0, 62.0, 16.0, p.surface_soft);
            g.stroke_round(x + 28.0, y + 184.0, w - 56.0, 62.0, 16.0, p.line, 1.0);
            g.fill_round(x + 40.0, y + 196.0, 38.0, 38.0, 12.0, tone.pc_soft);
            draw_icon_kind(g, pr.icon, x + 59.0, y + 215.0, 20.0, tone.pc_strong);
            g.text_trim(&pr.name, x + 88.0, y + 192.0, 230.0, 22.0, 14.0, p.ink, 700, Align::Left);
            let meta = format!("{} · 每 {} 分钟 · {} 个时间段", weekday_summary(&pr.weekdays), pr.interval_min, pr.periods.len());
            g.text(&meta, x + 88.0, y + 214.0, 300.0, 18.0, 10.8, p.ink_muted, 500, Align::Left);
            if let Some(o) = next_occurrence(pr, app.now) {
                g.text(&format!("下一次 {}", format_time(o.minute)), x + w - 140.0, y + 204.0, 100.0, 20.0, 10.5, p.danger, 600, Align::Right);
            }
            g.stroke_circle(x + 35.0, y + 267.0, 7.5, p.danger, 1.3);
            g.text("i", x + 28.0, y + 257.0, 14.0, 20.0, 10.5, p.danger, 700, Align::Center);
            g.text("此操作无法撤销；「今日清单」里的任务和其他预设不受影响。", x + 48.0, y + 257.0, w - 76.0, 22.0, 11.0, p.danger, 500, Align::Left);
            let half = (w - 56.0 - 9.0) * 0.5;
            g.fill_round(x + 28.0, y + 314.0, half, 46.0, 15.0, p.surface_soft);
            g.text("取消", x + 28.0, y + 314.0, half, 46.0, 13.5, p.ink_soft, 700, Align::Center);
            h(hits, x + 28.0, y + 314.0, half, 46.0, Action::ModalCancel);
            g.gradient_round(x + 28.0 + half + 9.0, y + 314.0, half, 46.0, 15.0, p.danger, p.danger.alpha(0.9), true);
            g.glyph(glyph::DELETE, x + 28.0 + half + 9.0 + half * 0.5 - 50.0, y + 326.0, 18.0, 22.0, 14.0, Color::white(1.0));
            g.text("删除预设", x + 28.0 + half + 9.0 + half * 0.5 - 27.0, y + 314.0, 80.0, 46.0, 13.5, Color::white(1.0), 700, Align::Left);
            h(hits, x + 28.0 + half + 9.0, y + 314.0, half, 46.0, Action::ModalConfirm);
        }
        Modal::DeleteOnce(id) => {
            let Some(o) = app.data.once(id) else {
                h(hits, 0.0, 0.0, W, H, Action::ModalCancel);
                return;
            };
            let w = 486.0;
            let hh = 370.0;
            let x = (W - w) * 0.5;
            let y = (H - hh) * 0.5;
            g.soft_shadow(x, y, w, hh, 29.0, p.dark);
            g.fill_round(x, y, w, hh, 29.0, p.surface);
            g.stroke_round(x, y, w, hh, 29.0, p.line, 1.0);
            g.fill_circle(x + w - 37.0, y + 37.0, 15.0, p.surface_soft);
            g.line(x + w - 43.0, y + 31.0, x + w - 31.0, y + 43.0, p.ink_muted, 1.6);
            g.line(x + w - 31.0, y + 31.0, x + w - 43.0, y + 43.0, p.ink_muted, 1.6);
            h(hits, x + w - 55.0, y + 20.0, 38.0, 36.0, Action::ModalCancel);
            g.fill_round(x + 28.0, y + 28.0, 48.0, 48.0, 16.0, p.danger_soft);
            g.glyph(glyph::DELETE, x + 40.0, y + 40.0, 24.0, 24.0, 19.0, p.danger);
            g.text("删除这条一次性提醒？", x + 28.0, y + 91.0, w - 56.0, 32.0, 23.0, p.ink, 700, Align::Left);
            g.text_wrap("删除后，这条提醒将不再出现，也不会进入已处理或已错过记录。此操作无法撤销。", x + 28.0, y + 130.0, w - 56.0, 48.0, 13.0, p.ink_soft, 400, Align::Left);
            g.fill_round(x + 28.0, y + 184.0, w - 56.0, 62.0, 16.0, p.surface_soft);
            g.stroke_round(x + 28.0, y + 184.0, w - 56.0, 62.0, 16.0, p.line, 1.0);
            g.fill_round(x + 40.0, y + 196.0, 38.0, 38.0, 12.0, p.accent_soft);
            draw_icon_kind(g, IconKind::Ticket, x + 59.0, y + 215.0, 20.0, p.accent_strong);
            g.text_trim(&o.title, x + 88.0, y + 192.0, w - 170.0, 22.0, 14.0, p.ink, 700, Align::Left);
            g.text(&format!("{} {} · {}", o.date.month_day(), o.date.weekday_short(), format_time(o.minute)), x + 88.0, y + 214.0, 320.0, 18.0, 10.8, p.ink_muted, 500, Align::Left);
            g.text("删除后无法恢复", x + 28.0, y + 257.0, w - 56.0, 22.0, 11.0, p.danger, 500, Align::Left);
            let half = (w - 56.0 - 9.0) * 0.5;
            g.fill_round(x + 28.0, y + 298.0, half, 46.0, 15.0, p.surface_soft);
            g.text("取消", x + 28.0, y + 298.0, half, 46.0, 13.5, p.ink_soft, 700, Align::Center);
            h(hits, x + 28.0, y + 298.0, half, 46.0, Action::ModalCancel);
            g.fill_round(x + 28.0 + half + 9.0, y + 298.0, half, 46.0, 15.0, p.danger);
            g.text("删除提醒", x + 28.0 + half + 9.0, y + 298.0, half, 46.0, 13.5, Color::white(1.0), 700, Align::Center);
            h(hits, x + 28.0 + half + 9.0, y + 298.0, half, 46.0, Action::ModalConfirm);
        }
        Modal::DiscardDraft(_) => {
            let w = 448.0;
            let hh = 286.0;
            let x = (W - w) * 0.5;
            let y = (H - hh) * 0.5;
            g.soft_shadow(x, y, w, hh, 29.0, p.dark);
            g.fill_round(x, y, w, hh, 29.0, p.surface);
            g.stroke_round(x, y, w, hh, 29.0, p.line, 1.0);
            g.fill_round(x + 28.0, y + 28.0, 48.0, 48.0, 16.0, p.accent_soft);
            g.text("!", x + 28.0, y + 34.0, 48.0, 36.0, 25.0, p.accent_strong, 700, Align::Center);
            g.text("放弃未保存的修改？", x + 28.0, y + 91.0, w - 56.0, 32.0, 23.0, p.ink, 700, Align::Left);
            g.text_wrap("你对这个预设的修改还没有保存。放弃后，这些修改将无法恢复。", x + 28.0, y + 130.0, w - 56.0, 46.0, 13.0, p.ink_soft, 400, Align::Left);
            let half = (w - 56.0 - 9.0) * 0.5;
            g.fill_round(x + 28.0, y + 214.0, half, 46.0, 15.0, p.surface_soft);
            g.text("继续编辑", x + 28.0, y + 214.0, half, 46.0, 13.5, p.ink_soft, 700, Align::Center);
            h(hits, x + 28.0, y + 214.0, half, 46.0, Action::ModalCancel);
            g.fill_round(x + 28.0 + half + 9.0, y + 214.0, half, 46.0, 15.0, p.danger);
            g.text("放弃修改", x + 28.0 + half + 9.0, y + 214.0, half, 46.0, 13.5, Color::white(1.0), 700, Align::Center);
            h(hits, x + 28.0 + half + 9.0, y + 214.0, half, 46.0, Action::ModalConfirm);
        }
        Modal::Completed(date) => {
            let tasks = app.today_completed(date);
            let rows = tasks.len().min(8);
            let w = 560.0;
            let hh = if rows == 0 { 204.0 } else { 164.0 + rows as f32 * 52.0 };
            let x = (W - w) * 0.5;
            let y = (H - hh) * 0.5;
            g.soft_shadow(x, y, w, hh, 29.0, p.dark);
            g.fill_round(x, y, w, hh, 29.0, p.surface);
            g.stroke_round(x, y, w, hh, 29.0, p.line, 1.0);
            g.fill_round(x + 28.0, y + 24.0, 40.0, 40.0, 14.0, p.sage_soft);
            g.fill_circle(x + 48.0, y + 44.0, 12.5, p.sage);
            draw_check(g, x + 48.0, y + 44.0, 13.0, Color::white(1.0), 2.1);
            g.text("已完成的任务", x + 80.0, y + 22.0, 300.0, 32.0, 22.0, p.ink, 700, Align::Left);
            g.text(&format!("{} · {}", date.full_label(), date.weekday_label()), x + 80.0, y + 52.0, 400.0, 20.0, 12.0, p.ink_muted, 500, Align::Left);
            g.line(x + 28.0, y + 82.0, x + w - 28.0, y + 82.0, p.line, 1.0);
            if tasks.is_empty() {
                g.text("还没有已完成的任务。", x + 28.0, y + 95.0, w - 56.0, 24.0, 13.0, p.ink_muted, 500, Align::Center);
            }
            let mut ry = y + 90.0;
            for t in tasks.iter().take(rows) {
                g.fill_round(x + 28.0, ry, w - 56.0, 46.0, 14.0, p.surface_soft);
                g.stroke_circle(x + 50.0, ry + 23.0, 9.0, p.sage, 1.6);
                draw_check(g, x + 50.0, ry + 23.0, 9.0, p.sage, 1.8);
                g.text_trim(&t.text, x + 70.0, ry, w - 56.0 - 42.0 - 68.0, 46.0, 13.5, p.ink_soft, 500, Align::Left);
                g.fill_round(x + w - 28.0 - 70.0, ry + 9.0, 58.0, 28.0, 10.0, p.surface);
                g.text("恢复", x + w - 28.0 - 70.0, ry + 9.0, 58.0, 28.0, 11.0, p.accent_strong, 700, Align::Center);
                h(hits, x + w - 28.0 - 70.0, ry + 9.0, 58.0, 28.0, Action::UndoTask(t.id));
                ry += 52.0;
            }
            let btn_y = y + hh - 22.0 - 40.0;
            g.fill_round(x + w * 0.5 - 70.0, btn_y, 140.0, 40.0, 14.0, p.accent_softer);
            g.text("关闭", x + w * 0.5 - 70.0, btn_y, 140.0, 40.0, 12.5, p.accent_strong, 700, Align::Center);
            h(hits, x + w * 0.5 - 70.0, btn_y, 140.0, 40.0, Action::ModalCancel);
        }
        Modal::History => {
            let mut rows: Vec<&OneTime> = app.data.once.iter().filter(|o| o.status != OnceStatus::Pending).collect();
            rows.sort_by_key(|o| std::cmp::Reverse(o.settled_at.unwrap_or(0)));
            let shown = rows.len().min(9);
            let w = 610.0;
            let hh = if rows.is_empty() { 244.0 } else { 160.0 + shown as f32 * 48.0 };
            let x = (W - w) * 0.5;
            let y = (H - hh) * 0.5;
            g.soft_shadow(x, y, w, hh, 29.0, p.dark);
            g.fill_round(x, y, w, hh, 29.0, p.surface);
            g.stroke_round(x, y, w, hh, 29.0, p.line, 1.0);
            g.fill_round(x + 28.0, y + 24.0, 40.0, 40.0, 14.0, p.accent_soft);
            g.glyph(glyph::HISTORY, x + 38.0, y + 34.0, 20.0, 20.0, 17.0, p.accent_strong);
            g.text("提醒记录", x + 80.0, y + 22.0, 300.0, 32.0, 22.0, p.ink, 700, Align::Left);
            g.text("一次性提醒 · 已处理与已错过", x + 80.0, y + 52.0, 400.0, 20.0, 12.0, p.ink_muted, 500, Align::Left);
            g.line(x + 28.0, y + 82.0, x + w - 28.0, y + 82.0, p.line, 1.0);
            if rows.is_empty() {
                g.text("这里还没有已处理或已错过的提醒。", x + 28.0, y + 106.0, w - 56.0, 30.0, 13.5, p.ink_muted, 500, Align::Center);
            } else {
                let mut ry = y + 94.0;
                for o in rows.iter().take(shown) {
                    g.fill_round(x + 28.0, ry, w - 56.0, 42.0, 13.0, p.surface_soft);
                    let handled = o.status == OnceStatus::Handled;
                    g.fill_circle(x + 48.0, ry + 21.0, 12.0, if handled { p.sage_soft } else { p.accent_soft });
                    if handled { draw_check(g, x + 48.0, ry + 21.0, 12.0, p.sage, 2.0); }
                    else { g.glyph(glyph::CANCEL, x + 40.0, ry + 13.0, 16.0, 16.0, 11.0, p.accent_strong); }
                    g.text_trim(&o.title, x + 68.0, ry, w - 56.0 - 40.0 - 160.0, 42.0, 13.0, p.ink, 600, Align::Left);
                    g.text(&format!("{} {}  ·  {}", o.date.month_day(), format_time(o.minute), if handled { "已处理" } else { "已错过" }), x + w - 28.0 - 170.0, ry, 160.0, 42.0, 10.5, if handled { p.ink_muted } else { p.accent_strong }, 500, Align::Right);
                    ry += 48.0;
                }
            }
            let btn_y = y + hh - 22.0 - 40.0;
            g.fill_round(x + w * 0.5 - 70.0, btn_y, 140.0, 40.0, 14.0, p.accent_softer);
            g.text("关闭", x + w * 0.5 - 70.0, btn_y, 140.0, 40.0, 12.5, p.accent_strong, 700, Align::Center);
            h(hits, x + w * 0.5 - 70.0, btn_y, 140.0, 40.0, Action::ModalCancel);
        }
        Modal::TimePicker(tp) => {
            let w = 600.0;
            let hh = if tp.minutes_expanded { 502.0 } else { 396.0 };
            let x = (W - w) * 0.5;
            let y = (H - hh) * 0.5;
            g.soft_shadow(x, y, w, hh, 29.0, p.dark);
            g.fill_round(x, y, w, hh, 29.0, p.surface);
            g.stroke_round(x, y, w, hh, 29.0, p.line, 1.0);
            let (title, sub) = match tp.target {
                TimeTarget::OnceTime => ("选择提醒时间", "先选小时，再选分钟；分钟不够可展开全部 · 最后点「确定」"),
                TimeTarget::EditorSegStart(_) => ("选择时间段开始时间", "先选小时，再选分钟；每段从开始时刻独立计时"),
                TimeTarget::EditorSegEnd(_) => ("选择时间段结束时间", "先选小时，再选分钟；结束时刻正好到点也会提醒"),
            };
            g.text(title, x + 32.0, y + 22.0, w - 220.0, 34.0, 24.0, p.ink, 700, Align::Left);
            g.text(sub, x + 32.0, y + 59.0, w - 220.0, 20.0, 11.5, p.ink_muted, 500, Align::Left);
            g.num(&format!("{:02}:{:02}", tp.hour, tp.minute), x + w - 208.0, y + 17.0, 176.0, 52.0, 38.0, p.accent_strong, 600, Align::Right);
            g.line(x + 32.0, y + 90.0, x + w - 32.0, y + 90.0, p.line, 1.0);
            // Hours: 8 columns × 3 rows.
            g.text("小时（00–23）", x + 32.0, y + 98.0, 240.0, 18.0, 11.5, p.ink_soft, 700, Align::Left);
            let hour_grid_y = y + 120.0;
            for hr in 0..24u8 {
                let col = hr as usize % 8;
                let row = hr as usize / 8;
                let bx = x + 32.0 + col as f32 * 68.0;
                let by = hour_grid_y + row as f32 * 32.0;
                let selected = tp.hour == hr;
                g.fill_round(bx, by, 60.0, 28.0, 10.0, if selected { p.accent_strong } else { p.surface_soft });
                g.num(&format!("{:02}", hr), bx, by, 60.0, 28.0, 13.5, if selected { Color::white(1.0) } else { p.ink_soft }, 600, Align::Center);
                h(hits, bx, by, 60.0, 28.0, Action::TimePickerHour(hr));
            }
            // Minutes: four quick choices by default; the full 00–59 grid is
            // deliberately collapsed behind one explicit expand button.
            if tp.minutes_expanded {
                g.text("分钟（00–59）", x + 32.0, y + 225.0, 240.0, 18.0, 11.5, p.ink_soft, 700, Align::Left);
                g.text("收起", x + w - 32.0 - 64.0, y + 225.0, 64.0, 18.0, 11.0, p.accent_strong, 700, Align::Right);
                h(hits, x + w - 32.0 - 68.0, y + 221.0, 68.0, 25.0, Action::TimePickerMinutesToggle);
                let minute_grid_y = y + 247.0;
                for m in 0..60u8 {
                    let col = m as usize % 10;
                    let row = m as usize / 10;
                    let bx = x + 32.0 + col as f32 * 53.2;
                    let by = minute_grid_y + row as f32 * 29.0;
                    let selected = tp.minute == m;
                    g.fill_round(bx, by, 49.2, 26.0, 8.0, if selected { p.accent_strong } else { p.surface_soft });
                    g.num(&format!("{:02}", m), bx, by, 49.2, 26.0, 12.0, if selected { Color::white(1.0) } else { p.ink_soft }, 600, Align::Center);
                    h(hits, bx, by, 49.2, 26.0, Action::TimePickerMinute(m));
                }
            } else {
                g.text("分钟（快捷选择）", x + 32.0, y + 225.0, 240.0, 18.0, 11.5, p.ink_soft, 700, Align::Left);
                let quick = [0u8, 15, 30, 45];
                if !quick.contains(&tp.minute) {
                    g.text(&format!("当前选中 {:02} 分 · 展开全部分钟可选", tp.minute), x + w - 32.0 - 270.0, y + 225.0, 270.0, 18.0, 10.5, p.accent_strong, 600, Align::Right);
                }
                let bw = 124.0;
                let gap = 6.0;
                let start_x = x + (w - (4.0 * bw + 3.0 * gap)) * 0.5;
                for (i, m) in quick.iter().enumerate() {
                    let bx = start_x + i as f32 * (bw + gap);
                    let by = y + 247.0;
                    let selected = tp.minute == *m;
                    g.fill_round(bx, by, bw, 32.0, 11.0, if selected { p.accent_strong } else { p.surface_soft });
                    g.num(&format!("{:02}", m), bx, by, bw, 32.0, 15.0, if selected { Color::white(1.0) } else { p.ink_soft }, 600, Align::Center);
                    h(hits, bx, by, bw, 32.0, Action::TimePickerMinute(*m));
                }
                g.fill_round(x + 32.0, y + 289.0, w - 64.0, 29.0, 10.0, p.accent_softer);
                g.stroke_round(x + 32.0, y + 289.0, w - 64.0, 29.0, 10.0, p.accent_line, 1.0);
                g.text("展开全部分钟（00–59）", x + 32.0, y + 289.0, w - 64.0, 29.0, 11.5, p.accent_strong, 700, Align::Center);
                h(hits, x + 32.0, y + 289.0, w - 64.0, 29.0, Action::TimePickerMinutesToggle);
            }
            let btn_y = y + hh - 22.0 - 42.0;
            g.fill_round(x + 32.0, btn_y, 98.0, 42.0, 14.0, p.accent_soft);
            g.text("现在", x + 32.0, btn_y, 98.0, 42.0, 12.5, p.accent_strong, 700, Align::Center);
            h(hits, x + 32.0, btn_y, 98.0, 42.0, Action::TimePickerNow);
            let confirm_x = x + w - 32.0 - 118.0;
            let cancel_x = confirm_x - 10.0 - 92.0;
            g.fill_round(cancel_x, btn_y, 92.0, 42.0, 14.0, p.surface_soft);
            g.text("取消", cancel_x, btn_y, 92.0, 42.0, 12.5, p.ink_soft, 700, Align::Center);
            h(hits, cancel_x, btn_y, 92.0, 42.0, Action::TimePickerCancel);
            g.gradient_round(confirm_x, btn_y, 118.0, 42.0, 14.0, p.accent, p.accent_strong, true);
            g.text("确定", confirm_x, btn_y, 118.0, 42.0, 13.0, Color::white(1.0), 700, Align::Center);
            h(hits, confirm_x, btn_y, 118.0, 42.0, Action::TimePickerConfirm);
        }
    }
}
fn draw_calendar(app: &App, g: &Gfx, cal: CalendarState, hits: &mut Vec<Hit>) {
    let p = &app.palette;
    let x = 524.0;
    let y = 146.0;
    let w = 324.0;
    let ch = 306.0;
    g.soft_shadow(x, y, w, ch, 20.0, p.dark);
    g.fill_round(x, y, w, ch, 20.0, p.surface);
    g.stroke_round(x, y, w, ch, 20.0, p.line_strong, 1.0);
    let header = format!("{}年{}月", cal.year, cal.month);
    g.text(&header, x + 48.0, y + 12.0, w - 96.0, 30.0, 14.0, p.ink, 700, Align::Center);
    g.fill_circle(x + 26.0, y + 27.0, 14.0, p.surface_soft);
    draw_chevron(g, x + 26.0, y + 27.0, 9.0, 3, p.ink_soft);
    h(hits, x + 10.0, y + 10.0, 32.0, 34.0, Action::CalendarPrev);
    g.fill_circle(x + w - 26.0, y + 27.0, 14.0, p.surface_soft);
    draw_chevron(g, x + w - 26.0, y + 27.0, 9.0, 2, p.ink_soft);
    h(hits, x + w - 42.0, y + 10.0, 32.0, 34.0, Action::CalendarNext);
    let cell_w = (w - 24.0) / 7.0;
    for i in 0..7 {
        g.text(WEEKDAY_CH[i], x + 12.0 + i as f32 * cell_w, y + 48.0, cell_w, 22.0, 10.5, p.ink_muted, 600, Align::Center);
    }
    let first = Date::new(cal.year, cal.month, 1);
    let first_wd = first.weekday_index() as i32;
    let count = days_in_month(cal.year, cal.month) as i32;
    let grid_y = y + 76.0;
    let cell_h = 34.0;
    for d in 1..=count {
        let idx = first_wd + d - 1;
        let row = idx / 7;
        let col = idx % 7;
        if row > 5 {
            break;
        }
        let date = Date::new(cal.year, cal.month, d as u32);
        let cx = x + 12.0 + col as f32 * cell_w;
        let cy = grid_y + row as f32 * cell_h;
        let selected = date == app.view_date;
        let today = date == app.now.date;
        if selected {
            g.fill_round(cx + 4.0, cy + 1.0, cell_w - 8.0, cell_h - 3.0, 10.0, p.accent);
        } else if today {
            g.fill_round(cx + 4.0, cy + 1.0, cell_w - 8.0, cell_h - 3.0, 10.0, p.accent_soft);
        }
        let color = if selected { Color::white(1.0) } else if today { p.accent_strong } else { p.ink_soft };
        g.num(&d.to_string(), cx, cy, cell_w, cell_h - 1.0, 14.0, color, 600, Align::Center);
        h(hits, cx + 2.0, cy, cell_w - 4.0, cell_h, Action::CalendarPick(date));
    }
    g.text("点日期跳转 · 点空白处收起", x, y + ch - 26.0, w, 18.0, 10.0, p.ink_faint, 500, Align::Center);
}

pub fn draw_popup(app: &App, g: &Gfx) -> Vec<PopupHit> {
    let p = &app.palette;
    let mut hits = Vec::new();
    let count = app.popup_visible.min(app.active_popups.len());
    for i in 0..count {
        let pop = &app.active_popups[i];
        let x = 0.0;
        let y = i as f32 * (POPUP_CARD_H + POPUP_GAP);
        let w = POPUP_WIDTH;
        let h = POPUP_CARD_H;
        g.fill_round(x + 1.0, y + 1.0, w - 2.0, h - 2.0, 27.0, p.surface);
        g.stroke_round(x + 1.0, y + 1.0, w - 2.0, h - 2.0, 27.0, p.line_strong, 1.2);
        hits.push(PopupHit { rect: Rect::new(x, y, w, h), action: PopupAction::Body(i) });
        let tone = p.tone(pop.tone);
        let once = matches!(pop.source, PopupSource::Once(_));
        g.fill_round(x + 19.0, y + 17.0, 42.0, 42.0, 14.0, tone.pc_soft);
        draw_icon_kind(g, pop.icon, x + 40.0, y + 38.0, 23.0, tone.pc_strong);
        let kick_w = text_w(&pop.kicker, 10.5);
        g.text(&pop.kicker, x + 72.0, y + 16.0, kick_w + 2.0, 16.0, 10.5, tone.pc_strong, 700, Align::Left);
        g.fill_circle(x + 72.0 + kick_w + 6.0, y + 24.0, 1.6, p.ink_muted);
        g.text_trim(&pop.meta, x + 72.0 + kick_w + 13.0, y + 16.0, w - 72.0 - kick_w - 13.0 - 122.0, 16.0, 10.5, if pop.late { p.danger } else { p.ink_muted }, 600, Align::Left);
        g.text_trim(&pop.title, x + 72.0, y + 34.0, w - 72.0 - 122.0, 22.0, 15.0, p.ink, 700, Align::Left);
        g.num(&pop.time, x + w - 19.0 - 27.0 - 8.0 - 56.0, y + 22.0, 56.0, 20.0, 14.0, p.ink_muted, 600, Align::Right);
        let ccx = x + w - 19.0 - 13.5;
        let ccy = y + 31.0;
        g.fill_circle(ccx, ccy, 13.5, p.surface_soft);
        g.line(ccx - 4.5, ccy - 4.5, ccx + 4.5, ccy + 4.5, p.ink_muted, 1.5);
        g.line(ccx + 4.5, ccy - 4.5, ccx - 4.5, ccy + 4.5, p.ink_muted, 1.5);
        hits.push(PopupHit { rect: Rect::new(ccx - 18.0, y + 13.0, 36.0, 36.0), action: PopupAction::Close(i) });
        g.text_wrap_center(&pop.message, x + 19.0, y + 72.0, w - 38.0, 55.0, 20.0, p.ink, 700, Align::Left);
        if !pop.sub.is_empty() {
            g.text_trim(&pop.sub, x + 19.0, y + 126.0, w - 38.0, 18.0, 11.5, p.ink_muted, 500, Align::Left);
        }
        let ay = y + h - 18.0 - 42.0;
        let sec_w = 128.0;
        let prim_w = w - 38.0 - 8.0 - sec_w;
        if once {
            g.gradient_round(x + 19.0, ay, prim_w, 42.0, 14.0, p.hero1, p.hero2, false);
        } else {
            g.fill_round(x + 19.0, ay, prim_w, 42.0, 14.0, p.ink);
        }
        let prim_color = if once { Color::white(1.0) } else { p.surface };
        g.text(if once { "已处理" } else { "知道了" }, x + 19.0, ay, prim_w, 42.0, 13.0, prim_color, 700, Align::Center);
        hits.push(PopupHit { rect: Rect::new(x + 19.0, ay, prim_w, 42.0), action: PopupAction::Primary(i) });
        let sx = x + 19.0 + prim_w + 8.0;
        g.fill_round(sx, ay, sec_w, 42.0, 14.0, p.surface_soft);
        g.text(&format!("稍后 {} 分钟", pop.snooze_min), sx, ay, sec_w, 42.0, 12.5, p.ink_soft, 600, Align::Center);
        hits.push(PopupHit { rect: Rect::new(sx, ay, sec_w, 42.0), action: PopupAction::Snooze(i) });
    }
    hits
}
