//! Persisted fullscreen preference and its timed confirmation preview.

#[cfg(not(target_arch = "wasm32"))]
use macroquad::prelude::set_fullscreen;
use macroquad_toolkit::settings::{DisplayPreview, GameSettings};

#[cfg(target_arch = "wasm32")]
const FULLSCREEN_REQUEST_TIMEOUT: f32 = 1.0;

#[cfg(target_arch = "wasm32")]
fn browser_is_fullscreen() -> bool {
    // Miniquad's WebGL host reports whether the game canvas is fullscreen.
    unsafe { macroquad::miniquad::native::wasm::sapp_is_fullscreen() }
}

struct ActivePreview {
    candidate: GameSettings,
    original_fullscreen: bool,
    preview: DisplayPreview,
    #[cfg(target_arch = "wasm32")]
    request_pending: bool,
    #[cfg(target_arch = "wasm32")]
    request_elapsed: f32,
}

pub(super) enum DisplayUpdate {
    TimedOut,
    #[cfg(target_arch = "wasm32")]
    RequestRejected,
}

pub(super) struct DisplaySettings {
    game_id: String,
    committed: GameSettings,
    active_fullscreen: bool,
    active_preview: Option<ActivePreview>,
}

impl DisplaySettings {
    pub(super) fn load(game_id: &str, capture_mode: bool) -> Self {
        let mut committed = GameSettings::load(game_id);
        if capture_mode {
            committed.fullscreen = false;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if !capture_mode {
            set_fullscreen(committed.fullscreen);
        }
        #[cfg(target_arch = "wasm32")]
        let active_fullscreen = false;
        #[cfg(not(target_arch = "wasm32"))]
        let active_fullscreen = committed.fullscreen && !capture_mode;

        Self {
            game_id: game_id.to_owned(),
            committed,
            active_fullscreen,
            active_preview: None,
        }
    }

    pub(super) fn fullscreen(&self) -> bool {
        self.active_preview
            .as_ref()
            .map(|active| active.candidate.fullscreen)
            .unwrap_or(self.committed.fullscreen)
    }

    pub(super) fn is_previewing(&self) -> bool {
        self.active_preview.is_some()
    }

    pub(super) fn preview_remaining(&self) -> Option<f32> {
        self.active_preview
            .as_ref()
            .map(|active| active.preview.remaining())
    }

    pub(super) fn preview_ready(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        return self
            .active_preview
            .as_ref()
            .is_some_and(|active| !active.request_pending);
        #[cfg(not(target_arch = "wasm32"))]
        self.active_preview.is_some()
    }

    pub(super) fn begin_preview(&mut self) {
        if self.active_preview.is_some() {
            return;
        }
        let original_fullscreen = self.active_fullscreen;
        let mut original = self.committed.clone();
        original.fullscreen = original_fullscreen;
        let mut candidate = self.committed.clone();
        candidate.fullscreen = !original_fullscreen;
        let preview = DisplayPreview::begin(&original, &candidate);
        #[cfg(target_arch = "wasm32")]
        let request_pending = true;
        #[cfg(target_arch = "wasm32")]
        let request_elapsed = 0.0;
        self.active_preview = Some(ActivePreview {
            candidate,
            original_fullscreen,
            preview,
            #[cfg(target_arch = "wasm32")]
            request_pending,
            #[cfg(target_arch = "wasm32")]
            request_elapsed,
        });
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.active_fullscreen = !original_fullscreen;
        }
    }

    pub(super) fn update(&mut self, real_dt: f32) -> Option<DisplayUpdate> {
        #[cfg(target_arch = "wasm32")]
        {
            let rejected = if let Some(active) = &mut self.active_preview {
                if active.request_pending {
                    if browser_is_fullscreen() == active.candidate.fullscreen {
                        active.request_pending = false;
                        self.active_fullscreen = active.candidate.fullscreen;
                        false
                    } else {
                        active.request_elapsed += real_dt.max(0.0);
                        active.request_elapsed >= FULLSCREEN_REQUEST_TIMEOUT
                    }
                } else {
                    false
                }
            } else {
                false
            };
            if rejected {
                self.revert_preview();
                return Some(DisplayUpdate::RequestRejected);
            }
        }

        let expired = self
            .active_preview
            .as_mut()
            .map(|active| active.preview.update(real_dt))
            .unwrap_or(false);
        if expired {
            if let Some(active) = self.active_preview.take() {
                self.active_fullscreen = active.original_fullscreen;
            }
            return Some(DisplayUpdate::TimedOut);
        }
        None
    }

    pub(super) fn keep_preview(&mut self) -> Result<(), String> {
        if !self.preview_ready() {
            return Err("Browser fullscreen request is still pending".to_owned());
        }
        let Some(mut active) = self.active_preview.take() else {
            return Ok(());
        };
        if let Err(error) = active.candidate.save(&self.game_id) {
            active.preview.revert();
            self.active_fullscreen = active.original_fullscreen;
            return Err(error);
        }
        active.preview.confirm();
        self.active_fullscreen = active.candidate.fullscreen;
        self.committed = active.candidate;
        Ok(())
    }

    pub(super) fn revert_preview(&mut self) {
        if let Some(mut active) = self.active_preview.take() {
            active.preview.revert();
            self.active_fullscreen = active.original_fullscreen;
        }
    }
}
