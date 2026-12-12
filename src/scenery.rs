//! Generated pictures of things that stand on the land: settlements, trees, rocks
//! and heraldry. Nothing here draws; it turns small solid models into images.
//!
//! The caller decides what may be shown. Keys must come from the filtered
//! campaign view, because a picture reveals size, damage and works.

mod heraldry;
mod model;
mod nature;
mod places;
mod render;

pub use heraldry::{crest, Crest};
pub use render::{Bake, Picture};

use crate::data::economy::Habitation;

/// The country map shows a few bold buildings; a region shows the real streets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Scale {
    Country,
    Local,
}

/// Everything about a place that changes its picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Place {
    pub scale: Scale,
    pub stage: Habitation,
    pub variant: u8,
    pub fort: bool,
    pub ruined: bool,
    pub damaged: bool,
    pub besieged: bool,
    pub building: bool,
    pub wood: bool,
    pub stone: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Prop {
    Broadleaf(u8),
    Conifer(u8),
    Boulder(u8),
    /// Ploughed plots beside a place, drawn beneath its roads.
    Fields {
        variant: u8,
        plots: u8,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Subject {
    Place(Place),
    Prop(Prop),
}

impl Subject {
    /// Start drawing this subject at `density` picture pixels per map pixel.
    pub fn bake(self, density: f32) -> Bake {
        let model = match self {
            Self::Place(place) => places::build(place),
            Self::Prop(prop) => nature::build(prop),
        };
        Bake::new(model, density)
    }
}
