//! Turns landforms into one shaded ground picture, a few rows at a time.

use super::{field::smoothstep, Ground, Landscape};
use macroquad::prelude::{vec2, Image, Rect, Vec2};
use macroquad_toolkit::noise::{seeded_cell, seeded_fractal, seeded_gradient};

type Rgb = [f32; 3];

const DEEP: Rgb = [0.118, 0.255, 0.310];
const SHALLOW: Rgb = [0.310, 0.490, 0.500];
const FOAM: Rgb = [0.640, 0.720, 0.660];
const SAND: Rgb = [0.760, 0.690, 0.500];
const MEADOW: Rgb = [0.520, 0.560, 0.330];
const DRY: Rgb = [0.680, 0.630, 0.410];
const WOOD: Rgb = [0.215, 0.315, 0.195];
const WOOD_LIGHT: Rgb = [0.330, 0.410, 0.225];
const FEN: Rgb = [0.370, 0.410, 0.290];
const ROCK: Rgb = [0.500, 0.465, 0.400];
const SCREE: Rgb = [0.610, 0.565, 0.470];
const SNOW: Rgb = [0.905, 0.905, 0.870];
const RIVER: Rgb = [0.270, 0.465, 0.505];
const CROP: [Rgb; 4] = [
    [0.715, 0.635, 0.380],
    [0.610, 0.600, 0.345],
    [0.510, 0.555, 0.315],
    [0.620, 0.535, 0.365],
];

/// Resumable so a browser can keep drawing frames while the land appears.
pub struct GroundPainter {
    window: Rect,
    width: u16,
    height: u16,
    /// Close views resolve leaves, tussocks and ploughing that would only alias
    /// across the whole country.
    close: bool,
    row: usize,
    /// Relief of the previous row; slopes need only one neighbour each way.
    above: Vec<f32>,
    pixels: Vec<u8>,
}

impl GroundPainter {
    /// `window` is in map units.
    pub fn new(window: Rect, width: u16, height: u16) -> Self {
        Self {
            window,
            width,
            height,
            close: window.w / f32::from(width) < 0.0002,
            row: 0,
            above: Vec::new(),
            pixels: Vec::with_capacity(usize::from(width) * usize::from(height) * 4),
        }
    }

    pub fn is_finished(&self) -> bool {
        self.row >= usize::from(self.height)
    }

    pub fn progress(&self) -> f32 {
        self.row as f32 / f32::from(self.height.max(1))
    }

    pub fn paint_rows(&mut self, land: &Landscape, rows: usize) {
        let step = self.window.w / f32::from(self.width);
        let columns = usize::from(self.width);
        for _ in 0..rows {
            if self.is_finished() {
                return;
            }
            if self.above.is_empty() {
                self.above = (0..columns)
                    .map(|column| {
                        let at = self.point(column, 0) - vec2(0.0, step);
                        relief(land, at, &land.ground(at), self.close).height
                    })
                    .collect();
            }
            let before = self.point(0, self.row) - vec2(step, 0.0);
            let mut left = relief(land, before, &land.ground(before), self.close).height;
            for column in 0..columns {
                let at = self.point(column, self.row);
                let ground = land.ground(at);
                let surface = relief(land, at, &ground, self.close);
                let height = surface.height;
                let slope = vec2(height - left, height - self.above[column]) / step;
                let color = color(land, at, &ground, &surface, slope);
                self.pixels
                    .extend(color.map(|value| (value.clamp(0.0, 1.0) * 255.0 + 0.5) as u8));
                self.pixels.push(255);
                left = height;
                self.above[column] = height;
            }
            self.row += 1;
        }
    }

    /// The picture, once every row has been painted.
    pub fn into_image(self) -> Option<Image> {
        self.is_finished().then_some(Image {
            width: self.width,
            height: self.height,
            bytes: self.pixels,
        })
    }

    fn point(&self, column: usize, row: usize) -> Vec2 {
        vec2(
            self.window.x + (column as f32 + 0.5) * self.window.w / f32::from(self.width),
            self.window.y + (row as f32 + 0.5) * self.window.h / f32::from(self.height),
        )
    }
}

#[derive(Default)]
struct Surface {
    /// In map units, including crags and treetops.
    height: f32,
    crags: f32,
    crown: f32,
    tone: f32,
}

fn relief(land: &Landscape, at: Vec2, ground: &Ground, close: bool) -> Surface {
    let mut surface = Surface::default();
    if !ground.is_land() {
        return surface;
    }
    let seed = land.seed;
    let mut height =
        ground.height * 0.030 + seeded_fractal(seed ^ 401, at.x * 90.0, at.y * 90.0, 3) * 0.00045;
    if close {
        height += seeded_fractal(seed ^ 409, at.x * 1500.0, at.y * 1500.0, 2) * 0.000022;
    }
    let mountain = (ground.mountain - 0.02).max(0.0);
    if mountain > 0.0 {
        surface.crags = crags(seed, at, mountain);
        height += mountain * surface.crags * 0.0200;
    }
    // Ground meets the sea gently, so shorelines cast no false cliffs.
    height *= smoothstep(0.0, 0.0060, ground.shore);
    if ground.forest > 0.01 {
        (surface.crown, surface.tone) = canopy(land, at, close);
        height += surface.crown * 0.0010;
    }
    surface.height = height;
    surface
}

