//! Render sin ventana con wgpu: tres pasadas a pantalla completa (ver el
//! comentario de pasadas en `shader.wgsl`) cuyo resultado se copia a memoria
//! para mandarlo a FFmpeg o a un PNG.
//!
//! El shader no es fijo: lleva una función por cada cadena de `visual` de la
//! pieza, así que se reconstruye con cada pieza nueva.

use bytemuck::{Pod, Zeroable};
use cicada_core::visual::Scene;

use crate::VisualError;
use crate::look::Stage;
use crate::timeline::{FigureKind, FrameState};

/// Cuántas figuras de pista dibuja el shader a la vez. Debe coincidir con el
/// tamaño de `figures` en `shader.wgsl`.
const MAX_FIGURES: usize = 8;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    frame: [f32; 4],
    pulses: [f32; 4],
    scene: [f32; 4],
    extra: [f32; 4],
    /// Color del fondo actual y del anterior.
    tint: [f32; 4],
    prev_tint: [f32; 4],
    /// Zoom, cortes, chispas y número de figuras.
    fx: [f32; 4],
    spark: [f32; 4],
    /// Caleidoscopio encendido, su pulso, su nota, y cuánto se derrite.
    trip: [f32; 4],
    /// Eco: cuánto dura, cuánto se acerca y cuánto gira, por este frame.
    echo: [f32; 4],
    /// La cámara de la frase: giro, escala, espejo y giro del tono.
    camera: [f32; 4],
    /// El segundo color de la sección, el que contrasta con el fondo.
    accent: [f32; 4],
    /// Dos filas por figura: (forma, pulso, segundos desde el golpe, nota)
    /// y su color.
    figures: [[f32; 4]; MAX_FIGURES * 2],
    /// Las casillas de las cadenas de `visual`.
    params: [[f32; 4]; crate::chain::MAX_SLOTS / 4],
}

/// Debe coincidir con las constantes de escena de `shader.wgsl`. Las cadenas
/// van de 100 en adelante.
fn scene_id(stage: &Stage) -> f32 {
    if let Some(chain) = stage.chain {
        return 100.0 + chain as f32;
    }
    match stage.scene {
        Scene::Tunel => 0.0,
        Scene::Rejilla => 1.0,
        Scene::Rayos => 2.0,
        Scene::Niebla => 3.0,
        Scene::Nada => 4.0,
        Scene::Fractal => 5.0,
        Scene::Hiperespacio => 6.0,
        Scene::Flor => 7.0,
        Scene::Portal => 8.0,
        Scene::Aceite => 9.0,
        Scene::Cubos => 10.0,
        Scene::Hipnosis => 11.0,
    }
}

/// Debe coincidir con las constantes de figura de `shader.wgsl`.
fn figure_id(kind: FigureKind) -> f32 {
    match kind {
        FigureKind::Onda => 0.0,
        FigureKind::Anillo => 1.0,
        FigureKind::Espiral => 2.0,
        FigureKind::Plasma => 3.0,
        FigureKind::Mandala => 4.0,
    }
}

fn rgba([r, g, b]: [f32; 3]) -> [f32; 4] {
    [r, g, b, 0.0]
}

/// La escena guarda brillos por encima de 1: el resplandor los necesita, y
/// el tono final los comprime.
const HDR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const OUT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// Una pasada a pantalla completa: su programa, lo que lee y dónde escribe.
struct Pass {
    pipeline: wgpu::RenderPipeline,
    bind_group: wgpu::BindGroup,
    target: wgpu::TextureView,
}

/// Las texturas entre pasadas. Hay dos escenas que se turnan: la de este
/// frame y la del anterior, que el eco lee.
struct Targets {
    scenes: [wgpu::TextureView; 2],
    bright: wgpu::TextureView,
    frame: wgpu::TextureView,
}

pub struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    uniforms: wgpu::Buffer,
    sampler: wgpu::Sampler,
    targets: Targets,
    /// Escena, brillo y final, una vez por cada escena que se escribe.
    passes: [[Pass; 3]; 2],
    /// Cuál de las dos escenas se escribe en el próximo frame.
    turn: usize,
    target: wgpu::Texture,
    readback: wgpu::Buffer,
    width: u32,
    height: u32,
    fps: u32,
    padded_row: u32,
    pub adapter_name: String,
}

