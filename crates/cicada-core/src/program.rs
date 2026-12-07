//! Programa validado y su consulta de eventos.

use serde::Serialize;

use crate::ast::{Atom, Wave};
use crate::chain::Chain;
use crate::diag::Pos;
use crate::pattern::Slot;
use crate::rng;
use crate::time::Rational;
use crate::visual::{Backdrop, Look};

#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    /// Nombre de la pieza y de quien la firma. Salen en la cabecera del vídeo.
    pub title: Option<String>,
    pub artist: Option<String>,
    pub bpm: f64,
    /// Nivel de salida de la pieza, de 0 a 1. Se aplica después del
    /// limitador, así que baja el archivo entero de forma predecible.
    pub master: f32,
    /// Beats por ciclo.
    pub beats: u32,
    pub seed: u64,
    pub tracks: Vec<Track>,
    /// Consecutivas y sin huecos, empezando en el ciclo 0.
    pub sections: Vec<Section>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    pub name: String,
    /// Dónde aparece la pista en el código, para poder señalarla.
    pub pos: Pos,
    /// Paleta donde se declaró; `None` en el archivo principal.
    pub file: Option<String>,
    pub sound: Sound,
    pub params: Params,
    pub tone: Tone,
    pub fx: Fx,
    /// Lo que dibuja en toda la pieza, si se dijo con `ver`. Si no, el motor
    /// visual elige según el sonido.
    pub look: Option<Look>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Sound {
    Kick,
    Snare,
    Hat,
    Synth(Wave),
    Sample(Sample),
}

/// Un archivo de audio y qué parte de él suena.
#[derive(Clone, Debug, PartialEq)]
pub struct Sample {
    /// Relativa al archivo `.cicada` principal.
    pub path: String,
    /// El tramo que suena, en segundos del archivo. Sin `to`, hasta el final.
    pub from: f64,
    pub to: Option<f64>,
    /// En cuántos trozos iguales se parte el tramo; 1 si no se trocea.
    pub slices: u8,
    /// El tempo original. Si se dice, el sample se acelera o se frena hasta
    /// el de la pieza.
    pub bpm: Option<f64>,
    /// Velocidad de reproducción: 2 suena una octava más aguda y dura la mitad.
    pub speed: f64,
    /// Si se dice, el tramo dura exactamente tantos ciclos de la pieza: se
    /// acelera o se frena lo que haga falta. Manda sobre `bpm`.
    pub cycles: Option<f64>,
}

impl Sample {
    pub fn new(path: impl Into<String>) -> Sample {
        Sample {
            path: path.into(),
            from: 0.0,
            to: None,
            slices: 1,
            bpm: None,
            speed: 1.0,
            cycles: None,
        }
    }

    /// Cuánto más rápido suena que el archivo, sin contar la nota.
    pub fn rate(&self, piece_bpm: f64) -> f64 {
        self.speed * self.bpm.map_or(1.0, |bpm| piece_bpm / bpm)
    }

    /// Como [`Sample::rate`], sabiendo cuánto dura el tramo en el archivo y
    /// un ciclo de la pieza, en segundos: con `ciclos`, el tramo los llena
    /// justos.
    pub fn rate_in(&self, piece_bpm: f64, fragment: f64, seconds_per_cycle: f64) -> f64 {
        match self.cycles {
            Some(cycles) if fragment > 0.0 => self.speed * fragment / (cycles * seconds_per_cycle),
            _ => self.rate(piece_bpm),
        }
    }
}

