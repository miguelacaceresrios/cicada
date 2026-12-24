//! Aspecto de CICADA Studio. Hay varios temas, que se eligen desde el menú
//! «Tema»; todos usan la tipografía del vídeo.

use std::sync::Arc;

use cicada_core::SectionKind;
use cicada_visual::palette::{self, Token};
use cicada_visual::timeline::Role;
use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke};

pub struct Theme {
    pub name: &'static str,
    /// La lana del fondo; `None`, el fondo transparente: la vista previa
    /// desenfocada, que cambia de color con la música.
    pub wool: Option<Wool>,
    pub bg: Color32,
    pub editor_bg: Color32,
    /// Barra superior.
    pub bar: Color32,
    /// Botones, tarjetas y superficies que se pueden tocar.
    pub raised: Color32,
    /// Fondo de las barras vacías: medidores, línea de tiempo.
    pub track: Color32,
    pub text: Color32,
    pub dim: Color32,
    /// Números de línea: apagados para que no compitan con el código.
    pub gutter: Color32,
    pub ok: Color32,
    pub accent: Color32,
    /// Intro y outro, build, drop, break y cualquier otra.
    sections: [Color32; 5],
    /// Kick, snare, hat y notas.
    roles: [Color32; 4],
    /// Texto, comentario, palabra clave, número y cabecera de sección.
    syntax: [Color32; 5],
}

/// Un jersey de fondo: el color de la hebra, el del dibujo y el dibujo.
/// Los dos tonos van cerca: se nota la lana, no el estampado.
#[derive(Clone, Copy)]
pub struct Wool {
    pub yarn: Color32,
    pub second: Color32,
    pub motif: Motif,
}

/// Los dibujos que se tejen con la segunda hebra, punto a punto.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Motif {
    /// Sin dibujo.
    Plain,
    /// Puntitos sueltos, como los jerséis noruegos.
    Seeds,
    /// Zigzag suave.
    Zigzag,
    /// Copos de nieve.
    Snow,
    /// Franjas anchas.
    Stripes,
    /// Rombos.
    Argyle,
    /// Cuadros grandes.
    Checks,
}

