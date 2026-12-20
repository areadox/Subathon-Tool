//! Kleiner HTTP-Server nur für diesen Rechner (127.0.0.1).
//!
//! - liefert Overlay, Dock und Einrichtungsseite aus (in die .exe eingebettet)
//! - /api/bus:    Nachrichten zwischen Overlay und Dock (GET = Server-Sent Events, POST = senden)
//! - /api/state:  Timerstand als Datei sichern / laden
//! - /api/config: Streamer.bot-Verbindung lesen / speichern
//! - /api/info:   Erkennung durch die Seiten

use crate::config::{self, Config, APP_VERSION};
use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

const INDEX: &str = include_str!("../web/index.html");
const OVERLAY: &str = include_str!("../web/subathon.html");
const DOCK: &str = include_str!("../web/subathon-dock.html");
const CORE: &str = include_str!("../web/subathon-core.js");

const MAX_HEADER: usize = 16 * 1024;
const MAX_BODY: usize = 2 * 1024 * 1024;
const MAX_BUS_MESSAGE: usize = 256 * 1024;

pub struct Server {
    pub port: u16,
    cfg: Arc<Mutex<Config>>,
    subscribers: Mutex<Vec<Sender<String>>>,
    state_lock: Mutex<()>,
}

impl Server {
    /// Port belegen; Fehler (z. B. Port schon belegt) kommen sofort zurück.
    pub fn bind(cfg: Arc<Mutex<Config>>) -> Result<(Arc<Server>, TcpListener)> {
        let port = cfg.lock().unwrap().port;
        let listener = TcpListener::bind(("127.0.0.1", port))
            .with_context(|| format!("Port {port} ist nicht frei"))?;
        let port = listener.local_addr()?.port(); // bei Port 0 (Tests) den echten Port übernehmen
        let server = Arc::new(Server {
            port,
            cfg,
            subscribers: Mutex::new(Vec::new()),
            state_lock: Mutex::new(()),
        });
        Ok((server, listener))
    }

