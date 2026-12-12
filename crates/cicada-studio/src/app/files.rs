//! Documentos y pestañas: abrir, guardar, cambiar de pieza y cerrar.
//!
//! El documento activo vive en los campos de [`Studio`] (`path`, `source`,
//! `saved`), que es lo que usa todo lo demás; los otros esperan en `tabs`.
//! Cambiar de pestaña es guardar el activo en su sitio y traer el otro.

use super::*;

/// Una pieza abierta en una pestaña.
#[derive(Clone)]
pub(super) struct Doc {
    /// Para que cada pestaña recuerde su cursor y su scroll.
    pub(super) id: u64,
    pub(super) path: Option<PathBuf>,
    pub(super) source: String,
    pub(super) saved: String,
    /// Una prueba de una guía: no pide guardar al cerrarla.
    pub(super) scratch: Option<Scratch>,
}

/// De dónde salió una prueba y dónde busca sus samples.
#[derive(Clone)]
pub(super) struct Scratch {
    pub(super) title: String,
    pub(super) base: PathBuf,
}

impl Studio {
    pub(super) fn dirty(&self) -> bool {
        self.scratch.is_none() && self.source != self.saved
    }

    pub(super) fn name(&self) -> String {
        doc_name(self.path.as_deref(), self.scratch.as_ref())
    }

