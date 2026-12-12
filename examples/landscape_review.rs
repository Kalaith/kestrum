//! Review surface for the generated land: captures, graph audit and timing.

use kestrum::{
    data::{economy::Habitation, rules::Emblem, world::WorldLayout, GameData},
    landscape::{map_window, GroundPainter, LandBuilder, LandPlan, Landscape, LandscapeRules},
    scenery::{crest, Crest, Place, Prop, Scale, Subject},
};
use macroquad::prelude::*;
use macroquad_toolkit::capture;

const COUNTRY: (u16, u16) = (2112, 1188);
const REGION: (u16, u16) = (1920, 1080);
/// Painting time allowed in each frame of an ordinary interactive load.
const FRAME_BUDGET: f64 = 0.010;

#[derive(Clone, Copy)]
enum Zoom {
    Fit,
    /// Campaign zoom 1: the country spans 5280 pixels.
    Campaign([f32; 2]),
}

fn window_conf() -> Conf {
    capture::capture_window_conf("KESTRUM", "Kestrum landscape review", 1920, 1080)
}

#[macroquad::main(window_conf)]
async fn main() {
    let data = GameData::load().expect("Kestrum data loads");
    let rules = LandscapeRules::load().expect("landscape rules load");
    let layout = data
        .production_topology(3, 5)
        .expect("current layout resolves");
    let plan = LandPlan::from_layout(&layout);

    if let Some(configs) = capture::CaptureConfig::all_from_env("KESTRUM") {
        let started = get_time();
        let land = LandBuilder::new(&rules, &plan).finish();
        println!("LANDSCAPE_SHAPE ms={:.0}", (get_time() - started) * 1000.0);
        audit(&data, &rules);
        capture::prepare_capture_surface("KESTRUM")
            .await
            .expect("hidden capture framebuffer must match its requested dimensions");
        for config in configs {
            if config.scene.starts_with("scenery_") {
                let pieces = scenery(&config.scene);
                capture::run_capture_once(&config, |_| show_scenery(&pieces)).await;
                continue;
            }
            let older;
            let land = if config.scene == "landscape_older_layout" {
                let layout = data
                    .production_topology(1, 4)
                    .expect("older layout resolves");
                older = LandBuilder::new(&rules, &LandPlan::from_layout(&layout)).finish();
                &older
            } else {
                &land
            };
            let (texture, zoom) = scene(land, &layout, &config.scene);
            capture::run_capture_once(&config, |_| show(&texture, zoom)).await;
        }
        return;
    }

    let started = get_time();
    let mut builder = LandBuilder::new(&rules, &plan);
    let mut painter = GroundPainter::new(
        map_window(Rect::new(0.0, 0.0, 1.0, 1.0)),
        COUNTRY.0,
        COUNTRY.1,
    );
    let mut land = None;
    let (mut shaping, mut painting, mut longest) = (0.0, 0.0, 0.0_f64);
    while !painter.is_finished() {
        let frame = get_time();
        let shaped = land.is_some();
        while !painter.is_finished() && get_time() - frame < FRAME_BUDGET {
            match &land {
                Some(land) => painter.paint_rows(land, 1),
                None => land = builder.advance(),
            }
        }
        let spent = get_time() - frame;
        if shaped {
            painting += spent;
        } else {
            shaping += spent;
        }
        longest = longest.max(spent);
        clear_background(BLACK);
        let width = screen_width() * painter.progress();
        draw_rectangle(0.0, screen_height() - 8.0, width, 8.0, GOLD);
        next_frame().await;
    }
    info!(
        "LANDSCAPE_TIMING shape_ms={:.0} paint_ms={:.0} longest_frame_ms={:.1} wall_ms={:.0}",
        shaping * 1000.0,
        painting * 1000.0,
        longest * 1000.0,
        (get_time() - started) * 1000.0
    );
    let texture = upload(painter);
    loop {
        show(&texture, Zoom::Fit);
        next_frame().await;
    }
}

fn scene(land: &Landscape, layout: &WorldLayout, name: &str) -> (Texture2D, Zoom) {
    let country = Rect::new(0.0, 0.0, 1.0, 1.0);
    // A city region spans one eighth of the country in each direction.
    let region = |candidate: usize| {
        let [x, y] = layout
            .site(layout.headquarters_candidates[candidate])
            .expect("headquarters exists")
            .position;
        Rect::new(x - 0.0625, y - 0.0625, 0.125, 0.125)
    };
    let (window, size, zoom) = match name {
        "landscape_country" | "landscape_older_layout" => (country, COUNTRY, Zoom::Fit),
        "landscape_campaign" => (country, COUNTRY, Zoom::Campaign([0.42, 0.52])),
        "landscape_campaign_coast" => (country, COUNTRY, Zoom::Campaign([0.20, 0.62])),
        "landscape_region" => (region(5), REGION, Zoom::Fit),
        "landscape_region_river" => (region(2), REGION, Zoom::Fit),
        other => panic!("unknown landscape scene {other}"),
    };
    let mut painter = GroundPainter::new(map_window(window), size.0, size.1);
    let started = get_time();
    painter.paint_rows(land, usize::from(size.1));
    println!(
        "LANDSCAPE_PAINT scene={name} size={}x{} ms={:.0}",
        size.0,
        size.1,
        (get_time() - started) * 1000.0
    );
    (upload(painter), zoom)
}

struct Piece {
    texture: Texture2D,
    corner: Vec2,
    size: Vec2,
    tint: Color,
}

