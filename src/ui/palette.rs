//! Kestrum's charcoal, gold and parchment, shared by the map and every sheet.

use macroquad::prelude::Color;

/// Charcoal: sheets, panels, fog and the outline around map marks.
pub const INK: Color = Color::new(0.092, 0.086, 0.080, 1.0);
/// Parchment: what matters most to read.
pub const CREAM: Color = Color::new(0.95, 0.90, 0.78, 1.0);
/// Gold: edges, headings and values.
pub const BRASS: Color = Color::new(0.82, 0.67, 0.37, 1.0);
/// Worn parchment: supporting detail.
pub const MUTED: Color = Color::new(0.70, 0.66, 0.58, 1.0);

/// A card or row lying on a sheet.
pub const CARD: Color = Color::new(0.145, 0.134, 0.122, 1.0);
/// A control that can be pressed, or a row that stands out.
pub const RAISED: Color = Color::new(0.205, 0.184, 0.155, 1.0);
/// The chosen card or row.
pub const CHOSEN: Color = Color::new(0.285, 0.240, 0.165, 1.0);
pub const HOVERED: Color = Color::new(0.360, 0.300, 0.195, 0.90);
pub const PRESSED: Color = Color::new(0.430, 0.350, 0.210, 0.96);
/// The empty part of a bar, and anything set into a sheet.
pub const WELL: Color = Color::new(0.050, 0.046, 0.042, 1.0);
/// Dims what lies behind a sheet.
pub const SCRIM: Color = Color::new(0.035, 0.030, 0.026, 0.74);

pub const LOSS: Color = Color::new(0.96, 0.58, 0.43, 1.0);
pub const GAIN: Color = Color::new(0.66, 0.82, 0.58, 1.0);
pub const ALARM: Color = Color::new(0.91, 0.39, 0.28, 1.0);
pub const CAUTION: Color = Color::new(0.91, 0.66, 0.30, 1.0);
