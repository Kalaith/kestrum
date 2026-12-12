//! Map modes: one reading of the country at a time, each with a short legend.

use super::{routes, *};
use crate::ui::hud;
use kestrum::{
    data::world::{DiplomaticState, MarkerLocation},
    engine::{DiplomacyFactionView, MapDanger},
    state::FactionStatus,
};
use macroquad_toolkit::colors::with_alpha;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MapMode {
    /// The land itself, with faint borders.
    #[default]
    Terrain,
    Political,
    Supply,
    Military,
}

impl MapMode {
    pub const ALL: [Self; 4] = [Self::Terrain, Self::Political, Self::Supply, Self::Military];
}

/// The chosen mode, and what its legend needs to be placed.
#[derive(Debug, Clone, Copy, Default)]
pub struct MapReading {
    pub mode: MapMode,
    /// Rows in the political legend.
    pub kingdoms: usize,
    /// The open Attention list needs the same space on small canvases.
    pub is_legend_hidden: bool,
}

pub(super) const ENEMY: Color = Color::new(0.90, 0.34, 0.26, 1.0);
const THREAT: Color = Color::new(0.95, 0.68, 0.28, 1.0);
const SUPPLIED: Color = Color::new(0.55, 0.82, 0.50, 1.0);
const SUPPLY_ROAD: Color = Color::new(0.80, 0.95, 0.62, 1.0);
const HELD: Color = Color::new(0.55, 0.70, 0.88, 1.0);
const ROW: f32 = 23.0;

enum Sign {
    Land(Color),
    Line(Color),
    Source,
    Count,
}

struct Row {
    sign: Sign,
    label: String,
    /// Where you stand with a kingdom.
    standing: Option<(String, Color)>,
}

pub fn legend_bounds(map: Rect, reading: MapReading) -> Option<Rect> {
    let rows = match reading.mode {
        MapMode::Terrain => return None,
        MapMode::Political => reading.kingdoms,
        MapMode::Supply => 4,
        MapMode::Military => 5,
    };
    if reading.is_legend_hidden {
        return None;
    }
    let cluster = hud::cluster_bounds(map);
    let height = 36.0 + rows as f32 * ROW;
    Some(Rect::new(
        cluster.x - 6.0,
        cluster.y - 14.0 - height,
        cluster.w + 12.0,
        height,
    ))
}

/// Kingdoms still standing, besides the player's own.
pub fn listed_kingdoms(
    factions: &[DiplomacyFactionView],
) -> impl Iterator<Item = &DiplomacyFactionView> {
    factions
        .iter()
        .filter(|faction| faction.status != FactionStatus::Eliminated)
}

pub(in crate::ui) fn draw_legend(ctx: &Context<'_>) {
    let Some(bounds) = legend_bounds(ctx.view.bounds(), ctx.reading) else {
        return;
    };
    draw_rectangle(
        bounds.x,
        bounds.y,
        bounds.w,
        bounds.h,
        with_alpha(INK, 0.86),
    );
    let (title, rows) = match ctx.reading.mode {
        MapMode::Terrain => return,
        MapMode::Political => ("mode_political", kingdoms(ctx)),
        MapMode::Supply => ("mode_supply", supply(ctx)),
        MapMode::Military => ("mode_military", military(ctx)),
    };
    text(
        ctx,
        &ctx.text(title),
        vec2(bounds.x + 12.0, bounds.y + 23.0),
        19.0,
        CREAM,
    );
    for (index, row) in rows.iter().enumerate() {
        let middle = bounds.y + 32.0 + (index as f32 + 0.5) * ROW;
        sign(ctx, &row.sign, vec2(bounds.x + 22.0, middle));
        let mut room = bounds.w - 54.0;
        if let Some((standing, color)) = &row.standing {
            let width = measure_text(standing, ctx.body_font(), 16, 1.0).width;
            let at = vec2(bounds.right() - 12.0 - width, middle + 6.0);
            body(ctx, standing, at, 16.0, *color);
            room -= width + 8.0;
        }
        let label = truncate_text_to_width_ex(&row.label, room, ctx.body_font(), 16.0);
        body(
            ctx,
            &label,
            vec2(bounds.x + 42.0, middle + 6.0),
            16.0,
            CREAM,
        );
    }
}

