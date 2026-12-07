//! Los estilos, la forma del sonido y los efectos nuevos cambian lo que se
//! oye, cada uno a su manera. Se mide el audio, no el código.

use std::path::Path;

use cicada_audio::{CHANNELS, render};
use cicada_core::compile;

const SR: u32 = 44_100;

fn render_src(src: &str) -> Vec<f32> {
    render(&compile(src).unwrap(), SR, Path::new(".")).unwrap()
}

fn left(x: &[f32]) -> Vec<f32> {
    x.iter().step_by(CHANNELS).copied().collect()
}

fn right(x: &[f32]) -> Vec<f32> {
    x.iter().skip(1).step_by(CHANNELS).copied().collect()
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

/// Del canal izquierdo, de `from` a `to` segundos.
fn span(x: &[f32], from: f64, to: f64) -> Vec<f32> {
    let l = left(x);
    let at = |s: f64| ((s * SR as f64) as usize).min(l.len());
    l[at(from)..at(to)].to_vec()
}

/// Cruces por cero por segundo: sube con la altura y con el brillo.
fn crossings(x: &[f32]) -> f32 {
    let n = x
        .windows(2)
        .filter(|w| (w[0] >= 0.0) != (w[1] >= 0.0))
        .count();
    n as f32 / (x.len().max(1) as f32 / SR as f32)
}

/// Lo agudo de una señal: cuánto cambia de una muestra a la siguiente,
/// frente a cuánto suena.
fn brightness(x: &[f32]) -> f32 {
    let diff: Vec<f32> = x.windows(2).map(|w| w[1] - w[0]).collect();
    rms(&diff) / rms(x).max(1e-9)
}

/// Un kick suelto con su declaración, a 120 bpm: el golpe empieza en 0.
fn kick(decl: &str) -> Vec<f32> {
    render_src(&format!("bpm 120\nlength 1\nk = {decl}\nk x...\n"))
}

#[test]
fn kick_styles_sound_different() {
    let gabber = kick("kick");
    let hardstyle = kick("kick hardstyle");
    let frenchcore = kick("kick frenchcore");
    let donk = kick("kick donk");
    // El hardstyle sigue sonando cuando el frenchcore ya se apagó.
    let tail = |x: &[f32]| rms(&span(x, 0.25, 0.45));
    assert!(
        tail(&hardstyle) > 3.0 * tail(&frenchcore),
        "hardstyle con cola larga"
    );
    assert!(tail(&hardstyle) > tail(&gabber), "más cola que el gabber");
    // El donk es agudo: cruza por cero mucho más que el gabber.
    let body = |x: &[f32]| crossings(&span(x, 0.02, 0.08));
    assert!(
        body(&donk) > 1.6 * body(&gabber),
        "donk agudo: {} {}",
        body(&donk),
        body(&gabber)
    );
}

#[test]
fn tune_and_decay_shape_a_kick() {
    let low = kick("kick tune 40");
    let high = kick("kick tune 90");
    let body = |x: &[f32]| crossings(&span(x, 0.05, 0.15));
    assert!(body(&high) > 1.5 * body(&low));
    let short = kick("kick decay 0.1");
    let long = kick("kick decay 0.6");
    let tail = |x: &[f32]| rms(&span(x, 0.2, 0.4));
    assert!(tail(&long) > 5.0 * tail(&short));
}

#[test]
fn clap_has_several_hits_and_open_hat_rings() {
    let clap = render_src("bpm 120\nlength 1\nc = snare clap\nc x...\n");
    // Tres palmadas en los primeros 30 ms: la energía sube varias veces.
    let env: Vec<f32> = (0..8)
        .map(|i| rms(&span(&clap, i as f64 * 0.004, (i + 1) as f64 * 0.004)))
        .collect();
    let rises = env.windows(2).filter(|w| w[1] > w[0] * 1.2).count();
    assert!(rises >= 2, "palmadas: {env:?}");

    let closed = render_src("bpm 120\nlength 1\nh = hat\nh x...\n");
    let open = render_src("bpm 120\nlength 1\nh = hat open\nh x...\n");
    let tail = |x: &[f32]| rms(&span(x, 0.08, 0.2));
    assert!(
        tail(&open) > 10.0 * tail(&closed).max(1e-6),
        "abierto {} cerrado {}",
        tail(&open),
        tail(&closed)
    );
}

/// Una nota de sinte de un ciclo entero (2 s a 120 bpm).
fn note(decl: &str) -> Vec<f32> {
    render_src(&format!("bpm 120\nlength 1\ns = {decl}\ns C3\n"))
}

#[test]
fn decay_without_sustain_is_a_pluck() {
    let held = note("synth saw");
    let pluck = note("synth saw decay 0.3");
    let late = |x: &[f32]| rms(&span(x, 1.0, 1.5));
    assert!(late(&held) > 0.05);
    assert!(late(&pluck) < late(&held) * 0.05, "el pluck ya calló");
}

#[test]
fn attack_fades_the_note_in() {
    let soft = note("synth saw attack 0.5");
    let early = rms(&span(&soft, 0.0, 0.05));
    let later = rms(&span(&soft, 0.6, 0.8));
    assert!(later > 4.0 * early);
}

#[test]
fn voices_spread_the_note_in_stereo() {
    let mono = note("synth saw");
    let wide = note("synth saw voices 7 detune 0.5");
    assert_eq!(left(&mono), right(&mono), "una voz centrada es mono");
    let l = left(&wide);
    let r = right(&wide);
    let side: Vec<f32> = l.iter().zip(&r).map(|(a, b)| a - b).collect();
    assert!(rms(&side) > 0.1 * rms(&l), "las voces se abren a los lados");
}

#[test]
fn every_new_wave_has_its_own_sound() {
    let waves = [
        "saw", "square", "sine", "triangle", "pulse", "noise", "hoover", "reese", "acid",
    ];
    let renders: Vec<Vec<f32>> = waves.iter().map(|w| note(&format!("synth {w}"))).collect();
    for (i, a) in renders.iter().enumerate() {
        assert!(rms(&span(a, 0.2, 1.0)) > 0.01, "{} suena", waves[i]);
        for (j, b) in renders.iter().enumerate().skip(i + 1) {
            assert_ne!(a, b, "{} y {} suenan igual", waves[i], waves[j]);
        }
    }
}

#[test]
fn acid_opens_and_closes_its_filter() {
    let acid = note("synth acid");
    let start = brightness(&span(&acid, 0.005, 0.03));
    let end = brightness(&span(&acid, 1.0, 1.5));
    assert!(
        start > 1.5 * end,
        "al empezar más brillante: {start} > {end}"
    );
}

#[test]
fn glide_slides_into_the_next_note() {
    // Dos notas: sin glide la segunda empieza ya arriba; con glide, sube.
    let src = |glide: &str| {
        render_src(&format!(
            "bpm 120\nlength 1\ns = synth sine{glide}\ns C2 C4\n"
        ))
    };
    let jump = src("");
    let slide = src(" glide 0.4");
    let start_of_second = |x: &[f32]| crossings(&span(x, 1.0, 1.1));
    assert!(start_of_second(&jump) > 1.8 * start_of_second(&slide));
}

#[test]
fn effect_order_changes_the_sound() {
    // Plegar y luego filtrar deja un sonido oscuro; filtrar y luego plegar
    // vuelve a crear agudos.
    let fold_then_lpf = note("synth saw fold 0.8 lpf 400");
    let lpf_then_fold = note("synth saw lpf 400 fold 0.8");
    let a = brightness(&span(&fold_then_lpf, 0.2, 1.0));
    let b = brightness(&span(&lpf_then_fold, 0.2, 1.0));
    assert!(b > 1.5 * a, "el orden importa: {b} > {a}");
}

#[test]
fn chop_cuts_every_sixteenth() {
    // A 120 bpm una semicorchea son 125 ms: la segunda mitad baja.
    let out = note("synth saw chop 1");
    let on = rms(&span(&out, 0.5, 0.56));
    let off = rms(&span(&out, 0.567, 0.62));
    assert!(on > 10.0 * off.max(1e-6), "{on} {off}");
}

#[test]
fn width_zero_is_mono() {
    let out = note("synth saw voices 5 detune 0.5 width 0");
    let l = left(&out);
    let r = right(&out);
    let side: f32 = l
        .iter()
        .zip(&r)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f32::max);
    assert!(side < 1e-4, "{side}");
}

