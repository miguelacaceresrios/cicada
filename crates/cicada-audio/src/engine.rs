use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use cicada_core::note::midi_to_hz;
use cicada_core::{Effect, EventKind, Program, Rational, Sample, Sound, Wave, rng};

use crate::AudioError;
use crate::decode::{self, Audio};
use crate::fx::{
    self, CHANNELS, Chop, Chorus, Crusher, Delay, Duck, Frame, Limiter, Phaser, Reverb, Svf,
    SvfCoeffs,
};
use crate::voice::{Kind, Synth, SynthSpec, Voice, style_drive};

/// Cuánto se empuja la mezcla contra el limitador. El hardcore vive alto, y
/// el limitador con escucha previa aguanta ese empuje sin chasquear.
const DRIVE: f32 = 1.25;
/// Tiempo del delay en ciclos. Tres dieciseisavos caen a contratiempo del
/// pulso, que es lo que hace que el eco empuje en vez de emborronar.
const DELAY_CYCLES: f64 = 3.0 / 16.0;
const DELAY_FEEDBACK: f32 = 0.38;
/// Nivel de la reverb en el master. La suma de peines de Freeverb sale muy
/// baja, así que sin esto `reverb 1` casi no se oía.
const REVERB_LEVEL: f32 = 1.6;

/// Los efectos de una pista, ya resueltos a coeficientes, en el orden en que
/// se escribieron.
struct Bus {
    stages: Vec<Stage>,
    /// Su delay y su reverb, con cuánto se les manda. Cada pista tiene los
    /// suyos: así una puede tener un eco largo y otra una sala pequeña.
    delay: Option<(f32, Delay)>,
    reverb: Option<(f32, Reverb)>,
    /// Si sus golpes hacen bombear a las pistas con `pump`.
    kick: bool,
    /// Suma de las voces de la pista en esta muestra.
    sum: Frame,
    /// Una pista sin efectos va directa al master.
    plain: bool,
}

/// Un paso de la cadena de una pista.
enum Stage {
    Lpf(SvfCoeffs, [Svf; CHANNELS]),
    Hpf(SvfCoeffs, [Svf; CHANNELS]),
    Crush(f32, Crusher),
    Pump(f32),
    Fold(f32),
    Chorus(f32, Box<Chorus>),
    Phaser(f32, Box<Phaser>),
    Chop(f32, Chop),
    Width(f32),
}

impl Bus {
    fn new(track: &cicada_core::Track, own_filter: bool, spc: f64, beats: u32, sr: f32) -> Bus {
        let fx = &track.fx;
        let q = fx::q_of(fx.res);
        let stages = fx
            .order
            .iter()
            .filter_map(|effect| {
                Some(match effect {
                    // Con filtro propio en cada nota, el `lpf` ya está ahí.
                    Effect::Lpf if own_filter => return None,
                    Effect::Lpf => Stage::Lpf(SvfCoeffs::new(fx.lpf?, q, sr), Default::default()),
                    Effect::Hpf => Stage::Hpf(SvfCoeffs::new(fx.hpf?, q, sr), Default::default()),
                    Effect::Crush => Stage::Crush(fx.crush, Crusher::default()),
                    Effect::Pump => Stage::Pump(fx.pump),
                    Effect::Fold => Stage::Fold(fx.fold),
                    Effect::Chorus => Stage::Chorus(fx.chorus, Box::new(Chorus::new(sr))),
                    Effect::Phaser => Stage::Phaser(fx.phaser, Box::new(Phaser::new(sr))),
                    Effect::Chop => Stage::Chop(fx.chop, Chop::default()),
                    Effect::Width => Stage::Width(fx.width.unwrap_or(1.0)),
                })
            })
            .collect();
        let beat = spc / beats.max(1) as f64;
        // Un tempo muy lento daría un delay de minutos y un búfer enorme.
        let delay_seconds = fx
            .tiempo
            .map_or(DELAY_CYCLES * spc, |t| t as f64 * beat)
            .min(4.0) as f32;
        Bus {
            stages,
            delay: (fx.delay > 0.0).then(|| {
                (
                    fx.delay,
                    Delay::new(delay_seconds, fx.feedback.unwrap_or(DELAY_FEEDBACK), sr),
                )
            }),
            reverb: (fx.reverb > 0.0).then(|| {
                (
                    fx.reverb,
                    Reverb::with_size(sr, fx.sala.unwrap_or(fx::DEFAULT_ROOM)),
                )
            }),
            kick: is_kick(track),
            sum: [0.0; CHANNELS],
            plain: fx.is_none(),
        }
    }
}

