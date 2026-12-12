//! La biblioteca de sonidos: kicks, bajos y leads ya ajustados, para
//! probarlos con un clic y añadirlos a la pieza con otro.

/// Un sonido de la biblioteca.
pub struct Sound {
    pub group: &'static str,
    pub name: &'static str,
    pub hint: &'static str,
    /// La declaración, con el nombre de pista delante: `bajo = synth saw…`.
    pub line: &'static str,
    /// Un patrón para oírlo, con la misma pista.
    pub demo: &'static str,
}

pub const SOUNDS: &[Sound] = &[
    Sound {
        group: "Kicks",
        name: "Gabber",
        hint: "seco, grave y distorsionado",
        line: "kick = kick gabber dist 0.85",
        demo: "kick X...x...X...x...",
    },
    Sound {
        group: "Kicks",
        name: "Hardstyle",
        hint: "cola larga y afinada",
        line: "kick = kick hardstyle tune 52",
        demo: "kick X...x...X...x...",
    },
    Sound {
        group: "Kicks",
        name: "Frenchcore",
        hint: "corto y con mucho golpe",
        line: "kick = kick frenchcore dist 0.7",
        demo: "kick X...x...X...x...",
    },
    Sound {
        group: "Kicks",
        name: "Donk",
        hint: "el rebote del hard bass, a contratiempo",
        line: "donk = kick donk gain 0.7 pan 0.15",
        demo: "donk ..x...x...x...x.",
    },
    Sound {
        group: "Percusión",
        name: "Clap",
        hint: "palmada con sala",
        line: "clap = snare clap gain 0.7 reverb 0.35 sala 0.6",
        demo: "clap ....x.......x...",
    },
    Sound {
        group: "Percusión",
        name: "Hat abierto",
        hint: "a contratiempo, se queda sonando",
        line: "abierto = hat open gain 0.4 hpf 6000 decay 0.15",
        demo: "abierto ..x...x...x...x.",
    },
    Sound {
        group: "Graves",
        name: "Bajo sierra",
        hint: "el bajo de siempre, filtrado",
        line: "bajo = synth saw gain 0.5 lpf 900",
        demo: "bajo C1 C1 G0 C1",
    },
    Sound {
        group: "Graves",
        name: "Reese",
        hint: "dos sierras que se mueven, sucio",
        line: "reese = synth reese gain 0.5 dist 0.4 lpf 900 pump 0.7",
        demo: "reese ~ F1 ~ F1 ~ F1 ~ F1",
    },
    Sound {
        group: "Graves",
        name: "Sub",
        hint: "seno grave, se siente más que se oye",
        line: "sub = synth sine gain 0.6 lpf 220",
        demo: "sub C1 ~ C1 ~",
    },
    Sound {
        group: "Leads",
        name: "Supersaw",
        hint: "nueve sierras en una catedral",
        line: "lead = synth saw voices 9 detune 0.45 release 0.45 gain 0.2 hpf 300 reverb 0.45 sala 0.9",
        demo: "lead C5 D#5 G5 D#5 G#5 G5 D#5 D5",
    },
    Sound {
        group: "Leads",
        name: "Hoover",
        hint: "el chillido que cae en picado",
        line: "hoover = synth hoover gain 0.18 lpf 3000 reverb 0.3",
        demo: "hoover C3 ~ ~ ~ G2 ~ ~ ~",
    },
    Sound {
        group: "Leads",
        name: "Acid",
        hint: "una 303 que se abre en cada nota",
        line: "acid = synth acid gain 0.35 lpf 800 res 0.8 env 0.7",
        demo: "acid C2 C3 C2 D#2 C2 G2 C2 A#2",
    },
    Sound {
        group: "Leads",
        name: "Cuadrada",
        hint: "lead hakken, con eco",
        line: "cuadrada = synth square gain 0.28 hpf 400 delay 0.3 reverb 0.2",
        demo: "cuadrada C4 [D#4 D4] G4 [C5 G4]",
    },
];

