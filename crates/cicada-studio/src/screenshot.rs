//! Captura automática de la ventana, para documentar y verificar la interfaz
//! sin intervención: `CICADA_STUDIO_SCREENSHOT="captura.png@47"` abre la app,
//! salta al segundo 47, guarda la captura y cierra.
//!
//! El ratón de verdad no cuenta, para que la captura no dependa de dónde
//! esté. `CICADA_STUDIO_RATON="620,410"` lo pone quieto en ese punto: así se
//! documentan también las ayudas que salen al pasar por encima.

use std::path::PathBuf;

use cicada_audio::player::Player;
use eframe::egui;

pub struct Screenshot {
    path: PathBuf,
    at: f64,
    frames: u32,
    /// Dónde está el ratón durante la captura, si está en algún sitio.
    pub pointer: Option<egui::Pos2>,
    /// Si egui ya lo sabe. Se le dice una vez: moverlo en cada frame, aunque
    /// sea al mismo sitio, no dejaría salir nunca las ayudas emergentes.
    pub pointer_sent: bool,
}

impl Screenshot {
    pub fn from_env() -> Option<Screenshot> {
        let spec = std::env::var("CICADA_STUDIO_SCREENSHOT").ok()?;
        let (path, at) = spec.rsplit_once('@').unwrap_or((&spec, "0"));
        let pointer = std::env::var("CICADA_STUDIO_RATON").ok().and_then(|xy| {
            let (x, y) = xy.split_once(',')?;
            Some(egui::pos2(x.trim().parse().ok()?, y.trim().parse().ok()?))
        });
        Some(Screenshot {
            path: path.into(),
            at: at.parse().unwrap_or(0.0),
            frames: 0,
            pointer,
            pointer_sent: false,
        })
    }

    /// Avanza un frame; devuelve `true` cuando la captura está guardada.
    pub fn step(&mut self, ctx: &egui::Context, player: Option<&Player>, ready: bool) -> bool {
        if !ready {
            return false;
        }
        if self.frames == 0
            && let Some(p) = player
        {
            p.seek(self.at);
        }
        self.frames += 1;
        // Con el ratón puesto, se espera a que salga la ayuda emergente.
        let wait = if self.pointer.is_some() { 80 } else { 20 };
        if self.frames == wait {
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
        }
        let image = ctx.input(|i| {
            i.raw.events.iter().find_map(|e| match e {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        let Some(image) = image else { return false };
        let rgba: Vec<u8> = image
            .pixels
            .iter()
            .flat_map(|c| c.to_srgba_unmultiplied())
            .collect();
        if let Err(e) = save_png(
            &self.path,
            &rgba,
            image.size[0] as u32,
            image.size[1] as u32,
        ) {
            eprintln!("no se pudo guardar la captura: {e}");
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        true
    }
}

fn save_png(
    path: &PathBuf,
    rgba: &[u8],
    width: u32,
    height: u32,
) -> Result<(), Box<dyn std::error::Error>> {
    let file = std::io::BufWriter::new(std::fs::File::create(path)?);
    let mut encoder = png::Encoder::new(file, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(rgba)?;
    Ok(())
}
