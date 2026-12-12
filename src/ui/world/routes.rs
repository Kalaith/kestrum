//! The normal road and selected route share authored atlas geometry; bridges stand
//! where the generated land puts water under a road.
use super::*;
use kestrum::{
    data::world::Route, landscape::Bridge, navigation::MapView, state::world::CampaignWorld,
};

pub(super) fn draw_roads(ctx: &Context<'_>, exploration: Option<&MapExploration>) {
    let Some(campaign) = ctx.campaign_view else {
        return;
    };
    let world = &campaign.world;
    let bounds = ctx.view.bounds();
    if let Some(area) = exploration {
        for points in &area.connection_hints {
            frontier(ctx, area, points);
            frontier_bridges(ctx, world, area, points);
        }
    }
    for route in &world.routes {
        let Some(points) = projected_points(ctx, world, route) else {
            continue;
        };
        let detail = ctx.view.band() == MapScaleBand::Detail;
        stroke(bounds, &points, if detail { 4.0 } else { 3.0 }, INK);
        stroke(bounds, &points, if detail { 1.5 } else { 1.0 }, BRASS);
        for span in projected_bridges(ctx, world, route) {
            bridge(bounds, span);
        }
    }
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
    let (from, to) = match scope {
        MapScope::World => route.major_connection.and_then(|[from, to]| {
            world
                .marker(from)
                .zip(world.marker(to))
                .map(|(from, to)| (from.position, to.position))
        })?,
        MapScope::Region(region) if world.layout_revision >= 5 => {
            endpoints_for_region(world, region, route)?
        }
        MapScope::Region(region) => world
            .region_site_position(region, route.from)
            .zip(world.region_site_position(region, route.to))?,
    };
    let geometry = world.atlas_paths.get(&route.id);
    let waypoints = match scope {
        MapScope::World => geometry
            .into_iter()
            .flat_map(|path| path.waypoints.iter().copied())
            .collect::<Vec<_>>(),
        MapScope::Region(region) if world.layout_revision >= 5 => geometry
            .into_iter()
            .flat_map(|path| path.waypoints.iter().copied())
            .filter_map(|point| world.region_position(region, point))
            .collect(),
        MapScope::Region(_) => Vec::new(),
    };
    Some(
        std::iter::once(from)
            .chain(waypoints)
            .chain(std::iter::once(to))
            .map(|point| view.project_normalized(point))
            .collect(),
    )
}

fn endpoints_for_region(
    world: &CampaignWorld,
    region: kestrum::data::world::MarkerId,
    route: &Route,
) -> Option<([f32; 2], [f32; 2])> {
    let touches_vicinity = world.region_site_position(region, route.from).is_some()
        || world.region_site_position(region, route.to).is_some();
    if !touches_vicinity {
        return None;
    }
    world
        .site(route.from)
        .and_then(|site| world.region_position(region, site.position))
        .zip(
            world
                .site(route.to)
                .and_then(|site| world.region_position(region, site.position)),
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
    for span in land
        .all_bridges()
        .filter_map(|bridge| span_on_map(ctx, world, bridge))
        .filter(|span| span.iter().all(|end| seen(end) && on_road(end)))
    {
        bridge(ctx.view.bounds(), span.map(|end| ctx.view.project(end)));
    }
}

fn frontier(ctx: &Context<'_>, exploration: &MapExploration, points: &[Vec2]) {
    // Sample authored bends in atlas space and fade the road into the same cover
    // as the terrain. Unknown endpoints and entirely hidden roads stay concealed.
    let bounds = ctx.view.bounds();
    for segment in points.windows(2) {
        let steps = (segment[0].distance(segment[1]) / 6.0).ceil().max(1.0) as u32;
        for step in 0..steps {
            let start = segment[0].lerp(segment[1], step as f32 / steps as f32);
            let end = segment[0].lerp(segment[1], (step + 1) as f32 / steps as f32);
            let alpha = 1.0 - exploration.opacity((start + end) * 0.5);
            if alpha <= 0.0 {
                continue;
            }
            let projected = [ctx.view.project(start), ctx.view.project(end)];
            stroke(
                bounds,
                &projected,
                3.0,
                Color::new(INK.r, INK.g, INK.b, alpha),
            );
            stroke(
                bounds,
                &projected,
                1.0,
                Color::new(BRASS.r, BRASS.g, BRASS.b, alpha),
            );
        }
    }
}

pub(super) fn endpoints(
    ctx: &Context<'_>,
    world: &CampaignWorld,
    route: &Route,
) -> Option<([f32; 2], [f32; 2])> {
    match ctx.navigation.scope() {
        MapScope::World => route.major_connection.and_then(|[from, to]| {
            world
                .marker(from)
                .zip(world.marker(to))
                .map(|(a, b)| (a.position, b.position))
        }),
        MapScope::Region(region) if world.layout_revision >= 5 => {
            endpoints_for_region(world, region, route)
        }
        MapScope::Region(region) => world
            .region_site_position(region, route.from)
            .zip(world.region_site_position(region, route.to)),
    }
}

pub(super) fn stroke(bounds: Rect, points: &[Vec2], width: f32, color: Color) {
    for segment in points.windows(2) {
        // Cull the segment's extent, never its endpoints: long roads can cross
        // the viewport while both places are outside it. The renderer clips.
        let min = segment[0].min(segment[1]) - Vec2::splat(width);
        let max = segment[0].max(segment[1]) + Vec2::splat(width);
        if !Rect::new(min.x, min.y, max.x - min.x, max.y - min.y).overlaps(&bounds) {
            continue;
        }
        draw_line(
            segment[0].x,
            segment[0].y,
            segment[1].x,
            segment[1].y,
            width,
            color,
        );
    }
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

fn bridge(bounds: Rect, [from, to]: [Vec2; 2]) {
    let center = (from + to) * 0.5;
    if !bounds.contains(center) {
        return;
    }
    let direction = (to - from).try_normalize().unwrap_or(Vec2::X);
    // Reach onto both banks; a brook still gets a bridge large enough to see.
    let half = (from.distance(to) * 0.5 + 4.0).max(7.0);
    let side = vec2(-direction.y, direction.x) * 4.0;
    let start = center - direction * half;
    let end = center + direction * half;
    draw_line(start.x, start.y, end.x, end.y, 12.0, INK);
    for offset in [-1.0, 1.0] {
        let a = start + side * offset;
        let b = end + side * offset;
        draw_line(a.x, a.y, b.x, b.y, 1.5, CREAM);
    }
    let planks = (half * 2.0 / 5.0) as i32;
    for plank in 1..planks {
        let center = start.lerp(end, plank as f32 / planks as f32);
        let a = center - side;
        let b = center + side;
        draw_line(a.x, a.y, b.x, b.y, 1.5, BRASS);
    }
}
