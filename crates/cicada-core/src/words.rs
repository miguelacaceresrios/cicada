//! Las palabras del lenguaje y lo que hace cada una. De aquí salen el
//! resaltado del código, la ayuda que Studio enseña al pasar el ratón por
//! una palabra y las sugerencias de los errores («¿quisiste decir `saw`?»).
//!
//! Un test comprueba que está cada palabra que acepta el parser, así que una
//! palabra nueva no se puede quedar sin explicar.

/// Qué clase de palabra es, que dice también dónde se escribe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// `bpm 200`: un ajuste de toda la pieza, en su propia línea.
    Setting,
    /// `title`, `artist` e `import`.
    Piece,
    /// `energy`, dentro de una sección.
    Section,
    /// `kick`, `snare` y `hat`: existen sin declararlos.
    Hit,
    /// Lo que va tras el `=`: `synth` o `sample`.
    Sound,
    /// La onda de un `synth`.
    Wave,
    /// El estilo de un golpe: `kick hardstyle`.
    Style,
    /// `gain`, `dist`, `pan` y `prob`.
    Voice,
    /// La forma del sonido: `attack`, `decay`, `tune`…
    Tone,
    Effect,
    /// Qué parte de un `sample` suena y cómo.
    Sample,
    /// `ver` y `visual`.
    Visual,
    /// Lo que dibuja una pista.
    Shape,
    /// El fondo de una sección.
    Scene,
    Color,
    /// Una fuente o un paso de una cadena de visuales.
    Chain,
}

impl Kind {
    /// Dónde se escribe, para la ayuda.
    pub fn place(self) -> &'static str {
        match self {
            Kind::Setting => "Ajuste de la pieza, en su propia línea.",
            Kind::Piece => "Dato de la pieza, en su propia línea.",
            Kind::Section => "Dentro de una sección.",
            Kind::Hit => "Golpe: se usa sin declararlo.",
            Kind::Sound => "Tras el `=` de una declaración.",
            Kind::Wave => "Onda de `synth`, tras el `=`.",
            Kind::Style => "Estilo de golpe, tras el `=`.",
            Kind::Voice => "En la declaración o en una línea de patrón.",
            Kind::Tone => "Solo en la declaración del sonido.",
            Kind::Effect => "Solo en la declaración; suenan en el orden en que se escriben.",
            Kind::Sample => "Solo en la declaración de un `sample`.",
            Kind::Visual => "Visuales.",
            Kind::Shape => "Forma de una pista, con `ver`.",
            Kind::Scene => "Fondo de una sección, con `ver` o en una cadena.",
            Kind::Color => "Color, con `ver` o con el paso `color`.",
            Kind::Chain => "Cadena de visuales, en un bloque `visual`.",
        }
    }

    /// Si se colorea como palabra clave. Los golpes no, porque son también
    /// nombres de pista; las formas, los fondos y los colores tampoco, para
    /// que el código del vídeo siga viéndose como siempre.
    fn highlighted(self) -> bool {
        !matches!(self, Kind::Hit | Kind::Shape | Kind::Scene | Kind::Color)
    }
}

/// Una palabra del lenguaje.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Word {
    pub word: &'static str,
    pub kind: Kind,
    /// Qué hace, en una o dos frases.
    pub help: &'static str,
    /// Los valores que acepta el número que la sigue, si lleva.
    pub range: Option<(f64, f64)>,
    /// Si ese número tiene que ser entero.
    pub integer: bool,
}

const fn word(word: &'static str, kind: Kind, help: &'static str) -> Word {
    Word {
        word,
        kind,
        help,
        range: None,
        integer: false,
    }
}

const fn number(word: &'static str, kind: Kind, min: f64, max: f64, help: &'static str) -> Word {
    Word {
        word,
        kind,
        help,
        range: Some((min, max)),
        integer: false,
    }
}