impl Sound {
    pub fn describe(&self) -> String {
        match self {
            Sound::Kick => "kick".into(),
            Sound::Snare => "snare".into(),
            Sound::Hat => "hat".into(),
            Sound::Synth(w) => format!("synth {}", format!("{w:?}").to_lowercase()),
            Sound::Sample(s) => {
                let file = s.path.rsplit(['/', '\\']).next().unwrap_or(&s.path);
                let mut out = format!("sample {file}");
                if s.slices > 1 {
                    out.push_str(&format!(" · {} trozos", s.slices));
                }
                if let Some(bpm) = s.bpm {
                    out.push_str(&format!(" · {bpm} bpm"));
                }
                out
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Params {
    pub gain: f32,
    pub dist: f32,
    /// Posición estéreo: -1 izquierda, 0 centro, 1 derecha.
    pub pan: f32,
    /// Probabilidad de los golpes `?`.
    pub prob: f32,
}

impl Default for Params {
    fn default() -> Self {
        Params {
            gain: 1.0,
            dist: 0.0,
            pan: 0.0,
            prob: 0.5,
        }
    }
}

/// Efectos de una pista. Se aplican a la suma de sus voces, no a cada golpe:
/// un filtro o un delay por golpe no tendría sentido musical ni sería estable.
#[derive(Clone, Debug, PartialEq)]
pub struct Fx {
    /// Corte del paso bajo en Hz; `None` si la pista no lo lleva.
    pub lpf: Option<f32>,
    pub hpf: Option<f32>,
    /// Resonancia de los filtros, de 0 a 1: el pico que chilla en el corte.
    pub res: f32,
    /// Cuánto se manda al delay y a la reverb de la pista, de 0 a 1.
    pub delay: f32,
    pub reverb: f32,
    /// Separación del delay en tiempos; `None` es la de siempre.
    pub tiempo: Option<f32>,
    /// Cuánto se realimenta el delay, de 0 a 1: cuántas veces se repite.
    pub feedback: Option<f32>,
    /// Tamaño de la reverb, de 0 (cuarto) a 1 (nave).
    pub sala: Option<f32>,
    /// Cuánto se rompe: menos bits y menos resolución, de 0 a 1.
    pub crush: f32,
    /// Cuánto se agacha con cada golpe del kick, de 0 a 1.
    pub pump: f32,
    /// Plegado de onda: otra distorsión, más metálica que `dist`.
    pub fold: f32,
    pub chorus: f32,
    pub phaser: f32,
    /// Corta la pista en semicorcheas, como una puerta de trance.
    pub chop: f32,
    /// Anchura estéreo: 0 mono, 1 como está, 2 abierta.
    pub width: Option<f32>,
    /// Los efectos en el orden en que se escribieron: es el orden en que
    /// suenan.
    pub order: Vec<Effect>,
}

/// Un efecto de la cadena de una pista. El delay y la reverb no están: van
/// aparte, al final, con lo que sale de la cadena.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    Lpf,
    Hpf,
    Crush,
    Pump,
    Fold,
    Chorus,
    Phaser,
    Chop,
    Width,
}

impl Effect {
    pub fn from_name(name: &str) -> Option<Effect> {
        Some(match name {
            "lpf" => Effect::Lpf,
            "hpf" => Effect::Hpf,
            "crush" => Effect::Crush,
            "pump" => Effect::Pump,
            "fold" => Effect::Fold,
            "chorus" => Effect::Chorus,
            "phaser" => Effect::Phaser,
            "chop" => Effect::Chop,
            "width" => Effect::Width,
            _ => return None,
        })
    }
}

impl Fx {
    pub const NONE: Fx = Fx {
        lpf: None,
        hpf: None,
        res: 0.0,
        delay: 0.0,
        reverb: 0.0,
        tiempo: None,
        feedback: None,
        sala: None,
        crush: 0.0,
        pump: 0.0,
        fold: 0.0,
        chorus: 0.0,
        phaser: 0.0,
        chop: 0.0,
        width: None,
        order: Vec::new(),
    };

    pub fn is_none(&self) -> bool {
        *self == Fx::NONE
    }

    /// Cómo se escribiría en el código, para el inspector de Studio. En el
    /// orden en que suena.
    pub fn describe(&self) -> String {
        let mut out = Vec::new();
        for effect in &self.order {
            out.push(match effect {
                Effect::Lpf => format!("lpf {:.0}", self.lpf.unwrap_or(0.0)),
                Effect::Hpf => format!("hpf {:.0}", self.hpf.unwrap_or(0.0)),
                Effect::Crush => format!("crush {}", self.crush),
                Effect::Pump => format!("pump {}", self.pump),
                Effect::Fold => format!("fold {}", self.fold),
                Effect::Chorus => format!("chorus {}", self.chorus),
                Effect::Phaser => format!("phaser {}", self.phaser),
                Effect::Chop => format!("chop {}", self.chop),
                Effect::Width => format!("width {}", self.width.unwrap_or(1.0)),
            });
        }
        if self.res > 0.0 {
            out.push(format!("res {}", self.res));
        }
        for (name, v) in [("delay", self.delay), ("reverb", self.reverb)] {
            if v > 0.0 {
                out.push(format!("{name} {v}"));
            }
        }
        out.join(" ")
    }
}

/// El estilo de un golpe: `kick hardstyle`, `snare clap`, `hat open`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Gabber,
    Hardstyle,
    Frenchcore,
    Donk,
    Techno,
    Clap,
    Rim,
    Open,
}

impl Style {
    /// Los estilos de cada golpe, con su nombre.
    pub fn of(sound: &str) -> &'static [(&'static str, Style)] {
        match sound {
            "kick" => &[
                ("gabber", Style::Gabber),
                ("hardstyle", Style::Hardstyle),
                ("frenchcore", Style::Frenchcore),
                ("donk", Style::Donk),
                ("techno", Style::Techno),
            ],
            "snare" => &[("clap", Style::Clap), ("rim", Style::Rim)],
            "hat" => &[("open", Style::Open)],
            _ => &[],
        }
    }

