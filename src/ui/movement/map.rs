//! One compact order card leaves the atlas available throughout a move.

use super::*;
use crate::ui::selection::{compact_map_panel, map_panel_bounds};
use kestrum::{
    navigation::{MapNavigation, MapScope, MapView},
    state::{military::ArmyId, world::CampaignWorld, Overlay},
};

pub fn panel_bounds(
    movement: &MoveView,
    navigation: &MapNavigation,
    world: &CampaignWorld,
    view: &MapView,
) -> Rect {
    let origin = movement.site.and_then(|id| world.site(id));
    let position = origin.and_then(|site| match navigation.scope() {
        MapScope::World => world.marker(site.marker).map(|marker| marker.position),
        MapScope::Region(region) => world.region_site_position(region, site.id),
    });
    let map = view.bounds();
    let target_on_right =
        position.is_none_or(|position| view.project_normalized(position).x >= map.w * 0.5);
    let choosing_region = matches!(navigation.selection(), Some(kestrum::navigation::MapSelection::Marker(id))
        if world.is_region_available(id));
    let region = order_region(movement, navigation, world);
    let height = if movement.preview.is_some()
        || movement.planned_destination.is_some()
        || choosing_region
    {
        480.0
    } else {
        390.0
    };
    let has_recruit_action = movement.armies.len() == 1 && movement.remaining.len() <= 1;
    map_panel_bounds(
        map,
        target_on_right,
        height
            + if region.is_some() { 56.0 } else { 0.0 }
            + if has_recruit_action { 56.0 } else { 0.0 },
    )
}

fn order_region(
    movement: &MoveView,
    navigation: &MapNavigation,
    world: &CampaignWorld,
) -> Option<kestrum::data::world::MarkerId> {
    if navigation.scope() != MapScope::World {
        return None;
    }
    let selected = match navigation.selection() {
        Some(kestrum::navigation::MapSelection::Marker(id)) if world.is_region_available(id) => {
            Some(id)
        }
        _ => None,
    };
    selected.or_else(|| {
        let region = world.site(movement.site?)?.marker;
        world.is_region_available(region).then_some(region)
    })
}

pub fn draw_map_overlay(ctx: &Context<'_>) -> Option<UiAction> {
    let campaign = ctx.campaign_view?;
    let rect = panel_bounds(ctx.movement, ctx.navigation, &campaign.world, ctx.view);
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, INK);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.0, BRASS);
    if let Some(action) = draw_army_heading(ctx, rect) {
        return Some(action);
    }
    let action = if let Some(preview) = &ctx.movement.preview {
        draw_route_preview(ctx, rect, preview)
    } else {
        draw_pick_destination(ctx, rect)
    };
    action.or_else(|| draw_order_controls(ctx, rect))
}

fn draw_army_heading(ctx: &Context<'_>, rect: Rect) -> Option<UiAction> {
    let campaign = ctx.campaign_view?;
    let x = rect.x + 16.0;
    let width = rect.w - 32.0;
    let active = ctx.state.overlay == Overlay::None;
    let army = campaign
        .armies
        .iter()
        .find(|army| ctx.movement.armies.contains(&army.id));
    let title = if ctx.movement.armies.len() == 1 {
        army.map(|army| army.name.clone()).unwrap_or_default()
    } else {
        format!(
            "{}: {}",
            ctx.text("selected_armies"),
            ctx.movement.armies.len()
        )
    };
    let ids =
        ctx.navigation
            .armies_at_selection(&campaign.world, ctx.movement.site?, &campaign.armies);
    let multiple = ids.len() > 1;
    lines(
        ctx,
        &title,
        vec2(x, rect.y + 32.0),
        width - if multiple { 142.0 } else { 60.0 },
        2,
        CREAM,
    );
    if multiple
        && button(
            ctx,
            Rect::new(rect.right() - 146.0, rect.y + 8.0, 74.0, 48.0),
            &ctx.text("next"),
            active,
            false,
        )
    {
        let current = ids
            .iter()
            .position(|id| ctx.movement.armies.first() == Some(id))
            .unwrap_or(0);
        return Some(UiAction::BeginMove(ids[(current + 1) % ids.len()]));
    }
    if button(
        ctx,
        Rect::new(rect.right() - 64.0, rect.y + 8.0, 48.0, 48.0),
        "×",
        active,
        false,
    ) {
        return Some(UiAction::CancelMove);
    }
    let remaining = movement_remaining(ctx);
    body(
        ctx,
        &format!("{}: {remaining}", ctx.text("movement_left")),
        vec2(x, rect.y + 88.0),
        20.0,
        BRASS,
    );
    if let Some(site) = ctx.movement.site.and_then(|id| campaign.world.site(id)) {
        lines(ctx, &site.name, vec2(x, rect.y + 117.0), width, 1, MUTED);
    }
    None
}

