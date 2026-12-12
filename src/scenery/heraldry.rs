//! Flat heraldic shapes: the eight emblems, banner cloth and army marks.

use crate::data::rules::Emblem;
use macroquad::prelude::{vec2, Image, Vec2};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Crest {
    Emblem(Emblem),
    /// Undyed cloth; tint it with the owner's colour.
    Banner,
    Crown,
    Swords,
    /// A broken chain: supply is cut off.
    Broken,
    /// A whole chain: supply holds.
    Linked,
    Marching,
    /// Work under way.
    Hammer,
}

enum Shape {
    Polygon(Vec<Vec2>),
    Circle(Vec2, f32),
    Line(Vec2, Vec2, f32),
}

/// Shapes are drawn in order; a cut removes what earlier ones drew.
#[derive(Default)]
struct Charge {
    parts: Vec<(Shape, bool)>,
}

const SAMPLES: usize = 3;

/// Draw a mark as white on nothing, `size` pixels square; the mark fills -1..1.
pub fn crest(crest: Crest, size: u16) -> Image {
    let charge = charge(crest);
    let size = usize::from(size);
    let side = (size * SAMPLES) as f32;
    let mut bytes = Vec::with_capacity(size * size * 4);
    for row in 0..size {
        for column in 0..size {
            let (mut cover, mut tone) = (0.0, 0.0);
            for sample in 0..SAMPLES * SAMPLES {
                let x = column * SAMPLES + sample % SAMPLES;
                let y = row * SAMPLES + sample / SAMPLES;
                let at = (vec2(x as f32, y as f32) + 0.5) / side * 2.0 - 1.0;
                if charge.covers(at) {
                    cover += 1.0;
                    tone += if crest == Crest::Banner {
                        cloth(at)
                    } else {
                        1.0
                    };
                }
            }
            let value = if cover > 0.0 { tone / cover } else { 1.0 };
            let alpha = cover / (SAMPLES * SAMPLES) as f32;
            bytes.extend([(value * 255.0) as u8; 3]);
            bytes.push((alpha * 255.0) as u8);
        }
    }
    Image {
        bytes,
        width: size as u16,
        height: size as u16,
    }
}

/// Folds and a darker hem.
fn cloth(at: Vec2) -> f32 {
    let folds = 0.90 + 0.10 * (at.x * 6.0 + at.y * 1.2).sin();
    let hem = if at.x.abs() > 0.66 || at.y < -0.90 {
        0.55
    } else {
        1.0
    };
    folds * hem
}

impl Charge {
    fn covers(&self, at: Vec2) -> bool {
        let mut covered = false;
        for (shape, cut) in &self.parts {
            if covered == *cut && shape.contains(at) {
                covered = !cut;
            }
        }
        covered
    }

    fn polygon(&mut self, points: &[[f32; 2]]) {
        let points = points.iter().copied().map(Vec2::from_array).collect();
        self.parts.push((Shape::Polygon(points), false));
    }

    fn mirrored(&mut self, points: &[[f32; 2]]) {
        self.polygon(points);
        let other: Vec<_> = points.iter().map(|[x, y]| [-x, *y]).collect();
        self.polygon(&other);
    }

    fn circle(&mut self, at: Vec2, radius: f32) {
        self.parts.push((Shape::Circle(at, radius), false));
    }

    fn line(&mut self, from: Vec2, to: Vec2, width: f32) {
        self.parts.push((Shape::Line(from, to, width * 0.5), false));
    }

    fn cut_circle(&mut self, at: Vec2, radius: f32) {
        self.parts.push((Shape::Circle(at, radius), true));
    }

    fn cut_line(&mut self, from: Vec2, to: Vec2, width: f32) {
        self.parts.push((Shape::Line(from, to, width * 0.5), true));
    }

    /// A pointed oval leaf from its stem end toward `angle`.
    fn leaf(&mut self, stem: Vec2, angle: f32, length: f32, width: f32) {
        const STEPS: usize = 8;
        let along = vec2(angle.cos(), angle.sin());
        let edge = |step: usize, side: f32| {
            let t = step as f32 / STEPS as f32;
            let bulge = (t * PI).sin().max(0.0).powf(0.8) * width * 0.5;
            (stem + along * (t * length) + along.perp() * bulge * side).to_array()
        };
        let mut points: Vec<_> = (0..=STEPS).map(|step| edge(step, 1.0)).collect();
        points.extend((1..STEPS).rev().map(|step| edge(step, -1.0)));
        self.polygon(&points);
    }
}

