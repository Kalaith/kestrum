//! Stable-position notification icons down the map's left edge.

use super::*;
use crate::ui::components::{body, button, centered, BRASS, CREAM, INK, MUTED};
use kestrum::state::notifications::{NotificationCategory, NotificationPriority};
use macroquad::prelude::*;
use macroquad_toolkit::colors::with_alpha;

pub(super) fn draw(
    ctx: &Context<'_>,
    projection: Option<&NotificationProjection>,
) -> Option<NotificationAction> {
    let (groups, overflow) = groups_for_rail(ctx.notifications, projection);
    let rail = rail_bounds(
        ctx.view.bounds(),
        ctx.notifications,
        ctx.notification_projection,
    );
    draw_rectangle(rail.x, rail.y, rail.w, rail.h, with_alpha(INK, 0.86));
    let slot = |index: usize| {
        Rect::new(
            rail.x,
            rail.y + index as f32 * RAIL_PITCH,
            RAIL_BUTTON,
            RAIL_BUTTON,
        )
    };

    if button(ctx, slot(0), "", true, ctx.notifications.is_open) {
        return Some(NotificationAction::Toggle);
    }
    draw_bell(ctx, slot(0), projection);

    let shown = groups.len().min(RAIL_MAX_GROUPS);
    for (index, group) in groups.iter().take(shown).enumerate() {
        let rect = slot(index + 1);
        if button(ctx, rect, "", true, false) {
            let anchor = group.receipt_ids.first().copied()?;
            return Some(if group.receipt_ids.len() > 1 {
                NotificationAction::OpenGroup(anchor)
            } else {
                NotificationAction::Open(anchor)
            });
        }
        draw_group_symbol(rect, group.category, group.kind, group.priority);
        if group.receipt_ids.len() > 1 {
            body(
                ctx,
                &group.receipt_ids.len().to_string(),
                vec2(rect.x + 4.0, rect.y + 16.0),
                13.0,
                CREAM,
            );
        }
        if group.unread_count > 0 {
            let at = vec2(rect.right() - 8.0, rect.y + 8.0);
            draw_circle(at.x, at.y, 4.5, priority_color(group.priority));
            draw_circle_lines(at.x, at.y, 4.5, 1.0, Color::new(0.04, 0.07, 0.07, 1.0));
        }
    }
    if overflow > 0
        && button(
            ctx,
            slot(shown + 1),
            &format!("+{}", overflow.min(99)),
            true,
            false,
        )
    {
        return Some(NotificationAction::SetTab(NotificationTab::Recent));
    }
    None
}

/// The bell opens every recent notification and counts the unread ones.
fn draw_bell(ctx: &Context<'_>, rect: Rect, projection: Option<&NotificationProjection>) {
    let at = rect.center();
    draw_circle(at.x, at.y - 5.0, 11.0, CREAM);
    draw_rectangle(at.x - 11.0, at.y - 5.0, 22.0, 13.0, CREAM);
    draw_rectangle(at.x - 16.0, at.y + 8.0, 32.0, 4.0, CREAM);
    draw_circle(at.x, at.y + 15.0, 4.0, CREAM);
    let unread = projection.map_or(0, |projection| projection.top_bar_unread_count);
    if unread == 0 {
        return;
    }
    let priority = projection
        .and_then(|projection| {
            projection
                .rail
                .iter()
                .filter(|group| group.unread_count > 0)
                .max_by_key(|group| priority_rank(group.priority))
                .map(|group| group.priority)
        })
        .unwrap_or(NotificationPriority::Information);
    let badge = unread.min(99).to_string();
    let width = measure_text(&badge, ctx.font(), 15, 1.0).width + 10.0;
    let plate = Rect::new(rect.right() - width - 3.0, rect.y + 3.0, width, 20.0);
    draw_rectangle(plate.x, plate.y, plate.w, plate.h, priority_color(priority));
    centered(
        ctx,
        &badge,
        vec2(plate.center().x, plate.y + 15.0),
        15.0,
        INK,
    );
}

fn priority_rank(priority: NotificationPriority) -> u8 {
    match priority {
        NotificationPriority::Urgent => 4,
        NotificationPriority::Warning => 3,
        NotificationPriority::Information => 2,
        NotificationPriority::History => 1,
    }
}

