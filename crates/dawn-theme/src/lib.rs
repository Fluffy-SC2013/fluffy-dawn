//! Pure theme tokens for fluffy-dawn. No GPUI, no IO.
//!
//! Default accent is OpenSCP Blue (#0878FE). The primary button color is
//! adjusted just enough to keep white text at WCAG AA (4.5:1).

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Look {
    #[default]
    Dark,
    Light,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AccentPreset {
    #[default]
    #[serde(rename = "openscp-blue", alias = "open-scp-blue")]
    OpenScpBlue,
    Violet,
    Teal,
    Green,
    Amber,
    Red,
    Pink,
}

impl AccentPreset {
    pub const ALL: [AccentPreset; 7] = [
        AccentPreset::OpenScpBlue,
        AccentPreset::Violet,
        AccentPreset::Teal,
        AccentPreset::Green,
        AccentPreset::Amber,
        AccentPreset::Red,
        AccentPreset::Pink,
    ];

    pub fn key(self) -> &'static str {
        match self {
            AccentPreset::OpenScpBlue => "openscp-blue",
            AccentPreset::Violet => "violet",
            AccentPreset::Teal => "teal",
            AccentPreset::Green => "green",
            AccentPreset::Amber => "amber",
            AccentPreset::Red => "red",
            AccentPreset::Pink => "pink",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            AccentPreset::OpenScpBlue => "OpenSCP Blue",
            AccentPreset::Violet => "Violet",
            AccentPreset::Teal => "Teal",
            AccentPreset::Green => "Green",
            AccentPreset::Amber => "Amber",
            AccentPreset::Red => "Red",
            AccentPreset::Pink => "Pink",
        }
    }

    pub fn base_rgb(self) -> u32 {
        match self {
            AccentPreset::OpenScpBlue => 0x0878FE,
            AccentPreset::Violet => 0x7A5AF8,
            AccentPreset::Teal => 0x0E9F9A,
            AccentPreset::Green => 0x2F9E44,
            AccentPreset::Amber => 0xD98E04,
            AccentPreset::Red => 0xD64545,
            AccentPreset::Pink => 0xD6409F,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Tokens {
    pub bg: u32,
    pub surface: u32,
    pub surface_elevated: u32,
    pub surface_hover: u32,
    pub border: u32,
    pub border_strong: u32,
    pub text: u32,
    pub text_muted: u32,
    pub text_subtle: u32,
    pub primary: u32,
    pub primary_hover: u32,
    pub primary_foreground: u32,
    pub accent_weak: u32,
    pub accent_foreground: u32,
    pub success: u32,
    pub warning: u32,
    pub danger: u32,
    pub info: u32,
    pub ring: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub look: Look,
    pub accent: AccentPreset,
    pub accent_base: u32,
    pub tokens: Tokens,
}

impl Theme {
    pub fn resolve(look: Look, accent: AccentPreset) -> Self {
        let base = accent.base_rgb();
        let tokens = match look {
            Look::Light => light_tokens(base),
            Look::Dark => dark_tokens(base),
        };
        Self {
            look,
            accent,
            accent_base: base,
            tokens,
        }
    }

    pub fn default_theme() -> Self {
        Self::resolve(Look::Dark, AccentPreset::OpenScpBlue)
    }
}

fn light_tokens(base: u32) -> Tokens {
    let primary = ensure_white_contrast(mix(base, 0x001F5B, 0.76), 4.5);
    Tokens {
        bg: 0xEDF2F8,
        surface: 0xFFFFFF,
        surface_elevated: 0xFBFCFE,
        surface_hover: 0xE6EDF5,
        border: 0xCBD5DF,
        border_strong: 0x9CAABC,
        text: 0x0E1728,
        text_muted: 0x384D66,
        text_subtle: 0x52667D,
        primary,
        primary_hover: mix(primary, 0x000000, 0.84),
        primary_foreground: 0xFFFFFF,
        accent_weak: mix(base, 0xFFFFFF, 0.09),
        accent_foreground: mix(primary, 0x0E1728, 0.84),
        success: 0x005D43,
        warning: 0x955B01,
        danger: 0xBD0101,
        info: 0x0149B2,
        ring: primary,
    }
}

fn dark_tokens(base: u32) -> Tokens {
    let primary = ensure_white_contrast(base, 4.5);
    Tokens {
        bg: 0x0C152A,
        surface: 0x131E36,
        surface_elevated: 0x182542,
        surface_hover: 0x1D2B40,
        border: 0x223349,
        border_strong: 0x384D66,
        text: 0xEDF3F7,
        text_muted: 0x9CAABC,
        text_subtle: 0x78899F,
        primary,
        primary_hover: mix(primary, 0xFFFFFF, 0.86),
        primary_foreground: 0xFFFFFF,
        accent_weak: mix(base, 0x131E36, 0.18),
        accent_foreground: mix(primary, 0xFFFFFF, 0.55),
        success: 0x50DC64,
        warning: 0xFEBD05,
        danger: 0xFC5D4F,
        info: 0x66B2FC,
        ring: mix(primary, 0xFFFFFF, 0.72),
    }
}

pub fn rgb_channels(color: u32) -> (u8, u8, u8) {
    (
        ((color >> 16) & 0xFF) as u8,
        ((color >> 8) & 0xFF) as u8,
        (color & 0xFF) as u8,
    )
}

pub fn rgb_u32(r: u8, g: u8, b: u8) -> u32 {
    ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

/// `weight_a` is the weight of `a` (0..=1).
pub fn mix(a: u32, b: u32, weight_a: f32) -> u32 {
    let (ar, ag, ab) = rgb_channels(a);
    let (br, bg, bb) = rgb_channels(b);
    let w = weight_a.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| -> u8 {
        (x as f32 * w + y as f32 * (1.0 - w))
            .round()
            .clamp(0.0, 255.0) as u8
    };
    rgb_u32(m(ar, br), m(ag, bg), m(ab, bb))
}

fn scale(color: u32, factor: f32) -> u32 {
    let (r, g, b) = rgb_channels(color);
    let f = |c: u8| (c as f32 * factor).round().clamp(0.0, 255.0) as u8;
    rgb_u32(f(r), f(g), f(b))
}

pub fn relative_luminance(color: u32) -> f32 {
    let (r, g, b) = rgb_channels(color);
    let lin = |c: u8| {
        let s = c as f32 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
}

pub fn contrast_ratio(a: u32, b: u32) -> f32 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

fn ensure_white_contrast(color: u32, target: f32) -> u32 {
    let mut current = color;
    for _ in 0..96 {
        if contrast_ratio(current, 0xFFFFFF) >= target {
            break;
        }
        current = scale(current, 0.97);
    }
    current
}

/// Layout, type, and motion tokens shared by every view.
/// Keep raw pixel literals out of `dawn-ui` whenever a token exists.
pub mod ui {
    pub mod space {
        pub const XS: f32 = 4.0;
        pub const SM: f32 = 8.0;
        pub const MD: f32 = 12.0;
        pub const LG: f32 = 16.0;
        pub const XL: f32 = 20.0;
        pub const XXL: f32 = 24.0;
        pub const SECTION: f32 = 32.0;
        pub const PAGE: f32 = 40.0;
    }

    pub mod radius {
        pub const SM: f32 = 6.0;
        pub const MD: f32 = 10.0;
        pub const LG: f32 = 14.0;
        pub const XL: f32 = 18.0;
    }

    pub mod text {
        pub const DISPLAY: f32 = 30.0;
        pub const H1: f32 = 24.0;
        pub const H2: f32 = 18.0;
        pub const H3: f32 = 16.0;
        pub const BODY: f32 = 14.0;
        pub const SMALL: f32 = 13.0;
        pub const CAPTION: f32 = 12.0;
        pub const MICRO: f32 = 11.0;
    }

    pub mod motion {
        pub const FAST: u64 = 120;
        pub const BASE: u64 = 180;
        pub const ENTER: u64 = 240;
    }

    pub mod size {
        pub const SIDEBAR: f32 = 236.0;
        pub const HEADER: f32 = 76.0;
        pub const STATUS: f32 = 32.0;
        pub const PAGE_MAX: f32 = 1120.0;
        pub const CONTROL: f32 = 38.0;
        pub const NAV: f32 = 42.0;
    }

    pub const FONT_SANS: &str = "Microsoft YaHei UI";
    pub const FONT_MONO: &str = "Cascadia Mono";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_preset_meets_contrast_targets() {
        for preset in AccentPreset::ALL {
            for look in [Look::Dark, Look::Light] {
                let theme = Theme::resolve(look, preset);
                let t = theme.tokens;
                assert!(
                    contrast_ratio(t.primary, t.primary_foreground) >= 4.5,
                    "{:?}/{:?} primary text contrast",
                    look,
                    preset
                );
                assert!(
                    contrast_ratio(t.primary, t.bg) >= 3.0,
                    "{:?}/{:?} accent on bg",
                    look,
                    preset
                );
                assert!(
                    contrast_ratio(t.text, t.surface) >= 4.5,
                    "{:?}/{:?} text on surface",
                    look,
                    preset
                );
                assert!(
                    contrast_ratio(t.text_muted, t.surface) >= 4.5,
                    "{:?}/{:?} muted text on surface",
                    look,
                    preset
                );
            }
        }
    }

    #[test]
    fn default_is_openscp_blue_dark() {
        let theme = Theme::default_theme();
        assert_eq!(theme.look, Look::Dark);
        assert_eq!(theme.accent, AccentPreset::OpenScpBlue);
    }
}
