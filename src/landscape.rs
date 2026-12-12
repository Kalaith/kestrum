//! Generated country landforms. The authored graph decides where land, roads and
//! crossings must be; noise only fills what the graph leaves open.
//!
//! Everything here reads static layout content, never campaign state, so drawing
//! it cannot reveal ownership, development or discoveries.

mod bridges;
mod field;
mod growth;
mod paint;
mod plan;
mod rivers;
mod roads;
mod shape;

use crate::data::world::{Geography, RouteId, SiteTag, TerrainFeature, TerrainFeatureKind};
use field::{smoothstep, Field, Stencil};
use macroquad::prelude::{Rect, Vec2};
use macroquad_toolkit::noise::seeded_fractal;
use plan::{pause, to_map, Node, Road};
use serde::Deserialize;

pub use bridges::Bridge;
pub use growth::Growth;
pub use paint::GroundPainter;
pub use plan::{LandBuilder, LandPlan};
pub use roads::winding;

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
    dryness: Field,
    nodes: Vec<Vec2>,
    roads: Vec<Road>,
    /// What carries each road over water, in the order of `roads`.
    bridges: Vec<Vec<Bridge>>,
    rivers: usize,
    rivers_uphill: usize,
}

/// Contradictions between the generated land and the authored graph.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LandscapeAudit {
    pub places: usize,
    pub places_in_water: usize,
    pub road_samples: usize,
    /// Water too broad along the road for a bridge to span.
    pub road_samples_in_water: usize,
    pub bridges: usize,
    /// Places the layout says a road crosses a river, and those left dry.
    pub crossings: usize,
    pub crossings_without_water: usize,
    pub rivers: usize,
    /// Rivers whose bed climbs on the way to the sea.
    pub rivers_uphill: usize,
}

impl LandscapeAudit {
    /// Places must be dry and roads dry or bridged. An authored crossing may lack
    /// water where the layout crowds it, which is reported, not fatal.
    pub fn is_sound(&self) -> bool {
        self.places_in_water == 0 && self.road_samples_in_water == 0
    }
}

impl Landscape {
    /// Every long pass pauses between short steps; see [`LandBuilder`].
    async fn shape(rules: LandscapeRules, plan: LandPlan) -> Self {
        const REACH: f32 = 0.09;
        let LandPlan {
            nodes,
            roads,
            features,
        } = plan;
        let features = features.as_slice();
        let seed = rules.seed;
        let place = Field::distance(nodes.iter().map(|node| vec![node.at]), REACH).await;
        let road = road_distance(&roads, REACH).await;
        let used = |at| place.near(at).min(road.near(at));

        let mut shore = shape::shoreline(seed, &rules.coast).await;
        for feature in of_kind(features, TerrainFeatureKind::Coast) {
            let points = polyline(feature);
            let anchor = nodes
                .iter()
                .map(|node| node.at)
                .min_by(|a, b| {
                    shape::distance(*a, &points).total_cmp(&shape::distance(*b, &points))
                })
                .unwrap_or_default();
            shape::cut_coast(&mut shore, seed, &points, feature.width, anchor).await;
        }
        // Authored places always stand on ground, including those the broad
        // outline would leave offshore: they become headlands and causeways.
        shore
            .apply(|at, value| {
                let ragged = 0.021 + 0.009 * seeded_fractal(seed ^ 71, at.x * 45.0, at.y * 45.0, 3);
                // A level top keeps the causeway from drawing a ridge along its road.
                value.max((ragged.max(0.011) - used(at)).min(0.010))
            })
            .await;

        let mut cover = Cover::new(seed, features).await;
        for (index, node) in nodes.iter().enumerate() {
            cover.surround(seed ^ (index as u32 * 97 + 13), node).await;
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
        })
        .await;
        forest
            .apply(|at, value| {
                let wild = smoothstep(0.016, 0.06, used(at));
                let grove = seeded_fractal(seed ^ 23, at.x * 15.0, at.y * 15.0, 4);
                let wood = wild * smoothstep(0.02, 0.16, grove + 0.04);
                let clearing = smoothstep(0.0035, 0.010, place.near(at))
                    * smoothstep(0.0004, 0.0026, road.near(at));
                value.max(wood) * clearing * (1.0 - smoothstep(0.45, 0.75, mountain.near(at)))
            })
            .await;
        farmland
            .apply(|at, value| value * (1.0 - smoothstep(0.2, 0.5, mountain.near(at))))
            .await;
        let mut height = Field::build(|at| {
            let shore = shore.near(at);
            if shore <= 0.0 {
                return (shore * 9.0).max(-1.0);
            }
            let inland = smoothstep(0.0, 0.07, shore);
            let roll = 0.5 + 0.5 * seeded_fractal(seed ^ 41, at.x * 13.0, at.y * 13.0, 4);
            0.03 + inland * (0.06 + 0.13 * roll) + mountain.near(at) * 0.55
        })
        .await;
        let dryness =
            Field::build(|at| seeded_fractal(seed ^ 811, at.x * 9.0, at.y * 9.0, 3)).await;

