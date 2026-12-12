//! The generated country and regional pictures, drawn over several frames.

use super::{components::*, Context};
use kestrum::{
    landscape::{
        map_window, GroundPainter, Growth, LandBuilder, LandPlan, Landscape, LandscapeRules,
    },
    navigation::MapScope,
    state::Screen,
};
use macroquad::prelude::*;

const COUNTRY: (u16, u16) = (2112, 1188);
const REGION: (u16, u16) = (1920, 1080);
/// Time one frame may spend drawing land; the rest keeps input responsive.
const FRAME_BUDGET: f64 = 0.010;
const FADE_SECONDS: f64 = 0.6;
const KEPT_REGIONS: usize = 3;
const DEEP_WATER: Color = Color::new(0.10, 0.21, 0.25, 1.0);
const WHOLE: Rect = Rect::new(0.0, 0.0, 1.0, 1.0);

struct Picture {
    texture: Texture2D,
    shown_at: f64,
}

impl Picture {
    fn finish(painter: GroundPainter) -> Option<Self> {
        let texture = Texture2D::from_image(&painter.into_image()?);
        texture.set_filter(FilterMode::Linear);
        Some(Self {
            texture,
            shown_at: get_time(),
        })
    }

    fn opacity(&self, ctx: &Context<'_>) -> f32 {
        let share = (get_time() - self.shown_at) / FADE_SECONDS;
        ctx.motion.fade(share as f32)
    }
}

enum Close {
    Painting(GroundPainter),
    Painted(Picture),
}

/// One opened region: its nearer ground and what grows there.
struct Region {
    /// Normalized country window.
    window: Rect,
    ground: Close,
    growth: Vec<Growth>,
}

/// Owns everything derived from one [`LandPlan`]; a different plan starts again.
pub struct GroundArt {
    rules: LandscapeRules,
    plan: LandPlan,
    builder: Option<LandBuilder>,
    land: Option<Landscape>,
    painter: Option<GroundPainter>,
    country: Option<Picture>,
    /// Most recently opened last.
    regions: Vec<Region>,
    /// Counts completed landscapes, so cached ink knows when the shore changed.
    edition: u32,
}

impl GroundArt {
    pub fn new(rules: LandscapeRules, plan: LandPlan) -> Self {
        Self {
            builder: Some(LandBuilder::new(&rules, &plan)),
            rules,
            plan,
            land: None,
            painter: None,
            country: None,
            regions: Vec::new(),
            edition: 0,
        }
    }

    /// Keep the current land unless the plan really differs.
    pub fn show(&mut self, plan: LandPlan) {
        if plan != self.plan {
            let edition = self.edition;
            *self = Self::new(self.rules.clone(), plan);
            self.edition = edition;
        }
    }

    /// Continue drawing. `whole` finishes now, for captures of a single frame.
    pub fn progress(&mut self, region: Option<Rect>, whole: bool) {
        let started = get_time();
        while whole || get_time() - started < FRAME_BUDGET {
            if !self.step(region) {
                break;
            }
        }
        if whole {
            let pictures = self
                .regions
                .iter_mut()
                .filter_map(|region| match &mut region.ground {
                    Close::Painted(picture) => Some(picture),
                    Close::Painting(_) => None,
                });
            for picture in self.country.iter_mut().chain(pictures) {
                picture.shown_at = f64::NEG_INFINITY;
            }
        }
    }

