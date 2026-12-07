//! Samples: leer archivos, tocar un tramo, sus trozos y a otro tempo.

use std::path::{Path, PathBuf};

use cicada_audio::{CHANNELS, check_samples, decode, render};
use cicada_core::compile;

const SR: u32 = 44_100;

/// Una carpeta propia para cada test, con los WAV que necesite.
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cicada-samples-{name}"));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Escribe un WAV: `silent` segundos de silencio y después `tone` segundos de
/// un tono de 220 Hz.
fn wav(path: &Path, channels: u16, silent: f64, tone: f64) {
    let spec = hound::WavSpec {
        channels,
        sample_rate: SR,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut out = hound::WavWriter::create(path, spec).unwrap();
    let total = ((silent + tone) * SR as f64) as usize;
    for i in 0..total {
        let t = i as f64 / SR as f64;
        let v = if t < silent {
            0.0
        } else {
            (t * 220.0 * std::f64::consts::TAU).sin() * 0.5
        };
        for _ in 0..channels {
            out.write_sample((v * i16::MAX as f64) as i16).unwrap();
        }
    }
    out.finalize().unwrap();
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

fn window(out: &[f32], from: f64, to: f64) -> &[f32] {
    let at = |s: f64| ((s * SR as f64) as usize * CHANNELS).min(out.len());
    &out[at(from)..at(to)]
}

fn render_in(dir: &Path, src: &str) -> Vec<f32> {
    render(&compile(src).unwrap(), SR, dir).unwrap()
}

#[test]
fn stereo_files_stay_stereo() {
    let dir = folder("canales");
    wav(&dir.join("mono.wav"), 1, 0.0, 0.5);
    wav(&dir.join("estereo.wav"), 2, 0.0, 0.5);
    let mono = decode::load(&dir.join("mono.wav"), SR).unwrap();
    let stereo = decode::load(&dir.join("estereo.wav"), SR).unwrap();
    assert!(mono.right.is_none());
    assert!(stereo.right.is_some());
    assert_eq!(stereo.len(), SR as usize / 2);
    // A otra frecuencia dura lo mismo en segundos.
    let resampled = decode::load(&dir.join("mono.wav"), 48_000).unwrap();
    assert!((resampled.seconds() - 0.5).abs() < 0.001);
}

#[test]
fn a_slice_plays_only_its_part() {
    // Medio segundo de silencio y medio de tono: el trozo 0 es mudo y el 1 suena.
    let dir = folder("trozos");
    wav(&dir.join("mitad.wav"), 1, 0.5, 0.5);
    let piece = |pattern: &str| {
        format!("bpm 120\nlength 1\nvoz = sample \"mitad.wav\" trozos 2\nvoz {pattern}\n")
    };
    let first = render_in(&dir, &piece("0..."));
    let second = render_in(&dir, &piece("1..."));
    assert!(rms(window(&first, 0.0, 0.5)) < 1e-4);
    assert!(rms(window(&second, 0.05, 0.45)) > 0.05);
}

#[test]
fn bpm_fits_the_sample_to_the_piece() {
    // Dos segundos de tono grabados a 60 bpm, en una pieza a 120: suenan el
    // doble de rápido y se acaban en un segundo.
    let dir = folder("tempo");
    wav(&dir.join("tono.wav"), 1, 0.0, 2.0);
    let src =
        |extra: &str| format!("bpm 120\nlength 1\nvoz = sample \"tono.wav\"{extra}\nvoz x...\n");
    let fitted = render_in(&dir, &src(" bpm 60"));
    let plain = render_in(&dir, &src(""));
    assert!(rms(window(&fitted, 0.1, 0.9)) > 0.05);
    assert!(rms(window(&fitted, 1.1, 1.9)) < 1e-3);
    assert!(rms(window(&plain, 1.1, 1.9)) > 0.05);
}

#[test]
fn a_new_hit_cuts_the_previous_one() {
    // Un sample largo tocado cuatro veces no se amontona: cada golpe corta
    // al anterior, así que suena igual de fuerte que tocado una vez.
    let dir = folder("corte");
    wav(&dir.join("largo.wav"), 1, 0.0, 4.0);
    let once = render_in(
        &dir,
        "bpm 120\nlength 1\nvoz = sample \"largo.wav\"\nvoz x...\n",
    );
    let four = render_in(
        &dir,
        "bpm 120\nlength 1\nvoz = sample \"largo.wav\"\nvoz xxxx\n",
    );
    let (a, b) = (rms(window(&once, 1.6, 1.9)), rms(window(&four, 1.6, 1.9)));
    assert!((a - b).abs() < 0.2 * a, "una vez {a}, cuatro veces {b}");
}

#[test]
fn missing_and_late_samples_are_reported() {
    let dir = folder("avisos");
    wav(&dir.join("corto.wav"), 1, 0.0, 1.0);
    let messages = |src: &str| -> Vec<String> {
        check_samples(&compile(src).unwrap(), &dir)
            .into_iter()
            .map(|d| d.message)
            .collect()
    };
    assert_eq!(
        messages("voz = sample \"no.mp3\"\nvoz x\n"),
        ["no existe el sample `no.mp3`"]
    );
    assert_eq!(
        messages("voz = sample \"corto.wav\" desde 5\nvoz x\n"),
        ["`corto.wav` dura 0:01.0, y el tramo empieza en el segundo 5"]
    );
    assert!(messages("voz = sample \"corto.wav\" desde 0.5\nvoz x\n").is_empty());
}

#[test]
fn slices_played_in_order_sound_like_the_whole_fragment() {
    // Un tono troceado en cuatro y tocado compás a compás con `< >` debe
    // sonar igual que entero: los trozos se funden sin un bache entre ellos.
    let dir = folder("seguido");
    wav(&dir.join("tono.wav"), 1, 0.0, 10.0);
    let piece = |pattern: &str, slices: u32| {
        let src = format!(
            "bpm 120\nlength 4\nt = sample \"tono.wav\" desde 1 hasta 9 ciclos 4 trozos {slices}\nt {pattern}\n"
        );
        render(&compile(&src).unwrap(), SR, &dir).unwrap()
    };
    let whole = piece("<x ~ ~ ~>", 1);
    let sliced = piece("<0 1 2 3>", 4);
    let left = |x: &[f32]| x.iter().step_by(CHANNELS).copied().collect::<Vec<_>>();
    let (a, b) = (left(&whole), left(&sliced));
    // Lo que importa son los cambios de trozo: 2, 4 y 6 segundos.
    for boundary in [2.0, 4.0, 6.0] {
        let at = (boundary * SR as f64) as usize;
        let worst = (at - 400..at + 400)
            .map(|i| (a[i] - b[i]).abs())
            .fold(0.0f32, f32::max);
        assert!(worst < 0.01, "bache en el segundo {boundary}: {worst}");
    }
}
