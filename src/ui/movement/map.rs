//! The selected army: one bottom panel, with its current order on the line above.

use super::*;
use crate::ui::{army, dock, portraits};
use kestrum::{
    engine::VisibleCampaign,
    navigation::{MapNavigation, MapScope, MapSelection},
    state::{
        military::{Army, Formation},
        people::PersonStatus,
        world::CampaignWorld,
        Overlay,
    },
};

/// The City region this order could open: a tapped one, else the army's own.
fn order_region(
    movement: &MoveView,
    navigation: &MapNavigation,
    world: &CampaignWorld,
) -> Option<kestrum::data::world::MarkerId> {
    if navigation.scope() != MapScope::World {
        return None;
    }
    let selected = match navigation.selection() {
        Some(MapSelection::Marker(id)) if world.is_region_available(id) => Some(id),
        _ => None,
    };
    selected.or_else(|| {
        let region = world.site(movement.site?)?.marker;
        world.is_region_available(region).then_some(region)
    })
}

pub fn draw_map_overlay(ctx: &Context<'_>) -> Option<UiAction> {
    let campaign = ctx.campaign_view?;
    let army = campaign
        .armies
        .iter()
        .find(|army| ctx.movement.armies.first() == Some(&army.id))?;
    let dock = dock::frame(ctx);
    let (label, color) = order_text(ctx, campaign);
    dock::line(ctx, &dock, &label, color, order_buttons(ctx, campaign))
        .or_else(|| draw_heading(ctx, campaign, army, &dock))
        .or_else(|| draw_cards(ctx, campaign, army, &dock))
        .or_else(|| draw_actions(ctx, campaign, army, &dock))
}

fn draw_heading(
    ctx: &Context<'_>,
    campaign: &VisibleCampaign,
    army: &Army,
    dock: &dock::Dock,
) -> Option<UiAction> {
    let title = if ctx.movement.armies.len() == 1 {
        army.name.clone()
    } else {
        format!(
            "{}: {}",
            ctx.text("selected_armies"),
            ctx.movement.armies.len()
        )
    };
    let commander = army
        .commander
        .and_then(|id| campaign.people.iter().find(|person| person.id == id))
        .map_or_else(
            || ctx.text("no_commander"),
            |person| person_name(ctx, person),
        );
    let place = campaign
        .world
        .site(army.site)
        .map(|site| site.name.clone())
        .unwrap_or_default();
    let is_supplied = ctx
        .movement
        .armies
        .iter()
        .all(|id| campaign.supplied_armies.contains(id));
    let rows = [
        (commander, CREAM),
        (place, MUTED),
        (
            format!("{}: {}", ctx.text("army_moves_left"), remaining(ctx)),
            BRASS,
        ),
        (
            ctx.text(if is_supplied {
                "army_supplied"
            } else {
                "army_cut_off"
            }),
            if is_supplied { MUTED } else { dock::WARNING },
        ),
    ];
    dock::heading(ctx, dock, &title, rows, UiAction::CancelMove)
}

fn remaining(ctx: &Context<'_>) -> u32 {
    ctx.movement
        .armies
        .iter()
        .filter_map(|id| ctx.movement.remaining.get(id))
        .min()
        .copied()
        .unwrap_or(0)
}

/// An army may only take recruits while it stands on land you hold.
fn can_recruit(campaign: &VisibleCampaign, army: &Army) -> bool {
    campaign.player_turn
        && campaign
            .world
            .site(army.site)
            .is_some_and(|site| site.controller == Some(campaign.player))
}

fn draw_cards(
    ctx: &Context<'_>,
    campaign: &VisibleCampaign,
    army: &Army,
    dock: &dock::Dock,
) -> Option<UiAction> {
    let active = ctx.state.overlay == Overlay::None;
    for (index, slot) in army.slots.iter().enumerate() {
        let card = dock.card(index);
        dock::card_frame(card);
        if let Some(member) = slot.and_then(|id| army::formation(campaign, id)) {
            draw_member(ctx, campaign, member, card);
            if active && tapped(ctx, card) {
                return Some(UiAction::OpenArmies(army.site));
            }
        } else if can_recruit(campaign, army) {
            if dock::add_card(ctx, card, "recruit", true) {
                return Some(UiAction::ContextRecruitArmy(army.id));
            }
        } else {
            let label = ctx.text("card_empty");
            dock::fitted(ctx, &label, card.center() + vec2(0.0, 5.0), card.w, MUTED);
        }
    }
    None
}

fn draw_member(ctx: &Context<'_>, campaign: &VisibleCampaign, member: &Formation, card: Rect) {
    let person = army::first_member(campaign, member);
    let troop = ctx.text(army::troop_key(member.kind));
    let size = (card.h - 68.0).min(card.w - 8.0);
    let frame = Rect::new(
        card.x + (card.w - size) * 0.5,
        card.y + (card.h - 64.0 - size) * 0.5,
        size,
        size,
    );
    if let Some(person) = person {
        portraits::draw(
            ctx.portraits,
            Some(&person.appearance),
            Some(person.age_years(campaign.completed_rounds)),
            ctx.household_rules.service_minimum_age_years,
            frame,
        );
        if matches!(person.status, PersonStatus::Wounded { .. }) {
            wound_mark(vec2(card.right() - 14.0, card.y + 14.0));
        }
    } else {
        centered(
            ctx,
            &troop.chars().take(1).collect::<String>(),
            frame.center() + vec2(0.0, size * 0.2),
            size * 0.6,
            MUTED,
        );
    }
    let middle = card.center().x;
    let name = person.map_or_else(|| ctx.text("card_troops"), |person| person.name.clone());
    dock::fitted(
        ctx,
        &name,
        vec2(middle, card.bottom() - 46.0),
        card.w,
        CREAM,
    );
    dock::fitted(
        ctx,
        &troop,
        vec2(middle, card.bottom() - 27.0),
        card.w,
        MUTED,
    );
    let fill = if member.headcount * 2 < member.capacity {
        Color::new(0.58, 0.27, 0.20, 1.0)
    } else {
        Color::new(0.28, 0.42, 0.30, 1.0)
    };
    dock::meter(ctx, card, member.headcount, member.capacity, fill);
}

