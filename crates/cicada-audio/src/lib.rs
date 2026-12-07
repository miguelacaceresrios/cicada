//! Audio de CICADA: eventos de la IR → muestras.

pub mod decode;
mod engine;
mod fx;
#[cfg(feature = "realtime")]
pub mod player;
mod voice;

use std::fmt;
use std::path::Path;

pub use engine::{Engine, LEVEL_RATE, Levels, render, render_measured};

/// Comprueba que los samples de la pieza existen y se pueden leer.
///
/// El núcleo no toca el disco a propósito, así que esto vive aquí. Sin ello
/// `check` daba el visto bueno y luego `render` fallaba, que es la peor
/// combinación posible.
pub fn check_samples(
    program: &cicada_core::Program,
    base_dir: &Path,
) -> Vec<cicada_core::Diagnostic> {
    program
        .tracks
        .iter()
        .filter_map(|track| {
            let cicada_core::Sound::Sample(sample) = &track.sound else {
                return None;
            };
            let path = &sample.path;
            let full = base_dir.join(path);
            let diag = if !full.exists() {
                cicada_core::Diagnostic::new(track.pos, format!("no existe el sample `{path}`"))
                    .with_help(format!(
                        "la ruta es relativa al archivo que declara el sample: se buscó en {}",
                        full.display()
                    ))
            } else {
                match decode::probe(&full) {
                    Err(e) => cicada_core::Diagnostic::new(
                        track.pos,
                        format!("no se puede leer `{path}`: {e}"),
                    )
                    .with_help("CICADA lee wav, mp3, flac, ogg y m4a"),
                    // Un tramo que empieza después del final no sonaría nunca.
                    Ok(Some(seconds)) if sample.from >= seconds => cicada_core::Diagnostic::new(
                        track.pos,
                        format!(
                            "`{path}` dura {}, y el tramo empieza en el segundo {}",
                            minutes(seconds),
                            sample.from
                        ),
                    )
                    .with_help("baja `desde`"),
                    Ok(_) => return None,
                }
            };
            Some(match &track.file {
                Some(file) => diag.in_file(file),
                None => diag,
            })
        })
        .collect()
}
/// `192.5` → `3:12.5`.
fn minutes(seconds: f64) -> String {
    format!("{}:{:04.1}", (seconds / 60.0) as u64, seconds % 60.0)
}

pub use fx::CHANNELS;

#[derive(Debug)]
pub struct AudioError(pub String);

impl fmt::Display for AudioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for AudioError {}

/// Escribe un WAV estéreo de 16 bits. `samples` viene intercalado:
/// izquierda, derecha, izquierda...
///
/// El redondeo usa ruido de dispersión triangular, que reparte el error de
/// cuantización en vez de dejarlo correlacionado con la señal; sin él, las
/// colas largas de la reverb se apagan con un zumbido áspero.
pub fn write_wav(path: &Path, samples: &[f32], sample_rate: u32) -> Result<(), AudioError> {
    let fail = |e: hound::Error| AudioError(format!("no se pudo escribir {}: {e}", path.display()));
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(path, spec).map_err(fail)?;
    let mut noise: u32 = 0x1234_5678;
    let mut rand = || {
        noise ^= noise << 13;
        noise ^= noise >> 17;
        noise ^= noise << 5;
        noise as f32 / u32::MAX as f32 - 0.5
    };
    for &s in samples {
        let dither = rand() + rand();
        let v = (s.clamp(-1.0, 1.0) * i16::MAX as f32 + dither).round();
        writer
            .write_sample(v.clamp(i16::MIN as f32, i16::MAX as f32) as i16)
            .map_err(fail)?;
    }
    writer.finalize().map_err(fail)
}
