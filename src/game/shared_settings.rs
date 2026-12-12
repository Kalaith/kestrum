//! Kestrum's map and notification choices inside the shared Settings page.

use super::Game;
use kestrum::state::notifications::{NotificationDelivery, NotificationKind};
use macroquad_toolkit::{
    menu,
    settings::{SettingsChoice, SettingsExtension, SettingsSection, SettingsTab},
};

const LABELS: &str = "map_labels";
const CONTRAST: &str = "map_contrast";
const MOTION: &str = "motion";

/// Options in the order the notification buttons appear.
const DELIVERIES: [(NotificationDelivery, &str); 3] = [
    (
        NotificationDelivery::TopBarAndHistory,
        "ui_top_bar_and_history",
    ),
    (NotificationDelivery::HistoryOnly, "ui_history_only"),
    (NotificationDelivery::Off, "ui_off"),
];

fn delivery_index(delivery: NotificationDelivery) -> usize {
    DELIVERIES
        .iter()
        .position(|(option, _)| *option == delivery)
        .unwrap_or(0)
}

fn kind_key(kind: NotificationKind) -> String {
    format!("notification_{kind:?}")
}

impl Game {
    /// Publish current preferences, so the page opens with what is in effect.
    pub(super) fn publish_settings(&self) {
        menu::set_settings_extension(SettingsExtension {
            general: vec![self.map_section()],
            tabs: vec![self.notification_tab()],
        });
    }

    /// Adopt the choices the player applied on the shared page.
    pub(super) fn adopt_settings(&mut self) {
        if let Some(value) = menu::settings_choice(LABELS) {
            self.preferences.hide_labels = value == 0;
        }
        if let Some(value) = menu::settings_choice(CONTRAST) {
            self.preferences.high_contrast = value == 1;
        }
        if let Some(value) = menu::settings_choice(MOTION) {
            self.preferences.reduced_motion = value == 1;
        }
        for (kind, rule) in &self.data.notifications.kinds {
            let chosen =
                menu::settings_choice(&kind_key(*kind)).and_then(|index| DELIVERIES.get(index));
            let Some((delivery, _)) = chosen else {
                continue;
            };
            let choices = &mut self.preferences.notifications.choices;
            if *delivery == rule.default_delivery {
                choices.remove(kind);
            } else {
                choices.insert(*kind, *delivery);
            }
        }
        self.audio.adopt_settings();
        self.sync_notification_preferences();
        self.save_preferences();
        self.refresh_notification_projection();
    }

    fn map_section(&self) -> SettingsSection {
        let text = |key: &str| self.data.game_text.text(key).to_owned();
        let switch =
            |key: &str, label: &str, options: [&str; 2], on: bool, default: usize| SettingsChoice {
                key: key.to_owned(),
                label: text(label),
                options: options.map(text).to_vec(),
                value: usize::from(on),
                default,
            };
        let preferences = &self.preferences;
        SettingsSection {
            title: text("map_settings"),
            choices: vec![
                switch(LABELS, "labels", ["off", "on"], !preferences.hide_labels, 1),
                switch(
                    CONTRAST,
                    "contrast",
                    ["standard", "high"],
                    preferences.high_contrast,
                    0,
                ),
                switch(
                    MOTION,
                    "motion",
                    ["motion_full", "motion_reduced"],
                    preferences.reduced_motion,
                    0,
                ),
            ],
        }
    }

    fn notification_tab(&self) -> SettingsTab {
        let rules = &self.data.notifications;
        let term = |key: &str| rules.terms.get(key).cloned().unwrap_or_default();
        let options: Vec<_> = DELIVERIES.iter().map(|(_, key)| term(key)).collect();
        let sections = rules.categories.iter().map(|(category, title)| {
            let kinds = rules
                .kinds
                .iter()
                .filter(|(kind, _)| kind.category() == *category);
            SettingsSection {
                title: title.clone(),
                choices: kinds
                    .map(|(kind, rule)| SettingsChoice {
                        key: kind_key(*kind),
                        label: rule.label.clone(),
                        options: options.clone(),
                        value: delivery_index(self.preferences.notifications.choice(*kind, rules)),
                        default: delivery_index(rule.default_delivery),
                    })
                    .collect(),
            }
        });
        SettingsTab {
            label: term("ui_notifications"),
            set_all: Some(term("ui_all_notification_types")),
            sections: sections.collect(),
        }
    }
}
