//! Las piezas de la interfaz, dibujadas a mano: ventanas con el título en el
//! borde, módulos de la barra, iconos y botones. Los controles de serie de
//! egui solo quedan en menús y diálogos.

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, pos2, vec2};

use crate::theme::{self, Motif, Theme, Wool};

/// Radio de las esquinas de las ventanas.
pub const RADIUS: f32 = 12.0;

/// Esquinas de los botones: casi rectas, formales.
pub const BUTTON_RADIUS: f32 = 5.0;
/// Esquinas de las islas de la barra.
const ISLAND_RADIUS: f32 = 9.0;
/// Cuánto tapan las ventanas. Sobre la vista previa dejan pasar su color;
/// sobre la lana tapan del todo: un tejido detrás del texto molesta.
fn glass_alpha(t: &Theme) -> u8 {
    if t.wool.is_some() { 255 } else { 225 }
}
/// El fondo de las ventanas: deja pasar un poco de lo que hay detrás.
pub fn glass(t: &Theme) -> Color32 {
    Color32::from_rgba_unmultiplied(t.bar.r(), t.bar.g(), t.bar.b(), glass_alpha(t))
}

/// Lo que se ve de [`glass`] sobre el fondo liso, ya opaco: para tapar o
/// fundir lo de dentro de una ventana.
pub fn glass_solid(t: &Theme) -> Color32 {
    let a = glass_alpha(t) as f32 / 255.0;
    let mix = |b: u8, f: u8| (b as f32 + (f as f32 - b as f32) * a).round() as u8;
    Color32::from_rgb(
        mix(t.bg.r(), t.bar.r()),
        mix(t.bg.g(), t.bar.g()),
        mix(t.bg.b(), t.bar.b()),
    )
}

