//! Los ejemplos del repo suenan como sonaban: de cada uno se guarda una
//! huella (el volumen de cada medio segundo, en dB) en `tests/golden`, y un
//! cambio en el motor que los mueva más de lo tolerado hace fallar el test.
//!
//! La tolerancia deja pasar las diferencias de coma flotante entre equipos;
//! un cambio de sonido de verdad (un filtro, una ganancia, una nota) no.
//!
//! Si el cambio es a propósito, se rehacen las huellas con
//! `CICADA_GOLDEN=rehacer cargo test -p cicada-audio --test golden` y se
//! revisa el diff.

use std::path::{Path, PathBuf};

use cicada_audio::render;

const SR: u32 = 22_050;
/// Cada cuánto se mide, en segundos.
const STEP: f64 = 0.5;
/// Lo que puede moverse cada medida sin que cuente como cambio.
const TOLERANCE_DB: f32 = 1.5;
/// Por debajo de esto es silencio, y todo silencio vale lo mismo.
const FLOOR_DB: f32 = -60.0;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn pieces() -> Vec<PathBuf> {
    let mut all = Vec::new();
    for dir in ["examples", "examples/album"] {
        let mut files: Vec<PathBuf> = std::fs::read_dir(root().join(dir))
            .unwrap()
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "cicada"))
            .collect();
        files.sort();
        all.extend(files);
    }
    all
}

/// El volumen de cada tramo, en dB, por los dos canales.
fn fingerprint(audio: &[f32]) -> Vec<f32> {
    let chunk = (SR as f64 * STEP) as usize * 2;
    audio
        .chunks(chunk)
        .map(|c| {
            let rms = (c.iter().map(|s| s * s).sum::<f32>() / c.len() as f32).sqrt();
            (20.0 * rms.max(1e-9).log10()).max(FLOOR_DB)
        })
        .map(|db| (db * 10.0).round() / 10.0)
        .collect()
}

fn golden_file(piece: &Path) -> PathBuf {
    let name = piece.file_stem().unwrap().to_string_lossy();
    let folder = piece
        .parent()
        .unwrap()
        .file_name()
        .unwrap()
        .to_string_lossy();
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(format!("{folder}-{name}.txt"))
}

#[test]
fn the_examples_sound_like_they_did() {
    let redo = std::env::var("CICADA_GOLDEN").is_ok_and(|v| v == "rehacer");
    let mut problems = Vec::new();
    for piece in pieces() {
        let src = std::fs::read_to_string(&piece).unwrap();
        let program = cicada_core::compile_with(&src, &mut |import| {
            std::fs::read_to_string(piece.parent().unwrap().join(import)).map_err(|e| e.to_string())
        })
        .unwrap_or_else(|e| panic!("{}: {e:?}", piece.display()));
        let audio = render(&program, SR, piece.parent().unwrap()).unwrap();
        let name = piece.display().to_string();

        // Lo que vale para cualquier pieza, haya huella o no.
        assert!(
            audio.iter().all(|s| s.is_finite()),
            "{name}: NaN o infinito"
        );
        let peak = audio.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        assert!(peak <= 1.0, "{name}: pico de {peak}");
        // Mudo del todo vale (una paleta solo declara sonidos); casi mudo no.
        assert!(peak == 0.0 || peak > 0.05, "{name}: casi no suena ({peak})");

        let now = fingerprint(&audio);
        let file = golden_file(&piece);
        if redo {
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            let text: Vec<String> = now.iter().map(|db| format!("{db:.1}")).collect();
            std::fs::write(&file, text.join("\n") + "\n").unwrap();
            continue;
        }
        let Ok(saved) = std::fs::read_to_string(&file) else {
            problems.push(format!("{name}: no tiene huella (rehazlas)"));
            continue;
        };
        let before: Vec<f32> = saved.lines().filter_map(|l| l.parse().ok()).collect();
        if before.len() != now.len() {
            problems.push(format!(
                "{name}: dura {} tramos y antes {}",
                now.len(),
                before.len()
            ));
            continue;
        }
        let moved: Vec<String> = before
            .iter()
            .zip(&now)
            .enumerate()
            .filter(|(_, (a, b))| (*a - *b).abs() > TOLERANCE_DB)
            .take(5)
            .map(|(i, (a, b))| format!("{:.1}s: {a} → {b} dB", i as f64 * STEP))
            .collect();
        if !moved.is_empty() {
            problems.push(format!("{name}: suena distinto en {}", moved.join(", ")));
        }
    }
    assert!(
        problems.is_empty(),
        "Los ejemplos han cambiado de sonido. Si es a propósito, \
         CICADA_GOLDEN=rehacer cargo test -p cicada-audio --test golden\n{}",
        problems.join("\n")
    );
}
