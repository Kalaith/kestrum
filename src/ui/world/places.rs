//! Settlements, woods and fields standing on the map.
//!
//! Landforms are public. Everything about a place comes from the filtered
//! campaign view, so a picture never shows more than the player knows.

use super::super::scenery::Stand;
use super::*;
use kestrum::{
    data::{
        economy::Habitation,
        world::{MarkerLocation, MilitaryLayer, Site, SiteTag},
    },
    scenery::{Place, Prop, Scale, Subject},
    state::construction::ConstructionTarget,
};

/// Seeded looks for places of one size.
const VARIANTS: u32 = 4;

/// How a place appears at this zoom, or nothing where it is only a dot.
pub(super) struct Look {
    pub place: Place,
    /// Screen pixels per modelled pixel.
    pub scale: f32,
}

impl Look {
    /// Half the width and height of the ground the place covers, on screen.
    pub fn footing(&self) -> Vec2 {
        vec2(1.0, 0.64) * reach(self.place) * self.scale
    }
}

/// Pictures needed on the open map, most important first.
pub fn subjects(ctx: &Context<'_>) -> Vec<Subject> {
    let mut wanted: Vec<_> = scene(ctx).into_iter().map(|(_, look)| look).collect();
    wanted.sort_by_key(|look| std::cmp::Reverse(look.place.stage));
    let mut wanted: Vec<_> = wanted
        .into_iter()
        .flat_map(|look| [Some(Subject::Place(look.place)), fields(look.place)])
        .flatten()
        .collect();
    let growth = ctx.ground.growth(ctx).iter();
    let mut props: Vec<_> = growth.map(|growth| Subject::Prop(growth.prop)).collect();
    props.sort_unstable();
    props.dedup();
    wanted.extend(props);
    wanted
}

/// Every visible target that has a picture at this zoom.
fn scene(ctx: &Context<'_>) -> Vec<(Vec2, Look)> {
    let Some(campaign) = ctx.campaign_view else {
        return Vec::new();
    };
    let reach = Rect::new(-240.0, -240.0, 480.0, 480.0);
    let bounds = ctx.view.bounds();
    let sight = Rect::new(
        bounds.x + reach.x,
        bounds.y + reach.y,
        bounds.w + reach.w,
        bounds.h + reach.h,
    );
    let world = &campaign.world;
    let folded = ctx.navigation.folded(world, ctx.view);
    let selections: Vec<_> = match ctx.navigation.scope() {
        MapScope::World => world
            .markers
            .iter()
            .map(|marker| (MapSelection::Marker(marker.id), Some(marker.position)))
            .collect(),
        MapScope::Region(region) => world
            .region_sites(region)
            .into_iter()
            .map(|id| {
                let at = world.region_site_position(region, id);
                (MapSelection::Site(id), at)
            })
            .collect(),
    };
    selections
        .into_iter()
        .filter_map(|(selection, at)| Some((selection, ctx.view.project_normalized(at?))))
        .filter(|(_, at)| sight.contains(*at))
        .filter(|(selection, _)| !folded.contains(selection))
        .filter_map(|(selection, at)| Some((at, look(ctx, selection)?)))
        .collect()
}

pub(super) fn look(ctx: &Context<'_>, selection: MapSelection) -> Option<Look> {
    let campaign = ctx.campaign_view?;
    let overview = ctx.overview?;
    let world = &campaign.world;
    let scale = match ctx.navigation.scope() {
        MapScope::World => Scale::Country,
        MapScope::Region(_) => Scale::Local,
    };
    let (place, capital) = match selection {
        MapSelection::Site(id) => (
            site_place(ctx, world.site(id)?, scale),
            overview.sites.get(&id)?.capital,
        ),
        MapSelection::Marker(id) => {
            let summary = overview.markers.get(&id)?;
            let place = match &world.marker(id)?.location {
                MarkerLocation::Site { site } => site_place(ctx, world.site(*site)?, scale),
                MarkerLocation::Region { .. } => Place {
                    besieged: summary.danger.sieges > 0,
                    ..plain(scale, summary.habitation, id.0)
                },
            };
            (place, summary.capital)
        }
    };
    let zoom = ctx.view.camera.zoom();
    let scale = match scale {
        Scale::Local => zoom,
        // Country buildings are symbols: they grow more slowly than the ground.
        Scale::Country if ctx.view.band() != MapScaleBand::Overview => zoom.powf(0.72),
        Scale::Country if capital || place.stage >= Habitation::Village => 0.62,
        Scale::Country => return None,
    };
    Some(Look { place, scale })
}

