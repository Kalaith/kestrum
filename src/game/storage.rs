//! Catalogue readiness and retries retain the exact state being saved.

use super::*;
use kestrum::state::persistence::{PreparedSave, SaveLibrary, SAVE_NAMESPACE};
use macroquad_toolkit::persistence::{IndexedKeyStore, WriterStatus};

pub(super) struct PendingWrite {
    pub snapshot: Campaign,
    pub name: Option<String>,
    pub target: Option<u64>,
    pub prepared: Option<PreparedSave>,
    pub return_overlay: Overlay,
    pub load_after: bool,
}

impl Game {
    pub(super) fn retry_storage(&mut self) {
        if self.capture {
            return;
        }
        self.storage_checked = false;
        self.saves.ready = false;
        self.saves.status = self.data.game_text.text("storage_waiting").into();
        let result = if let Some(store) = &mut self.storage {
            store.retry_writer().map(|_| ())
        } else {
            IndexedKeyStore::new("kestrum", SAVE_NAMESPACE).map(|store| self.storage = Some(store))
        };
        if let Err(error) = result {
            self.storage_checked = true;
            self.saves.status = error;
        }
    }

    pub(super) fn poll_storage(&mut self) {
        if self.capture || self.storage_checked {
            return;
        }
        let Some(store) = &mut self.storage else {
            return;
        };
        let status = match store.poll_writer() {
            Ok(WriterStatus::Pending) => return,
            Ok(status) => status,
            Err(error) => {
                self.storage_checked = true;
                self.saves.status = error;
                return;
            }
        };
        self.storage_checked = true;
        match SaveLibrary::open(store, &self.data) {
            Ok(library) => {
                self.library = Some(library);
                self.saves.ready = status == WriterStatus::Ready;
                self.update_save_rows();
                if !self.saves.ready {
                    self.saves.status = self.data.game_text.text("storage_busy").into();
                }
            }
            Err(error) => self.saves.status = error,
        }
        if self.saves.ready && self.retry_save_when_ready {
            self.retry_save_when_ready = false;
            self.write_pending();
        }
    }

    pub(super) fn save_checkpoint(&mut self) {
        if self.capture || self.is_observer() {
            return;
        }
        let Some(snapshot) = self.state.campaign.clone() else {
            return;
        };
        let name = snapshot
            .strategic()
            .filter(|campaign| campaign.completed_rounds == 0)
            .map(|_| self.data.game_text.text("founding_save").to_owned());
        self.pending_save = Some(PendingWrite {
            snapshot,
            name,
            target: None,
            prepared: None,
            return_overlay: if self.kingdom_ended() {
                Overlay::CampaignEnd
            } else {
                self.state.overlay
            },
            load_after: false,
        });
        self.write_pending();
    }

    pub(super) fn write_pending(&mut self) {
        let result = (|| {
            let library = self
                .library
                .as_mut()
                .ok_or_else(|| self.saves.status.clone())?;
            let store = self
                .storage
                .as_mut()
                .ok_or_else(|| self.saves.status.clone())?;
            let pending = self.pending_save.as_mut().ok_or("No save is waiting")?;
            if pending.prepared.is_none() {
                pending.prepared = Some(if let Some(name) = &pending.name {
                    library.prepare_manual(
                        store,
                        &self.data,
                        &pending.snapshot,
                        name,
                        pending.target,
                    )?
                } else {
                    library.prepare_checkpoint(store, &self.data, &pending.snapshot)?
                });
            }
            library.write(
                store,
                &self.data,
                pending.prepared.as_ref().ok_or("Save preparation failed")?,
            )
        })();
        match result {
            Ok(receipt) => {
                let Some(pending) = self.pending_save.take() else {
                    return;
                };
                self.state.overlay = pending.return_overlay;
                self.saves.mode = ui::SaveMode::Browse;
                self.save_error.clear();
                self.error = None;
                self.notice = Some((self.data.game_text.text("save_success").into(), 3.0));
                self.update_save_rows();
                self.saves.selected = Some(receipt.id);
                self.saves.page = 0;
                if !receipt.warnings.is_empty() {
                    self.error = Some(receipt.warnings.join(" "));
                }
                if pending.load_after {
                    self.load_indexed(receipt.id);
                }
            }
            Err(error) => {
                self.save_error = error;
                self.error = None;
                self.state.overlay = Overlay::SaveRecovery;
            }
        }
    }

