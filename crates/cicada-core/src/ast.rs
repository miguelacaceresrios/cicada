//! Árbol sintáctico: lo que el usuario escribió, con posiciones, sin validar.

use serde::Serialize;

use crate::diag::{Pos, Spanned};

#[derive(Clone, Debug, PartialEq)]
pub struct File {
    pub items: Vec<Item>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    /// `bpm 195`
    Setting {
        name: Spanned<String>,
        value: Spanned<f64>,
    },
    /// `title "Nombre"`
    Meta {
        name: Spanned<String>,
        value: Spanned<String>,
    },
    /// `import "paleta.cicada"`
    Import(Spanned<String>),
    /// `bass = synth saw gain 0.8`
    Sound(SoundDecl),
    /// `drop 16:` seguido de líneas indentadas
    Section(SectionDecl),
    /// Patrón fuera de cualquier sección: suena en toda la pieza.
    Pattern(PatternLine),
    /// `ver kick onda roja` o `ver drop rayos`, fuera de las secciones.
    Visual(VisualLine),
    /// `visual drop:` seguido de una cadena, un paso por línea.
    Chain(ChainDecl),
}

/// Una cadena de visuales para una sección (o `todo`).
#[derive(Clone, Debug, PartialEq)]
pub struct ChainDecl {
    pub target: Spanned<String>,
    pub lines: Vec<ChainLine>,
}

/// Un paso: `caleido [4 6 8]`, `suma ruido 0.3`, `gira kick*0.2`.
#[derive(Clone, Debug, PartialEq)]
pub struct ChainLine {
    pub word: Spanned<String>,
    pub args: Vec<Arg>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    Number(Spanned<f64>),
    /// `[4 6 8 12]`: un valor por paso del ciclo. `Pos` es la del `[`.
    Steps(Vec<Spanned<f64>>, Pos),
    /// Una pista, una fuente o un color. `kick*0.2` lleva factor.
    Word(Spanned<String>, Option<Spanned<f64>>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct SoundDecl {
    pub track: Spanned<String>,
    pub source: Spanned<Source>,
    /// El estilo tras un kick, snare o hat: `kick hardstyle`, `snare clap`.
    pub style: Option<Spanned<String>>,
    pub mods: Vec<Modifier>,
    /// Paleta de donde viene; `None` en el archivo principal.
    pub file: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    Kick,
    Snare,
    Hat,
    Synth(Wave),
    Sample(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Wave {
    Saw,
    Square,
    Sine,
    Triangle,
    /// Cuadrada estrecha: más nasal que `square`.
    Pulse,
    Noise,
    /// El hoover de rave: sierras desafinadas que caen al empezar la nota.
    Hoover,
    /// Dos sierras casi iguales que se baten: el bajo grueso que se mueve.
    Reese,
    /// Sierra con un filtro resonante que se cierra en cada nota: la 303.
    Acid,
}

impl Wave {
    pub const NAMES: &[&str] = &[
        "saw", "square", "sine", "triangle", "pulse", "noise", "hoover", "reese", "acid",
    ];

    pub fn from_name(name: &str) -> Option<Wave> {
        Some(match name {
            "saw" => Wave::Saw,
            "square" => Wave::Square,
            "sine" => Wave::Sine,
            "triangle" => Wave::Triangle,
            "pulse" => Wave::Pulse,
            "noise" => Wave::Noise,
            "hoover" => Wave::Hoover,
            "reese" => Wave::Reese,
            "acid" => Wave::Acid,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SectionDecl {
    pub name: Spanned<String>,
    pub cycles: Spanned<f64>,
    pub energy: Option<Spanned<f64>>,
    pub patterns: Vec<PatternLine>,
    pub visuals: Vec<VisualLine>,
}

/// `ver kick onda roja`. Dentro de una sección la pista es opcional: `ver
/// rayos` cambia el fondo de esa sección.
#[derive(Clone, Debug, PartialEq)]
pub struct VisualLine {
    /// La pista o la sección; `None` para el fondo de la sección donde está.
    pub target: Option<Spanned<String>>,
    pub shape: Spanned<String>,
    /// Lo que dice `texto "GABBER"`.
    pub text: Option<Spanned<String>>,
    pub color: Option<Spanned<String>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PatternLine {
    pub track: Spanned<String>,
    pub steps: Vec<Step>,
    pub mods: Vec<Modifier>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Atom(Spanned<Atom>),
    /// `[a b c]`: ocupa un paso y lo subdivide.
    Group(Vec<Step>),
    /// `a*n`: repite `a` n veces dentro de su paso.
    Repeat(Box<Step>, u32),
    /// `<a b c>`: ocupa un paso, y en cada ciclo suena el siguiente.
    Alt(Vec<Step>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Atom {
    Hit,
    Accent,
    Maybe,
    Rest,
    Note(u8),
    /// Un trozo de un sample troceado: `0`, `1`, `2`…
    Slice(u8),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Modifier {
    pub name: Spanned<String>,
    pub value: Spanned<f64>,
}
