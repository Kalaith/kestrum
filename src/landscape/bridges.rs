//! Bridges follow the finished land: wherever a road meets a river, one spans it.

use super::{pause, shape, Landscape, Road, ASPECT};
use macroquad::prelude::Vec2;

/// Water wider than this along a road is not a crossing but a drowned road.
const LONGEST: f32 = 0.022;
const STEP: f32 = 0.0005;
/// Slivers of ground between two channels carry no separate bridge.
const ISLET: f32 = 0.0020;

/// One span, bank to bank, in normalized map coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bridge {
    pub ends: [[f32; 2]; 2],
}

impl Bridge {
    /// Whether a point in map units lies on the span.
    pub(super) fn carries(&self, at: Vec2) -> bool {
        let [from, to] = self.ends.map(super::to_map);
        shape::segment_distance(at, from, to) < STEP * 4.0
    }
}

pub(super) async fn span(land: &Landscape, roads: &[Road]) -> Vec<Vec<Bridge>> {
    let mut spans = Vec::with_capacity(roads.len());
    for road in roads {
        spans.push(
            wet_stretches(land, road)
                .into_iter()
                .filter(|[from, to]| from.distance(*to) <= LONGEST)
                .map(|ends| Bridge {
                    ends: ends.map(|at| [at.x, at.y / ASPECT]),
                })
                .collect(),
        );
        pause().await;
    }
    spans
}

/// First and last wet point of each stretch of road through water.
fn wet_stretches(land: &Landscape, road: &Road) -> Vec<[Vec2; 2]> {
    let mut stretches: Vec<[Vec2; 2]> = Vec::new();
    for at in shape::resample(&road.points, STEP) {
        if land.ground(at).is_land() {
            continue;
        }
        match stretches.last_mut() {
            Some([_, end]) if end.distance(at) < ISLET => *end = at,
            _ => stretches.push([at, at]),
        }
    }
    stretches
}
