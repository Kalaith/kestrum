//! One sheet holding every generated picture, filled as places come into view.

use super::Motion;
use kestrum::{
    data::rules::Emblem,
    scenery::{crest, Bake, Crest, Picture, Place, Prop, Scale, Subject},
};
use macroquad::prelude::*;
use std::collections::BTreeMap;

const SHEET: f32 = 2048.0;
/// Empty pixels between pictures, so smoothing never blends neighbours.
const GAP: f32 = 2.0;
const CREST: u16 = 56;
/// Time one frame may spend drawing pictures; the land has its own allowance.
const FRAME_BUDGET: f64 = 0.004;
const FADE_SECONDS: f64 = 0.25;
/// Quads one mesh may hold within the renderer's index limit.
const MESH_QUADS: usize = 800;
const CRESTS: [Crest; 15] = [
    Crest::Emblem(Emblem::Rose),
    Crest::Emblem(Emblem::Oak),
    Crest::Emblem(Emblem::Fern),
    Crest::Emblem(Emblem::Iris),
    Crest::Emblem(Emblem::Thistle),
    Crest::Emblem(Emblem::Ivy),
    Crest::Emblem(Emblem::Hawthorn),
    Crest::Emblem(Emblem::Laurel),
    Crest::Banner,
    Crest::Crown,
    Crest::Swords,
    Crest::Broken,
    Crest::Linked,
    Crest::Marching,
    Crest::Hammer,
];

/// Something standing on the map, placed by its foot in screen pixels.
#[derive(Debug, Clone, Copy)]
pub struct Stand {
    pub foot: Vec2,
    pub subject: Subject,
    /// Screen pixels per map pixel the subject was modelled in.
    pub scale: f32,
}

struct Slot {
    /// In sheet pixels.
    source: Rect,
    anchor: Vec2,
    density: f32,
    shown_at: f64,
}

/// Packs pictures into rows of similar height.
#[derive(Default)]
struct Shelves {
    rows: Vec<Vec3>,
}

impl Shelves {
    fn place(&mut self, size: Vec2) -> Option<Vec2> {
        let size = size + GAP;
        let mut floor = 0.0;
        for row in &mut self.rows {
            let (next, top, height) = (row.x, row.y, row.z);
            floor = top + height;
            if size.y <= height && size.y > height * 0.7 && next + size.x <= SHEET {
                row.x += size.x;
                return Some(vec2(next, top));
            }
        }
        if floor + size.y > SHEET || size.x > SHEET {
            return None;
        }
        self.rows.push(vec3(size.x, floor, size.y));
        Some(vec2(0.0, floor))
    }
}

#[derive(Default)]
pub struct SceneryArt {
    sheet: Option<Texture2D>,
    shelves: Shelves,
    crests: Vec<Rect>,
    slots: BTreeMap<Subject, Slot>,
    bake: Option<(Subject, Bake)>,
}

impl SceneryArt {
    /// Draw missing pictures for what is on screen, most wanted first. `whole`
    /// finishes now, for captures of a single frame.
    pub fn progress(&mut self, wanted: &[Subject], whole: bool) {
        let started = get_time();
        if self.sheet.is_none() {
            self.start_sheet();
        }
        while whole || get_time() - started < FRAME_BUDGET {
            if let Some((subject, bake)) = &mut self.bake {
                let subject = *subject;
                let Some(picture) = bake.advance() else {
                    continue;
                };
                self.bake = None;
                if !self.keep(subject, &picture) {
                    // Places seen earlier give way to those on screen now.
                    self.slots.clear();
                    self.start_sheet();
                    self.keep(subject, &picture);
                }
                continue;
            }
            let Some(next) = wanted
                .iter()
                .find(|subject| !self.slots.contains_key(subject))
            else {
                break;
            };
            self.bake = Some((*next, next.bake(density(*next))));
        }
        if whole {
            for slot in self.slots.values_mut() {
                slot.shown_at = f64::NEG_INFINITY;
            }
        }
    }

