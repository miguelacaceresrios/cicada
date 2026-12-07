//! Traer audio a la pieza. Un diálogo deja elegir el tramo escuchándolo, en
//! cuántos trozos partirlo y a qué tempo está; al aceptar, el audio se copia
//! junto a la pieza, se declara y ya suena en la sección donde se estaba.

use std::sync::mpsc;

use cicada_audio::decode::{self, Audio};

use super::*;

/// Cuántas columnas tiene el dibujo del archivo.
const COLUMNS: usize = 640;
/// Cada cuántas muestras se mide la energía: unos 5 ms. Da para dibujar
/// con zoom y para buscar el tempo.
const HOP: usize = 256;
/// Lo más cerca que se puede mirar, en segundos de audio a lo ancho.
const MIN_VIEW: f64 = 2.0;
/// Un archivo leído y su energía.
type Decoded = (Arc<Audio>, Vec<f32>);

/// Los trozos que se ofrecen.
const SLICES: [u8; 5] = [1, 4, 8, 16, 32];

pub(super) struct Importing {
    file: PathBuf,
    /// Los que esperan su turno, si se trajeron varios.
    queue: Vec<PathBuf>,
    name: String,
    loading: Option<mpsc::Receiver<Result<Decoded, String>>>,
    audio: Option<Arc<Audio>>,
    /// La energía cada [`HOP`] muestras, de 0 a 1.
    energy: Vec<f32>,
    /// Lo que se ve del archivo, en segundos: la rueda acerca y aleja.
    view: (f64, f64),
    /// Con el tempo dicho, el tramo mide tiempos enteros.
    snap: bool,
    /// «detectar» no encontró pulso.
    no_pulse: bool,
    from: f64,
    to: f64,
    slices: u8,
    bpm: String,
    drag: Option<Drag>,
    /// Escuchando: dónde iba la pieza, para volver.
    listening: Option<f64>,
    /// Lo que se escucha: desde qué segundo del archivo, hasta cuál y a qué
    /// velocidad. Para dibujar el cursor.
    listen_from: f64,
    listen_to: f64,
    listen_rate: f64,
    /// Un trozo por compás, para que el tema suene de corrido en la pieza.
    per_bar: bool,
    error: Option<String>,
}

#[derive(Clone, Copy)]
enum Drag {
    From,
    To,
    /// Un tramo nuevo, desde donde se empezó a arrastrar.
    New(f64),
}

impl Studio {
    /// Pide audios para importar.
    pub(super) fn import_dialog(&mut self) {
        let files = rfd::FileDialog::new()
            .set_title("Importar audio")
            .add_filter("Audio", decode::EXTENSIONS)
            .pick_files();
        if let Some(files) = files {
            self.start_import(files);
        }
    }

