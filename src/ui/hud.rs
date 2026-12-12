//! The campaign's fixed controls: one top bar and one corner cluster.
//!
//! Every rectangle here is used for both drawing and hit-testing.

use super::{
    components::*,
    world::{self, MapMode, MapReading},
    Context, UiAction,
};
use kestrum::{
    navigation::MapScope,
    scenery::Crest,
    state::{Campaign, Overlay},
};
use macroquad::prelude::*;
use macroquad_toolkit::{colors::with_alpha, ui::truncate_text_to_width_ex};

/// Width of the notification and Attention columns at the map's edges.
pub(super) const EDGE: f32 = 56.0;
const MARGIN: f32 = 12.0;
const CLUSTER_WIDTH: f32 = 224.0;
const ROW: f32 = 48.0;
const GAP: f32 = 8.0;
const LOSS: Color = Color::new(0.96, 0.58, 0.43, 1.0);
const GAIN: Color = Color::new(0.66, 0.82, 0.58, 1.0);

/// Small canvases trade some chrome for map.
pub(super) fn is_compact(map: Rect) -> bool {
    map.h < 932.0
}

pub(super) fn bar_bounds(map: Rect) -> Rect {
    Rect::new(0.0, 0.0, map.w, if is_compact(map) { 48.0 } else { 56.0 })
}

/// The first row available to anything that hangs below the top bar.
pub(super) fn content_top(map: Rect) -> f32 {
    bar_bounds(map).bottom() + GAP
}

fn menu_bounds(map: Rect) -> Rect {
    Rect::new(4.0, 0.0, 136.0, bar_bounds(map).h)
}

fn country_map_bounds(map: Rect) -> Rect {
    Rect::new(148.0, 0.0, 186.0, bar_bounds(map).h)
}

/// Where the selected army or settlement is shown.
pub(super) fn dock_bounds(map: Rect) -> Rect {
    let left = EDGE + GAP;
    let right = cluster_bounds(map).x - 18.0;
    let width = (right - left).min(1180.0);
    let height = if is_compact(map) { 150.0 } else { 184.0 };
    let x = ((map.w - width) * 0.5).clamp(left, right - width);
    Rect::new(x, map.h - height - MARGIN, width, height)
}

pub(super) fn cluster_bounds(map: Rect) -> Rect {
    let height = EDGE + (ROW + GAP) * 3.0;
    Rect::new(
        map.w - CLUSTER_WIDTH - MARGIN,
        map.h - height - MARGIN,
        CLUSTER_WIDTH,
        height,
    )
}

/// One cell of a row of four; rows count down from the top of the cluster.
fn cells(map: Rect, row: usize) -> [Rect; 4] {
    let cluster = cluster_bounds(map);
    let width = (cluster.w - GAP * 3.0) / 4.0;
    std::array::from_fn(|index| {
        Rect::new(
            cluster.x + index as f32 * (width + GAP),
            cluster.y + row as f32 * (ROW + GAP),
            width,
            ROW,
        )
    })
}

fn overview_bounds(map: Rect) -> Rect {
    let cluster = cluster_bounds(map);
    Rect::new(cluster.x, cluster.y + ROW + GAP, cluster.w, ROW)
}

/// Zoom out, zoom in, recenter and map key.
fn view_bounds(map: Rect) -> [Rect; 4] {
    cells(map, 2)
}

fn end_turn_bounds(map: Rect) -> Rect {
    let cluster = cluster_bounds(map);
    Rect::new(cluster.x, cluster.bottom() - EDGE, cluster.w, EDGE)
}

/// While rivals act, End Turn's place holds Pause or Resume beside Step.
fn rival_bounds(map: Rect) -> [Rect; 2] {
    let whole = end_turn_bounds(map);
    [
        Rect::new(whole.x, whole.y, 132.0, whole.h),
        Rect::new(whole.x + 140.0, whole.y, whole.w - 140.0, whole.h),
    ]
}

/// Areas the map must not label, mark or pick through.
pub(super) fn reserved(map: Rect, reading: MapReading) -> Vec<Rect> {
    let mut areas = vec![bar_bounds(map), cluster_bounds(map)];
    areas.extend(world::legend_bounds(map, reading));
    areas
}

fn contains(point: Vec2, map: Rect) -> bool {
    [bar_bounds(map), cluster_bounds(map)]
        .iter()
        .any(|rect| rect.contains(point))
}

pub(super) fn draw(ctx: &Context<'_>) -> Option<UiAction> {
    bar(ctx).or_else(|| cluster(ctx))
}

