//! Kestrum's map-first view layer; rendering returns explicit player intents.

mod army;
mod atlas;
mod battle;
mod battlefield;
mod campaign_end;
mod components;
mod dock;
mod ground;
mod history;
mod hud;
mod kingdom;
mod menus;
mod motion;
mod movement;
mod notifications;
mod observer;
mod overview;
mod palette;
pub(crate) mod portraits;
mod saves;
mod scenery;
mod selection;
mod settlement;
mod setup;
mod siege;
mod threat;
mod tutorial;
mod typography;
mod world;

use kestrum::{
    data::{
        economy::{Economy, TroopKind},
        progression::FormationSpecialization,
        progression::TrainingDiscipline,
        world::{PersonClass, SiteId},
        GameTextData, PresentationData,
    },
    navigation::{MapNavigation, MapSelection, MapView},
    state::{
        military::{ArmyId, FormationId},
        people::PersonId,
        GameState, Overlay, Preferences, Screen,
    },
};
use macroquad::prelude::*;
use macroquad_toolkit::{assets::AssetManager, ui::Pointer};

pub use army::{
    ArmyMode, ArmyView, TransferSubject, TransferView, PEOPLE_PAGE_SIZE, TRANSFER_PAGE_SIZE,
};
pub use battle::{BattleTab, BattleView};
pub use battlefield::{BattlefieldAction, BattlefieldView, TacticEdit};
pub use components::{style_shared_menus, INK};
pub use dock::panel_bounds as movement_panel_bounds;
pub use ground::{region_window, GroundArt};
pub use history::{HistoryMode, HistoryView, RecordCategory, HISTORY_ROWS_PER_SCREEN};
pub use hud::map_controls_contain;
pub use kingdom::{KingdomIntent, KingdomView, KINGDOM_PAGE_SIZE};
pub use menus::{HELP_PAGE_COUNT, MAP_KEY_PAGE};
pub use motion::{Motion, Shown};
pub use movement::draw_map_overlay as draw_move_map_overlay;
pub use movement::{MoveStage, MoveView, MOVE_GROUP_PAGE_SIZE, ROUTE_PAGE_SIZE};
pub use notifications::{
    draw_notification_overlay, is_open_for_map, notification_controls_contain,
    notification_reserved_rects, rail_bounds, NotificationAction, NotificationSession,
    NotificationTab,
};
pub use observer::controls_contain as observer_controls_contain;
pub use observer::ObserverEventLog;
pub use overview::attention_bounds;
pub use overview::OverviewView;
pub use saves::{SaveMode, SaveRow, SaveView};
pub use scenery::SceneryArt;
pub(crate) use selection::map_context_page_size;
pub use selection::{bounds as selection_bounds, is_choosing};
pub use settlement::{
    BuildChoice, BuilderChoice, FocusChoice, LocalAction, LocalDestination, SettlementMode,
    SettlementView, SETTLEMENT_PAGE_SIZE,
};
pub use setup::SetupView;
pub use siege::{SiegeExit, SiegeMode, SiegePanel, SIEGE_PAGE_SIZE};
pub use threat::{ThreatPanel, ThreatStage, THREAT_PAGE_SIZE};
pub use tutorial::{bounds as tutorial_bounds, draw as draw_tutorial};
pub use typography::prepare_dynamic_text;
pub use world::{
    banner_visible, legend_bounds, listed_kingdoms, map_subjects, MapMode, MapReading, PoliticalInk,
};
pub use world::{
    map_control_contains as map_status_control_contains, map_receipt_group, map_status_layout,
    MapStatusInput,
};