impl Shape {
    fn contains(&self, at: Vec2) -> bool {
        match self {
            Self::Circle(center, radius) => center.distance(at) < *radius,
            Self::Line(from, to, half) => {
                let along = *to - *from;
                let t = (at - *from).dot(along) / along.length_squared().max(1e-6);
                at.distance(*from + along * t.clamp(0.0, 1.0)) < *half
            }
            Self::Polygon(points) => {
                let mut inside = false;
                let mut last = points[points.len() - 1];
                for &point in points {
                    if (point.y > at.y) != (last.y > at.y)
                        && at.x
                            < (last.x - point.x) * (at.y - point.y) / (last.y - point.y) + point.x
                    {
                        inside = !inside;
                    }
                    last = point;
                }
                inside
            }
        }
    }
}

fn toward(angle: f32) -> Vec2 {
    vec2(angle.cos(), angle.sin())
}

fn charge(crest: Crest) -> Charge {
    let mut charge = Charge::default();
    match crest {
        Crest::Emblem(emblem) => emblem_charge(&mut charge, emblem),
        Crest::Banner => charge.polygon(&[
            [-0.78, -1.0],
            [0.78, -1.0],
            [0.78, 0.96],
            [0.0, 0.62],
            [-0.78, 0.96],
        ]),
        Crest::Crown => {
            charge.polygon(&[
                [-0.82, 0.55],
                [-0.95, -0.45],
                [-0.42, 0.02],
                [0.0, -0.72],
                [0.42, 0.02],
                [0.95, -0.45],
                [0.82, 0.55],
            ]);
            charge.cut_line(vec2(-0.8, 0.32), vec2(0.8, 0.32), 0.10);
            for (x, y) in [(-0.86, -0.50), (0.0, -0.76), (0.86, -0.50)] {
                charge.circle(vec2(x, y), 0.14);
            }
        }
        Crest::Swords => {
            for side in [-1.0, 1.0] {
                charge.line(vec2(side * 0.78, -0.85), vec2(-side * 0.55, 0.50), 0.20);
                charge.line(vec2(-side * 0.82, 0.22), vec2(-side * 0.24, 0.78), 0.16);
                charge.line(vec2(-side * 0.50, 0.46), vec2(-side * 0.80, 0.82), 0.20);
            }
        }
        Crest::Broken => {
            for side in [-1.0, 1.0] {
                let at = vec2(side * 0.52, 0.0);
                charge.circle(at, 0.44);
                charge.cut_circle(at, 0.22);
            }
            charge.cut_line(vec2(-0.22, 1.0), vec2(0.22, -1.0), 0.42);
            charge.line(vec2(-0.30, -0.95), vec2(-0.14, -0.60), 0.14);
            charge.line(vec2(0.30, 0.95), vec2(0.14, 0.60), 0.14);
        }
        Crest::Linked => {
            for x in [-0.46, 0.46] {
                charge.circle(vec2(x, 0.0), 0.46);
                charge.cut_circle(vec2(x, 0.0), 0.24);
            }
            charge.line(vec2(-0.40, 0.0), vec2(0.40, 0.0), 0.18);
        }
        Crest::Hammer => {
            charge.line(vec2(-0.70, 0.80), vec2(0.18, -0.12), 0.26);
            charge.line(vec2(-0.22, -0.62), vec2(0.66, 0.26), 0.50);
        }
        Crest::Marching => {
            for x in [-0.55, 0.20] {
                charge.line(vec2(x, -0.65), vec2(x + 0.45, 0.0), 0.28);
                charge.line(vec2(x, 0.65), vec2(x + 0.45, 0.0), 0.28);
            }
        }
    }
    charge
}

