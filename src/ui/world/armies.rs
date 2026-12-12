//! Compact force standards; exact strength and orders stay with the selection.

use super::*;
use kestrum::{
    engine::{ArmyMapStatus, VisibleCampaign},
    navigation::{ArmyGrouping, ArmyTarget, MapView},
    scenery::Crest,
    state::military::{Army, ArmyId},
};

/// From afar only the military map labels forces.
pub(super) fn is_named(view: &MapView, reading: MapReading) -> bool {
    view.band() != MapScaleBand::Overview || reading.mode == MapMode::Military
}

pub(super) fn display_bounds(ctx: &Context<'_>, target: &ArmyTarget) -> Rect {
    if !is_named(ctx.view, ctx.reading) {
        return target.bounds;
    }
    let at = target.bounds.center();
    if ctx
        .campaign_view
        .is_some_and(|campaign| campaign.observer_mode)
    {
        return Rect::new(at.x - 88.0, at.y - 24.0, 176.0, 68.0);
    }
    Rect::new(at.x - 57.0, at.y - 24.0, 114.0, 60.0)
}

pub(super) fn draw(ctx: &Context<'_>, panel: Option<Rect>) {
    let (Some(campaign), Some(overview)) = (ctx.campaign_view, ctx.overview) else {
        return;
    };
    let attention = if campaign.observer_mode {
        Rect::new(0.0, 0.0, 0.0, 0.0)
    } else {
        super::super::overview::attention_bounds(
            ctx.view.bounds(),
            ctx.overview_ui,
            overview.attention.len(),
        )
    };
    for target in ctx
        .navigation
        .army_targets(&campaign.world, ctx.view, &campaign.armies)
    {
        if !banner_visible(target.bounds, panel, attention)
            || (!campaign.observer_mode
                && ctx.state.overlay == Overlay::None
                && super::super::notification_reserved_rects(
                    ctx.view.bounds(),
                    ctx.notifications,
                    ctx.notification_projection,
                )
                .iter()
                .any(|rect| rect.overlaps(&target.bounds)))
        {
            continue;
        }
        let armies: Vec<_> = target
            .armies
            .iter()
            .filter_map(|id| overview.armies.get(id))
            .collect();
        let Some(first) = armies.first() else {
            continue;
        };
        let at = target.bounds.center();
        let representative = representative_army(campaign, &target.armies);
        let factions = if campaign.observer_mode {
            observer_factions(ctx, &target.armies)
        } else {
            Vec::new()
        };
        let selected = target
            .armies
            .iter()
            .any(|id| ctx.movement.armies.contains(id));
        if target.grouping != ArmyGrouping::Nearby {
            leader_line(
                ctx,
                representative.map_or(first.site, |army| army.site),
                target.bounds,
            );
        }
        let troops: u32 = armies.iter().map(|army| army.troops).sum();
        let host = Host {
            owner: representative.map_or(first.faction, |army| army.faction),
            commander: representative,
            count: armies.len(),
            // Overview keeps portraits for the forces that decide a war.
            is_large: ctx.view.band() != MapScaleBand::Overview
                || armies.len() > 1
                || troops >= LARGE_FORCE,
            selected,
        };
        draw_host(ctx, campaign, at, &host);
        if factions.len() > 1 {
            faction_ticks(ctx, at, &factions);
        }
        draw_status_and_count(ctx, &target, &armies, at);
        if is_named(ctx.view, ctx.reading)
            && banner_visible(display_bounds(ctx, &target), panel, attention)
        {
            if ctx.reading.mode == MapMode::Military {
                let at = target.bounds.center() + vec2(0.0, 42.0);
                short_label(ctx, &troops.to_string(), at, CREAM);
            } else {
                draw_identity_label(ctx, campaign, &target, first, &factions, armies.len());
            }
        }
    }
}

/// Troops that earn a portrait even when the whole country is in view.
const LARGE_FORCE: u32 = 400;
const ALARM: Color = Color::new(0.97, 0.56, 0.42, 1.0);

