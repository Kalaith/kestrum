//! Rivers run through every authored crossing, then find their own way to the
//! sea without cutting a road the graph says is dry.

use super::{
    field::{smoothstep, Field},
    of_kind, pause, polyline, shape, Road, ASPECT,
};
use crate::data::world::{TerrainFeature, TerrainFeatureKind};
use macroquad::prelude::{vec2, Vec2};
use macroquad_toolkit::noise::seeded_fractal;
use std::{cmp::Reverse, collections::BinaryHeap};

/// How far along its road an authored bridge may span.
pub(super) const CROSSING_REACH: f32 = 0.011;
const COLUMNS: i32 = 320;
const ROWS: i32 = 180;
const STEP: f32 = 1.0 / (COLUMNS - 1) as f32;
const ROAD_CLEARANCE: f32 = 0.0055;
const NEIGHBORS: [(i32, i32); 8] = [
    (1, 0),
    (-1, 0),
    (0, 1),
    (0, -1),
    (1, 1),
    (1, -1),
    (-1, 1),
    (-1, -1),
];

pub(super) struct River {
    /// Source first, mouth last.
    points: Vec<Vec2>,
    /// A river that finds no way out gathers in a lake.
    lake: bool,
}

pub(super) async fn trace(
    seed: u32,
    height: &Field,
    shore: &Field,
    road: &Field,
    roads: &[Road],
    features: &[TerrainFeature],
) -> Vec<River> {
    let mut lines: Vec<Vec<Vec2>> = of_kind(features, TerrainFeatureKind::River)
        .map(polyline)
        .collect();
    for (bridge, across) in crossings(roads) {
        if lines
            .iter()
            .all(|line| shape::distance(bridge, line) > CROSSING_REACH)
        {
            lines.push(vec![bridge - across * 0.012, bridge + across * 0.012]);
        }
    }
    let survey = Survey::new(seed, height, shore, road).await;
    let mut rivers: Vec<River> = Vec::new();
    for mut line in lines {
        let (Some(first), Some(last)) = (line.first().copied(), line.last().copied()) else {
            continue;
        };
        let from_first = survey.walk(first, &rivers, &line, Goal::Mouth).await;
        let from_last = survey.walk(last, &rivers, &line, Goal::Mouth).await;
        let reversed = match (&from_first, &from_last) {
            (Some((a, _)), Some((b, _))) => a < b,
            (Some(_), None) => true,
            _ => false,
        };
        let mouth = if reversed {
            line.reverse();
            from_first
        } else {
            from_last
        };
        let mut points: Vec<Vec2> = survey
            .walk(line[0], &rivers, &line, Goal::Source)
            .await
            .map(|(_, path)| path.into_iter().skip(1).rev().collect())
            .unwrap_or_default();
        points.extend(&line);
        let lake = mouth.is_none();
        points.extend(mouth.into_iter().flat_map(|(_, path)| path).skip(1));
        let mut points = survey.meander(&shape::smooth(&points, 3));
        // Meandering moves the end off the river it joins; lead it back.
        let joined = points.last().and_then(|end| {
            rivers
                .iter()
                .filter_map(|river| shape::nearest(*end, &river.points))
                .min_by(|a, b| a.distance(*end).total_cmp(&b.distance(*end)))
                .filter(|meeting| meeting.distance(*end) < 0.016)
        });
        if let Some(meeting) = joined.filter(|_| !lake) {
            let clear = meeting.distance(*points.last().unwrap_or(&meeting)) + 0.004;
            while points.len() > 2 && points.last().is_some_and(|at| at.distance(meeting) < clear) {
                points.pop();
            }
            points.push(meeting);
        }
        rivers.push(River { points, lake });
    }
    rivers
}

/// Distances to what water must leave dry.
pub(super) struct Banks {
    /// Roads away from their bridges.
    pub road: Field,
    pub place: Field,
}

impl Banks {
    /// How far water at this point would intrude; positive where it may not flow.
    fn intrusion(&self, at: Vec2) -> f32 {
        (0.0021 - self.road.near(at)).max(0.0032 - self.place.near(at))
    }
}

