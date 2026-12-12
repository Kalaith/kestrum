//! Restrained political ink, clipped to known land and kept until it changes.
//!
//! The map has no administrative polygons. Known places partition the land
//! around them; the lines are display ink, never movement tiles.

use super::*;
use macroquad_toolkit::{colors::with_alpha, noise::seeded_gradient};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Claim {
    at: Vec2,
    owner: Option<FactionId>,
    color: Color,
    /// What the map mode lays over this land.
    tint: Option<Color>,
    known: bool,
    is_own: bool,
    is_enemy: bool,
}

#[derive(Clone, Copy)]
struct Border {
    start: Vec2,
    end: Vec2,
    /// On the `left` side of start to end, then the other.
    left: Color,
    right: Color,
    /// Between the player and a kingdom at war with them.
    is_front: bool,
}

/// World-space distance between sampled corners; crossings are solved, not snapped.
const STEP: f32 = 18.0;
const TINT_WIDTH: u16 = 800;
const BORDER_SHADOW_WIDTH: f32 = 6.5;
const BORDER_RAIL_OFFSET: f32 = 1.6;
const BORDER_RAIL_WIDTH: f32 = 2.0;
const BORDER_SHADOW_ALPHA: f32 = 0.94;
/// Outside the political map borders only hint at who holds what.
const QUIET_BORDER_WIDTH: f32 = 3.0;
const QUIET_BORDER_ALPHA: f32 = 0.62;
const FRONT_WIDTH: f32 = 10.0;
const MAX_BORDER_QUADS: usize = 512;

/// Everything the ink depends on. Pan and zoom are deliberately absent.
#[derive(Clone, PartialEq)]
struct Facts {
    claims: Vec<Claim>,
    exploration: Option<MapExploration>,
    window: Option<Rect>,
    extent: Vec2,
    edition: u32,
}

#[derive(Default)]
pub struct PoliticalInk {
    facts: Option<Facts>,
    tint: Option<Texture2D>,
    /// The tint just replaced, which a new mode fades out.
    before: Option<Texture2D>,
    borders: Vec<Border>,
}

impl PoliticalInk {
    /// Redraw only when ownership, knowledge, scope or the land itself changed.
    pub fn refresh(&mut self, ctx: &Context<'_>) {
        let facts = Facts {
            claims: claims(ctx),
            exploration: map_exploration(ctx),
            window: super::super::region_window(ctx),
            extent: ctx.view.extent(),
            edition: ctx.ground.edition(),
        };
        if self.facts.as_ref() == Some(&facts) {
            return;
        }
        self.borders.clear();
        self.before = self.tint.take();
        if !facts.claims.is_empty() && ctx.ground.land().is_some() {
            let survey = Survey::new(ctx, &facts);
            self.borders = survey.borders();
            let is_tinted = facts.claims.iter().any(|claim| claim.tint.is_some());
            self.tint = is_tinted.then(|| survey.tint());
        }
        self.facts = Some(facts);
    }
}

pub(super) fn draw(ctx: &Context<'_>) {
    let ink = ctx.political_ink;
    let arrived = ctx.motion.mode();
    for (tint, opacity) in [(&ink.before, 1.0 - arrived), (&ink.tint, arrived)] {
        let Some(tint) = tint.as_ref().filter(|_| opacity > 0.0) else {
            continue;
        };
        let corner = ctx.view.project(Vec2::ZERO);
        draw_texture_ex(
            tint,
            corner.x,
            corner.y,
            with_alpha(WHITE, opacity),
            DrawTextureParams {
                dest_size: Some(ctx.view.extent() * ctx.view.camera.zoom()),
                ..Default::default()
            },
        );
    }
    let sight = ctx.view.bounds();
    let visible: Vec<Border> = ink
        .borders
        .iter()
        .map(|border| Border {
            start: ctx.view.project(border.start),
            end: ctx.view.project(border.end),
            ..*border
        })
        .filter(|border| {
            let low = border.start.min(border.end) - Vec2::splat(BORDER_SHADOW_WIDTH);
            let high = border.start.max(border.end) + Vec2::splat(BORDER_SHADOW_WIDTH);
            low.x < sight.w && low.y < sight.h && high.x > 0.0 && high.y > 0.0
        })
        .collect();
    if ctx.reading.mode != MapMode::Political && !ctx.preferences.high_contrast {
        let width = QUIET_BORDER_WIDTH * 0.5;
        for (side, offset) in [(false, width * 0.5), (true, -width * 0.5)] {
            strokes(&visible, offset, width, |border| {
                let color = if side { border.right } else { border.left };
                with_alpha(color, QUIET_BORDER_ALPHA)
            });
        }
        return;
    }
    let fronts: Vec<Border> = visible
        .iter()
        .filter(|border| border.is_front)
        .copied()
        .collect();
    strokes(&fronts, 0.0, FRONT_WIDTH, |_| modes::ENEMY);
    let shadow = with_alpha(INK, BORDER_SHADOW_ALPHA);
    strokes(&visible, 0.0, BORDER_SHADOW_WIDTH, |_| shadow);
    strokes(&visible, BORDER_RAIL_OFFSET, BORDER_RAIL_WIDTH, |border| {
        border.left
    });
    strokes(&visible, -BORDER_RAIL_OFFSET, BORDER_RAIL_WIDTH, |border| {
        border.right
    });
}