const fn whole(word: &'static str, kind: Kind, min: f64, max: f64, help: &'static str) -> Word {
    Word {
        word,
        kind,
        help,
        range: Some((min, max)),
        integer: true,
    }
}

use Kind::*;

/// Todas las palabras, por familias.
pub const WORDS: &[Word] = &[
    // La pieza.
    number(
        "bpm",
        Setting,
        20.0,
        1000.0,
        "El tempo, en pulsos por minuto: de 20 a 1000 (por defecto 120). En un `sample`, el \
         tempo al que está grabado (20 a 400): se acelera o se frena hasta el de la pieza.",
    ),
    whole(
        "seed",
        Setting,
        0.0,
        f64::INFINITY,
        "La semilla del azar: con la misma, cada `?` cae siempre igual. Cámbiala para oír otra \
         tirada.",
    ),
    whole(
        "beats",
        Setting,
        1.0,
        32.0,
        "Pulsos por ciclo: lo que dura un compás, de 1 a 32 (por defecto 4).",
    ),
    whole(
        "length",
        Setting,
        1.0,
        10_000.0,
        "Cuántos ciclos dura la pieza si no tiene secciones (por defecto 8).",
    ),
    number(
        "master",
        Setting,
        0.0,
        1.0,
        "El nivel de salida, después del limitador, de 0 a 1: `master 0.5` son 6 dB menos.",
    ),
    word("title", Piece, "El título: sale en la cabecera del vídeo."),
    word(
        "artist",
        Piece,
        "Quién la firma: sale en la cabecera del vídeo.",
    ),
    word(
        "import",
        Piece,
        "Trae los sonidos de otro archivo, una paleta: `import \"paleta.cicada\"`.",
    ),
    number(
        "energy",
        Section,
        0.0,
        1.0,
        "La energía de la sección, de 0 a 1 (por defecto 0.5): las visuales van más rápidas y \
         más fuertes.",
    ),
    // Los sonidos.
    word(
        "kick",
        Hit,
        "El bombo. Estilos: gabber (el de siempre), hardstyle, frenchcore, donk y techno.",
    ),
    word("snare", Hit, "La caja. Estilos: clap y rim."),
    word("hat", Hit, "El charles. Estilo: open."),
    word(
        "synth",
        Sound,
        "Un sintetizador: toca notas. Detrás va la onda: saw (la de por defecto), square, \
         pulse, sine, triangle, noise, hoover, reese o acid.",
    ),
    word(
        "sample",
        Sound,
        "Un audio entre comillas (wav, mp3, flac, ogg o m4a), relativo a la pieza: suena con \
         golpes, trozos o notas.",
    ),
    word("saw", Wave, "Sierra: brillante, la base de casi todo."),
    word("square", Wave, "Cuadrada: hueca."),
    word("pulse", Wave, "Cuadrada estrecha: nasal."),
    word("sine", Wave, "Senoidal: el sub más limpio."),
    word("triangle", Wave, "Triangular: suave, entre sine y square."),
    word("noise", Wave, "Ruido: barridos, subidas y golpes de aire."),
    word(
        "hoover",
        Wave,
        "El hoover de rave: cinco sierras desafinadas que caen en picado al empezar.",
    ),
    word(
        "reese",
        Wave,
        "Dos sierras que se baten: el bajo grueso que se mueve.",
    ),
    word(
        "acid",
        Wave,
        "Una 303: sierra con un filtro resonante que se abre en cada nota. Juega con `lpf`, \
         `res` y `env`.",
    ),
    word(
        "gabber",
        Style,
        "Kick seco y grave, para distorsionar. Es el de por defecto.",
    ),
    word(
        "hardstyle",
        Style,
        "Kick con la cola larga y afinada, y saturación propia.",
    ),
    word(
        "frenchcore",
        Style,
        "Kick muy corto y con mucho golpe, para 200 bpm o más.",
    ),
    word(
        "donk",
        Style,
        "Kick agudo, corto y con rebote: el «donk» del hard bass.",
    ),
    word("techno", Style, "Kick redondo y limpio."),
    word(
        "clap",
        Style,
        "Snare de tres palmadas muy seguidas y una cola de sala.",
    ),
    word("rim", Style, "Snare: un golpe agudo en el aro."),
    word("open", Style, "Hat abierto: más grave, y se queda sonando."),
    // Cómo suena una pista.
    number(
        "gain",
        Voice,
        0.0,
        4.0,
        "Volumen, de 0 a 4 (por defecto 1).",
    ),
    number("dist", Voice, 0.0, 1.0, "Saturación, de 0 a 1."),
    number(
        "pan",
        Voice,
        -1.0,
        1.0,
        "Posición estéreo: -1 a la izquierda, 0 en el centro, 1 a la derecha.",
    ),
    number(
        "prob",
        Voice,
        0.0,
        1.0,
        "Probabilidad de los golpes `?`, de 0 a 1 (por defecto 0.5).",
    ),
    number(
        "attack",
        Tone,
        0.0,
        4.0,
        "Synth: lo que tarda la nota en llegar arriba, en segundos (0 a 4).",
    ),
    number(
        "decay",
        Tone,
        0.005,
        4.0,
        "En un synth, lo que tarda en bajar hasta `sustain`; en un golpe, lo que dura su cola. \
         En segundos (0.005 a 4).",
    ),
    number(
        "sustain",
        Tone,
        0.0,
        1.0,
        "Synth: el nivel mientras la nota sigue, de 0 a 1. Con `decay` y sin `sustain`, 0: un \
         pluck.",
    ),
    number(
        "release",
        Tone,
        0.0,
        4.0,
        "Synth: lo que tarda en apagarse al soltar la nota, en segundos (0 a 4).",
    ),
    number(
        "tune",
        Tone,
        20.0,
        2000.0,
        "Golpes: afina el golpe, en hercios (20 a 2000): el grave del kick, el tono de la caja, \
         el brillo del hat.",
    ),
    whole(
        "voices",
        Tone,
        1.0,
        9.0,
        "Synth: osciladores por nota, de 1 a 9. Con varios y `detune`, un supersaw.",
    ),
    number(
        "detune",
        Tone,
        0.0,
        1.0,
        "Synth: cuánto se desafinan las voces entre sí, de 0 a 1; las de fuera, además, van a \
         los lados.",
    ),
    number(
        "glide",
        Tone,
        0.0,
        1.0,
        "Synth: cada nota llega arrastrándose desde la anterior, en segundos (0 a 1).",
    ),
    number(
        "env",
        Tone,
        0.0,
        1.0,
        "Synth con `lpf`: el filtro se abre al empezar cada nota y se cierra, de 0 a 1. El \
         «uaa» del acid.",
    ),
    number(
        "lpf",
        Effect,
        20.0,
        20_000.0,
        "Paso bajo: quita los agudos por encima del corte, en hercios (20 a 20000).",
    ),
    number(
        "hpf",
        Effect,
        20.0,
        20_000.0,
        "Paso alto: quita los graves por debajo del corte, en hercios (20 a 20000). Hace sitio \
         al kick.",
    ),
    number(
        "res",
        Effect,
        0.0,
        1.0,
        "Resonancia de `lpf` y `hpf`: un pico que chilla en el corte, de 0 a 1.",
    ),
    number(
        "crush",
        Effect,
        0.0,
        1.0,
        "Lo rompe: menos bits y menos resolución, de 0 a 1. Con 1, destrozado.",
    ),
    number(
        "fold",
        Effect,
        0.0,
        1.0,
        "Pliega la onda en vez de recortarla: una distorsión más metálica, de 0 a 1.",
    ),
    number(
        "pump",
        Effect,
        0.0,
        1.0,
        "Se agacha con cada golpe del kick y vuelve antes del siguiente, de 0 a 1. Con 1 \
         desaparece del todo en cada golpe.",
    ),
    number(
        "chorus",
        Effect,
        0.0,
        1.0,
        "Una copia que se mueve unos milisegundos: más ancho y más gordo, de 0 a 1.",
    ),
    number(
        "phaser",
        Effect,
        0.0,
        1.0,
        "Huecos que suben y bajan por el sonido, de 0 a 1.",
    ),
    number(
        "chop",
        Effect,
        0.0,
        1.0,
        "Corta la pista en semicorcheas, como una puerta de trance, de 0 a 1.",
    ),
    number(
        "width",
        Effect,
        0.0,
        2.0,
        "Anchura estéreo: 0 mono, 1 como está, 2 muy abierta.",
    ),
    number(
        "delay",
        Effect,
        0.0,
        1.0,
        "Cuánto se manda a su eco ping-pong, de 0 a 1.",
    ),
    number(
        "tiempo",
        Effect,
        0.0625,
        4.0,
        "Separación del eco, en tiempos (0.0625 a 4): 0.75 es una corchea con puntillo.",
    ),
    number(
        "feedback",
        Effect,
        0.0,
        0.95,
        "Cuántas veces se repite el eco: cuánto vuelve sobre sí mismo (0 a 0.95).",
    ),
    number(
        "reverb",
        Effect,
        0.0,
        1.0,
        "Cuánto se manda a su reverb, de 0 a 1.",
    ),
    number(
        "sala",
        Effect,
        0.0,
        1.0,
        "Tamaño de la reverb: 0 un cuarto, 1 una nave.",
    ),
    number(
        "desde",
        Sample,
        0.0,
        f64::INFINITY,
        "Dónde empieza el tramo, en segundos del archivo.",
    ),
    number(
        "hasta",
        Sample,
        0.0,
        f64::INFINITY,
        "Dónde acaba el tramo, en segundos del archivo; después de `desde`.",
    ),
    whole(
        "trozos",
        Sample,
        1.0,
        64.0,
        "Parte el tramo en trozos iguales, de 1 a 64, que se tocan con 0, 1, 2…",
    ),
    number(
        "velocidad",
        Sample,
        0.25,
        4.0,
        "Más rápido y más agudo, o al revés (0.25 a 4): 2 es una octava arriba y la mitad de \
         largo.",
    ),
    number(
        "ciclos",
        Sample,
        0.25,
        256.0,
        "El tramo dura justo tantos ciclos de la pieza (0.25 a 256). Manda sobre `bpm`.",
    ),
    // Lo que se ve.
    word(
        "ver",
        Visual,
        "Dice cómo se ve una pista o una sección: `ver kick onda roja`, `ver drop rayos`.",
    ),
    word(
        "visual",
        Visual,
        "Un bloque de líneas de `ver` (`visual:`) o una cadena que arma un fondo paso a paso \
         (`visual drop:`).",
    ),
    word(
        "onda",
        Shape,
        "Un anillo que se abre desde el centro con cada golpe. La del kick.",
    ),
    word(
        "corte",
        Shape,
        "Bandas de la imagen que se desplazan. La del snare.",
    ),
    word(
        "chispas",
        Shape,
        "Puntos de luz por toda la pantalla. La del hat.",
    ),
    word("anillo", Shape, "Un aro que brilla al sonar."),
    word(
        "caleidoscopio",
        Shape,
        "Toda la imagen plegada en espejos que giran.",
    ),
    word(
        "liquido",
        Shape,
        "La imagen se derrite y ondula. La de los bajos.",
    ),
    word(
        "espiral",
        Shape,
        "Una espiral hipnótica que gira y cambia de color.",
    ),
    word(
        "plasma",
        Shape,
        "Manchas de color psicodélico en movimiento.",
    ),
    word(
        "mandala",
        Shape,
        "Pétalos que se abren y rotan alrededor del centro.",
    ),
    word(
        "texto",
        Shape,
        "Una palabra que entra de golpe: `ver kick texto \"GABBER\"`.",
    ),
    word("nada", Shape, "No se dibuja: ni forma ni fondo."),
    word("tunel", Scene, "Un túnel que late con el kick."),
    word(
        "rejilla",
        Scene,
        "Una rejilla que acelera hasta el final de la sección.",
    ),
    word("rayos", Scene, "Rayos de luz y un núcleo que late."),
    word("niebla", Scene, "Niebla lenta, para respirar."),
    word(
        "fractal",
        Scene,
        "Un fractal que gira y respira, en colores de luz negra.",
    ),
    word(
        "hiperespacio",
        Scene,
        "Un vuelo por una nebulosa fractal en 3D.",
    ),
    word(
        "flor",
        Scene,
        "La flor de la vida: geometría sagrada en capas que giran. También `geometria`.",
    ),
    word(
        "portal",
        Scene,
        "Un túnel cubierto de fractales hacia el que se cae.",
    ),
    word(
        "aceite",
        Scene,
        "Manchas de aceite y tinta que se mezclan, como en un light show.",
    ),
    word(
        "cubos",
        Scene,
        "Un vuelo entre infinitos cubos de neón que giran.",
    ),
    word(
        "hipnosis",
        Scene,
        "Anillos y rayas que se interfieren: op-art que marea.",
    ),
    word(
        "rojo",
        Color,
        "Rojo. Concuerda: `onda roja`, `rayos rojos`.",
    ),
    word("naranja", Color, "Naranja."),
    word("amarillo", Color, "Amarillo. Concuerda: `onda amarilla`."),
    word("verde", Color, "Verde."),
    word("cian", Color, "Cian."),
    word("azul", Color, "Azul."),
    word("violeta", Color, "Violeta."),
    word("rosa", Color, "Rosa."),
    word("blanco", Color, "Blanco. Concuerda: `onda blanca`."),
    word(
        "rayas",
        Chain,
        "Fuente: rayas de colores que se desplazan. Valores: frecuencia (20) y velocidad (0.1).",
    ),
    word(
        "ruido",
        Chain,
        "Fuente: ruido suave en grises. Valores: escala (4) y velocidad (0.2).",
    ),
    word(
        "celdas",
        Chain,
        "Fuente: celdas que respiran. Valores: escala (5) y velocidad (0.3).",
    ),
    word(
        "forma",
        Chain,
        "Fuente: un polígono relleno. Valores: lados (3) y tamaño (0.3).",
    ),
    word(
        "degradado",
        Chain,
        "Fuente: un degradado de color. Valor: velocidad (0.1).",
    ),
    word(
        "gira",
        Chain,
        "Gira la imagen. Valores: vueltas (0) y velocidad, en vueltas por segundo (0.05).",
    ),
    word(
        "zoom",
        Chain,
        "En una cadena, acerca la imagen: cantidad (0.5), y 1 es el doble. Como forma de una \
         pista, un golpe de cámara.",
    ),
    word(
        "repite",
        Chain,
        "Repite la imagen en mosaico. Valores: x (3) e y (3).",
    ),
    word(
        "caleido",
        Chain,
        "Caleidoscopio de tantos espejos. Valor: lados (6).",
    ),
    word(
        "pixel",
        Chain,
        "Pixela la imagen. Valor: tamaño, en bloques de alto (40).",
    ),
    word(
        "desliza",
        Chain,
        "Desplaza la imagen, por segundo. Valores: x (0.05) e y (0).",
    ),
    word(
        "ondula",
        Chain,
        "Otra fuente deforma la imagen: `ondula ruido 0.2`. Valor: cantidad (0.1).",
    ),
    word(
        "color",
        Chain,
        "Tiñe la imagen: `color violeta`, o rojo, verde y azul (`color 1 0.5 0`).",
    ),
    word(
        "tono",
        Chain,
        "Gira los colores, en vueltas. Valor: cantidad (0.1).",
    ),
    word(
        "satura",
        Chain,
        "Más o menos color; 0 es blanco y negro. Valor: cantidad (2).",
    ),
    word(
        "contraste",
        Chain,
        "Separa claros de oscuros. Valor: cantidad (1.5).",
    ),
    word("brillo", Chain, "Suma luz. Valor: cantidad (0.2)."),
    word("invierte", Chain, "El negativo de la imagen."),
    word(
        "suma",
        Chain,
        "Suma otra fuente: `suma ruido 0.3`. Valor: cantidad (0.5).",
    ),
    word(
        "mezcla",
        Chain,
        "Funde la imagen con otra fuente. Valor: cantidad (0.5).",
    ),
    word(
        "multiplica",
        Chain,
        "Multiplica la imagen por otra fuente. Valor: cantidad (1).",
    ),
    word(
        "diferencia",
        Chain,
        "La diferencia con otra fuente. Valor: cantidad (1).",
    ),
    word(
        "eco",
        Chain,
        "Estelas: el frame anterior, acercado y girado, se queda debajo. Valores: cantidad \
         (0.9), zoom (0.02) y giro (0).",
    ),
];

