//! A tiny depth-buffered renderer: low-poly solids, one sun, plain ground shadows.

use super::model::{Ball, Face, Model, Patch, Rgb, Skin};
use macroquad::prelude::{vec2, vec3, Image, Vec2, Vec3};
use macroquad_toolkit::noise::{seeded_cell, seeded_gradient};

/// How much of the ground plane and of height the tilted view keeps.
const GROUND: f32 = 0.64;
const UPRIGHT: f32 = 0.77;
/// Toward the sun: low in the north-west, as on the painted ground.
const SUN: Vec3 = Vec3::new(-0.552, -0.452, 0.700);
const SAMPLES: usize = 2;
const EMPTY: f32 = f32::NEG_INFINITY;
const SHADOW: [f32; 4] = [0.07, 0.09, 0.08, 0.42];
const MARGIN: f32 = 2.0;

/// A finished image and where the subject's ground point lies in it.
pub struct Picture {
    pub image: Image,
    /// Picture pixels from the top-left corner.
    pub anchor: Vec2,
    pub density: f32,
}

/// One picture being drawn in short steps.
pub struct Bake {
    model: Model,
    density: f32,
    /// Output size; buffers are `SAMPLES` times larger each way.
    width: usize,
    height: usize,
    origin: Vec2,
    color: Vec<Rgb>,
    depth: Vec<f32>,
    shadow: Vec<bool>,
    /// One cell for each output pixel; the ground needs no finer edges.
    ground: Vec<[f32; 4]>,
    step: usize,
    pixels: Vec<u8>,
}

impl Bake {
    pub(super) fn new(model: Model, density: f32) -> Self {
        let (low, high) = extent(&model);
        let size = ((high - low) * density).ceil();
        let (width, height) = (size.x.max(1.0) as usize, size.y.max(1.0) as usize);
        let cells = width * height * SAMPLES * SAMPLES;
        Self {
            density,
            width,
            height,
            origin: -low,
            color: vec![[0.0; 3]; cells],
            depth: vec![EMPTY; cells],
            shadow: vec![false; cells],
            ground: vec![[0.0; 4]; width * height],
            step: 0,
            pixels: Vec::with_capacity(width * height * 4),
            model,
        }
    }

    /// One short piece of work; the picture once it is complete.
    pub fn advance(&mut self) -> Option<Picture> {
        let model = std::mem::take(&mut self.model);
        let mut step = self.step;
        let stages = [
            model.patches.len(),
            model.plots.len(),
            model.faces.len(),
            model.balls.len(),
        ];
        let stage = stages.iter().position(|count| {
            let here = step < *count;
            if !here {
                step -= count;
            }
            here
        });
        match stage {
            Some(0) => self.stain(&model.patches[step]),
            Some(1) => self.face(&model.plots[step], true),
            Some(2) => self.face(&model.faces[step], false),
            Some(3) => self.ball(&model.balls[step]),
            _ => self.finish_row(step),
        }
        self.model = model;
        self.step += 1;
        (self.pixels.len() == self.width * self.height * 4).then(|| Picture {
            image: Image {
                width: self.width as u16,
                height: self.height as u16,
                bytes: std::mem::take(&mut self.pixels),
            },
            anchor: self.origin * self.density,
            density: self.density,
        })
    }

    /// Samples per map pixel.
    fn scale(&self) -> f32 {
        self.density * SAMPLES as f32
    }

    fn project(&self, at: Vec3) -> Vec2 {
        (flat(at) + self.origin) * self.scale()
    }

    fn columns(&self) -> usize {
        self.width * SAMPLES
    }

    /// Visit every sample in a box given in sample coordinates.
    fn span(&self, low: Vec2, high: Vec2) -> impl Iterator<Item = (usize, Vec2)> {
        let columns = self.columns();
        let rows = self.height * SAMPLES;
        let x = low.x.max(0.0) as usize..(high.x.ceil().max(0.0) as usize).min(columns);
        let y = low.y.max(0.0) as usize..(high.y.ceil().max(0.0) as usize).min(rows);
        y.flat_map(move |row| {
            x.clone().map(move |column| {
                let at = vec2(column as f32 + 0.5, row as f32 + 0.5);
                (row * columns + column, at)
            })
        })
    }

    fn stain(&mut self, patch: &Patch) {
        let center = (flat(patch.at.extend(0.0)) + self.origin) * self.density;
        for row in 0..self.height {
            for column in 0..self.width {
                let at = vec2(column as f32 + 0.5, row as f32 + 0.5);
                let away = (at - center) / self.density / vec2(1.0, GROUND);
                if away.length_squared() > patch.radius * patch.radius * 1.6 {
                    continue;
                }
                let ragged = 1.0 + 0.45 * seeded_gradient(19, away.x * 0.13 + 7.0, away.y * 0.13);
                let distance = away.length() * ragged / patch.radius;
                let cover = ((1.0 - distance) * 2.2).clamp(0.0, 1.0) * patch.strength;
                let index = row * self.width + column;
                let grain = 0.94 + 0.12 * (seeded_cell(5, index as i32, 3) & 255) as f32 / 255.0;
                let color = patch.color.map(|value| value * grain);
                lay(&mut self.ground[index], color, cover);
            }
        }
    }