/// Tent-shaped ridges: straight flanks meeting at crests, finer ones on the slopes.
/// Low hills keep only the broad shape; bare rock breaks up at every scale.
fn crags(seed: u32, at: Vec2, mountain: f32) -> f32 {
    let bend = vec2(
        seeded_gradient(seed ^ 501, at.x * 34.0, at.y * 34.0),
        seeded_gradient(seed ^ 503, at.x * 34.0, at.y * 34.0),
    ) * 0.007;
    let at = at + bend;
    let (mut total, mut strength, mut scale, mut carry) = (0.0, 0.55, 58.0, 1.0);
    for octave in 0..5 {
        let wave = seeded_gradient(seed ^ (601 + octave * 7), at.x * scale, at.y * scale);
        let crest = (1.0 - wave.abs() * 1.5).max(0.0);
        total += crest * strength * carry;
        carry = 0.35 + 0.65 * crest;
        strength *= 0.24 + 0.26 * smoothstep(0.15, 0.75, mountain);
        scale *= 2.1;
    }
    total
}

/// Rounded crowns on a jittered lattice: height and a per-tree tone. Each tree
/// stands or not by the cover at its trunk, so wood edges never slice a crown.
fn canopy(land: &Landscape, at: Vec2, close: bool) -> (f32, f32) {
    const SPACING: f32 = 0.00125;
    let mut grid = at / SPACING;
    if close {
        // Uneven crowns: boughs break the outline before leaves break the light.
        grid += vec2(
            seeded_gradient(land.seed ^ 703, grid.x * 2.3, grid.y * 2.3),
            seeded_gradient(land.seed ^ 705, grid.x * 2.3, grid.y * 2.3),
        ) * 0.24;
    }
    let (cx, cy) = (grid.x.floor() as i32, grid.y.floor() as i32);
    let mut best = (0.0_f32, 0.5_f32);
    for y in cy - 1..=cy + 1 {
        for x in cx - 1..=cx + 1 {
            let hash = seeded_cell(land.seed ^ 701, x, y);
            let unit = |shift: u32| ((hash >> shift) & 255) as f32 / 255.0;
            let trunk = vec2(
                x as f32 + 0.15 + 0.7 * unit(8),
                y as f32 + 0.15 + 0.7 * unit(16),
            );
            let away = grid.distance(trunk) / (0.50 + 0.38 * unit(24));
            if away >= 1.0 {
                continue;
            }
            let height = (1.0 - away * away).sqrt() * (0.65 + 0.35 * unit(4));
            if height > best.0 && 0.12 + unit(0) * 0.6 < land.forest.near(trunk * SPACING) {
                best = (height, unit(12));
            }
        }
    }
    if close && best.0 > 0.0 {
        let leaves = seeded_fractal(land.seed ^ 707, grid.x * 4.5, grid.y * 4.5, 2);
        best.0 = (best.0 * (0.96 + 0.24 * leaves)).max(0.05);
    }
    best
}

fn color(land: &Landscape, at: Vec2, ground: &Ground, surface: &Surface, slope: Vec2) -> Rgb {
    let seed = land.seed;
    let mottle = seeded_fractal(seed ^ 801, at.x * 55.0, at.y * 55.0, 4);
    if ground.shore <= 0.0 {
        return sea(seed, at, -ground.shore, mottle);
    }
    if ground.fresh <= 0.0 {
        let depth = smoothstep(0.0, 0.0022, -ground.fresh);
        return mix(FOAM, RIVER, 0.55 + 0.45 * depth).map(|value| value * (1.0 + mottle * 0.06));
    }
    let base = cover_color(land, at, ground, surface, mottle);
    // Low north-west light, as on a relief model lying on a table.
    let rise = (slope.x * 0.62 + slope.y * 0.78) / (1.0 + slope.length_squared()).sqrt();
    let light = (1.0 + rise * if rise > 0.0 { 0.48 } else { 0.62 }).clamp(0.42, 1.45);
    let warm = (light - 1.0).clamp(-0.5, 0.4);
    let tint = [1.0 + warm * 0.08, 1.0, 1.0 - warm * 0.14];
    // Damp, dark banks keep narrow water readable against pale ground.
    let bank = 1.0 - smoothstep(0.0, 0.0016, ground.fresh);
    let edge = 1.0 - smoothstep(0.0, 0.0011, ground.shore);
    let shade = light * (1.0 - bank * 0.34 - edge * 0.22) * (1.0 + mottle * 0.07);
    [0, 1, 2].map(|index| base[index] * tint[index] * shade)
}

