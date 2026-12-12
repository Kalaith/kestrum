//! One slow tune in three-time, split into stems, with a wind to play it in.
//!
//! The four stems are exactly one loop long. Notes that ring past the end carry on
//! from the beginning, so the join cannot be heard. The wind loops on its own.

use macroquad_toolkit::{rng::SeededRng, score::Scale};
use std::f32::consts::TAU;

const BEATS: usize = 48;
const BEAT_SECONDS: f32 = 60.0 / 84.0;
pub const LOOP_SECONDS: f32 = BEATS as f32 * BEAT_SECONDS;
const WIND_SECONDS: f32 = 14.0;

/// D Dorian: minor, with a raised sixth that keeps it from sounding mournful.
const KEY: Scale = Scale::new(-19, &[0, 2, 3, 5, 7, 9, 10]);

/// The chord under each bar, as the scale degree of its root.
const CHORDS: [i32; 16] = [0, 0, -1, -1, 0, 3, -3, -3, 2, 2, -1, 3, 0, -1, 0, 0];

/// The tune, as beat, scale degree from the D above middle C, and beats held.
const TUNE: [(f32, i32, f32); 27] = [
    (0.0, 4, 2.0),
    (2.0, 3, 1.0),
    (3.0, 2, 1.0),
    (4.0, 1, 1.0),
    (5.0, 0, 1.0),
    (6.0, 1, 4.0),
    (12.0, 2, 1.0),
    (13.0, 3, 1.0),
    (14.0, 4, 1.0),
    (15.0, 5, 2.0),
    (17.0, 4, 1.0),
    (18.0, 4, 4.0),
    (24.0, 6, 2.0),
    (26.0, 5, 1.0),
    (27.0, 4, 1.0),
    (28.0, 3, 1.0),
    (29.0, 2, 1.0),
    (30.0, 3, 2.0),
    (32.0, 1, 1.0),
    (33.0, 3, 2.0),
    (35.0, 1, 1.0),
    (36.0, 2, 1.5),
    (37.5, 1, 0.5),
    (38.0, 0, 1.0),
    (39.0, 1, 1.0),
    (40.0, -1, 2.0),
    (42.0, 0, 4.5),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stem {
    /// Low held chords.
    Drone,
    Lute,
    Flute,
    /// War drums.
    Drums,
    Wind,
}

/// What the player is in the middle of, as far as the music is concerned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mood {
    #[default]
    Title,
    /// The campaign, in season 0 (spring) to 3 (winter).
    Realm {
        season: usize,
    },
    /// Armies have met, and the battle is being prepared or read.
    Standoff,
    Battle,
    /// The campaign is over.
    Ending,
}

/// The level of each stem, in the order of [`Stem::ALL`].
pub type Mix = [f32; Stem::ALL.len()];

impl Mood {
    pub fn mix(self) -> Mix {
        match self {
            Self::Title => [0.8, 0.0, 0.9, 0.0, 0.5],
            Self::Realm { season: 0 } => [0.5, 0.9, 0.6, 0.0, 0.3],
            Self::Realm { season: 1 } => [0.4, 1.0, 0.7, 0.0, 0.2],
            Self::Realm { season: 2 } => [0.7, 0.8, 0.3, 0.0, 0.5],
            Self::Realm { .. } => [0.9, 0.4, 0.4, 0.0, 1.0],
            Self::Standoff => [1.0, 0.0, 0.0, 0.4, 0.4],
            Self::Battle => [0.8, 0.0, 0.0, 1.0, 0.2],
            Self::Ending => [0.9, 0.5, 0.9, 0.0, 0.4],
        }
    }
}

impl Stem {
    pub const ALL: [Self; 5] = [
        Self::Drone,
        Self::Lute,
        Self::Flute,
        Self::Drums,
        Self::Wind,
    ];

