//! Theme & material resolution from `look.json` (`docs/addons.md` §6).

use crate::ipc::look::{LookFile, LookGlass};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorRgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl ColorRgba {
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a: a as f32 / 255.0,
        }
    }

    /// Parses `#RRGGBB` or `#RRGGBBAA`.
    pub fn parse_hex(raw: &str) -> Option<Self> {
        let hex = raw.trim().strip_prefix('#')?;
        match hex.len() {
            6 => {
                let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                Some(Self::rgba(r, g, b, 255))
            }
            8 => {
                let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                let a = u8::from_str_radix(&hex[6..8], 16).ok()?;
                Some(Self::rgba(r, g, b, a))
            }
            _ => None,
        }
    }

    pub fn premultiplied(self) -> Self {
        Self {
            r: self.r * self.a,
            g: self.g * self.a,
            b: self.b * self.a,
            a: self.a,
        }
    }

    pub fn with_alpha(self, a: f32) -> Self {
        Self { a: a.clamp(0.0, 1.0), ..self }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackdropMaterial {
    Glass,
    Acrylic,
    Mica,
    MicaAlt,
    Solid,
}

#[derive(Clone, Debug, PartialEq)]
pub struct UiTheme {
    pub dark: bool,
    pub black: bool,
    pub material: BackdropMaterial,
    pub glass: Option<LookGlass>,
    pub font_family: String,
    pub text_scale: f32,
    pub window: ColorRgba,
    pub card: ColorRgba,
    pub field: ColorRgba,
    pub text: ColorRgba,
    pub text_secondary: ColorRgba,
    pub border: ColorRgba,
    pub divider: ColorRgba,
    pub accent: ColorRgba,
    pub accent_text: ColorRgba,
    pub hover: ColorRgba,
    pub danger: ColorRgba,
}

impl UiTheme {
    pub fn from_look(look: Option<&LookFile>, cli_theme: Option<&str>) -> Self {
        let theme_str = look
            .and_then(|l| l.theme.as_deref())
            .or(cli_theme)
            .unwrap_or("dark")
            .trim()
            .to_ascii_lowercase();
        let black = theme_str == "black";
        let dark = theme_str != "light";

        let material = match look.and_then(|l| l.material.as_deref()).map(|m| m.trim().to_ascii_lowercase()).as_deref() {
            Some("glass") => BackdropMaterial::Glass,
            Some("acrylic") => BackdropMaterial::Acrylic,
            Some("mica") => BackdropMaterial::Mica,
            Some("mica_alt") => BackdropMaterial::MicaAlt,
            Some("solid") => BackdropMaterial::Solid,
            _ if black => BackdropMaterial::Solid,
            _ => BackdropMaterial::Glass,
        };

        let pick = |opt: Option<&str>, fallback: ColorRgba| opt.and_then(ColorRgba::parse_hex).unwrap_or(fallback);
        let c = look.map(|l| &l.colors);

        let (def_win, def_card, def_field, def_text, def_sec, def_border, def_div, def_accent, def_on_accent, def_hover, def_danger) = if black {
            (
                ColorRgba::rgba(0x00, 0x00, 0x00, 0xFF),
                ColorRgba::rgba(0x14, 0x14, 0x14, 0xFF),
                ColorRgba::rgba(0x1F, 0x1F, 0x1F, 0xFF),
                ColorRgba::rgba(0xFF, 0xFF, 0xFF, 0xF0),
                ColorRgba::rgba(0xFF, 0xFF, 0xFF, 0xAA),
                ColorRgba::rgba(0xFF, 0xFF, 0xFF, 0x1C),
                ColorRgba::rgba(0xFF, 0xFF, 0xFF, 0x14),
                ColorRgba::rgba(0x29, 0xB6, 0xF6, 0xFF),
                ColorRgba::rgba(0x00, 0x00, 0x00, 0xF0),
                ColorRgba::rgba(0xFF, 0xFF, 0xFF, 0x14),
                ColorRgba::rgba(0xFF, 0x6B, 0x6B, 0xFF),
            )
        } else if dark {
            (
                ColorRgba::rgba(0x20, 0x20, 0x20, 0x88),
                ColorRgba::rgba(0x2C, 0x2C, 0x2C, 0xCC),
                ColorRgba::rgba(0x18, 0x18, 0x18, 0xB0),
                ColorRgba::rgba(0xFF, 0xFF, 0xFF, 0xF0),
                ColorRgba::rgba(0xFF, 0xFF, 0xFF, 0xB3),
                ColorRgba::rgba(0xFF, 0xFF, 0xFF, 0x1C),
                ColorRgba::rgba(0xFF, 0xFF, 0xFF, 0x14),
                ColorRgba::rgba(0x29, 0xF7, 0xFF, 0xFF),
                ColorRgba::rgba(0x00, 0x00, 0x00, 0xE6),
                ColorRgba::rgba(0xFF, 0xFF, 0xFF, 0x12),
                ColorRgba::rgba(0xFF, 0x99, 0xA4, 0xFF),
            )
        } else {
            (
                ColorRgba::rgba(0xF5, 0xF6, 0xF8, 0xAA),
                ColorRgba::rgba(0xFF, 0xFF, 0xFF, 0xD8),
                ColorRgba::rgba(0xEE, 0xF0, 0xF4, 0xE8),
                ColorRgba::rgba(0x14, 0x14, 0x14, 0xF0),
                ColorRgba::rgba(0x3C, 0x3C, 0x43, 0xB8),
                ColorRgba::rgba(0x00, 0x00, 0x00, 0x1A),
                ColorRgba::rgba(0x00, 0x00, 0x00, 0x12),
                ColorRgba::rgba(0x00, 0x67, 0xC0, 0xFF),
                ColorRgba::rgba(0xFF, 0xFF, 0xFF, 0xFF),
                ColorRgba::rgba(0x00, 0x00, 0x00, 0x0D),
                ColorRgba::rgba(0xC4, 0x2B, 0x1C, 0xFF),
            )
        };

        let font_family = look
            .and_then(|l| l.font.as_deref())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("Segoe UI Variable Text")
            .to_string();
        let text_scale = look
            .and_then(|l| l.text_percent)
            .unwrap_or(100)
            .clamp(85, 125) as f32
            / 100.0;

        let accent = pick(
            c.and_then(|x| x.accent.as_deref()).or_else(|| look.and_then(|l| l.accent.as_deref())),
            def_accent,
        );

        Self {
            dark,
            black,
            material,
            glass: look.and_then(|l| l.glass.clone()),
            font_family,
            text_scale,
            window: pick(c.and_then(|x| x.window.as_deref()), def_win),
            card: pick(c.and_then(|x| x.card.as_deref()), def_card),
            field: pick(c.and_then(|x| x.content.as_deref()), def_field),
            text: pick(c.and_then(|x| x.text.as_deref()), def_text),
            text_secondary: pick(c.and_then(|x| x.text_secondary.as_deref()), def_sec),
            border: pick(c.and_then(|x| x.border.as_deref()), def_border),
            divider: pick(c.and_then(|x| x.divider.as_deref()), def_div),
            accent,
            accent_text: pick(c.and_then(|x| x.accent_text.as_deref()), def_on_accent),
            hover: pick(c.and_then(|x| x.hover.as_deref()), def_hover),
            danger: pick(c.and_then(|x| x.danger.as_deref()), def_danger),
        }
    }

    /// Computes the premultiplied window background wash matching the active backdrop layer.
    pub fn effective_window_wash(&self, glass_active: bool, acrylic_active: bool) -> ColorRgba {
        if glass_active {
            let strength = self
                .glass
                .as_ref()
                .map(|g| (g.surface as f32 / 100.0).clamp(0.0, 1.0))
                .unwrap_or(0.5);
            let alpha = (if self.dark { 0.25 } else { 0.35 }) + strength * 0.40;
            self.window.with_alpha(alpha.min(0.82)).premultiplied()
        } else if acrylic_active {
            let alpha = if self.dark { 0.62 } else { 0.72 };
            self.window.with_alpha(alpha).premultiplied()
        } else {
            self.window.with_alpha(1.0)
        }
    }
}
