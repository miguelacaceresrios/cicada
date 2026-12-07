//! Los faders de las pistas escriben en el código: cambian (o añaden) el
//! `gain` de la línea donde se declara el sonido. El código sigue siendo la
//! pieza; el fader es solo otra forma de escribirlo.

/// `source` con el `gain` de la declaración de la línea `line` (desde 1)
/// puesto a `value`. `None` si esa línea no existe.
pub fn set_gain(source: &str, line: usize, value: f32) -> Option<String> {
    let start = line_start(source, line)?;
    let end = source[start..]
        .find('\n')
        .map_or(source.len(), |n| start + n);
    let text = &source[start..end];
    let tokens = tokens(text);
    let number = format_gain(value);
    let mut out = String::with_capacity(source.len() + 10);
    out.push_str(&source[..start]);
    let gain = tokens
        .windows(2)
        .find(|w| &text[w[0].clone()] == "gain" && text[w[1].clone()].parse::<f32>().is_ok());
    match gain {
        Some(w) => {
            let at = w[1].clone();
            out.push_str(&text[..at.start]);
            out.push_str(&number);
            out.push_str(&text[at.end..]);
        }
        None => {
            // Sin `gain`, se añade al final del código, antes del comentario.
            let code_end = tokens.last().map_or(text.len(), |t| t.end);
            out.push_str(&text[..code_end]);
            out.push_str(" gain ");
            out.push_str(&number);
            out.push_str(&text[code_end..]);
        }
    }
    out.push_str(&source[end..]);
    Some(out)
}

/// Si la línea `line` (desde 1) declara el sonido `name`: `name = …`.
pub fn declares(source: &str, line: usize, name: &str) -> bool {
    line_start(source, line).is_some_and(|start| {
        let rest = source[start..].trim_start();
        rest.strip_prefix(name)
            .is_some_and(|after| after.trim_start().starts_with('='))
    })
}

/// `0.8`, `1`, `0.85`: dos decimales como mucho y sin ceros de sobra.
pub fn format_gain(value: f32) -> String {
    let s = format!("{:.2}", value.max(0.0));
    let s = s.trim_end_matches('0').trim_end_matches('.');
    s.to_string()
}

fn line_start(source: &str, line: usize) -> Option<usize> {
    if line == 0 {
        return None;
    }
    let mut at = 0;
    for _ in 1..line {
        at += source[at..].find('\n')? + 1;
    }
    Some(at)
}

/// Las palabras de una línea, sin el comentario. Un `"…"` es una sola
/// palabra, y `#` solo abre un comentario al principio de una palabra: en
/// `F#2` es parte de la nota.
fn tokens(line: &str) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new();
    let mut start = None;
    let mut quoted = false;
    for (i, c) in line.char_indices() {
        if quoted {
            if c == '"' {
                quoted = false;
            }
            continue;
        }
        match c {
            '"' => {
                quoted = true;
                start.get_or_insert(i);
            }
            '#' if start.is_none() => break,
            c if c.is_whitespace() => {
                if let Some(s) = start.take() {
                    out.push(s..i);
                }
            }
            _ => {
                start.get_or_insert(i);
            }
        }
    }
    // La última palabra, si llega hasta el final de la línea.
    if let Some(s) = start {
        out.push(s..line.len());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes_the_gain_that_is_there() {
        let src = "bpm 140\nkick = kick techno gain 0.85\nkick x...\n";
        assert_eq!(
            set_gain(src, 2, 0.6).unwrap(),
            "bpm 140\nkick = kick techno gain 0.6\nkick x...\n"
        );
    }

    #[test]
    fn adds_a_gain_before_the_comment() {
        let src = "hat = hat open decay 0.2   # abierto\n";
        assert_eq!(
            set_gain(src, 1, 1.0).unwrap(),
            "hat = hat open decay 0.2 gain 1   # abierto\n"
        );
        assert_eq!(
            set_gain("bajo = synth saw", 1, 0.5).unwrap(),
            "bajo = synth saw gain 0.5"
        );
    }

    #[test]
    fn strings_and_sharps_are_not_comments() {
        let src = "t = sample \"a # b.wav\" gain 1.1 # tema\n";
        assert_eq!(
            set_gain(src, 1, 0.9).unwrap(),
            "t = sample \"a # b.wav\" gain 0.9 # tema\n"
        );
        let src = "t = sample \"gain 2.wav\" hpf 150\n";
        assert_eq!(
            set_gain(src, 1, 0.9).unwrap(),
            "t = sample \"gain 2.wav\" hpf 150 gain 0.9\n"
        );
    }

    #[test]
    fn keeps_windows_line_endings() {
        let src = "a = kick gain 1\r\nb = hat\r\n";
        assert_eq!(
            set_gain(src, 1, 0.5).unwrap(),
            "a = kick gain 0.5\r\nb = hat\r\n"
        );
        assert_eq!(
            set_gain(src, 2, 0.5).unwrap(),
            "a = kick gain 1\r\nb = hat gain 0.5\r\n"
        );
    }

    #[test]
    fn numbers_read_clean() {
        assert_eq!(format_gain(0.8), "0.8");
        assert_eq!(format_gain(1.0), "1");
        assert_eq!(format_gain(0.854), "0.85");
        assert_eq!(format_gain(0.0), "0");
        assert!(set_gain("a = kick", 3, 1.0).is_none());
    }

    #[test]
    fn knows_which_line_declares_a_sound() {
        let src = "bpm 140\nkick = kick\n  kick x...\nkicker = hat\n";
        assert!(declares(src, 2, "kick"));
        assert!(!declares(src, 3, "kick"));
        assert!(!declares(src, 4, "kick"));
        assert!(!declares(src, 9, "kick"));
    }
}
