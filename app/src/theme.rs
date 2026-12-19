//! Colour tokens and type helpers shared by every screen.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const fn rgb(hex: u32) -> Self {
        Self {
            r: ((hex >> 16) & 0xff) as f32 / 255.0,
            g: ((hex >> 8) & 0xff) as f32 / 255.0,
            b: (hex & 0xff) as f32 / 255.0,
            a: 1.0,
        }
    }

    pub const fn rgba(hex: u32, alpha: f32) -> Self {
        let mut c = Self::rgb(hex);
        c.a = alpha;
        c
    }

    pub const fn alpha(self, alpha: f32) -> Self {
        Self { a: alpha, ..self }
    }

    pub const fn black(alpha: f32) -> Self {
        Self { r: 0.0, g: 0.0, b: 0.0, a: alpha }
    }

    pub const fn white(alpha: f32) -> Self {
        Self { r: 1.0, g: 1.0, b: 1.0, a: alpha }
    }

    pub fn fill(self) -> Self {
        self
    }

    pub fn mix(self, other: Self, t: f32) -> Self {
        Self {
            r: self.r + (other.r - self.r) * t,
            g: self.g + (other.g - self.g) * t,
            b: self.b + (other.b - self.b) * t,
            a: self.a + (other.a - self.a) * t,
        }
    }

    pub fn luminance(self) -> f32 {
        0.2126 * self.r + 0.7152 * self.g + 0.0722 * self.b
    }
}

/// Fixed pastel colours available to periodic presets. The first entry is the
/// default hydration colour; the remaining 13 are the user's requested set.
pub const REMINDER_TONE_COLORS: [u32; 15] = [
    0xDDF2FD, 0xD1E9F6, 0xF6EACB, 0xF1D3CE, 0xEECAD5, 0xAEE1E1, 0xF7FBFC,
    0x99DDCC, 0xDDFFBC, 0xFFF449, 0xFBEF76, 0xFFFD8F, 0xF8F7BA, 0xC2FFC7,
    0xE9DFF7,
];
pub const TONE_COUNT: usize = 5 + REMINDER_TONE_COLORS.len();
pub const ACCENT_COUNT: usize = 4 + REMINDER_TONE_COLORS.len() - 1;

pub const TONE_NAMES: [&str; TONE_COUNT] = [
    "强调色", "薄荷绿", "琥珀黄", "湖蓝", "丁香紫", "清泉水蓝", "雾蓝", "奶油黄",
    "奶茶粉", "樱花粉", "浅水青", "云白", "海盐绿", "嫩芽绿", "柠檬黄", "向日葵",
    "鹅黄", "米黄", "青提绿", "紫雾",
];

pub fn tone_name(i: u8) -> &'static str {
    TONE_NAMES.get(i as usize).copied().unwrap_or("强调色")
}

/// Colour shown in the Settings accent picker. Old accents use their original
/// swatch colour; the 13 new options show the exact hex the user supplied.
pub fn accent_swatch(dark: bool, index: u8) -> Color {
    if index < 4 {
        Palette::build(dark, index).accent
    } else {
        Color::rgb(REMINDER_TONE_COLORS[1 + (index as usize - 4) % (REMINDER_TONE_COLORS.len() - 1)])
    }
}

