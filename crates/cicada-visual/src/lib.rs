//! Motor visual de CICADA: la IR convertida en frames.
//!
//! ```text
//! Program ─► Timeline ─► FrameState(t) ─► GPU (shader) ─► overlay (código, HUD) ─► RGBA
//! ```
//!
//! Cada frame se calcula a partir de su instante `t = frame / fps`, así que la
//! sincronía con el audio es exacta y el vídeo es reproducible.

mod chain;
mod gpu;
pub mod look;
mod overlay;
pub mod palette;
mod sheet;
pub mod timeline;
mod video;

use std::fmt;

use cicada_core::Program;

pub use sheet::contact_sheet;
pub use timeline::{FrameState, Timeline};
pub use video::{Encoding, encode};

#[derive(Debug)]
pub struct VisualError(pub String);

impl fmt::Display for VisualError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for VisualError {}

#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    /// Mostrar el código con los pasos activos iluminados.
    pub code: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            width: 1920,
            height: 1080,
            fps: 60,
            code: true,
        }
    }
}

pub struct Visualizer {
    timeline: Timeline,
    gpu: gpu::Gpu,
    overlay: overlay::Overlay,
    options: Options,
    frame: Vec<u8>,
    /// El instante del último frame pintado. Si el siguiente no lo sigue, el
    /// eco se calienta antes de pintarlo.
    last: Option<f64>,
}

/// Lo que se calienta el eco antes de un salto: con `eco 0.9`, lo que queda
/// del frame de un segundo antes es 0,9^60, nada a la vista.
const ECHO_WARMUP: f64 = 1.0;

impl Visualizer {
    /// `audio` es el render estéreo intercalado de la pieza: fija la duración
    /// del vídeo y aporta el nivel real de la mezcla.
    pub fn new(
        program: &Program,
        source: &str,
        name: &str,
        audio: &[f32],
        sample_rate: u32,
        options: Options,
    ) -> Result<Visualizer, VisualError> {
        if !options.width.is_multiple_of(2) || !options.height.is_multiple_of(2) {
            return Err(VisualError(
                "el ancho y el alto del vídeo deben ser pares".into(),
            ));
        }
        let timeline = Timeline::new(program, audio, sample_rate)?;
        let gpu = gpu::Gpu::new(
            options.width,
            options.height,
            options.fps,
            timeline.shader(),
        )?;
        Ok(Visualizer {
            timeline,
            gpu,
            overlay: overlay::Overlay::new(
                program,
                source,
                name,
                (options.width, options.height),
                options.code,
            ),
            options,
            frame: Vec::new(),
            last: None,
        })
    }

    pub fn options(&self) -> Options {
        self.options
    }

    pub fn adapter_name(&self) -> &str {
        &self.gpu.adapter_name
    }

    pub fn frame_count(&self) -> usize {
        (self.timeline.duration * self.options.fps as f64).ceil() as usize
    }

    /// Cambia de pieza sin volver a abrir la GPU (recarga en caliente). El
    /// shader solo se rehace si cambian las cadenas de `visual`.
    pub fn load(
        &mut self,
        program: &Program,
        source: &str,
        name: &str,
        audio: &[f32],
        sample_rate: u32,
    ) -> Result<(), VisualError> {
        let timeline = Timeline::new(program, audio, sample_rate)?;
        if timeline.shader() != self.timeline.shader() {
            self.gpu.set_shader(timeline.shader())?;
        }
        self.timeline = timeline;
        self.last = None;
        self.overlay = overlay::Overlay::new(
            program,
            source,
            name,
            (self.options.width, self.options.height),
            self.options.code,
        );
        Ok(())
    }

    /// Qué está pasando en el instante `t`: impulsos, escena, pasos activos.
    pub fn state_at(&self, t: f64) -> FrameState {
        self.timeline.state_at(t)
    }

    /// El frame de un estado ya calculado, como RGBA.
    pub fn render_state(&mut self, state: &FrameState) -> Result<&[u8], VisualError> {
        // El eco depende del frame anterior. Al exportar los frames van
        // seguidos; tras un salto se pintan sin mirar el último segundo, para
        // que se vea lo mismo que en el vídeo.
        let step = 1.0 / self.options.fps as f64;
        let jumped = self
            .last
            .is_none_or(|last| state.time < last || state.time - last > 0.25);
        if state.echo[0] > 0.0 && jumped {
            let frames = (ECHO_WARMUP / step) as usize;
            for k in (1..=frames).rev() {
                let t = state.time - k as f64 * step;
                if t >= 0.0 {
                    self.gpu.render(&self.timeline.state_at(t), None)?;
                }
            }
        }
        self.last = Some(state.time);
        self.gpu.render(state, Some(&mut self.frame))?;
        self.overlay
            .draw(&mut self.frame, state, self.timeline.duration);
        Ok(&self.frame)
    }

    /// El frame del instante `t` (en segundos), como RGBA.
    pub fn render_at(&mut self, t: f64) -> Result<&[u8], VisualError> {
        let state = self.timeline.state_at(t);
        self.render_state(&state)
    }
}