    /// One loop, at a peak level set so that no mix of the stems can clip.
    pub fn samples(self) -> Vec<f32> {
        let (samples, peak) = match self {
            Self::Drone => (drone(), 0.26),
            Self::Lute => (lute(), 0.34),
            Self::Flute => (flute(), 0.20),
            Self::Drums => (drums(), 0.50),
            Self::Wind => (wind(), 0.16),
        };
        super::level(samples, peak)
    }
}

/// A loop being written. Sound that runs past the end wraps to the start.
struct Reel {
    samples: Vec<f32>,
    rate: f32,
}

impl Reel {
    fn new(seconds: f32) -> Self {
        let rate = super::config().sample_rate as f32;
        Self {
            samples: vec![0.0; (seconds * rate).round() as usize],
            rate,
        }
    }

    fn add(&mut self, start: f32, seconds: f32, mut sample_at: impl FnMut(f32) -> f32) {
        let first = (start * self.rate) as usize;
        let total = self.samples.len();
        for index in 0..(seconds * self.rate) as usize {
            self.samples[(first + index) % total] += sample_at(index as f32 / self.rate);
        }
    }

    /// A plucked string: a burst of noise going round a delay line that dulls it.
    fn pluck(&mut self, start: f32, pitch: f32, gain: f32, rng: &mut SeededRng) {
        const RING_SECONDS: f32 = 2.2;
        // Averaging two neighbours delays the string by half a sample.
        let period = self.rate / pitch - 0.5;
        let whole = period as usize;
        let part = period - whole as f32;
        let loss = 0.001_f32.powf(period / (RING_SECONDS * self.rate));
        let count = (RING_SECONDS * self.rate) as usize;
        let mut string = Vec::with_capacity(count);
        let mut soft = 0.0;
        for _ in 0..whole + 2 {
            soft += 0.28 * (rng.range_f32(-1.0, 1.0) - soft);
            string.push(soft);
        }
        let middle = string.iter().sum::<f32>() / string.len() as f32;
        for sample in &mut string {
            *sample -= middle;
        }
        while string.len() < count {
            let at = string.len() - whole;
            let here = string[at] * (1.0 - part) + string[at - 1] * part;
            let before = string[at - 1] * (1.0 - part) + string[at - 2] * part;
            string.push(loss * 0.5 * (here + before));
        }
        let mut string = string.into_iter();
        self.add(start, RING_SECONDS, |time| {
            let fade_in = (time / 0.002).min(1.0);
            let fade_out = ((RING_SECONDS - time) / 0.3).min(1.0);
            string.next().unwrap_or(0.0) * gain * fade_in * fade_out
        });
    }
}

/// Rises over `attack` seconds and falls over `release`, without corners.
fn swell(time: f32, seconds: f32, attack: f32, release: f32) -> f32 {
    let rise = (time / attack).clamp(0.0, 1.0);
    let fall = ((seconds - time) / release).clamp(0.0, 1.0);
    let smooth = |part: f32| part * part * (3.0 - 2.0 * part);
    smooth(rise) * smooth(fall)
}

fn bar_start(bar: usize) -> f32 {
    bar as f32 * 3.0 * BEAT_SECONDS
}

fn drone() -> Vec<f32> {
    let mut reel = Reel::new(LOOP_SECONDS);
    let seconds = 3.0 * BEAT_SECONDS + 1.2;
    for (bar, root) in CHORDS.into_iter().enumerate() {
        // Root, fifth and the third above, kept low and plain.
        for (degree, gain) in [(root, 1.0), (root + 4, 0.6), (root + 9, 0.35)] {
            let pitch = KEY.hz(degree) * 0.5;
            reel.add(bar_start(bar), seconds, |time| {
                let turn = pitch * time * TAU;
                let tone = turn.sin() + 0.3 * (turn * 2.004).sin() + 0.12 * (turn * 3.0).sin();
                tone * gain * swell(time, seconds, 1.2, 1.2)
            });
        }
    }
    reel.samples
}

