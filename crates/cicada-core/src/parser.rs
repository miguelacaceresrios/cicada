//! Texto → AST. Cada línea se clasifica por su forma:
//!
//! ```text
//! bpm 195                    ajuste
//! bass = synth saw gain 0.8  sonido
//! drop 16:                   sección (el cuerpo va indentado)
//! kick x.x.x.x. dist 0.8     patrón
//! ```

use crate::ast::*;
use crate::diag::{Diagnostic, Pos, Spanned};
use crate::lexer::{Line, TokKind, Token, lex};
use crate::note::parse_note;
use crate::visual::is_visual_word;
use crate::words;

pub const SETTINGS: &[&str] = &["bpm", "seed", "beats", "length", "master"];
/// Datos de la pieza: van entre comillas y acaban en la cabecera del vídeo.
pub const META: &[&str] = &["title", "artist"];
/// Trae los sonidos de otro archivo.
pub const IMPORT: &str = "import";
/// Dice cómo se ve una pista o una sección: `ver kick onda roja`.
pub const VISUAL: &str = "ver";
/// Agrupa líneas de `ver` sin repetir la palabra: `visual:`.
pub const VISUAL_BLOCK: &str = "visual";
/// Modificadores de voz: valen tanto en la declaración de un sonido como en
/// una línea de patrón, donde afectan solo a esa línea.
pub const VOICE_MODIFIERS: &[&str] = &["gain", "dist", "pan", "prob"];
/// Modificadores de efectos: solo en la declaración de la pista, porque
/// actúan sobre toda su cadena y no sobre un golpe suelto.
pub const FX_MODIFIERS: &[&str] = &[
    "lpf", "hpf", "res", "delay", "tiempo", "feedback", "reverb", "sala", "crush", "pump", "fold",
    "chorus", "phaser", "chop", "width",
];
/// La forma del sonido: cómo entra, cuánto dura y de qué está hecho. Solo en
/// la declaración, como los efectos.
pub const TONE_MODIFIERS: &[&str] = &[
    "attack", "decay", "sustain", "release", "tune", "voices", "detune", "glide", "env",
];
/// Modificadores de sample: qué parte del archivo suena y a qué velocidad.
/// Solo en la declaración de un `sample`.
pub const SAMPLE_MODIFIERS: &[&str] = &["desde", "hasta", "trozos", "bpm", "velocidad", "ciclos"];

pub fn is_modifier(name: &str) -> bool {
    VOICE_MODIFIERS.contains(&name)
        || FX_MODIFIERS.contains(&name)
        || TONE_MODIFIERS.contains(&name)
        || SAMPLE_MODIFIERS.contains(&name)
}

/// Todos los modificadores, por grupos. Sale de las mismas listas que acepta
/// el parser, así que no se queda atrás cuando se añade uno.
fn modifiers_help() -> String {
    [
        ("sonido", VOICE_MODIFIERS),
        ("forma", TONE_MODIFIERS),
        ("efectos", FX_MODIFIERS),
        ("sample", SAMPLE_MODIFIERS),
    ]
    .map(|(group, names)| format!("{group}: {}", names.join(", ")))
    .join(" · ")
}

const PATTERN_HELP: &str = "golpes: x X ? .  ·  notas: C1 F#2 Bb0  ·  trozos: 0 1 2  ·  silencio: ~  ·  un ciclo cada uno: <0 1 2>";

/// Lo más que se puede trocear un sample.
pub const MAX_SLICES: u8 = 64;

/// Sonidos que pueden ir tras el `=` de una declaración.
pub const SOURCES: &[&str] = &["kick", "snare", "hat", "synth", "sample"];

pub fn parse(src: &str) -> Result<File, Vec<Diagnostic>> {
    let (lines, diags) = lex(src);
    let mut p = Parser { lines, i: 0, diags };
    let items = p.items();
    if p.diags.is_empty() {
        Ok(File { items })
    } else {
        Err(p.diags)
    }
}

struct Parser {
    lines: Vec<Line>,
    i: usize,
    diags: Vec<Diagnostic>,
}

/// `None` significa que el error ya quedó registrado en `diags`.
type P<T> = Option<T>;

