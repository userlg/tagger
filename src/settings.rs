use std::path::PathBuf;
use std::{env, fs};

use crate::palette::{DEFAULT_SCHEME, SCHEMES};

pub const MIN_FONT_SIZE: u8 = 12;
pub const MAX_FONT_SIZE: u8 = 48;
pub const MAX_OPACITY: u8 = 100;

pub struct Settings {
    pub text: String,
    pub scheme: usize,
    pub compact: bool,
    /// Font name from `fonts.rs`; unknown names fall back to the first installed font.
    pub font: String,
    /// Unscaled pixels, MIN_FONT_SIZE..=MAX_FONT_SIZE.
    pub font_size: u8,
    /// Background opacity in percent, 0..=MAX_OPACITY.
    pub opacity: u8,
    pub x: Option<i32>,
    pub y: Option<i32>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            text: String::from("Mi nota de foco"),
            scheme: DEFAULT_SCHEME,
            compact: false,
            font: String::new(),
            font_size: 20,
            opacity: MAX_OPACITY,
            x: None,
            y: None,
        }
    }
}

fn config_path() -> Option<PathBuf> {
    env::var_os("LOCALAPPDATA").map(|folder| PathBuf::from(folder).join("Tagger").join("settings.conf"))
}

pub fn load() -> Settings {
    let mut settings = Settings::default();
    let Some(path) = config_path() else { return settings };
    let Ok(content) = fs::read_to_string(path) else { return settings };

    for line in content.lines() {
        let trimmed = line.trim();
        if let Some((k, v)) = trimmed.split_once('=') {
            match k.trim() {
                "scheme" => {
                    if let Ok(idx) = v.trim().parse::<usize>() {
                        if idx < SCHEMES.len() {
                            settings.scheme = idx;
                        }
                    } else if let Some(idx) = SCHEMES.iter().position(|s| s.name == v.trim()) {
                        settings.scheme = idx;
                    }
                }
                "compact" => settings.compact = v.trim() == "1",
                "font" => settings.font = v.trim().to_string(),
                "font_size" => {
                    if let Ok(val) = v.trim().parse::<u8>() {
                        settings.font_size = val.clamp(MIN_FONT_SIZE, MAX_FONT_SIZE);
                    }
                }
                "opacity" => {
                    if let Ok(val) = v.trim().parse::<u8>() {
                        settings.opacity = val.min(MAX_OPACITY);
                    }
                }
                "x" => {
                    if let Ok(val) = v.trim().parse::<i32>() {
                        settings.x = Some(val);
                    }
                }
                "y" => {
                    if let Ok(val) = v.trim().parse::<i32>() {
                        settings.y = Some(val);
                    }
                }
                "text" => {
                    // Unescape any escaped newlines if present
                    settings.text = v.replace("\\n", " ");
                }
                _ => {}
            }
        }
    }

    settings
}

pub fn save(settings: &Settings) {
    let Some(path) = config_path() else { return };
    if let Some(folder) = path.parent() {
        let _ = fs::create_dir_all(folder);
    }

    let escaped_text = settings.text.replace('\n', " ").replace('\r', "");
    let mut out = String::new();
    out.push_str(&format!("scheme={}\n", settings.scheme));
    out.push_str(&format!("compact={}\n", u8::from(settings.compact)));
    out.push_str(&format!("font={}\n", settings.font));
    out.push_str(&format!("font_size={}\n", settings.font_size));
    out.push_str(&format!("opacity={}\n", settings.opacity));
    if let Some(x) = settings.x {
        out.push_str(&format!("x={}\n", x));
    }
    if let Some(y) = settings.y {
        out.push_str(&format!("y={}\n", y));
    }
    out.push_str(&format!("text={}\n", escaped_text));

    let _ = fs::write(path, out);
}
