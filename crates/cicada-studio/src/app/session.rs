//! La sesión: las pestañas abiertas y lo que no se ha guardado, para que
//! cerrar Studio (a mano, para actualizar o porque se apaga el equipo) no
//! pierda nada. Al abrir vuelve todo tal cual, con el ● de «sin guardar».
//!
//! Los archivos de verdad no se tocan: el texto pendiente vive aparte, en
//! `%LOCALAPPDATA%\CICADA\sesion.json`, hasta que se guarda.

use serde_json::{Value, json};

use super::files::Doc;
use super::*;

/// Cada cuánto, como mucho, se escribe la sesión mientras se edita.
const EVERY: f64 = 2.0;

pub(super) fn file() -> Option<PathBuf> {
    Some(dirs::data_local_dir()?.join("CICADA").join("sesion.json"))
}

/// Una pestaña recuperada: su archivo, si tiene, y el texto sin guardar, si
/// lo hay.
#[derive(Debug, PartialEq)]
pub(super) struct Saved {
    pub(super) path: Option<PathBuf>,
    pub(super) text: Option<String>,
}

/// La sesión en JSON. Las pruebas de las guías no se guardan: se rehacen
/// con un clic.
pub(super) fn encode(docs: &[Doc], active: usize) -> String {
    let mut kept = Vec::new();
    let mut front = 0;
    for (i, doc) in docs.iter().enumerate() {
        if doc.scratch.is_some() {
            continue;
        }
        let dirty = doc.source != doc.saved;
        if doc.path.is_none() && !dirty {
            continue;
        }
        if i == active {
            front = kept.len();
        }
        kept.push(json!({
            "path": doc.path.as_ref().map(|p| p.display().to_string()),
            "text": dirty.then(|| doc.source.clone()),
        }));
    }
    json!({ "active": front, "docs": kept }).to_string()
}

pub(super) fn decode(text: &str) -> Option<(Vec<Saved>, usize)> {
    let value: Value = serde_json::from_str(text).ok()?;
    let docs = value
        .get("docs")?
        .as_array()?
        .iter()
        .map(|d| Saved {
            path: d.get("path").and_then(Value::as_str).map(PathBuf::from),
            text: d.get("text").and_then(Value::as_str).map(str::to_string),
        })
        .filter(|s| s.path.is_some() || s.text.is_some())
        .collect();
    let active = value.get("active").and_then(Value::as_u64).unwrap_or(0) as usize;
    Some((docs, active))
}

impl Studio {
    /// Escribe la sesión si cambió. `now` limita cuántas veces: con `None`
    /// se escribe ya (al cerrar).
    pub(super) fn keep_session(&mut self, now: Option<f64>) {
        if self.screenshot.is_some() {
            return;
        }
        if let Some(now) = now {
            if now - self.session_at < EVERY {
                return;
            }
            self.session_at = now;
        }
        let text = encode(&self.docs(), self.tab);
        if text == self.session_text {
            return;
        }
        let Some(path) = file() else { return };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        // A un archivo aparte y luego se cambia: un corte a medias no deja
        // una sesión rota.
        let partial = path.with_extension("part");
        if std::fs::write(&partial, &text).is_ok() && std::fs::rename(&partial, &path).is_ok() {
            self.session_text = text;
        }
    }

    /// Abre las pestañas de la última vez. Devuelve `false` si no había
    /// sesión.
    pub(super) fn restore_session(&mut self) -> bool {
        let Some((docs, active)) = file()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|t| decode(&t))
        else {
            return false;
        };
        if docs.is_empty() {
            return false;
        }
        let mut ids = Vec::new();
        for saved in docs {
            let on_disk = saved
                .path
                .as_ref()
                .and_then(|p| std::fs::read_to_string(p).ok());
            // Un archivo que ya no existe y sin nada pendiente no vuelve.
            let (disk, text) = match (on_disk, saved.text) {
                (Some(disk), text) => (disk.clone(), text.unwrap_or(disk)),
                (None, Some(text)) => (String::new(), text),
                (None, None) => continue,
            };
            ids.push(self.open_recovered(saved.path, disk, text));
        }
        if let Some(&id) = ids.get(active)
            && let Some(i) = self.docs().iter().position(|d| d.id == id)
        {
            self.activate(i);
        }
        !ids.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(path: Option<&str>, saved: &str, source: &str, scratch: bool) -> Doc {
        Doc {
            id: 0,
            path: path.map(PathBuf::from),
            saved: saved.into(),
            source: source.into(),
            scratch: scratch.then(|| files::Scratch {
                title: "prueba".into(),
                base: PathBuf::new(),
            }),
        }
    }

    #[test]
    fn unsaved_text_survives_and_saved_files_only_keep_their_path() {
        let docs = [
            doc(Some("a.cicada"), "bpm 200", "bpm 200", false),
            doc(Some("b.cicada"), "bpm 120", "bpm 190", false),
            doc(None, "", "kick x...", false),
        ];
        let (saved, active) = decode(&encode(&docs, 1)).unwrap();
        assert_eq!(active, 1);
        assert_eq!(
            saved,
            vec![
                Saved {
                    path: Some("a.cicada".into()),
                    text: None
                },
                Saved {
                    path: Some("b.cicada".into()),
                    text: Some("bpm 190".into())
                },
                Saved {
                    path: None,
                    text: Some("kick x...".into())
                },
            ]
        );
    }

    #[test]
    fn guide_tries_and_empty_new_pieces_are_left_out() {
        let docs = [
            doc(None, "x", "x", false),
            doc(None, "bpm 200", "bpm 200", true),
            doc(Some("a.cicada"), "", "", false),
        ];
        let (saved, active) = decode(&encode(&docs, 2)).unwrap();
        assert_eq!(saved.len(), 1);
        assert_eq!(active, 0);
    }

    #[test]
    fn a_broken_session_is_ignored() {
        assert!(decode("{ no es json").is_none());
        assert_eq!(decode(r#"{"docs": []}"#).unwrap().0.len(), 0);
    }
}
