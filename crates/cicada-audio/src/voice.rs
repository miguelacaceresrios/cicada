//! Voces: cada evento se convierte en una voz que genera muestras hasta
//! apagarse. Todo es DSP propio en `f32`, sin depender del backend.

use std::f32::consts::TAU;
use std::sync::Arc;

use cicada_core::{Fx, Sound, Style, Tone, Wave};

use crate::decode::Audio;
use crate::fx::{self, Frame, Svf, SvfCoeffs};

/// Por debajo de esto una señal de audio es inaudible, pero seguir
/// multiplicándola lleva al rango subnormal, donde la CPU se arrastra.
pub(crate) const DENORMAL: f32 = 1e-20;

/// Caída exponencial calculada por multiplicación.
///
/// La forma directa, `exp(-t / tau)`, cuesta una función transcendental por
/// muestra, y el kick usa cinco envolventes a la vez. Multiplicar por una
/// constante da el mismo valor y cuesta una operación.
#[derive(Clone, Copy)]
pub(crate) struct Decay {
    value: f32,
    coeff: f32,
}

impl Decay {
    pub(crate) fn new(tau: f32, sr: f32) -> Decay {
        Decay {
            value: 1.0,
            coeff: (-1.0 / (tau.max(1e-5) * sr)).exp(),
        }
    }

    /// La constante de tiempo, en segundos.
    fn seconds(&self, sr: f32) -> f32 {
        -1.0 / (self.coeff.ln() * sr)
    }

    /// Vuelve a empezar desde arriba.
    fn restart(&mut self) {
        self.value = 1.0;
    }

    /// El valor de esta muestra; avanza a la siguiente.
    fn next(&mut self) -> f32 {
        let v = self.value;
        self.value *= self.coeff;
        // Una caída de 1 ms llega a números subnormales en centésimas de
        // segundo, y en x86 operar con ellos cuesta decenas de ciclos. Por
        // debajo de este umbral ya no se oye nada, así que se corta en seco.
        if self.value < DENORMAL {
            self.value = 0.0;
        }
        v
    }
}

#[derive(Clone)]
pub enum Kind {
    /// Dos barridos de pitch, chasquido de ataque y cuerpo: el kick. Cada
    /// estilo es otra receta de los mismos ingredientes.
    Kick {
        phase: f32,
        /// El grave al que llega, en Hz.
        base: f32,
        slow_amount: f32,
        fast_amount: f32,
        click_amount: f32,
        pitch_slow: Decay,
        pitch_fast: Decay,
        click: Decay,
        body: Decay,
        attack: Decay,
    },
    Snare {
        phase: f32,
        /// El tono del parche, en Hz; 0 si no tiene (el clap).
        tone_hz: f32,
        tone_amount: f32,
        hp: OnePole,
        tone: Decay,
        noise: Decay,
        /// El clap son varias palmadas seguidas: muestras hasta la siguiente
        /// y cuántas quedan.
        burst_every: u32,
        bursts: u8,
        /// La cola que queda tras la última palmada.
        tail: Option<Decay>,
    },
    Hat {
        hp: OnePole,
        env: Decay,
    },
    Synth(Box<Synth>),
    /// Un tramo de un archivo, leído a `rate` muestras por muestra.
    Sample {
        audio: Arc<Audio>,
        /// Por dónde va, en muestras del archivo.
        pos: f64,
        end: f64,
        rate: f64,
        /// Los bordes que no son los del archivo llevan un fundido corto:
        /// cortar una onda a medias chasquea.
        fade_in: bool,
        fade_out: bool,
        /// Muestras que le quedan al fundido de salida si otro golpe de la
        /// misma pista la ha cortado.
        choke: Option<u32>,
    },
}

/// Lo que dura el fundido en los bordes de un trozo y al cortarlo.
const EDGE_SECONDS: f32 = 0.004;

/// Una caída que se queda en el 1 % tarda unas 4,6 constantes de tiempo: así
/// `decay 0.3` quiere decir que a los 0,3 s ya no se oye.
const TO_SILENCE: f32 = 4.6;

