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
    /// La huella SHA-256 del instalador, en hexadecimal: la que da GitHub
    /// o, si no la da, dónde está publicada aparte.
    pub sha256: Checksum,
}

/// Cómo se sabe la huella del instalador.
#[derive(Clone, Debug, PartialEq)]
pub enum Checksum {
    Known(String),
    /// Un `.sha256` publicado junto al instalador.
    At(String),
    /// Versiones viejas, publicadas sin huella.
    Missing,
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
    /// `sha256:…`; GitHub la calcula al subir el archivo.
    #[serde(default)]
    digest: Option<String>,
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
    let sha256 = match asset
        .digest
        .as_deref()
        .and_then(|d| d.strip_prefix("sha256:"))
    {
        Some(hex) => Checksum::Known(hex.to_ascii_lowercase()),
        None => release
            .assets
            .iter()
            .find(|a| a.name == format!("{}.sha256", asset.name))
            .map_or(Checksum::Missing, |a| {
                Checksum::At(a.browser_download_url.clone())
            }),
    };
    Ok(Some(Release {
        version: release.tag_name.trim_start_matches('v').to_string(),
        // El texto de la versión es Markdown: se lee igual que el CHANGELOG.
        notes: notes(&format!("## v\n{}", release.body.unwrap_or_default()), "v"),
        url: asset.browser_download_url.clone(),
        size: asset.size,
        sha256,
    }))
}

/// Lo que cambió en esta versión, sacado del CHANGELOG que va dentro de
/// Studio: sirve sin conexión.
pub fn news() -> String {
    notes(include_str!("../../../CHANGELOG.md"), CURRENT)
}