fn movement_remaining(ctx: &Context<'_>) -> u32 {
    ctx.movement
        .armies
        .iter()
        .filter_map(|id| ctx.movement.remaining.get(id))
        .min()
        .copied()
        .unwrap_or(0)
}

fn draw_route_preview(
    ctx: &Context<'_>,
    rect: Rect,
    preview: &MovementPreview,
) -> Option<UiAction> {
    let campaign = ctx.campaign_view?;
    let x = rect.x + 16.0;
    let width = rect.w - 32.0;
    let active = ctx.state.overlay == Overlay::None;
    let compact = compact_map_panel(ctx.view.bounds());
    let name = ctx
        .movement
        .destination
        .and_then(|id| campaign.world.site(id))
        .map(|site| site.name.as_str())
        .unwrap_or_default();
    lines(
        ctx,
        name,
        vec2(x, rect.y + if compact { 145.0 } else { 160.0 }),
        width,
        2,
        CREAM,
    );
    body(
        ctx,
        &format!("{}: {}", ctx.text("route_cost"), preview.total_cost),
        vec2(x, rect.y + if compact { 191.0 } else { 216.0 }),
        20.0,
        BRASS,
    );
    draw_route_consequence(ctx, rect, preview);
    let threat = campaign
        .threats
        .iter()
        .find(|threat| Some(threat.site) == ctx.movement.destination);
    let primary = if let Some(faction) = peaceful_border(ctx, preview) {
        Some(("kingdom", UiAction::OpenKingdom(Some(faction.id))))
    } else if preview.reachable_steps == 0 {
        threat.map(|threat| ("clear_threat", UiAction::OpenThreat(threat.id)))
    } else {
        None
    };
    if button(
        ctx,
        Rect::new(x, rect.y + if compact { 292.0 } else { 326.0 }, width, 48.0),
        &ctx.text(primary.map_or("confirm_move", |(key, _)| key)),
        active && campaign.player_turn && (preview.can_confirm() || primary.is_some()),
        true,
    ) {
        return Some(primary.map_or(UiAction::ConfirmMove, |(_, action)| action));
    }
    None
}

fn draw_route_consequence(ctx: &Context<'_>, rect: Rect, preview: &MovementPreview) {
    let Some(campaign) = ctx.campaign_view else {
        return;
    };
    let x = rect.x + 16.0;
    let width = rect.w - 32.0;
    let compact = compact_map_panel(ctx.view.bounds());
    let consequence = if ctx.movement.status.is_empty() {
        route_consequence(ctx, preview)
    } else {
        ctx.movement.status.clone()
    };
    let origin_region = ctx
        .movement
        .site
        .and_then(|site| campaign.world.site(site))
        .map(|site| site.marker);
    let exit_cost: u32 = if ctx.navigation.scope() == MapScope::World {
        preview
            .steps
            .iter()
            .position(|step| {
                origin_region
                    .and_then(|region| campaign.world.entrance(region, step.route))
                    .is_some()
            })
            .map(|crossing| preview.steps[..crossing].iter().map(|step| step.cost).sum())
            .unwrap_or(0)
    } else {
        0
    };
    if exit_cost > 0 {
        body(
            ctx,
            &ctx.text("map_region_exit_cost")
                .replace("{cost}", &exit_cost.to_string()),
            vec2(x, rect.y + if compact { 218.0 } else { 243.0 }),
            16.0,
            MUTED,
        );
    }
    lines(
        ctx,
        &consequence,
        vec2(
            x,
            rect.y + if compact { 226.0 } else { 245.0 } + if exit_cost > 0 { 20.0 } else { 0.0 },
        ),
        width,
        if compact && exit_cost > 0 { 2 } else { 3 },
        CREAM,
    );
}

