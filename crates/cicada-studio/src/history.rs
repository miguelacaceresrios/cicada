//! Las versiones anteriores de cada pieza: una copia al guardar y otra cada
//! pocos minutos mientras se edita, para volver atrás aunque ya se haya
//! guardado encima. Viven en `%LOCALAPPDATA%\CICADA\historial`, una carpeta
//! por pieza, y se quedan las últimas [`KEEP`].

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Cuántas versiones se guardan de cada pieza.
const KEEP: usize = 50;

/// Una versión guardada: cuándo (segundos desde 1970) y dónde.
#[derive(Clone, Debug, PartialEq)]
pub struct Version {
    pub at: u64,
    pub file: PathBuf,
}

fn root() -> Option<PathBuf> {
    Some(dirs::data_local_dir()?.join("CICADA").join("historial"))
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// La carpeta de una pieza: un resumen de su ruta (FNV-1a, que no cambia
/// entre versiones de Rust como el hash de la biblioteca), con el nombre
/// delante para reconocerla a mano.
fn folder(root: &Path, piece: &Path) -> PathBuf {
    let key = piece.to_string_lossy().to_lowercase();
    let hash = key.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    let stem = piece
        .file_stem()
        .map_or_else(|| "pieza".into(), |s| s.to_string_lossy());
    root.join(format!("{stem}-{hash:016x}"))
}

/// Las versiones de `piece`, de la más nueva a la más vieja, con su texto.
pub fn list(piece: &Path) -> Vec<(Version, String)> {
    root()
        .map_or_else(Vec::new, |r| list_in(&r, piece))
        .into_iter()
        .filter_map(|v| {
            let text = std::fs::read_to_string(&v.file).ok()?;
            Some((v, text))
        })
        .collect()
}

fn list_in(root: &Path, piece: &Path) -> Vec<Version> {
    let Ok(entries) = std::fs::read_dir(folder(root, piece)) else {
        return Vec::new();
    };
    let mut versions: Vec<Version> = entries
        .filter_map(Result::ok)
        .filter_map(|e| {
            let file = e.path();
            let at = file.file_stem()?.to_str()?.parse().ok()?;
            (file.extension()? == "cicada").then_some(Version { at, file })
        })
        .collect();
    versions.sort_by_key(|v| std::cmp::Reverse(v.at));
    versions
}

/// Guarda `text` como versión de `piece`, si no es igual que la última.
/// Dice si la ha guardado.
pub fn snapshot(piece: &Path, text: &str) -> std::io::Result<bool> {
    match root() {
        Some(r) => snapshot_in(&r, piece, text, now()),
        None => Ok(false),
    }
}

fn snapshot_in(root: &Path, piece: &Path, text: &str, at: u64) -> std::io::Result<bool> {
    let versions = list_in(root, piece);
    if text.trim().is_empty()
        || versions
            .first()
            .is_some_and(|v| std::fs::read_to_string(&v.file).is_ok_and(|old| old == text))
    {
        return Ok(false);
    }
    let dir = folder(root, piece);
    std::fs::create_dir_all(&dir)?;
    // Dos copias en el mismo segundo: la nueva pisa a la otra.
    std::fs::write(dir.join(format!("{at}.cicada")), text)?;
    for old in list_in(root, piece).iter().skip(KEEP) {
        let _ = std::fs::remove_file(&old.file);
    }
    Ok(true)
}

/// «hace un momento», «hace 5 min», «hace 3 h», «ayer», «hace 4 días».
pub fn ago(at: u64, now: u64) -> String {
    let s = now.saturating_sub(at);
    match s {
        0..60 => "hace un momento".into(),
        60..3600 => format!("hace {} min", s / 60),
        3600..86_400 => format!("hace {} h", s / 3600),
        86_400..172_800 => "ayer".into(),
        _ => format!("hace {} días", s / 86_400),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_kept_newest_first_without_repeats() {
        let root = std::env::temp_dir().join(format!("cicada-historial-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let piece = Path::new("C:/música/ritual.cicada");
        assert!(snapshot_in(&root, piece, "bpm 190", 10).unwrap());
        // Igual que la última: no se repite.
        assert!(!snapshot_in(&root, piece, "bpm 190", 20).unwrap());
        assert!(snapshot_in(&root, piece, "bpm 200", 30).unwrap());
        let versions = list_in(&root, piece);
        assert_eq!(versions.iter().map(|v| v.at).collect::<Vec<_>>(), [30, 10]);
        // Otra pieza no ve las de esta.
        assert!(list_in(&root, Path::new("C:/música/otra.cicada")).is_empty());
        for i in 0..KEEP as u64 + 5 {
            snapshot_in(&root, piece, &format!("bpm {i}"), 100 + i).unwrap();
        }
        assert_eq!(list_in(&root, piece).len(), KEEP);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn ago_reads_like_a_person() {
        assert_eq!(ago(100, 130), "hace un momento");
        assert_eq!(ago(0, 300), "hace 5 min");
        assert_eq!(ago(0, 7200), "hace 2 h");
        assert_eq!(ago(0, 90_000), "ayer");
        assert_eq!(ago(0, 400_000), "hace 4 días");
    }
}
