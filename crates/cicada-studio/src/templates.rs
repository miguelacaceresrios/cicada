//! Las plantillas de «Nueva pieza»: una por estilo, con su tempo, su kick y
//! sus secciones, para empezar desde algo que ya suena a lo que buscas.

/// Una plantilla: su nombre, una línea de qué trae y el código.
pub struct Template {
    pub name: &'static str,
    pub hint: &'static str,
    pub code: &'static str,
}

pub const TEMPLATES: &[Template] = &[
    Template {
        name: "Gabber",
        hint: "190 bpm · kick distorsionado y un bajo que empuja",
        code: "\
title \"Nueva pieza\"
bpm 190
seed 1

kick = kick gabber dist 0.85
bajo = synth saw gain 0.5 lpf 900

hat x?x?x?x?x?x?x?x? gain 0.5

intro 4:
  energy 0.3
  kick x...x...x...x...

build 4:
  energy 0.6
  kick  x...x...x...x...
  snare ....x.......[xx]x
  bajo  C1 ~ C1 ~

drop 8:
  energy 1
  kick  X...x...X...x...
  snare ....x.......x...
  bajo  C1 C1 G0 C1
",
    },
    Template {
        name: "Hakken",
        hint: "200 bpm · rápido, oscuro, con un lead que corta",
        code: "\
title \"Nueva pieza\"
bpm 200
seed 2

kick = kick gabber dist 0.95 tune 45
bajo = synth saw gain 0.45 lpf 800
lead = synth square gain 0.28 hpf 400 delay 0.3 reverb 0.2

hat x?x?x?x?x?x?x?x? gain 0.55 pan 0.3

intro 8:
  energy 0.3
  kick x...x...x...x...

build 8:
  energy 0.65
  kick  x...x...x...x...
  snare ....x.......[xx]x gain 0.8
  bajo  C1 ~ C1 ~

drop 16:
  energy 1
  kick  X...x...X...x...
  snare ....x.......x... gain 0.8
  bajo  C1 C1 G0 C1 dist 0.3
  lead  C4 [D#4 D4] G4 [C5 G4]

break 4:
  energy 0.2
  lead C4 ~ G3 ~
",
    },
    Template {
        name: "Hardstyle",
        hint: "150 bpm · kick largo y afinado, supersaw en una catedral",
        code: "\
title \"Nueva pieza\"
bpm 150
seed 3

kick = kick hardstyle tune 52
clap = snare clap gain 0.7 reverb 0.35 sala 0.6
lead = synth saw voices 9 detune 0.45 release 0.45 gain 0.2 hpf 300 reverb 0.45 sala 0.9
bajo = synth saw decay 0.12 gain 0.45 lpf 700 pump 0.8

intro 8:
  energy 0.3
  lead C4 ~ ~ ~ G4 ~ ~ ~

build 8:
  energy 0.65
  kick x...x...x...x...
  clap ....x.......x...
  lead C5 D#5 G5 D#5 C5 D#5 [G5 A#5] G5

drop 16:
  energy 1
  kick X...x...X...x...
  clap ....x.......x...
  bajo ~ C2 C2 ~ ~ C2 C2 ~
  lead C5 D#5 G5 D#5 G#5 G5 D#5 D5

break 8:
  energy 0.25
  lead C5 ~ ~ ~ D#5 ~ D5 ~
",
    },
    Template {
        name: "Frenchcore",
        hint: "200 bpm · kick corto con golpe y un bajo a contratiempo",
        code: "\
title \"Nueva pieza\"
bpm 200
seed 4

kick = kick frenchcore dist 0.7
bajo = synth reese gain 0.45 dist 0.3 lpf 1200
lead = synth saw voices 5 detune 0.3 gain 0.22 hpf 400 reverb 0.3

hat ..x...x...x...x. gain 0.45

intro 8:
  energy 0.3
  kick x...x...x...x...

build 8:
  energy 0.65
  kick  x...x...x...x...
  snare ....x.......x..[xx]
  bajo  ~ F1 ~ F1

drop 16:
  energy 1
  kick  X...x...X...x...
  bajo  ~ F1 ~ F1 ~ G#1 ~ D#1
  lead  F4 G#4 C5 G#4 [F4 G4] G#4 C5 D#5
",
    },
    Template {
        name: "En blanco",
        hint: "solo el tempo, para empezar de cero",
        code: "\
title \"Nueva pieza\"
bpm 190
seed 1

intro 4:
  kick x...x...x...x...
",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_template_compiles() {
        for t in TEMPLATES {
            if let Err(e) = cicada_core::compile(t.code) {
                panic!("{}: {e:?}", t.name);
            }
        }
    }
}
