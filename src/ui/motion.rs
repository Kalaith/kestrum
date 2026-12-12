//! Short movements that show where something came from. Input never waits for them.

use super::{Context, MapMode};
use macroquad::prelude::*;
use macroquad_toolkit::math::ease_out_cubic;

const SECONDS: f32 = 0.18;
/// A slow frame, such as the first of a new sheet, must not skip the movement.
const LONGEST_STEP: f32 = 0.04;

/// What is on screen this frame.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Shown {
    pub has_sheet: bool,
    pub has_panel: bool,
    pub mode: MapMode,
}

/// How far each arrival has come, from 0 to 1.
#[derive(Debug, Clone, Copy)]
pub struct Motion {
    shown: Shown,
    sheet: f32,
    panel: f32,
    mode: f32,
    is_reduced: bool,
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            shown: Shown::default(),
            sheet: 1.0,
            panel: 1.0,
            mode: 1.0,
            is_reduced: false,
        }
    }
}

impl Motion {
    pub fn advance(&mut self, shown: Shown, dt: f32, is_reduced: bool) {
        let before = std::mem::replace(&mut self.shown, shown);
        self.is_reduced = is_reduced;
        let step = dt.min(LONGEST_STEP) / SECONDS;
        let next = |progress: f32, is_arriving: bool| {
            if is_reduced {
                1.0
            } else if is_arriving {
                0.0
            } else {
                (progress + step).min(1.0)
            }
        };
        self.sheet = next(self.sheet, shown.has_sheet && !before.has_sheet);
        self.panel = next(self.panel, shown.has_panel && !before.has_panel);
        self.mode = next(self.mode, shown.mode != before.mode);
    }

    pub(super) fn sheet(&self) -> f32 {
        ease_out_cubic(self.sheet)
    }

    pub(super) fn mode(&self) -> f32 {
        ease_out_cubic(self.mode)
    }

    /// Opacity of newly drawn art, given the share of its own fade that has passed.
    pub(super) fn fade(&self, share: f32) -> f32 {
        if self.is_reduced {
            1.0
        } else {
            share.clamp(0.0, 1.0)
        }
    }
}

/// Draws the bottom panel rising into place. Its controls already work where they will rest.
pub(super) fn rise<T>(ctx: &Context<'_>, draw: impl FnOnce() -> T) -> T {
    let progress = ease_out_cubic(ctx.motion.panel);
    if progress >= 1.0 {
        return draw();
    }
    let mut camera = ctx.viewport.camera();
    camera.target.y -= (1.0 - progress) * 48.0;
    push_camera_state();
    set_camera(&camera);
    let result = draw();
    pop_camera_state();
    result
}