    /// Lo que se suelta sobre la ventana: una pieza se abre y los audios se
    /// importan.
    pub(super) fn dropped(&mut self, ctx: &egui::Context) {
        let files: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .collect()
        });
        if files.is_empty() {
            return;
        }
        let (pieces, audio): (Vec<_>, Vec<_>) = files
            .into_iter()
            .partition(|p| p.extension().is_some_and(|e| e == "cicada"));
        for piece in &pieces {
            self.open_path(piece);
        }
        if !audio.is_empty() {
            self.start_import(audio);
        }
    }

    /// Abre el diálogo con el primero de `files`; los demás esperan.
    pub(super) fn start_import(&mut self, files: Vec<PathBuf>) {
        let (known, unknown): (Vec<_>, Vec<_>) = files.into_iter().partition(|f| {
            f.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| decode::EXTENSIONS.contains(&e.to_lowercase().as_str()))
        });
        if let Some(file) = unknown.first() {
            self.error(format!(
                "{} no es un audio que CICADA sepa leer: wav, mp3, flac, ogg o m4a",
                file_name(file)
            ));
        }
        let mut queue = known;
        if queue.is_empty() {
            return;
        }
        let file = queue.remove(0);
        self.open_import(file, queue);
    }

    fn open_import(&mut self, file: PathBuf, queue: Vec<PathBuf>) {
        let stem = file
            .file_stem()
            .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
        let name = import::track_name(&stem, &import::declared(&self.source));
        // Un tema entero tarda en decodificarse: se hace aparte.
        let (tx, rx) = mpsc::channel();
        let path = file.clone();
        let rate = self.sample_rate;
        std::thread::spawn(move || {
            let result = decode::load(&path, rate).map(|audio| {
                let energy = energy(&audio);
                (audio, energy)
            });
            let _ = tx.send(result);
        });
        self.importing = Some(Importing {
            file,
            queue,
            name,
            loading: Some(rx),
            audio: None,
            energy: Vec::new(),
            view: (0.0, 0.0),
            snap: true,
            no_pulse: false,
            from: 0.0,
            to: 0.0,
            slices: 1,
            bpm: String::new(),
            drag: None,
            listening: None,
            listen_from: 0.0,
            listen_to: 0.0,
            listen_rate: 1.0,
            per_bar: false,
            error: None,
        });
    }

    pub(super) fn import_window(&mut self, ctx: &egui::Context) {
        let t = self.theme();
        let piece_bpm = self.program.as_ref().map_or(190.0, |p| p.bpm);
        let playhead = self.time();
        let Some(imp) = &mut self.importing else {
            return;
        };
        if let Some(rx) = &imp.loading
            && let Ok(result) = rx.try_recv()
        {
            imp.loading = None;
            match result {
                Ok((audio, energy)) => {
                    imp.to = audio.seconds();
                    imp.view = (0.0, audio.seconds());
                    imp.audio = Some(audio);
                    imp.energy = energy;
                }
                Err(e) => imp.error = Some(e),
            }
        }
        if imp.loading.is_some() || imp.listening.is_some() {
            ctx.request_repaint_after(Duration::from_millis(16));
        }

        let mut action = None;
        widgets::modal("importar", t).show(ctx, |ui| {
            ui.set_width(660.0);
            action = import_contents(ui, imp, t, piece_bpm, playhead);
        });

        match action {
            Some(Action::Listen) => self.listen(),
            Some(Action::ListenFrom(at)) => self.listen_from(at),
            Some(Action::Stop) => self.stop_listening(),
            Some(Action::Cancel) => {
                self.stop_listening();
                self.next_import();
            }
            Some(Action::Add) => {
                self.stop_listening();
                if self.add_import() {
                    self.next_import();
                }
            }
            None => {}
        }
    }

    /// El tramo elegido, solo, a la velocidad a la que sonará.
    fn listen(&mut self) {
        let Some(imp) = &mut self.importing else {
            return;
        };
        let (Some(audio), Some(player)) = (&imp.audio, &self.player) else {
            return;
        };
        let piece_bpm = self.program.as_ref().map_or(190.0, |p| p.bpm);
        let rate = parse_bpm(&imp.bpm).map_or(1.0, |bpm| piece_bpm / bpm);
        let buffer = region(audio, imp.from, imp.to, rate);
        (imp.listen_from, imp.listen_to, imp.listen_rate) = (imp.from, imp.to, rate);
        if imp.listening.is_none() {
            imp.listening = Some(player.position());
        }
        player.pause();
        player.set_buffer(buffer);
        player.seek(0.0);
        player.play();
    }

    /// El tema tal cual, desde `at` hasta el final: para buscar la parte que
    /// interesa antes de elegirla.
    fn listen_from(&mut self, at: f64) {
        let Some(imp) = &mut self.importing else {
            return;
        };
        let (Some(audio), Some(player)) = (&imp.audio, &self.player) else {
            return;
        };
        let end = audio.seconds();
        let buffer = region(audio, at, end, 1.0);
        (imp.listen_from, imp.listen_to, imp.listen_rate) = (at, end, 1.0);
        if imp.listening.is_none() {
            imp.listening = Some(player.position());
        }
        player.pause();
        player.set_buffer(buffer);
        player.seek(0.0);
        player.play();
    }

    /// Deja de escuchar el tramo y devuelve la pieza a donde estaba.
    fn stop_listening(&mut self) {
        let Some(imp) = &mut self.importing else {
            return;
        };
        let Some(at) = imp.listening.take() else {
            return;
        };
        if let Some(player) = &self.player {
            player.pause();
            if let Some(audio) = &self.audio {
                player.set_buffer(audio.clone());
            }
            player.seek(at);
        }
    }

    fn next_import(&mut self) {
        let queue = self
            .importing
            .take()
            .map(|imp| imp.queue)
            .unwrap_or_default();
        let mut queue = queue.into_iter();
        if let Some(file) = queue.next() {
            self.open_import(file, queue.collect());
        }
    }

    /// Copia el audio, lo declara y lo pone a sonar. `false` si no se pudo.
    fn add_import(&mut self) -> bool {
        if self.path.is_none() && !self.save_file() {
            self.error(
                "Guarda la pieza para importar: el audio se copia en una carpeta junto a ella",
            );
            return false;
        }
        let Some(imp) = &self.importing else {
            return false;
        };
        let Some(audio) = &imp.audio else {
            return false;
        };
        let length = audio.seconds();
        let (from, to, slices) = (imp.from, imp.to, imp.slices);
        let bpm = parse_bpm(&imp.bpm);
        let bars = whole_bars(imp).filter(|_| imp.per_bar);
        let file = imp.file.clone();
        let wanted = imp.name.clone();
        let copied = match import::copy_into(&file, &self.base_dir().join(import::FOLDER)) {
            Ok(path) => path,
            Err(e) => {
                self.error(format!("No se pudo copiar {}: {e}", file_name(&file)));
                return false;
            }
        };
        let name = import::track_name(&wanted, &import::declared(&self.source));
        let path = format!("{}/{}", import::FOLDER, file_name(&copied));
        let choice = import::Choice {
            name: &name,
            path: &path,
            from,
            to,
            length,
            slices,
            bpm,
            bars,
        };
        // Primero la línea que lo toca, que va más abajo: así la
        // declaración no le mueve el sitio.
        // Las líneas de las secciones son las de lo último que compiló: si el
        // texto ha cambiado desde entonces, ya no valen y va al final.
        let current = self
            .program
            .as_ref()
            .filter(|_| self.source == self.loaded_source);
        let section = current
            .zip(self.state.as_ref())
            .and_then(|(p, s)| p.sections.get(s.section))
            .or_else(|| current.and_then(|p| p.sections.last()));
        let (header, place) = match section {
            Some(s) if s.line > 0 => (s.line, s.name.clone()),
            _ => (0, String::new()),
        };
        let source = import::insert_in_section(&self.source, header, &choice.usage());
        self.source = import::insert_declaration(&source, &choice.declaration());
        // Se compila enseguida, sin esperar a que se deje de escribir.
        self.edited_at = f64::NEG_INFINITY;
        let where_ = if place.is_empty() {
            String::new()
        } else {
            format!(" en «{place}»")
        };
        let hint = if slices > 1 {
            "Cambia los números para reordenar los trozos."
        } else {
            "Ponle trozos 8 en su línea de arriba para trocearlo."
        };
        self.info(format!("«{name}» ya suena{where_}. {hint}"));
        true
    }
}

