//! Compose the current frame and route UI intents in drawing order.

use super::*;

impl Game {
    pub(super) fn ui_context<'a>(
        &'a self,
        viewport: &'a VirtualUi,
        pointer: Pointer,
        origin: Option<Vec2>,
    ) -> ui::Context<'a> {
        ui::Context {
            viewport,
            ground: &self.ground,
            political_ink: &self.political_ink,
            reading: self.map_reading(),
            motion: self.motion,
            scenery: &self.scenery,
            portraits: &self.portraits,
            notifications: &self.notifications,
            notification_projection: self.notification_projection.as_ref(),
            notification_rules: &self.data.notifications,
            observer: &self.observer,
            observer_log: &self.observer_log.view,
            overview: self.overview.as_ref(),
            overview_ui: &self.overview_ui,
            kingdom: &self.kingdom,
            settlement: &self.settlement,
            siege: &self.siege,
            threat: &self.threat,
            data: &self.data.presentation,
            game_text: &self.data.game_text,
            battle_tactics: &self.data.battle_tactics,
            economy: &self.data.economy,
            rules: &self.data.rules,
            lifecycle: &self.data.lifecycle,
            household_rules: &self.data.households,
            progression: &self.data.progression,
            history: &self.history,
            army: &self.army,
            movement: &self.movement,
            battle: &self.battle,
            battlefield: &self.battlefield_view,
            pending_battle: self
                .state
                .campaign
                .as_ref()
                .and_then(Campaign::strategic)
                .is_some_and(|campaign| campaign.pending_battle.is_some()),
            battle_resolution: self.battlefield.as_ref(),
            help_page: self.help_page,
            state: &self.state,
            preferences: &self.preferences,
            view: &self.view,
            navigation: &self.navigation,
            assets: &self.assets,
            pointer,
            origin,
            save_exists: self.save_exists,
            legacy_save_exists: self.legacy_save_exists,
            import_save_exists: self.import_save_exists,
            saves: &self.saves,
            save_error: &self.save_error,
            setup: &self.setup,
            campaign_view: self.projection.as_ref(),
        }
    }

    /// Captures show everything already in place.
    pub(super) fn progress_motion(&mut self, dt: f32) {
        let shown = ui::Shown {
            has_sheet: self.state.overlay != Overlay::None,
            has_panel: self.movement.stage == ui::MoveStage::Map
                || self.navigation.selection().is_some(),
            mode: self.map_mode,
        };
        let is_still = self.capture || self.preferences.reduced_motion;
        self.motion.advance(shown, dt, is_still);
    }

    pub(super) fn draw_frame(&self, viewport: &VirtualUi, pointer: Pointer) -> Option<UiAction> {
        let tutorial = ui::tutorial_bounds(&self.state, self.view.bounds());
        let below_tutorial = if tutorial.is_some_and(|rect| {
            rect.contains(pointer.position)
                || self.origin.is_some_and(|origin| rect.contains(origin))
        }) {
            pointer.suppressed()
        } else {
            pointer
        };
        let ctx = self.ui_context(viewport, below_tutorial, self.origin);
        let message = self
            .error
            .as_ref()
            .or(self.notice.as_ref().map(|(message, _)| message))
            .filter(|_| !matches!(self.state.overlay, Overlay::Saves | Overlay::SaveRecovery));
        ui::prepare_dynamic_text(&ctx, message.map(String::as_str));
        let action = ui::draw(&ctx);
        let tutorial_action = ui::draw_tutorial(&ui::Context { pointer, ..ctx });
        let feedback_action = message.and_then(|message| ui::feedback(&ctx, message));
        tutorial_action
            .or(feedback_action)
            .or(action)
            .or_else(|| self.map_selection_action(pointer))
    }
}