fn rgb_to_hsl(c: Color) -> (f32, f32, f32) {
    let (r, g, b) = (c.r, c.g, c.b);
    let max = r.max(g.max(b));
    let min = r.min(g.min(b));
    let l = (max + min) * 0.5;
    if (max - min).abs() < 1e-6 {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
    let mut h = if max == r {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    h /= 6.0;
    (h, s, l)
}

fn hue_rgb(p: f32, q: f32, mut t: f32) -> f32 {
    if t < 0.0 { t += 1.0; }
    if t > 1.0 { t -= 1.0; }
    if t < 1.0 / 6.0 { p + (q - p) * 6.0 * t }
    else if t < 0.5 { q }
    else if t < 2.0 / 3.0 { p + (q - p) * (2.0 / 3.0 - t) * 6.0 }
    else { p }
}

fn hsl(h: f32, s: f32, l: f32) -> Color {
    let s = s.clamp(0.0, 1.0);
    let l = l.clamp(0.0, 1.0);
    if s <= 1e-6 {
        return Color { r: l, g: l, b: l, a: 1.0 };
    }
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    Color { r: hue_rgb(p, q, h + 1.0 / 3.0), g: hue_rgb(p, q, h), b: hue_rgb(p, q, h - 1.0 / 3.0), a: 1.0 }
}

fn pastel_tone(hex: u32, dark: bool) -> Tone {
    let base = Color::rgb(hex);
    let (h, s, _) = rgb_to_hsl(base);
    if dark {
        let pc = hsl(h, s.max(0.42), 0.68);
        Tone {
            pc,
            pc_soft: hsl(h, (s * 0.7).max(0.22), 0.21),
            pc_strong: hsl(h, s.max(0.36), 0.82),
            pc_line: pc.alpha(0.28),
        }
    } else {
        let pc = hsl(h, s.max(0.5), 0.46);
        Tone {
            pc,
            pc_soft: base,
            pc_strong: hsl(h, s.max(0.44), 0.31),
            pc_line: pc.alpha(0.26),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Tone {
    pub pc: Color,
    pub pc_soft: Color,
    pub pc_strong: Color,
    pub pc_line: Color,
}

#[derive(Clone, Debug)]
pub struct Palette {
    pub dark: bool,
    pub window: Color,
    pub sidebar: Color,
    pub main_bg: Color,
    pub surface: Color,
    pub surface_soft: Color,
    pub input_bg: Color,
    pub ink: Color,
    pub ink_soft: Color,
    pub ink_muted: Color,
    pub ink_faint: Color,
    pub line: Color,
    pub line_strong: Color,
    pub accent: Color,
    pub accent_strong: Color,
    pub accent_soft: Color,
    pub accent_softer: Color,
    pub accent_line: Color,
    pub hero1: Color,
    pub hero2: Color,
    pub sage: Color,
    pub sage_soft: Color,
    pub switch_off: Color,
    pub check_border: Color,
    pub danger: Color,
    pub danger_soft: Color,
    pub danger_line: Color,
    pub tones: Vec<Tone>,
}

impl Palette {
    pub fn tone(&self, i: u8) -> Tone {
        self.tones[(i as usize).min(self.tones.len() - 1)]
    }

    pub fn build(dark: bool, accent_index: u8) -> Self {
        let accent_index = accent_index.min((ACCENT_COUNT - 1) as u8);
        let accent_set = if accent_index >= 4 {
            AccentSet::pastel(
                dark,
                Color::rgb(REMINDER_TONE_COLORS[1 + (accent_index as usize - 4)]),
            )
        } else if dark {
            match accent_index % 4 {
                0 => AccentSet::new(0xff8654, 0xff9a6c, 0x4b2c1f, 0x35241c, 0.25, 0xf37340, 0xed8a4f),
                1 => AccentSet::new(0x73b59f, 0x94d0bc, 0x243b33, 0x20352d, 0.25, 0x4f9e88, 0x6db39e),
                2 => AccentSet::new(0x8ca9e1, 0xaac1ee, 0x2d374e, 0x252e40, 0.27, 0x5f82c7, 0x7d9fd9),
                _ => AccentSet::new(0xb498dd, 0xcbb4ea, 0x382f4b, 0x2e263e, 0.27, 0x8f72c5, 0xa98dd5),
            }
        } else {
            match accent_index % 4 {
                0 => AccentSet::new(0xf26b38, 0xe45a25, 0xffe8da, 0xfff5ee, 0.21, 0xf67742, 0xf39858),
                1 => AccentSet::new(0x4d9e87, 0x35816c, 0xdff1ea, 0xf2f9f6, 0.22, 0x56a891, 0x77baa3),
                2 => AccentSet::new(0x6687c8, 0x4869ad, 0xe4ecfb, 0xf3f6fd, 0.24, 0x6d90d5, 0x8babdf),
                _ => AccentSet::new(0x987ac7, 0x7a5aac, 0xefe7fa, 0xf8f4fd, 0.24, 0x9d80d1, 0xb69ee0),
            }
        };
        let tone0 = Tone {
            pc: accent_set.accent,
            pc_soft: accent_set.soft,
            pc_strong: accent_set.strong,
            pc_line: accent_set.accent.alpha(accent_set.line_alpha),
        };
        let (green, amber, blue, violet) = if dark {
            (
                Tone { pc: Color::rgb(0x73b59f), pc_soft: Color::rgb(0x243b33), pc_strong: Color::rgb(0x94d0bc), pc_line: Color::rgba(0x73b59f, 0.25) },
                Tone { pc: Color::rgb(0xe5ad51), pc_soft: Color::rgb(0x413322), pc_strong: Color::rgb(0xf1c478), pc_line: Color::rgba(0xe5ad51, 0.26) },
                Tone { pc: Color::rgb(0x8ca9e1), pc_soft: Color::rgb(0x2d374e), pc_strong: Color::rgb(0xaac1ee), pc_line: Color::rgba(0x8ca9e1, 0.27) },
                Tone { pc: Color::rgb(0xb498dd), pc_soft: Color::rgb(0x382f4b), pc_strong: Color::rgb(0xcbb4ea), pc_line: Color::rgba(0xb498dd, 0.27) },
            )
        } else {
            (
                Tone { pc: Color::rgb(0x4d9e87), pc_soft: Color::rgb(0xe4f2ec), pc_strong: Color::rgb(0x2f806a), pc_line: Color::rgba(0x4d9e87, 0.22) },
                Tone { pc: Color::rgb(0xd9962b), pc_soft: Color::rgb(0xfbefd8), pc_strong: Color::rgb(0xb47613), pc_line: Color::rgba(0xd9962b, 0.24) },
                Tone { pc: Color::rgb(0x6687c8), pc_soft: Color::rgb(0xe8eefb), pc_strong: Color::rgb(0x4568ad), pc_line: Color::rgba(0x6687c8, 0.24) },
                Tone { pc: Color::rgb(0x987ac7), pc_soft: Color::rgb(0xf0eafb), pc_strong: Color::rgb(0x7859aa), pc_line: Color::rgba(0x987ac7, 0.24) },
            )
        };
        let mut tones = vec![tone0, green, amber, blue, violet];
        for &hex in REMINDER_TONE_COLORS.iter() {
            tones.push(pastel_tone(hex, dark));
        }
        if dark {
            Self {
                dark: true,
                window: Color::rgb(0x1d1a17),
                sidebar: Color::rgb(0x191613),
                main_bg: Color::rgb(0x211d1a),
                surface: Color::rgb(0x2a2521),
                surface_soft: Color::rgb(0x342e29),
                input_bg: Color::rgb(0x26211e),
                ink: Color::rgb(0xf6efe7),
                ink_soft: Color::rgb(0xc1b4a7),
                ink_muted: Color::rgb(0x978a7e),
                ink_faint: Color::rgb(0x71665c),
                line: Color::rgba(0xfff0e1, 0.085),
                line_strong: Color::rgba(0xfff0e1, 0.14),
                accent: accent_set.accent,
                accent_strong: accent_set.strong,
                accent_soft: accent_set.soft,
                accent_softer: accent_set.softer,
                accent_line: accent_set.accent.alpha(accent_set.line_alpha),
                hero1: accent_set.hero1,
                hero2: accent_set.hero2,
                sage: Color::rgb(0x73b59f),
                sage_soft: Color::rgb(0x22382f),
                switch_off: Color::rgb(0x493f37),
                check_border: Color::rgb(0x665a50),
                danger: Color::rgb(0xff8d77),
                danger_soft: Color::rgb(0x492922),
                danger_line: Color::rgba(0xff8d77, 0.24),
                tones,
            }
        } else {
            Self {
                dark: false,
                window: Color::rgb(0xfbf8f3),
                sidebar: Color::rgb(0xf7f6f2),
                main_bg: Color::rgb(0xfdfaf6),
                surface: Color::rgb(0xffffff),
                surface_soft: Color::rgb(0xf7f6f2),
                input_bg: Color::rgb(0xfaf6f0),
                ink: Color::rgb(0x2c2622),
                ink_soft: Color::rgb(0x6e6157),
                ink_muted: Color::rgb(0x998b7f),
                ink_faint: Color::rgb(0xbcb0a5),
                line: Color::rgba(0x523b29, 0.09),
                line_strong: Color::rgba(0x523b29, 0.15),
                accent: accent_set.accent,
                accent_strong: accent_set.strong,
                accent_soft: accent_set.soft,
                accent_softer: accent_set.softer,
                accent_line: accent_set.accent.alpha(accent_set.line_alpha),
                hero1: accent_set.hero1,
                hero2: accent_set.hero2,
                sage: Color::rgb(0x589e87),
                sage_soft: Color::rgb(0xe7f3ed),
                switch_off: Color::rgb(0xe0d6cc),
                check_border: Color::rgb(0xc8bbaf),
                danger: Color::rgb(0xc75542),
                danger_soft: Color::rgb(0xfbe9e3),
                danger_line: Color::rgba(0xc75542, 0.20),
                tones,
            }
        }
    }
}

struct AccentSet {
    accent: Color,
    strong: Color,
    soft: Color,
    softer: Color,
    line_alpha: f32,
    hero1: Color,
    hero2: Color,
}

impl AccentSet {
    fn new(accent: u32, strong: u32, soft: u32, softer: u32, line_alpha: f32, hero1: u32, hero2: u32) -> Self {
        Self {
            accent: Color::rgb(accent),
            strong: Color::rgb(strong),
            soft: Color::rgb(soft),
            softer: Color::rgb(softer),
            line_alpha,
            hero1: Color::rgb(hero1),
            hero2: Color::rgb(hero2),
        }
    }

    /// Derive a complete, accessible accent family from one of the pastel
    /// colours supplied for Settings. The exact pastel stays visible in the
    /// picker; controls and text use a stronger shade of the same hue.
    fn pastel(dark: bool, base: Color) -> Self {
        let (h, s, _) = rgb_to_hsl(base);
        if dark {
            Self {
                accent: hsl(h, s.max(0.38), 0.70),
                strong: hsl(h, s.max(0.40), 0.82),
                soft: hsl(h, s.max(0.36), 0.23),
                softer: hsl(h, s.max(0.32), 0.17),
                line_alpha: 0.26,
                hero1: hsl(h, s.max(0.42), 0.52),
                hero2: hsl(h, s.max(0.42), 0.40),
            }
        } else {
            Self {
                accent: hsl(h, s.max(0.45), 0.43),
                strong: hsl(h, s.max(0.46), 0.30),
                soft: hsl(h, s.max(0.45), 0.89),
                softer: hsl(h, s.max(0.40), 0.95),
                line_alpha: 0.26,
                hero1: hsl(h, s.max(0.45), 0.56),
                hero2: hsl(h, s.max(0.45), 0.42),
            }
        }
    }
}
