//! One drawn sign per kind of event, shared by the left edge and the map.

use super::*;
use crate::ui::components::{BRASS, CREAM, INK, MUTED};
use kestrum::state::notifications::NotificationPriority;
use macroquad::prelude::*;

/// `scale` is 1 at the map's edge and smaller on the land.
pub(in crate::ui) fn draw_symbol(
    center: Vec2,
    scale: f32,
    category: NotificationCategory,
    kind: NotificationKind,
    priority: NotificationPriority,
) {
    let color = priority_color(priority);
    match kind {
        NotificationKind::ConstructionCompleted
        | NotificationKind::ConstructionExpected
        | NotificationKind::ConstructionBlocked
        | NotificationKind::ConstructionResumed
        | NotificationKind::ConstructionLost => draw_work_icon(center, scale, color),
        _ => match category {
            NotificationCategory::People => draw_person_icon(center, scale, color),
            NotificationCategory::Places => draw_place_icon(center, scale, color),
            NotificationCategory::Security | NotificationCategory::Military => {
                draw_shield_icon(center, scale, color)
            }
            NotificationCategory::Orders => draw_route_icon(center, scale, color),
            NotificationCategory::EconomyDiplomacy => draw_coin_icon(center, scale, color),
            NotificationCategory::Remembrance => draw_star_icon(center, scale, color),
        },
    }
}

fn draw_person_icon(center: Vec2, s: f32, color: Color) {
    draw_circle(center.x, center.y - 7.0 * s, 7.0 * s, color);
    draw_ellipse(center.x, center.y + 12.0 * s, 16.0 * s, 9.0 * s, 0.0, color);
}

fn draw_place_icon(center: Vec2, s: f32, color: Color) {
    draw_rectangle(
        center.x - 14.0 * s,
        center.y - 2.0 * s,
        28.0 * s,
        22.0 * s,
        color,
    );
    draw_triangle(
        center + vec2(-18.0 * s, -2.0 * s),
        center + vec2(0.0, -20.0 * s),
        center + vec2(18.0 * s, -2.0 * s),
        color,
    );
    draw_rectangle(
        center.x - 3.0 * s,
        center.y + 7.0 * s,
        6.0 * s,
        13.0 * s,
        INK,
    );
}

fn draw_work_icon(center: Vec2, s: f32, color: Color) {
    draw_rectangle(
        center.x - 13.0 * s,
        center.y - 12.0 * s,
        26.0 * s,
        25.0 * s,
        color,
    );
    draw_rectangle(
        center.x - 5.0 * s,
        center.y - 6.0 * s,
        10.0 * s,
        14.0 * s,
        INK,
    );
    draw_line(
        center.x - 17.0 * s,
        center.y + 17.0 * s,
        center.x + 17.0 * s,
        center.y + 17.0 * s,
        2.0 * s,
        color,
    );
}

fn draw_shield_icon(center: Vec2, s: f32, color: Color) {
    draw_poly(center.x, center.y, 5, 19.0 * s, 36.0, color);
    draw_line(
        center.x,
        center.y - 8.0 * s,
        center.x,
        center.y + 7.0 * s,
        3.0 * s,
        INK,
    );
    draw_circle(center.x, center.y + 13.0 * s, 1.8 * s, INK);
}

fn draw_route_icon(center: Vec2, s: f32, color: Color) {
    draw_line(
        center.x - 15.0 * s,
        center.y + 12.0 * s,
        center.x - 3.0 * s,
        center.y - 11.0 * s,
        3.0 * s,
        color,
    );
    draw_line(
        center.x - 3.0 * s,
        center.y - 11.0 * s,
        center.x + 11.0 * s,
        center.y + 4.0 * s,
        3.0 * s,
        color,
    );
    draw_triangle(
        center + vec2(7.0 * s, 4.0 * s),
        center + vec2(17.0 * s, 4.0 * s),
        center + vec2(12.0 * s, 13.0 * s),
        color,
    );
    draw_circle(center.x - 15.0 * s, center.y + 12.0 * s, 4.0 * s, CREAM);
}

fn draw_coin_icon(center: Vec2, s: f32, color: Color) {
    draw_circle(center.x, center.y, 16.0 * s, color);
    draw_circle_lines(center.x, center.y, 10.0 * s, 2.0 * s, INK);
    draw_line(
        center.x,
        center.y - 8.0 * s,
        center.x,
        center.y + 8.0 * s,
        2.0 * s,
        INK,
    );
}

fn draw_star_icon(center: Vec2, s: f32, color: Color) {
    draw_poly(center.x, center.y, 5, 17.0 * s, 0.0, color);
    draw_poly(center.x, center.y, 5, 7.0 * s, 36.0, INK);
}

pub(in crate::ui) fn priority_color(priority: NotificationPriority) -> Color {
    match priority {
        NotificationPriority::Urgent => Color::new(0.91, 0.39, 0.28, 1.0),
        NotificationPriority::Warning => Color::new(0.91, 0.66, 0.30, 1.0),
        NotificationPriority::Information => BRASS,
        NotificationPriority::History => MUTED,
    }
}
