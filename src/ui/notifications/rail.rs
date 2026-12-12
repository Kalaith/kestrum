//! Stable-position notification icons down the map's left edge.

use super::{
    icons::{draw_symbol, priority_color},
    *,
};
use crate::ui::components::{body, button, centered, CREAM, INK};
use kestrum::state::notifications::NotificationPriority;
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
        draw_symbol(
            rect.center(),
            1.0,
            group.category,
            group.kind,
            group.priority,
        );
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
