//! The bottom panel's shared frame: heading, cards, three actions and the line above.
//!
//! The selected army and the selected place both fill this same area.

use super::{components::*, hud, Context, UiAction};
use kestrum::{navigation::MapView, state::Overlay};
use macroquad::prelude::*;
use macroquad_toolkit::{
    colors::with_alpha,
    ui::{truncate_text_to_width_ex, wrap_text_ex},
};

pub(super) const CARDS: usize = 6;
pub(super) const CARD: Color = Color::new(0.10, 0.17, 0.16, 1.0);
pub(super) const WARNING: Color = Color::new(0.96, 0.58, 0.43, 1.0);
const CARD_GAP: f32 = 6.0;
const LINE: f32 = 52.0;
const LINE_BUTTON: f32 = 130.0;
const ACTIONS: f32 = 172.0;

/// Everything the panel covers, for drawing and for hit-testing.
pub fn panel_bounds(view: &MapView) -> Rect {
    let dock = hud::dock_bounds(view.bounds());
    Rect::new(dock.x, dock.y - LINE, dock.w, dock.h + LINE)
}

pub(super) struct Dock {
    pub heading: Rect,
    pub cards: Rect,
    pub actions: Rect,
    line: Rect,
}

impl Dock {
    pub fn new(map: Rect) -> Self {
        let dock = hud::dock_bounds(map);
        let width = if hud::is_compact(map) { 226.0 } else { 272.0 };
        let heading = Rect::new(dock.x, dock.y, width, dock.h);
        let actions = Rect::new(dock.right() - ACTIONS - 8.0, dock.y, ACTIONS, dock.h);
        Self {
            heading,
            cards: Rect::new(
                heading.right(),
                dock.y + 12.0,
                actions.x - heading.right() - 12.0,
                dock.h - 24.0,
            ),
            actions,
            line: Rect::new(dock.x, dock.y - LINE, dock.w, LINE - 4.0),
        }
    }

    pub fn card(&self, index: usize) -> Rect {
        let width = (self.cards.w - CARD_GAP * (CARDS - 1) as f32) / CARDS as f32;
        let x = self.cards.x + index as f32 * (width + CARD_GAP);
        Rect::new(x, self.cards.y, width, self.cards.h)
    }

    pub fn action(&self, row: usize) -> Rect {
        let step = self.actions.h / 3.0;
        Rect::new(
            self.actions.x,
            self.actions.y + row as f32 * step + (step - 48.0) * 0.5,
            self.actions.w,
            48.0,
        )
    }

    /// Buttons fill the line from its right end.
    pub fn line_button(&self, index: usize) -> Rect {
        let x = self.line.right() - (index + 1) as f32 * LINE_BUTTON;
        Rect::new(x, self.line.y, LINE_BUTTON - 4.0, self.line.h)
    }

    pub fn close(&self) -> Rect {
        let heading = self.heading;
        Rect::new(heading.right() - 56.0, heading.y + 2.0, 48.0, 48.0)
    }
}

pub(super) fn frame(ctx: &Context<'_>) -> Dock {
    let map = ctx.view.bounds();
    let dock = hud::dock_bounds(map);
    draw_rectangle(dock.x, dock.y, dock.w, dock.h, with_alpha(INK, 0.97));
    draw_rectangle_lines(dock.x, dock.y, dock.w, dock.h, 1.0, BRASS);
    Dock::new(map)
}

pub(super) fn heading(
    ctx: &Context<'_>,
    dock: &Dock,
    title: &str,
    rows: [(String, Color); 4],
    close: UiAction,
) -> Option<UiAction> {
    let rect = dock.heading;
    let x = rect.x + 16.0;
    let width = rect.w - 28.0;
    // Long names shrink before they are cut.
    let room = width - 44.0;
    let full = measure_text(title, ctx.font(), 22, 1.0).width;
    let size = (22.0 * room / full.max(1.0)).floor().clamp(14.0, 22.0);
    let title = truncate_text_to_width_ex(title, room, ctx.font(), size);
    text(ctx, &title, vec2(x, rect.y + 32.0), size, CREAM);
    let step = (rect.h - 62.0) / 4.0;
    let shown = rows.into_iter().filter(|(label, _)| !label.is_empty());
    for (row, (label, color)) in shown.enumerate() {
        let label = truncate_text_to_width_ex(&label, width, ctx.body_font(), 17.0);
        let y = rect.y + 68.0 + row as f32 * step;
        body(ctx, &label, vec2(x, y), 17.0, color);
    }
    button(
        ctx,
        dock.close(),
        "×",
        ctx.state.overlay == Overlay::None,
        false,
    )
    .then_some(close)
}

