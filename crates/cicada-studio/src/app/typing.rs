//! Las teclas y la rueda del editor: lo que hace `editing` (sangrar,
//! comentar, ajustar números…) llevado al texto y al cursor de egui.

use egui::{Key, Modifiers};

use super::*;
use crate::editing::Edit;

/// Lo que hay que girar la rueda para un paso, en puntos (una muesca).
const WHEEL_STEP: f32 = 40.0;

impl Studio {
    /// Los atajos del editor que egui no tiene, o que hace de otra manera:
    /// Tab con varias líneas seleccionadas las borraría.
    pub(super) fn editor_keys(&mut self, ui: &mut egui::Ui, id: egui::Id, now: f64) {
        let selection = self.selection(ui.ctx(), id);
        if self.completion_keys(ui, id, selection, now) {
            return;
        }
        let shift = ui.input(|i| i.modifiers.shift);
        let pressed = |mods: Modifiers, key: Key| ui.input_mut(|i| i.consume_key(mods, key));
        let text = self.source.as_str();
        // `consume_key` no mira Mayús ni Alt de más: lo más concreto, antes.
        let edit =
            if pressed(Modifiers::COMMAND, Key::Slash) || pressed(Modifiers::COMMAND, Key::Num7) {
                // Ctrl + /, que en un teclado español es Ctrl + Mayús + 7.
                Some(editing::toggle_comment(text, selection))
            } else if pressed(Modifiers::COMMAND, Key::D) {
                Some(editing::duplicate(text, selection))
            } else if pressed(Modifiers::ALT, Key::ArrowUp) {
                editing::move_lines(text, selection, true)
            } else if pressed(Modifiers::ALT, Key::ArrowDown) {
                editing::move_lines(text, selection, false)
            } else if pressed(Modifiers::COMMAND, Key::ArrowUp) {
                editing::nudge(text, selection.1, 1, shift)
            } else if pressed(Modifiers::COMMAND, Key::ArrowDown) {
                editing::nudge(text, selection.1, -1, shift)
            } else if pressed(Modifiers::SHIFT, Key::Tab) {
                Some(editing::dedent(text, selection))
            } else if pressed(Modifiers::NONE, Key::Tab) {
                Some(editing::indent(text, selection))
            } else if pressed(Modifiers::NONE, Key::Enter) {
                Some(editing::newline(text, selection))
            } else if ui.input(|i| i.key_pressed(Key::Backspace) && i.modifiers.is_none()) {
                // Solo dentro de la sangría; si no, el retroceso es el de egui.
                let edit = editing::backspace(text, selection);
                if edit.is_some() {
                    ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Backspace));
                }
                edit
            } else {
                None
            };
        if let Some(edit) = edit {
            self.apply_edit(ui.ctx(), id, edit, now);
        }
    }

    /// Lo que el autocompletado ofrece ahora: solo justo tras escribir, con
    /// el cursor sin selección donde se quedó.
    pub(super) fn completion(&self, selection: (usize, usize)) -> Option<(usize, Vec<String>)> {
        let (a, b) = selection;
        if a != b || self.typed_at != Some(b) {
            return None;
        }
        editing::completions(&self.source, b)
    }

    /// Con el menú abierto: ↑ ↓ eligen, Tab o Intro ponen la palabra y Esc
    /// lo cierra. Dice si se ha usado la tecla.
    fn completion_keys(
        &mut self,
        ui: &mut egui::Ui,
        id: egui::Id,
        selection: (usize, usize),
        now: f64,
    ) -> bool {
        let Some((start, items)) = self.completion(selection) else {
            self.complete_pick = 0;
            return false;
        };
        let pressed = |key: Key| ui.input_mut(|i| i.consume_key(Modifiers::NONE, key));
        let pick = self.complete_pick.min(items.len() - 1);
        if pressed(Key::Escape) {
            self.typed_at = None;
        } else if pressed(Key::ArrowDown) {
            self.complete_pick = (pick + 1) % items.len();
        } else if pressed(Key::ArrowUp) {
            self.complete_pick = (pick + items.len() - 1) % items.len();
        } else if pressed(Key::Tab) || pressed(Key::Enter) {
            let edit = editing::complete(&self.source, start, selection.1, &items[pick]);
            self.apply_edit(ui.ctx(), id, edit, now);
            self.typed_at = None;
            self.complete_pick = 0;
        } else {
            return false;
        }
        true
    }

    /// La rueda sobre el código: con Alt ajusta el número que hay debajo del
    /// ratón, con Ctrl cambia el tamaño de la letra.
    pub(super) fn editor_wheel(&mut self, ui: &mut egui::Ui, id: egui::Id, code: Rect, now: f64) {
        let over = ui
            .input(|i| i.pointer.hover_pos())
            .filter(|p| code.contains(*p));
        let Some(pointer) = over else {
            self.wheel = 0.0;
            return;
        };

        let zoom = ui.input(|i| i.zoom_delta());
        if zoom != 1.0 {
            self.zoom += zoom.ln();
            if self.zoom.abs() > 0.08 {
                let size =
                    (self.editor_size + self.zoom.signum()).clamp(EDITOR_SIZES.0, EDITOR_SIZES.1);
                self.zoom = 0.0;
                if size != self.editor_size {
                    self.editor_size = size;
                    self.info(format!("Letra del código: {size}"));
                }
            }
        }

        let (alt, shift) = ui.input(|i| (i.modifiers.alt, i.modifiers.shift));
        if !alt {
            self.wheel = 0.0;
            return;
        }
        // Con Alt la rueda es para los números: el código no se desplaza.
        let turned: f32 = ui.input_mut(|i| {
            i.smooth_scroll_delta = egui::Vec2::ZERO;
            i.events
                .iter()
                .map(|e| match e {
                    egui::Event::MouseWheel { unit, delta, .. } => {
                        let d = delta.x + delta.y;
                        match unit {
                            egui::MouseWheelUnit::Point => d / WHEEL_STEP,
                            egui::MouseWheelUnit::Line => d,
                            egui::MouseWheelUnit::Page => d * 3.0,
                        }
                    }
                    _ => 0.0,
                })
                .sum()
        });
        self.wheel += turned;
        let steps = self.wheel.trunc();
        if steps == 0.0 {
            return;
        }
        self.wheel -= steps;
        let Some((galley, origin)) = &self.editor_galley else {
            return;
        };
        let Some(at) = editor::char_under(galley, pointer - *origin) else {
            return;
        };
        if let Some(edit) = editing::nudge(&self.source, at, steps as i32, shift) {
            self.apply_edit(ui.ctx(), id, edit, now);
        }
    }

    /// La selección del editor, en caracteres; sin estado, el final.
    fn selection(&self, ctx: &egui::Context, id: egui::Id) -> (usize, usize) {
        egui::TextEdit::load_state(ctx, id)
            .and_then(|s| s.cursor.char_range())
            .map_or_else(
                || {
                    let end = self.source.chars().count();
                    (end, end)
                },
                |r| (r.secondary.index.0, r.primary.index.0),
            )
    }

    /// Pone el texto nuevo y su selección, y lo manda a compilar como si se
    /// hubiera tecleado.
    fn apply_edit(&mut self, ctx: &egui::Context, id: egui::Id, edit: Edit, now: f64) {
        self.source = edit.text;
        let mut state = egui::TextEdit::load_state(ctx, id).unwrap_or_default();
        let (a, b) = edit.selection;
        state
            .cursor
            .set_char_range(Some(egui::text::CCursorRange::two(
                egui::text::CCursor::new(a),
                egui::text::CCursor::new(b),
            )));
        state.store(ctx, id);
        self.edited_at = now;
    }
}

