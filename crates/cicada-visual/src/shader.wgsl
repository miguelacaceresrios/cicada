// Visuales de CICADA. Un único pase a pantalla completa.
//
// Tres capas, como en docs/ARCHITECTURE.md:
//   impulsos   → kick, snare, hat, melodic (golpes con decaimiento)
//   energía    → energy, level (parámetros lentos)
//   estructura → fondo actual y anterior con fundido
// Encima, lo que dibuja cada pista (`ver` en el código): ondas, anillos,
// espirales, plasma y mandalas aquí; zoom, cortes, chispas, caleidoscopio y
// líquido como efectos de toda la imagen.

struct Uniforms {
    // ancho, alto, tiempo en segundos, ciclo
    frame: vec4<f32>,
    // kick, snare, hat, melodic
    pulses: vec4<f32>,
    // escena, escena anterior, fundido, energía
    scene: vec4<f32>,
    // destello, nivel de audio, altura de nota, avance en la sección
    extra: vec4<f32>,
    // color del fondo actual y del anterior
    tint: vec4<f32>,
    prev_tint: vec4<f32>,
    // zoom, cortes, chispas, número de figuras
    fx: vec4<f32>,
    // color de las chispas
    spark: vec4<f32>,
    // caleidoscopio encendido, su pulso, su nota, y cuánto se derrite
    trip: vec4<f32>,
    // eco: cuánto dura la estela, cuánto se acerca y cuánto gira por frame
    echo: vec4<f32>,
    // la cámara de la frase: giro, escala, espejo (0, 1 o 2) y giro del tono
    camera: vec4<f32>,
    // el segundo color de la sección, el que contrasta
    accent: vec4<f32>,
    // dos filas por figura: (forma, pulso, segundos desde el golpe, nota) y color
    figures: array<vec4<f32>, 16>,
    // los valores que se mueven de las cadenas de `visual` (ver chain.rs)
    params: array<vec4<f32>, 32>,
};

@group(0) @binding(0) var<uniform> u: Uniforms;

const TAU: f32 = 6.2831853;

// Fondos; deben coincidir con `scene_id` en gpu.rs.
const TUNEL: i32 = 0;
const REJILLA: i32 = 1;
const RAYOS: i32 = 2;
const NIEBLA: i32 = 3;
const NADA: i32 = 4;
const FRACTAL: i32 = 5;
const HIPERESPACIO: i32 = 6;
const FLOR: i32 = 7;
const PORTAL: i32 = 8;
const ACEITE: i32 = 9;
const CUBOS: i32 = 10;
const HIPNOSIS: i32 = 11;

// Figuras; deben coincidir con `figure_id` en gpu.rs.
const ONDA: i32 = 0;
const ANILLO: i32 = 1;
const ESPIRAL: i32 = 2;
const PLASMA: i32 = 3;
const MANDALA: i32 = 4;

// La versión caliente de un color: lo que brilla más dentro de su escena.
fn hot(c: vec3<f32>) -> vec3<f32> {
    return mix(c, vec3<f32>(1.0, 0.85, 0.7), 0.45);
}

// Un color del arcoíris: `h` da la vuelta entera entre 0 y 1.
fn rainbow(h: f32) -> vec3<f32> {
    let k = abs(fract(h + vec3<f32>(0.0, 2.0 / 3.0, 1.0 / 3.0)) * 6.0 - 3.0) - 1.0;
    return clamp(k, vec3<f32>(0.0), vec3<f32>(1.0));
}

// Pliega el plano en `segments` espejos alrededor del centro.
fn kaleido(p: vec2<f32>, segments: f32, turn: f32) -> vec2<f32> {
    let slice = TAU / segments;
    var a = atan2(p.y, p.x) + turn;
    a = abs(a - slice * floor(a / slice) - slice * 0.5);
    return vec2<f32>(cos(a), sin(a)) * length(p);
}

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    // Un triángulo que cubre toda la pantalla.
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}

// Hash sin funciones trigonométricas. La versión con `sin` costaba una
// transcendental por muestra, y `fbm` la llama veinte veces por píxel: a
// 1080p eran cientos de millones de senos por frame.
fn hash(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    q = q + dot(q, vec3<f32>(q.y, q.z, q.x) + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let s = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), s.x),
        mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), s.x),
        s.y,
    );
}

