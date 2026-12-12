//! Measures every generated sound and can write them out for listening.
//!
//! `cargo.ps1 run -p kestrum --example sound_review '--' --out <folder>`

use kestrum::sound::{self, Cue, Mood, Stem};
use macroquad_toolkit::{
    score::{mixed_peak, seam},
    synth::audit::measure,
};
use std::{path::PathBuf, time::Instant};

fn main() -> std::io::Result<()> {
    let folder = std::env::args_os()
        .skip_while(|argument| argument != "--out")
        .nth(1)
        .map(PathBuf::from);
    let review = |name: String, build: &dyn Fn() -> Vec<f32>| -> std::io::Result<Vec<f32>> {
        let started = Instant::now();
        let samples = build();
        let elapsed = started.elapsed().as_millis();
        let found = measure(&samples, sound::config().sample_rate);
        println!(
            "{name:<8} {:>6.2}s  peak {:.2}  worst step {:.2} at {:.2}s  seam {:.3}  {elapsed} ms",
            found.seconds,
            found.peak,
            found.worst_step,
            found.worst_step_at,
            seam(&samples),
        );
        if let Some(folder) = &folder {
            std::fs::write(folder.join(name + ".wav"), sound::wav(&samples))?;
        }
        Ok(samples)
    };
    for cue in Cue::ALL {
        review(format!("{cue:?}"), &|| cue.samples())?;
    }
    let mut stems = Vec::new();
    for stem in Stem::ALL {
        stems.push(review(format!("{stem:?}"), &|| stem.samples())?);
    }
    let realms = (0..4).map(|season| Mood::Realm { season });
    for mood in [Mood::Title, Mood::Standoff, Mood::Battle, Mood::Ending]
        .into_iter()
        .chain(realms)
    {
        let tracks: Vec<_> = stems.iter().map(Vec::as_slice).zip(mood.mix()).collect();
        println!("{mood:?} together: peak {:.2}", mixed_peak(&tracks));
    }
    Ok(())
}
