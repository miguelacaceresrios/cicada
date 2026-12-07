//! El panel de las guías: un catálogo y, dentro de cada guía, un paso cada
//! vez, con su ejemplo listo para probar. Ocupa el sitio de las ventanas de
//! datos y deja la vista previa arriba, para ver lo que suena.

use eframe::egui::text::{LayoutJob, TextFormat};

use super::*;
use crate::guide::{Span, Step, spans};

/// Dónde está el panel: en el catálogo o en un paso de una guía.
pub(super) struct Learning {
    pub(super) guide: Option<usize>,
    pub(super) step: usize,
}

impl Studio {
    pub(super) fn toggle_guides(&mut self) {
        self.learning = match self.learning {
            Some(_) => None,
            None => Some(Learning {
                guide: None,
                step: 0,
            }),
        };
    }

    /// Las guías con la vista previa encima, más pequeña.
    pub(super) fn learn_stage(&mut self, ui: &mut egui::Ui, area: Rect) {
        let preview_height = ((area.width() - 28.0) * 9.0 / 16.0 + 28.0)
            .min(area.height() * 0.3)
            .max(140.0);
        let preview = area.with_max_y(area.top() + preview_height);
        self.preview_window(ui, preview);
        self.learn_window(ui, area.with_min_y(preview.bottom() + GAP));
    }

