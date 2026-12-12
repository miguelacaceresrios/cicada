//! La paleta de comandos (Ctrl+P): todo lo que hay en los menús, a mano
//! escribiendo un trozo de su nombre. «exp ver» encuentra «Exportar vídeo
//! vertical»; da igual las tildes y las mayúsculas.

use egui::{Key, Modifiers};

use super::*;
use crate::templates::TEMPLATES;

/// Lo que puede hacer la paleta.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Command {
    New,
    Template(usize),
    Open,
    Save,
    CloseTab,
    History,
    Report,
    Updates,
    Play,
    Stop,
    Loop,
    Guides,
    ImportFile,
    ImportLink,
    Library,
    ExportWav,
    ExportVideo(usize),
    Theme(usize),
    Zoom(usize),
    Calm,
}

/// La paleta abierta: lo escrito y la opción elegida.
#[derive(Default)]
pub(super) struct Palette {
    query: String,
    pick: usize,
}

impl Palette {
    pub(super) fn with(query: String) -> Palette {
        Palette { query, pick: 0 }
    }
}

/// Cuántas opciones se ven a la vez.
const SHOWN: usize = 9;

/// Sin tildes y en minúsculas, para comparar.
fn plain(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' => 'a',
            'é' | 'è' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            other => other,
        })
        .collect()
}

/// Si `label` encaja con lo escrito y cuánto: cada palabra escrita tiene
/// que ser el principio de alguna palabra de la etiqueta, o al menos estar
/// dentro. Más puntos si empieza palabra y si va en orden. `None` si no.
pub(super) fn score(label: &str, query: &str) -> Option<u32> {
    let label = plain(label);
    let words: Vec<&str> = label
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let mut total = 0;
    let mut last = 0;
    for part in plain(query).split_whitespace() {
        if let Some(i) = words.iter().position(|w| w.starts_with(part)) {
            total += 10 + u32::from(i >= last) * 5;
            last = i;
        } else if label.contains(part) {
            total += 3;
        } else {
            return None;
        }
    }
    Some(total)
}

impl Studio {
    /// Todo lo que se puede pedir: etiqueta, atajo y comando.
    fn commands(&self) -> Vec<(String, &'static str, Command)> {
        let mut all: Vec<(String, &'static str, Command)> = vec![
            ("Nueva pieza".into(), "Ctrl+N", Command::New),
            ("Abrir…".into(), "Ctrl+O", Command::Open),
            ("Guardar".into(), "Ctrl+S", Command::Save),
            ("Cerrar pestaña".into(), "Ctrl+W", Command::CloseTab),
            ("Versiones anteriores…".into(), "", Command::History),
            ("Reproducir o pausar".into(), "F5", Command::Play),
            ("Parar y volver al inicio".into(), "", Command::Stop),
            (
                "Repetir la sección que suena".into(),
                "Ctrl+L",
                Command::Loop,
            ),
            ("Guías".into(), "F1", Command::Guides),
            ("Importar archivo de audio…".into(), "", Command::ImportFile),
            ("Importar desde un enlace…".into(), "", Command::ImportLink),
            ("Biblioteca de sonidos".into(), "", Command::Library),
            ("Exportar audio WAV".into(), "", Command::ExportWav),
        ];
        for (i, t) in TEMPLATES.iter().enumerate() {
            all.push((
                format!("Nueva desde plantilla: {}", t.name),
                "",
                Command::Template(i),
            ));
        }
        for (i, f) in VIDEO_FORMATS.iter().enumerate() {
            all.push((
                format!("Exportar {} ({})", f.label.to_lowercase(), f.hint),
                "",
                Command::ExportVideo(i),
            ));
        }
        for (i, t) in THEMES.iter().enumerate() {
            all.push((format!("Tema: {}", t.name), "", Command::Theme(i)));
        }
        for (i, (_, label)) in UI_ZOOMS.iter().enumerate() {
            all.push((
                format!("Tamaño de la interfaz: {label}"),
                "",
                Command::Zoom(i),
            ));
        }
        let calm = if self.calm {
            "Visuales calmados: quitar"
        } else {
            "Visuales calmados: poner"
        };
        all.push((calm.into(), "", Command::Calm));
        all.push(("Copiar informe de fallo".into(), "", Command::Report));
        all.push(("Buscar actualizaciones".into(), "", Command::Updates));
        all
    }

