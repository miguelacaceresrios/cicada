//! Qué dibuja cada pista y qué fondo tiene cada sección: lo que diga el
//! código con `ver` y, donde no diga nada, lo que toca según el sonido. Así
//! cada pista que se escribe se ve, aunque nadie haya escrito `ver`.

use cicada_core::chain::{Chain, Op, Value};
use cicada_core::visual::{Color, Scene, Shape};
use cicada_core::{EventKind, Program, Rational, SectionKind};

use crate::palette::{Rgb, color_rgb};
use crate::timeline::Role;

/// Lo que se pinta de una pista en una sección, ya resuelto.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawn {
    pub shape: Shape,
    pub color: Rgb,
}

/// El fondo de una sección, ya resuelto.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stage {
    pub scene: Scene,
    pub color: Rgb,
    /// El segundo color, el que contrasta: lo usan los fondos para sus
    /// brillos.
    pub accent: Rgb,
    /// Si el fondo es una cadena de `visual`, su índice en `Looks::chains`;
    /// entonces `scene` no cuenta.
    pub chain: Option<usize>,
}

pub struct Looks {
    /// Lo que dibuja cada pista en cada sección: `[sección][pista]`.
    pub tracks: Vec<Vec<Drawn>>,
    /// Si la pista suena en esa sección: `[sección][pista]`. Lo que dibuja
    /// una pista que no suena ahí no se pinta.
    pub present: Vec<Vec<bool>>,
    pub stages: Vec<Stage>,
    /// Las cadenas distintas de la pieza: una función del shader para cada una.
    pub chains: Vec<Chain>,
    /// El eco de cada sección: cuánto dura, cuánto se acerca y cuánto gira.
    pub echoes: Vec<Option<[Value; 3]>>,
    /// La nota típica de cada pista, de 0 a 1; la de un anillo antes de que
    /// suene la primera.
    pub register: Vec<f32>,
    /// La semilla visual de la pieza: de ella salen los fondos, la paleta y
    /// los cambios de cámara que no dice el código.
    pub seed: u64,
}

/// Paletas de luz negra: cada pieza toma una, según su semilla, y sus
/// secciones van rotando entre los tres colores.
const PALETTES: [[Rgb; 3]; 8] = [
    // ácido: lima, magenta, cian
    [[0.55, 1.0, 0.08], [1.0, 0.1, 0.75], [0.1, 0.85, 1.0]],
    // hakken: rojo, amarillo, violeta
    [[1.0, 0.08, 0.06], [1.0, 0.82, 0.12], [0.6, 0.25, 1.0]],
    // rave: violeta, naranja, cian
    [[0.55, 0.2, 1.0], [1.0, 0.45, 0.05], [0.1, 0.9, 1.0]],
    // tóxico: amarillo, rosa, azul
    [[1.0, 0.85, 0.1], [1.0, 0.22, 0.65], [0.25, 0.45, 1.0]],
    // hielo: cian, rosa, lila
    [[0.1, 0.9, 1.0], [1.0, 0.25, 0.6], [0.75, 0.6, 1.0]],
    // infierno: naranja, rojo rosado, violeta
    [[1.0, 0.4, 0.02], [1.0, 0.05, 0.35], [0.45, 0.15, 1.0]],
    // jungla: verde, naranja, magenta
    [[0.2, 1.0, 0.35], [1.0, 0.5, 0.05], [0.95, 0.15, 0.9]],
    // mar: azul, turquesa, amarillo
    [[0.2, 0.35, 1.0], [0.1, 1.0, 0.75], [1.0, 0.9, 0.2]],
];

/// Los fondos entre los que elige cada tipo de sección si el código no dice
/// el suyo. La pieza no repite fondo mientras queden.
fn scene_pool(kind: SectionKind) -> &'static [Scene] {
    match kind {
        SectionKind::Intro | SectionKind::Outro => &[
            Scene::Tunel,
            Scene::Flor,
            Scene::Niebla,
            Scene::Aceite,
            Scene::Hipnosis,
        ],
        SectionKind::Build => &[
            Scene::Rejilla,
            Scene::Portal,
            Scene::Tunel,
            Scene::Cubos,
            Scene::Hipnosis,
        ],
        SectionKind::Drop => &[
            Scene::Rayos,
            Scene::Fractal,
            Scene::Hiperespacio,
            Scene::Portal,
            Scene::Cubos,
            Scene::Aceite,
        ],
        SectionKind::Break => &[Scene::Niebla, Scene::Flor, Scene::Aceite, Scene::Hipnosis],
        SectionKind::Main | SectionKind::Custom => &[
            Scene::Tunel,
            Scene::Rayos,
            Scene::Fractal,
            Scene::Flor,
            Scene::Portal,
            Scene::Aceite,
            Scene::Cubos,
            Scene::Hipnosis,
        ],
    }
}