impl Parser {
    fn error(&mut self, pos: Pos, msg: impl Into<String>) {
        self.diags.push(Diagnostic::new(pos, msg));
    }

    fn error_help(&mut self, pos: Pos, msg: impl Into<String>, help: impl Into<String>) {
        self.diags.push(Diagnostic::new(pos, msg).with_help(help));
    }

    fn next_line(&mut self) -> Option<Line> {
        let line = self.lines.get(self.i).cloned();
        self.i += line.is_some() as usize;
        line
    }

    fn next_is_indented(&self) -> bool {
        self.lines.get(self.i).is_some_and(|l| l.indent > 0)
    }

    fn items(&mut self) -> Vec<Item> {
        let mut items = Vec::new();
        while let Some(line) = self.next_line() {
            if line.indent > 0 {
                self.error_help(
                    line.tokens[0].pos,
                    "indentación inesperada",
                    "solo el contenido de una sección va indentado",
                );
                continue;
            }
            if let [first, colon] = line.tokens.as_slice()
                && first.kind == TokKind::Word(VISUAL_BLOCK.into())
                && colon.kind == TokKind::Colon
            {
                let lines = self.visual_block();
                items.extend(lines.into_iter().map(Item::Visual));
                continue;
            }
            if let [first, target, colon] = line.tokens.as_slice()
                && first.kind == TokKind::Word(VISUAL_BLOCK.into())
                && colon.kind == TokKind::Colon
            {
                if let Some(target) = self.word(target, "se esperaba el nombre de una sección") {
                    let lines = self.chain_block();
                    items.push(Item::Chain(ChainDecl { target, lines }));
                }
                continue;
            }
            if let Some(item) = self.item(&line) {
                items.push(item);
            }
        }
        items
    }

    fn item(&mut self, line: &Line) -> P<Item> {
        let toks = &line.tokens;
        if toks.last().map(|t| &t.kind) == Some(&TokKind::Colon) {
            return self.section(line).map(Item::Section);
        }
        if toks.get(1).map(|t| &t.kind) == Some(&TokKind::Eq) {
            return self.sound(line).map(Item::Sound);
        }
        let head = self.word(
            &toks[0],
            "se esperaba un ajuste, un sonido, una sección o una pista",
        )?;
        if head.value == VISUAL {
            return self.visual(&toks[0], &toks[1..]).map(Item::Visual);
        }
        self.check_common_slips(line, &head)?;
        if SETTINGS.contains(&head.value.as_str()) {
            let value = self.single_number(line, &head)?;
            return Some(Item::Setting { name: head, value });
        }
        if META.contains(&head.value.as_str()) {
            let value = self.single_string(line, &head)?;
            return Some(Item::Meta { name: head, value });
        }
        if head.value == IMPORT {
            return self.single_string(line, &head).map(Item::Import);
        }
        self.pattern(head, &toks[1..]).map(Item::Pattern)
    }

    /// Errores frecuentes que, sin un aviso a medida, acaban en un mensaje
    /// genérico sobre patrones que no ayuda a nadie.
    fn check_common_slips(&mut self, line: &Line, head: &Spanned<String>) -> P<()> {
        let name = &head.value;
        let lower = name.to_lowercase();

        // `BPM 200`: la palabra existe, pero en mayúsculas.
        if lower != *name
            && (SETTINGS.contains(&lower.as_str())
                || META.contains(&lower.as_str())
                || lower == IMPORT)
        {
            self.error_help(
                head.pos,
                format!("`{name}` no existe"),
                format!("los ajustes van en minúscula: `{lower}`"),
            );
            return None;
        }

        // `energy` suelto se parece a una cabecera sin dos puntos, pero el
        // error es otro.
        if name == "energy" {
            self.error_help(
                head.pos,
                "`energy` solo vale dentro de una sección",
                "ponlo indentado bajo una cabecera como `drop 16:`",
            );
            return None;
        }

        // `drop 8` sin los dos puntos se parece a tocar el trozo 8 de una
        // pista `drop`: lo distingue el análisis, que sabe qué pistas hay.

        // `bass synth saw`, sin el `=`.
        if let Some(TokKind::Word(second)) = line.tokens.get(1).map(|t| &t.kind)
            && SOURCES.contains(&second.as_str())
        {
            self.error_help(
                head.pos.after(),
                format!("falta `=` para darle un sonido a `{name}`"),
                format!("así: `{name} = {second} …`"),
            );
            return None;
        }
        Some(())
    }