fn plain(scale: Scale, stage: Habitation, id: u32) -> Place {
    Place {
        scale,
        stage,
        variant: (id % VARIANTS) as u8,
        fort: false,
        ruined: false,
        damaged: false,
        besieged: false,
        building: false,
        wood: false,
        stone: false,
    }
}

fn site_place(ctx: &Context<'_>, site: &Site, scale: Scale) -> Place {
    let plain = plain(scale, site.habitation, site.id.0);
    let Some(campaign) = ctx.campaign_view else {
        return plain;
    };
    let development = campaign.world.development.get(&site.id);
    Place {
        fort: site.military == MilitaryLayer::Fort,
        ruined: development.is_some_and(|entry| entry.ruined),
        damaged: campaign.world.structural_damage(site.id) > 0,
        besieged: campaign.sieges.iter().any(|siege| siege.site == site.id),
        building: campaign
            .construction
            .iter()
            .any(|order| order.is_open() && order.target == ConstructionTarget::Site(site.id)),
        wood: site.tags.contains(&SiteTag::WoodSource),
        stone: site.tags.contains(&SiteTag::StoneSource),
        ..plain
    }
}

/// Modelled radius of a place, for markings around it and trees kept clear of it.
fn reach(place: Place) -> f32 {
    let reach = match (place.scale, place.stage) {
        (Scale::Country, Habitation::Unsettled) => 12.0,
        (Scale::Country, Habitation::Camp | Habitation::Outpost) => 17.0,
        (Scale::Country, Habitation::Hamlet) => 19.0,
        (Scale::Country, Habitation::Village) => 25.0,
        (Scale::Country, Habitation::Town) => 32.0,
        (Scale::Country, Habitation::City) => 42.0,
        (Scale::Country, Habitation::MajorCity) => 54.0,
        (Scale::Local, Habitation::Unsettled) => 24.0,
        (Scale::Local, Habitation::Camp | Habitation::Outpost) => 44.0,
        (Scale::Local, Habitation::Hamlet) => 56.0,
        (Scale::Local, Habitation::Village) => 78.0,
        (Scale::Local, Habitation::Town) => 106.0,
        (Scale::Local, Habitation::City) => 140.0,
        (Scale::Local, Habitation::MajorCity) => 174.0,
    };
    match (place.fort, place.scale) {
        (true, Scale::Country) => reach + 5.0,
        (true, Scale::Local) => reach + 8.0,
        _ => reach,
    }
}

/// Ploughed land belongs to a lived-in region; the country map paints its own.
fn fields(place: Place) -> Option<Subject> {
    if place.scale != Scale::Local || place.ruined {
        return None;
    }
    let plots = match place.stage {
        Habitation::Unsettled | Habitation::Camp | Habitation::Outpost => return None,
        Habitation::Hamlet => 2,
        Habitation::Village => 3,
        Habitation::Town => 5,
        Habitation::City => 7,
        Habitation::MajorCity => 9,
    };
    Some(Subject::Prop(Prop::Fields {
        variant: place.variant,
        plots,
    }))
}

/// Everything that lies flat beneath the roads.
pub(super) fn draw_fields(ctx: &Context<'_>) {
    let mut plots: Vec<_> = scene(ctx)
        .into_iter()
        .filter_map(|(foot, look)| {
            Some(Stand {
                foot,
                subject: fields(look.place)?,
                scale: look.scale,
            })
        })
        .collect();
    ctx.scenery.draw(&ctx.motion, &mut plots, ctx.view.bounds());
}

/// Woods and settlements together, so trees in front overlap houses behind.
pub(super) fn draw(ctx: &Context<'_>) {
    let places = scene(ctx);
    let zoom = ctx.view.camera.zoom();
    let mut stands: Vec<Stand> = Vec::new();
    if let Some(window) = super::super::region_window(ctx) {
        for growth in ctx.ground.growth(ctx) {
            let [x, y] = growth.at;
            let foot = ctx
                .view
                .project_normalized([(x - window.x) / window.w, (y - window.y) / window.h]);
            let crowded = places.iter().any(|(at, look)| {
                let away = (foot - *at) / look.footing();
                away.length_squared() < 1.15
            });
            if !crowded {
                stands.push(Stand {
                    foot,
                    subject: Subject::Prop(growth.prop),
                    scale: growth.size * zoom,
                });
            }
        }
    }
    stands.extend(places.into_iter().map(|(foot, look)| Stand {
        foot,
        subject: Subject::Place(look.place),
        scale: look.scale,
    }));
    ctx.scenery
        .draw(&ctx.motion, &mut stands, ctx.view.bounds());
}