    pub(super) fn retry_save(&mut self) {
        if !self.saves.ready {
            self.retry_save_when_ready = true;
            self.retry_storage();
        } else {
            self.write_pending();
        }
    }

    pub(super) fn continue_unsaved(&mut self) {
        self.retry_save_when_ready = false;
        if let Some(pending) = self.pending_save.take() {
            self.state.overlay = pending.return_overlay;
        }
        self.saves.mode = ui::SaveMode::Browse;
        self.save_error.clear();
    }

    /// True when Escape has something of the game's own to close.
    pub(super) fn escape_has_target(&self) -> bool {
        self.state.overlay != Overlay::None
            || self.notifications.is_open
            || self.movement.stage != ui::MoveStage::Inactive
    }

    /// React to the shared Escape menu.
    pub fn handle_menu(&mut self, event: macroquad_toolkit::menu::MenuEvent) {
        use macroquad_toolkit::menu::MenuEvent;
        match event {
            MenuEvent::ExitToMenu => self.apply(UiAction::MainMenu),
            MenuEvent::Action("options") => {
                self.settings_detail_return = Some(self.state.overlay);
                self.apply(UiAction::Open(Overlay::Settings));
            }
            MenuEvent::Action("campaign_menu") => self.state.overlay = Overlay::Menu,
            MenuEvent::Action("save") => self.apply(UiAction::Save),
            MenuEvent::Action("load") => self.apply(UiAction::Load),
            MenuEvent::SettingsApplied(_) | MenuEvent::Action(_) => {}
        }
    }

    pub(super) fn go_back(&mut self) {
        if self.state.overlay == Overlay::Settings && self.notifications.global_settings_open {
            self.apply_notification_action(ui::NotificationAction::CloseGlobalSettings);
            return;
        }
        if self.state.overlay == Overlay::Settings && macroquad_toolkit::menu::return_to_settings()
        {
            self.state.overlay = self.settings_detail_return.take().unwrap_or(Overlay::None);
            return;
        }
        if self.state.overlay == Overlay::None && self.notifications.is_open {
            self.apply_notification_action(ui::NotificationAction::Close);
            return;
        }
        if self.state.overlay == Overlay::Setup && self.setup.editing_name {
            self.setup.editing_name = false;
            return;
        }
        if self.movement.stage != ui::MoveStage::Inactive
            && matches!(
                self.state.overlay,
                Overlay::None | Overlay::MoveGroup | Overlay::MoveReview
            )
        {
            if self.movement.stage == ui::MoveStage::Review {
                self.movement.stage = ui::MoveStage::Map;
                self.state.overlay = Overlay::None;
            } else {
                self.cancel_move();
            }
            return;
        }
        match self.state.overlay {
            Overlay::Help => {
                self.state.overlay = self.help_return_overlay;
                self.help_return_overlay = Overlay::None;
            }
            Overlay::Kingdom => self.kingdom_back(),
            Overlay::CampaignEnd => {}
            Overlay::Settlement => self.settlement_back(),
            Overlay::Siege => self.siege_back(),
            Overlay::Threat => self.threat_back(),
            Overlay::History => self.history_back(),
            Overlay::Battle if self.battle_return.is_some() => {
                self.state.overlay = self.battle_return.take().unwrap_or(Overlay::None);
            }
            Overlay::Armies if self.army.mode != ui::ArmyMode::Roster => {
                self.army.mode = ui::ArmyMode::Roster;
                self.army.status.clear();
            }
            Overlay::SaveRecovery => {}
            Overlay::Saves if self.saves.mode != ui::SaveMode::Browse => {
                self.saves.mode = ui::SaveMode::Browse
            }
            _ => self.state.back(),
        }
        if self.state.overlay == Overlay::None {
            self.notifications.restore_return_context();
        }
    }
}