        let traced = rivers::trace(seed, &height, &shore, &road, &place, &roads, features).await;
        let fresh = {
            let firm = Field::distance(nodes.iter().map(|node| vec![node.at]), 0.008).await;
            rivers::water_distance(&traced, &firm).await
        };
        rivers::carve(&mut height, &traced).await;
        height
            .apply(|at, value| {
                if value <= 0.0 {
                    return value;
                }
                value * (0.72 + 0.28 * smoothstep(0.0, 0.018, fresh.near(at)))
            })
            .await;
        forest
            .apply(|at, value| value * smoothstep(0.0005, 0.004, fresh.near(at)))
            .await;
        let mut land = Self {
            seed,
            shore,
            fresh,
            mountain,
            forest,
            marsh,
            farmland,
            dryness,
            nodes: nodes.into_iter().map(|node| node.at).collect(),
            roads,
            rivers: traced.len(),
            rivers_uphill: rivers::uphill(&height, &traced),
            height,
            bridges: Vec::new(),
        };
        land.bridges = bridges::span(&land, &land.roads).await;
        land
    }

    pub fn all_bridges(&self) -> impl Iterator<Item = &Bridge> {
        self.bridges.iter().flatten()
    }

    /// Bridges on one road, from where it starts to where it ends.
    pub fn bridges(&self, route: RouteId) -> &[Bridge] {
        self.roads
            .iter()
            .position(|road| road.route == route)
            .and_then(|index| self.bridges.get(index))
            .map_or(&[], Vec::as_slice)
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

    /// Without the fine shoreline fray, for tints that cover many points at once.
    pub fn is_broadly_land(&self, normalized: [f32; 2]) -> bool {
        let stencil = Stencil::new(to_map(normalized));
        self.shore.sample(&stencil) > 0.0 && self.fresh.sample(&stencil) > 0.0
    }

    pub fn audit(&self) -> LandscapeAudit {
        let mut audit = LandscapeAudit {
            places: self.nodes.len(),
            places_in_water: self
                .nodes
                .iter()
                .filter(|at| !self.ground(**at).is_land())
                .count(),
            rivers: self.rivers,
            rivers_uphill: self.rivers_uphill,
            ..Default::default()
        };
        for (road, bridges) in self.roads.iter().zip(&self.bridges) {
            audit.bridges += bridges.len();
            for at in shape::resample(&road.points, 0.001) {
                audit.road_samples += 1;
                let bridged = bridges.iter().any(|bridge| bridge.carries(at));
                if !bridged && !self.ground(at).is_land() {
                    audit.road_samples_in_water += 1;
                }
            }
            for crossing in &road.crossings {
                audit.crossings += 1;
                let met = |bridge: &Bridge| {
                    bridge
                        .ends
                        .iter()
                        .any(|end| to_map(*end).distance(*crossing) < 0.012)
                };
                if !bridges.iter().any(met) {
                    audit.crossings_without_water += 1;
                }
            }
        }
        audit
    }
}

