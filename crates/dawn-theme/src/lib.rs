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
            AccentPreset::Amber => 0xE0782A,
            AccentPreset::Red => 0xD64545,
            AccentPreset::Pink => 0xD6409F,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Palette {
    #[default]
    Brand,
    Horizon,
    Sunrise,
    Neon,
    Ocean,
}
impl Palette {
    pub const ALL: [Self; 5] = [
        Self::Brand,
        Self::Horizon,
        Self::Sunrise,
        Self::Neon,
        Self::Ocean,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Brand => "Dawn Blue",
            Self::Horizon => "Horizon",
            Self::Sunrise => "Sunrise",
            Self::Neon => "Hypr Neon",
            Self::Ocean => "Deep Ocean",
        }
    }
    pub fn colors(self) -> (u32, u32, u32) {
        match self {
            Self::Brand => (0x0B1525, 0x152A45, 0x0878FE),
            Self::Horizon => (0x110D22, 0x231B38, 0x7048FF),
            Self::Sunrise => (0x211510, 0x38241A, 0xE0782A),
            Self::Neon => (0x050508, 0x15121E, 0x28D9F4),
            Self::Ocean => (0x061E27, 0x10313C, 0x22BBD0),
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
        .with_palette(Palette::Brand)
    }

    pub fn with_palette(mut self, palette: Palette) -> Self {
        // A saved accent customizes controls, never the identity of a palette.
        let (bg, surface, tint) = palette.colors();
        let base = self.accent_base;
        let t = &mut self.tokens;
        if self.look == Look::Dark {
            t.bg = bg;
            t.surface = surface;
            t.surface_elevated = mix(surface, 0xFFFFFF, 0.95);
            t.surface_hover = mix(base, t.surface, 0.18);
            t.border = mix(tint, 0x424242, 0.25);
            t.border_strong = mix(tint, 0x707070, 0.25);
            t.text = mix(tint, 0xFFFFFF, 0.025);
            t.text_muted = mix(tint, 0xCBCBCB, 0.14);
            t.text_subtle = mix(tint, 0xB4B4B4, 0.18);
            t.accent_weak = mix(base, t.surface, 0.22);
            t.accent_foreground = mix(base, 0xFFFFFF, 0.48);
            t.info = t.accent_foreground;
        } else {
            t.bg = mix(tint, 0xFFFFFF, 0.095);
            t.surface = mix(tint, 0xFFFFFF, 0.025);
            t.surface_elevated = mix(tint, 0xFFFFFF, 0.05);
            t.surface_hover = mix(base, 0xFFFFFF, 0.11);
            t.border = mix(tint, 0xDDDDDD, 0.15);
            t.text_muted = mix(tint, 0x333333, 0.15);
            t.text_subtle = mix(tint, 0x444444, 0.15);
            t.info = t.primary;
        }
        self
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
        border_strong: 0xC6B3A3,
        text: 0x0E1728,
        text_muted: 0x806E60,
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
        bg: 0x191512,
        surface: 0x29211D,
        surface_elevated: 0x342A24,
        surface_hover: 0x43352B,
        border: 0x49392E,
        border_strong: 0x806E60,
        text: 0xFFF4E8,
        text_muted: 0xC6B3A3,
        text_subtle: 0xB29A86,
        primary,
        primary_hover: mix(primary, 0xFFFFFF, 0.86),
        primary_foreground: 0xFFFFFF,
        accent_weak: mix(base, 0x29211D, 0.18),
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

pub fn luminance(color: u32) -> f32 {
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
    let la = luminance(a);
    let lb = luminance(b);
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

    pub const FONT_SANS: &str = "Segoe UI";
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
    fn palettes_keep_readable_text_and_lift_hover() {
        for palette in Palette::ALL {
            let t = Theme::resolve(Look::Dark, AccentPreset::Amber)
                .with_palette(palette)
                .tokens;
            assert!(contrast_ratio(t.text, t.surface) >= 4.5);
            assert!(contrast_ratio(t.text_muted, t.surface) >= 4.5);
            assert!(luminance(t.surface_hover) > luminance(t.surface));
        }
    }

    #[test]
    fn ordinary_information_uses_the_selected_accent_family() {
        for accent in AccentPreset::ALL {
            let theme = Theme::resolve(Look::Dark, accent).with_palette(Palette::Brand);
            assert_eq!(theme.tokens.info, theme.tokens.accent_foreground);
            assert_eq!(
                theme.tokens.surface_hover,
                mix(accent.base_rgb(), theme.tokens.surface, 0.18)
            );
        }
    }

    #[test]
    fn palette_identity_is_independent_of_control_accent() {
        for look in [Look::Dark, Look::Light] {
            let mut surfaces = std::collections::HashSet::new();
            for palette in Palette::ALL {
                let reference = Theme::resolve(look, AccentPreset::Amber)
                    .with_palette(palette)
                    .tokens;
                assert!(surfaces.insert((reference.bg, reference.surface)));
                if look == Look::Dark {
                    let (bg, surface, _) = palette.colors();
                    assert_eq!((reference.bg, reference.surface), (bg, surface));
                }
                for accent in AccentPreset::ALL {
                    let t = Theme::resolve(look, accent).with_palette(palette).tokens;
                    assert_eq!((t.bg, t.surface), (reference.bg, reference.surface));
                    assert!(contrast_ratio(t.text_muted, t.surface) >= 4.5);
                    assert!(
                        contrast_ratio(t.accent_foreground, t.accent_weak) >= 4.5,
                        "{look:?} {palette:?} {accent:?}"
                    );
                }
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