    fn word(&mut self, tok: &Token, msg: &str) -> P<Spanned<String>> {
        match &tok.kind {
            TokKind::Word(w) => Some(Spanned {
                value: w.clone(),
                pos: tok.pos,
            }),
            _ => {
                self.error(tok.pos, msg);
                None
            }
        }
    }

    fn number(&mut self, tok: Option<&Token>, prev: &Token, what: &str) -> P<Spanned<f64>> {
        match tok {
            Some(Token {
                kind: TokKind::Number(n),
                pos,
            }) => Some(Spanned {
                value: *n,
                pos: *pos,
            }),
            Some(t) => {
                self.error(t.pos, format!("se esperaba un número para {what}"));
                None
            }
            None => {
                self.error(prev.pos.after(), format!("falta el número de {what}"));
                None
            }
        }
    }

    /// `nombre número` y nada más.
    fn single_number(&mut self, line: &Line, head: &Spanned<String>) -> P<Spanned<f64>> {
        let toks = &line.tokens;
        let value = self.number(toks.get(1), &toks[0], &format!("`{}`", head.value))?;
        if let Some(extra) = toks.get(2) {
            self.error(extra.pos, "sobra texto al final de la línea");
            return None;
        }
        Some(value)
    }

    /// `nombre "texto"` y nada más.
    fn single_string(&mut self, line: &Line, head: &Spanned<String>) -> P<Spanned<String>> {
        let toks = &line.tokens;
        let value = match toks.get(1) {
            Some(Token {
                kind: TokKind::Str(text),
                pos,
            }) => Spanned {
                value: text.clone(),
                pos: *pos,
            },
            Some(t) => {
                self.error_help(
                    t.pos,
                    format!("`{}` necesita un texto entre comillas", head.value),
                    format!("por ejemplo: {} \"Mi track\"", head.value),
                );
                return None;
            }
            None => {
                self.error(
                    toks[0].pos.after(),
                    format!("falta el texto de `{}`", head.value),
                );
                return None;
            }
        };
        if let Some(extra) = toks.get(2) {
            self.error(extra.pos, "sobra texto al final de la línea");
            return None;
        }
        Some(value)
    }

    fn section(&mut self, line: &Line) -> P<SectionDecl> {
        let toks = &line.tokens;
        let header = match toks.as_slice() {
            [name, cycles, _colon] => {
                let name = self.word(name, "se esperaba el nombre de la sección");
                let cycles = self.number(Some(cycles), &toks[0], "ciclos de la sección");
                name.zip(cycles)
            }
            _ => {
                self.error_help(
                    toks[0].pos,
                    "cabecera de sección inválida",
                    "formato: `nombre ciclos:`, por ejemplo `drop 16:`",
                );
                None
            }
        };

        // El cuerpo se consume aunque la cabecera falle, para no arrastrar errores.
        let mut energy = None;
        let mut patterns = Vec::new();
        let mut visuals = Vec::new();
        while self.next_is_indented() {
            let body = self.next_line().unwrap();
            let Some(head) = self.word(&body.tokens[0], "se esperaba `energy` o una pista") else {
                continue;
            };
            if head.value == "energy" {
                energy = self.single_number(&body, &head).or(energy);
            } else if head.value == VISUAL {
                visuals.extend(self.visual(&body.tokens[0], &body.tokens[1..]));
            } else if let Some(p) = self.pattern(head, &body.tokens[1..]) {
                patterns.push(p);
            }
        }

        let (name, cycles) = header?;
        Some(SectionDecl {
            name,
            cycles,
            energy,
            patterns,
            visuals,
        })
    }

