//! Generated country landforms. The authored graph decides where land, roads and
//! crossings must be; noise only fills what the graph leaves open.
//!
//! Everything here reads static layout content, never campaign state, so drawing
//! it cannot reveal ownership, development or discoveries.

mod field;
mod paint;
mod rivers;
mod shape;

use crate::data::world::{
    AtlasPath, Geography, MajorMarker, MarkerLocation, Route, RouteId, Site, SiteTag,
    TerrainFeature, TerrainFeatureKind, WorldLayout,
};
use field::{smoothstep, Field, Stencil};
use macroquad::prelude::{vec2, Rect, Vec2};
use macroquad_toolkit::noise::seeded_fractal;
use serde::Deserialize;
use std::collections::BTreeMap;

pub use paint::GroundPainter;

/// Map units keep distances isotropic: x spans 0..1 and y spans 0..ASPECT.
pub const ASPECT: f32 = 9.0 / 16.0;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LandscapeRules {
    pub seed: u32,
    /// Broad coastline in normalized map coordinates; noise roughens it.
    pub coast: Vec<Vec<[f32; 2]>>,
}

impl LandscapeRules {
    pub fn load() -> Result<Self, String> {
        let rules: Self = macroquad_toolkit::include_json!("../assets/data/landscape.json")?;
        if rules.coast.is_empty()
            || rules.coast.iter().any(|polygon| {
                polygon.len() < 3
                    || polygon
                        .iter()
                        .flatten()
                        .any(|value| !(0.0..=1.0).contains(value))
            })
        {
            return Err("landscape.json: the coast needs normalized polygons".into());
        }
        Ok(rules)
    }
}

/// One road in map units, with the crossings authored on it.
struct Road {
    points: Vec<Vec2>,
    bridges: Vec<Vec2>,
}

struct Node {
    at: Vec2,
    geography: Option<Geography>,
    tags: Vec<SiteTag>,
}

/// Ground facts at one point. Distances are in map units.
#[derive(Debug, Clone, Copy, Default)]
pub struct Ground {
    /// Positive inland, negative out to sea.
    pub shore: f32,
    /// Negative inside a river or lake.
    pub fresh: f32,
    pub height: f32,
    pub mountain: f32,
    pub forest: f32,
    pub marsh: f32,
    pub farmland: f32,
}

impl Ground {
    pub fn is_land(&self) -> bool {
        self.shore > 0.0 && self.fresh > 0.0
    }
}

pub struct Landscape {
    seed: u32,
    shore: Field,
    fresh: Field,
    height: Field,
    mountain: Field,
    forest: Field,
    marsh: Field,
    farmland: Field,
    nodes: Vec<Vec2>,
    roads: Vec<Road>,
}

/// Contradictions between the generated land and the authored graph.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LandscapeAudit {
    pub places: usize,
    pub places_in_water: usize,
    pub road_samples: usize,
    pub road_samples_in_water: usize,
    pub bridges: usize,
    pub bridges_without_water: usize,
}

impl LandscapeAudit {
    /// Places and roads must be dry. A bridge may lack water where the layout
    /// crowds it against a place or another road, which is reported, not fatal.
    pub fn is_sound(&self) -> bool {
        self.places_in_water == 0 && self.road_samples_in_water == 0
    }
}

impl Landscape {
    pub fn from_layout(rules: &LandscapeRules, layout: &WorldLayout) -> Self {
        Self::generate(
            rules,
            &layout.markers,
            &layout.sites,
            &layout.routes,
            &layout.atlas_paths,
            &layout.terrain_features,
        )
    }