// Ruido fractal. Las octavas se piden según lo que se vea: una textura de
// fondo al 12 % no necesita el mismo detalle que la niebla del break.
fn fbm(p: vec2<f32>, octaves: i32) -> f32 {
    var v = 0.0;
    var a = 0.5;
    var q = p;
    for (var k = 0; k < octaves; k++) {
        v += a * noise(q);
        q = q * 2.03 + vec2<f32>(1.7, 9.2);
        a *= 0.5;
    }
    return v;
}

fn rotate(p: vec2<f32>, a: f32) -> vec2<f32> {
    let c = cos(a);
    let s = sin(a);
    return vec2<f32>(c * p.x - s * p.y, s * p.x + c * p.y);
}

// Túnel de anillos: el fondo `tunel` y la base de `rayos`.
fn tunnel(p: vec2<f32>, speed: f32, sharpness: f32) -> vec2<f32> {
    let t = u.frame.z;
    let r = max(length(p), 1e-3);
    let a = atan2(p.y, p.x);
    let z = 0.32 / r + t * speed;
    let rings = pow(0.5 + 0.5 * cos(z * TAU), sharpness);
    let spokes = pow(0.5 + 0.5 * cos(a * 6.0 + z * 1.5 + u.extra.z * 4.0), sharpness * 2.0);
    let depth = smoothstep(0.02, 0.7, r);
    return vec2<f32>(rings, spokes) * depth;
}

fn scene_tunel(p: vec2<f32>, c: vec3<f32>) -> vec3<f32> {
    let e = u.scene.w;
    let tun = tunnel(rotate(p, u.frame.z * 0.05), 0.4 + e, 10.0);
    let rings = tun.x * (0.45 + 0.35 * u.pulses.x);
    let spokes = tun.y * (0.12 + 0.4 * u.pulses.w);
    return c * (rings + 0.02) + u.accent.rgb * spokes;
}

// Rejilla en perspectiva que acelera a medida que avanza la sección.
fn scene_rejilla(p: vec2<f32>, c: vec3<f32>) -> vec3<f32> {
    let t = u.frame.z;
    let push = u.extra.w;
    var col = vec3<f32>(0.0);
    let horizon = 0.02;
    let y = abs(p.y) + horizon;
    let z = 0.35 / y;
    let speed = 1.5 + 6.0 * push * push;
    let gx = abs(fract(p.x * z * 1.2) - 0.5);
    let gz = abs(fract(z + t * speed) - 0.5);
    let line = max(smoothstep(0.06 * z, 0.0, gx * 0.35), smoothstep(0.05, 0.0, gz));
    let fade = smoothstep(0.0, 0.35, y) * (0.4 + 0.6 * push);
    col += mix(c, hot(c), push) * line * fade * (0.8 + 0.3 * u.pulses.x);
    // Resplandor del horizonte que crece hasta el drop.
    col += mix(hot(c), u.accent.rgb, 0.6) * exp(-abs(p.y) * (30.0 - 22.0 * push)) * (0.25 + push + u.pulses.y);
    return col;
}

// Rayos, túnel agresivo y núcleo que late con el kick.
fn scene_rayos(p: vec2<f32>, c: vec3<f32>) -> vec3<f32> {
    let t = u.frame.z;
    let k = u.pulses.x;
    let q = rotate(p, t * 0.3 + k * 0.15);
    let r = max(length(q), 1e-3);
    let a = atan2(q.y, q.x);
    let tun = tunnel(q, 1.6 + 1.5 * u.scene.w, 6.0);
    let rays = pow(abs(sin(a * 7.0 + t * 1.3 + u.extra.z * 3.0)), 24.0 - 16.0 * k);
    let core = 0.03 / r * (0.55 + 0.35 * k);
    var col = c * (tun.x * (1.0 + 0.35 * k) + rays * 0.5 * smoothstep(0.1, 0.6, r));
    col += u.accent.rgb * tun.y * (0.3 + u.pulses.w);
    col += vec3<f32>(1.0, 0.9, 0.85) * core;
    col += c * 0.12 * fbm(q * 3.0 + t, 3) * u.scene.w;
    return col;
}

// Niebla fría y lenta: el respiro entre drops.
fn scene_niebla(p: vec2<f32>, c: vec3<f32>) -> vec3<f32> {
    let t = u.frame.z;
    let q = rotate(p, t * 0.02);
    let f = fbm(q * 2.2 + vec2<f32>(t * 0.05, -t * 0.03), 4);
    let g = fbm(q * 4.0 - f + t * 0.04, 4);
    var col = c * pow(g, 2.2) * 0.8;
    col += mix(vec3<f32>(0.9), u.accent.rgb, 0.6) * pow(g, 8.0) * (0.4 + u.pulses.w);
    return col;
}

