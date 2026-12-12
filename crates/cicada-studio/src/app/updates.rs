//! Avisar de una versión nueva e instalarla sin salir de Studio.
//!
//! En cuanto se sabe que hay una, se descarga sola en segundo plano: cuando
//! el usuario decide actualizar, ya está lista y basta con reiniciar.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;

use crate::update::{self, Release};

use super::*;

pub(super) enum Updates {
    Idle,
    /// Preguntando a GitHub. `manual` si lo pidió el usuario: entonces se
    /// avisa también de que no hay nada nuevo.
    Checking {
        rx: mpsc::Receiver<Result<Option<Release>, String>>,
        manual: bool,
    },
    Available(Release),
    Downloading {
        release: Release,
        done: Arc<AtomicU64>,
        rx: mpsc::Receiver<Result<PathBuf, String>>,
        /// El usuario ya pulsó «actualizar»: se instala al terminar.
        install: bool,
    },
    /// Descargada y comprobada: un clic y se instala.
    Ready {
        release: Release,
        path: PathBuf,
    },
}

impl Studio {
    /// Pregunta en segundo plano si hay una versión nueva.
    pub(super) fn check_updates(&mut self, manual: bool) {
        if matches!(
            self.updates,
            Updates::Checking { .. } | Updates::Downloading { .. } | Updates::Ready { .. }
        ) {
            return;
        }
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(update::check());
        });
        self.updates = Updates::Checking { rx, manual };
    }

    pub(super) fn poll_updates(&mut self, ctx: &egui::Context) {
        match &self.updates {
            Updates::Checking { rx, manual } => {
                let manual = *manual;
                let Ok(result) = rx.try_recv() else {
                    ctx.request_repaint_after(Duration::from_millis(200));
                    return;
                };
                self.updates = Updates::Idle;
                match result {
                    Ok(Some(release)) => {
                        self.info(format!(
                            "Hay una versión nueva de CICADA, la {}. Se está descargando; te aviso cuando esté lista.",
                            release.version
                        ));
                        if manual {
                            self.update_open = true;
                        }
                        self.start_download(release, false);
                    }
                    Ok(None) if manual => {
                        self.info(format!("Tienes la última versión, la {}", update::CURRENT));
                    }
                    // Al abrir Studio, sin conexión no se molesta a nadie.
                    Err(e) if manual => self.error(format!("No se pudo buscar: {e}")),
                    _ => {}
                }
            }
            Updates::Downloading { rx, install, .. } => {
                let install = *install;
                let Ok(result) = rx.try_recv() else {
                    ctx.request_repaint_after(Duration::from_millis(100));
                    return;
                };
                let Updates::Downloading { release, .. } =
                    std::mem::replace(&mut self.updates, Updates::Idle)
                else {
                    return;
                };
                match result {
                    Ok(path) if install => self.install_update(release, path),
                    Ok(path) => {
                        self.info(format!(
                            "La versión {} está lista. Pulsa «reiniciar y actualizar» arriba cuando quieras.",
                            release.version
                        ));
                        self.updates = Updates::Ready { release, path };
                    }
                    Err(e) => {
                        // En segundo plano no se molesta: queda el botón para
                        // reintentar, y sigue donde se quedó.
                        if install {
                            self.error(format!("No se pudo descargar la {}: {e}", release.version));
                        }
                        self.updates = Updates::Available(release);
                    }
                }
            }
            _ => {}
        }
    }

    fn start_download(&mut self, release: Release, install: bool) {
        let done = Arc::new(AtomicU64::new(0));
        let (tx, rx) = mpsc::channel();
        let worker = (release.clone(), done.clone());
        std::thread::spawn(move || {
            let _ = tx.send(update::download(&worker.0, worker.1));
        });
        self.updates = Updates::Downloading {
            release,
            done,
            rx,
            install,
        };
    }

    fn install_update(&mut self, release: Release, path: PathBuf) {
        match update::install(&path) {
            // El instalador cierra Studio por su cuenta, pero mejor salir ya
            // que dejar que lo fuerce.
            Ok(()) => self.allow_close = true,
            Err(e) => {
                self.error(format!(
                    "No se pudo actualizar a la {}: {e}",
                    release.version
                ));
                self.updates = Updates::Ready { release, path };
            }
        }
    }

    /// El botón de la barra, solo cuando hay algo que instalar.
    pub(super) fn update_button(&mut self, ui: &mut egui::Ui) {
        let t = self.theme();
        let label = match &self.updates {
            Updates::Available(release) => format!("actualizar a {}", release.version),
            Updates::Downloading {
                release,
                done,
                install,
                ..
            } => {
                let p = done.load(Ordering::Relaxed) as f64 / release.size.max(1) as f64;
                let what = if *install {
                    "actualizando"
                } else {
                    "descargando"
                };
                format!(
                    "{what} {} · {:.0}%",
                    release.version,
                    (p * 100.0).min(100.0)
                )
            }
            Updates::Ready { .. } => "reiniciar y actualizar".to_string(),
            _ => return,
        };
        if widgets::pill(ui, &label, Some(Icon::Import), true, t)
            .on_hover_text("Descarga e instala la versión nueva")
            .clicked()
        {
            self.update_open = true;
        }
    }

    /// «Qué hay de nuevo»: una vez, la primera vez que se abre una versión.
    pub(super) fn news_window(&mut self, ctx: &egui::Context) {
        if self.screenshot.is_some() {
            return;
        }
        let Some(news) = self.news.clone() else {
            return;
        };
        let t = self.theme();
        let mut close = false;
        widgets::modal("novedades", t).show(ctx, |ui| {
            ui.set_width(520.0);
            ui.label(
                RichText::new(format!("Qué hay de nuevo en CICADA {}", update::CURRENT))
                    .family(theme::bold())
                    .size(18.0)
                    .color(t.text),
            );
            ui.label(
                RichText::new("Studio se actualizó. Esto es lo que trae:")
                    .size(12.0)
                    .color(t.dim),
            );
            ui.add_space(10.0);
            notes_box(ui, &news, 320.0, t);
            ui.add_space(12.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::pill(ui, "¡a producir!", None, true, t).clicked() {
                    close = true;
                }
            });
            if ui.input(|i| i.key_pressed(egui::Key::Escape) || i.key_pressed(egui::Key::Enter)) {
                close = true;
            }
        });
        if close {
            self.news = None;
        }
    }

    /// Qué trae la versión nueva y el botón para instalarla.
    pub(super) fn update_window(&mut self, ctx: &egui::Context) {
        if !self.update_open {
            return;
        }
        let t = self.theme();
        let mut close = false;
        let mut start = false;
        let (release, progress) = match &self.updates {
            Updates::Available(release) | Updates::Ready { release, .. } => (release.clone(), None),
            // Descargando en segundo plano, sin pedir instalar: se ofrece el
            // botón, que instalará en cuanto acabe.
            Updates::Downloading {
                release,
                install: false,
                ..
            } => (release.clone(), None),
            Updates::Downloading { release, done, .. } => {
                let total = release.size.max(1) as f32;
                let p = done.load(Ordering::Relaxed) as f32 / total;
                (release.clone(), Some(p.min(1.0)))
            }
            _ => {
                self.update_open = false;
                return;
            }
        };
        widgets::modal("actualizar", t).show(ctx, |ui| {
            ui.set_width(460.0);
            ui.label(
                RichText::new(format!("CICADA {}", release.version))
                    .family(theme::bold())
                    .size(18.0)
                    .color(t.text),
            );
            ui.label(
                RichText::new(format!(
                    "Tienes la {}. La nueva ocupa {:.1} MB.",
                    update::CURRENT,
                    release.size as f64 / 1e6
                ))
                .size(12.0)
                .color(t.dim),
            );
            if !release.notes.is_empty() {
                ui.add_space(10.0);
                ui.label(RichText::new("Novedades").size(12.0).color(t.dim));
                notes_box(ui, &release.notes, 220.0, t);
            }
            ui.add_space(14.0);
            if let Some(p) = progress {
                ui.label(
                    RichText::new(format!("Descargando… {:.0}%", p * 100.0))
                        .size(12.0)
                        .color(t.dim),
                );
                let (bar, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 4.0), Sense::hover());
                ui.painter().rect_filled(bar, 2.0, t.raised);
                ui.painter().rect_filled(
                    bar.with_max_x(bar.left() + bar.width() * p),
                    2.0,
                    t.accent,
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Studio se cerrará y volverá a abrirse con tus pestañas como están.",
                    )
                    .size(12.0)
                    .color(t.dim),
                );
                return;
            }
            ui.label(
                RichText::new("Lo que no has guardado vuelve tal cual al abrir.")
                    .size(12.0)
                    .color(t.dim),
            );
            ui.add_space(8.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::pill(ui, "actualizar ahora", None, true, t).clicked() {
                    start = true;
                }
                if widgets::pill(ui, "luego", None, false, t).clicked() {
                    close = true;
                }
            });
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                close = true;
            }
        });
        if close {
            self.update_open = false;
        }
        if start {
            match std::mem::replace(&mut self.updates, Updates::Idle) {
                Updates::Ready { release, path } => self.install_update(release, path),
                Updates::Downloading {
                    release, done, rx, ..
                } => {
                    self.updates = Updates::Downloading {
                        release,
                        done,
                        rx,
                        install: true,
                    }
                }
                _ => self.start_download(release, true),
            }
        }
    }
}

/// Las novedades en un recuadro con scroll: los títulos de grupo en el color
/// del tema y cada punto con su viñeta.
fn notes_box(ui: &mut egui::Ui, notes: &str, height: f32, t: &Theme) {
    egui::Frame::new()
        .fill(t.editor_bg)
        .corner_radius(10.0)
        .inner_margin(12.0)
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .max_height(height)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    for line in notes.lines().filter(|l| !l.trim().is_empty()) {
                        if line.starts_with('•') {
                            ui.label(RichText::new(line).size(12.5).color(t.text));
                            ui.add_space(3.0);
                        } else {
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(line)
                                    .family(theme::bold())
                                    .size(12.5)
                                    .color(t.accent),
                            );
                        }
                    }
                });
        });
}
