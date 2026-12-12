//! Marks around the drawn places: whose they are, what rank, and known danger.

use super::*;
use kestrum::{
    data::world::{MarkerId, MarkerLocation},
    scenery::Crest,
};

/// Screen size of a place's footprint where only a dot is drawn.
const DOT: Vec2 = vec2(9.0, 9.0);

/// What every kind of target shows, whether it is one place or a whole region.
struct Standing {
    owner: Option<FactionId>,
    capital: bool,
    occupied: bool,
    contested: bool,
}

fn standing(ctx: &Context<'_>, selection: MapSelection) -> Option<Standing> {
    let overview = ctx.overview?;
    let world = &ctx.campaign_view?.world;
    let site = match selection {
        MapSelection::Site(id) => id,
        MapSelection::Marker(id) => match &world.marker(id)?.location {
            MarkerLocation::Site { site } => *site,
            MarkerLocation::Region { .. } => {
                let summary = overview.markers.get(&id)?;
                return Some(Standing {
                    owner: summary.political_owner,
                    capital: summary.capital,
                    occupied: summary.occupied,
                    contested: summary.contested,
                });
            }
        },
    };
    let summary = overview.sites.get(&site)?;
    Some(Standing {
        owner: world.site(site)?.controller,
        capital: summary.capital,
        occupied: summary.occupied,
        contested: summary.contested,
    })
}

fn footing(ctx: &Context<'_>, selection: MapSelection) -> Vec2 {
    places::look(ctx, selection).map_or(DOT, |look| look.footing())
}

/// A ring on the ground in the owner's colour, beneath the buildings.
pub(super) fn ring(ctx: &Context<'_>, target: &MapTarget) {
    let Some(standing) = standing(ctx, target.selection) else {
        return;
    };
    let Some(look) = places::look(ctx, target.selection) else {
        return;
    };
    let bounds = ctx.view.bounds();
    let footing = look.footing() + 3.0;
    let oval = |grow: f32| -> Vec<Vec2> {
        (0..=40)
            .map(|step| {
                let angle = std::f32::consts::TAU * step as f32 / 40.0;
                target.center + vec2(angle.cos(), angle.sin()) * (footing + grow)
            })
            .collect()
    };
    if ctx.preferences.high_contrast {
        let size = footing + 2.0;
        let ink = Color::new(INK.r, INK.g, INK.b, 0.82);
        draw_ellipse(target.center.x, target.center.y, size.x, size.y, 0.0, ink);
    }
    let color = faction_color(ctx, standing.owner);
    let (width, alpha) = match standing.owner {
        Some(_) => (3.2, 1.0),
        None => (1.6, 0.55),
    };
    let ink = Color::new(INK.r, INK.g, INK.b, 0.72 * alpha);
    routes::stroke(bounds, &oval(0.0), width + 2.6, ink);
    let color = Color::new(color.r, color.g, color.b, alpha);
    routes::stroke(bounds, &oval(0.0), width, color);
    if ctx.navigation.selection() == Some(target.selection) {
        routes::stroke(bounds, &oval(6.0), 5.0, INK);
        routes::stroke(bounds, &oval(6.0), 2.6, CREAM);
    }
}

pub(super) fn draw_target(ctx: &Context<'_>, target: &MapTarget) {
    let Some(standing) = standing(ctx, target.selection) else {
        return;
    };
    let at = target.center;
    if places::look(ctx, target.selection).is_none() {
        let selected = ctx.navigation.selection() == Some(target.selection);
        if selected {
            draw_circle_lines(at.x, at.y, 12.0, 2.0, CREAM);
        }
        draw_circle(at.x, at.y, 5.5, INK);
        draw_circle(at.x, at.y, 3.5, faction_color(ctx, standing.owner));
    }
    if let MapSelection::Marker(id) = target.selection {
        region_pips(ctx, at, id);
    }
    if ctx.navigation.scope() != MapScope::World {
        site_role(ctx, target);
    }
    control_marks(ctx, target, &standing);
    if ctx.view.band() == MapScaleBand::Detail {
        caption(ctx, target);
    }
}

