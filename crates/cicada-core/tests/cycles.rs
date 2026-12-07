//! `< >`: un elemento distinto en cada ciclo. `ciclos`: un sample que llena
//! justos tantos ciclos de la pieza.

use cicada_core::{EventKind, Rational, Sound, compile};

fn errors(src: &str) -> Vec<String> {
    compile(src)
        .err()
        .unwrap_or_default()
        .into_iter()
        .map(|d| d.message)
        .collect()
}

/// Los trozos que suenan en cada ciclo, por orden.
fn slices_per_cycle(src: &str, cycles: i64) -> Vec<Vec<u8>> {
    let p = compile(src).unwrap();
    (0..cycles)
        .map(|c| {
            p.query(Rational::int(c), Rational::int(c + 1))
                .into_iter()
                .filter_map(|e| match e.kind {
                    EventKind::Slice { index } => Some(index),
                    _ => None,
                })
                .collect()
        })
        .collect()
}

#[test]
fn each_cycle_takes_the_next_element() {
    let src = "t = sample \"t.wav\" trozos 4\nlength 6\nt <0 1 2 3>\n";
    assert_eq!(
        slices_per_cycle(src, 6),
        [vec![0], vec![1], vec![2], vec![3], vec![0], vec![1]]
    );
}

#[test]
fn an_alternation_is_one_step_of_its_line() {
    // `0 <1 2>`: dos pasos; el segundo cambia de ciclo en ciclo.
    let src = "t = sample \"t.wav\" trozos 4\nlength 2\nt 0 <1 2>\n";
    assert_eq!(slices_per_cycle(src, 2), [vec![0, 1], vec![0, 2]]);
}

#[test]
fn nested_alternations_take_turns() {
    let src = "t = sample \"t.wav\" trozos 4\nlength 4\nt <0 <1 2>>\n";
    assert_eq!(
        slices_per_cycle(src, 4),
        [vec![0], vec![1], vec![0], vec![2]]
    );
}

#[test]
fn words_inside_are_whole_bars() {
    // `<x... x.x.>`: un compás con un golpe y otro con dos.
    let p = compile("length 2\nkick <x... x.x.>\n").unwrap();
    let count = |c| p.query(Rational::int(c), Rational::int(c + 1)).len();
    assert_eq!((count(0), count(1)), (1, 2));
}

#[test]
fn alternation_restarts_with_each_section() {
    let src = "t = sample \"t.wav\" trozos 4\na 2:\n  t <0 1 2 3>\nb 2:\n  t <0 1 2 3>\n";
    assert_eq!(
        slices_per_cycle(src, 4),
        [vec![0], vec![1], vec![0], vec![1]]
    );
}

#[test]
fn alternation_errors_are_clear() {
    assert_eq!(errors("kick <x... x.x.\n"), ["falta cerrar este `<`"]);
    assert_eq!(errors("kick x...>\n"), ["`>` sin su `<`"]);
    assert_eq!(errors("kick <>\n"), ["`< >` vacío"]);
}

#[test]
fn ciclos_fills_exactly_that_many_cycles() {
    let p = compile(
        "bpm 140\nrain = sample \"rain.m4a\" desde 68.34 hasta 94.92 ciclos 16 trozos 16\nrain <0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15>\n",
    )
    .unwrap();
    let Sound::Sample(s) = &p.tracks[0].sound else {
        panic!()
    };
    assert_eq!(s.cycles, Some(16.0));
    let fragment = 94.92 - 68.34;
    let rate = s.rate_in(140.0, fragment, p.seconds_per_cycle());
    // El tramo dura 16 ciclos justos al ritmo de la pieza.
    let played = fragment / rate;
    assert!((played - 16.0 * p.seconds_per_cycle()).abs() < 1e-9);
    assert_eq!(
        errors("s = sample \"a.wav\" ciclos 0\ns x\n"),
        ["`ciclos` debe ser un número de ciclos entre 0.25 y 256"]
    );
}
