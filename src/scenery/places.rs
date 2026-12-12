//! One recognisable silhouette for each size of place, and what befell it.

use super::{
    model::{
        tone, Dice, House, Model, Rgb, Skin, Spot, CANVAS, CHAR, EARTH, PLASTER, SLATE, STONE,
        THATCH, TILE, TIMBER,
    },
    nature, Place, Scale,
};
use crate::data::economy::Habitation;
use macroquad::prelude::{vec2, vec3, Vec2};
use std::f32::consts::{FRAC_PI_2, TAU};

const SOOT: Rgb = [0.30, 0.25, 0.21];
const EMBER: Rgb = [1.0, 0.62, 0.24];
const MOSS: Rgb = [0.52, 0.53, 0.42];
const ENEMY: Rgb = [0.70, 0.36, 0.28];

/// How large and how crowded a place is drawn.
struct Layout {
    homes: usize,
    /// Width of one home in map pixels.
    home: f32,
    /// Ground the homes spread over.
    reach: f32,
}

pub(super) fn build(place: Place) -> Model {
    let mut town = Town {
        dice: Dice::new(u32::from(place.variant) * 977 + place.stage as u32 * 131 + 7),
        model: Model::default(),
        layout: layout(place),
        place,
        taken: Vec::new(),
    };
    town.raise();
    town.model
}

fn layout(place: Place) -> Layout {
    let (homes, home, reach) = match (place.scale, place.stage) {
        (Scale::Country, Habitation::Unsettled) => (0, 10.0, 8.0),
        (Scale::Country, Habitation::Camp) => (3, 11.0, 12.0),
        (Scale::Country, Habitation::Outpost) => (1, 11.0, 13.0),
        (Scale::Country, Habitation::Hamlet) => (3, 13.0, 14.0),
        (Scale::Country, Habitation::Village) => (6, 12.5, 21.0),
        (Scale::Country, Habitation::Town) => (11, 12.0, 28.0),
        (Scale::Country, Habitation::City) => (15, 11.5, 34.0),
        (Scale::Country, Habitation::MajorCity) => (24, 11.5, 45.0),
        (Scale::Local, Habitation::Unsettled) => (0, 18.0, 20.0),
        (Scale::Local, Habitation::Camp) => (5, 19.0, 34.0),
        (Scale::Local, Habitation::Outpost) => (2, 19.0, 34.0),
        (Scale::Local, Habitation::Hamlet) => (6, 22.0, 46.0),
        (Scale::Local, Habitation::Village) => (12, 22.0, 66.0),
        (Scale::Local, Habitation::Town) => (26, 21.0, 92.0),
        (Scale::Local, Habitation::City) => (44, 20.0, 118.0),
        (Scale::Local, Habitation::MajorCity) => (70, 20.0, 148.0),
    };
    Layout { homes, home, reach }
}

struct Town {
    dice: Dice,
    model: Model,
    layout: Layout,
    place: Place,
    /// Centres and radii already built on.
    taken: Vec<(Vec2, f32)>,
}

impl Town {
    fn raise(&mut self) {
        let stage = self.place.stage;
        let Layout { home, reach, .. } = self.layout;
        if stage > Habitation::Unsettled {
            let earth = if self.place.ruined { MOSS } else { EARTH };
            self.model.patch(Vec2::ZERO, reach * 1.18, earth, 0.78);
        }
        if self.place.ruined {
            self.ruins();
            return;
        }
        match stage {
            Habitation::Unsettled => self.waymark(),
            Habitation::Camp => self.camp(),
            Habitation::Outpost => self.outpost(),
            _ => {
                if stage >= Habitation::City {
                    self.keep();
                }
                if stage >= Habitation::Town {
                    self.church(stage >= Habitation::City);
                } else if stage == Habitation::Village {
                    self.hall();
                }
                self.homes();
            }
        }
        if stage >= Habitation::City || self.place.fort {
            self.walls();
        }
        if self.place.building {
            self.scaffold(vec2(reach * 0.15, reach * 0.95));
        }
        if self.place.wood {
            self.woodyard(vec2(-reach - home * 1.1, home * 0.3));
        }
        if self.place.stone {
            self.quarry(vec2(reach + home * 1.3, -home * 0.4));
        }
        if self.place.damaged {
            self.smoke();
        }
        if self.place.besieged {
            self.siege_lines();
        }
    }