/// Who holds each known place inside a region that is one marker here.
fn region_pips(ctx: &Context<'_>, at: Vec2, id: MarkerId) {
    let (Some(view), Some(overview)) = (ctx.campaign_view, ctx.overview) else {
        return;
    };
    let Some(MarkerLocation::Region { sites, .. }) =
        view.world.marker(id).map(|marker| &marker.location)
    else {
        return;
    };
    let footing = footing(ctx, MapSelection::Marker(id)) + 7.0;
    if overview
        .markers
        .get(&id)
        .is_some_and(|summary| !summary.political_known)
    {
        badge(ctx, at + vec2(-footing.x, footing.y), "?", MUTED);
    }
    if ctx.view.band() == MapScaleBand::Overview {
        return;
    }
    let owners = view
        .world
        .controller_counts(id)
        .into_iter()
        .flat_map(|(owner, count)| (0..count).map(move |_| owner));
    for (index, owner) in owners.enumerate() {
        let angle = std::f32::consts::TAU * index as f32 / sites.len().max(1) as f32;
        let pip = at + vec2(angle.cos(), angle.sin()) * footing;
        draw_circle(pip.x, pip.y, 3.6, INK);
        draw_circle(pip.x, pip.y, 2.4, faction_color(ctx, owner));
    }
}

/// Entrances and strongholds that decide an older region's control.
fn site_role(ctx: &Context<'_>, target: &MapTarget) {
    let Some(world) = ctx.campaign_view.map(|view| &view.world) else {
        return;
    };
    let MapSelection::Site(id) = target.selection else {
        return;
    };
    let Some(MarkerLocation::Region {
        entrances, anchors, ..
    }) = world
        .site(id)
        .and_then(|site| world.marker(site.marker))
        .map(|marker| &marker.location)
    else {
        return;
    };
    let footing = footing(ctx, target.selection) + 8.0;
    let at = target.center;
    if entrances.iter().any(|entry| entry.site == id) {
        let size = footing * 2.0;
        let corner = at - footing;
        draw_rectangle_lines(corner.x, corner.y, size.x, size.y, 2.0, BRASS);
    }
    if is_anchor(anchors, id) {
        draw_ellipse_lines(at.x, at.y, footing.x, footing.y, 0.0, 1.5, CREAM);
    }
}

/// Work, damage and resources are named only where there is room to read them.
fn caption(ctx: &Context<'_>, target: &MapTarget) {
    let Some(look) = places::look(ctx, target.selection) else {
        return;
    };
    let key = if look.place.building {
        "work"
    } else if look.place.damaged {
        "damage"
    } else if look.place.wood {
        "wood"
    } else if look.place.stone {
        "stone"
    } else {
        return;
    };
    let label = ctx.data.map.text(key);
    let width = measure_text(label, ctx.body_font(), 16, 1.0).width;
    let at = target.center + vec2(-width * 0.5, look.footing().y - 4.0);
    draw_rectangle(at.x - 4.0, at.y, width + 8.0, 22.0, INK);
    body(ctx, label, at + vec2(0.0, 16.0), 16.0, BRASS);
}

fn control_marks(ctx: &Context<'_>, target: &MapTarget, standing: &Standing) {
    let center = target.center;
    let footing = footing(ctx, target.selection);
    if standing.capital {
        // A crowned standard flies over the back of the place it rules.
        let foot = center + vec2(0.0, -footing.y - 8.0);
        standard(ctx, foot, standing.owner, 24.0);
        let crown = Rect::new(foot.x - 10.0, foot.y - 48.0, 20.0, 16.0);
        let shade = Rect::new(crown.x - 1.5, crown.y - 1.5, 23.0, 19.0);
        ctx.scenery.crest(Crest::Crown, shade, INK);
        let gold = Color::new(0.98, 0.82, 0.42, 1.0);
        ctx.scenery.crest(Crest::Crown, crown, gold);
    }
    if standing.occupied {
        badge(ctx, center + vec2(footing.x + 6.0, 14.0), "/", BRASS);
    }
    if standing.contested {
        badge(ctx, center + vec2(footing.x + 6.0, -14.0), "X", CREAM);
    }
}