// ── Psytrance ───────────────────────────────────────────────────────────

// Colores de luz negra: verde, magenta, cian y naranja neón que giran con
// `h`, un poco teñidos hacia `c`, el color del fondo.
fn neon(h: f32, c: vec3<f32>) -> vec3<f32> {
    let k = 0.5 + 0.5 * cos(TAU * (h + vec3<f32>(0.0, 0.33, 0.67)));
    return mix(k * k * 1.4, c, 0.2);
}

// Un conjunto de Julia que se transforma solo: `c` da vueltas cerca del
// borde del de Mandelbrot, donde las formas son más ricas. Los bordes brillan
// en neón y el kick acerca la cámara.
fn scene_fractal(p: vec2<f32>, c: vec3<f32>) -> vec3<f32> {
    let t = u.frame.z;
    let e = u.scene.w;
    let a = t * 0.12 + u.extra.z * 0.6;
    let k = 0.7885 * vec2<f32>(cos(a), sin(a));
    var z = rotate(p, t * 0.05) * 1.25 / (1.0 + 0.2 * u.pulses.x);
    var n = 0.0;
    for (var i = 0; i < 64; i++) {
        z = vec2<f32>(z.x * z.x - z.y * z.y, 2.0 * z.x * z.y) + k;
        if (dot(z, z) > 64.0) {
            break;
        }
        n += 1.0;
    }
    if (n >= 64.0) {
        return c * 0.03;
    }
    // Cuenta suave: sin escalones entre una vuelta y la siguiente. Lejos del
    // borde se apaga casi a negro: con la cámara cerca, un fondo sin negros
    // es una mancha plana.
    let smooth_n = n - log2(log2(dot(z, z))) + 4.0;
    let edge = 0.04 + 0.96 * pow(smoothstep(4.0, 30.0, smooth_n), 1.5);
    return neon(smooth_n * 0.035 + t * 0.05, c) * edge * (0.7 + 0.5 * e + 0.4 * u.pulses.x);
}

// Vuelo por una nebulosa fractal en 3D, a la manera de «Star Nest» de Kali:
// cada paso del rayo pliega el espacio y suma lo que brilla.
fn scene_hiperespacio(p: vec2<f32>, c: vec3<f32>) -> vec3<f32> {
    let t = u.frame.z;
    let e = u.scene.w;
    var dir = normalize(vec3<f32>(p * 0.8, 1.0));
    let turn = rotate(dir.xz, t * 0.03);
    dir = vec3<f32>(turn.x, dir.y, turn.y);
    // Más energía, más rápido; el kick da un empujón.
    let travel = t * (0.01 + 0.02 * e) + u.pulses.x * 0.003;
    let origin = vec3<f32>(1.0, 0.5, 0.5) + vec3<f32>(travel * 2.0, travel, -2.0);
    var s = 0.1;
    var fade = 1.0;
    var v = vec3<f32>(0.0);
    for (var step_i = 0; step_i < 16; step_i++) {
        var q = origin + s * dir * 0.5;
        q = abs(vec3<f32>(0.85) - (q - 1.7 * floor(q / 1.7)));
        var pa = 0.0;
        var a = 0.0;
        for (var i = 0; i < 15; i++) {
            q = abs(q) / dot(q, q) - 0.53;
            let l = length(q);
            a += abs(l - pa);
            pa = l;
        }
        let dark = max(0.0, 0.3 - a * a * 0.001);
        a = a * a * a;
        if (step_i > 6) {
            fade *= 1.0 - dark;
        }
        v += vec3<f32>(fade);
        v += vec3<f32>(s, s * s, s * s * s * s) * a * 0.0015 * fade;
        fade *= 0.73;
        s += 0.1;
    }
    let base = mix(vec3<f32>(length(v)), v, 0.85) * 0.01;
    let lum = length(base);
    return mix(base, neon(lum * 0.4 + t * 0.03, c) * lum * 1.6, 0.8) * (1.2 + 0.6 * e);
}

// Distancia al borde del círculo más cercano en una red triangular de
// círculos de radio 1: la flor de la vida.
fn flower(q: vec2<f32>) -> f32 {
    let j = q.y / 0.8660254;
    let i = q.x - 0.5 * j;
    let base = vec2<f32>(floor(i), floor(j));
    var d = 10.0;
    for (var dj = -1; dj <= 2; dj++) {
        for (var di = -1; di <= 2; di++) {
            let cell = base + vec2<f32>(f32(di), f32(dj));
            let center = vec2<f32>(cell.x + 0.5 * cell.y, cell.y * 0.8660254);
            d = min(d, abs(length(q - center) - 1.0));
        }
    }
    return d;
}

