use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use cicada_audio::player::Player;
use cicada_core::ast::Atom;
use cicada_core::pattern::Slot;
use cicada_core::{Diagnostic, Program, SectionKind, Track};
use cicada_visual::timeline::Role;
use cicada_visual::{FrameState, Options, Visualizer};
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Layout, Rect, RichText, Sense, Stroke, TextureHandle,
    TextureOptions, pos2, vec2,
};

use crate::import;
use crate::jobs::{self, Export, Loaded};
use crate::theme::{self, THEMES, Theme};
use crate::widgets::{self, Icon, round_button};
use crate::{editing, editor, screenshot::Screenshot};

mod commands;
mod files;
mod importing;
mod learn;
mod library;
mod linking;
mod panels;
mod session;
mod tracks;
mod typing;
mod updates;
mod windows;

use files::{Doc, Scratch};
use learn::Learning;
use updates::Updates;

const PREVIEW: [u32; 2] = [960, 540];
/// La vista previa ligera, para equipos que no llegan a la normal.
const PREVIEW_LIGHT: [u32; 2] = [640, 360];
/// Lo que puede tardar un frame de la vista previa (GPU, lectura y fondo
/// difuminado) antes de pasar a la ligera: más deja la interfaz a saltos.
const SLOW_FRAME_MS: f64 = 25.0;
/// Espera tras la última tecla antes de recompilar.
const COMPILE_DELAY: f64 = 0.25;
/// Una pieza nueva ya se mueve: tres secciones y un bajo para empezar a
/// cambiar cosas.
const NEW_FILE: &str = "\
title \"Nueva pieza\"
bpm 190
seed 1

bajo = synth saw gain 0.5 lpf 900

hat x?x?x?x?x?x?x?x? gain 0.5

intro 4:
  energy 0.3
  kick x...x...x...x...

build 4:
  energy 0.6
  kick  x...x...x...x...
  snare ....x.......[xx]x
  bajo  C1 ~ C1 ~

drop 8:
  energy 1
  kick  X...x...X...x... dist 0.85
  snare ....x.......x...
  bajo  C1 C1 G0 C1
";
/// Un formato de vídeo para exportar.
#[derive(Clone, Copy)]
pub(crate) struct VideoFormat {
    pub label: &'static str,
    pub hint: &'static str,
    pub size: (u32, u32),
    pub suffix: &'static str,
}

pub(crate) const VIDEO_FORMATS: [VideoFormat; 3] = [
    VideoFormat {
        label: "Vídeo apaisado",
        hint: "YouTube · 1080p",
        size: (1920, 1080),
        suffix: "",
    },
    VideoFormat {
        label: "Vídeo vertical",
        hint: "TikTok · Reels · Shorts",
        size: (1080, 1920),
        suffix: "-vertical",
    },
    VideoFormat {
        label: "Vídeo cuadrado",
        hint: "Instagram",
        size: (1080, 1080),
        suffix: "-cuadrado",
    },
];

/// Claves con las que se recuerdan la última pieza abierta y el tema.
const LAST_FILE: &str = "ultima-pieza";
const THEME: &str = "tema";
const TABS: &str = "pestanas";
const SEEN: &str = "guias-vistas";
const SPLIT: &str = "division";
const EDITOR_SIZE: &str = "letra-editor";
const UI_ZOOM: &str = "zoom-interfaz";
const CALM: &str = "visuales-calmados";
const EXPORT_CODE: &str = "exportar-codigo";
/// Los tamaños de la interfaz que se ofrecen.
pub(crate) const UI_ZOOMS: [(f32, &str); 4] = [
    (0.9, "90 %"),
    (1.0, "100 %"),
    (1.15, "115 %"),
    (1.3, "130 %"),
];
/// La última versión de Studio que se abrió: si cambia, se enseñan las
/// novedades.
const VERSION_SEEN: &str = "version-vista";
/// Qué parte del ancho se lleva el editor al principio, y entre qué límites.
const DEFAULT_SPLIT: f32 = 0.48;
const SPLIT_RANGE: (f32, f32) = (0.3, 0.62);
/// La letra del código: la de siempre y lo que se puede agrandar o achicar.
const EDITOR_DEFAULT_SIZE: f32 = 14.0;
const EDITOR_SIZES: (f32, f32) = (10.0, 28.0);
/// Lo que tarda en irse un aviso de la barra de estado. Los errores se quedan.
const MESSAGE_TIME: Duration = Duration::from_secs(6);
/// Ancho del bloque de transporte, centrado en la barra superior.
const TRANSPORT_WIDTH: f32 = 330.0;
/// Los botones pequeños del transporte: parar y repetir.
const SMALL_BUTTON: f32 = 30.0;
/// Hueco entre ventanas, como en un escritorio en mosaico.
const GAP: f32 = 12.0;
const BAR_HEIGHT: f32 = 46.0;
/// Ancho de la ventana de datos, junto a las pistas.
const INFO_WIDTH: f32 = 230.0;
/// Alto de la ventana de secciones.
const TIMELINE_HEIGHT: f32 = 76.0;
/// Ancho de una notificación.
const TOAST_WIDTH: f32 = 360.0;

