//! Updates über GitHub Releases: neues Setup laden und still installieren.

use crate::config::{APP_NAME, APP_VERSION, GITHUB_REPO, SETUP_ASSET};
use crate::lang::tr;
use anyhow::{anyhow, bail, Context, Result};
use std::os::windows::process::CommandExt;
use std::time::Duration;

pub struct UpdateInfo {
    pub version: String,
    pub url: String,
    pub size: Option<u64>,
    pub notes: String,
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(20))
        .timeout_read(Duration::from_secs(60))
        .user_agent(&format!("{APP_NAME}/{APP_VERSION}"))
        .build()
}

/// "v1.2.3" → (1, 2, 3); Unlesbares zählt als 0.0.0
pub fn parse_version(s: &str) -> (u32, u32, u32) {
    let mut it = s
        .trim()
        .trim_start_matches(['v', 'V'])
        .split('.')
        .map(|p| p.trim().parse::<u32>().unwrap_or(0));
    (
        it.next().unwrap_or(0),
        it.next().unwrap_or(0),
        it.next().unwrap_or(0),
    )
}

pub fn check() -> Result<Option<UpdateInfo>> {
    let url = format!("https://api.github.com/repos/{GITHUB_REPO}/releases/latest");
    let data: serde_json::Value = match agent()
        .get(&url)
        .set("Accept", "application/vnd.github+json")
        .set("X-GitHub-Api-Version", "2022-11-28")
        .call()
    {
        Ok(r) => r.into_json()?,
        Err(ureq::Error::Status(404, _)) => return Ok(None), // noch kein Release
        Err(e) => return Err(anyhow!("{e}")),
    };
    let tag = data["tag_name"].as_str().unwrap_or_default();
    if parse_version(tag) <= parse_version(APP_VERSION) {
        return Ok(None);
    }
    let asset = data["assets"]
        .as_array()
        .and_then(|a| a.iter().find(|x| x["name"].as_str() == Some(SETUP_ASSET)))
        .with_context(|| {
            if crate::lang::english() {
                format!("Version {tag} does not contain {SETUP_ASSET}.")
            } else {
                format!("Version {tag} enthält kein {SETUP_ASSET}.")
            }
        })?;
    Ok(Some(UpdateInfo {
        version: tag.trim_start_matches(['v', 'V']).to_string(),
        url: asset["browser_download_url"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        size: asset["size"].as_u64(),
        notes: data["body"].as_str().unwrap_or_default().trim().to_string(),
    }))
}

/// Lädt das Setup und startet es still. Das Setup wartet, bis das Programm beendet ist,
/// installiert die neue Version und startet sie wieder.
pub fn download_and_run(info: &UpdateInfo) -> Result<()> {
    let setup = std::env::temp_dir().join(format!("Subathon-Tool-Setup-{}.exe", info.version));
    let mut last_err = None;
    for attempt in 1..=3u64 {
        match download(info, &setup) {
            Ok(()) => {
                last_err = None;
                break;
            }
            Err(e) => {
                let _ = std::fs::remove_file(&setup);
                crate::log(&format!("Update-Download, Versuch {attempt}: {e:#}"));
                last_err = Some(e);
                std::thread::sleep(Duration::from_secs(3 * attempt));
            }
        }
    }
    if let Some(e) = last_err {
        return Err(e.context(tr(
            "Download nach 3 Versuchen fehlgeschlagen",
            "Download failed after 3 attempts",
        )));
    }

    const DETACHED_PROCESS: u32 = 0x0000_0008;
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    std::process::Command::new(&setup)
        .args([
            "/VERYSILENT",
            "/SUPPRESSMSGBOXES",
            "/NORESTART",
            "/UPDATE=1",
        ])
        .creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP)
        .spawn()
        .context(tr(
            "Setup konnte nicht gestartet werden",
            "Setup could not be started",
        ))?;
    crate::log(&format!("Setup für Version {} gestartet.", info.version));
    Ok(())
}

fn download(info: &UpdateInfo, setup: &std::path::Path) -> Result<()> {
    let resp = agent().get(&info.url).call().map_err(|e| anyhow!("{e}"))?;
    {
        let mut file = std::fs::File::create(setup)?;
        std::io::copy(&mut resp.into_reader(), &mut file)
            .context(tr("Download abgebrochen", "Download aborted"))?;
    }
    let size = std::fs::metadata(setup)?.len();
    let mut head = [0u8; 2];
    std::io::Read::read_exact(&mut std::fs::File::open(setup)?, &mut head)?;
    if size == 0 || info.size.is_some_and(|s| s != size) || &head != b"MZ" {
        bail!(
            "{}",
            tr(
                "Der Download ist unvollständig oder beschädigt.",
                "The download is incomplete or damaged."
            )
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::parse_version;

    #[test]
    fn versionen_vergleichen() {
        assert_eq!(parse_version("v1.2.3"), (1, 2, 3));
        assert!(parse_version("v0.0.10") > parse_version("0.0.9"));
        assert_eq!(parse_version("kaputt"), (0, 0, 0));
    }
}