/// Convierte eventos en muestras estéreo. Procesa bloques de cualquier tamaño
/// y no sabe si escribe a un archivo o a la tarjeta de sonido: `render` y
/// `play` comparten exactamente este código.
///
/// ```text
/// voces --pan--> bus de pista --lpf/hpf--> master --> limitador
///                             \--envíos--> delay + reverb --^
/// ```
pub struct Engine {
    /// Voces pendientes, ordenadas por la muestra en la que empiezan.
    scheduled: Vec<(u64, usize, Voice)>,
    next: usize,
    /// Voces sonando, cada una con el índice de su pista.
    active: Vec<(usize, Voice)>,
    buses: Vec<Bus>,
    duck: Duck,
    /// Lo que dura una semicorchea, en muestras: el paso de `chop`.
    sixteenth: f32,
    limiter: Limiter,
    /// Nivel de salida, después del limitador. Aplicarlo antes no serviría:
    /// el limitador recupera lo que se le quite y el archivo sale al mismo
    /// nivel, solo que menos apretado.
    master: f32,
    pos: u64,
    end: u64,
    sample_rate: u32,
    /// Lo que suena cada pista, si alguien lo quiere medir.
    meter: Option<Meter>,
}

/// Cuántas medidas de nivel se toman por segundo.
pub const LEVEL_RATE: f64 = 50.0;

/// El nivel de cada pista a lo largo de la pieza: el pico de lo que manda al
/// master (con sus ecos y su reverb) en cada ventana de `1 / LEVEL_RATE`
/// segundos, medido contra el limitador: 1 es donde empieza a apretar.
#[derive(Clone, Debug, Default)]
pub struct Levels {
    pub tracks: Vec<Vec<f32>>,
}

impl Levels {
    /// El pico de la pista `track` en las ventanas que acaban en `seconds`
    /// (unos 60 ms): lo bastante estable para leerlo, lo bastante rápido
    /// para ver cada golpe.
    pub fn at(&self, track: usize, seconds: f64) -> f32 {
        let Some(levels) = self.tracks.get(track) else {
            return 0.0;
        };
        let end = ((seconds.max(0.0) * LEVEL_RATE) as usize + 1).min(levels.len());
        levels[end.saturating_sub(3)..end]
            .iter()
            .fold(0.0, |a, &b| a.max(b))
    }
}

struct Meter {
    window: u64,
    peaks: Vec<f32>,
    levels: Levels,
}