    /// A free spot, or none once the ground is crowded.
    fn spot(&mut self, size: f32) -> Option<Vec2> {
        for attempt in 0..40 {
            let angle = self.dice.roll(0.0, TAU);
            // Fill outward, so the middle is dense and the edge is ragged.
            let spread = 0.35 + 0.65 * (attempt as f32 / 24.0).min(1.0);
            let out = self.dice.roll(0.0, 1.0).sqrt() * self.layout.reach * spread;
            let at = vec2(angle.cos(), angle.sin()) * out;
            let clear = self
                .taken
                .iter()
                .all(|(other, reach)| other.distance(at) > reach + size);
            if clear {
                self.taken.push((at, size));
                return Some(at);
            }
        }
        None
    }

    fn homes(&mut self) {
        let Layout { homes, home, .. } = self.layout;
        let roofs: &[Rgb] = if self.place.stage >= Habitation::Town {
            &[TILE, TILE, SLATE, THATCH]
        } else {
            &[THATCH, THATCH, TIMBER]
        };
        let wall_skin = match self.place.scale {
            Scale::Local => Skin::Framed,
            Scale::Country => Skin::Plain,
        };
        let street = self.dice.roll(0.0, 1.5);
        for index in 0..homes {
            let Some(at) = self.spot(home * 0.47) else {
                continue;
            };
            let size = home * self.dice.roll(0.82, 1.10);
            let turn = street + self.dice.pick(&[0.0, FRAC_PI_2]) + self.dice.roll(-0.2, 0.2);
            let spot = Spot::new(at, turn);
            let roof_color = self.dice.pick(roofs);
            let house = House {
                width: size,
                depth: size * 0.68,
                walls: size * 0.40,
                roof: size * 0.42,
                wall_color: tone(PLASTER, self.dice.roll(0.88, 1.04)),
                roof_color: tone(roof_color, self.dice.roll(0.88, 1.12)),
                wall_skin,
            };
            if self.place.damaged && index % 3 == 0 {
                self.shell(spot, size);
                continue;
            }
            self.model.house(spot, house);
            if self.dice.roll(0.0, 1.0) < 0.45 {
                let stack = spot.offset(size * 0.28, 0.0);
                let z = [size * 0.5, size * 0.98];
                let width = Vec2::splat(size * 0.13);
                self.model.block(stack, width, z, STONE, Skin::Plain);
            }
        }
    }

    /// Four burnt walls without a roof.
    fn shell(&mut self, spot: Spot, size: f32) {
        let (w, d, thick) = (size * 0.5, size * 0.34, size * 0.10);
        for (x, y, wall, height) in [
            (0.0, -d, vec2(size, thick), 0.42),
            (0.0, d, vec2(size, thick), 0.22),
            (-w, 0.0, vec2(thick, d * 2.0), 0.50),
            (w, 0.0, vec2(thick, d * 2.0), 0.30),
        ] {
            let z = [0.0, size * height * self.dice.roll(0.8, 1.2)];
            let side = spot.offset(x, y);
            self.model.block(side, wall, z, SOOT, Skin::Plain);
        }
        self.model.patch(spot.at, size * 0.8, CHAR, 0.7);
    }

    fn church(&mut self, grand: bool) {
        let size = self.layout.home * if grand { 1.5 } else { 1.25 };
        let away = if grand { self.layout.reach * 0.45 } else { 0.0 };
        let at = vec2(away, away * 0.35);
        self.taken.push((at, size * 0.85));
        let spot = Spot::new(at, 0.0);
        let nave = House {
            width: size * 1.2,
            depth: size * 0.62,
            walls: size * 0.55,
            roof: size * 0.45,
            wall_color: STONE,
            roof_color: SLATE,
            wall_skin: Skin::Masonry,
        };
        self.model.house(spot, nave);
        let tower = spot.offset(-size * 0.72, 0.0);
        let width = Vec2::splat(size * 0.42);
        let top = size * 1.15;
        self.model
            .block(tower, width, [0.0, top], STONE, Skin::Masonry);
        self.model
            .spire(tower, width * 1.15, [top, top + size * 0.95], SLATE);
    }

