//! Traer el audio de un enlace (YouTube, SoundCloud, Bandcamp…) con yt-dlp.
//!
//! yt-dlp es un solo ejecutable: si no está, Studio lo descarga una vez a
//! `%LOCALAPPDATA%\CICADA\bin` y lo usa desde ahí. Sin instalador.
//!
//! Lo que se baja se comprueba con las sumas SHA-256 que publica yt-dlp en
//! cada versión, y se ejecuta sin leer configuraciones del equipo ni correr
//! comandos tras descargar: solo baja audio.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

const RELEASE: &str = "https://github.com/yt-dlp/yt-dlp/releases/latest/download/";
/// Las páginas cambian y yt-dlp se pone al día a menudo: la copia de Studio
/// se renueva cuando tiene un mes.
const REFRESH: std::time::Duration = std::time::Duration::from_secs(30 * 24 * 3600);
/// Ni un audio de horas ni algo que no es audio llenan el disco.
const MAX_SIZE: &str = "300M";

/// Lo que parece un enlace: `http(s)://` y algo detrás.
pub fn is_link(text: &str) -> bool {
    let text = text.trim();
    (text.starts_with("https://") || text.starts_with("http://"))
        && text.len() > 12
        && !text.contains(char::is_whitespace)
}

fn exe_name() -> &'static str {
    if cfg!(windows) {
        "yt-dlp.exe"
    } else {
        "yt-dlp"
    }
}

/// Donde Studio guarda su propio yt-dlp.
fn own_copy() -> Option<PathBuf> {
    Some(
        dirs::data_local_dir()?
            .join("CICADA")
            .join("bin")
            .join(exe_name()),
    )
}

/// Busca yt-dlp: la copia de Studio, junto al ejecutable o en el `PATH`.
pub fn find_ytdlp() -> Option<PathBuf> {
    if let Some(path) = own_copy().filter(|p| p.is_file()) {
        return Some(path);
    }
    let beside = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join(exe_name())));
    if let Some(path) = beside.filter(|p| p.is_file()) {
        return Some(path);
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|d| d.join(exe_name()))
        .find(|p| p.is_file())
}

/// Si la copia de Studio tiene más de un mes y conviene renovarla.
pub fn stale(path: &Path) -> bool {
    own_copy().as_deref() == Some(path)
        && std::fs::metadata(path)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age > REFRESH)
}

/// La suma de `name` en un `SHA2-256SUMS`: líneas «suma  nombre».
fn sum_for<'a>(sums: &'a str, name: &str) -> Option<&'a str> {
    sums.lines().find_map(|line| {
        let (sum, file) = line.split_once(char::is_whitespace)?;
        (file.trim().trim_start_matches('*') == name && sum.len() == 64).then_some(sum)
    })
}

/// Descarga yt-dlp a la carpeta de Studio y lo comprueba. Devuelve dónde
/// quedó. Si no coincide con la suma publicada, no se queda.
pub fn fetch_ytdlp() -> Result<PathBuf, String> {
    let path = own_copy().ok_or("no se encontró la carpeta de datos de Windows")?;
    std::fs::create_dir_all(path.parent().expect("tiene carpeta")).map_err(|e| e.to_string())?;
    let sums = ureq::get(format!("{RELEASE}SHA2-256SUMS"))
        .header("User-Agent", "CICADA-Studio")
        .call()
        .and_then(|r| r.into_body().read_to_string())
        .map_err(|e| format!("no se pudo comprobar yt-dlp: {e}"))?;
    let expected = sum_for(&sums, exe_name())
        .ok_or("yt-dlp no publicó su suma; no se usa")?
        .to_lowercase();
    let response = ureq::get(format!("{RELEASE}{}", exe_name()))
        .header("User-Agent", "CICADA-Studio")
        .call()
        .map_err(|e| format!("no se pudo bajar yt-dlp: {e}"))?;
    let mut reader = response.into_body().into_reader();
    // A un nombre provisional: un corte a medias no deja un yt-dlp roto.
    let partial = path.with_extension("part");
    let mut file = std::fs::File::create(&partial).map_err(|e| e.to_string())?;
    let mut buffer = vec![0; 64 * 1024];
    loop {
        let n = reader.read(&mut buffer).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        file.write_all(&buffer[..n]).map_err(|e| e.to_string())?;
    }
    drop(file);
    let got = crate::update::sha256_file(&partial).map_err(|e| e.to_string())?;
    if got != expected {
        let _ = std::fs::remove_file(&partial);
        return Err("el yt-dlp descargado no coincide con el publicado; no se usa".into());
    }
    std::fs::rename(&partial, &path).map_err(|e| e.to_string())?;
    Ok(path)
}

