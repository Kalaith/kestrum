//! One collision-aware layout for map orders, supply and seasonal receipts.

use super::*;
use kestrum::{
    engine::VisibleCampaign,
    navigation::{MapNavigation, MapScope, MapSelection, MapView},
    scenery::Crest,
    state::{notifications::NotificationProjection, GameState, Screen},
};

const MARKER: f32 = 48.0;
/// The drawn tile; its touch target is larger.
const TILE: f32 = 30.0;
const LABEL_WIDTH: f32 = 216.0;

#[derive(Clone, Copy)]
pub struct MapStatusInput<'a> {
    pub campaign: &'a VisibleCampaign,
    pub projection: Option<&'a NotificationProjection>,
    pub notifications: &'a super::super::NotificationSession,
    pub navigation: &'a MapNavigation,
    pub view: &'a MapView,
    pub movement: &'a super::super::MoveView,
    pub overview: Option<&'a kestrum::engine::MapOverview>,
    pub overview_ui: &'a super::super::OverviewView,
    pub state: &'a GameState,
    pub is_choosing: bool,
    pub reading: MapReading,
}

impl<'a> MapStatusInput<'a> {
    pub fn from_context(ctx: &'a Context<'_>) -> Option<Self> {
        Some(Self {
            campaign: ctx.campaign_view?,
            projection: ctx.notification_projection,
            notifications: ctx.notifications,
            navigation: ctx.navigation,
            view: ctx.view,
            movement: ctx.movement,
            overview: ctx.overview,
            overview_ui: ctx.overview_ui,
            state: ctx.state,
            is_choosing: super::super::selection::is_open(ctx),
            reading: ctx.reading,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum StatusAnchor {
    Site(MapSelection),
    Route(kestrum::data::world::RouteId),
}

#[derive(Debug, Clone)]
pub enum StatusContent {
    Work {
        order: kestrum::state::construction::OrderId,
        count: usize,
    },
    Supply {
        count: usize,
    },
    Receipt {
        ids: Vec<kestrum::state::notifications::NotificationId>,
        title: String,
        kind: kestrum::state::notifications::NotificationKind,
        category: kestrum::state::notifications::NotificationCategory,
        priority: kestrum::state::notifications::NotificationPriority,
        active: bool,
    },
}

#[derive(Debug, Clone, Copy)]
pub enum StatusIntent {
    Work(SiteId),
    Supply(SiteId),
    Receipt(kestrum::state::notifications::NotificationId),
}

#[derive(Debug, Clone)]
pub struct StatusMarker {
    pub anchor_point: Vec2,
    pub bounds: Rect,
    pub target: Rect,
    is_captioned: bool,
    pub content: StatusContent,
    pub intent: StatusIntent,
}

pub(super) struct StatusCandidate {
    pub at: Vec2,
    pub content: StatusContent,
    pub intent: StatusIntent,
}

#[derive(Debug, Clone, Default)]
pub struct MapStatusLayout {
    markers: Vec<StatusMarker>,
    status_rects: Vec<Rect>,
}

impl MapStatusLayout {
    pub fn build(input: &MapStatusInput<'_>) -> Self {
        if input.state.screen != Screen::Campaign
            || input.state.overlay != kestrum::state::Overlay::None
            || input.campaign.observer_mode
        {
            return Self::default();
        }
        let mut reserved = base_reserved(input);
        let mut markers = Vec::new();
        let mut candidates: Vec<_> = orders::candidates(input)
            .into_iter()
            .chain(receipts::candidates(input))
            .collect();
        candidates.sort_by_key(StatusCandidate::priority);
        for candidate in candidates {
            let is_captioned = candidate.content.is_captioned(input.view, input.reading);
            let width = MARKER + if is_captioned { LABEL_WIDTH } else { 0.0 };
            let Some((bounds, target)) = place(candidate.at, width, &reserved, input.view.bounds())
            else {
                continue;
            };
            reserved.push(bounds);
            markers.push(StatusMarker {
                anchor_point: candidate.at,
                bounds,
                target,
                is_captioned,
                content: candidate.content,
                intent: candidate.intent,
            });
        }
        let status_rects = markers.iter().map(|marker| marker.bounds).collect();
        Self {
            markers,
            status_rects,
        }
    }

    pub fn reserved_rects(&self) -> &[Rect] {
        &self.status_rects
    }

    pub fn control_targets(&self) -> impl Iterator<Item = Rect> + '_ {
        self.markers.iter().map(|marker| marker.target)
    }

    pub fn control_bounds(&self) -> impl Iterator<Item = Rect> + '_ {
        self.markers.iter().map(|marker| marker.bounds)
    }

    pub fn contains(&self, point: Vec2) -> bool {
        self.markers
            .iter()
            .any(|marker| marker.bounds.contains(point))
    }

    fn tapped(&self, ctx: &Context<'_>) -> Option<StatusIntent> {
        if !ctx.pointer.released {
            return None;
        }
        let origin = ctx.origin?;
        self.markers
            .iter()
            .find(|marker| {
                marker.bounds.contains(origin) && marker.bounds.contains(ctx.pointer.position)
            })
            .map(|marker| marker.intent)
    }
}

pub fn layout_for_context(ctx: &Context<'_>) -> MapStatusLayout {
    MapStatusInput::from_context(ctx)
        .as_ref()
        .map_or_else(MapStatusLayout::default, MapStatusLayout::build)
}

pub fn map_control_contains(point: Vec2, input: MapStatusInput<'_>) -> bool {
    MapStatusLayout::build(&input).contains(point)
}

pub fn layout(input: MapStatusInput<'_>) -> MapStatusLayout {
    MapStatusLayout::build(&input)
}

pub fn action(ctx: &Context<'_>) -> Option<UiAction> {
    let input = MapStatusInput::from_context(ctx)?;
    match MapStatusLayout::build(&input).tapped(ctx)? {
        StatusIntent::Work(site) => Some(UiAction::OpenSettlement(site)),
        StatusIntent::Supply(site) => match input.navigation.scope() {
            MapScope::World => Some(UiAction::OpenSettlement(site)),
            MapScope::Region(_) => Some(UiAction::InspectMap(MapSelection::Site(site))),
        },
        StatusIntent::Receipt(id) => Some(UiAction::Notification(
            super::super::NotificationAction::OpenMapGroup(id),
        )),
    }
}

pub(super) fn draw(ctx: &Context<'_>, layout: &MapStatusLayout) {
    for marker in &layout.markers {
        let (first, second, color) = marker_text(ctx, marker);
        let at = marker.target.center();
        let tile = Rect::new(at.x - TILE * 0.5, at.y - TILE * 0.5, TILE, TILE);
        let edge = vec2(
            marker.anchor_point.x.clamp(tile.x, tile.right()),
            marker.anchor_point.y.clamp(tile.y, tile.bottom()),
        );
        draw_line(
            marker.anchor_point.x,
            marker.anchor_point.y,
            edge.x,
            edge.y,
            2.6,
            INK,
        );
        draw_line(
            marker.anchor_point.x,
            marker.anchor_point.y,
            edge.x,
            edge.y,
            1.2,
            color,
        );
        if marker.is_captioned {
            caption(ctx, marker, &first, &second, color);
        }
        draw_rectangle(tile.x, tile.y, tile.w, tile.h, INK);
        draw_rectangle_lines(tile.x, tile.y, tile.w, tile.h, 2.0, color);
        let sign = Rect::new(at.x - 10.0, at.y - 10.0, 20.0, 20.0);
        let count = match &marker.content {
            StatusContent::Work { count, .. } => {
                ctx.scenery.crest(Crest::Hammer, sign, color);
                *count
            }
            StatusContent::Supply { count } => {
                ctx.scenery.crest(Crest::Broken, sign, color);
                *count
            }
            StatusContent::Receipt {
                ids,
                kind,
                category,
                priority,
                ..
            } => {
                crate::ui::notifications::draw_symbol(at, 0.55, *category, *kind, *priority);
                ids.len()
            }
        };
        if count > 1 {
            let badge = vec2(tile.right(), tile.y + 2.0);
            draw_circle(badge.x, badge.y, 9.0, INK);
            centered(ctx, &count.to_string(), badge + vec2(0.0, 5.0), 14.0, CREAM);
        }
    }
}

/// Words beside the tile, where the map has room for them.
fn caption(ctx: &Context<'_>, marker: &StatusMarker, first: &str, second: &str, color: Color) {
    let fit = |text: &str| {
        let text = truncate_text_to_width_ex(text, LABEL_WIDTH - 24.0, ctx.body_font(), 16.0);
        let width = measure_text(&text, ctx.body_font(), 16, 1.0).width;
        (text, width)
    };
    let (first, second) = (fit(first), fit(second));
    let width = first.1.max(second.1) + 14.0;
    let height = if second.0.is_empty() { 26.0 } else { 44.0 };
    let at = marker.target.center();
    let x = if marker.target.x <= marker.bounds.x + 1.0 {
        at.x + TILE * 0.5
    } else {
        at.x - TILE * 0.5 - width
    };
    let y = at.y - height * 0.5;
    draw_rectangle(x, y, width, height, INK);
    body(ctx, &first.0, vec2(x + 7.0, y + 18.0), 16.0, CREAM);
    if !second.0.is_empty() {
        body(ctx, &second.0, vec2(x + 7.0, y + 37.0), 16.0, color);
    }
}

fn marker_text(ctx: &Context<'_>, marker: &StatusMarker) -> (String, String, Color) {
    match &marker.content {
        StatusContent::Work { order, count } => {
            let order = ctx
                .campaign_view
                .into_iter()
                .flat_map(|view| &view.construction)
                .find(|candidate| candidate.id == *order);
            let Some(order) = order else {
                return (String::new(), String::new(), BRASS);
            };
            let work = ctx.text(work_key(order.kind));
            let count = if *count > 1 {
                format!(" ×{count}")
            } else {
                String::new()
            };
            let progress = ctx
                .text("map_work_progress")
                .replace("{work}", &work)
                .replace("{progress}", &order.progress.to_string())
                .replace("{steps}", &order.required_steps.to_string())
                .replace("{count}", &count);
            let paused = match order.status {
                kestrum::state::construction::ConstructionStatus::Paused { reason } => {
                    let why = ctx.text(pause_key(reason));
                    ctx.text("map_work_paused").replace("{reason}", &why)
                }
                _ => String::new(),
            };
            (progress, paused, Color::new(0.96, 0.75, 0.41, 1.0))
        }
        StatusContent::Supply { count } => {
            let count = if *count > 1 {
                format!(" ×{count}")
            } else {
                String::new()
            };
            (
                ctx.text("map_place_supply_cutoff")
                    .replace("{count}", &count),
                String::new(),
                Color::new(0.96, 0.58, 0.43, 1.0),
            )
        }
        StatusContent::Receipt {
            ids,
            title,
            priority,
            ..
        } => {
            let count = if ids.len() > 1 {
                format!(" +{}", ids.len() - 1)
            } else {
                String::new()
            };
            let color = crate::ui::notifications::priority_color(*priority);
            (format!("{title}{count}"), String::new(), color)
        }
    }
}

fn work_key(kind: kestrum::state::construction::ConstructionKind) -> &'static str {
    use kestrum::state::construction::ConstructionKind::*;
    match kind {
        Outpost => "construction_outpost",
        Road => "construction_road",
        RoadRepair => "construction_road_repair",
        Fort => "construction_fort",
        Facility(kestrum::data::world::Facility::TrainingGround) => "facility_training",
        Facility(kestrum::data::world::Facility::Stable) => "facility_stable",
        Facility(kestrum::data::world::Facility::Infirmary) => "facility_infirmary",
        Facility(kestrum::data::world::Facility::Workshop) => "facility_workshop",
        Facility(kestrum::data::world::Facility::Temple) => "facility_temple",
    }
}

fn pause_key(reason: kestrum::state::construction::ConstructionPause) -> &'static str {
    use kestrum::state::construction::ConstructionPause::*;
    match reason {
        BuilderMissing => "construction_pause_builder_missing",
        BuilderAway => "construction_pause_builder_away",
        SupplyLost => "construction_pause_supply_lost",
        Contested => "construction_pause_contested",
        Combat => "construction_pause_combat",
        NoSettlers => "construction_pause_no_settlers",
        Threat => "construction_pause_threat",
        Ruined => "construction_pause_ruined",
    }
}

