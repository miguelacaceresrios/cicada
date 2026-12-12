//! Las ventanas: editor, visuales, secciones, info, pistas, avisos y diálogos.

use super::tracks::{Row, RowAction, track_row};
use super::typing::shortcuts;
use super::*;

impl Studio {
    // ── Editor ───────────────────────────────────────────────────────────

    pub(super) fn editor_window(&mut self, ui: &mut egui::Ui, rect: Rect, now: f64) {
        let t = self.theme();
        let id = egui::Id::new(("code-edit", self.doc_id));
        let focused = ui.ctx().memory(|m| m.has_focus(id));
        let status = if !self.diagnostics.is_empty() {
            let n = self.diagnostics.len();
            (
                format!("{n} error{}", if n == 1 { "" } else { "es" }),
                t.accent,
            )
        } else if self.source == self.compiled {
            ("sin errores".to_string(), t.ok)
        } else {
            ("compilando…".to_string(), t.dim)
        };
        let status_width = ui
            .painter()
            .layout_no_wrap(status.0.clone(), FontId::new(12.0, theme::bold()), t.dim)
            .size()
            .x;
        let inner = widgets::window(ui.painter(), rect, "", &[status], focused, t);
        self.tab_strip(ui, rect, rect.right() - status_width - 48.0, focused);

        // Abajo, la carpeta de la pieza y los atajos.
        let footer = inner.with_min_y(inner.bottom() - 18.0);
        self.editor_footer(ui, footer);
        // Los errores ocupan lo que miden (en el frame anterior), sin pasar
        // de casi la mitad del editor: más allá, se desplazan.
        let diag_height = if self.diagnostics.is_empty() {
            0.0
        } else {
            let measured = match self.diag_height {
                h if h > 0.0 => h,
                _ => 44.0 * self.diagnostics.len().min(3) as f32,
            };
            (measured + 16.0).min(inner.height() * 0.45)
        };
        let code = inner.with_max_y(footer.top() - 10.0 - diag_height);
        let diags =
            Rect::from_x_y_ranges(inner.x_range(), code.bottom() + 6.0..=footer.top() - 6.0);

        // Lo que el editor hace por ti (sangrar, comentar, ajustar números…)
        // va antes de que egui vea las teclas y la rueda.
        if focused {
            self.editor_keys(ui, id, now);
        }
        self.editor_wheel(ui, id, code, now);

        // Los pasos se iluminan solo si el texto es el que está sonando.
        let active = match &self.state {
            Some(s) if self.source == self.loaded_source => s.active.clone(),
            _ => Vec::new(),
        };
        let errors = &self.diagnostics;
        let font = FontId::monospace(self.editor_size);
        // Con el cursor junto a un corchete, su pareja se ilumina.
        let brackets = egui::TextEdit::load_state(ui.ctx(), id)
            .and_then(|state| state.cursor.char_range())
            .filter(|_| focused)
            .and_then(|range| editing::matching_bracket(&self.source, range.primary.index.0));
        // Las líneas largas se parten en vez de salirse por la derecha.
        let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, wrap: f32| {
            let mut job =
                editor::layout_job(text.as_str(), font.clone(), &active, errors, brackets, t);
            job.wrap.max_width = wrap;
            ui.ctx().fonts_mut(|f| f.layout_job(job))
        };
        // Línea del cursor, para resaltar su número en el margen.
        let current = egui::TextEdit::load_state(ui.ctx(), id)
            .and_then(|state| state.cursor.char_range())
            .map(|range| {
                let at = range.primary.index.0.min(self.source.chars().count());
                self.source.chars().take(at).filter(|c| *c == '\n').count() + 1
            });
        let digits = self.source.split('\n').count().to_string().len().max(2);
        let digit_width = ui.ctx().fonts_mut(|f| f.glyph_width(&font, '0'));
        ui.scope_builder(egui::UiBuilder::new().max_rect(code), |ui| {
            egui::ScrollArea::vertical()
                .id_salt(("code", self.doc_id))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 14.0;
                        let (gutter, _) = ui.allocate_exact_size(
                            vec2(digit_width * digits as f32, 0.0),
                            Sense::hover(),
                        );
                        let output = egui::TextEdit::multiline(&mut self.source)
                            .id(id)
                            .code_editor()
                            .frame(egui::Frame::new())
                            .desired_width(f32::INFINITY)
                            .desired_rows(30)
                            .layouter(&mut layouter)
                            .show(ui);
                        if output.response.response.changed() {
                            self.edited_at = now;
                            self.typed_at = output
                                .cursor_range
                                .filter(|r| r.is_empty())
                                .map(|r| r.primary.index.0);
                        }
                        // Un clic en una pista o en un error: se selecciona
                        // lo que señala y se lleva a la vista.
                        if let Some(pos) = self.jump_to.take() {
                            let start: usize = self
                                .source
                                .split('\n')
                                .take(pos.line.saturating_sub(1))
                                .map(|l| l.chars().count() + 1)
                                .sum();
                            let total = self.source.chars().count();
                            let first = (start + pos.col.saturating_sub(1)).min(total);
                            let from = egui::text::CCursor::new(first);
                            let to = egui::text::CCursor::new((first + pos.len).min(total));
                            let mut state = output.state.clone();
                            state
                                .cursor
                                .set_char_range(Some(egui::text::CCursorRange::two(from, to)));
                            state.store(ui.ctx(), id);
                            ui.ctx().memory_mut(|m| m.request_focus(id));
                            let at = output
                                .galley
                                .pos_from_cursor(from)
                                .translate(output.galley_pos.to_vec2());
                            ui.scroll_to_rect(at.expand(60.0), Some(Align::Center));
                        }
                        editor::paint_gutter(
                            ui.painter(),
                            gutter.right(),
                            (&output.galley, output.galley_pos),
                            font.clone(),
                            &self.diagnostics,
                            current,
                            t,
                        );
                        editor::word_help(
                            &output.response.response,
                            &self.source,
                            &output.galley,
                            output.galley_pos,
                            t,
                        );
                        if focused {
                            // Lo mismo que `completion`, campo a campo: `self`
                            // ya está prestado por partes en este cierre.
                            let caret = output
                                .cursor_range
                                .filter(|r| r.is_empty())
                                .map(|r| r.primary.index.0)
                                .filter(|c| self.typed_at == Some(*c));
                            if let Some(caret) = caret
                                && let Some((_, items)) = editing::completions(&self.source, caret)
                            {
                                let at = output
                                    .galley
                                    .pos_from_cursor(egui::text::CCursor::new(caret))
                                    .translate(output.galley_pos.to_vec2());
                                let pick = self.complete_pick.min(items.len() - 1);
                                editor::completion_menu(ui.ctx(), at, &items, pick, t);
                            }
                        }
                        self.editor_galley = Some((output.galley.clone(), output.galley_pos));
                    });
                });
        });
        // La línea que queda a medias abajo se funde en vez de verse partida.
        widgets::fade_down(
            ui.painter(),
            code.with_min_y(code.bottom() - 18.0),
            widgets::glass_solid(t),
        );
        if !self.diagnostics.is_empty() {
            ui.scope_builder(egui::UiBuilder::new().max_rect(diags), |ui| {
                self.diagnostics_list(ui);
            });
        }
    }

    /// Las pestañas, encajadas en el borde de arriba del editor: la activa
    /// rellena, las demás como texto. `×` cierra y `+` abre una pieza nueva.
    fn tab_strip(&mut self, ui: &mut egui::Ui, rect: Rect, right: f32, focused: bool) {
        let t = self.theme();
        let font = FontId::new(12.0, theme::bold());
        let mut x = rect.left() + 14.0;
        let y = rect.top();
        let mut pick = None;
        let mut close = None;
        let docs = self.docs();
        for (i, doc) in docs.iter().enumerate() {
            let active = i == self.tab;
            let dirty = doc.scratch.is_none() && doc.source != doc.saved;
            let mut name = files::doc_name(doc.path.as_deref(), doc.scratch.as_ref());
            if name.chars().count() > 22 {
                name = name.chars().take(21).collect::<String>() + "…";
            }
            let ink = match (active, focused) {
                (true, true) => theme::ink_on(t.accent),
                (true, false) => t.text,
                (false, _) => t.dim,
            };
            let galley = ui.painter().layout_no_wrap(name, font.clone(), ink);
            let width = galley.size().x + 24.0 + if dirty { 10.0 } else { 0.0 } + 16.0;
            if x + width > right {
                break;
            }
            let tab = Rect::from_min_size(pos2(x, y - 11.0), vec2(width, 22.0));
            let id = egui::Id::new(("pestaña", doc.id));
            let response = ui.interact(tab, id, Sense::click());
            let fill = match (active, focused) {
                (true, true) => t.accent,
                (true, false) => t.raised,
                (false, _) if response.hovered() => t.track,
                (false, _) => widgets::glass(t),
            };
            ui.painter()
                .rect_filled(tab.expand2(vec2(3.0, 0.0)), 0.0, t.bg);
            ui.painter()
                .rect_filled(tab.expand2(vec2(3.0, 0.0)), 0.0, widgets::glass(t));
            ui.painter().rect_filled(tab, widgets::BUTTON_RADIUS, fill);
            ui.painter().galley(
                pos2(tab.left() + 12.0, tab.center().y - galley.size().y / 2.0),
                galley,
                ink,
            );
            if dirty {
                let dot = pos2(tab.right() - 22.0, tab.center().y);
                ui.painter()
                    .circle_filled(dot, 3.0, if active { ink } else { t.accent });
            }
            // La cruz se ve en la activa y al pasar por encima.
            let cross =
                Rect::from_center_size(pos2(tab.right() - 10.0, tab.center().y), vec2(12.0, 12.0));
            let cross_hot = response.hover_pos().is_some_and(|p| cross.contains(p));
            if active || response.hovered() {
                let c = cross.center();
                let color = if cross_hot {
                    t.accent
                } else {
                    ink.gamma_multiply(0.7)
                };
                let s = 3.0;
                let stroke = Stroke::new(
                    1.4,
                    if active && focused && cross_hot {
                        ink
                    } else {
                        color
                    },
                );
                ui.painter()
                    .line_segment([c - vec2(s, s), c + vec2(s, s)], stroke);
                ui.painter()
                    .line_segment([c - vec2(s, -s), c + vec2(s, -s)], stroke);
            }
            if response.clicked() {
                if cross_hot {
                    close = Some(i);
                } else {
                    pick = Some(i);
                }
            }
            if response.middle_clicked() {
                close = Some(i);
            }
            response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(
                    doc.path
                        .as_ref()
                        .map_or_else(|| "sin guardar".to_string(), |p| p.display().to_string()),
                );
            x = tab.right() + 6.0;
        }
        // Una pieza nueva, en otra pestaña.
        let plus = Rect::from_min_size(pos2(x, y - 11.0), vec2(22.0, 22.0));
        if plus.right() <= right {
            let response = ui.interact(plus, egui::Id::new("pestaña-nueva"), Sense::click());
            ui.painter()
                .rect_filled(plus.expand2(vec2(3.0, 0.0)), 0.0, t.bg);
            ui.painter()
                .rect_filled(plus.expand2(vec2(3.0, 0.0)), 0.0, widgets::glass(t));
            let color = if response.hovered() { t.accent } else { t.dim };
            if response.hovered() {
                ui.painter().rect_filled(plus, 11.0, t.track);
            }
            let c = plus.center();
            let stroke = Stroke::new(1.6, color);
            ui.painter()
                .line_segment([c - vec2(4.5, 0.0), c + vec2(4.5, 0.0)], stroke);
            ui.painter()
                .line_segment([c - vec2(0.0, 4.5), c + vec2(0.0, 4.5)], stroke);
            if response
                .on_hover_text("Pieza nueva · Ctrl+N")
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                self.new_file();
            }
        }
        if let Some(i) = close {
            self.close_tab(i);
        } else if let Some(i) = pick {
            self.activate(i);
        }
    }

    /// Debajo del código: la carpeta de la pieza, lo que más se usa y, al
    /// pasar por «atajos», todo lo demás.
    fn editor_footer(&self, ui: &mut egui::Ui, footer: Rect) {
        let t = self.theme();
        let painter = ui.painter().clone();
        let painter = &painter;
        let folder = self
            .path
            .as_ref()
            .and_then(|p| p.parent())
            .map(
                |dir| match dirs::home_dir().and_then(|h| dir.strip_prefix(h).ok()) {
                    Some(rest) => format!("~\\{}", rest.display()),
                    None => dir.display().to_string(),
                },
            )
            .unwrap_or_else(|| match &self.scratch {
                Some(_) => "una prueba: no hace falta guardarla".into(),
                None => "sin guardar".into(),
            });
        // «atajos», con todos al pasar por encima.
        let label =
            painter.layout_no_wrap("atajos".into(), FontId::new(11.0, theme::bold()), t.dim);
        let chip = Rect::from_min_max(
            pos2(
                footer.right() - label.size().x - 18.0,
                footer.center().y - 9.0,
            ),
            pos2(footer.right(), footer.center().y + 9.0),
        );
        let response = ui.interact(chip, egui::Id::new("atajos"), Sense::hover());
        let hot = response.hovered();
        painter.rect_filled(
            chip,
            widgets::BUTTON_RADIUS,
            if hot { t.raised } else { t.track },
        );
        painter.galley(
            chip.center() - label.size() / 2.0,
            label,
            if hot { t.text } else { t.dim },
        );
        response.on_hover_ui(|ui| shortcuts(ui, t));
        let mut x = chip.left() - 14.0;
        for (key, action) in [("Ctrl+S", "guardar"), ("F5", "reproducir")] {
            let text = painter.layout_no_wrap(action.into(), FontId::proportional(11.0), t.gutter);
            x -= text.size().x;
            painter.galley(
                pos2(x, footer.center().y - text.size().y / 2.0),
                text,
                t.gutter,
            );
            let probe = widgets::keycap(painter, pos2(-1000.0, -1000.0), key, t);
            x -= probe.width() + 6.0;
            widgets::keycap(painter, pos2(x, footer.center().y - 8.5), key, t);
            x -= 16.0;
        }
        // De una ruta larga importa el final: se recorta por delante.
        let font = FontId::proportional(11.0);
        let room = x - 8.0 - footer.left();
        painter.text(
            footer.left_center(),
            Align2::LEFT_CENTER,
            widgets::elide_start(painter, &folder, &font, room),
            font,
            t.gutter,
        );
    }

    fn diagnostics_list(&mut self, ui: &mut egui::Ui) {
        let t = self.theme();
        let mut clicked = None;
        let output = egui::ScrollArea::vertical()
            .id_salt("diags")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (i, d) in self.diagnostics.iter().enumerate() {
                    // Un clic en el error lleva a su sitio en el código.
                    let id = ui.id().with(("error", i));
                    let hot = ui.ctx().read_response(id).is_some_and(|r| r.hovered());
                    let frame = egui::Frame::new()
                        .fill(t.accent.gamma_multiply(if hot { 0.16 } else { 0.1 }))
                        .corner_radius(8.0)
                        .inner_margin(egui::Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal_wrapped(|ui| {
                                // Un error dentro de una paleta lleva su
                                // nombre: si no, parecería estar aquí.
                                let place = match &d.file {
                                    Some(file) => format!("{file}:{}:{}", d.pos.line, d.pos.col),
                                    None => format!("{}:{}", d.pos.line, d.pos.col),
                                };
                                ui.label(RichText::new(place).monospace().color(t.accent));
                                ui.label(RichText::new(&d.message).color(t.text));
                            });
                            if let Some(help) = &d.help {
                                ui.label(RichText::new(help).size(12.0).color(t.dim));
                            }
                        });
                    let response = ui
                        .interact(frame.response.rect, id, Sense::click())
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    if response.clicked() {
                        clicked = Some((d.pos, d.file.clone()));
                    }
                    ui.add_space(4.0);
                }
            });
        if let Some((pos, file)) = clicked {
            self.jump(pos, file.as_deref());
        }
        // Lo que mide la lista, para darle ese sitio en el próximo frame.
        let height = output.content_size.y;
        if (height - self.diag_height).abs() > 0.5 {
            self.diag_height = height;
            ui.ctx().request_repaint();
        }
    }

    // ── Escenario ────────────────────────────────────────────────────────

    /// Vista previa arriba, secciones debajo y, al fondo, datos y pistas.
    pub(super) fn stage(&mut self, ui: &mut egui::Ui, area: Rect) {
        if self.learning.is_some() {
            self.learn_stage(ui, area);
            return;
        }
        let preview_height = ((area.width() - 28.0) * 9.0 / 16.0 + 28.0)
            .min(area.height() - TIMELINE_HEIGHT - 2.0 * GAP - 230.0)
            .max(160.0);
        let preview = area.with_max_y(area.top() + preview_height);
        let timeline = Rect::from_min_size(
            pos2(area.left(), preview.bottom() + GAP),
            vec2(area.width(), TIMELINE_HEIGHT),
        );
        let lower = area.with_min_y(timeline.bottom() + GAP);
        let info = lower.with_max_x(lower.left() + INFO_WIDTH);
        let tracks = lower.with_min_x(info.right() + GAP);
        self.preview_window(ui, preview);
        self.timeline_window(ui, timeline);
        self.info_window(ui, info);
        self.tracks_window(ui, tracks);
    }

    fn hovered(ui: &egui::Ui, rect: Rect) -> bool {
        ui.ctx()
            .pointer_hover_pos()
            .is_some_and(|p| rect.contains(p))
    }

    pub(super) fn preview_window(&self, ui: &mut egui::Ui, rect: Rect) {
        let t = self.theme();
        let mut extra = Vec::new();
        if let (Some(program), Some(state)) = (&self.program, &self.state)
            && let Some(section) = program.sections.get(state.section)
            && section.kind != SectionKind::Main
        {
            let cycle = (state.cycle.floor() as i64 - section.start + 1).clamp(1, section.length);
            extra.push((
                format!("{} {cycle}/{}", section.name, section.length),
                t.section(section.kind),
            ));
        }
        let inner = widgets::window(
            ui.painter(),
            rect,
            "visuales",
            &extra,
            Self::hovered(ui, rect),
            t,
        );
        let height = inner.height().min(inner.width() * 9.0 / 16.0);
        let image = Rect::from_center_size(inner.center(), vec2(height * 16.0 / 9.0, height));
        let painter = ui.painter();
        painter.rect_filled(image, 8.0, Color32::BLACK);
        match &self.preview {
            Some(tex) => egui::Image::new((tex.id(), image.size()))
                .corner_radius(8.0)
                .paint_at(ui, image),
            None => {
                let text = if self.program.is_none() {
                    "corrige los errores para ver la pieza"
                } else {
                    "preparando la vista previa…"
                };
                painter.text(
                    image.center(),
                    Align2::CENTER_CENTER,
                    text,
                    FontId::proportional(14.0),
                    t.dim,
                );
            }
        }
    }

    /// Las secciones en fila, como escritorios: la que suena se va llenando.
    fn timeline_window(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let t = self.theme();
        let mut extra = Vec::new();
        if let (Some(program), Some(state)) = (&self.program, &self.state) {
            let cycle = (state.cycle.floor() as i64 + 1).min(program.length());
            extra.push((format!("ciclo {cycle}/{}", program.length()), t.dim));
            if let Some(s) = self.looping.and_then(|i| program.sections.get(i)) {
                extra.push((format!("repitiendo {}", s.name), t.accent));
            }
        }
        let hot = Self::hovered(ui, rect);
        let inner = widgets::window(ui.painter(), rect, "secciones", &extra, hot, t);
        let lane = inner.expand2(vec2(2.0, 4.0));
        let response = ui.interact(lane, egui::Id::new("timeline"), Sense::click_and_drag());
        let painter = ui.painter_at(lane.expand(4.0));
        let Some(program) = &self.program else {
            widgets::empty_note(&painter, inner, "las secciones vuelven al corregir", t);
            return;
        };
        // La línea de tiempo es la música: la cola de la reverb que el
        // reproductor deja sonar al final no ocupa sitio, o las secciones no
        // llegarían al borde.
        let spc = program.seconds_per_cycle();
        let duration = (program.length() as f64 * spc).max(0.001);
        let x = |time: f64| lane.left() + (time / duration).min(1.0) as f32 * lane.width();
        let head = x(self.time());
        let mut loop_click = None;

        for (i, s) in program.sections.iter().enumerate() {
            let r = egui::Rect::from_x_y_ranges(
                x(s.start as f64 * spc) + 2.0..=x((s.start + s.length) as f64 * spc) - 2.0,
                lane.y_range(),
            );
            let color = t.section(s.kind);
            let active = self.state.as_ref().is_some_and(|st| st.section == i);
            // Lo que ya sonó va a todo color; lo que falta, apagado.
            painter.rect_filled(
                r,
                8.0,
                color.gamma_multiply(if active { 0.3 } else { 0.18 }),
            );
            if head > r.left() {
                painter.rect_filled(
                    r.with_max_x(head.min(r.right())),
                    8.0,
                    color.gamma_multiply(0.85),
                );
            }
            if active {
                painter.rect_stroke(r, 8.0, Stroke::new(1.5, color), egui::StrokeKind::Inside);
            }
            let played = head >= r.right();
            let ink = if played || active {
                theme::ink_on(color)
            } else {
                color
            };
            let label = painter.with_clip_rect(r.shrink(2.0));
            if r.width() > 28.0 && s.kind != SectionKind::Main {
                let font = FontId::new(13.0, theme::bold());
                label.text(
                    r.left_center() + vec2(10.0, -6.0),
                    Align2::LEFT_CENTER,
                    widgets::elide(&painter, &s.name, &font, r.width() - 16.0),
                    font,
                    ink,
                );
            }
            if r.width() > 28.0 {
                label.text(
                    r.left_center() + vec2(10.0, 9.0),
                    Align2::LEFT_CENTER,
                    format!("{}", s.length),
                    FontId::proportional(11.0),
                    ink.gamma_multiply(0.7),
                );
            }
            // El botón de repetir: se ve al pasar por encima y mientras se
            // repite. Va encima del clic de la línea de tiempo.
            let looping = self.looping == Some(i);
            let over = response.hover_pos().is_some_and(|p| r.contains(p));
            if (looping || over) && r.width() > 40.0 {
                let c = pos2(r.right() - 14.0, r.top() + 14.0);
                let button = Rect::from_center_size(c, vec2(20.0, 20.0));
                let click = ui.interact(button, egui::Id::new(("repetir", i)), Sense::click());
                let fill = if looping {
                    t.accent
                } else if click.hovered() {
                    t.bar
                } else {
                    t.bar.gamma_multiply(0.7)
                };
                painter.rect_filled(button, 4.0, fill);
                let glyph = if looping {
                    theme::ink_on(t.accent)
                } else {
                    t.text
                };
                widgets::icon(&painter, c, 11.0, Icon::Restart, glyph);
                let help = if looping {
                    "Dejar de repetir · Ctrl+L"
                } else {
                    "Repetir esta sección"
                };
                if click
                    .on_hover_text(help)
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    loop_click = Some(i);
                }
            }
            if looping {
                painter.rect_stroke(
                    r.expand(2.0),
                    10.0,
                    Stroke::new(2.0, t.accent),
                    egui::StrokeKind::Outside,
                );
            }
        }

        // Al pasar el ratón, una guía fina y el momento al que se saltaría.
        if let Some(pos) = response.hover_pos() {
            painter.line_segment(
                [pos2(pos.x, lane.top()), pos2(pos.x, lane.bottom())],
                Stroke::new(1.0, t.text.gamma_multiply(0.4)),
            );
            let at = ((pos.x - lane.left()) / lane.width()).clamp(0.0, 1.0) as f64 * duration;
            response.clone().on_hover_text_at_pointer(format!(
                "{} · ciclo {}",
                clock(at),
                (at / spc) as i64 + 1
            ));
        }
        painter.line_segment(
            [
                pos2(head, lane.top() - 3.0),
                pos2(head, lane.bottom() + 3.0),
            ],
            Stroke::new(2.0, t.text),
        );
        painter.circle_filled(pos2(head, lane.top() - 3.0), 3.5, t.text);

        let mut leave_loop = false;
        if let (Some(pos), Some(player)) = (response.interact_pointer_pos(), &self.player) {
            let at = ((pos.x - lane.left()) / lane.width()).clamp(0.0, 1.0) as f64 * duration;
            // Saltar fuera de la sección que se repite es dejar de repetirla.
            if let Some(s) = self.looping.and_then(|i| program.sections.get(i)) {
                let (start, end) = (s.start as f64 * spc, (s.start + s.length) as f64 * spc);
                leave_loop = at < start || at >= end;
            }
            player.seek(at);
        }
        response.on_hover_cursor(egui::CursorIcon::PointingHand);
        if let Some(i) = loop_click {
            self.set_looping(if self.looping == Some(i) {
                None
            } else {
                Some(i)
            });
        } else if leave_loop {
            self.set_looping(None);
        }
    }

    /// La pieza en unas líneas, a la manera de los `fetch` de terminal.
    fn info_window(&self, ui: &mut egui::Ui, rect: Rect) {
        let t = self.theme();
        let inner = widgets::window(ui.painter(), rect, "info", &[], Self::hovered(ui, rect), t);
        let painter = ui.painter_at(rect);
        let Some(program) = &self.program else {
            widgets::empty_note(&painter, inner, "vuelve al corregir", t);
            return;
        };
        let state = self.state.as_ref();
        let section = state.and_then(|s| program.sections.get(s.section));
        let key = section.map_or(t.accent, |s| t.section(s.kind));

        let mut y = inner.top() + 2.0;
        let title = program.title.as_deref().unwrap_or("sin título");
        painter.text(
            pos2(inner.left(), y),
            Align2::LEFT_TOP,
            title,
            FontId::new(15.0, theme::bold()),
            t.text,
        );
        y += 20.0;
        if let Some(artist) = &program.artist {
            painter.text(
                pos2(inner.left(), y),
                Align2::LEFT_TOP,
                artist,
                FontId::proportional(12.0),
                t.dim,
            );
            y += 18.0;
        }
        y += 4.0;
        painter.line_segment(
            [pos2(inner.left(), y), pos2(inner.right(), y)],
            Stroke::new(1.0, t.raised),
        );
        y += 8.0;

        let cycle = state.map_or(1, |s| (s.cycle.floor() as i64 + 1).min(program.length()));
        let energy = state.map_or(0.0, |s| s.energy);
        let rows = [
            ("tempo", format!("{} bpm", program.bpm)),
            ("compás", format!("{} tiempos", program.beats)),
            ("ciclo", format!("{cycle} de {}", program.length())),
            (
                "duración",
                clock(
                    self.player
                        .as_ref()
                        .map_or(program.duration_seconds(), Player::duration),
                ),
            ),
            ("sección", section.map_or("—".into(), |s| s.name.clone())),
            ("pistas", program.tracks.len().to_string()),
        ];
        // Lo que cabe: las filas y la energía son la información; los bloques
        // de color, adorno. Si falta sitio se van los bloques y, si aún falta,
        // las filas se juntan. Nunca se pisan.
        let size = ((inner.width() - 4.0 * 7.0) / 8.0).min(18.0);
        let lines = rows.len() as f32 + 1.0;
        let room = inner.bottom() - y;
        let blocks_fit = room >= lines * 21.0 + size + 8.0;
        let step = if blocks_fit {
            21.0
        } else {
            (room / lines).clamp(15.0, 21.0)
        };
        for (name, value) in rows {
            painter.text(
                pos2(inner.left(), y),
                Align2::LEFT_TOP,
                name,
                FontId::new(12.0, theme::mono_bold()),
                key,
            );
            painter.text(
                pos2(inner.left() + 78.0, y),
                Align2::LEFT_TOP,
                value,
                FontId::monospace(12.0),
                t.text,
            );
            y += step;
        }
        painter.text(
            pos2(inner.left(), y),
            Align2::LEFT_TOP,
            "energía",
            FontId::new(12.0, theme::mono_bold()),
            key,
        );
        for k in 0..5 {
            let c = pos2(inner.left() + 83.0 + 13.0 * k as f32, y + 8.0);
            if (k as f32) < (energy * 5.0).round() {
                painter.circle_filled(c, 4.0, key);
            } else {
                painter.circle_stroke(c, 3.5, Stroke::new(1.0, t.raised));
            }
        }

        // Los colores del tema, en bloques, como en cualquier captura de
        // escritorio que se precie.
        if !blocks_fit {
            return;
        }
        let blocks = t.blocks();
        let top = inner.bottom() - size;
        for (k, color) in blocks.into_iter().enumerate() {
            let at = pos2(inner.left() + k as f32 * (size + 4.0), top);
            painter.rect_filled(Rect::from_min_size(at, vec2(size, size)), 4.0, color);
        }
    }

    /// Qué pistas tiene la pieza, cómo suenan y qué tocan en la sección de
    /// ahora: cada fila dibuja su patrón y enciende el paso que suena.
    fn tracks_window(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let t = self.theme();
        let Some(program) = &self.program else {
            let inner = widgets::window(ui.painter(), rect, "pistas", &[], false, t);
            widgets::empty_note(ui.painter(), inner, "las pistas vuelven al corregir", t);
            return;
        };
        // La sección que suena, por dónde va el ciclo y qué ciclo de la
        // sección es: con `< >` cada uno tiene su patrón.
        let cycle_in = self.state.as_ref().and_then(|s| {
            let section = program.sections.get(s.section)?;
            Some((s.cycle.floor() as i64 - section.start).max(0) as usize)
        });
        let current = self.state.as_ref().and_then(|s| {
            let section = program.sections.get(s.section)?;
            Some((section, s.cycle.fract() as f32))
        });
        let mut extra = Vec::new();
        if let Some((section, _)) = current {
            extra.push((format!("patrón de {}", section.name), t.dim));
        }
        let title = format!("pistas · {}", program.tracks.len());
        let inner = widgets::window(
            ui.painter(),
            rect,
            &title,
            &extra,
            Self::hovered(ui, rect),
            t,
        );
        let sectioned = program.sections.iter().any(|s| s.kind != SectionKind::Main);
        let silent = self.mute_indices(program);
        let mut clicked = None;
        // Lo que marca el medidor solo tiene sentido sonando.
        let heard = self.playing().then(|| self.time());
        let mut playing = vec![0.0f32; program.tracks.len()];
        if let Some(state) = &self.state {
            for a in &state.active {
                playing[a.track] = playing[a.track].max(a.intensity);
            }
        }
        ui.scope_builder(
            egui::UiBuilder::new().max_rect(inner.expand2(vec2(6.0, 4.0))),
            |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("tracks")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        for (i, track) in program.tracks.iter().enumerate() {
                            let names: Vec<&str> = program
                                .sections
                                .iter()
                                .filter(|s| s.layers.iter().any(|l| l.track == i))
                                .map(|s| s.name.as_str())
                                .collect();
                            // Un punto por sección, lleno donde la pista toca.
                            let map: Vec<(Color32, bool)> = if sectioned {
                                program
                                    .sections
                                    .iter()
                                    .map(|s| {
                                        (t.section(s.kind), s.layers.iter().any(|l| l.track == i))
                                    })
                                    .collect()
                            } else {
                                Vec::new()
                            };
                            let slots: Vec<&Slot> = current
                                .iter()
                                .flat_map(|(s, _)| &s.layers)
                                .filter(|l| l.track == i)
                                .flat_map(|l| l.slots_at(cycle_in.unwrap_or(0)))
                                .collect();
                            let row = Row {
                                track,
                                sections: &names.join(" · "),
                                map: &map,
                                now: self.state.as_ref().map(|s| s.section),
                                // Una paleta importada trae sonidos que esta
                                // pieza no toca: se ven, pero apagados.
                                used: !names.is_empty(),
                                playing: playing[i],
                                slots: &slots,
                                at: current.map(|(_, at)| at),
                                muted: self.muted.contains(&track.name),
                                soloed: self.solo.as_ref() == Some(&track.name),
                                silent: silent.contains(&i),
                                gain: match &self.fader {
                                    Some((name, _, gain)) if *name == track.name => *gain,
                                    _ => track.params.gain,
                                },
                                elsewhere: track.file.as_deref(),
                                level: heard.map_or(0.0, |at| self.levels.at(i, at)),
                            };
                            if let Some(action) = track_row(ui, t, &row) {
                                clicked = Some((track.name.clone(), action));
                            }
                        }
                    });
            },
        );
        match clicked {
            Some((name, RowAction::Mute)) => {
                if let Some(i) = self.muted.iter().position(|n| *n == name) {
                    self.muted.remove(i);
                } else {
                    self.muted.push(name);
                }
                self.remix();
            }
            Some((name, RowAction::Solo)) => {
                self.solo = if self.solo.as_ref() == Some(&name) {
                    None
                } else {
                    Some(name)
                };
                self.remix();
            }
            Some((name, RowAction::Gain(gain))) => self.move_fader(ui, &name, gain),
            Some((name, RowAction::Jump)) => self.jump_to_track(&name),
            None => self.settle_fader(ui),
        }
    }

    /// Escribe en el código el `gain` que marca el fader de `name`.
    fn move_fader(&mut self, ui: &egui::Ui, name: &str, gain: f32) {
        // La línea se busca al empezar a moverlo, con la pieza recién
        // compilada: mientras se arrastra, el texto ya no coincide con ella.
        let line = match &self.fader {
            Some((n, line, _)) if n == name => *line,
            _ => {
                let Some(track) = self
                    .program
                    .as_ref()
                    .and_then(|p| p.tracks.iter().find(|t| t.name == name && t.file.is_none()))
                else {
                    return;
                };
                let line = track.pos.line;
                if self.source != self.compiled {
                    self.info("Termina de escribir y vuelve a probar el fader");
                    return;
                }
                if !crate::gain::declares(&self.source, line, name) {
                    self.info(format!(
                        "«{name}» no se declara con `=`: escribe `{name} = {}` arriba y su fader \
                         podrá cambiarle el gain",
                        track.sound.describe()
                    ));
                    return;
                }
                line
            }
        };
        if self.fader.as_ref().is_some_and(|(_, _, g)| *g == gain) {
            return;
        }
        if let Some(source) = crate::gain::set_gain(&self.source, line, gain) {
            self.source = source;
            self.edited_at = ui.input(|i| i.time);
            self.fader = Some((name.to_string(), line, gain));
        }
    }

    /// Al soltar el fader, su valor se sigue viendo hasta que la pieza
    /// compilada lo tiene: así el tirador no salta atrás mientras se renderiza.
    fn settle_fader(&mut self, ui: &egui::Ui) {
        let Some((name, _, gain)) = &self.fader else {
            return;
        };
        if ui.input(|i| i.pointer.any_down()) {
            return;
        }
        let arrived = self.program.as_ref().is_none_or(|p| {
            p.tracks
                .iter()
                .find(|t| t.name == *name)
                .is_none_or(|t| (t.params.gain - gain).abs() < 0.005)
        });
        if arrived || !self.diagnostics.is_empty() {
            self.fader = None;
        }
    }

    /// Lleva el editor a la línea donde se declara la pista `name`; si se
    /// declara en una paleta, la abre.
    fn jump_to_track(&mut self, name: &str) {
        let Some(track) = self
            .program
            .as_ref()
            .and_then(|p| p.tracks.iter().find(|t| t.name == name))
        else {
            return;
        };
        let (pos, file) = (track.pos, track.file.clone());
        self.jump(pos, file.as_deref());
    }

    /// Selecciona `pos` en el editor; si está en una paleta (`file`), la abre
    /// antes.
    fn jump(&mut self, pos: cicada_core::diag::Pos, file: Option<&str>) {
        if let Some(file) = file {
            let path = self.base_dir().join(file);
            self.open_path(&path);
        }
        self.jump_to = Some(pos);
    }

    // ── Notificaciones ───────────────────────────────────────────────────

    /// Avisos y exportaciones, flotando arriba a la derecha.
    /// Un clic en un aviso lo quita; así se van también los errores.
    pub(super) fn toasts(&mut self, ctx: &egui::Context, area: Rect) {
        let t = self.theme();
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("toasts"),
        ));
        let mut top = area.top() + 8.0;
        let left = area.right() - TOAST_WIDTH - 8.0;
        let mut toast = |text: &str, color: Color32, progress: Option<f32>, fade: f32| -> Rect {
            let galley = painter.layout(
                text.to_string(),
                FontId::proportional(13.0),
                t.text.gamma_multiply(fade),
                TOAST_WIDTH - 36.0,
            );
            let height = galley.size().y + if progress.is_some() { 32.0 } else { 24.0 };
            let rect = Rect::from_min_size(pos2(left, top), vec2(TOAST_WIDTH, height));
            painter.rect_filled(
                rect.translate(vec2(0.0, 6.0)).expand(2.0),
                14.0,
                Color32::from_black_alpha((70.0 * fade) as u8),
            );
            painter.rect_filled(rect, 12.0, t.bar.gamma_multiply(fade));
            painter.rect_stroke(
                rect,
                12.0,
                Stroke::new(1.0, color.gamma_multiply(0.6 * fade)),
                egui::StrokeKind::Inside,
            );
            painter.circle_filled(
                pos2(
                    rect.left() + 16.0,
                    rect.top() + 12.0 + galley.rows[0].height() / 2.0,
                ),
                4.0,
                color.gamma_multiply(fade),
            );
            painter.galley(rect.left_top() + vec2(28.0, 12.0), galley, t.text);
            if let Some(p) = progress {
                let line = Rect::from_min_size(
                    pos2(rect.left() + 28.0, rect.bottom() - 14.0),
                    vec2(rect.width() - 44.0, 3.0),
                );
                painter.rect_filled(line, 1.5, t.raised);
                painter.rect_filled(line.with_max_x(line.left() + line.width() * p), 1.5, color);
            }
            top = rect.bottom() + 8.0;
            rect
        };
        if let Some(export) = &self.export {
            let p = export.progress();
            toast(
                &format!("{} · {:.0}%", export.label, p * 100.0),
                t.accent,
                Some(p),
                1.0,
            );
        }
        if let Some(message) = self.message.as_ref().filter(|m| m.visible()) {
            // Los avisos se desvanecen en su último medio segundo.
            let left = MESSAGE_TIME
                .saturating_sub(message.at.elapsed())
                .as_secs_f32();
            let fade = if message.error {
                1.0
            } else {
                (left / 0.5).min(1.0)
            };
            let color = if message.error { t.accent } else { t.ok };
            let rect = toast(&message.text, color, None, fade);
            let clicked = ctx.input(|i| {
                i.pointer.primary_clicked()
                    && i.pointer.interact_pos().is_some_and(|p| rect.contains(p))
            });
            if clicked {
                self.message = None;
            }
        }
    }

    pub(super) fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(dialog) = &self.dialog else { return };
        let mut choice = None;
        let t = self.theme();
        let name = self.name();
        widgets::modal("dialogo", t).show(ctx, |ui| {
            ui.set_width(400.0);
            let (title, text) = match dialog {
                Dialog::Unsaved(_) => (
                    "¿Guardar los cambios?".to_string(),
                    format!("{name} tiene cambios sin guardar."),
                ),
                Dialog::NoFfmpeg => (
                    "Falta FFmpeg".to_string(),
                    "CICADA usa FFmpeg para hacer el vídeo. Se instala con winget; \
                     al terminar, vuelve a exportar."
                        .to_string(),
                ),
            };
            ui.label(
                RichText::new(title)
                    .family(theme::bold())
                    .size(17.0)
                    .color(t.text),
            );
            ui.add_space(6.0);
            ui.label(RichText::new(text).size(13.0).color(t.dim));
            ui.add_space(18.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| match dialog {
                Dialog::Unsaved(_) => {
                    if widgets::pill(ui, "guardar", None, true, t).clicked() {
                        choice = Some(Choice::Save);
                    }
                    if widgets::pill(ui, "no guardar", None, false, t).clicked() {
                        choice = Some(Choice::Discard);
                    }
                    if widgets::pill(ui, "cancelar", None, false, t).clicked() {
                        choice = Some(Choice::Cancel);
                    }
                }
                Dialog::NoFfmpeg => {
                    if widgets::pill(ui, "instalar FFmpeg", None, true, t).clicked() {
                        choice = Some(Choice::InstallFfmpeg);
                    }
                    if widgets::pill(ui, "cerrar", None, false, t).clicked() {
                        choice = Some(Choice::Cancel);
                    }
                }
            });
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                choice = Some(Choice::Cancel);
            }
        });

        let Some(choice) = choice else { return };
        let Some(dialog) = self.dialog.take() else {
            return;
        };
        match (dialog, choice) {
            (Dialog::Unsaved(action), Choice::Save) => {
                if self.save_file() {
                    self.run(action);
                }
            }
            (Dialog::Unsaved(action), Choice::Discard) => {
                self.saved = self.source.clone();
                self.run(action);
            }
            (Dialog::NoFfmpeg, Choice::InstallFfmpeg) => match jobs::install_ffmpeg() {
                Ok(()) => self.info("Instalando FFmpeg en una consola aparte…"),
                Err(e) => self.error(format!("No se pudo lanzar winget: {e}")),
            },
            _ => {}
        }
    }
}
