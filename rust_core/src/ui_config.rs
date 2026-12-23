// Tele2Runner 1.2.0 — Public UI Theme & Layout Customizer
// Available to all users without GitHub login (zero external crates).

use std::fmt;
use std::fs;
use std::path::PathBuf;

/// Built-in visual themes for Tele2Runner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiTheme {
    Light,
    Dark,
    OceanBlue,
    Tele2Slate,
    HighContrast,
}

impl UiTheme {
    pub fn as_str(&self) -> &'static str {
        match self {
            UiTheme::Light => "light",
            UiTheme::Dark => "dark",
            UiTheme::OceanBlue => "ocean_blue",
            UiTheme::Tele2Slate => "tele2_slate",
            UiTheme::HighContrast => "high_contrast",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "dark" => UiTheme::Dark,
            "ocean_blue" | "ocean" => UiTheme::OceanBlue,
            "tele2_slate" | "slate" => UiTheme::Tele2Slate,
            "high_contrast" | "contrast" => UiTheme::HighContrast,
            _ => UiTheme::Light,
        }
    }

    pub fn all() -> &'static [UiTheme] {
        &[
            UiTheme::Light,
            UiTheme::Dark,
            UiTheme::OceanBlue,
            UiTheme::Tele2Slate,
            UiTheme::HighContrast,
        ]
    }

    /// Returns `(bg_rgb, text_rgb, accent_rgb)` hex strings.
    pub fn palette(&self) -> (&'static str, &'static str, &'static str) {
        match self {
            UiTheme::Light => ("#F6F7FB", "#1A1D24", "#2563EB"),
            UiTheme::Dark => ("#111318", "#F1F5F9", "#60A5FA"),
            UiTheme::OceanBlue => ("#0B192C", "#E2F1FF", "#38BDF8"),
            UiTheme::Tele2Slate => ("#141A23", "#E8ECF4", "#10B981"),
            UiTheme::HighContrast => ("#000000", "#FFFFFF", "#FFD400"),
        }
    }
}

impl fmt::Display for UiTheme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Editable UI customization config shared across windows and tray menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiConfig {
    pub theme: UiTheme,
    pub custom_title: String,
    pub accent_hex: String,
    pub font_size_px: u8,
    pub window_width: u16,
    pub window_height: u16,
    pub compact_mode: bool,
    pub show_tooltips: bool,
    pub show_tray_dev_button: bool,
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            theme: UiTheme::Light,
            custom_title: String::from("Tele2Runner 1.2.0"),
            accent_hex: String::from("#2563EB"),
            font_size_px: 13,
            window_width: 680,
            window_height: 520,
            compact_mode: false,
            show_tooltips: true,
            show_tray_dev_button: true,
        }
    }
}

impl UiConfig {
    pub fn sanitized(mut self) -> Self {
        if self.custom_title.trim().is_empty() {
            self.custom_title = String::from("Tele2Runner 1.2.0");
        }
        if !self.accent_hex.starts_with('#') || self.accent_hex.len() != 7 {
            self.accent_hex = self.theme.palette().2.to_string();
        }
        self.font_size_px = self.font_size_px.clamp(10, 22);
        self.window_width = self.window_width.clamp(420, 1600);
        self.window_height = self.window_height.clamp(320, 1200);
        self
    }

    pub fn serialize(&self) -> String {
        format!(
            "theme={}\ncustom_title={}\naccent_hex={}\nfont_size_px={}\nwindow_width={}\nwindow_height={}\ncompact_mode={}\nshow_tooltips={}\nshow_tray_dev_button={}\n",
            self.theme.as_str(),
            self.custom_title.replace('\n', " "),
            self.accent_hex,
            self.font_size_px,
            self.window_width,
            self.window_height,
            self.compact_mode,
            self.show_tooltips,
            self.show_tray_dev_button
        )
    }

