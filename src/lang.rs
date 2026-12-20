//! Sprache des Programms (Menü im Infobereich, Meldungen): Deutsch oder Englisch.
//! "auto" folgt der Anzeigesprache von Windows (Deutsch → Deutsch, sonst Englisch).

#![cfg_attr(not(windows), allow(dead_code))]

use std::sync::atomic::{AtomicU8, Ordering};

const AUTO: u8 = 0;
const DE: u8 = 1;
const EN: u8 = 2;

static SETTING: AtomicU8 = AtomicU8::new(AUTO);

pub fn set(language: &str) {
    let v = match crate::config::normalize_language(language) {
        "de" => DE,
        "en" => EN,
        _ => AUTO,
    };
    SETTING.store(v, Ordering::Relaxed);
}

pub fn english() -> bool {
    match SETTING.load(Ordering::Relaxed) {
        DE => false,
        EN => true,
        _ => !system_is_german(),
    }
}

/// Text in der aktuellen Sprache
pub fn tr<'a>(de: &'a str, en: &'a str) -> &'a str {
    if english() {
        en
    } else {
        de
    }
}

#[cfg(windows)]
fn system_is_german() -> bool {
    // Primäre Sprach-ID 0x07 = Deutsch (alle Regionen)
    let id = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
    (id & 0x3FF) == 0x07
}

#[cfg(not(windows))]
fn system_is_german() -> bool {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|k| std::env::var(k).ok())
        .find(|v| !v.is_empty())
        .map(|v| v.to_ascii_lowercase().starts_with("de"))
        .unwrap_or(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feste_sprache() {
        set("en");
        assert!(english());
        assert_eq!(tr("Beenden", "Quit"), "Quit");
        set("de");
        assert!(!english());
        assert_eq!(tr("Beenden", "Quit"), "Beenden");
        set("auto");
    }
}
