//! Una fila de la lista de pistas y el patrón que dibuja.

use super::*;

/// Ancho de la columna de nombres en la lista de pistas.
const NAME_WIDTH: f32 = 160.0;
/// Lo que ocupa cada sección en el mapa de la derecha de cada pista.
const MAP_STEP: f32 = 11.0;
/// Ancho del fader de cada pista.
const FADER_WIDTH: f32 = 60.0;
/// El fader va de 0 a este `gain`; 1 queda en el medio.
const FADER_TOP: f32 = 2.0;
/// Lo que muestra el medidor, en dB contra el limitador: de -36 a +6.
const METER_FLOOR: f32 = -36.0;
const METER_CEIL: f32 = 6.0;

/// Lo que dice una fila de la lista de pistas.
pub(super) struct Row<'a> {
    pub(super) track: &'a Track,
    /// En qué secciones entra, separadas por `·`.
    pub(super) sections: &'a str,
    /// Cada sección de la pieza con su color y si la pista toca en ella.
    pub(super) map: &'a [(Color32, bool)],
    /// La sección que suena.
    pub(super) now: Option<usize>,
    /// Si la pieza la toca en algún momento.
    pub(super) used: bool,
    /// Cuánto pega ahora, de 0 a 1.
    pub(super) playing: f32,
    /// Sus pasos en la sección de ahora.
    pub(super) slots: &'a [&'a Slot],
    /// Por dónde va el ciclo, de 0 a 1.
    pub(super) at: Option<f32>,
    /// Silenciada a mano.
    pub(super) muted: bool,
    /// La única que suena.
    pub(super) soloed: bool,
    /// No se oye: silenciada, o hay otra sola.
    pub(super) silent: bool,
    /// Su `gain`, o lo que marca el fader mientras se arrastra.
    pub(super) gain: f32,
    /// Dónde se declara, si no es en esta pieza: entonces el fader no la
    /// cambia desde aquí.
    pub(super) elsewhere: Option<&'a str>,
    /// Cuánto suena ahora, contra el limitador: 1 es donde empieza a apretar.
    pub(super) level: f32,
}

/// Lo que se pulsó en una fila.
pub(super) enum RowAction {
    Mute,
    Solo,
    /// El fader se mueve a ese `gain`.
    Gain(f32),
    /// Clic en la fila: ir a su línea en el código.
    Jump,
}