/// La palabra tal cual, o una forma suya que el lenguaje también acepta: sin
/// tilde, en plural o en femenino (`túnel`, `ondas`, `roja`).
pub fn lookup(word: &str) -> Option<&'static Word> {
    let exact = |w: &str| WORDS.iter().find(|entry| entry.word == w);
    if let Some(entry) = exact(word) {
        return Some(entry);
    }
    let plain: String = word
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' => 'u',
            other => other,
        })
        .collect();
    let mut forms = vec![plain.clone()];
    for end in ["es", "s"] {
        if let Some(stem) = plain.strip_suffix(end) {
            forms.push(stem.to_string());
        }
    }
    // Los colores concuerdan: `roja`, `rojas`, `blancas`.
    for form in forms.clone() {
        if let Some(stem) = form.strip_suffix('a') {
            forms.push(format!("{stem}o"));
        }
    }
    forms.iter().find_map(|form| exact(form))
}

/// Si se colorea como palabra clave. Solo la palabra exacta: `gains` no es
/// una palabra del lenguaje aunque se parezca.
pub fn is_keyword(word: &str) -> bool {
    WORDS
        .iter()
        .any(|entry| entry.word == word && entry.kind.highlighted())
}

/// Las palabras de una clase.
pub fn of(kind: Kind) -> impl Iterator<Item = &'static str> {
    WORDS
        .iter()
        .filter(move |entry| entry.kind == kind)
        .map(|entry| entry.word)
}