fn base_reserved(input: &MapStatusInput<'_>) -> Vec<Rect> {
    let campaign = input.campaign;
    let world = &campaign.world;
    let map_bounds = input.view.bounds();
    let panel = if input.state.overlay == kestrum::state::Overlay::None
        && input.notifications.is_open
        && !campaign.observer_mode
    {
        super::super::notification_reserved_rects(map_bounds, input.notifications, input.projection)
            .last()
            .copied()
    } else if input.movement.stage == super::super::MoveStage::Map {
        Some(super::super::movement_panel_bounds(input.view))
    } else {
        super::super::selection_bounds(
            input.navigation,
            world,
            input.view,
            campaign.observer_mode || input.is_choosing,
        )
    };
    let mut reserved = super::super::hud::reserved(map_bounds, input.reading);
    if let Some(panel) = panel {
        reserved.push(panel);
    }
    reserved.push(super::super::overview::attention_bounds(
        map_bounds,
        input.overview_ui,
        input
            .overview
            .map_or(0, |overview| overview.attention.len()),
    ));
    reserved.push(super::super::feedback_bounds(input.state, map_bounds));
    if let Some(tutorial) = super::super::tutorial_bounds(input.state, map_bounds) {
        reserved.push(tutorial);
    }
    reserved.extend(super::super::notification_reserved_rects(
        map_bounds,
        input.notifications,
        input.projection,
    ));
    reserved.extend(
        input
            .navigation
            .targets(world, input.view)
            .iter()
            .map(MapTarget::bounds),
    );
    let is_capital = |target: &&MapTarget| {
        input
            .overview
            .is_some_and(|overview| match target.selection {
                MapSelection::Marker(id) => overview.markers.get(&id).is_some_and(|it| it.capital),
                MapSelection::Site(id) => overview.sites.get(&id).is_some_and(|it| it.capital),
            })
    };
    reserved.extend(
        input
            .navigation
            .targets(world, input.view)
            .iter()
            .filter(is_capital)
            .map(MapTarget::standard_bounds),
    );
    reserved.extend(
        input
            .navigation
            .place_groups(world, input.view)
            .iter()
            .map(|group| group.bounds()),
    );
    reserved.extend(
        input
            .navigation
            .army_targets(world, input.view, &campaign.armies)
            .iter()
            .map(|target| army_bounds(input, target)),
    );
    reserved
}