/// La receta de un kick.
struct KickShape {
    base: f32,
    slow: (f32, f32),
    fast: (f32, f32),
    click: (f32, f32),
    body: f32,
    /// Saturación propia del estilo, de 0 a 1: el hardstyle viene sucio.
    drive: f32,
}

fn kick_shape(style: Option<Style>) -> KickShape {
    match style {
        // Largo y afinado: el cuerpo baja despacio y la cola canta.
        Some(Style::Hardstyle) => KickShape {
            base: 50.0,
            slow: (160.0, 0.045),
            fast: (500.0, 0.006),
            click: (0.4, 0.0015),
            body: 0.45,
            drive: 0.55,
        },
        // Corto, seco y con mucho golpe: a 200 bpm no hay sitio para colas.
        Some(Style::Frenchcore) => KickShape {
            base: 52.0,
            slow: (70.0, 0.03),
            fast: (900.0, 0.007),
            click: (0.7, 0.0012),
            body: 0.07,
            drive: 0.6,
        },
        // El «donk» del hard bass: agudo, corto y con rebote.
        Some(Style::Donk) => KickShape {
            base: 150.0,
            slow: (200.0, 0.02),
            fast: (400.0, 0.004),
            click: (0.2, 0.001),
            body: 0.09,
            drive: 0.15,
        },
        // Redondo y limpio, para mezclar por debajo.
        Some(Style::Techno) => KickShape {
            base: 46.0,
            slow: (60.0, 0.05),
            fast: (300.0, 0.004),
            click: (0.3, 0.0012),
            body: 0.28,
            drive: 0.0,
        },
        _ => KickShape {
            base: 44.0,
            slow: (80.0, 0.085),
            fast: (620.0, 0.011),
            click: (0.55, 0.0018),
            body: 0.24,
            drive: 0.0,
        },
    }
}

/// Lo que un kick añade a `dist` por su estilo.
pub fn style_drive(sound: &Sound, tone: &Tone) -> f32 {
    match sound {
        Sound::Kick => kick_shape(tone.style).drive,
        _ => 0.0,
    }
}

impl Kind {
    pub fn kick(tone: &Tone, sr: f32) -> Kind {
        let shape = kick_shape(tone.style);
        let body = tone.decay.map_or(shape.body, |d| d / TO_SILENCE);
        Kind::Kick {
            phase: 0.0,
            base: tone.tune.unwrap_or(shape.base),
            slow_amount: shape.slow.0,
            fast_amount: shape.fast.0,
            click_amount: shape.click.0,
            pitch_slow: Decay::new(shape.slow.1, sr),
            pitch_fast: Decay::new(shape.fast.1, sr),
            click: Decay::new(shape.click.1, sr),
            body: Decay::new(body, sr),
            attack: Decay::new(0.001, sr),
        }
    }

    pub fn snare(tone: &Tone, sr: f32) -> Kind {
        let (tone_hz, tone_amount, tone_tau, noise_tau, hp, bursts) = match tone.style {
            // Varias palmadas cortas muy seguidas y luego una cola de sala.
            Some(Style::Clap) => (0.0, 0.0, 0.01, 0.0035, 900.0, 3),
            // Un golpe en el aro: agudo, corto y con poco ruido.
            Some(Style::Rim) => (520.0, 0.9, 0.012, 0.008, 3_000.0, 0),
            _ => (190.0, 0.6, 0.04, 0.07, 1_500.0, 0),
        };
        let clap = tone.style == Some(Style::Clap);
        let tail_tau = tone.decay.map_or(0.1, |d| d / TO_SILENCE);
        let noise_tau = if clap {
            noise_tau
        } else {
            tone.decay.map_or(noise_tau, |d| d / TO_SILENCE)
        };
        Kind::Snare {
            phase: 0.0,
            tone_hz: tone.tune.unwrap_or(tone_hz),
            tone_amount,
            hp: OnePole::new(hp, sr),
            tone: Decay::new(tone_tau, sr),
            noise: Decay::new(noise_tau, sr),
            burst_every: (0.011 * sr) as u32,
            bursts,
            tail: clap.then(|| Decay::new(tail_tau, sr)),
        }
    }

