//! Trees and rocks standing in a close view, from the same cover that colours it.

use super::{smoothstep, Landscape, ASPECT};
use crate::scenery::Prop;
use macroquad::prelude::{vec2, Rect, Vec2};
use macroquad_toolkit::noise::{seeded_cell, seeded_gradient};

const SPACING: f32 = 0.00092;
const VARIANTS: u32 = 6;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Growth {
    /// Normalized country position of its foot.
    pub at: [f32; 2],
    pub prop: Prop,
    /// Relative to the usual size of its kind.
    pub size: f32,
}

impl Landscape {
    /// Everything growing in a window given in map units, north first.
    pub fn growth(&self, window: Rect) -> Vec<Growth> {
        let columns = (window.x / SPACING) as i32..=(window.right() / SPACING) as i32;
        let rows = (window.y / SPACING) as i32..=(window.bottom() / SPACING) as i32;
        let mut found: Vec<Growth> = rows
            .flat_map(|row| columns.clone().map(move |column| (column, row)))
            .filter_map(|(column, row)| self.sprout(column, row))
            .collect();
        found.sort_by(|a, b| a.at[1].total_cmp(&b.at[1]));
        found
    }

    fn sprout(&self, column: i32, row: i32) -> Option<Growth> {
        let hash = seeded_cell(self.seed ^ 1201, column, row);
        let unit = |shift: u32| ((hash >> shift) & 255) as f32 / 255.0;
        let offset = vec2(0.1 + 0.8 * unit(8), 0.1 + 0.8 * unit(16));
        let at = (vec2(column as f32, row as f32) + offset) * SPACING;
        let forest = self.forest.near(at);
        let mountain = self.mountain.near(at);
        let wooded = 0.10 + unit(0) * 0.55 < forest;
        let rocky = !wooded && unit(24) < 0.10 * smoothstep(0.12, 0.40, mountain);
        // A few lone trees keep open country from looking mown.
        let lone = !wooded && !rocky && unit(24) > 0.988 && self.road_clear(at);
        if !(wooded || rocky || lone) || !self.ground(at).is_land() {
            return None;
        }
        let kind = hash.rotate_left(11) % VARIANTS;
        let cold = seeded_gradient(self.seed ^ 1213, at.x * 55.0, at.y * 55.0)
            + mountain * 1.6
            + (0.16 - at.y) * 2.0;
        let prop = if rocky {
            Prop::Boulder(kind as u8)
        } else if cold + (unit(4) - 0.5) * 0.5 > 0.12 {
            Prop::Conifer(kind as u8)
        } else {
            Prop::Broadleaf(kind as u8)
        };
        Some(Growth {
            at: [at.x, at.y / ASPECT],
            prop,
            size: 0.78 + 0.44 * unit(20),
        })
    }

    fn road_clear(&self, at: Vec2) -> bool {
        self.roads
            .iter()
            .all(|road| super::shape::distance(at, &road.points) > 0.0012)
            && self.nodes.iter().all(|node| node.distance(at) > 0.006)
    }
}
