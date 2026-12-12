//! Atlas navigation and destination taps; campaign geography stays authoritative.

use super::*;
use kestrum::{
    data::world::{FactionId, MarkerId, SiteId},
    navigation::MapSelection,
};

impl Game {
    /// Start beside the physical home and its usable local routes.
    pub(super) fn focus_initial_home(&mut self) {
        let Some(campaign) = self.state.campaign.as_ref().and_then(Campaign::strategic) else {
            return;
        };
        let site = campaign.factions[&campaign.player].headquarters;
        self.navigation
            .focus_site(&campaign.world, site, &mut self.view);
        self.navigation.clear_selection();
    }

    pub(super) fn focus_home(&mut self) {
        if self.is_observer() {
            self.navigation.reset(&mut self.view);
            if let Some(view) = &self.projection {
                self.navigation.toggle_overview(&view.world, &mut self.view);
            }
            return;
        }
        let Some(campaign) = self.state.campaign.as_ref().and_then(Campaign::strategic) else {
            return;
        };
        let site = self
            .movement
            .site
            .unwrap_or(campaign.factions[&campaign.player].headquarters);
        self.navigation
            .focus_army_site(&campaign.world, site, &mut self.view);
        self.navigation.clear_selection();
    }

    pub(super) fn map_controls_block(&self, point: Vec2) -> bool {
        if !self.view.bounds().contains(point)
            || ui::tutorial_bounds(&self.state, self.view.bounds())
                .is_some_and(|rect| rect.contains(point))
            || ((self.error.is_some() || self.notice.is_some())
                && !matches!(self.state.overlay, Overlay::Saves | Overlay::SaveRecovery)
                && ui::feedback_bounds(&self.state, self.view.bounds()).contains(point))
        {
            return true;
        }
        if self.is_observer() && ui::observer_controls_contain(point, self.view.bounds()) {
            return true;
        }
        if ui::legend_bounds(self.view.bounds(), self.map_reading())
            .is_some_and(|rect| rect.contains(point))
        {
            return true;
        }
        let notifications = self.notification_map_visible();
        let card_open = notifications && self.notifications.is_open;
        if notifications
            && ui::notification_controls_contain(
                point,
                self.view.bounds(),
                &self.notifications,
                self.notification_projection.as_ref(),
            )
        {
            return true;
        }
        if !self.is_observer()
            && ui::attention_bounds(
                self.view.bounds(),
                &self.overview_ui,
                self.overview
                    .as_ref()
                    .map_or(0, |overview| overview.attention.len()),
            )
            .contains(point)
        {
            return true;
        }
        if let Some(campaign) = self.projection.as_ref() {
            let input = self.map_status_input(campaign);
            if ui::map_status_control_contains(point, input) {
                return true;
            }
        }
        ui::map_controls_contain(
            point,
            &self.navigation,
            self.state.campaign.as_ref(),
            &self.view,
            &self.movement,
            card_open,
            self.is_side_card(),
        )
    }