/// Los argumentos de yt-dlp: solo el audio, sin listas, con el título como
/// nombre. Con FFmpeg se convierte a mp3; sin él se pide m4a, que CICADA
/// también sabe leer.
pub fn arguments(url: &str, folder: &Path, ffmpeg: Option<&Path>) -> Vec<String> {
    let mut args: Vec<String> = [
        "--ignore-config",
        "--no-exec",
        "--no-playlist",
        "--max-filesize",
        MAX_SIZE,
        "--no-progress",
        "--no-warnings",
        "--restrict-filenames",
        "--print",
        "after_move:filepath",
        "-o",
    ]
    .map(String::from)
    .into();
    args.push(folder.join("%(title).60B.%(ext)s").display().to_string());
    match ffmpeg {
        Some(ffmpeg) => {
            args.extend(
                [
                    "-f",
                    "bestaudio",
                    "-x",
                    "--audio-format",
                    "mp3",
                    "--audio-quality",
                    "0",
                ]
                .map(String::from),
            );
            args.push("--ffmpeg-location".into());
            args.push(ffmpeg.display().to_string());
        }
        None => args.extend(["-f", "bestaudio[ext=m4a]/bestaudio"].map(String::from)),
    }
    args.push("--".into());
    args.push(url.trim().to_string());
    args
}

/// Baja el audio de `url` a `folder` y devuelve el archivo.
pub fn download(
    ytdlp: &Path,
    url: &str,
    folder: &Path,
    ffmpeg: Option<&Path>,
) -> Result<PathBuf, String> {
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let mut command = Command::new(ytdlp);
    command.args(arguments(url, folder, ffmpeg));
    #[cfg(windows)]
    {
        // Sin la consola negra que abre Windows para cada programa.
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let output = command
        .output()
        .map_err(|e| format!("no se pudo abrir yt-dlp: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(explain(&stderr));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout
        .lines()
        .rev()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(PathBuf::from)
        .filter(|path| path.is_file())
        .ok_or_else(|| "yt-dlp terminó pero no dejó ningún audio".to_string())
}

/// Lo que dijo yt-dlp, en corto.
fn explain(stderr: &str) -> String {
    let last = stderr
        .lines()
        .rev()
        .find(|l| l.contains("ERROR"))
        .unwrap_or_else(|| stderr.lines().last().unwrap_or("error desconocido"));
    let last = last.trim().trim_start_matches("ERROR:").trim();
    if last.contains("Unsupported URL") {
        "ese enlace no tiene un audio que se pueda bajar".into()
    } else if last.contains("Private video") || last.contains("unavailable") {
        "el vídeo es privado o ya no está".into()
    } else if last.contains("Sign in") {
        "ese vídeo pide iniciar sesión; prueba con otro".into()
    } else {
        last.chars().take(160).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_recognised() {
        assert!(is_link("https://www.youtube.com/watch?v=abc123"));
        assert!(is_link("  https://youtu.be/abc123 \n"));
        assert!(!is_link("youtube.com/watch?v=abc"));
        assert!(!is_link("https://x"));
        assert!(!is_link("https://youtu.be/a b"));
    }

    #[test]
    fn without_ffmpeg_it_asks_for_m4a() {
        let args = arguments("https://youtu.be/x", Path::new("tmp"), None);
        assert!(args.iter().any(|a| a.contains("m4a")));
        assert!(!args.iter().any(|a| a == "-x"));
        assert!(args.iter().any(|a| a == "--ignore-config"));
        assert!(args.iter().any(|a| a == "--no-exec"));
        assert_eq!(args.last().unwrap(), "https://youtu.be/x");
        assert_eq!(args[args.len() - 2], "--");
    }

    #[test]
    fn with_ffmpeg_it_converts_to_mp3() {
        let args = arguments(
            "https://youtu.be/x",
            Path::new("tmp"),
            Some(Path::new("ff.exe")),
        );
        assert!(
            args.windows(2)
                .any(|w| w[0] == "--audio-format" && w[1] == "mp3")
        );
        assert!(
            args.windows(2)
                .any(|w| w[0] == "--ffmpeg-location" && w[1] == "ff.exe")
        );
    }

    #[test]
    fn errors_are_short() {
        assert_eq!(
            explain("ERROR: [youtube] abc: Private video. Sign in if you've been granted access"),
            "el vídeo es privado o ya no está"
        );
        assert_eq!(
            explain("ERROR: Unsupported URL: https://example.com"),
            "ese enlace no tiene un audio que se pueda bajar"
        );
    }

    #[test]
    fn the_published_sum_is_found_by_name() {
        let a = "a".repeat(64);
        let b = "b".repeat(64);
        let sums = format!("{a}  yt-dlp\n{b}  yt-dlp.exe\n{a}  yt-dlp_x86.exe\n");
        assert_eq!(sum_for(&sums, "yt-dlp.exe"), Some(b.as_str()));
        assert_eq!(sum_for(&sums, "yt-dlp"), Some(a.as_str()));
        assert_eq!(sum_for(&sums, "otro.exe"), None);
    }
}
