//! The normal road and selected route share authored atlas geometry; bridges stand
//! where the generated land puts water under a road.
use super::*;
use kestrum::{
    data::world::Route,
    landscape::Bridge,
    navigation::{road_line, MapView},
    state::world::CampaignWorld,
};

pub(super) fn draw_roads(ctx: &Context<'_>, exploration: Option<&MapExploration>) {
    let Some(campaign) = ctx.campaign_view else {
        return;
    };
    let world = &campaign.world;
    let local = ctx.navigation.scope() != MapScope::World;
    if let Some(area) = exploration {
        for points in &area.connection_hints {
            frontier(ctx, area, points);
            frontier_bridges(ctx, world, area, points);
        }
    }
    // Lanes first, so made roads run over them where they meet.
    let mut routes: Vec<_> = world.routes.iter().collect();
    routes.sort_by_key(|route| (route.road.improved, route.id));
    for route in routes {
        let Some(points) = projected_points(ctx, world, route) else {
            continue;
        };
        let make = Make::of(ctx, Some(route));
        road(ctx.view.bounds(), &points, make, |_| 1.0);
        for span in projected_bridges(ctx, world, route) {
            bridge(ctx.view.bounds(), &points, span, make.width, local);
        }
    }
}

const VERGE: Color = Color::new(0.16, 0.14, 0.10, 0.62);
const LANE: Color = Color::new(0.66, 0.55, 0.37, 1.0);
const PAVED: Color = Color::new(0.83, 0.77, 0.62, 1.0);
const BROKEN: Color = Color::new(0.45, 0.36, 0.26, 1.0);

/// How a road was made, and how wide it is on screen.
#[derive(Clone, Copy)]
struct Make {
    width: f32,
    paved: bool,
    damaged: bool,
}

impl Make {
    /// An unexplored road is drawn as a lane; its state is not yet known.
    fn of(ctx: &Context<'_>, route: Option<&Route>) -> Self {
        let zoom = ctx.view.camera.zoom();
        let paved = route.is_some_and(|route| route.road.improved);
        let width = match ctx.navigation.scope() {
            MapScope::World => 3.2 * zoom.powf(0.6),
            MapScope::Region(_) => 9.0 * zoom,
        };
        Self {
            width: if paved { width * 1.45 } else { width }.max(1.6),
            paved,
            damaged: route.is_some_and(|route| route.road.damage > 0),
        }
    }
}

fn road(bounds: Rect, points: &[Vec2], make: Make, cover: impl Fn(usize) -> f32) {
    let verge = make.width + 2.4;
    ribbon(bounds, points, verge, |index| fade(VERGE, cover(index)));
    let surface = if make.paved { PAVED } else { LANE };
    ribbon(bounds, points, make.width, |index| {
        let broken = make.damaged && index % 4 < 2;
        fade(if broken { BROKEN } else { surface }, cover(index))
    });
    if make.width > 7.0 {
        // Wheels wear a lane hollow; a made road keeps a crown.
        let worn = if make.paved { 1.06 } else { 0.84 };
        let color = Color::new(surface.r * worn, surface.g * worn, surface.b * worn, 0.8);
        let width = make.width * 0.4;
        ribbon(bounds, points, width, |index| fade(color, cover(index)));
    }
}

fn fade(color: Color, alpha: f32) -> Color {
    Color::new(color.r, color.g, color.b, color.a * alpha)
}

pub(super) fn draw_preview(ctx: &Context<'_>) {
    if ctx.movement.stage == super::super::MoveStage::Inactive {
        return;
    }
    let Some(campaign) = ctx.campaign_view else {
        return;
    };
    for route in &campaign.world.routes {
        let Some(points) = projected_points(ctx, &campaign.world, route) else {
            continue;
        };
        selected_route(ctx, route, &points);
    }
}

pub(super) fn projected_points(
    ctx: &Context<'_>,
    world: &CampaignWorld,
    route: &Route,
) -> Option<Vec<Vec2>> {
    projected_polyline(world, route, ctx.navigation.scope(), ctx.view)
}

pub(super) fn projected_polyline(
    world: &CampaignWorld,
    route: &Route,
    scope: MapScope,
    view: &MapView,
) -> Option<Vec<Vec2>> {
    Some(
        road_line(world, route, scope)?
            .into_iter()
            .map(|point| view.project_normalized(point))
            .collect(),
    )
}

/// Both ends of every bridge on this road, on screen.
fn projected_bridges(ctx: &Context<'_>, world: &CampaignWorld, route: &Route) -> Vec<[Vec2; 2]> {
    let Some(land) = ctx.ground.land() else {
        return Vec::new();
    };
    land.bridges(route.id)
        .iter()
        .filter_map(|bridge| span_on_map(ctx, world, bridge))
        .map(|span| span.map(|end| ctx.view.project(end)))
        .collect()
}

