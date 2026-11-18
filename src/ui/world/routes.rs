//! The normal road, selected route and bridge marks share authored atlas geometry.
use super::*;
use kestrum::{data::world::Route, navigation::MapView, state::world::CampaignWorld};

pub(super) fn draw_roads(ctx: &Context<'_>, exploration: Option<&MapExploration>) {
    let Some(campaign) = ctx.campaign_view else {
        return;
    };
    let world = &campaign.world;
    let bounds = ctx.view.bounds();
    let overview = ctx.navigation.scope() == MapScope::World;
    if let Some(area) = exploration {
        for points in &area.connection_hints {
            frontier(ctx, area, points);
        }
    }
    for route in &world.routes {
        let Some(points) = projected_points(ctx, world, route) else {
            continue;
        };
        let detail = ctx.view.band() == MapScaleBand::Detail;
        stroke(bounds, &points, if detail { 4.0 } else { 3.0 }, INK);
        stroke(bounds, &points, if detail { 1.5 } else { 1.0 }, BRASS);
        for position in projected_bridges(ctx, world, route, overview) {
            bridge(bounds, position, &points);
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

fn projected_bridges(
    ctx: &Context<'_>,
    world: &CampaignWorld,
    route: &Route,
    overview: bool,
) -> Vec<Vec2> {
    let Some(path) = world.atlas_paths.get(&route.id) else {
        return Vec::new();
    };
    match ctx.navigation.scope() {
        MapScope::World if overview => path
            .bridges
            .iter()
            .map(|point| ctx.view.project_normalized(*point))
            .collect(),
        MapScope::Region(region) if world.layout_revision >= 5 => path
            .bridges
            .iter()
            .filter_map(|point| world.region_position(region, *point))
            .map(|point| ctx.view.project_normalized(point))
            .collect(),
        _ => Vec::new(),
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

fn bridge(bounds: Rect, position: Vec2, points: &[Vec2]) {
    if !bounds.contains(position) {
        return;
    }
    let Some((center, direction, _)) = points
        .windows(2)
        .filter_map(|segment| {
            let delta = segment[1] - segment[0];
            let length = delta.length_squared();
            if length == 0.0 {
                return None;
            }
            let t = ((position - segment[0]).dot(delta) / length).clamp(0.0, 1.0);
            let center = segment[0] + delta * t;
            Some((center, delta.normalize(), center.distance_squared(position)))
        })
        .min_by(|a, b| a.2.total_cmp(&b.2))
    else {
        return;
    };
    let side = vec2(-direction.y, direction.x) * 4.0;
    let start = center - direction * 7.0;
    let end = center + direction * 7.0;
    draw_line(start.x, start.y, end.x, end.y, 12.0, INK);
    for offset in [-1.0, 1.0] {
        let a = start + side * offset;
        let b = end + side * offset;
        draw_line(a.x, a.y, b.x, b.y, 1.5, CREAM);
    }
    for offset in [-5.0, 0.0, 5.0] {
        let center = center + direction * offset;
        let a = center - side;
        let b = center + side;
        draw_line(a.x, a.y, b.x, b.y, 1.5, BRASS);
    }
}