/// Lo que espera a la respuesta de «¿guardar los cambios?».
enum Pending {
    /// Cerrar la pestaña activa.
    CloseTab,
}

enum Dialog {
    Unsaved(Pending),
    NoFfmpeg,
}

struct Message {
    text: String,
    error: bool,
    at: Instant,
}

impl Message {
    fn visible(&self) -> bool {
        self.error || self.at.elapsed() < MESSAGE_TIME
    }
}

/// El botón que se pulsó en un diálogo.
enum Choice {
    Cancel,
    Save,
    Discard,
    InstallFfmpeg,
}

pub struct Studio {
    /// La pieza activa; las demás pestañas esperan en `tabs`.
    path: Option<PathBuf>,
    source: String,
    saved: String,
    scratch: Option<Scratch>,
    doc_id: u64,
    tabs: Vec<Doc>,
    /// Cuál de `tabs` es la activa.
    tab: usize,
    next_doc: u64,
    /// La pestaña a la que volver tras cerrar otra que tenía cambios.
    back_to: Option<u64>,
    /// Pistas silenciadas y la que suena sola, por nombre: así aguantan
    /// mientras se edita. Solo cambian lo que se oye.
    muted: Vec<String>,
    solo: Option<String>,
    /// Las pistas que faltan en el audio cargado.
    rendered_mute: Vec<usize>,
    /// La sección que se repite, por su índice.
    looping: Option<usize>,
    /// Si hay una versión nueva y cómo va su instalación.
    updates: Updates,
    update_open: bool,
    /// Las novedades de esta versión, para enseñarlas una vez tras actualizar.
    news: Option<String>,
    /// Empezar a sonar en cuanto compile: lo pide «probar» en una guía.
    autoplay: bool,
    guides: Vec<crate::guide::Guide>,
    /// El panel de las guías, si está abierto.
    learning: Option<Learning>,
    /// Las guías que se terminaron.
    seen: Vec<bool>,
    /// El diálogo de importar, si está abierto.
    importing: Option<importing::Importing>,
    /// El diálogo de traer un tema desde un enlace, si está abierto.
    linking: Option<linking::Linking>,

    /// Texto de la última compilación y sus errores.
    compiled: String,
    edited_at: f64,
    diagnostics: Vec<Diagnostic>,
    /// Lo que midió la lista de errores, para darle su sitio.
    diag_height: f32,
    generation: u64,
    rendering: Option<Receiver<Result<Loaded, String>>>,

    /// La pieza que suena ahora (puede ir por detrás del texto si hay errores).
    program: Option<Program>,
    /// El render que está sonando, para poder recargar las visuales sin
    /// volver a calcular el audio.
    audio: Option<Arc<[f32]>>,
    /// Cuánto suena cada pista del audio cargado, para los medidores.
    levels: Arc<cicada_audio::Levels>,
    /// El fader que se está moviendo: la pista, la línea donde se declara y
    /// su `gain` nuevo, que se ve al momento aunque la pieza aún no se haya
    /// vuelto a compilar.
    fader: Option<(String, usize, f32)>,
    /// Lo que debe seleccionar el editor en el próximo frame: un nombre de
    /// pista o un error, por su posición en el código.
    jump_to: Option<cicada_core::diag::Pos>,
    loaded_source: String,
    loaded_generation: u64,

    player: Option<Player>,
    sample_rate: u32,
    vis: Option<Visualizer>,
    preview: Option<TextureHandle>,
    state: Option<FrameState>,
    drawn: Option<(u64, f64)>,
    /// Lo que tarda de media un frame de la vista previa, en ms, y cuántos
    /// se han medido sonando.
    frame_cost: (f64, u32),
    /// El tamaño de la vista previa: el normal o el ligero.
    preview_size: [u32; 2],