/// La sección `## <versión>` de un CHANGELOG, sin su título y lista para
/// leer: sin marcas de Markdown y con las líneas de cada punto unidas.
pub fn notes(changelog: &str, version: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for line in changelog.lines() {
        if let Some(title) = line.strip_prefix("## ") {
            if inside {
                break;
            }
            inside = title.split_whitespace().next() == Some(version);
            continue;
        }
        if !inside {
            continue;
        }
        let line = line.trim();
        // Lo que va tras una raya es para la página de descargas, no para Studio.
        if line == "---" {
            break;
        }
        if let Some(group) = line.strip_prefix("### ") {
            out.push_str(&format!("\n{group}\n"));
        } else if let Some(item) = line.strip_prefix("- ") {
            out.push_str(&format!("\n• {item}"));
        } else if !line.is_empty() {
            out.push(' ');
            out.push_str(line);
        }
    }
    out.replace("**", "").replace('`', "").trim().to_string()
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

/// Cuántas veces se reintenta una descarga que se corta antes de rendirse.
const ATTEMPTS: u32 = 5;

/// Descarga el instalador a la carpeta temporal, contando lo que lleva en
/// `done`, y comprueba su huella. Devuelve dónde quedó.
///
/// Si la conexión se corta, sigue desde donde iba: lo descargado se guarda
/// en un `.part` que sobrevive incluso a cerrar Studio.
pub fn download(release: &Release, done: Arc<AtomicU64>) -> Result<PathBuf, String> {
    let path = std::env::temp_dir().join(format!("cicada-setup-{}.exe", release.version));
    // Ya descargado y bueno de una vez anterior: no se baja otra vez.
    if path.is_file() && verify(&path, release).is_ok() {
        done.store(release.size, Ordering::Relaxed);
        return Ok(path);
    }
    let partial = path.with_extension("part");
    let mut last = String::new();
    for attempt in 0..ATTEMPTS {
        if attempt > 0 {
            std::thread::sleep(std::time::Duration::from_secs(2 * attempt as u64));
        }
        match fetch(release, &partial, &done) {
            Ok(()) => {
                if let Err(e) = verify(&partial, release) {
                    // Corrupto: se borra para que el siguiente intento empiece de cero.
                    let _ = std::fs::remove_file(&partial);
                    return Err(e);
                }
                std::fs::rename(&partial, &path).map_err(|e| e.to_string())?;
                return Ok(path);
            }
            Err(e) => last = e,
        }
    }
    Err(format!(
        "la descarga se cortó {ATTEMPTS} veces ({last}); vuelve a intentarlo luego y seguirá donde iba"
    ))
}

/// Un intento: pide lo que falta del `.part` y lo añade.
fn fetch(release: &Release, partial: &std::path::Path, done: &AtomicU64) -> Result<(), String> {
    let have = std::fs::metadata(partial).map_or(0, |m| m.len());
    if release.size > 0 && have == release.size {
        done.store(have, Ordering::Relaxed);
        return Ok(());
    }
    let mut request = ureq::get(&release.url).header("User-Agent", "CICADA-Studio");
    if have > 0 {
        request = request.header("Range", &format!("bytes={have}-"));
    }
    let response = request.call().map_err(describe)?;
    // 206: el servidor sigue donde iba. 200: manda todo y se empieza de cero.
    let resumed = response.status() == 206;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .append(resumed)
        .truncate(!resumed)
        .open(partial)
        .map_err(|e| e.to_string())?;
    let mut got = if resumed { have } else { 0 };
    done.store(got, Ordering::Relaxed);
    let mut reader = response.into_body().into_reader();
    let mut buffer = vec![0; 64 * 1024];
    loop {
        let n = reader.read(&mut buffer).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        file.write_all(&buffer[..n]).map_err(|e| e.to_string())?;
        got += n as u64;
        done.store(got, Ordering::Relaxed);
    }
    if release.size > 0 && got != release.size {
        return Err("la conexión se cortó".into());
    }
    Ok(())
}

/// Comprueba que el archivo es exactamente el instalador publicado.
fn verify(path: &std::path::Path, release: &Release) -> Result<(), String> {
    let expected = match &release.sha256 {
        Checksum::Known(hex) => hex.clone(),
        Checksum::At(url) => {
            let mut response = ureq::get(url)
                .header("User-Agent", "CICADA-Studio")
                .call()
                .map_err(describe)?;
            let text = response.body_mut().read_to_string().map_err(describe)?;
            // `sha256sum` escribe «huella  nombre».
            text.split_whitespace()
                .next()
                .unwrap_or_default()
                .to_ascii_lowercase()
        }
        Checksum::Missing => return Ok(()),
    };
    let actual = sha256_file(path).map_err(|e| e.to_string())?;
    if actual == expected {
        Ok(())
    } else {
        Err("el instalador descargado no coincide con el publicado; no se instala".into())
    }
}

pub(crate) fn sha256_file(path: &std::path::Path) -> std::io::Result<String> {
    use sha2::{Digest, Sha256};
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; 64 * 1024];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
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
    fn the_news_are_this_versions_section() {
        let log = "# Cambios\n\n## 0.3.0 · hoy\n\n### Añadido\n\n- **Uno**: con `x`\n  y más.\n- Dos.\n\n## 0.2.0\n\n- Viejo.\n";
        assert_eq!(
            notes(log, "0.3.0"),
            "Añadido\n\n• Uno: con x y más.\n• Dos."
        );
        assert_eq!(notes(log, "0.2.0"), "• Viejo.");
        assert_eq!(notes(log, "9.9.9"), "");
        assert_eq!(notes("## v\n- Nuevo.\n\n---\n\nDescarga…", "v"), "• Nuevo.");
        assert!(
            !news().is_empty(),
            "el CHANGELOG tiene la sección de {CURRENT}"
        );
    }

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
                sha256: Checksum::Missing,
            })
        );
    }

    #[test]
    fn the_checksum_comes_from_github_or_from_its_file() {
        let digest = r#"{"tag_name": "v99.0.0", "assets": [
            {"name": "cicada-setup-99.0.0.exe", "browser_download_url": "u", "size": 1,
             "digest": "sha256:ABC123"}]}"#;
        assert_eq!(
            parse(digest).unwrap().unwrap().sha256,
            Checksum::Known("abc123".into())
        );
        let file = r#"{"tag_name": "v99.0.0", "assets": [
            {"name": "cicada-setup-99.0.0.exe", "browser_download_url": "u", "size": 1},
            {"name": "cicada-setup-99.0.0.exe.sha256", "browser_download_url": "h", "size": 1}]}"#;
        assert_eq!(
            parse(file).unwrap().unwrap().sha256,
            Checksum::At("h".into())
        );
    }

    #[test]
    fn a_file_hashes_like_sha256sum() {
        let path = std::env::temp_dir().join("cicada-hash-test.txt");
        std::fs::write(&path, "abc").unwrap();
        assert_eq!(
            sha256_file(&path).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let _ = std::fs::remove_file(path);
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