struct Host<'a> {
    owner: FactionId,
    commander: Option<&'a Army>,
    count: usize,
    is_large: bool,
    selected: bool,
}

/// A war banner with its commander's portrait set at the foot of the cloth.
fn draw_host(ctx: &Context<'_>, campaign: &VisibleCampaign, at: Vec2, host: &Host<'_>) {
    let foot = at + vec2(0.0, 24.0);
    draw_ellipse(
        foot.x + 3.0,
        foot.y,
        15.0,
        4.5,
        0.0,
        Color::new(0.0, 0.0, 0.0, 0.35),
    );
    if !host.is_large {
        symbols::standard(ctx, foot, Some(host.owner), 26.0);
        if host.selected {
            draw_circle_lines(at.x, at.y, 23.0, 2.4, CREAM);
        }
        return;
    }
    // Further cloths behind show that several armies march together.
    for rank in (1..host.count.min(3)).rev() {
        let behind = foot + vec2(9.0, -4.0) * rank as f32;
        symbols::standard(ctx, behind, Some(host.owner), 30.0);
    }
    symbols::standard(ctx, foot + vec2(0.0, -10.0), Some(host.owner), 34.0);
    let frame = Rect::new(at.x - 15.0, at.y - 4.0, 30.0, 30.0);
    let border = |grow: f32, color: Color| {
        draw_rectangle(
            frame.x - grow,
            frame.y - grow,
            frame.w + grow * 2.0,
            frame.h + grow * 2.0,
            color,
        );
    };
    if host.selected {
        border(6.0, INK);
        border(4.5, CREAM);
    }
    border(3.0, INK);
    border(2.0, super::faction_color(ctx, Some(host.owner)));
    draw_rectangle(frame.x, frame.y, frame.w, frame.h, INK);
    draw_commander_portrait(ctx, campaign, host.commander, frame);
}

fn draw_status_and_count(
    ctx: &Context<'_>,
    target: &ArmyTarget,
    armies: &[&kestrum::engine::ArmyOverview],
    center: Vec2,
) {
    let any = |status: ArmyMapStatus| armies.iter().any(|army| army.status == status);
    let mut marks = Vec::new();
    if any(ArmyMapStatus::Siege) {
        marks.push((Crest::Swords, ALARM));
    }
    if armies.iter().any(|army| !army.supplied) {
        marks.push((Crest::Broken, ALARM));
    }
    if any(ArmyMapStatus::Queued) {
        marks.push((Crest::Marching, BRASS));
    }
    for (index, (kind, color)) in marks.into_iter().enumerate() {
        let at = center + vec2(28.0, 16.0 - 23.0 * index as f32);
        symbols::mark(ctx, at, kind, color);
    }
    if armies.len() > 1 || target.grouping == ArmyGrouping::Region {
        let count = match target.grouping {
            ArmyGrouping::Region => format!("R{}", armies.len()),
            ArmyGrouping::Nearby => format!("+{}", armies.len()),
            ArmyGrouping::Site => armies.len().to_string(),
        };
        short_label(ctx, &count, center + vec2(-26.0, -16.0), CREAM);
    }
}

fn draw_identity_label(
    ctx: &Context<'_>,
    campaign: &VisibleCampaign,
    target: &ArmyTarget,
    first: &kestrum::engine::ArmyOverview,
    factions: &[kestrum::data::world::FactionId],
    army_count: usize,
) {
    let identity = if campaign.observer_mode && factions.len() == 1 {
        campaign
            .factions
            .iter()
            .find(|faction| faction.id == factions[0])
            .map_or_else(|| first.name.clone(), |faction| faction.name.clone())
    } else if campaign.observer_mode && factions.len() > 1 {
        format!("{} {}", factions.len(), ctx.text("observer_factions_count"))
    } else if target.grouping == ArmyGrouping::Region {
        ctx.text("map_regional_forces")
            .replace("{count}", &army_count.to_string())
    } else if army_count == 1 {
        first.name.clone()
    } else {
        format!("{} {}", army_count, ctx.data.map.text("armies"))
    };
    let width = if campaign.observer_mode { 168.0 } else { 106.0 };
    let label = truncate_text_to_width_ex(&identity, width, ctx.body_font(), 16.0);
    short_label(ctx, &label, target.bounds.center() + vec2(0.0, 42.0), CREAM);
}

