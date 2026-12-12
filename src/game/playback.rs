//! What a program playing the game from outside can read (see `crate::playback`).

use super::*;
use kestrum::state::{campaign::CampaignPhase, StrategicCampaign};
use serde_json::{json, Value};

impl Game {
    /// Only what the player may know: places and armies come from the projection.
    pub fn playback_state(&self) -> Value {
        let mut state = json!({
            "screen": format!("{:?}", self.state.screen),
            "overlay": format!("{:?}", self.state.overlay),
            "saves_ready": self.saves.ready,
            "error": self.error,
        });
        let campaign = self.state.campaign.as_ref().and_then(Campaign::strategic);
        if let (Some(campaign), Some(view)) = (campaign, self.projection.as_ref()) {
            state["campaign"] = self.playback_campaign(campaign, view);
        }
        state
    }

    fn playback_campaign(
        &self,
        campaign: &StrategicCampaign,
        view: &engine::VisibleCampaign,
    ) -> Value {
        let viewport = ScreenFit::FULL_HD.viewport();
        let places: Vec<_> = self
            .navigation
            .targets(&view.world, &self.view)
            .into_iter()
            .filter_map(|target| {
                use kestrum::navigation::MapSelection;
                let name = match target.selection {
                    MapSelection::Marker(id) => &view.world.marker(id)?.name,
                    MapSelection::Site(id) => &view.world.site(id)?.name,
                };
                let at = viewport.ui_to_screen(target.center);
                Some(json!({ "name": name, "x": at.x, "y": at.y }))
            })
            .collect();
        let armies: Vec<_> = view
            .armies
            .iter()
            .filter(|army| army.faction == view.player)
            .map(|army| {
                json!({
                    "name": army.name,
                    "at": view.world.site(army.site).map(|site| &site.name),
                })
            })
            .collect();
        let resources = campaign
            .factions
            .get(&campaign.player)
            .map(|faction| &faction.resources);
        json!({
            "season": campaign.completed_rounds,
            "season_of_year": campaign.season_index(),
            "year": campaign.year(self.data.presentation.start_year),
            "player_turn": campaign.phase == CampaignPhase::PlayerTurn,
            "battle_pending": campaign.pending_battle.is_some(),
            "resources": resources,
            "places": places,
            "armies": armies,
        })
    }
}
