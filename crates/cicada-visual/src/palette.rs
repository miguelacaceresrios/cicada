//! Colores y tipografía compartidos por el vídeo y por CICADA Studio, para
//! que el código se vea igual en los dos.

use cicada_core::visual::Color;

use crate::timeline::Role;

pub static REGULAR: &[u8] = include_bytes!("../assets/JetBrainsMono-Regular.ttf");
pub static BOLD: &[u8] = include_bytes!("../assets/JetBrainsMono-Bold.ttf");

pub type Rgb = [f32; 3];

pub const TEXT: Rgb = [0.93, 0.91, 0.89];
pub const DIM: Rgb = [0.55, 0.55, 0.58];
pub const COMMENT: Rgb = [0.40, 0.40, 0.45];
pub const KEYWORD: Rgb = [0.47, 0.78, 0.86];
pub const NUMBER: Rgb = [1.0, 0.63, 0.47];
pub const ACCENT: Rgb = [1.0, 0.18, 0.14];
pub const INK: Rgb = [0.02, 0.02, 0.02];

/// Los colores que se escriben en `ver`. El rojo y el azul son los de las
/// escenas de siempre, para que sin `ver` nada cambie de color.
pub fn color_rgb(color: Color) -> Rgb {
    match color {
        Color::Rojo => [1.0, 0.08, 0.06],
        Color::Naranja => [1.0, 0.45, 0.05],
        Color::Amarillo => [1.0, 0.82, 0.12],
        Color::Verde => [0.2, 1.0, 0.35],
        Color::Cian => [0.1, 0.85, 1.0],
        Color::Azul => [0.35, 0.55, 1.0],
        Color::Violeta => [0.6, 0.25, 1.0],
        Color::Rosa => [1.0, 0.22, 0.65],
        Color::Blanco => [1.0, 1.0, 1.0],
    }
}

pub fn role_color(role: Role) -> Rgb {
    match role {
        Role::Kick => [1.0, 0.18, 0.14],
        Role::Snare => [1.0, 1.0, 1.0],
        Role::Hat => [1.0, 0.8, 0.25],
        Role::Melodic => [0.3, 0.86, 1.0],
    }
}

/// Qué es cada carácter del código, para colorearlo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Token {
    Text,
    Comment,
    Keyword,
    Number,
    /// El nombre en la cabecera de una sección: `drop` en `drop 16:`.
    Header,
}

/// Colores de sintaxis por carácter, los del vídeo.
pub fn syntax_colors(line: &[char], header: bool) -> Vec<Rgb> {
    syntax(line, header)
        .into_iter()
        .map(|token| match token {
            Token::Text => TEXT,
            Token::Comment => COMMENT,
            Token::Keyword => KEYWORD,
            Token::Number => NUMBER,
            Token::Header => ACCENT,
        })
        .collect()
}

/// El tipo de cada carácter de una línea.
pub fn syntax(line: &[char], header: bool) -> Vec<Token> {
    let mut tokens = vec![Token::Text; line.len()];
    let mut i = 0;
    while i < line.len() {
        let c = line[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c == '#' {
            tokens[i..].fill(Token::Comment);
            break;
        }
        let start = i;
        if c == '"' {
            // Un texto entre comillas llega hasta la comilla de cierre, con
            // sus espacios: `"sonidos/mi tema.mp3"`.
            i += 1;
            while i < line.len() && line[i] != '"' {
                i += 1;
            }
            i = (i + 1).min(line.len());
            tokens[start..i].fill(Token::Number);
            continue;
        }
        while i < line.len() && !line[i].is_whitespace() {
            i += 1;
        }
        let word: String = line[start..i].iter().collect();
        let token = if header && start == line.iter().position(|c| !c.is_whitespace()).unwrap_or(0)
        {
            Token::Header
        } else if cicada_core::words::is_keyword(&word) {
            Token::Keyword
        } else if word
            .trim_start_matches('-')
            .starts_with(|c: char| c.is_ascii_digit())
        {
            // Los números, también los negativos: `pan -0.3`.
            Token::Number
        } else {
            Token::Text
        };
        tokens[start..i].fill(token);
    }
    tokens
}

/// Una cabecera de sección (`drop 16:`) sin indentar. Sirve para colorear
/// código que todavía no compila.
pub fn is_section_header(line: &[char]) -> bool {
    let text: String = line.iter().collect();
    let code = text.split(" #").next().unwrap_or("").trim_end();
    !line.first().is_some_and(|c| c.is_whitespace())
        && !code.starts_with('#')
        && code.ends_with(':')
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La clase de cada palabra de la línea, sin los espacios.
    fn words(line: &str) -> Vec<(String, Token)> {
        let chars: Vec<char> = line.chars().collect();
        let tokens = syntax(&chars, is_section_header(&chars));
        let mut out: Vec<(String, Token)> = Vec::new();
        for (c, t) in chars.iter().zip(tokens) {
            match out.last_mut() {
                _ if c.is_whitespace() && t != Token::Comment => out.push((String::new(), t)),
                Some((word, last)) if *last == t => word.push(*c),
                _ => out.push((c.to_string(), t)),
            }
        }
        out.retain(|(w, _)| !w.is_empty());
        out
    }

    #[test]
    fn keywords_numbers_and_comments() {
        use Token::*;
        let line = words("tema = sample \"mi tema.wav\" ciclos 16 pan -0.3 # el tema");
        assert_eq!(
            line,
            [
                ("tema".into(), Text),
                ("=".into(), Text),
                ("sample".into(), Keyword),
                ("\"mi".into(), Number),
                ("tema.wav\"".into(), Number),
                ("ciclos".into(), Keyword),
                ("16".into(), Number),
                ("pan".into(), Keyword),
                ("-0.3".into(), Number),
                ("# el tema".into(), Comment),
            ]
        );
    }

    #[test]
    fn a_sharp_inside_a_note_is_not_a_comment() {
        let line = words("  bajo F#2 C1");
        assert!(line.iter().all(|(_, t)| *t != Token::Comment));
        assert_eq!(words("drop 16:")[0], ("drop".into(), Token::Header));
    }
}
