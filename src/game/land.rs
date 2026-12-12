//! Match the generated land to the open campaign and continue drawing it.

use super::*;
use kestrum::landscape::LandPlan;

impl Game {
    pub(super) fn progress_land(&mut self, viewport: &VirtualUi, pointer: Pointer) {
        let campaign = self.state.campaign.as_ref().and_then(Campaign::strategic);
        let id = campaign.map(|campaign| campaign.campaign_id);
        // Capture scenes replace the world under one campaign identity.
        if self.capture || id != self.ground_campaign {
            let plan = match campaign {
                Some(campaign) => Ok(LandPlan::from_world(&campaign.world)),
                None => self
                    .data
                    .current_layout()
                    .map(|layout| LandPlan::from_layout(&layout)),
            };
            match plan {
                Ok(plan) => self.ground.show(plan),
                Err(error) => self.error = Some(error),
            }
            self.ground_campaign = id;
        }
        let region = ui::region_window(&self.ui_context(viewport, pointer, None));
        self.ground.progress(region, self.capture);
        let mut ink = std::mem::take(&mut self.political_ink);
        ink.refresh(&self.ui_context(viewport, pointer, None));
        self.political_ink = ink;
        let wanted = ui::map_subjects(&self.ui_context(viewport, pointer, None));
        self.scenery.progress(&wanted, self.capture);
    }
}