    /// La carpeta de la pieza: allí se buscan sus samples y sus `import`.
    pub(super) fn base_dir(&self) -> PathBuf {
        self.path
            .as_ref()
            .and_then(|p| p.parent())
            .map(Path::to_path_buf)
            .or_else(|| self.scratch.as_ref().map(|s| s.base.clone()))
            .or_else(crate::documents_dir)
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_default())
    }

    /// Las pestañas tal como se ven ahora, con el activo al día.
    pub(super) fn docs(&self) -> Vec<Doc> {
        let mut docs = self.tabs.clone();
        docs[self.tab] = self.current();
        docs
    }

    fn current(&self) -> Doc {
        Doc {
            id: self.doc_id,
            path: self.path.clone(),
            source: self.source.clone(),
            saved: self.saved.clone(),
            scratch: self.scratch.clone(),
        }
    }

    fn new_doc(&mut self, path: Option<PathBuf>, text: String, scratch: Option<Scratch>) -> Doc {
        self.next_doc += 1;
        Doc {
            id: self.next_doc,
            path,
            saved: text.clone(),
            source: text,
            scratch,
        }
    }

    /// Trae la pestaña `i`. Otra pieza es otra música: se para y vuelve al
    /// principio.
    pub(super) fn activate(&mut self, i: usize) {
        if i == self.tab || i >= self.tabs.len() {
            return;
        }
        self.tabs[self.tab] = self.current();
        self.load(i);
    }

    /// Pone en los campos activos la pestaña `i`, sin guardar la de antes.
    fn load(&mut self, i: usize) {
        self.tab = i;
        let doc = self.tabs[i].clone();
        self.doc_id = doc.id;
        self.path = doc.path;
        self.source = doc.source;
        self.saved = doc.saved;
        self.scratch = doc.scratch;
        self.compiled.clear();
        self.diagnostics.clear();
        self.edited_at = f64::NEG_INFINITY;
        self.autoplay = false;
        self.muted.clear();
        self.solo = None;
        self.set_looping(None);
        if let Some(p) = &self.player {
            p.pause();
            p.seek(0.0);
        }
    }

    /// Añade una pestaña y la trae. Si la de ahora es una pieza nueva sin
    /// tocar, se reutiliza: abrir una pieza al empezar no deja una vacía al
    /// lado.
    fn push(&mut self, doc: Doc) {
        let untouched = self.path.is_none()
            && self.scratch.is_none()
            && self.source == self.saved
            && self.source == NEW_FILE;
        if untouched {
            let i = self.tab;
            self.tabs[i] = doc;
            self.load(i);
            return;
        }
        self.tabs[self.tab] = self.current();
        self.tabs.insert(self.tab + 1, doc);
        self.load(self.tab + 1);
    }

    /// Una pestaña recuperada de la sesión: `saved` es lo que hay en disco y
    /// `source`, lo que se estaba escribiendo. Devuelve su id.
    pub(super) fn open_recovered(
        &mut self,
        path: Option<PathBuf>,
        saved: String,
        source: String,
    ) -> u64 {
        let mut doc = self.new_doc(path, saved, None);
        doc.source = source;
        let id = doc.id;
        self.push(doc);
        id
    }

    pub(super) fn open_path(&mut self, path: &Path) {
        if let Some(i) = self
            .docs()
            .iter()
            .position(|d| d.path.as_deref() == Some(path))
        {
            self.activate(i);
            return;
        }
        match std::fs::read_to_string(path) {
            Ok(text) => {
                // Lo que había al abrir es la primera versión a la que volver.
                let _ = crate::history::snapshot(path, &text);
                let doc = self.new_doc(Some(path.to_path_buf()), text, None);
                self.push(doc);
            }
            Err(e) => self.error(format!("No se pudo abrir {}: {e}", path.display())),
        }
    }

    /// Siempre en otra pestaña: pedir una pieza nueva y no ver nada nuevo
    /// despista, aunque la de ahora esté sin tocar.
    pub(super) fn new_file(&mut self) {
        self.new_file_with(NEW_FILE);
    }

    /// Una pieza nueva, en una pestaña tras la actual, con `code`.
    pub(super) fn new_file_with(&mut self, code: &str) {
        let doc = self.new_doc(None, code.into(), None);
        self.tabs[self.tab] = self.current();
        self.tabs.insert(self.tab + 1, doc);
        self.load(self.tab + 1);
    }

    /// Abre `code` en la pestaña de pruebas, la crea si no hay, y lo hace
    /// sonar en cuanto compile. La pieza del usuario no se toca.
    pub(super) fn try_example(&mut self, code: &str, title: String, base: PathBuf) {
        let scratch = Scratch { title, base };
        match self.docs().iter().position(|d| d.scratch.is_some()) {
            Some(i) => {
                self.activate(i);
                self.source = code.to_string();
                self.saved = code.to_string();
                self.scratch = Some(scratch);
                self.compiled.clear();
                self.edited_at = f64::NEG_INFINITY;
            }
            None => {
                let doc = self.new_doc(None, code.to_string(), Some(scratch));
                self.push(doc);
            }
        }
        if let Some(p) = &self.player {
            p.pause();
            p.seek(0.0);
        }
        self.autoplay = true;
    }

    /// La última pieza del usuario que no es una prueba, para volver a ella.
    pub(super) fn own_piece(&self) -> Option<(usize, String)> {
        let docs = self.docs();
        docs.iter()
            .enumerate()
            .rev()
            .find(|(_, d)| d.scratch.is_none())
            .map(|(i, d)| (i, doc_name(d.path.as_deref(), None)))
    }

    /// Cierra las guías y vuelve a la última pieza propia.
    pub(super) fn go_home(&mut self) {
        self.learning = None;
        if self.scratch.is_some()
            && let Some((i, _)) = self.own_piece()
        {
            self.activate(i);
        }
    }

    pub(super) fn open_dialog(&mut self) {
        let mut dialog = rfd::FileDialog::new().add_filter("CICADA", &["cicada"]);
        if let Some(dir) = self.path.as_ref().and_then(|p| p.parent()) {
            dialog = dialog.set_directory(dir);
        }
        if let Some(path) = dialog.pick_file() {
            self.open_path(&path);
        }
    }

    /// Guarda; si el archivo es nuevo, pregunta dónde. `false` si se canceló.
    /// Una prueba guardada pasa a ser una pieza más.
    pub(super) fn save_file(&mut self) -> bool {
        let path = match &self.path {
            Some(p) => p.clone(),
            None => {
                let mut dialog = rfd::FileDialog::new()
                    .add_filter("CICADA", &["cicada"])
                    .set_file_name("pieza.cicada");
                if let Some(dir) = crate::documents_dir() {
                    dialog = dialog.set_directory(dir);
                }
                match dialog.save_file() {
                    Some(p) => p,
                    None => return false,
                }
            }
        };
        match std::fs::write(&path, &self.source) {
            Ok(()) => {
                let _ = crate::history::snapshot(&path, &self.source);
                self.saved = self.source.clone();
                self.path = Some(path);
                self.scratch = None;
                self.info(format!("Guardado {}", self.name()));
                true
            }
            Err(e) => {
                self.error(format!("No se pudo guardar: {e}"));
                false
            }
        }
    }

    /// Cierra la pestaña `i`; si tiene cambios, pregunta antes.
    pub(super) fn close_tab(&mut self, i: usize) {
        self.back_to = None;
        if i >= self.tabs.len() {
            return;
        }
        // Una pestaña de fondo sin cambios se cierra sin moverse de la de
        // ahora; con cambios hay que verla para decidir, y luego se vuelve.
        if i != self.tab {
            let doc = &self.tabs[i];
            if doc.scratch.is_some() || doc.source == doc.saved {
                self.tabs.remove(i);
                if i < self.tab {
                    self.tab -= 1;
                }
                return;
            }
            self.back_to = Some(self.doc_id);
            self.activate(i);
        }
        if self.dirty() {
            self.dialog = Some(Dialog::Unsaved(Pending::CloseTab));
        } else {
            self.run(Pending::CloseTab);
        }
    }

    /// Lo que quedó pendiente de la respuesta a «¿guardar los cambios?».
    pub(super) fn run(&mut self, action: Pending) {
        match action {
            Pending::CloseTab => {
                self.tabs.remove(self.tab);
                if self.tabs.is_empty() {
                    let doc = self.new_doc(None, NEW_FILE.into(), None);
                    self.tabs.push(doc);
                }
                self.load(self.tab.min(self.tabs.len() - 1));
                if let Some(id) = self.back_to.take()
                    && let Some(i) = self.tabs.iter().position(|d| d.id == id)
                {
                    self.activate(i);
                }
            }
        }
    }
}