const fn wool(yarn: Color32, second: Color32, motif: Motif) -> Option<Wool> {
    Some(Wool {
        yarn,
        second,
        motif,
    })
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

pub const THEMES: [Theme; 9] = [
    Theme {
        name: "Noche",
        wool: None,
        bg: rgb(13, 14, 21),
        editor_bg: rgb(20, 21, 31),
        bar: rgb(26, 27, 38),
        raised: rgb(47, 52, 76),
        track: rgb(34, 37, 55),
        text: rgb(192, 202, 245),
        dim: rgb(140, 150, 196),
        gutter: rgb(86, 95, 137),
        ok: rgb(158, 206, 106),
        accent: rgb(247, 118, 142),
        sections: [
            rgb(187, 154, 247),
            rgb(255, 158, 100),
            rgb(247, 118, 142),
            rgb(122, 162, 247),
            rgb(86, 95, 137),
        ],
        roles: [
            rgb(247, 118, 142),
            rgb(192, 202, 245),
            rgb(224, 175, 104),
            rgb(125, 207, 255),
        ],
        syntax: [
            rgb(192, 202, 245),
            rgb(86, 95, 137),
            rgb(125, 207, 255),
            rgb(255, 158, 100),
            rgb(187, 154, 247),
        ],
    },
    Theme {
        name: "Lavanda",
        wool: wool(rgb(62, 56, 92), rgb(88, 78, 126), Motif::Seeds),
        bg: rgb(17, 17, 27),
        editor_bg: rgb(24, 24, 37),
        bar: rgb(30, 30, 46),
        raised: rgb(55, 56, 78),
        track: rgb(42, 43, 60),
        text: rgb(205, 214, 244),
        dim: rgb(166, 173, 200),
        gutter: rgb(108, 112, 134),
        ok: rgb(166, 227, 161),
        accent: rgb(203, 166, 247),
        sections: [
            rgb(137, 180, 250),
            rgb(250, 179, 135),
            rgb(243, 139, 168),
            rgb(148, 226, 213),
            rgb(127, 132, 156),
        ],
        roles: [
            rgb(243, 139, 168),
            rgb(205, 214, 244),
            rgb(249, 226, 175),
            rgb(148, 226, 213),
        ],
        syntax: [
            rgb(205, 214, 244),
            rgb(108, 112, 134),
            rgb(203, 166, 247),
            rgb(250, 179, 135),
            rgb(243, 139, 168),
        ],
    },
    Theme {
        name: "Rosa",
        wool: wool(rgb(84, 48, 70), rgb(114, 66, 92), Motif::Zigzag),
        bg: rgb(16, 14, 23),
        editor_bg: rgb(25, 23, 36),
        bar: rgb(31, 29, 46),
        raised: rgb(57, 53, 82),
        track: rgb(38, 35, 58),
        text: rgb(224, 222, 244),
        dim: rgb(144, 140, 170),
        gutter: rgb(110, 106, 134),
        ok: rgb(156, 207, 216),
        accent: rgb(235, 111, 146),
        sections: [
            rgb(196, 167, 231),
            rgb(246, 193, 119),
            rgb(235, 111, 146),
            rgb(156, 207, 216),
            rgb(110, 106, 134),
        ],
        roles: [
            rgb(235, 111, 146),
            rgb(224, 222, 244),
            rgb(246, 193, 119),
            rgb(156, 207, 216),
        ],
        syntax: [
            rgb(224, 222, 244),
            rgb(110, 106, 134),
            rgb(156, 207, 216),
            rgb(246, 193, 119),
            rgb(196, 167, 231),
        ],
    },
    Theme {
        name: "Clásico",
        wool: wool(rgb(78, 30, 31), rgb(112, 54, 48), Motif::Snow),
        bg: rgb(14, 12, 13),
        editor_bg: rgb(9, 8, 9),
        bar: rgb(20, 17, 18),
        raised: rgb(36, 31, 32),
        track: rgb(28, 24, 25),
        text: rgb(237, 232, 228),
        dim: rgb(140, 140, 148),
        gutter: rgb(88, 84, 88),
        ok: rgb(120, 210, 140),
        accent: rgb(255, 46, 36),
        sections: [
            rgb(140, 30, 28),
            rgb(220, 110, 50),
            rgb(230, 40, 32),
            rgb(70, 110, 200),
            rgb(110, 100, 104),
        ],
        roles: [
            rgb(255, 46, 36),
            rgb(255, 255, 255),
            rgb(255, 204, 64),
            rgb(77, 219, 255),
        ],
        syntax: [
            rgb(237, 232, 228),
            rgb(102, 102, 115),
            rgb(120, 199, 219),
            rgb(255, 161, 120),
            rgb(255, 46, 36),
        ],
    },
    Theme {
        name: "Neón",
        wool: wool(rgb(24, 42, 64), rgb(30, 68, 88), Motif::Stripes),
        bg: rgb(10, 10, 14),
        editor_bg: rgb(6, 6, 9),
        bar: rgb(15, 15, 21),
        raised: rgb(32, 32, 44),
        track: rgb(22, 22, 31),
        text: rgb(246, 246, 250),
        dim: rgb(150, 152, 175),
        gutter: rgb(72, 74, 96),
        ok: rgb(60, 230, 140),
        accent: rgb(255, 42, 64),
        sections: [
            rgb(124, 58, 255),
            rgb(255, 150, 0),
            rgb(255, 42, 64),
            rgb(0, 190, 255),
            rgb(120, 120, 145),
        ],
        roles: [
            rgb(255, 42, 64),
            rgb(255, 255, 255),
            rgb(255, 214, 0),
            rgb(0, 229, 255),
        ],
        syntax: [
            rgb(245, 245, 250),
            rgb(97, 99, 128),
            rgb(0, 229, 255),
            rgb(255, 214, 0),
            rgb(255, 42, 64),
        ],
    },
    Theme {
        name: "Ácido",
        wool: wool(rgb(42, 54, 28), rgb(64, 82, 36), Motif::Argyle),
        bg: rgb(9, 10, 8),
        editor_bg: rgb(5, 6, 4),
        bar: rgb(14, 16, 12),
        raised: rgb(32, 36, 28),
        track: rgb(22, 25, 19),
        text: rgb(240, 248, 232),
        dim: rgb(150, 165, 140),
        gutter: rgb(70, 80, 64),
        ok: rgb(190, 255, 40),
        accent: rgb(190, 255, 40),
        sections: [
            rgb(60, 80, 255),
            rgb(255, 214, 0),
            rgb(190, 255, 40),
            rgb(255, 40, 200),
            rgb(110, 120, 100),
        ],
        roles: [
            rgb(190, 255, 40),
            rgb(255, 255, 255),
            rgb(255, 214, 0),
            rgb(255, 64, 210),
        ],
        syntax: [
            rgb(240, 248, 232),
            rgb(97, 110, 89),
            rgb(255, 64, 210),
            rgb(190, 255, 40),
            rgb(190, 255, 40),
        ],
    },
    Theme {
        name: "Rotterdam",
        wool: wool(rgb(38, 38, 42), rgb(62, 30, 32), Motif::Checks),
        bg: rgb(0, 0, 0),
        editor_bg: rgb(0, 0, 0),
        bar: rgb(12, 12, 12),
        raised: rgb(38, 38, 38),
        track: rgb(26, 26, 26),
        text: rgb(255, 255, 255),
        dim: rgb(165, 165, 165),
        gutter: rgb(85, 85, 85),
        ok: rgb(90, 230, 120),
        accent: rgb(255, 24, 24),
        sections: [
            rgb(80, 80, 80),
            rgb(255, 200, 0),
            rgb(255, 24, 24),
            rgb(235, 235, 235),
            rgb(110, 110, 110),
        ],
        roles: [
            rgb(255, 24, 24),
            rgb(255, 255, 255),
            rgb(255, 200, 0),
            rgb(255, 140, 0),
        ],
        syntax: [
            rgb(255, 255, 255),
            rgb(107, 107, 107),
            rgb(255, 200, 0),
            rgb(255, 107, 107),
            rgb(255, 24, 24),
        ],
    },
    // Para ver mejor: negro puro, texto blanco y un amarillo que no se
    // pierde. Todo pasa el contraste AAA (7:1) sobre el fondo.
    Theme {
        name: "Alto contraste",
        wool: None,
        bg: rgb(0, 0, 0),
        editor_bg: rgb(0, 0, 0),
        bar: rgb(12, 12, 12),
        raised: rgb(60, 60, 60),
        track: rgb(40, 40, 40),
        text: rgb(255, 255, 255),
        dim: rgb(215, 215, 215),
        gutter: rgb(170, 170, 170),
        ok: rgb(90, 255, 140),
        accent: rgb(255, 221, 0),
        sections: [
            rgb(200, 170, 255),
            rgb(255, 170, 80),
            rgb(255, 221, 0),
            rgb(110, 200, 255),
            rgb(190, 190, 190),
        ],
        roles: [
            rgb(255, 221, 0),
            rgb(255, 255, 255),
            rgb(255, 170, 80),
            rgb(110, 220, 255),
        ],
        syntax: [
            rgb(255, 255, 255),
            rgb(170, 170, 170),
            rgb(110, 220, 255),
            rgb(255, 200, 120),
            rgb(255, 221, 0),
        ],
    },
    // Como la web: fieltro turquesa, tinta azul petróleo y parches de
    // fieltro coral, mostaza y crema cosidos encima.
    Theme {
        name: "Fieltro",
        wool: wool(rgb(143, 211, 201), rgb(143, 211, 201), Motif::Plain),
        bg: rgb(143, 211, 201),
        editor_bg: rgb(250, 245, 230),
        bar: rgb(246, 239, 216),
        raised: rgb(242, 194, 76),
        track: rgb(214, 236, 228),
        text: rgb(21, 66, 76),
        dim: rgb(44, 98, 106),
        gutter: rgb(120, 150, 148),
        ok: rgb(46, 125, 80),
        accent: rgb(201, 84, 58),
        sections: [
            rgb(31, 127, 134),
            rgb(226, 160, 40),
            rgb(239, 138, 114),
            rgb(92, 170, 210),
            rgb(150, 160, 150),
        ],
        roles: [
            rgb(201, 84, 58),
            rgb(21, 66, 76),
            rgb(214, 150, 30),
            rgb(31, 127, 134),
        ],
        syntax: [
            rgb(21, 66, 76),
            rgb(122, 140, 132),
            rgb(31, 120, 128),
            rgb(196, 88, 47),
            rgb(176, 71, 106),
        ],
    },
];
/// El tema de quien todavía no ha elegido ninguno.
pub const DEFAULT: usize = 0;

impl Theme {
    pub fn section(&self, kind: SectionKind) -> Color32 {
        self.sections[match kind {
            SectionKind::Intro | SectionKind::Outro => 0,
            SectionKind::Build => 1,
            SectionKind::Drop | SectionKind::Main => 2,
            SectionKind::Break => 3,
            SectionKind::Custom => 4,
        }]
    }

    pub fn role(&self, role: Role) -> Color32 {
        self.roles[match role {
            Role::Kick => 0,
            Role::Snare => 1,
            Role::Hat => 2,
            Role::Melodic => 3,
        }]
    }

    pub fn token(&self, token: Token) -> Color32 {
        self.syntax[match token {
            Token::Text => 0,
            Token::Comment => 1,
            Token::Keyword => 2,
            Token::Number => 3,
            Token::Header => 4,
        }]
    }

    /// Sus ocho colores, para enseñarlos en fila.
    pub fn blocks(&self) -> [Color32; 8] {
        let [a, b, c, d] = self.roles;
        let [e, f, g, h, _] = self.sections;
        [a, f, c, d, h, e, b, g]
    }

    /// Si es un tema claro: el texto es oscuro sobre un fondo claro.
    pub fn is_light(&self) -> bool {
        ink_on(self.bg) != Color32::WHITE
    }

    /// Los colores que lo resumen en el menú.
    pub fn swatches(&self) -> [Color32; 3] {
        [self.accent, self.sections[3], self.sections[1]]
    }
}

/// El contraste entre dos colores, como lo mide la WCAG: de 1 a 21.
#[cfg(test)]
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let lum = |c: Color32| {
        let ch = |v: u8| {
            let v = v as f32 / 255.0;
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * ch(c.r()) + 0.7152 * ch(c.g()) + 0.0722 * ch(c.b())
    };
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// Texto legible sobre `bg`: negro sobre colores claros, blanco sobre oscuros.
pub fn ink_on(bg: Color32) -> Color32 {
    let luma = 0.299 * bg.r() as f32 + 0.587 * bg.g() as f32 + 0.114 * bg.b() as f32;
    if luma > 150.0 {
        Color32::from_rgb(8, 8, 10)
    } else {
        Color32::WHITE
    }
}

/// Inter seminegrita: títulos, botones y nombres.
pub fn bold() -> FontFamily {
    FontFamily::Name("bold".into())
}

/// JetBrains Mono negrita: números que cambian (el reloj) y la ficha de la
/// pieza, que se lee como una terminal.
pub fn mono_bold() -> FontFamily {
    FontFamily::Name("mono-bold".into())
}

static UI: &[u8] = include_bytes!("../assets/fonts/Inter-400.ttf");
static UI_BOLD: &[u8] = include_bytes!("../assets/fonts/Inter-600.ttf");

/// Toda la interfaz en la letra del vídeo; las de egui quedan detrás para
/// los símbolos que JetBrains Mono no tiene.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "mono".into(),
        Arc::new(FontData::from_static(palette::REGULAR)),
    );
    fonts.font_data.insert(
        "mono-bold".into(),
        Arc::new(FontData::from_static(palette::BOLD)),
    );
    fonts
        .font_data
        .insert("ui".into(), Arc::new(FontData::from_static(UI)));
    fonts
        .font_data
        .insert("ui-bold".into(), Arc::new(FontData::from_static(UI_BOLD)));
    // El texto, en Inter; el código, en JetBrains Mono. Lo que a una le falta
    // lo pone la otra, y detrás quedan las de egui para los símbolos.
    let defaults = fonts.families[&FontFamily::Proportional].clone();
    let family = |first: &[&str]| -> Vec<String> {
        first
            .iter()
            .map(|s| s.to_string())
            .chain(defaults.iter().cloned())
            .collect()
    };
    fonts
        .families
        .insert(FontFamily::Proportional, family(&["ui", "mono"]));
    fonts
        .families
        .insert(FontFamily::Monospace, family(&["mono", "ui"]));
    fonts
        .families
        .insert(self::bold(), family(&["ui-bold", "mono-bold"]));
    fonts
        .families
        .insert(self::mono_bold(), family(&["mono-bold", "ui-bold"]));
    ctx.set_fonts(fonts);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(10.0, 8.0);
        s.spacing.button_padding = egui::vec2(14.0, 7.0);
        s.spacing.menu_margin = egui::Margin::same(8);
        s.spacing.interact_size.y = 26.0;
    });
}

