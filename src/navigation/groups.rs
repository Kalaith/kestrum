//! A crowded vicinity shows its leading settlement alone until zoom separates it.

use super::*;
use crate::data::economy::Habitation;
use macroquad::prelude::vec2;
use std::cmp::Reverse;

#[derive(Debug, Clone, PartialEq)]
pub struct MapGroup {
    pub selections: Vec<MapSelection>,
    /// The seat of power here, or else the largest settlement.
    pub lead: MapSelection,
    /// Where the lead stands; `focus` is the middle of the whole vicinity.
    pub center: Vec2,
    pub focus: [f32; 2],
    pub zoom: f32,
}

impl MapGroup {
    pub fn bounds(&self) -> Rect {
        Rect::new(
            self.center.x - 24.0,
            self.center.y - 24.0,
            MAP_TAP_SIZE,
            MAP_TAP_SIZE,
        )
    }
}

impl MapNavigation {
    /// Known seats of power, which lead their vicinity whatever their size.
    pub fn set_capitals(&mut self, capitals: impl IntoIterator<Item = SiteId>) {
        self.capitals = capitals.into_iter().collect();
    }

    pub(super) fn rank(
        &self,
        world: &CampaignWorld,
        selection: MapSelection,
    ) -> (bool, Habitation) {
        world
            .sites
            .iter()
            .filter(|site| match selection {
                MapSelection::Site(id) => site.id == id,
                MapSelection::Marker(id) => site.marker == id,
            })
            .map(|site| (self.capitals.contains(&site.id), site.habitation))
            .max()
            .unwrap_or((false, Habitation::Unsettled))
    }

    /// Places left to a closer view. Leads, capitals and the selection always show.
    pub fn folded(&self, world: &CampaignWorld, view: &MapView) -> BTreeSet<MapSelection> {
        self.place_groups(world, view)
            .into_iter()
            .flat_map(|group| {
                let lead = group.lead;
                group
                    .selections
                    .into_iter()
                    .filter(move |selection| *selection != lead)
            })
            .filter(|selection| {
                self.selection != Some(*selection) && !self.rank(world, *selection).0
            })
            .collect()
    }

    pub fn place_groups(&self, world: &CampaignWorld, view: &MapView) -> Vec<MapGroup> {
        if view.camera.zoom() >= view.zoom_limits().1 {
            return Vec::new();
        }
        let mut clusters: Vec<Vec<MapTarget>> = Vec::new();
        for target in self.targets(world, view) {
            let joined: Vec<_> = clusters
                .iter()
                .enumerate()
                .filter_map(|(index, cluster)| {
                    cluster
                        .iter()
                        .any(|other| other.center.distance(target.center) < MAP_TAP_SIZE)
                        .then_some(index)
                })
                .collect();
            let mut combined = vec![target];
            for index in joined.into_iter().rev() {
                combined.append(&mut clusters.remove(index));
            }
            combined.sort_by_key(|target| target.selection);
            clusters.push(combined);
        }
        clusters
            .into_iter()
            .filter(|cluster| cluster.len() > 1)
            .map(|cluster| {
                let lead = *cluster
                    .iter()
                    .max_by_key(|target| {
                        (
                            self.rank(world, target.selection),
                            Reverse(target.selection),
                        )
                    })
                    .expect("crowded clusters are nonempty");
                let middle =
                    cluster.iter().map(|target| target.center).sum::<Vec2>() / cluster.len() as f32;
                let mut separation = MAP_TAP_SIZE;
                for (index, target) in cluster.iter().enumerate() {
                    for other in cluster.iter().skip(index + 1) {
                        separation = separation.min(target.center.distance(other.center));
                    }
                }
                let zoom = (view.camera.zoom() * 64.0 / separation.max(1.0))
                    .max(view.working_zoom())
                    .min(view.zoom_limits().1);
                MapGroup {
                    selections: cluster.into_iter().map(|target| target.selection).collect(),
                    lead: lead.selection,
                    center: lead.center,
                    focus: (view
                        .camera
                        .screen_to_world(view.bounds(), middle)
                        .unwrap_or(vec2(WIDTH * 0.5, HEIGHT * 0.5))
                        / view.extent())
                    .to_array(),
                    zoom,
                }
            })
            .collect()
    }

    pub fn pick_group_release(
        &self,
        world: &CampaignWorld,
        view: &MapView,
        origin: Vec2,
        release: Vec2,
    ) -> Option<MapGroup> {
        if !origin.is_finite() || !release.is_finite() || origin.distance(release) > DRAG_THRESHOLD
        {
            return None;
        }
        self.place_groups(world, view)
            .into_iter()
            .filter(|group| group.bounds().contains(origin) && group.bounds().contains(release))
            .min_by(|a, b| {
                a.center
                    .distance_squared(release)
                    .total_cmp(&b.center.distance_squared(release))
            })
    }
}