    pub fn name(self) -> &'static str {
        ["kick", "snare", "hat"]
            .iter()
            .flat_map(|s| Style::of(s))
            .find(|(_, st)| *st == self)
            .map_or("", |(n, _)| n)
    }
}

/// La forma del sonido. `None` es lo de cada sonido por defecto.
#[derive(Clone, Debug, PartialEq)]
pub struct Tone {
    pub style: Option<Style>,
    /// Envolvente, en segundos (`sustain`, de 0 a 1). En un golpe, `decay`
    /// es lo que dura su cola.
    pub attack: Option<f32>,
    pub decay: Option<f32>,
    pub sustain: Option<f32>,
    pub release: Option<f32>,
    /// La afinación de un golpe, en hercios: el grave del kick, el tono de
    /// la caja.
    pub tune: Option<f32>,
    /// Osciladores por nota y cuánto se desafinan entre sí: el supersaw.
    pub voices: u8,
    pub detune: f32,
    /// Segundos que tarda una nota en llegar desde la anterior.
    pub glide: f32,
    /// Cuánto se abre el `lpf` al empezar cada nota y se vuelve a cerrar.
    pub env: f32,
}

impl Tone {
    pub const NONE: Tone = Tone {
        style: None,
        attack: None,
        decay: None,
        sustain: None,
        release: None,
        tune: None,
        voices: 1,
        detune: 0.0,
        glide: 0.0,
        env: 0.0,
    };