    /// El cuerpo de `visual drop:`: un paso de la cadena por línea.
    fn chain_block(&mut self) -> Vec<ChainLine> {
        let mut lines = Vec::new();
        while self.next_is_indented() {
            let body = self.next_line().unwrap();
            let Some(word) = self.word(&body.tokens[0], "se esperaba un paso, como rayas o gira")
            else {
                continue;
            };
            if let Some(args) = self.chain_args(&body.tokens[1..]) {
                lines.push(ChainLine { word, args });
            }
        }
        lines
    }

    /// Los valores de un paso: números, `[4 6 8]`, nombres y `kick*0.2`.
    fn chain_args(&mut self, toks: &[Token]) -> P<Vec<Arg>> {
        let mut args = Vec::new();
        let mut i = 0;
        while let Some(tok) = toks.get(i) {
            i += 1;
            match &tok.kind {
                TokKind::Number(n) => args.push(Arg::Number(Spanned {
                    value: *n,
                    pos: tok.pos,
                })),
                TokKind::Word(w) => {
                    let factor = match (toks.get(i), toks.get(i + 1)) {
                        (Some(star), number) if star.kind == TokKind::Star => {
                            i += 2;
                            Some(self.number(number, star, "el factor")?)
                        }
                        _ => None,
                    };
                    let name = Spanned {
                        value: w.clone(),
                        pos: tok.pos,
                    };
                    args.push(Arg::Word(name, factor));
                }
                TokKind::LBracket => {
                    let mut values = Vec::new();
                    loop {
                        match toks.get(i).map(|t| (&t.kind, t.pos)) {
                            Some((TokKind::Number(n), pos)) => {
                                values.push(Spanned { value: *n, pos });
                                i += 1;
                            }
                            Some((TokKind::RBracket, _)) => {
                                i += 1;
                                break;
                            }
                            Some((_, pos)) => {
                                self.error_help(
                                    pos,
                                    "dentro de `[ ]` solo van números",
                                    "por ejemplo: caleido [4 6 8 12]",
                                );
                                return None;
                            }
                            None => {
                                self.error(tok.pos, "falta cerrar este `[`");
                                return None;
                            }
                        }
                    }
                    if values.is_empty() {
                        self.error(tok.pos, "`[ ]` vacío: pon al menos un número");
                        return None;
                    }
                    args.push(Arg::Steps(values, tok.pos));
                }
                _ => {
                    self.error_help(
                        tok.pos,
                        "esto no puede ir en un paso de la cadena",
                        "van números, `[4 6 8]`, nombres de pistas o fuentes y `kick*0.2`",
                    );
                    return None;
                }
            }
        }
        Some(args)
    }

    /// El cuerpo de `visual:`: líneas de `ver` sin la palabra `ver`.
    fn visual_block(&mut self) -> Vec<VisualLine> {
        let mut lines = Vec::new();
        while self.next_is_indented() {
            let body = self.next_line().unwrap();
            let toks = &body.tokens;
            // `ver` dentro del bloque sobra, pero no molesta.
            let skip = usize::from(toks[0].kind == TokKind::Word(VISUAL.into()));
            lines.extend(self.visual(&toks[0], &toks[skip..]));
        }
        lines
    }

    /// `[pista o sección] forma ["texto"] [color]`. Sin pista ni sección, la
    /// línea cambia el fondo de donde está: su sección, o toda la pieza.
    fn visual(&mut self, at: &Token, toks: &[Token]) -> P<VisualLine> {
        let Some(first) = toks.first() else {
            self.error_help(
                at.pos.after(),
                "falta qué dibujar",
                "por ejemplo: `ver kick onda roja`",
            );
            return None;
        };
        let first = self.word(first, "se esperaba una pista, una sección o una forma")?;
        let mut i = 1;
        let (target, shape) = if is_visual_word(&first.value) {
            (None, first)
        } else {
            let Some(tok) = toks.get(1) else {
                self.error_help(
                    first.pos.after(),
                    format!("falta qué dibuja `{}`", first.value),
                    format!("por ejemplo: `ver {} onda`", first.value),
                );
                return None;
            };
            i = 2;
            let shape = self.word(tok, "se esperaba una forma, como onda o rayos")?;
            (Some(first), shape)
        };
        let text = match toks.get(i) {
            Some(Token {
                kind: TokKind::Str(text),
                pos,
            }) => {
                i += 1;
                Some(Spanned {
                    value: text.clone(),
                    pos: *pos,
                })
            }
            _ => None,
        };
        match (&text, shape.value == "texto") {
            (None, true) => {
                self.error_help(
                    shape.pos.after(),
                    "falta el texto entre comillas",
                    "por ejemplo: `texto \"GABBER\"`",
                );
                return None;
            }
            (Some(t), false) => {
                self.error(t.pos, "solo `texto` lleva algo entre comillas");
                return None;
            }
            _ => {}
        }
        let color = match toks.get(i) {
            Some(tok) => {
                i += 1;
                Some(self.word(tok, "se esperaba un color, como rojo o cian")?)
            }
            None => None,
        };
        if let Some(extra) = toks.get(i) {
            self.error(extra.pos, "sobra texto al final de la línea");
            return None;
        }
        Some(VisualLine {
            target,
            shape,
            text,
            color,
        })
    }