/// Negative inside rivers and lakes.
///
/// Where a road crosses without a bridge the channel narrows to a low causeway,
/// no wider than the road needs.
pub(super) async fn water_distance(
    seed: u32,
    rivers: &[River],
    banks: &Banks,
    roads: &[Road],
) -> Field {
    const REACH: f32 = 0.03;
    let mut fresh = Field::filled(REACH);
    for river in rivers {
        let mut run = 0.0;
        for pair in river.points.windows(2) {
            run += pair[0].distance(pair[1]);
            // Breadth follows the distance flowed, so short brooks stay brooks.
            let half_width = 0.0008 + 0.0019 * (run / 0.40).min(1.0).sqrt();
            fresh
                .stamp(pair, REACH, |_, distance, value| {
                    value.min(distance - half_width)
                })
                .await;
        }
        if let Some(end) = river.points.last().filter(|_| river.lake) {
            fresh
                .stamp(&[*end], REACH, |at, distance, value| {
                    let ragged =
                        1.0 + 0.45 * seeded_fractal(seed ^ 61, at.x * 70.0, at.y * 70.0, 3);
                    value.min(distance - 0.010 * ragged)
                })
                .await;
        }
    }
    fresh
        .apply(|at, value| value.max(banks.intrusion(at)))
        .await;
    // Every bridge keeps a channel to span, whatever the banks beside it need.
    for (bridge, across) in crossings(roads) {
        let channel = [bridge - across * 0.004, bridge + across * 0.004];
        fresh
            .stamp(&channel, 0.008, |at, distance, value| {
                value.min((distance - 0.0024).max(banks.intrusion(at) - 0.0010))
            })
            .await;
    }
    fresh
}

/// Road stretches no bridge carries over water.
pub(super) fn dry_stretches(roads: &[Road]) -> Vec<Vec<Vec2>> {
    let mut stretches = Vec::new();
    for road in roads {
        let mut stretch = Vec::new();
        for at in shape::resample(&road.points, 0.002) {
            if road
                .bridges
                .iter()
                .any(|bridge| bridge.distance(at) < CROSSING_REACH - 0.002)
            {
                stretches.push(std::mem::take(&mut stretch));
            } else {
                stretch.push(at);
            }
        }
        stretches.push(stretch);
    }
    stretches.retain(|stretch| !stretch.is_empty());
    stretches
}

