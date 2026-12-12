//! Bounded atlas navigation and stable selection in shared logical pixels.

mod armies;
pub use armies::{ArmyGrouping, ArmyTarget};
mod view;
pub use view::{MapScaleBand, MapView};
mod groups;
pub use groups::MapGroup;
mod exploration;
pub use exploration::MapExploration;
mod labels;
pub use labels::{place_map_labels, MapLabelCandidate, PlacedMapLabel};
mod roads;
pub use roads::road_line;

use crate::{
    data::world::{MarkerId, MarkerLocation, SiteId},
    state::world::CampaignWorld,
};
use macroquad::prelude::{Rect, Vec2};

use macroquad_toolkit::input::gestures::DRAG_THRESHOLD;
use std::collections::{BTreeMap, BTreeSet};

pub const WIDTH: f32 = 1920.0;
pub const HEIGHT: f32 = 1080.0;
pub const MAP_RECT: Rect = Rect::new(0.0, 0.0, WIDTH, HEIGHT);

pub const MAP_TAP_SIZE: f32 = 48.0;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MapScope {
    #[default]
    World,
    Region(MarkerId),
}

/// A world marker is always a marker, including one that contains physical sites.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MapSelection {
    Marker(MarkerId),
    Site(SiteId),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapTarget {
    pub selection: MapSelection,
    /// Logical screen position after the camera transform, also used for drawing.
    pub center: Vec2,
}

impl MapTarget {
    /// Zoom changes geography spacing, while tap targets retain their usable size.
    pub fn bounds(&self) -> Rect {
        Rect::new(
            self.center.x - MAP_TAP_SIZE * 0.5,
            self.center.y - MAP_TAP_SIZE * 0.5,
            MAP_TAP_SIZE,
            MAP_TAP_SIZE,
        )
    }

    /// Room above a capital for the standard it flies.
    pub fn standard_bounds(&self) -> Rect {
        Rect::new(self.center.x - 18.0, self.center.y - 78.0, 36.0, 60.0)
    }
}

/// Transient presentation state: scope changes never move a campaign entity.
#[derive(Debug, Clone, Default)]
pub struct MapNavigation {
    scope: MapScope,
    selection: Option<MapSelection>,
    world_view: MapView,
    region_views: BTreeMap<MarkerId, MapView>,
    capitals: BTreeSet<SiteId>,
}

impl MapNavigation {
    pub fn configured(settings: &crate::data::MapCameraSettings) -> Self {
        Self {
            world_view: MapView::configured(settings, MapScope::World),
            ..Self::default()
        }
    }

    /// Overview is explicit and restores the working camera independently per scope.
    pub fn toggle_overview(&mut self, world: &CampaignWorld, view: &mut MapView) {
        view.toggle_overview(&self.overview_positions(world));
    }

    pub fn resize(&self, view: &mut MapView, bounds: Rect, world: Option<&CampaignWorld>) {
        if view.bounds() != bounds {
            view.resize(bounds);
            if let Some(world) = world.filter(|_| view.overview_active()) {
                view.frame_positions(&self.overview_positions(world));
            }
        }
    }

    fn overview_positions(&self, world: &CampaignWorld) -> Vec<[f32; 2]> {
        match self.scope {
            MapScope::World => world.markers.iter().map(|marker| marker.position).collect(),
            MapScope::Region(region) => world
                .region_sites(region)
                .into_iter()
                .filter_map(|site| world.region_site_position(region, site))
                .collect(),
        }
    }

    pub fn scope(&self) -> MapScope {
        self.scope
    }

    pub fn selection(&self) -> Option<MapSelection> {
        self.selection
    }

    pub fn clear_selection(&mut self) {
        self.selection = None;
    }

    pub fn reset(&mut self, view: &mut MapView) {
        let bounds = view.bounds();
        let capitals = std::mem::take(&mut self.capitals);
        *self = Self::configured(&view.settings);
        self.capitals = capitals;
        *view = self.world_view;
        view.resize(bounds);
    }

    /// Invalid or off-scope identities leave the current selection intact.
    pub fn select(&mut self, world: &CampaignWorld, selection: MapSelection) -> Result<(), String> {
        let valid = match (self.scope, selection) {
            (MapScope::World, MapSelection::Marker(id)) => {
                world.markers.iter().any(|marker| marker.id == id)
            }
            (MapScope::Region(region), MapSelection::Site(id)) => {
                world.region_site_position(region, id).is_some()
            }
            _ => false,
        };
        if !valid {
            return Err("That location is not available on the current map.".into());
        }
        self.selection = Some(selection);
        Ok(())
    }