    fn sound(&mut self, line: &Line) -> P<SoundDecl> {
        let toks = &line.tokens;
        let track = self.word(&toks[0], "se esperaba el nombre de la pista")?;
        let Some(src) = toks.get(2) else {
            self.error(toks[1].pos.after(), "falta el sonido después de `=`");
            return None;
        };
        let kind = self.word(src, "se esperaba un sonido")?;
        let mut rest = 3;
        // `kick hardstyle`: la palabra tras un golpe, si no es un modificador,
        // es su estilo. Se valida en el análisis, que sabe cuáles hay.
        let mut style = None;
        if matches!(kind.value.as_str(), "kick" | "snare" | "hat")
            && let Some(Token {
                kind: TokKind::Word(w),
                pos,
            }) = toks.get(3)
            && !is_modifier(w)
        {
            style = Some(Spanned {
                value: w.clone(),
                pos: *pos,
            });
            rest = 4;
        }
        let source = match kind.value.as_str() {
            "kick" => Source::Kick,
            "snare" => Source::Snare,
            "hat" => Source::Hat,
            "synth" => match toks.get(3).map(|t| (&t.kind, t.pos)) {
                Some((TokKind::Word(w), pos)) if !is_modifier(w) => {
                    rest = 4;
                    let Some(wave) = Wave::from_name(w) else {
                        self.error_help(
                            pos,
                            format!("onda desconocida `{w}`"),
                            words::suggest(
                                words::closest(w, Wave::NAMES.iter().copied()),
                                "usa saw, square, sine, triangle, pulse, noise, hoover, reese o acid",
                            ),
                        );
                        return None;
                    };
                    Source::Synth(wave)
                }
                _ => Source::Synth(Wave::Saw),
            },
            "sample" => match toks.get(3).map(|t| &t.kind) {
                Some(TokKind::Str(path)) => {
                    rest = 4;
                    Source::Sample(path.clone())
                }
                _ => {
                    self.error_help(
                        src.pos.after(),
                        "falta la ruta del sample",
                        "por ejemplo: sample \"sonidos/tema.mp3\"",
                    );
                    return None;
                }
            },
            other => {
                self.error_help(
                    src.pos,
                    format!("sonido desconocido `{other}`"),
                    words::suggest(
                        words::closest(other, SOURCES.iter().copied()),
                        "usa kick, snare, hat, synth (saw, hoover, acid…) o sample \"ruta.mp3\"",
                    ),
                );
                return None;
            }
        };
        let mods = self.modifiers(&toks[rest..])?;
        Some(SoundDecl {
            track,
            source: Spanned {
                value: source,
                pos: src.pos,
            },
            style,
            mods,
            file: None,
        })
    }

