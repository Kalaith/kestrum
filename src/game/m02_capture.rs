//! Focused captures for persistent map orders and local outcome markers.

mod receipts;
mod routes;
mod work;

use super::*;

impl Game {
    fn shown_status_input(&self) -> ui::MapStatusInput<'_> {
        self.map_status_input(self.projection.as_ref().expect("map projection is current"))
    }

    pub(super) fn capture_m02_map(&mut self, scene: &str) -> bool {
        match scene.trim_end_matches("_minimum") {
            "m02_routes_dismissed" => self.capture_m02_routes_dismissed(),
            "m02_routes_overview" => self.capture_m02_routes_overview(),
            "m02_construction_supply" => self.capture_m02_construction_supply(),
            "m02_receipts_map" => self.capture_m02_receipts_map(),
            "m02_receipt_fallback" => self.capture_m02_receipt_fallback(),
            "m02_map_key" => self.capture_m02_map_key(),
            "busy_season" => self.capture_busy_season(),
            _ => false,
        }
    }

    /// A season ending in trouble: the urgent card opens by the ordinary path.
    fn capture_busy_season(&mut self) -> bool {
        assert!(self.capture_m02_receipts_ready());
        self.critical_seen = Some((None, kestrum::state::notifications::NotificationId(0)));
        self.open_critical_events();
        assert!(self.notifications.is_open);
        self.notice = None;
        true
    }

    fn capture_m02_map_key(&mut self) -> bool {
        self.capture_campaign();
        self.apply(UiAction::MapKey);
        assert_eq!(self.state.overlay, Overlay::Help);
        assert_eq!(self.help_page, ui::MAP_KEY_PAGE);
        self.notice = None;
        true
    }
}
