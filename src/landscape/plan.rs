//! The authored facts a landscape is drawn from, and the resumable job that draws it.

use super::{shape, winding, Landscape, LandscapeRules, ASPECT};
use crate::{
    data::world::{
        AtlasPath, Geography, MajorMarker, MarkerLocation, Route, RouteId, Site, SiteTag,
        TerrainFeature, WorldLayout,
    },
    state::world::CampaignWorld,
};
use macroquad::prelude::{vec2, Vec2};
use std::{
    collections::BTreeMap,
    future::Future,
    pin::Pin,
    task::{Context, Poll, Waker},
};

/// One road in map units. Its authored crossings say where a river must run; the
/// bridges themselves are placed once the rivers are known.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Road {
    pub route: RouteId,
    pub points: Vec<Vec2>,
    pub crossings: Vec<Vec2>,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Node {
    pub at: Vec2,
    pub geography: Option<Geography>,
    pub tags: Vec<SiteTag>,
}

/// Static layout facts only. Equal plans always produce the same land, so a new
/// campaign on the current layout reuses the land drawn behind the title.
#[derive(Debug, Clone, PartialEq)]
pub struct LandPlan {
    pub(super) nodes: Vec<Node>,
    pub(super) roads: Vec<Road>,
    pub(super) features: Vec<TerrainFeature>,
}

impl LandPlan {
    pub fn from_layout(layout: &WorldLayout) -> Self {
        Self::new(
            &layout.markers,
            &layout.sites,
            &layout.routes,
            &layout.atlas_paths,
            &layout.terrain_features,
        )
    }

    /// Pass the complete world, not a filtered view: landforms are public, and a
    /// partial graph would redraw the country with every discovery.
    pub fn from_world(world: &CampaignWorld) -> Self {
        Self::new(
            &world.markers,
            &world.sites,
            &world.routes,
            &world.atlas_paths,
            &world.terrain_features,
        )
    }

    /// Only major markers and their connections share country coordinates in every
    /// supported layout; older regional sites use separate local maps.
    pub fn new(
        markers: &[MajorMarker],
        sites: &[Site],
        routes: &[Route],
        paths: &BTreeMap<RouteId, AtlasPath>,
        features: &[TerrainFeature],
    ) -> Self {
        Self {
            nodes: nodes(markers, sites),
            roads: roads(markers, routes, paths),
            features: features.to_vec(),
        }
    }
}

/// Shapes the land in small steps, so one thread can keep drawing frames.
pub struct LandBuilder {
    work: Pin<Box<dyn Future<Output = Landscape>>>,
}

impl LandBuilder {
    pub fn new(rules: &LandscapeRules, plan: &LandPlan) -> Self {
        Self {
            work: Box::pin(Landscape::shape(rules.clone(), plan.clone())),
        }
    }

    /// One short step; the land once it is complete. Do not call again after that.
    pub fn advance(&mut self) -> Option<Landscape> {
        match self
            .work
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
        {
            Poll::Ready(land) => Some(land),
            Poll::Pending => None,
        }
    }

    pub fn finish(mut self) -> Landscape {
        loop {
            if let Some(land) = self.advance() {
                return land;
            }
        }
    }
}

/// Hand control back to whoever is driving the builder.
pub(super) fn pause() -> impl Future<Output = ()> {
    let mut paused = false;
    std::future::poll_fn(move |_| {
        if std::mem::replace(&mut paused, true) {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    })
}

pub(super) fn to_map([x, y]: [f32; 2]) -> Vec2 {
    vec2(x, y * ASPECT)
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
            .map(|marker| marker.position)
    };
    routes
        .iter()
        .filter_map(|route| {
            let [from, to] = route.major_connection?;
            let path = paths.get(&route.id);
            let middle = path.into_iter().flat_map(|path| path.waypoints.iter());
            let course: Vec<_> = std::iter::once(position(from)?)
                .chain(middle.copied())
                .chain(std::iter::once(position(to)?))
                .collect();
            let points: Vec<_> = winding(&course, 1.0).into_iter().map(to_map).collect();
            // The winding road carries each authored crossing with it.
            let crossings = path
                .into_iter()
                .flat_map(|path| path.bridges.iter().copied().map(to_map))
                .map(|at| shape::nearest(at, &points).unwrap_or(at))
                .collect();
            Some(Road {
                route: route.id,
                points,
                crossings,
            })
        })
        .collect()
}
