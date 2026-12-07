//! AST → Program. Aquí se resuelven los nombres, se validan los rangos y se
//! comprueba que cada patrón encaja con su sonido.

use std::collections::HashMap;

use crate::ast::{
    self, Arg, Atom, ChainDecl, ChainLine, File, Item, PatternLine, Source, Step, VisualLine,
};
use crate::chain::{self, Chain, Op, Value};
use crate::diag::{Diagnostic, Pos, Spanned};
use crate::parser::{MAX_SLICES, SAMPLE_MODIFIERS, TONE_MODIFIERS};
use crate::pattern::{self, flatten};
use crate::program::{
    self, Effect, Fx, Layer, Params, Program, Sample, Section, SectionKind, Sound, Style, Tone,
    Track,
};
use crate::visual::{Backdrop, Color, Look, Scene, Shape};
use crate::words::{self, Kind};

pub fn analyze(file: &File) -> Result<Program, Vec<Diagnostic>> {
    Analyzer::default().run(file)
}

#[derive(Default)]
struct Analyzer {
    diags: Vec<Diagnostic>,
    settings: HashMap<String, Spanned<f64>>,
    meta: HashMap<String, String>,
    tracks: Vec<Track>,
    by_name: HashMap<String, usize>,
}

impl Analyzer {
    fn error(&mut self, pos: Pos, msg: impl Into<String>) {
        self.diags.push(Diagnostic::new(pos, msg));
    }

    fn error_help(&mut self, pos: Pos, msg: impl Into<String>, help: impl Into<String>) {
        self.diags.push(Diagnostic::new(pos, msg).with_help(help));
    }