/// La opción que más se parece a `word`, si se parece lo bastante para ser
/// una errata: una letra de más, de menos, cambiada o dos letras al revés
/// (`saww`, `gian`, `kcik`), y algo más en las palabras largas.
pub fn closest<'a>(word: &str, options: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let word = word.to_lowercase();
    let limit = match word.chars().count() {
        0..=2 => 0,
        3..=4 => 1,
        5..=8 => 2,
        _ => 3,
    };
    options
        .into_iter()
        .map(|option| (distance(&word, &option.to_lowercase()), option))
        .filter(|(d, _)| *d <= limit)
        .min_by_key(|(d, _)| *d)
        .map(|(_, option)| option)
}

/// Cuántas letras hay que añadir, quitar, cambiar o intercambiar con la de
/// al lado para pasar de `a` a `b` (la distancia de Damerau-Levenshtein, en
/// su versión sencilla).
fn distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut d = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in d[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut best = (d[i - 1][j] + 1)
                .min(d[i][j - 1] + 1)
                .min(d[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(d[i - 2][j - 2] + 1);
            }
            d[i][j] = best;
        }
    }
    d[a.len()][b.len()]
}

/// La ayuda de un error con la sugerencia delante, si la hay:
/// «¿Quisiste decir `saw`? Usa saw, square…».
pub fn suggest(guess: Option<&str>, help: impl Into<String>) -> String {
    let help = help.into();
    match guess {
        Some(guess) => {
            let mut chars = help.chars();
            let help = match chars.next() {
                Some(first) => first.to_uppercase().chain(chars).collect(),
                None => String::new(),
            };
            format!("¿Quisiste decir `{guess}`? {help}")
                .trim_end()
                .to_string()
        }
        None => help,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::Wave;
    use crate::chain::Op;
    use crate::parser::{
        FX_MODIFIERS, META, SAMPLE_MODIFIERS, SETTINGS, SOURCES, TONE_MODIFIERS, VOICE_MODIFIERS,
    };
    use crate::program::Style;
    use crate::visual::{Scene, Shape};

    #[test]
    fn every_word_of_the_language_is_explained() {
        let mut words: Vec<&str> = [
            VOICE_MODIFIERS,
            TONE_MODIFIERS,
            FX_MODIFIERS,
            SAMPLE_MODIFIERS,
            SETTINGS,
            META,
            SOURCES,
            Wave::NAMES,
            &["import", "energy", "ver", "visual"],
        ]
        .concat();
        words.extend(
            ["kick", "snare", "hat"]
                .iter()
                .flat_map(|s| Style::of(s))
                .map(|(n, _)| *n),
        );
        words.extend(Op::ALL.iter().map(|op| op.word()));
        words.extend(Shape::WORDS);
        words.extend(Scene::WORDS);
        words.extend([
            "rayas",
            "ruido",
            "celdas",
            "forma",
            "degradado",
            "texto",
            "nada",
        ]);
        for word in words {
            let entry = lookup(word).unwrap_or_else(|| panic!("falta `{word}`"));
            assert!(!entry.help.is_empty(), "`{word}` sin ayuda");
        }
        // Ninguna está dos veces.
        for (i, a) in WORDS.iter().enumerate() {
            assert!(
                WORDS[i + 1..].iter().all(|b| b.word != a.word),
                "`{}` repetida",
                a.word
            );
        }
    }

    #[test]
    fn variants_lead_to_their_word() {
        assert_eq!(lookup("túnel").unwrap().word, "tunel");
        assert_eq!(lookup("ondas").unwrap().word, "onda");
        assert_eq!(lookup("roja").unwrap().word, "rojo");
        assert_eq!(lookup("blancas").unwrap().word, "blanco");
        assert!(lookup("kcik").is_none());
    }

    #[test]
    fn typos_find_their_word() {
        assert_eq!(closest("saww", Wave::NAMES.iter().copied()), Some("saw"));
        assert_eq!(closest("gian", ["gain", "dist", "pan"]), Some("gain"));
        assert_eq!(closest("kcik", ["kick", "snare", "hat"]), Some("kick"));
        assert_eq!(closest("hardstile", of(Kind::Style)), Some("hardstyle"));
        assert_eq!(closest("Saw", ["saw"]), Some("saw"));
        // Lo que no se parece no se sugiere.
        assert_eq!(closest("banana", Wave::NAMES.iter().copied()), None);
        assert_eq!(closest("ab", ["ac"]), None);
    }

    #[test]
    fn a_suggestion_goes_before_the_help() {
        assert_eq!(
            suggest(Some("saw"), "usa saw o square"),
            "¿Quisiste decir `saw`? Usa saw o square"
        );
        assert_eq!(suggest(None, "usa saw o square"), "usa saw o square");
    }

    #[test]
    fn keywords_are_the_highlighted_kinds_only() {
        assert!(is_keyword("lpf"));
        assert!(is_keyword("ciclos"));
        assert!(is_keyword("gira"));
        assert!(!is_keyword("kick"));
        assert!(!is_keyword("rojo"));
        assert!(!is_keyword("tunel"));
        assert!(!is_keyword("gains"));
    }
}