#[test]
fn each_track_has_its_own_delay_time() {
    // Un golpe seco y su eco: con `tiempo 1` llega un tiempo después (0,5 s);
    // con `tiempo 0.25`, a la semicorchea.
    let echo = |eco: &str| {
        render_src(&format!(
            "bpm 120\nlength 2\nh = hat delay 1 feedback 0 {eco}\nh x...............\n"
        ))
    };
    let long = echo("tiempo 1");
    let short = echo("tiempo 0.25");
    let around = |x: &[f32], t: f64| rms(&span(x, t, t + 0.03));
    assert!(around(&long, 0.5) > 5.0 * around(&long, 0.125).max(1e-6));
    assert!(around(&short, 0.125) > 5.0 * around(&short, 0.5).max(1e-6));
}

#[test]
fn a_bigger_room_rings_longer() {
    let room = |sala: &str| {
        render_src(&format!(
            "bpm 120\nlength 1\nh = snare reverb 1 {sala}\nh x...\n"
        ))
    };
    let small = room("sala 0");
    let big = room("sala 1");
    let tail = |x: &[f32]| rms(&span(x, 1.0, 1.8));
    assert!(tail(&big) > 3.0 * tail(&small));
}

#[test]
fn chorus_and_phaser_change_a_sound() {
    let dry = note("synth saw");
    for fx in ["chorus 1", "phaser 1"] {
        let wet = note(&format!("synth saw {fx}"));
        assert_ne!(dry, wet, "{fx}");
        assert!(rms(&span(&wet, 0.2, 1.0)) > 0.02, "{fx} sigue sonando");
    }
}
