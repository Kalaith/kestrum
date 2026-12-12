//! Trees, rocks and ploughed plots, in map pixels of a region.

use super::{
    model::{tone, Dice, Face, Model, Rgb, Skin, Spot, STONE, TIMBER},
    Prop,
};
use macroquad::prelude::{vec2, vec3, Vec2};
use std::f32::consts::TAU;

const LEAF: [Rgb; 4] = [
    [0.36, 0.45, 0.22],
    [0.30, 0.41, 0.22],
    [0.42, 0.47, 0.23],
    [0.27, 0.37, 0.21],
];
const NEEDLE: Rgb = [0.21, 0.33, 0.23];
const CROPS: [Rgb; 4] = [
    [0.74, 0.64, 0.36],
    [0.60, 0.60, 0.33],
    [0.50, 0.55, 0.30],
    [0.58, 0.47, 0.30],
];

pub(super) fn build(prop: Prop) -> Model {
    let mut model = Model::default();
    match prop {
        Prop::Broadleaf(variant) => {
            let mut dice = Dice::new(u32::from(variant) * 31 + 5);
            broadleaf(&mut model, &mut dice, Vec2::ZERO, 12.0);
        }
        Prop::Conifer(variant) => {
            let mut dice = Dice::new(u32::from(variant) * 37 + 9);
            conifer(&mut model, &mut dice, Vec2::ZERO, 9.0);
        }
        Prop::Boulder(variant) => {
            let mut dice = Dice::new(u32::from(variant) * 41 + 3);
            for _ in 0..4 {
                let at = vec2(dice.roll(-8.0, 8.0), dice.roll(-5.0, 5.0));
                let size = dice.roll(2.5, 6.5);
                rock(&mut model, &mut dice, at, size);
            }
        }
        Prop::Fields { variant, plots } => fields(&mut model, variant, plots),
    }
    model
}

fn broadleaf(model: &mut Model, dice: &mut Dice, at: Vec2, size: f32) {
    let color = dice.pick(&LEAF);
    model.drum(at, size * 0.12, [0.0, size * 0.9], TIMBER, Skin::Plain);
    for index in 0..7 {
        let angle = index as f32 * 2.4 + dice.roll(0.0, 1.0);
        let out = if index == 0 {
            0.0
        } else {
            size * dice.roll(0.35, 0.62)
        };
        let lift = size * (1.15 + dice.roll(-0.28, 0.42));
        let place = vec3(at.x + angle.cos() * out, at.y + angle.sin() * out, lift);
        let shade = tone(color, dice.roll(0.90, 1.12));
        model.ball(place, size * dice.roll(0.42, 0.60), 0.9, shade);
    }
}

pub(super) fn conifer(model: &mut Model, dice: &mut Dice, at: Vec2, size: f32) {
    let height = size * dice.roll(2.5, 3.2);
    model.drum(at, size * 0.13, [0.0, height * 0.2], TIMBER, Skin::Plain);
    let color = tone(NEEDLE, dice.roll(0.9, 1.15));
    for tier in 0..4 {
        let rise = tier as f32 / 4.0;
        let low = height * (0.14 + rise * 0.66);
        let radius = size * 0.82 * (1.0 - rise * 0.72);
        let shade = tone(color, 0.92 + rise * 0.2);
        let z = [low, low + height * 0.38];
        model.cone(at, radius, z, shade, Skin::Courses);
    }
}

pub(super) fn rock(model: &mut Model, dice: &mut Dice, at: Vec2, size: f32) {
    let spot = Spot::new(at, dice.roll(0.0, 3.0));
    let color = tone(STONE, dice.roll(0.82, 1.0));
    let base = vec2(size * dice.roll(0.9, 1.3), size);
    model.block(spot, base, [0.0, size * 0.45], color, Skin::Plain);
    let top = [size * 0.45, size * dice.roll(0.8, 1.2)];
    model.spire(spot, base, top, color);
}

/// Ploughed strips around a place, close enough to read as its farmland.
fn fields(model: &mut Model, variant: u8, plots: u8) {
    const STRIPS: usize = 3;
    let mut dice = Dice::new(u32::from(variant) * 53 + 17);
    let first = dice.roll(0.0, 6.0);
    for index in 0..plots {
        let angle = first + TAU * f32::from(index) / f32::from(plots);
        let out = dice.roll(0.80, 1.05) * (62.0 + 11.0 * f32::from(plots));
        let at = vec2(angle.cos(), angle.sin()) * out;
        let spot = Spot::new(at, angle + dice.roll(-0.3, 0.3));
        let (w, d) = (dice.roll(26.0, 40.0), dice.roll(22.0, 34.0));
        for strip in 0..STRIPS {
            let low = -w + 2.0 * w * strip as f32 / STRIPS as f32;
            let high = low + 2.0 * w / STRIPS as f32 - 1.5;
            let skew = dice.roll(-3.0, 3.0);
            let ring = [(low, -d), (high, -d + skew), (high, d + skew), (low, d)];
            model.plots.push(Face {
                points: ring.map(|(x, y)| spot.point(x, y, 0.0)).to_vec(),
                color: dice.pick(&CROPS),
                skin: Skin::Furrows,
            });
        }
        for step in 0..5 {
            let y = -d + 2.0 * d * step as f32 / 4.0 + dice.roll(-2.0, 2.0);
            let bush = spot.point(-w - 3.0, y, 2.5);
            let color = dice.pick(&LEAF);
            model.ball(bush, dice.roll(3.0, 4.6), 0.8, color);
        }
    }
}
