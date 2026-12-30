use iced::theme::Palette;
use iced::{Color, Font, Theme};
use serde::Deserialize;
use std::path::PathBuf;
use std::sync::OnceLock;

static MONOSPACE_FONT: OnceLock<Font> = OnceLock::new();

#[derive(Debug, Deserialize)]
struct ThemeFile {
    background: HexColor,
    text: HexColor,
    primary: HexColor,
    success: HexColor,
    warning: HexColor,
    danger: HexColor,
    #[serde(default)]
    font: Option<String>,
    #[serde(default)]
    monospace_font: Option<String>,
}

#[derive(Debug)]
struct HexColor(Color);

impl<'de> Deserialize<'de> for HexColor {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        parse_hex(&s)
            .map(HexColor)
            .map_err(serde::de::Error::custom)
    }
}

fn parse_hex(s: &str) -> Result<Color, String> {
    let s = s.strip_prefix('#').unwrap_or(s);
    if s.len() != 6 {
        return Err(format!("expected 6-digit hex color, got \"{s}\""));
    }
    let r = u8::from_str_radix(&s[0..2], 16).map_err(|e| e.to_string())?;
    let g = u8::from_str_radix(&s[2..4], 16).map_err(|e| e.to_string())?;
    let b = u8::from_str_radix(&s[4..6], 16).map_err(|e| e.to_string())?;
    Ok(Color::from_rgb8(r, g, b))
}

fn config_path() -> PathBuf {
    dirs::home_dir()
        .expect("no home directory")
        .join(".config/toolbox/theme.yml")
}

pub struct AppTheme {
    pub colorscheme: Theme,
    pub font: Font,
}

pub fn monospace() -> Font {
    MONOSPACE_FONT.get().copied().unwrap_or(Font::MONOSPACE)
}

fn font_from_name(name: Option<String>, fallback: Font) -> Font {
    match name {
        // iced only accepts 'static family names; the theme is loaded once at startup so the leak is bounded
        Some(name) => Font::with_name(Box::leak(name.into_boxed_str())),
        None => fallback,
    }
}

pub fn load() -> AppTheme {
    let fallback = AppTheme {
        colorscheme: Theme::CatppuccinMocha,
        font: Font::DEFAULT,
    };
    let path = config_path();
    let contents = match std::fs::read_to_string(&path) {
        Ok(c) => c,
        Err(_) => return fallback,
    };
    match serde_yaml::from_str::<ThemeFile>(&contents) {
        Ok(t) => {
            let _ = MONOSPACE_FONT.set(font_from_name(t.monospace_font, Font::MONOSPACE));
            AppTheme {
                colorscheme: Theme::custom(
                    "User".to_string(),
                    Palette {
                        background: t.background.0,
                        text: t.text.0,
                        primary: t.primary.0,
                        success: t.success.0,
                        warning: t.warning.0,
                        danger: t.danger.0,
                    },
                ),
                font: font_from_name(t.font, Font::DEFAULT),
            }
        }
        Err(e) => {
            eprintln!("warning: failed to parse {}: {e}", path.display());
            fallback
        }
    }
}