enum Action {
    Listen,
    /// Escuchar el tema desde ese segundo.
    ListenFrom(f64),
    Stop,
    Cancel,
    Add,
}

/// El contenido del diálogo. Devuelve lo que se pulsó.
fn import_contents(
    ui: &mut egui::Ui,
    imp: &mut Importing,
    t: &Theme,
    piece_bpm: f64,
    playhead: f64,
) -> Option<Action> {
    // Dónde se hizo clic en la onda, si se hizo.
    let mut clicked_at = None;
    let mut action = None;
    ui.horizontal(|ui| {
        ui.label(RichText::new("importar").size(12.0).color(t.dim));
        ui.label(
            RichText::new(file_name(&imp.file))
                .family(theme::bold())
                .size(16.0)
                .color(t.text),
        );
        if let Some(audio) = &imp.audio {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let kind = if audio.right.is_some() {
                    "estéreo"
                } else {
                    "mono"
                };
                ui.label(
                    RichText::new(format!("{} · {kind}", clock(audio.seconds())))
                        .size(12.0)
                        .color(t.dim),
                );
            });
        }
    });
    ui.add_space(4.0);
    // Los botones a la derecha y la ayuda en lo que quede, recortada si no
    // cabe: nunca debajo de los botones.
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if let Some(audio) = &imp.audio {
                let length = audio.seconds();
                if widgets::pill(ui, "todo", None, false, t).clicked() {
                    imp.view = (0.0, length);
                }
                if widgets::pill(ui, "tramo", None, false, t)
                    .on_hover_text("Acercar al tramo elegido")
                    .clicked()
                {
                    let margin = (imp.to - imp.from) * 0.15;
                    imp.view = clamp_view(imp.from - margin, imp.to + margin, length);
                }
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(
                            "Clic: escuchar desde ahí · arrastrar: elegir el tramo · rueda: acercar · espacio: parar",
                        )
                        .size(12.0)
                        .color(t.dim),
                    )
                    .truncate(),
                );
            });
        });
    });
    ui.add_space(8.0);

    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), 130.0), Sense::click_and_drag());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 10.0, t.editor_bg);
    let area = rect.shrink2(vec2(10.0, 12.0));
    match (&imp.audio, &imp.error) {
        (_, Some(error)) => {
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                format!("no se pudo leer: {error}"),
                FontId::proportional(13.0),
                t.accent,
            );
        }
        (None, None) => {
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                "leyendo el audio…",
                FontId::proportional(13.0),
                t.dim,
            );
            ui.ctx().request_repaint();
        }
        (Some(audio), None) => {
            let length = audio.seconds().max(0.001);
            let sample_rate = audio.sample_rate as f64;
            zoom(imp, ui, &response, area, length);
            let (v0, v1) = imp.view;
            let span = (v1 - v0).max(1e-6);
            let x_of = |s: f64| area.left() + ((s - v0) / span) as f32 * area.width();
            let s_of =
                |x: f32| v0 + ((x - area.left()) / area.width()).clamp(0.0, 1.0) as f64 * span;
            drag_region(imp, &response, x_of, s_of, length);
            if imp.snap
                && let Some(bpm) = parse_bpm(&imp.bpm)
            {
                snap_region(imp, 60.0 / bpm, length);
            }
            draw_audio(&painter, area, imp, t, x_of, HOP as f64 / sample_rate);
            // Un clic sin arrastrar: escuchar desde ahí.
            if response.clicked()
                && let Some(pos) = response.interact_pointer_pos()
            {
                clicked_at = Some(s_of(pos.x));
            }
            if imp.listening.is_some() {
                let at = imp.listen_from + playhead * imp.listen_rate;
                if at <= imp.listen_to {
                    let x = x_of(at);
                    painter.line_segment(
                        [pos2(x, rect.top() + 4.0), pos2(x, rect.bottom() - 4.0)],
                        Stroke::new(2.0, t.text),
                    );
                }
            }
            response
                .on_hover_text("Clic: escuchar desde ahí · arrastrar: elegir el tramo")
                .on_hover_cursor(egui::CursorIcon::Text);
        }
    }
    ui.add_space(6.0);
    if imp.audio.is_some() {
        ui.horizontal(|ui| {
            let small = |s: String| RichText::new(s).size(12.0).color(t.dim);
            ui.label(small(format!("desde {}", clock(imp.from))));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(small(format!("hasta {}", clock(imp.to))));
                // Con el tempo, el largo en tiempos y compases dice más que
                // los segundos.
                let length = imp.to - imp.from;
                let text = match parse_bpm(&imp.bpm) {
                    Some(bpm) => {
                        let beats = (length * bpm / 60.0).round() as u32;
                        let bars = beats as f64 / 4.0;
                        format!("{length:.1} s · {beats} tiempos · {bars} compases")
                    }
                    None => format!("{length:.1} s"),
                };
                ui.label(RichText::new(text).size(12.0).color(t.text));
            });
        });
    }
    ui.add_space(14.0);

    let field = |ui: &mut egui::Ui, label: &str| {
        ui.label(RichText::new(label).size(12.0).color(t.dim));
    };
    ui.horizontal(|ui| {
        field(ui, "nombre");
        ui.add(
            egui::TextEdit::singleline(&mut imp.name)
                .desired_width(170.0)
                .font(FontId::monospace(13.0)),
        );
        ui.add_space(14.0);
        field(ui, "trozos");
        for n in SLICES {
            let on = imp.slices == n && !imp.per_bar;
            let text = RichText::new(n.to_string())
                .family(theme::bold())
                .size(12.0)
                .color(if on { theme::ink_on(t.accent) } else { t.text });
            let chip = egui::Button::new(text)
                .fill(if on { t.accent } else { t.raised })
                .corner_radius(widgets::BUTTON_RADIUS)
                .min_size(vec2(32.0, 24.0));
            if ui.add(chip).clicked() {
                imp.slices = n;
                imp.per_bar = false;
            }
        }
        // Con el tempo y un tramo de compases enteros: un trozo por compás.
        // Así el tema suena seguido en la pieza, compás a compás.
        if let Some(bars) = whole_bars(imp) {
            let on = imp.per_bar;
            let text = RichText::new(format!("por compás · {bars}"))
                .family(theme::bold())
                .size(12.0)
                .color(if on { theme::ink_on(t.accent) } else { t.text });
            let chip = egui::Button::new(text)
                .fill(if on { t.accent } else { t.raised })
                .corner_radius(widgets::BUTTON_RADIUS)
                .min_size(vec2(32.0, 24.0));
            if ui
                .add(chip)
                .on_hover_text(
                    "Un trozo por compás: el tema suena de corrido, encajado al tempo de tu pieza",
                )
                .clicked()
            {
                imp.per_bar = !imp.per_bar;
            }
            if imp.per_bar {
                imp.slices = bars as u8;
            }
        } else {
            imp.per_bar = false;
        }
    });
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        field(ui, "tempo original");
        ui.add(
            egui::TextEdit::singleline(&mut imp.bpm)
                .desired_width(60.0)
                .hint_text("bpm")
                .font(FontId::monospace(13.0)),
        );
        let detect = widgets::pill(ui, "detectar", None, false, t)
            .on_hover_text("Lo calcula a partir de los golpes del tramo");
        if detect.clicked()
            && let Some(audio) = &imp.audio
        {
            let hop = HOP as f64 / audio.sample_rate as f64;
            // Un tramo muy corto no tiene golpes suficientes: entonces todo.
            let (from, to) = if imp.to - imp.from >= 6.0 {
                (imp.from, imp.to)
            } else {
                (0.0, audio.seconds())
            };
            let end = ((to / hop) as usize).min(imp.energy.len());
            let start = ((from / hop) as usize).min(end);
            match import::detect_bpm(&imp.energy[start..end], hop) {
                Some(bpm) => {
                    imp.bpm = format!("{bpm}");
                    imp.no_pulse = false;
                }
                None => imp.no_pulse = true,
            }
        }
        if parse_bpm(&imp.bpm).is_some() {
            let on = imp.snap;
            let text = RichText::new("ajustar a tiempos").size(12.0).color(if on {
                theme::ink_on(t.accent)
            } else {
                t.dim
            });
            let chip = egui::Button::new(text)
                .fill(if on { t.accent } else { t.raised })
                .corner_radius(widgets::BUTTON_RADIUS)
                .min_size(vec2(0.0, 24.0));
            if ui
                .add(chip)
                .on_hover_text("El tramo mide tiempos enteros, para que se repita sin saltos")
                .clicked()
            {
                imp.snap = !imp.snap;
            }
        }
        let help = match parse_bpm(&imp.bpm) {
            Some(bpm) => format!(
                "×{:.2}, hasta los {piece_bpm} bpm de tu pieza",
                piece_bpm / bpm
            ),
            None if imp.no_pulse => "no encuentro un pulso claro: escríbelo si lo sabes".into(),
            None => "si lo sabes, se acelera hasta el de tu pieza".into(),
        };
        ui.label(RichText::new(help).size(12.0).color(t.dim));
    });
    ui.add_space(18.0);

    ui.horizontal(|ui| {
        let ready = imp.audio.is_some();
        ui.add_enabled_ui(ready, |ui| {
            if imp.listening.is_some() {
                if widgets::pill(ui, "parar", Some(Icon::Stop), false, t).clicked() {
                    action = Some(Action::Stop);
                }
            } else if widgets::pill(ui, "escuchar tramo", Some(Icon::Play), false, t).clicked() {
                action = Some(Action::Listen);
            }
        });

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let valid = ready && !imp.name.trim().is_empty() && imp.to > imp.from;
            ui.add_enabled_ui(valid, |ui| {
                if widgets::pill(ui, "añadir a la pieza", None, true, t).clicked() {
                    action = Some(Action::Add);
                }
            });
            if widgets::pill(ui, "cancelar", None, false, t).clicked() {
                action = Some(Action::Cancel);
            }
            if !imp.queue.is_empty() {
                ui.label(
                    RichText::new(format!("y {} más después", imp.queue.len()))
                        .size(12.0)
                        .color(t.dim),
                );
            }
        });
    });
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        action = Some(Action::Cancel);
    }
    // Espacio para y vuelve a escuchar el tramo, salvo escribiendo un nombre.
    if imp.audio.is_some()
        && !ui.ctx().egui_wants_keyboard_input()
        && ui.input(|i| i.key_pressed(egui::Key::Space))
    {
        action = Some(if imp.listening.is_some() {
            Action::Stop
        } else {
            Action::Listen
        });
    }
    if let Some(at) = clicked_at {
        action = Some(Action::ListenFrom(at));
    }
    action
}

