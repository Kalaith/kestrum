//! Application coordination, toolkit persistence, and routed atlas gestures.

mod actions;
mod audio;

use crate::ui::{self, UiAction};
mod battle;
mod battle_capture;
mod battlefield;
mod battlefield_capture;
mod campaign;
mod city_capture;
mod composition;
mod context_capture;
mod development_capture;
mod founder_capture;
mod history;
mod history_capture;
mod kingdom;
mod kingdom_capture;
mod land;
mod m02_capture;
mod m03_capture;
mod m03_expansion_capture;
mod map_capture;
mod midgame_capture;
mod military;
mod military_capture;
mod movement;
mod notification_capture;
mod notifications;
mod observer;
mod observer_capture;
mod observer_log;
mod overview_capture;
#[cfg(feature = "playback")]
mod playback;
mod pointing;
mod portrait_capture;
mod presentation;
pub use kestrum::portrait_rendering as portraits;
mod profiling;
mod projection;
mod resources;
mod saves;
mod settlement;
mod settlement_capture;
mod setup;
mod shared_settings;
mod siege;
mod siege_capture;
mod spatial_capture;
mod storage;
mod threat;
mod tutorial;
mod tutorial_capture;
mod world;
use kestrum::{
    data::GameData,
    engine::{self, Command},
    navigation::{MapNavigation, MapView},
    state::{Campaign, GameState, Overlay, Preferences, Screen, SAVE_SLOT},
};
use macroquad::prelude::*;
use macroquad_toolkit::{
    assets::AssetManager,
    input::gestures::{GestureTouch, TouchGesture},
    persistence::{json_key_exists, load_json_key, save_json_key, slot_exists},
    ui::{end_virtual_ui_frame, Pointer, ScreenFit, VirtualUi},
};

/// Scripted play keeps its own saves and settings, away from the player's.
pub(crate) const SAVE_FOLDER: &str = if cfg!(feature = "playback") {
    "kestrum_playback"
} else {
    "kestrum"
};

pub struct Game {
    data: GameData,
    state: GameState,
    preferences: Preferences,
    assets: AssetManager,
    ground: ui::GroundArt,
    political_ink: ui::PoliticalInk,
    scenery: ui::SceneryArt,
    /// Whose geography `ground` was last matched to; no campaign is the title.
    ground_campaign: Option<kestrum::state::CampaignId>,
    portraits: portraits::PortraitCache,
    audio: audio::Audio,
    notifications: ui::NotificationSession,
    notification_projection: Option<kestrum::state::notifications::NotificationProjection>,
    view: MapView,
    navigation: MapNavigation,
    gesture: TouchGesture,
    origin: Option<Vec2>,
    was_down: bool,
    map_gesture: bool,
    pointing: pointing::Pointing,
    viewport_scale: Option<f32>,
    save_exists: bool,
    legacy_save_exists: bool,
    import_save_exists: bool,
    storage: Option<macroquad_toolkit::persistence::IndexedKeyStore>,
    library: Option<kestrum::state::persistence::SaveLibrary>,
    storage_checked: bool,
    saves: ui::SaveView,
    setup: ui::SetupView,
    army: ui::ArmyView,
    army_refresh_pending: bool,
    movement: ui::MoveView,
    battle: ui::BattleView,
    battlefield: Option<kestrum::state::battle::simulation::BattleResolution>,
    battlefield_view: ui::BattlefieldView,
    history: ui::HistoryView,
    settlement: ui::SettlementView,
    siege: ui::SiegePanel,
    threat: ui::ThreatPanel,
    kingdom: ui::KingdomView,
    diplomacy_seen: std::collections::BTreeSet<(u32, kestrum::data::world::FactionId, bool)>,
    ending_saved: bool,
    projection: Option<engine::VisibleCampaign>,
    overview: Option<engine::MapOverview>,
    overview_ui: ui::OverviewView,
    map_mode: ui::MapMode,
    motion: ui::Motion,
    /// The player season and event that urgent cards have covered.
    critical_seen: Option<(Option<u32>, kestrum::state::notifications::NotificationId)>,
    projection_revision: Option<(kestrum::state::CampaignId, u64)>,
    history_return: Overlay,
    history_from_records: bool,
    battle_return: Option<Overlay>,
    help_page: usize,
    help_return_overlay: Overlay,
    pending_save: Option<storage::PendingWrite>,
    retry_save_when_ready: bool,
    save_error: String,
    npc_delay: f32,
    observer: kestrum::state::observer::ObserverPlayback,
    observer_log: observer_log::ObserverLog,
    observer_return: Option<observer::CampaignReturn>,
    capture: bool,
    notice: Option<(String, f32)>,
    error: Option<String>,
    pub running: bool,
}

