//! Samples: un tramo de un tema, troceado y a otro tempo.

use cicada_core::{EventKind, Rational, Sample, Sound, compile};

fn errors(src: &str) -> Vec<String> {
    compile(src)
        .err()
        .unwrap_or_default()
        .into_iter()
        .map(|d| d.message)
        .collect()
}

#[test]
fn a_sample_says_which_part_sounds() {
    let p = compile(
        "bpm 190\ntema = sample \"sonidos/tema.mp3\" desde 62.5 hasta 70 trozos 8 bpm 128 velocidad 1.1\ntema 0 1\n",
    )
    .unwrap();
    let Sound::Sample(sample) = &p.tracks[0].sound else {
        panic!()
    };
    assert_eq!(
        *sample,
        Sample {
            path: "sonidos/tema.mp3".into(),
            from: 62.5,
            to: Some(70.0),
            slices: 8,
            bpm: Some(128.0),
            speed: 1.1,
            cycles: None,
        }
    );
    // `bpm` dentro de la declaración no toca el tempo de la pieza.
    assert_eq!(p.bpm, 190.0);
    assert!((sample.rate(190.0) - 1.1 * 190.0 / 128.0).abs() < 1e-9);
}

#[test]
fn numbers_play_slices() {
    let p = compile("voz = sample \"v.wav\" trozos 4\nvoz 0 3 [1 2] ~\nlength 1\n").unwrap();
    let events: Vec<(Rational, EventKind)> = p
        .query(Rational::ZERO, Rational::ONE)
        .into_iter()
        .map(|e| (e.start, e.kind))
        .collect();
    assert_eq!(
        events,
        [
            (Rational::ZERO, EventKind::Slice { index: 0 }),
            (Rational::new(1, 4), EventKind::Slice { index: 3 }),
            (Rational::new(1, 2), EventKind::Slice { index: 1 }),
            (Rational::new(5, 8), EventKind::Slice { index: 2 }),
        ]
    );
}

#[test]
fn a_sample_can_play_hits_and_notes() {
    assert!(compile("voz = sample \"v.wav\"\nvoz x.X?\n").is_ok());
    assert!(compile("voz = sample \"v.wav\"\nvoz C4 G4\n").is_ok());
}

#[test]
fn mistakes_say_what_to_write() {
    let cases = [
        (
            "bajo = synth saw\nbajo 0 1\n",
            "`bajo` no es un sample: no tiene trozos",
        ),
        (
            "voz = sample \"v.wav\"\nvoz 0 1\n",
            "`voz` no está troceado",
        ),
        (
            "voz = sample \"v.wav\" trozos 4\nvoz 0 4\n",
            "`voz` tiene 4 trozos: del 0 al 3",
        ),
        (
            "voz = sample \"v.wav\" trozos 4\nvoz 0 C4\n",
            "el patrón de `voz` mezcla trozos y notas",
        ),
        (
            "bajo = synth saw trozos 4\nbajo C1\n",
            "`trozos` solo vale en un sample",
        ),
        (
            "voz = sample \"v.wav\"\nvoz x trozos 4\n",
            "`trozos` se aplica al sample entero, no a una línea",
        ),
        (
            "voz = sample \"v.wav\" desde 10 hasta 5\nvoz x\n",
            "`hasta` debe ir después de `desde`",
        ),
        (
            "voz = sample \"v.wav\" trozos 100\nvoz x\n",
            "`trozos` debe ser un entero entre 1 y 64",
        ),
        (
            "voz = sample \"v.wav\" velocidad 9\nvoz x\n",
            "`velocidad` debe ser un número entre 0.25 y 4",
        ),
        (
            "voz = sample \"v.wav\" trozos 4\nvoz 1.5\n",
            "`1.5` no es un trozo",
        ),
    ];
    for (src, message) in cases {
        assert_eq!(errors(src), [message], "{src}");
    }
}
