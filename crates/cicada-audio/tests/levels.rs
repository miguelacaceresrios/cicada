//! Los medidores de Studio: cuánto suena cada pista en cada momento.

use std::path::Path;

use cicada_audio::{LEVEL_RATE, render, render_measured};

fn measured(src: &str) -> (Vec<f32>, cicada_audio::Levels, f64) {
    let p = cicada_core::compile(src).unwrap();
    let (audio, levels) = render_measured(&p, 44_100, Path::new(".")).unwrap();
    (audio, levels, p.seconds_per_cycle())
}

#[test]
fn measuring_does_not_change_the_sound() {
    let src = "bpm 150\nbajo = synth saw gain 0.5\nkick x...x...\nbajo C2 ~ G1 ~\n";
    let p = cicada_core::compile(src).unwrap();
    let plain = render(&p, 44_100, Path::new(".")).unwrap();
    let (audio, _, _) = measured(src);
    assert_eq!(plain, audio);
}

#[test]
fn each_track_has_its_own_level() {
    // El kick en el primer medio ciclo, el hat solo en el segundo.
    let (_, levels, spc) = measured("bpm 120\nlength 1\nkick x.......\nhat  ....x...\n");
    assert_eq!(levels.tracks.len(), 2);
    let quarter = spc / 4.0;
    assert!(
        levels.at(0, quarter * 0.3) > 0.1,
        "el kick suena al empezar"
    );
    assert!(levels.at(1, quarter * 0.3) < 1e-4, "el hat aún no");
    assert!(
        levels.at(1, quarter * 2.2) > 0.01,
        "el hat suena en su golpe"
    );
    // Una ventana cada 1 / LEVEL_RATE segundos durante toda la pieza.
    assert!(levels.tracks[0].len() as f64 >= spc * LEVEL_RATE * 0.99);
}

#[test]
fn gain_moves_the_meter() {
    let at = |gain: &str| {
        let (_, levels, _) = measured(&format!("length 1\nk = kick gain {gain}\nk x...\n"));
        levels.at(0, 0.02)
    };
    let (loud, quiet) = (at("1"), at("0.5"));
    assert!((quiet / loud - 0.5).abs() < 0.02, "{quiet} / {loud}");
}