fn sign(ctx: &Context<'_>, sign: &Sign, at: Vec2) {
    match sign {
        Sign::Land(color) => {
            let swatch = Rect::new(at.x - 9.0, at.y - 7.0, 18.0, 14.0);
            draw_rectangle(swatch.x, swatch.y, swatch.w, swatch.h, *color);
        }
        Sign::Line(color) => draw_line(at.x - 11.0, at.y, at.x + 11.0, at.y, 4.0, *color),
        Sign::Source => source(at, 7.0),
        Sign::Count => centered(ctx, "99", at + vec2(0.0, 6.0), 16.0, CREAM),
    }
}

/// Headquarters, where every supply line begins.
fn source(at: Vec2, radius: f32) {
    draw_poly(at.x, at.y, 4, radius + 2.0, 0.0, INK);
    draw_poly(at.x, at.y, 4, radius, 0.0, SUPPLY_ROAD);
}

fn kingdoms(ctx: &Context<'_>) -> Vec<Row> {
    let Some(campaign) = ctx.campaign_view else {
        return Vec::new();
    };
    let own = campaign
        .factions
        .iter()
        .find(|faction| faction.id == campaign.observer);
    let own = own.map(|faction| Row {
        sign: Sign::Land(faction_color(ctx, Some(faction.id))),
        label: faction.name.clone(),
        standing: Some((ctx.text("mode_you"), BRASS)),
    });
    let others = ctx.kingdom.data.iter().flat_map(|data| {
        listed_kingdoms(&data.factions).map(|faction| {
            let is_truce = faction
                .truce_until
                .is_some_and(|until| campaign.completed_rounds < until);
            let (key, color) = match faction.relation {
                DiplomaticState::War => ("mode_war", ENEMY),
                DiplomaticState::Peace if is_truce => ("mode_truce", THREAT),
                DiplomaticState::Peace => ("mode_peace", SUPPLIED),
            };
            Row {
                sign: Sign::Land(faction_color(ctx, Some(faction.id))),
                label: faction.name.clone(),
                standing: Some((ctx.text(key), color)),
            }
        })
    });
    own.into_iter().chain(others).collect()
}

fn supply(ctx: &Context<'_>) -> Vec<Row> {
    rows(
        ctx,
        [
            (Sign::Source, "mode_supply_source"),
            (Sign::Line(SUPPLY_ROAD), "mode_supply_road"),
            (Sign::Land(SUPPLIED), "mode_supplied"),
            (Sign::Land(ENEMY), "mode_cut_off"),
        ],
    )
}

fn military(ctx: &Context<'_>) -> Vec<Row> {
    rows(
        ctx,
        [
            (Sign::Land(HELD), "mode_held"),
            (Sign::Land(ENEMY), "mode_enemy"),
            (Sign::Land(THREAT), "mode_threat"),
            (Sign::Line(CREAM), "mode_route"),
            (Sign::Count, "mode_troops"),
        ],
    )
}

fn rows<const N: usize>(ctx: &Context<'_>, rows: [(Sign, &str); N]) -> Vec<Row> {
    rows.into_iter()
        .map(|(sign, key)| Row {
            sign,
            label: ctx.text(key),
            standing: None,
        })
        .collect()
}

/// Whether the player is at war with the kingdom holding some land.
pub(super) fn is_enemy(ctx: &Context<'_>, owner: Option<FactionId>) -> bool {
    !is_observed(ctx)
        && ctx.kingdom.data.as_ref().is_some_and(|data| {
            data.factions.iter().any(|faction| {
                Some(faction.id) == owner && faction.relation == DiplomaticState::War
            })
        })
}

