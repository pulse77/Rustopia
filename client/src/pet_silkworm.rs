//! `WorldRenderer::DrawSilkworm` (5.63 14045c460) as `RenderAPet` (1404056a0, call at 140406cf0)
//! uses it for silkworm pets. The world's own silkworm tile (14045d110) passes its stored food,
//! water and age through the same function.
//!
//! Parked: no module declares this file yet, and it has never been compiled.
use super::{Anchor, Sprite};
use crate::{assets::TextureData, avatar::Camera, render::Canvas, world_view::sin_pulse_by_ms};
use std::time::Duration;

pub const SHEET: &str = "game/selk.rttex";
/// Seconds after which a silkworm is full grown.
const GROWN: u32 = 0x15180;
/// Over this much food or water the worm is stuffed, and under the other it wants some.
const FULL: u32 = 0x3f480;
const EMPTY: u32 = 0xa8c0;
/// The lines of a dead worm.
const DEAD_LINES: u32 = 0xff64_ffff;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Pose {
    #[default]
    Crawl,
    Rise,
    Dance,
    Fall,
}
/// The arguments, and the `Tamagotchi` fields the function reads.
#[derive(Clone, Copy, Debug)]
pub struct Worm {
    pub age: u32,
    pub food: u32,
    pub water: u32,
    pub sick: bool,
    pub dead: bool,
    pub left: bool,
    pub pose: Pose,
    pub scale: f32,
    pub speed: f32,
    /// The extra cell pets get on their face.
    pub trim: bool,
}
impl Worm {
    /// What `RenderAPet` passes for every pet: full grown, fed and watered.
    pub fn pet() -> Self {
        Self {
            age: GROWN,
            food: 0x1fa40,
            water: 0x1fa40,
            sick: false,
            dead: false,
            left: false,
            pose: Pose::Crawl,
            scale: 0.5,
            speed: 0.5,
            trim: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub cell: [i32; 2],
    /// Bottom centre.
    pub at: [f32; 2],
    /// Drawn in the line colour, not in the worm's.
    pub line: bool,
}

/// Three segments from the tail on, then the head. `at` is the centre of the worm's tile.
pub fn parts(worm: &Worm, at: [f32; 2], now: Duration) -> (f32, Vec<Part>) {
    let grown = if worm.age < GROWN { worm.age as f32 / 86400. * 0.8 + 0.2 } else { 1. };
    let s = grown * worm.scale;
    let side = if worm.left { -s } else { s };
    let base = [at[0], at[1] + 16.];
    let speed = if worm.dead { 0. } else { worm.speed.max(0.) };
    let ms = now.as_millis() as u64;
    let pulse = |period: u64, ms: u64| sin_pulse_by_ms(Duration::from_millis(ms), period as f32);
    let mut out = Vec::with_capacity(9);
    let mut both = |cell: [i32; 2], at: [f32; 2]| {
        out.push(Part { cell, at, line: false });
        out.push(Part { cell: [cell[0], cell[1] + 1], at, line: true });
    };
    let (mut x, mut y) = (base[0], base[1]);
    for i in 0..3_u64 {
        let n = i as f32;
        x = base[0];
        if worm.pose != Pose::Dance {
            x += ((n + 1.) * 5. - 16.) * side;
        }
        let mut column = i & 1;
        let mut lift = 0.;
        let mut wave = 0.;
        if speed > 0. {
            let period = ((800. / speed) as u64).max(1);
            let step = ms + i * 300;
            let stretched =
                if worm.pose == Pose::Crawl { step % period < period / 2 } else { step % 200 < 100 };
            if stretched {
                column = 1 - column;
            }
            wave = pulse(period, ms + i * (200. / speed) as u64);
            if worm.pose == Pose::Dance {
                x += wave * (n + 1.) * 1.5 * speed * side;
                lift = n * 8. * s;
            } else {
                lift = wave * 4. * speed * s;
            }
        }
        lift = lift.max(0.);
        match worm.pose {
            Pose::Rise => {
                lift = if i == 0 { 0. } else { lift * 0.5 } + n * 3. * s;
                x += wave * speed * s;
            }
            Pose::Fall => lift += (4. - n) * 3. * s,
            _ => {}
        }
        y = base[1] - lift;
        if worm.dead {
            y += if i == 0 { 16. } else { 20. } * s;
        }
        both([column as i32, 0], [x, y]);
    }
    let nod = pulse(1000, ms + 600);
    if worm.pose == Pose::Dance {
        x += nod * 2. * side;
        y = base[1] - 24. * s;
    } else {
        x = base[0] + 6. * side;
        y -= nod * 2. * s * speed + 4. * s;
        if worm.pose == Pose::Rise {
            y -= 2. * s;
            x += nod * speed * side;
        }
    }
    let face = if worm.dead {
        y -= 3. * s;
        [2, 2]
    } else if worm.sick {
        y += 2. * s;
        [6, 0]
    } else if worm.pose != Pose::Crawl {
        [3, 0]
    } else if worm.food >= FULL {
        [1, 2]
    } else if worm.water >= FULL {
        [4, 0]
    } else if worm.food < EMPTY {
        [7, 0]
    } else if worm.water < EMPTY {
        [0, 2]
    } else if worm.age > 0x13c680 {
        [3, 2]
    } else {
        [2, 0]
    };
    both(face, [x, y]);
    if worm.trim {
        out.push(Part { cell: [5, 3], at: [x, y], line: true });
    }
    (s, out)
}

/// `body` is the seed's colour. `forced` replaces both colours, for shadows and hurt fighters.
#[allow(clippy::too_many_arguments)]
pub fn draw(
    c: &mut Canvas,
    texture: &TextureData,
    camera: &Camera,
    worm: &Worm,
    at: [f32; 2],
    body: [u8; 4],
    forced: Option<[u8; 4]>,
    now: Duration,
) {
    let lines = if worm.dead { crate::avatar_render::color(DEAD_LINES) } else { [255; 4] };
    let body = if worm.dead { [255; 4] } else { body };
    let (scale, parts) = parts(worm, at, now);
    for part in parts {
        let sprite = Sprite {
            texture,
            size: [32.; 2],
            cell: part.cell,
            at: part.at,
            anchor: Anchor::Bottom,
            scale,
            tint: forced.unwrap_or(if part.line { lines } else { body }),
            angle: 0.,
            left: worm.left,
        };
        // Upside down: half a turn about the middle, mirrored back.
        let sprite = if worm.dead {
            let at = [part.at[0], part.at[1] - 16. * scale];
            Sprite { at, anchor: Anchor::Centre, angle: 180., left: !worm.left, ..sprite }
        } else {
            sprite
        };
        sprite.draw(c, camera);
    }
}
