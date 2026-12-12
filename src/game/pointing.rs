//! Mouse and key shortcuts. Everything here also has a visible touch control.

use super::*;
use kestrum::navigation::{ArmyTarget, MapScope, MapSelection};

const DOUBLE_CLICK_SECONDS: f64 = 0.35;
const DOUBLE_CLICK_REACH: f32 = 10.0;
/// Browsers echo a touch as mouse movement for a moment after it ends.
const TOUCH_ECHO_SECONDS: f32 = 0.6;

/// How the player is pointing, which decides what a plain click on a place means.
#[derive(Debug)]
pub(super) struct Pointing {
    /// A tap on a place orders the selected army; a left-click only selects.
    pub is_touch: bool,
    since_touch: f32,
    position: Vec2,
    panned_from: Option<Vec2>,
    last_click: Option<(f64, Vec2)>,
}

impl Default for Pointing {
    fn default() -> Self {
        Self {
            is_touch: true,
            since_touch: 0.0,
            position: Vec2::ZERO,
            panned_from: None,
            last_click: None,
        }
    }
}

impl Game {
    /// Runs once a frame after ordinary input, before anything is drawn.
    pub(super) fn point(&mut self, pointer: Pointer, dt: f32) -> Option<UiAction> {
        if !self.capture {
            self.notice_device(pointer, dt);
        }
        self.movement.is_touch = self.pointing.is_touch;
        let playing = self.state.screen == Screen::Campaign && self.state.overlay == Overlay::None;
        if self.capture || !playing {
            self.pointing.panned_from = None;
            return None;
        }
        self.pan_with_middle_button(pointer.position);
        self.preview_hovered_place(pointer);
        if is_key_pressed(KeyCode::Tab) {
            return Some(UiAction::Overview);
        }
        if is_mouse_button_pressed(MouseButton::Right) {
            return self.order_at(pointer.position);
        }
        None
    }

    fn notice_device(&mut self, pointer: Pointer, dt: f32) {
        let pointing = &mut self.pointing;
        if !touches().is_empty() {
            pointing.is_touch = true;
            pointing.since_touch = 0.0;
        } else {
            pointing.since_touch += dt;
            let is_used = pointer.position.distance(pointing.position) > 0.5
                || is_mouse_button_pressed(MouseButton::Left)
                || is_mouse_button_pressed(MouseButton::Right)
                || mouse_wheel().1 != 0.0;
            if is_used && pointing.since_touch > TOUCH_ECHO_SECONDS {
                pointing.is_touch = false;
            }
        }
        pointing.position = pointer.position;
    }

    fn pan_with_middle_button(&mut self, position: Vec2) {
        if is_mouse_button_pressed(MouseButton::Middle) && !self.map_controls_block(position) {
            self.pointing.panned_from = Some(position);
        }
        if !is_mouse_button_down(MouseButton::Middle) {
            self.pointing.panned_from = None;
        }
        if let Some(from) = self.pointing.panned_from {
            self.view.pan(position - from);
            self.pointing.panned_from = Some(position);
        }
    }

    /// A right-click sends the selected army, with the same reviews as a tap.
    fn order_at(&self, position: Vec2) -> Option<UiAction> {
        if self.movement.stage != ui::MoveStage::Map || self.map_controls_block(position) {
            return None;
        }
        match self.place_at(position)? {
            UiAction::SelectMap(place) if self.is_army_at(place) => None,
            action => Some(action),
        }
    }

    /// The destination under a point, or the zoom that would separate a crowd.
    fn place_at(&self, position: Vec2) -> Option<UiAction> {
        let world = &self.projection.as_ref()?.world;
        let panel = Some(ui::movement_panel_bounds(&self.view));
        if let Some(action) = self.group_focus_action(position, position, panel) {
            return Some(action);
        }
        if let Some(target) = self.banner_at(position, position, panel) {
            return self.banner_place(&target);
        }
        self.navigation
            .pick_release(world, &self.view, position, position)
            .map(UiAction::SelectMap)
    }

    /// The place a force banner stands on, as a destination or selection.
    pub(super) fn banner_place(&self, target: &ArmyTarget) -> Option<UiAction> {
        if let Some(position) = target.focus {
            return Some(UiAction::FocusMapGroup(position, self.view.working_zoom()));
        }
        let campaign = self.projection.as_ref()?;
        let id = target.armies.first()?;
        let army = campaign.armies.iter().find(|army| army.id == *id)?;
        Some(UiAction::SelectMap(match self.navigation.scope() {
            MapScope::World => MapSelection::Marker(campaign.world.site(army.site)?.marker),
            MapScope::Region(_) => MapSelection::Site(army.site),
        }))
    }

    fn is_army_at(&self, place: MapSelection) -> bool {
        let Some(site) = self.movement.site else {
            return false;
        };
        match place {
            MapSelection::Site(id) => id == site,
            MapSelection::Marker(id) => self
                .projection
                .as_ref()
                .and_then(|view| view.world.site(site))
                .is_some_and(|site| site.marker == id),
        }
    }

    /// Hovering shows a route without choosing it. A route the player asked for
    /// stays until they choose again, so its buttons can be reached.
    fn preview_hovered_place(&mut self, pointer: Pointer) {
        if self.movement.stage != ui::MoveStage::Map || self.movement.is_touch {
            return;
        }
        let is_chosen = self.movement.hover.is_none()
            && (self.movement.preview.is_some() || !self.movement.status.is_empty());
        if is_chosen {
            return;
        }
        let place = if pointer.down || self.map_controls_block(pointer.position) {
            None
        } else {
            match self.place_at(pointer.position) {
                Some(UiAction::SelectMap(place)) if !self.is_army_at(place) => Some(place),
                _ => None,
            }
        };
        if place == self.movement.hover {
            return;
        }
        match place {
            Some(MapSelection::Site(id)) => self.select_move_destination(id),
            Some(MapSelection::Marker(id)) => self.select_world_destination(id),
            None => {
                self.movement.destination = None;
                self.movement.preview = None;
                self.movement.status.clear();
            }
        }
        self.movement.hover = place;
    }

    /// A second quick click on the same spot brings it to the middle.
    pub(super) fn note_click(&mut self, action: UiAction, position: Vec2) {
        if self.pointing.is_touch || self.capture {
            return;
        }
        if !matches!(
            action,
            UiAction::SelectMap(_) | UiAction::InspectMap(_) | UiAction::BeginMove(_)
        ) {
            self.pointing.last_click = None;
            return;
        }
        let now = get_time();
        let is_double = self.pointing.last_click.is_some_and(|(time, at)| {
            now - time < DOUBLE_CLICK_SECONDS && at.distance(position) < DOUBLE_CLICK_REACH
        });
        self.pointing.last_click = (!is_double).then_some((now, position));
        if !is_double {
            return;
        }
        let Some(view) = &self.projection else {
            return;
        };
        let place = self.navigation.selection().or_else(|| {
            let site = view.world.site(self.movement.site?)?;
            Some(match self.navigation.scope() {
                MapScope::World => MapSelection::Marker(site.marker),
                MapScope::Region(_) => MapSelection::Site(site.id),
            })
        });
        let center = match (place, self.navigation.scope()) {
            (Some(MapSelection::Marker(id)), _) => {
                view.world.marker(id).map(|marker| marker.position)
            }
            (Some(MapSelection::Site(id)), MapScope::Region(region)) => {
                view.world.region_site_position(region, id)
            }
            _ => None,
        };
        if let Some(center) = center {
            self.view.focus(center, self.view.working_zoom());
        }
    }
}