// Tres capas de la flor de la vida, cada una a su escala y girando en
// sentidos opuestos.
fn scene_flor(p: vec2<f32>, c: vec3<f32>) -> vec3<f32> {
    let t = u.frame.z;
    let e = u.scene.w;
    var col = vec3<f32>(0.0);
    for (var layer = 0; layer < 3; layer++) {
        let l = f32(layer);
        let scale = 2.5 + 2.5 * l;
        let spin = t * 0.04 * (1.0 + l) * select(1.0, -1.0, layer == 1);
        let q = rotate(p, spin) * scale * (1.0 - 0.08 * u.pulses.x);
        let d = flower(q) / scale;
        let glow = exp(-d * 260.0) + 0.25 * exp(-d * 40.0);
        col += neon(l * 0.33 + t * 0.04 + length(p), c) * glow * (0.9 - 0.25 * l);
    }
    let fade = smoothstep(1.1, 0.2, length(p));
    return col * fade * (0.5 + 0.6 * e + 0.3 * u.pulses.x);
}

// Un túnel con las paredes cubiertas de la flor de la vida: se cae hacia el
// centro, más rápido con la energía, y el kick empuja.
fn scene_portal(p: vec2<f32>, c: vec3<f32>) -> vec3<f32> {
    let t = u.frame.z;
    let e = u.scene.w;
    let r = max(length(p), 1e-3);
    let a = atan2(p.y, p.x);
    let depth = 0.3 / r + t * (0.3 + 0.7 * e) + u.pulses.x * 0.08;
    // Alrededor, 6 vueltas de la red para que case al cerrar el círculo.
    let wall = vec2<f32>(a / TAU * 6.0 * 1.7320508, depth * 2.0) * 2.0;
    let d = flower(wall);
    let lines = exp(-d * 18.0) + 0.3 * exp(-d * 4.0);
    let fog = smoothstep(0.02, 0.4, r);
    let walls = neon(depth * 0.08 + a / TAU, c) * lines * fog;
    return walls * (0.6 + 0.5 * u.pulses.x) + hot(c) * 0.015 / r;
}

// Aceite: manchas de tinta y aceite que se pliegan unas sobre otras, como
// en un light show de proyector. El ruido se deforma con su propio ruido dos
// veces; las vetas finas son la película de aceite.
fn scene_aceite(p: vec2<f32>, c: vec3<f32>) -> vec3<f32> {
    let t = u.frame.z;
    let e = u.scene.w;
    let q = p * 1.6;
    let w1 = vec2<f32>(
        fbm(q + vec2<f32>(0.0, t * 0.1), 4),
        fbm(q + vec2<f32>(5.2, 1.3) - t * 0.08, 4),
    );
    let w2 = vec2<f32>(
        fbm(q + 3.0 * w1 + vec2<f32>(1.7, 9.2) + t * 0.05 + u.pulses.x * 0.25, 4),
        fbm(q + 3.0 * w1 + vec2<f32>(8.3, 2.8), 4),
    );
    let f = fbm(q + 3.5 * w2, 4);
    let film = 0.5 + 0.5 * sin(f * 16.0 + length(w2) * 6.0 - t * 0.7);
    var col = mix(c, u.accent.rgb, smoothstep(0.35, 0.65, w2.x));
    col = mix(col, hot(col), smoothstep(0.55, 0.8, f));
    col *= smoothstep(0.1, 0.5, film) * pow(f, 2.0) * 1.1;
    col += u.accent.rgb * pow(film, 18.0) * (0.25 + 0.5 * u.pulses.w);
    return col * (0.6 + 0.3 * e + 0.2 * u.pulses.x);
}

// El marco de un cubo: solo sus aristas, de grosor `e` (de Inigo Quilez).
fn box_frame(p0: vec3<f32>, b: vec3<f32>, e: f32) -> f32 {
    let p = abs(p0) - b;
    let q = abs(p + e) - e;
    let a = length(max(vec3<f32>(p.x, q.y, q.z), vec3<f32>(0.0))) + min(max(p.x, max(q.y, q.z)), 0.0);
    let b2 = length(max(vec3<f32>(q.x, p.y, q.z), vec3<f32>(0.0))) + min(max(q.x, max(p.y, q.z)), 0.0);
    let c = length(max(vec3<f32>(q.x, q.y, p.z), vec3<f32>(0.0))) + min(max(q.x, max(q.y, p.z)), 0.0);
    return min(min(a, b2), c);
}