fn representative_army<'a>(campaign: &'a VisibleCampaign, ids: &[ArmyId]) -> Option<&'a Army> {
    ids.iter()
        .filter_map(|id| campaign.armies.iter().find(|army| army.id == *id))
        .find(|army| army.commander.is_some())
        .or_else(|| {
            ids.iter()
                .find_map(|id| campaign.armies.iter().find(|army| army.id == *id))
        })
}

fn draw_commander_portrait(
    ctx: &Context<'_>,
    campaign: &VisibleCampaign,
    army: Option<&Army>,
    frame: Rect,
) {
    let Some(commander) = army
        .and_then(|army| army.commander)
        .and_then(|id| campaign.people.iter().find(|person| person.id == id))
    else {
        return;
    };
    crate::ui::portraits::draw(
        ctx.portraits,
        Some(&commander.appearance),
        Some(commander.age_years(campaign.completed_rounds)),
        ctx.household_rules.service_minimum_age_years,
        frame,
    );
}

fn observer_factions(
    ctx: &Context<'_>,
    armies: &[kestrum::state::military::ArmyId],
) -> Vec<kestrum::data::world::FactionId> {
    let Some(campaign) = ctx.campaign_view else {
        return Vec::new();
    };
    let mut factions: Vec<_> = campaign
        .armies
        .iter()
        .filter(|army| armies.contains(&army.id))
        .map(|army| army.faction)
        .collect();
    factions.sort_unstable();
    factions.dedup();
    factions
}

fn faction_ticks(ctx: &Context<'_>, center: Vec2, factions: &[kestrum::data::world::FactionId]) {
    for (index, faction) in factions.iter().enumerate() {
        let angle = std::f32::consts::TAU * index as f32 / factions.len().max(1) as f32;
        let direction = vec2(angle.cos(), angle.sin());
        let color = super::faction_color(ctx, Some(*faction));
        draw_line(
            center.x + direction.x * 18.0,
            center.y + direction.y * 18.0,
            center.x + direction.x * 24.0,
            center.y + direction.y * 24.0,
            4.0,
            color,
        );
    }
}

fn short_label(ctx: &Context<'_>, text: &str, at: Vec2, color: Color) {
    let width = measure_text(text, ctx.body_font(), 16, 1.0).width;
    draw_rectangle(
        at.x - width * 0.5 - 3.0,
        at.y - 13.0,
        width + 6.0,
        20.0,
        INK,
    );
    body(ctx, text, at + vec2(-width * 0.5, 3.0), 16.0, color);
}

fn leader_line(ctx: &Context<'_>, site_id: SiteId, rect: Rect) {
    let Some(campaign) = ctx.campaign_view else {
        return;
    };
    if let Some(site) = campaign.world.site(site_id) {
        let projected_origin = match ctx.navigation.scope() {
            MapScope::World => campaign
                .world
                .marker(site.marker)
                .map(|marker| marker.position),
            MapScope::Region(region) => campaign.world.region_site_position(region, site_id),
        }
        .map(|position| ctx.view.project_normalized(position));
        if let Some(origin) = projected_origin {
            let edge = rect.center();
            let distance = origin.distance(edge);
            if distance > 40.0 {
                let start = origin.lerp(edge, 22.0 / distance);
                let end = edge.lerp(origin, 17.0 / distance);
                draw_line(start.x, start.y, end.x, end.y, 1.0, BRASS);
            }
        }
    }
}