/// Lo que puede leer una pasada. Cada una pide solo lo que usa.
#[derive(Clone, Copy)]
enum Input {
    Uniforms,
    Scene,
    Bright,
    Sampler,
    /// La escena del frame anterior, para el eco.
    Prev,
}

impl Input {
    fn binding(self) -> u32 {
        match self {
            Input::Uniforms => 0,
            Input::Scene => 1,
            Input::Bright => 2,
            Input::Sampler => 3,
            Input::Prev => 4,
        }
    }

    fn layout_entry(self) -> wgpu::BindGroupLayoutEntry {
        let ty = match self {
            Input::Uniforms => wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            Input::Scene | Input::Bright | Input::Prev => wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            Input::Sampler => wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
        };
        wgpu::BindGroupLayoutEntry {
            binding: self.binding(),
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        }
    }
}

fn texture(
    device: &wgpu::Device,
    label: &str,
    size: (u32, u32),
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size.0,
            height: size.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}

impl Gpu {
    /// `shader` es el WGSL de la pieza, con sus cadenas (ver `chain.rs`).
    pub fn new(width: u32, height: u32, fps: u32, shader: &str) -> Result<Gpu, VisualError> {
        pollster::block_on(Self::init(width, height, fps, shader))
    }

    async fn init(width: u32, height: u32, fps: u32, shader: &str) -> Result<Gpu, VisualError> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                ..Default::default()
            })
            .await
            .map_err(|e| VisualError(format!("no se encontró una GPU compatible: {e}")))?;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .map_err(|e| VisualError(format!("no se pudo abrir la GPU: {e}")))?;

        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("uniforms"),
            size: size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let readable =
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
        let view = |t: wgpu::Texture| t.create_view(&Default::default());
        let target = texture(
            &device,
            "frame",
            (width, height),
            OUT,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        );
        let targets = Targets {
            scenes: [
                view(texture(&device, "escena", (width, height), HDR, readable)),
                view(texture(
                    &device,
                    "escena anterior",
                    (width, height),
                    HDR,
                    readable,
                )),
            ],
            bright: view(texture(
                &device,
                "brillo",
                ((width / 4).max(1), (height / 4).max(1)),
                HDR,
                readable,
            )),
            frame: target.create_view(&Default::default()),
        };
        let passes = build_passes(&device, shader, &uniforms, &sampler, &targets)?;

        // Las filas copiadas a un buffer deben ir alineadas a 256 bytes.
        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let padded_row = (width * 4).div_ceil(align) * align;
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("readback"),
            size: (padded_row * height) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        Ok(Gpu {
            adapter_name: adapter.get_info().name,
            device,
            queue,
            uniforms,
            sampler,
            targets,
            passes,
            turn: 0,
            target,
            readback,
            width,
            height,
            fps,
            padded_row,
        })
    }

    /// Cambia de shader: otra pieza, otras cadenas.
    pub fn set_shader(&mut self, shader: &str) -> Result<(), VisualError> {
        self.passes = build_passes(
            &self.device,
            shader,
            &self.uniforms,
            &self.sampler,
            &self.targets,
        )?;
        Ok(())
    }

    /// Renderiza un frame. Con `out`, lo escribe ahí como RGBA sin relleno;
    /// sin él, solo avanza el eco (para calentarlo antes de un salto).
    pub fn render(&mut self, s: &FrameState, out: Option<&mut Vec<u8>>) -> Result<(), VisualError> {
        let shown = s.figures.len().min(MAX_FIGURES);
        let mut figures = [[0.0; 4]; MAX_FIGURES * 2];
        for (slot, f) in figures.as_chunks_mut::<2>().0.iter_mut().zip(&s.figures) {
            slot[0] = [figure_id(f.kind), f.pulse, f.since, f.note];
            slot[1] = rgba(f.color);
        }
        let mut params = [[0.0; 4]; crate::chain::MAX_SLOTS / 4];
        for (i, value) in s.params.iter().enumerate() {
            params[i / 4][i % 4] = *value;
        }
        // El eco se escribe por frame a 60 fps; a otra velocidad, se ajusta
        // para que la estela dure lo mismo en segundos.
        let per_frame = 60.0 / self.fps as f32;
        let [amount, zoom, turn] = s.echo;
        let echo = [
            amount.clamp(0.0, 1.0).powf(per_frame),
            (1.0 + zoom).powf(per_frame) - 1.0,
            turn * std::f32::consts::TAU * per_frame,
            0.0,
        ];
        let uniforms = Uniforms {
            frame: [
                self.width as f32,
                self.height as f32,
                s.time as f32,
                s.cycle as f32,
            ],
            pulses: [s.kick, s.snare, s.hat, s.melodic],
            scene: [
                scene_id(&s.stage),
                scene_id(&s.prev_stage),
                s.transition,
                s.energy,
            ],
            extra: [s.flash, s.level, s.note, s.progress],
            tint: rgba(s.stage.color),
            prev_tint: rgba(s.prev_stage.color),
            fx: [s.zoom, s.glitch, s.sparks, shown as f32],
            spark: rgba(s.spark_color),
            trip: match s.kaleido {
                Some((pulse, note)) => [1.0, pulse, note, s.melt],
                None => [0.0, 0.0, 0.0, s.melt],
            },
            echo,
            camera: s.camera,
            accent: rgba(s.stage.accent),
            figures,
            params,
        };
        self.queue
            .write_buffer(&self.uniforms, 0, bytemuck::bytes_of(&uniforms));

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        for pass in &self.passes[self.turn] {
            let mut render = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &pass.target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            render.set_pipeline(&pass.pipeline);
            render.set_bind_group(0, &pass.bind_group, &[]);
            render.draw(0..3, 0..1);
        }
        self.turn = 1 - self.turn;
        let Some(out) = out else {
            self.queue.submit([encoder.finish()]);
            return Ok(());
        };
        encoder.copy_texture_to_buffer(
            self.target.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &self.readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(self.padded_row),
                    rows_per_image: Some(self.height),
                },
            },
            wgpu::Extent3d {
                width: self.width,
                height: self.height,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit([encoder.finish()]);

        let slice = self.readback.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|e| VisualError(format!("la GPU no respondió: {e}")))?;

        let row = (self.width * 4) as usize;
        out.clear();
        {
            let data = slice
                .get_mapped_range()
                .map_err(|e| VisualError(format!("no se pudo leer el frame de la GPU: {e}")))?;
            for line in data.chunks(self.padded_row as usize) {
                out.extend_from_slice(&line[..row]);
            }
        }
        self.readback.unmap();
        Ok(())
    }
}

