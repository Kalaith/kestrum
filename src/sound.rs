//! Everything the game can be heard to do, built in code so no sound files ship.
//!
//! [`cues`] are the short noises orders and events make. [`score`] is the music:
//! stems of one length that always run together, so a change of mood is only a
//! change of volume. Playing them is the application's work, in `game::audio`.

pub mod cues;
pub mod score;

pub use cues::Cue;
pub use score::{Mix, Mood, Stem};

use macroquad_toolkit::synth::{wav_bytes, SynthConfig};

pub fn config() -> SynthConfig {
    SynthConfig::default()
}

/// Packs samples in `-1.0..=1.0` as a WAV the player can load.
pub fn wav(samples: &[f32]) -> Vec<u8> {
    let pcm: Vec<i16> = samples
        .iter()
        .map(|sample| (sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16)
        .collect();
    wav_bytes(&pcm, &config())
}

/// Scales a sound so that its loudest instant is `peak`.
fn level(mut samples: Vec<f32>, peak: f32) -> Vec<f32> {
    let loudest = macroquad_toolkit::score::peak(&samples);
    let scale = peak / loudest.max(f32::EPSILON);
    for sample in &mut samples {
        *sample *= scale;
    }
    samples
}