/// Una fila de la lista de pistas. Se pinta a mano para que el fondo entero
/// pueda encenderse cuando la pista suena y nada se salga por la derecha.
pub(super) fn track_row(ui: &mut egui::Ui, t: &Theme, row: &Row) -> Option<RowAction> {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
    let painter = ui.painter_at(rect);
    let color = t.role(Role::of(row.track));
    let color = if row.silent {
        color.gamma_multiply(0.3)
    } else {
        color
    };
    let glow = if row.silent {
        0.0
    } else if response.hovered() {
        row.playing.max(0.3)
    } else {
        row.playing
    };
    if glow > 0.01 {
        painter.rect_filled(rect, 6.0, color.gamma_multiply(0.12 * glow));
    }
    let chip = egui::Rect::from_center_size(
        pos2(rect.left() + 8.0 + 1.5 * row.playing, rect.center().y),
        vec2(4.0 + 3.0 * row.playing, 24.0),
    );
    painter.rect_filled(
        chip,
        2.0,
        if row.used {
            color
        } else {
            color.gamma_multiply(0.35)
        },
    );

    let (name_color, info_color) = if row.used && !row.silent {
        (t.text, t.dim)
    } else {
        (t.gutter, t.gutter)
    };
    // Lo que cabe, de más a menos importante: el nombre con M y S, el
    // fader, el patrón y el mapa de secciones. Nada se sale de la fila.
    let name_x = rect.left() + 22.0;
    let controls = name_x + (rect.width() * 0.34).clamp(120.0, NAME_WIDTH);
    let fader_right = controls + 2.0 + FADER_WIDTH;
    let show_fader = fader_right <= rect.right() - 6.0;
    let lane_left = fader_right + 14.0;
    let map_width = MAP_STEP * row.map.len() as f32 + 18.0;
    let show_map = rect.right() - map_width - lane_left >= 100.0;
    let lane_right = if show_map {
        rect.right() - map_width
    } else {
        rect.right() - 8.0
    };
    let show_lane = lane_right - lane_left >= 40.0;
    // Lo que no cabe antes de M y S se recorta con «…», nunca a media letra.
    let room = controls - 54.0 - name_x;
    let name_font = FontId::new(13.0, theme::bold());
    painter.text(
        pos2(name_x, rect.top() + 12.0),
        Align2::LEFT_CENTER,
        widgets::elide(&painter, &row.track.name, &name_font, room),
        name_font,
        name_color,
    );
    // Cómo suena: el sonido y sus efectos. `kick kick` no dice nada, así que
    // el sonido solo se muestra si no es el nombre de la pista.
    let sound = row.track.sound.describe();
    let style = row.track.tone.style.map(|s| s.name().to_string());
    let how: Vec<String> = [
        (sound != row.track.name).then_some(sound),
        style,
        Some(row.track.tone.describe()),
        Some(row.track.fx.describe()),
    ]
    .into_iter()
    .flatten()
    .filter(|part| !part.is_empty())
    .collect();
    let how_font = FontId::monospace(11.0);
    painter.text(
        pos2(name_x, rect.top() + 27.0),
        Align2::LEFT_CENTER,
        widgets::elide(&painter, &how.join("  "), &how_font, room),
        how_font,
        info_color,
    );

    // M silencia y S deja sola: solo afectan a lo que se oye, no a lo que
    // se exporta.
    let mut action = None;
    for (k, (label, on, kind, help)) in [
        (
            "M",
            row.muted,
            RowAction::Mute,
            "Silenciar mientras escuchas",
        ),
        ("S", row.soloed, RowAction::Solo, "Oír solo esta pista"),
    ]
    .into_iter()
    .enumerate()
    {
        let c = pos2(controls - 40.0 + 21.0 * k as f32, rect.center().y);
        let button = egui::Rect::from_center_size(c, vec2(18.0, 18.0));
        let id = egui::Id::new(("ms", &row.track.name, k));
        let response = ui.interact(button, id, Sense::click());
        let fill = match (on, k) {
            (true, 0) => t.accent,
            (true, _) => t.ok,
            (false, _) if response.hovered() => t.raised,
            _ => t.track,
        };
        painter.rect_filled(button, 4.0, fill);
        let ink = if on { theme::ink_on(fill) } else { t.dim };
        painter.text(
            c,
            Align2::CENTER_CENTER,
            label,
            FontId::new(10.0, theme::bold()),
            ink,
        );
        if response
            .on_hover_text(help)
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            action = Some(kind);
        }
    }

    if show_fader {
        let fader = egui::Rect::from_x_y_ranges(
            controls + 2.0..=fader_right,
            rect.center().y - 11.0..=rect.center().y + 11.0,
        );
        if let Some(gain) = fader_and_meter(ui, &painter, fader, row, color, t) {
            action = Some(RowAction::Gain(gain));
        }
    }

    if show_lane {
        let lane = egui::Rect::from_x_y_ranges(
            lane_left..=lane_right,
            rect.center().y - 10.0..=rect.center().y + 10.0,
        );
        pattern(&painter, lane, row, color, t);
    }

    let map = if show_map { row.map } else { &[] };
    for (k, &(section, plays)) in map.iter().enumerate() {
        let c = pos2(
            lane_right + 18.0 + MAP_STEP * (k as f32 + 0.5),
            rect.center().y,
        );
        if row.now == Some(k) {
            painter.circle_stroke(c, 5.5, Stroke::new(1.0, t.text.gamma_multiply(0.6)));
        }
        if plays {
            painter.circle_filled(c, 3.5, section);
        } else {
            painter.circle_stroke(c, 3.0, Stroke::new(1.0, t.raised));
        }
    }
    // Lo que se recortó arriba se lee entero al pasar por encima.
    let mut help = Vec::new();
    if !how.is_empty() {
        help.push(how.join("  "));
    }
    if !row.sections.is_empty() {
        help.push(format!("Toca en {}", row.sections));
    }
    help.push("Clic: ir a su línea en el código".to_string());
    let response = response
        .on_hover_text(help.join("\n"))
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    if action.is_none() && response.clicked() {
        action = Some(RowAction::Jump);
    }
    action
}