    pub fn hat(tone: &Tone, sr: f32) -> Kind {
        let (hp, tau) = match tone.style {
            // Abierto: suena más grave y se queda sonando.
            Some(Style::Open) => (6_000.0, 0.22),
            _ => (7_000.0, 0.018),
        };
        Kind::Hat {
            // `tune` en un hat mueve el brillo: más alto, más fino.
            hp: OnePole::new(tone.tune.map_or(hp, |t| (t * 5.0).min(16_000.0)), sr),
            env: Decay::new(tone.decay.map_or(tau, |d| d / TO_SILENCE), sr),
        }
    }

    pub fn synth(spec: Synth) -> Kind {
        Kind::Synth(Box::new(spec))
    }

    /// El tramo `[start, end)` de `audio`, en muestras, leído a `rate`.
    pub fn sample(audio: Arc<Audio>, start: f64, end: f64, rate: f64) -> Kind {
        let len = audio.len() as f64;
        let end = end.min(len);
        Kind::Sample {
            fade_in: start > 0.0,
            fade_out: end < len,
            audio,
            pos: start,
            end,
            rate,
            choke: None,
        }
    }

    /// Cuánto dura la voz, en segundos.
    fn lifetime(&self, sr: f32) -> f32 {
        let tail = |d: &Decay| d.seconds(sr) * TO_SILENCE;
        match self {
            Kind::Kick { body, .. } => tail(body).max(0.35) + 0.02,
            Kind::Snare {
                noise,
                tone,
                tail: clap,
                ..
            } => {
                let clap = clap.as_ref().map_or(0.0, |d| tail(d) + 0.035);
                tail(noise).max(tail(tone)).max(clap).max(0.05) + 0.05
            }
            Kind::Hat { env, .. } => tail(env) + 0.02,
            Kind::Synth(s) => s.gate as f32 / sr + s.release_seconds + 0.02,
            Kind::Sample { pos, end, rate, .. } => {
                ((end - pos).max(0.0) / rate) as f32 / sr + EDGE_SECONDS
            }
        }
    }
}

/// Una nota de sinte: sus osciladores, su envolvente y, si la lleva, su
/// propio filtro.
#[derive(Clone)]
pub struct Synth {
    pub wave: Wave,
    /// Frecuencia de la nota y de donde viene con `glide`.
    pub freq: f32,
    pub from: f32,
    pub glide: u32,
    /// Osciladores: fase, cuánto se desafina cada uno y cuánto va a cada lado.
    pub voices: usize,
    pub phases: [f32; 9],
    pub ratios: [f32; 9],
    pub gains: [Frame; 9],
    /// Envolvente: muestras de ataque, caída hasta `sustain` y suelta.
    pub attack: u32,
    pub decay: Decay,
    pub sustain: f32,
    pub release: Decay,
    pub release_seconds: f32,
    /// Muestras que dura la nota apretada.
    pub gate: u32,
    /// Por dónde va la envolvente, para soltar desde ahí.
    pub level: f32,
    pub held: f32,
    /// El hoover cae en picado al empezar.
    pub bend: Option<Decay>,
    pub filter: Option<VoiceFilter>,
}

/// Un paso bajo que se abre al empezar la nota y se vuelve a cerrar: el
/// «uaa» del acid.
#[derive(Clone)]
pub struct VoiceFilter {
    pub base: f32,
    pub q: f32,
    /// Octavas que sube como mucho.
    pub depth: f32,
    pub env: Decay,
    pub svf: [Svf; 2],
    pub coeffs: SvfCoeffs,
    pub counter: u32,
}

/// Lo que hace falta para construir una nota de sinte.
pub struct SynthSpec<'a> {
    pub wave: Wave,
    pub tone: &'a Tone,
    pub fx: &'a Fx,
    pub freq: f32,
    pub from: Option<f32>,
    pub seconds: f32,
}

