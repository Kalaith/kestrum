//! Attention: conditions that are true now, collapsed at the map's right edge.

use super::{components::*, Context, UiAction};
use kestrum::engine::{AttentionKind, AttentionTarget};
use macroquad::prelude::*;
use macroquad_toolkit::{colors::with_alpha, ui::truncate_text_to_width_ex};

const ROWS: usize = 3;

const LIST_WIDTH: f32 = 324.0;

fn attention_button(map: Rect) -> Rect {
    Rect::new(
        map.w - super::hud::EDGE,
        super::hud::content_top(map),
        super::hud::EDGE,
        super::hud::EDGE,
    )
}

#[derive(Debug, Clone, Default)]
pub struct OverviewView {
    pub expanded: bool,
    pub page: usize,
}

fn is_listed(view: &OverviewView, selected: bool, count: usize) -> bool {
    view.expanded && !selected && count > 0
}

fn list_bounds(map: Rect, count: usize) -> Rect {
    let button = attention_button(map);
    Rect::new(
        map.w - LIST_WIDTH,
        button.bottom() + 8.0,
        LIST_WIDTH,
        count.min(ROWS) as f32 * 52.0 + if count > ROWS { 48.0 } else { 0.0 },
    )
}

/// The whole area the collapsed icon or its open list keeps from the map.
pub fn attention_bounds(map: Rect, view: &OverviewView, selected: bool, count: usize) -> Rect {
    let button = attention_button(map);
    if is_listed(view, selected, count) {
        button.combine_with(list_bounds(map, count))
    } else {
        button
    }
}

pub fn draw(ctx: &Context<'_>) -> Option<UiAction> {
    let map = ctx.view.bounds();
    let toggle = attention_button(map);
    let overview = ctx.overview?;
    let count = overview.attention.len();
    let selected = ctx.navigation.selection().is_some()
        || ctx.movement.stage == super::MoveStage::Map
        || super::is_open_for_map(ctx);
    let active = ctx.state.overlay == kestrum::state::Overlay::None;
    draw_rectangle(
        toggle.x,
        toggle.y,
        toggle.w,
        toggle.h,
        with_alpha(INK, 0.86),
    );
    let tapped = button(ctx, toggle, "", active && count > 0, false);
    let color = if count > 0 {
        Color::new(0.96, 0.58, 0.43, 1.0)
    } else {
        MUTED
    };
    let at = toggle.center();
    draw_triangle_lines(
        at + vec2(0.0, -20.0),
        at + vec2(-19.0, 12.0),
        at + vec2(19.0, 12.0),
        2.0,
        color,
    );
    centered(ctx, "!", at + vec2(0.0, 8.0), 21.0, color);
    let label = count.min(99).to_string();
    body(
        ctx,
        &label,
        vec2(toggle.right() - 18.0, toggle.y + 17.0),
        15.0,
        CREAM,
    );
    if tapped {
        return Some(UiAction::ToggleAttention);
    }
    if !is_listed(ctx.overview_ui, selected, count) {
        return None;
    }
    let list = list_bounds(map, count);
    draw_rectangle(list.x, list.y, list.w, list.h, with_alpha(INK, 0.93));
    let pages = count.div_ceil(ROWS);
    let page = ctx.overview_ui.page.min(pages.saturating_sub(1));
    for (row, entry) in overview
        .attention
        .iter()
        .skip(page * ROWS)
        .take(ROWS)
        .enumerate()
    {
        let rect = Rect::new(list.x, list.y + row as f32 * 52.0, list.w, 52.0);
        if let Some(action) = attention_row(ctx, rect, entry) {
            return Some(action);
        }
    }
    attention_pager(ctx, list, page, pages)
}

fn attention_row(
    ctx: &Context<'_>,
    rect: Rect,
    entry: &kestrum::engine::MapAttention,
) -> Option<UiAction> {
    let view = ctx.campaign_view?;
    let key = match entry.kind {
        AttentionKind::Siege => "map_attention_siege",
        AttentionKind::HostileContact => "map_attention_contact",
        AttentionKind::LocalThreat => "map_attention_threat",
        AttentionKind::RuinRisk => "map_attention_ruin",
        AttentionKind::DeclineRisk => "map_attention_decline",
        AttentionKind::Contested => "map_attention_contested",
        AttentionKind::Occupied => "map_attention_occupied",
        AttentionKind::Unsupplied => "map_attention_unsupplied",
    };
    let name = match entry.target {
        AttentionTarget::Site(id) => view.world.site(id).map(|site| site.name.as_str()),
        AttentionTarget::Army(id) => view
            .armies
            .iter()
            .find(|army| army.id == id)
            .map(|army| army.name.as_str()),
    }
    .unwrap_or_default();
    let tapped = button(
        ctx,
        rect,
        "",
        ctx.state.overlay == kestrum::state::Overlay::None,
        false,
    );
    body(
        ctx,
        &ctx.text(key),
        vec2(rect.x + 12.0, rect.y + 20.0),
        17.0,
        BRASS,
    );
    let label = truncate_text_to_width_ex(name, rect.w - 24.0, ctx.body_font(), 18.0);
    body(ctx, &label, vec2(rect.x + 12.0, rect.y + 43.0), 18.0, CREAM);
    tapped.then_some(UiAction::FocusAttention(entry.target))
}

fn attention_pager(ctx: &Context<'_>, list: Rect, page: usize, pages: usize) -> Option<UiAction> {
    let active = ctx.state.overlay == kestrum::state::Overlay::None;
    if pages > 1 {
        let y = list.bottom() - 48.0;
        if button(
            ctx,
            Rect::new(list.x, y, 82.0, 48.0),
            &ctx.text("map_previous"),
            active && page > 0,
            false,
        ) {
            return Some(UiAction::AttentionPage(-1));
        }
        body(
            ctx,
            &format!("{}/{}", page + 1, pages),
            vec2(list.x + 142.0, y + 30.0),
            18.0,
            CREAM,
        );
        if button(
            ctx,
            Rect::new(list.right() - 82.0, y, 82.0, 48.0),
            &ctx.text("map_next"),
            active && page + 1 < pages,
            false,
        ) {
            return Some(UiAction::AttentionPage(1));
        }
    }
    None
}