fn is_observed(ctx: &Context<'_>) -> bool {
    ctx.campaign_view.is_some_and(|view| view.observer_mode)
}

/// Colour laid over the land around one place, or nothing.
pub(super) fn land_tint(
    ctx: &Context<'_>,
    selection: MapSelection,
    owner: Option<FactionId>,
) -> Option<Color> {
    match ctx.reading.mode {
        MapMode::Terrain => None,
        MapMode::Political => {
            let alpha = if is_observed(ctx) { 0.19 } else { 0.30 };
            owner.map(|_| with_alpha(faction_color(ctx, owner), alpha))
        }
        MapMode::Supply => {
            let is_supplied = is_supplied(ctx, selection)?;
            Some(if is_supplied {
                with_alpha(SUPPLIED, 0.28)
            } else {
                with_alpha(ENEMY, 0.40)
            })
        }
        MapMode::Military => {
            let danger = danger(ctx, selection);
            let is_held = owner.is_some() && owner == ctx.campaign_view.map(|view| view.observer);
            if danger.sieges + danger.hostile_contacts > 0 {
                Some(with_alpha(ENEMY, 0.40))
            } else if danger.threats > 0 {
                Some(with_alpha(THREAT, 0.34))
            } else {
                is_held.then(|| with_alpha(HELD, 0.26))
            }
        }
    }
}

fn danger(ctx: &Context<'_>, selection: MapSelection) -> MapDanger {
    let Some(overview) = ctx.overview else {
        return MapDanger::default();
    };
    match selection {
        MapSelection::Marker(id) => overview.markers.get(&id).map(|it| it.danger),
        MapSelection::Site(id) => overview.sites.get(&id).map(|it| it.danger),
    }
    .unwrap_or_default()
}

/// Whether the player's holdings here are all supplied; nothing where there are none.
fn is_supplied(ctx: &Context<'_>, selection: MapSelection) -> Option<bool> {
    let view = ctx.campaign_view?;
    let sites = match selection {
        MapSelection::Site(id) => vec![id],
        MapSelection::Marker(id) => match &view.world.marker(id)?.location {
            MarkerLocation::Site { site } => vec![*site],
            MarkerLocation::Region { sites, .. } => sites.clone(),
        },
    };
    let mut held = sites
        .into_iter()
        .filter(|site| {
            view.world
                .site(*site)
                .is_some_and(|site| site.controller == Some(view.observer))
        })
        .peekable();
    held.peek()?;
    Some(held.all(|site| view.supplied_sites.contains(&site)))
}

/// Roads between supplied holdings, and the headquarters they lead back to.
pub(super) fn draw_supply_roads(ctx: &Context<'_>) {
    if ctx.reading.mode != MapMode::Supply {
        return;
    }
    let Some(view) = ctx.campaign_view else {
        return;
    };
    let bounds = ctx.view.bounds();
    for route in &view.world.routes {
        if !view.supplied_sites.contains(&route.from) || !view.supplied_sites.contains(&route.to) {
            continue;
        }
        if let Some(points) = routes::projected_points(ctx, &view.world, route) {
            routes::stroke(bounds, &points, 7.0, INK);
            routes::stroke(bounds, &points, 4.0, SUPPLY_ROAD);
        }
    }
}

pub(super) fn draw_supply_source(ctx: &Context<'_>) {
    if ctx.reading.mode != MapMode::Supply {
        return;
    }
    let Some(view) = ctx.campaign_view else {
        return;
    };
    let site = view
        .factions
        .iter()
        .find(|faction| faction.id == view.observer)
        .and_then(|faction| faction.headquarters)
        .and_then(|id| view.world.site(id));
    let Some(site) = site else {
        return;
    };
    let at = match ctx.navigation.scope() {
        MapScope::World => view.world.marker(site.marker).map(|marker| marker.position),
        MapScope::Region(region) => view.world.region_site_position(region, site.id),
    };
    if let Some(at) = at {
        source(ctx.view.project_normalized(at), 10.0);
    }
}
