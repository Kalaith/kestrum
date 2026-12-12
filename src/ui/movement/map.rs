//! The selected army: one bottom panel, with its current order on the line above.

use super::*;
use crate::ui::{army, hud, portraits};
use kestrum::{
    engine::VisibleCampaign,
    navigation::{MapNavigation, MapScope, MapSelection, MapView},
    state::{
        military::{Army, Formation},
        people::PersonStatus,
        world::CampaignWorld,
        Overlay,
    },
};
use macroquad_toolkit::colors::with_alpha;

const ORDER_LINE: f32 = 52.0;
const ORDER_BUTTON: f32 = 130.0;
const ACTIONS: f32 = 152.0;
const WARNING: Color = Color::new(0.96, 0.58, 0.43, 1.0);

/// Everything the army panel covers, for drawing and for hit-testing.
pub fn panel_bounds(view: &MapView) -> Rect {
    let dock = hud::dock_bounds(view.bounds());
    Rect::new(dock.x, dock.y - ORDER_LINE, dock.w, dock.h + ORDER_LINE)
}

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
    let dock = hud::dock_bounds(ctx.view.bounds());
    draw_rectangle(dock.x, dock.y, dock.w, dock.h, with_alpha(INK, 0.97));
    draw_rectangle_lines(dock.x, dock.y, dock.w, dock.h, 1.0, BRASS);
    let heading = Rect::new(
        dock.x,
        dock.y,
        if hud::is_compact(ctx.view.bounds()) {
            226.0
        } else {
            272.0
        },
        dock.h,
    );
    let actions = Rect::new(dock.right() - ACTIONS - 8.0, dock.y, ACTIONS, dock.h);
    let cards = Rect::new(
        heading.right(),
        dock.y + 12.0,
        actions.x - heading.right() - 12.0,
        dock.h - 24.0,
    );
    order_line(ctx, campaign, dock)
        .or_else(|| draw_heading(ctx, campaign, army, heading))
        .or_else(|| draw_cards(ctx, campaign, army, cards))
        .or_else(|| draw_actions(ctx, campaign, army, actions))
}

