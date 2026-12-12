//! Plays the sounds that go with what just happened, and moves the music to match.
//!
//! Nothing here changes a campaign. Sound only repeats what the screen already says,
//! so a missing audio device costs the player nothing else.

use super::*;
use kestrum::{
    data::battle_tactics::TacticAction,
    sound::{self, Cue, Mood, Stem},
    state::{
        battle::{
            simulation::{BattleEvent, BattleResolution, BattleSide},
            BattleOutcome,
        },
        diplomacy::EndingKind,
        CampaignId,
    },
};
use macroquad::audio::PlaySoundParams;
use macroquad_toolkit::{
    analytics::GameAnalytics,
    audio::{group_volume, AudioGroup, SoundManager},
};

/// The music sits under the cues.
const MUSIC_GAIN: f32 = 0.55;
/// How much of its full level a stem may gain or lose in a second.
const FADE_PER_SECOND: f32 = 0.45;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum SoundKey {
    Cue(Cue),
    Stem(Stem),
}

#[derive(Default)]
pub(super) struct Audio {
    sounds: SoundManager<SoundKey>,
    levels: sound::Mix,
    /// Volumes last sent to the device.
    sent: sound::Mix,
    /// Another window is in front, which the player may have chosen to mute.
    is_away: bool,
    seconds: f32,
    round: Option<(CampaignId, u32)>,
    was_ended: bool,
    /// Battle events already heard in the open battle.
    heard_events: usize,
}

impl Audio {
    /// Hidden runs load nothing, so they stay silent.
    pub(super) async fn load(is_silent: bool) -> Self {
        let mut audio = Self::default();
        if is_silent {
            return audio;
        }
        let cues = Cue::ALL
            .into_iter()
            .map(|cue| (SoundKey::Cue(cue), cue.samples()));
        let stems = Stem::ALL
            .into_iter()
            .map(|stem| (SoundKey::Stem(stem), stem.samples()));
        for (key, samples) in cues.chain(stems) {
            let bytes = sound::wav(&samples);
            if let Err(error) = audio.sounds.load_sound_bytes(key, &bytes).await {
                warn!("Sound unavailable: {error}");
            }
        }
        audio.adopt_settings();
        // The stems start together and never stop; only their volumes move.
        for stem in Stem::ALL {
            let params = PlaySoundParams {
                looped: true,
                volume: 0.0,
            };
            audio.sounds.play_raw(SoundKey::Stem(stem), params);
        }
        audio
    }

    pub(super) fn adopt_settings(&mut self) {
        self.sounds
            .apply_settings(&macroquad_toolkit::menu::settings(), !self.is_away);
        self.send_levels();
    }

    pub(super) fn play(&self, cue: Cue) {
        let group = match cue {
            Cue::Tap | Cue::Order | Cue::Refused => AudioGroup::Ui,
            _ => AudioGroup::Sfx,
        };
        self.sounds
            .play_group(SoundKey::Cue(cue), group, 1.0, false);
    }

    fn move_music(&mut self, mood: Mood, dt: f32) {
        self.seconds += dt;
        let mut mix = mood.mix();
        if matches!(mood, Mood::Realm { .. }) {
            // A campaign lasts hours, so the tune and the lute each sit out some passes.
            let pass = (self.seconds / sound::score::LOOP_SECONDS) as u32;
            for (stem, level) in Stem::ALL.into_iter().zip(&mut mix) {
                let is_resting = match stem {
                    Stem::Flute => !pass.is_multiple_of(3),
                    Stem::Lute => pass % 4 == 2,
                    _ => false,
                };
                if is_resting {
                    *level = 0.0;
                }
            }
        }
        let step = FADE_PER_SECOND * dt;
        for (level, target) in self.levels.iter_mut().zip(mix) {
            *level += (target - *level).clamp(-step, step);
        }
        self.send_levels();
    }

    fn send_levels(&mut self) {
        let settings = macroquad_toolkit::menu::settings();
        let music = group_volume(&settings, AudioGroup::Music, !self.is_away) * MUSIC_GAIN;
        let ambience = group_volume(&settings, AudioGroup::Ambience, !self.is_away);
        for (index, stem) in Stem::ALL.into_iter().enumerate() {
            let group = if stem == Stem::Wind { ambience } else { music };
            let volume = self.levels[index] * group;
            if volume != self.sent[index] {
                self.sounds.set_raw_volume(SoundKey::Stem(stem), volume);
                self.sent[index] = volume;
            }
        }
    }
}

impl Game {
    /// Carries out what the player chose and lets them hear how it went.
    pub(super) fn apply_aloud(&mut self, action: UiAction) {
        let before = self.order_mark();
        let had_error = self.error.is_some();
        self.apply(action);
        let is_accepted = match (before, self.order_mark()) {
            (Some(before), Some(after)) => before.0 == after.0 && before.1 != after.1,
            _ => false,
        };
        let cue = if self.error.is_some() && !had_error {
            Cue::Refused
        } else if is_accepted {
            accepted_cue(action)
        } else if needs_acceptance(action) {
            Cue::Refused
        } else {
            Cue::Tap
        };
        self.audio.play(cue);
    }

    /// Changes whenever the open campaign accepts a command.
    fn order_mark(&self) -> Option<(CampaignId, u64)> {
        let campaign = self.state.campaign.as_ref()?.strategic()?;
        Some((campaign.campaign_id, campaign.accepted_sequence))
    }

    /// Called every frame, even while the shared menu holds the game.
    pub fn watch_focus(&mut self) {
        let is_away = !GameAnalytics::is_foreground();
        if self.audio.is_away != is_away {
            self.audio.is_away = is_away;
            self.audio.adopt_settings();
        }
    }