    fn hall(&mut self) {
        let size = self.layout.home * 1.35;
        self.taken.push((Vec2::ZERO, size * 0.6));
        let hall = House {
            width: size,
            depth: size * 0.6,
            walls: size * 0.36,
            roof: size * 0.5,
            wall_color: TIMBER,
            roof_color: TILE,
            wall_skin: Skin::Boards,
        };
        self.model.house(Spot::new(Vec2::ZERO, 0.12), hall);
    }

    /// The great tower stands toward the back, clear of the roofs in front.
    fn keep(&mut self) {
        let major = self.place.stage == Habitation::MajorCity;
        let size = self.layout.home * if major { 1.7 } else { 1.45 };
        let at = vec2(-0.22, -0.30) * self.layout.reach;
        self.taken.push((at, size * 1.05));
        let spot = Spot::new(at, 0.0);
        let height = size * if major { 1.9 } else { 1.6 };
        let hall = spot.offset(size * 0.85, size * 0.1);
        let shade = tone(STONE, 0.96);
        self.model.tower(hall, size * 0.95, height * 0.55, shade);
        self.model.tower(spot, size, height, tone(STONE, 1.06));
        for (x, y) in [(-0.5, 0.5), (0.5, 0.5), (-0.5, -0.5), (0.5, -0.5)] {
            let turret = spot.offset(x * size, y * size).at;
            let radius = size * 0.19;
            let top = height * 1.16;
            let roof = [top, top + size * 0.42];
            self.model
                .drum(turret, radius, [0.0, top], STONE, Skin::Masonry);
            self.model
                .cone(turret, radius * 1.3, roof, SLATE, Skin::Courses);
        }
    }

    fn walls(&mut self) {
        let Layout { home, reach, .. } = self.layout;
        let strong = self.place.fort;
        let sides = if reach > home * 4.0 { 9 } else { 6 };
        let radius = reach * 1.12 + home * 0.2;
        let height = home * if strong { 0.78 } else { 0.58 };
        let thick = home * if strong { 0.36 } else { 0.28 };
        let color = tone(STONE, if strong { 1.08 } else { 1.0 });
        // Half a side off due south, so the last side faces the viewer.
        let first = FRAC_PI_2 + TAU / sides as f32 * 0.5;
        let corner = |index: usize| {
            let angle = first + TAU * index as f32 / sides as f32;
            vec2(angle.cos(), angle.sin()) * radius
        };
        for index in 0..sides {
            let (from, to) = (corner(index), corner(index + 1));
            if index + 1 == sides {
                let along = (to - from).normalize_or_zero() * home * 0.55;
                let middle = (from + to) * 0.5;
                let posts = [middle - along, middle + along];
                self.model.curtain(from, posts[0], height, thick, color);
                self.model.curtain(posts[1], to, height, thick, color);
                for post in posts {
                    let gate = Spot::new(post, 0.0);
                    self.model.tower(gate, home * 0.42, height * 1.45, color);
                }
            } else {
                self.model.curtain(from, to, height, thick, color);
            }
            let round = home * if strong { 0.40 } else { 0.28 };
            let top = height * if strong { 1.55 } else { 1.30 };
            self.model
                .drum(from, round, [0.0, top], color, Skin::Masonry);
            if strong || self.place.stage == Habitation::MajorCity {
                let roof = [top, top + home * 0.5];
                self.model
                    .cone(from, round * 1.25, roof, SLATE, Skin::Courses);
            }
        }
    }

    /// A cairn: somewhere known, where nobody lives.
    fn waymark(&mut self) {
        let size = self.layout.home;
        self.model.patch(Vec2::ZERO, size * 0.9, EARTH, 0.55);
        for (x, y, width, z) in [
            (-0.18, 0.0, 0.46, [0.0, 0.26]),
            (0.22, 0.06, 0.42, [0.0, 0.22]),
            (0.0, 0.0, 0.50, [0.24, 0.48]),
            (0.03, 0.0, 0.32, [0.48, 0.70]),
            (0.0, 0.0, 0.18, [0.70, 0.88]),
        ] {
            let spot = Spot::new(vec2(x, y) * size, self.dice.roll(0.0, 1.5));
            let block = vec2(width, width * 0.8) * size;
            let shade = tone(STONE, self.dice.roll(0.85, 1.08));
            let z = z.map(|value| value * size);
            self.model.block(spot, block, z, shade, Skin::Plain);
        }
    }