/// Exact near each road, where clearings and fords need it; a simplified line
/// serves farther out, because wide stamps are costly.
async fn road_distance(roads: &[Road], reach: f32) -> Field {
    const NEAR: f32 = 0.013;
    let mut field = Field::distance(
        roads
            .iter()
            .map(|road| shape::simplify(&road.points, 0.0007)),
        reach,
    )
    .await;
    field
        .apply(|_, value| if value < NEAR { NEAR } else { value })
        .await;
    for road in roads {
        field
            .stamp(&road.points, NEAR, |_, distance, value| value.min(distance))
            .await;
    }
    field
}

/// What grows or rises where the layout says so, before wilderness is added.
struct Cover {
    forest: Field,
    marsh: Field,
    farmland: Field,
    ridge: Field,
}

/// Ragged edges reach past the nominal radius; stopping there would cut a circle.
const FRINGE: f32 = 1.7;

impl Cover {
    async fn new(seed: u32, features: &[TerrainFeature]) -> Self {
        Self {
            forest: authored(seed, features, TerrainFeatureKind::Forest).await,
            marsh: authored(seed, features, TerrainFeatureKind::Marsh).await,
            farmland: authored(seed, features, TerrainFeatureKind::Fields).await,
            ridge: authored(seed, features, TerrainFeatureKind::Ridge).await,
        }
    }

    async fn surround(&mut self, seed: u32, node: &Node) {
        match node.geography {
            Some(Geography::Forest) => around(&mut self.forest, seed, node, 0.032, 1.0).await,
            Some(Geography::Marsh) => around(&mut self.marsh, seed, node, 0.024, 0.9).await,
            Some(Geography::Hill) => around(&mut self.ridge, seed, node, 0.030, 0.55).await,
            Some(Geography::Pass) => around(&mut self.ridge, seed, node, 0.034, 0.75).await,
            Some(Geography::Plains | Geography::Valley) => {
                around(&mut self.farmland, seed, node, 0.022, 0.85).await
            }
            _ => {}
        }
        if node.tags.contains(&SiteTag::WoodSource) {
            around(&mut self.forest, seed, node, 0.028, 1.0).await;
        }
        if node.tags.contains(&SiteTag::StoneSource) {
            around(&mut self.ridge, seed, node, 0.024, 0.6).await;
        }
    }
}

async fn authored(seed: u32, features: &[TerrainFeature], kind: TerrainFeatureKind) -> Field {
    let mut field = Field::filled(0.0);
    for feature in of_kind(features, kind) {
        let radius = (feature.width * 0.85).max(0.010);
        field
            .stamp(
                &polyline(feature),
                radius * FRINGE,
                |at, distance, value| {
                    let ragged =
                        seeded_fractal(seed ^ 131, at.x * 38.0, at.y * 38.0, 4) * radius * 0.6;
                    value.max(1.0 - smoothstep(radius * 0.35, radius * 0.9, distance + ragged))
                },
            )
            .await;
    }
    field
}

async fn around(field: &mut Field, seed: u32, node: &Node, radius: f32, strength: f32) {
    field
        .stamp(&[node.at], radius * FRINGE, |at, distance, value| {
            let ragged = 1.0 + 0.5 * seeded_fractal(seed, at.x * 60.0, at.y * 60.0, 2);
            value.max(strength * (1.0 - smoothstep(0.25, 1.0, distance * ragged / radius)))
        })
        .await;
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

fn polyline(feature: &TerrainFeature) -> Vec<Vec2> {
    feature.points.iter().copied().map(to_map).collect()
}

fn of_kind(
    features: &[TerrainFeature],
    kind: TerrainFeatureKind,
) -> impl Iterator<Item = &TerrainFeature> {
    features.iter().filter(move |feature| feature.kind == kind)
}