impl Synth {
    pub fn new(spec: SynthSpec, sr: f32) -> Synth {
        let SynthSpec {
            wave,
            tone,
            fx,
            freq,
            from,
            seconds,
        } = spec;
        // Lo que trae cada onda si no se dice otra cosa.
        let (voices, detune) = match wave {
            Wave::Hoover => (5, 0.6),
            Wave::Reese => (2, 0.25),
            _ => (1, 0.3),
        };
        let voices = if tone.voices > 1 {
            tone.voices as usize
        } else {
            voices
        }
        .min(9);
        let detune = if tone.detune > 0.0 {
            tone.detune
        } else {
            detune
        };
        let mut ratios = [1.0; 9];
        let mut gains = [[0.0; 2]; 9];
        let norm = 1.0 / (voices as f32).sqrt();
        for i in 0..voices {
            // De -1 a 1: los de fuera, más desafinados y más a los lados.
            let x = if voices == 1 {
                0.0
            } else {
                i as f32 / (voices - 1) as f32 * 2.0 - 1.0
            };
            ratios[i] = 2f32.powf(x * detune * 40.0 / 1200.0);
            gains[i] = fx::pan(norm, x * 0.6);
        }
        let release_seconds = tone.release.unwrap_or(match wave {
            Wave::Hoover | Wave::Reese => 0.25,
            _ => 0.14,
        });
        // Con `decay` y sin `sustain`, la nota cae hasta el silencio: un pluck.
        let sustain = tone
            .sustain
            .unwrap_or(if tone.decay.is_some() { 0.0 } else { 1.0 });
        let attack_seconds = tone.attack.unwrap_or(match wave {
            Wave::Hoover => 0.01,
            _ => 0.004,
        });
        // El filtro propio: el acid siempre; el resto, si se pide `env`.
        let acid = wave == Wave::Acid;
        let filter = (acid || tone.env > 0.0 && fx.lpf.is_some()).then(|| {
            let base = fx.lpf.unwrap_or(380.0);
            let res = if fx.res > 0.0 || !acid { fx.res } else { 0.8 };
            let env = if tone.env > 0.0 { tone.env } else { 0.75 };
            let fall = tone.decay.unwrap_or(0.25) / TO_SILENCE;
            let q = fx::q_of(res);
            VoiceFilter {
                base,
                q,
                depth: env * 5.0,
                env: Decay::new(fall, sr),
                svf: Default::default(),
                coeffs: SvfCoeffs::new(base, q, sr),
                counter: 0,
            }
        });
        Synth {
            wave,
            freq,
            from: from.unwrap_or(freq),
            glide: (tone.glide * sr) as u32,
            voices,
            phases: std::array::from_fn(|i| (i as f32 * 0.137).fract()),
            ratios,
            gains,
            attack: ((attack_seconds * sr) as u32).max(1),
            decay: Decay::new(tone.decay.unwrap_or(1.0) / TO_SILENCE, sr),
            sustain,
            release: Decay::new(release_seconds / TO_SILENCE, sr),
            release_seconds,
            gate: (seconds * sr) as u32,
            level: 0.0,
            held: 0.0,
            bend: (wave == Wave::Hoover).then(|| Decay::new(0.06, sr)),
            filter,
        }
    }