/// `text` recortado con «…» para que quepa en `width`.
pub fn elide(painter: &egui::Painter, text: &str, font: &FontId, width: f32) -> String {
    let fits = |s: &str| {
        painter
            .layout_no_wrap(s.to_string(), font.clone(), Color32::WHITE)
            .size()
            .x
            <= width
    };
    if fits(text) {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    (1..chars.len())
        .rev()
        .map(|n| chars[..n].iter().collect::<String>().trim_end().to_string() + "…")
        .find(|s| fits(s))
        .unwrap_or_default()
}

/// Como [`elide`], pero recortando por delante: «…\carpeta\final».
pub fn elide_start(painter: &egui::Painter, text: &str, font: &FontId, width: f32) -> String {
    let fits = |s: &str| {
        painter
            .layout_no_wrap(s.to_string(), font.clone(), Color32::WHITE)
            .size()
            .x
            <= width
    };
    if fits(text) {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    (1..chars.len())
        .map(|n| "…".to_string() + &chars[n..].iter().collect::<String>())
        .find(|s| fits(s))
        .unwrap_or_default()
}

/// Un aviso apagado en medio de una ventana vacía, para que no parezca rota.
pub fn empty_note(painter: &egui::Painter, inner: Rect, text: &str, t: &Theme) {
    let font = FontId::proportional(12.0);
    let text = elide(painter, text, &font, inner.width() - 8.0);
    painter.text(inner.center(), Align2::CENTER_CENTER, text, font, t.gutter);
}

/// Un fundido hacia `color` en `rect`, de transparente arriba a opaco abajo:
/// la última línea de una lista que se corta se desvanece en vez de quedar
/// partida.
pub fn fade_down(painter: &egui::Painter, rect: Rect, color: Color32) {
    let mut mesh = egui::Mesh::default();
    let clear = Color32::TRANSPARENT;
    for (pos, c) in [
        (rect.left_top(), clear),
        (rect.right_top(), clear),
        (rect.right_bottom(), color),
        (rect.left_bottom(), color),
    ] {
        mesh.colored_vertex(pos, c);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(mesh);
}

/// Lo que tapa el borde de una ventana detrás de un título o una pestaña.
pub fn title_patch(painter: &egui::Painter, rect: Rect, t: &Theme) {
    let radius = if t.wool.is_some() { 7.0 } else { 0.0 };
    painter.rect_filled(rect, radius, t.bg);
    painter.rect_filled(rect, radius, glass(t));
}

/// Una ventana: fondo, borde y títulos encajados en el borde de arriba,
/// como en una terminal. `focused` pinta el borde con el color de acento.
/// Devuelve el hueco de dentro.
pub fn window(
    painter: &egui::Painter,
    rect: Rect,
    title: &str,
    extra: &[(String, Color32)],
    focused: bool,
    t: &Theme,
) -> Rect {
    painter.rect_filled(rect, RADIUS, glass(t));
    let border = if focused { t.accent } else { t.raised };
    painter.rect_stroke(
        rect,
        RADIUS,
        Stroke::new(if focused { 1.5 } else { 1.0 }, border),
        egui::StrokeKind::Inside,
    );
    let font = FontId::new(12.0, theme::bold());
    let label = |x: f32, text: &str, color: Color32, right: bool| {
        let galley = painter.layout_no_wrap(text.to_string(), font.clone(), color);
        let w = galley.size().x;
        let left = if right { x - w } else { x };
        // Se tapa el borde detrás del texto para que el título lo corte. Con
        // lana, el título entero: medio texto sobre el tejido no se lee.
        let (above, below) = if t.wool.is_some() {
            (9.0, 9.0)
        } else {
            (1.0, 2.0)
        };
        let cut = Rect::from_min_max(
            pos2(left - 7.0, rect.top() - above),
            pos2(left + w + 7.0, rect.top() + below),
        );
        title_patch(painter, cut, t);
        painter.galley(
            pos2(left, rect.top() - galley.size().y / 2.0),
            galley,
            color,
        );
        w
    };
    let title_color = if focused { t.accent } else { t.dim };
    if !title.is_empty() {
        label(rect.left() + 20.0, title, title_color, false);
    }
    let mut x = rect.right() - 20.0;
    for (text, color) in extra {
        x -= label(x, text, *color, true) + 18.0;
    }
    rect.shrink(14.0)
}

/// Puntos por lado de la baldosa de lana. Los dibujos se repiten cada 4 u 8.
const STITCHES: usize = 16;

/// El fondo de lana: punto jersey, columnas de uves con la hebra torcida y
/// un poco de pelusa, y el dibujo tejido con la segunda hebra. Se repite sin
/// costuras, así que basta con una baldosa.
pub fn knit(wool: Wool) -> egui::ColorImage {
    const N: usize = 512;
    const CELL: usize = N / STITCHES;
    let mut seed = 0x2545_f491_u32;
    let mut rnd = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as f32 / u32::MAX as f32
    };
    // Cada punto, un poco distinto: así no parece impreso.
    let jitter: Vec<f32> = (0..STITCHES * STITCHES)
        .map(|_| (rnd() - 0.5) * 0.08)
        .collect();
    let mut pixels = Vec::with_capacity(N * N);
    for y in 0..N {
        for x in 0..N {
            let u = (x % CELL) as f32 / CELL as f32;
            let v = (y % CELL) as f32 / CELL as f32;
            let (lit, up) = jersey(u, v);
            let col = x / CELL;
            // La hebra que asoma puede ser del punto de arriba o de abajo.
            let row = (y / CELL) as i32 - up;
            let row = row.rem_euclid(STITCHES as i32) as usize;
            let yarn = if in_motif(wool.motif, row, col) {
                wool.second
            } else {
                wool.yarn
            };
            // La lana teñida a mano no es pareja: manchas suaves y grandes.
            let (fx, fy) = (x as f32 / N as f32, y as f32 / N as f32);
            let shade =
                lit * 0.6 + jitter[row * STITCHES + col] + mottle(fx, fy) + (rnd() - 0.5) * 0.03;
            let f = |c: u8| (c as f32 * (1.0 + shade)).clamp(0.0, 255.0) as u8;
            pixels.push(Color32::from_rgb(f(yarn.r()), f(yarn.g()), f(yarn.b())));
        }
    }
    egui::ColorImage::new([N, N], pixels)
}

/// ¿Va este punto con la segunda hebra?
fn in_motif(motif: Motif, row: usize, col: usize) -> bool {
    // De 0 a 4 y vuelta, cada 8 puntos.
    let fold = |n: usize| (n % 8).abs_diff(4);
    match motif {
        Motif::Plain => false,
        Motif::Seeds => (row % 4, col % 4) == (0, 0) || (row % 4, col % 4) == (2, 2),
        Motif::Zigzag => (row + fold(col)).is_multiple_of(8),
        Motif::Snow => {
            const FLAKE: [&[u8; 8]; 8] = [
                b"x..x..x.",
                b".x.x.x..",
                b"..xxx...",
                b"xxx.xxx.",
                b"..xxx...",
                b".x.x.x..",
                b"x..x..x.",
                b"........",
            ];
            FLAKE[row % 8][col % 8] == b'x'
        }
        Motif::Stripes => row % 8 < 3,
        Motif::Argyle => fold(row) + fold(col) == 4,
        Motif::Checks => (row / 4 + col / 4).is_multiple_of(2),
    }
}

/// Punto jersey: columnas apretadas de uves, cada pata una hebra gorda y
/// torcida que se monta sobre la de abajo, y huecos entre columnas. Da la
/// luz en (u, v), dentro de su celda, y de qué fila es la hebra: 0, la de la
/// celda; 1, la de arriba; -1, la de abajo.
fn jersey(u: f32, v: f32) -> (f32, i32) {
    use std::f32::consts::TAU;
    let mut best: Option<(f32, f32, i32)> = None;
    for up in [-1, 0, 1] {
        for side in [-1.0_f32, 1.0] {
            let (px, py) = (u - (0.5 + side * 0.19), v + up as f32 - 0.5);
            let (s, c) = ((side * 0.5_f32).sin(), (side * 0.5_f32).cos());
            let along = px * s - py * c;
            let across = px * c + py * s;
            let d = (across / 0.19).powi(2) + (along / 0.66).powi(2);
            if d < 1.0 {
                let z = (1.0 - d).sqrt();
                // Los dos cabos de la hebra, enroscados.
                let ply = ((along * 6.0 + across * 2.2) * TAU).sin();
                let z = z * (0.82 + 0.18 * ply);
                // La luz viene de arriba a la izquierda.
                let lit = z.powf(0.7) * 0.5 - 0.32 - across * side * 0.3;
                if best.is_none_or(|(bz, ..)| z > bz) {
                    best = Some((z, lit, up));
                }
            }
        }
    }
    // Entre columna y columna, la hendidura donde se hunde la hebra.
    let seam = -0.25 * ((-u * u / 0.004).exp() + (-(1.0 - u) * (1.0 - u) / 0.004).exp());
    best.map_or((-0.4 + seam, 0), |(_, lit, up)| (lit + seam, up))
}

/// Manchas grandes y suaves que se repiten con la baldosa; `x` e `y`, de 0 a 1.
fn mottle(x: f32, y: f32) -> f32 {
    use std::f32::consts::TAU;
    let (fx, fy) = (x * TAU, y * TAU);
    ((fx * 2.0 + (fy * 3.0).sin()).sin() * (fy * 2.0 + fx.cos() * 1.5).cos()) * 0.06
        + (fx * 5.0 + fy * 3.0).sin() * 0.02
}

/// Un bloque de la barra de arriba, flotando.
pub fn island(rect: Rect, t: &Theme) -> egui::Shape {
    let shape = egui::epaint::RectShape::new(
        rect,
        ISLAND_RADIUS,
        glass(t),
        Stroke::new(1.0, t.raised),
        egui::StrokeKind::Inside,
    );
    egui::Shape::Rect(shape)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Play,
    Pause,
    Stop,
    File,
    Import,
    Export,
    Book,
    Palette,
    /// Volver a empezar: una flecha en círculo.
    Restart,
    /// Inicio: una casa.
    Home,
}

/// Los iconos, a trazos: combinan con cualquier tema y no dependen de que
/// la fuente tenga símbolos.
pub fn icon(painter: &egui::Painter, c: Pos2, size: f32, kind: Icon, color: Color32) {
    let s = size / 2.0;
    let line = Stroke::new(1.6, color);
    let path = |points: Vec<Pos2>| {
        painter.add(egui::Shape::line(points, line));
    };
    match kind {
        // El triángulo va un poco a la derecha para que se vea centrado.
        Icon::Play => {
            let points = vec![
                pos2(c.x - s * 0.6, c.y - s * 0.85),
                pos2(c.x + s * 0.9, c.y),
                pos2(c.x - s * 0.6, c.y + s * 0.85),
            ];
            painter.add(egui::Shape::convex_polygon(points, color, Stroke::NONE));
        }
        Icon::Pause => {
            for dx in [-0.4, 0.4] {
                let bar = Rect::from_center_size(pos2(c.x + dx * s, c.y), vec2(s * 0.42, s * 1.6));
                painter.rect_filled(bar, 1.5, color);
            }
        }
        Icon::Stop => {
            let square = Rect::from_center_size(c, vec2(s * 1.3, s * 1.3));
            painter.rect_filled(square, 2.0, color);
        }
        Icon::File => {
            let (l, r, top, bot, fold) = (c.x - s * 0.7, c.x + s * 0.7, c.y - s, c.y + s, s * 0.5);
            path(vec![
                pos2(l, top),
                pos2(r - fold, top),
                pos2(r, top + fold),
                pos2(r, bot),
                pos2(l, bot),
                pos2(l, top),
            ]);
            path(vec![
                pos2(r - fold, top),
                pos2(r - fold, top + fold),
                pos2(r, top + fold),
            ]);
        }
        Icon::Import => {
            // Una flecha que entra en una bandeja.
            path(vec![pos2(c.x, c.y - s), pos2(c.x, c.y + s * 0.3)]);
            path(vec![
                pos2(c.x - s * 0.5, c.y - s * 0.2),
                pos2(c.x, c.y + s * 0.3),
                pos2(c.x + s * 0.5, c.y - s * 0.2),
            ]);
            path(vec![
                pos2(c.x - s * 0.9, c.y + s * 0.1),
                pos2(c.x - s * 0.9, c.y + s),
                pos2(c.x + s * 0.9, c.y + s),
                pos2(c.x + s * 0.9, c.y + s * 0.1),
            ]);
        }
        Icon::Export => {
            // Una flecha que sale de una bandeja.
            path(vec![pos2(c.x, c.y + s * 0.3), pos2(c.x, c.y - s)]);
            path(vec![
                pos2(c.x - s * 0.5, c.y - s * 0.5),
                pos2(c.x, c.y - s),
                pos2(c.x + s * 0.5, c.y - s * 0.5),
            ]);
            path(vec![
                pos2(c.x - s * 0.9, c.y + s * 0.1),
                pos2(c.x - s * 0.9, c.y + s),
                pos2(c.x + s * 0.9, c.y + s),
                pos2(c.x + s * 0.9, c.y + s * 0.1),
            ]);
        }
        Icon::Book => {
            for side in [-1.0, 1.0] {
                path(vec![
                    pos2(c.x, c.y - s * 0.6),
                    pos2(c.x + side * s, c.y - s * 0.85),
                    pos2(c.x + side * s, c.y + s * 0.7),
                    pos2(c.x, c.y + s * 0.95),
                ]);
            }
            path(vec![pos2(c.x, c.y - s * 0.6), pos2(c.x, c.y + s * 0.95)]);
        }
        Icon::Home => {
            path(vec![
                pos2(c.x - s * 0.95, c.y - s * 0.05),
                pos2(c.x, c.y - s * 0.9),
                pos2(c.x + s * 0.95, c.y - s * 0.05),
            ]);
            path(vec![
                pos2(c.x - s * 0.7, c.y - s * 0.3),
                pos2(c.x - s * 0.7, c.y + s * 0.9),
                pos2(c.x + s * 0.7, c.y + s * 0.9),
                pos2(c.x + s * 0.7, c.y - s * 0.3),
            ]);
            path(vec![
                pos2(c.x - s * 0.22, c.y + s * 0.9),
                pos2(c.x - s * 0.22, c.y + s * 0.3),
                pos2(c.x + s * 0.22, c.y + s * 0.3),
                pos2(c.x + s * 0.22, c.y + s * 0.9),
            ]);
        }
        Icon::Palette => {
            painter.circle_stroke(c, s * 0.95, line);
            for (k, a) in [-2.4f32, -1.4, -0.4].into_iter().enumerate() {
                let p = c + vec2(a.cos(), a.sin()) * s * 0.5;
                painter.circle_filled(p, s * 0.15 + 0.3 * k as f32, color);
            }
        }
        Icon::Restart => {
            // Tres cuartos de círculo y la punta de la flecha al final.
            let r = s * 0.8;
            let arc: Vec<Pos2> = (0..=16)
                .map(|i| {
                    let a = -1.2 + 4.6 * i as f32 / 16.0;
                    c + vec2(a.cos(), a.sin()) * r
                })
                .collect();
            let end = arc[0];
            path(arc);
            painter.add(egui::Shape::convex_polygon(
                vec![
                    end + vec2(-s * 0.45, -s * 0.15),
                    end + vec2(s * 0.35, -s * 0.35),
                    end + vec2(s * 0.05, s * 0.4),
                ],
                color,
                Stroke::NONE,
            ));
        }
    }
}

/// Un botón de la barra: icono y palabra, sin fondo hasta que se pasa por
/// encima. Si lleva menú, el menú se abre debajo y el botón queda marcado;
/// `on` lo marca también, para lo que se enciende y se apaga. `compact` deja
/// solo el icono, con la palabra al pasar por encima, cuando falta sitio.
pub fn bar_button(
    ui: &mut egui::Ui,
    kind: Icon,
    label: &str,
    on: bool,
    compact: bool,
    t: &Theme,
    menu: Option<&mut dyn FnMut(&mut egui::Ui)>,
) -> egui::Response {
    let font = FontId::new(13.0, theme::bold());
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, t.text);
    let size = if compact {
        vec2(36.0, 30.0)
    } else {
        vec2(galley.size().x + 44.0, 30.0)
    };
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let open = on
        || menu.is_some()
            && egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&response));
    let enabled = ui.is_enabled();
    let hot = enabled && (response.hovered() || open);
    let painter = ui.painter();
    // Fondo suave al pasar y una línea de acento debajo.
    if hot {
        painter.rect_filled(rect.shrink2(vec2(0.0, 1.0)), BUTTON_RADIUS, t.raised);
        accent_line(painter, rect, t);
    }
    let (icon_color, text_color) = match (enabled, hot) {
        (false, _) => (t.gutter, t.gutter),
        (true, true) => (t.accent, t.text),
        (true, false) => (t.dim, t.dim),
    };
    if compact {
        icon(painter, rect.center(), 13.0, kind, icon_color);
    } else {
        icon(
            painter,
            pos2(rect.left() + 18.0, rect.center().y),
            13.0,
            kind,
            icon_color,
        );
        painter.galley(
            pos2(rect.left() + 32.0, rect.center().y - galley.size().y / 2.0),
            galley,
            text_color,
        );
    }
    if let Some(add_contents) = menu {
        egui::Popup::menu(&response).gap(10.0).show(|ui| {
            ui.set_min_width(230.0);
            add_contents(ui);
        });
    }
    let response = if compact {
        response.on_hover_text(label)
    } else {
        response
    };
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Un diálogo: una ventana más, sobre el resto oscurecido.
pub fn modal(id: &str, t: &Theme) -> egui::Modal {
    egui::Modal::new(egui::Id::new(id))
        .backdrop_color(Color32::from_black_alpha(150))
        .frame(
            egui::Frame::new()
                .fill(t.bar)
                .stroke(Stroke::new(1.0, t.raised))
                .corner_radius(16.0)
                .inner_margin(22.0),
        )
}

