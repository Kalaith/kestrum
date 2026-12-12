//! The winding line of one road on whichever map is open.

use super::MapScope;
use crate::{data::world::Route, landscape::winding, state::world::CampaignWorld};

/// Points from the road's first end to its last, normalized to the open map, or
/// none when the road does not touch that map.
pub fn road_line(world: &CampaignWorld, route: &Route, scope: MapScope) -> Option<Vec<[f32; 2]>> {
    let waypoints = || {
        let path = world.atlas_paths.get(&route.id);
        path.into_iter()
            .flat_map(|path| path.waypoints.iter().copied())
    };
    let between = |from, to| -> Vec<_> {
        std::iter::once(from)
            .chain(waypoints())
            .chain(std::iter::once(to))
            .collect()
    };
    let region = match scope {
        MapScope::World => {
            let [from, to] = route.major_connection?;
            let (from, to) = (world.marker(from)?, world.marker(to)?);
            return Some(winding(&between(from.position, to.position), 1.0));
        }
        MapScope::Region(region) => region,
    };
    let local = [route.from, route.to].map(|site| world.region_site_position(region, site));
    if world.layout_revision < 5 {
        // Older regions are drawn on their own local sheets.
        let [from, to] = local;
        return Some(winding(&[from?, to?], 0.125));
    }
    if local.iter().all(Option::is_none) {
        return None;
    }
    let (from, to) = (world.site(route.from)?, world.site(route.to)?);
    winding(&between(from.position, to.position), 1.0)
        .into_iter()
        .map(|point| world.region_position(region, point))
        .collect()
}
