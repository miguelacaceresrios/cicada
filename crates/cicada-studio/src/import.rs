//! Traer audio a una pieza: copiarlo junto a ella, en `sonidos/`, y escribir
//! su declaración en el código para que se pueda tocar enseguida.

use std::io;
use std::path::{Path, PathBuf};

use cicada_core::note::parse_note;
use cicada_core::parser::{IMPORT, META, SETTINGS, SOURCES};

/// La carpeta, junto a la pieza, donde van los audios importados.
pub const FOLDER: &str = "sonidos";

/// Palabras que no pueden ser el nombre de una pista: confundirían al lector,
/// aunque el parser las distinguiera.
const RESERVED: &[&str] = &[
    "ver", "visual", "energy", "intro", "build", "drop", "break", "outro", "todo",
];

/// Un nombre de pista a partir del nombre del archivo: `Mi Tema (Remix).mp3`
/// da `mi_tema_remix`. Si ya está cogido, `mi_tema_remix2`.
pub fn track_name(stem: &str, taken: &[String]) -> String {
    let mut name = String::new();
    for c in stem.to_lowercase().chars() {
        let c = plain(c);
        if c.is_ascii_alphanumeric() {
            name.push(c);
        } else if !name.ends_with('_') && !name.is_empty() {
            name.push('_');
        }
        if name.len() >= 16 {
            break;
        }
    }
    let mut name = name.trim_matches('_').to_string();
    let usable = name.len() >= 2
        && name.starts_with(|c: char| c.is_ascii_alphabetic())
        && parse_note(&name).is_none()
        && !name.chars().all(|c| matches!(c, 'x' | '.'))
        && !reserved(&name);
    if !usable {
        name = "tema".into();
    }
    if !taken.contains(&name) {
        return name;
    }
    (2..)
        .map(|n| format!("{name}{n}"))
        .find(|candidate| !taken.contains(candidate))
        .expect("siempre hay un número libre")
}

fn reserved(name: &str) -> bool {
    RESERVED.contains(&name)
        || SETTINGS.contains(&name)
        || META.contains(&name)
        || SOURCES.contains(&name)
        || name == IMPORT
}

/// Las vocales con tilde y la eñe, sin ellas: los nombres de pista se
/// escriben a menudo y conviene que sean fáciles de teclear.
fn plain(c: char) -> char {
    match c {
        'á' | 'à' | 'ä' | 'â' => 'a',
        'é' | 'è' | 'ë' | 'ê' => 'e',
        'í' | 'ì' | 'ï' | 'î' => 'i',
        'ó' | 'ò' | 'ö' | 'ô' => 'o',
        'ú' | 'ù' | 'ü' | 'û' => 'u',
        'ñ' => 'n',
        'ç' => 'c',
        other => other,
    }
}

/// Los nombres de las pistas declaradas en el código: `nombre = …`.
pub fn declared(source: &str) -> Vec<String> {
    source
        .lines()
        .filter(|line| !line.starts_with(char::is_whitespace))
        .filter_map(|line| {
            let (name, _) = line.split_once('=')?;
            let name = name.trim();
            (!name.is_empty() && !name.contains(char::is_whitespace)).then(|| name.to_string())
        })
        .collect()
}

/// Mete `line` donde se declaran los sonidos: tras la última declaración o,
/// si no hay ninguna, tras los ajustes de arriba (`bpm`, `title`…).
pub fn insert_declaration(source: &str, line: &str) -> String {
    let lines: Vec<&str> = source.lines().collect();
    let top_level = |l: &&str| !l.is_empty() && !l.starts_with(char::is_whitespace);
    let is_declaration =
        |l: &str| top_level(&l) && !l.trim_start().starts_with('#') && l.split_once('=').is_some();
    let is_setting = |l: &str| {
        let head = l.split_whitespace().next().unwrap_or("");
        top_level(&l) && (SETTINGS.contains(&head) || META.contains(&head) || head == IMPORT)
    };
    let (at, blank_before) = match lines.iter().rposition(|l| is_declaration(l)) {
        Some(i) => (i + 1, false),
        None => match lines.iter().rposition(|l| is_setting(l)) {
            Some(i) => (i + 1, true),
            None => (0, false),
        },
    };
    let mut out: Vec<&str> = lines[..at].to_vec();
    if blank_before {
        out.push("");
    }
    out.push(line);
    // Si lo que sigue no deja aire, se le deja una línea en blanco.
    if lines.get(at).is_some_and(|l| !l.trim().is_empty()) && blank_before {
        out.push("");
    }
    out.extend_from_slice(&lines[at..]);
    let mut text = out.join("\n");
    if source.ends_with('\n') {
        text.push('\n');
    }
    text
}