/// Unlit ground colour.
fn cover_color(land: &Landscape, at: Vec2, ground: &Ground, surface: &Surface, mottle: f32) -> Rgb {
    let seed = land.seed;
    let broad = land.dryness.near(at);
    let mut base = mix(MEADOW, DRY, smoothstep(-0.35, 0.45, broad + mottle * 0.5));
    base = mix(base, FEN, ground.marsh * 0.75);
    if ground.marsh > 0.25 {
        let pool = seeded_fractal(seed ^ 821, at.x * 210.0, at.y * 330.0, 3);
        let wet = smoothstep(0.12, 0.26, pool) * smoothstep(0.25, 0.7, ground.marsh);
        base = mix(base, RIVER, wet * 0.8);
    }
    if ground.farmland > 0.02 {
        if let Some(field) = parcel(land, at) {
            base = mix(base, field, 0.72);
        }
    }
    let stone = smoothstep(0.14, 0.46, ground.mountain + mottle * 0.16);
    if stone > 0.0 {
        base = mix(base, mix(ROCK, SCREE, 0.5 + mottle), stone);
        let cold = 0.30 * (1.0 - smoothstep(0.02, 0.22, at.y));
        let peak = ground.mountain * (0.35 + surface.crags * 0.75) + mottle * 0.14;
        base = mix(
            base,
            SNOW,
            smoothstep(0.80 - cold, 0.96 - cold, peak) * stone,
        );
    }
    if ground.forest > 0.01 {
        base = if surface.crown > 0.0 {
            mix(WOOD, WOOD_LIGHT, surface.tone * 0.6 + surface.crown * 0.4)
        } else {
            // Undergrowth, darker where a crown to the north-west shades it.
            let shade = canopy(land, at - vec2(0.00045, 0.00055), false).0.min(0.5);
            mix(
                base,
                WOOD,
                smoothstep(0.1, 0.6, ground.forest) * 0.5 + shade,
            )
        };
    }
    let beach = 0.0042 + mottle.max(0.0) * 0.003;
    mix(SAND, base, smoothstep(0.0006, beach, ground.shore))
}

fn sea(seed: u32, at: Vec2, depth: f32, mottle: f32) -> Rgb {
    let swell = seeded_gradient(seed ^ 901, at.x * 24.0, at.y * 60.0) * 0.004;
    let mut color = mix(SHALLOW, DEEP, smoothstep(0.0, 0.052, depth + swell));
    // Engraved offshore lines, as on a printed chart.
    for (offset, strength) in [(0.0040, 0.30), (0.0085, 0.18), (0.0140, 0.10)] {
        let line = 1.0 - smoothstep(0.0, 0.0007, (depth - offset).abs());
        color = mix(color, FOAM, line * strength);
    }
    let surf = 1.0 - smoothstep(0.0, 0.0016, depth);
    mix(color, FOAM, surf * 0.75).map(|value| value * (1.0 + mottle * 0.07))
}

/// Irregular strips grouped into blocks that share a direction. A block is farmed
/// or fallow as a whole, by the cover at its centre.
fn parcel(land: &Landscape, at: Vec2) -> Option<Rgb> {
    const BLOCK: f32 = 0.0085;
    let seed = land.seed;
    let bend = seeded_gradient(seed ^ 907, at.x * 70.0, at.y * 70.0) * 0.0012;
    let at = at + vec2(bend, -bend);
    let grid = at / BLOCK;
    let (cx, cy) = (grid.x.floor() as i32, grid.y.floor() as i32);
    let (mut nearest, mut second, mut owner) = (f32::INFINITY, f32::INFINITY, (0, Vec2::ZERO));
    for y in cy - 1..=cy + 1 {
        for x in cx - 1..=cx + 1 {
            let hash = seeded_cell(seed ^ 911, x, y);
            let center = vec2(
                x as f32 + (hash & 255) as f32 / 255.0,
                y as f32 + ((hash >> 8) & 255) as f32 / 255.0,
            );
            let away = grid.distance(center);
            if away < nearest {
                second = nearest;
                nearest = away;
                owner = (hash, center);
            } else {
                second = second.min(away);
            }
        }
    }
    let (owner, center) = owner;
    let center = center * BLOCK;
    let suited = land.farmland.near(center) * (1.0 - land.marsh.near(center) * 0.8);
    if 0.18 + ((owner >> 16) & 255) as f32 / 255.0 * 0.7 > suited {
        return None;
    }
    let angle = ((owner >> 4) & 255) as f32 / 255.0 * std::f32::consts::PI;
    let across = (at.x * angle.cos() + at.y * angle.sin()) / 0.0023;
    let strip = across.floor();
    let tone = CROP[(seeded_cell(owner, strip as i32, 0) & 3) as usize];
    Some(if second - nearest < 0.07 {
        mix(tone, WOOD, 0.6)
    } else if across - strip < 0.09 {
        mix(tone, WOOD, 0.25)
    } else {
        let furrow = 1.0 + 0.04 * (across * 5.0 * std::f32::consts::TAU).sin();
        tone.map(|value| value * furrow)
    })
}

fn mix(from: Rgb, to: Rgb, amount: f32) -> Rgb {
    let amount = amount.clamp(0.0, 1.0);
    [0, 1, 2].map(|index| from[index] + (to[index] - from[index]) * amount)
}
