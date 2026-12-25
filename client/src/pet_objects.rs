//! Pets drawn by an AvatarRenderObject of their own that only picks cells of a 32x32 sheet.
//! The rules are the 5.43 `Update` and `RenderPet` bodies. Cell tables of eight of them were also
//! found in the 5.63 image (Growmlin 14152ae20 and 14152ae48, Noodles Loaf 14152b028, Toad King
//! 14156b448, Rabbit Tutu 14156b790, Chorizo 14156b6b0, Sgt Stubby 14154c6c0, Porcupineapple
//! 14156b860 and 14156b880, Royal Guard 14154bf80). The jump and fall cells of the German Shepherd
//! (141a5c4a8), Teacup (141a5c200), Pidgeon (141a5c1f0) and Celestial Hound (141a5c880) were read
//! in 5.63 too, and the Shepherd's RenderPet 140223b80 does the same there. The rest is 5.43 only,
//! unverified in 5.63.
use super::{Owner, Pet, length};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    /// Faces like its owner, or towards the punch.
    Mirror,
    /// Goes by the delayed step's ground, then by its speed.
    Grounded,
    /// Turns, bounces and is tinted like an ordinary pet.
    Plain,
}
/// Cells of one row, and how long each shows in milliseconds.
#[derive(Clone, Copy)]
pub(super) struct Cells(pub(super) i32, pub(super) &'static [i32], pub(super) u64);
impl Cells {
    /// The cell at this time. 100 and more are cells of the next row.
    pub(super) fn at(&self, ms: u64) -> [i32; 2] {
        let Self(row, xs, period) = *self;
        let x = xs[(ms / period) as usize % xs.len()];
        [x % 100, row + x / 100]
    }
}
pub struct Object {
    item: u16,
    kind: Kind,
    idle: Cells,
    walk: Cells,
    /// Rising, falling.
    air: [[i32; 2]; 2],
    punch: Cells,
}
const BLINK: &[i32] = &[0, 1, 2, 0, 1, 2, 0, 1, 2, 0, 1, 2, 0, 1, 2, 3, 4, 5, 4, 5, 4, 5, 4, 5, 3];
const GROWMLIN: &[i32] = &[
    10, 11, 12, 13, 14, 15, 16, 17, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 10, 11, 12, 13,
    14, 15, 16, 17,
];
const NOODLES: &[i32] = &[0, 1, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 1, 0, 0, 0, 0, 0, 1, 2, 1, 0, 0, 0, 0];
const RABBIT: &[i32] = &[2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 4, 5, 0, 0, 2, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const TOAD: &[i32] = &[0, 1, 2, 0, 1, 2, 0, 1, 3, 4, 5, 0, 1, 2, 0, 1, 2, 0, 1, 2];
const PORCUPINE: &[i32] = &[
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 4, 5, 5, 5, 5, 5, 5, 5, 5, 4, 3,
];
const TEACUP: &[i32] = &[0, 0, 0, 0, 0, 0, 0, 0, 0, 1];
const PONTIANAK: &[i32] = &[0, 1, 2, 3, 4, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 0, 1, 2, 3, 4];
const SNOW_CONE: u16 = 11460;
const EDISON: u16 = 11764;
/// The one without a second pet for the twin hat.
const NOODLES_LOAF: u16 = 12372;
/// `PUNCH_TYPE_AVRO_DEFINED_HAND`, the only punch that turns the Snow Cone Pet.
pub(super) const HAND_PUNCH: u8 = 237;
/// Its glow lies over it; see `pet_sprites`.
pub(super) const HOUND: u16 = 13066;

const fn series(item: u16, kind: Kind, row: i32, idle: (&'static [i32], u64), [walk, punch]: [u64; 2]) -> Object {
    let hits: &'static [i32] = if matches!(kind, Kind::Plain) { &[11, 12] } else { &[11] };
    Object {
        item,
        kind,
        idle: Cells(row, idle.0, idle.1),
        walk: Cells(row, &[6, 7, 8], walk),
        air: [[9, row], [10, row]],
        punch: Cells(row, hits, punch),
    }
}
const fn small(item: u16, idle: &'static [i32], punch: &'static [i32]) -> Object {
    Object {
        item,
        kind: Kind::Mirror,
        idle: Cells(0, idle, 200),
        walk: Cells(0, &[3, 4, 5], 200),
        air: [[6, 0], [7, 0]],
        punch: Cells(1, punch, 200),
    }
}
type Strip = (&'static [i32], u64);
/// One that turns and bounces like an ordinary pet. `air` is its rising cell; falling is the next.
const fn plain(item: u16, row: i32, idle: Strip, walk: Strip, air: i32, punch: Strip) -> Object {
    Object {
        item,
        kind: Kind::Plain,
        idle: Cells(row, idle.0, idle.1),
        walk: Cells(row, walk.0, walk.1),
        air: [[air, row], [air + 1, row]],
        punch: Cells(row, punch.0, punch.1),
    }
}
static OBJECTS: [Object; 17] = [
    small(SNOW_CONE, &[0, 1, 2], &[0]),
    small(EDISON, &[0, 0, 1, 2, 2, 1], &[0, 1]),
    small(11788, &[0, 1, 0, 2], &[0, 1]),
    Object {
        item: 12284,
        kind: Kind::Mirror,
        idle: Cells(2, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 1], 300),
        walk: Cells(2, &[2, 3], 200),
        air: [[4, 2], [5, 2]],
        punch: Cells(2, &[6, 7, 8], 200),
    },
    Object {
        item: NOODLES_LOAF,
        kind: Kind::Grounded,
        idle: Cells(8, NOODLES, 200),
        walk: Cells(8, &[3, 4, 5], 100),
        air: [[6, 8], [7, 8]],
        punch: Cells(8, &[8], 100),
    },
    Object {
        item: 12416,
        kind: Kind::Grounded,
        idle: Cells(0, GROWMLIN, 100),
        walk: Cells(1, &[8, 9, 10], 200),
        air: [[11, 1], [12, 1]],
        punch: Cells(1, &[13, 14, 15, 16, 17, 18], 200),
    },
    series(12382, Kind::Grounded, 9, (TOAD, 300), [150; 2]),
    series(13374, Kind::Grounded, 18, (RABBIT, 150), [150; 2]),
    series(13168, Kind::Plain, 16, (BLINK, 200), [200, 100]),
    series(13402, Kind::Plain, 19, (BLINK, 200), [200, 100]),
    series(13496, Kind::Plain, 21, (PORCUPINE, 200), [200, 100]),
    plain(12282, 0, (&[0, 1, 2], 200), (&[3, 4, 5], 200), 6, (&[8, 9], 200)),
    plain(12280, 1, (TEACUP, 250), (&[2, 3, 4], 100), 5, (&[7], 100)),
    plain(12290, 4, (TEACUP, 100), (&[2, 3], 200), 4, (&[6], 100)),
    plain(12656, 11, (PONTIANAK, 200), (&[11, 12, 13], 200), 14, (&[16, 17, 18, 19], 200)),
    plain(12286, 3, (&[0, 1, 2, 3], 100), (&[4, 5], 200), 6, (&[8, 9], 100)),
    plain(HOUND, 14, (&[0, 1, 2], 150), (&[3, 4, 5], 200), 6, (&[8, 9], 200)),
];
pub fn of(item: u16) -> Option<&'static Object> {
    OBJECTS.iter().find(|o| o.item == item)
}

impl Object {
    pub fn plain(&self) -> bool {
        self.kind == Kind::Plain
    }
    pub fn has_twin(&self) -> bool {
        self.item != NOODLES_LOAF
    }
    /// The cell to show, and whether it is mirrored.
    pub fn look(&self, pet: &Pet, owner: &Owner, ms: u64) -> ([i32; 2], bool) {
        let step = pet.steps[0];
        let hand = self.item != SNOW_CONE || owner.punch_type == HAND_PUNCH;
        let punch = owner.punch.filter(|_| hand).map(|(at, _)| at);
        let left = match (self.kind, punch) {
            (Kind::Plain, _) => pet.face_step(),
            (_, Some(at)) => at[0] < pet.pos[0],
            (Kind::Mirror, _) => owner.left,
            (Kind::Grounded, _) => step.left,
        };
        // The Snow Cone Pet alone goes by its owner's speed now, not twenty steps ago.
        let speed = if self.item == SNOW_CONE { owner.speed } else { step.speed };
        let still = match self.kind {
            Kind::Mirror => speed[0] == 0.,
            Kind::Grounded => length(speed) == 0.,
            Kind::Plain => speed[0].abs() <= 0.01,
        };
        let airborne = if self.kind == Kind::Grounded { !step.grounded } else { speed[1] != 0. };
        let cells = if punch.is_some() {
            self.punch
        } else if airborne {
            return (self.air[usize::from(speed[1] >= 0.)], left);
        } else if !still {
            self.walk
        } else if self.item == EDISON && pet.idle_time >= 5. {
            // After five seconds it plays its other row once and stays on the last cell.
            let index = ((pet.idle_time - 5.) * 10.) as i32;
            return ([2 + index.min(5), 1], left);
        } else {
            self.idle
        };
        (cells.at(ms), left)
    }
}
