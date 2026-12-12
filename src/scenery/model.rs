//! Simple solids in map pixels: x east, y south, z up.

use macroquad::prelude::{vec2, vec3, Vec2, Vec3};
use macroquad_toolkit::noise::seeded_cell;

pub(super) type Rgb = [f32; 3];

pub(super) const THATCH: Rgb = [0.70, 0.57, 0.34];
pub(super) const TILE: Rgb = [0.66, 0.34, 0.23];
pub(super) const SLATE: Rgb = [0.40, 0.44, 0.48];
pub(super) const PLASTER: Rgb = [0.86, 0.79, 0.64];
pub(super) const STONE: Rgb = [0.68, 0.65, 0.58];
pub(super) const TIMBER: Rgb = [0.47, 0.34, 0.22];
pub(super) const CANVAS: Rgb = [0.88, 0.82, 0.66];
pub(super) const CHAR: Rgb = [0.22, 0.19, 0.17];
pub(super) const EARTH: Rgb = [0.55, 0.46, 0.31];

/// Surface pattern, measured along the face in map pixels.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Skin {
    Plain,
    /// Courses running along the eaves.
    Courses,
    /// Plaster between dark posts, with small windows.
    Framed,
    /// Staggered blocks.
    Masonry,
    /// Upright stakes or boards.
    Boards,
    Furrows,
}

pub(super) struct Face {
    pub points: Vec<Vec3>,
    pub color: Rgb,
    pub skin: Skin,
}

/// An ellipsoid, shaded as a leafy or rocky mass.
pub(super) struct Ball {
    pub at: Vec3,
    pub radius: f32,
    /// Height relative to width.
    pub squash: f32,
    pub color: Rgb,
}

/// A soft-edged stain on the ground, such as trampled earth.
pub(super) struct Patch {
    pub at: Vec2,
    pub radius: f32,
    pub color: Rgb,
    pub strength: f32,
}

#[derive(Default)]
pub(super) struct Model {
    pub patches: Vec<Patch>,
    /// Flat polygons on the ground, beneath every shadow.
    pub plots: Vec<Face>,
    pub faces: Vec<Face>,
    pub balls: Vec<Ball>,
}

/// Where a solid stands and which way it is turned.
#[derive(Clone, Copy)]
pub(super) struct Spot {
    pub at: Vec2,
    pub turn: f32,
}

impl Spot {
    pub fn new(at: Vec2, turn: f32) -> Self {
        Self { at, turn }
    }

    pub fn point(&self, x: f32, y: f32, z: f32) -> Vec3 {
        let (sin, cos) = self.turn.sin_cos();
        vec3(
            self.at.x + x * cos - y * sin,
            self.at.y + x * sin + y * cos,
            z,
        )
    }

    pub fn offset(&self, x: f32, y: f32) -> Self {
        Self::new(self.point(x, y, 0.0).truncate(), self.turn)
    }
}

#[derive(Clone, Copy)]
pub(super) struct House {
    pub width: f32,
    pub depth: f32,
    pub walls: f32,
    pub roof: f32,
    pub wall_color: Rgb,
    pub roof_color: Rgb,
    pub wall_skin: Skin,
}

impl Model {
    pub fn face(&mut self, points: Vec<Vec3>, color: Rgb, skin: Skin) {
        self.faces.push(Face {
            points,
            color,
            skin,
        });
    }

    /// A gabled building whose ridge runs along its width.
    pub fn house(&mut self, spot: Spot, house: House) {
        let (w, d) = (house.width * 0.5, house.depth * 0.5);
        let (h, top) = (house.walls, house.walls + house.roof);
        let p = |x, y, z| spot.point(x, y, z);
        for side in [-d, d] {
            let wall = vec![
                p(-w, side, 0.0),
                p(w, side, 0.0),
                p(w, side, h),
                p(-w, side, h),
            ];
            self.face(wall, house.wall_color, house.wall_skin);
        }
        for end in [-w, w] {
            let gable = vec![
                p(end, -d, 0.0),
                p(end, d, 0.0),
                p(end, d, h),
                p(end, 0.0, top),
                p(end, -d, h),
            ];
            self.face(gable, house.wall_color, house.wall_skin);
        }
        // Eaves reach past the walls and hang below their tops.
        let (over, out) = (w + house.width * 0.06, 1.16);
        let drop = h - house.roof * (out - 1.0);
        for side in [-d, d] {
            let slope = vec![
                p(-over, side * out, drop),
                p(over, side * out, drop),
                p(over, 0.0, top),
                p(-over, 0.0, top),
            ];
            self.face(slope, house.roof_color, Skin::Courses);
        }
    }

    pub fn block(&mut self, spot: Spot, size: Vec2, z: [f32; 2], color: Rgb, skin: Skin) {
        let (w, d) = (size.x * 0.5, size.y * 0.5);
        let ring = [(-w, -d), (w, -d), (w, d), (-w, d)];
        self.prism(&ring.map(|(x, y)| spot.point(x, y, 0.0)), z, color, skin);
    }

    pub fn drum(&mut self, at: Vec2, radius: f32, z: [f32; 2], color: Rgb, skin: Skin) {
        self.prism(&circle(at, radius), z, color, skin);
    }

    fn prism(&mut self, ring: &[Vec3], [low, high]: [f32; 2], color: Rgb, skin: Skin) {
        for (index, a) in ring.iter().enumerate() {
            let b = ring[(index + 1) % ring.len()];
            let side = vec![
                vec3(a.x, a.y, low),
                vec3(b.x, b.y, low),
                vec3(b.x, b.y, high),
                vec3(a.x, a.y, high),
            ];
            self.face(side, color, skin);
        }
        let lid = ring.iter().map(|at| vec3(at.x, at.y, high)).collect();
        self.face(lid, color, Skin::Plain);
    }