fn place(anchor: Vec2, width: f32, reserved: &[Rect], map_bounds: Rect) -> Option<(Rect, Rect)> {
    if !map_bounds.contains(anchor) {
        return None;
    }
    // Beside the place first, then further out; a line leads back to it.
    let directions = [
        vec2(1.0, 0.0),
        vec2(-1.0, 0.0),
        vec2(0.0, 1.0),
        vec2(0.0, -1.0),
        vec2(0.8, -0.8),
        vec2(-0.8, -0.8),
        vec2(0.8, 0.8),
        vec2(-0.8, 0.8),
    ];
    let spots = [50.0, 80.0, 112.0]
        .into_iter()
        .flat_map(|reach| directions.map(|direction| (direction * reach, direction.x < 0.0)));
    spots.into_iter().find_map(|(offset, reversed)| {
        let corner = anchor + offset - MARKER * 0.5;
        let x = if reversed {
            corner.x + MARKER - width
        } else {
            corner.x
        };
        let bounds = Rect::new(x, corner.y, width, MARKER);
        let target = if reversed {
            Rect::new(bounds.right() - MARKER, bounds.y, MARKER, MARKER)
        } else {
            Rect::new(bounds.x, bounds.y, MARKER, MARKER)
        };
        (bounds.x >= 8.0
            && bounds.right() <= map_bounds.w - 8.0
            && bounds.y >= 82.0
            && bounds.bottom() <= map_bounds.h - 114.0
            && !reserved.iter().any(|rect| rect.overlaps(&bounds)))
        .then_some((bounds, target))
    })
}

