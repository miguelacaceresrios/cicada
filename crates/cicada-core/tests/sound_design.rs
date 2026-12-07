//! Estilos, forma del sonido y efectos nuevos: qué acepta el lenguaje y
//! qué explica cuando algo no vale.

use cicada_core::{Effect, Sound, Style, Wave, compile};

fn errors(src: &str) -> Vec<String> {
    compile(src)
        .err()
        .unwrap_or_default()
        .into_iter()
        .map(|d| d.message)
        .collect()
}

#[test]
fn drums_take_a_style() {
    let p = compile(
        "k = kick hardstyle\nc = snare clap\nh = hat open gain 0.5\nk x...\nc ..x.\nh .x.x\n",
    )
    .unwrap();
    assert_eq!(p.tracks[0].tone.style, Some(Style::Hardstyle));
    assert_eq!(p.tracks[1].tone.style, Some(Style::Clap));
    assert_eq!(p.tracks[2].tone.style, Some(Style::Open));
    assert_eq!(p.tracks[2].params.gain, 0.5);
}

#[test]
fn an_unknown_style_says_which_exist() {
    let e = errors("k = kick dubstep\nk x...\n");
    assert_eq!(e, ["`kick` no tiene el estilo `dubstep`"]);
    let d = compile("h = hat clap\nh x...\n").unwrap_err();
    assert_eq!(d[0].help.as_deref(), Some("usa open"));
}

#[test]
fn new_waves_parse() {
    for (name, wave) in [
        ("triangle", Wave::Triangle),
        ("pulse", Wave::Pulse),
        ("noise", Wave::Noise),
        ("hoover", Wave::Hoover),
        ("reese", Wave::Reese),
        ("acid", Wave::Acid),
    ] {
        let p = compile(&format!("s = synth {name}\ns C3\n")).unwrap();
        assert_eq!(p.tracks[0].sound, Sound::Synth(wave), "{name}");
    }
}

#[test]
fn tone_modifiers_shape_a_synth() {
    let p = compile(
        "lead = synth saw attack 0.01 decay 0.2 sustain 0.3 release 0.5 voices 7 detune 0.4 glide 0.05\nlead C4\n",
    )
    .unwrap();
    let t = &p.tracks[0].tone;
    assert_eq!(
        (t.attack, t.decay, t.sustain, t.release),
        (Some(0.01), Some(0.2), Some(0.3), Some(0.5))
    );
    assert_eq!((t.voices, t.detune, t.glide), (7, 0.4, 0.05));
}

#[test]
fn tone_modifiers_only_where_they_make_sense() {
    assert_eq!(
        errors("s = synth saw tune 60\ns C3\n"),
        ["`tune` solo vale en un kick, snare o hat"]
    );
    assert_eq!(
        errors("k = kick voices 3\nk x...\n"),
        ["`voices` solo vale en un synth"]
    );
    assert_eq!(
        errors("s = synth saw\ns C3 attack 0.2\n"),
        ["`attack` se aplica a toda la pista, no a una línea"]
    );
    assert_eq!(
        errors("s = synth saw voices 2.5\ns C3\n"),
        ["`voices` debe ser un entero entre 1 y 9"]
    );
}

#[test]
fn effects_keep_the_order_they_were_written_in() {
    let p = compile("s = synth saw fold 0.5 lpf 800 chorus 0.3 res 0.4\ns C3\n").unwrap();
    let fx = &p.tracks[0].fx;
    assert_eq!(fx.order, [Effect::Fold, Effect::Lpf, Effect::Chorus]);
    assert_eq!(fx.res, 0.4);
    assert_eq!(fx.describe(), "fold 0.5 lpf 800 chorus 0.3 res 0.4");

    let q = compile("s = synth saw lpf 800 fold 0.5\ns C3\n").unwrap();
    assert_eq!(q.tracks[0].fx.order, [Effect::Lpf, Effect::Fold]);
}

#[test]
fn delay_and_reverb_have_their_own_settings() {
    let p = compile("s = synth saw delay 0.4 tiempo 0.75 feedback 0.6 reverb 0.3 sala 0.9\ns C3\n")
        .unwrap();
    let fx = &p.tracks[0].fx;
    assert_eq!(
        (fx.tiempo, fx.feedback, fx.sala),
        (Some(0.75), Some(0.6), Some(0.9))
    );
    assert_eq!(
        errors("s = synth saw delay 0.3 feedback 1\ns C3\n"),
        ["`feedback` debe ser un número entre 0 y 0.95"]
    );
}