fn emblem_charge(charge: &mut Charge, emblem: Emblem) {
    const UP: f32 = -FRAC_PI_2;
    match emblem {
        Emblem::Rose => {
            let petal = |index: usize| UP + TAU * index as f32 / 5.0;
            for index in 0..5 {
                let sepal = petal(index) + PI / 5.0;
                charge.leaf(toward(sepal) * 0.45, sepal, 0.52, 0.30);
            }
            for index in 0..5 {
                charge.circle(toward(petal(index)) * 0.46, 0.36);
            }
            for index in 0..5 {
                let between = toward(petal(index) + PI / 5.0);
                charge.cut_line(between * 0.30, between * 0.66, 0.07);
            }
            charge.cut_circle(Vec2::ZERO, 0.28);
            charge.circle(Vec2::ZERO, 0.17);
        }
        Emblem::Oak => {
            // A lobed leaf with a bare midrib.
            for (y, reach, size) in [(-0.48, 0.28, 0.25), (-0.10, 0.42, 0.28), (0.28, 0.32, 0.24)] {
                charge.circle(vec2(-reach, y), size);
                charge.circle(vec2(reach, y), size);
            }
            charge.circle(vec2(0.0, -0.70), 0.26);
            charge.leaf(vec2(0.0, 0.68), UP, 1.45, 0.72);
            charge.cut_line(vec2(0.0, 0.62), vec2(0.0, -0.62), 0.09);
            charge.line(vec2(0.0, 0.60), vec2(0.0, 0.93), 0.14);
        }
        Emblem::Fern => {
            charge.line(vec2(0.0, 0.93), vec2(0.0, -0.80), 0.11);
            for step in 0..6 {
                let rise = step as f32 / 5.0;
                let stem = vec2(0.0, 0.52 - rise * 1.16);
                let spread = 1.12 - rise * 0.25;
                let length = 0.82 - rise * 0.50;
                charge.leaf(stem, UP + spread, length, 0.24);
                charge.leaf(stem, UP - spread, length, 0.24);
            }
            charge.leaf(vec2(0.0, -0.60), UP, 0.38, 0.20);
        }
        Emblem::Iris => {
            charge.leaf(vec2(0.0, 0.40), UP, 1.36, 0.62);
            charge.mirrored(&[
                [0.12, 0.30],
                [0.26, -0.22],
                [0.58, -0.52],
                [0.90, -0.34],
                [0.92, 0.04],
                [0.66, 0.14],
                [0.70, -0.14],
                [0.52, -0.16],
                [0.36, 0.30],
            ]);
            charge.line(vec2(-0.48, 0.38), vec2(0.48, 0.38), 0.18);
            charge.polygon(&[[-0.16, 0.44], [0.16, 0.44], [0.0, 0.96]]);
            charge.mirrored(&[[0.12, 0.46], [0.34, 0.46], [0.48, 0.82]]);
        }
        Emblem::Thistle => {
            for step in 0..7 {
                let lean = (step as f32 - 3.0) * 0.24;
                charge.leaf(vec2(lean * 0.35, -0.12), UP + lean, 0.82, 0.18);
            }
            charge.circle(vec2(0.0, 0.10), 0.38);
            charge.cut_line(vec2(-0.40, -0.10), vec2(0.40, -0.10), 0.07);
            for (x, y) in [(-0.16, 0.10), (0.16, 0.10), (0.0, 0.26)] {
                charge.cut_circle(vec2(x, y), 0.07);
            }
            charge.line(vec2(0.0, 0.42), vec2(0.0, 0.93), 0.13);
            charge.leaf(vec2(0.0, 0.88), UP + 1.05, 0.88, 0.26);
            charge.leaf(vec2(0.0, 0.88), UP - 1.05, 0.88, 0.26);
        }
        Emblem::Ivy => {
            charge.polygon(&[
                [0.0, -0.95],
                [0.26, -0.42],
                [0.88, -0.42],
                [0.56, 0.06],
                [0.70, 0.56],
                [0.18, 0.42],
                [0.0, 0.62],
                [-0.18, 0.42],
                [-0.70, 0.56],
                [-0.56, 0.06],
                [-0.88, -0.42],
                [-0.26, -0.42],
            ]);
            for tip in [[0.0, -0.62], [0.56, -0.28], [-0.56, -0.28]] {
                charge.cut_line(vec2(0.0, 0.40), Vec2::from_array(tip), 0.07);
            }
            charge.line(vec2(0.0, 0.50), vec2(0.10, 0.92), 0.12);
        }
        Emblem::Hawthorn => {
            // Three haws on a thorned sprig.
            charge.line(vec2(0.0, -0.92), vec2(0.0, 0.10), 0.11);
            charge.line(vec2(0.0, -0.40), vec2(-0.52, 0.10), 0.10);
            charge.line(vec2(0.0, -0.40), vec2(0.52, 0.10), 0.10);
            charge.leaf(vec2(0.0, -0.50), UP + 1.0, 0.84, 0.36);
            charge.leaf(vec2(0.0, -0.50), UP - 1.0, 0.84, 0.36);
            for at in [vec2(-0.55, 0.30), vec2(0.55, 0.30), vec2(0.0, 0.48)] {
                charge.circle(at, 0.32);
                charge.cut_circle(at + vec2(0.0, 0.16), 0.08);
            }
        }
        Emblem::Laurel => {
            for side in [-1.0, 1.0] {
                for step in 0..6 {
                    // Up each side from the knot at the foot of the wreath.
                    let angle = FRAC_PI_2 - side * (0.28 + step as f32 * 0.43);
                    let forward = angle - side * FRAC_PI_2;
                    let at = toward(angle) * 0.66;
                    charge.leaf(at, forward - side * 0.55, 0.44, 0.24);
                    charge.leaf(at, forward + side * 0.65, 0.40, 0.22);
                }
            }
            charge.circle(vec2(0.0, 0.70), 0.13);
        }
    }
}
