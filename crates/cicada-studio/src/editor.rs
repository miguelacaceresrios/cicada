//! Resaltado del editor con los colores del tema, más los pasos que suenan
//! iluminados y los errores subrayados.

use cicada_core::Diagnostic;
use cicada_visual::palette::{Token, is_section_header, syntax};
use cicada_visual::timeline::Active;
use eframe::egui::{
    self, Align2, FontId, Galley, Painter, Pos2, RichText, Stroke, TextFormat, Vec2, pos2,
    text::LayoutJob,
};

use crate::editing;
use crate::theme::{self, Theme};

/// `brackets` es la pareja de corchetes (o de `< >`) que hay junto al
/// cursor, en caracteres: se resaltan las dos.
pub fn layout_job(
    text: &str,
    font: FontId,
    active: &[Active],
    errors: &[Diagnostic],
    brackets: Option<(usize, usize)>,
    t: &Theme,
) -> LayoutJob {
    let mut job = LayoutJob::default();
    let mut run = String::new();
    let mut run_format: Option<TextFormat> = None;
    // El carácter por el que va, contando desde el principio del texto.
    let mut at = 0;

    for (index, line) in text.split_inclusive('\n').enumerate() {
        let line_no = index + 1;
        let chars: Vec<char> = line.trim_end_matches(['\n', '\r']).chars().collect();
        let tokens = syntax(&chars, is_section_header(&chars));

        for (k, ch) in line.chars().enumerate() {
            let col = k + 1;
            let mut format = TextFormat {
                font_id: font.clone(),
                // Un poco de aire entre líneas: el código se lee mejor.
                line_height: Some((font.size * 1.5).round()),
                color: t.token(tokens.get(k).copied().unwrap_or(Token::Text)),
                ..Default::default()
            };
            let lit = active
                .iter()
                .filter(|a| {
                    a.src.line == line_no && (a.src.col..a.src.col + a.src.len).contains(&col)
                })
                .max_by(|a, b| a.intensity.total_cmp(&b.intensity));
            if let Some(a) = lit {
                let color = t.role(a.role);
                format.background = color.gamma_multiply(a.intensity * 0.9);
                if a.intensity > 0.45 {
                    format.color = theme::ink_on(color);
                }
            }
            // `d.file` marca los errores que están en una paleta importada:
            // sus líneas no corresponden a este texto.
            let error = errors.iter().any(|d| {
                d.file.is_none()
                    && d.pos.line == line_no
                    && (d.pos.col..d.pos.col + d.pos.len.max(1)).contains(&col)
            });
            if error {
                format.background = t.accent.gamma_multiply(0.35);
                format.underline = Stroke::new(1.5, t.accent);
            }
            if brackets.is_some_and(|(a, b)| at == a || at == b) {
                format.background = t.raised;
                format.color = t.text;
            }
            at += 1;

            if run_format.as_ref() != Some(&format) {
                if let Some(f) = run_format.take() {
                    job.append(&run, 0.0, f);
                }
                run.clear();
                run_format = Some(format);
            }
            run.push(ch);
        }
    }
    match run_format {
        Some(f) => job.append(&run, 0.0, f),
        // Un archivo vacío también necesita la fuente para colocar el cursor.
        None => job.append(
            "",
            0.0,
            TextFormat {
                font_id: font,
                ..Default::default()
            },
        ),
    }
    job
}

/// Números de línea junto al texto ya maquetado. Una línea larga se parte en
/// varias filas, y su número va en la primera; las líneas con error salen en
/// rojo.
pub fn paint_gutter(
    painter: &Painter,
    right: f32,
    text: (&Galley, Pos2),
    font: FontId,
    errors: &[Diagnostic],
    current: Option<usize>,
    t: &Theme,
) {
    let (galley, origin) = text;
    let mut line = 1;
    let mut starts_line = true;
    for row in &galley.rows {
        if starts_line {
            let failed = errors
                .iter()
                .any(|d| d.file.is_none() && d.pos.line == line);
            let color = match (failed, current == Some(line)) {
                (true, _) => t.accent,
                (_, true) => t.text,
                _ => t.gutter,
            };
            let y = row.rect().center().y + origin.y;
            painter.text(
                pos2(right, y),
                Align2::RIGHT_CENTER,
                line.to_string(),
                font.clone(),
                color,
            );
        }
        starts_line = row.ends_with_newline;
        line += usize::from(row.ends_with_newline);
    }
}

/// El carácter que hay bajo `pos` (relativa al texto maquetado), si hay
/// uno: a la derecha del final de una línea o debajo de la última no hay.
pub fn char_under(galley: &Galley, pos: Vec2) -> Option<usize> {
    let cursor = galley.cursor_from_pos(pos);
    let caret = galley.pos_from_cursor(cursor);
    if pos.y < caret.min.y - 2.0 || pos.y > caret.max.y + 2.0 {
        return None;
    }
    let index = cursor.index.0;
    if pos.x < caret.min.x {
        index.checked_sub(1)
    } else if pos.x - caret.min.x > caret.height() {
        None
    } else {
        Some(index)
    }
}

/// Al pasar el ratón por una palabra del lenguaje, qué hace; por un número,
/// de qué es y cómo ajustarlo sin teclear.
pub fn word_help(response: &egui::Response, text: &str, galley: &Galley, origin: Pos2, t: &Theme) {
    let Some(pointer) = response.hover_pos() else {
        return;
    };
    let Some(at) = char_under(galley, pointer - origin) else {
        return;
    };
    let Some((word, number)) = editing::word_at(text, at) else {
        return;
    };
    response.clone().on_hover_ui_at_pointer(|ui| {
        ui.set_max_width(340.0);
        ui.spacing_mut().item_spacing.y = 4.0;
        ui.label(
            RichText::new(word.word)
                .family(theme::mono_bold())
                .size(13.0)
                .color(t.accent),
        );
        ui.label(RichText::new(word.help).size(13.0).color(t.text));
        let hint = if number {
            "Alt + rueda, o Ctrl + ↑ ↓, para ajustarlo · con Mayús, de diez en diez"
        } else {
            word.kind.place()
        };
        ui.label(RichText::new(hint).size(11.5).color(t.dim));
    });
}
