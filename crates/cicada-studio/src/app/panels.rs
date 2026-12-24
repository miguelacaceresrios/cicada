//! La disposición de Studio: fondo, barra de arriba, menús y transporte.

use super::*;

impl Studio {
    /// Todo Studio: el fondo, la barra de arriba y las ventanas.
    pub(super) fn layout(&mut self, ui: &mut egui::Ui, now: f64) {
        let ctx = ui.ctx().clone();
        let screen = ui.max_rect();
        self.wallpaper(ui.painter(), screen);
        let inner = screen.shrink(GAP);
        let bar = Rect::from_min_size(inner.min, vec2(inner.width(), BAR_HEIGHT));
        self.bar(ui, &ctx, bar);
        let body = inner.with_min_y(bar.bottom() + GAP);
        let split = self.divider(ui, body);
        self.editor_window(ui, body.with_max_x(split - GAP / 2.0), now);
        self.stage(ui, body.with_min_x(split + GAP / 2.0));
        self.toasts(&ctx, inner.with_min_y(bar.bottom() + GAP));
        self.drop_hint(&ctx, screen);
    }

    /// Mientras se arrastra un archivo sobre la ventana, dónde soltarlo.
    fn drop_hint(&self, ctx: &egui::Context, screen: Rect) {
        if ctx.input(|i| i.raw.hovered_files.is_empty()) {
            return;
        }
        let t = self.theme();
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("soltar"),
        ));
        painter.rect_filled(screen, 0.0, Color32::from_black_alpha(150));
        let area = screen.shrink(GAP * 3.0);
        painter.rect_stroke(
            area,
            widgets::RADIUS * 1.5,
            Stroke::new(2.0, t.accent),
            egui::StrokeKind::Inside,
        );
        widgets::icon(
            &painter,
            area.center() - vec2(0.0, 44.0),
            40.0,
            Icon::Import,
            t.accent,
        );
        painter.text(
            area.center() + vec2(0.0, 6.0),
            Align2::CENTER_CENTER,
            "suelta para importar",
            FontId::new(20.0, theme::bold()),
            t.text,
        );
        painter.text(
            area.center() + vec2(0.0, 34.0),
            Align2::CENTER_CENTER,
            "wav · mp3 · flac · ogg · m4a  ·  o una pieza .cicada para abrirla",
            FontId::proportional(13.0),
            t.dim,
        );
    }

    /// Detrás de las ventanas, la lana del tema o, si no lleva, la vista
    /// previa desenfocada: el escritorio cambia de color con la música.
    fn wallpaper(&self, painter: &egui::Painter, screen: Rect) {
        let t = self.theme();
        painter.rect_filled(screen, 0.0, t.bg);
        if let Some(wool) = t.wool {
            // La lana no cambia con la música: es tela.
            let id = egui::Id::new(("lana", t.name));
            let ctx = painter.ctx();
            let tex = ctx
                .data_mut(|d| d.get_temp::<egui::TextureHandle>(id))
                .unwrap_or_else(|| {
                    let options = egui::TextureOptions {
                        wrap_mode: egui::TextureWrapMode::Repeat,
                        ..egui::TextureOptions::LINEAR
                    };
                    let tex = ctx.load_texture("fieltro", widgets::knit(wool), options);
                    ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
                    tex
                });
            let uv = Rect::from_min_max(
                pos2(0.0, 0.0),
                pos2(screen.width() / 384.0, screen.height() / 384.0),
            );
            painter.image(tex.id(), screen, uv, Color32::WHITE);
        } else if let Some(tex) = &self.wallpaper {
            let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            painter.image(tex.id(), screen, uv, Color32::from_gray(150));
            let veil = Color32::from_rgba_unmultiplied(t.bg.r(), t.bg.g(), t.bg.b(), 120);
            painter.rect_filled(screen, 0.0, veil);
        }
    }

    /// El hueco entre editor y escenario se arrastra para repartir el ancho.
    fn divider(&mut self, ui: &mut egui::Ui, body: Rect) -> f32 {
        let x = body.left() + body.width() * self.split;
        let handle = Rect::from_x_y_ranges(x - GAP / 2.0..=x + GAP / 2.0, body.y_range());
        let response = ui.interact(handle, egui::Id::new("division"), Sense::drag());
        if let Some(p) = response.interact_pointer_pos() {
            self.split = ((p.x - body.left()) / body.width()).clamp(SPLIT_RANGE.0, SPLIT_RANGE.1);
        }
        if response.hovered() || response.dragged() {
            let grip = Rect::from_center_size(handle.center(), vec2(3.0, 56.0));
            ui.painter().rect_filled(grip, 1.5, self.theme().accent);
        }
        response.on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
        body.left() + body.width() * self.split
    }

    // ── Barra de arriba ──────────────────────────────────────────────────

    /// Tres islas flotantes: los menús, el transporte y, a la derecha, tempo,
    /// volumen y tema. Si no caben, los botones se quedan en su icono.
    fn bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, bar: Rect) {
        let t = self.theme();
        let pad = 8.0;
        // Lo que ocupan las islas enteras, medido la última vez que cupieron.
        let [left_full, right_full] = self.bar_widths;
        self.compact_bar =
            left_full + right_full + TRANSPORT_WIDTH + 2.0 * (GAP + pad) > bar.width();
        let compact = self.compact_bar;

        let left = self.island(
            ui,
            bar.shrink2(vec2(pad, 0.0)),
            Layout::left_to_right(Align::Center),
            |studio, ui| {
                ui.add_space(4.0);
                // Vuelve a la pieza propia: cierra las guías y deja las
                // pruebas. Encendido cuando ya se está en ella.
                let home = studio.learning.is_none() && studio.scratch.is_none();
                if widgets::bar_button(ui, Icon::Home, "inicio", home, compact, t, None)
                    .on_hover_text("Volver a tu pieza")
                    .clicked()
                {
                    studio.go_home();
                }
                studio.file_menu(ui);
                studio.import_button(ui);
                studio.export_menu(ui, ctx);
                studio.guides_button(ui);
            },
        );

        let right = self.island(
            ui,
            bar.shrink2(vec2(pad, 0.0)),
            Layout::right_to_left(Align::Center),
            |studio, ui| {
                ui.add_space(4.0);
                studio.theme_menu(ui, ctx);
                studio.update_button(ui);
                studio.volume(ui);
                // El tempo ya está en «info»: es lo primero que sobra.
                if let Some(program) = studio.program.as_ref().filter(|_| !compact) {
                    ui.label(
                        RichText::new(format!("{} bpm", program.bpm))
                            .family(theme::bold())
                            .size(13.0)
                            .color(t.dim),
                    );
                    ui.add_space(4.0);
                }
            },
        );
        if !compact {
            self.bar_widths = [left.width(), right.width()];
        }

        // El transporte, en el centro; si no cabe ahí, en el hueco que dejan
        // las otras dos.
        let x = (bar.center().x - TRANSPORT_WIDTH / 2.0)
            .min(right.left() - GAP - TRANSPORT_WIDTH)
            .max(left.right() + GAP);
        let center = Rect::from_min_size(pos2(x, bar.top()), vec2(TRANSPORT_WIDTH, bar.height()));
        ui.painter().add(widgets::island(center, t));
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(center.shrink2(vec2(4.0, 0.0)))
                .layout(Layout::left_to_right(Align::Center)),
            |ui| self.transport(ui),
        );
    }

    /// Pone `contents` dentro de una isla que se ajusta a lo que ocupa, y
    /// devuelve la isla.
    fn island(
        &mut self,
        ui: &mut egui::Ui,
        area: Rect,
        layout: Layout,
        contents: impl FnOnce(&mut Studio, &mut egui::Ui),
    ) -> Rect {
        // El fondo se reserva antes y se dibuja después, cuando se sabe el
        // tamaño de lo de dentro.
        let background = ui.painter().add(egui::Shape::Noop);
        let used = ui
            .scope_builder(egui::UiBuilder::new().max_rect(area).layout(layout), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                contents(self, ui);
            })
            .response
            .rect;
        let rect = Rect::from_x_y_ranges(used.left() - 8.0..=used.right() + 8.0, area.y_range());
        ui.painter()
            .set(background, widgets::island(rect, self.theme()));
        rect
    }

    fn file_menu(&mut self, ui: &mut egui::Ui) {
        let t = self.theme();
        let compact = self.compact_bar;
        let mut menu = |ui: &mut egui::Ui| {
            let item = |label| egui::Button::new(label);
            if ui
                .add(item("Nueva pieza").shortcut_text("Ctrl+N"))
                .clicked()
            {
                self.new_file();
            }
            ui.menu_button("Nueva desde plantilla", |ui| {
                for template in crate::templates::TEMPLATES {
                    if ui
                        .add(item(template.name))
                        .on_hover_text(template.hint)
                        .clicked()
                    {
                        self.new_file_with(template.code);
                    }
                }
            });
            if ui.add(item("Abrir…").shortcut_text("Ctrl+O")).clicked() {
                self.open_dialog();
            }
            if ui.add(item("Guardar").shortcut_text("Ctrl+S")).clicked() {
                self.save_file();
            }
            if ui
                .add_enabled(self.path.is_some(), item("Versiones anteriores…"))
                .on_hover_text("Una copia al guardar y otra cada 5 minutos mientras editas")
                .on_disabled_hover_text("Guarda la pieza para empezar a llevar sus versiones")
                .clicked()
            {
                self.history = self.path.as_deref().map(crate::history::list);
            }
            ui.separator();
            if ui.add(item("Buscar actualizaciones")).clicked() {
                self.check_updates(true);
            }
            if ui
                .add(item("Copiar informe"))
                .on_hover_text("Copia la versión, el equipo y los últimos errores, para contar un fallo. No se envía nada.")
                .clicked()
            {
                let gpu = self.vis.as_ref().map(|v| v.adapter_name().to_string());
                let report =
                    crate::report::build(gpu.as_deref(), &self.errors, self.crash.as_deref());
                ui.ctx().copy_text(report);
                self.info("Informe copiado: pégalo donde nos escribas");
            }
            ui.label(
                RichText::new(format!("CICADA {}", crate::update::CURRENT))
                    .size(11.0)
                    .color(self.theme().gutter),
            );
        };
        widgets::bar_button(
            ui,
            Icon::File,
            "archivo",
            false,
            compact,
            t,
            Some(&mut menu),
        );
    }

    fn export_menu(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let t = self.theme();
        let compact = self.compact_bar;
        let ready = self.program.is_some() && self.export.is_none();
        ui.add_enabled_ui(ready, |ui| {
            let mut menu = |ui: &mut egui::Ui| {
                if ui
                    .add(egui::Button::new("Audio").shortcut_text("WAV"))
                    .clicked()
                {
                    self.export_wav(ctx);
                }
                ui.separator();
                for format in VIDEO_FORMATS {
                    if ui
                        .add(egui::Button::new(format.label).shortcut_text(format.hint))
                        .clicked()
                    {
                        self.export_video(ctx, format);
                    }
                }
                ui.separator();
                ui.checkbox(&mut self.export_code, "Con el código en pantalla");
            };
            widgets::bar_button(
                ui,
                Icon::Export,
                "exportar",
                false,
                compact,
                t,
                Some(&mut menu),
            );
        });
    }

    fn import_button(&mut self, ui: &mut egui::Ui) {
        let t = self.theme();
        let compact = self.compact_bar;
        let mut menu = |ui: &mut egui::Ui| {
            if ui
                .add(egui::Button::new("Archivo de audio…").shortcut_text("wav mp3 flac"))
                .on_hover_text("También puedes arrastrarlo a la ventana")
                .clicked()
            {
                self.import_dialog();
            }
            if ui
                .add(egui::Button::new("Desde un enlace…").shortcut_text("YouTube"))
                .clicked()
            {
                self.open_link(None);
            }
            ui.separator();
            if ui
                .add(egui::Button::new("Biblioteca de sonidos…"))
                .on_hover_text("Kicks, bajos y leads listos: pruébalos y añádelos con un clic")
                .clicked()
            {
                self.library_open = true;
            }
        };
        widgets::bar_button(
            ui,
            Icon::Import,
            "importar",
            false,
            compact,
            t,
            Some(&mut menu),
        );
    }

    /// Abre y cierra el panel de las guías.
    fn guides_button(&mut self, ui: &mut egui::Ui) {
        let t = self.theme();
        let on = self.learning.is_some();
        if widgets::bar_button(ui, Icon::Book, "guías", on, self.compact_bar, t, None)
            .on_hover_text("Aprende paso a paso · F1")
            .clicked()
        {
            self.toggle_guides();
        }
    }

    fn theme_menu(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let t = self.theme();
        let compact = self.compact_bar;
        let mut menu = |ui: &mut egui::Ui| {
            for (i, theme) in THEMES.iter().enumerate() {
                let picked = ui
                    .horizontal(|ui| {
                        for color in theme.swatches() {
                            let (dot, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
                            ui.painter().circle_filled(dot.center(), 5.0, color);
                        }
                        ui.selectable_label(i == self.theme, theme.name)
                    })
                    .inner
                    .clicked();
                if picked {
                    self.theme = i;
                    theme::apply(ctx, theme);
                }
            }
            ui.separator();
            ui.label(
                RichText::new("Tamaño de la interfaz")
                    .size(11.5)
                    .color(t.dim),
            );
            ui.horizontal(|ui| {
                for (zoom, label) in UI_ZOOMS {
                    if ui
                        .selectable_label((self.ui_zoom - zoom).abs() < 0.01, label)
                        .clicked()
                    {
                        self.ui_zoom = zoom;
                        ctx.set_zoom_factor(zoom);
                    }
                }
            });
            if ui
                .checkbox(&mut self.calm, "Visuales calmados")
                .on_hover_text(
                    "Sin destellos ni cortes y con la cámara suave, en la vista previa. \
                     El vídeo exportado no cambia (ya limita los destellos a 3 por segundo).",
                )
                .changed()
            {
                self.drawn = None;
            }
        };
        widgets::bar_button(
            ui,
            Icon::Palette,
            "tema",
            false,
            compact,
            t,
            Some(&mut menu),
        );
    }

    /// Parar, reproducir, el tiempo con su barra de avance y repetir la
    /// sección que suena.
    fn transport(&mut self, ui: &mut egui::Ui) {
        let t = self.theme();
        let ready = self.player.is_some() && self.program.is_some();
        ui.spacing_mut().item_spacing.x = 8.0;
        if round_button(ui, Icon::Stop, SMALL_BUTTON, t.raised, ready, t)
            .on_hover_text("Parar y volver al inicio")
            .clicked()
        {
            self.stop();
        }
        let icon = if self.playing() {
            Icon::Pause
        } else {
            Icon::Play
        };
        let play = round_button(ui, icon, 36.0, t.accent, ready, t);
        // Un marco que se abre con cada kick mientras suena.
        let pulse = self.pulse();
        if pulse > 0.02 {
            ui.painter().rect_stroke(
                play.rect.expand(2.0 + 4.0 * pulse),
                36.0 * 0.22 + 2.0,
                Stroke::new(2.0, t.accent.gamma_multiply(0.7 * pulse)),
                egui::StrokeKind::Outside,
            );
        }
        if play.on_hover_text("Reproducir o pausar · F5").clicked() {
            self.toggle_play();
        }

        self.progress(ui, ready);

        let looping = self.looping.is_some();
        let fill = if looping { t.accent } else { t.raised };
        let help = if looping {
            "Dejar de repetir · Ctrl+L"
        } else {
            "Repetir la sección que suena · Ctrl+L"
        };
        if round_button(ui, Icon::Restart, SMALL_BUTTON, fill, ready, t)
            .on_hover_text(help)
            .clicked()
        {
            self.toggle_loop_here();
        }
    }

    /// El tiempo, el compás y, debajo, por dónde va la pieza: una barra
    /// partida en secciones que se arrastra para saltar.
    fn progress(&mut self, ui: &mut egui::Ui, ready: bool) {
        let t = self.theme();
        let width = ui.available_width() - SMALL_BUTTON - ui.spacing().item_spacing.x;
        let (area, _) = ui.allocate_exact_size(vec2(width, 36.0), Sense::hover());
        let row = area.top() + 12.0;
        let time = ui.painter().text(
            pos2(area.left(), row),
            Align2::LEFT_CENTER,
            clock(self.time()),
            FontId::new(17.0, theme::mono_bold()),
            t.text,
        );
        let total = self.player.as_ref().map_or(0.0, Player::duration);
        ui.painter().text(
            pos2(time.right() + 7.0, row + 1.5),
            Align2::LEFT_CENTER,
            clock(total),
            FontId::monospace(12.0),
            t.dim,
        );
        // Mientras se prepara el sonido, la espera ocupa el sitio del compás:
        // así nada se mueve.
        if self.rendering.is_some() {
            let spinner = Rect::from_center_size(pos2(area.right() - 8.0, row), vec2(14.0, 14.0));
            ui.put(spinner, egui::Spinner::new().size(14.0).color(t.dim));
        } else {
            self.beat_dots(ui.painter(), pos2(area.right(), row));
        }

        let Some(program) = &self.program else { return };
        let spc = program.seconds_per_cycle();
        // La música, sin la cola del final, como en la ventana de secciones.
        let music = (program.length() as f64 * spc).max(0.001);
        let sense = if ready {
            Sense::click_and_drag()
        } else {
            Sense::hover()
        };
        let grab = area.with_min_y(area.bottom() - 14.0);
        let response = ui.interact(grab, egui::Id::new("avance"), sense);
        let hot = ready && (response.hovered() || response.dragged());
        let line = Rect::from_center_size(
            pos2(area.center().x, area.bottom() - 6.0),
            vec2(width, if hot { 6.0 } else { 4.0 }),
        );
        let x = |time: f64| line.left() + (time / music).clamp(0.0, 1.0) as f32 * width;
        let painter = ui.painter();
        painter.rect_filled(line, 3.0, t.raised);
        // Lo que se repite, marcado de punta a punta.
        if let Some(s) = self.looping.and_then(|i| program.sections.get(i)) {
            let span = x(s.start as f64 * spc)..=x((s.start + s.length) as f64 * spc);
            let span = Rect::from_x_y_ranges(span, line.y_range());
            painter.rect_filled(span, 3.0, t.accent.gamma_multiply(0.4));
        }
        let head = x(self.time());
        painter.rect_filled(line.with_max_x(head), 3.0, t.accent);
        for s in program.sections.iter().skip(1) {
            let cut = pos2(x(s.start as f64 * spc), line.center().y);
            let cut = Rect::from_center_size(cut, vec2(2.0, line.height()));
            painter.rect_filled(cut, 0.0, widgets::glass_solid(t));
        }
        if hot {
            painter.circle_filled(pos2(head, line.center().y), 5.5, t.text);
        }
        if !ready {
            return;
        }
        let at = |pos: egui::Pos2| ((pos.x - line.left()) / width).clamp(0.0, 1.0) as f64 * music;
        if let Some(pos) = response.hover_pos() {
            response
                .clone()
                .on_hover_text_at_pointer(format!("Ir a {}", clock(at(pos))));
        }
        let target = response.interact_pointer_pos().map(at);
        response.on_hover_cursor(egui::CursorIcon::PointingHand);
        if let Some(target) = target {
            self.seek(target);
        }
    }

    /// Cuánto pega el kick ahora mismo, de 0 a 1. En pausa, nada.
    fn pulse(&self) -> f32 {
        match &self.state {
            Some(state) if self.playing() => state.kick,
            _ => 0.0,
        }
    }

    /// Un punto por tiempo del compás, hasta `right`; se enciende el que
    /// suena. Dice dónde va la pieza, no cuánto suena.
    fn beat_dots(&self, painter: &egui::Painter, right: egui::Pos2) {
        let t = self.theme();
        let (Some(program), Some(state)) = (&self.program, &self.state) else {
            return;
        };
        let beats = program.beats.clamp(1, 8) as usize;
        // Los compases largos se aprietan para no pisar el tiempo.
        let step = if beats > 5 { 8.0 } else { 11.0 };
        let current = (state.cycle.fract() * beats as f64) as usize;
        for i in 0..beats {
            let c = right - vec2(step * (beats - i) as f32 - step / 2.0, 0.0);
            let on = i == current && state.time > 0.0;
            let color = match (on, i) {
                (true, 0) => t.accent,
                (true, _) => t.text,
                (false, _) => t.gutter.gamma_multiply(0.7),
            };
            let r = if i == 0 { 3.5 } else { 2.5 };
            if on {
                painter.circle_filled(c, r + 2.5, color.gamma_multiply(0.25));
            }
            painter.circle_filled(c, r, color);
        }
    }

    fn volume(&mut self, ui: &mut egui::Ui) {
        let t = self.theme();
        let Some(player) = &self.player else { return };
        if let Some(volume) = widgets::volume(ui, player.volume(), t) {
            player.set_volume(volume);
        }
    }
}