    /// Una muestra estéreo, antes de la saturación y del volumen.
    fn next(&mut self, index: u32, inv_sr: f32, noise: f32, sr: f32) -> Frame {
        // La altura: con `glide`, de la nota anterior a esta.
        let mut freq = if index < self.glide {
            let k = index as f32 / self.glide as f32;
            self.from * (self.freq / self.from).powf(k)
        } else {
            self.freq
        };
        if let Some(bend) = &mut self.bend {
            freq *= 2f32.powf(bend.next());
        }

        // La envolvente.
        let env = if index < self.attack {
            (index + 1) as f32 / self.attack as f32
        } else if index < self.gate {
            self.sustain + (1.0 - self.sustain) * self.decay.next()
        } else {
            if index == self.gate {
                self.held = self.level;
            }
            self.held * self.release.next()
        };
        self.level = env;

        let mut out = [0.0; 2];
        for i in 0..self.voices {
            let dt = freq * self.ratios[i] * inv_sr;
            let p = (self.phases[i] + dt).fract();
            self.phases[i] = p;
            let s = match self.wave {
                Wave::Sine => (p * TAU).sin(),
                Wave::Saw | Wave::Reese | Wave::Acid => saw(p, dt),
                Wave::Square => pulse(p, dt, 0.5),
                Wave::Pulse => pulse(p, dt, 0.2),
                Wave::Triangle => 1.0 - 4.0 * (p - 0.5).abs(),
                Wave::Noise => noise,
                Wave::Hoover => 0.65 * saw(p, dt) + 0.45 * pulse(p, dt, 0.3),
            };
            out[0] += s * self.gains[i][0];
            out[1] += s * self.gains[i][1];
        }

        if let Some(f) = &mut self.filter {
            let opening = f.env.next();
            // Recalcular el filtro cuesta una tangente: cada 8 muestras basta.
            if f.counter == 0 {
                let hz = f.base * 2f32.powf(f.depth * opening);
                f.coeffs = SvfCoeffs::new(hz, f.q, sr);
            }
            f.counter = (f.counter + 1) % 8;
            for (ch, s) in out.iter_mut().enumerate() {
                // Con resonancia alta el filtro se dispara: se suaviza la
                // entrada para que chille sin romperse.
                *s = f.svf[ch].low(*s, f.coeffs).tanh();
            }
        }
        out.map(|s| s * env * 0.4)
    }
}

fn saw(p: f32, dt: f32) -> f32 {
    2.0 * p - 1.0 - poly_blep(p, dt)
}

/// Cuadrada de ancho `width`: 0,5 es la de siempre; más estrecha, más nasal.
fn pulse(p: f32, dt: f32, width: f32) -> f32 {
    let naive = if p < width { 1.0 } else { -1.0 };
    naive + poly_blep(p, dt) - poly_blep((p + 1.0 - width).fract(), dt)
}

#[derive(Clone)]
pub struct Voice {
    kind: Kind,
    t: u32,
    /// Muestra en la que la voz se apaga. Comparar contra esto evita
    /// recalcular el tiempo en segundos a cada paso.
    end: u32,
    inv_sr: f32,
    amp: f32,
    pan: f32,
    drive: f32,
    /// Paso alto después de la distorsión. Saturar un grave genera mucha
    /// energía por debajo de la fundamental: quitarla es lo que convierte un
    /// zumbido en el golpe seco del kick gabber.
    post_hp: Option<OnePole>,
    /// `tanh(drive)` para normalizar la saturación. Es constante, pero en la
    /// versión anterior se recalculaba en cada muestra.
    drive_norm: f32,
    noise: u64,
    done: bool,
}

impl Voice {
    pub fn new(kind: Kind, amp: f32, pan: f32, dist: f32, sr: f32, noise_seed: u64) -> Self {
        let post_hp = matches!(kind, Kind::Kick { .. }).then(|| OnePole::new(36.0, sr));
        let drive = 1.0 + dist.powf(0.7) * 28.0;
        Voice {
            t: 0,
            end: (kind.lifetime(sr) * sr) as u32,
            amp: amp * base_level(&kind),
            kind,
            inv_sr: 1.0 / sr,
            pan,
            // La curva no es lineal: los primeros pasos de `dist` ya se notan.
            drive,
            drive_norm: 1.0 / drive.tanh(),
            post_hp,
            noise: noise_seed | 1,
            done: false,
        }
    }

    pub fn is_done(&self) -> bool {
        self.done
    }

    pub fn is_sample(&self) -> bool {
        matches!(self.kind, Kind::Sample { .. })
    }

    /// Ruido blanco determinista (xorshift), sembrado por evento.
    fn white(&mut self) -> f32 {
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 7;
        self.noise ^= self.noise << 17;
        (self.noise >> 40) as f32 / (1u64 << 23) as f32 - 1.0
    }