/// La línea de color que marca el botón bajo el ratón.
fn accent_line(painter: &egui::Painter, rect: Rect, t: &Theme) {
    let line = Rect::from_min_max(
        pos2(rect.left() + 10.0, rect.bottom() - 2.0),
        pos2(rect.right() - 10.0, rect.bottom()),
    );
    painter.rect_filled(line, 1.0, t.accent);
}

/// Un botón rectangular. El principal va relleno del color de acento; el
/// otro, con un fondo suave que se aclara al pasar.
pub fn pill(
    ui: &mut egui::Ui,
    label: &str,
    icon_kind: Option<Icon>,
    primary: bool,
    t: &Theme,
) -> egui::Response {
    let font = FontId::new(13.0, theme::bold());
    let ink_base = if primary {
        theme::ink_on(t.accent)
    } else {
        t.text
    };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font, ink_base);
    let icon_space = if icon_kind.is_some() { 20.0 } else { 0.0 };
    let size = vec2(galley.size().x + 32.0 + icon_space, 30.0);
    let enabled = ui.is_enabled();
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    let hot = enabled && response.hovered();
    let painter = ui.painter();
    let (fill, stroke, ink) = match (primary, enabled) {
        (_, false) => (t.raised.gamma_multiply(0.25), Stroke::NONE, t.gutter),
        (true, true) => (
            if hot {
                t.accent.lerp_to_gamma(Color32::WHITE, 0.12)
            } else {
                t.accent
            },
            Stroke::NONE,
            ink_base,
        ),
        (false, true) => (
            if hot {
                t.raised
            } else {
                t.raised.gamma_multiply(0.55)
            },
            Stroke::NONE,
            t.text,
        ),
    };
    painter.rect(rect, BUTTON_RADIUS, fill, stroke, egui::StrokeKind::Inside);
    if hot && !primary {
        accent_line(painter, rect, t);
    }
    let mut x = rect.left() + 16.0;
    if let Some(kind) = icon_kind {
        icon(painter, pos2(x + 6.0, rect.center().y), 11.0, kind, ink);
        x += icon_space;
    }
    painter.galley(
        pos2(x, rect.center().y - galley.size().y / 2.0),
        galley,
        ink,
    );
    if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    }
}

