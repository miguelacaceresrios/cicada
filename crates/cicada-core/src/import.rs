//! Resolución de `import`.
//!
//! Un archivo importado es una **paleta**: solo declara sonidos. La idea es
//! que los tracks de un disco compartan el mismo kick y el mismo bajo sin
//! copiarlos a mano en cada archivo.
//!
//! Se resuelve sobre el AST, antes del análisis semántico, así que el resto
//! del núcleo no se entera de que los imports existen.

use std::collections::HashSet;

use crate::ast::{File, Item, Source};
use crate::diag::Diagnostic;
use crate::parser;

/// Hasta dónde puede encadenarse una paleta que importa a otra. Es un tope de
/// cordura: un disco entero no necesita más de dos o tres niveles.
const MAX_DEPTH: usize = 8;

/// Lee el contenido de un archivo importado, o explica por qué no puede.
///
/// La ruta llega resuelta con [`locate`], relativa a la carpeta del archivo
/// principal: el núcleo no toca el disco.
pub type Loader<'a> = &'a mut dyn FnMut(&str) -> Result<String, String>;

/// La ruta `written`, escrita en el archivo `from`, vista desde la carpeta
/// del archivo principal. Así una paleta encuentra a sus vecinas y sus samples
/// esté donde esté.
pub fn locate(from: Option<&str>, written: &str) -> String {
    const SEP: [char; 2] = ['/', '\\'];
    let absolute = written.starts_with(SEP) || written.get(1..2) == Some(":");
    let Some(from) = from.filter(|_| !absolute) else {
        return written.to_string();
    };
    let mut parts: Vec<&str> = from.split(SEP).collect();
    parts.pop(); // el nombre del archivo
    for part in written.split(SEP) {
        match part {
            "" | "." => {}
            ".." if parts.last().is_some_and(|p| !matches!(*p, ".." | "")) => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    parts.join("/")
}

/// Sustituye cada `import` por los sonidos que declara el archivo.
pub fn resolve(file: File, load: Loader<'_>) -> Result<File, Vec<Diagnostic>> {
    let mut state = Resolver {
        load,
        visiting: HashSet::new(),
        done: HashSet::new(),
        diags: Vec::new(),
    };
    let items = state.expand(file.items, 0, None);
    if state.diags.is_empty() {
        Ok(File { items })
    } else {
        Err(state.diags)
    }
}

struct Resolver<'a> {
    load: Loader<'a>,
    /// Rutas en la cadena actual, para detectar que una paleta se importa a
    /// sí misma dando vueltas.
    visiting: HashSet<String>,
    /// Archivos ya traídos: si dos paletas importan la misma, entra una vez.
    done: HashSet<String>,
    diags: Vec<Diagnostic>,
}

impl Resolver<'_> {
    /// `from` es el archivo que contiene estos items, o `None` si es el principal.
    fn expand(&mut self, items: Vec<Item>, depth: usize, from: Option<&str>) -> Vec<Item> {
        let mut out = Vec::with_capacity(items.len());
        for mut item in items {
            if let (Some(origin), Item::Sound(decl)) = (from, &mut item) {
                decl.file = Some(origin.to_string());
                if let Source::Sample(sample) = &mut decl.source.value {
                    *sample = locate(from, sample);
                }
            }
            let Item::Import(path) = item else {
                if let Some(origin) = from
                    && !matches!(item, Item::Sound(_))
                {
                    self.diags.push(
                        Diagnostic::new(
                            item_pos(&item),
                            "un archivo importado solo puede declarar sonidos",
                        )
                        .in_file(origin)
                        .with_help(
                            "quita de aquí los ajustes, las secciones y los patrones: \
                             una paleta es solo la lista de sonidos",
                        ),
                    );
                }
                out.push(item);
                continue;
            };

            if depth >= MAX_DEPTH {
                self.report(
                    Diagnostic::new(path.pos, "demasiados imports encadenados")
                        .with_help("una paleta puede importar otra, pero no en cadenas tan largas"),
                    from,
                );
                continue;
            }
            let file = locate(from, &path.value);
            if self.done.contains(&file) {
                continue;
            }
            if !self.visiting.insert(file.clone()) {
                self.report(
                    Diagnostic::new(
                        path.pos,
                        format!("`{}` se importa a sí mismo, dando la vuelta", path.value),
                    )
                    .with_help("revisa la cadena de imports: hay un círculo"),
                    from,
                );
                continue;
            }

            match (self.load)(&file) {
                Ok(text) => match parser::parse(&text) {
                    Ok(inner) => {
                        let expanded = self.expand(inner.items, depth + 1, Some(&file));
                        out.extend(expanded);
                    }
                    Err(inner) => {
                        // Los errores llevan el nombre del archivo donde están,
                        // no el del que lo importa.
                        self.diags
                            .extend(inner.into_iter().map(|d| d.in_file(&file)));
                    }
                },
                Err(why) => self.report(
                    Diagnostic::new(path.pos, format!("no se pudo importar `{}`", path.value))
                        .with_help(why),
                    from,
                ),
            }
            self.visiting.remove(&file);
            self.done.insert(file);
        }
        out
    }

    fn report(&mut self, diag: Diagnostic, from: Option<&str>) {
        self.diags.push(match from {
            Some(file) => diag.in_file(file),
            None => diag,
        });
    }
}

fn item_pos(item: &Item) -> crate::diag::Pos {
    match item {
        Item::Setting { name, .. } | Item::Meta { name, .. } => name.pos,
        Item::Sound(decl) => decl.track.pos,
        Item::Section(decl) => decl.name.pos,
        Item::Pattern(line) => line.track.pos,
        Item::Import(path) => path.pos,
        Item::Visual(line) => line.target.as_ref().unwrap_or(&line.shape).pos,
        Item::Chain(decl) => decl.target.pos,
    }
}