    pub fn run(self: Arc<Self>, listener: TcpListener) {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { continue };
            let server = self.clone();
            thread::spawn(move || {
                if let Err(e) = server.handle(stream) {
                    let msg = format!("{e:#}");
                    if !msg.contains("Verbindung") {
                        crate::log(&format!("HTTP: {msg}"));
                    }
                }
            });
        }
    }

    pub fn base_url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    /// Nachricht an alle offenen Overlays und Docks schicken
    pub fn broadcast(&self, msg: &str) {
        let mut subs = self.subscribers.lock().unwrap();
        subs.retain(|tx| tx.send(msg.to_string()).is_ok());
    }

    fn handle(&self, stream: TcpStream) -> Result<()> {
        stream.set_read_timeout(Some(Duration::from_secs(15)))?;
        let mut reader = BufReader::new(stream.try_clone()?);
        let Some(req) = read_request(&mut reader)? else {
            return Ok(());
        };
        let mut out = stream;

        // Nur Anfragen an uns selbst zulassen (Schutz gegen DNS-Rebinding und fremde Webseiten)
        if !self.host_ok(req.header("host")) {
            return respond(&mut out, 403, "text/plain; charset=utf-8", b"Forbidden");
        }
        if req.method == "POST" && !self.origin_ok(req.header("origin")) {
            return respond(&mut out, 403, "text/plain; charset=utf-8", b"Forbidden");
        }

        let path = req.path.split('?').next().unwrap_or("/");
        match (req.method.as_str(), path) {
            ("GET", "/") | ("GET", "/index.html") => {
                respond(&mut out, 200, "text/html; charset=utf-8", INDEX.as_bytes())
            }
            ("GET", "/subathon.html") => respond(
                &mut out,
                200,
                "text/html; charset=utf-8",
                OVERLAY.as_bytes(),
            ),
            ("GET", "/subathon-dock.html") => {
                respond(&mut out, 200, "text/html; charset=utf-8", DOCK.as_bytes())
            }
            ("GET", "/subathon-core.js") => respond(
                &mut out,
                200,
                "text/javascript; charset=utf-8",
                CORE.as_bytes(),
            ),
            ("GET", "/favicon.ico") => respond(&mut out, 204, "text/plain", b""),
            ("GET", "/api/info") => json_reply(
                &mut out,
                &json!({ "app": "subathon-tool", "version": APP_VERSION }),
            ),
            ("GET", "/api/config") => {
                let c = self.cfg.lock().unwrap().clone();
                json_reply(
                    &mut out,
                    &json!({
                        "sbHost": c.sb_host, "sbPort": c.sb_port, "sbEndpoint": c.sb_endpoint, "sbPassword": c.sb_password,
                        "language": c.language
                    }),
                )
            }
            ("POST", "/api/config") => {
                let v: Value = match serde_json::from_slice(&req.body) {
                    Ok(v) => v,
                    Err(_) => {
                        return respond(
                            &mut out,
                            400,
                            "text/plain; charset=utf-8",
                            b"JSON erwartet",
                        )
                    }
                };
                let (saved, sb_changed) = {
                    let mut c = self.cfg.lock().unwrap();
                    let before = (
                        c.sb_host.clone(),
                        c.sb_port,
                        c.sb_endpoint.clone(),
                        c.sb_password.clone(),
                    );
                    if let Some(s) = v["sbHost"].as_str() {
                        c.sb_host = s.trim().to_string();
                    }
                    if let Some(p) = v["sbPort"].as_u64().filter(|p| (1..=65535).contains(p)) {
                        c.sb_port = p as u16;
                    }
                    if let Some(s) = v["sbEndpoint"].as_str() {
                        let s = s.trim();
                        c.sb_endpoint = if s.starts_with('/') {
                            s.to_string()
                        } else {
                            format!("/{s}")
                        };
                    }
                    if let Some(s) = v["sbPassword"].as_str() {
                        c.sb_password = s.to_string();
                    }
                    if let Some(s) = v["language"].as_str() {
                        c.language = config::normalize_language(s).to_string();
                        crate::lang::set(&c.language);
                    }
                    let after = (
                        c.sb_host.clone(),
                        c.sb_port,
                        c.sb_endpoint.clone(),
                        c.sb_password.clone(),
                    );
                    (config::save(&c), before != after)
                };
                if let Err(e) = saved {
                    crate::log(&format!("config.json konnte nicht gespeichert werden: {e}"));
                    return respond(
                        &mut out,
                        500,
                        "text/plain; charset=utf-8",
                        b"Speichern fehlgeschlagen",
                    );
                }
                // Neue Streamer.bot-Daten: Overlay und Dock laden neu und verbinden sich damit
                if sb_changed {
                    self.broadcast(&json!({ "subathon": 1, "_id": format!("reload-{}", now_ms()), "_from": "app", "type": "reload" }).to_string());
                }
                json_reply(&mut out, &json!({ "ok": true }))
            }
            ("GET", "/api/state") => {
                let _g = self.state_lock.lock().unwrap();
                let text =
                    std::fs::read_to_string(config::state_file()).unwrap_or_else(|_| "null".into());
                // Kaputte Datei nicht ausliefern
                let text = if serde_json::from_str::<Value>(&text).is_ok() {
                    text
                } else {
                    "null".into()
                };
                respond(
                    &mut out,
                    200,
                    "application/json; charset=utf-8",
                    text.as_bytes(),
                )
            }
            ("POST", "/api/state") => {
                if serde_json::from_slice::<Value>(&req.body)
                    .map(|v| v.is_object())
                    .unwrap_or(false)
                {
                    let _g = self.state_lock.lock().unwrap();
                    if let Err(e) = config::write_atomic(&config::state_file(), &req.body) {
                        crate::log(&format!("state.json konnte nicht gespeichert werden: {e}"));
                        return respond(
                            &mut out,
                            500,
                            "text/plain; charset=utf-8",
                            b"Speichern fehlgeschlagen",
                        );
                    }
                    json_reply(&mut out, &json!({ "ok": true }))
                } else {
                    respond(
                        &mut out,
                        400,
                        "text/plain; charset=utf-8",
                        b"JSON-Objekt erwartet",
                    )
                }
            }
            ("POST", "/api/bus") => {
                if req.body.len() > MAX_BUS_MESSAGE {
                    return respond(&mut out, 413, "text/plain; charset=utf-8", b"Zu gross");
                }
                match serde_json::from_slice::<Value>(&req.body) {
                    // Neu serialisieren: garantiert eine Zeile, wie Server-Sent Events es verlangen
                    Ok(v) if v.is_object() => {
                        self.broadcast(&v.to_string());
                        json_reply(&mut out, &json!({ "ok": true }))
                    }
                    _ => respond(
                        &mut out,
                        400,
                        "text/plain; charset=utf-8",
                        b"JSON-Objekt erwartet",
                    ),
                }
            }
            ("GET", "/api/bus") => self.event_stream(out),
            ("GET", _) | ("POST", _) => respond(
                &mut out,
                404,
                "text/plain; charset=utf-8",
                b"Nicht gefunden",
            ),
            _ => respond(
                &mut out,
                405,
                "text/plain; charset=utf-8",
                b"Methode nicht erlaubt",
            ),
        }
    }

    fn event_stream(&self, mut out: TcpStream) -> Result<()> {
        out.write_all(
            b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream; charset=utf-8\r\nCache-Control: no-store\r\n\
              Connection: keep-alive\r\nX-Accel-Buffering: no\r\n\r\nretry: 2000\n\n",
        )?;
        out.flush()?;
        let (tx, rx) = mpsc::channel::<String>();
        self.subscribers.lock().unwrap().push(tx);
        loop {
            let chunk = match rx.recv_timeout(Duration::from_secs(15)) {
                Ok(msg) => format!("data: {msg}\n\n"),
                Err(RecvTimeoutError::Timeout) => ": ping\n\n".to_string(), // hält die Verbindung offen, erkennt Abbrüche
                Err(RecvTimeoutError::Disconnected) => break,
            };
            if out
                .write_all(chunk.as_bytes())
                .and_then(|_| out.flush())
                .is_err()
            {
                break; // Seite geschlossen – Sender fliegt beim nächsten broadcast raus
            }
        }
        Ok(())
    }

    fn host_ok(&self, host: Option<&str>) -> bool {
        match host {
            None => true,
            Some(h) => {
                let h = h.trim().to_ascii_lowercase();
                h == format!("127.0.0.1:{}", self.port) || h == format!("localhost:{}", self.port)
            }
        }
    }

    fn origin_ok(&self, origin: Option<&str>) -> bool {
        match origin {
            None => true,
            Some(o) => {
                let o = o.trim().to_ascii_lowercase();
                o == format!("http://127.0.0.1:{}", self.port)
                    || o == format!("http://localhost:{}", self.port)
            }
        }
    }
}

