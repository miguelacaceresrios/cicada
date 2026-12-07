//! `visual drop:`: fondos armados paso a paso, a la manera de Hydra.

use cicada_core::chain::{Op, Source, Value};
use cicada_core::compile;
use cicada_core::visual::{Color, Scene};

fn errors(src: &str) -> Vec<String> {
    compile(src)
        .err()
        .unwrap_or_default()
        .into_iter()
        .map(|d| d.message)
        .collect()
}

#[test]
fn a_chain_reads_line_by_line() {
    let src = "\
visual drop:
  rayas 30
  caleido [4 6 8]
  gira kick*0.2
  suma ruido 0.3
  color violeta
drop 2:
  kick x...
";
    let p = compile(src).unwrap();
    let chain = p.sections[0].chain.as_ref().unwrap();
    assert_eq!(chain.source, Source::Rayas);
    // Lo que no se escribe toma su valor por defecto.
    assert_eq!(chain.args, [Value::Fixed(30.0), Value::Fixed(0.1)]);
    let ops: Vec<Op> = chain.steps.iter().map(|s| s.op).collect();
    assert_eq!(ops, [Op::Caleido, Op::Gira, Op::Suma, Op::Color]);
    assert_eq!(chain.steps[0].args[0], Value::Steps(vec![4.0, 6.0, 8.0]));
    assert_eq!(
        chain.steps[1].args[0],
        Value::Track {
            track: 0,
            scale: 0.2
        }
    );
    assert_eq!(chain.steps[2].source, Some(Source::Ruido));
    assert_eq!(chain.steps[3].color, Some(Color::Violeta));
}

#[test]
fn any_background_can_start_a_chain() {
    let p = compile("visual todo:\n  portal\n  tono 0.2\nkick x\n").unwrap();
    let chain = p.sections[0].chain.as_ref().unwrap();
    assert_eq!(chain.source, Source::Fondo(Scene::Portal));
}

#[test]
fn the_most_specific_background_wins() {
    let src = "\
ver rayos
visual todo:
  flor
visual drop:
  rayas
intro 1:
  ver niebla
  kick x
drop 1:
  kick x
break 1:
  kick x
";
    let p = compile(src).unwrap();
    let [intro, drop, brk] = &p.sections[..] else {
        panic!()
    };
    // La sección misma, después su cadena, después la de toda la pieza.
    assert_eq!(intro.backdrop.unwrap().scene, Scene::Niebla);
    assert!(intro.chain.is_none());
    assert_eq!(drop.chain.as_ref().unwrap().source, Source::Rayas);
    assert_eq!(
        brk.chain.as_ref().unwrap().source,
        Source::Fondo(Scene::Flor)
    );
}

#[test]
fn chains_do_not_change_the_sound() {
    let plain = compile("drop 2:\n  kick x...\n").unwrap();
    let seen = compile("visual drop:\n  rayas\n  eco 0.9\ndrop 2:\n  kick x...\n").unwrap();
    assert!(plain.sounds_like(&seen));
}

#[test]
fn mistakes_say_what_to_write() {
    let section = "drop 2:\n  kick x\n";
    let cases = [
        ("visual drop:\n  gira 1\n", "`gira` no es una fuente"),
        (
            "visual drp:\n  rayas\n",
            "no hay ninguna sección llamada `drp`",
        ),
        (
            "visual drop:\n  rayas 1 2 3\n",
            "`rayas` lleva como mucho 2 valores: frecuencia y velocidad",
        ),
        (
            "visual drop:\n  rayas\n  suma\n",
            "`suma` necesita otra fuente",
        ),
        (
            "visual drop:\n  rayas\n  gira violeta\n",
            "`violeta` no es un número ni una pista",
        ),
        (
            "visual drop:\n  rayas\n  portal\n",
            "no conozco el paso `portal`",
        ),
        (
            "visual drop:\n  rayas\n  invierte 2\n",
            "`invierte` no lleva valores",
        ),
        (
            "visual drop:\n  rayas\n  caleido [4 x]\n",
            "dentro de `[ ]` solo van números",
        ),
    ];
    for (chain, message) in cases {
        assert_eq!(errors(&format!("{chain}{section}")), [message], "{chain}");
    }
}