fn bar(ctx: &Context<'_>) -> Option<UiAction> {
    let map = ctx.view.bounds();
    let bar = bar_bounds(map);
    let active = ctx.state.overlay == Overlay::None;
    draw_rectangle(bar.x, bar.y, bar.w, bar.h, with_alpha(INK, 0.95));
    draw_line(0.0, bar.h, bar.w, bar.h, 1.0, BRASS);
    let baseline = bar.h * 0.5 + 7.0;

    let menu = menu_bounds(map);
    let opens_menu = button(ctx, menu, "", active, false);
    emblem(vec2(menu.x + 30.0, bar.h * 0.5), 16.0);
    text(
        ctx,
        &ctx.text("menu"),
        vec2(menu.x + 60.0, baseline),
        21.0,
        CREAM,
    );
    if opens_menu {
        return Some(UiAction::Open(Overlay::Menu));
    }

    let mut x = menu.right() + 20.0;
    if matches!(ctx.navigation.scope(), MapScope::Region(_)) {
        let back = country_map_bounds(map);
        if button(ctx, back, &ctx.text("world_map"), active, true) {
            return Some(UiAction::WorldMap);
        }
        x = back.right() + 20.0;
    }
    let date_left = date(ctx, bar);
    resources(ctx, x, date_left - 20.0, baseline);
    None
}

/// Season and acting kingdom, right-aligned. Returns the text's left edge.
fn date(ctx: &Context<'_>, bar: Rect) -> f32 {
    let Some(campaign) = ctx.state.campaign.as_ref() else {
        return bar.w;
    };
    let season = format!(
        "{}  /  {} {}",
        ctx.game_text.seasons[campaign.season_index()],
        ctx.text("year"),
        campaign.year(ctx.data.start_year)
    );
    let status = ctx.campaign_view.map_or_else(
        || ctx.text("legacy_phase"),
        |view| {
            let name = if view
                .factions
                .iter()
                .any(|faction| faction.id == view.active_faction)
            {
                view.active_faction_name.clone()
            } else {
                ctx.text("map_unknown_kingdom")
            };
            let round = format!("{} {}", ctx.text("round"), campaign.display_turn());
            if view.player_turn {
                format!("{round}  ·  {name}")
            } else {
                let phase = ctx.text(if view.npc_paused {
                    "npc_paused"
                } else {
                    "npc_phase"
                });
                format!("{name}  ·  {phase}")
            }
        },
    );
    let status = truncate_text_to_width_ex(&status, 340.0, ctx.body_font(), 16.0);
    let right = bar.w - 16.0;
    let season_width = measure_text(&season, ctx.font(), 20, 1.0).width;
    let status_width = measure_text(&status, ctx.body_font(), 16, 1.0).width;
    let middle = bar.h * 0.5;
    text(
        ctx,
        &season,
        vec2(right - season_width, middle - 3.0),
        20.0,
        CREAM,
    );
    body(
        ctx,
        &status,
        vec2(right - status_width, middle + 17.0),
        16.0,
        MUTED,
    );
    right - season_width.max(status_width)
}

/// Stocks, each with what last season actually added or cost.
fn resources(ctx: &Context<'_>, left: f32, right: f32, baseline: f32) {
    let Some(faction) = ctx.campaign_view.and_then(|view| {
        view.factions
            .iter()
            .find(|faction| faction.id == view.observer)
    }) else {
        return;
    };
    let Some(stock) = faction.resources else {
        return;
    };
    let receipt = faction.last_economy.as_ref();
    let recovery = receipt.map_or(0, |receipt| {
        faction
            .last_recovery
            .as_ref()
            .filter(|recovery| recovery.completed_rounds == receipt.completed_rounds)
            .map_or(0, |recovery| recovery.gold_spent)
    });
    let mut x = left;
    for (key, amount, net) in [
        (
            "gold",
            stock.gold,
            receipt.map(|it| it.income.gold - it.upkeep_paid - recovery),
        ),
        ("wood", stock.wood, receipt.map(|it| it.income.wood)),
        ("stone", stock.stone, receipt.map(|it| it.income.stone)),
    ] {
        let label = format!("{} {amount}", ctx.text(key));
        body(ctx, &label, vec2(x, baseline), 20.0, CREAM);
        x += measure_text(&label, ctx.body_font(), 20, 1.0).width + 8.0;
        if let Some(net) = net {
            let change = format!("{net:+}");
            let color = if net < 0 { LOSS } else { GAIN };
            body(ctx, &change, vec2(x, baseline), 17.0, color);
            x += measure_text(&change, ctx.body_font(), 17, 1.0).width;
        }
        x += 24.0;
    }
    if let Some(receipt) = receipt.filter(|receipt| receipt.shortfall > 0) {
        let unpaid = format!("{} {}", ctx.text("map_shortfall"), receipt.shortfall);
        let unpaid =
            truncate_text_to_width_ex(&unpaid, (right - x).max(0.0), ctx.body_font(), 18.0);
        body(ctx, &unpaid, vec2(x, baseline), 18.0, LOSS);
    }
}

