//! El vocabulario dice lo mismo que el compilador: los rangos que enseña la
//! ayuda (y que respeta el ajuste de números de Studio) son los que acepta.

use cicada_core::compile;
use cicada_core::words::{Kind, WORDS};

/// Una pieza mínima con `word value` donde le toca.
fn piece(word: &str, kind: Kind, value: f64) -> String {
    match (kind, word) {
        // 10000 ciclos a 120 bpm pasan de la hora que puede durar una pieza.
        (Kind::Setting, "length") => format!("bpm 1000\nlength {value}\nkick x...\n"),
        (Kind::Setting, _) => format!("{word} {value}\nkick x...\n"),
        (Kind::Section, _) => format!("drop 4:\n  {word} {value}\n  kick x...\n"),
        (Kind::Sample, _) => format!("t = sample \"t.wav\" {word} {value}\nt x\n"),
        (_, "tune") => format!("k = kick {word} {value}\nk x\n"),
        _ => format!("b = synth saw {word} {value}\nb C1\n"),
    }
}

#[test]
fn ranges_match_the_compiler() {
    let mut checked = 0;
    for w in WORDS {
        let Some((min, max)) = w.range else { continue };
        // `hasta` depende de `desde`: su mínimo es «después de desde».
        if w.word == "hasta" {
            continue;
        }
        let outside = if w.integer { 1.0 } else { 0.01 };
        let mut ok = vec![min];
        let mut bad = vec![min - outside];
        if max.is_finite() {
            ok.push(max);
            bad.push(max + outside);
        }
        for value in ok {
            let src = piece(w.word, w.kind, value);
            assert!(
                compile(&src).is_ok(),
                "`{} {value}` debería valer:\n{src}{:?}",
                w.word,
                compile(&src).err()
            );
        }
        for value in bad {
            let src = piece(w.word, w.kind, value);
            let errors =
                compile(&src).expect_err(&format!("`{} {value}` no debería valer", w.word));
            assert!(
                errors.iter().any(|d| d.message.contains(w.word)),
                "el error de `{} {value}` no lo nombra: {:?}",
                w.word,
                errors.iter().map(|d| &d.message).collect::<Vec<_>>()
            );
        }
        checked += 1;
    }
    assert!(checked > 30, "solo se comprobaron {checked} rangos");
}
