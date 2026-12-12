//! Terrain discovery and non-interactive road hints on the irregular atlas.

use super::{road_line, MapScope, MapView};
use crate::state::world::CampaignWorld;
use macroquad::prelude::Vec2;

/// Presentation geometry only: hidden sites never become selection or move targets.
#[derive(Debug, Clone, PartialEq)]
pub struct MapExploration {
    revealed: Vec<Vec2>,
    hidden: Vec<Vec2>,
    softness: f32,
    pub connection_hints: Vec<Vec<Vec2>>,
}

impl MapExploration {
    pub fn new(
        world: &CampaignWorld,
        visible: &CampaignWorld,
        scope: MapScope,
        view: &MapView,
    ) -> Self {
        let mut exploration = Self {
            revealed: Vec::new(),
            hidden: Vec::new(),
            softness: 56.0 * view.extent().x / 1280.0,
            connection_hints: Vec::new(),
        };
        let positions: Vec<_> = match scope {
            MapScope::World => world
                .markers
                .iter()
                .map(|marker| (marker.position, visible.marker(marker.id).is_some()))
                .collect(),
            MapScope::Region(region) => world
                .region_sites(region)
                .into_iter()
                .filter_map(|site| {
                    let position = world.region_site_position(region, site)?;
                    Some((position, visible.site(site).is_some()))
                })
                .collect(),
        };
        for (position, revealed) in positions {
            let points = if revealed {
                &mut exploration.revealed
            } else {
                &mut exploration.hidden
            };
            points.push(view.normalized_world(position));
        }
        exploration.connection_hints = connection_hints(world, visible, scope, view);
        exploration
    }

    /// Each location reveals its surrounding terrain up to the unknown frontier,
    /// including empty land toward map edges. Distances use atlas pixels so pan,
    /// zoom and viewport size cannot change what has been discovered.
    pub fn opacity(&self, point: Vec2) -> f32 {
        if self.revealed.is_empty() {
            return 1.0;
        }
        if self.hidden.is_empty() {
            return 0.0;
        }
        let nearest = |centers: &[Vec2]| {
            centers
                .iter()
                .map(|center| center.distance_squared(point))
                .fold(f32::INFINITY, f32::min)
                .sqrt()
        };
        let blend = ((nearest(&self.revealed) - nearest(&self.hidden)) / self.softness + 0.5)
            .clamp(0.0, 1.0);
        blend * blend * (3.0 - 2.0 * blend)
    }
}

fn connection_hints(
    world: &CampaignWorld,
    visible: &CampaignWorld,
    scope: MapScope,
    view: &MapView,
) -> Vec<Vec<Vec2>> {
    world
        .routes
        .iter()
        .filter(|route| !visible.routes.iter().any(|known| known.id == route.id))
        .filter(|route| match (scope, route.major_connection) {
            (MapScope::World, Some([from, to])) => {
                visible.marker(from).is_some() || visible.marker(to).is_some()
            }
            (MapScope::World, None) => false,
            (MapScope::Region(_), _) => {
                visible.site(route.from).is_some() || visible.site(route.to).is_some()
            }
        })
        .filter_map(|route| road_line(world, route, scope))
        .map(|line| {
            line.into_iter()
                .map(|at| view.normalized_world(at))
                .collect()
        })
        .collect()
}
