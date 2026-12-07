//! Las cadenas de `visual` convertidas en WGSL, como hace Hydra con GLSL.
//!
//! Cada cadena es una función `chain_N(p) -> color`: primero mueve las
//! coordenadas (de la última transformación a la primera, porque cada una
//! actúa sobre lo que dibuja todo lo anterior), después dibuja la fuente y
//! por último aplica color y mezclas en orden. Los números fijos van escritos
//! en el código; los patrones y las pistas, en casillas de `u.params` que la
//! línea de tiempo rellena en cada frame.

use std::fmt::Write;

use cicada_core::chain::{Chain, Op, Source, Value};
use cicada_core::visual::{Color, Scene};

use crate::look::scene_color;
use crate::palette::color_rgb;

/// Casillas para valores que se mueven. Debe coincidir con el tamaño de
/// `params` en `shader.wgsl` (32 × 4).
pub const MAX_SLOTS: usize = 128;

/// El shader de una pieza y lo que va en cada casilla.
pub struct Compiled {
    pub wgsl: String,
    pub slots: Vec<Value>,
}

/// El shader base con las funciones de `chains`. Falla si hay más valores
/// que se mueven que casillas.
pub fn compile(chains: &[Chain]) -> Result<Compiled, String> {
    let mut code = Code::default();
    for (i, chain) in chains.iter().enumerate() {
        code.chain(i, chain);
    }
    if code.slots.len() > MAX_SLOTS {
        return Err(format!(
            "las cadenas de `visual` tienen {} valores que se mueven, y el máximo es {MAX_SLOTS}",
            code.slots.len()
        ));
    }
    let _ = writeln!(
        code.out,
        "\nfn custom(id: i32, p: vec2<f32>) -> vec3<f32> {{\n    switch id {{"
    );
    for i in 0..chains.len() {
        let _ = writeln!(code.out, "        case {i}: {{ return chain_{i}(p); }}");
    }
    code.out
        .push_str("        default: { return vec3<f32>(0.0); }\n    }\n}\n");
    Ok(Compiled {
        wgsl: format!("{}\n{}", include_str!("shader.wgsl"), code.out),
        slots: code.slots,
    })
}

#[derive(Default)]
struct Code {
    out: String,
    slots: Vec<Value>,
}

impl Code {
    /// Un número fijo, o la casilla que lo trae en cada frame.
    fn value(&mut self, value: &Value) -> String {
        match value {
            Value::Fixed(x) => format!("{x:.6}"),
            moving => {
                let slot = self.slots.len();
                self.slots.push(moving.clone());
                format!("u.params[{}].{}", slot / 4, ["x", "y", "z", "w"][slot % 4])
            }
        }
    }

    fn args(&mut self, values: &[Value]) -> Vec<String> {
        values.iter().map(|v| self.value(v)).collect()
    }

    /// La llamada que dibuja una fuente en `p`.
    fn source(&mut self, source: Source, args: &[Value]) -> String {
        let a = self.args(args);
        match source {
            Source::Rayas => format!("src_rayas(p, {}, {})", a[0], a[1]),
            Source::Ruido => format!("src_ruido(p, {}, {})", a[0], a[1]),
            Source::Celdas => format!("src_celdas(p, {}, {})", a[0], a[1]),
            Source::Forma => format!("src_forma(p, {}, {})", a[0], a[1]),
            Source::Degradado => format!("src_degradado(p, {})", a[0]),
            Source::Fondo(scene) => {
                let [r, g, b] = color_rgb(scene_color(scene));
                format!("{}(p, vec3<f32>({r:.4}, {g:.4}, {b:.4}))", scene_fn(scene))
            }
        }
    }

    /// Una fuente que se mezcla con sus valores por defecto: `suma ruido`.
    fn plain_source(&mut self, source: Source) -> String {
        let defaults: Vec<Value> = source
            .params()
            .iter()
            .map(|(_, d)| Value::Fixed(*d))
            .collect();
        self.source(source, &defaults)
    }

