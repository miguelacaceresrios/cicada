//! Lo que el editor hace por ti al escribir: sangrar con Tab, seguir la
//! sangría al pulsar Intro, comentar líneas, duplicarlas, moverlas y ajustar
//! un número sin teclearlo. Todo trabaja sobre el texto y la selección, en
//! caracteres, para poder probarlo sin interfaz.

use cicada_core::words;

/// El texto tras un cambio y lo que queda seleccionado, en caracteres. Si
/// las dos puntas coinciden, es el cursor.
#[derive(Debug, PartialEq)]
pub struct Edit {
    pub text: String,
    pub selection: (usize, usize),
}

/// Lo que se sangra cada vez: dos espacios, como el cuerpo de una sección.
const INDENT: usize = 2;

/// El byte donde empieza el carácter `ch`.
fn byte(text: &str, ch: usize) -> usize {
    text.char_indices().nth(ch).map_or(text.len(), |(b, _)| b)
}

/// Cuántos caracteres hay antes del byte `b`.
fn chars(text: &str, b: usize) -> usize {
    text[..b].chars().count()
}

fn sorted((a, b): (usize, usize)) -> (usize, usize) {
    (a.min(b), a.max(b))
}

/// Las líneas que toca la selección, en bytes: desde el principio de la
/// primera hasta el final de la última, sin su salto. Si la selección acaba
/// justo al principio de una línea, esa línea no cuenta.
fn block(text: &str, selection: (usize, usize)) -> (usize, usize) {
    let (a, b) = sorted(selection);
    let (from, mut to) = (byte(text, a), byte(text, b));
    if to > from && text[..to].ends_with('\n') {
        to -= 1;
    }
    let start = text[..from].rfind('\n').map_or(0, |i| i + 1);
    let end = text[to..].find('\n').map_or(text.len(), |i| to + i);
    (start, end)
}

/// Cambia cada línea del bloque con `f` y deja seleccionado el bloque
/// entero, para poder repetir.
fn map_block(text: &str, selection: (usize, usize), f: impl Fn(&str) -> String) -> Edit {
    let (start, end) = block(text, selection);
    let lines: Vec<String> = text[start..end].split('\n').map(f).collect();
    let new_block = lines.join("\n");
    let first = chars(text, start);
    let edit = format!("{}{}{}", &text[..start], new_block, &text[end..]);
    Edit {
        selection: (first, first + new_block.chars().count()),
        text: edit,
    }
}

/// Tab: con el cursor, espacios hasta la siguiente columna par; con una
/// selección, dos espacios más a cada línea que toca. egui borraría la
/// selección y pondría un tabulador.
pub fn indent(text: &str, selection: (usize, usize)) -> Edit {
    let (a, b) = sorted(selection);
    if a == b {
        let at = byte(text, a);
        let column = chars(text, at) - chars(text, text[..at].rfind('\n').map_or(0, |i| i + 1));
        let spaces = INDENT - column % INDENT;
        return Edit {
            text: format!("{}{}{}", &text[..at], " ".repeat(spaces), &text[at..]),
            selection: (a + spaces, a + spaces),
        };
    }
    map_block(text, selection, |line| {
        if line.trim().is_empty() {
            line.to_string()
        } else {
            format!("{}{line}", " ".repeat(INDENT))
        }
    })
}

/// Lo que se quita de la sangría de una línea: dos espacios, o un tabulador.
fn outdent(line: &str) -> usize {
    if line.starts_with('\t') {
        1
    } else {
        line.chars().take(INDENT).take_while(|c| *c == ' ').count()
    }
}

/// Mayús+Tab: quita un nivel de sangría a las líneas que toca.
pub fn dedent(text: &str, selection: (usize, usize)) -> Edit {
    let (a, b) = sorted(selection);
    if a == b {
        let at = byte(text, a);
        let start = text[..at].rfind('\n').map_or(0, |i| i + 1);
        let removed = outdent(&text[start..]);
        let column = chars(text, at) - chars(text, start);
        let back = removed.min(column);
        return Edit {
            text: format!("{}{}", &text[..start], &text[start + removed..]),
            selection: (a - back, a - back),
        };
    }
    map_block(text, selection, |line| line[outdent(line)..].to_string())
}