fn strokes(borders: &[Border], offset: f32, width: f32, color: impl Fn(&Border) -> Color) {
    for chunk in borders.chunks(MAX_BORDER_QUADS) {
        let mut mesh = Mesh {
            vertices: Vec::new(),
            indices: Vec::new(),
            texture: None,
        };
        for border in chunk {
            let along = (border.end - border.start).normalize_or_zero();
            let left = vec2(along.y, -along.x);
            // A slight overlap closes the hairline gap where a curve turns.
            let start = border.start + left * offset - along * 0.6;
            let end = border.end + left * offset + along * 0.6;
            let half = left * (width * 0.5);
            let index = mesh.vertices.len() as u16;
            for point in [start + half, end + half, end - half, start - half] {
                mesh.vertices
                    .push(Vertex::new(point.x, point.y, 0.0, 0.0, 0.0, color(border)));
            }
            mesh.indices
                .extend([index, index + 1, index + 2, index, index + 2, index + 3]);
        }
        draw_mesh(&mesh);
    }
}

/// Claims sampled at the corners of a world-space grid.
struct Survey<'a> {
    ctx: &'a Context<'a>,
    facts: &'a Facts,
    columns: usize,
    rows: usize,
    /// Nearest claim, where it is known and the ground is explored.
    corners: Vec<Option<usize>>,
}

impl<'a> Survey<'a> {
    fn new(ctx: &'a Context<'a>, facts: &'a Facts) -> Self {
        let columns = (facts.extent.x / STEP).ceil() as usize + 1;
        let rows = (facts.extent.y / STEP).ceil() as usize + 1;
        let mut survey = Self {
            ctx,
            facts,
            columns,
            rows,
            corners: Vec::with_capacity(columns * rows),
        };
        for row in 0..rows {
            for column in 0..columns {
                let shown = survey.claim_at(corner(column, row));
                survey.corners.push(shown);
            }
        }
        survey
    }

    /// The nearest claim, where it is known and the ground is explored.
    fn claim_at(&self, point: Vec2) -> Option<usize> {
        let bent = bend(point);
        let away = |claim: &usize| self.facts.claims[*claim].at.distance_squared(bent);
        (0..self.facts.claims.len())
            .min_by(|a, b| away(a).total_cmp(&away(b)))
            .filter(|claim| {
                self.facts.claims[*claim].known
                    && self
                        .facts
                        .exploration
                        .as_ref()
                        .is_none_or(|area| area.opacity(point) < 0.04)
            })
    }

    fn cell(&self, column: usize, row: usize) -> [Option<usize>; 4] {
        let first = row * self.columns + column;
        [
            self.corners[first],
            self.corners[first + 1],
            self.corners[first + self.columns + 1],
            self.corners[first + self.columns],
        ]
    }

    fn owner(&self, claim: usize) -> Option<FactionId> {
        self.facts.claims[claim].owner
    }

    fn is_land(&self, point: Vec2) -> bool {
        let Some(land) = self.ctx.ground.land() else {
            return false;
        };
        let local = point / self.facts.extent;
        match self.facts.window {
            None => land.is_broadly_land(local.to_array()),
            // Older layouts give regions their own unrelated coordinates.
            Some(_) if !follows_country(self.ctx) => true,
            Some(window) => {
                land.is_broadly_land([window.x + local.x * window.w, window.y + local.y * window.h])
            }
        }
    }

    fn borders(&self) -> Vec<Border> {
        let mut borders = Vec::new();
        for row in 0..self.rows - 1 {
            for column in 0..self.columns - 1 {
                let [Some(a), Some(b), Some(c), Some(d)] = self.cell(column, row) else {
                    continue;
                };
                let claims = [a, b, c, d];
                let owners = claims.map(|claim| self.owner(claim));
                if owners.iter().all(|owner| *owner == owners[0]) {
                    continue;
                }
                let points = [
                    corner(column, row),
                    corner(column + 1, row),
                    corner(column + 1, row + 1),
                    corner(column, row + 1),
                ];
                // Clockwise round the cell, each crossing leaves one owner for the next.
                let crossings: Vec<(Vec2, usize, usize)> = (0..4)
                    .filter(|edge| owners[*edge] != owners[(edge + 1) % 4])
                    .map(|edge| {
                        let next = (edge + 1) % 4;
                        let (from, to) = (claims[edge], claims[next]);
                        (
                            self.crossing(points[edge], points[next], from, to),
                            from,
                            to,
                        )
                    })
                    .collect();
                if let [(start, from, to), (end, ..)] = crossings[..] {
                    self.add(&mut borders, start, end, to, from);
                } else {
                    let middle =
                        crossings.iter().map(|(at, ..)| *at).sum::<Vec2>() / crossings.len() as f32;
                    for (start, from, to) in crossings {
                        self.add(&mut borders, start, middle, to, from);
                    }
                }
            }
        }
        borders
    }