/// Up to three stacked actions; the first is the primary one.
pub(super) fn actions(
    ctx: &Context<'_>,
    dock: &Dock,
    entries: Vec<(String, UiAction, bool)>,
) -> Option<UiAction> {
    let active = ctx.state.overlay == Overlay::None;
    for (row, (label, action, enabled)) in entries.into_iter().take(3).enumerate() {
        if button(ctx, dock.action(row), &label, active && enabled, row == 0) {
            return Some(action);
        }
    }
    None
}

/// One sentence about the selection, beside the choices that belong to it right now.
pub(super) fn line(
    ctx: &Context<'_>,
    dock: &Dock,
    label: &str,
    color: Color,
    buttons: Vec<(String, UiAction, bool)>,
) -> Option<UiAction> {
    if label.is_empty() && buttons.is_empty() {
        return None;
    }
    let rect = dock.line;
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, with_alpha(INK, 0.93));
    let active = ctx.state.overlay == Overlay::None;
    // Four fit beside readable text at the smallest size.
    let count = buttons.len().min(4);
    let mut chosen = None;
    for (index, (label, action, enabled)) in buttons.into_iter().take(count).enumerate() {
        let target = dock.line_button(index);
        if button(ctx, target, "", active && enabled, true) {
            chosen = Some(action);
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
    let width = rect.w - count as f32 * LINE_BUTTON - 28.0;
    let rows = wrap_text_ex(label, width, ctx.body_font(), 16.0).len();
    let top = rect.y + if rows > 1 { 20.0 } else { 30.0 };
    wrapped(ctx, label, vec2(rect.x + 16.0, top), width, 2, color);
    chosen
}

pub(super) fn wrapped(
    ctx: &Context<'_>,
    label: &str,
    at: Vec2,
    width: f32,
    limit: usize,
    color: Color,
) -> usize {
    let rows = wrap_text_ex(label, width, ctx.body_font(), 16.0);
    for (index, row) in rows.iter().take(limit).enumerate() {
        let row = if index + 1 == limit && rows.len() > limit {
            truncate_text_to_width_ex(&format!("{row}…"), width, ctx.body_font(), 16.0)
        } else {
            row.clone()
        };
        body(ctx, &row, at + vec2(0.0, index as f32 * 20.0), 16.0, color);
    }
    rows.len().min(limit)
}

pub(super) fn card_frame(card: Rect) {
    draw_rectangle(card.x, card.y, card.w, card.h, CARD);
    draw_rectangle_lines(card.x, card.y, card.w, card.h, 1.0, with_alpha(MUTED, 0.5));
}

/// An empty card that opens a choice.
pub(super) fn add_card(ctx: &Context<'_>, card: Rect, key: &str, enabled: bool) -> bool {
    card_frame(card);
    let active = ctx.state.overlay == Overlay::None && enabled;
    let tapped = button(ctx, card, "", active, false);
    let at = card.center();
    let color = if enabled { BRASS } else { MUTED };
    centered(ctx, "+", at + vec2(0.0, 2.0), 32.0, color);
    fitted(ctx, &ctx.text(key), at + vec2(0.0, 26.0), card.w, MUTED);
    tapped
}

/// A small caption centred on `at`, cut to the card's width.
pub(super) fn fitted(ctx: &Context<'_>, label: &str, at: Vec2, width: f32, color: Color) {
    let label = truncate_text_to_width_ex(label, width - 8.0, ctx.body_font(), 14.0);
    let width = measure_text(&label, ctx.body_font(), 14, 1.0).width;
    body(ctx, &label, at - vec2(width * 0.5, 0.0), 14.0, color);
}

/// A filled bar along a card's foot with its count on top.
pub(super) fn meter(ctx: &Context<'_>, card: Rect, value: u32, total: u32, fill: Color) {
    let bar = Rect::new(card.x + 6.0, card.bottom() - 19.0, card.w - 12.0, 14.0);
    let share = (value as f32 / total.max(1) as f32).clamp(0.0, 1.0);
    let back = Color::new(0.04, 0.07, 0.07, 1.0);
    draw_rectangle(bar.x, bar.y, bar.w, bar.h, back);
    draw_rectangle(bar.x, bar.y, bar.w * share, bar.h, fill);
    let count = format!("{value}/{total}");
    let width = measure_text(&count, ctx.body_font(), 13, 1.0).width;
    let at = vec2(card.center().x - width * 0.5, bar.y + 12.0);
    body(ctx, &count, at, 13.0, CREAM);
}