/// Si el código de la línea (sin su comentario) acaba en `:`, abre un
/// bloque: una sección (`drop 16:`) o un `visual:`.
fn opens_block(line: &str) -> bool {
    let code = match line.find(" #") {
        Some(i) => &line[..i],
        None => line,
    };
    !code.trim_start().starts_with('#') && code.trim_end().ends_with(':')
}

/// Intro: la línea nueva sigue la sangría de la de arriba, y entra un nivel
/// tras la cabecera de una sección. Una línea que solo tenía sangría se
/// queda vacía, sin espacios colgando.
pub fn newline(text: &str, selection: (usize, usize)) -> Edit {
    let (a, b) = sorted(selection);
    let (from, to) = (byte(text, a), byte(text, b));
    let start = text[..from].rfind('\n').map_or(0, |i| i + 1);
    let before = &text[start..from];
    let mut indent: String = before.chars().take_while(|c| c.is_whitespace()).collect();
    if opens_block(before) {
        indent.push_str(&" ".repeat(INDENT));
    }
    // Lo que había antes del cursor en su línea, sin espacios al final.
    let kept = if before.trim().is_empty() {
        ""
    } else {
        before.trim_end()
    };
    let head = format!("{}{kept}\n{indent}", &text[..start]);
    let caret = head.chars().count();
    Edit {
        text: format!("{head}{}", &text[to..]),
        selection: (caret, caret),
    }
}

/// Retroceso dentro de la sangría: borra hasta la columna par anterior, como
/// si la sangría fueran tabuladores. Fuera de la sangría, `None`: lo hace
/// egui como siempre.
pub fn backspace(text: &str, selection: (usize, usize)) -> Option<Edit> {
    let (a, b) = selection;
    if a != b || a == 0 {
        return None;
    }
    let at = byte(text, a);
    let start = text[..at].rfind('\n').map_or(0, |i| i + 1);
    let before = &text[start..at];
    if before.is_empty() || !before.chars().all(|c| c == ' ') {
        return None;
    }
    let column = before.chars().count();
    let n = match column % INDENT {
        0 => INDENT,
        r => r,
    };
    Some(Edit {
        text: format!("{}{}", &text[..at - n], &text[at..]),
        selection: (a - n, a - n),
    })
}

/// Comentar o descomentar las líneas que toca la selección: si todas las
/// que tienen algo ya empiezan por `#`, se descomentan; si no, se comentan
/// a la altura de la menos sangrada.
pub fn toggle_comment(text: &str, selection: (usize, usize)) -> Edit {
    let (start, end) = block(text, selection);
    let lines: Vec<&str> = text[start..end].split('\n').collect();
    let filled: Vec<&&str> = lines.iter().filter(|l| !l.trim().is_empty()).collect();
    let all_commented =
        !filled.is_empty() && filled.iter().all(|l| l.trim_start().starts_with('#'));
    let column = filled
        .iter()
        .map(|l| l.len() - l.trim_start().len())
        .min()
        .unwrap_or(0);
    let caret_only = selection.0 == selection.1;
    let edit = map_block(text, selection, |line| {
        if line.trim().is_empty() {
            return line.to_string();
        }
        if all_commented {
            let at = line.find('#').unwrap_or(0);
            let rest = &line[at + 1..];
            let rest = rest.strip_prefix(' ').unwrap_or(rest);
            format!("{}{rest}", &line[..at])
        } else {
            format!("{}# {}", &line[..column], &line[column..])
        }
    });
    if !caret_only {
        return edit;
    }
    // Con solo el cursor, el cursor se queda donde estaba en el texto.
    let old_len = text.chars().count() as isize;
    let new_len = edit.text.chars().count() as isize;
    let caret =
        (selection.0 as isize + new_len - old_len).max(chars(text, start) as isize) as usize;
    Edit {
        selection: (caret, caret),
        ..edit
    }
}