impl Game {
    pub async fn new() -> Result<Self, String> {
        let data = GameData::load()?;
        let capture = macroquad_toolkit::capture::CaptureConfig::all_from_env("KESTRUM").is_some()
            || crate::profiling::benchmark_frames() > 0;
        let is_silent = capture || cfg!(feature = "playback");
        macroquad_toolkit::menu::install(
            SAVE_FOLDER,
            macroquad_toolkit::settings::SettingsFeatures {
                fullscreen: true,
                ui_audio: true,
                ambience: true,
                ..Default::default()
            },
        );
        if capture {
            set_fullscreen(false);
        }
        macroquad_toolkit::menu::set_pause_actions(&[
            macroquad_toolkit::menu::PauseAction {
                id: "campaign_menu",
                label: "Campaign Menu",
            },
            macroquad_toolkit::menu::PauseAction {
                id: "save",
                label: "Save Game",
            },
            macroquad_toolkit::menu::PauseAction {
                id: "load",
                label: "Load Game",
            },
        ]);
        let assets = resources::load(&data).await?;
        ui::style_shared_menus(&assets);
        let portraits = portraits::PortraitCache::load(&data.portraits, &assets).await?;
        for error in portraits.asset_errors() {
            warn!("Portrait asset unavailable: {error}");
        }
        let ground = ui::GroundArt::new(
            kestrum::landscape::LandscapeRules::load()?,
            kestrum::landscape::LandPlan::from_layout(&data.current_layout()?),
        );
        let setup = ui::SetupView {
            seed: data.production_layout.default_seed,
            factions: data.rules.default_factions,
            ..ui::SetupView::default()
        };
        let view = MapView::configured(
            &data.presentation.map.camera,
            kestrum::navigation::MapScope::World,
        );
        let navigation = MapNavigation::configured(&data.presentation.map.camera);
        let mut game = Self {
            save_exists: false,
            legacy_save_exists: !capture && slot_exists(SAVE_FOLDER, SAVE_SLOT),
            import_save_exists: !capture && slot_exists(SAVE_FOLDER, campaign::STRATEGIC_SLOT),
            storage: None,
            library: None,
            storage_checked: false,
            saves: ui::SaveView::default(),
            setup,
            army: ui::ArmyView::default(),
            army_refresh_pending: true,
            movement: ui::MoveView::default(),
            battle: ui::BattleView::default(),
            battlefield: None,
            battlefield_view: ui::BattlefieldView::default(),
            history: ui::HistoryView::default(),
            settlement: ui::SettlementView::default(),
            siege: ui::SiegePanel::default(),
            threat: ui::ThreatPanel::default(),
            kingdom: ui::KingdomView::default(),
            diplomacy_seen: Default::default(),
            ending_saved: false,
            projection: None,
            overview: None,
            overview_ui: ui::OverviewView::default(),
            map_mode: Default::default(),
            motion: Default::default(),
            critical_seen: None,
            projection_revision: None,
            history_return: Overlay::None,
            history_from_records: false,
            battle_return: None,
            help_page: 0,
            help_return_overlay: Overlay::None,
            pending_save: None,
            retry_save_when_ready: false,
            save_error: String::new(),
            npc_delay: 0.0,
            observer: Default::default(),
            observer_log: Default::default(),
            observer_return: None,
            data,
            assets,
            ground,
            political_ink: ui::PoliticalInk::default(),
            scenery: ui::SceneryArt::default(),
            ground_campaign: None,
            portraits,
            audio: audio::Audio::load(is_silent).await,
            notifications: ui::NotificationSession::default(),
            notification_projection: None,
            state: GameState::default(),
            preferences: Preferences::default(),
            view,
            navigation,
            gesture: TouchGesture::new(),
            origin: None,
            was_down: false,
            map_gesture: false,
            pointing: Default::default(),
            viewport_scale: None,
            capture,
            notice: None,
            error: None,
            running: true,
        };
        if !capture && json_key_exists(SAVE_FOLDER, "preferences") {
            match load_json_key(SAVE_FOLDER, "preferences") {
                Ok(preferences) => game.preferences = preferences,
                Err(error) => game.error = Some(error),
            }
        }
        game.publish_settings();
        if !capture {
            game.retry_storage();
        }
        Ok(game)
    }

