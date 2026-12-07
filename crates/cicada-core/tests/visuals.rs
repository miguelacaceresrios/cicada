//! `ver`: cómo se ven las pistas y las secciones, escrito en el código.

use cicada_core::compile;
use cicada_core::visual::{Backdrop, Color, Look, Scene, Shape};

fn errors(src: &str) -> Vec<String> {
    compile(src)
        .err()
        .unwrap_or_default()
        .into_iter()
        .map(|d| d.message)
        .collect()
}

#[test]
fn a_track_takes_a_shape_and_a_color() {
    let p = compile("ver kick onda roja\nkick x...\n").unwrap();
    assert_eq!(
        p.tracks[0].look,
        Some(Look {
            shape: Shape::Onda,
            color: Some(Color::Rojo),
        })
    );
}

#[test]
fn words_agree_in_gender_and_accents_are_optional() {
    let p = compile("ver túnel blancos\nver kick texto \"GABBER\" blanca\nkick x...\n").unwrap();
    let section = &p.sections[0];
    assert_eq!(
        section.backdrop,
        Some(Backdrop {
            scene: Scene::Tunel,
            color: Some(Color::Blanco),
        })
    );
    assert_eq!(
        p.tracks[0].look.as_ref().unwrap().shape,
        Shape::Texto("GABBER".into())
    );
}

#[test]
fn the_most_specific_line_wins() {
    let src = "\
ver rayos
ver drop niebla azul
visual:
  kick zoom

intro 2:
  kick x...
drop 2:
  kick x...
drop2 2:
  ver nada
  ver kick corte
  kick x...
";
    let p = compile(src).unwrap();
    let scenes: Vec<Scene> = p
        .sections
        .iter()
        .map(|s| s.backdrop.unwrap().scene)
        .collect();
    // La pieza, el nombre de la sección y la sección misma, por ese orden.
    assert_eq!(scenes, [Scene::Rayos, Scene::Niebla, Scene::Nada]);
    assert_eq!(p.tracks[0].look.as_ref().unwrap().shape, Shape::Zoom);
    assert_eq!(p.sections[2].looks[0].1.shape, Shape::Corte);
}

#[test]
fn without_ver_nothing_is_fixed() {
    // Lo que no se escribe lo decide el motor visual según el sonido.
    let p = compile("drop 4:\n  kick x...\n").unwrap();
    assert_eq!(p.tracks[0].look, None);
    assert_eq!(p.sections[0].backdrop, None);
}

#[test]
fn visuals_do_not_change_the_sound() {
    let plain = compile("bpm 200\ndrop 2:\n  kick x...\n").unwrap();
    let seen = compile("bpm 200\nver kick onda\ndrop 2:\n  ver rayos\n  kick x...\n").unwrap();
    assert!(plain.sounds_like(&seen));
}

#[test]
fn mistakes_say_what_to_write() {
    assert_eq!(
        errors("ver kick rayos\nkick x...\n"),
        ["no conozco la forma `rayos`"]
    );
    assert_eq!(
        errors("drop 2:\n  ver onda\n  kick x...\n"),
        ["no conozco el fondo `onda`"]
    );
    assert_eq!(
        errors("ver kick onda morada\nkick x...\n"),
        ["`morada` no es un color"]
    );
    assert_eq!(
        errors("ver bombo onda\nkick x...\n"),
        ["no hay ninguna pista ni sección llamada `bombo`"]
    );
    assert_eq!(
        errors("ver kick texto\nkick x...\n"),
        ["falta el texto entre comillas"]
    );
    assert_eq!(
        errors("ver kick onda \"hola\"\nkick x...\n"),
        ["solo `texto` lleva algo entre comillas"]
    );
}