#[derive(Debug, Clone, Copy)]
pub enum UiAction {
    Notification(NotificationAction),
    ToggleAttention,
    AttentionPage(i32),
    FocusAttention(kestrum::engine::AttentionTarget),
    DismissTutorial,
    ReopenTutorial,
    TutorialHeadquarters,
    OpenKingdom(Option<kestrum::data::world::FactionId>),
    SelectKingdom(kestrum::data::world::FactionId),
    KingdomPage(i32),
    ReviewDiplomacy(KingdomIntent),
    ConfirmDiplomacy,
    KingdomBack,
    OpenThreat(kestrum::state::threat::ThreatId),
    ArmyThreats(ArmyId),
    ToggleThreatArmy(ArmyId),
    ThreatPage(i32),
    ReviewThreat,
    ConfirmThreat,
    ThreatBack,
    OpenSiege(SiteId),
    SiegeMode(SiegeMode),
    ToggleSiegeArmy(ArmyId),
    SiegePage(i32),
    ChooseSiegeAction(kestrum::state::siege::SiegeAction),
    SiegeDestination(SiteId),
    ConfirmSiege,
    SiegeBack,
    OpenSettlement(SiteId),
    ReviewCityDevelopment(SiteId),
    ContextSettlement(SiteId, SettlementMode),
    SelectLocalAction(LocalAction),
    SelectResettleDestination(SiteId),
    EditPlaceName(macroquad_toolkit::ui::text_entry::TextEntryAction),
    ConfirmLocalAction,
    SettlementTab(SettlementMode),
    SettlementPage(i32),
    SelectConstruction(
        kestrum::state::construction::ConstructionTarget,
        kestrum::state::construction::ConstructionKind,
    ),
    ChooseBuilder,
    SelectBuilder(ArmyId),
    ConfirmConstruction,
    OpenConstructionOrder(kestrum::state::construction::OrderId),
    AskCancelConstruction,
    ConfirmCancelConstruction,
    SelectFocus(kestrum::state::construction::Focus),
    ConfirmFocus,
    SettlementBack,
    OpenRecords,
    SetRecordCategory(RecordCategory),
    RecordsPage(i32),
    OpenHistory(kestrum::state::history::HistorySubject),
    TransferLegacyItem(kestrum::state::legacy::LegacyItemId, PersonId),
    OpenRelatedHistoryEvent(kestrum::state::history::HistoryId),
    SetHistoryMode(HistoryMode),
    HistoryPage(i32),
    HistoryOverviewPage(i32),
    SetHistoryKind(Option<kestrum::state::history::HistoryKindFilter>),
    ShiftHistoryFrom(i32),
    ShiftHistoryTo(i32),
    ResetHistoryFilters,
    ApplyHistoryFilters,
    HistoryBack,
    OpenRecordedBattle(kestrum::state::battle::BattleId),
    EditHistorySearch(macroquad_toolkit::ui::text_entry::TextEntryAction),
    ApplyHistorySearch,
    OpenBattleReports,
    BattleReport(i32),
    BattlePage(i32),
    SetBattleTab(BattleTab),
    Battlefield(BattlefieldAction),
    ArmyOrders,
    ArmyPeople,
    ArmyPeoplePage(i32),
    ArmyHouseholds,
    ArmyLegacy,
    HouseholdPage(i32),
    SelectHouseholdPerson(PersonId, u8),
    SelectLegacyCategory(kestrum::state::relationships::LegacyCategory),
    SelectLegacyLink(kestrum::state::relationships::SuccessorLink),
    MentorshipPage(i32),
    OpenPersonProgression(PersonId),
    OpenMentorship(PersonId),
    StartMentorship(PersonId, PersonId, TrainingDiscipline),
    ReviewHousehold(kestrum::engine::HouseholdAction),
    ConfirmHousehold,
    CancelHouseholdReview,
    EndMentorship(PersonId),
    RecoverPersonAtSite(PersonId, SiteId),
    RetirePerson(PersonId, SiteId),
    AppointGovernor(PersonId, SiteId),
    OpenFormationProgression(FormationId),
    TrainPerson(PersonId, PersonClass, SiteId),
    PracticeRiding(PersonId, SiteId),
    CancelPersonCourse(PersonId),
    SpecializeFormation(FormationId, FormationSpecialization, SiteId),
    CancelFormationCourse(FormationId),
    SetCommander(ArmyId, Option<PersonId>),
    BeginMove(ArmyId),
    /// Arms or disarms choosing a destination with a plain click.
    ToggleMarch,
    EditMoveGroup,
    ToggleMoveArmy(ArmyId),
    MoveGroupPage(i32),
    ChooseMoveDestination,
    ReviewMove,
    MoveRoutePage(i32),
    ConfirmMove,
    CancelMovementPlan(ArmyId),
    CancelMove,
    BeginTransferFormation(FormationId),
    BeginTransferPerson(PersonId),
    SelectTransferArmy(ArmyId),
    ClearTransferArmy,
    SelectTransferSlot(u8),
    SelectTransferFormation(FormationId),
    TransferPage(i32),
    ConfirmTransfer,
    SplitArmy(FormationId),
    OpenArmies(SiteId),
    ContextRecruit(SiteId),
    ContextRecruitArmy(ArmyId),
    ContextRecruitPage(i32),
    ArmyPage(i32),
    SelectFormation(FormationId),
    BeginRecruit(Option<ArmyId>),
    SelectRecruit(TroopKind),
    ConfirmRecruit,
    AskDisband(FormationId),
    ConfirmDisband(FormationId),
    CancelArmyAction,
    HelpPage(i32),
    /// A place was chosen: the selected army marches there, else it is selected.
    SelectMap(MapSelection),
    /// Looks at a place and lets go of any selected army.
    InspectMap(MapSelection),
    EnterRegion(kestrum::data::world::MarkerId),
    WorldMap,
    CloseSelection,
    NewGame,
    OpenObserverSetup,
    StartObserver,
    ToggleObserverPaused,
    StepObserver,
    SetObserverSpeed(u8),
    OpenObserverKingdoms,
    ObserverLogPage(i32),
    FocusObserverFaction(kestrum::data::world::FactionId),
    ConfirmNew,
    OpenSetupName,
    EditSetupName(macroquad_toolkit::ui::text_entry::TextEntryAction),
    SetupNameDone,
    SelectSetupEmblem(kestrum::data::rules::Emblem),
    ChangeSetupFactionCount(i32),
    RandomizeSetupSeed,
    StartProductionCampaign,
    Continue,
    Open(Overlay),
    Back,
    MainMenu,
    Save,
    Load,
    EndTurn,
    PauseNpcs(bool),
    StepNpc,
    LoadLegacy,
    ImportCampaign,
    SelectSave(u64),
    SavePage(i32),
    NameSave(Option<u64>),
    LoadSelectedSave,
    OverwriteSave,
    AskDeleteSave,
    ConfirmDeleteSave(u64),
    CommitNamedSave,
    CancelSaveEdit,
    RetryStorage,
    RetrySave,
    ContinueUnsaved,
    EditSaveName(macroquad_toolkit::ui::text_entry::TextEntryAction),
    Zoom(f32),
    Overview,
    MapKey,
    SetMapMode(MapMode),
    FocusMapGroup([f32; 2], f32),
    Recenter,
    DismissFeedback,
    OpenSettings,
    Quit,
}

