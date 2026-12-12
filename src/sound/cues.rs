//! Short sounds of wood, wax, iron and horn.
//!
//! The quietest are the most frequent. A noise voice ignores its pitch; the
//! value there only says what the layer imitates.

use macroquad_toolkit::synth::{render_waveform, Voice, Wave};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Cue {
    /// A control was used and nothing in the realm changed.
    Tap,
    /// An order was accepted: a seal pressed into wax.
    Order,
    /// An order was refused.
    Refused,
    March,
    Build,
    /// Troops are raised, or a battle is begun.
    Muster,
    /// A season has passed.
    Season,
    /// Urgent news opened a card.
    Alarm,
    Clash,
    /// A second strike, so a long exchange does not repeat one sound.
    Parry,
    Volley,
    Charge,
    Guard,
    Rout,
    Victory,
    Defeat,
}

impl Cue {
    pub const ALL: [Self; 16] = [
        Self::Tap,
        Self::Order,
        Self::Refused,
        Self::March,
        Self::Build,
        Self::Muster,
        Self::Season,
        Self::Alarm,
        Self::Clash,
        Self::Parry,
        Self::Volley,
        Self::Charge,
        Self::Guard,
        Self::Rout,
        Self::Victory,
        Self::Defeat,
    ];

    /// Set by peak: frequent sounds stay low, and news carries over the music.
    pub fn samples(self) -> Vec<f32> {
        let peak = match self {
            Self::Tap => 0.10,
            Self::March | Self::Volley | Self::Charge => 0.24,
            Self::Order | Self::Refused | Self::Build | Self::Guard => 0.26,
            Self::Clash | Self::Parry => 0.28,
            Self::Muster | Self::Season | Self::Rout => 0.32,
            Self::Alarm | Self::Victory | Self::Defeat => 0.40,
        };
        let samples = render_waveform(&self.voices(), &super::config(), 0x4B45 + self as u64);
        super::level(samples, peak)
    }

    fn voices(self) -> Vec<Voice> {
        match self {
            Self::Tap => vec![
                noise(0.0, 0.014, 0.16),
                Voice::tone(0.0, 0.045, 520.0, 0.20).glide(390.0),
            ],
            Self::Order => vec![
                noise(0.0, 0.035, 0.24),
                drum(0.004, 0.16, 170.0, 0.80),
                Voice::tone(0.07, 0.09, 660.0, 0.08).glide(560.0),
            ],
            Self::Refused => vec![drum(0.0, 0.13, 150.0, 0.55), drum(0.14, 0.20, 118.0, 0.60)],
            Self::March => [0.0, 0.17, 0.34, 0.51]
                .into_iter()
                .enumerate()
                .flat_map(|(step, start)| {
                    let gain = if step % 2 == 0 { 0.55 } else { 0.38 };
                    [drum(start, 0.11, 120.0, gain), noise(start, 0.05, 0.12)]
                })
                .collect(),
            Self::Build => [0.0, 0.24]
                .into_iter()
                .flat_map(|start| {
                    [
                        noise(start, 0.018, 0.30),
                        drum(start, 0.10, 240.0, 0.55),
                        Voice::tone(start, 0.14, 1180.0, 0.13).attack(0.01),
                    ]
                })
                .collect(),
            Self::Muster => [horn(0.0, 0.26, 220.0, 0.30), horn(0.22, 0.62, 329.6, 0.36)].concat(),
            Self::Season => bell(2.6, 293.7, 0.50),
            Self::Alarm => [horn(0.0, 0.34, 196.0, 0.36), horn(0.38, 0.70, 196.0, 0.40)].concat(),
            Self::Clash => strike(1870.0, 0.26),
            Self::Parry => strike(2240.0, 0.20),
            Self::Volley => [0.0, 0.05, 0.11]
                .into_iter()
                .flat_map(|start| {
                    [
                        Voice::tone(start, 0.05, 210.0, 0.28).glide(140.0),
                        noise(start + 0.02, 0.24, 0.11).attack(0.35),
                    ]
                })
                .collect(),
            Self::Charge => [0.0, 0.07, 0.14, 0.27, 0.34, 0.41]
                .into_iter()
                .enumerate()
                .flat_map(|(hoof, start)| {
                    let gain = 0.36 + hoof as f32 * 0.05;
                    [drum(start, 0.08, 150.0, gain), noise(start, 0.03, 0.14)]
                })
                .collect(),
            Self::Guard => vec![
                noise(0.0, 0.04, 0.22),
                drum(0.0, 0.18, 210.0, 0.65),
                Voice::tone(0.0, 0.12, 430.0, 0.16),
            ],
            Self::Rout => [horn(0.0, 0.30, 261.6, 0.28), horn(0.26, 0.55, 196.0, 0.30)].concat(),
            Self::Victory => [
                horn(0.0, 0.24, 293.7, 0.28),
                horn(0.20, 0.24, 370.0, 0.28),
                horn(0.40, 1.30, 440.0, 0.34),
                horn(0.40, 1.30, 293.7, 0.24),
            ]
            .concat(),
            Self::Defeat => [
                horn(0.0, 0.50, 220.0, 0.28),
                horn(0.45, 0.50, 174.6, 0.30),
                horn(0.90, 1.40, 146.8, 0.36),
            ]
            .concat(),
        }
    }
}

fn noise(start: f32, duration: f32, gain: f32) -> Voice {
    Voice::tone(start, duration, 2400.0, gain)
        .wave(Wave::Noise)
        .attack(0.03)
}

fn drum(start: f32, duration: f32, pitch: f32, gain: f32) -> Voice {
    Voice::tone(start, duration, pitch, gain)
        .glide(pitch * 0.55)
        .wave(Wave::Triangle)
        .attack(0.03)
}

/// A rounded brass note: the low partials first, the upper ones swelling later.
fn horn(start: f32, duration: f32, pitch: f32, gain: f32) -> Vec<Voice> {
    const PARTIALS: [(f32, f32, f32); 4] = [
        (1.0, 1.0, 0.10),
        (2.0, 0.55, 0.16),
        (3.0, 0.30, 0.22),
        (4.0, 0.12, 0.28),
    ];
    PARTIALS
        .into_iter()
        .map(|(partial, share, attack)| {
            Voice::tone(start, duration, pitch * partial, gain * share).attack(attack)
        })
        .collect()
}

/// Bell partials are not whole multiples, and the high ones die first.
fn bell(duration: f32, pitch: f32, gain: f32) -> Vec<Voice> {
    const PARTIALS: [(f32, f32, f32); 5] = [
        (0.5, 0.45, 1.0),
        (1.0, 1.0, 0.8),
        (1.19, 0.45, 0.6),
        (2.0, 0.40, 0.4),
        (2.74, 0.20, 0.22),
    ];
    PARTIALS
        .into_iter()
        .map(|(partial, share, length)| {
            Voice::tone(0.0, duration * length, pitch * partial, gain * share).attack(0.004)
        })
        .collect()
}

/// Iron on iron: a short scrape under a few clashing tones.
fn strike(pitch: f32, duration: f32) -> Vec<Voice> {
    let mut voices = vec![noise(0.0, 0.05, 0.32), drum(0.0, 0.09, 190.0, 0.40)];
    for (partial, share) in [(1.0, 0.15), (1.48, 0.10), (2.13, 0.07)] {
        voices.push(Voice::tone(0.0, duration, pitch * partial, share).attack(0.01));
    }
    voices
}