fn draw_heading(
    ctx: &Context<'_>,
    campaign: &VisibleCampaign,
    army: &Army,
    rect: Rect,
) -> Option<UiAction> {
    let active = ctx.state.overlay == Overlay::None;
    let x = rect.x + 16.0;
    let width = rect.w - 28.0;
    let title = if ctx.movement.armies.len() == 1 {
        army.name.clone()
    } else {
        format!(
            "{}: {}",
            ctx.text("selected_armies"),
            ctx.movement.armies.len()
        )
    };
    let title = truncate_text_to_width_ex(&title, width - 48.0, ctx.font(), 22.0);
    text(ctx, &title, vec2(x, rect.y + 32.0), 22.0, CREAM);
    if button(
        ctx,
        Rect::new(rect.right() - 56.0, rect.y + 2.0, 48.0, 48.0),
        "×",
        active,
        false,
    ) {
        return Some(UiAction::CancelMove);
    }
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
    let step = (rect.h - 62.0) / 4.0;
    for (row, (label, color)) in [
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
            if is_supplied { MUTED } else { WARNING },
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let label = truncate_text_to_width_ex(&label, width, ctx.body_font(), 17.0);
        let y = rect.y + 68.0 + row as f32 * step;
        body(ctx, &label, vec2(x, y), 17.0, color);
    }
    None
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
    rect: Rect,
) -> Option<UiAction> {
    let active = ctx.state.overlay == Overlay::None;
    let gap = 6.0;
    let width = (rect.w - gap * (army.slots.len() - 1) as f32) / army.slots.len() as f32;
    for (index, slot) in army.slots.iter().enumerate() {
        let card = Rect::new(rect.x + index as f32 * (width + gap), rect.y, width, rect.h);
        draw_rectangle(
            card.x,
            card.y,
            card.w,
            card.h,
            Color::new(0.10, 0.17, 0.16, 1.0),
        );
        draw_rectangle_lines(card.x, card.y, card.w, card.h, 1.0, with_alpha(MUTED, 0.5));
        if let Some(member) = slot.and_then(|id| army::formation(campaign, id)) {
            draw_member(ctx, campaign, member, card);
            if active && tapped(ctx, card) {
                return Some(UiAction::OpenArmies(army.site));
            }
        } else if can_recruit(campaign, army) {
            if button(ctx, card, "", active, false) {
                return Some(UiAction::ContextRecruitArmy(army.id));
            }
            let at = card.center();
            centered(ctx, "+", at + vec2(0.0, 2.0), 32.0, BRASS);
            fitted(
                ctx,
                &ctx.text("recruit"),
                at + vec2(0.0, 26.0),
                card.w,
                MUTED,
            );
        } else {
            let label = ctx.text("card_empty");
            fitted(ctx, &label, card.center() + vec2(0.0, 5.0), card.w, MUTED);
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
    fitted(
        ctx,
        &name,
        vec2(middle, card.bottom() - 46.0),
        card.w,
        CREAM,
    );
    fitted(
        ctx,
        &troop,
        vec2(middle, card.bottom() - 27.0),
        card.w,
        MUTED,
    );
    let bar = Rect::new(card.x + 6.0, card.bottom() - 19.0, card.w - 12.0, 14.0);
    let share = member.headcount as f32 / member.capacity.max(1) as f32;
    draw_rectangle(
        bar.x,
        bar.y,
        bar.w,
        bar.h,
        Color::new(0.04, 0.07, 0.07, 1.0),
    );
    draw_rectangle(
        bar.x,
        bar.y,
        bar.w * share.clamp(0.0, 1.0),
        bar.h,
        if share < 0.5 {
            Color::new(0.58, 0.27, 0.20, 1.0)
        } else {
            Color::new(0.28, 0.42, 0.30, 1.0)
        },
    );
    let count = format!("{}/{}", member.headcount, member.capacity);
    let width = measure_text(&count, ctx.body_font(), 13, 1.0).width;
    body(
        ctx,
        &count,
        vec2(middle - width * 0.5, bar.y + 12.0),
        13.0,
        CREAM,
    );
}

fn wound_mark(at: Vec2) {
    draw_circle(at.x, at.y, 9.0, Color::new(0.62, 0.18, 0.15, 1.0));
    draw_rectangle(at.x - 6.0, at.y - 1.5, 12.0, 3.0, CREAM);
    draw_rectangle(at.x - 1.5, at.y - 6.0, 3.0, 12.0, CREAM);
}

fn fitted(ctx: &Context<'_>, label: &str, at: Vec2, width: f32, color: Color) {
    let label = truncate_text_to_width_ex(label, width - 8.0, ctx.body_font(), 14.0);
    let width = measure_text(&label, ctx.body_font(), 14, 1.0).width;
    body(ctx, &label, at - vec2(width * 0.5, 0.0), 14.0, color);
}

fn draw_actions(
    ctx: &Context<'_>,
    campaign: &VisibleCampaign,
    army: &Army,
    rect: Rect,
) -> Option<UiAction> {
    let active = ctx.state.overlay == Overlay::None;
    let step = rect.h / 3.0;
    for (row, (key, action, enabled, primary)) in [
        (
            "army_march",
            UiAction::ToggleMarch,
            campaign.player_turn,
            true,
        ),
        (
            "recruit",
            UiAction::ContextRecruitArmy(army.id),
            can_recruit(campaign, army) && army.first_empty_slot().is_some(),
            false,
        ),
        ("army_details", UiAction::OpenArmies(army.site), true, false),
    ]
    .into_iter()
    .enumerate()
    {
        let target = Rect::new(
            rect.x,
            rect.y + row as f32 * step + (step - 48.0) * 0.5,
            rect.w,
            48.0,
        );
        if button(ctx, target, &ctx.text(key), active && enabled, primary) {
            return Some(action);
        }
        if primary && ctx.movement.marching {
            draw_rectangle_lines(target.x, target.y, target.w, target.h, 3.0, CREAM);
        }
    }
    None
}

/// What this army is doing, and the few choices that belong to it right now.
fn order_line(ctx: &Context<'_>, campaign: &VisibleCampaign, dock: Rect) -> Option<UiAction> {
    let rect = Rect::new(dock.x, dock.y - ORDER_LINE, dock.w, ORDER_LINE - 4.0);
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, with_alpha(INK, 0.93));
    let active = ctx.state.overlay == Overlay::None;
    let mut x = rect.right();
    for (label, action, enabled) in order_buttons(ctx, campaign) {
        x -= ORDER_BUTTON;
        let target = Rect::new(x, rect.y, ORDER_BUTTON - 4.0, rect.h);
        if button(ctx, target, "", active && enabled, true) {
            return Some(action);
        }
        let width = measure_text(&label, ctx.body_font(), 16, 1.0).width;
        body(
            ctx,
            &label,
            target.center() + vec2(-width * 0.5, 6.0),
            16.0,
            if enabled { CREAM } else { MUTED },
        );
    }
    let (label, color) = order_text(ctx, campaign);
    let wrapped = wrap_text_ex(&label, x - rect.x - 28.0, ctx.body_font(), 16.0);
    let top = rect.y + if wrapped.len() > 1 { 20.0 } else { 30.0 };
    lines_sized(
        ctx,
        &label,
        vec2(rect.x + 16.0, top),
        x - rect.x - 28.0,
        color,
    );
    None
}

fn lines_sized(ctx: &Context<'_>, label: &str, at: Vec2, width: f32, color: Color) {
    let wrapped = wrap_text_ex(label, width, ctx.body_font(), 16.0);
    for (index, line) in wrapped.iter().take(2).enumerate() {
        let line = if index == 1 && wrapped.len() > 2 {
            truncate_text_to_width_ex(&format!("{line}…"), width, ctx.body_font(), 16.0)
        } else {
            line.clone()
        };
        body(ctx, &line, at + vec2(0.0, index as f32 * 20.0), 16.0, color);
    }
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
    // Four fit beside readable text at the smallest size.
    buttons.truncate(4);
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
        return (movement.status.clone(), WARNING);
    }
    if let Some(preview) = &movement.preview {
        let color = if preview.can_confirm() {
            CREAM
        } else {
            WARNING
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