    export: Option<Export>,
    /// Los últimos errores y el fallo que cerró Studio la última vez, si lo
    /// hubo: van en el informe.
    errors: Vec<String>,
    crash: Option<String>,
    /// Si los vídeos que se exportan llevan el código en pantalla.
    export_code: bool,
    message: Option<Message>,
    dialog: Option<Dialog>,
    /// Las versiones anteriores de la pieza, con su ventana abierta.
    history: Option<Vec<(crate::history::Version, String)>>,
    /// Cuándo se guardó la última copia mientras se edita.
    history_at: f64,
    allow_close: bool,
    /// Cuándo se escribió la sesión por última vez y qué decía.
    session_at: f64,
    session_text: String,
    title: String,
    screenshot: Option<Screenshot>,
    /// Índice en [`THEMES`].
    theme: usize,
    /// Qué parte del ancho se lleva el editor.
    split: f32,
    /// El tamaño de la letra del código, que se cambia con Ctrl + rueda.
    editor_size: f32,
    /// El código maquetado en el frame anterior y dónde: para saber qué hay
    /// bajo el ratón antes de dibujarlo otra vez.
    editor_galley: Option<(Arc<egui::Galley>, egui::Pos2)>,
    /// Si la biblioteca de sonidos está abierta.
    library_open: bool,
    /// La paleta de comandos, si está abierta.
    palette: Option<commands::Palette>,
    /// El tamaño de toda la interfaz (1 es el normal).
    pub(crate) ui_zoom: f32,
    /// Visuales sin destellos, sin cortes y con la cámara suave en la vista
    /// previa, para quien le molestan.
    calm: bool,
    /// Dónde quedó el cursor al escribir por última vez: el autocompletado
    /// solo sale ahí, no al mover el cursor ni tras Esc.
    typed_at: Option<usize>,
    /// La opción elegida del autocompletado.
    complete_pick: usize,
    /// Lo que se ha girado la rueda sin llegar a un paso entero: para ajustar
    /// números con Alt y la letra con Ctrl.
    wheel: f32,
    zoom: f32,
    /// Lo que ocupan las islas de la barra con sus palabras, y si ahora no
    /// caben y se quedan en iconos.
    bar_widths: [f32; 2],
    compact_bar: bool,
    /// La vista previa desenfocada que hace de fondo.
    wallpaper: Option<TextureHandle>,
}