    pub fn begin_capture_scene(&mut self, scene: &str) {
        self.reset_capture_scene();
        if self.capture_notifications(scene) {
            return;
        }
        if self.capture_portrait_review(scene) {
            return;
        }
        if self.capture_observer(scene) {
            return;
        }
        if self.capture_spatial(scene) {
            return;
        }
        if self.capture_context_scene(scene) {
            return;
        }
        if self.capture_m02_map(scene) {
            return;
        }
        if self.capture_m03_expansion(scene) {
            return;
        }
        if self.capture_m03(scene) {
            return;
        }
        if self.capture_overview(scene) {
            return;
        }
        if self.capture_midgame(scene) {
            return;
        }
        if self.capture_battlefield(scene) {
            return;
        }
        if self.capture_founder(scene) {
            return;
        }
        if self.capture_map_fog(scene) {
            return;
        }
        if self.capture_map_movement(scene) {
            return;
        }
        if self.capture_world_orders(scene) {
            return;
        }
        if self.capture_tutorial(scene) {
            return;
        }
        if self.capture_city(scene) {
            return;
        }
        if self.capture_kingdom_scene(scene) {
            return;
        }
        if self.capture_development_scene(scene) {
            return;
        }
        if self.capture_siege_scene(scene) {
            return;
        }
        if self.capture_settlement_scene(scene) {
            return;
        }
        if self.capture_household_review(scene) {
            return;
        }
        match scene.trim_end_matches("_minimum") {
            "title" => {}
            "production_setup" => self.state.overlay = Overlay::Setup,
            "production_setup_name" => {
                self.state.overlay = Overlay::Setup;
                self.setup.editing_name = true;
            }
            "production_world" | "atlas_coast" | "atlas_river" => {
                self.setup.factions = 8;
                self.setup.seed = self.data.production_layout.default_seed;
                self.start_game();
                if scene.starts_with("atlas_") {
                    let center = if scene.starts_with("atlas_coast") {
                        vec2(320.0, 435.0)
                    } else {
                        vec2(600.0, 300.0)
                    };
                    self.view.camera = macroquad_toolkit::camera::CameraTransform::new(center, 2.0)
                        .expect("valid atlas capture camera");
                }
            }
            "gameplay" => self.capture_campaign(),
            "npc_paused" | "npc_menu" | "npc_long_name" => {
                self.capture_campaign();
                self.apply_campaign_command(Command::EndTurn);
                self.apply_campaign_command(Command::SetNpcPaused(true));
                if scene.starts_with("npc_menu") {
                    self.state.overlay = Overlay::Menu;
                }
                if scene.starts_with("npc_long_name") {
                    if let Some(Campaign::Strategic(campaign)) = &mut self.state.campaign {
                        let active = campaign.active_faction();
                        if let Some(faction) = campaign.factions.get_mut(&active) {
                            faction.name = "The Kingdom of Silver Hawthorns".into();
                        }
                    }
                }
            }
            "legacy" => {
                self.state.campaign = Some(Campaign::Shell(Default::default()));
                self.state.screen = Screen::Campaign;
            }
            "zoomed" => {
                self.capture_campaign();
                self.view.zoom(vec2(720.0, 330.0), 2.0);
            }
            "headquarters" | "world_selected" | "region" | "region_selected" | "region_partial"
            | "region_contested" | "region_long_name" => self.capture_world(scene),
            "army" | "army_full" | "army_empty" | "army_long_name" | "army_dense"
            | "army_economy" | "army_deficit" | "recruit" | "recruit_blocked" | "recruit_full"
            | "disband" | "disband_last" => self.capture_army(scene),
            "career" | "career_training" | "specialization" | "lifecycle" | "lifecycle_wounded"
            | "mentorship" | "mentorship_paused" | "households" | "succession" => {
                self.capture_progression(scene)
            }
            "menu" => {
                self.capture_campaign();
                self.state.overlay = Overlay::Menu;
            }
            "settings" => macroquad_toolkit::menu::open_settings(),
            "settings_notifications" => macroquad_toolkit::menu::open_settings_tab(1),
            "help" => self.state.overlay = Overlay::Help,
            "help_army" => {
                self.state.overlay = Overlay::Help;
                self.help_page = 2;
            }
            "help_movement" => {
                self.state.overlay = Overlay::Help;
                self.help_page = 4;
            }
            "help_transfer" => {
                self.state.overlay = Overlay::Help;
                self.help_page = 5;
            }
            "help_battle" => {
                self.state.overlay = Overlay::Help;
                self.help_page = 6;
            }
            "help_service" => {
                self.state.overlay = Overlay::Help;
                self.help_page = 7;
            }
            "help_lifecycle" => {
                self.capture_campaign();
                self.state.overlay = Overlay::Help;
                self.help_page = 12;
            }
            "help_mentorship" => {
                self.capture_campaign();
                self.state.overlay = Overlay::Help;
                self.help_page = 13;
            }
            "history_life" | "history_records" | "history_person" | "history_known"
            | "history_events" | "history_filters" | "history_search" | "history_empty"
            | "history_pruned" | "history_dense" | "history_presence" | "history_seasoned"
            | "history_veteran" => self.capture_history(scene),
            "history_item" | "history_item_deed" | "history_items" => self.capture_history(scene),
            "battle_empty" | "battle_outcome" | "battle_forces" | "battle_factors"
            | "battle_people" | "battle_dense" | "battle_defeat" | "battle_destroyed"
            | "battle_victory" | "battle_wounded" | "battle_succession" => {
                self.capture_battle(scene)
            }
            "move_group" | "move_group_dense" | "move_map" | "move_preview" | "move_review"
            | "move_blocked" | "move_exhausted" | "transfer" | "transfer_slots"
            | "transfer_person" | "army_recovery" | "army_cutoff" | "army_recovered"
            | "army_paused" | "army_people" => self.capture_logistics(scene),
            "confirm_new" => self.state.overlay = Overlay::ConfirmNew,
            "save_list" | "save_name" | "save_symbols" | "save_busy" | "save_invalid"
            | "save_delete" | "save_recovery" => self.capture_saves(scene),
            "save_error" => {
                self.capture_campaign();
                self.state.overlay = Overlay::Menu;
                self.error = Some(format!(
                    "{}: storage is unavailable",
                    self.data.game_text.text("save_failed")
                ));
            }
            _ => panic!("Unknown Kestrum capture scene: {scene}"),
        }
    }

