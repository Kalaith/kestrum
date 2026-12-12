//! Rivers run through every authored crossing and follow the lie of the land: one
//! drainage network, worked out from the sea inland, carries them all downhill.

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
const PLACE_CLEARANCE: f32 = 0.0075;
/// A spring nearer the coast would read as a river stopping short of the sea.
const SOURCE_INLAND: f32 = 0.085;
/// Cost of each step beside a road: a long detour is better than a ford.
const FORD_COST: u32 = 400;
const SETTLED_COST: u32 = 2_000;
/// How steeply the country as a whole falls toward the sea.
const COUNTRY_FALL: f32 = 0.5;
/// Cost of making water rise by the full height range.
const RISE_COST: f32 = 9_000.0;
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
}

pub(super) async fn trace(
    seed: u32,
    height: &Field,
    shore: &Field,
    road: &Field,
    place: &Field,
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
    let survey = Survey::new(seed, height, shore, road, place).await;
    let mut rivers: Vec<River> = Vec::new();
    for mut line in lines {
        let (Some(first), Some(last)) = (line.first().copied(), line.last().copied()) else {
            continue;
        };
        // Water leaves by whichever end drains to the sea more easily.
        if survey.drain[cell(first)] < survey.drain[cell(last)] {
            line.reverse();
        }
        let course = survey.descend(line[line.len() - 1], &rivers);
        let mut points = survey.climb(line[0], &rivers, &line, &course).await;
        points.extend(&line);
        points.extend(course);
        let mut points = survey.meander(&shape::smooth(&points, 3));
        // Meandering moves the end off the river it joins; lead it back.
        let joined = points.last().and_then(|end| {
            rivers
                .iter()
                .filter_map(|river| shape::nearest(*end, &river.points))
                .min_by(|a, b| a.distance(*end).total_cmp(&b.distance(*end)))
                .filter(|meeting| meeting.distance(*end) < 0.016)
        });
        if let Some(meeting) = joined {
            let clear = meeting.distance(*points.last().unwrap_or(&meeting)) + 0.004;
            while points.len() > 2 && points.last().is_some_and(|at| at.distance(meeting) < clear) {
                points.pop();
            }
            points.push(meeting);
        }
        rivers.push(River { points });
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
pub(super) async fn water_distance(rivers: &[River], banks: &Banks, roads: &[Road]) -> Field {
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

/// Cut each river a valley whose bed never rises on the way to its mouth.
pub(super) async fn carve(height: &mut Field, rivers: &[River]) {
    for river in rivers {
        let Some(mut from) = river.points.first().copied() else {
            continue;
        };
        let mut bed = f32::MAX;
        for (index, at) in river.points.iter().enumerate() {
            bed = bed.min(height.at(*at).max(0.02));
            // Valleys are broad, so long steps serve; the bed follows every point.
            if from.distance(*at) < 0.010 && index + 1 < river.points.len() {
                continue;
            }
            height
                .stamp(&[from, *at], 0.045, |_, distance, value| {
                    value.min(bed + distance * distance * 220.0)
                })
                .await;
            from = *at;
        }
    }
}

/// Rivers whose finished bed climbs anywhere between source and mouth.
pub(super) fn uphill(height: &Field, rivers: &[River]) -> usize {
    rivers
        .iter()
        .filter(|river| {
            let mut lowest = f32::MAX;
            river.points.iter().any(|at| {
                let bed = height.at(*at).max(0.0);
                lowest = lowest.min(bed);
                bed > lowest + 0.02
            })
        })
        .count()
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

/// Ground facts on the routing grid, read once however many rivers are traced.
struct Survey<'a> {
    seed: u32,
    road: &'a Field,
    clearance: Vec<f32>,
    height: Vec<f32>,
    shore: Vec<f32>,
    wander: Vec<f32>,
    /// Too close to a place for water.
    settled: Vec<bool>,
    /// Open sea, as opposed to lakes: water connected to the southern edge.
    sea: Vec<bool>,
    /// Distance to that sea. `shore` also counts lakes and the edges of the sheet.
    from_sea: Vec<f32>,
    /// Height with the fall of the whole country; lakes lie level.
    elevation: Vec<f32>,
    /// Effort for water to reach the sea from each cell, and the next cell down.
    drain: Vec<u32>,
    downstream: Vec<usize>,
}

impl<'a> Survey<'a> {
    async fn new(seed: u32, height: &Field, shore: &Field, road: &'a Field, place: &Field) -> Self {
        let mut survey = Self {
            seed,
            road,
            clearance: Vec::new(),
            height: Vec::new(),
            shore: Vec::new(),
            wander: Vec::new(),
            settled: Vec::new(),
            sea: Vec::new(),
            from_sea: Vec::new(),
            elevation: Vec::new(),
            drain: Vec::new(),
            downstream: Vec::new(),
        };
        for row in 0..ROWS {
            for index in (row * COLUMNS) as usize..((row + 1) * COLUMNS) as usize {
                let at = center(index);
                survey.clearance.push(road.at(at));
                survey.height.push(height.at(at));
                survey.shore.push(shore.at(at));
                survey.settled.push(place.at(at) < PLACE_CLEARANCE);
                survey
                    .wander
                    .push(seeded_fractal(seed ^ 83, at.x * 34.0, at.y * 34.0, 3));
            }
            pause().await;
        }
        survey.sea = survey.open_sea();
        survey.from_sea = survey.sea_distance();
        survey.elevation = survey
            .height
            .iter()
            .zip(&survey.from_sea)
            .map(|(height, inland)| height.max(0.0) + inland * COUNTRY_FALL)
            .collect();
        survey.settle_drainage().await;
        survey
    }

    fn open_sea(&self) -> Vec<bool> {
        let mut sea = vec![false; self.shore.len()];
        let mut waiting: Vec<usize> = (sea.len() - COLUMNS as usize..sea.len()).collect();
        while let Some(index) = waiting.pop() {
            if sea[index] || self.shore[index] >= -0.001 {
                continue;
            }
            sea[index] = true;
            waiting.extend(neighbors(index).map(|(next, _)| next));
        }
        sea
    }

    /// Two sweeps settle every cell closely enough on this mostly convex coast.
    fn sea_distance(&self) -> Vec<f32> {
        let mut distance: Vec<f32> = self
            .sea
            .iter()
            .map(|sea| if *sea { 0.0 } else { 2.0 })
            .collect();
        for index in (0..distance.len()).chain((0..distance.len()).rev()) {
            distance[index] = neighbors(index)
                .map(|(next, length)| distance[next] + length * 0.1 * STEP)
                .fold(distance[index], f32::min);
        }
        distance
    }

    /// Spread inland from the sea, always extending the easiest way down.
    async fn settle_drainage(&mut self) {
        self.drain = vec![u32::MAX; self.sea.len()];
        self.downstream = vec![usize::MAX; self.sea.len()];
        let mut queue = BinaryHeap::new();
        for index in 0..self.sea.len() {
            if self.sea[index] && self.shore[index] < -0.003 {
                self.drain[index] = 0;
                queue.push(Reverse((0_u32, index)));
            }
        }
        let mut visited = 0_u32;
        while let Some(Reverse((cost, index))) = queue.pop() {
            visited += 1;
            if visited.is_multiple_of(1024) {
                pause().await;
            }
            if cost > self.drain[index] {
                continue;
            }
            for (next, length) in neighbors(index) {
                let mut total = cost + self.flow_cost(next, index, length);
                if self.clearance[next] < ROAD_CLEARANCE {
                    total += FORD_COST;
                }
                if self.settled[next] {
                    total += SETTLED_COST;
                }
                if total < self.drain[next] {
                    self.drain[next] = total;
                    self.downstream[next] = index;
                    queue.push(Reverse((total, next)));
                }
            }
        }
    }

    /// Effort for water to run from one cell to the next.
    fn flow_cost(&self, from: usize, to: usize, length: f32) -> u32 {
        let rise = (self.elevation[to] - self.elevation[from]).max(0.0);
        let ground = 2.0 + self.wander[from] * 5.0 + self.height[from].max(0.0) * 6.0;
        (length * ground.max(0.5) + rise * RISE_COST) as u32
    }

    /// Down the drainage to the sea, or to the first river met on the way.
    fn descend(&self, start: Vec2, rivers: &[River]) -> Vec<Vec2> {
        let taken = occupied(rivers);
        let mut path = Vec::new();
        let mut index = cell(start);
        while self.downstream[index] != usize::MAX {
            index = self.downstream[index];
            path.push(center(index));
            if taken[index] && center(index).distance(start) > 0.01 {
                break;
            }
        }
        path
    }

    /// Back up to high ground, as a path that ends just above `start`.
    async fn climb(
        &self,
        start: Vec2,
        rivers: &[River],
        own: &[Vec2],
        course: &[Vec2],
    ) -> Vec<Vec2> {
        let mut best = vec![u32::MAX; self.sea.len()];
        let mut below = vec![usize::MAX; self.sea.len()];
        let mut taken = occupied(rivers);
        // Headwaters stay well clear of the river's own lower course.
        for index in course.iter().map(|at| cell(*at)) {
            taken[index] = true;
            for (beside, _) in neighbors(index) {
                taken[beside] = true;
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
            let spring =
                self.from_sea[index] > SOURCE_INLAND && (self.height[index] > 0.42 || cost > 6_000);
            if spring && center(index).distance(start) > 0.01 {
                let mut path = Vec::new();
                let mut step = index;
                while step != origin {
                    path.push(center(step));
                    step = below[step];
                }
                return path;
            }
            for (next, length) in neighbors(index) {
                let near = center(next).distance(start) < 0.008;
                // Never double back over the reach already authored.
                if (self.settled[next] && !near)
                    || (!near && shape::distance(center(next), own) < 0.005)
                    || self.beside_road(index, next, near)
                    || taken[next]
                    || self.shore[next] < 0.01
                {
                    continue;
                }
                let total = cost + self.flow_cost(next, index, length);
                if total < best[next] {
                    best[next] = total;
                    below[next] = index;
                    queue.push(Reverse((total, next)));
                }
            }
        }
        Vec::new()
    }

    /// Water leaving a crossing may hug its own road while parting from it.
    fn beside_road(&self, from: usize, to: usize, near: bool) -> bool {
        let leaving = near && self.clearance[to] >= self.clearance[from] - STEP * 0.2;
        self.clearance[to] < ROAD_CLEARANCE && !leaving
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
}

/// Routing cells a river already runs through.
fn occupied(rivers: &[River]) -> Vec<bool> {
    let mut taken = vec![false; (COLUMNS * ROWS) as usize];
    for river in rivers {
        for at in shape::resample(&river.points, STEP * 0.5) {
            taken[cell(at)] = true;
        }
    }
    taken
}

/// Adjacent routing cells with the length of each step.
fn neighbors(index: usize) -> impl Iterator<Item = (usize, f32)> {
    let (x, y) = (index as i32 % COLUMNS, index as i32 / COLUMNS);
    NEIGHBORS.into_iter().filter_map(move |(dx, dy)| {
        let (nx, ny) = (x + dx, y + dy);
        ((0..COLUMNS).contains(&nx) && (0..ROWS).contains(&ny)).then_some((
            (ny * COLUMNS + nx) as usize,
            if dx != 0 && dy != 0 { 14.1 } else { 10.0 },
        ))
    })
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