/// El fader de la pista, que escribe su `gain` en el código, y debajo cuánto
/// suena ahora. Devuelve el `gain` nuevo si se está moviendo.
fn fader_and_meter(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    rect: egui::Rect,
    row: &Row,
    color: Color32,
    t: &Theme,
) -> Option<f32> {
    let id = egui::Id::new(("fader", &row.track.name));
    // Siempre se queda con el ratón, aunque no se pueda mover: si no, la
    // fila de debajo enseñaría también su ayuda, una encima de otra.
    let response = ui.interact(rect, id, Sense::click_and_drag());
    let (x0, x1) = (rect.left() + 3.0, rect.right() - 3.0);
    let x_of = |gain: f32| x0 + (x1 - x0) * (gain / FADER_TOP).clamp(0.0, 1.0);

    // El fader: una raya con lo que da hasta el `gain`, y el tirador.
    let y = rect.center().y - 3.0;
    let line = egui::Rect::from_x_y_ranges(x0..=x1, y - 1.5..=y + 1.5);
    painter.rect_filled(line, 1.5, t.track);
    let on = response.dragged() || response.hovered();
    painter.rect_filled(
        line.with_max_x(x_of(row.gain)),
        1.5,
        color.gamma_multiply(if on { 0.8 } else { 0.5 }),
    );
    // Una marca en 1, que es donde suena tal cual.
    let unity = x_of(1.0);
    painter.line_segment(
        [pos2(unity, y - 4.0), pos2(unity, y - 2.5)],
        Stroke::new(1.0, t.gutter),
    );
    let handle = egui::Rect::from_center_size(pos2(x_of(row.gain), y), vec2(4.0, 12.0));
    let ink = if row.elsewhere.is_some() {
        t.gutter
    } else if on {
        t.text
    } else {
        t.dim
    };
    painter.rect_filled(handle, 1.5, ink);

    // El medidor: de -36 a +6 dB; lo que pasa de 0 hace trabajar al limitador.
    let my = rect.center().y + 7.0;
    let meter = egui::Rect::from_x_y_ranges(x0..=x1, my - 1.5..=my + 1.5);
    painter.rect_filled(meter, 1.5, t.track.gamma_multiply(0.7));
    let frac = |db: f32| ((db - METER_FLOOR) / (METER_CEIL - METER_FLOOR)).clamp(0.0, 1.0);
    let zero = x0 + (x1 - x0) * frac(0.0);
    if row.level > 0.0 {
        let db = 20.0 * row.level.log10();
        let end = x0 + (x1 - x0) * frac(db);
        painter.rect_filled(meter.with_max_x(end.min(zero)), 1.5, color);
        if end > zero {
            painter.rect_filled(
                egui::Rect::from_x_y_ranges(zero..=end, meter.y_range()),
                1.5,
                t.accent,
            );
        }
    }
    painter.line_segment(
        [pos2(zero, my - 3.0), pos2(zero, my + 3.0)],
        Stroke::new(1.0, t.gutter),
    );

    let help = match row.elsewhere {
        Some(file) => format!(
            "gain {} · se declara en {file}: cámbialo allí",
            crate::gain::format_gain(row.gain)
        ),
        None => format!(
            "gain {} · arrastra para cambiarlo en el código · doble clic: 1\n\
             Debajo, cuánto suena: en rojo, lo que aprieta el limitador",
            crate::gain::format_gain(row.gain)
        ),
    };
    let response = response.on_hover_text(help);
    if row.elsewhere.is_some() {
        return None;
    }
    let response = response.on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
    if response.double_clicked() {
        return Some(1.0);
    }
    if (response.dragged() || response.clicked())
        && let Some(pos) = response.interact_pointer_pos()
    {
        let gain = ((pos.x - x0) / (x1 - x0) * FADER_TOP).clamp(0.0, FADER_TOP);
        // Cerca de 1 se queda en 1, que es fácil de perder arrastrando.
        let gain = if (gain - 1.0).abs() < 0.04 {
            1.0
        } else {
            (gain * 100.0).round() / 100.0
        };
        return Some(gain);
    }
    None
}