/// Both ends of a bridge on the map being shown, before the camera moves them.
fn span_on_map(ctx: &Context<'_>, world: &CampaignWorld, bridge: &Bridge) -> Option<[Vec2; 2]> {
    let place = |end: [f32; 2]| match ctx.navigation.scope() {
        MapScope::World => Some(ctx.view.normalized_world(end)),
        MapScope::Region(region) if world.layout_revision >= 5 => world
            .region_position(region, end)
            .map(|end| ctx.view.normalized_world(end)),
        MapScope::Region(_) => None,
    };
    Some([place(bridge.ends[0])?, place(bridge.ends[1])?])
}

/// Bridges on the visible part of a road whose far end is still unknown.
fn frontier_bridges(
    ctx: &Context<'_>,
    world: &CampaignWorld,
    exploration: &MapExploration,
    points: &[Vec2],
) {
    let Some(land) = ctx.ground.land() else {
        return;
    };
    let on_road = |end: &Vec2| {
        points.windows(2).any(|pair| {
            let along = pair[1] - pair[0];
            let length = along.length_squared().max(f32::EPSILON);
            let t = ((*end - pair[0]).dot(along) / length).clamp(0.0, 1.0);
            (pair[0] + along * t).distance(*end) < 2.0
        })
    };
    let seen = |end: &Vec2| exploration.opacity(*end) < 0.5;
    let local = ctx.navigation.scope() != MapScope::World;
    let width = Make::of(ctx, None).width;
    let road: Vec<_> = points.iter().map(|at| ctx.view.project(*at)).collect();
    for span in land
        .all_bridges()
        .filter_map(|bridge| span_on_map(ctx, world, bridge))
        .filter(|span| span.iter().all(|end| seen(end) && on_road(end)))
    {
        let span = span.map(|end| ctx.view.project(end));
        bridge(ctx.view.bounds(), &road, span, width, local);
    }
}

fn frontier(ctx: &Context<'_>, exploration: &MapExploration, points: &[Vec2]) {
    // Fade the road into the same cover as the terrain. Unknown ends and entirely
    // hidden roads stay concealed.
    let seen: Vec<f32> = points
        .iter()
        .map(|at| 1.0 - exploration.opacity(*at))
        .collect();
    if seen.iter().all(|alpha| *alpha <= 0.0) {
        return;
    }
    let projected: Vec<_> = points.iter().map(|at| ctx.view.project(*at)).collect();
    let make = Make::of(ctx, None);
    road(ctx.view.bounds(), &projected, make, |index| seen[index]);
}

/// A continuous soft-edged band. Colours are asked for point by point.
fn ribbon(bounds: Rect, points: &[Vec2], width: f32, color: impl Fn(usize) -> Color) {
    const SOFT: f32 = 0.9;
    // Cull the line's extent, never its ends: long roads can cross the view while
    // both places are outside it.
    let low = points.iter().copied().fold(Vec2::INFINITY, Vec2::min) - width;
    let high = points.iter().copied().fold(Vec2::NEG_INFINITY, Vec2::max) + width;
    if points.len() < 2
        || !Rect::new(low.x, low.y, high.x - low.x, high.y - low.y).overlaps(&bounds)
    {
        return;
    }
    let inner = (width * 0.5 - SOFT * 0.5).max(0.0);
    let mut mesh = Mesh {
        vertices: Vec::with_capacity(points.len() * 4),
        indices: Vec::with_capacity(points.len() * 18),
        texture: None,
    };
    for (index, at) in points.iter().enumerate() {
        let before = points[index.saturating_sub(1)];
        let after = points[(index + 1).min(points.len() - 1)];
        let side = (after - before).normalize_or_zero().perp();
        let full = color(index);
        let clear = fade(full, 0.0);
        for (offset, color) in [
            (-inner - SOFT, clear),
            (-inner, full),
            (inner, full),
            (inner + SOFT, clear),
        ] {
            let at = *at + side * offset;
            mesh.vertices
                .push(Vertex::new(at.x, at.y, 0.0, 0.0, 0.0, color));
        }
        if index > 0 {
            let start = (index as u16 - 1) * 4;
            for lane in start..start + 3 {
                mesh.indices
                    .extend([lane, lane + 1, lane + 5, lane, lane + 5, lane + 4]);
            }
        }
    }
    draw_mesh(&mesh);
}

pub(super) fn stroke(bounds: Rect, points: &[Vec2], width: f32, color: Color) {
    ribbon(bounds, points, width, |_| color);
}

