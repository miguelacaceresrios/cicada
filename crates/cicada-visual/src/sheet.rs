//! Una hoja de contactos: varios frames en rejilla, cada uno con su nombre
//! debajo. La usa `cicada gallery` para enseñar todos los fondos y formas.

use crate::overlay::{Canvas, Face};
use crate::palette::{BOLD, TEXT};

const GAP: u32 = 8;
const LABEL: u32 = 30;
const BACKGROUND: u8 = 24;

/// Pone `cells` (nombre y frame RGBA de `size`) en `columns` columnas.
/// Devuelve la hoja en RGBA, con su ancho y su alto.
pub fn contact_sheet(
    cells: &[(String, Vec<u8>)],
    size: (u32, u32),
    columns: usize,
) -> (Vec<u8>, u32, u32) {
    let (w, h) = size;
    let columns = columns.max(1) as u32;
    let rows = (cells.len() as u32).div_ceil(columns);
    let width = columns * (w + GAP) + GAP;
    let height = rows * (h + LABEL + GAP) + GAP;
    let mut px = [BACKGROUND, BACKGROUND, BACKGROUND, 255].repeat((width * height) as usize);
    let mut face = Face::new(BOLD, 16.0);

    for (i, (label, frame)) in cells.iter().enumerate() {
        let (col, row) = (i as u32 % columns, i as u32 / columns);
        let x0 = GAP + col * (w + GAP);
        let y0 = GAP + row * (h + LABEL + GAP);
        let line = (w * 4) as usize;
        for (y, src) in frame.chunks_exact(line).enumerate() {
            let start = (((y0 + y as u32) * width + x0) * 4) as usize;
            px[start..start + line].copy_from_slice(src);
        }
        let mut canvas = Canvas {
            px: &mut px,
            width: width as i32,
            height: height as i32,
        };
        let baseline = (y0 + h + LABEL - 9) as f32;
        canvas.text(&mut face, label, x0 as f32 + 2.0, baseline, TEXT, 1.0);
    }
    (px, width, height)
}