/// Los compases enteros que mide el tramo, si hay tempo y son al menos dos.
fn whole_bars(imp: &Importing) -> Option<u32> {
    let bpm = parse_bpm(&imp.bpm)?;
    let beats = (imp.to - imp.from) * bpm / 60.0;
    let bars = beats / 4.0;
    let whole = bars.round();
    ((bars - whole).abs() < 0.05 && (2.0..=64.0).contains(&whole)).then_some(whole as u32)
}

/// Arrastrar cerca de un borde lo mueve; en otro sitio, empieza otro tramo.
fn drag_region(
    imp: &mut Importing,
    response: &egui::Response,
    x_of: impl Fn(f64) -> f32,
    s_of: impl Fn(f32) -> f64,
    length: f64,
) {
    let Some(pos) = response.interact_pointer_pos() else {
        imp.drag = None;
        return;
    };
    let at = s_of(pos.x);
    if response.drag_started() || response.clicked() || imp.drag.is_none() {
        imp.drag = Some(if (pos.x - x_of(imp.from)).abs() < 8.0 {
            Drag::From
        } else if (pos.x - x_of(imp.to)).abs() < 8.0 {
            Drag::To
        } else {
            Drag::New(at)
        });
    }
    // Un tramo de menos de una décima no se oye.
    let min = 0.1f64.min(length);
    match imp.drag {
        Some(Drag::From) => imp.from = at.min(imp.to - min).max(0.0),
        Some(Drag::To) => imp.to = at.max(imp.from + min).min(length),
        Some(Drag::New(anchor)) if response.dragged() && (at - anchor).abs() >= min => {
            imp.from = anchor.min(at);
            imp.to = anchor.max(at);
        }
        _ => {}
    }
}