impl Studio {
    pub fn new(
        storage: Option<&dyn eframe::Storage>,
        file: Option<PathBuf>,
        screenshot: Option<Screenshot>,
    ) -> Studio {
        let (player, message) = match Player::new() {
            Ok(p) => (Some(p), None),
            Err(e) => (None, Some(format!("Sin salida de audio: {e}"))),
        };
        let first = Doc {
            id: 1,
            path: None,
            source: NEW_FILE.into(),
            saved: NEW_FILE.into(),
            scratch: None,
        };
        let mut studio = Studio {
            path: None,
            source: NEW_FILE.into(),
            saved: NEW_FILE.into(),
            scratch: None,
            doc_id: 1,
            tabs: vec![first],
            tab: 0,
            next_doc: 1,
            back_to: None,
            muted: Vec::new(),
            solo: None,
            rendered_mute: Vec::new(),
            looping: None,
            updates: Updates::Idle,
            update_open: false,
            news: {
                // Quien ya usaba Studio tiene algo guardado; quien lo abre
                // por primera vez no necesita novedades.
                let before = storage.and_then(|s| {
                    s.get_string(VERSION_SEEN)
                        .or_else(|| s.get_string(TABS).map(|_| "anterior".to_string()))
                });
                let news = crate::update::news();
                (before.is_some_and(|v| v != crate::update::CURRENT) && !news.is_empty())
                    .then_some(news)
            },
            autoplay: false,
            guides: crate::GUIDES
                .iter()
                .map(|g| crate::guide::Guide::parse(g))
                .collect(),
            learning: None,
            importing: None,
            linking: None,
            seen: (0..crate::GUIDES.len())
                .map(|i| {
                    storage
                        .and_then(|s| s.get_string(SEEN))
                        .is_some_and(|seen| seen.split(',').any(|n| n == i.to_string()))
                })
                .collect(),
            compiled: String::new(),
            edited_at: f64::NEG_INFINITY,
            diagnostics: Vec::new(),
            diag_height: 0.0,
            generation: 0,
            rendering: None,
            program: None,
            audio: None,
            levels: Arc::default(),
            fader: None,
            jump_to: None,
            loaded_source: String::new(),
            loaded_generation: 0,
            sample_rate: player
                .as_ref()
                .map_or(jobs::EXPORT_SAMPLE_RATE, Player::sample_rate),
            player,
            vis: None,
            preview: None,
            state: None,
            drawn: None,
            frame_cost: (0.0, 0),
            preview_size: PREVIEW,
            export: None,
            errors: Vec::new(),
            crash: None,
            export_code: storage
                .and_then(|s| s.get_string(EXPORT_CODE))
                .is_none_or(|v| v != "no"),
            message: None,
            dialog: None,
            history: None,
            history_at: 0.0,
            allow_close: false,
            session_at: f64::NEG_INFINITY,
            session_text: String::new(),
            title: String::new(),
            screenshot,
            theme: storage
                .and_then(|s| s.get_string(THEME))
                .and_then(|name| THEMES.iter().position(|t| t.name == name))
                .unwrap_or(theme::DEFAULT),
            split: storage
                .and_then(|s| s.get_string(SPLIT))
                .and_then(|v| v.parse().ok())
                .unwrap_or(DEFAULT_SPLIT)
                .clamp(SPLIT_RANGE.0, SPLIT_RANGE.1),
            editor_size: storage
                .and_then(|s| s.get_string(EDITOR_SIZE))
                .and_then(|v| v.parse().ok())
                .unwrap_or(EDITOR_DEFAULT_SIZE)
                .clamp(EDITOR_SIZES.0, EDITOR_SIZES.1),
            palette: None,
            library_open: false,
            ui_zoom: storage
                .and_then(|s| s.get_string(UI_ZOOM))
                .and_then(|v| v.parse().ok())
                .unwrap_or(1.0f32)
                .clamp(0.75, 1.5),
            calm: storage
                .and_then(|s| s.get_string(CALM))
                .is_some_and(|v| v == "si"),
            editor_galley: None,
            typed_at: None,
            complete_pick: 0,
            wheel: 0.0,
            zoom: 0.0,
            bar_widths: [0.0; 2],
            compact_bar: false,
            wallpaper: None,
        };
        // Las capturas pueden pedir un tema: así se documentan todos.
        if studio.screenshot.is_some()
            && let Ok(name) = std::env::var("CICADA_STUDIO_TEMA")
            && let Some(i) = THEMES.iter().position(|t| t.name == name)
        {
            studio.theme = i;
        }
        // Vuelven las pestañas de la última vez, y al frente la pieza que se
        // pidió abrir, la última que estaba delante o, la primera vez, la
        // bienvenida.
        // Primero la sesión, con lo que no se había guardado; si no hay,
        // las pestañas que recordaba eframe.
        let restored = studio.screenshot.is_none() && studio.restore_session();
        if !restored {
            let tabs = storage.and_then(|s| s.get_string(TABS)).unwrap_or_default();
            for path in tabs.lines().map(PathBuf::from).filter(|p| p.is_file()) {
                studio.open_path(&path);
            }
        }
        let last = storage
            .and_then(|s| s.get_string(LAST_FILE))
            .map(PathBuf::from)
            .filter(|path| path.is_file() && !restored);
        if let Some(path) = file
            .or(last)
            .or_else(|| (!restored).then(crate::welcome).flatten())
        {
            studio.open_path(&path);
        }
        if let Some(message) = message {
            studio.error(message);
        }
        if studio.screenshot.is_none()
            && let Some(crash) = crate::report::last_crash()
        {
            studio.crash = Some(crash);
            studio.error(
                "Studio se cerró por un fallo la última vez. Tu sesión se recuperó; \
                 si quieres contarlo, «archivo → Copiar informe».",
            );
        }
        if studio.screenshot.is_some() {
            studio.capture_guide();
            // Para documentar la interfaz: la paleta con algo escrito y el
            // tema, solo en el modo de captura.
            if let Ok(query) = std::env::var("CICADA_STUDIO_PALETA") {
                studio.palette = Some(commands::Palette::with(query));
            }
            if let Some(i) = std::env::var("CICADA_STUDIO_TEMA")
                .ok()
                .and_then(|name| THEMES.iter().position(|t| t.name == name))
            {
                studio.theme = i;
            }
        } else {
            studio.check_updates(false);
        }
        studio
    }

    /// Para documentar las guías y el importador: `CICADA_STUDIO_GUIA="3:2"`
    /// abre el paso 2 de la guía 3 (`todas`, el catálogo),
    /// `CICADA_STUDIO_PROBAR=1` pulsa «probar» y `CICADA_STUDIO_IMPORTAR`
    /// abre el diálogo de importar con ese archivo.
    fn capture_guide(&mut self) {
        if let Ok(file) = std::env::var("CICADA_STUDIO_IMPORTAR") {
            self.start_import(vec![PathBuf::from(file)]);
        }
        let Ok(spec) = std::env::var("CICADA_STUDIO_GUIA") else {
            return;
        };
        let (guide, step) = spec.split_once(':').unwrap_or((&spec, "1"));
        let guide = guide.parse::<usize>().ok().and_then(|g| g.checked_sub(1));
        let step = step.parse::<usize>().unwrap_or(1).saturating_sub(1);
        self.learning = Some(Learning { guide, step });
        if let Some(g) = guide
            && std::env::var("CICADA_STUDIO_PROBAR").is_ok()
            && let Some(code) = self
                .guides
                .get(g)
                .and_then(|g| g.steps.get(step)?.code.clone())
        {
            let title = format!("prueba · {}", self.guides[g].title.to_lowercase());
            self.try_example(&code, title, learn::guide_folder());
        }
    }