    fn modifiers(&mut self, toks: &[Token]) -> P<Vec<Modifier>> {
        let mut mods = Vec::new();
        let mut i = 0;
        while i < toks.len() {
            let name = match &toks[i].kind {
                TokKind::Word(w) if is_modifier(w) => Spanned {
                    value: w.clone(),
                    pos: toks[i].pos,
                },
                other => {
                    // `gian 0.5`: probablemente una errata de un modificador.
                    let guess = match other {
                        TokKind::Word(w) => words::closest(
                            w,
                            [
                                VOICE_MODIFIERS,
                                TONE_MODIFIERS,
                                FX_MODIFIERS,
                                SAMPLE_MODIFIERS,
                            ]
                            .concat(),
                        ),
                        _ => None,
                    };
                    self.error_help(
                        toks[i].pos,
                        "se esperaba un modificador",
                        words::suggest(guess, modifiers_help()),
                    );
                    return None;
                }
            };
            let value = self.number(toks.get(i + 1), &toks[i], &format!("`{}`", name.value))?;
            mods.push(Modifier { name, value });
            i += 2;
        }
        Some(mods)
    }

    /// `pista pasos... [modificadores...]`. El patrón termina en el primer modificador.
    fn pattern(&mut self, track: Spanned<String>, toks: &[Token]) -> P<PatternLine> {
        // `bmp 200`: un ajuste mal escrito parece un patrón de un solo trozo.
        if let [
            Token {
                kind: TokKind::Number(_),
                ..
            },
        ] = toks
            && let Some(setting) =
                words::closest(&track.value, SETTINGS.iter().copied().chain(["energy"]))
        {
            self.error_help(
                track.pos,
                format!("`{}` no existe", track.value),
                words::suggest(Some(setting), ""),
            );
            return None;
        }
        let split = toks
            .iter()
            .position(|t| matches!(&t.kind, TokKind::Word(w) if is_modifier(w)))
            .unwrap_or(toks.len());
        if split == 0 {
            self.error_help(
                track.pos.after(),
                format!("falta el patrón de `{}`", track.value),
                "por ejemplo: `kick x.x.x.x.`",
            );
            return None;
        }
        let steps = self.steps(&toks[..split], &mut 0, None)?;
        let mods = self.modifiers(&toks[split..])?;
        Some(PatternLine { track, steps, mods })
    }

    /// `open` es el `[` o el `<` que se está cerrando, si hay uno.
    fn steps(&mut self, toks: &[Token], i: &mut usize, open: Option<(Pos, bool)>) -> P<Vec<Step>> {
        let mut out = Vec::new();
        // Dentro de `< >` cada palabra es un elemento entero: `<x... x.x.>`
        // alterna dos compases, no ocho pasos.
        let alt = matches!(open, Some((_, true)));
        while let Some(tok) = toks.get(*i) {
            *i += 1;
            match &tok.kind {
                TokKind::RBracket if matches!(open, Some((_, false))) => return Some(out),
                TokKind::RAngle if alt => return Some(out),
                TokKind::RBracket => {
                    self.error(tok.pos, "`]` sin su `[`");
                    return None;
                }
                TokKind::RAngle => {
                    self.error(tok.pos, "`>` sin su `<`");
                    return None;
                }
                TokKind::LAngle => {
                    let inner = self.steps(toks, i, Some((tok.pos, true)))?;
                    if inner.is_empty() {
                        self.error(tok.pos, "`< >` vacío");
                        return None;
                    }
                    out.push(Step::Alt(inner));
                }
                TokKind::LBracket => {
                    let inner = self.steps(toks, i, Some((tok.pos, false)))?;
                    if inner.is_empty() {
                        self.error(tok.pos, "grupo vacío");
                        return None;
                    }
                    out.push(Step::Group(inner));
                }
                TokKind::Word(w) => {
                    let steps = self.word_steps(w, tok.pos)?;
                    if let Some(star) = toks
                        .get(*i)
                        .filter(|t| t.kind == TokKind::Star && steps.len() > 1)
                    {
                        self.error_help(
                            star.pos,
                            "`*` repite un solo paso",
                            format!("agrupa los pasos: [{w}]*n"),
                        );
                        return None;
                    }
                    if alt && steps.len() > 1 {
                        out.push(Step::Group(steps));
                    } else {
                        out.extend(steps);
                    }
                }
                TokKind::Number(n) => {
                    if *n < 0.0 || n.fract() != 0.0 || *n >= MAX_SLICES as f64 {
                        self.error_help(
                            tok.pos,
                            format!("`{n}` no es un trozo"),
                            format!(
                                "los trozos se cuentan desde 0 y van hasta {}",
                                MAX_SLICES - 1
                            ),
                        );
                        return None;
                    }
                    out.push(Step::Atom(Spanned {
                        value: Atom::Slice(*n as u8),
                        pos: tok.pos,
                    }));
                }
                TokKind::Star => {
                    let Some(prev) = out.pop() else {
                        self.error(tok.pos, "`*` necesita un paso delante");
                        return None;
                    };
                    let n = self.number(toks.get(*i), tok, "repeticiones")?;
                    *i += 1;
                    if !(1.0..=64.0).contains(&n.value) || n.value.fract() != 0.0 {
                        self.error(n.pos, "las repeticiones deben ser un entero entre 1 y 64");
                        return None;
                    }
                    out.push(Step::Repeat(Box::new(prev), n.value as u32));
                }
                _ => {
                    self.error_help(
                        tok.pos,
                        "esto no puede ir dentro de un patrón",
                        PATTERN_HELP,
                    );
                    return None;
                }
            }
        }
        if let Some((pos, alt)) = open {
            let which = if alt { "<" } else { "[" };
            self.error(pos, format!("falta cerrar este `{which}`"));
            return None;
        }
        Some(out)
    }