    pub(super) fn map_status_input<'a>(
        &'a self,
        campaign: &'a engine::VisibleCampaign,
    ) -> ui::MapStatusInput<'a> {
        ui::MapStatusInput {
            campaign,
            projection: self.notification_projection.as_ref(),
            notifications: &self.notifications,
            navigation: &self.navigation,
            view: &self.view,
            movement: &self.movement,
            overview: self.overview.as_ref(),
            overview_ui: &self.overview_ui,
            state: &self.state,
            is_choosing: self.is_choosing(),
            reading: self.map_reading(),
        }
    }

    /// Observers always watch kingdoms, with their own older controls.
    pub(super) fn map_reading(&self) -> ui::MapReading {
        if self.is_observer() {
            return ui::MapReading {
                mode: ui::MapMode::Political,
                is_legend_hidden: true,
                ..Default::default()
            };
        }
        let others = self
            .kingdom
            .data
            .as_ref()
            .map_or(0, |data| ui::listed_kingdoms(&data.factions).count());
        ui::MapReading {
            mode: self.map_mode,
            kingdoms: others + 1,
            is_legend_hidden: self.overview_ui.expanded,
        }
    }

    /// A recruit, build or focus choice is open on the map.
    pub(super) fn is_choosing(&self) -> bool {
        self.projection.as_ref().is_some_and(|view| {
            ui::is_choosing(
                &self.state,
                &self.navigation,
                &view.world,
                &self.army,
                &self.settlement,
            )
        })
    }

    /// Choices and observers use the card at the left; everything else the bottom panel.
    pub(super) fn is_side_card(&self) -> bool {
        self.is_observer() || self.is_choosing()
    }

    /// Warning navigation uses only observer-approved objects and never issues travel.
    pub(super) fn focus_attention(&mut self, target: engine::AttentionTarget) {
        let Some(view) = &self.projection else {
            return;
        };
        let site = match target {
            engine::AttentionTarget::Site(id) => id,
            engine::AttentionTarget::Army(id) => {
                let Some(army) = view.armies.iter().find(|army| army.id == id) else {
                    return;
                };
                army.site
            }
        };
        if view.world.site(site).is_none() {
            return;
        }
        self.movement = ui::MoveView::default();
        self.state.overlay = Overlay::None;
        self.navigation
            .focus_site(&view.world, site, &mut self.view);
        if !self.is_observer() {
            if let engine::AttentionTarget::Army(id) = target {
                self.begin_move(id);
            }
        }
    }

    pub(super) fn map_selection_action(&self, pointer: Pointer) -> Option<UiAction> {
        if !pointer.released
            || !self.map_gesture
            || self.state.screen != Screen::Campaign
            || self.state.overlay != Overlay::None
            || self.map_controls_block(pointer.position)
        {
            return None;
        }
        let campaign = self.projection.as_ref()?;
        let world = &campaign.world;
        let origin = self.origin?;
        if origin.distance(pointer.position) > macroquad_toolkit::input::gestures::DRAG_THRESHOLD {
            return None;
        }
        let panel = if self.notification_map_visible() && self.notifications.is_open {
            ui::notification_reserved_rects(
                self.view.bounds(),
                &self.notifications,
                self.notification_projection.as_ref(),
            )
            .last()
            .copied()
        } else if self.movement.stage == ui::MoveStage::Map {
            Some(ui::movement_panel_bounds(&self.view))
        } else {
            ui::selection_bounds(&self.navigation, world, &self.view, self.is_side_card())
        };
        if let Some(action) = self.group_focus_action(origin, pointer.position, panel) {
            return Some(action);
        }
        let ordering = self.movement.stage == ui::MoveStage::Map;
        if campaign.player_turn || campaign.observer_mode {
            if let Some(target) = self.banner_at(origin, pointer.position, panel) {
                if campaign.observer_mode || target.focus.is_some() || self.movement.marching {
                    return self.banner_place(&target);
                }
                return target.armies.first().copied().map(UiAction::BeginMove);
            }
        }
        self.navigation
            .pick_release(world, &self.view, origin, pointer.position)
            .map(|place| {
                if ordering && !self.pointing.is_touch && !self.movement.marching {
                    UiAction::InspectMap(place)
                } else {
                    UiAction::SelectMap(place)
                }
            })
    }

    /// The visible force banner that was both pressed and released.
    pub(super) fn banner_at(
        &self,
        origin: Vec2,
        release: Vec2,
        panel: Option<Rect>,
    ) -> Option<kestrum::navigation::ArmyTarget> {
        let campaign = self.projection.as_ref()?;
        let bounds = self.view.bounds();
        let attention = if campaign.observer_mode {
            Rect::default()
        } else {
            let count = self.overview.as_ref().map_or(0, |it| it.attention.len());
            ui::attention_bounds(bounds, &self.overview_ui, count)
        };
        let notifications = if self.notification_map_visible() {
            ui::notification_reserved_rects(
                bounds,
                &self.notifications,
                self.notification_projection.as_ref(),
            )
        } else {
            Vec::new()
        };
        self.navigation
            .army_targets(&campaign.world, &self.view, &campaign.armies)
            .into_iter()
            .find(|target| {
                target.bounds.contains(origin)
                    && target.bounds.contains(release)
                    && ui::banner_visible(target.bounds, panel, attention)
                    && !notifications.iter().any(|it| it.overlaps(&target.bounds))
            })
    }

    pub(super) fn group_focus_action(
        &self,
        origin: Vec2,
        release: Vec2,
        panel: Option<Rect>,
    ) -> Option<UiAction> {
        let world = &self.projection.as_ref()?.world;
        if let Some(group) = self
            .navigation
            .pick_group_release(world, &self.view, origin, release)
            .filter(|group| !panel.is_some_and(|panel| panel.overlaps(&group.bounds())))
        {
            return Some(UiAction::FocusMapGroup(group.focus, group.zoom));
        }
        let selected = self.navigation.selection();
        let folded = self.navigation.folded(world, &self.view);
        let groups = self.navigation.place_groups(world, &self.view);
        self.navigation
            .targets(world, &self.view)
            .into_iter()
            .filter(|target| {
                target.bounds().contains(origin)
                    && target.bounds().contains(release)
                    && !folded.contains(&target.selection)
                    && !panel.is_some_and(|panel| {
                        panel.contains(target.center) && selected != Some(target.selection)
                    })
            })
            .find_map(|target| {
                groups
                    .iter()
                    .find(|group| group.selections.contains(&target.selection))
                    .map(|group| UiAction::FocusMapGroup(group.focus, group.zoom))
            })
    }

    pub(super) fn select_map(&mut self, selection: MapSelection) {
        let Some(campaign) = self.state.campaign.as_ref().and_then(Campaign::strategic) else {
            return;
        };
        if let Err(error) = self.navigation.select(&campaign.world, selection) {
            self.error = Some(error);
            return;
        }
        if self.state.overlay == Overlay::None {
            self.settlement.mode = ui::SettlementMode::Overview;
            self.settlement.choice = None;
            self.settlement.order = None;
            self.settlement.builder = None;
            self.settlement.status.clear();
            if matches!(self.army.mode, ui::ArmyMode::Recruit { .. }) {
                self.army.mode = ui::ArmyMode::Roster;
                self.army.recruit_page = 0;
                self.army.status.clear();
            }
        }
        self.notifications.clear_card();
        if !self.is_observer() && self.movement.stage == ui::MoveStage::Map {
            self.movement.hover = None;
            match selection {
                MapSelection::Site(id) => self.select_move_destination(id),
                MapSelection::Marker(id) => self.select_world_destination(id),
            }
            if self
                .movement
                .preview
                .as_ref()
                .is_some_and(engine::MovementPreview::can_confirm)
            {
                self.confirm_move();
            }
        }
    }

    pub(super) fn enter_region(&mut self, region: MarkerId) {
        let Some(campaign) = self.state.campaign.as_ref().and_then(Campaign::strategic) else {
            return;
        };
        let visible = match engine::project_map(campaign, campaign.player) {
            Ok(visible) => visible,
            Err(error) => {
                self.error = Some(error.to_string());
                return;
            }
        };
        if let Err(error) = self
            .navigation
            .enter_region(&visible.world, region, &mut self.view)
        {
            self.error = Some(error);
            return;
        }
        self.keep_region_army_visible(&visible);
        self.refresh_move_options();
    }

    fn keep_region_army_visible(&mut self, visible: &engine::VisibleCampaign) {
        if self.movement.stage != ui::MoveStage::Map {
            return;
        }
        let Some(site) = self.movement.site.and_then(|id| visible.world.site(id)) else {
            return;
        };
        let kestrum::navigation::MapScope::Region(region) = self.navigation.scope() else {
            return;
        };
        if visible
            .world
            .region_site_position(region, site.id)
            .is_none()
        {
            return;
        }
        let selectable = self
            .navigation
            .army_targets(&visible.world, &self.view, &visible.armies)
            .iter()
            .any(|target| {
                target
                    .armies
                    .iter()
                    .any(|army| self.movement.armies.contains(army))
                    && [
                        vec2(target.bounds.x, target.bounds.y),
                        vec2(target.bounds.right(), target.bounds.y),
                        vec2(target.bounds.x, target.bounds.bottom()),
                        vec2(target.bounds.right(), target.bounds.bottom()),
                    ]
                    .into_iter()
                    .all(|point| !self.map_controls_block(point))
            });
        if !selectable {
            // Region entry already saved the world camera. Only repair a regional
            // view that hides the selected force, retaining useful saved framing.
            self.navigation
                .focus_army_site(&visible.world, site.id, &mut self.view);
            self.navigation.clear_selection();
        }
    }

    pub(super) fn capture_world(&mut self, scene: &str) {
        self.capture_campaign();
        let region = MarkerId(5);
        if scene.starts_with("headquarters") {
            self.select_map(MapSelection::Marker(MarkerId(1)));
            return;
        }
        if scene.starts_with("world_selected") {
            self.select_map(MapSelection::Marker(region));
            return;
        }
        self.enter_region(region);
        if scene.starts_with("region_partial") || scene.starts_with("region_contested") {
            if let Some(Campaign::Strategic(campaign)) = &mut self.state.campaign {
                // A real anchor configuration with a surviving hostile pocket.
                for site in [5, 6, 8, 9, 10] {
                    campaign
                        .set_site_control(&self.data, SiteId(site), Some(campaign.player), false)
                        .expect("capture uses valid authored sites");
                }
                campaign
                    .set_site_control(&self.data, SiteId(7), Some(FactionId(3)), false)
                    .expect("capture hostile pocket is a valid site");
                if scene.starts_with("region_contested") {
                    campaign
                        .set_site_control(&self.data, SiteId(9), Some(campaign.player), true)
                        .expect("capture contested anchor is a valid site");
                }
            }
            self.select_map(MapSelection::Site(SiteId(9)));
        } else if scene.starts_with("region_selected") {
            self.select_map(MapSelection::Site(SiteId(11)));
        } else if scene.starts_with("region_long_name") {
            if let Some(Campaign::Strategic(campaign)) = &mut self.state.campaign {
                if let Some(site) = campaign
                    .world
                    .sites
                    .iter_mut()
                    .find(|site| site.id == SiteId(10))
                {
                    site.name = "The Riverward Settlement of Silver Hawthorns".into();
                }
            }
            self.select_map(MapSelection::Site(SiteId(10)));
        }
    }
}