impl Engine {
    /// `base_dir` es la carpeta del `.cicada`: las rutas de los samples son relativas a ella.
    pub fn new(program: &Program, sample_rate: u32, base_dir: &Path) -> Result<Self, AudioError> {
        let sr = sample_rate as f32;
        let samples_per_cycle = program.seconds_per_cycle() * sample_rate as f64;

        let mut samples = HashMap::new();
        for (i, track) in program.tracks.iter().enumerate() {
            if let Sound::Sample(sample) = &track.sound {
                let path = base_dir.join(&sample.path);
                let audio = decode::load(&path, sample_rate).map_err(|e| {
                    AudioError(format!("no se pudo leer el sample {}: {e}", path.display()))
                })?;
                samples.insert(i, (sample, audio));
            }
        }

        let spc = program.seconds_per_cycle();
        let buses = program
            .tracks
            .iter()
            .map(|t| Bus::new(t, own_filter(t), spc, program.beats, sr))
            .collect();

        let mut events = program.query(Rational::ZERO, Rational::int(program.length()));
        events.sort_by_key(|e| e.start);
        // La última nota de cada pista, para que `glide` sepa de dónde viene.
        let mut last_note: HashMap<usize, f32> = HashMap::new();
        let scheduled = events
            .into_iter()
            .map(|ev| {
                let at = (ev.start.to_f64() * samples_per_cycle).round() as u64;
                let track = &program.tracks[ev.track];
                let kind = match (&track.sound, ev.kind) {
                    (Sound::Kick, _) => Kind::kick(&track.tone, sr),
                    (Sound::Snare, _) => Kind::snare(&track.tone, sr),
                    (Sound::Hat, _) => Kind::hat(&track.tone, sr),
                    (Sound::Synth(wave), EventKind::Note { midi }) => {
                        let seconds = (ev.duration.to_f64() * spc) as f32;
                        let freq = midi_to_hz(midi);
                        let from = last_note.insert(ev.track, freq);
                        let spec = SynthSpec {
                            wave: *wave,
                            tone: &track.tone,
                            fx: &track.fx,
                            freq,
                            from: from.filter(|_| track.tone.glide > 0.0),
                            seconds,
                        };
                        Kind::synth(Synth::new(spec, sr))
                    }
                    (Sound::Synth(_), EventKind::Hit | EventKind::Slice { .. }) => {
                        unreachable!("el análisis semántico impide golpes en un synth")
                    }
                    (Sound::Sample(_), kind) => {
                        let (sample, audio) = &samples[&ev.track];
                        sample_voice(sample, audio, kind, program.bpm, spc, sr)
                    }
                };
                // La semilla sale de la posición musical, no de la muestra:
                // así el ruido del snare y del hat suena igual a 44,1 kHz que
                // a la frecuencia de la tarjeta, y la vista previa de Studio
                // coincide con lo que se exporta.
                let noise_seed = rng::hash(&[
                    program.seed,
                    ev.start.num() as u64,
                    ev.start.den() as u64,
                    ev.track as u64,
                ]);
                let dist = (ev.dist + style_drive(&track.sound, &track.tone)).min(1.0);
                let voice = Voice::new(kind, ev.velocity * ev.gain, ev.pan, dist, sr, noise_seed);
                (at, ev.track, voice)
            })
            .collect();

        Ok(Engine {
            scheduled,
            next: 0,
            active: Vec::with_capacity(256),
            buses,
            sixteenth: (spc / program.beats.max(1) as f64 / 4.0 * sample_rate as f64) as f32,
            duck: Duck::new(
                (program.seconds_per_cycle() / program.beats.max(1) as f64) as f32,
                sr,
            ),
            limiter: Limiter::new(sr),
            master: program.master,
            pos: 0,
            end: (program.length() as f64 * samples_per_cycle).round() as u64,
            sample_rate,
            meter: None,
        })
    }

    /// Empieza a medir cuánto suena cada pista; se recoge con
    /// [`Engine::take_levels`].
    pub fn measure(&mut self) {
        let tracks = self.buses.len();
        self.meter = Some(Meter {
            window: ((self.sample_rate as f64 / LEVEL_RATE).round() as u64).max(1),
            peaks: vec![0.0; tracks],
            levels: Levels {
                tracks: vec![Vec::new(); tracks],
            },
        });
    }