impl StatusContent {
    /// Tiles stay bare until the player looks closely or asks about supply.
    fn is_captioned(&self, view: &MapView, reading: MapReading) -> bool {
        match view.band() {
            MapScaleBand::Detail => true,
            MapScaleBand::Campaign => {
                matches!(self, Self::Supply { .. }) && reading.mode == MapMode::Supply
            }
            MapScaleBand::Overview => false,
        }
    }
}

impl StatusCandidate {
    fn priority(&self) -> u8 {
        match &self.content {
            StatusContent::Receipt {
                priority, active, ..
            } => match (*active, *priority) {
                (true, kestrum::state::notifications::NotificationPriority::Urgent) => 0,
                (true, kestrum::state::notifications::NotificationPriority::Warning) => 1,
                (_, kestrum::state::notifications::NotificationPriority::Urgent) => 2,
                (_, kestrum::state::notifications::NotificationPriority::Warning) => 3,
                _ => 4,
            },
            StatusContent::Work { .. } => 5,
            StatusContent::Supply { .. } => 6,
        }
    }
}

fn army_bounds(input: &MapStatusInput<'_>, target: &kestrum::navigation::ArmyTarget) -> Rect {
    if !armies::is_named(input.view, input.reading) {
        return target.bounds;
    }
    let center = target.bounds.center();
    Rect::new(center.x - 57.0, center.y - 24.0, 114.0, 60.0)
}
