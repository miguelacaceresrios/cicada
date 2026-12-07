//! Lectura de archivos de audio: WAV, MP3, FLAC, OGG y M4A, con symphonia.
//!
//! Un tema entero son decenas de megas ya decodificado, y Studio vuelve a
//! renderizar con cada cambio que se oye: decodificarlo cada vez se notaría
//! al escribir. Por eso lo leído se guarda en memoria mientras el archivo no
//! cambie.

use std::collections::VecDeque;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{CODEC_TYPE_NULL, CodecParameters, DecoderOptions};
use symphonia::core::errors::Error;
use symphonia::core::formats::{FormatOptions, FormatReader};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

/// Las extensiones que se saben leer, para los diálogos de abrir.
pub const EXTENSIONS: &[&str] = &["wav", "mp3", "flac", "ogg", "m4a", "aac"];

/// Un archivo ya decodificado, a la frecuencia de la salida.
pub struct Audio {
    pub left: Vec<f32>,
    /// `None` si el archivo es mono.
    pub right: Option<Vec<f32>>,
    pub sample_rate: u32,
}

impl Audio {
    /// Duración en muestras por canal.
    pub fn len(&self) -> usize {
        self.left.len()
    }

    pub fn is_empty(&self) -> bool {
        self.left.is_empty()
    }

    pub fn seconds(&self) -> f64 {
        self.len() as f64 / self.sample_rate as f64
    }
}

/// Qué archivo, en qué versión y a qué frecuencia.
type Key = (PathBuf, Option<SystemTime>, u64, u32);

/// Los últimos archivos leídos. Pocos: cada tema ocupa lo suyo.
static CACHE: Mutex<VecDeque<(Key, Arc<Audio>)>> = Mutex::new(VecDeque::new());
const CACHE_SIZE: usize = 8;

/// Lee `path` y lo deja a `sample_rate`. Si ya se leyó y no ha cambiado,
/// devuelve lo mismo sin volver a decodificar.
pub fn load(path: &Path, sample_rate: u32) -> Result<Arc<Audio>, String> {
    let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
    let key = (
        path.to_path_buf(),
        meta.modified().ok(),
        meta.len(),
        sample_rate,
    );
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, audio)) = cache.iter().find(|(k, _)| *k == key) {
        return Ok(audio.clone());
    }
    // Se suelta el candado mientras se decodifica: otro hilo puede estar
    // leyendo otro archivo.
    drop(cache);
    let audio = Arc::new(decode(path, sample_rate)?);
    cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    cache.retain(|(k, _)| k.0 != key.0 || k.3 != key.3);
    cache.push_back((key, audio.clone()));
    while cache.len() > CACHE_SIZE {
        cache.pop_front();
    }
    Ok(audio)
}

/// Comprueba que el archivo se puede leer, sin decodificarlo entero.
/// Devuelve su duración en segundos si el formato la dice.
pub fn probe(path: &Path) -> Result<Option<f64>, String> {
    let (format, params) = open(path)?;
    drop(format);
    symphonia::default::get_codecs()
        .make(&params, &DecoderOptions::default())
        .map_err(describe)?;
    Ok(match (params.n_frames, params.sample_rate) {
        (Some(frames), Some(rate)) => Some(frames as f64 / rate as f64),
        _ => None,
    })
}

fn open(path: &Path) -> Result<(Box<dyn FormatReader>, CodecParameters), String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let stream = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            stream,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(describe)?;
    let format = probed.format;
    let params = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .map(|t| t.codec_params.clone())
        .ok_or("no tiene ninguna pista de audio")?;
    Ok((format, params))
}

fn decode(path: &Path, sample_rate: u32) -> Result<Audio, String> {
    let (mut format, params) = open(path)?;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .map(|t| t.id)
        .ok_or("no tiene ninguna pista de audio")?;
    let mut decoder = symphonia::default::get_codecs()
        .make(&params, &DecoderOptions::default())
        .map_err(describe)?;
    let mut left = Vec::new();
    let mut right = Vec::new();
    let mut stereo = false;
    let mut rate = params.sample_rate.unwrap_or(sample_rate);
    let mut buffer: Option<SampleBuffer<f32>> = None;
    loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            // Así acaban los archivos: no es un error.
            Err(Error::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(Error::ResetRequired) => break,
            Err(e) => return Err(describe(e)),
        };
        if packet.track_id() != track {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(d) => d,
            // Un paquete roto en medio de un MP3 se salta, como hace
            // cualquier reproductor.
            Err(Error::DecodeError(_)) => continue,
            Err(e) => return Err(describe(e)),
        };
        let spec = *decoded.spec();
        rate = spec.rate;
        let channels = spec.channels.count();
        stereo = channels > 1;
        let buf = match &mut buffer {
            Some(b) if b.capacity() >= decoded.capacity() * channels => b,
            _ => buffer.insert(SampleBuffer::new(decoded.capacity() as u64, spec)),
        };
        buf.copy_interleaved_ref(decoded);
        // Más de dos canales: se quedan los dos primeros.
        for frame in buf.samples().chunks(channels) {
            left.push(frame[0]);
            if stereo {
                right.push(frame[1]);
            }
        }
    }
    if left.is_empty() {
        return Err("no tiene sonido".into());
    }
    let ratio = rate as f64 / sample_rate as f64;
    Ok(Audio {
        left: resample(&left, ratio),
        right: stereo.then(|| resample(&right, ratio)),
        sample_rate,
    })
}

fn describe(e: Error) -> String {
    match e {
        Error::Unsupported(_) => "es un formato que CICADA no sabe leer".into(),
        Error::IoError(e) => e.to_string(),
        other => other.to_string(),
    }
}

/// Remuestreo lineal.
pub(crate) fn resample(x: &[f32], ratio: f64) -> Vec<f32> {
    if ratio == 1.0 || x.is_empty() {
        return x.to_vec();
    }
    let len = (x.len() as f64 / ratio) as usize;
    (0..len)
        .map(|i| {
            let p = i as f64 * ratio;
            let j = p as usize;
            let frac = (p - j as f64) as f32;
            let a = x[j];
            let b = x.get(j + 1).copied().unwrap_or(a);
            a + (b - a) * frac
        })
        .collect()
}