    /// Cómo se escribiría, para el inspector de Studio.
    pub fn describe(&self) -> String {
        let mut out = Vec::new();
        for (name, v) in [
            ("attack", self.attack),
            ("decay", self.decay),
            ("sustain", self.sustain),
            ("release", self.release),
            ("tune", self.tune),
        ] {
            if let Some(v) = v {
                out.push(format!("{name} {v}"));
            }
        }
        if self.voices > 1 {
            out.push(format!("voices {}", self.voices));
        }
        for (name, v) in [
            ("detune", self.detune),
            ("glide", self.glide),
            ("env", self.env),
        ] {
            if v > 0.0 {
                out.push(format!("{name} {v}"));
            }
        }
        out.join(" ")
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub name: String,
    pub kind: SectionKind,
    pub start: i64,
    pub length: i64,
    pub energy: f32,
    pub layers: Vec<Layer>,
    /// Línea de la cabecera en el código; 0 para la sección implícita.
    pub line: usize,
    /// El fondo, si se dijo con `ver`. Si no, el de su tipo de sección.
    pub backdrop: Option<Backdrop>,
    /// Una cadena de `visual`, que hace de fondo. Si hay cadena, `backdrop`
    /// no está.
    pub chain: Option<Chain>,
    /// Lo que dibujan algunas pistas solo en esta sección: `(pista, forma)`.
    pub looks: Vec<(usize, Look)>,
}

/// Qué papel cumple una sección en la pieza. Se deduce del nombre y es lo que
/// el motor visual usa para cambiar de escena.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SectionKind {
    Intro,
    Build,
    Drop,
    Break,
    Outro,
    /// La sección implícita de un archivo sin secciones.
    Main,
    Custom,
}