    /// One short piece of work; false when nothing is left to do.
    fn step(&mut self, region: Option<Rect>) -> bool {
        if let Some(builder) = &mut self.builder {
            if let Some(land) = builder.advance() {
                self.builder = None;
                self.land = Some(land);
                self.edition += 1;
                self.painter = Some(GroundPainter::new(map_window(WHOLE), COUNTRY.0, COUNTRY.1));
            }
            return true;
        }
        let Some(land) = &self.land else {
            return false;
        };
        if let Some(painter) = &mut self.painter {
            painter.paint_rows(land, 1);
            if painter.is_finished() {
                self.country = self.painter.take().and_then(Picture::finish);
            }
            return true;
        }
        let Some(window) = region else {
            return false;
        };
        let Some(index) = self.regions.iter().position(|known| known.window == window) else {
            if self.regions.len() >= KEPT_REGIONS {
                self.regions.remove(0);
            }
            let painter = GroundPainter::new(map_window(window), REGION.0, REGION.1);
            self.regions.push(Region {
                window,
                ground: Close::Painting(painter),
                growth: land.growth(map_window(window)),
            });
            return true;
        };
        let mut region = self.regions.remove(index);
        let mut working = false;
        if let Close::Painting(mut painter) = region.ground {
            working = true;
            painter.paint_rows(land, 1);
            region.ground = if painter.is_finished() {
                match Picture::finish(painter) {
                    Some(picture) => Close::Painted(picture),
                    None => return false,
                }
            } else {
                Close::Painting(painter)
            };
        }
        self.regions.push(region);
        working
    }

    pub fn edition(&self) -> u32 {
        self.edition
    }

    pub fn land(&self) -> Option<&Landscape> {
        self.land.as_ref()
    }

    /// Trees and rocks of the open region, north first.
    pub fn growth(&self, ctx: &Context<'_>) -> &[Growth] {
        region_window(ctx)
            .and_then(|window| self.regions.iter().find(|region| region.window == window))
            .map_or(&[], |region| region.growth.as_slice())
    }

    /// Before the land is shaped nothing is confirmed, so nothing is claimed.
    pub fn is_land(&self, normalized: [f32; 2]) -> bool {
        self.land
            .as_ref()
            .is_some_and(|land| land.is_land(normalized))
    }
}

/// The country window the open region shows, if one is open.
pub fn region_window(ctx: &Context<'_>) -> Option<Rect> {
    let MapScope::Region(region) = ctx.navigation.scope() else {
        return None;
    };
    let [x, y, w, h] = ctx.campaign_view?.world.region_window(region)?;
    Some(Rect::new(x, y, w, h))
}

pub(super) fn draw(ctx: &Context<'_>) {
    let map = ctx.view.bounds();
    draw_rectangle(0.0, 0.0, map.w, map.h, DEEP_WATER);
    let Some(country) = &ctx.ground.country else {
        if ctx.state.screen == Screen::Campaign {
            let at = vec2(map.w * 0.5, map.h * 0.5);
            centered(ctx, &ctx.text("drawing_land"), at, 21.0, CREAM);
        }
        return;
    };
    if ctx.state.screen != Screen::Campaign {
        let window = vec2(map.w, map.h);
        let image = country.texture.size();
        let size = image * (window / image).max_element();
        let corner = (window - size) * 0.5;
        picture(&country.texture, corner, size, None, country.opacity(ctx));
        return;
    }
    let corner = ctx.view.project(Vec2::ZERO);
    let size = ctx.view.extent() * ctx.view.camera.zoom();
    let Some(window) = region_window(ctx) else {
        picture(&country.texture, corner, size, None, country.opacity(ctx));
        return;
    };
    // The same ground enlarged stands in until the closer picture is ready.
    let region = ctx
        .ground
        .regions
        .iter()
        .find_map(|region| match &region.ground {
            Close::Painted(picture) if region.window == window => Some(picture),
            _ => None,
        });
    let opacity = region.map_or(0.0, |picture| picture.opacity(ctx));
    if opacity < 1.0 {
        let image = country.texture.size();
        let source = Rect::new(
            window.x * image.x,
            window.y * image.y,
            window.w * image.x,
            window.h * image.y,
        );
        picture(
            &country.texture,
            corner,
            size,
            Some(source),
            country.opacity(ctx),
        );
    }
    if let Some(region) = region {
        picture(&region.texture, corner, size, None, opacity);
    }
}

fn picture(texture: &Texture2D, corner: Vec2, size: Vec2, source: Option<Rect>, opacity: f32) {
    draw_texture_ex(
        texture,
        corner.x,
        corner.y,
        Color::new(1.0, 1.0, 1.0, opacity),
        DrawTextureParams {
            dest_size: Some(size),
            source,
            ..Default::default()
        },
    );
}