    fn face(&mut self, face: &Face, is_ground: bool) {
        let points = &face.points;
        let along = (points[1] - points[0]).normalize_or_zero();
        let mut normal = along.cross(points[2] - points[0]).normalize_or_zero();
        // Nearer surfaces hide the far side, so every visible face looks this way.
        if normal.dot(vec3(0.0, UPRIGHT, GROUND)) < 0.0 {
            normal = -normal;
        }
        let up = normal.cross(along);
        let light = light(normal);
        for index in 1..points.len() - 1 {
            let corners = [points[0], points[index], points[index + 1]];
            if !is_ground {
                let cast = corners.map(|at| self.project(shade_point(at)));
                self.triangle(cast, |bake, cell, _| bake.shadow[cell] = true);
            }
            let screen = corners.map(|at| self.project(at));
            self.triangle(screen, |bake, cell, weights| {
                let at = corners[0] * weights.x + corners[1] * weights.y + corners[2] * weights.z;
                let local = at - points[0];
                let texture = skin(face.skin, local.dot(along), local.dot(up).abs());
                let grain = 0.95 + 0.10 * (seeded_cell(11, cell as i32, 1) & 255) as f32 / 255.0;
                let color = face.color.map(|value| value * light * texture * grain);
                if is_ground {
                    let columns = bake.columns();
                    let (x, y) = (cell % columns / SAMPLES, cell / columns / SAMPLES);
                    lay(&mut bake.ground[y * bake.width + x], color, 0.45);
                } else {
                    bake.put(cell, depth(at), color);
                }
            });
        }
    }

    fn ball(&mut self, ball: &Ball) {
        let scale = self.scale();
        let rise = ball.radius * ball.squash;
        let center = self.project(ball.at);
        let shadow = self.project(shade_point(ball.at));
        let cast = vec2(ball.radius, ball.radius * GROUND) * scale;
        for (cell, at) in self.span(shadow - cast, shadow + cast) {
            if ((at - shadow) / cast).length_squared() < 1.0 {
                self.shadow[cell] = true;
            }
        }
        let tall = (ball.radius * GROUND).hypot(rise * UPRIGHT);
        let reach = vec2(ball.radius, tall) * scale;
        for (cell, at) in self.span(center - reach, center + reach) {
            let unit = (at - center) / reach;
            let spare = 1.0 - unit.length_squared();
            if spare <= 0.0 {
                continue;
            }
            let toward = spare.sqrt();
            // Undo the tilt: screen down and toward the viewer give south and height.
            let normal = vec3(
                unit.x,
                unit.y * GROUND + toward * UPRIGHT,
                toward * GROUND - unit.y * UPRIGHT,
            );
            let place = at / scale * 0.55;
            let clump = seeded_gradient(23, place.x * 1.3, place.y * 1.3)
                + 0.6 * seeded_gradient(29, place.x * 3.1, place.y * 3.1);
            let light = light(normal) * (1.0 + clump * 0.34);
            let near = depth(ball.at) + toward * ball.radius + clump * 0.7;
            self.put(cell, near, ball.color.map(|value| value * light));
        }
    }

    fn put(&mut self, cell: usize, depth: f32, color: Rgb) {
        if depth > self.depth[cell] {
            self.depth[cell] = depth;
            self.color[cell] = color;
        }
    }

    fn triangle(&mut self, [a, b, c]: [Vec2; 3], mut put: impl FnMut(&mut Self, usize, Vec3)) {
        let area = (b - a).perp_dot(c - a);
        if area.abs() < 1e-4 {
            return;
        }
        for (cell, at) in self.span(a.min(b).min(c), a.max(b).max(c)) {
            let weights = vec3(
                (c - b).perp_dot(at - b),
                (a - c).perp_dot(at - c),
                (b - a).perp_dot(at - a),
            ) / area;
            if weights.min_element() >= -0.001 {
                put(self, cell, weights);
            }
        }
    }