impl SectionKind {
    /// `drop`, `drop2` y `drop_b` son todas drops.
    pub fn from_name(name: &str) -> SectionKind {
        match name {
            n if n.starts_with("intro") => SectionKind::Intro,
            n if n.starts_with("build") => SectionKind::Build,
            n if n.starts_with("drop") => SectionKind::Drop,
            n if n.starts_with("break") => SectionKind::Break,
            n if n.starts_with("outro") => SectionKind::Outro,
            _ => SectionKind::Custom,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub track: usize,
    /// Los pasos del primer ciclo.
    pub slots: Vec<Slot>,
    /// Con `< >`, los pasos de cada ciclo hasta que el patrón se repite. Vacío
    /// si todos los ciclos son iguales.
    pub cycles: Vec<Vec<Slot>>,
    pub params: Params,
}

impl Layer {
    /// Los pasos del ciclo `k` de su sección.
    pub fn slots_at(&self, k: usize) -> &[Slot] {
        if self.cycles.is_empty() {
            &self.slots
        } else {
            &self.cycles[k % self.cycles.len()]
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum EventKind {
    Hit,
    Note {
        midi: u8,
    },
    /// Un trozo de un sample troceado.
    Slice {
        index: u8,
    },
}

/// Un evento de la CICADA IR. El tiempo va en ciclos.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Event {
    pub start: Rational,
    pub duration: Rational,
    pub track: usize,
    pub section: usize,
    #[serde(flatten)]
    pub kind: EventKind,
    pub velocity: f32,
    pub gain: f32,
    pub dist: f32,
    pub pan: f32,
    /// Posición en el código del paso que lo genera: el editor y el vídeo la
    /// usan para iluminar el código mientras suena.
    pub src: Pos,
}

/// Tope de duración de una pieza. Sin él, un `bpm` diminuto con muchos
/// ciclos pide cientos de gigabytes al renderizar y tumba el proceso; es más
/// útil decirlo con un error que morir sin explicación.
pub const MAX_SECONDS: f64 = 3600.0;

/// Compara dos secciones por lo que suena. Se dejan fuera la línea de la
/// cabecera y la posición de cada paso, igual que en las pistas se deja
/// fuera dónde se declaran: mueven el resaltado del editor, no el audio, así
/// que añadir un comentario no debería obligar a renderizar otra vez la
/// pieza entera.
fn section_sounds_like((a, b): (&Section, &Section)) -> bool {
    a.name == b.name
        && a.kind == b.kind
        && a.start == b.start
        && a.length == b.length
        && a.energy == b.energy
        && a.layers.len() == b.layers.len()
        && a.layers.iter().zip(&b.layers).all(|(x, y)| {
            x.track == y.track
                && x.params == y.params
                && x.slots.len() == y.slots.len()
                && x.slots.iter().zip(&y.slots).all(|(p, q)| {
                    p.offset == q.offset && p.duration == q.duration && p.atom == q.atom
                })
        })
}

impl Program {
    /// ¿Suenan las dos piezas exactamente igual?
    ///
    /// El título y el autor no entran: cambiarlos mueve la cabecera del vídeo
    /// pero no el audio, y volver a renderizar un minuto de música por
    /// retocar un comentario se nota al escribir.
    pub fn sounds_like(&self, other: &Program) -> bool {
        self.bpm == other.bpm
            && self.master == other.master
            && self.beats == other.beats
            && self.seed == other.seed
            && self.tracks.len() == other.tracks.len()
            && self.tracks.iter().zip(&other.tracks).all(|(a, b)| {
                a.name == b.name
                    && a.sound == b.sound
                    && a.params == b.params
                    && a.tone == b.tone
                    && a.fx == b.fx
            })
            && self.sections.len() == other.sections.len()
            && self
                .sections
                .iter()
                .zip(&other.sections)
                .all(section_sounds_like)
    }

    /// Duración total en ciclos.
    pub fn length(&self) -> i64 {
        self.sections.last().map_or(0, |s| s.start + s.length)
    }

    pub fn seconds_per_cycle(&self) -> f64 {
        self.beats as f64 * 60.0 / self.bpm
    }

    pub fn duration_seconds(&self) -> f64 {
        self.length() as f64 * self.seconds_per_cycle()
    }

    fn section_at(&self, cycle: i64) -> Option<(usize, &Section)> {
        self.sections
            .iter()
            .enumerate()
            .find(|(_, s)| (s.start..s.start + s.length).contains(&cycle))
    }

    /// Todos los eventos que empiezan en `[from, to)`, ordenados por tiempo.
    ///
    /// Es una función pura: consultar un rango da lo mismo que consultar sus
    /// partes por separado y concatenarlas. En eso se apoyan el tiempo real,
    /// el render offline y, más adelante, el live coding.
    pub fn query(&self, from: Rational, to: Rational) -> Vec<Event> {
        let mut events = Vec::new();
        for cycle in from.floor().max(0)..to.ceil().min(self.length()) {
            let Some((section_index, section)) = self.section_at(cycle) else {
                continue;
            };
            for layer in section.layers.iter() {
                let track = &self.tracks[layer.track];
                let k = (cycle - section.start).max(0) as usize;
                for (step, slot) in layer.slots_at(k).iter().enumerate() {
                    let start = Rational::int(cycle) + slot.offset;
                    if start < from || start >= to {
                        continue;
                    }
                    let (kind, velocity) = match slot.atom {
                        Atom::Hit => (EventKind::Hit, 0.8),
                        Atom::Accent => (EventKind::Hit, 1.0),
                        Atom::Maybe => {
                            // No entra el índice de la capa: si entrara,
                            // añadir una pista a la sección cambiaría el azar
                            // de las demás, y en directo eso es desconcertante.
                            let roll = rng::unit(rng::hash(&[
                                self.seed,
                                rng::hash_str(&track.name),
                                cycle as u64,
                                step as u64,
                            ]));
                            if roll >= layer.params.prob as f64 {
                                continue;
                            }
                            (EventKind::Hit, 0.8)
                        }
                        Atom::Note(midi) => (EventKind::Note { midi }, 0.8),
                        Atom::Slice(index) => (EventKind::Slice { index }, 0.8),
                        Atom::Rest => continue,
                    };
                    events.push(Event {
                        start,
                        duration: slot.duration,
                        track: layer.track,
                        section: section_index,
                        kind,
                        velocity,
                        gain: layer.params.gain,
                        dist: layer.params.dist,
                        pan: layer.params.pan,
                        src: slot.src,
                    });
                }
            }
        }
        events.sort_by(|a, b| a.start.cmp(&b.start).then(a.track.cmp(&b.track)));
        events
    }
}