/// Duplica las líneas que toca la selección debajo de ellas, y se va a la
/// copia con la misma selección.
pub fn duplicate(text: &str, selection: (usize, usize)) -> Edit {
    let (start, end) = block(text, selection);
    let copy = &text[start..end];
    let shift = copy.chars().count() + 1;
    Edit {
        text: format!("{}\n{copy}{}", &text[..end], &text[end..]),
        selection: (selection.0 + shift, selection.1 + shift),
    }
}

/// Sube o baja las líneas que toca la selección, una línea. `None` si ya
/// están arriba del todo o abajo del todo.
pub fn move_lines(text: &str, selection: (usize, usize), up: bool) -> Option<Edit> {
    let (start, end) = block(text, selection);
    let moved = &text[start..end];
    if up {
        if start == 0 {
            return None;
        }
        let prev_start = text[..start - 1].rfind('\n').map_or(0, |i| i + 1);
        let prev = &text[prev_start..start - 1];
        let shift = prev.chars().count() + 1;
        Some(Edit {
            text: format!("{}{moved}\n{prev}{}", &text[..prev_start], &text[end..]),
            selection: (selection.0 - shift, selection.1 - shift),
        })
    } else {
        if end == text.len() {
            return None;
        }
        let next_end = text[end + 1..]
            .find('\n')
            .map_or(text.len(), |i| end + 1 + i);
        let next = &text[end + 1..next_end];
        let shift = next.chars().count() + 1;
        Some(Edit {
            text: format!("{}{next}\n{moved}{}", &text[..start], &text[next_end..]),
            selection: (selection.0 + shift, selection.1 + shift),
        })
    }
}

/// El número que hay en el carácter `at` (o justo antes), en bytes. Solo un
/// número suelto: el 2 de `C2`, `drop2` o `F#2` es parte de una palabra.
fn number_at(text: &str, at: usize) -> Option<(usize, usize)> {
    let is_part = |c: char| c.is_ascii_digit() || c == '.' || c == '-';
    let at = byte(text, at);
    let around = |b: usize| text[b..].chars().next().filter(|c| is_part(*c)).map(|_| b);
    let inside = around(at).or_else(|| {
        let prev = text[..at].char_indices().next_back()?.0;
        around(prev)
    })?;
    let start = text[..inside]
        .char_indices()
        .rev()
        .take_while(|(_, c)| is_part(*c))
        .last()
        .map_or(inside, |(i, _)| i);
    let end = text[inside..]
        .char_indices()
        .find(|(_, c)| !is_part(*c))
        .map_or(text.len(), |(i, _)| inside + i);
    let alone_before = text[..start]
        .chars()
        .next_back()
        .is_none_or(|c| c.is_whitespace() || "[<*(:=".contains(c));
    let alone_after = text[end..]
        .chars()
        .next()
        .is_none_or(|c| c.is_whitespace() || "]>*):#".contains(c));
    let digits = text[start..end].chars().any(|c| c.is_ascii_digit());
    (alone_before && alone_after && digits && text[start..end].parse::<f64>().is_ok())
        .then_some((start, end))
}

/// La palabra que va justo antes del número, en su línea: `lpf` en `lpf 900`.
fn word_before(text: &str, start: usize) -> Option<&str> {
    let line_start = text[..start].rfind('\n').map_or(0, |i| i + 1);
    text[line_start..start].split_whitespace().next_back()
}