    fn learn_window(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let t = self.theme();
        let Some(learning) = &self.learning else {
            return;
        };
        let extra = match learning.guide {
            Some(g) => vec![(
                format!(
                    "paso {} de {}",
                    learning.step + 1,
                    self.guides[g].steps.len()
                ),
                t.dim,
            )],
            None => vec![(format!("{} guías", self.guides.len()), t.dim)],
        };
        let inner = widgets::window(ui.painter(), rect, "aprender", &extra, true, t);
        let guide = learning.guide;
        ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| match guide {
            None => self.catalog(ui),
            Some(g) => self.guide_step(ui, g),
        });
    }

    /// Todas las guías, en tarjetas.
    fn catalog(&mut self, ui: &mut egui::Ui) {
        let t = self.theme();
        ui.label(
            RichText::new("Aprende paso a paso")
                .family(theme::bold())
                .size(17.0)
                .color(t.text),
        );
        ui.label(
            RichText::new(
                "Cada paso trae un ejemplo: pulsa probar y suena en una pestaña aparte. \
                 Tu pieza no se toca.",
            )
            .size(12.0)
            .color(t.dim),
        );
        ui.add_space(10.0);
        let mut open = None;
        egui::ScrollArea::vertical()
            .id_salt("guias")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let columns = if ui.available_width() > 560.0 { 2 } else { 1 };
                let gap = 10.0;
                let width = (ui.available_width() - gap * (columns - 1) as f32) / columns as f32;
                for (row, chunk) in self.guides.chunks(columns).enumerate() {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for (k, guide) in chunk.iter().enumerate() {
                            let i = row * columns + k;
                            let seen = self.seen.get(i).copied().unwrap_or(false);
                            let card = guide_card(ui, t, i, guide, seen, width);
                            if card.clicked() {
                                open = Some(i);
                            }
                        }
                    });
                    ui.add_space(gap - ui.spacing().item_spacing.y);
                }
            });
        if let Some(i) = open {
            self.learning = Some(Learning {
                guide: Some(i),
                step: 0,
            });
        }
    }

    /// Un paso de una guía: texto, ejemplo, reto y cómo seguir.
    fn guide_step(&mut self, ui: &mut egui::Ui, g: usize) {
        let t = self.theme();
        let Some(learning) = &self.learning else {
            return;
        };
        let count = self.guides[g].steps.len();
        let step_index = learning.step.min(count - 1);
        let mut go: Option<Option<usize>> = None;
        let mut step_to = None;

        // Cabecera: volver al catálogo, el título y un punto por paso.
        ui.horizontal(|ui| {
            if back_link(ui, "‹ guías", t).clicked() {
                go = Some(None);
            }
            ui.label(
                RichText::new(format!("{:02} · {}", g + 1, self.guides[g].title))
                    .family(theme::bold())
                    .size(13.0)
                    .color(t.dim),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                for k in (0..count).rev() {
                    let (dot, response) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::click());
                    let color = if k == step_index {
                        t.accent
                    } else if k < step_index {
                        t.dim
                    } else {
                        t.raised
                    };
                    let r = if k == step_index { 4.5 } else { 3.5 };
                    ui.painter().circle_filled(dot.center(), r, color);
                    if response
                        .on_hover_text(&self.guides[g].steps[k].title)
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                    {
                        step_to = Some(k);
                    }
                }
            });
        });
        ui.add_space(8.0);

        let footer_height = 48.0;
        let body = ui
            .available_rect_before_wrap()
            .with_max_y(ui.max_rect().bottom() - footer_height);
        let mut try_code = None;
        ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
            egui::ScrollArea::vertical()
                .id_salt(("paso", g, step_index))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let step = &self.guides[g].steps[step_index];
                    try_code = self.step_body(ui, step);
                    ui.add_space(12.0);
                });
        });
        // Lo que sigue más abajo se funde, y una raya fina separa el pie.
        widgets::fade_down(
            ui.painter(),
            body.with_min_y(body.bottom() - 22.0),
            widgets::glass_solid(t),
        );
        ui.painter().hline(
            body.x_range(),
            body.bottom() + 4.0,
            Stroke::new(1.0, t.raised.gamma_multiply(0.7)),
        );

        // Pie: anterior, volver a la pieza propia y siguiente.
        let footer = Rect::from_x_y_ranges(
            ui.max_rect().x_range(),
            ui.max_rect().bottom() - footer_height + 12.0..=ui.max_rect().bottom(),
        );
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(footer)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| {
                ui.add_enabled_ui(step_index > 0, |ui| {
                    if widgets::pill(ui, "‹ anterior", None, false, t).clicked() {
                        step_to = Some(step_index - 1);
                    }
                });
                // Desde una prueba, la vuelta a lo que se estaba haciendo.
                if self.scratch.is_some()
                    && let Some((i, name)) = self.own_piece()
                {
                    ui.add_space(6.0);
                    if back_link(ui, &format!("volver a {name}"), t)
                        .on_hover_text("Tu pieza sigue en su pestaña")
                        .clicked()
                    {
                        self.activate(i);
                    }
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let last = step_index + 1 == count;
                    let label = if last {
                        "terminar ✓"
                    } else {
                        "siguiente ›"
                    };
                    if widgets::pill(ui, label, None, last, t).clicked() {
                        if last {
                            if let Some(seen) = self.seen.get_mut(g) {
                                *seen = true;
                            }
                            go = Some(None);
                        } else {
                            step_to = Some(step_index + 1);
                        }
                    }
                });
            },
        );

        if let Some(code) = try_code {
            let title = format!("prueba · {}", self.guides[g].title.to_lowercase());
            let base = guide_folder();
            self.try_example(&code, title, base);
        }
        if let Some(learning) = &mut self.learning {
            if let Some(k) = step_to {
                learning.step = k;
            }
            if let Some(guide) = go {
                learning.guide = guide;
                learning.step = 0;
            }
        }
    }

    /// El cuerpo de un paso. Devuelve el ejemplo si se pulsó «probar».
    fn step_body(&self, ui: &mut egui::Ui, step: &Step) -> Option<String> {
        let t = self.theme();
        let mut try_code = None;
        ui.label(
            RichText::new(&step.title)
                .family(theme::bold())
                .size(18.0)
                .color(t.text),
        );
        ui.add_space(6.0);
        for paragraph in &step.text {
            ui.add(egui::Label::new(rich(paragraph, 14.0, t.text, t)).wrap());
            ui.add_space(4.0);
        }
        if let Some(code) = &step.code {
            // Los botones van encima del ejemplo: con uno largo, debajo
            // quedarían fuera de la vista.
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                // Cuando este ejemplo es el que está en la prueba, sus
                // controles quedan aquí mismo: pausa y desde el principio.
                let current = self.scratch.is_some() && self.source == *code;
                if !current {
                    if widgets::pill(ui, "probar", Some(Icon::Play), true, t)
                        .on_hover_text("Se abre en una pestaña aparte y suena")
                        .clicked()
                    {
                        try_code = Some(code.clone());
                    }
                } else {
                    let playing = self.playing();
                    let (label, icon) = if playing {
                        ("pausa", Icon::Pause)
                    } else {
                        ("seguir", Icon::Play)
                    };
                    if widgets::pill(ui, label, Some(icon), true, t)
                        .on_hover_text("F5")
                        .clicked()
                        && let Some(p) = &self.player
                    {
                        if playing { p.pause() } else { p.play() }
                    }
                    if widgets::pill(ui, "desde el principio", Some(Icon::Restart), false, t)
                        .clicked()
                        && let Some(p) = &self.player
                    {
                        p.seek(0.0);
                        p.play();
                    }
                }
                if widgets::pill(ui, "copiar", None, false, t)
                    .on_hover_text("Para pegarlo en tu pieza")
                    .clicked()
                {
                    ui.ctx().copy_text(code.clone());
                }
            });
            ui.add_space(8.0);
            egui::Frame::new()
                .fill(t.editor_bg)
                .stroke(Stroke::new(1.0, t.raised))
                .corner_radius(10.0)
                .inner_margin(egui::Margin::symmetric(14, 12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let job = editor::layout_job(
                        code.trim_end(),
                        FontId::monospace(13.0),
                        &[],
                        &[],
                        None,
                        t,
                    );
                    ui.add(egui::Label::new(job).selectable(true));
                });
        }
        if let Some(tip) = &step.tip {
            ui.add_space(12.0);
            let frame = egui::Frame::new()
                .fill(t.accent.gamma_multiply(0.08))
                .corner_radius(10.0)
                .inner_margin(egui::Margin {
                    left: 16,
                    right: 12,
                    top: 10,
                    bottom: 10,
                })
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new("reto")
                            .family(theme::bold())
                            .size(11.0)
                            .color(t.accent),
                    );
                    ui.add(egui::Label::new(rich(tip, 13.5, t.text, t)).wrap());
                });
            // La raya del color de acento a la izquierda.
            let r = frame.response.rect;
            let bar =
                Rect::from_min_size(r.left_top() + vec2(0.0, 8.0), vec2(3.0, r.height() - 16.0));
            ui.painter().rect_filled(bar, 1.5, t.accent);
        }
        try_code
    }
}