/// Lo que se eligió al importar, para escribir la declaración.
pub struct Choice<'a> {
    pub name: &'a str,
    /// Ruta relativa a la pieza.
    pub path: &'a str,
    /// El tramo, en segundos, y lo que dura el archivo.
    pub from: f64,
    pub to: f64,
    pub length: f64,
    pub slices: u8,
    pub bpm: Option<f64>,
    /// Un trozo por compás, y cuántos compases: el tema suena seguido.
    pub bars: Option<u32>,
}

impl Choice<'_> {
    /// `tema = sample "sonidos/tema.mp3" desde 62.5 hasta 70 trozos 8 bpm 128`,
    /// sin lo que valga lo de por defecto.
    pub fn declaration(&self) -> String {
        let mut line = format!("{} = sample \"{}\"", self.name, self.path);
        // Menos de una centésima del borde es el borde.
        if self.from > 0.01 {
            line.push_str(&format!(" desde {}", seconds(self.from)));
        }
        if self.to < self.length - 0.01 {
            line.push_str(&format!(" hasta {}", seconds(self.to)));
        }
        if self.slices > 1 {
            line.push_str(&format!(" trozos {}", self.slices));
        }
        // Por compás, `ciclos` lo encaja justo en tantos ciclos; si no, el
        // tempo original lo acelera hasta el de la pieza.
        match self.bars {
            Some(bars) => line.push_str(&format!(" ciclos {bars}")),
            None => {
                if let Some(bpm) = self.bpm {
                    line.push_str(&format!(" bpm {bpm}"));
                }
            }
        }
        line
    }

    /// Una línea que lo toca: los trozos en orden, o el tramo entero.
    pub fn usage(&self) -> String {
        if self.bars.is_some() {
            // Un compás de la pieza por trozo: `<0 1 2 …>` los recorre.
            let steps: Vec<String> = (0..self.slices).map(|i| i.to_string()).collect();
            return format!("{} <{}>", self.name, steps.join(" "));
        }
        if self.slices > 1 {
            let steps: Vec<String> = (0..self.slices.min(16)).map(|i| i.to_string()).collect();
            format!("{} {}", self.name, steps.join(" "))
        } else {
            format!("{} x", self.name)
        }
    }
}