    pub fn take_levels(&mut self) -> Levels {
        self.meter.take().map(|m| m.levels).unwrap_or_default()
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Retraso que añade el limitador, en muestras por canal.
    pub fn latency(&self) -> usize {
        self.limiter.latency()
    }

    /// Terminó la pieza y se apagó la última voz.
    pub fn is_finished(&self) -> bool {
        self.pos >= self.end && self.next == self.scheduled.len() && self.active.is_empty()
    }

    /// Rellena `out` con muestras estéreo intercaladas: izquierda, derecha,
    /// izquierda... Su longitud debe ser par.
    pub fn process(&mut self, out: &mut [f32]) {
        // Un bloque impar dejaría un frame a medias: se ignora esa muestra
        // suelta en vez de entrar en pánico dentro del hilo de audio.
        for frame in out.as_chunks_mut::<CHANNELS>().0 {
            while let Some((at, track, voice)) = self.scheduled.get(self.next) {
                if *at > self.pos {
                    break;
                }
                // Un sample corta al anterior de su pista, como en un sampler:
                // trocear un tema no debe amontonar voces.
                if self.buses[*track].kick {
                    self.duck.hit();
                }
                if voice.is_sample() {
                    for (_, playing) in self.active.iter_mut().filter(|(t, _)| t == track) {
                        playing.choke();
                    }
                }
                self.active.push((*track, voice.clone()));
                self.next += 1;
            }

            for bus in &mut self.buses {
                bus.sum = [0.0; CHANNELS];
            }
            for (track, voice) in &mut self.active {
                let bus = &mut self.buses[*track];
                bus.sum = fx::mix(bus.sum, voice.next_frame(), 1.0);
            }

            let duck = self.duck.next();
            let sr = self.sample_rate as f32;
            let mut mixed = [0.0; CHANNELS];
            for (k, bus) in self.buses.iter_mut().enumerate() {
                let before = mixed;
                bus.mix_into(&mut mixed, duck, self.pos, self.sixteenth, sr);
                if let Some(meter) = &mut self.meter {
                    let peak = (mixed[0] - before[0])
                        .abs()
                        .max((mixed[1] - before[1]).abs());
                    meter.peaks[k] = meter.peaks[k].max(peak * DRIVE);
                }
            }
            if let Some(meter) = &mut self.meter
                && (self.pos + 1).is_multiple_of(meter.window)
            {
                for (levels, peak) in meter.levels.tracks.iter_mut().zip(&mut meter.peaks) {
                    levels.push(std::mem::take(peak));
                }
            }

            let limited = self.limiter.run([mixed[0] * DRIVE, mixed[1] * DRIVE]);
            *frame = [limited[0] * self.master, limited[1] * self.master];
            self.pos += 1;
        }
        self.active.retain(|(_, v)| !v.is_done());
    }
}

impl Bus {
    /// Pasa la suma de la pista por su cadena y la añade a `mixed`, con sus
    /// ecos y su reverb.
    fn mix_into(&mut self, mixed: &mut Frame, duck: f32, pos: u64, sixteenth: f32, sr: f32) {
        if self.plain {
            *mixed = fx::mix(*mixed, self.sum, 1.0);
            return;
        }
        let mut sum = self.sum;
        for stage in &mut self.stages {
            sum = match stage {
                Stage::Lpf(c, f) => std::array::from_fn(|ch| f[ch].low(sum[ch], *c)),
                Stage::Hpf(c, f) => std::array::from_fn(|ch| f[ch].high(sum[ch], *c)),
                Stage::Crush(amount, crusher) => crusher.run(sum, *amount),
                Stage::Pump(amount) => {
                    let gain = 1.0 - *amount * duck;
                    sum.map(|s| s * gain)
                }
                Stage::Fold(amount) => fx::fold(sum, *amount),
                Stage::Chorus(amount, chorus) => chorus.run(sum, *amount),
                Stage::Phaser(amount, phaser) => phaser.run(sum, *amount),
                Stage::Chop(amount, chop) => chop.run(sum, *amount, pos, sixteenth, sr),
                Stage::Width(amount) => fx::width(sum, *amount),
            };
        }
        *mixed = fx::mix(*mixed, sum, 1.0);
        if let Some((amount, delay)) = &mut self.delay {
            *mixed = fx::mix(*mixed, delay.run(sum.map(|s| s * *amount)), 1.0);
        }
        if let Some((amount, reverb)) = &mut self.reverb {
            *mixed = fx::mix(*mixed, reverb.run(sum.map(|s| s * *amount)), REVERB_LEVEL);
        }
    }
}

/// Renderiza la pieza completa, incluida la cola de las últimas voces.
pub fn render(
    program: &Program,
    sample_rate: u32,
    base_dir: &Path,
) -> Result<Vec<f32>, AudioError> {
    render_inner(program, sample_rate, base_dir, false).map(|(audio, _)| audio)
}

/// Como [`render`], y además cuánto suena cada pista a lo largo de la pieza:
/// para los medidores de Studio.
pub fn render_measured(
    program: &Program,
    sample_rate: u32,
    base_dir: &Path,
) -> Result<(Vec<f32>, Levels), AudioError> {
    render_inner(program, sample_rate, base_dir, true)
}

fn render_inner(
    program: &Program,
    sample_rate: u32,
    base_dir: &Path,
    measure: bool,
) -> Result<(Vec<f32>, Levels), AudioError> {
    let mut engine = Engine::new(program, sample_rate, base_dir)?;
    if measure {
        engine.measure();
    }
    let mut out = Vec::with_capacity(
        ((program.duration_seconds() + 3.0) * sample_rate as f64) as usize * CHANNELS,
    );
    let mut block = [0.0; 512 * CHANNELS];
    while !engine.is_finished() {
        engine.process(&mut block);
        out.extend_from_slice(&block);
    }
    // Cola: las repeticiones del delay y la reverb siguen sonando cuando la
    // última voz ya se apagó.
    let latency = engine.latency() * CHANNELS;
    let mut silence = vec![0.0; 3 * sample_rate as usize * CHANNELS + latency];
    engine.process(&mut silence);
    out.extend_from_slice(&silence);

    // El limitador escucha por delante, así que su salida va retrasada. Al
    // arrancar con la línea de retardo en silencio, descartar esas primeras
    // muestras devuelve el audio a su sitio: cada evento vuelve a caer en su
    // muestra exacta y el vídeo sigue cuadrando al frame.
    out.drain(..latency.min(out.len()));

    // La pieza dura al menos lo que declara `length`; lo que se recorta es
    // solo el silencio posterior a la cola.
    let declared = (program.duration_seconds() * sample_rate as f64) as usize * CHANNELS;
    let min_len = declared.min(out.len());
    trim_silence(&mut out, min_len);
    Ok((out, engine.take_levels()))
}

/// Las notas de esta pista llevan su propio filtro, que se abre con cada una:
/// el acid, o un sinte con `env` y `lpf`.
fn own_filter(track: &cicada_core::Track) -> bool {
    match track.sound {
        Sound::Synth(Wave::Acid) => true,
        Sound::Synth(_) => track.tone.env > 0.0 && track.fx.lpf.is_some(),
        _ => false,
    }
}

/// Los golpes de esta pista hacen bombear a las que llevan `pump`: el kick
/// integrado y los samples que se llaman como un kick.
fn is_kick(track: &cicada_core::Track) -> bool {
    match &track.sound {
        // El donk suena a contratiempo: si bombeara, el bajo se agacharía
        // donde no toca.
        Sound::Kick => track.tone.style != Some(cicada_core::Style::Donk),
        Sound::Sample(_) => {
            let name = track.name.to_lowercase();
            name.contains("kick") || name.contains("bd")
        }
        _ => false,
    }
}

/// La voz de un golpe de sample: el tramo entero, uno de sus trozos o el
/// tramo a la altura de una nota (`C4` es la original).
fn sample_voice(
    sample: &Sample,
    audio: &Arc<Audio>,
    kind: EventKind,
    bpm: f64,
    spc: f64,
    sr: f32,
) -> Kind {
    let sr = sr as f64;
    let from = sample.from * sr;
    let to = sample
        .to
        .map_or(audio.len() as f64, |to| to * sr)
        .min(audio.len() as f64);
    let mut rate = sample.rate_in(bpm, (to - from) / sr, spc);
    let (start, end) = match kind {
        EventKind::Slice { index } => {
            let width = (to - from) / sample.slices as f64;
            (
                from + width * index as f64,
                from + width * (index as f64 + 1.0),
            )
        }
        EventKind::Note { midi } => {
            rate *= 2f64.powf((midi as f64 - 60.0) / 12.0);
            (from, to)
        }
        EventKind::Hit => (from, to),
    };
    Kind::sample(audio.clone(), start, end, rate)
}

/// Recorta el silencio del final, para que la cola dure lo que suena y no un
/// tiempo fijo. Nunca baja de `min_len`.
fn trim_silence(out: &mut Vec<f32>, min_len: usize) {
    // Por debajo de un bit de 16 bits no queda nada audible en el WAV.
    const FLOOR: f32 = 1.0 / 32_768.0;
    let last = out
        .iter()
        .rposition(|v| v.abs() > FLOOR)
        .map_or(0, |i| i + 1);
    let keep = last.max(min_len).next_multiple_of(CHANNELS).min(out.len());
    out.truncate(keep);
}