fn selected_route(ctx: &Context<'_>, route: &Route, points: &[Vec2]) {
    if ctx.movement.stage == super::super::MoveStage::Inactive {
        return;
    }
    let Some(preview) = ctx.movement.preview.as_ref() else {
        return;
    };
    let Some((index, step)) = preview
        .steps
        .iter()
        .enumerate()
        .find(|(_, step)| step.route == route.id)
    else {
        return;
    };
    let color = if index < preview.reachable_steps {
        CREAM
    } else if preview.blocked.is_none() {
        BRASS
    } else {
        Color::new(0.86, 0.51, 0.39, 1.0)
    };
    let bounds = ctx.view.bounds();
    stroke(bounds, points, 5.0, color);
    let center = midpoint(points);
    if !bounds.contains(center) {
        return;
    }
    draw_circle(center.x, center.y, 14.0, INK);
    body(
        ctx,
        &step.cost.to_string(),
        center + vec2(-5.0, 6.0),
        16.0,
        color,
    );
}

pub(super) fn midpoint(points: &[Vec2]) -> Vec2 {
    let mut remaining = points.windows(2).map(|p| p[0].distance(p[1])).sum::<f32>() * 0.5;
    for segment in points.windows(2) {
        let length = segment[0].distance(segment[1]);
        if remaining <= length && length > 0.0 {
            return segment[0].lerp(segment[1], remaining / length);
        }
        remaining -= length;
    }
    points[0]
}

/// A timber or stone deck following the road from bank to bank.
fn bridge(bounds: Rect, road: &[Vec2], [from, to]: [Vec2; 2], width: f32, local: bool) {
    if !bounds.contains((from + to) * 0.5) {
        return;
    }
    let direction = (to - from).try_normalize().unwrap_or(Vec2::X);
    // Reach onto both banks; a brook still gets a bridge large enough to see.
    let overlap = (width * 0.8).max(3.0);
    let deck = section(road, from - direction * overlap, to + direction * overlap);
    if deck.len() < 2 {
        return;
    }
    let width = width + if local { 5.0 } else { 3.6 };
    let drop = vec2(width * 0.30, width * 0.42);
    let shadow: Vec<_> = deck.iter().map(|at| *at + drop).collect();
    stroke(bounds, &shadow, width, Color::new(0.05, 0.10, 0.12, 0.5));
    stroke(bounds, &deck, width, Color::new(0.20, 0.16, 0.12, 1.0));
    stroke(
        bounds,
        &deck,
        width - 2.0,
        Color::new(0.74, 0.66, 0.52, 1.0),
    );
    let step = (width * 0.34).max(2.6);
    let joint = Color::new(0.36, 0.28, 0.20, 0.75);
    for pair in deck.windows(2) {
        let along = pair[1] - pair[0];
        let side = along.normalize_or_zero().perp() * (width * 0.5 - 1.4);
        let planks = (along.length() / step).round().max(1.0) as usize;
        for plank in 0..planks {
            let at = pair[0] + along * (plank as f32 / planks as f32);
            let (a, b) = (at - side, at + side);
            draw_line(a.x, a.y, b.x, b.y, 0.9, joint);
        }
    }
    let rail = (width * 0.16).clamp(1.2, 3.2);
    for edge in [-1.0, 1.0] {
        let parapet: Vec<_> = deck
            .iter()
            .enumerate()
            .map(|(index, at)| {
                let before = deck[index.saturating_sub(1)];
                let after = deck[(index + 1).min(deck.len() - 1)];
                let side = (after - before).normalize_or_zero().perp();
                *at + side * edge * (width * 0.5 - rail * 0.4)
            })
            .collect();
        stroke(bounds, &parapet, rail, Color::new(0.88, 0.83, 0.71, 1.0));
    }
}

/// The part of a line between the points on it nearest to two others.
fn section(line: &[Vec2], from: Vec2, to: Vec2) -> Vec<Vec2> {
    let locate = |target: Vec2| {
        line.windows(2)
            .enumerate()
            .map(|(index, pair)| {
                let along = pair[1] - pair[0];
                let length = along.length_squared().max(f32::EPSILON);
                let t = ((target - pair[0]).dot(along) / length).clamp(0.0, 1.0);
                (index, pair[0] + along * t)
            })
            .min_by(|a, b| {
                a.1.distance_squared(target)
                    .total_cmp(&b.1.distance_squared(target))
            })
    };
    let (Some(start), Some(end)) = (locate(from), locate(to)) else {
        return Vec::new();
    };
    let (start, end) = if start.0 <= end.0 {
        (start, end)
    } else {
        (end, start)
    };
    std::iter::once(start.1)
        .chain(line[start.0 + 1..=end.0].iter().copied())
        .chain(std::iter::once(end.1))
        .collect()
}