    pub fn next(&mut self) -> f32 {
        if self.done {
            return 0.0;
        }
        let inv_sr = self.inv_sr;
        let index = self.t;
        self.t += 1;
        self.done = self.t >= self.end;
        let n = self.white();

        let raw = match &mut self.kind {
            Kind::Kick {
                phase,
                base,
                slow_amount,
                fast_amount,
                click_amount,
                pitch_slow,
                pitch_fast,
                click,
                body,
                attack,
            } => {
                // Dos barridos superpuestos: uno muy rápido que da el golpe
                // seco del ataque y otro lento que lleva el tono al grave.
                let freq =
                    *base + *slow_amount * pitch_slow.next() + *fast_amount * pitch_fast.next();
                *phase = (*phase + freq * inv_sr).fract();
                // Chasquido de los primeros milisegundos: es lo que hace que
                // el kick se oiga por encima de la mezcla.
                let hit = (*phase * TAU).sin() + n * click.next() * *click_amount;
                // Ataque de 1 ms para que el primer ciclo no suene a recorte.
                hit * body.next() * (1.0 - attack.next())
            }
            Kind::Snare {
                phase,
                tone_hz,
                tone_amount,
                hp,
                tone,
                noise,
                burst_every,
                bursts,
                tail,
            } => {
                // El clap: cada pocos milisegundos, otra palmada; tras la
                // última, la cola larga.
                if *bursts > 0 && index > 0 && index.is_multiple_of(*burst_every) {
                    *bursts -= 1;
                    match tail.take().filter(|_| *bursts == 0) {
                        Some(t) => *noise = t,
                        None => noise.restart(),
                    }
                }
                let body = if *tone_hz > 0.0 {
                    *phase = (*phase + *tone_hz * inv_sr).fract();
                    (*phase * TAU).sin() * tone.next() * *tone_amount
                } else {
                    0.0
                };
                body + hp.high(n) * noise.next() * 0.8
            }
            Kind::Hat { hp, env } => hp.high(n) * env.next(),
            Kind::Synth(_) | Kind::Sample { .. } => {
                unreachable!("los sintes y los samples salen por `next_frame`")
            }
        };

        let mut out = if self.drive > 1.0 {
            (raw * self.drive).tanh() * self.drive_norm
        } else {
            raw
        };
        if let Some(hp) = &mut self.post_hp {
            out = hp.high(out);
        }
        out * self.amp
    }
}

impl Voice {
    /// La muestra estéreo de esta voz, ya en su sitio del panorama.
    pub fn next_frame(&mut self) -> Frame {
        match self.kind {
            Kind::Sample { .. } => self.sample_frame(),
            Kind::Synth(_) => self.synth_frame(),
            _ => fx::pan(self.next(), self.pan),
        }
    }

    /// Un sinte suena en estéreo: sus osciladores van repartidos a los lados.
    fn synth_frame(&mut self) -> Frame {
        if self.done {
            return [0.0; 2];
        }
        let index = self.t;
        self.t += 1;
        self.done = self.t >= self.end;
        let n = self.white();
        let inv_sr = self.inv_sr;
        let Kind::Synth(synth) = &mut self.kind else {
            return [0.0; 2];
        };
        let raw = synth.next(index, inv_sr, n, 1.0 / inv_sr);
        let shape = |x: f32| {
            let x = if self.drive > 1.0 {
                (x * self.drive).tanh() * self.drive_norm
            } else {
                x
            };
            x * self.amp
        };
        let pan = self.pan.clamp(-1.0, 1.0);
        [
            shape(raw[0]) * (1.0 - pan).min(1.0),
            shape(raw[1]) * (1.0 + pan).min(1.0),
        ]
    }

    /// Si es un sample, se apaga en unos milisegundos: otro golpe de su
    /// pista va a sonar, como en un sampler.
    pub fn choke(&mut self) {
        let edge = (EDGE_SECONDS / self.inv_sr) as u32;
        if let Kind::Sample { choke, .. } = &mut self.kind {
            choke.get_or_insert(edge);
        }
    }