/// Sube o baja el número que hay en `at` tantos pasos como `steps`. El paso
/// sale de cómo está escrito (`0.85` va de centésima en centésima) y de la
/// palabra que lo lleva: `gain 1` va de 0.1 en 0.1, `lpf 900` de 10 en 10,
/// `bpm 200` de uno en uno. `big` multiplica el paso por diez. Nunca sale
/// del rango de su palabra. Deja el número seleccionado.
pub fn nudge(text: &str, at: usize, steps: i32, big: bool) -> Option<Edit> {
    let (start, end) = number_at(text, at)?;
    let written = &text[start..end];
    let value: f64 = written.parse().ok()?;
    let mut decimals = written.split_once('.').map_or(0, |(_, d)| d.len());
    let word = word_before(text, start).and_then(words::lookup);
    let range = word.and_then(|w| w.range);
    let integer = word.is_some_and(|w| w.integer);
    let mut step = if decimals > 0 {
        10f64.powi(-(decimals as i32))
    } else if !integer && range.is_some_and(|(min, max)| max - min <= 4.0) {
        // `gain 1`, `dist 0`: valores de 0 a 1 (o poco más) escritos sin
        // decimales.
        decimals = 1;
        0.1
    } else if integer || word.is_some_and(|w| w.word == "bpm") {
        1.0
    } else {
        match value.abs() {
            v if v < 100.0 => 1.0,
            v if v < 1000.0 => 10.0,
            v if v < 10_000.0 => 100.0,
            _ => 1000.0,
        }
    };
    if big {
        step *= 10.0;
    }
    let (min, max) = range.unwrap_or(if value < 0.0 {
        (f64::NEG_INFINITY, f64::INFINITY)
    } else {
        (0.0, f64::INFINITY)
    });
    let mut new = (value + step * steps as f64).clamp(min, max);
    if integer {
        new = new.round();
    }
    // En el borde de su rango, no se toca: ni siquiera para reescribirlo.
    if (new - value).abs() < 1e-9 {
        return None;
    }
    let mut formatted = format!("{new:.decimals$}");
    if formatted.starts_with('-') && formatted.trim_start_matches(['-', '0', '.']).is_empty() {
        formatted.remove(0);
    }
    if formatted == written {
        return None;
    }
    let first = chars(text, start);
    Some(Edit {
        selection: (first, first + formatted.chars().count()),
        text: format!("{}{formatted}{}", &text[..start], &text[end..]),
    })
}

/// Si junto al cursor hay un `[`, `]`, `<` o `>`, el par que forma con su
/// pareja, en caracteres: para resaltar los dos. Se mira primero el de
/// después del cursor y luego el de antes. Un patrón cabe en una línea, así
/// que la pareja se busca solo en la suya.
pub fn matching_bracket(text: &str, caret: usize) -> Option<(usize, usize)> {
    let chars: Vec<char> = text.chars().collect();
    [Some(caret), caret.checked_sub(1)]
        .into_iter()
        .flatten()
        .filter(|&at| at < chars.len())
        .find_map(|at| partner(&chars, at).map(|other| (at, other)))
}

fn partner(chars: &[char], at: usize) -> Option<usize> {
    let (open, close, forward) = match chars[at] {
        '[' => ('[', ']', true),
        ']' => ('[', ']', false),
        '<' => ('<', '>', true),
        '>' => ('<', '>', false),
        _ => return None,
    };
    let mut depth = 0i32;
    let mut i = at;
    loop {
        let c = chars[i];
        if c == '\n' && i != at {
            return None;
        }
        if c == open {
            depth += if forward { 1 } else { -1 };
        } else if c == close {
            depth += if forward { -1 } else { 1 };
        }
        if depth == 0 {
            return Some(i);
        }
        i = if forward {
            (i + 1 < chars.len()).then_some(i + 1)?
        } else {
            i.checked_sub(1)?
        };
    }
}

