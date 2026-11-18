//! Full-bleed terrain and sparse campaign controls anchored to its edges.

use super::{components::*, selection, world, Context, UiAction};
use kestrum::{
    navigation::{MapNavigation, MapScaleBand, MapScope, MapView},
    state::{world::CampaignWorld, Overlay, Screen},
};
use macroquad::prelude::*;

pub(super) fn menu_bounds(map: Rect) -> Rect {
    Rect::new(map.w - 132.0, 24.0, 108.0, 48.0)
}

pub(super) fn camera_controls(map: Rect) -> [Rect; 5] {
    let y = map.h - 72.0;
    [
        Rect::new(24.0, y, 48.0, 48.0),
        Rect::new(80.0, y, 48.0, 48.0),
        Rect::new(144.0, y, 148.0, 48.0),
        Rect::new(304.0, y, 148.0, 48.0),
        Rect::new(464.0, y, 132.0, 48.0),
    ]
}

fn phase_bounds(map: Rect) -> [Rect; 3] {
    let y = map.h - 72.0;
    [
        Rect::new(map.w - 208.0, y, 184.0, 48.0),
        Rect::new(map.w - 326.0, y, 108.0, 48.0),
        Rect::new(map.w - 352.0, y, 328.0, 48.0),
    ]
}

pub(super) fn control_bounds(map: Rect) -> [Rect; 9] {
    let [zoom_out, zoom_in, overview, recenter, map_key] = camera_controls(map);
    let [end_turn, step_npc, kingdom_decision] = phase_bounds(map);
    [
        menu_bounds(map),
        zoom_out,
        zoom_in,
        overview,
        recenter,
        map_key,
        end_turn,
        step_npc,
        kingdom_decision,
    ]
}

pub fn map_controls_contain(
    point: Vec2,
    navigation: &MapNavigation,
    campaign_world: Option<&CampaignWorld>,
    view: &MapView,
    movement: &super::MoveView,
    hide_inspector: bool,
) -> bool {
    control_bounds(view.bounds())
        .iter()
        .any(|rect| rect.contains(point))
        || (matches!(navigation.scope(), MapScope::Region(_)) && world::WORLD_MAP.contains(point))
        || (!hide_inspector
            && campaign_world
                .and_then(|world| {
                    if movement.stage == super::MoveStage::Map {
                        Some(super::movement_panel_bounds(
                            movement, navigation, world, view,
                        ))
                    } else {
                        selection::bounds(navigation, world, view)
                    }
                })
                .is_some_and(|rect| rect.contains(point)))
}