    pub fn enter_region(
        &mut self,
        world: &CampaignWorld,
        id: MarkerId,
        view: &mut MapView,
    ) -> Result<(), String> {
        if self.scope != MapScope::World {
            return Err("Return to the Country Map before entering another region.".into());
        }
        let Some(marker) = world.marker(id) else {
            return Err("This location has no available region.".into());
        };
        if !world.is_region_available(id) {
            return Err("This location has no available region.".into());
        }
        self.world_view = *view;
        let bounds = view.bounds();
        *view = self.region_views.get(&id).copied().unwrap_or_else(|| {
            let mut initial = MapView::configured(&self.world_view.settings, MapScope::Region(id));
            initial.resize(bounds);
            // Authored regions keep their local atlas coordinates. A city uses
            // the center of its stable, normalized neighborhood view.
            let focus = match &marker.location {
                MarkerLocation::Region {
                    sites, entrances, ..
                } => entrances
                    .iter()
                    .map(|entry| entry.site)
                    .chain(sites.iter().copied())
                    .find_map(|site| world.site(site).map(|site| site.position)),
                MarkerLocation::Site { site } => world.region_site_position(id, *site),
            };
            if let Some(position) = focus {
                initial.focus(position, initial.working_zoom());
            }
            initial
        });
        self.scope = MapScope::Region(id);
        self.resize(view, bounds, Some(world));
        self.selection = None;
        Ok(())
    }

    /// Restore the exact world camera and identify the region just left.
    pub fn show_world(&mut self, view: &mut MapView) {
        if let MapScope::Region(id) = self.scope {
            let bounds = view.bounds();
            self.region_views.insert(id, *view);
            *view = self.world_view;
            view.resize(bounds);
            self.scope = MapScope::World;
            self.selection = Some(MapSelection::Marker(id));
        }
    }

    /// Draw these centers and use `pick` with pointer coordinates converted by
    /// the toolkit viewport. World and region positions never share a scope.
    pub fn targets(&self, world: &CampaignWorld, view: &MapView) -> Vec<MapTarget> {
        let mut targets: Vec<_> = match self.scope {
            MapScope::World => world
                .markers
                .iter()
                .map(|marker| MapTarget {
                    selection: MapSelection::Marker(marker.id),
                    center: view.project_normalized(marker.position),
                })
                .collect(),
            MapScope::Region(region) => world
                .region_sites(region)
                .into_iter()
                .filter_map(|id| {
                    let position = world.region_site_position(region, id)?;
                    Some(MapTarget {
                        selection: MapSelection::Site(id),
                        center: view.project_normalized(position),
                    })
                })
                .collect(),
        };
        targets.retain(|target| target.center.is_finite() && view.bounds().contains(target.center));
        targets.sort_by_key(|target| target.selection);
        targets
    }

    /// Overlapping 48-pixel targets choose the nearest center, then stable ID.
    /// UI occlusion and suppression of drag/pinch releases belong to the caller.
    pub fn pick(
        &self,
        world: &CampaignWorld,
        view: &MapView,
        logical_point: Vec2,
    ) -> Option<MapSelection> {
        if !logical_point.is_finite() || !view.bounds().contains(logical_point) {
            return None;
        }
        let grouped = self.place_groups(world, view);
        self.targets(world, view)
            .into_iter()
            .filter(|target| {
                !grouped
                    .iter()
                    .any(|group| group.selections.contains(&target.selection))
            })
            .filter(|target| target.bounds().contains(logical_point))
            .min_by(|a, b| {
                a.center
                    .distance_squared(logical_point)
                    .total_cmp(&b.center.distance_squared(logical_point))
                    .then_with(|| a.selection.cmp(&b.selection))
            })
            .map(|target| target.selection)
    }

    /// Check the whole contact, including movement first reported on release.
    /// The caller still suppresses gestures claimed by a pan or pinch earlier.
    pub fn pick_release(
        &self,
        world: &CampaignWorld,
        view: &MapView,
        origin: Vec2,
        release: Vec2,
    ) -> Option<MapSelection> {
        if !origin.is_finite() || !release.is_finite() || origin.distance(release) > DRAG_THRESHOLD
        {
            return None;
        }
        let pressed = self.pick(world, view, origin)?;
        let released = self.pick(world, view, release)?;
        (pressed == released).then_some(released)
    }
}
