//! Terrain discovery and non-interactive road hints on the irregular atlas.

use super::{MapScope, MapView};
use crate::state::world::CampaignWorld;
use macroquad::prelude::Vec2;
use std::collections::BTreeSet;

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
    let mut hints = Vec::new();
    let local_sites: BTreeSet<_> = match scope {
        MapScope::World => BTreeSet::new(),
        MapScope::Region(region) => world.region_sites(region).into_iter().collect(),
    };
    for route in &world.routes {
        if visible.routes.iter().any(|known| known.id == route.id) {
            continue;
        }
        let endpoints = match scope {
            MapScope::World => route.major_connection.and_then(|[from, to]| {
                world
                    .marker(from)
                    .zip(world.marker(to))
                    .filter(|_| visible.marker(from).is_some() || visible.marker(to).is_some())
                    .map(|(a, b)| (a.position, b.position))
            }),
            MapScope::Region(region) => {
                if world.layout_revision >= 5 {
                    let from_inside = world.region_site_position(region, route.from).is_some();
                    let to_inside = world.region_site_position(region, route.to).is_some();
                    if !from_inside && !to_inside {
                        continue;
                    }
                    world
                        .site(route.from)
                        .and_then(|site| world.region_position(region, site.position))
                        .zip(
                            world
                                .site(route.to)
                                .and_then(|site| world.region_position(region, site.position)),
                        )
                        .filter(|_| {
                            visible.site(route.from).is_some() || visible.site(route.to).is_some()
                        })
                } else if local_sites.contains(&route.from) && local_sites.contains(&route.to) {
                    world
                        .region_site_position(region, route.from)
                        .zip(world.region_site_position(region, route.to))
                        .filter(|_| {
                            visible.site(route.from).is_some() || visible.site(route.to).is_some()
                        })
                } else {
                    None
                }
            }
        };
        let Some((from, to)) = endpoints else {
            continue;
        };
        let geometry = world.atlas_paths.get(&route.id);
        let waypoints = match scope {
            MapScope::World => geometry
                .into_iter()
                .flat_map(|path| path.waypoints.iter().copied())
                .collect::<Vec<_>>(),
            MapScope::Region(region) if world.layout_revision >= 5 => geometry
                .into_iter()
                .flat_map(|path| path.waypoints.iter().copied())
                .filter_map(|point| world.region_position(region, point))
                .collect(),
            MapScope::Region(_) => Vec::new(),
        };
        hints.push(
            std::iter::once(from)
                .chain(waypoints)
                .chain(std::iter::once(to))
                .map(|point| view.normalized_world(point))
                .collect(),
        );
    }
    hints
}