fn wound_mark(at: Vec2) {
    draw_circle(at.x, at.y, 9.0, Color::new(0.62, 0.18, 0.15, 1.0));
    draw_rectangle(at.x - 6.0, at.y - 1.5, 12.0, 3.0, CREAM);
    draw_rectangle(at.x - 1.5, at.y - 6.0, 3.0, 12.0, CREAM);
}

fn draw_actions(
    ctx: &Context<'_>,
    campaign: &VisibleCampaign,
    army: &Army,
    dock: &dock::Dock,
) -> Option<UiAction> {
    let is_open = army.first_empty_slot().is_some();
    let entries = vec![
        (
            ctx.text("army_march"),
            UiAction::ToggleMarch,
            campaign.player_turn,
        ),
        (
            ctx.text("recruit"),
            UiAction::ContextRecruitArmy(army.id),
            can_recruit(campaign, army) && is_open,
        ),
        (
            ctx.text("army_details"),
            UiAction::OpenArmies(army.site),
            true,
        ),
    ];
    let action = dock::actions(ctx, dock, entries);
    if ctx.movement.marching {
        let target = dock.action(0);
        draw_rectangle_lines(target.x, target.y, target.w, target.h, 3.0, CREAM);
    }
    action
}

fn order_buttons(ctx: &Context<'_>, campaign: &VisibleCampaign) -> Vec<(String, UiAction, bool)> {
    let mut buttons = Vec::new();
    let movement = ctx.movement;
    if let Some(preview) = &movement.preview {
        let threat = campaign
            .threats
            .iter()
            .find(|threat| Some(threat.site) == movement.destination);
        if let Some(faction) = peaceful_border(ctx, preview) {
            let action = UiAction::OpenKingdom(Some(faction.id));
            buttons.push((ctx.text("kingdom"), action, true));
        } else if let Some(threat) = threat.filter(|_| preview.reachable_steps == 0) {
            let action = UiAction::OpenThreat(threat.id);
            buttons.push((ctx.text("clear_threat"), action, true));
        }
    }
    if movement.preview.is_some() || movement.planned_destination.is_some() {
        buttons.push((ctx.text("route_review"), UiAction::ReviewMove, true));
    }
    if movement.planned_destination.is_some() {
        if let Some(army) = movement.armies.first() {
            let action = UiAction::CancelMovementPlan(*army);
            let label = ctx.text("cancel_movement_plan");
            buttons.push((label, action, campaign.player_turn));
        }
    }
    if movement.remaining.len() > 1 {
        buttons.push((ctx.text("map_move_group"), UiAction::EditMoveGroup, true));
    }
    if let Some(next) = next_army(ctx, campaign) {
        buttons.push(next);
    }
    if let Some(region) = order_region(movement, ctx.navigation, &campaign.world) {
        let action = UiAction::EnterRegion(region);
        buttons.push((ctx.text("enter_region"), action, true));
    }
    buttons
}

fn next_army(ctx: &Context<'_>, campaign: &VisibleCampaign) -> Option<(String, UiAction, bool)> {
    let ids =
        ctx.navigation
            .armies_at_selection(&campaign.world, ctx.movement.site?, &campaign.armies);
    if ids.len() < 2 {
        return None;
    }
    let current = ids
        .iter()
        .position(|id| ctx.movement.armies.first() == Some(id))
        .unwrap_or(0);
    Some((
        format!("{} {}/{}", ctx.text("next"), current + 1, ids.len()),
        UiAction::BeginMove(ids[(current + 1) % ids.len()]),
        true,
    ))
}

fn order_text(ctx: &Context<'_>, campaign: &VisibleCampaign) -> (String, Color) {
    let movement = ctx.movement;
    let site_name = |id| {
        campaign
            .world
            .site(id)
            .map(|site| site.name.clone())
            .unwrap_or_default()
    };
    if !movement.status.is_empty() {
        return (movement.status.clone(), dock::WARNING);
    }
    if let Some(preview) = &movement.preview {
        let color = if preview.can_confirm() {
            CREAM
        } else {
            dock::WARNING
        };
        return (
            format!(
                "{}  ·  {}: {}  ·  {}",
                movement.destination.map(site_name).unwrap_or_default(),
                ctx.text("route_cost"),
                preview.total_cost,
                route_consequence(ctx, preview)
            ),
            color,
        );
    }
    if movement.marching {
        return (ctx.text("march_pick"), BRASS);
    }
    if let Some(destination) = movement.planned_destination {
        let steps = campaign
            .movement_plans
            .iter()
            .find(|plan| {
                plan.armies
                    .iter()
                    .any(|army| movement.armies.contains(army))
            })
            .map_or(0, |plan| plan.path.len().saturating_sub(1));
        return (
            ctx.text("move_planned_destination")
                .replace("{site}", &site_name(destination))
                .replace("{steps}", &steps.to_string()),
            CREAM,
        );
    }
    let key = if remaining(ctx) == 0 {
        "map_move_exhausted"
    } else if movement.is_touch {
        "map_pick_destination"
    } else {
        "map_pick_destination_mouse"
    };
    (ctx.text(key), CREAM)
}