/// La palabra del lenguaje que hay en el carácter `at`, si la hay, y la
/// palabra que lleva el número que hay en `at`, si es un número: lo que la
/// ayuda del editor explica al pasar el ratón.
pub fn word_at(text: &str, at: usize) -> Option<(&'static words::Word, bool)> {
    if let Some((start, _)) = number_at(text, at) {
        return word_before(text, start)
            .and_then(words::lookup)
            .filter(|w| w.range.is_some())
            .map(|w| (w, true));
    }
    let b = byte(text, at);
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    if !text[b..].chars().next().is_some_and(is_word) {
        return None;
    }
    let start = text[..b]
        .char_indices()
        .rev()
        .take_while(|(_, c)| is_word(*c))
        .last()
        .map_or(b, |(i, _)| i);
    let end = text[b..]
        .char_indices()
        .find(|(_, c)| !is_word(*c))
        .map_or(text.len(), |(i, _)| b + i);
    // Dentro de un comentario o de un texto entre comillas, nada.
    let line = &text[text[..start].rfind('\n').map_or(0, |i| i + 1)..start];
    if line.contains('#') || line.matches('"').count() % 2 == 1 {
        return None;
    }
    words::lookup(&text[start..end]).map(|w| (w, false))
}

/// Lo que el autocompletado ofrece con el cursor en `caret`: dónde empieza
/// la palabra a medias y las palabras que la terminan, del lenguaje o
/// nombres de pista declarados en la pieza. Nada si la palabra tiene menos
/// de dos letras, si el cursor está en medio de una palabra o si está en un
/// comentario o entre comillas.
pub fn completions(text: &str, caret: usize) -> Option<(usize, Vec<String>)> {
    const MAX: usize = 8;
    let b = byte(text, caret);
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    if text[b..].chars().next().is_some_and(is_word) {
        return None;
    }
    let start = text[..b]
        .char_indices()
        .rev()
        .take_while(|(_, c)| is_word(*c))
        .last()
        .map_or(b, |(i, _)| i);
    let prefix = &text[start..b];
    if prefix.chars().count() < 2 || prefix.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let line = &text[text[..start].rfind('\n').map_or(0, |i| i + 1)..start];
    if line.contains('#') || line.matches('"').count() % 2 == 1 {
        return None;
    }
    let lower = prefix.to_lowercase();
    let fits = |w: &str| w.to_lowercase().starts_with(&lower) && w != prefix;
    // Primero las pistas de la pieza, que son lo que más se escribe.
    let mut items: Vec<String> = Vec::new();
    for name in declared(text) {
        if fits(name) && !items.iter().any(|i| i == name) {
            items.push(name.to_string());
        }
    }
    let mut known: Vec<&str> = words::WORDS
        .iter()
        .map(|w| w.word)
        .filter(|w| fits(w))
        .collect();
    known.sort_by_key(|w| (w.chars().count(), *w));
    for w in known {
        if !items.iter().any(|i| i == w) {
            items.push(w.to_string());
        }
    }
    items.truncate(MAX);
    (!items.is_empty()).then(|| (chars(text, start), items))
}