    /// Lo que encaja con lo escrito, lo mejor primero. Sin nada escrito,
    /// todo en su orden.
    fn matching(&self, query: &str) -> Vec<(String, &'static str, Command)> {
        let mut found: Vec<(u32, usize, (String, &'static str, Command))> = self
            .commands()
            .into_iter()
            .enumerate()
            .filter_map(|(i, c)| score(&c.0, query).map(|s| (s, i, c)))
            .collect();
        found.sort_by_key(|(s, i, _)| (std::cmp::Reverse(*s), *i));
        found.into_iter().map(|(_, _, c)| c).collect()
    }

    pub(super) fn run_command(&mut self, ctx: &egui::Context, command: Command) {
        match command {
            Command::New => self.new_file(),
            Command::Template(i) => self.new_file_with(TEMPLATES[i].code),
            Command::Open => self.open_dialog(),
            Command::Save => {
                self.save_file();
            }
            Command::CloseTab => self.close_tab(self.tab),
            Command::History => match self.path.as_deref() {
                Some(path) => self.history = Some(crate::history::list(path)),
                None => self.info("Guarda la pieza para empezar a llevar sus versiones"),
            },
            Command::Report => {
                let gpu = self.vis.as_ref().map(|v| v.adapter_name().to_string());
                let report =
                    crate::report::build(gpu.as_deref(), &self.errors, self.crash.as_deref());
                ctx.copy_text(report);
                self.info("Informe copiado: pégalo donde nos escribas");
            }
            Command::Updates => self.check_updates(true),
            Command::Play => self.toggle_play(),
            Command::Stop => self.stop(),
            Command::Loop => self.toggle_loop_here(),
            Command::Guides => self.toggle_guides(),
            Command::ImportFile => self.import_dialog(),
            Command::ImportLink => self.open_link(None),
            Command::Library => self.library_open = true,
            Command::ExportWav | Command::ExportVideo(_) => {
                if self.program.is_none() || self.export.is_some() {
                    self.info(
                        "Para exportar, la pieza tiene que compilar y no estar exportando ya",
                    );
                } else if let Command::ExportVideo(i) = command {
                    self.export_video(ctx, VIDEO_FORMATS[i]);
                } else {
                    self.export_wav(ctx);
                }
            }
            Command::Theme(i) => {
                self.theme = i;
                theme::apply(ctx, &THEMES[i]);
            }
            Command::Zoom(i) => {
                self.ui_zoom = UI_ZOOMS[i].0;
                ctx.set_zoom_factor(self.ui_zoom);
            }
            Command::Calm => {
                self.calm = !self.calm;
                self.drawn = None;
            }
        }
    }

    /// Ctrl+P abre la paleta; dentro, ↑ ↓ eligen, Intro hace y Esc cierra.
    pub(super) fn command_palette(&mut self, ctx: &egui::Context) {
        if ctx.input_mut(|i| {
            i.consume_key(Modifiers::COMMAND, Key::P)
                || i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::P)
        }) {
            self.palette = match self.palette {
                Some(_) => None,
                None => Some(Palette::default()),
            };
        }
        let Some(palette) = &self.palette else {
            return;
        };
        let found = self.matching(&palette.query);
        let t = self.theme();
        let mut query = palette.query.clone();
        let mut pick = palette.pick.min(found.len().saturating_sub(1));
        let mut chosen = None;
        let mut close = false;

        let (down, up, enter, escape) = ctx.input_mut(|i| {
            (
                i.consume_key(Modifiers::NONE, Key::ArrowDown),
                i.consume_key(Modifiers::NONE, Key::ArrowUp),
                i.consume_key(Modifiers::NONE, Key::Enter),
                i.consume_key(Modifiers::NONE, Key::Escape),
            )
        });
        if !found.is_empty() {
            if down {
                pick = (pick + 1) % found.len();
            }
            if up {
                pick = (pick + found.len() - 1) % found.len();
            }
            if enter {
                chosen = Some(found[pick].2);
            }
        }
        close |= escape;

        let screen = ctx.content_rect();
        let area = egui::Area::new(egui::Id::new("paleta-comandos"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos2(screen.center().x - 260.0, screen.top() + 70.0))
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(t.bar)
                    .stroke(Stroke::new(1.0, t.accent.gamma_multiply(0.6)))
                    .corner_radius(12.0)
                    .inner_margin(10.0)
                    .show(ui, |ui| {
                        ui.set_width(520.0);
                        let edit = ui.add(
                            egui::TextEdit::singleline(&mut query)
                                .hint_text("Escribe lo que quieres hacer…")
                                .desired_width(f32::INFINITY)
                                .font(FontId::new(15.0, theme::bold())),
                        );
                        edit.request_focus();
                        if edit.changed() {
                            pick = 0;
                        }
                        ui.add_space(6.0);
                        if found.is_empty() {
                            ui.label(RichText::new("Nada con ese nombre").size(13.0).color(t.dim));
                        }
                        // La ventana de opciones sigue a la elegida.
                        let first = pick.saturating_sub(SHOWN - 1);
                        for (i, (label, keys, command)) in
                            found.iter().enumerate().skip(first).take(SHOWN)
                        {
                            let on = i == pick;
                            let row = ui
                                .horizontal(|ui| {
                                    let text = RichText::new(label.as_str())
                                        .size(13.5)
                                        .color(if on { t.text } else { t.dim });
                                    let r = ui.selectable_label(on, text);
                                    if !keys.is_empty() {
                                        ui.label(RichText::new(*keys).size(11.5).color(t.gutter));
                                    }
                                    r
                                })
                                .inner;
                            if row.clicked() {
                                chosen = Some(*command);
                            }
                            if row.hovered() && ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO)
                            {
                                pick = i;
                            }
                        }
                    });
            });
        // Un clic fuera la cierra.
        let outside = ctx.input(|i| {
            i.pointer.any_pressed()
                && i.pointer
                    .interact_pos()
                    .is_some_and(|p| !area.response.rect.contains(p))
        });
        close |= outside;

        if let Some(command) = chosen {
            self.palette = None;
            self.run_command(ctx, command);
        } else if close {
            self.palette = None;
        } else if let Some(palette) = &mut self.palette {
            palette.query = query;
            palette.pick = pick;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::score;

    #[test]
    fn a_few_letters_find_the_command() {
        assert!(score("Exportar vídeo vertical (TikTok)", "exp ver").is_some());
        assert!(score("Exportar vídeo vertical (TikTok)", "video").is_some());
        assert!(score("Guardar", "exp").is_none());
        // El principio de una palabra cuenta más que estar dentro.
        assert!(score("Guardar", "gua") > score("Repetir la sección que suena", "ua"));
        assert_eq!(score("Guardar", ""), Some(0));
    }
}
