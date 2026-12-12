//! Full-bleed terrain under the campaign's drawn layers.

use super::{components::*, ground, world, Context};
use kestrum::state::Screen;
use macroquad::prelude::*;

pub fn draw_landscape(ctx: &Context<'_>) {
    let map = ctx.view.bounds();
    ground::draw(ctx);
    if ctx.state.screen == Screen::Campaign {
        if !ctx.preferences.hide_labels
            && ctx.campaign_view.is_some_and(|visible| {
                visible.world.markers.len() <= 24
                    && ctx
                        .state
                        .campaign
                        .as_ref()
                        .and_then(kestrum::state::Campaign::strategic)
                        .is_some_and(|campaign| {
                            visible.world.markers.len() == campaign.world.markers.len()
                        })
            })
        {
            geography(ctx);
        }
        let exploration = world::map_exploration(ctx);
        world::draw_grounded(ctx, exploration.as_ref());
        if let Some(area) = &exploration {
            world::draw_fog(ctx, area);
        }
        // Observer controls sit straight on the land; a player has the corner cluster.
        let faded = ctx.campaign_view.is_some_and(|view| view.observer_mode);
        for row in (0..100).filter(|_| faded) {
            let opacity = (1.0 - row as f32 / 100.0).powi(2) * 0.82;
            let shade = Color::new(INK.r, INK.g, INK.b, opacity);
            draw_rectangle(0.0, map.h - row as f32 - 1.0, map.w, 1.0, shade);
        }
        world::draw(ctx, exploration.as_ref());
    }
}

fn geography(ctx: &Context<'_>) {
    let map = ctx.view.bounds();
    for label in &ctx.data.geography {
        let Some(name) = ctx.game_text.geography.get(&label.id) else {
            continue;
        };
        let at = ctx.view.project_normalized(label.position);
        if !(100.0..map.h - 160.0).contains(&at.y) {
            continue;
        }
        let width = measure_text(name, ctx.font(), label.size as u16, 1.0).width;
        if at.x - width * 0.5 < 18.0 || at.x + width * 0.5 > map.w - 18.0 {
            continue;
        }
        if ctx.preferences.high_contrast {
            draw_rectangle(
                at.x - width * 0.5 - 10.0,
                at.y - label.size - 4.0,
                width + 20.0,
                label.size + 14.0,
                Color::new(0.94, 0.89, 0.72, 0.92),
            );
        }
        for offset in [
            vec2(-1.0, 0.0),
            vec2(1.0, 0.0),
            vec2(0.0, -1.0),
            vec2(0.0, 1.0),
        ] {
            centered(ctx, name, at + offset, label.size, CREAM);
        }
        centered(ctx, name, at, label.size, INK);
    }
}