    /// Where two claims are equally near along one cell edge.
    fn crossing(&self, start: Vec2, end: Vec2, from: usize, to: usize) -> Vec2 {
        let lead = |point: Vec2| {
            let point = bend(point);
            self.facts.claims[to].at.distance_squared(point)
                - self.facts.claims[from].at.distance_squared(point)
        };
        let (before, after) = (lead(start), lead(end));
        let share = before / (before - after).max(f32::EPSILON);
        start.lerp(end, share.clamp(0.0, 1.0))
    }

    fn add(&self, borders: &mut Vec<Border>, start: Vec2, end: Vec2, left: usize, right: usize) {
        let [left, right] = [left, right].map(|claim| self.facts.claims[claim]);
        if start.distance_squared(end) > 0.01 && self.is_land((start + end) * 0.5) {
            borders.push(Border {
                start,
                end,
                left: left.color,
                right: right.color,
                is_front: (left.is_own && right.is_enemy) || (right.is_own && left.is_enemy),
            });
        }
    }

    /// The mode's faint colour over land, as one picture stretched across the map.
    fn tint(&self) -> Texture2D {
        let height = (f32::from(TINT_WIDTH) * self.facts.extent.y / self.facts.extent.x) as u16;
        let scale = self.facts.extent.x / f32::from(TINT_WIDTH);
        let mut image = Image::gen_image_color(TINT_WIDTH, height, BLANK);
        for (index, pixel) in image.get_image_data_mut().iter_mut().enumerate() {
            let (x, y) = (
                index % usize::from(TINT_WIDTH),
                index / usize::from(TINT_WIDTH),
            );
            let point = (vec2(x as f32, y as f32) + 0.5) * scale;
            let cell = self.cell(
                ((point.x / STEP) as usize).min(self.columns - 2),
                ((point.y / STEP) as usize).min(self.rows - 2),
            );
            // Cells wholly inside one claim, or outside them all, need no search.
            let claim = if cell.iter().all(|claim| *claim == cell[0]) {
                cell[0]
            } else {
                self.claim_at(point)
            };
            let Some(claim) = claim else {
                continue;
            };
            if let Some(tint) = self.facts.claims[claim]
                .tint
                .filter(|_| self.is_land(point))
            {
                *pixel = tint.into();
            }
        }
        let texture = Texture2D::from_image(&image);
        texture.set_filter(FilterMode::Linear);
        texture
    }
}

fn corner(column: usize, row: usize) -> Vec2 {
    vec2(column as f32, row as f32) * STEP
}

/// Borders wander a little, as surveyed country does.
fn bend(point: Vec2) -> Vec2 {
    let shift = |seed: u32| {
        seeded_gradient(seed, point.x / 210.0, point.y / 210.0)
            + seeded_gradient(seed ^ 1, point.x / 80.0, point.y / 80.0) * 0.35
    };
    point + vec2(shift(41), shift(43)) * 14.0
}

fn follows_country(ctx: &Context<'_>) -> bool {
    ctx.campaign_view
        .is_some_and(|view| view.world.layout_revision >= 5)
}

fn claims(ctx: &Context<'_>) -> Vec<Claim> {
    let (Some(view), Some(overview)) = (ctx.campaign_view, ctx.overview) else {
        return Vec::new();
    };
    let claim = |selection, position, owner, known| Claim {
        at: ctx.view.normalized_world(position),
        owner,
        color: faction_color(ctx, owner),
        tint: modes::land_tint(ctx, selection, owner),
        known,
        is_own: owner == Some(view.observer),
        is_enemy: modes::is_enemy(ctx, owner),
    };
    match ctx.navigation.scope() {
        MapScope::World => view
            .world
            .markers
            .iter()
            .filter_map(|marker| {
                let summary = overview.markers.get(&marker.id)?;
                Some(claim(
                    MapSelection::Marker(marker.id),
                    marker.position,
                    summary.political_owner,
                    summary.political_known,
                ))
            })
            .collect(),
        MapScope::Region(region) => view
            .world
            .region_sites(region)
            .into_iter()
            .filter_map(|site| {
                let summary = overview.sites.get(&site)?;
                let position = view.world.region_site_position(region, site)?;
                Some(claim(
                    MapSelection::Site(site),
                    position,
                    summary.controller,
                    view.known_sites.contains(&site),
                ))
            })
            .collect(),
    }
}
