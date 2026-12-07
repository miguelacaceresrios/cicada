//! Vocabulario de las visuales: qué forma toma cada pista, qué fondo tiene
//! cada sección y en qué color. Las palabras admiten género y número
//! (`onda roja`, `rayos rojos`) y la tilde es opcional (`túnel` o `tunel`).

use serde::Serialize;

/// Cómo se ve una pista: lo que dibuja cada vez que suena.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    /// Un anillo que se abre desde el centro.
    Onda,
    /// Un golpe de cámara.
    Zoom,
    /// Bandas de la imagen que se desplazan.
    Corte,
    /// Puntos de luz por toda la pantalla.
    Chispas,
    /// Un aro que brilla al sonar.
    Anillo,
    /// Toda la imagen plegada en espejos que giran.
    Caleidoscopio,
    /// La imagen se derrite y ondula.
    Liquido,
    /// Una espiral hipnótica que gira y cambia de color.
    Espiral,
    /// Manchas de color psicodélico en movimiento.
    Plasma,
    /// Pétalos que se abren y rotan alrededor del centro.
    Mandala,
    /// Una palabra que entra de golpe.
    Texto(String),
    /// No se dibuja.
    Nada,
}

impl Shape {
    /// Las formas que se escriben con una sola palabra, en orden. `texto`
    /// necesita además sus comillas.
    pub const WORDS: [&str; 10] = [
        "onda",
        "zoom",
        "corte",
        "chispas",
        "anillo",
        "caleidoscopio",
        "liquido",
        "espiral",
        "plasma",
        "mandala",
    ];

    pub const NAMES: &str = "onda, zoom, corte, chispas, anillo, caleidoscopio, liquido, \
                             espiral, plasma, mandala, texto \"…\" o nada";

    /// `text` es el texto entre comillas, que solo lleva `texto`.
    pub fn from_word(word: &str, text: Option<&str>) -> Option<Shape> {
        Some(match word {
            "onda" | "ondas" => Shape::Onda,
            "zoom" => Shape::Zoom,
            "corte" | "cortes" => Shape::Corte,
            "chispas" | "chispa" => Shape::Chispas,
            "anillo" | "anillos" => Shape::Anillo,
            "caleidoscopio" | "calidoscopio" => Shape::Caleidoscopio,
            "liquido" | "líquido" => Shape::Liquido,
            "espiral" | "espirales" => Shape::Espiral,
            "plasma" => Shape::Plasma,
            "mandala" | "mandalas" => Shape::Mandala,
            "texto" => Shape::Texto(text?.to_string()),
            "nada" => Shape::Nada,
            _ => return None,
        })
    }
}

/// El fondo de una sección.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Scene {
    Tunel,
    Rejilla,
    Rayos,
    Niebla,
    /// Un fractal que gira y respira, en colores de luz negra.
    Fractal,
    /// Un vuelo por una nebulosa fractal en 3D.
    Hiperespacio,
    /// La flor de la vida: geometría sagrada en capas que giran.
    Flor,
    /// Un túnel cubierto de fractales hacia el que se cae.
    Portal,
    /// Manchas de aceite y tinta que se mezclan, como en un light show.
    Aceite,
    /// Un vuelo entre infinitos cubos de neón que giran.
    Cubos,
    /// Anillos y rayas que se interfieren: op-art que marea.
    Hipnosis,
    Nada,
}

impl Scene {
    /// Los fondos que dibujan algo, en orden.
    pub const WORDS: [&str; 11] = [
        "tunel",
        "rejilla",
        "rayos",
        "niebla",
        "fractal",
        "hiperespacio",
        "flor",
        "portal",
        "aceite",
        "cubos",
        "hipnosis",
    ];

    pub const NAMES: &str = "tunel, rejilla, rayos, niebla, fractal, hiperespacio, flor,                              portal, aceite, cubos, hipnosis o nada";

    pub fn from_word(word: &str) -> Option<Scene> {
        Some(match word {
            "tunel" | "túnel" => Scene::Tunel,
            "rejilla" => Scene::Rejilla,
            "rayos" | "rayo" => Scene::Rayos,
            "niebla" => Scene::Niebla,
            "fractal" | "fractales" => Scene::Fractal,
            "hiperespacio" => Scene::Hiperespacio,
            "flor" | "geometria" | "geometría" => Scene::Flor,
            "portal" => Scene::Portal,
            "aceite" => Scene::Aceite,
            "cubos" | "cubo" => Scene::Cubos,
            "hipnosis" => Scene::Hipnosis,
            "nada" => Scene::Nada,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Color {
    Rojo,
    Naranja,
    Amarillo,
    Verde,
    Cian,
    Azul,
    Violeta,
    Rosa,
    Blanco,
}

impl Color {
    pub const NAMES: &str = "rojo, naranja, amarillo, verde, cian, azul, violeta, rosa o blanco";

    pub fn from_word(word: &str) -> Option<Color> {
        Some(match word {
            "rojo" | "roja" | "rojos" | "rojas" => Color::Rojo,
            "naranja" | "naranjas" => Color::Naranja,
            "amarillo" | "amarilla" | "amarillos" | "amarillas" => Color::Amarillo,
            "verde" | "verdes" => Color::Verde,
            "cian" => Color::Cian,
            "azul" | "azules" => Color::Azul,
            "violeta" | "violetas" => Color::Violeta,
            "rosa" | "rosas" => Color::Rosa,
            "blanco" | "blanca" | "blancos" | "blancas" => Color::Blanco,
            _ => return None,
        })
    }
}

/// Lo que dibuja una pista y en qué color; sin color, el de su tipo.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Look {
    pub shape: Shape,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
}

/// El fondo de una sección y su color; sin color, el del fondo.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Backdrop {
    pub scene: Scene,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
}

/// ¿Es `word` una forma o un fondo? Así se distingue `ver rayos` (el fondo
/// de la sección) de `ver kick onda` (una pista).
pub fn is_visual_word(word: &str) -> bool {
    Shape::from_word(word, Some("")).is_some() || Scene::from_word(word).is_some()
}