/// Los pasos de una pista en la sección de ahora, como en un secuenciador:
/// los golpes son bloques (más altos si van acentuados) y las notas y los
/// trozos, rayas a su altura. Se enciende el paso que suena.
fn pattern(painter: &egui::Painter, lane: egui::Rect, row: &Row, color: Color32, t: &Theme) {
    painter.rect_filled(lane, 4.0, t.track.gamma_multiply(0.7));
    // Los cuartos del ciclo, para leer el ritmo de un vistazo.
    for q in 1..4 {
        let x = lane.left() + lane.width() * q as f32 / 4.0;
        painter.line_segment(
            [pos2(x, lane.top() + 3.0), pos2(x, lane.bottom() - 3.0)],
            Stroke::new(1.0, t.raised),
        );
    }
    if row.slots.is_empty() {
        return;
    }
    // Las notas y los trozos se dibujan a su altura: más arriba cuanto más
    // aguda la nota o más alto el número del trozo.
    let notes = row.slots.iter().filter_map(|s| match s.atom {
        Atom::Note(n) | Atom::Slice(n) => Some(n),
        _ => None,
    });
    let (low, high) = notes.fold((u8::MAX, 0), |(lo, hi), n| (lo.min(n), hi.max(n)));
    let inner = lane.shrink2(vec2(2.0, 3.0));
    for slot in row.slots {
        let start = slot.offset.to_f64() as f32;
        let length = slot.duration.to_f64() as f32;
        let x0 = inner.left() + inner.width() * start;
        let x1 = (x0 + inner.width() * length - 2.0).max(x0 + 2.0);
        let lit = row
            .at
            .is_some_and(|at| at >= start && at < start + length && row.playing > 0.05);
        let block = match slot.atom {
            Atom::Note(n) | Atom::Slice(n) => {
                let k = if high > low {
                    (n - low) as f32 / (high - low) as f32
                } else {
                    0.5
                };
                let y = inner.bottom() - 2.5 - k * (inner.height() - 5.0);
                egui::Rect::from_x_y_ranges(x0..=x1, y - 2.5..=y + 2.5)
            }
            Atom::Accent => egui::Rect::from_x_y_ranges(x0..=x1, inner.y_range()),
            _ => egui::Rect::from_x_y_ranges(
                x0..=x1,
                inner.top() + inner.height() * 0.35..=inner.bottom(),
            ),
        };
        let fill = match (lit, row.used) {
            (true, _) => color,
            (false, true) => color.gamma_multiply(0.45),
            (false, false) => color.gamma_multiply(0.2),
        };
        if lit {
            painter.rect_filled(block.expand(2.0), 3.0, color.gamma_multiply(0.3));
        }
        if slot.atom == Atom::Maybe {
            // Los `?` pueden sonar o no: solo el contorno.
            painter.rect_stroke(block, 1.5, Stroke::new(1.0, fill), egui::StrokeKind::Inside);
        } else {
            painter.rect_filled(block, 1.5, fill);
        }
    }
    if let Some(at) = row.at {
        let x = inner.left() + inner.width() * at;
        painter.line_segment(
            [pos2(x, lane.top()), pos2(x, lane.bottom())],
            Stroke::new(1.0, t.text.gamma_multiply(0.5)),
        );
    }
}