/// Un paso de splitmix64: mezcla bien con muy poco.
pub(crate) fn mix(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// La semilla visual: la de la pieza, más su título y los nombres de sus
/// pistas y secciones, para que dos piezas con la misma `seed` no se vean
/// igual.
fn piece_seed(program: &Program) -> u64 {
    let mut h = mix(program.seed);
    let names = program
        .title
        .iter()
        .chain(program.tracks.iter().map(|t| &t.name))
        .chain(program.sections.iter().map(|s| &s.name));
    for name in names {
        for b in name.bytes() {
            h = mix(h ^ b as u64);
        }
    }
    h
}

/// Formas que van tomando los synths agudos que no dicen la suya.
const TRIPS: [Shape; 4] = [
    Shape::Caleidoscopio,
    Shape::Espiral,
    Shape::Mandala,
    Shape::Plasma,
];

/// Por debajo de esta nota (C3) un synth es un bajo, y un bajo derrite la
/// imagen.
const BASS: u8 = 48;

impl Looks {
    pub fn new(program: &Program) -> Looks {
        let median = median_notes(program);
        let seed = piece_seed(program);
        let palette = PALETTES[(seed % PALETTES.len() as u64) as usize];
        let (mut melodic, mut trips) = (0, (seed >> 8) as usize % TRIPS.len());
        let automatic: Vec<Drawn> = program
            .tracks
            .iter()
            .zip(&median)
            .map(|(track, note)| {
                let (shape, color) = match Role::of(track) {
                    Role::Kick => (Shape::Onda, palette[1]),
                    Role::Snare => (Shape::Corte, color_rgb(Color::Blanco)),
                    Role::Hat => (Shape::Chispas, palette[2]),
                    Role::Melodic => {
                        let color = palette[melodic % palette.len()];
                        melodic += 1;
                        match note {
                            Some(n) if *n < BASS => (Shape::Liquido, color),
                            _ => {
                                trips += 1;
                                (TRIPS[(trips - 1) % TRIPS.len()].clone(), color)
                            }
                        }
                    }
                };
                Drawn { shape, color }
            })
            .collect();

        let tracks = program
            .sections
            .iter()
            .map(|section| {
                program
                    .tracks
                    .iter()
                    .enumerate()
                    .map(|(i, track)| {
                        // Lo que diga la sección gana a lo que se diga para
                        // toda la pieza.
                        let written = section
                            .looks
                            .iter()
                            .rev()
                            .find(|(t, _)| *t == i)
                            .map(|(_, look)| look)
                            .or(track.look.as_ref());
                        match written {
                            Some(look) => Drawn {
                                shape: look.shape.clone(),
                                color: look.color.map_or(automatic[i].color, color_rgb),
                            },
                            None => automatic[i].clone(),
                        }
                    })
                    .collect()
            })
            .collect();

        let present = program
            .sections
            .iter()
            .map(|section| {
                (0..program.tracks.len())
                    .map(|i| section.layers.iter().any(|l| l.track == i))
                    .collect()
            })
            .collect();

        let mut chains: Vec<Chain> = Vec::new();
        let mut used: Vec<Scene> = Vec::new();
        let stages = program
            .sections
            .iter()
            .enumerate()
            .map(|(i, section)| {
                let scene = section.backdrop.map_or_else(
                    || pick_scene(section.kind, &used, mix(seed ^ i as u64)),
                    |b| b.scene,
                );
                used.push(scene);
                let k = i + (seed >> 16) as usize % 3;
                let color = section
                    .backdrop
                    .and_then(|b| b.color)
                    .map_or(palette[k % 3], color_rgb);
                let accent = palette[(k + 1) % 3];
                // Dos secciones con la misma cadena comparten función.
                let chain = section.chain.as_ref().map(|chain| {
                    chains.iter().position(|c| c == chain).unwrap_or_else(|| {
                        chains.push(chain.clone());
                        chains.len() - 1
                    })
                });
                Stage {
                    scene,
                    color,
                    accent,
                    chain,
                }
            })
            .collect();
        let echoes = program
            .sections
            .iter()
            .map(|section| {
                let written = section
                    .chain
                    .as_ref()
                    .and_then(|c| c.steps.iter().rfind(|s| s.op == Op::Eco));
                match written {
                    Some(echo) => Some([
                        echo.args[0].clone(),
                        echo.args[1].clone(),
                        echo.args[2].clone(),
                    ]),
                    // Los drops dejan estela aunque el código no la pida.
                    None if section.chain.is_none()
                        && (section.kind == SectionKind::Drop || section.energy >= 0.85) =>
                    {
                        Some(DROP_ECHO.map(Value::Fixed))
                    }
                    None => None,
                }
            })
            .collect();

        Looks {
            tracks,
            present,
            stages,
            chains,
            echoes,
            register: median
                .iter()
                .map(|note| note.map_or(0.3, |n| n as f32 / 127.0))
                .collect(),
            seed,
        }
    }
}

/// La estela de los drops sin eco escrito: cuánto queda del frame anterior,
/// cuánto se acerca y cuánto gira, por frame a 60 fps.
const DROP_ECHO: [f32; 3] = [0.65, 0.008, 0.001];

/// Un fondo para la sección: de su lista, uno que la pieza no haya usado
/// todavía; si ya salieron todos, uno distinto del de la sección anterior.
fn pick_scene(kind: SectionKind, used: &[Scene], roll: u64) -> Scene {
    let pool = scene_pool(kind);
    let fresh: Vec<Scene> = pool.iter().copied().filter(|s| !used.contains(s)).collect();
    let options = if fresh.is_empty() {
        pool.iter()
            .copied()
            .filter(|s| used.last() != Some(s))
            .collect()
    } else {
        fresh
    };
    options[(roll % options.len() as u64) as usize]
}

/// El color de cada fondo si el código no dice otro.
pub(crate) fn scene_color(scene: Scene) -> Color {
    match scene {
        Scene::Niebla => Color::Azul,
        Scene::Fractal | Scene::Hiperespacio | Scene::Flor | Scene::Portal => Color::Violeta,
        _ => Color::Rojo,
    }
}

/// La nota mediana de cada pista, o `None` si no toca notas.
fn median_notes(program: &Program) -> Vec<Option<u8>> {
    let mut notes = vec![Vec::new(); program.tracks.len()];
    for event in program.query(Rational::ZERO, Rational::int(program.length())) {
        if let EventKind::Note { midi } = event.kind {
            notes[event.track].push(midi);
        }
    }
    notes
        .into_iter()
        .map(|mut n| {
            n.sort_unstable();
            n.get(n.len() / 2).copied()
        })
        .collect()
}
