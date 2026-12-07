//! CICADA IR: el contrato entre el núcleo y los motores de salida (audio,
//! visuales, editor). Es serializable para poder inspeccionarla y testearla.

use serde::Serialize;

use crate::chain::Chain;
use crate::program::{Event, Program, SectionKind};
use crate::time::Rational;
use crate::visual::{Backdrop, Look};

#[derive(Clone, Debug, Serialize)]
pub struct Ir {
    pub version: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artist: Option<String>,
    pub bpm: f64,
    pub beats: u32,
    pub seed: u64,
    pub length_cycles: i64,
    pub seconds_per_cycle: f64,
    pub tracks: Vec<IrTrack>,
    pub sections: Vec<IrSection>,
    pub events: Vec<Event>,
}

#[derive(Clone, Debug, Serialize)]
pub struct IrTrack {
    pub name: String,
    pub sound: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub look: Option<Look>,
}

#[derive(Clone, Debug, Serialize)]
pub struct IrSection {
    pub name: String,
    pub kind: SectionKind,
    pub start: i64,
    pub length: i64,
    pub energy: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backdrop: Option<Backdrop>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
    /// Lo que dibujan algunas pistas solo en esta sección, por nombre.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub looks: Vec<(String, Look)>,
}

impl Program {
    pub fn to_ir(&self) -> Ir {
        Ir {
            version: env!("CARGO_PKG_VERSION"),
            title: self.title.clone(),
            artist: self.artist.clone(),
            bpm: self.bpm,
            beats: self.beats,
            seed: self.seed,
            length_cycles: self.length(),
            seconds_per_cycle: self.seconds_per_cycle(),
            tracks: self
                .tracks
                .iter()
                .map(|t| IrTrack {
                    name: t.name.clone(),
                    sound: t.sound.describe(),
                    look: t.look.clone(),
                })
                .collect(),
            sections: self
                .sections
                .iter()
                .map(|s| IrSection {
                    name: s.name.clone(),
                    kind: s.kind,
                    start: s.start,
                    length: s.length,
                    energy: s.energy,
                    backdrop: s.backdrop,
                    chain: s.chain.clone(),
                    looks: s
                        .looks
                        .iter()
                        .map(|(track, look)| (self.tracks[*track].name.clone(), look.clone()))
                        .collect(),
                })
                .collect(),
            events: self.query(Rational::ZERO, Rational::int(self.length())),
        }
    }
}