    fn chain(&mut self, index: usize, chain: &Chain) {
        let mut body = String::new();
        // Lo que mueve la imagen va antes de dibujar, y al revés: la última
        // transformación escrita es la primera que toca las coordenadas.
        for step in chain.steps.iter().rev().filter(|s| s.op.moves()) {
            let a = self.args(&step.args);
            let line = match step.op {
                Op::Gira => format!("p = rotate(p, ({} + {} * u.frame.z) * TAU);", a[0], a[1]),
                Op::Zoom => format!("p = p / (1.0 + {});", a[0]),
                Op::Repite => format!("p = fract(p * vec2<f32>({}, {}) + 0.5) - 0.5;", a[0], a[1]),
                Op::Caleido => format!("p = kaleido(p, max(round({}), 1.0), 0.0);", a[0]),
                Op::Pixel => format!(
                    "p = (floor(p * max({0}, 1.0)) + 0.5) / max({0}, 1.0);",
                    a[0]
                ),
                Op::Desliza => format!("p = p + vec2<f32>({}, {}) * u.frame.z;", a[0], a[1]),
                Op::Ondula => {
                    let src = self.plain_source(step.source.expect("ondula lleva fuente"));
                    format!("p = p + ({src}.rg - 0.5) * {};", a[0])
                }
                _ => unreachable!("solo pasos que mueven"),
            };
            let _ = writeln!(body, "    {line}");
        }
        let source = self.source(chain.source, &chain.args);
        let _ = writeln!(body, "    var c = {source};");
        for step in chain.steps.iter().filter(|s| !s.op.moves()) {
            let line = match step.op {
                Op::Color => {
                    let rgb = match step.color {
                        Some(color) => rgb_literal(color),
                        None => {
                            let a = self.args(&step.args);
                            format!("vec3<f32>({}, {}, {})", a[0], a[1], a[2])
                        }
                    };
                    format!("c = c * {rgb};")
                }
                Op::Tono => format!("c = hue_shift(c, {});", self.value(&step.args[0])),
                Op::Satura => format!(
                    "c = mix(vec3<f32>(dot(c, LUMA)), c, {});",
                    self.value(&step.args[0])
                ),
                Op::Contraste => format!("c = (c - 0.5) * {} + 0.5;", self.value(&step.args[0])),
                Op::Brillo => format!("c = c + {};", self.value(&step.args[0])),
                Op::Invierte => "c = vec3<f32>(1.0) - c;".into(),
                Op::Suma | Op::Mezcla | Op::Multiplica | Op::Diferencia => {
                    let src = self.plain_source(step.source.expect("las mezclas llevan fuente"));
                    let k = self.value(&step.args[0]);
                    match step.op {
                        Op::Suma => format!("c = c + {src} * {k};"),
                        Op::Mezcla => format!("c = mix(c, {src}, {k});"),
                        Op::Multiplica => format!("c = mix(c, c * {src}, {k});"),
                        _ => format!("c = mix(c, abs(c - {src}), {k});"),
                    }
                }
                // El eco no es parte de la imagen: lo aplica la pasada de
                // escena con el frame anterior.
                Op::Eco => continue,
                _ => unreachable!("los pasos que mueven ya se escribieron"),
            };
            let _ = writeln!(body, "    {line}");
        }
        let _ = writeln!(
            self.out,
            "\nfn chain_{index}(p_in: vec2<f32>) -> vec3<f32> {{\n    var p = p_in;\n{body}    return c;\n}}"
        );
    }
}

fn rgb_literal(color: Color) -> String {
    let [r, g, b] = color_rgb(color);
    format!("vec3<f32>({r:.4}, {g:.4}, {b:.4})")
}

/// La función de cada fondo en `shader.wgsl`. Se llama directamente: pasar
/// por `scene()` haría que el shader se llamara a sí mismo, y WGSL no lo
/// permite.
fn scene_fn(scene: Scene) -> &'static str {
    match scene {
        Scene::Tunel => "scene_tunel",
        Scene::Rejilla => "scene_rejilla",
        Scene::Rayos => "scene_rayos",
        Scene::Niebla => "scene_niebla",
        Scene::Fractal => "scene_fractal",
        Scene::Hiperespacio => "scene_hiperespacio",
        Scene::Flor => "scene_flor",
        Scene::Portal => "scene_portal",
        Scene::Aceite => "scene_aceite",
        Scene::Cubos => "scene_cubos",
        Scene::Hipnosis => "scene_hipnosis",
        Scene::Nada => "scene_nada",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// El WGSL generado se valida como lo haría la GPU, para cada paso.
    fn validate(wgsl: &str) {
        let module = naga::front::wgsl::parse_str(wgsl)
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(wgsl)));
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::default(),
        )
        .validate(&module)
        .unwrap_or_else(|e| panic!("{e:?}"));
    }

    fn chains(src: &str) -> Vec<Chain> {
        let program = cicada_core::compile(src).unwrap();
        program
            .sections
            .iter()
            .filter_map(|s| s.chain.clone())
            .collect()
    }

    #[test]
    fn without_chains_the_shader_compiles() {
        validate(&compile(&[]).unwrap().wgsl);
    }

    #[test]
    fn every_source_and_step_compiles() {
        let mut src = String::from("bpm 120\n");
        let sources = [
            "rayas",
            "ruido",
            "celdas",
            "forma",
            "degradado",
            "portal",
            "flor",
        ];
        for (i, source) in sources.iter().enumerate() {
            src += &format!("visual s{i}:\n  {source}\n");
            for op in Op::ALL {
                let line = match op {
                    o if o.takes_source() => format!("{} ruido", o.word()),
                    Op::Color => "color violeta\n  color 1 0.5 kick".into(),
                    o => o.word().to_string(),
                };
                src += &format!("  {line}\n");
            }
            src += "  caleido [4 6 8]\n  gira kick*0.2\n";
        }
        for i in 0..sources.len() {
            src += &format!("s{i} 1:\n  kick x\n");
        }
        let compiled = compile(&chains(&src)).unwrap();
        assert!(
            !compiled.slots.is_empty(),
            "los patrones y las pistas van en casillas"
        );
        validate(&compiled.wgsl);
    }

    #[test]
    fn fixed_numbers_need_no_slot() {
        let compiled = compile(&chains(
            "visual todo:\n  rayas 30 0.2\n  gira 0.1\nkick x\n",
        ))
        .unwrap();
        assert!(compiled.slots.is_empty());
    }
}