pub fn draw_landscape(ctx: &Context<'_>) {
    let map = ctx.view.bounds();
    let campaign = ctx.state.screen == Screen::Campaign;
    let local_city = campaign && world::draw_local_terrain_background(ctx);
    if !local_city {
        if let Some(texture) = ctx.assets.get_texture("atlas") {
            let (corner, size) = if campaign {
                (
                    ctx.view.project(Vec2::ZERO),
                    ctx.view.extent() * ctx.view.camera.zoom(),
                )
            } else {
                let window = vec2(map.w, map.h);
                let image = texture.size();
                let size = image * (window / image).max_element();
                ((window - size) * 0.5, size)
            };
            draw_texture_ex(
                texture,
                corner.x,
                corner.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(size),
                    ..Default::default()
                },
            );
        }
    }
    if campaign {
        if matches!(ctx.navigation.scope(), MapScope::Region(_)) && !local_city {
            draw_rectangle(
                0.0,
                0.0,
                map.w,
                map.h,
                Color::new(INK.r, INK.g, INK.b, 0.62),
            );
        }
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
        world::draw_authored_terrain(ctx);
        if local_city {
            world::draw_local_terrain(ctx);
        }
        let exploration = world::map_exploration(ctx);
        if let Some(area) = &exploration {
            world::draw_fog(ctx, area);
        }
        for row in 0..100 {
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

pub fn hud(ctx: &Context<'_>) -> Option<UiAction> {
    let map = ctx.view.bounds();
    let [zoom_out, zoom_in, overview, recenter, map_key] = camera_controls(map);
    let wide_footer = map.w >= 1580.0;
    let active = ctx.state.overlay == Overlay::None;
    // Paint after the map layers so bright peaks and political ink cannot
    // wash out the header. The fade keeps the landscape continuous below it.
    for row in 0..140 {
        let opacity = (1.0 - (row as f32 / 140.0).powi(2)) * 0.88;
        draw_rectangle(
            0.0,
            row as f32,
            map.w,
            1.0,
            Color::new(INK.r, INK.g, INK.b, opacity),
        );
    }
    let overview_action = super::overview::draw(ctx);
    if ctx.navigation.scope() == MapScope::World {
        emblem(vec2(44.0, 43.0), 19.0);
        text(ctx, &ctx.text("world_map"), vec2(80.0, 40.0), 24.0, CREAM);
        body(ctx, &ctx.game_text.title, vec2(81.0, 60.0), 16.0, BRASS);
    }
    if let Some(campaign) = ctx
        .state
        .campaign
        .as_ref()
        .filter(|_| super::tutorial_bounds(ctx.state, map).is_none())
    {
        let season = &ctx.game_text.seasons[campaign.season_index()];
        centered(
            ctx,
            &format!(
                "{season}  /  {} {}",
                ctx.text("year"),
                campaign.year(ctx.data.start_year)
            ),
            vec2(map.w * 0.5, 36.0),
            21.0,
            CREAM,
        );
        let status = if let Some(view) = ctx.campaign_view {
            format!(
                "{} {}   ·   {}",
                ctx.text("round"),
                campaign.display_turn(),
                if view
                    .factions
                    .iter()
                    .any(|faction| faction.id == view.active_faction)
                {
                    view.active_faction_name.clone()
                } else {
                    ctx.text("map_unknown_kingdom")
                }
            )
        } else {
            ctx.text("legacy_phase")
        };
        let fitted = macroquad_toolkit::ui::truncate_text_to_width_ex(
            &status,
            (map.w - 480.0).min(740.0),
            ctx.body_font(),
            18.0,
        );
        let width = measure_text(&fitted, ctx.body_font(), 18, 1.0).width;
        body(
            ctx,
            &fitted,
            vec2(map.w * 0.5 - width * 0.5, 59.0),
            18.0,
            CREAM,
        );
    }
    if !selection::uses_compact_map_dock(map)
        && ctx.navigation.selection().is_none()
        && !ctx.overview_ui.expanded
    {
        compass(ctx);
    }
    // A narrow dark wash preserves contrast without reserving a panel for the map.
    draw_rectangle(
        18.0,
        map.h - 78.0,
        if wide_footer {
            816.0
        } else {
            map_key.right() - 12.0
        },
        60.0,
        Color::new(INK.r, INK.g, INK.b, 0.72),
    );
    for (rect, key, intent) in [
        (menu_bounds(map), "menu", UiAction::Open(Overlay::Menu)),
        (zoom_out, "zoom_out", UiAction::Zoom(1.0 / 1.25)),
        (zoom_in, "zoom_in", UiAction::Zoom(1.25)),
        (
            overview,
            if ctx.view.overview_active() {
                "map_return_view"
            } else {
                "map_overview"
            },
            UiAction::Overview,
        ),
        (recenter, "reset_view", UiAction::Recenter),
        (map_key, "map_key", UiAction::MapKey),
    ] {
        if button(ctx, rect, &ctx.text(key), active, false) {
            return Some(intent);
        }
    }
    if wide_footer {
        let band = match ctx.view.band() {
            MapScaleBand::Overview => "map_band_overview",
            MapScaleBand::Campaign => "map_band_campaign",
            MapScaleBand::Detail => "map_band_detail",
        };
        body(ctx, &ctx.text(band), vec2(616.0, map.h - 40.0), 18.0, CREAM);
    }
    let moving = ctx.movement.stage == super::MoveStage::Map;
    let phase_action = phase_controls(ctx, active);
    let navigation_action = world::navigation(ctx);
    let selection_action = if super::is_open_for_map(ctx) {
        None
    } else if moving {
        super::draw_move_map_overlay(ctx)
    } else {
        selection::draw(ctx)
    };
    selection_action
        .or(navigation_action)
        .or(phase_action)
        .or(overview_action)
}

fn phase_controls(ctx: &Context<'_>, active: bool) -> Option<UiAction> {
    let map = ctx.view.bounds();
    let [end_turn, step_npc, kingdom_decision] = phase_bounds(map);
    let view = ctx.campaign_view?;
    if ctx
        .kingdom
        .data
        .as_ref()
        .is_some_and(|view| view.ending.is_some())
    {
        return None;
    }
    if ctx
        .kingdom
        .data
        .as_ref()
        .is_some_and(|view| !view.incoming_offers.is_empty() || !view.pending_defeats.is_empty())
    {
        return button(
            ctx,
            kingdom_decision,
            &ctx.text("kingdom_decision"),
            active,
            true,
        )
        .then_some(UiAction::OpenKingdom(None));
    }
    let (key, action) = if view.player_turn {
        ("end_turn", UiAction::EndTurn)
    } else if view.npc_paused {
        ("resume_npcs", UiAction::PauseNpcs(false))
    } else {
        ("pause_npcs", UiAction::PauseNpcs(true))
    };
    if !view.player_turn {
        let x = if map.w >= 1580.0 { 860.0 } else { 616.0 };
        let width = (step_npc.x - x - 12.0).min(680.0);
        draw_rectangle(
            x,
            map.h - 78.0,
            width,
            60.0,
            macroquad_toolkit::colors::with_alpha(INK, 0.88),
        );
        let phase = if view.npc_paused {
            "npc_paused"
        } else {
            "npc_phase"
        };
        body(
            ctx,
            &ctx.text(phase),
            vec2(x + 18.0, map.h - 55.0),
            18.0,
            CREAM,
        );
        if width >= 430.0 {
            body(
                ctx,
                &ctx.text("npc_prototype"),
                vec2(x + 18.0, map.h - 32.0),
                16.0,
                CREAM,
            );
        }
        if button(
            ctx,
            step_npc,
            &ctx.text("step_npc"),
            active && view.npc_paused,
            false,
        ) {
            return Some(UiAction::StepNpc);
        }
    }
    if button(ctx, end_turn, &ctx.text(key), active, true) {
        return Some(action);
    }
    None
}

fn compass(ctx: &Context<'_>) {
    let map = ctx.view.bounds();
    let center = vec2(map.w - 68.0, map.h - 216.0);
    draw_circle_lines(center.x, center.y, 22.0, 1.0, CREAM);
    draw_triangle(
        center + vec2(0.0, -31.0),
        center + vec2(-6.0, 8.0),
        center + vec2(6.0, 8.0),
        INK,
    );
    draw_triangle(
        center + vec2(0.0, 31.0),
        center + vec2(-5.0, -8.0),
        center + vec2(5.0, -8.0),
        CREAM,
    );
    centered(ctx, "N", center + vec2(0.0, -39.0), 18.0, INK);
}