/// Each bridge with the direction its water must run.
fn crossings(roads: &[Road]) -> Vec<(Vec2, Vec2)> {
    roads
        .iter()
        .flat_map(|road| road.bridges.iter().map(move |bridge| (road, *bridge)))
        .filter_map(|(road, bridge)| {
            let pair = road
                .points
                .windows(2)
                .min_by(|a, b| shape::distance(bridge, a).total_cmp(&shape::distance(bridge, b)))?;
            Some((bridge, (pair[1] - pair[0]).normalize_or_zero().perp()))
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Goal {
    Mouth,
    Source,
}

/// Ground facts on the routing grid, read once however many rivers are traced.
struct Survey<'a> {
    seed: u32,
    road: &'a Field,
    clearance: Vec<f32>,
    height: Vec<f32>,
    shore: Vec<f32>,
    wander: Vec<f32>,
}

impl<'a> Survey<'a> {
    async fn new(seed: u32, height: &Field, shore: &Field, road: &'a Field) -> Self {
        let mut survey = Self {
            seed,
            road,
            clearance: Vec::new(),
            height: Vec::new(),
            shore: Vec::new(),
            wander: Vec::new(),
        };
        for row in 0..ROWS {
            for index in (row * COLUMNS) as usize..((row + 1) * COLUMNS) as usize {
                let at = center(index);
                survey.clearance.push(road.at(at));
                survey.height.push(height.at(at));
                survey.shore.push(shore.at(at));
                survey
                    .wander
                    .push(seeded_fractal(seed ^ 83, at.x * 34.0, at.y * 34.0, 3));
            }
            pause().await;
        }
        survey
    }

    /// Cheapest walk from `start` that crosses no dry road, with its cost.
    async fn walk(
        &self,
        start: Vec2,
        rivers: &[River],
        own: &[Vec2],
        goal: Goal,
    ) -> Option<(u32, Vec<Vec2>)> {
        let count = (COLUMNS * ROWS) as usize;
        let mut best = vec![u32::MAX; count];
        let mut parent = vec![usize::MAX; count];
        let mut taken = vec![false; count];
        for river in rivers {
            for at in shape::resample(&river.points, STEP * 0.5) {
                taken[cell(at)] = true;
            }
        }
        let origin = cell(start);
        let mut queue = BinaryHeap::from([Reverse((0_u32, origin))]);
        best[origin] = 0;
        let mut visited = 0_u32;
        while let Some(Reverse((cost, index))) = queue.pop() {
            visited += 1;
            if visited.is_multiple_of(1024) {
                pause().await;
            }
            if cost > best[index] {
                continue;
            }
            let at = center(index);
            let arrived = match goal {
                Goal::Mouth => self.shore[index] < -0.003 || taken[index],
                Goal::Source => self.height[index] > 0.42 || cost > 4_000,
            };
            if arrived && at.distance(start) > 0.01 {
                return Some((cost, retrace(start, index, &parent)));
            }
            let (x, y) = (index as i32 % COLUMNS, index as i32 / COLUMNS);
            for (dx, dy) in NEIGHBORS {
                let (nx, ny) = (x + dx, y + dy);
                if !(0..COLUMNS).contains(&nx) || !(0..ROWS).contains(&ny) {
                    continue;
                }
                let next = (ny * COLUMNS + nx) as usize;
                if !self.passable(start, index, next, own)
                    || (goal == Goal::Source && (taken[next] || self.shore[next] < 0.01))
                {
                    continue;
                }
                let length = if dx != 0 && dy != 0 { 14.1 } else { 10.0 };
                let total = cost + (length * self.resistance(next, goal)) as u32;
                if total < best[next] {
                    best[next] = total;
                    parent[next] = index;
                    queue.push(Reverse((total, next)));
                }
            }
        }
        None
    }

    fn passable(&self, start: Vec2, from: usize, to: usize, own: &[Vec2]) -> bool {
        let at = center(to);
        let near = at.distance(start) < 0.008;
        // Water leaving a crossing may hug its own road, but only while parting from it.
        let leaving = near && self.clearance[to] >= self.clearance[from] - STEP * 0.2;
        if self.clearance[to] < ROAD_CLEARANCE && !leaving {
            return false;
        }
        // Never double back over the reach already authored.
        near || shape::distance(at, own) >= 0.005
    }

    /// Bend a channel naturally in open country; near roads it stays where it was led.
    fn meander(&self, path: &[Vec2]) -> Vec<Vec2> {
        let bent: Vec<Vec2> = shape::resample(path, 0.0025)
            .into_iter()
            .map(|at| {
                let push = |salt: u32| {
                    let seed = self.seed ^ salt;
                    seeded_fractal(seed, at.x * 26.0, at.y * 26.0, 1)
                        + seeded_fractal(seed ^ 1, at.x * 75.0, at.y * 75.0, 2) * 0.45
                };
                let free = smoothstep(0.004, 0.020, self.road.at(at));
                at + vec2(push(89), push(97)) * 0.013 * free
            })
            .collect();
        shape::smooth(&bent, 2)
    }

    fn resistance(&self, index: usize, goal: Goal) -> f32 {
        let climb = match goal {
            Goal::Mouth => self.height[index].max(0.0) * 12.0,
            Goal::Source => 0.0,
        };
        (2.0 + self.wander[index] * 5.0 + climb).max(0.3)
    }
}

fn retrace(start: Vec2, end: usize, parent: &[usize]) -> Vec<Vec2> {
    let mut path = vec![center(end)];
    let mut step = end;
    while parent[step] != usize::MAX {
        step = parent[step];
        path.push(center(step));
    }
    // The origin cell only approximates the true start.
    path.pop();
    path.push(start);
    path.reverse();
    path
}

fn cell(at: Vec2) -> usize {
    let x = (at.x / STEP).round().clamp(0.0, (COLUMNS - 1) as f32) as i32;
    let y = (at.y / ASPECT * (ROWS - 1) as f32)
        .round()
        .clamp(0.0, (ROWS - 1) as f32) as i32;
    (y * COLUMNS + x) as usize
}

fn center(index: usize) -> Vec2 {
    let (x, y) = (index as i32 % COLUMNS, index as i32 / COLUMNS);
    vec2(x as f32 * STEP, y as f32 * ASPECT / (ROWS - 1) as f32)
}