struct Request {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Request {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

fn read_request<R: BufRead>(r: &mut R) -> Result<Option<Request>> {
    let mut line = String::new();
    let mut total = 0;
    if r.read_line(&mut line)
        .context("Verbindung: Anfrage nicht lesbar")?
        == 0
    {
        return Ok(None);
    }
    total += line.len();
    let mut parts = line.split_whitespace();
    let (Some(method), Some(path)) = (parts.next(), parts.next()) else {
        return Ok(None);
    };
    let (method, path) = (method.to_string(), path.to_string());

    let mut headers = Vec::new();
    loop {
        let mut l = String::new();
        if r.read_line(&mut l)
            .context("Verbindung: Kopfzeilen nicht lesbar")?
            == 0
        {
            break;
        }
        total += l.len();
        if total > MAX_HEADER {
            anyhow::bail!("Kopfzeilen zu lang");
        }
        let l = l.trim_end_matches(['\r', '\n']);
        if l.is_empty() {
            break;
        }
        if let Some((k, v)) = l.split_once(':') {
            headers.push((k.trim().to_string(), v.trim().to_string()));
        }
    }
    let len = headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, v)| v.parse::<usize>().ok())
        .unwrap_or(0);
    if len > MAX_BODY {
        anyhow::bail!("Anfrage zu gross");
    }
    let mut body = vec![0; len];
    r.read_exact(&mut body)
        .context("Verbindung: Inhalt unvollständig")?;
    Ok(Some(Request {
        method,
        path,
        headers,
        body,
    }))
}

fn respond(out: &mut TcpStream, status: u16, ctype: &str, body: &[u8]) -> Result<()> {
    let reason = match status {
        200 => "OK",
        204 => "No Content",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        413 => "Payload Too Large",
        _ => "Internal Server Error",
    };
    let head = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    out.write_all(head.as_bytes())?;
    out.write_all(body)?;
    out.flush()?;
    Ok(())
}

fn json_reply(out: &mut TcpStream, v: &Value) -> Result<()> {
    respond(
        out,
        200,
        "application/json; charset=utf-8",
        v.to_string().as_bytes(),
    )
}

fn now_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn anfrage_wird_gelesen() {
        let raw =
            b"POST /api/bus HTTP/1.1\r\nHost: 127.0.0.1:8095\r\nContent-Length: 7\r\n\r\n{\"a\":1}";
        let req = read_request(&mut Cursor::new(&raw[..])).unwrap().unwrap();
        assert_eq!(req.method, "POST");
        assert_eq!(req.path, "/api/bus");
        assert_eq!(req.header("host"), Some("127.0.0.1:8095"));
        assert_eq!(req.body, b"{\"a\":1}");
    }

    #[test]
    fn zu_grosse_anfrage_wird_abgelehnt() {
        let raw = format!(
            "POST / HTTP/1.1\r\nContent-Length: {}\r\n\r\n",
            MAX_BODY + 1
        );
        assert!(read_request(&mut Cursor::new(raw.as_bytes())).is_err());
    }

    #[test]
    fn nur_eigene_herkunft_erlaubt() {
        let s = Server {
            port: 8095,
            cfg: Arc::new(Mutex::new(Config::default())),
            subscribers: Mutex::new(Vec::new()),
            state_lock: Mutex::new(()),
        };
        assert!(s.host_ok(Some("127.0.0.1:8095")));
        assert!(s.host_ok(Some("localhost:8095")));
        assert!(!s.host_ok(Some("evil.example:8095")));
        assert!(s.origin_ok(None));
        assert!(s.origin_ok(Some("http://127.0.0.1:8095")));
        assert!(!s.origin_ok(Some("https://evil.example")));
        assert!(!s.origin_ok(Some("null")));
    }
}
