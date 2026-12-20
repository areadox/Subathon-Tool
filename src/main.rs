//! Subathon-Tool – Subathon-Timer für OBS und Streamer.bot.
//!
//! Das Programm läuft im Infobereich der Taskleiste und liefert Overlay, Steuer-Dock und eine
//! Einrichtungsseite unter http://127.0.0.1:8095 aus. Overlay und Dock tauschen ihre Daten
//! direkt über das Programm aus; in Streamer.bot muss nur der WebSocket-Server laufen.

#![cfg_attr(windows, windows_subsystem = "windows")]

mod config;
mod lang;
mod server;
#[cfg(windows)]
mod tray;
#[cfg(windows)]
mod update;
#[cfg(windows)]
mod win;

use std::io::Write;
use std::sync::{Arc, Mutex};

/// Kurzes Protokoll im Datenordner (subathon-tool.log), wird bei 1 MB neu begonnen.
pub fn log(msg: &str) {
    let path = config::data_dir().join("subathon-tool.log");
    let _ = std::fs::create_dir_all(config::data_dir());
    if std::fs::metadata(&path)
        .map(|m| m.len() > 1_000_000)
        .unwrap_or(false)
    {
        let _ = std::fs::remove_file(&path);
    }
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = writeln!(f, "[{secs}] {msg}");
    }
    if cfg!(debug_assertions) || !cfg!(windows) {
        eprintln!("{msg}");
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = args.first().map(|s| s.as_str()).unwrap_or("");
    if arg == "version" || arg == "--version" {
        println!("{} {}", config::APP_NAME, config::APP_VERSION);
        return;
    }

    #[cfg(windows)]
    if arg != "--headless" {
        let after_update = args.iter().any(|a| a == "--nach-update");
        std::process::exit(tray::run(after_update));
    }

    // Ohne Taskleisten-Symbol (andere Systeme oder --headless): nur der Server
    let mut cfg = config::load();
    lang::set(&cfg.language);
    if let Some(i) = args.iter().position(|a| a == "--port") {
        if let Some(p) = args.get(i + 1).and_then(|p| p.parse().ok()) {
            cfg.port = p;
        }
    }
    let cfg = Arc::new(Mutex::new(cfg));
    match server::Server::bind(cfg) {
        Ok((server, listener)) => {
            println!(
                "{} {} läuft: {}",
                config::APP_NAME,
                config::APP_VERSION,
                server.base_url()
            );
            server.run(listener);
        }
        Err(e) => {
            eprintln!("{e:#}");
            std::process::exit(1);
        }
    }
}
