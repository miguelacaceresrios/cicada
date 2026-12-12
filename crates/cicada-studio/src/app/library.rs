//! La ventana de la biblioteca de sonidos: cada sonido con «probar», que lo
//! hace sonar en la pestaña de pruebas, y «añadir», que lo declara en la
//! pieza propia junto a los demás sonidos.

use super::*;
use crate::sounds::{SOUNDS, Sound};

impl Studio {
    pub(super) fn library_window(&mut self, ctx: &egui::Context) {
        if !self.library_open {
            return;
        }
        let t = self.theme();
        let mut open = true;
        let mut action: Option<(bool, &'static Sound)> = None;
        egui::Window::new(RichText::new("Sonidos").family(theme::bold()).size(15.0))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_pos(ctx.content_rect().right_top() + vec2(-400.0, 80.0))
            .frame(
                egui::Frame::new()
                    .fill(t.bar)
                    .stroke(Stroke::new(1.0, t.raised))
                    .corner_radius(12.0)
                    .inner_margin(14.0),
            )
            .show(ctx, |ui| {
                ui.set_width(340.0);
                ui.label(
                    RichText::new("«probar» lo hace sonar aparte; «añadir» lo pone en tu pieza.")
                        .size(12.0)
                        .color(t.dim),
                );
                ui.add_space(6.0);
                egui::ScrollArea::vertical()
                    .max_height(ctx.content_rect().height() * 0.6)
                    .show(ui, |ui| {
                        let mut group = "";
                        for sound in SOUNDS {
                            if sound.group != group {
                                group = sound.group;
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(group)
                                        .family(theme::bold())
                                        .size(12.0)
                                        .color(t.accent),
                                );
                            }
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 0.0;
                                    ui.label(
                                        RichText::new(sound.name)
                                            .family(theme::bold())
                                            .size(13.0)
                                            .color(t.text),
                                    );
                                    ui.label(RichText::new(sound.hint).size(11.5).color(t.dim));
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui
                                        .small_button("añadir")
                                        .on_hover_text(sound.line)
                                        .clicked()
                                    {
                                        action = Some((true, sound));
                                    }
                                    if ui.small_button("probar").clicked() {
                                        action = Some((false, sound));
                                    }
                                });
                            });
                        }
                    });
            });
        self.library_open = open;

        match action {
            Some((false, sound)) => {
                self.try_example(
                    &sound.demo_piece(),
                    format!("Sonido: {}", sound.name),
                    self.base_dir(),
                );
            }
            Some((true, sound)) => {
                // Se añade a la pieza propia, aunque se esté oyendo la prueba.
                if self.scratch.is_some() {
                    match self.own_piece() {
                        Some((i, _)) => self.activate(i),
                        None => self.new_file(),
                    }
                }
                let (text, name) = crate::sounds::insert(&self.source, sound.line);
                self.source = text;
                self.edited_at = ctx.input(|i| i.time);
                self.info(format!(
                    "Añadido «{name}»: escribe por ejemplo «{}» en una sección",
                    sound.demo.replacen(sound.track(), &name, 1)
                ));
            }
            None => {}
        }
    }
}