    pub fn theme(&self) -> &'static Theme {
        &THEMES[self.theme]
    }

    fn info(&mut self, text: impl Into<String>) {
        self.message = Some(Message {
            text: text.into(),
            error: false,
            at: Instant::now(),
        });
    }

    fn error(&mut self, text: impl Into<String>) {
        let text = text.into();
        // Los últimos errores, para el informe.
        if self.errors.len() >= 20 {
            self.errors.remove(0);
        }
        self.errors.push(text.clone());
        self.message = Some(Message {
            text,
            error: true,
            at: Instant::now(),
        });
    }

    fn time(&self) -> f64 {
        self.player.as_ref().map_or(0.0, Player::position)
    }

    fn playing(&self) -> bool {
        self.player.as_ref().is_some_and(Player::is_playing)
    }

    // ── Compilación y recarga en caliente ────────────────────────────────

    fn compile(&mut self, ctx: &egui::Context) {
        self.compiled = self.source.clone();
        let base = self.base_dir();
        // Los `import` se leen de la carpeta de la pieza en cada compilación,
        // así que tocar la paleta y volver al editor basta para oír el cambio.
        let compiled = cicada_core::compile_with(&self.source, &mut |import| {
            let full = base.join(import);
            std::fs::read_to_string(&full).map_err(|e| format!("{}: {e}", full.display()))
        });
        match compiled {
            Ok(program) => {
                // Los samples que faltan se avisan aquí, junto a los errores
                // del lenguaje, en vez de reventar luego al renderizar.
                self.diagnostics = cicada_audio::check_samples(&program, &self.base_dir());
                if !self.diagnostics.is_empty() {
                    return;
                }
                self.generation += 1;
                // Si la pieza suena igual que la que ya está cargada, basta
                // con refrescar las visuales: renderizar de nuevo un minuto
                // de música por retocar un comentario se nota al escribir.
                let muted = self.mute_indices(&program);
                if let (Some(current), Some(audio)) = (&self.program, self.audio.clone())
                    && current.sounds_like(&program)
                    && muted == self.rendered_mute
                {
                    let source = self.source.clone();
                    self.apply(
                        ctx,
                        Loaded {
                            generation: self.generation,
                            program,
                            source,
                            audio,
                            levels: self.levels.clone(),
                        },
                    );
                    return;
                }
                self.rendering = Some(jobs::render_preview(
                    ctx,
                    self.generation,
                    program,
                    self.source.clone(),
                    self.sample_rate,
                    self.base_dir(),
                    muted.clone(),
                ));
                self.rendered_mute = muted;
            }
            Err(diags) => self.diagnostics = diags,
        }
    }

    /// Las pistas que no se oyen: las silenciadas o, si hay una sola, las
    /// demás.
    fn mute_indices(&self, program: &Program) -> Vec<usize> {
        let index = |name: &str| program.tracks.iter().position(|t| t.name == name);
        match self.solo.as_deref().and_then(index) {
            Some(solo) => (0..program.tracks.len()).filter(|&i| i != solo).collect(),
            None => self.muted.iter().filter_map(|n| index(n)).collect(),
        }
    }

    /// Ctrl+L: repite la sección que suena; si ya se repite una, deja de
    /// repetir.
    fn toggle_loop_here(&mut self) {
        if self.looping.is_some() {
            self.set_looping(None);
            self.info("Ya no se repite");
            return;
        }
        let Some(i) = self.state.as_ref().map(|s| s.section) else {
            return;
        };
        let name = self
            .program
            .as_ref()
            .and_then(|p| p.sections.get(i))
            .map(|s| s.name.clone());
        self.set_looping(Some(i));
        if let Some(name) = name {
            self.info(format!("Repitiendo {name} · Ctrl+L para seguir"));
        }
    }

    /// Repite la sección `section` mientras suena; `None` deja de repetir.
    /// Si la reproducción está fuera de ella, salta a su principio.
    fn set_looping(&mut self, section: Option<usize>) {
        self.looping = section;
        let range = self.refresh_loop();
        if let (Some((start, end)), Some(p)) = (range, &self.player) {
            let now = p.position();
            if now < start || now >= end {
                p.seek(start);
            }
        }
    }

    /// Pasa al reproductor el tramo de la sección que se repite, que se
    /// mueve si la pieza cambia. Devuelve ese tramo, en segundos.
    fn refresh_loop(&mut self) -> Option<(f64, f64)> {
        let range = self.looping.and_then(|i| {
            let program = self.program.as_ref()?;
            let s = program.sections.get(i)?;
            let spc = program.seconds_per_cycle();
            Some((s.start as f64 * spc, (s.start + s.length) as f64 * spc))
        });
        if range.is_none() {
            self.looping = None;
        }
        if let Some(p) = &self.player {
            p.set_loop(range);
        }
        range
    }

    /// Vuelve a renderizar con lo que se oye ahora.
    fn remix(&mut self) {
        self.compiled.clear();
        self.edited_at = f64::NEG_INFINITY;
    }

    fn poll_render(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.rendering else { return };
        let Ok(result) = rx.try_recv() else { return };
        self.rendering = None;
        match result {
            Ok(loaded) if loaded.generation == self.generation => self.apply(ctx, loaded),
            Ok(_) => {}
            Err(e) => self.error(e),
        }
    }

    fn apply(&mut self, ctx: &egui::Context, loaded: Loaded) {
        let reused = self
            .audio
            .as_ref()
            .is_some_and(|a| Arc::ptr_eq(a, &loaded.audio));
        if let Some(p) = &self.player
            && !reused
        {
            p.set_buffer(loaded.audio.clone());
        }
        self.audio = Some(loaded.audio.clone());
        self.levels = loaded.levels.clone();
        let name = self.name();
        match &mut self.vis {
            Some(vis) => {
                if let Err(e) = vis.load(
                    &loaded.program,
                    &loaded.source,
                    &name,
                    &loaded.audio,
                    self.sample_rate,
                ) {
                    self.error(format!("Vista previa: {e}"));
                }
            }
            None => {
                let options = self.preview_options();
                match Visualizer::new(
                    &loaded.program,
                    &loaded.source,
                    &name,
                    &loaded.audio,
                    self.sample_rate,
                    options,
                ) {
                    Ok(vis) => self.vis = Some(vis),
                    Err(e) => self.error(format!("Vista previa desactivada: {e}")),
                }
            }
        }
        self.program = Some(loaded.program);
        self.loaded_source = loaded.source;
        self.loaded_generation = loaded.generation;
        self.drawn = None;
        self.refresh_loop();
        if std::mem::take(&mut self.autoplay)
            && let Some(p) = &self.player
        {
            p.seek(0.0);
            p.play();
        }
        ctx.request_repaint();
    }

    fn preview_options(&self) -> Options {
        Options {
            width: self.preview_size[0],
            height: self.preview_size[1],
            fps: 60,
            code: false,
        }
    }

    fn update_preview(&mut self, ctx: &egui::Context) {
        let t = self.time();
        let playing = self.playing();
        let Some(vis) = &mut self.vis else { return };
        if self.drawn == Some((self.loaded_generation, t)) {
            return;
        }
        let started = Instant::now();
        let mut state = vis.state_at(t);
        if self.calm {
            calm_down(&mut state);
        }
        let (w, h) = (vis.options().width as usize, vis.options().height as usize);
        match vis.render_state(&state) {
            Ok(rgba) => {
                let image = egui::ColorImage::from_rgba_unmultiplied([w, h], rgba);
                match &mut self.preview {
                    Some(tex) => tex.set(image, TextureOptions::LINEAR),
                    None => {
                        self.preview =
                            Some(ctx.load_texture("preview", image, TextureOptions::LINEAR))
                    }
                }
                let blurred = widgets::blurred(rgba, w, h);
                match &mut self.wallpaper {
                    Some(tex) => tex.set(blurred, TextureOptions::LINEAR),
                    None => {
                        self.wallpaper =
                            Some(ctx.load_texture("wallpaper", blurred, TextureOptions::LINEAR))
                    }
                }
            }
            Err(e) => {
                self.error(e.to_string());
                self.vis = None;
            }
        }
        self.state = Some(state);
        self.drawn = Some((self.loaded_generation, t));
        if playing {
            self.measure_preview(started.elapsed().as_secs_f64() * 1000.0);
        }
    }

    /// Mide lo que tarda cada frame sonando; si de media no llega, pasa la
    /// vista previa a la ligera una vez. El vídeo exportado no cambia.
    fn measure_preview(&mut self, ms: f64) {
        // Los primeros frames compilan shaders y calientan cachés: no cuentan.
        const WARMUP: u32 = 30;
        const MEASURED: u32 = 150;
        let (avg, n) = self.frame_cost;
        let n = n + 1;
        let avg = if n <= WARMUP {
            ms
        } else {
            avg + (ms - avg) * 0.05
        };
        self.frame_cost = (avg, n);
        if n < WARMUP + MEASURED || avg < SLOW_FRAME_MS || self.preview_size == PREVIEW_LIGHT {
            return;
        }
        self.preview_size = PREVIEW_LIGHT;
        let (Some(program), Some(audio)) = (&self.program, &self.audio) else {
            return;
        };
        let name = self.name();
        match Visualizer::new(
            program,
            &self.loaded_source,
            &name,
            audio,
            self.sample_rate,
            self.preview_options(),
        ) {
            Ok(vis) => {
                self.vis = Some(vis);
                self.drawn = None;
                self.info("Vista previa en modo ligero para que todo vaya fluido. El vídeo exportado sale igual.");
            }
            Err(e) => self.error(format!("Vista previa: {e}")),
        }
    }

    // ── Transporte y exportación ─────────────────────────────────────────

    fn toggle_play(&mut self) {
        if let Some(p) = &self.player {
            if p.is_playing() { p.pause() } else { p.play() }
        }
    }

    /// Salta a `at`, en segundos. Salir de la sección que se repite es dejar
    /// de repetirla.
    fn seek(&mut self, at: f64) {
        let outside = self.program.as_ref().is_some_and(|program| {
            let spc = program.seconds_per_cycle();
            self.looping
                .and_then(|i| program.sections.get(i))
                .is_some_and(|s| {
                    at < s.start as f64 * spc || at >= (s.start + s.length) as f64 * spc
                })
        });
        if let Some(p) = &self.player {
            p.seek(at);
        }
        if outside {
            self.set_looping(None);
        }
    }

    fn stop(&mut self) {
        if let Some(p) = &self.player {
            p.pause();
            p.seek(0.0);
        }
    }

    fn export_wav(&mut self, ctx: &egui::Context) {
        let Some(program) = self.program.clone() else {
            return;
        };
        let stem = self.name().trim_end_matches(".cicada").to_string();
        let Some(out) = rfd::FileDialog::new()
            .add_filter("WAV", &["wav"])
            .set_directory(self.base_dir())
            .set_file_name(format!("{stem}.wav"))
            .save_file()
        else {
            return;
        };
        self.export = Some(jobs::export_wav(ctx, program, self.base_dir(), out));
    }

    /// Exporta el vídeo en un formato: `(ancho, alto)` y el sufijo del
    /// archivo (`ritual-vertical.mp4`).
    fn export_video(&mut self, ctx: &egui::Context, format: VideoFormat) {
        let Some(program) = self.program.clone() else {
            return;
        };
        let Some(ffmpeg) = jobs::find_ffmpeg() else {
            self.dialog = Some(Dialog::NoFfmpeg);
            return;
        };
        let name = self.name();
        let stem = name.trim_end_matches(".cicada").to_string();
        let Some(out) = rfd::FileDialog::new()
            .add_filter("Vídeo MP4", &["mp4"])
            .set_directory(self.base_dir())
            .set_file_name(format!("{stem}{}.mp4", format.suffix))
            .save_file()
        else {
            return;
        };
        let job = jobs::VideoJob {
            program,
            source: self.loaded_source.clone(),
            name,
            base_dir: self.base_dir(),
            out,
            ffmpeg,
            options: Options {
                width: format.size.0,
                height: format.size.1,
                fps: 60,
                code: self.export_code,
            },
        };
        self.export = Some(jobs::export_video(ctx, job));
    }

    fn poll_export(&mut self) {
        let Some(export) = &self.export else { return };
        let Ok(result) = export.result.try_recv() else {
            return;
        };
        self.export = None;
        match result {
            Ok(path) => self.info(format!("Exportado {}", path.display())),
            Err(e) => self.error(format!("La exportación falló: {e}")),
        }
    }
}