/// La rueda acerca y aleja alrededor del ratón; con Mayús, desplaza.
fn zoom(imp: &mut Importing, ui: &egui::Ui, response: &egui::Response, area: Rect, length: f64) {
    let Some(pointer) = response.hover_pos() else {
        return;
    };
    let (scroll, shift) = ui.input(|i| (i.smooth_scroll_delta, i.modifiers.shift));
    let amount = if scroll.y != 0.0 { scroll.y } else { scroll.x };
    if amount == 0.0 {
        return;
    }
    let (v0, v1) = imp.view;
    let span = v1 - v0;
    if shift || scroll.x != 0.0 {
        let shift = -(amount as f64) / area.width() as f64 * span;
        imp.view = clamp_view(v0 + shift, v1 + shift, length);
    } else {
        let at = v0 + ((pointer.x - area.left()) / area.width()).clamp(0.0, 1.0) as f64 * span;
        let factor = (1.0 - amount as f64 * 0.003).clamp(0.5, 2.0);
        let new_span = (span * factor).clamp(MIN_VIEW.min(length), length);
        let k = (at - v0) / span;
        imp.view = clamp_view(at - k * new_span, at + (1.0 - k) * new_span, length);
    }
}

/// Lo que se ve, dentro del archivo y sin acercarse más de [`MIN_VIEW`].
fn clamp_view(from: f64, to: f64, length: f64) -> (f64, f64) {
    let span = (to - from).clamp(MIN_VIEW.min(length), length);
    let from = from.clamp(0.0, length - span);
    (from, from + span)
}