/// Los nombres de pista declarados: lo que va antes del `=` en
/// `bass = synth saw`.
fn declared(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter_map(|line| {
        let (name, _) = line.split_once('=')?;
        let name = name.trim();
        (!name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_')).then_some(name)
    })
}

/// Cambia la palabra a medias, de `start` al cursor, por `word`.
pub fn complete(text: &str, start: usize, caret: usize, word: &str) -> Edit {
    let (a, b) = (byte(text, start), byte(text, caret));
    let text = format!("{}{word}{}", &text[..a], &text[b..]);
    let at = start + word.chars().count();
    Edit {
        text,
        selection: (at, at),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Texto con `|` donde va el cursor, o `[` y `]` alrededor de la selección.
    fn at(marked: &str) -> (String, (usize, usize)) {
        let text: String = marked.chars().filter(|c| !"|[]".contains(*c)).collect();
        let pos = |m: char| marked.chars().position(|c| c == m);
        let selection = match pos('|') {
            Some(p) => (p, p),
            None => {
                let a = pos('[').unwrap();
                (a, pos(']').unwrap() - 1)
            }
        };
        (text, selection)
    }

    /// El resultado, con la misma notación.
    fn show(edit: &Edit) -> String {
        let (a, b) = edit.selection;
        let mut out = String::new();
        for (i, c) in edit.text.chars().chain(std::iter::once('\0')).enumerate() {
            if a == b && i == a {
                out.push('|');
            } else if a != b && i == a {
                out.push('[');
            } else if a != b && i == b {
                out.push(']');
            }
            if c != '\0' {
                out.push(c);
            }
        }
        out
    }

    fn run(f: impl Fn(&str, (usize, usize)) -> Edit, marked: &str) -> String {
        let (text, selection) = at(marked);
        show(&f(&text, selection))
    }

    #[test]
    fn tab_indents_the_lines_instead_of_deleting_them() {
        assert_eq!(run(indent, "drop 4:\n|kick x"), "drop 4:\n  |kick x");
        assert_eq!(run(indent, "kick| x"), "kick  | x");
        assert_eq!(run(indent, " |x"), "  |x");
        assert_eq!(
            run(indent, "[kick x\nbajo C1]\n"),
            "[  kick x\n  bajo C1]\n"
        );
        // Las líneas vacías no se llenan de espacios.
        assert_eq!(run(indent, "[a\n\nb]"), "[  a\n\n  b]");
    }

    #[test]
    fn shift_tab_takes_one_level_off() {
        assert_eq!(run(dedent, "    kick| x"), "  kick| x");
        assert_eq!(run(dedent, " |x"), "|x");
        assert_eq!(run(dedent, "[  a\n    b]"), "[a\n  b]");
    }

    #[test]
    fn enter_keeps_the_indentation_and_opens_sections() {
        assert_eq!(run(newline, "drop 16:|"), "drop 16:\n  |");
        assert_eq!(
            run(newline, "drop 16:  # el drop|"),
            "drop 16:  # el drop\n  |"
        );
        assert_eq!(run(newline, "  kick x...|"), "  kick x...\n  |");
        assert_eq!(run(newline, "visual:|"), "visual:\n  |");
        assert_eq!(run(newline, "bpm 200|"), "bpm 200\n|");
        // Una línea que solo tenía sangría no se queda con espacios.
        assert_eq!(run(newline, "  kick x\n  |"), "  kick x\n\n  |");
        // Partir una línea por la mitad.
        assert_eq!(run(newline, "  kick |x..."), "  kick\n  |x...");
    }

    #[test]
    fn backspace_inside_the_indentation_removes_a_level() {
        let (text, sel) = at("drop 4:\n    |kick");
        assert_eq!(show(&backspace(&text, sel).unwrap()), "drop 4:\n  |kick");
        let (text, sel) = at("drop 4:\n   |kick");
        assert_eq!(show(&backspace(&text, sel).unwrap()), "drop 4:\n  |kick");
        // Fuera de la sangría lo hace egui.
        let (text, sel) = at("kick x|");
        assert!(backspace(&text, sel).is_none());
    }

    #[test]
    fn comments_go_on_and_off() {
        assert_eq!(run(toggle_comment, "  kick| x"), "  # kick| x");
        assert_eq!(run(toggle_comment, "  # kick| x"), "  kick| x");
        assert_eq!(
            run(toggle_comment, "[  kick x\n    bajo C1]"),
            "[  # kick x\n  #   bajo C1]"
        );
        assert_eq!(
            run(toggle_comment, "[  # kick x\n  # bajo C1]"),
            "[  kick x\n  bajo C1]"
        );
    }

    #[test]
    fn duplicate_and_move() {
        assert_eq!(run(duplicate, "kick x|\nhat x"), "kick x\nkick x|\nhat x");
        let (text, sel) = at("a\nb|\nc");
        assert_eq!(show(&move_lines(&text, sel, true).unwrap()), "b|\na\nc");
        assert_eq!(show(&move_lines(&text, sel, false).unwrap()), "a\nc\nb|");
        let (text, sel) = at("a|\nb");
        assert!(move_lines(&text, sel, true).is_none());
    }

    #[test]
    fn numbers_move_by_what_they_say() {
        let nudged = |marked: &str, steps: i32, big: bool| {
            let (text, (a, _)) = at(marked);
            nudge(&text, a, steps, big).map(|e| e.text)
        };
        assert_eq!(nudged("gain 0.|85", 1, false).as_deref(), Some("gain 0.86"));
        assert_eq!(nudged("gain |1", 1, false).as_deref(), Some("gain 1.1"));
        assert_eq!(nudged("lpf 9|00", -1, false).as_deref(), Some("lpf 890"));
        assert_eq!(nudged("lpf 900|", 1, true).as_deref(), Some("lpf 1000"));
        assert_eq!(nudged("bpm 2|00", 1, false).as_deref(), Some("bpm 201"));
        assert_eq!(nudged("seed |2026", 1, false).as_deref(), Some("seed 2027"));
        assert_eq!(nudged("drop 1|6:", 1, false).as_deref(), Some("drop 17:"));
        assert_eq!(nudged("hat x*1|6", -1, false).as_deref(), Some("hat x*15"));
        // Nunca sale de su rango.
        assert_eq!(nudged("dist 1.|0", 1, false), None);
        assert_eq!(nudged("pan -|1", -1, false), None);
        assert_eq!(nudged("pan -0.|1", 1, false).as_deref(), Some("pan 0.0"));
        assert_eq!(nudged("voices |9", 1, false), None);
        // Las notas y los nombres no son números.
        assert_eq!(nudged("bajo C|2", 1, false), None);
        assert_eq!(nudged("drop|2 16:", 1, false), None);
    }

    #[test]
    fn brackets_find_their_partner() {
        // Aquí `[` y `]` son del patrón: el cursor va por posición.
        let line = "kick [x [x x]]";
        assert_eq!(matching_bracket(line, 5), Some((5, 13)));
        assert_eq!(matching_bracket(line, 8), Some((8, 12)));
        assert_eq!(matching_bracket(line, 14), Some((13, 5)));
        assert_eq!(matching_bracket("bajo <C1 <G0 A0>>", 5), Some((5, 16)));
        assert_eq!(matching_bracket("kick x...", 6), None);
        // Sin pareja en su línea, nada.
        assert_eq!(matching_bracket("kick [x x\n]", 5), None);
    }

    #[test]
    fn the_help_knows_the_word_under_the_pointer() {
        let word = |marked: &str| {
            let (text, (a, _)) = at(marked);
            word_at(&text, a).map(|(w, number)| (w.word, number))
        };
        assert_eq!(word("bajo = synth saw l|pf 900"), Some(("lpf", false)));
        assert_eq!(word("bajo = synth saw lpf 9|00"), Some(("lpf", true)));
        assert_eq!(word("ver kick on|da roja"), Some(("onda", false)));
        assert_eq!(word("bajo C|1"), None);
        assert_eq!(word("# un co|mentario con lpf"), None);
        assert_eq!(word("t = sample \"sonidos/ga|in.wav\""), None);
    }

    #[test]
    fn completion_offers_words_and_track_names() {
        let (text, (caret, _)) = at("bassline = synth saw\nintro 4:\n  ba|");
        let (start, items) = completions(&text, caret).unwrap();
        assert_eq!(start, caret - 2);
        assert_eq!(items[0], "bassline");
        let edit = complete(&text, start, caret, &items[0]);
        assert!(edit.text.ends_with("  bassline"));
        assert_eq!(
            edit.selection,
            (edit.text.chars().count(), edit.text.chars().count())
        );

        let (text, (caret, _)) = at("x = synth sa|");
        assert!(
            completions(&text, caret)
                .unwrap()
                .1
                .contains(&"saw".to_string())
        );
        // Una letra sola, un comentario, entre comillas o a mitad de palabra: nada.
        for marked in ["s|", "# sa|", "title \"sa|", "s|aw", "sa|w"] {
            let (text, (caret, _)) = at(marked);
            assert!(completions(&text, caret).is_none(), "{marked}");
        }
    }
}
