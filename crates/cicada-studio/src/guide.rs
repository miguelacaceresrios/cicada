//! Las guías: pasos cortos con un texto, un ejemplo que se puede probar y
//! un reto. Se escriben en un Markdown mínimo, para que también se lean
//! bien fuera de Studio:
//!
//! ````text
//! # Título
//! Resumen de una línea.
//!
//! ## Un paso
//! Texto, con `código` y **negritas**.
//!
//! ```cicada
//! kick x...x...
//! ```
//!
//! > El reto: algo que cambiar en el ejemplo.
//! ````

pub struct Guide {
    pub title: String,
    pub summary: String,
    pub steps: Vec<Step>,
}

pub struct Step {
    pub title: String,
    /// Párrafos de texto.
    pub text: Vec<String>,
    /// El ejemplo: una pieza entera, lista para sonar.
    pub code: Option<String>,
    /// Lo que se propone cambiar.
    pub tip: Option<String>,
}

impl Guide {
    pub fn parse(src: &str) -> Guide {
        let mut guide = Guide {
            title: String::new(),
            summary: String::new(),
            steps: Vec::new(),
        };
        let mut paragraph = String::new();
        let mut code: Option<String> = None;
        for line in src.lines() {
            if let Some(body) = code.as_mut() {
                if line.trim_start().starts_with("```") {
                    if let Some(step) = guide.steps.last_mut() {
                        step.code = Some(body.trim_end().to_string() + "\n");
                    }
                    code = None;
                } else {
                    body.push_str(line);
                    body.push('\n');
                }
                continue;
            }
            let flush = |guide: &mut Guide, paragraph: &mut String| {
                let text = std::mem::take(paragraph).trim().to_string();
                if text.is_empty() {
                    return;
                }
                match guide.steps.last_mut() {
                    Some(step) => step.text.push(text),
                    None if guide.summary.is_empty() => guide.summary = text,
                    None => {}
                }
            };
            if let Some(title) = line.strip_prefix("## ") {
                flush(&mut guide, &mut paragraph);
                guide.steps.push(Step {
                    title: title.trim().to_string(),
                    text: Vec::new(),
                    code: None,
                    tip: None,
                });
            } else if let Some(title) = line.strip_prefix("# ") {
                guide.title = title.trim().to_string();
            } else if line.trim_start().starts_with("```") {
                flush(&mut guide, &mut paragraph);
                code = Some(String::new());
            } else if let Some(tip) = line.strip_prefix('>') {
                flush(&mut guide, &mut paragraph);
                if let Some(step) = guide.steps.last_mut() {
                    let tip = tip.trim();
                    match &mut step.tip {
                        Some(old) => {
                            old.push(' ');
                            old.push_str(tip);
                        }
                        None => step.tip = Some(tip.to_string()),
                    }
                }
            } else if line.trim().is_empty() || line.trim_start().starts_with("![") {
                // Las imágenes son para leer la guía fuera de Studio: dentro,
                // el ejemplo ya suena y se ve en la vista previa.
                flush(&mut guide, &mut paragraph);
            } else if let Some(item) = line.trim_start().strip_prefix("- ") {
                // Cada punto de una lista, como un párrafo propio.
                flush(&mut guide, &mut paragraph);
                paragraph.push_str("• ");
                paragraph.push_str(item);
                flush(&mut guide, &mut paragraph);
            } else {
                if !paragraph.is_empty() {
                    paragraph.push(' ');
                }
                paragraph.push_str(line.trim());
            }
        }
        if !paragraph.trim().is_empty()
            && let Some(step) = guide.steps.last_mut()
        {
            step.text.push(paragraph.trim().to_string());
        }
        guide
    }
}

/// Trozos de un texto con su estilo: `código` y **negrita**.
#[derive(Debug, PartialEq)]
pub enum Span<'a> {
    Plain(&'a str),
    Code(&'a str),
    Bold(&'a str),
}

pub fn spans(text: &str) -> Vec<Span<'_>> {
    let mut out = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let code = rest.find('`');
        let bold = rest.find("**");
        let (at, mark, len) = match (code, bold) {
            (Some(c), Some(b)) if b < c => (b, "**", 2),
            (Some(c), _) => (c, "`", 1),
            (None, Some(b)) => (b, "**", 2),
            (None, None) => {
                out.push(Span::Plain(rest));
                break;
            }
        };
        let Some(end) = rest[at + len..].find(mark) else {
            out.push(Span::Plain(rest));
            break;
        };
        if at > 0 {
            out.push(Span::Plain(&rest[..at]));
        }
        let inner = &rest[at + len..at + len + end];
        out.push(if len == 1 {
            Span::Code(inner)
        } else {
            Span::Bold(inner)
        });
        rest = &rest[at + len + end + len..];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_guide_reads_as_steps() {
        let g = Guide::parse(
            "# Título\nUn resumen\nen dos líneas.\n\n## Paso uno\nHola `x` y **ya**.\n\n- uno\n- dos\n\n```cicada\nkick x\n```\n\n> Cambia\n> algo.\n\n## Paso dos\nFin.\n",
        );
        assert_eq!(g.title, "Título");
        assert_eq!(g.summary, "Un resumen en dos líneas.");
        assert_eq!(g.steps.len(), 2);
        let s = &g.steps[0];
        assert_eq!(s.title, "Paso uno");
        assert_eq!(s.text, ["Hola `x` y **ya**.", "• uno", "• dos"]);
        assert_eq!(s.code.as_deref(), Some("kick x\n"));
        assert_eq!(s.tip.as_deref(), Some("Cambia algo."));
        assert_eq!(g.steps[1].text, ["Fin."]);
    }

    #[test]
    fn inline_marks_become_spans() {
        assert_eq!(
            spans("pon `x` y **ya** está"),
            [
                Span::Plain("pon "),
                Span::Code("x"),
                Span::Plain(" y "),
                Span::Bold("ya"),
                Span::Plain(" está"),
            ]
        );
        assert_eq!(spans("sin cerrar `x"), [Span::Plain("sin cerrar `x")]);
    }

    /// Cada paso de cada guía trae un ejemplo, y todos suenan tal cual.
    #[test]
    fn every_example_plays() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/guias");
        for text in crate::GUIDES {
            let guide = Guide::parse(text);
            assert!(!guide.title.is_empty() && !guide.summary.is_empty());
            assert!(!guide.steps.is_empty(), "{}", guide.title);
            for step in &guide.steps {
                let code = step
                    .code
                    .as_deref()
                    .unwrap_or_else(|| panic!("«{}» no tiene ejemplo", step.title));
                let program = cicada_core::compile(code).unwrap_or_else(|e| {
                    panic!("«{} · {}»: {:?}", guide.title, step.title, e[0].message)
                });
                let missing = cicada_audio::check_samples(&program, &base);
                assert!(
                    missing.is_empty(),
                    "«{}»: {:?}",
                    step.title,
                    missing[0].message
                );
            }
        }
    }
}
