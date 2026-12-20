//! Einstellungen und Datenordner.
//!
//! Windows: %APPDATA%\Subathon-Tool\  (config.json, state.json, subathon-tool.log)
//! Andere Systeme: $XDG_CONFIG_HOME/subathon-tool bzw. ~/.config/subathon-tool
//! Mit der Umgebungsvariable SUBATHON_TOOL_DIR lässt sich der Ordner überschreiben (Tests).

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const APP_NAME: &str = "Subathon-Tool";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
#[cfg_attr(not(windows), allow(dead_code))]
pub const GITHUB_REPO: &str = "areadox/Subathon-Tool";
#[cfg_attr(not(windows), allow(dead_code))]
pub const SETUP_ASSET: &str = "Subathon-Tool-Setup.exe";
pub const DEFAULT_PORT: u16 = 8095;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Config {
    /// Port, unter dem Overlay und Dock erreichbar sind (http://127.0.0.1:PORT)
    pub port: u16,
    /// Streamer.bot-WebSocket-Server
    pub sb_host: String,
    pub sb_port: u16,
    pub sb_endpoint: String,
    pub sb_password: String,
    /// Beim Start nach Updates suchen
    pub auto_update_check: bool,
    /// Version, deren Update-Hinweis weggeklickt wurde
    pub skipped_version: String,
    /// Sprache: "auto" (Windows-Sprache), "de" oder "en"
    pub language: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            port: DEFAULT_PORT,
            sb_host: "127.0.0.1".into(),
            sb_port: 8080,
            sb_endpoint: "/".into(),
            sb_password: String::new(),
            auto_update_check: true,
            skipped_version: String::new(),
            language: "auto".into(),
        }
    }
}

pub fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("SUBATHON_TOOL_DIR") {
        return PathBuf::from(dir);
    }
    #[cfg(windows)]
    {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            return PathBuf::from(appdata).join(APP_NAME);
        }
    }
    if let Some(x) = std::env::var_os("XDG_CONFIG_HOME") {
        return PathBuf::from(x).join("subathon-tool");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".config").join("subathon-tool");
    }
    std::env::temp_dir().join("subathon-tool")
}

pub fn config_file() -> PathBuf {
    data_dir().join("config.json")
}

pub fn state_file() -> PathBuf {
    data_dir().join("state.json")
}

pub fn load() -> Config {
    match std::fs::read_to_string(config_file()) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_else(|e| {
            crate::log(&format!(
                "config.json fehlerhaft ({e}) – Standardwerte werden verwendet"
            ));
            Config::default()
        }),
        Err(_) => Config::default(),
    }
}

pub fn save(cfg: &Config) -> std::io::Result<()> {
    write_atomic(
        &config_file(),
        serde_json::to_string_pretty(cfg)?.as_bytes(),
    )
}

/// Schreibt erst in eine Hilfsdatei und benennt sie dann um – so bleibt bei einem Absturz
/// immer eine vollständige Datei übrig.
pub fn write_atomic(path: &std::path::Path, data: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, data)?;
    std::fs::rename(&tmp, path)
}

/// Normalisiert eine Spracheinstellung auf "auto", "de" oder "en"
pub fn normalize_language(s: &str) -> &'static str {
    match s.trim().to_ascii_lowercase().as_str() {
        "de" => "de",
        "en" => "en",
        _ => "auto",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fehlende_felder_bekommen_standardwerte() {
        let c: Config = serde_json::from_str(r#"{"port": 9000}"#).unwrap();
        assert_eq!(c.port, 9000);
        assert_eq!(c.sb_port, 8080);
        assert_eq!(c.sb_host, "127.0.0.1");
        assert!(c.auto_update_check);
        assert_eq!(c.language, "auto");
    }

    #[test]
    fn sprache_normalisieren() {
        assert_eq!(normalize_language("EN"), "en");
        assert_eq!(normalize_language("de"), "de");
        assert_eq!(normalize_language("fr"), "auto");
    }
}