    /// Only major markers and their connections share country coordinates in every
    /// supported layout; older regional sites use separate local maps.
    pub fn generate(
        rules: &LandscapeRules,
        markers: &[MajorMarker],
        sites: &[Site],
        routes: &[Route],
        paths: &BTreeMap<RouteId, AtlasPath>,
        features: &[TerrainFeature],
    ) -> Self {
        const REACH: f32 = 0.09;
        let nodes = nodes(markers, sites);
        let roads = roads(markers, routes, paths);
        let seed = rules.seed;
        let place = Field::distance(nodes.iter().map(|node| vec![node.at]), REACH);
        let road = Field::distance(roads.iter().map(|road| road.points.clone()), REACH);
        let used = |at| place.near(at).min(road.near(at));

        let mut shore = shape::shoreline(seed, &rules.coast);
        for feature in of_kind(features, TerrainFeatureKind::Coast) {
            let points = polyline(feature);
            let anchor = nodes
                .iter()
                .map(|node| node.at)
                .min_by(|a, b| {
                    shape::distance(*a, &points).total_cmp(&shape::distance(*b, &points))
                })
                .unwrap_or_default();
            shape::cut_coast(&mut shore, seed, &points, feature.width, anchor);
        }
        // Authored places always stand on ground, including those the broad
        // outline would leave offshore: they become headlands and causeways.
        shore.apply(|at, value| {
            let ragged = 0.021 + 0.009 * seeded_fractal(seed ^ 71, at.x * 45.0, at.y * 45.0, 3);
            // A level top keeps the causeway from drawing a ridge along its road.
            value.max((ragged.max(0.011) - used(at)).min(0.010))
        });

        let mut cover = Cover::new(seed, features);
        for (index, node) in nodes.iter().enumerate() {
            cover.surround(seed ^ (index as u32 * 97 + 13), node);
        }
        let Cover {
            mut forest,
            marsh,
            mut farmland,
            ridge,
        } = cover;

        // Land nobody lives on rises into ranges or closes into forest.
        let mountain = Field::build(|at| {
            let wild = smoothstep(0.028, 0.085, used(at));
            let north = 1.0 - smoothstep(0.0, 0.13, at.y);
            let east = smoothstep(0.86, 1.0, at.x) * 0.35;
            let swell = seeded_fractal(seed ^ 5, at.x * 6.5, at.y * 6.5, 3);
            let broken = seeded_fractal(seed ^ 9, at.x * 24.0, at.y * 24.0, 2) * 0.45;
            let range = smoothstep(0.05, 0.75, swell + broken + north * 0.65 + east);
            let open = smoothstep(0.003, 0.022, used(at));
            ridge.near(at).max(wild * range)
                * (0.22 + 0.78 * open)
                * smoothstep(0.004, 0.03, shore.near(at))
        });
        forest.apply(|at, value| {
            let wild = smoothstep(0.016, 0.06, used(at));
            let grove = seeded_fractal(seed ^ 23, at.x * 15.0, at.y * 15.0, 4);
            let wood = wild * smoothstep(0.02, 0.16, grove + 0.04);
            let clearing = smoothstep(0.0035, 0.010, place.near(at))
                * smoothstep(0.0004, 0.0026, road.near(at));
            value.max(wood) * clearing * (1.0 - smoothstep(0.45, 0.75, mountain.near(at)))
        });
        farmland.apply(|at, value| value * (1.0 - smoothstep(0.2, 0.5, mountain.near(at))));
        let mut height = Field::build(|at| {
            let shore = shore.near(at);
            if shore <= 0.0 {
                return (shore * 9.0).max(-1.0);
            }
            let inland = smoothstep(0.0, 0.07, shore);
            let roll = 0.5 + 0.5 * seeded_fractal(seed ^ 41, at.x * 13.0, at.y * 13.0, 4);
            0.03 + inland * (0.06 + 0.13 * roll) + mountain.near(at) * 0.55
        });

        let traced = rivers::trace(seed, &height, &shore, &road, &roads, features);
        let guarded = rivers::dry_stretches(&roads)
            .into_iter()
            .chain(nodes.iter().map(|node| vec![node.at]));
        let fresh = rivers::water_distance(seed, &traced, &Field::distance(guarded, 0.008), &roads);
        height.apply(|at, value| {
            if value <= 0.0 {
                return value;
            }
            value * (0.72 + 0.28 * smoothstep(0.0, 0.018, fresh.near(at)))
        });
        forest.apply(|at, value| value * smoothstep(0.0005, 0.004, fresh.near(at)));
        Self {
            seed,
            shore,
            fresh,
            height,
            mountain,
            forest,
            marsh,
            farmland,
            nodes: nodes.into_iter().map(|node| node.at).collect(),
            roads,
        }
    }

    /// Ground at a point in map units. The same answer colours pixels and tests land.
    pub fn ground(&self, at: Vec2) -> Ground {
        let fray = seeded_fractal(self.seed ^ 311, at.x * 260.0, at.y * 260.0, 3);
        let stencil = Stencil::new(at);
        Ground {
            shore: self.shore.sample(&stencil) + fray * 0.0022,
            fresh: self.fresh.sample(&stencil) + fray * 0.0004,
            height: self.height.sample(&stencil),
            mountain: self.mountain.sample(&stencil),
            forest: self.forest.sample(&stencil),
            marsh: self.marsh.sample(&stencil),
            farmland: self.farmland.sample(&stencil),
        }
    }

    pub fn is_land(&self, normalized: [f32; 2]) -> bool {
        self.ground(to_map(normalized)).is_land()
    }

    pub fn audit(&self) -> LandscapeAudit {
        let mut audit = LandscapeAudit {
            places: self.nodes.len(),
            places_in_water: self
                .nodes
                .iter()
                .filter(|at| !self.ground(**at).is_land())
                .count(),
            ..Default::default()
        };
        for road in &self.roads {
            for at in shape::resample(&road.points, 0.001) {
                audit.road_samples += 1;
                let crossing = road
                    .bridges
                    .iter()
                    .any(|bridge| bridge.distance(at) < rivers::CROSSING_REACH);
                if !crossing && !self.ground(at).is_land() {
                    audit.road_samples_in_water += 1;
                }
            }
            for bridge in &road.bridges {
                audit.bridges += 1;
                if self.ground(*bridge).fresh > 0.0 {
                    audit.bridges_without_water += 1;
                }
            }
        }
        audit
    }
}