    pub fn parse(text: &str) -> Self {
        let mut cfg = Self::default();
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let Some((k, v)) = trimmed.split_once('=') else { continue };
            let val = v.trim();
            match k.trim() {
                "theme" => cfg.theme = UiTheme::from_str(val),
                "custom_title" => cfg.custom_title = val.to_string(),
                "accent_hex" => cfg.accent_hex = val.to_string(),
                "font_size_px" => cfg.font_size_px = val.parse().unwrap_or(13),
                "window_width" => cfg.window_width = val.parse().unwrap_or(680),
                "window_height" => cfg.window_height = val.parse().unwrap_or(520),
                "compact_mode" => cfg.compact_mode = val.eq_ignore_ascii_case("true") || val == "1",
                "show_tooltips" => cfg.show_tooltips = val.eq_ignore_ascii_case("true") || val == "1",
                "show_tray_dev_button" => cfg.show_tray_dev_button = val.eq_ignore_ascii_case("true") || val == "1",
                _ => {}
            }
        }
        cfg.sanitized()
    }

    pub fn to_json(&self) -> String {
        let (bg, fg, _) = self.theme.palette();
        format!(
            "{{\n  \"theme\": \"{}\",\n  \"background\": \"{}\",\n  \"foreground\": \"{}\",\n  \"accent\": \"{}\",\n  \"custom_title\": \"{}\",\n  \"font_size_px\": {},\n  \"window_width\": {},\n  \"window_height\": {},\n  \"compact_mode\": {},\n  \"show_tooltips\": {},\n  \"show_tray_dev_button\": {}\n}}",
            self.theme.as_str(),
            bg,
            fg,
            self.accent_hex,
            self.custom_title.replace('"', "\\\""),
            self.font_size_px,
            self.window_width,
            self.window_height,
            self.compact_mode,
            self.show_tooltips,
            self.show_tray_dev_button
        )
    }
}

pub fn ui_config_path() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("APPDATA"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("Tele2Runner").join("ui_config.txt")
}

pub fn load_ui_config() -> UiConfig {
    let path = ui_config_path();
    match fs::read_to_string(&path) {
        Ok(text) => UiConfig::parse(&text),
        Err(_) => UiConfig::default(),
    }
}

pub fn save_ui_config(cfg: &UiConfig) -> std::io::Result<()> {
    let path = ui_config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, cfg.clone().sanitized().serialize())
}

pub fn reset_ui_config() -> std::io::Result<()> {
    save_ui_config(&UiConfig::default())
}

/// Formats the active UI config + available themes for `--ui-config` CLI flag.
pub fn format_ui_config_summary() -> String {
    let cfg = load_ui_config();
    let (bg, fg, def_accent) = cfg.theme.palette();
    let mut out = String::new();
    out.push_str("Tele2Runner 1.2.0 — UI Theme & Layout Config (For Everyone)\n\n");
    out.push_str(&format!("Active theme : {} (bg={}, fg={}, default_accent={})\n", cfg.theme, bg, fg, def_accent));
    out.push_str(&format!("Custom title : {}\n", cfg.custom_title));
    out.push_str(&format!("Accent color : {}\n", cfg.accent_hex));
    out.push_str(&format!("Font size    : {} px\n", cfg.font_size_px));
    out.push_str(&format!("Window size  : {} x {}\n", cfg.window_width, cfg.window_height));
    out.push_str(&format!("Compact mode : {}\n", if cfg.compact_mode { "on" } else { "off" }));
    out.push_str(&format!("Tooltips     : {}\n", if cfg.show_tooltips { "on" } else { "off" }));
    out.push_str(&format!("Config file  : {}\n\n", ui_config_path().display()));
    out.push_str("Available themes: light, dark, ocean_blue, tele2_slate, high_contrast\n");
    out.push_str("Edit ui_config.txt directly (no GitHub login needed) to customize for everyone.\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ui_config_roundtrip() {
        let mut c = UiConfig::default();
        c.theme = UiTheme::Tele2Slate;
        c.font_size_px = 16;
        c.compact_mode = true;
        let parsed = UiConfig::parse(&c.serialize());
        assert_eq!(parsed.theme, UiTheme::Tele2Slate);
        assert_eq!(parsed.font_size_px, 16);
        assert!(parsed.compact_mode);
    }

    #[test]
    fn test_ui_config_sanitization() {
        let mut c = UiConfig::default();
        c.font_size_px = 99;
        c.accent_hex = String::from("invalid");
        let s = c.sanitized();
        assert_eq!(s.font_size_px, 22);
        assert!(s.accent_hex.starts_with('#'));
    }
}
