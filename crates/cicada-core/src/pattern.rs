//! Motor de patrones. Un patrón se aplana una sola vez en "slots" dentro de
//! un ciclo; consultar cualquier rango de tiempo es luego una operación pura.

use crate::ast::{Atom, Step};
use crate::diag::Pos;
use crate::time::Rational;

/// Un paso ya resuelto: dónde empieza dentro del ciclo y cuánto dura, ambos
/// como fracción de ciclo.
#[derive(Clone, Debug, PartialEq)]
pub struct Slot {
    pub offset: Rational,
    pub duration: Rational,
    pub atom: Atom,
    /// El carácter o la nota del código que genera este paso.
    pub src: Pos,
}

/// Reparte los pasos a lo largo de un ciclo. Los silencios no generan slots.
pub fn flatten(steps: &[Step]) -> Vec<Slot> {
    flatten_at(steps, 0)
}

/// Los pasos del ciclo `cycle`: cada `< >` elige su elemento según el ciclo.
pub fn flatten_at(steps: &[Step], cycle: usize) -> Vec<Slot> {
    let mut out = Vec::new();
    sequence(steps, Rational::ZERO, Rational::ONE, cycle, &mut out);
    out
}

/// Cada cuántos ciclos se repite el patrón entero: el mínimo común múltiplo
/// de sus `< >`. 1 si no tiene ninguno.
pub fn period(steps: &[Step]) -> usize {
    fn lcm(a: usize, b: usize) -> usize {
        fn gcd(a: usize, b: usize) -> usize {
            if b == 0 { a } else { gcd(b, a % b) }
        }
        a / gcd(a, b) * b
    }
    steps.iter().fold(1, |acc, s| {
        let inner = match s {
            Step::Atom(_) => 1,
            Step::Group(inner) => period(inner),
            Step::Repeat(inner, _) => period(std::slice::from_ref(inner)),
            // Lo de dentro avanza una vez por vuelta entera de fuera.
            Step::Alt(options) => (options.len() * period(options)).min(MAX_PERIOD + 1),
        };
        lcm(acc, inner).min(MAX_PERIOD + 1)
    })
}

/// Lo más largo que puede tardar un patrón en repetirse.
pub const MAX_PERIOD: usize = 256;

fn sequence(steps: &[Step], start: Rational, span: Rational, cycle: usize, out: &mut Vec<Slot>) {
    let width = span / Rational::int(steps.len() as i64);
    for (i, s) in steps.iter().enumerate() {
        step(
            s,
            start + width * Rational::int(i as i64),
            width,
            cycle,
            out,
        );
    }
}

fn step(s: &Step, start: Rational, width: Rational, cycle: usize, out: &mut Vec<Slot>) {
    match s {
        Step::Atom(a) if a.value == Atom::Rest => {}
        Step::Atom(a) => out.push(Slot {
            offset: start,
            duration: width,
            atom: a.value,
            src: a.pos,
        }),
        Step::Group(inner) => sequence(inner, start, width, cycle, out),
        Step::Repeat(inner, n) => {
            let sub = width / Rational::int(*n as i64);
            for k in 0..*n {
                step(
                    inner,
                    start + sub * Rational::int(k as i64),
                    sub,
                    cycle,
                    out,
                );
            }
        }
        Step::Alt(options) => {
            let chosen = &options[cycle % options.len()];
            // Lo de dentro alterna a su ritmo: `<a <b c>>` es a b a c.
            step(chosen, start, width, cycle / options.len(), out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::Item;
    use crate::parser::parse;

    fn slots(pattern: &str) -> Vec<(Rational, Rational)> {
        let file = parse(&format!("kick {pattern}")).unwrap();
        let Item::Pattern(line) = &file.items[0] else {
            panic!()
        };
        flatten(&line.steps)
            .into_iter()
            .map(|s| (s.offset, s.duration))
            .collect()
    }

    fn r(n: i64, d: i64) -> Rational {
        Rational::new(n, d)
    }

    #[test]
    fn steps_split_the_cycle() {
        assert_eq!(slots("x.x."), vec![(r(0, 1), r(1, 4)), (r(1, 2), r(1, 4))]);
    }

    #[test]
    fn groups_subdivide_one_step() {
        assert_eq!(
            slots("x [x x]"),
            vec![(r(0, 1), r(1, 2)), (r(1, 2), r(1, 4)), (r(3, 4), r(1, 4))]
        );
    }

    #[test]
    fn repeat_inside_step() {
        assert_eq!(
            slots("x*3 ."),
            vec![(r(0, 1), r(1, 6)), (r(1, 6), r(1, 6)), (r(1, 3), r(1, 6))]
        );
    }
}