    fn sample_frame(&mut self) -> Frame {
        let edge = EDGE_SECONDS / self.inv_sr;
        let Kind::Sample {
            audio,
            pos,
            end,
            rate,
            fade_in,
            fade_out,
            choke,
        } = &mut self.kind
        else {
            return [0.0; 2];
        };
        // Si el tramo sigue en el archivo, la voz no se corta en `end`: lee
        // `edge` muestras más mientras se apaga. El trozo siguiente empieza
        // justo ahí y se enciende a la vez, con el mismo audio: la suma de
        // los dos fundidos es exacta y no queda un bache en cada compás.
        let tail = if *fade_out { edge as f64 * *rate } else { 0.0 };
        if self.done || *pos >= *end + tail || *choke == Some(0) {
            self.done = true;
            return [0.0; 2];
        }
        let i = *pos as usize;
        let frac = (*pos - i as f64) as f32;
        let read = |ch: &[f32]| {
            let a = ch.get(i).copied().unwrap_or(0.0);
            let b = ch.get(i + 1).copied().unwrap_or(a);
            a + (b - a) * frac
        };
        let left = read(&audio.left);
        let right = audio.right.as_deref().map(read);

        let played = self.t as f32;
        let left_over = ((*end - *pos) / *rate) as f32;
        let mut gain = 1.0;
        if *fade_in {
            gain *= (played / edge).min(1.0);
        }
        // Cortada justo cuando iba a acabar (el trozo siguiente en su
        // sitio): se deja que se apague sola, que encaja con el siguiente.
        if *fade_out && left_over <= 2.0 {
            *choke = None;
        }
        if *fade_out && left_over < 0.0 {
            gain *= (1.0 + left_over / edge).max(0.0);
        }
        if let Some(n) = choke {
            gain *= *n as f32 / edge;
            *n -= 1;
        }
        *pos += *rate;
        self.t += 1;

        let shape = |x: f32| {
            let x = x * gain;
            let x = if self.drive > 1.0 {
                (x * self.drive).tanh() * self.drive_norm
            } else {
                x
            };
            x * self.amp
        };
        match right {
            // Un archivo mono se coloca en el panorama como cualquier voz.
            None => fx::pan(shape(left), self.pan),
            // Uno estéreo ya trae su panorama: `pan` lo inclina.
            Some(right) => {
                let pan = self.pan.clamp(-1.0, 1.0);
                [
                    shape(left) * (1.0 - pan).min(1.0),
                    shape(right) * (1.0 + pan).min(1.0),
                ]
            }
        }
    }
}

/// Nivel de cada sonido para que `gain 1` signifique lo mismo en todos.
///
/// Sin esto, cada voz sale al nivel que le toque por su síntesis: el snare
/// pegaba más fuerte que el kick y los synths quedaban enterrados, así que
/// `gain` no servía para comparar pistas. Los valores dejan el kick como
/// elemento más fuerte, que es lo que pide el género.
fn base_level(kind: &Kind) -> f32 {
    match kind {
        Kind::Kick { .. } => 1.42,
        Kind::Snare { .. } => 0.79,
        Kind::Hat { .. } => 1.13,
        Kind::Synth(_) => 1.96,
        // Un sample no se normaliza: suena con sus propios matices. Pero un
        // tema masterizado, tal cual, quedaba 6 dB por debajo del kick y de
        // los sintes; con esto, a `gain 1`, se oye a su altura.
        Kind::Sample { .. } => 2.0,
    }
}

/// Filtro paso alto de un polo: la señal menos su versión suavizada.
///
/// El coeficiente depende solo del corte y de la frecuencia de muestreo, así
/// que se calcula una vez; antes salía un `exp` por muestra y por filtro.
#[derive(Clone, Copy)]
pub(crate) struct OnePole {
    lp: f32,
    coeff: f32,
}

impl OnePole {
    fn new(cutoff: f32, sr: f32) -> OnePole {
        OnePole {
            lp: 0.0,
            coeff: 1.0 - (-TAU * cutoff / sr).exp(),
        }
    }

    fn high(&mut self, x: f32) -> f32 {
        self.lp += self.coeff * (x - self.lp);
        if self.lp.abs() < DENORMAL {
            self.lp = 0.0;
        }
        x - self.lp
    }
}

/// Corrección PolyBLEP para osciladores sin aliasing audible.
fn poly_blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let x = t / dt;
        2.0 * x - x * x - 1.0
    } else if t > 1.0 - dt {
        let x = (t - 1.0) / dt;
        x * x + 2.0 * x + 1.0
    } else {
        0.0
    }
}