/// Segundos con dos decimales como mucho: `62.5`, no `62.500000`.
fn seconds(s: f64) -> String {
    let text = format!("{s:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Mete `line` al final de la sección cuya cabecera está en la línea
/// `header` (contando desde 1), con la sangría de su contenido.
pub fn insert_in_section(source: &str, header: usize, line: &str) -> String {
    let lines: Vec<&str> = source.lines().collect();
    let Some(start) = header.checked_sub(1).filter(|&i| i < lines.len()) else {
        return append(source, line);
    };
    let mut last = start;
    for (i, l) in lines.iter().enumerate().skip(start + 1) {
        if l.trim().is_empty() {
            continue;
        }
        if !l.starts_with(char::is_whitespace) {
            break;
        }
        last = i;
    }
    let indent: String = lines
        .get(start + 1)
        .filter(|l| l.starts_with(char::is_whitespace))
        .map_or("  ".into(), |l| {
            l.chars().take_while(|c| c.is_whitespace()).collect()
        });
    let mut out: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
    out.insert(last + 1, format!("{indent}{line}"));
    let mut text = out.join("\n");
    if source.ends_with('\n') {
        text.push('\n');
    }
    text
}

/// Al final del archivo, para las piezas sin secciones.
fn append(source: &str, line: &str) -> String {
    let mut text = source.trim_end().to_string();
    text.push('\n');
    text.push_str(line);
    text.push('\n');
    text
}

/// El tempo de un audio, a partir de su energía (un valor cada `hop`
/// segundos). Busca cada cuánto vuelven los golpes: los aumentos bruscos de
/// energía se comparan con ellos mismos desplazados, y el desplazamiento que
/// más coincide es el pulso. Devuelve un tempo entre 70 y 180, redondeado a
/// medio bpm, o `None` si el audio es demasiado corto o no tiene pulso.
pub fn detect_bpm(energy: &[f32], hop: f64) -> Option<f64> {
    if energy.len() < 64 || hop <= 0.0 {
        return None;
    }
    // Lo que sube de un valor al siguiente, en escala logarítmica: así un
    // golpe flojo cuenta casi como uno fuerte.
    let log: Vec<f32> = energy.iter().map(|e| (e + 1e-4).ln()).collect();
    let rise: Vec<f32> = log.windows(2).map(|w| (w[1] - w[0]).max(0.0)).collect();
    // Suavizada unos 25 ms: los golpes duran poco, y sin esto un tempo medio
    // bpm desviado ya no encaja con ninguno.
    let mut onset: Vec<f32> = (0..rise.len())
        .map(|i| {
            let window = &rise[i.saturating_sub(2)..(i + 3).min(rise.len())];
            window.iter().sum::<f32>() / window.len() as f32
        })
        .collect();
    let mean = onset.iter().sum::<f32>() / onset.len() as f32;
    for o in &mut onset {
        *o -= mean;
    }
    let at = |p: f64| -> f32 {
        let i = p as usize;
        let a = onset.get(i).copied().unwrap_or(0.0);
        let b = onset.get(i + 1).copied().unwrap_or(0.0);
        a + (b - a) * (p - i as f64) as f32
    };
    let correlation = |lag: f64| -> f32 {
        let n = onset.len() as f64 - lag;
        if n < 16.0 {
            return f32::MIN;
        }
        let sum: f32 = (0..n as usize).map(|i| onset[i] * at(i as f64 + lag)).sum();
        sum / n as f32
    };
    // El doble de largo también cuenta: el pulso de verdad vuelve a
    // coincidir un compás después.
    let lag = |bpm: f64| 60.0 / bpm / hop;
    let score = |bpm: f64| correlation(lag(bpm)) + 0.5 * correlation(2.0 * lag(bpm));
    let (mut best, best_score) = (140..=360)
        .map(|half| half as f64 / 2.0)
        .map(|bpm| (bpm, score(bpm)))
        .fold((0.0, 0.0f32), |a, b| if b.1 > a.1 { b } else { a });
    if best_score <= 0.0 {
        return None;
    }
    // Lo que más se repite suele ser el compás, y eso da la mitad del
    // tempo. Si el golpe vuelve casi igual a un tiempo que a dos, el tempo
    // es el doble.
    if best * 2.0 <= 180.0 {
        let (double, matched) = (-4..=4)
            .map(|k| best * 2.0 + k as f64 / 2.0)
            .map(|bpm| (bpm, correlation(lag(bpm))))
            .fold((0.0, f32::MIN), |a, b| if b.1 > a.1 { b } else { a });
        if matched >= 0.6 * correlation(lag(best)) {
            best = double;
        }
    }
    Some(best)
}

/// Copia `file` a `folder`. Si ya hay uno igual, lo reutiliza; si hay otro
/// distinto con el mismo nombre, el nuevo se llama `nombre-2.mp3`. Devuelve
/// dónde quedó.
pub fn copy_into(file: &Path, folder: &Path) -> io::Result<PathBuf> {
    std::fs::create_dir_all(folder)?;
    let name = file
        .file_name()
        .ok_or_else(|| io::Error::other("el archivo no tiene nombre"))?;
    let target = folder.join(name);
    if same_file(file, &target) {
        return Ok(target);
    }
    let stem = Path::new(name)
        .file_stem()
        .map_or_else(|| "audio".into(), |s| s.to_string_lossy().into_owned());
    let ext = Path::new(name)
        .extension()
        .map_or_else(String::new, |e| format!(".{}", e.to_string_lossy()));
    let target = std::iter::once(target)
        .chain((2..).map(|n| folder.join(format!("{stem}-{n}{ext}"))))
        .find(|candidate| !candidate.exists() || same_file(file, candidate))
        .expect("siempre hay un nombre libre");
    if !same_file(file, &target) {
        std::fs::copy(file, &target)?;
    }
    Ok(target)
}

/// El mismo archivo, o una copia con el mismo tamaño y contenido.
fn same_file(a: &Path, b: &Path) -> bool {
    if !b.exists() {
        return false;
    }
    if let (Ok(a), Ok(b)) = (a.canonicalize(), b.canonicalize())
        && a == b
    {
        return true;
    }
    match (std::fs::read(a), std::fs::read(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_come_from_the_file() {
        let none = [];
        assert_eq!(track_name("Mi Tema (Remix)", &none), "mi_tema_remix");
        assert_eq!(track_name("Canción Ñoña", &none), "cancion_nona");
        assert_eq!(track_name("01 intro", &none), "tema");
        assert_eq!(track_name("XX", &none), "tema");
        assert_eq!(track_name("drop", &none), "tema");
        assert_eq!(track_name("voz", &["voz".into(), "voz2".into()]), "voz3");
    }

    #[test]
    fn the_declaration_goes_with_the_others() {
        let src = "bpm 190\n\nbajo = synth saw\n\ndrop 4:\n  bajo C1\n";
        assert_eq!(
            insert_declaration(src, "voz = sample \"sonidos/voz.mp3\""),
            "bpm 190\n\nbajo = synth saw\nvoz = sample \"sonidos/voz.mp3\"\n\ndrop 4:\n  bajo C1\n"
        );
    }

    #[test]
    fn without_sounds_it_goes_after_the_settings() {
        let src = "title \"x\"\nbpm 190\ndrop 4:\n  kick x\n";
        assert_eq!(
            insert_declaration(src, "voz = sample \"v.wav\""),
            "title \"x\"\nbpm 190\n\nvoz = sample \"v.wav\"\n\ndrop 4:\n  kick x\n"
        );
    }

    #[test]
    fn the_choice_becomes_a_declaration() {
        let choice = Choice {
            name: "tema",
            path: "sonidos/tema.mp3",
            from: 62.5,
            to: 70.0,
            length: 180.0,
            slices: 8,
            bpm: Some(128.0),
            bars: None,
        };
        assert_eq!(
            choice.declaration(),
            "tema = sample \"sonidos/tema.mp3\" desde 62.5 hasta 70 trozos 8 bpm 128"
        );
        assert_eq!(choice.usage(), "tema 0 1 2 3 4 5 6 7");
        let whole = Choice {
            from: 0.0,
            to: 180.0,
            slices: 1,
            bpm: None,
            ..choice
        };
        assert_eq!(whole.declaration(), "tema = sample \"sonidos/tema.mp3\"");
        assert_eq!(whole.usage(), "tema x");
        // Por compás: `ciclos` en vez de `bpm`, y `< >` para recorrerlo.
        let per_bar = Choice {
            slices: 4,
            bars: Some(4),
            ..choice
        };
        assert_eq!(
            per_bar.declaration(),
            "tema = sample \"sonidos/tema.mp3\" desde 62.5 hasta 70 trozos 4 ciclos 4"
        );
        assert_eq!(per_bar.usage(), "tema <0 1 2 3>");
    }

    #[test]
    fn the_usage_goes_at_the_end_of_its_section() {
        let src = "bpm 190\n\nintro 2:\n  kick x\n\ndrop 4:\n    kick X\n\n    snare x\n";
        assert_eq!(
            insert_in_section(src, 6, "tema x"),
            "bpm 190\n\nintro 2:\n  kick x\n\ndrop 4:\n    kick X\n\n    snare x\n    tema x\n"
        );
        assert_eq!(
            insert_in_section(src, 3, "tema x"),
            "bpm 190\n\nintro 2:\n  kick x\n  tema x\n\ndrop 4:\n    kick X\n\n    snare x\n"
        );
        assert_eq!(
            insert_in_section("kick x\n", 0, "tema x"),
            "kick x\ntema x\n"
        );
    }

    #[test]
    fn the_tempo_comes_from_the_hits() {
        // Un golpe cada negra a 128 bpm, con un valor de energía cada 5 ms.
        let hop = 256.0 / 48_000.0;
        let beat = 60.0 / 128.0;
        let energy: Vec<f32> = (0..3000)
            .map(|i| {
                let t = i as f64 * hop;
                let since = t % beat;
                if since < 0.03 { 1.0 } else { 0.05 }
            })
            .collect();
        let bpm = detect_bpm(&energy, hop).unwrap();
        assert!((bpm - 128.0).abs() <= 1.0, "{bpm}");
        // Un golpe fuerte y uno flojo no es medio tempo.
        let beat = 60.0 / 155.0;
        let energy: Vec<f32> = (0..4000)
            .map(|i| {
                let t = i as f64 * hop;
                let n = (t / beat) as usize;
                if t % beat < 0.03 {
                    if n.is_multiple_of(2) { 1.0 } else { 0.6 }
                } else {
                    0.05
                }
            })
            .collect();
        let bpm = detect_bpm(&energy, hop).unwrap();
        assert!((bpm - 155.0).abs() <= 1.0, "{bpm}");
        assert_eq!(detect_bpm(&energy[..10], hop), None);
    }

    #[test]
    fn declared_names_are_found() {
        let src = "bpm 1\nbajo = synth saw\n# nota = algo\ndrop 4:\n  bajo C1\n";
        assert_eq!(declared(src), ["bajo"]);
    }
}
