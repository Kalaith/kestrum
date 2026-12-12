//! A coarse scalar grid over the country, sampled smoothly at any scale.

use super::{pause, shape, ASPECT};
use macroquad::prelude::{vec2, Vec2};

const COLUMNS: usize = 640;
const ROWS: usize = 360;
const CELL_X: f32 = 1.0 / (COLUMNS - 1) as f32;
const CELL_Y: f32 = ASPECT / (ROWS - 1) as f32;

pub(super) struct Field {
    values: Vec<f32>,
}

impl Field {
    pub fn filled(value: f32) -> Self {
        Self {
            values: vec![value; COLUMNS * ROWS],
        }
    }

    pub async fn build(value: impl Fn(Vec2) -> f32) -> Self {
        let mut field = Self::filled(0.0);
        field.apply(|at, _| value(at)).await;
        field
    }

    /// Distance to the nearest line, measured only within `reach`.
    pub async fn distance(lines: impl Iterator<Item = Vec<Vec2>>, reach: f32) -> Self {
        let mut field = Self::filled(reach);
        for line in lines {
            field
                .stamp(&line, reach, |_, distance, value| value.min(distance))
                .await;
        }
        field
    }

    pub async fn apply(&mut self, change: impl Fn(Vec2, f32) -> f32) {
        for row in 0..ROWS {
            for column in 0..COLUMNS {
                let value = &mut self.values[row * COLUMNS + column];
                *value = change(point(column, row), *value);
            }
            pause().await;
        }
    }

    /// Change cells within `reach` of a line or single point. Segments are visited
    /// in turn, so `change` must tolerate a cell being offered twice.
    pub async fn stamp(
        &mut self,
        line: &[Vec2],
        reach: f32,
        change: impl Fn(Vec2, f32, f32) -> f32,
    ) {
        let segments = line.len().saturating_sub(1).max(1);
        for index in 0..segments {
            let Some(start) = line.get(index).copied() else {
                return;
            };
            let end = line.get(index + 1).copied().unwrap_or(start);
            let low = start.min(end) - Vec2::splat(reach);
            let high = start.max(end) + Vec2::splat(reach);
            let columns = span(low.x / CELL_X, high.x / CELL_X, COLUMNS);
            for row in span(low.y / CELL_Y, high.y / CELL_Y, ROWS) {
                for column in columns.clone() {
                    let at = point(column, row);
                    let distance = shape::segment_distance(at, start, end);
                    if distance < reach {
                        let value = &mut self.values[row * COLUMNS + column];
                        *value = change(at, distance, *value);
                    }
                }
            }
            pause().await;
        }
    }

    pub fn at(&self, at: Vec2) -> f32 {
        self.sample(&Stencil::new(at))
    }

    pub fn sample(&self, stencil: &Stencil) -> f32 {
        let mut total = 0.0;
        for (line, weight) in stencil.down.into_iter().enumerate() {
            let first = stencil.first + line * COLUMNS;
            let cells = &self.values[first..first + 3];
            let across = &stencil.across;
            total += weight * (cells[0] * across[0] + cells[1] * across[1] + cells[2] * across[2]);
        }
        total
    }

    /// Nearest cell, for decisions that need no smoothness.
    pub fn near(&self, at: Vec2) -> f32 {
        let column = ((at.x / CELL_X).round().max(0.0) as usize).min(COLUMNS - 1);
        let row = ((at.y / CELL_Y).round().max(0.0) as usize).min(ROWS - 1);
        self.values[row * COLUMNS + column]
    }
}

/// Quadratic B-spline weights around one point, shared by every field sampled
/// there. Slopes stay continuous, so shading shows no cells.
pub(super) struct Stencil {
    first: usize,
    across: [f32; 3],
    down: [f32; 3],
}

impl Stencil {
    pub fn new(at: Vec2) -> Self {
        let x = (at.x / CELL_X).clamp(0.0, (COLUMNS - 1) as f32);
        let y = (at.y / CELL_Y).clamp(0.0, (ROWS - 1) as f32);
        let column = ((x + 0.5) as usize).clamp(1, COLUMNS - 2);
        let row = ((y + 0.5) as usize).clamp(1, ROWS - 2);
        Self {
            first: (row - 1) * COLUMNS + column - 1,
            across: weights((x - column as f32).clamp(-0.5, 0.5)),
            down: weights((y - row as f32).clamp(-0.5, 0.5)),
        }
    }
}

fn weights(t: f32) -> [f32; 3] {
    [
        0.5 * (0.5 - t) * (0.5 - t),
        0.75 - t * t,
        0.5 * (0.5 + t) * (0.5 + t),
    ]
}

fn point(column: usize, row: usize) -> Vec2 {
    vec2(column as f32 * CELL_X, row as f32 * CELL_Y)
}

fn span(low: f32, high: f32, count: usize) -> std::ops::Range<usize> {
    let first = low.floor().max(0.0) as usize;
    let last = (high.ceil().max(0.0) as usize + 1).min(count);
    first.min(last)..last
}

pub(super) fn smoothstep(low: f32, high: f32, value: f32) -> f32 {
    let t = ((value - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