// Cubos: se vuela entre una red infinita de cubos de neón, cada uno girando
// a su aire. No se pintan las caras: se suma el brillo de las aristas que el
// rayo roza, así todo es luz.
fn scene_cubos(p: vec2<f32>, c: vec3<f32>) -> vec3<f32> {
    let t = u.frame.z;
    let e = u.scene.w;
    let ro = vec3<f32>(0.3 * sin(t * 0.2), 0.25 * cos(t * 0.17), t * (0.8 + 1.6 * e) + u.pulses.x * 0.12);
    let look = rotate(p, t * 0.07);
    let rd = normalize(vec3<f32>(look, 1.1));
    var dist = 0.0;
    var col = vec3<f32>(0.0);
    for (var i = 0; i < 64; i++) {
        let pos = ro + rd * dist;
        let cell = round(pos / 2.0);
        var q = pos - 2.0 * cell;
        let h = hash(cell.xy + cell.z * 7.31);
        let spin = t * (0.4 + 0.6 * h) + h * TAU + u.pulses.x * 0.3;
        let xy = rotate(q.xy, spin);
        q = vec3<f32>(xy, q.z);
        let xz = rotate(q.xz, spin * 0.7);
        q = vec3<f32>(xz.x, q.y, xz.y);
        let d = box_frame(q, vec3<f32>(0.42), 0.025);
        let tint = select(c, u.accent.rgb, h > 0.5);
        col += tint * 0.0003 / (0.0003 + d * d) * exp(-dist * 0.3);
        dist += max(d * 0.7, 0.015);
        if (dist > 14.0) {
            break;
        }
    }
    return col * 0.18 * (0.7 + 0.5 * e + 0.4 * u.pulses.x);
}

// Hipnosis: dos familias de anillos con centros que se mueven, multiplicadas.
// Donde se cruzan nace un moiré que nunca está quieto; el kick las empuja.
fn scene_hipnosis(p: vec2<f32>, c: vec3<f32>) -> vec3<f32> {
    let t = u.frame.z;
    let e = u.scene.w;
    let o1 = vec2<f32>(sin(t * 0.31), cos(t * 0.23)) * vec2<f32>(0.3, 0.18);
    let o2 = vec2<f32>(sin(t * 0.27 + 2.0), cos(t * 0.35 + 1.0)) * vec2<f32>(0.3, 0.18);
    let freq = 38.0 + 8.0 * e;
    let a = sin(length(p - o1) * freq - t * 2.6);
    let b = sin(length(p - o2) * freq - t * 2.1 + u.pulses.x * 2.0);
    let ink = smoothstep(-0.2, 0.2, a * b);
    let ridge = smoothstep(0.8, 1.0, abs(a + b) * 0.5);
    var col = mix(c * 0.05, c * 0.6, ink);
    col += u.accent.rgb * ridge * (0.35 + 0.6 * u.pulses.w + 0.3 * u.pulses.x);
    return col * smoothstep(1.3, 0.15, length(p));
}

fn scene_nada(p: vec2<f32>, c: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(0.0);
}

// ── Piezas de las cadenas de `visual` ────────────────────────────────────
//
// Las fuentes y pasos que usa el código generado en chain.rs. Las
// coordenadas van centradas y a escala de la altura: y va de -0,5 a 0,5.

const LUMA: vec3<f32> = vec3<f32>(0.299, 0.587, 0.114);

// Rayas de colores que se desplazan: la `osc` de Hydra.
fn src_rayas(p: vec2<f32>, freq: f32, speed: f32) -> vec3<f32> {
    let x = p.x * freq + u.frame.z * speed * TAU;
    return 0.5 + 0.5 * sin(vec3<f32>(x, x + 2.1, x + 4.2));
}

fn src_ruido(p: vec2<f32>, scale: f32, speed: f32) -> vec3<f32> {
    return vec3<f32>(fbm(p * scale + vec2<f32>(u.frame.z * speed, 0.0), 3));
}

// Celdas que respiran: la distancia al punto más cercano de una rejilla de
// puntos que se mueven.
fn src_celdas(p: vec2<f32>, scale: f32, speed: f32) -> vec3<f32> {
    let q = p * scale;
    let cell = floor(q);
    var best = 10.0;
    for (var dy = -1; dy <= 1; dy++) {
        for (var dx = -1; dx <= 1; dx++) {
            let c = cell + vec2<f32>(f32(dx), f32(dy));
            let h = vec2<f32>(hash(c), hash(c + 17.3));
            let point = c + 0.5 + 0.4 * sin(u.frame.z * speed * TAU + h * TAU);
            best = min(best, length(q - point));
        }
    }
    return vec3<f32>(best);
}