    fn run(mut self, file: &File) -> Result<Program, Vec<Diagnostic>> {
        // Primera pasada: ajustes y sonidos, para que el orden de las líneas no importe.
        for item in &file.items {
            match item {
                Item::Setting { name, value } => {
                    if self
                        .settings
                        .insert(name.value.clone(), value.clone())
                        .is_some()
                    {
                        self.error(
                            name.pos,
                            format!("`{}` está definido dos veces", name.value),
                        );
                    }
                }
                Item::Meta { name, value } => {
                    if value.value.trim().is_empty() {
                        self.error(value.pos, format!("`{}` no puede estar vacío", name.value));
                    } else if self
                        .meta
                        .insert(name.value.clone(), value.value.clone())
                        .is_some()
                    {
                        self.error(
                            name.pos,
                            format!("`{}` está definido dos veces", name.value),
                        );
                    }
                }
                Item::Sound(decl) => {
                    let before = self.diags.len();
                    self.sound(decl);
                    // Los errores de una paleta se señalan en la paleta.
                    if let Some(file) = &decl.file {
                        for d in &mut self.diags[before..] {
                            d.file.get_or_insert_with(|| file.clone());
                        }
                    }
                }
                _ => {}
            }
        }

        // Segunda pasada: patrones y secciones.
        let mut globals = Vec::new();
        let mut sections = Vec::new();
        let mut cursor = 0;
        for item in &file.items {
            match item {
                Item::Pattern(line) => globals.extend(self.layer(line)),
                Item::Section(decl) => {
                    if let Some(section) = self.section(decl, cursor) {
                        cursor += section.length;
                        sections.push(section);
                    }
                }
                _ => {}
            }
        }

        let bpm = self.setting(
            "bpm",
            120.0,
            |v| (20.0..=1000.0).contains(&v),
            "un tempo entre 20 y 1000",
        );
        let seed = self.setting(
            "seed",
            0.0,
            |v| v >= 0.0 && v.fract() == 0.0,
            "un entero positivo",
        );
        let beats = self.setting(
            "beats",
            4.0,
            |v| (1.0..=32.0).contains(&v) && v.fract() == 0.0,
            "un entero entre 1 y 32",
        );
        let master = self.setting(
            "master",
            1.0,
            |v| (0.0..=1.0).contains(&v),
            "un nivel entre 0 y 1",
        );
        let length = self.setting(
            "length",
            8.0,
            |v| (1.0..=10_000.0).contains(&v) && v.fract() == 0.0,
            "un entero entre 1 y 10000",
        );

        // Los patrones de fuera de las secciones suenan en toda la pieza.
        if sections.is_empty() {
            sections.push(Section {
                name: "main".into(),
                kind: SectionKind::Main,
                start: 0,
                length: length as i64,
                energy: 0.5,
                layers: globals,
                line: 0,
                backdrop: None,
                chain: None,
                looks: Vec::new(),
            });
        } else {
            for section in &mut sections {
                section.layers.extend(globals.iter().cloned());
            }
        }

        // Tercera pasada: las visuales de fuera de las secciones. Van al final
        // porque nombran pistas y secciones que pueden aparecer más abajo.
        let visuals: Vec<&VisualLine> = file
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Visual(line) => Some(line),
                _ => None,
            })
            .collect();
        let chains: Vec<&ChainDecl> = file
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Chain(decl) => Some(decl),
                _ => None,
            })
            .collect();
        // Cada sección se queda con lo primero que le pone fondo, de lo más
        // concreto a lo más general: lo que dice de sí misma, `visual drop:`,
        // `ver drop …`, `visual todo:` y `ver …` para toda la pieza.
        let piece_chain = self.named_chains(&chains, &mut sections);
        let piece_backdrop = self.global_visuals(&visuals, &mut sections);
        for s in sections.iter_mut() {
            if s.backdrop.is_none() && s.chain.is_none() {
                s.chain = piece_chain.clone();
                if s.chain.is_none() {
                    s.backdrop = piece_backdrop;
                }
            }
        }

        if !self.diags.is_empty() {
            return Err(self.diags);
        }

        let program = Program {
            title: self.meta.remove("title"),
            artist: self.meta.remove("artist"),
            bpm,
            master: master as f32,
            beats: beats as u32,
            seed: seed as u64,
            tracks: self.tracks,
            sections,
        };

        // Un tempo lento con muchos ciclos da una pieza de días, que al
        // renderizar pide cientos de gigabytes. Mejor decirlo aquí.
        let seconds = program.duration_seconds();
        if seconds > program::MAX_SECONDS {
            let pos = self
                .settings
                .get("length")
                .or_else(|| self.settings.get("bpm"))
                .map_or(Pos::default(), |v| v.pos);
            self.diags.push(
                Diagnostic::new(
                    pos,
                    format!(
                        "la pieza duraría {:.0} horas, y el máximo es {:.0}",
                        seconds / 3600.0,
                        program::MAX_SECONDS / 3600.0
                    ),
                )
                .with_help("sube el `bpm` o baja los ciclos de las secciones"),
            );
            return Err(self.diags);
        }

        Ok(program)
    }

    fn setting(
        &mut self,
        name: &str,
        default: f64,
        valid: impl Fn(f64) -> bool,
        expected: &str,
    ) -> f64 {
        match self.settings.get(name).cloned() {
            None => default,
            Some(v) if valid(v.value) => v.value,
            Some(v) => {
                self.error(v.pos, format!("`{name}` debe ser {expected}"));
                default
            }
        }
    }

    fn sound(&mut self, decl: &ast::SoundDecl) {
        let name = &decl.track.value;
        if self.by_name.contains_key(name) {
            self.error(
                decl.track.pos,
                format!("`{name}` ya tiene un sonido declarado"),
            );
            return;
        }
        let sound = match &decl.source.value {
            Source::Kick => Sound::Kick,
            Source::Snare => Sound::Snare,
            Source::Hat => Sound::Hat,
            Source::Synth(wave) => Sound::Synth(*wave),
            Source::Sample(path) => Sound::Sample(Sample::new(path.clone())),
        };
        // Los de sample se quedan aquí; el resto vale para cualquier sonido.
        let (sample_mods, mods): (Vec<_>, Vec<_>) = decl.mods.iter().cloned().partition(|m| {
            matches!(sound, Sound::Sample(_)) && SAMPLE_MODIFIERS.contains(&m.name.value.as_str())
        });
        let mut sound = sound;
        if let Sound::Sample(sample) = &mut sound {
            self.sample_mods(&sample_mods, sample);
        }
        let mut params = Params::default();
        let mut fx = Fx::NONE;
        let mut tone = Tone::NONE;
        tone.style = decl
            .style
            .as_ref()
            .and_then(|s| self.style(&decl.source.value, s));
        let (tone_mods, mods): (Vec<_>, Vec<_>) = mods
            .into_iter()
            .partition(|m| TONE_MODIFIERS.contains(&m.name.value.as_str()));
        self.tone_mods(&tone_mods, &sound, &mut tone);
        self.apply_mods(&mods, &mut params, Some(&mut fx));
        self.add_track(Track {
            name: name.clone(),
            pos: decl.source.pos,
            file: decl.file.clone(),
            sound,
            params,
            tone,
            fx,
            look: None,
        });
    }

    fn add_track(&mut self, track: Track) -> usize {
        let index = self.tracks.len();
        self.by_name.insert(track.name.clone(), index);
        self.tracks.push(track);
        index
    }

    /// Busca la pista; `kick`, `snare` y `hat` existen sin declararlas.
    fn track(&mut self, name: &Spanned<String>) -> Option<usize> {
        if let Some(&index) = self.by_name.get(&name.value) {
            return Some(index);
        }
        let sound = match name.value.as_str() {
            "kick" => Sound::Kick,
            "snare" => Sound::Snare,
            "hat" => Sound::Hat,
            other => {
                // Una errata del nombre de una pista, o de un ajuste escrito
                // como si fuera un patrón: `kcik x...`, `bmp 200`.
                let known: Vec<String> = self
                    .by_name
                    .keys()
                    .cloned()
                    .chain(["kick", "snare", "hat", "energy"].map(String::from))
                    .chain(words::of(Kind::Setting).map(String::from))
                    .chain(words::of(Kind::Piece).map(String::from))
                    .collect();
                let help = match words::closest(other, known.iter().map(String::as_str)) {
                    Some(guess) => words::suggest(
                        Some(guess),
                        format!("si es una pista nueva, declárala: `{other} = synth saw`"),
                    ),
                    None => format!("declárala, por ejemplo: `{other} = synth saw`"),
                };
                self.error_help(
                    name.pos,
                    format!("la pista `{other}` no tiene sonido"),
                    help,
                );
                return None;
            }
        };
        Some(self.add_track(Track {
            name: name.value.clone(),
            pos: name.pos,
            file: None,
            sound,
            params: Params::default(),
            tone: Tone::NONE,
            fx: Fx::NONE,
            look: None,
        }))
    }

    /// Reparte los modificadores. `fx` es `None` en una línea de patrón: allí
    /// los efectos no valen, porque actúan sobre toda la pista.
    fn apply_mods(&mut self, mods: &[ast::Modifier], params: &mut Params, mut fx: Option<&mut Fx>) {
        for m in mods {
            let name = m.name.value.as_str();
            let value = m.value.value;
            if SAMPLE_MODIFIERS.contains(&name) {
                let (msg, help) = if fx.is_some() {
                    (
                        format!("`{name}` solo vale en un sample"),
                        format!("por ejemplo: `tema = sample \"sonidos/tema.mp3\" {name} {value}`"),
                    )
                } else {
                    (
                        format!("`{name}` se aplica al sample entero, no a una línea"),
                        "ponlo donde declaras el sample".to_string(),
                    )
                };
                self.error_help(m.name.pos, msg, help);
                continue;
            }
            let Some(fx) = fx.as_deref_mut() else {
                if crate::parser::FX_MODIFIERS.contains(&name) || TONE_MODIFIERS.contains(&name) {
                    self.error_help(
                        m.name.pos,
                        format!("`{name}` se aplica a toda la pista, no a una línea"),
                        format!("ponlo donde declaras el sonido, por ejemplo: `bass = synth saw {name} {value}`"),
                    );
                    continue;
                }
                self.voice_mod(m, params);
                continue;
            };
            match name {
                "lpf" | "hpf" => {
                    if (20.0..=20_000.0).contains(&value) {
                        let slot = if name == "lpf" {
                            &mut fx.lpf
                        } else {
                            &mut fx.hpf
                        };
                        *slot = Some(value as f32);
                    } else {
                        self.error_help(
                            m.value.pos,
                            format!("`{name}` debe estar entre 20 y 20000"),
                            "se indica en hercios, por ejemplo: lpf 800",
                        );
                    }
                }
                "res" | "delay" | "reverb" | "crush" | "pump" | "fold" | "chorus" | "phaser"
                | "chop" => {
                    if (0.0..=1.0).contains(&value) {
                        let slot = match name {
                            "res" => &mut fx.res,
                            "delay" => &mut fx.delay,
                            "reverb" => &mut fx.reverb,
                            "crush" => &mut fx.crush,
                            "pump" => &mut fx.pump,
                            "fold" => &mut fx.fold,
                            "chorus" => &mut fx.chorus,
                            "phaser" => &mut fx.phaser,
                            _ => &mut fx.chop,
                        };
                        *slot = value as f32;
                    } else {
                        self.error(m.value.pos, format!("`{name}` debe estar entre 0 y 1"));
                    }
                }
                "tiempo" => self.ranged(
                    m,
                    0.0625..=4.0,
                    "un número de tiempos entre 0.0625 y 4, por ejemplo 0.75",
                    &mut fx.tiempo,
                ),
                "feedback" => {
                    self.ranged(m, 0.0..=0.95, "un número entre 0 y 0.95", &mut fx.feedback)
                }
                "sala" => self.ranged(m, 0.0..=1.0, "un número entre 0 y 1", &mut fx.sala),
                "width" => self.ranged(
                    m,
                    0.0..=2.0,
                    "un número entre 0 (mono) y 2 (muy abierta)",
                    &mut fx.width,
                ),
                _ => self.voice_mod(m, params),
            }
            // El orden en que se escriben es el orden en que suenan; si se
            // repite uno, cuenta la última vez.
            if let Some(effect) = Effect::from_name(name) {
                fx.order.retain(|e| *e != effect);
                fx.order.push(effect);
            }
        }
    }

    /// Un valor opcional con su rango.
    fn ranged(
        &mut self,
        m: &ast::Modifier,
        range: std::ops::RangeInclusive<f64>,
        expected: &str,
        slot: &mut Option<f32>,
    ) {
        if range.contains(&m.value.value) {
            *slot = Some(m.value.value as f32);
        } else {
            self.error(
                m.value.pos,
                format!("`{}` debe ser {expected}", m.name.value),
            );
        }
    }

    /// El estilo de un kick, snare o hat.
    fn style(&mut self, source: &Source, style: &Spanned<String>) -> Option<Style> {
        let sound = match source {
            Source::Kick => "kick",
            Source::Snare => "snare",
            _ => "hat",
        };
        let styles = Style::of(sound);
        if let Some((_, s)) = styles.iter().find(|(n, _)| *n == style.value) {
            return Some(*s);
        }
        let names: Vec<&str> = styles.iter().map(|(n, _)| *n).collect();
        self.error_help(
            style.pos,
            format!("`{sound}` no tiene el estilo `{}`", style.value),
            words::suggest(
                words::closest(&style.value, names.iter().copied()),
                format!("usa {}", join_or(&names)),
            ),
        );
        None
    }

    /// `attack`, `decay`, `sustain`, `release`, `tune`, `voices`, `detune`,
    /// `glide` y `env`.
    fn tone_mods(&mut self, mods: &[ast::Modifier], sound: &Sound, tone: &mut Tone) {
        let synth = matches!(sound, Sound::Synth(_));
        let drum = matches!(sound, Sound::Kick | Sound::Snare | Sound::Hat);
        for m in mods {
            let name = m.name.value.as_str();
            let value = m.value.value;
            // Lo que solo tiene sentido en un sinte, y lo que solo en un golpe.
            let only_synth = matches!(
                name,
                "attack" | "sustain" | "release" | "voices" | "detune" | "glide" | "env"
            );
            if only_synth && !synth
                || name == "tune" && !drum
                || name == "decay" && !(synth || drum)
            {
                let what = if name == "tune" {
                    "un kick, snare o hat"
                } else if name == "decay" {
                    "un synth o un golpe"
                } else {
                    "un synth"
                };
                self.error_help(
                    m.name.pos,
                    format!("`{name}` solo vale en {what}"),
                    "cada sonido tiene su forma: mira la tabla de modificadores del lenguaje",
                );
                continue;
            }
            let (range, expected) = match name {
                "attack" | "release" => (0.0..=4.0, "un número de segundos entre 0 y 4"),
                "decay" => (0.005..=4.0, "un número de segundos entre 0.005 y 4"),
                "sustain" | "detune" | "env" => (0.0..=1.0, "un número entre 0 y 1"),
                "glide" => (0.0..=1.0, "un número de segundos entre 0 y 1"),
                "voices" => (1.0..=9.0, "un entero entre 1 y 9"),
                _ => (20.0..=2000.0, "una frecuencia en hercios entre 20 y 2000"),
            };
            if !range.contains(&value) || name == "voices" && value.fract() != 0.0 {
                self.error(m.value.pos, format!("`{name}` debe ser {expected}"));
                continue;
            }
            let v = value as f32;
            match name {
                "attack" => tone.attack = Some(v),
                "decay" => tone.decay = Some(v),
                "sustain" => tone.sustain = Some(v),
                "release" => tone.release = Some(v),
                "tune" => tone.tune = Some(v),
                "voices" => tone.voices = value as u8,
                "detune" => tone.detune = v,
                "glide" => tone.glide = v,
                _ => tone.env = v,
            }
        }
    }

    /// `desde`, `hasta`, `trozos`, `bpm`, `velocidad` y `ciclos`.
    fn sample_mods(&mut self, mods: &[ast::Modifier], sample: &mut Sample) {
        let mut to = None;
        for m in mods {
            let value = m.value.value;
            let name = m.name.value.as_str();
            let ok = match name {
                "desde" => {
                    sample.from = value;
                    value >= 0.0
                }
                "hasta" => {
                    to = Some(&m.value);
                    value > 0.0
                }
                "trozos" => {
                    sample.slices = value as u8;
                    (1.0..=MAX_SLICES as f64).contains(&value) && value.fract() == 0.0
                }
                "bpm" => {
                    sample.bpm = Some(value);
                    (20.0..=400.0).contains(&value)
                }
                "ciclos" => {
                    sample.cycles = Some(value);
                    (0.25..=256.0).contains(&value)
                }
                _ => {
                    sample.speed = value;
                    (0.25..=4.0).contains(&value)
                }
            };
            if !ok {
                let expected = match name {
                    "desde" => "un número de segundos, 0 o más".to_string(),
                    "hasta" => "un número de segundos mayor que 0".to_string(),
                    "trozos" => format!("un entero entre 1 y {MAX_SLICES}"),
                    "bpm" => "un tempo entre 20 y 400".to_string(),
                    "ciclos" => "un número de ciclos entre 0.25 y 256".to_string(),
                    _ => "un número entre 0.25 y 4".to_string(),
                };
                self.error(m.value.pos, format!("`{name}` debe ser {expected}"));
                *sample = Sample::new(std::mem::take(&mut sample.path));
                return;
            }
        }
        if let Some(to) = to {
            if to.value <= sample.from {
                self.error_help(
                    to.pos,
                    "`hasta` debe ir después de `desde`",
                    format!("el tramo empieza en el segundo {}", sample.from),
                );
            } else {
                sample.to = Some(to.value);
            }
        }
    }

    fn voice_mod(&mut self, m: &ast::Modifier, params: &mut Params) {
        let value = m.value.value;
        let (slot, range) = match m.name.value.as_str() {
            "gain" => (&mut params.gain, 0.0..=4.0),
            "dist" => (&mut params.dist, 0.0..=1.0),
            "pan" => (&mut params.pan, -1.0..=1.0),
            _ => (&mut params.prob, 0.0..=1.0),
        };
        if range.contains(&value) {
            *slot = value as f32;
        } else {
            self.error(
                m.value.pos,
                format!(
                    "`{}` debe estar entre {} y {}",
                    m.name.value,
                    range.start(),
                    range.end()
                ),
            );
        }
    }

    fn layer(&mut self, line: &PatternLine) -> Option<Layer> {
        let name = &line.track.value;
        // `drop 8` sin los dos puntos, que no es tocar el trozo 8 de nada.
        if !self.by_name.contains_key(name)
            && !matches!(name.as_str(), "kick" | "snare" | "hat")
            && line.mods.is_empty()
            && let [Step::Atom(atom)] = line.steps.as_slice()
            && let Atom::Slice(n) = atom.value
        {
            self.error_help(
                atom.pos.after(),
                "falta `:` al final de la cabecera de sección",
                format!("así: `{name} {n}:`"),
            );
            return None;
        }
        let track = self.track(&line.track)?;
        let (mut hits, mut notes) = (false, false);
        atom_kinds(&line.steps, &mut hits, &mut notes);
        let is_synth = matches!(self.tracks[track].sound, Sound::Synth(_));
        let sample = match &self.tracks[track].sound {
            Sound::Sample(s) => Some(s.slices),
            _ => None,
        };
        let mut slices = Vec::new();
        slice_atoms(&line.steps, &mut slices);

        if let Some(first) = slices.first() {
            let error = match sample {
                None => Some((
                    format!("`{name}` no es un sample: no tiene trozos"),
                    format!(
                        "los números tocan trozos de un sample troceado, como `{name} = sample \"tema.mp3\" trozos 8`"
                    ),
                )),
                Some(1) => Some((
                    format!("`{name}` no está troceado"),
                    "añade `trozos 8` a su declaración, o usa `x` para tocarlo entero".to_string(),
                )),
                Some(_) if notes => Some((
                    format!("el patrón de `{name}` mezcla trozos y notas"),
                    "una línea toca trozos o notas, no las dos cosas".to_string(),
                )),
                Some(_) => None,
            };
            if let Some((msg, help)) = error {
                self.error_help(first.pos, msg, help);
                return None;
            }
        }
        if let Some(count) = sample
            && let Some(out) = slices.iter().find(|s| s.value >= count)
        {
            self.error_help(
                out.pos,
                format!("`{name}` tiene {count} trozos: del 0 al {}", count - 1),
                format!(
                    "sube `trozos` en su declaración para tener el {}",
                    out.value
                ),
            );
            return None;
        }

        if hits && notes {
            self.error(
                line.track.pos,
                format!("el patrón de `{name}` mezcla golpes y notas"),
            );
            return None;
        }
        if is_synth && hits {
            self.error_help(
                line.track.pos,
                format!("`{name}` es un synth: su patrón necesita notas"),
                "por ejemplo: C1 C1 G0 C1",
            );
            return None;
        }
        if !is_synth && sample.is_none() && notes {
            self.error_help(
                line.track.pos,
                format!("`{name}` suena con golpes, no con notas"),
                format!("usa x X ? . o declara `{name} = synth saw`"),
            );
            return None;
        }

        let period = pattern::period(&line.steps);
        if period > pattern::MAX_PERIOD {
            self.error_help(
                line.track.pos,
                format!(
                    "el patrón de `{name}` tarda más de {} ciclos en repetirse",
                    pattern::MAX_PERIOD
                ),
                "los `< >` anidados multiplican su longitud: simplifica alguno",
            );
            return None;
        }
        let mut params = self.tracks[track].params;
        self.apply_mods(&line.mods, &mut params, None);
        let cycles = if period > 1 {
            (0..period)
                .map(|k| pattern::flatten_at(&line.steps, k))
                .collect()
        } else {
            Vec::new()
        };
        Some(Layer {
            track,
            slots: flatten(&line.steps),
            cycles,
            params,
        })
    }

    fn section(&mut self, decl: &ast::SectionDecl, start: i64) -> Option<Section> {
        let cycles = decl.cycles.value;
        if cycles < 1.0 || cycles.fract() != 0.0 {
            self.error(
                decl.cycles.pos,
                "los ciclos de una sección deben ser un entero mayor que 0",
            );
            return None;
        }
        let energy = match &decl.energy {
            None => 0.5,
            Some(e) if (0.0..=1.0).contains(&e.value) => e.value as f32,
            Some(e) => {
                self.error(e.pos, "`energy` debe estar entre 0 y 1");
                0.5
            }
        };
        let layers = decl.patterns.iter().filter_map(|p| self.layer(p)).collect();
        // Lo que la sección dice de sí misma manda sobre lo que se diga de
        // ella desde fuera.
        let mut backdrop = None;
        let mut looks = Vec::new();
        for line in &decl.visuals {
            match &line.target {
                None => backdrop = self.backdrop(line).or(backdrop),
                Some(name) => {
                    if let (Some(track), Some(look)) = (self.track(name), self.look(line)) {
                        looks.push((track, look));
                    }
                }
            }
        }
        Some(Section {
            name: decl.name.value.clone(),
            kind: SectionKind::from_name(&decl.name.value),
            start,
            length: cycles as i64,
            energy,
            layers,
            line: decl.name.pos.line,
            backdrop,
            chain: None,
            looks,
        })
    }

    /// `ver` fuera de las secciones. Con una pista, lo que dibuja en toda la
    /// pieza; con una sección, su fondo; sin nada, el fondo de toda la pieza.
    /// Lo más concreto gana: la sección sobre su nombre, y su nombre sobre
    /// la pieza.
    /// Devuelve el fondo para toda la pieza, si alguna línea lo da: se aplica
    /// al final, a las secciones que no tengan otro.
    fn global_visuals(
        &mut self,
        lines: &[&VisualLine],
        sections: &mut [Section],
    ) -> Option<Backdrop> {
        let mut piece = None;
        for line in lines {
            let Some(name) = &line.target else {
                piece = self.backdrop(line).or(piece);
                continue;
            };
            let is_track = self.by_name.contains_key(&name.value);
            let is_section = sections.iter().any(|s| s.name == name.value);
            if is_section && !is_track {
                let Some(backdrop) = self.backdrop(line) else {
                    continue;
                };
                for s in sections.iter_mut().filter(|s| s.name == name.value) {
                    if s.chain.is_none() {
                        s.backdrop.get_or_insert(backdrop);
                    }
                }
                continue;
            }
            if !is_track && !matches!(name.value.as_str(), "kick" | "snare" | "hat") {
                self.error_help(
                    name.pos,
                    format!("no hay ninguna pista ni sección llamada `{}`", name.value),
                    "`ver` habla de una pista o de una sección que ya exista",
                );
                continue;
            }
            if let (Some(track), Some(look)) = (self.track(name), self.look(line)) {
                self.tracks[track].look = Some(look);
            }
        }
        piece
    }

    /// `visual drop:` pone su cadena de fondo en las secciones que se llaman
    /// así. Devuelve la de `visual todo:`, que se aplica al final.
    fn named_chains(&mut self, decls: &[&ChainDecl], sections: &mut [Section]) -> Option<Chain> {
        let mut piece = None;
        for decl in decls {
            let name = &decl.target.value;
            let whole = name == "todo";
            if !whole && !sections.iter().any(|s| &s.name == name) {
                self.error_help(
                    decl.target.pos,
                    format!("no hay ninguna sección llamada `{name}`"),
                    "usa el nombre de una sección, o `todo` para toda la pieza",
                );
                continue;
            }
            let Some(chain) = self.chain(decl) else {
                continue;
            };
            if whole {
                piece.get_or_insert(chain);
                continue;
            }
            for s in sections.iter_mut().filter(|s| &s.name == name) {
                if s.backdrop.is_none() && s.chain.is_none() {
                    s.chain = Some(chain.clone());
                }
            }
        }
        piece
    }

    /// Una cadena: la fuente en la primera línea y un paso por línea después.
    fn chain(&mut self, decl: &ChainDecl) -> Option<Chain> {
        let Some((first, rest)) = decl.lines.split_first() else {
            self.error_help(
                decl.target.pos,
                "la cadena está vacía",
                format!("empieza por una fuente: {}", chain::SOURCE_NAMES),
            );
            return None;
        };
        let word = &first.word.value;
        let Some(source) = chain::Source::from_word(word) else {
            let help = if Op::from_word(word).is_some() {
                format!(
                    "`{word}` cambia una imagen que ya existe: pon antes una fuente, como {}",
                    chain::SOURCE_NAMES
                )
            } else {
                let sources = words::of(Kind::Chain)
                    .filter(|w| chain::Source::from_word(w).is_some())
                    .chain(Scene::WORDS);
                words::suggest(
                    words::closest(word, sources),
                    format!("una cadena empieza por una fuente: {}", chain::SOURCE_NAMES),
                )
            };
            self.error_help(first.word.pos, format!("`{word}` no es una fuente"), help);
            return None;
        };
        let args = self.values(&first.args, source.params(), &first.word);
        let steps: Vec<Option<chain::Step>> = rest.iter().map(|line| self.step(line)).collect();
        let steps = steps.into_iter().collect::<Option<Vec<_>>>()?;
        Some(Chain {
            source,
            args: args?,
            steps,
        })
    }

    fn step(&mut self, line: &ChainLine) -> Option<chain::Step> {
        let word = &line.word.value;
        let Some(op) = Op::from_word(word) else {
            let help = if chain::Source::from_word(word).is_some() {
                format!(
                    "una fuente solo va en la primera línea; para juntarla con la imagen, \
                     `suma {word}` o `mezcla {word}`"
                )
            } else {
                words::suggest(
                    words::closest(word, Op::ALL.iter().map(|op| op.word())),
                    format!("los pasos son: {}", Op::names()),
                )
            };
            self.error_help(line.word.pos, format!("no conozco el paso `{word}`"), help);
            return None;
        };
        let mut args = line.args.as_slice();
        let mut source = None;
        if op.takes_source() {
            match args.first() {
                Some(Arg::Word(name, None)) if chain::Source::from_word(&name.value).is_some() => {
                    source = chain::Source::from_word(&name.value);
                    args = &args[1..];
                }
                _ => {
                    self.error_help(
                        line.word.pos.after(),
                        format!("`{word}` necesita otra fuente"),
                        format!("por ejemplo: `{word} ruido`"),
                    );
                    return None;
                }
            }
        }
        let mut color = None;
        if op == Op::Color
            && let Some(Arg::Word(name, None)) = args.first()
            && let Some(named) = Color::from_word(&name.value)
        {
            color = Some(named);
            args = &args[1..];
        }
        Some(chain::Step {
            op,
            source,
            color,
            args: self.values(args, op.params(), &line.word)?,
        })
    }

    /// Un valor por parámetro; los que no se escriben toman su valor por
    /// defecto.
    fn values(
        &mut self,
        args: &[Arg],
        params: &[(&str, f32)],
        word: &Spanned<String>,
    ) -> Option<Vec<Value>> {
        if let Some(extra) = args.get(params.len()) {
            let msg = if params.is_empty() {
                format!("`{}` no lleva valores", word.value)
            } else {
                let names: Vec<&str> = params.iter().map(|(name, _)| *name).collect();
                let list = match names.split_last() {
                    Some((last, [])) => last.to_string(),
                    Some((last, rest)) => format!("{} y {last}", rest.join(", ")),
                    None => String::new(),
                };
                let count = match params.len() {
                    1 => "1 valor".to_string(),
                    n => format!("{n} valores"),
                };
                format!("`{}` lleva como mucho {count}: {list}", word.value)
            };
            self.error(arg_pos(extra), msg);
            return None;
        }
        let mut values = Vec::with_capacity(params.len());
        for (i, (_, default)) in params.iter().enumerate() {
            values.push(match args.get(i) {
                None => Value::Fixed(*default),
                Some(Arg::Number(n)) => Value::Fixed(n.value as f32),
                Some(Arg::Steps(steps, _)) => {
                    Value::Steps(steps.iter().map(|s| s.value as f32).collect())
                }
                Some(Arg::Word(name, factor)) => {
                    let known = self.by_name.contains_key(&name.value)
                        || matches!(name.value.as_str(), "kick" | "snare" | "hat");
                    if !known {
                        self.error_help(
                            name.pos,
                            format!("`{}` no es un número ni una pista", name.value),
                            "un valor es un número, un patrón como `[4 6 8]` o una pista \
                             como `kick*0.2`",
                        );
                        return None;
                    }
                    Value::Track {
                        track: self.track(name)?,
                        scale: factor.as_ref().map_or(1.0, |f| f.value as f32),
                    }
                }
            });
        }
        Some(values)
    }

    /// Lo que dibuja una pista según una línea de `ver`.
    fn look(&mut self, line: &VisualLine) -> Option<Look> {
        let word = &line.shape.value;
        let text = line.text.as_ref().map(|t| t.value.as_str());
        let Some(shape) = Shape::from_word(word, text) else {
            let help = if Scene::from_word(word).is_some() {
                format!(
                    "`{word}` es un fondo de sección; una pista usa {}",
                    Shape::NAMES
                )
            } else {
                words::suggest(
                    words::closest(word, Shape::WORDS.into_iter().chain(["texto", "nada"])),
                    format!("una pista usa {}", Shape::NAMES),
                )
            };
            self.error_help(
                line.shape.pos,
                format!("no conozco la forma `{word}`"),
                help,
            );
            return None;
        };
        Some(Look {
            shape,
            color: self.color(line)?,
        })
    }

    /// El fondo de una sección según una línea de `ver`.
    fn backdrop(&mut self, line: &VisualLine) -> Option<Backdrop> {
        let word = &line.shape.value;
        let Some(scene) = Scene::from_word(word) else {
            let help = if Shape::from_word(word, Some("")).is_some() {
                format!("`{word}` es para una pista; un fondo es {}", Scene::NAMES)
            } else {
                words::suggest(
                    words::closest(word, Scene::WORDS.into_iter().chain(["nada"])),
                    format!("un fondo es {}", Scene::NAMES),
                )
            };
            self.error_help(
                line.shape.pos,
                format!("no conozco el fondo `{word}`"),
                help,
            );
            return None;
        };
        Some(Backdrop {
            scene,
            color: self.color(line)?,
        })
    }

    /// El color de una línea de `ver`: `Some(None)` si no lleva, `None` si
    /// no se entiende.
    fn color(&mut self, line: &VisualLine) -> Option<Option<Color>> {
        let Some(word) = &line.color else {
            return Some(None);
        };
        match Color::from_word(&word.value) {
            Some(color) => Some(Some(color)),
            None => {
                self.error_help(
                    word.pos,
                    format!("`{}` no es un color", word.value),
                    words::suggest(
                        words::closest(&word.value, words::of(Kind::Color)),
                        format!("usa {}", Color::NAMES),
                    ),
                );
                None
            }
        }
    }
}