    fn reset_capture_scene(&mut self) {
        macroquad_toolkit::menu::close();
        self.portraits.request_reset();
        self.reset_notifications();
        self.capture = true;
        self.state = GameState::default();
        self.observer = Default::default();
        self.observer_log.reset();
        self.observer_return = None;
        self.preferences = Preferences::default();
        self.publish_settings();
        self.navigation.reset(&mut self.view);
        self.notice = None;
        self.error = None;
        self.save_exists = false;
        self.legacy_save_exists = false;
        self.import_save_exists = false;
        self.saves = ui::SaveView::default();
        self.settlement = ui::SettlementView::default();
        self.siege = ui::SiegePanel::default();
        self.threat = ui::ThreatPanel::default();
        self.kingdom = ui::KingdomView::default();
        self.diplomacy_seen.clear();
        self.ending_saved = false;
        self.movement = ui::MoveView::default();
        self.battle = ui::BattleView::default();
        self.battlefield = None;
        self.battlefield_view = ui::BattlefieldView::default();
        self.reset_history();
        self.invalidate_projection();
        self.overview_ui = ui::OverviewView::default();
        self.map_mode = Default::default();
        self.army = ui::ArmyView::default();
        self.help_page = 0;
        self.help_return_overlay = Overlay::None;
        self.save_error.clear();
    }

    pub fn is_analytics_playing(&self) -> bool {
        self.state.screen == Screen::Campaign
            && self.viewport_scale.is_some()
            && !self.kingdom_ended()
            && self
                .state
                .campaign
                .as_ref()
                .and_then(Campaign::strategic)
                .is_some_and(|campaign| {
                    !campaign.is_observer()
                        && !matches!(
                            campaign.phase,
                            kestrum::state::CampaignPhase::NpcTurn { paused: true, .. }
                        )
                })
            && !matches!(
                self.state.overlay,
                Overlay::Menu
                    | Overlay::Help
                    | Overlay::Credits
                    | Overlay::ConfirmNew
                    | Overlay::Setup
                    | Overlay::Saves
                    | Overlay::SaveRecovery
                    | Overlay::CampaignEnd
                    | Overlay::ObserverSetup
            )
    }