/// What grows or rises where the layout says so, before wilderness is added.
struct Cover {
    forest: Field,
    marsh: Field,
    farmland: Field,
    ridge: Field,
}

impl Cover {
    fn new(seed: u32, features: &[TerrainFeature]) -> Self {
        let authored = |kind| {
            let mut field = Field::filled(0.0);
            for feature in of_kind(features, kind) {
                let radius = (feature.width * 0.85).max(0.010);
                field.stamp(&polyline(feature), radius, |at, distance, value| {
                    let ragged =
                        seeded_fractal(seed ^ 131, at.x * 38.0, at.y * 38.0, 4) * radius * 0.6;
                    value.max(1.0 - smoothstep(radius * 0.35, radius * 0.9, distance + ragged))
                });
            }
            field
        };
        Self {
            forest: authored(TerrainFeatureKind::Forest),
            marsh: authored(TerrainFeatureKind::Marsh),
            farmland: authored(TerrainFeatureKind::Fields),
            ridge: authored(TerrainFeatureKind::Ridge),
        }
    }

    fn surround(&mut self, seed: u32, node: &Node) {
        let around = |field: &mut Field, radius: f32, strength: f32| {
            field.stamp(&[node.at], radius, |at, distance, value| {
                let ragged = 1.0 + 0.5 * seeded_fractal(seed, at.x * 60.0, at.y * 60.0, 2);
                value.max(strength * (1.0 - smoothstep(0.35, 1.0, distance * ragged / radius)))
            });
        };
        match node.geography {
            Some(Geography::Forest) => around(&mut self.forest, 0.032, 1.0),
            Some(Geography::Marsh) => around(&mut self.marsh, 0.024, 0.9),
            Some(Geography::Hill) => around(&mut self.ridge, 0.030, 0.55),
            Some(Geography::Pass) => around(&mut self.ridge, 0.034, 0.75),
            Some(Geography::Plains | Geography::Valley) => around(&mut self.farmland, 0.022, 0.85),
            _ => {}
        }
        if node.tags.contains(&SiteTag::WoodSource) {
            around(&mut self.forest, 0.028, 1.0);
        }
        if node.tags.contains(&SiteTag::StoneSource) {
            around(&mut self.ridge, 0.024, 0.6);
        }
    }
}

/// Convert a normalized rectangle, such as a regional window, to map units.
pub fn map_window(normalized: Rect) -> Rect {
    Rect::new(
        normalized.x,
        normalized.y * ASPECT,
        normalized.w,
        normalized.h * ASPECT,
    )
}

fn to_map([x, y]: [f32; 2]) -> Vec2 {
    vec2(x, y * ASPECT)
}

fn polyline(feature: &TerrainFeature) -> Vec<Vec2> {
    feature.points.iter().copied().map(to_map).collect()
}

fn of_kind(
    features: &[TerrainFeature],
    kind: TerrainFeatureKind,
) -> impl Iterator<Item = &TerrainFeature> {
    features.iter().filter(move |feature| feature.kind == kind)
}

fn nodes(markers: &[MajorMarker], sites: &[Site]) -> Vec<Node> {
    markers
        .iter()
        .map(|marker| {
            let site = match &marker.location {
                MarkerLocation::Site { site } => sites.iter().find(|entry| entry.id == *site),
                MarkerLocation::Region { .. } => None,
            };
            Node {
                at: to_map(marker.position),
                geography: site.map(|site| site.geography),
                tags: site.map(|site| site.tags.clone()).unwrap_or_default(),
            }
        })
        .collect()
}

fn roads(
    markers: &[MajorMarker],
    routes: &[Route],
    paths: &BTreeMap<RouteId, AtlasPath>,
) -> Vec<Road> {
    let position = |id| {
        markers
            .iter()
            .find(|marker| marker.id == id)
            .map(|marker| to_map(marker.position))
    };
    routes
        .iter()
        .filter_map(|route| {
            let [from, to] = route.major_connection?;
            let path = paths.get(&route.id);
            let middle = path.into_iter().flat_map(|path| path.waypoints.iter());
            Some(Road {
                points: std::iter::once(position(from)?)
                    .chain(middle.copied().map(to_map))
                    .chain(std::iter::once(position(to)?))
                    .collect(),
                bridges: path
                    .into_iter()
                    .flat_map(|path| path.bridges.iter().copied().map(to_map))
                    .collect(),
            })
        })
        .collect()
}