impl eframe::App for Studio {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);

        // Cerrar no pregunta: lo que no se ha guardado queda en la sesión y
        // vuelve al abrir. Así también puede cerrarlo el instalador.
        if ctx.input(|i| i.viewport().close_requested()) {
            self.keep_session(None);
        }
        if self.allow_close {
            self.keep_session(None);
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        self.keep_session(Some(now));
        self.keep_history(now);

        // La paleta, antes que nada: con ella abierta, sus teclas son suyas.
        self.command_palette(&ctx);
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::S)) {
            self.save_file();
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::N)) {
            self.new_file();
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::O)) {
            self.open_dialog();
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::W)) {
            self.close_tab(self.tab);
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Tab)) {
            self.activate((self.tab + 1) % self.tabs.len());
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F1)) {
            self.toggle_guides();
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F5)) {
            self.toggle_play();
        }
        // Repetir la sección que suena, o dejar de repetir, sin soltar el
        // teclado.
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::L)) {
            self.toggle_loop_here();
        }

        self.dropped(&ctx);
        if self.source != self.compiled && now - self.edited_at >= COMPILE_DELAY {
            self.compile(&ctx);
        }
        self.poll_render(&ctx);
        self.poll_updates(&ctx);
        self.poll_export();
        self.update_preview(&ctx);
        if let Some(shot) = &mut self.screenshot
            && shot.step(
                &ctx,
                self.player.as_ref(),
                self.program.is_some() || !self.diagnostics.is_empty(),
            )
        {
            self.screenshot = None;
        }

        let title = format!(
            "{}{} — CICADA Studio",
            self.name(),
            if self.dirty() { " ●" } else { "" }
        );
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }

        egui::CentralPanel::no_frame().show(ui, |ui| self.layout(ui, now));
        self.dialogs(&ctx);
        self.history_window(&ctx);
        self.library_window(&ctx);
        self.import_window(&ctx);
        self.link_window(&ctx);
        self.update_window(&ctx);
        self.news_window(&ctx);

        if self.playing() || self.export.is_some() || self.screenshot.is_some() {
            // Con `request_repaint()` a secas la ventana repinta tan rápido
            // como pueda, y cada repintado dibuja un frame en la GPU: en un
            // portátil eso es ventilador para nada.
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        } else if self.rendering.is_some() || self.source != self.compiled {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        } else if let Some(message) = self.message.as_ref().filter(|m| m.visible()) {
            // Para que el aviso se vaya aunque nadie mueva el ratón.
            ctx.request_repaint_after(MESSAGE_TIME.saturating_sub(message.at.elapsed()));
        }
    }

    /// Una captura no depende de dónde esté el ratón de verdad: o no hay
    /// ratón, o está quieto donde diga la captura.
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        if let Some(shot) = &mut self.screenshot {
            raw_input.events.retain(|e| {
                !matches!(
                    e,
                    egui::Event::PointerMoved(_)
                        | egui::Event::MouseMoved(_)
                        | egui::Event::PointerButton { .. }
                        | egui::Event::MouseWheel { .. }
                        | egui::Event::PointerGone
                )
            });
            if !shot.pointer_sent {
                shot.pointer_sent = true;
                raw_input.events.push(match shot.pointer {
                    Some(at) => egui::Event::PointerMoved(at),
                    None => egui::Event::PointerGone,
                });
            }
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.keep_session(None);
        if let Some(path) = &self.path {
            storage.set_string(LAST_FILE, path.display().to_string());
        }
        let tabs: Vec<String> = self
            .docs()
            .iter()
            .filter_map(|d| d.path.as_ref())
            .map(|p| p.display().to_string())
            .collect();
        storage.set_string(TABS, tabs.join("\n"));
        let seen: Vec<String> = (0..self.seen.len())
            .filter(|&i| self.seen[i])
            .map(|i| i.to_string())
            .collect();
        storage.set_string(SEEN, seen.join(","));
        storage.set_string(THEME, self.theme().name.to_string());
        storage.set_string(SPLIT, self.split.to_string());
        storage.set_string(EDITOR_SIZE, self.editor_size.to_string());
        storage.set_string(UI_ZOOM, self.ui_zoom.to_string());
        storage.set_string(CALM, if self.calm { "si" } else { "no" }.to_string());
        storage.set_string(
            EXPORT_CODE,
            if self.export_code { "si" } else { "no" }.to_string(),
        );
        storage.set_string(VERSION_SEEN, crate::update::CURRENT.to_string());
    }
}

fn clock(seconds: f64) -> String {
    let s = seconds.max(0.0);
    format!("{}:{:04.1}", (s / 60.0) as u64, s % 60.0)
}

/// Los visuales calmados: sin destellos ni cortes, y los golpes de cámara y
/// las chispas a un tercio. Lo demás (escenas, color, figuras) sigue igual.
fn calm_down(state: &mut FrameState) {
    state.flash = 0.0;
    state.glitch = 0.0;
    state.zoom *= 0.3;
    state.sparks *= 0.3;
}
