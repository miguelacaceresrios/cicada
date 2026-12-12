//! CICADA Studio: editor con resaltado, visuales en vivo, reproducción con
//! recarga en caliente y exportación a WAV y MP4.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod editing;
mod editor;
mod gain;
mod guide;
mod history;
mod import;
mod jobs;
mod link;
mod report;
mod screenshot;
mod sounds;
mod templates;
mod theme;
mod update;
mod widgets;

use std::path::PathBuf;

use eframe::egui;

/// Lo que se abre la primera vez: una canción entera, para que lo primero que
/// se oiga sea música.
const WELCOME: (&str, &str) = (
    "ejemplos/hakken.cicada",
    include_str!("../../../examples/hakken.cicada"),
);

/// Las guías, en orden. Studio las enseña paso a paso; ver [`guide`].
pub const GUIDES: [&str; 9] = [
    include_str!("../../../docs/guias/01-primeros-pasos.md"),
    include_str!("../../../docs/guias/02-notas-y-sonidos.md"),
    include_str!("../../../docs/guias/03-secciones.md"),
    include_str!("../../../docs/guias/04-efectos.md"),
    include_str!("../../../docs/guias/05-azar.md"),
    include_str!("../../../docs/guias/06-visuales.md"),
    include_str!("../../../docs/guias/07-cadenas.md"),
    include_str!("../../../docs/guias/08-samples.md"),
    include_str!("../../../docs/guias/09-sonido.md"),
];

/// Los audios que usan las guías: van con ellas a `Documentos\CICADA\guias`.
pub const GUIDE_SOUNDS: [(&str, &[u8]); 1] = [(
    "guias/sonidos/melodia.wav",
    include_bytes!("../../../docs/guias/sonidos/melodia.wav"),
)];

static ICON: &[u8] = include_bytes!("../assets/icon.png");

/// `Documentos\CICADA`, donde viven las piezas del usuario. Con OneDrive no
/// está en `%USERPROFILE%\Documents`, así que se pregunta al sistema.
pub fn documents_dir() -> Option<PathBuf> {
    Some(dirs::document_dir()?.join("CICADA"))
}

/// `name` dentro de `Documentos\CICADA`. Si falta, se crea con `contents`:
/// así la bienvenida y las guías están aunque nadie haya pasado por el
/// instalador.
pub fn document(name: &str, contents: impl AsRef<[u8]>) -> Option<PathBuf> {
    let path = documents_dir()?.join(name);
    if !path.exists() {
        std::fs::create_dir_all(path.parent()?).ok()?;
        std::fs::write(&path, contents).ok()?;
    }
    Some(path)
}

pub fn welcome() -> Option<PathBuf> {
    document(WELCOME.0, WELCOME.1)
}

fn decode_icon() -> (Vec<u8>, u32, u32) {
    let mut reader = png::Decoder::new(std::io::Cursor::new(ICON))
        .read_info()
        .expect("icono PNG válido");
    let mut rgba = vec![0; reader.output_buffer_size().expect("tamaño del icono")];
    let info = reader.next_frame(&mut rgba).expect("icono PNG válido");
    rgba.truncate(info.buffer_size());
    (rgba, info.width, info.height)
}

pub fn icon_image() -> egui::ColorImage {
    let (rgba, w, h) = decode_icon();
    egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba)
}

/// Si Studio se cerró minimizado, Windows le dio una ventana de 0×0 en
/// (-32000, -32000) y eframe la recordó tal cual: al volver a abrir, la
/// ventana sale diminuta y fuera de sitio. Se olvida esa ventana y Studio
/// abre a su tamaño normal.
fn forget_broken_window(state: &std::path::Path) {
    let Ok(text) = std::fs::read_to_string(state) else {
        return;
    };
    let kept: Vec<&str> = text
        .lines()
        .filter(|line| !line.trim_start().starts_with("\"window\":") || window_ok(line))
        .collect();
    if kept.len() != text.lines().count() {
        let _ = std::fs::write(state, kept.join("\n"));
    }
}

/// Una ventana guardada que se puede usar: con tamaño, y no en la posición
/// en la que Windows aparca las minimizadas.
fn window_ok(saved: &str) -> bool {
    let number = |key: &str, axis: &str| -> Option<f32> {
        let rest = &saved[saved.find(key)? + key.len()..];
        let rest = &rest[rest.find(axis)? + axis.len()..];
        let end = rest.find([',', ')']).unwrap_or(rest.len());
        rest[..end].trim().parse().ok()
    };
    let size = |axis| number("inner_size_points:Some((", axis).unwrap_or(f32::MAX);
    let pos = |axis| number("outer_position_pixels:Some((", axis).unwrap_or(0.0);
    size("x:") >= 400.0 && size("y:") >= 300.0 && pos("x:") > -10000.0 && pos("y:") > -10000.0
}

fn main() -> eframe::Result {
    // Absoluta, porque Studio la recuerda para la próxima vez.
    let file = std::env::args_os()
        .nth(1)
        .map(|arg| std::path::absolute(&arg).unwrap_or(arg.into()));
    let (rgba, width, height) = decode_icon();
    let viewport = egui::ViewportBuilder::default()
        .with_title("CICADA Studio")
        .with_app_id("cicada-studio")
        .with_inner_size([1440.0, 880.0])
        .with_min_inner_size([980.0, 620.0])
        .with_icon(egui::IconData {
            rgba,
            width,
            height,
        });
    let screenshot = screenshot::Screenshot::from_env();
    if screenshot.is_none() {
        report::install_panic_hook();
    }
    // Lo que Studio recuerda (la última pieza, la ventana, el ancho del
    // editor) va donde el desinstalador lo encuentra. Las capturas arrancan
    // siempre desde cero, como la primera vez, sin tocarlo.
    let state = match screenshot {
        Some(_) => {
            let file = std::env::temp_dir().join("cicada-studio-captura.ron");
            let _ = std::fs::remove_file(&file);
            Some(file)
        }
        None => dirs::data_local_dir().map(|dir| dir.join("CICADA").join("studio.ron")),
    };
    if screenshot.is_none()
        && let Some(state) = &state
    {
        forget_broken_window(state);
    }
    let options = eframe::NativeOptions {
        viewport,
        persist_window: screenshot.is_none(),
        persistence_path: state,
        ..Default::default()
    };
    eframe::run_native(
        "CICADA Studio",
        options,
        Box::new(move |cc| {
            theme::install_fonts(&cc.egui_ctx);
            let studio = app::Studio::new(cc.storage, file, screenshot);
            theme::apply(&cc.egui_ctx, studio.theme());
            cc.egui_ctx.set_zoom_factor(studio.ui_zoom);
            Ok(Box::new(studio))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::window_ok;

    #[test]
    fn a_minimized_window_is_forgotten() {
        let minimized = r#"    "window": "(inner_position_pixels:Some((x:-32000.0,y:-32000.0)),outer_position_pixels:Some((x:-32000.0,y:-32000.0)),fullscreen:false,maximized:false,inner_size_points:Some((x:0.0,y:0.0)))","#;
        let normal = r#"    "window": "(inner_position_pixels:Some((x:120.0,y:80.0)),outer_position_pixels:Some((x:112.0,y:49.0)),fullscreen:false,maximized:false,inner_size_points:Some((x:1440.0,y:880.0)))","#;
        assert!(!window_ok(minimized));
        assert!(window_ok(normal));
    }
}
