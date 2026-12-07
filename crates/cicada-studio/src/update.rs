//! Actualizaciones: mira en las versiones publicadas en GitHub si hay una
//! más nueva y, si se pide, descarga su instalador y lo lanza. El
//! instalador cierra Studio, se instala encima y lo vuelve a abrir.

use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use serde::Deserialize;

/// Donde se publican las versiones.
pub const REPO: &str = "miguelacaceresrios/cicada";

/// La versión de este Studio.
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");

/// Una versión publicada, con su instalador.
#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: String,
    /// Lo que cambia, tal como se escribió al publicarla.
    pub notes: String,
    pub url: String,
    pub size: u64,
}

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

/// La última versión publicada, si es más nueva que esta y trae instalador.
pub fn check() -> Result<Option<Release>, String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let response = ureq::get(&url)
        .header("User-Agent", "CICADA-Studio")
        .header("Accept", "application/vnd.github+json")
        .call();
    let mut response = match response {
        Ok(r) => r,
        // Sin versiones publicadas, GitHub contesta 404: no hay nada nuevo.
        Err(ureq::Error::StatusCode(404)) => return Ok(None),
        Err(e) => return Err(describe(e)),
    };
    let text = response.body_mut().read_to_string().map_err(describe)?;
    parse(&text)
}

/// Lee la respuesta de GitHub. Aparte de `check` para poder probarla.
fn parse(json: &str) -> Result<Option<Release>, String> {
    let release: GithubRelease =
        serde_json::from_str(json).map_err(|e| format!("respuesta inesperada de GitHub: {e}"))?;
    if release.draft || release.prerelease || !newer(&release.tag_name, CURRENT) {
        return Ok(None);
    }
    let Some(asset) = release
        .assets
        .iter()
        .find(|a| a.name.starts_with("cicada-setup-") && a.name.ends_with(".exe"))
    else {
        return Ok(None);
    };
    Ok(Some(Release {
        version: release.tag_name.trim_start_matches('v').to_string(),
        notes: release.body.unwrap_or_default().trim().to_string(),
        url: asset.browser_download_url.clone(),
        size: asset.size,
    }))
}

/// `a` es una versión posterior a `b`: `v0.3.0` > `0.2.9`, `0.10.0` > `0.9.0`.
pub fn newer(a: &str, b: &str) -> bool {
    let parts = |v: &str| -> Vec<u64> {
        v.trim_start_matches('v')
            .split(['.', '-', '+'])
            .take(3)
            .map(|p| p.parse().unwrap_or(0))
            .collect()
    };
    parts(a) > parts(b)
}

/// Descarga el instalador a la carpeta temporal, contando lo que lleva en
/// `done`. Devuelve dónde quedó.
pub fn download(release: &Release, done: Arc<AtomicU64>) -> Result<PathBuf, String> {
    let response = ureq::get(&release.url)
        .header("User-Agent", "CICADA-Studio")
        .call()
        .map_err(describe)?;
    let mut reader = response.into_body().into_reader();
    let path = std::env::temp_dir().join(format!("cicada-setup-{}.exe", release.version));
    // Primero a un nombre provisional: un corte a medias no deja un
    // instalador roto con el nombre bueno.
    let partial = path.with_extension("part");
    let mut file = std::fs::File::create(&partial).map_err(|e| e.to_string())?;
    let mut buffer = vec![0; 64 * 1024];
    loop {
        let n = reader.read(&mut buffer).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        file.write_all(&buffer[..n]).map_err(|e| e.to_string())?;
        done.fetch_add(n as u64, Ordering::Relaxed);
    }
    drop(file);
    if release.size > 0 && done.load(Ordering::Relaxed) != release.size {
        return Err("la descarga se cortó a medias".into());
    }
    std::fs::rename(&partial, &path).map_err(|e| e.to_string())?;
    Ok(path)
}

/// Lanza el instalador sin preguntas; al terminar, vuelve a abrir Studio.
pub fn install(installer: &PathBuf) -> std::io::Result<()> {
    std::process::Command::new(installer)
        .args([
            "/SILENT",
            "/SUPPRESSMSGBOXES",
            "/NORESTART",
            "/CLOSEAPPLICATIONS",
            "/update=1",
        ])
        .spawn()
        .map(|_| ())
}

fn describe(e: ureq::Error) -> String {
    match e {
        ureq::Error::StatusCode(code) => format!("GitHub contestó {code}"),
        ureq::Error::Io(_) | ureq::Error::HostNotFound | ureq::Error::ConnectionFailed => {
            "no hay conexión".into()
        }
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_by_number() {
        assert!(newer("v0.3.0", "0.2.9"));
        assert!(newer("0.10.0", "0.9.0"));
        assert!(newer("1.0", "0.9.9"));
        assert!(!newer("v0.2.0", "0.2.0"));
        assert!(!newer("0.1.9", "0.2.0"));
    }

    #[test]
    fn a_newer_release_brings_its_installer() {
        let json = r#"{
            "tag_name": "v99.0.0",
            "body": "  Cosas nuevas  ",
            "assets": [
                {"name": "cicada-windows-x64.zip", "browser_download_url": "https://x/zip", "size": 5},
                {"name": "cicada-setup-99.0.0.exe", "browser_download_url": "https://x/setup", "size": 10}
            ]
        }"#;
        assert_eq!(
            parse(json).unwrap(),
            Some(Release {
                version: "99.0.0".into(),
                notes: "Cosas nuevas".into(),
                url: "https://x/setup".into(),
                size: 10,
            })
        );
    }

    #[test]
    fn old_drafts_and_releases_without_installer_are_ignored() {
        let old = r#"{"tag_name": "v0.0.1", "assets": []}"#;
        let draft = r#"{"tag_name": "v99.0.0", "draft": true, "assets": []}"#;
        let bare = r#"{"tag_name": "v99.0.0", "assets": []}"#;
        for json in [old, draft, bare] {
            assert_eq!(parse(json).unwrap(), None, "{json}");
        }
    }
}