    fn finish_row(&mut self, row: usize) {
        let columns = self.columns();
        for column in 0..self.width {
            let mut total = [0.0_f32; 4];
            for y in row * SAMPLES..(row + 1) * SAMPLES {
                for x in column * SAMPLES..(column + 1) * SAMPLES {
                    let color = self.sample(y * columns + x, x, y);
                    for (sum, value) in total.iter_mut().zip(color) {
                        *sum += value;
                    }
                }
            }
            let alpha = total[3].max(1e-4);
            let byte = |value: f32| (value.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            self.pixels.extend([
                byte(total[0] / alpha),
                byte(total[1] / alpha),
                byte(total[2] / alpha),
                byte(total[3] / (SAMPLES * SAMPLES) as f32),
            ]);
        }
    }

    /// Premultiplied colour of one sample.
    fn sample(&self, cell: usize, x: usize, y: usize) -> [f32; 4] {
        let depth = self.depth[cell];
        if depth > EMPTY {
            // Ink the outline of anything standing clear of what is behind it.
            let behind = |there: usize| self.depth[there] < depth - 3.0;
            let columns = self.columns();
            let edge = x < SAMPLES
                || y < SAMPLES
                || x + SAMPLES >= columns
                || behind(cell - SAMPLES)
                || behind(cell + SAMPLES)
                || behind(cell - columns * SAMPLES);
            let ink = if edge { 0.58 } else { 1.0 };
            let [r, g, b] = self.color[cell];
            return [r * ink, g * ink, b * ink, 1.0];
        }
        let [r, g, b, cover] = self.ground[y / SAMPLES * self.width + x / SAMPLES];
        let shade = if self.shadow[cell] { SHADOW[3] } else { 0.0 };
        let keep = cover * (1.0 - shade);
        [
            r * keep + SHADOW[0] * shade,
            g * keep + SHADOW[1] * shade,
            b * keep + SHADOW[2] * shade,
            shade + keep,
        ]
    }
}

/// Blend one colour over a straight-alpha cell.
fn lay(cell: &mut [f32; 4], color: Rgb, cover: f32) {
    let total = cover + cell[3] * (1.0 - cover);
    if total > 0.0 {
        for (under, over) in cell.iter_mut().zip(color) {
            *under += (over - *under) * cover / total;
        }
        cell[3] = total;
    }
}

fn flat(at: Vec3) -> Vec2 {
    vec2(at.x, at.y * GROUND - at.z * UPRIGHT)
}

fn depth(at: Vec3) -> f32 {
    at.y * UPRIGHT + at.z * GROUND
}

/// Where the sun throws the shadow of a point.
fn shade_point(at: Vec3) -> Vec3 {
    let run = at.z / SUN.z;
    vec3(at.x - SUN.x * run, at.y - SUN.y * run, 0.0)
}

fn light(normal: Vec3) -> f32 {
    0.60 + 0.56 * normal.dot(SUN).max(0.0) + 0.06 * normal.y
}

fn skin(skin: Skin, u: f32, v: f32) -> f32 {
    let wrap = |value: f32, size: f32| (value / size).rem_euclid(1.0);
    match skin {
        Skin::Plain => 1.0,
        Skin::Courses => {
            let row = (v / 2.2).floor();
            let chip = seeded_cell(3, (u / 2.4 + row * 0.5).floor() as i32, row as i32) & 255;
            0.86 + 0.14 * wrap(v, 2.2) + 0.10 * chip as f32 / 255.0
        }
        Skin::Framed => {
            let post = wrap(u, 5.0);
            let window = (0.36..0.68).contains(&post) && (2.8..5.4).contains(&v);
            if window || post < 0.14 {
                0.48
            } else {
                1.0
            }
        }
        Skin::Masonry => {
            let row = (v / 2.6).floor();
            let chip = seeded_cell(7, (u / 4.2 + row * 0.5).floor() as i32, row as i32) & 255;
            let joint = if wrap(v, 2.6) < 0.16 { 0.86 } else { 1.0 };
            (0.90 + 0.14 * chip as f32 / 255.0) * joint
        }
        Skin::Boards => 0.78 + 0.30 * (wrap(u, 2.2) * std::f32::consts::PI).sin(),
        Skin::Furrows => 0.86 + 0.16 * (wrap(v, 4.0) * std::f32::consts::PI).sin(),
    }
}

fn extent(model: &Model) -> (Vec2, Vec2) {
    let mut low = Vec2::splat(-1.0);
    let mut high = Vec2::splat(1.0);
    let mut include = |at: Vec2, reach: Vec2| {
        low = low.min(at - reach);
        high = high.max(at + reach);
    };
    for patch in &model.patches {
        let reach = vec2(patch.radius, patch.radius * GROUND) * 1.25;
        include(flat(patch.at.extend(0.0)), reach);
    }
    for at in model.plots.iter().flat_map(|face| &face.points) {
        include(flat(*at), Vec2::ZERO);
    }
    for at in model.faces.iter().flat_map(|face| &face.points) {
        include(flat(*at), Vec2::ZERO);
        include(flat(shade_point(*at)), Vec2::ZERO);
    }
    for ball in &model.balls {
        let reach = Vec2::splat(ball.radius * ball.squash.max(1.0));
        include(flat(ball.at), reach);
        include(flat(shade_point(ball.at)), reach);
    }
    (low - MARGIN, high + MARGIN)
}