/// Todos los atajos de Studio, por grupos.
const SHORTCUTS: &[(&str, &[(&str, &str)])] = &[
    (
        "Sonido",
        &[
            ("Ctrl+P", "buscar cualquier comando"),
            ("F5", "reproducir o pausar"),
            ("Ctrl+L", "repetir la sección que suena"),
        ],
    ),
    (
        "Editor",
        &[
            ("Tab · Mayús+Tab", "sangrar o quitar sangría"),
            (
                "Tab · Intro",
                "con sugerencias abiertas, poner la palabra (Esc las cierra)",
            ),
            ("Ctrl+/", "comentar o descomentar"),
            ("Ctrl+D", "duplicar la línea"),
            ("Alt+↑ ↓", "mover la línea"),
            ("Ctrl+↑ ↓", "ajustar el número del cursor"),
            ("Alt+rueda", "ajustar el número bajo el ratón"),
            ("Ctrl+rueda", "letra más grande o más pequeña"),
            ("Ctrl+Z · Ctrl+Y", "deshacer o rehacer"),
        ],
    ),
    (
        "Piezas",
        &[
            ("Ctrl+S", "guardar"),
            ("Ctrl+O", "abrir"),
            ("Ctrl+N", "pieza nueva"),
            ("Ctrl+W", "cerrar la pestaña"),
            ("Ctrl+Tab", "la pestaña siguiente"),
            ("F1", "guías"),
        ],
    ),
];

/// La ayuda de «atajos», debajo del editor: una sola tabla, para que las
/// descripciones de todos los grupos empiecen a la misma altura.
pub(super) fn shortcuts(ui: &mut egui::Ui, t: &Theme) {
    egui::Grid::new("atajos")
        .num_columns(2)
        .spacing(vec2(14.0, 3.0))
        .min_row_height(0.0)
        .show(ui, |ui| {
            for (k, (group, keys)) in SHORTCUTS.iter().enumerate() {
                if k > 0 {
                    ui.add_space(6.0);
                    ui.end_row();
                }
                ui.label(
                    RichText::new(*group)
                        .family(theme::bold())
                        .size(12.0)
                        .color(t.accent),
                );
                ui.end_row();
                for (key, what) in *keys {
                    ui.label(
                        RichText::new(*key)
                            .family(theme::mono_bold())
                            .size(12.0)
                            .color(t.text),
                    );
                    ui.label(RichText::new(*what).size(12.5).color(t.dim));
                    ui.end_row();
                }
            }
        });
}