fn draw_group_symbol(
    rect: Rect,
    category: NotificationCategory,
    kind: NotificationKind,
    priority: NotificationPriority,
) {
    let color = priority_color(priority);
    let center = vec2(rect.x + rect.w * 0.5, rect.y + rect.h * 0.5);
    match kind {
        NotificationKind::ConstructionCompleted
        | NotificationKind::ConstructionExpected
        | NotificationKind::ConstructionBlocked
        | NotificationKind::ConstructionResumed
        | NotificationKind::ConstructionLost => draw_work_icon(center, color),
        _ => match category {
            NotificationCategory::People => draw_person_icon(center, color),
            NotificationCategory::Places => draw_place_icon(center, color),
            NotificationCategory::Security | NotificationCategory::Military => {
                draw_shield_icon(center, color)
            }
            NotificationCategory::Orders => draw_route_icon(center, color),
            NotificationCategory::EconomyDiplomacy => draw_coin_icon(center, color),
            NotificationCategory::Remembrance => draw_star_icon(center, color),
        },
    }
}

fn draw_person_icon(center: Vec2, color: Color) {
    draw_circle(center.x, center.y - 7.0, 7.0, color);
    draw_ellipse(center.x, center.y + 12.0, 16.0, 9.0, 0.0, color);
}

fn draw_place_icon(center: Vec2, color: Color) {
    draw_rectangle(center.x - 14.0, center.y - 2.0, 28.0, 22.0, color);
    draw_triangle(
        center + vec2(-18.0, -2.0),
        center + vec2(0.0, -20.0),
        center + vec2(18.0, -2.0),
        color,
    );
    draw_rectangle(center.x - 3.0, center.y + 7.0, 6.0, 13.0, INK);
}

fn draw_work_icon(center: Vec2, color: Color) {
    draw_rectangle(center.x - 13.0, center.y - 12.0, 26.0, 25.0, color);
    draw_rectangle(center.x - 5.0, center.y - 6.0, 10.0, 14.0, INK);
    draw_line(
        center.x - 17.0,
        center.y + 17.0,
        center.x + 17.0,
        center.y + 17.0,
        2.0,
        color,
    );
}

fn draw_shield_icon(center: Vec2, color: Color) {
    draw_poly(center.x, center.y, 5, 19.0, 36.0, color);
    draw_line(center.x, center.y - 8.0, center.x, center.y + 7.0, 3.0, INK);
    draw_circle(center.x, center.y + 13.0, 1.8, INK);
}

fn draw_route_icon(center: Vec2, color: Color) {
    draw_line(
        center.x - 15.0,
        center.y + 12.0,
        center.x - 3.0,
        center.y - 11.0,
        3.0,
        color,
    );
    draw_line(
        center.x - 3.0,
        center.y - 11.0,
        center.x + 11.0,
        center.y + 4.0,
        3.0,
        color,
    );
    draw_triangle(
        center + vec2(7.0, 4.0),
        center + vec2(17.0, 4.0),
        center + vec2(12.0, 13.0),
        color,
    );
    draw_circle(center.x - 15.0, center.y + 12.0, 4.0, CREAM);
}

fn draw_coin_icon(center: Vec2, color: Color) {
    draw_circle(center.x, center.y, 16.0, color);
    draw_circle_lines(center.x, center.y, 10.0, 2.0, INK);
    draw_line(center.x, center.y - 8.0, center.x, center.y + 8.0, 2.0, INK);
}

fn draw_star_icon(center: Vec2, color: Color) {
    draw_poly(center.x, center.y, 5, 17.0, 0.0, color);
    draw_poly(center.x, center.y, 5, 7.0, 36.0, INK);
}

fn priority_color(priority: NotificationPriority) -> Color {
    match priority {
        NotificationPriority::Urgent => Color::new(0.91, 0.39, 0.28, 1.0),
        NotificationPriority::Warning => Color::new(0.91, 0.66, 0.30, 1.0),
        NotificationPriority::Information => BRASS,
        NotificationPriority::History => MUTED,
    }
}
