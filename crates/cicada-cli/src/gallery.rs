//! `cicada gallery`: todos los fondos y formas sobre una misma pieza, en una
//! sola imagen. Para elegir qué escribir en `ver` y para revisar de un vistazo
//! cualquier cambio en el shader.

use std::path::Path;

use anyhow::{Result, anyhow};
use cicada_core::Program;
use cicada_core::visual::{Scene, Shape};
use cicada_visual::{Options, Visualizer};

const SAMPLE_RATE: u32 = 44_100;
const CELL: (u32, u32) = (480, 270);
const COLUMNS: usize = 4;

/// La hoja en RGBA, con su ancho y su alto.
pub fn render(path: &Path, source: &str, program: &Program) -> Result<(Vec<u8>, u32, u32)> {
    let base = path.parent().unwrap_or(Path::new("."));
    // Las visuales no cambian el sonido: un solo render de audio vale para
    // todas las variantes.
    let audio = cicada_audio::render(program, SAMPLE_RATE, base)?;
    let options = Options {
        width: CELL.0,
        height: CELL.1,
        fps: 60,
        code: false,
    };
    let mut vis = Visualizer::new(program, source, "galeria", &audio, SAMPLE_RATE, options)?;
    let at = loudest_moment(program);
    let tracks: Vec<&str> = program.tracks.iter().map(|t| t.name.as_str()).collect();

    // Cada fondo solo, con las pistas sin dibujar, para verlo entero.
    let silent: Vec<String> = tracks.iter().map(|t| format!("ver {t} nada")).collect();
    let mut variants: Vec<(String, String)> = Scene::WORDS
        .iter()
        .map(|scene| {
            let lines = format!("ver {scene}\n{}", silent.join("\n"));
            (format!("fondo · {scene}"), lines)
        })
        .collect();
    // Cada forma en todas las pistas a la vez, sobre el fondo de la pieza.
    for shape in Shape::WORDS {
        let lines: Vec<String> = tracks.iter().map(|t| format!("ver {t} {shape}")).collect();
        variants.push((format!("forma · {shape}"), lines.join("\n")));
    }
    if let Some(first) = tracks.first() {
        variants.push((
            "forma · texto".into(),
            format!("ver {first} texto \"CICADA\""),
        ));
    }

    let mut cells = Vec::with_capacity(variants.len());
    for (label, extra) in variants {
        let src = format!("{source}\n{extra}\n");
        let variant = crate::project::compile_beside(path, &src)
            .map_err(|e| anyhow!("la variante `{label}` no compila: {e}"))?;
        vis.load(&variant, &src, "galeria", &audio, SAMPLE_RATE)?;
        cells.push((label, vis.render_at(at)?.to_vec()));
    }
    Ok(cicada_visual::contact_sheet(&cells, CELL, COLUMNS))
}

/// Un tercio dentro de la primera sección con más energía: donde suena casi
/// todo y el fondo ya terminó de fundirse.
fn loudest_moment(program: &Program) -> f64 {
    let section = program
        .sections
        .iter()
        .reduce(|best, s| if s.energy > best.energy { s } else { best })
        .expect("toda pieza tiene al menos una sección");
    (section.start as f64 + section.length as f64 / 3.0) * program.seconds_per_cycle()
}
