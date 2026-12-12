//! El informe de errores: lo que hace falta para entender un fallo, listo
//! para pegar. Nunca se envía nada solo: se copia y quien quiera lo manda.
//!
//! Si Studio se cierra por un fallo, el gancho de pánico deja escrito qué
//! pasó en `%LOCALAPPDATA%\CICADA\fallo.txt`; al abrir de nuevo se avisa y
//! va dentro del informe.

use std::path::PathBuf;

fn crash_file() -> Option<PathBuf> {
    Some(dirs::data_local_dir()?.join("CICADA").join("fallo.txt"))
}

/// Apunta los fallos del hilo de la ventana antes de que Studio se cierre.
/// Los de los trabajos en segundo plano no: esos se recuperan solos y se
/// avisan en pantalla.
pub fn install_panic_hook() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if std::thread::current().name() == Some("main")
            && let Some(path) = crash_file()
        {
            let text = format!(
                "CICADA Studio {} se cerró por un fallo\n{info}\n",
                crate::update::CURRENT
            );
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(&path, text);
        }
        default(info);
    }));
}

/// El fallo de la última vez, si lo hubo. Se lee una sola vez: después se
/// aparta para no avisar de lo mismo en cada arranque.
pub fn last_crash() -> Option<String> {
    let path = crash_file()?;
    let text = std::fs::read_to_string(&path).ok()?;
    let _ = std::fs::rename(&path, path.with_file_name("fallo-anterior.txt"));
    Some(text.trim().to_string())
}

/// El informe, en texto plano.
pub fn build(gpu: Option<&str>, errors: &[String], crash: Option<&str>) -> String {
    let mut out = format!(
        "CICADA Studio {}\nSistema: {} {}\nGPU: {}\n",
        crate::update::CURRENT,
        std::env::consts::OS,
        std::env::consts::ARCH,
        gpu.unwrap_or("sin vista previa"),
    );
    if let Some(crash) = crash {
        out.push_str("\nÚltimo cierre por fallo:\n");
        out.push_str(crash);
        out.push('\n');
    }
    out.push_str("\nÚltimos errores:\n");
    if errors.is_empty() {
        out.push_str("(ninguno)\n");
    }
    for e in errors {
        out.push_str("- ");
        out.push_str(e);
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_report_has_what_is_needed() {
        let report = build(Some("GPU X"), &["uno".into()], Some("pum"));
        assert!(report.starts_with("CICADA Studio "));
        assert!(report.contains("GPU: GPU X"));
        assert!(report.contains("Último cierre por fallo:\npum"));
        assert!(report.contains("- uno"));
        assert!(build(None, &[], None).contains("(ninguno)"));
    }
}