/// Dónde viven las pruebas de las guías: allí están sus samples.
pub(super) fn guide_folder() -> PathBuf {
    for (sound, bytes) in crate::GUIDE_SOUNDS {
        crate::document(sound, bytes);
    }
    crate::documents_dir()
        .map(|d| d.join("guias"))
        .unwrap_or_else(std::env::temp_dir)
}

/// Una tarjeta del catálogo.
fn guide_card(
    ui: &mut egui::Ui,
    t: &Theme,
    i: usize,
    guide: &crate::guide::Guide,
    seen: bool,
    width: f32,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 64.0), Sense::click());
    let painter = ui.painter();
    let hot = response.hovered();
    painter.rect(
        rect,
        10.0,
        if hot { t.track } else { t.editor_bg },
        Stroke::new(1.0, if hot { t.accent } else { t.raised }),
        egui::StrokeKind::Inside,
    );
    let badge = pos2(rect.left() + 26.0, rect.center().y);
    if seen {
        painter.circle_filled(badge, 14.0, t.ok);
        let ink = theme::ink_on(t.ok);
        let stroke = Stroke::new(2.0, ink);
        painter.line_segment([badge + vec2(-5.0, 0.0), badge + vec2(-1.5, 4.0)], stroke);
        painter.line_segment([badge + vec2(-1.5, 4.0), badge + vec2(5.5, -4.0)], stroke);
    } else {
        painter.circle_filled(badge, 14.0, if hot { t.accent } else { t.raised });
        painter.text(
            badge,
            Align2::CENTER_CENTER,
            format!("{}", i + 1),
            FontId::new(13.0, theme::bold()),
            if hot { theme::ink_on(t.accent) } else { t.text },
        );
    }
    let text = painter.with_clip_rect(rect.shrink(4.0));
    text.text(
        pos2(rect.left() + 52.0, rect.top() + 22.0),
        Align2::LEFT_CENTER,
        &guide.title,
        FontId::new(14.0, theme::bold()),
        t.text,
    );
    let font = FontId::proportional(11.5);
    let summary = widgets::elide(painter, &guide.summary, &font, rect.width() - 64.0);
    text.text(
        pos2(rect.left() + 52.0, rect.top() + 42.0),
        Align2::LEFT_CENTER,
        summary,
        font,
        t.dim,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Un enlace pequeño, sin fondo.
fn back_link(ui: &mut egui::Ui, label: &str, t: &Theme) -> egui::Response {
    let response = ui.add(
        egui::Label::new(RichText::new(label).size(12.0).color(t.accent)).sense(Sense::click()),
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Un párrafo con `código` y **negritas**.
fn rich(text: &str, size: f32, color: Color32, t: &Theme) -> LayoutJob {
    let mut job = LayoutJob::default();
    // Párrafos con aire: se leen sin esfuerzo.
    let line_height = Some((size * 1.6).round());
    let plain = TextFormat {
        line_height,
        ..TextFormat::simple(FontId::proportional(size), color)
    };
    for span in spans(text) {
        match span {
            Span::Plain(s) => job.append(s, 0.0, plain.clone()),
            Span::Bold(s) => job.append(
                s,
                0.0,
                TextFormat {
                    line_height,
                    ..TextFormat::simple(FontId::new(size, theme::bold()), color)
                },
            ),
            Span::Code(s) => job.append(
                s,
                0.0,
                TextFormat {
                    line_height,
                    font_id: FontId::monospace(size - 1.0),
                    color: t.token(cicada_visual::palette::Token::Keyword),
                    background: t.track,
                    ..Default::default()
                },
            ),
        }
    }
    job.wrap.max_width = f32::INFINITY;
    job
}