fn draw_pick_destination(ctx: &Context<'_>, rect: Rect) -> Option<UiAction> {
    let campaign = ctx.campaign_view?;
    let x = rect.x + 16.0;
    let width = rect.w - 32.0;
    let active = ctx.state.overlay == Overlay::None;
    let compact = compact_map_panel(ctx.view.bounds());
    let remaining = movement_remaining(ctx);
    let label = if let Some(destination) = ctx.movement.planned_destination {
        let name = campaign
            .world
            .site(destination)
            .map(|site| site.name.as_str())
            .unwrap_or_default();
        let steps = campaign
            .movement_plans
            .iter()
            .find(|plan| {
                plan.armies
                    .iter()
                    .any(|army| ctx.movement.armies.contains(army))
            })
            .map_or(0, |plan| plan.path.len().saturating_sub(1));
        let planned = ctx
            .text("move_planned_destination")
            .replace("{site}", name)
            .replace("{steps}", &steps.to_string());
        if ctx
            .movement
            .armies
            .iter()
            .any(|id| !campaign.supplied_armies.contains(id))
        {
            format!("{}\n{planned}", ctx.text("map_army_supply_cutoff"))
        } else {
            planned
        }
    } else if ctx.movement.status.is_empty() {
        let instruction = ctx.text(if remaining == 0 {
            "map_move_exhausted"
        } else if order_region(ctx.movement, ctx.navigation, &campaign.world).is_some() {
            "map_move_in_region"
        } else {
            "map_pick_destination"
        });
        if ctx
            .movement
            .armies
            .iter()
            .any(|id| !campaign.supplied_armies.contains(id))
        {
            format!("{}\n{instruction}", ctx.text("map_army_supply_cutoff"))
        } else {
            instruction
        }
    } else {
        ctx.movement.status.clone()
    };
    lines(ctx, &label, vec2(x, rect.y + 165.0), width, 6, CREAM);
    if ctx.movement.planned_destination.is_some() {
        if button(
            ctx,
            Rect::new(x, rect.y + if compact { 292.0 } else { 326.0 }, width, 48.0),
            &ctx.text("cancel_movement_plan"),
            active && campaign.player_turn,
            false,
        ) {
            return campaign
                .movement_plans
                .iter()
                .find(|plan| {
                    plan.armies
                        .iter()
                        .any(|army| ctx.movement.armies.contains(army))
                })
                .and_then(|plan| plan.armies.first())
                .copied()
                .map(UiAction::CancelMovementPlan);
        }
        return None;
    }
    None
}

fn draw_order_controls(ctx: &Context<'_>, rect: Rect) -> Option<UiAction> {
    let x = rect.x + 16.0;
    let active = ctx.state.overlay == Overlay::None;
    let secondary = if ctx.movement.preview.is_some() || ctx.movement.planned_destination.is_some()
    {
        ("route_review", UiAction::ReviewMove)
    } else {
        ("map_army_details", UiAction::OpenArmies(ctx.movement.site?))
    };
    let region = ctx
        .campaign_view
        .and_then(|campaign| order_region(ctx.movement, ctx.navigation, &campaign.world));
    let has_recruit_action = ctx.movement.armies.len() == 1 && ctx.movement.remaining.len() <= 1;
    let compact_region = region.is_some() && compact_map_panel(ctx.view.bounds());
    let secondary_y = rect.bottom()
        - if compact_region {
            119.0
        } else {
            (if region.is_some() { 146.0 } else { 90.0 })
                + if has_recruit_action { 8.0 } else { 0.0 }
        };
    if button(
        ctx,
        Rect::new(x, secondary_y, 158.0, 48.0),
        &ctx.text(secondary.0),
        active,
        false,
    ) {
        return Some(secondary.1);
    }
    if ctx.movement.remaining.len() > 1 {
        if button(
            ctx,
            Rect::new(x + 168.0, secondary_y, 158.0, 48.0),
            &ctx.text("map_move_group"),
            active,
            false,
        ) {
            return Some(UiAction::EditMoveGroup);
        }
    } else if let Some(army) = ctx.movement.armies.first().copied() {
        if let Some(action) = recruit_into_selected_army(ctx, x, secondary_y, army, !compact_region)
        {
            return Some(action);
        }
    }
    if let Some(region) = region {
        if button(
            ctx,
            Rect::new(
                x,
                rect.bottom()
                    - if compact_region {
                        61.0
                    } else if has_recruit_action {
                        48.0
                    } else {
                        90.0
                    },
                rect.w - 32.0,
                48.0,
            ),
            &ctx.text("enter_region"),
            active,
            ctx.movement.preview.is_none() && ctx.movement.planned_destination.is_none(),
        ) {
            return Some(UiAction::EnterRegion(region));
        }
    }
    None
}

fn recruit_into_selected_army(
    ctx: &Context<'_>,
    x: f32,
    y: f32,
    army: ArmyId,
    show_detail: bool,
) -> Option<UiAction> {
    let campaign = ctx.campaign_view?;
    let can_recruit = ctx.movement.site.is_some_and(|site| {
        campaign
            .world
            .site(site)
            .is_some_and(|site| site.controller == Some(campaign.player))
    });
    if button(
        ctx,
        Rect::new(x + 168.0, y, 158.0, 48.0),
        &ctx.text("recruit"),
        ctx.state.overlay == Overlay::None && campaign.player_turn && can_recruit,
        false,
    ) {
        return Some(UiAction::ContextRecruitArmy(army));
    }
    if !show_detail {
        return None;
    }
    let detail = if !can_recruit {
        Some(ctx.text("recruit_site_required"))
    } else {
        ctx.movement.preview.as_ref().map(|preview| {
            ctx.text(if preview.supplied_after {
                "map_supply_connected"
            } else {
                "map_supply_cutoff"
            })
        })
    };
    if let Some(detail) = detail {
        lines(ctx, &detail, vec2(x + 168.0, y + 52.0), 158.0, 2, MUTED);
    }
    None
}