    /// Una nota es un paso; una palabra de golpes (`x.x?`) es un paso por carácter.
    fn word_steps(&mut self, w: &str, pos: Pos) -> P<Vec<Step>> {
        if let Some(midi) = parse_note(w) {
            return Some(vec![Step::Atom(Spanned {
                value: Atom::Note(midi),
                pos,
            })]);
        }
        if let Some(help) = note_hint(w) {
            self.error_help(pos, format!("`{w}` no es una nota válida"), help);
            return None;
        }
        if w == "energy" {
            self.error_help(
                pos,
                "`energy` solo vale dentro de una sección",
                "ponlo indentado bajo una cabecera como `drop 16:`",
            );
            return None;
        }
        let mut out = Vec::new();
        for (k, c) in w.chars().enumerate() {
            let pos = Pos {
                col: pos.col + k,
                len: 1,
                ..pos
            };
            let atom = match c {
                'x' => Atom::Hit,
                'X' => Atom::Accent,
                '?' => Atom::Maybe,
                '.' | '~' => Atom::Rest,
                _ => {
                    self.error_help(
                        pos,
                        format!("`{c}` no es válido en un patrón"),
                        PATTERN_HELP,
                    );
                    return None;
                }
            };
            out.push(Step::Atom(Spanned { value: atom, pos }));
        }
        Some(out)
    }
}

/// Por qué una palabra que parece una nota no lo es. Devuelve `None` si ni
/// siquiera lo parece, para no dar consejos sobre un patrón de golpes.
fn note_hint(w: &str) -> Option<String> {
    let first = w.chars().next()?;
    if !matches!(first.to_ascii_uppercase(), 'A'..='G') {
        return None;
    }
    // `c1` en vez de `C1`.
    if first.is_lowercase() {
        let fixed: String = first.to_ascii_uppercase().to_string() + &w[first.len_utf8()..];
        if parse_note(&fixed).is_some() {
            return Some(format!("las notas llevan la letra en mayúscula: `{fixed}`"));
        }
    }
    // `C1#` en vez de `C#1`, o `BB1` en vez de `Bb1`.
    let upper = first.to_ascii_uppercase();
    let rest = &w[first.len_utf8()..];
    if let Some(digits) = rest.strip_suffix('#') {
        let fixed = format!("{upper}#{digits}");
        if parse_note(&fixed).is_some() {
            return Some(format!("la alteración va antes de la octava: `{fixed}`"));
        }
    }
    if let Some(digits) = rest.strip_prefix('B') {
        let fixed = format!("{upper}b{digits}");
        if parse_note(&fixed).is_some() {
            return Some(format!("el bemol se escribe en minúscula: `{fixed}`"));
        }
    }
    // Bien escrita, pero fuera del rango MIDI.
    if rest.trim_start_matches(['#', 'b']).parse::<i32>().is_ok() {
        return Some("la octava va de 0 a 9, y como mucho hasta G9".into());
    }
    None
}