/// Las tres pasadas para cada turno: el turno `n` escribe la escena `n` y
/// lee la otra como frame anterior.
fn build_passes(
    device: &wgpu::Device,
    source: &str,
    uniforms: &wgpu::Buffer,
    sampler: &wgpu::Sampler,
    targets: &Targets,
) -> Result<[[Pass; 3]; 2], VisualError> {
    // Un shader mal generado no debe tumbar el programa: se avisa como error.
    let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("cicada"),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    });
    if let Some(e) = pollster::block_on(scope.pop()) {
        return Err(VisualError(format!(
            "el shader de las visuales no compila: {e}"
        )));
    }

    let pass = |entry: &str, inputs: &[Input], format, scene: usize, target: &wgpu::TextureView| {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some(entry),
            entries: &inputs.iter().map(|i| i.layout_entry()).collect::<Vec<_>>(),
        });
        let entries: Vec<wgpu::BindGroupEntry> = inputs
            .iter()
            .map(|&input| wgpu::BindGroupEntry {
                binding: input.binding(),
                resource: match input {
                    Input::Uniforms => uniforms.as_entire_binding(),
                    Input::Scene => wgpu::BindingResource::TextureView(&targets.scenes[scene]),
                    Input::Prev => wgpu::BindingResource::TextureView(&targets.scenes[1 - scene]),
                    Input::Bright => wgpu::BindingResource::TextureView(&targets.bright),
                    Input::Sampler => wgpu::BindingResource::Sampler(sampler),
                },
            })
            .collect();
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(entry),
            layout: &layout,
            entries: &entries,
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(entry),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(entry),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some(entry),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        Pass {
            pipeline,
            bind_group,
            target: target.clone(),
        }
    };
    let turn = |n: usize| {
        [
            pass(
                "fs_scene",
                &[Input::Uniforms, Input::Prev, Input::Sampler],
                HDR,
                n,
                &targets.scenes[n],
            ),
            pass(
                "fs_bright",
                &[Input::Scene, Input::Sampler],
                HDR,
                n,
                &targets.bright,
            ),
            pass(
                "fs_post",
                &[Input::Uniforms, Input::Scene, Input::Bright, Input::Sampler],
                OUT,
                n,
                &targets.frame,
            ),
        ]
    };
    Ok([turn(0), turn(1)])
}