// Un polígono relleno de `sides` lados.
fn src_forma(p: vec2<f32>, sides: f32, size: f32) -> vec3<f32> {
    let n = max(round(sides), 3.0);
    let a = atan2(p.x, p.y) + TAU * 0.5;
    let slice = TAU / n;
    let d = cos(floor(0.5 + a / slice) * slice - a) * length(p);
    return vec3<f32>(1.0 - smoothstep(size, size + 0.01, d));
}

fn src_degradado(p: vec2<f32>, speed: f32) -> vec3<f32> {
    return vec3<f32>(p.x + 0.5, p.y + 0.5, 0.5 + 0.5 * sin(u.frame.z * speed * TAU));
}

// Gira el tono `k` vueltas alrededor del eje de los grises.
fn hue_shift(c: vec3<f32>, k: f32) -> vec3<f32> {
    let a = k * TAU;
    let axis = vec3<f32>(0.57735);
    return c * cos(a) + cross(axis, c) * sin(a) + axis * dot(axis, c) * (1.0 - cos(a));
}

fn scene(id: i32, p: vec2<f32>, c: vec3<f32>) -> vec3<f32> {
    // De 100 en adelante, las cadenas de `visual` de la pieza.
    if (id >= 100) {
        return custom(id - 100, p);
    }
    switch id {
        case REJILLA: { return scene_rejilla(p, c); }
        case RAYOS: { return scene_rayos(p, c); }
        case NIEBLA: { return scene_niebla(p, c); }
        case NADA: { return vec3<f32>(0.0); }
        case FRACTAL: { return scene_fractal(p, c); }
        case HIPERESPACIO: { return scene_hiperespacio(p, c); }
        case FLOR: { return scene_flor(p, c); }
        case PORTAL: { return scene_portal(p, c); }
        case ACEITE: { return scene_aceite(p, c); }
        case CUBOS: { return scene_cubos(p, c); }
        case HIPNOSIS: { return scene_hipnosis(p, c); }
        default: { return scene_tunel(p, c); }
    }
}

fn world(p: vec2<f32>) -> vec3<f32> {
    let fade = smoothstep(0.0, 1.0, u.scene.z);
    let now = scene(i32(u.scene.x), p, u.tint.rgb);
    if (fade >= 1.0) {
        return now;
    }
    return mix(scene(i32(u.scene.y), p, u.prev_tint.rgb), now, fade);
}

// Lo que dibujan las pistas encima del fondo.
fn figures(p: vec2<f32>) -> vec3<f32> {
    var col = vec3<f32>(0.0);
    let r = length(p);
    for (var i = 0; i < i32(u.fx.w); i++) {
        let f = u.figures[i * 2];
        let c = u.figures[i * 2 + 1].rgb;
        let pulse = f.y;
        let since = f.z;
        let note = f.w;
        switch i32(f.x) {
            // Un anillo que se abre desde el centro con cada golpe.
            case ONDA: {
                let radius = since * 1.4;
                let width = 0.01 + 0.035 * since;
                let fade = exp(-since * 2.5);
                col += c * 1.4 * fade * smoothstep(width, 0.0, abs(r - radius));
            }
            // Un aro cuyo tamaño sigue la nota y que brilla al sonar.
            case ANILLO: {
                let radius = 0.1 + 0.4 * note;
                let d = abs(r - radius);
                col += c * (0.2 + 1.2 * pulse) * smoothstep(0.006 + 0.02 * pulse, 0.0, d);
                col += c * 0.3 * pulse * exp(-d * 14.0);
            }
            // Una espiral hipnótica que gira, en su color y el del arcoíris.
            case ESPIRAL: {
                let t = u.frame.z;
                let a = atan2(p.y, p.x);
                let s = sin(a * 3.0 + log(max(r, 1e-3)) * 9.0 - t * 5.0 - pulse * 2.0);
                let stripe = smoothstep(0.55, 0.95, s);
                let tint = mix(c, rainbow(t * 0.08 + a / TAU + r), 0.55);
                let keep = smoothstep(0.02, 0.15, r) * smoothstep(0.95, 0.4, r);
                col += tint * stripe * keep * (0.15 + 0.8 * pulse);
            }
            // Manchas de color que se mueven; la nota corre el arcoíris.
            case PLASMA: {
                let t = u.frame.z;
                let v = sin(p.x * 5.0 + t * 1.1) + sin(p.y * 6.0 - t * 1.4)
                    + sin((p.x + p.y) * 4.0 + t * 0.8) + sin(r * 8.0 - t * 2.0);
                let tint = mix(rainbow(v * 0.15 + t * 0.05 + note), c, 0.15);
                let blob = pow(0.5 + 0.5 * sin(v * 2.0), 3.0);
                col += tint * blob * (0.3 + 0.9 * pulse);
            }
            // Tres capas de pétalos que giran en sentidos opuestos; la nota
            // decide cuántos.
            case MANDALA: {
                let t = u.frame.z;
                let a = atan2(p.y, p.x);
                let petals = 5.0 + floor(note * 6.0);
                var m = 0.0;
                for (var layer = 0; layer < 3; layer++) {
                    let l = f32(layer);
                    let spin = t * (0.3 + 0.2 * l) * select(1.0, -1.0, layer == 1);
                    let edge = (0.16 + 0.11 * l) * (1.0 + 0.2 * pulse) * abs(cos(petals * 0.5 * (a + spin)));
                    m += exp(-abs(r - edge) * 90.0);
                }
                col += mix(c, rainbow(t * 0.1 + r * 1.5), 0.4) * m * (0.25 + 0.9 * pulse);
            }
            default: {}
        }
    }
    return col;
}