    fn camp(&mut self) {
        let Layout { homes, home, reach } = self.layout;
        let first = self.dice.roll(0.0, 1.0);
        for index in 0..homes {
            let angle = first + TAU * index as f32 / homes as f32;
            let at = vec2(angle.cos(), angle.sin()) * reach * 0.72;
            let shade = tone(CANVAS, self.dice.roll(0.88, 1.05));
            let spot = Spot::new(at, self.dice.roll(-0.5, 0.5));
            let size = vec2(home, home * 1.05);
            self.model.tent(spot, size, home * 0.78, shade);
        }
        self.fire(vec2(0.0, reach * 0.12), home * 0.22);
    }

    fn fire(&mut self, at: Vec2, size: f32) {
        self.model.patch(at, size * 2.4, CHAR, 0.8);
        let logs = vec2(size * 2.0, size * 0.5);
        let z = [0.0, size * 0.5];
        self.model
            .block(Spot::new(at, 0.6), logs, z, TIMBER, Skin::Plain);
        let flame = [0.0, size * 1.8];
        self.model.cone(at, size * 0.6, flame, EMBER, Skin::Plain);
    }

    fn outpost(&mut self) {
        let Layout { homes, home, reach } = self.layout;
        let tower = Spot::new(vec2(0.0, -reach * 0.18), 0.1);
        let height = home * 1.5;
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let leg = tower.offset(x * home * 0.26, y * home * 0.26);
            let size = Vec2::splat(home * 0.12);
            self.model
                .block(leg, size, [0.0, height], TIMBER, Skin::Plain);
        }
        let deck = [height * 0.72, height];
        let floor = Vec2::splat(home * 0.82);
        let boards = tone(TIMBER, 1.25);
        self.model.block(tower, floor, deck, boards, Skin::Boards);
        let roof = [height * 1.14, height * 1.62];
        self.model
            .spire(tower, Vec2::splat(home * 1.05), roof, THATCH);
        for side in 0..homes {
            let x = reach * if side == 0 { 0.52 } else { -0.52 };
            let hut = House {
                width: home * 0.85,
                depth: home * 0.6,
                walls: home * 0.34,
                roof: home * 0.36,
                wall_color: TIMBER,
                roof_color: THATCH,
                wall_skin: Skin::Boards,
            };
            self.model.house(Spot::new(vec2(x, reach * 0.28), 0.2), hut);
        }
        if !self.place.fort {
            self.palisade(reach * 1.05, home * 0.46);
        }
    }

    /// A ring of stakes with a gap to the south.
    fn palisade(&mut self, radius: f32, height: f32) {
        let width = (radius * 0.055).max(0.9);
        let stakes = (radius * TAU / (width * 2.0)) as usize;
        for index in 0..stakes {
            let angle = FRAC_PI_2 + 0.25 + (TAU - 0.5) * index as f32 / (stakes - 1) as f32;
            let at = vec2(angle.cos(), angle.sin()) * radius;
            let shade = tone(TIMBER, self.dice.roll(0.95, 1.35));
            let top = height * self.dice.roll(0.9, 1.1);
            let body = [0.0, top * 0.8];
            self.model.drum(at, width, body, shade, Skin::Plain);
            let point = [top * 0.8, top * 1.15];
            self.model.cone(at, width, point, shade, Skin::Plain);
        }
    }

    fn ruins(&mut self) {
        let Layout { homes, home, reach } = self.layout;
        for _ in 0..(homes / 2).clamp(2, 14) {
            let Some(at) = self.spot(home * 0.55) else {
                continue;
            };
            let spot = Spot::new(at, self.dice.roll(0.0, 1.5));
            let color = tone(MOSS, self.dice.roll(0.95, 1.25));
            for (x, y, w, d, height) in [
                (0.0, -0.36, 1.0, 0.12, 0.62),
                (-0.46, 0.0, 0.12, 0.72, 0.42),
                (0.30, 0.36, 0.36, 0.12, 0.24),
            ] {
                let z = [0.0, home * height * self.dice.roll(0.6, 1.2)];
                let wall = spot.offset(x * home, y * home);
                self.model
                    .block(wall, vec2(w, d) * home, z, color, Skin::Masonry);
            }
        }
        for _ in 0..5 {
            let angle = self.dice.roll(0.0, TAU);
            let at = vec2(angle.cos(), angle.sin()) * reach * self.dice.roll(0.5, 1.1);
            nature::rock(&mut self.model, &mut self.dice, at, home * 0.22);
        }
    }

    fn scaffold(&mut self, at: Vec2) {
        let size = self.layout.home;
        let spot = Spot::new(at, 0.1);
        let pale = tone(TIMBER, 1.5);
        let (w, d) = (size * 0.55, size * 0.38);
        for x in [-w, 0.0, w] {
            for y in [-d, d] {
                let width = Vec2::splat(size * 0.09);
                let z = [0.0, size * 1.15];
                self.model
                    .block(spot.offset(x, y), width, z, pale, Skin::Plain);
            }
        }
        for level in [0.5, 1.0] {
            for y in [-d, d] {
                let z = [size * level, size * (level + 0.08)];
                let beam = vec2(w * 2.2, size * 0.09);
                self.model
                    .block(spot.offset(0.0, y), beam, z, pale, Skin::Plain);
            }
        }
        let walls = vec2(w * 1.7, d * 1.6);
        self.model
            .block(spot, walls, [0.0, size * 0.45], STONE, Skin::Masonry);
    }

    fn woodyard(&mut self, at: Vec2) {
        let size = self.layout.home;
        self.model.patch(at, size, EARTH, 0.6);
        let spot = Spot::new(at, 0.15);
        for (row, level) in [(-1.0, 0.0), (0.0, 0.0), (1.0, 0.0), (-0.5, 1.0), (0.5, 1.0)] {
            let z = [level * size * 0.2, (level + 1.0) * size * 0.2];
            let shade = tone(TIMBER, self.dice.roll(1.15, 1.6));
            let log = spot.offset(0.0, row * size * 0.24);
            let trunk = vec2(size * 1.05, size * 0.2);
            self.model.block(log, trunk, z, shade, Skin::Plain);
        }
        for (x, y) in [(-0.6, -0.75), (0.5, -0.85)] {
            let tree = at + vec2(x, y) * size;
            nature::conifer(&mut self.model, &mut self.dice, tree, size * 0.42);
        }
    }

    fn quarry(&mut self, at: Vec2) {
        let size = self.layout.home;
        let floor = tone(STONE, 1.05);
        self.model.patch(at, size * 1.1, floor, 0.85);
        for (x, y, width, height) in [
            (0.1, -0.55, 1.3, 0.75),
            (0.55, -0.2, 0.7, 0.45),
            (-0.35, 0.15, 0.34, 0.26),
            (0.1, 0.3, 0.30, 0.22),
        ] {
            let block = Spot::new(at + vec2(x, y) * size, self.dice.roll(-0.2, 0.2));
            let shade = tone(STONE, self.dice.roll(0.92, 1.12));
            let base = vec2(width, width.min(0.5)) * size;
            self.model
                .block(block, base, [0.0, height * size], shade, Skin::Masonry);
        }
    }

    fn smoke(&mut self) {
        let size = self.layout.home;
        for side in [-0.4, 0.45] {
            let foot = vec2(side, side * 0.3) * self.layout.reach;
            for puff in 0..4 {
                let rise = puff as f32;
                let lift = size * (0.9 + rise * 0.42);
                let at = vec3(foot.x + rise * size * 0.22, foot.y, lift);
                let gray = [0.42 + rise * 0.06; 3];
                self.model.ball(at, size * (0.20 + rise * 0.07), 0.9, gray);
            }
        }
    }

    /// Enemy tents and barriers all the way round.
    fn siege_lines(&mut self) {
        let Layout { home, reach, .. } = self.layout;
        let size = home * 0.62;
        let ring = reach * 1.12 + home * 1.5;
        let count = if reach > home * 4.0 { 13 } else { 8 };
        for index in 0..count {
            let angle = TAU * (index as f32 + 0.5) / count as f32;
            let at = vec2(angle.cos(), angle.sin()) * ring;
            let spot = Spot::new(at, self.dice.roll(-0.4, 0.4));
            self.model.tent(spot, Vec2::splat(size), size * 0.85, ENEMY);
            let stake = Spot::new(at * 0.88, angle + FRAC_PI_2);
            let barrier = vec2(size * 1.3, size * 0.16);
            let z = [0.0, size * 0.34];
            self.model.block(stake, barrier, z, TIMBER, Skin::Boards);
        }
    }
}