impl UiAction {
    pub fn is_kingdom(self) -> bool {
        matches!(
            self,
            Self::OpenKingdom(_)
                | Self::SelectKingdom(_)
                | Self::KingdomPage(_)
                | Self::ReviewDiplomacy(_)
                | Self::ConfirmDiplomacy
                | Self::KingdomBack
        )
    }
    pub fn is_threat(self) -> bool {
        matches!(
            self,
            Self::OpenThreat(_)
                | Self::ArmyThreats(_)
                | Self::ToggleThreatArmy(_)
                | Self::ThreatPage(_)
                | Self::ReviewThreat
                | Self::ConfirmThreat
                | Self::ThreatBack
        )
    }
    pub fn is_siege(self) -> bool {
        matches!(
            self,
            Self::OpenSiege(_)
                | Self::SiegeMode(_)
                | Self::ToggleSiegeArmy(_)
                | Self::SiegePage(_)
                | Self::ChooseSiegeAction(_)
                | Self::SiegeDestination(_)
                | Self::ConfirmSiege
                | Self::SiegeBack
        )
    }

    pub fn is_settlement(self) -> bool {
        matches!(
            self,
            Self::OpenSettlement(_)
                | Self::ReviewCityDevelopment(_)
                | Self::ContextSettlement(_, _)
                | Self::SelectLocalAction(_)
                | Self::SelectResettleDestination(_)
                | Self::EditPlaceName(_)
                | Self::ConfirmLocalAction
                | Self::SettlementTab(_)
                | Self::SettlementPage(_)
                | Self::SelectConstruction(_, _)
                | Self::ChooseBuilder
                | Self::SelectBuilder(_)
                | Self::ConfirmConstruction
                | Self::OpenConstructionOrder(_)
                | Self::AskCancelConstruction
                | Self::ConfirmCancelConstruction
                | Self::SelectFocus(_)
                | Self::ConfirmFocus
                | Self::SettlementBack
        )
    }