/// Every settlement stage and state, or the trees, rocks and heraldry.
fn scenery(name: &str) -> Vec<Piece> {
    const STAGES: [Habitation; 8] = [
        Habitation::Unsettled,
        Habitation::Camp,
        Habitation::Outpost,
        Habitation::Hamlet,
        Habitation::Village,
        Habitation::Town,
        Habitation::City,
        Habitation::MajorCity,
    ];
    let mut pieces = Vec::new();
    let mut stand = |subject: Subject, foot: Vec2, scale: f32| {
        let mut bake = subject.bake(1.4);
        let picture = loop {
            if let Some(picture) = bake.advance() {
                break picture;
            }
        };
        let texture = Texture2D::from_image(&picture.image);
        let scale = scale / picture.density;
        pieces.push(Piece {
            corner: foot - picture.anchor * scale,
            size: texture.size() * scale,
            texture,
            tint: WHITE,
        });
    };
    let plain = |scale, stage| Place {
        scale,
        stage,
        variant: 1,
        fort: false,
        ruined: false,
        damaged: false,
        besieged: false,
        building: false,
        wood: false,
        stone: false,
    };
    match name {
        "scenery_country" => {
            for (column, stage) in STAGES.into_iter().enumerate() {
                let place = plain(Scale::Country, stage);
                let states = [
                    place,
                    Place {
                        variant: 2,
                        fort: true,
                        ..place
                    },
                    Place {
                        damaged: true,
                        ..place
                    },
                    Place {
                        ruined: true,
                        ..place
                    },
                    Place {
                        besieged: true,
                        ..place
                    },
                    Place {
                        building: true,
                        wood: true,
                        stone: true,
                        ..place
                    },
                ];
                for (row, place) in states.into_iter().enumerate() {
                    let foot = vec2(column as f32 * 236.0 + 130.0, row as f32 * 178.0 + 110.0);
                    stand(Subject::Place(place), foot, 1.5);
                }
            }
        }
        "scenery_local" => {
            for (index, stage) in STAGES.into_iter().enumerate() {
                let foot = vec2(
                    (index % 4) as f32 * 470.0 + 250.0,
                    (index / 4) as f32 * 540.0 + 280.0,
                );
                stand(Subject::Place(plain(Scale::Local, stage)), foot, 1.2);
            }
        }
        "scenery_props" => {
            for index in 0..6 {
                let x = index as f32 * 300.0 + 180.0;
                stand(Subject::Prop(Prop::Broadleaf(index)), vec2(x, 160.0), 4.0);
                stand(Subject::Prop(Prop::Conifer(index)), vec2(x, 340.0), 4.0);
                stand(Subject::Prop(Prop::Boulder(index)), vec2(x, 450.0), 4.0);
            }
            let emblems = [
                Emblem::Rose,
                Emblem::Oak,
                Emblem::Fern,
                Emblem::Iris,
                Emblem::Thistle,
                Emblem::Ivy,
                Emblem::Hawthorn,
                Emblem::Laurel,
            ];
            let marks = [
                Crest::Banner,
                Crest::Crown,
                Crest::Swords,
                Crest::Broken,
                Crest::Marching,
            ];
            for (index, kind) in emblems
                .map(Crest::Emblem)
                .into_iter()
                .chain(marks)
                .enumerate()
            {
                pieces.push(Piece {
                    texture: Texture2D::from_image(&crest(kind, 160)),
                    corner: vec2(
                        (index % 8) as f32 * 230.0 + 60.0,
                        (index / 8) as f32 * 230.0 + 560.0,
                    ),
                    size: Vec2::splat(160.0),
                    tint: Color::new(0.07, 0.12, 0.12, 1.0),
                });
            }
        }
        other => panic!("unknown scenery scene {other}"),
    }
    pieces
}

fn show_scenery(pieces: &[Piece]) {
    clear_background(Color::new(0.50, 0.53, 0.33, 1.0));
    for piece in pieces {
        draw_texture_ex(
            &piece.texture,
            piece.corner.x,
            piece.corner.y,
            piece.tint,
            DrawTextureParams {
                dest_size: Some(piece.size),
                ..Default::default()
            },
        );
    }
}

fn upload(painter: GroundPainter) -> Texture2D {
    let image = painter.into_image().expect("the picture is finished");
    let texture = Texture2D::from_image(&image);
    texture.set_filter(FilterMode::Linear);
    texture
}

fn show(texture: &Texture2D, zoom: Zoom) {
    clear_background(BLACK);
    let screen = vec2(screen_width(), screen_height());
    let (corner, size) = match zoom {
        Zoom::Fit => (Vec2::ZERO, screen),
        Zoom::Campaign(center) => {
            let extent = vec2(5280.0, 2970.0);
            (screen * 0.5 - Vec2::from_array(center) * extent, extent)
        }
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

/// Every layout a save can name must keep its places and dry roads out of water.
fn audit(data: &GameData, rules: &LandscapeRules) {
    let report = |name: &str, land: &Landscape| {
        let audit = land.audit();
        println!(
            "LANDSCAPE_AUDIT layout={name} sound={} {audit:?}",
            audit.is_sound()
        );
    };
    for (topology, revision) in [(1, 1), (1, 2), (1, 3), (1, 4), (2, 5), (3, 5)] {
        let layout = data
            .production_topology(topology, revision)
            .expect("supported layout resolves");
        report(
            &format!("{topology}/{revision}"),
            &LandBuilder::new(rules, &LandPlan::from_layout(&layout)).finish(),
        );
    }
    let scenario = &data.scenario;
    report(
        "rosemarch",
        &LandBuilder::new(
            rules,
            &LandPlan::new(
                &scenario.markers,
                &scenario.sites,
                &scenario.routes,
                &Default::default(),
                &[],
            ),
        )
        .finish(),
    );
}
