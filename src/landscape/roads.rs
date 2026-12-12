//! The one winding line every road follows. Rivers, clearings, bridges, the audit,
//! drawn roads and movement previews all use it, so they can never drift apart.

use super::{shape, to_map, ASPECT};
use macroquad::prelude::{vec2, Vec2};
use macroquad_toolkit::noise::seeded_gradient;

/// Roads do not depend on the land's seed: they are part of its plan.
const SEED: u32 = 0x524f_4144;
const SPACING: f32 = 0.0024;
/// Farthest a road may stray from its surveyed course, in map units.
const STRAY: f32 = 0.0062;

/// Bend a surveyed course between two fixed ends. `span` is the share of the
/// country's width these normalized coordinates cover; older regions use their own.
pub fn winding(course: &[[f32; 2]], span: f32) -> Vec<[f32; 2]> {
    let survey: Vec<Vec2> = course.iter().map(|at| to_map(*at) * span).collect();
    let line = shape::resample(&shape::smooth(&survey, 3), SPACING);
    let steps = line.len().saturating_sub(1).max(1) as f32;
    let length = steps * SPACING;
    // Short lanes bend a little and long roads wander, but never far.
    let stray = (length * 0.18).min(STRAY);
    line.iter()
        .enumerate()
        .map(|(index, at)| {
            let along = index as f32 / steps;
            // Leaving a place gently, so no road hooks back on itself at the gate.
            let free = along * (1.0 - along) * 4.0;
            let sway = |salt: u32| {
                let seed = SEED ^ salt;
                seeded_gradient(seed, at.x * 34.0, at.y * 34.0) * 1.6
                    + seeded_gradient(seed ^ 5, at.x * 92.0, at.y * 92.0) * 0.6
            };
            // Position alone decides the bend, so neighbouring roads bend together
            // and a road reads the same from either end.
            let at = *at + vec2(sway(1), sway(2)).clamp_length_max(1.0) * stray * free;
            [at.x / span, at.y / span / ASPECT]
        })
        .collect()
}
