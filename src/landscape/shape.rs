//! Plane geometry for coastlines and authored lines, in map units.

use super::{field::Field, to_map, ASPECT};
use macroquad::prelude::{vec2, Vec2};
use macroquad_toolkit::noise::seeded_fractal;

pub(super) fn segment_distance(at: Vec2, start: Vec2, end: Vec2) -> f32 {
    at.distance(nearest_on_segment(at, start, end))
}

fn nearest_on_segment(at: Vec2, start: Vec2, end: Vec2) -> Vec2 {
    let along = end - start;
    let length = along.length_squared();
    if length <= f32::EPSILON {
        return start;
    }
    start + along * ((at - start).dot(along) / length).clamp(0.0, 1.0)
}

pub(super) fn distance(at: Vec2, line: &[Vec2]) -> f32 {
    line.windows(2)
        .map(|pair| segment_distance(at, pair[0], pair[1]))
        .fold(f32::INFINITY, f32::min)
}

pub(super) fn nearest(at: Vec2, line: &[Vec2]) -> Option<Vec2> {
    line.windows(2)
        .map(|pair| nearest_on_segment(at, pair[0], pair[1]))
        .min_by(|a, b| at.distance_squared(*a).total_cmp(&at.distance_squared(*b)))
}

/// Evenly spaced points along a line, including both ends.
pub(super) fn resample(line: &[Vec2], spacing: f32) -> Vec<Vec2> {
    let mut points = Vec::new();
    for pair in line.windows(2) {
        let steps = (pair[0].distance(pair[1]) / spacing).ceil().max(1.0) as usize;
        points.extend((0..steps).map(|step| pair[0].lerp(pair[1], step as f32 / steps as f32)));
    }
    points.extend(line.last());
    points
}

/// Fewer points that stay within `slack` of the line.
pub(super) fn simplify(line: &[Vec2], slack: f32) -> Vec<Vec2> {
    let (Some(first), Some(last)) = (line.first(), line.last()) else {
        return Vec::new();
    };
    let farthest = line
        .iter()
        .enumerate()
        .map(|(index, at)| (index, segment_distance(*at, *first, *last)))
        .max_by(|a, b| a.1.total_cmp(&b.1));
    match farthest {
        Some((index, away)) if away > slack => {
            let mut kept = simplify(&line[..=index], slack);
            kept.pop();
            kept.extend(simplify(&line[index..], slack));
            kept
        }
        _ => vec![*first, *last],
    }
}

/// Chaikin corner cutting; the ends stay fixed.
pub(super) fn smooth(line: &[Vec2], passes: usize) -> Vec<Vec2> {
    let mut line = line.to_vec();
    for _ in 0..passes {
        if line.len() < 3 {
            break;
        }
        let mut next = vec![line[0]];
        for pair in line.windows(2) {
            next.push(pair[0].lerp(pair[1], 0.25));
            next.push(pair[0].lerp(pair[1], 0.75));
        }
        next.extend(line.last());
        line = next;
    }
    line
}

/// Signed distance to the roughened coast: positive inland.
pub(super) async fn shoreline(seed: u32, coast: &[Vec<[f32; 2]>]) -> Field {
    let polygons: Vec<Vec<Vec2>> = coast
        .iter()
        .map(|polygon| polygon.iter().copied().map(to_map).collect())
        .collect();
    Field::build(|at| {
        let warp = vec2(
            seeded_fractal(seed ^ 3, at.x * 16.0, at.y * 16.0, 5),
            seeded_fractal(seed ^ 7, at.x * 16.0, at.y * 16.0, 5),
        );
        // Warped samples may leave the sheet; land running off the edge continues.
        let sample = (at + warp * 0.034).clamp(Vec2::splat(0.0005), vec2(0.9995, ASPECT - 0.0005));
        polygons
            .iter()
            .map(|polygon| signed(sample, polygon))
            .fold(f32::NEG_INFINITY, f32::max)
    })
    .await
}

/// Pull the sea, or an inland lake, up to an authored coast line. Water takes
/// the side facing away from the nearest place.
pub(super) async fn cut_coast(
    shore: &mut Field,
    seed: u32,
    line: &[Vec2],
    width: f32,
    place: Vec2,
) {
    let reach = (width * 1.4).min(0.055);
    // Land on both sides falls to the new waterline, leaving no step behind it.
    shore
        .stamp(line, reach + 0.07, |at, _, value| {
            let Some((distance, side)) = line
                .windows(2)
                .map(|pair| {
                    let along = pair[1] - pair[0];
                    (
                        segment_distance(at, pair[0], pair[1]),
                        along.perp_dot(at - pair[0]) * along.perp_dot(place - pair[0]),
                    )
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
            else {
                return value;
            };
            if side >= 0.0 {
                return value.min(distance);
            }
            if distance >= reach {
                return value.min(distance - reach);
            }
            let fray = seeded_fractal(seed ^ 17, at.x * 50.0, at.y * 50.0, 3) * reach * 0.35;
            let basin = (distance.min(reach - distance) + fray).min(0.02);
            value.min(-basin)
        })
        .await;
}

fn signed(at: Vec2, polygon: &[Vec2]) -> f32 {
    let mut inside = false;
    let mut nearest = f32::INFINITY;
    let mut previous = polygon[polygon.len() - 1];
    for &current in polygon {
        if (current.y > at.y) != (previous.y > at.y)
            && at.x
                < (previous.x - current.x) * (at.y - current.y) / (previous.y - current.y)
                    + current.x
        {
            inside = !inside;
        }
        if !on_frame(previous, current) {
            nearest = nearest.min(segment_distance(at, previous, current));
        }
        previous = current;
    }
    if inside {
        nearest
    } else {
        -nearest
    }
}

/// Edges along the sheet border close the polygon; they are not coast.
fn on_frame(a: Vec2, b: Vec2) -> bool {
    let shared = |a: f32, b: f32, edge: f32| (a - edge).abs() < 1e-5 && (b - edge).abs() < 1e-5;
    shared(a.x, b.x, 0.0)
        || shared(a.x, b.x, 1.0)
        || shared(a.y, b.y, 0.0)
        || shared(a.y, b.y, ASPECT)
}