// ── Pasadas ──────────────────────────────────────────────────────────────
//
// 1 · escena:  el fondo y lo que dibujan las pistas, una sola vez por píxel y
//              sin recortar el brillo. Con eco, mezcla el frame anterior.
// 2 · brillo:  a un cuarto de resolución, solo lo que brilla mucho.
// 3 · final:   cortes, aberración, resplandor, chispas, viñeta y tono.
//
// La aberración y los cortes leen la escena ya pintada: antes cada píxel la
// calculaba tres veces, y un fondo como `hiperespacio` no daba para exportar.

@group(0) @binding(1) var scene_tex: texture_2d<f32>;
@group(0) @binding(2) var bright_tex: texture_2d<f32>;
@group(0) @binding(3) var smooth_sampler: sampler;
@group(0) @binding(4) var prev_tex: texture_2d<f32>;

@fragment
fn fs_scene(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let res = u.frame.xy;
    let t = u.frame.z;

    let screen = (frag.xy - 0.5 * res) / res.y;
    // Zoom: golpe de cámara. Se expresa en movimiento, no en brillo: a 200
    // bpm un pulso de luz por kick sería un estrobo.
    let zoom = min(u.fx.x, 1.5);
    var p = screen * (1.0 - 0.12 * zoom);

    // La cámara de la frase: cada pocos ciclos otro ángulo, otra distancia
    // y, en las secciones fuertes, un espejo.
    p = rotate(p, u.camera.x) * u.camera.y;
    if (u.camera.z > 1.5) {
        p = abs(p) - vec2<f32>(0.12, 0.0);
    } else if (u.camera.z > 0.5) {
        p.x = abs(p.x) - 0.1;
    }

    // Líquido: la imagen ondula en dos escalas, más fuerte cuando la pista
    // pega.
    let melt = min(u.trip.w, 2.0);
    let wave = vec2<f32>(
        sin(p.y * 7.0 + t * 2.7) + 0.5 * sin(p.y * 17.0 - t * 4.1),
        cos(p.x * 6.0 - t * 2.1) + 0.5 * cos(p.x * 15.0 + t * 3.3),
    );
    p += melt * 0.06 * wave;

    // Caleidoscopio: de 6 a 12 espejos según la nota, que giran y dan un
    // salto con cada golpe. El centro de lo reflejado se mueve: si no, un
    // fondo que ya es redondo se reflejaría igual a sí mismo.
    if (u.trip.x > 0.5) {
        let segments = 6.0 + 2.0 * floor(u.trip.z * 4.0);
        let turn = t * 0.25 + u.trip.y * 0.6;
        let drift = vec2<f32>(sin(t * 0.37), cos(t * 0.29)) * 0.15;
        p = kaleido(p, segments, turn) - drift - vec2<f32>(0.14 + 0.1 * u.trip.y, 0.0);
        p = kaleido(p, 3.0, -turn * 0.7);
    }

    var col = max(hue_shift(world(p), u.camera.w), vec3<f32>(0.0)) + figures(p);

    // Eco: el frame anterior, un poco acercado y girado, deja estelas. Se
    // queda lo más brillante de los dos, así la imagen nueva no se apaga.
    if (u.echo.x > 0.0) {
        let aspect = vec2<f32>(res.x / res.y, 1.0);
        let q = rotate((frag.xy / res - 0.5) * aspect, -u.echo.z) / (1.0 + u.echo.y);
        let prev = textureSampleLevel(prev_tex, smooth_sampler, q / aspect + 0.5, 0.0).rgb;
        col = max(col, prev * u.echo.x);
    }
    return vec4<f32>(col, 1.0);
}