    pub fn cone(&mut self, at: Vec2, radius: f32, [low, high]: [f32; 2], color: Rgb, skin: Skin) {
        let ring = circle(at, radius);
        let tip = vec3(at.x, at.y, high);
        for (index, a) in ring.iter().enumerate() {
            let b = ring[(index + 1) % ring.len()];
            let side = vec![vec3(a.x, a.y, low), vec3(b.x, b.y, low), tip];
            self.face(side, color, skin);
        }
    }

    /// Four sloping sides over a rectangle.
    pub fn spire(&mut self, spot: Spot, size: Vec2, [low, high]: [f32; 2], color: Rgb) {
        let (w, d) = (size.x * 0.5, size.y * 0.5);
        let ring = [(-w, -d), (w, -d), (w, d), (-w, d)].map(|(x, y)| spot.point(x, y, low));
        for index in 0..4 {
            let side = vec![
                ring[index],
                ring[(index + 1) % 4],
                spot.point(0.0, 0.0, high),
            ];
            self.face(side, color, Skin::Courses);
        }
    }

    /// Two sheets meeting at a ridge, with a dark doorway to the south.
    pub fn tent(&mut self, spot: Spot, size: Vec2, height: f32, color: Rgb) {
        let (w, d) = (size.x * 0.5, size.y * 0.5);
        let p = |x, y, z| spot.point(x, y, z);
        for side in [-w, w] {
            let sheet = vec![
                p(side, -d, 0.0),
                p(side, d, 0.0),
                p(0.0, d, height),
                p(0.0, -d, height),
            ];
            self.face(sheet, color, Skin::Plain);
        }
        for end in [-d, d] {
            let flap = vec![p(-w, end, 0.0), p(w, end, 0.0), p(0.0, end, height)];
            self.face(flap, color, Skin::Plain);
        }
        let door = vec![
            p(-w * 0.42, d + 0.2, 0.0),
            p(w * 0.42, d + 0.2, 0.0),
            p(0.0, d + 0.2, height * 0.72),
        ];
        self.face(door, tone(color, 0.45), Skin::Plain);
    }

    /// Teeth along a wall top, from one point to another.
    pub fn battlement(&mut self, from: Vec2, to: Vec2, top: f32, tooth: f32, color: Rgb) {
        let along = to - from;
        let count = (along.length() / (tooth * 2.0)).round().max(1.0) as usize;
        let turn = along.y.atan2(along.x);
        for index in 0..count {
            let at = from + along * ((index as f32 + 0.5) / count as f32);
            let size = vec2(tooth, tooth * 0.8);
            let z = [top, top + tooth];
            self.block(Spot::new(at, turn), size, z, color, Skin::Plain);
        }
    }

    pub fn curtain(&mut self, from: Vec2, to: Vec2, height: f32, thick: f32, color: Rgb) {
        let along = to - from;
        let spot = Spot::new((from + to) * 0.5, along.y.atan2(along.x));
        let size = vec2(along.length(), thick);
        self.block(spot, size, [0.0, height], color, Skin::Masonry);
        self.battlement(from, to, height, thick * 0.8, color);
    }

    /// A square tower with teeth on every side.
    pub fn tower(&mut self, spot: Spot, width: f32, height: f32, color: Rgb) {
        let z = [0.0, height];
        self.block(spot, Vec2::splat(width), z, color, Skin::Masonry);
        let tooth = (width * 0.22).max(1.2);
        let half = width * 0.5 - tooth * 0.3;
        let corner = |x: f32, y: f32| spot.point(x * half, y * half, 0.0).truncate();
        let ring = [
            corner(-1.0, -1.0),
            corner(1.0, -1.0),
            corner(1.0, 1.0),
            corner(-1.0, 1.0),
        ];
        for index in 0..4 {
            self.battlement(ring[index], ring[(index + 1) % 4], height, tooth, color);
        }
    }

    pub fn ball(&mut self, at: Vec3, radius: f32, squash: f32, color: Rgb) {
        self.balls.push(Ball {
            at,
            radius,
            squash,
            color,
        });
    }

    pub fn patch(&mut self, at: Vec2, radius: f32, color: Rgb, strength: f32) {
        self.patches.push(Patch {
            at,
            radius,
            color,
            strength,
        });
    }
}

fn circle(at: Vec2, radius: f32) -> Vec<Vec3> {
    (0..10)
        .map(|index| {
            let angle = std::f32::consts::TAU * index as f32 / 10.0;
            vec3(
                at.x + angle.cos() * radius,
                at.y + angle.sin() * radius,
                0.0,
            )
        })
        .collect()
}

pub(super) fn tone(color: Rgb, amount: f32) -> Rgb {
    color.map(|value| (value * amount).clamp(0.0, 1.0))
}

/// Repeatable rolls for one picture.
pub(super) struct Dice {
    seed: u32,
    rolls: i32,
}

impl Dice {
    pub fn new(seed: u32) -> Self {
        Self { seed, rolls: 0 }
    }

    pub fn roll(&mut self, low: f32, high: f32) -> f32 {
        self.rolls += 1;
        let value = seeded_cell(self.seed, self.rolls, 77) & 0xffff;
        low + (high - low) * value as f32 / 65535.0
    }

    pub fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[(self.roll(0.0, from.len() as f32) as usize).min(from.len() - 1)]
    }
}