impl Sound {
    /// El nombre de la pista: lo que va antes del `=`.
    pub fn track(&self) -> &'static str {
        self.line.split('=').next().unwrap_or("").trim()
    }

    /// Una pieza corta para oírlo: con un kick debajo si no es un kick.
    pub fn demo_piece(&self) -> String {
        let bpm = if self.name == "Hardstyle" { 150 } else { 190 };
        let kick = if self.track() == "kick" {
            String::new()
        } else {
            "  kick x...x...x...x...\n".to_string()
        };
        format!(
            "title \"Probando: {}\"\nbpm {bpm}\n\n{}\n\nprueba 4:\n{kick}  {}\n",
            self.name, self.line, self.demo
        )
    }
}

/// Añade la declaración `line` a `source`: tras la última declaración, o
/// tras los ajustes si no hay ninguna. Si el nombre ya está, le pone un
/// número (`bajo2`). Devuelve el texto nuevo y el nombre que quedó.
pub fn insert(source: &str, line: &str) -> (String, String) {
    let (name, rest) = line.split_once('=').unwrap_or((line, ""));
    let name = name.trim();
    let taken = |n: &str| {
        source
            .lines()
            .any(|l| l.split_once('=').is_some_and(|(left, _)| left.trim() == n))
    };
    let mut free = name.to_string();
    let mut n = 2;
    while taken(&free) {
        free = format!("{name}{n}");
        n += 1;
    }
    let line = format!("{free} ={rest}");

    let lines: Vec<&str> = source.lines().collect();
    let is_decl = |l: &str| {
        !l.starts_with(char::is_whitespace)
            && l.split_once('=').is_some_and(|(left, _)| {
                let left = left.trim();
                !left.is_empty() && left.chars().all(|c| c.is_alphanumeric() || c == '_')
            })
    };
    let is_setting = |l: &str| {
        let first = l.split_whitespace().next().unwrap_or("");
        [
            "title", "artist", "bpm", "seed", "import", "length", "swing",
        ]
        .contains(&first)
    };
    let at = lines
        .iter()
        .rposition(|l| is_decl(l))
        .or_else(|| lines.iter().rposition(|l| is_setting(l)))
        .map_or(0, |i| i + 1);
    let mut out: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
    // Tras los ajustes, una línea en blanco antes, como en los ejemplos.
    if at > 0 && !is_decl(lines[at - 1]) {
        out.insert(at, String::new());
        out.insert(at + 1, line);
    } else {
        out.insert(at, line);
    }
    let mut text = out.join("\n");
    if source.ends_with('\n') {
        text.push('\n');
    }
    (text, free)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_plays_on_its_own() {
        for s in SOUNDS {
            if let Err(e) = cicada_core::compile(&s.demo_piece()) {
                panic!("{}: {e:?}", s.name);
            }
        }
    }

    #[test]
    fn insert_goes_with_the_other_sounds_and_never_repeats_a_name() {
        let src = "bpm 190\n\nbajo = synth saw\n\nintro 4:\n  bajo C1\n";
        let (text, name) = insert(src, "lead = synth square");
        assert_eq!(name, "lead");
        assert_eq!(
            text,
            "bpm 190\n\nbajo = synth saw\nlead = synth square\n\nintro 4:\n  bajo C1\n"
        );
        let (text, name) = insert(src, "bajo = synth sine");
        assert_eq!(name, "bajo2");
        assert!(text.contains("bajo2 = synth sine"));
        // Sin declaraciones: tras los ajustes, separada por una línea.
        let (text, _) = insert("bpm 190\nseed 1\n\nintro 4:\n", "sub = synth sine");
        assert_eq!(text, "bpm 190\nseed 1\n\nsub = synth sine\n\nintro 4:\n");
        // Y todo sigue compilando.
        let (text, _) = insert("bpm 190\n\nintro 4:\n  kick x...\n", SOUNDS[6].line);
        assert!(cicada_core::compile(&text).is_ok(), "{text}");
    }
}