fn cluster(ctx: &Context<'_>) -> Option<UiAction> {
    let map = ctx.view.bounds();
    let active = ctx.state.overlay == Overlay::None;
    let back = cluster_bounds(map);
    draw_rectangle(
        back.x - 6.0,
        back.y - 6.0,
        back.w + 12.0,
        back.h + 12.0,
        with_alpha(INK, 0.86),
    );
    world::draw_legend(ctx);
    if let Some(action) = modes(ctx, map, active) {
        return Some(action);
    }
    let overview = ctx.text(if ctx.view.overview_active() {
        "map_return_view"
    } else {
        "map_overview"
    });
    if button(ctx, overview_bounds(map), &overview, active, false) {
        return Some(UiAction::Overview);
    }
    let [zoom_out, zoom_in, recenter, map_key] = view_bounds(map);
    for (rect, key, action) in [
        (zoom_out, "zoom_out", UiAction::Zoom(1.0 / 1.25)),
        (zoom_in, "zoom_in", UiAction::Zoom(1.25)),
        (map_key, "map_key_short", UiAction::MapKey),
    ] {
        if button(ctx, rect, &ctx.text(key), active, false) {
            return Some(action);
        }
    }
    if button(ctx, recenter, "", active, false) {
        return Some(UiAction::Recenter);
    }
    let at = recenter.center();
    draw_circle_lines(at.x, at.y, 10.0, 2.0, CREAM);
    draw_circle(at.x, at.y, 3.0, CREAM);
    for way in [
        vec2(1.0, 0.0),
        vec2(-1.0, 0.0),
        vec2(0.0, 1.0),
        vec2(0.0, -1.0),
    ] {
        let (from, to) = (at + way * 8.0, at + way * 16.0);
        draw_line(from.x, from.y, to.x, to.y, 2.0, CREAM);
    }
    phase(ctx, map, active)
}

/// Terrain, Political, Supply and Military; the chosen one is outlined.
fn modes(ctx: &Context<'_>, map: Rect, active: bool) -> Option<UiAction> {
    for (rect, mode) in cells(map, 0).into_iter().zip(MapMode::ALL) {
        let tapped = button(ctx, rect, "", active, ctx.reading.mode == mode);
        let at = rect.center();
        let crest = match mode {
            MapMode::Terrain => None,
            MapMode::Political => Some(Crest::Banner),
            MapMode::Supply => Some(Crest::Linked),
            MapMode::Military => Some(Crest::Swords),
        };
        if let Some(crest) = crest {
            let half = if mode == MapMode::Supply { 18.0 } else { 13.0 };
            let sign = Rect::new(at.x - half, at.y - half, half * 2.0, half * 2.0);
            ctx.scenery.crest(crest, sign, CREAM);
        } else {
            let peak = |x: f32, height: f32, half: f32, color: Color| {
                let foot = at + vec2(x, 11.0);
                let top = foot - vec2(0.0, height);
                draw_triangle(top, foot - vec2(half, 0.0), foot + vec2(half, 0.0), color);
            };
            peak(6.0, 15.0, 10.0, MUTED);
            peak(-4.0, 22.0, 12.0, CREAM);
        }
        if tapped {
            return Some(UiAction::SetMapMode(mode));
        }
    }
    None
}

fn phase(ctx: &Context<'_>, map: Rect, active: bool) -> Option<UiAction> {
    let view = ctx.campaign_view?;
    let whole = end_turn_bounds(map);
    if let Some(kingdom) = ctx.kingdom.data.as_ref() {
        if kingdom.ending.is_some() {
            return None;
        }
        if !kingdom.incoming_offers.is_empty() || !kingdom.pending_defeats.is_empty() {
            return button(ctx, whole, &ctx.text("kingdom_decision"), active, true)
                .then_some(UiAction::OpenKingdom(None));
        }
    }
    if view.player_turn {
        return button(ctx, whole, &ctx.text("end_turn"), active, true)
            .then_some(UiAction::EndTurn);
    }
    let [pause, step] = rival_bounds(map);
    let key = if view.npc_paused {
        "resume_npcs"
    } else {
        "pause_npcs"
    };
    if button(ctx, pause, &ctx.text(key), active, true) {
        return Some(UiAction::PauseNpcs(!view.npc_paused));
    }
    button(
        ctx,
        step,
        &ctx.text("step_npc"),
        active && view.npc_paused,
        false,
    )
    .then_some(UiAction::StepNpc)
}

/// Whether a press belongs to the fixed controls or the open panel.
pub fn map_controls_contain(
    point: Vec2,
    navigation: &kestrum::navigation::MapNavigation,
    campaign: Option<&Campaign>,
    view: &kestrum::navigation::MapView,
    movement: &super::MoveView,
    hide_panel: bool,
    is_side_card: bool,
) -> bool {
    let campaign = campaign.and_then(Campaign::strategic);
    let observed = campaign.is_some_and(|campaign| campaign.is_observer());
    let on_frame = if observed {
        matches!(navigation.scope(), MapScope::Region(_)) && world::WORLD_MAP.contains(point)
    } else {
        contains(point, view.bounds())
    };
    on_frame
        || (!hide_panel
            && campaign
                .and_then(|campaign| {
                    if movement.stage == super::MoveStage::Map {
                        Some(super::movement_panel_bounds(view))
                    } else {
                        super::selection_bounds(navigation, &campaign.world, view, is_side_card)
                    }
                })
                .is_some_and(|rect| rect.contains(point)))
}
