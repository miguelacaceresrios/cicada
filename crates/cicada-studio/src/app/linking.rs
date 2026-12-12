//! Traer un tema desde un enlace: se pega, se baja el audio y se abre en el
//! importador, donde se elige el trozo.

use std::sync::{Mutex, mpsc};

use crate::link;

use super::*;

pub(super) struct Linking {
    url: String,
    /// La descarga en marcha.
    job: Option<mpsc::Receiver<Result<PathBuf, String>>>,
    /// Qué está haciendo ahora, para decirlo.
    stage: Arc<Mutex<&'static str>>,
    error: Option<String>,
    focused: bool,
}

impl Studio {
    /// Abre el diálogo; si `url` ya es un enlace, empieza a bajarlo.
    pub(super) fn open_link(&mut self, url: Option<String>) {
        let mut linking = Linking {
            url: url.unwrap_or_default().trim().to_string(),
            job: None,
            stage: Arc::new(Mutex::new("")),
            error: None,
            focused: false,
        };
        if link::is_link(&linking.url) {
            start(&mut linking);
        }
        self.linking = Some(linking);
    }

    pub(super) fn link_window(&mut self, ctx: &egui::Context) {
        let t = self.theme();
        let Some(linking) = &mut self.linking else {
            return;
        };
        // ¿Terminó la descarga?
        if let Some(job) = &linking.job {
            match job.try_recv() {
                Ok(Ok(path)) => {
                    self.linking = None;
                    self.start_import(vec![path]);
                    return;
                }
                Ok(Err(e)) => {
                    linking.job = None;
                    linking.error = Some(e);
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(150));
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    linking.job = None;
                    linking.error = Some("la descarga se cortó".into());
                }
            }
        }

        let busy = linking.job.is_some();
        let mut close = false;
        let mut go = false;
        widgets::modal("enlace", t).show(ctx, |ui| {
            ui.set_width(480.0);
            ui.label(
                RichText::new("Traer de un enlace")
                    .family(theme::bold())
                    .size(16.0)
                    .color(t.text),
            );
            ui.label(
                RichText::new(
                    "YouTube, SoundCloud, Bandcamp… Se baja solo el audio y luego eliges el trozo.",
                )
                .size(12.0)
                .color(t.dim),
            );
            ui.add_space(12.0);
            let field = ui.add_enabled(
                !busy,
                egui::TextEdit::singleline(&mut linking.url)
                    .hint_text("https://www.youtube.com/watch?v=…")
                    .desired_width(f32::INFINITY)
                    .font(FontId::monospace(13.0)),
            );
            if !linking.focused {
                field.request_focus();
                linking.focused = true;
            }
            if field.changed() {
                linking.error = None;
            }
            let ready = link::is_link(&linking.url);
            if field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && ready {
                go = true;
            }
            ui.add_space(10.0);
            if busy {
                let stage = *linking.stage.lock().expect("estado de la descarga");
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new(stage).size(12.0).color(t.dim));
                });
            } else if let Some(error) = &linking.error {
                ui.label(RichText::new(error).size(12.0).color(t.accent));
            }
            ui.add_space(8.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_enabled_ui(ready && !busy, |ui| {
                    if widgets::pill(ui, "traer", Some(Icon::Import), true, t).clicked() {
                        go = true;
                    }
                });
                if widgets::pill(ui, "cancelar", None, false, t).clicked() {
                    close = true;
                }
            });
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                close = true;
            }
        });
        if go && !busy {
            start(linking);
        }
        // Cancelar no para la descarga a medias: termina sola y se ignora.
        if close {
            self.linking = None;
        }
    }
}

fn start(linking: &mut Linking) {
    let url = linking.url.trim().to_string();
    let stage = linking.stage.clone();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let set = |s| *stage.lock().expect("estado de la descarga") = s;
        let result = (|| {
            let ytdlp = match link::find_ytdlp() {
                // Al mes se renueva; si no se puede, sirve la de antes.
                Some(path) if link::stale(&path) => {
                    set("poniendo yt-dlp al día…");
                    link::fetch_ytdlp().unwrap_or(path)
                }
                Some(path) => path,
                None => {
                    set("preparando yt-dlp, solo la primera vez…");
                    link::fetch_ytdlp()?
                }
            };
            set("bajando el audio…");
            let folder = std::env::temp_dir().join("cicada-enlaces");
            link::download(&ytdlp, &url, &folder, jobs::find_ffmpeg().as_deref())
        })();
        let _ = tx.send(result);
    });
    linking.job = Some(rx);
    linking.error = None;
}