/// A cloth in the owner's colour with its emblem, hanging above `foot`.
pub(super) fn standard(ctx: &Context<'_>, foot: Vec2, owner: Option<FactionId>, width: f32) {
    let height = width * 1.25;
    let cloth = Rect::new(foot.x - width * 0.5, foot.y - height - 4.0, width, height);
    draw_line(foot.x, foot.y, foot.x, cloth.y - 3.0, 3.6, INK);
    draw_line(foot.x, foot.y, foot.x, cloth.y - 3.0, 1.6, BRASS);
    let shade = Rect::new(cloth.x - 1.5, cloth.y - 1.5, width + 3.0, height + 3.0);
    ctx.scenery.crest(Crest::Banner, shade, INK);
    ctx.scenery
        .crest(Crest::Banner, cloth, faction_color(ctx, owner));
    if let Some(emblem) = emblem(ctx, owner) {
        let size = width * 0.66;
        let charge = Rect::new(foot.x - size * 0.5, cloth.y + height * 0.10, size, size);
        ctx.scenery.crest(Crest::Emblem(emblem), charge, INK);
    }
    draw_line(cloth.x, cloth.y, cloth.right(), cloth.y, 2.4, BRASS);
}

fn emblem(ctx: &Context<'_>, owner: Option<FactionId>) -> Option<Emblem> {
    let owner = owner?;
    let factions = &ctx.campaign_view?.factions;
    factions
        .iter()
        .find(|faction| faction.id == owner)
        .map(|faction| faction.emblem)
}

pub(super) fn danger(ctx: &Context<'_>, target: &MapTarget) {
    let Some(overview) = ctx.overview else {
        return;
    };
    let danger = match target.selection {
        MapSelection::Marker(id) => overview.markers.get(&id).map(|summary| summary.danger),
        MapSelection::Site(id) => overview.sites.get(&id).map(|summary| summary.danger),
    };
    if let Some(danger) = danger.filter(|danger| danger.any()) {
        let footing = footing(ctx, target.selection);
        let at = target.center + vec2(-footing.x - 4.0, -footing.y);
        if danger.sieges > 0 {
            let red = Color::new(0.97, 0.50, 0.38, 1.0);
            mark(ctx, at + vec2(0.0, -24.0), Crest::Swords, red);
        }
        // The number counts known conditions, never armies or enemy strength.
        let label = if danger.count() > 1 {
            format!("!{}", danger.count())
        } else {
            "!".into()
        };
        badge(ctx, at, &label, Color::new(0.96, 0.64, 0.49, 1.0));
    }
}

/// One small drawn sign on a dark tile.
pub(super) fn mark(ctx: &Context<'_>, at: Vec2, kind: Crest, color: Color) {
    draw_rectangle(at.x - 11.0, at.y - 11.0, 22.0, 22.0, INK);
    draw_rectangle_lines(at.x - 11.0, at.y - 11.0, 22.0, 22.0, 1.5, color);
    let sign = Rect::new(at.x - 8.0, at.y - 8.0, 16.0, 16.0);
    ctx.scenery.crest(kind, sign, color);
}

fn badge(ctx: &Context<'_>, at: Vec2, label: &str, color: Color) {
    let width = measure_text(label, ctx.body_font(), 16, 1.0)
        .width
        .max(14.0)
        + 8.0;
    draw_rectangle(at.x - width * 0.5, at.y - 12.0, width, 24.0, INK);
    draw_rectangle_lines(at.x - width * 0.5, at.y - 12.0, width, 24.0, 1.0, color);
    let text_width = measure_text(label, ctx.body_font(), 16, 1.0).width;
    body(ctx, label, at + vec2(-text_width * 0.5, 6.0), 16.0, color);
}