/// Cómo se llama una pestaña.
pub(super) fn doc_name(path: Option<&Path>, scratch: Option<&Scratch>) -> String {
    if let Some(scratch) = scratch {
        return scratch.title.clone();
    }
    path.and_then(|p| p.file_name()).map_or_else(
        || "sin título.cicada".into(),
        |n| n.to_string_lossy().into_owned(),
    )
}

/// Cada cuánto se guarda una copia de la pieza mientras se edita.
const HISTORY_EVERY: f64 = 300.0;

impl Studio {
    /// Mientras se edita una pieza con archivo, una copia cada pocos
    /// minutos: así hay a dónde volver aunque no se guarde.
    pub(super) fn keep_history(&mut self, now: f64) {
        if now - self.history_at < HISTORY_EVERY || self.screenshot.is_some() {
            return;
        }
        self.history_at = now;
        if let Some(path) = self.path.clone().filter(|_| self.dirty()) {
            let _ = crate::history::snapshot(&path, &self.source);
        }
    }

    /// La ventana de versiones: cada una con cuándo es y cuánto mide, y un
    /// botón para traerla. Lo de ahora se guarda antes, así que recuperar
    /// también se puede deshacer.
    pub(super) fn history_window(&mut self, ctx: &egui::Context) {
        let Some(versions) = &self.history else {
            return;
        };
        let t = self.theme();
        let now = crate::history::now();
        let mut pick = None;
        let mut close = false;
        widgets::modal("versiones", t).show(ctx, |ui| {
            ui.set_width(420.0);
            ui.label(
                RichText::new("Versiones anteriores")
                    .family(theme::bold())
                    .size(17.0)
                    .color(t.text),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!(
                    "De {}. Recuperar deja lo de ahora también aquí, por si acaso.",
                    self.name()
                ))
                .size(12.5)
                .color(t.dim),
            );
            ui.add_space(12.0);
            if versions.is_empty() {
                ui.label(RichText::new("Aún no hay ninguna.").size(13.0).color(t.dim));
            }
            egui::ScrollArea::vertical()
                .max_height(320.0)
                .show(ui, |ui| {
                    for (i, (v, text)) in versions.iter().enumerate() {
                        let same = *text == self.source;
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(crate::history::ago(v.at, now))
                                    .family(theme::bold())
                                    .size(13.0)
                                    .color(t.text),
                            );
                            let lines = text.lines().count();
                            let note = if same {
                                "· es lo que tienes ahora".to_string()
                            } else {
                                format!("· {lines} líneas")
                            };
                            ui.label(RichText::new(note).size(12.0).color(t.dim));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if !same && widgets::pill(ui, "recuperar", None, false, t).clicked()
                                {
                                    pick = Some((i, text.clone()));
                                }
                            });
                        });
                    }
                });
            ui.add_space(14.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::pill(ui, "cerrar", None, true, t).clicked() {
                    close = true;
                }
            });
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                close = true;
            }
        });
        if let Some((i, text)) = pick {
            let when = crate::history::ago(versions[i].0.at, now);
            if let Some(path) = self.path.clone() {
                let _ = crate::history::snapshot(&path, &self.source);
            }
            self.source = text;
            self.edited_at = f64::NEG_INFINITY;
            self.info(format!(
                "Recuperada la versión de {when}: guarda para quedártela"
            ));
            close = true;
        }
        if close {
            self.history = None;
        }
    }
}