fn atom_kinds(steps: &[Step], hits: &mut bool, notes: &mut bool) {
    for s in steps {
        match s {
            Step::Atom(a) => match a.value {
                Atom::Note(_) => *notes = true,
                Atom::Rest => {}
                _ => *hits = true,
            },
            Step::Group(inner) | Step::Alt(inner) => atom_kinds(inner, hits, notes),
            Step::Repeat(inner, _) => atom_kinds(std::slice::from_ref(inner), hits, notes),
        }
    }
}

/// Los trozos de un patrón, con su posición para señalar el que sobre.
fn slice_atoms(steps: &[Step], out: &mut Vec<Spanned<u8>>) {
    for s in steps {
        match s {
            Step::Atom(a) => {
                if let Atom::Slice(i) = a.value {
                    out.push(Spanned {
                        value: i,
                        pos: a.pos,
                    });
                }
            }
            Step::Group(inner) | Step::Alt(inner) => slice_atoms(inner, out),
            Step::Repeat(inner, _) => slice_atoms(std::slice::from_ref(inner), out),
        }
    }
}

fn arg_pos(arg: &Arg) -> Pos {
    match arg {
        Arg::Number(n) => n.pos,
        Arg::Steps(_, pos) => *pos,
        Arg::Word(name, _) => name.pos,
    }
}

/// `a, b o c`.
fn join_or(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} o {last}", rest.join(", ")),
    }
}