/// El tramo, a un número entero de tiempos de `beat` segundos. Se mueve el
/// borde que se arrastra; si no, el final.
fn snap_region(imp: &mut Importing, beat: f64, length: f64) {
    let mut n = ((imp.to - imp.from) / beat).round().max(1.0);
    match imp.drag {
        Some(Drag::From) => {
            while imp.to - n * beat < 0.0 && n > 1.0 {
                n -= 1.0;
            }
            imp.from = (imp.to - n * beat).max(0.0);
        }
        _ => {
            while imp.from + n * beat > length && n > 1.0 {
                n -= 1.0;
            }
            imp.to = (imp.from + n * beat).min(length);
        }
    }
}

/// El archivo, con el tramo elegido encendido, sus trozos marcados y, con
/// el tempo, los tiempos. `hop` son los segundos entre dos valores de
/// energía.
fn draw_audio(
    painter: &egui::Painter,
    area: Rect,
    imp: &Importing,
    t: &Theme,
    x_of: impl Fn(f64) -> f32,
    hop: f64,
) {
    let clip = |x: f32| x.clamp(area.left() - 4.0, area.right() + 4.0);
    let (x0, x1) = (x_of(imp.from), x_of(imp.to));
    let region = Rect::from_x_y_ranges(clip(x0)..=clip(x1), area.expand(8.0).y_range());
    painter.rect_filled(region, 6.0, t.accent.gamma_multiply(0.12));
    let mid = area.center().y;
    let (v0, v1) = imp.view;
    let step = (v1 - v0) / COLUMNS as f64;
    for c in 0..COLUMNS {
        let s = v0 + c as f64 * step;
        let i0 = ((s / hop) as usize).min(imp.energy.len());
        let i1 = (((s + step) / hop) as usize)
            .max(i0 + 1)
            .min(imp.energy.len());
        let level = imp
            .energy
            .get(i0..i1)
            .map_or(0.0, |e| e.iter().copied().fold(0.0, f32::max));
        let x = area.left() + (c as f32 + 0.5) / COLUMNS as f32 * area.width();
        let h = (level * area.height() / 2.0).max(0.5);
        let inside = x >= x0 && x <= x1;
        let color = if inside { t.accent } else { t.gutter };
        painter.line_segment(
            [pos2(x, mid - h), pos2(x, mid + h)],
            Stroke::new(1.0, color),
        );
    }
    let line = |s: f64, alpha: f32, width: f32| {
        let x = x_of(s);
        if x >= area.left() && x <= area.right() {
            painter.line_segment(
                [pos2(x, area.top()), pos2(x, area.bottom())],
                Stroke::new(width, t.text.gamma_multiply(alpha)),
            );
        }
    };
    // Los tiempos, más marcado el primero de cada compás, si se distinguen.
    if let Some(bpm) = parse_bpm(&imp.bpm) {
        let beat = 60.0 / bpm;
        if beat / step > 4.0 {
            let beats = ((imp.to - imp.from) / beat).round() as usize;
            for k in 1..beats {
                let strong = k % 4 == 0;
                line(
                    imp.from + k as f64 * beat,
                    if strong { 0.3 } else { 0.12 },
                    1.0,
                );
            }
        }
    }
    // Dónde empieza cada trozo.
    for k in 1..imp.slices {
        let s = imp.from + (imp.to - imp.from) * k as f64 / imp.slices as f64;
        line(s, 0.5, 1.5);
    }
    for x in [x0, x1] {
        if x >= area.left() - 1.0 && x <= area.right() + 1.0 {
            painter.line_segment(
                [pos2(x, region.top()), pos2(x, region.bottom())],
                Stroke::new(2.0, t.accent),
            );
            painter.circle_filled(pos2(x, region.top() + 4.0), 4.0, t.accent);
        }
    }
}