    pub fn is_history(self) -> bool {
        matches!(
            self,
            Self::OpenRecords
                | Self::SetRecordCategory(_)
                | Self::RecordsPage(_)
                | Self::OpenHistory(_)
                | Self::TransferLegacyItem(_, _)
                | Self::OpenRelatedHistoryEvent(_)
                | Self::SetHistoryMode(_)
                | Self::HistoryPage(_)
                | Self::HistoryOverviewPage(_)
                | Self::SetHistoryKind(_)
                | Self::ShiftHistoryFrom(_)
                | Self::ShiftHistoryTo(_)
                | Self::ResetHistoryFilters
                | Self::ApplyHistoryFilters
                | Self::HistoryBack
                | Self::OpenRecordedBattle(_)
                | Self::EditHistorySearch(_)
                | Self::ApplyHistorySearch
        )
    }
}

#[derive(Clone, Copy)]
pub struct Context<'a> {
    pub ground: &'a GroundArt,
    pub political_ink: &'a PoliticalInk,
    pub reading: MapReading,
    pub motion: Motion,
    pub scenery: &'a SceneryArt,
    pub viewport: &'a macroquad_toolkit::ui::VirtualUi,
    pub portraits: &'a crate::game::portraits::PortraitCache,
    pub notifications: &'a NotificationSession,
    pub notification_projection: Option<&'a kestrum::state::notifications::NotificationProjection>,
    pub notification_rules: &'a kestrum::data::notifications::NotificationRules,
    pub overview: Option<&'a kestrum::engine::MapOverview>,
    pub overview_ui: &'a OverviewView,
    pub kingdom: &'a KingdomView,
    pub threat: &'a ThreatPanel,
    pub siege: &'a SiegePanel,
    pub settlement: &'a SettlementView,
    pub data: &'a PresentationData,
    pub game_text: &'a GameTextData,
    pub battle_tactics: &'a kestrum::data::battle_tactics::BattleTacticsRules,
    pub economy: &'a Economy,
    pub rules: &'a kestrum::data::rules::CampaignRules,
    pub lifecycle: &'a kestrum::data::lifecycle::LifecycleRules,
    pub household_rules: &'a kestrum::data::households::HouseholdRules,
    pub progression: &'a kestrum::data::progression::ProgressionRules,
    pub history: &'a HistoryView,
    pub army: &'a ArmyView,
    pub movement: &'a MoveView,
    pub battle: &'a BattleView,
    pub battlefield: &'a BattlefieldView,
    pub pending_battle: bool,
    pub battle_resolution: Option<&'a kestrum::state::battle::simulation::BattleResolution>,
    pub help_page: usize,
    pub state: &'a GameState,
    pub preferences: &'a Preferences,
    pub view: &'a MapView,
    pub navigation: &'a MapNavigation,
    pub assets: &'a AssetManager,
    pub pointer: Pointer,
    pub origin: Option<Vec2>,
    pub save_exists: bool,
    pub legacy_save_exists: bool,
    pub import_save_exists: bool,
    pub saves: &'a SaveView,
    pub save_error: &'a str,
    pub setup: &'a SetupView,
    pub campaign_view: Option<&'a kestrum::engine::VisibleCampaign>,
    pub observer: &'a kestrum::state::observer::ObserverPlayback,
    pub observer_log: &'a ObserverEventLog,
}

impl Context<'_> {
    pub fn font(&self) -> Option<&Font> {
        self.assets.get_font("cinzel")
    }
    pub fn body_font(&self) -> Option<&Font> {
        self.assets.get_font("body")
    }
    pub fn text(&self, key: &str) -> String {
        self.game_text.text(key).to_owned()
    }
}

pub fn draw(ctx: &Context<'_>) -> Option<UiAction> {
    if ctx.state.overlay == Overlay::Battlefield {
        return centered_sheet(ctx, battlefield::draw);
    }
    atlas::draw_landscape(ctx);
    let status_action = world::map_status_action(ctx);
    let action = if ctx.state.screen == Screen::Title {
        menus::title(ctx)
    } else if ctx
        .campaign_view
        .is_some_and(|campaign| campaign.observer_mode)
    {
        observer::draw_hud(ctx)
    } else {
        campaign_hud(ctx)
    };
    if ctx.state.overlay == Overlay::None {
        return draw_notification_overlay(ctx).or(status_action).or(action);
    }
    centered_sheet(ctx, draw_sheet)
}

fn campaign_hud(ctx: &Context<'_>) -> Option<UiAction> {
    let selection = motion::rise(ctx, || {
        if is_open_for_map(ctx) {
            None
        } else if ctx.movement.stage == MoveStage::Map {
            draw_move_map_overlay(ctx)
        } else {
            selection::draw(ctx)
        }
    });
    let attention = overview::draw(ctx);
    selection.or(attention).or_else(|| hud::draw(ctx))
}