    pub(super) fn progress_audio(&mut self, dt: f32) {
        self.hear_campaign();
        self.hear_battle();
        let mood = self.mood();
        self.audio.move_music(mood, dt);
    }

    fn mood(&self) -> Mood {
        let campaign = self.state.campaign.as_ref().and_then(Campaign::strategic);
        let Some(campaign) = campaign.filter(|_| self.state.screen == Screen::Campaign) else {
            return Mood::Title;
        };
        if self.battlefield.is_some() && self.state.overlay == Overlay::Battlefield {
            return if self.battlefield_view.is_paused {
                Mood::Standoff
            } else {
                Mood::Battle
            };
        }
        if self.kingdom_ended() {
            return Mood::Ending;
        }
        Mood::Realm {
            season: campaign.season_index(),
        }
    }

    fn hear_campaign(&mut self) {
        let round = self
            .state
            .campaign
            .as_ref()
            .and_then(Campaign::strategic)
            .filter(|campaign| !campaign.is_observer())
            .map(|campaign| (campaign.campaign_id, campaign.completed_rounds));
        let before = std::mem::replace(&mut self.audio.round, round);
        let ending = self
            .kingdom
            .data
            .as_ref()
            .and_then(|view| view.ending.as_ref())
            .map(|ending| ending.kind);
        let was_ended = std::mem::replace(&mut self.audio.was_ended, ending.is_some());
        let (Some(before), Some(round)) = (before, round) else {
            return;
        };
        if before.0 != round.0 {
            return;
        }
        match ending {
            Some(EndingKind::Victory) if !was_ended => self.audio.play(Cue::Victory),
            Some(EndingKind::Defeat) if !was_ended => self.audio.play(Cue::Defeat),
            None if round.1 > before.1 => self.audio.play(Cue::Season),
            _ => {}
        }
    }

    /// Each event sounds as its turn in the playback begins.
    fn hear_battle(&mut self) {
        let Some(resolution) = &self.battlefield else {
            self.audio.heard_events = 0;
            return;
        };
        let view = &self.battlefield_view;
        let is_under_way = !view.is_paused || view.event_elapsed > 0.0;
        let begun = (view.event_cursor + usize::from(is_under_way)).min(resolution.events.len());
        let heard = std::mem::replace(&mut self.audio.heard_events, begun);
        // Skipping to the result should sound like the result, not every blow at once.
        let first = heard.max(begun.saturating_sub(2));
        for (index, event) in resolution.events.iter().enumerate().take(begun).skip(first) {
            let cue = match event {
                BattleEvent::BattleEnded { outcome, .. } => self.outcome_cue(resolution, *outcome),
                _ => event_cue(event, index),
            };
            if let Some(cue) = cue {
                self.audio.play(cue);
            }
        }
    }

    /// Only a battle the player fought in is won or lost.
    fn outcome_cue(&self, resolution: &BattleResolution, outcome: BattleOutcome) -> Option<Cue> {
        let campaign = self.state.campaign.as_ref()?.strategic()?;
        if campaign.is_observer() {
            return None;
        }
        let mut armies = resolution.opening.armies.iter();
        let side = armies.find(|army| army.faction == campaign.player)?.side;
        match (outcome, side) {
            (BattleOutcome::AttackerVictory, BattleSide::Attacker)
            | (BattleOutcome::DefenderVictory, BattleSide::Defender) => Some(Cue::Victory),
            (BattleOutcome::Stalemate, _) => None,
            _ => Some(Cue::Defeat),
        }
    }
}

fn event_cue(event: &BattleEvent, index: usize) -> Option<Cue> {
    match event {
        BattleEvent::Activation { action, .. } => match action {
            TacticAction::Volley => Some(Cue::Volley),
            TacticAction::Charge | TacticAction::Breakthrough => Some(Cue::Charge),
            TacticAction::Rally => Some(Cue::Muster),
            TacticAction::Advance => Some(Cue::March),
            _ => None,
        },
        BattleEvent::Damage { amount: 0, .. } => Some(Cue::Guard),
        BattleEvent::Damage { .. } if index.is_multiple_of(2) => Some(Cue::Clash),
        BattleEvent::Damage { .. } => Some(Cue::Parry),
        BattleEvent::GuardRaised { .. } => Some(Cue::Guard),
        BattleEvent::Routed { .. } => Some(Cue::Rout),
        _ => None,
    }
}

fn accepted_cue(action: UiAction) -> Cue {
    match action {
        UiAction::SelectMap(_) | UiAction::ConfirmMove => Cue::March,
        UiAction::ConfirmConstruction | UiAction::SelectBuilder(_) => Cue::Build,
        UiAction::ConfirmRecruit
        | UiAction::Battlefield(ui::BattlefieldAction::StartPendingBattle) => Cue::Muster,
        UiAction::Notification(_)
        | UiAction::Battlefield(_)
        | UiAction::PauseNpcs(_)
        | UiAction::StepNpc => Cue::Tap,
        _ => Cue::Order,
    }
}

/// Choices that have failed if the campaign is left unchanged.
fn needs_acceptance(action: UiAction) -> bool {
    matches!(
        action,
        UiAction::ConfirmMove
            | UiAction::ConfirmConstruction
            | UiAction::ConfirmRecruit
            | UiAction::ConfirmFocus
            | UiAction::ConfirmDiplomacy
            | UiAction::ConfirmThreat
            | UiAction::ConfirmSiege
            | UiAction::ConfirmTransfer
            | UiAction::ConfirmHousehold
    )
}