/// La energía cada [`HOP`] muestras, normalizada a la más alta. El pico no
/// sirve: un tema masterizado va pegado al techo de principio a fin y se
/// vería como un bloque.
fn energy(audio: &Audio) -> Vec<f32> {
    let len = audio.len();
    let mut out: Vec<f32> = (0..len)
        .step_by(HOP)
        .map(|start| {
            let end = (start + HOP).min(len);
            let rms = |ch: &[f32]| {
                let sum: f32 = ch[start..end].iter().map(|v| v * v).sum();
                (sum / (end - start) as f32).sqrt()
            };
            let left = rms(&audio.left);
            audio
                .right
                .as_deref()
                .map_or(left, |r| (left + rms(r)) / 2.0)
        })
        .collect();
    let top = out.iter().copied().fold(0f32, f32::max).max(1e-6);
    for e in &mut out {
        *e /= top;
    }
    out
}

/// El tramo `[from, to)` en estéreo intercalado, a `rate` veces su velocidad.
fn region(audio: &Audio, from: f64, to: f64, rate: f64) -> Arc<[f32]> {
    let sr = audio.sample_rate as f64;
    let start = from * sr;
    let end = (to * sr).min(audio.len() as f64);
    let frames = ((end - start).max(0.0) / rate) as usize;
    let read = |ch: &[f32], p: f64| {
        let i = p as usize;
        let a = ch.get(i).copied().unwrap_or(0.0);
        let b = ch.get(i + 1).copied().unwrap_or(a);
        a + (b - a) * (p - i as f64) as f32
    };
    let mut out = Vec::with_capacity(frames * 2);
    for k in 0..frames {
        let p = start + k as f64 * rate;
        let left = read(&audio.left, p);
        let right = audio.right.as_deref().map_or(left, |r| read(r, p));
        out.push(left);
        out.push(right);
    }
    out.into()
}

fn parse_bpm(text: &str) -> Option<f64> {
    text.trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|b| (20.0..=400.0).contains(b))
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
}