    pub fn analytics_season(&self) -> Option<(kestrum::state::CampaignId, u32)> {
        if self.state.screen != Screen::Campaign
            || matches!(self.state.overlay, Overlay::Saves | Overlay::SaveRecovery)
        {
            return None;
        }
        let campaign = self.state.campaign.as_ref()?.strategic()?;
        (!campaign.is_observer()).then_some((campaign.campaign_id, campaign.completed_rounds))
    }

    pub fn frame(&mut self, dt: f32) {
        self.portraits.begin_frame();
        for error in self.portraits.take_runtime_errors() {
            warn!("Portrait composition unavailable: {error}");
        }
        self.poll_storage();
        macroquad_toolkit::menu::set_in_game(self.state.screen == Screen::Campaign);
        let viewport = ScreenFit::FULL_HD.viewport();
        let bounds = Rect::new(0.0, 0.0, viewport.logical_width, viewport.logical_height);
        clear_background(ui::INK);
        viewport.begin();
        if !ui::viewport_is_usable(bounds) {
            self.viewport_scale = None;
            self.origin = None;
            self.map_gesture = false;
            ui::draw_resize_prompt(bounds.size());
            end_virtual_ui_frame();
            return;
        }
        let pointer = Pointer::read(|position| viewport.screen_to_ui(position));
        self.update_viewport(bounds, viewport.scale, pointer.down);
        self.progress_observer(dt);
        self.sync_pending_battle();
        self.progress_npcs(dt);
        self.advance_battlefield(dt);
        if self.state.overlay == Overlay::Saves {
            if let Some(error) = self.error.take() {
                self.saves.status = error;
            }
        }
        if let Some((_, time)) = &mut self.notice {
            *time -= dt;
            if *time <= 0.0 {
                self.notice = None;
            }
        }
        let pointer = self.input(&viewport, pointer, dt);
        let shortcut = self.point(pointer, dt);
        self.refresh_notifications(pointer);
        let changed = self.refresh_projection();
        if changed {
            self.refresh_movement();
        }
        if changed || self.army_refresh_pending {
            self.refresh_army();
            self.refresh_settlement();
            self.refresh_siege();
            self.refresh_threat();
            self.refresh_kingdom();
            self.army_refresh_pending = false;
        }
        self.clamp_pages();
        self.kingdom_events();
        self.progress_motion(dt);
        self.progress_audio(dt);
        self.progress_land(&viewport, pointer);
        let action = self.draw_frame(&viewport, pointer);
        end_virtual_ui_frame();
        if let Some(action) = action.or(shortcut) {
            self.apply_aloud(action);
            self.note_click(action, pointer.position);
        }
        if !pointer.down {
            self.origin = None;
        }
        self.was_down = pointer.down;
    }

    fn update_viewport(&mut self, bounds: Rect, scale: f32, pointer_down: bool) {
        if self.view.bounds() == bounds && self.viewport_scale == Some(scale) {
            return;
        }
        self.navigation.resize(
            &mut self.view,
            bounds,
            self.projection.as_ref().map(|campaign| &campaign.world),
        );
        self.viewport_scale = Some(scale);
        // A contact that began under the old layout must finish before it can
        // pick or move anything in the new one.
        self.origin = None;
        self.map_gesture = false;
        self.gesture = TouchGesture::new();
        self.was_down = pointer_down;
    }

    fn clamp_pages(&mut self) {
        if let Some(view) = self.projection.as_ref() {
            self.battle.clamp(&view.battles);
            self.army.people_page = self.army.people_page.min(
                self.army
                    .local_people(view)
                    .len()
                    .div_ceil(ui::PEOPLE_PAGE_SIZE)
                    .saturating_sub(1),
            );
            self.army.transfer.page = self.army.transfer.page.min(
                self.army
                    .armies_at_site(view)
                    .len()
                    .div_ceil(ui::TRANSFER_PAGE_SIZE)
                    .saturating_sub(1),
            );
        }
        self.movement.page = self.movement.page.min(
            self.movement
                .remaining
                .len()
                .div_ceil(ui::MOVE_GROUP_PAGE_SIZE)
                .saturating_sub(1),
        );
        self.movement.route_page =
            self.movement
                .route_page
                .min(self.movement.preview.as_ref().map_or(0, |preview| {
                    preview
                        .steps
                        .len()
                        .div_ceil(ui::ROUTE_PAGE_SIZE)
                        .saturating_sub(1)
                }));
    }