fn lute() -> Vec<f32> {
    const FULL: [Option<i32>; 6] = [Some(0), Some(4), Some(7), Some(9), Some(7), Some(4)];
    const SPARSE: [Option<i32>; 6] = [Some(0), None, Some(4), Some(7), None, Some(9)];
    let mut reel = Reel::new(LOOP_SECONDS);
    let mut rng = SeededRng::new(0x1073);
    for (bar, root) in CHORDS.into_iter().enumerate() {
        let pattern = if bar % 4 == 3 { SPARSE } else { FULL };
        for (step, offset) in pattern.into_iter().enumerate() {
            let Some(offset) = offset else { continue };
            // A player is never exactly on the beat, nor twice as loud.
            let late = rng.range_f32(0.0, 0.018);
            let accent = if step == 0 { 1.0 } else { 0.62 };
            let gain = accent * rng.range_f32(0.85, 1.0);
            let start = bar_start(bar) + step as f32 * 0.5 * BEAT_SECONDS + late;
            reel.pluck(start, KEY.hz(root + offset), gain, &mut rng);
        }
    }
    reel.samples
}

fn flute() -> Vec<f32> {
    let mut reel = Reel::new(LOOP_SECONDS);
    let mut rng = SeededRng::new(0xF1);
    for (beat, degree, beats) in TUNE {
        let pitch = KEY.hz(degree + 7);
        let seconds = beats * BEAT_SECONDS + 0.10;
        let mut breath = 0.0;
        reel.add(beat * BEAT_SECONDS, seconds, |time| {
            // Vibrato comes in only once a note has settled.
            let depth = 0.5 * ((time - 0.35) / 0.6).clamp(0.0, 1.0);
            let turn = pitch * time * TAU + depth * (time * 5.0 * TAU).sin();
            breath += 0.25 * (rng.range_f32(-1.0, 1.0) - breath);
            let tone = turn.sin() + 0.22 * (turn * 2.0).sin() + 0.07 * (turn * 3.0).sin();
            (tone + breath * 0.10) * swell(time, seconds, 0.09, 0.16)
        });
    }
    reel.samples
}

fn drums() -> Vec<f32> {
    const STROKE_SECONDS: f32 = 0.75;
    let mut reel = Reel::new(LOOP_SECONDS);
    let mut rng = SeededRng::new(0xD2);
    for bar in 0..CHORDS.len() {
        let mut beats = vec![(0.0, 1.0), (1.5, 0.45), (2.0, 0.7)];
        if bar % 4 == 3 {
            beats.extend([(1.0, 0.4), (2.5, 0.55), (2.75, 0.65)]);
        }
        for (beat, gain) in beats {
            let mut skin = 0.0;
            reel.add(
                bar_start(bar) + beat * BEAT_SECONDS,
                STROKE_SECONDS,
                |time| {
                    // The pitch falls from 112 to 56 as the skin settles.
                    let turn = 56.0 * (time + 0.05 * (1.0 - (-time / 0.05).exp())) * TAU;
                    skin += 0.2 * (rng.range_f32(-1.0, 1.0) - skin);
                    let body = turn.sin() * (-time * 7.0).exp();
                    let slap = skin * 0.8 * (-time * 45.0).exp();
                    (body + slap) * gain * swell(time, STROKE_SECONDS, 0.003, 0.2)
                },
            );
        }
    }
    reel.samples
}

fn wind() -> Vec<f32> {
    /// The end of the loop folds back under its beginning for this long.
    const OVERLAP: f32 = 2.0;
    let mut reel = Reel::new(WIND_SECONDS);
    let mut rng = SeededRng::new(0x317D);
    let (mut first, mut second) = (0.0, 0.0);
    let seconds = WIND_SECONDS + OVERLAP;
    reel.add(0.0, seconds, |time| {
        let turn = time / WIND_SECONDS * TAU;
        let sway = turn.sin() + 0.6 * (turn * 3.0).sin();
        let opening = 0.05 + 0.018 * sway;
        first += opening * (rng.range_f32(-1.0, 1.0) - first);
        second += opening * (first - second);
        second * (1.0 + 0.35 * sway) * swell(time, seconds, OVERLAP, OVERLAP)
    });
    reel.samples
}