@fragment
fn fs_bright(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(scene_tex));
    let texel = 1.0 / size;
    let uv = frag.xy * 4.0 * texel;
    // Cuatro lecturas bilineales cubren el bloque de 4×4 píxeles.
    var c = vec3<f32>(0.0);
    for (var k = 0; k < 4; k++) {
        let o = vec2<f32>(f32(k % 2) * 2.0 - 1.0, f32(k / 2) * 2.0 - 1.0);
        c += textureSampleLevel(scene_tex, smooth_sampler, uv + o * texel, 0.0).rgb;
    }
    c *= 0.25;
    let luma = dot(c, vec3<f32>(0.299, 0.587, 0.114));
    return vec4<f32>(c * smoothstep(0.8, 1.6, luma), 1.0);
}

// El brillo difuminado en dos anchos: un halo cercano y otro amplio, que es
// lo que da el resplandor de neón.
fn glow(uv: vec2<f32>) -> vec3<f32> {
    let texel = 1.0 / vec2<f32>(textureDimensions(bright_tex));
    var acc = vec3<f32>(0.0);
    for (var ring = 1; ring <= 2; ring++) {
        let spread = texel * f32(ring * ring) * 1.5;
        var sum = vec3<f32>(0.0);
        for (var dy = -1; dy <= 1; dy++) {
            for (var dx = -1; dx <= 1; dx++) {
                let w = f32((2 - abs(dx)) * (2 - abs(dy)));
                let at = uv + vec2<f32>(f32(dx), f32(dy)) * spread;
                sum += textureSampleLevel(bright_tex, smooth_sampler, at, 0.0).rgb * w;
            }
        }
        acc += sum / 16.0;
    }
    return acc * 0.5;
}

@fragment
fn fs_post(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let res = u.frame.xy;
    let t = u.frame.z;
    let energy = u.scene.w;
    let screen = (frag.xy - 0.5 * res) / res.y;
    var uv = frag.xy / res;
    let zoom = min(u.fx.x, 1.5);
    let aspect = vec2<f32>(res.y / res.x, 1.0);

    // Corte: bandas horizontales desplazadas.
    let band = floor(frag.y / res.y * 28.0);
    let tick = floor(t * 24.0);
    let glitch = step(0.8, hash(vec2<f32>(band, tick))) * min(u.fx.y, 1.5);
    uv.x += glitch * 0.12 * (hash(vec2<f32>(band, tick + 7.0)) - 0.5) * aspect.x;

    // Aberración cromática que crece con el zoom y la energía.
    let ca = 0.002 + 0.018 * zoom * (0.3 + energy);
    let dir = normalize(screen + vec2<f32>(1e-4)) * ca * aspect;
    var col = vec3<f32>(
        textureSampleLevel(scene_tex, smooth_sampler, uv + dir, 0.0).r,
        textureSampleLevel(scene_tex, smooth_sampler, uv, 0.0).g,
        textureSampleLevel(scene_tex, smooth_sampler, uv - dir, 0.0).b,
    );

    col += glow(uv) * (0.8 + 0.6 * energy);

    // Chispas finas, del color de la pista que las lanza.
    col += u.spark.rgb * step(0.997, hash(floor(frag.xy / 3.0) + tick)) * min(u.fx.z, 1.5) * 0.6;

    // Destello (limitado a 3 por segundo en timeline.rs).
    col += vec3<f32>(1.0, 0.92, 0.88) * u.extra.x * 0.28;

    // Nivel del audio real: la mezcla entera empuja el brillo.
    col *= 0.9 + 0.35 * u.extra.y;

    // Viñeta, líneas de barrido, grano y tono.
    col *= smoothstep(1.25, 0.25, length(screen));
    col *= 0.93 + 0.07 * sin(frag.y * 3.14159);
    col += (hash(frag.xy + fract(t) * 91.0) - 0.5) * 0.035;
    col = vec3<f32>(1.0) - exp(-col * 1.4);
    return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