    fn start_sheet(&mut self) {
        let blank = Image {
            width: SHEET as u16,
            height: SHEET as u16,
            bytes: vec![0; (SHEET * SHEET) as usize * 4],
        };
        let sheet = Texture2D::from_image(&blank);
        sheet.set_filter(FilterMode::Linear);
        self.sheet = Some(sheet);
        self.shelves = Shelves::default();
        self.crests = CRESTS
            .iter()
            .map(|kind| {
                self.paste(&crest(*kind, CREST))
                    .expect("an empty sheet holds the heraldry")
            })
            .collect();
    }

    fn paste(&mut self, image: &Image) -> Option<Rect> {
        let size = vec2(f32::from(image.width), f32::from(image.height));
        let at = self.shelves.place(size)?;
        self.sheet.as_ref()?.update_part(
            image,
            at.x as i32,
            at.y as i32,
            size.x as i32,
            size.y as i32,
        );
        Some(Rect::new(at.x, at.y, size.x, size.y))
    }

    fn keep(&mut self, subject: Subject, picture: &Picture) -> bool {
        let Some(source) = self.paste(&picture.image) else {
            return false;
        };
        self.slots.insert(
            subject,
            Slot {
                source,
                anchor: picture.anchor,
                density: picture.density,
                shown_at: get_time(),
            },
        );
        true
    }

    /// Draw standing things from north to south, so nearer ones overlap.
    pub fn draw(&self, motion: &Motion, stands: &mut [Stand], bounds: Rect) {
        stands.sort_by(|a, b| a.foot.y.total_cmp(&b.foot.y));
        let now = get_time();
        let mut quads = Vec::new();
        for stand in stands {
            let Some(slot) = self.slots.get(&stand.subject) else {
                continue;
            };
            let scale = stand.scale / slot.density;
            let corner = stand.foot - slot.anchor * scale;
            let size = slot.source.size() * scale;
            let target = Rect::new(corner.x, corner.y, size.x, size.y);
            if target.overlaps(&bounds) {
                let fade = motion.fade(((now - slot.shown_at) / FADE_SECONDS) as f32);
                let color = Color::new(1.0, 1.0, 1.0, fade);
                quads.push((target, slot.source, color));
            }
        }
        self.quads(&quads);
    }

    /// Draw one heraldic mark tinted with `color`.
    pub fn crest(&self, kind: Crest, target: Rect, color: Color) {
        let source = CRESTS
            .iter()
            .position(|known| *known == kind)
            .and_then(|index| self.crests.get(index));
        if let Some(source) = source {
            self.quads(&[(target, *source, color)]);
        }
    }

    fn quads(&self, quads: &[(Rect, Rect, Color)]) {
        for chunk in quads.chunks(MESH_QUADS) {
            let mut mesh = Mesh {
                vertices: Vec::with_capacity(chunk.len() * 4),
                indices: Vec::with_capacity(chunk.len() * 6),
                texture: self.sheet.clone(),
            };
            for (target, source, color) in chunk {
                let index = mesh.vertices.len() as u16;
                for (x, y) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
                    mesh.vertices.push(Vertex::new(
                        target.x + target.w * x,
                        target.y + target.h * y,
                        0.0,
                        (source.x + source.w * x) / SHEET,
                        (source.y + source.h * y) / SHEET,
                        *color,
                    ));
                }
                mesh.indices
                    .extend([index, index + 1, index + 2, index, index + 2, index + 3]);
            }
            draw_mesh(&mesh);
        }
    }
}

/// Picture pixels per map pixel: enough for the closest zoom to stay crisp.
fn density(subject: Subject) -> f32 {
    match subject {
        Subject::Place(Place {
            scale: Scale::Country,
            ..
        }) => 1.8,
        Subject::Place(_) => 1.4,
        Subject::Prop(Prop::Fields { .. }) => 1.0,
        Subject::Prop(_) => 1.6,
    }
}
