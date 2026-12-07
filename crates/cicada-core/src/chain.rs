//! Cadenas de visuales, a la manera de Hydra (lo que usa Strudel): una fuente
//! y, línea a línea, transformaciones, color, mezclas y eco.
//!
//! ```text
//! visual drop:
//!   rayas 20             # fuente
//!   caleido [4 6 8 12]   # un valor por paso del ciclo
//!   gira kick*0.2        # gira cuando pega el kick
//!   color violeta
//!   eco 0.9
//! ```
//!
//! Cualquier número puede ser fijo, un patrón o lo que pega una pista. El
//! núcleo solo valida y resuelve nombres; el motor visual convierte la cadena
//! en un shader.

use serde::Serialize;

use crate::visual::{Color, Scene};

/// Un número que puede moverse con la música.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Value {
    Fixed(f32),
    /// Un valor por paso del ciclo: `[4 6 8 12]`.
    Steps(Vec<f32>),
    /// Lo que pega una pista ahora, de 0 a 1, por un factor: `kick*0.2`.
    Track {
        track: usize,
        scale: f32,
    },
}

/// Lo que dibuja algo desde cero: la primera línea de una cadena, o lo que se
/// mezcla con ella en `suma`, `ondula`…
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Rayas,
    Ruido,
    Celdas,
    Forma,
    Degradado,
    /// Uno de los fondos de siempre, usado como fuente: `portal`, `flor`…
    Fondo(Scene),
}

impl Source {
    pub fn from_word(word: &str) -> Option<Source> {
        Some(match word {
            "rayas" => Source::Rayas,
            "ruido" => Source::Ruido,
            "celdas" => Source::Celdas,
            "forma" | "formas" => Source::Forma,
            "degradado" => Source::Degradado,
            other => Source::Fondo(Scene::from_word(other).filter(|s| *s != Scene::Nada)?),
        })
    }

    /// Sus parámetros, con nombre y valor por defecto.
    pub fn params(self) -> &'static [(&'static str, f32)] {
        match self {
            Source::Rayas => &[("frecuencia", 20.0), ("velocidad", 0.1)],
            Source::Ruido => &[("escala", 4.0), ("velocidad", 0.2)],
            Source::Celdas => &[("escala", 5.0), ("velocidad", 0.3)],
            Source::Forma => &[("lados", 3.0), ("tamaño", 0.3)],
            Source::Degradado => &[("velocidad", 0.1)],
            Source::Fondo(_) => &[],
        }
    }
}

/// Un paso de la cadena que no es la fuente.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Op {
    // Mueven la imagen.
    Gira,
    Zoom,
    Repite,
    Caleido,
    Pixel,
    Desliza,
    Ondula,
    // Cambian el color.
    Color,
    Tono,
    Satura,
    Contraste,
    Brillo,
    Invierte,
    // Mezclan otra fuente.
    Suma,
    Mezcla,
    Multiplica,
    Diferencia,
    /// La imagen se mezcla con su frame anterior: estelas.
    Eco,
}

impl Op {
    pub const ALL: [Op; 18] = [
        Op::Gira,
        Op::Zoom,
        Op::Repite,
        Op::Caleido,
        Op::Pixel,
        Op::Desliza,
        Op::Ondula,
        Op::Color,
        Op::Tono,
        Op::Satura,
        Op::Contraste,
        Op::Brillo,
        Op::Invierte,
        Op::Suma,
        Op::Mezcla,
        Op::Multiplica,
        Op::Diferencia,
        Op::Eco,
    ];

    pub fn word(self) -> &'static str {
        match self {
            Op::Gira => "gira",
            Op::Zoom => "zoom",
            Op::Repite => "repite",
            Op::Caleido => "caleido",
            Op::Pixel => "pixel",
            Op::Desliza => "desliza",
            Op::Ondula => "ondula",
            Op::Color => "color",
            Op::Tono => "tono",
            Op::Satura => "satura",
            Op::Contraste => "contraste",
            Op::Brillo => "brillo",
            Op::Invierte => "invierte",
            Op::Suma => "suma",
            Op::Mezcla => "mezcla",
            Op::Multiplica => "multiplica",
            Op::Diferencia => "diferencia",
            Op::Eco => "eco",
        }
    }

    pub fn from_word(word: &str) -> Option<Op> {
        Op::ALL.into_iter().find(|op| op.word() == word)
    }

    /// Si va seguido del nombre de otra fuente: `suma ruido 0.3`.
    pub fn takes_source(self) -> bool {
        matches!(
            self,
            Op::Ondula | Op::Suma | Op::Mezcla | Op::Multiplica | Op::Diferencia
        )
    }

    /// Si mueve la imagen en vez de cambiar su color: se aplica antes de
    /// dibujar la fuente.
    pub fn moves(self) -> bool {
        matches!(
            self,
            Op::Gira | Op::Zoom | Op::Repite | Op::Caleido | Op::Pixel | Op::Desliza | Op::Ondula
        )
    }

    /// Sus parámetros, con nombre y valor por defecto.
    pub fn params(self) -> &'static [(&'static str, f32)] {
        match self {
            Op::Gira => &[("vueltas", 0.0), ("velocidad", 0.05)],
            Op::Zoom => &[("cantidad", 0.5)],
            Op::Repite => &[("x", 3.0), ("y", 3.0)],
            Op::Caleido => &[("lados", 6.0)],
            Op::Pixel => &[("tamaño", 40.0)],
            Op::Desliza => &[("x", 0.05), ("y", 0.0)],
            Op::Ondula => &[("cantidad", 0.1)],
            Op::Color => &[("rojo", 1.0), ("verde", 1.0), ("azul", 1.0)],
            Op::Tono => &[("cantidad", 0.1)],
            Op::Satura => &[("cantidad", 2.0)],
            Op::Contraste => &[("cantidad", 1.5)],
            Op::Brillo => &[("cantidad", 0.2)],
            Op::Invierte => &[],
            Op::Suma | Op::Mezcla => &[("cantidad", 0.5)],
            Op::Multiplica | Op::Diferencia => &[("cantidad", 1.0)],
            Op::Eco => &[("cantidad", 0.9), ("zoom", 0.02), ("giro", 0.0)],
        }
    }

    pub fn names() -> String {
        let words: Vec<&str> = Op::ALL.iter().map(|op| op.word()).collect();
        words.join(", ")
    }
}

/// Un paso ya resuelto: su operación, la fuente que mezcla si la lleva, y un
/// valor por parámetro (los que no se escriben toman su valor por defecto).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Step {
    pub op: Op,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<Source>,
    /// Para `color violeta`: el color con nombre, en vez de rojo, verde y azul.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    pub args: Vec<Value>,
}

/// Una cadena entera: la fuente con sus valores y los pasos que la siguen.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Chain {
    pub source: Source,
    pub args: Vec<Value>,
    pub steps: Vec<Step>,
}

pub const SOURCE_NAMES: &str = "rayas, ruido, celdas, forma, degradado o un fondo como portal";