const SHEET_SIZE: Vec2 = vec2(1280.0, 720.0);

pub fn viewport_is_usable(bounds: Rect) -> bool {
    // The scale-floor boundary may round a few ULPs below the sheet size.
    bounds.w >= SHEET_SIZE.x - 0.01 && bounds.h >= SHEET_SIZE.y - 0.01
}

pub fn draw_resize_prompt(size: Vec2) {
    let font_size = (size.x / 30.0).clamp(12.0, 24.0);
    for (row, label) in [
        "Make more room for Kestrum",
        "Enlarge the window or use landscape.",
        "Minimum game area: 1088 × 612",
    ]
    .into_iter()
    .enumerate()
    {
        let width = measure_text(label, None, font_size as u16, 1.0).width;
        draw_text(
            label,
            (size.x - width) * 0.5,
            size.y * 0.5 + (row as f32 - 1.0) * (font_size + 8.0),
            font_size,
            components::CREAM,
        );
    }
}

/// Center management content at its designed size in the fitted viewport.
fn centered_sheet(
    ctx: &Context<'_>,
    draw: impl FnOnce(&Context<'_>) -> Option<UiAction>,
) -> Option<UiAction> {
    let size = vec2(ctx.viewport.logical_width, ctx.viewport.logical_height);
    let shown = ctx.motion.sheet();
    let dim = macroquad_toolkit::colors::with_alpha(components::SCRIM, components::SCRIM.a * shown);
    draw_rectangle(0.0, 0.0, size.x, size.y, dim);
    let offset = (size - SHEET_SIZE) * 0.5;
    let mut camera = ctx.viewport.camera();
    camera.target -= offset + vec2(0.0, (1.0 - shown) * 24.0);
    push_camera_state();
    set_camera(&camera);
    let local = Context {
        pointer: Pointer {
            position: ctx.pointer.position - offset,
            ..ctx.pointer
        },
        origin: ctx.origin.map(|origin| origin - offset),
        ..*ctx
    };
    let action = draw(&local);
    pop_camera_state();
    action
}

fn draw_sheet(ctx: &Context<'_>) -> Option<UiAction> {
    match ctx.state.overlay {
        Overlay::Kingdom => kingdom::draw(ctx),
        Overlay::Setup => setup::draw(ctx),
        Overlay::ObserverSetup => observer::draw_setup(ctx),
        Overlay::ObserverKingdoms => observer::draw_kingdoms(ctx),
        Overlay::ObserverLog => observer::draw_log(ctx),
        Overlay::CampaignEnd => campaign_end::draw(ctx),
        Overlay::Threat => threat::draw(ctx),
        Overlay::Siege => siege::draw(ctx),
        Overlay::Settlement => settlement::draw(ctx),
        Overlay::Saves => saves::draw(ctx),
        Overlay::History => history::draw(ctx),
        Overlay::Battle => battle::draw(ctx),
        Overlay::Armies => army::draw(ctx),
        Overlay::MoveGroup | Overlay::MoveReview => movement::draw(ctx),
        Overlay::SaveRecovery => saves::recovery(ctx, ctx.save_error),
        _ => menus::overlay(ctx),
    }
}

pub fn feedback_bounds(state: &GameState, bounds: Rect) -> Rect {
    let bottom_margin = if state.screen == Screen::Campaign && state.overlay == Overlay::None {
        260.0
    } else {
        98.0
    };
    Rect::new(
        bounds.center().x - 400.0,
        bounds.h - bottom_margin - 82.0,
        800.0,
        82.0,
    )
}

pub fn feedback(ctx: &Context<'_>, message: &str) -> Option<UiAction> {
    use components::*;
    let bounds = feedback_bounds(ctx.state, ctx.view.bounds());
    draw_rectangle(bounds.x, bounds.y, bounds.w, bounds.h, INK);
    paragraph(ctx, message, vec2(bounds.x + 18.0, bounds.y + 25.0), 650.0);
    if button(
        ctx,
        Rect::new(bounds.right() - 118.0, bounds.y + 18.0, 108.0, 48.0),
        &ctx.text("close"),
        true,
        false,
    ) {
        Some(UiAction::DismissFeedback)
    } else {
        None
    }
}