/// Botón redondo del transporte.
pub fn round_button(
    ui: &mut egui::Ui,
    kind: Icon,
    size: f32,
    fill: Color32,
    enabled: bool,
    t: &Theme,
) -> egui::Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(size, size), sense);
    let fill = match (
        enabled,
        response.hovered(),
        response.is_pointer_button_down_on(),
    ) {
        (false, ..) => fill.gamma_multiply(0.4),
        (true, _, true) => fill.lerp_to_gamma(Color32::BLACK, 0.15),
        (true, true, false) => fill.lerp_to_gamma(Color32::WHITE, 0.12),
        (true, false, false) => fill,
    };
    let ink = if enabled { theme::ink_on(fill) } else { t.dim };
    ui.painter().rect_filled(rect, size * 0.22, fill);
    icon(ui.painter(), rect.center(), size * 0.36, kind, ink);
    if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    }
}

/// Lo que ocupa [`volume`] a lo ancho.
pub const VOLUME_WIDTH: f32 = 24.0 + 96.0 + 48.0;

/// Volumen: un altavoz que silencia y una línea fina que se arrastra o se
/// gira con la rueda. Devuelve el volumen nuevo si cambió.
pub fn volume(ui: &mut egui::Ui, value: f32, t: &Theme) -> Option<f32> {
    let mut changed = None;
    let size = vec2(VOLUME_WIDTH, 30.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let speaker_rect = Rect::from_min_size(rect.min, vec2(24.0, rect.height()));
    let line = Rect::from_x_y_ranges(
        speaker_rect.right() + 6.0..=speaker_rect.right() + 90.0,
        rect.center().y - 1.5..=rect.center().y + 1.5,
    );
    let pointer = response.interact_pointer_pos();
    if let Some(p) = pointer {
        if speaker_rect.contains(p) {
            if response.clicked() {
                changed = Some(if value > 0.0 { 0.0 } else { 0.7 });
            }
        } else {
            changed = Some(((p.x - line.left()) / line.width()).clamp(0.0, 1.0));
        }
    }
    if response.hovered() {
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll != 0.0 {
            changed = Some((value + scroll / 800.0).clamp(0.0, 1.0));
        }
    }
    let v = changed.unwrap_or(value);
    let hot = response.hovered() || response.dragged();
    let painter = ui.painter();
    let color = if hot { t.accent } else { t.dim };
    speaker(painter, speaker_rect.center(), v, color);
    painter.rect_filled(line, 1.5, t.raised);
    let mut fill = line;
    fill.set_width(line.width() * v);
    painter.rect_filled(fill, 1.5, t.accent);
    if hot {
        painter.circle_filled(pos2(fill.right(), line.center().y), 5.0, t.text);
    }
    painter.text(
        pos2(line.right() + 10.0, rect.center().y),
        Align2::LEFT_CENTER,
        format!("{:.0}%", v * 100.0),
        FontId::new(13.0, theme::bold()),
        if v > 0.0 { t.text } else { t.dim },
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(
            "Volumen de escucha. No cambia lo que se exporta:\n\
             el WAV y el vídeo salen siempre al nivel de la pieza.",
        );
    changed
}

/// Un altavoz con más ondas cuanto más volumen; tachado en silencio.
fn speaker(painter: &egui::Painter, c: Pos2, volume: f32, color: Color32) {
    let c = c - vec2(4.0, 0.0);
    let body = vec![
        pos2(c.x - 5.0, c.y - 3.0),
        pos2(c.x - 2.0, c.y - 3.0),
        pos2(c.x + 3.0, c.y - 7.0),
        pos2(c.x + 3.0, c.y + 7.0),
        pos2(c.x - 2.0, c.y + 3.0),
        pos2(c.x - 5.0, c.y + 3.0),
    ];
    painter.add(egui::Shape::convex_polygon(body, color, Stroke::NONE));
    let stroke = Stroke::new(1.5, color);
    if volume <= 0.0 {
        let x = c.x + 9.0;
        painter.line_segment([pos2(x - 3.0, c.y - 3.0), pos2(x + 3.0, c.y + 3.0)], stroke);
        painter.line_segment([pos2(x - 3.0, c.y + 3.0), pos2(x + 3.0, c.y - 3.0)], stroke);
        return;
    }
    let waves = 1 + (volume * 1.99) as usize;
    for k in 0..waves {
        let r = 5.0 + 3.5 * k as f32;
        let points: Vec<_> = (0..=8)
            .map(|i| {
                let a = -0.8 + 1.6 * i as f32 / 8.0;
                pos2(c.x + 3.0 + r * a.cos(), c.y + r * a.sin())
            })
            .collect();
        painter.add(egui::Shape::line(points, stroke));
    }
}

/// Una tecla dibujada, para enseñar atajos.
pub fn keycap(painter: &egui::Painter, at: Pos2, key: &str, t: &Theme) -> Rect {
    let font = FontId::new(10.5, theme::bold());
    let galley = painter.layout_no_wrap(key.to_string(), font, t.dim);
    let rect = Rect::from_min_size(at, vec2(galley.size().x + 10.0, 17.0));
    let shadow = Color32::BLACK.gamma_multiply(0.5);
    painter.rect_filled(rect.translate(vec2(0.0, 1.5)), 4.0, shadow);
    painter.rect_filled(rect, 4.0, t.raised);
    painter.galley(rect.center() - galley.size() / 2.0, galley, t.dim);
    rect
}

/// Tamaño del fondo borroso, en píxeles.
pub const BLUR_SIZE: [usize; 2] = [48, 27];

/// La vista previa reducida a unos pocos píxeles y suavizada: estirada
/// detrás de las ventanas queda como un fondo borroso que cambia con la
/// música.
pub fn blurred(rgba: &[u8], width: usize, height: usize) -> egui::ColorImage {
    let [w, h] = BLUR_SIZE;
    let (cw, ch) = (width / w, height / h);
    let mut small = vec![[0f32; 3]; w * h];
    for (i, cell) in small.iter_mut().enumerate() {
        let (cx, cy) = (i % w, i / w);
        let mut sum = [0f32; 3];
        let mut n = 0.0;
        // Basta con uno de cada cuatro píxeles en cada dirección.
        for y in (cy * ch..(cy + 1) * ch).step_by(4) {
            for x in (cx * cw..(cx + 1) * cw).step_by(4) {
                let p = (y * width + x) * 4;
                for (k, s) in sum.iter_mut().enumerate() {
                    *s += rgba[p + k] as f32;
                }
                n += 1.0;
            }
        }
        *cell = sum.map(|s| s / n);
    }
    // Una pasada más de desenfoque, para que no se noten los bloques.
    let mut pixels = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let mut sum = [0f32; 3];
            let mut n = 0.0;
            for sy in y.saturating_sub(1)..(y + 2).min(h) {
                for sx in x.saturating_sub(1)..(x + 2).min(w) {
                    for (k, s) in sum.iter_mut().enumerate() {
                        *s += small[sy * w + sx][k];
                    }
                    n += 1.0;
                }
            }
            let [r, g, b] = sum.map(|s| (s / n) as u8);
            pixels.push(Color32::from_rgb(r, g, b));
        }
    }
    egui::ColorImage::new([w, h], pixels)
}