    fn read_text_entry(&mut self) {
        let naming = self.state.overlay == Overlay::Saves
            && matches!(self.saves.mode, ui::SaveMode::Name { .. });
        let searching =
            self.state.overlay == Overlay::History && self.history.mode == ui::HistoryMode::Search;
        let renaming = self.state.overlay == Overlay::Settlement
            && self.settlement.mode == ui::SettlementMode::Rename;
        let setup_name = self.state.overlay == Overlay::Setup && self.setup.editing_name;
        for edit in macroquad_toolkit::ui::text_entry::read_text_edits(
            naming || searching || renaming || setup_name,
        ) {
            let action = macroquad_toolkit::ui::text_entry::TextEntryAction::Edit(edit);
            if renaming {
                self.edit_place_name(action);
            } else if searching {
                self.edit_history_search(action);
            } else if setup_name {
                self.edit_setup_name(action);
            } else {
                self.edit_save_name(action);
            }
        }
    }

    fn input(&mut self, viewport: &VirtualUi, mut pointer: Pointer, dt: f32) -> Pointer {
        if self.capture {
            return pointer.suppressed();
        }
        // Escape backs out of whatever is open; with nothing left to close
        // it reaches the shared menu.
        if self.escape_has_target() && macroquad_toolkit::menu::take_escape() {
            self.go_back();
        }
        self.read_text_entry();
        // A quick click can press and release between frames. Macroquad still
        // records the press edge even though `down` is already false.
        let started = is_mouse_button_pressed(MouseButton::Left)
            || touches()
                .iter()
                .any(|touch| touch.phase == TouchPhase::Started);
        if !self.was_down && (pointer.down || started) {
            self.origin = Some(pointer.position);
            self.map_gesture = self.state.screen == Screen::Campaign
                && self.state.overlay == Overlay::None
                && !self.map_controls_block(pointer.position);
        }
        let touches = self.gesture_touches(viewport, pointer);
        let frame = self.gesture.update_with(&touches);
        let playing = self.state.screen == Screen::Campaign && self.state.overlay == Overlay::None;
        if playing {
            if self.map_gesture {
                self.view.gesture(&frame);
            }
            if !self.map_controls_block(pointer.position) && mouse_wheel().1 != 0.0 {
                self.view
                    .zoom(pointer.position, 1.12_f32.powf(mouse_wheel().1));
            }
            let mut delta = Vec2::ZERO;
            for (key, direction) in [
                (KeyCode::Left, vec2(1.0, 0.0)),
                (KeyCode::Right, vec2(-1.0, 0.0)),
                (KeyCode::Up, vec2(0.0, 1.0)),
                (KeyCode::Down, vec2(0.0, -1.0)),
            ] {
                if is_key_down(key) {
                    delta += direction * dt * 420.0;
                }
            }
            self.view.pan(delta);
        }
        if frame.claimed {
            pointer.released = false;
        }
        pointer
    }

    fn gesture_touches(&self, viewport: &VirtualUi, pointer: Pointer) -> Vec<GestureTouch> {
        let contacts = touches();
        if !contacts.is_empty() {
            let dpi = screen_dpi_scale();
            return contacts
                .into_iter()
                .map(|touch| {
                    GestureTouch::new(
                        touch.id,
                        viewport.screen_to_ui(if dpi > 0.0 {
                            touch.position / dpi
                        } else {
                            touch.position
                        }),
                        touch.phase,
                    )
                })
                .collect();
        }
        let phase = if pointer.down {
            if self.was_down {
                TouchPhase::Moved
            } else {
                TouchPhase::Started
            }
        } else if pointer.released {
            TouchPhase::Ended
        } else {
            return Vec::new();
        };
        vec![GestureTouch::new(0, pointer.position, phase)]
    }

    fn save_preferences(&mut self) {
        self.publish_settings();
        if self.capture {
            return;
        }
        if let Err(error) = save_json_key(SAVE_FOLDER, "preferences", &self.preferences) {
            self.error = Some(format!(
                "{}: {error}",
                self.data.game_text.text("settings_failed")
            ));
        }
    }
}
