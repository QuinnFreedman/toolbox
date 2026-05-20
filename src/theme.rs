use iced::theme::Palette;
use iced::{Color, Theme};
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Deserialize)]
struct ThemeFile {
    background: HexColor,
    text: HexColor,
    primary: HexColor,
    success: HexColor,
    warning: HexColor,
    danger: HexColor,
}

#[derive(Debug)]
struct HexColor(Color);

impl<'de> Deserialize<'de> for HexColor {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        parse_hex(&s).map(HexColor).map_err(serde::de::Error::custom)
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
        .join(".config/theme.yml")
}

pub fn load() -> Theme {
    let path = config_path();
    let contents = match std::fs::read_to_string(&path) {
        Ok(c) => c,
        Err(_) => return Theme::CatppuccinMocha,
    };
    match serde_yaml::from_str::<ThemeFile>(&contents) {
        Ok(t) => Theme::custom(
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
        Err(e) => {
            eprintln!("warning: failed to parse {}: {e}", path.display());
            Theme::CatppuccinMocha
        }
    }
}