/// Los colores de los widgets de egui: paneles, botones, menús, selección.
pub fn apply(ctx: &egui::Context, t: &Theme) {
    let light = t.is_light();
    let mut v = if light {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    v.panel_fill = t.bg;
    v.window_fill = t.bar;
    v.extreme_bg_color = t.editor_bg;
    v.faint_bg_color = t.bar;
    v.widgets.noninteractive.fg_stroke.color = t.text;
    v.widgets.inactive.fg_stroke.color = t.text;
    v.selection.bg_fill = t.accent.gamma_multiply(0.4);
    v.selection.stroke.color = t.accent;
    v.hyperlink_color = t.accent;
    v.widgets.noninteractive.bg_stroke.color = t.track;
    // Menús y diálogos como ventanas más: esquinas redondas, borde fino y
    // una sombra suave.
    v.window_stroke = Stroke::new(1.0, t.raised);
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = CornerRadius::same(10);
    v.popup_shadow = egui::Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: Color32::from_black_alpha(120),
    };
    if light {
        // Los botones son parches cosidos: tinta encima y una puntada clara
        // alrededor, como los enlaces de la web.
        v.widgets.inactive.fg_stroke.color = t.text;
        v.popup_shadow.color = Color32::from_black_alpha(50);
        v.window_stroke = Stroke::new(1.5, t.text.gamma_multiply(0.35));
    }
    let hovered = t.raised.lerp_to_gamma(Color32::WHITE, 0.15);
    for (w, fill) in [
        (&mut v.widgets.inactive, t.raised),
        (&mut v.widgets.hovered, hovered),
        (
            &mut v.widgets.active,
            t.raised.lerp_to_gamma(t.accent, 0.35),
        ),
        (&mut v.widgets.open, hovered),
    ] {
        w.weak_bg_fill = fill;
        w.bg_stroke = Stroke::NONE;
        w.corner_radius = CornerRadius::same(8);
    }
    if light {
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered] {
            w.bg_stroke = Stroke::new(1.0, t.editor_bg.gamma_multiply(0.9));
            w.corner_radius = CornerRadius::same(12);
        }
    }
    let mode = if light {
        egui::Theme::Light
    } else {
        egui::Theme::Dark
    };
    ctx.set_theme(mode);
    ctx.set_visuals_of(mode, v);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_theme_is_transparent() {
        assert_eq!(THEMES[DEFAULT].name, "Noche");
        assert!(THEMES[DEFAULT].wool.is_none());
    }

    #[test]
    fn text_reads_on_every_theme() {
        for t in &THEMES {
            assert!(contrast(t.text, t.editor_bg) >= 4.5, "{}: texto", t.name);
        }
        let high = THEMES.iter().find(|t| t.name == "Alto contraste").unwrap();
        for (what, c) in [
            ("texto", high.text),
            ("apagado", high.dim),
            ("acento", high.accent),
            ("comentario", high.token(Token::Comment)),
            ("números de línea", high.gutter),
        ] {
            assert!(contrast(c, high.editor_bg) >= 7.0, "alto contraste: {what}");
        }
    }
}
