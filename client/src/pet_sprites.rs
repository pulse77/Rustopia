//! More pets drawn by an AvatarRenderObject of their own, with rules that do not fit the table of
//! `pet_objects`: when they turn, where the cells lie and where the twin hat puts the second pet.
//! All of it is 5.43 (the `RenderPet` bodies), unverified in 5.63, except the sheets' names and the
//! Celestial Hound's glow cell (5.63 141a5c890). What the Replicator (clouds) and the Avocado
//! (angry punches) leave in the world besides the pet is not made.
use super::{
    Owner, Pet, distance,
    objects::{self, Cells, HAND_PUNCH, HOUND},
};

/// One sprite, bottom centre at `at`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub cell: [i32; 2],
    pub at: [f32; 2],
    pub left: bool,
    pub alpha: f32,
    /// Turned, bounced and coloured like an ordinary pet.
    pub plain: bool,
}

const GUZZLER: u16 = 11990;
const SPIRIT: u16 = 7192;
const NEWS_VAN: u16 = 11000;
const GROWBY: u16 = 11534;
const BUTLER: u16 = 10128;
const GOOSE: u16 = 10506;
pub(super) const PIRATE_SHIP: u16 = 10618;
const PARROT: u16 = 12178;
const SHAMROCK: u16 = 13326;
const SEAL: u16 = 12876;
const REPLICATOR: u16 = 12850;
const AVOCADO: u16 = 13426;
const MANTA_RAY: u16 = 12232;
const PUNCHING_GHOST: u16 = 12288;
const WASP: u16 = 11284;
const AURORA: u16 = 13220;
const PINEAPPLE: u16 = 9654;
const CAPUCHIN: u16 = 10064;
const LEGENDARY_OWL: u16 = 11142;
const OTHERS: [u16; 15] = [
    LEGENDARY_OWL,
    GUZZLER,
    SPIRIT,
    PIRATE_SHIP,
    PARROT,
    SHAMROCK,
    SEAL,
    REPLICATOR,
    AVOCADO,
    MANTA_RAY,
    PUNCHING_GHOST,
    WASP,
    AURORA,
    PINEAPPLE,
    CAPUCHIN,
];

/// Pets that run beside their owner and turn with them while they move or punch.
struct Runner {
    items: &'static [u16],
    idle: Cells,
    /// Seconds at rest before `idle` starts.
    wait: f32,
    walk: Cells,
    /// Rising, falling.
    air: [i32; 2],
    punch: Cells,
    /// The second pet follows as an ordinary one does, or else stands on the owner's other side.
    follows: bool,
}
const VAN_IDLE: &[i32] = &[0, 1, 2, 2, 2, 2, 1, 0, 0, 0];
const SPACE_IDLE: &[i32] = &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 0, 0, 0, 0, 0];
const GROWBY_IDLE: &[i32] =
    &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const MUTANT_IDLE: &[i32] = &[
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 2, 2, 2, 2,
    2, 2, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1,
];
const BUTLER_IDLE: &[i32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 106, 107, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0,
];
const GOOSE_IDLE: &[i32] =
    &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2];
const GUZZLER_IDLE: &[i32] = &[0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0];

const GUZZLER_WALK: [&[i32]; 4] = [&[0], &[1], &[0], &[2]];

const fn runner(items: &'static [u16], idle: &'static [i32], walk: &'static [i32], punch: &'static [i32]) -> Runner {
    Runner {
        items,
        idle: Cells(0, idle, 100),
        wait: 0.,
        walk: Cells(0, walk, 100),
        air: [6, 7],
        punch: Cells(0, punch, 100),
        follows: true,
    }
}
static RUNNERS: [Runner; 7] = [
    runner(&[NEWS_VAN], VAN_IDLE, &[3, 4], &[100, 101]),
    runner(&[10994], SPACE_IDLE, &[3, 5, 4, 5], &[100, 0]),
    runner(&[10996], &[0, 1, 2, 2, 2, 2, 1, 0], &[3, 5, 4], &[100]),
    runner(&[GROWBY], GROWBY_IDLE, &[3, 5, 4, 5], &[100]),
    Runner { follows: false, ..runner(&[11078, 11080, 11082], MUTANT_IDLE, &[3, 4, 5], &[100]) },
    Runner {
        items: &[BUTLER],
        idle: Cells(0, BUTLER_IDLE, 100),
        wait: 1.,
        walk: Cells(0, &[100, 101, 102], 200),
        air: [103, 104],
        punch: Cells(0, &[0, 105], 200),
        follows: false,
    },
    Runner { wait: 3., follows: false, ..runner(&[GOOSE], GOOSE_IDLE, &[3, 4, 5], &[100]) },
];

/// How the pet, or its owner for the second pet, moves.
#[derive(Clone, Copy)]
struct Gait {
    speed: [f32; 2],
    grounded: bool,
    /// Seconds at rest.
    calm: f32,
}
impl Gait {
    fn of(pet: &Pet) -> Self {
        let step = pet.steps[0];
        Self { speed: step.speed, grounded: step.grounded, calm: pet.calm[0] }
    }
    /// The second pet goes by its owner now, not twenty steps ago.
    fn second(pet: &Pet, owner: &Owner) -> Self {
        let x = if pet.item == GOOSE { pet.steps[0].speed[0] } else { owner.speed[0] };
        Self { speed: [x, owner.speed[1]], grounded: owner.grounded, calm: pet.calm[1] }
    }
    /// The Goose alone goes by its speed in the air.
    fn flies(&self, item: u16) -> bool {
        if item == GOOSE { self.speed[1] != 0. } else { !self.grounded }
    }
    fn runs(&self, item: u16) -> bool {
        !self.flies(item) && if item == GOOSE { self.speed[0] != 0. } else { self.speed[0].abs() >= 0.1 }
    }
}
impl Runner {
    fn of(item: u16) -> Option<&'static Self> {
        RUNNERS.iter().find(|r| r.items.contains(&item))
    }
    fn cell(&self, item: u16, owner: &Owner, gait: Gait, ms: u64) -> [i32; 2] {
        let row = self.idle.0;
        if punches(item, owner) {
            self.punch.at(ms)
        } else if gait.flies(item) {
            let x = self.air[usize::from(gait.speed[1] >= 0.)];
            [x % 100, row + x / 100]
        } else if gait.runs(item) {
            self.walk.at(ms)
        } else if gait.calm < self.wait {
            [0, row]
        } else {
            self.idle.at(ms)
        }
    }
}
fn punches(item: u16, owner: &Owner) -> bool {
    owner.punch.is_some() && (item != GROWBY || owner.punch_type == HAND_PUNCH)
}

pub(super) fn knows(item: u16) -> bool {
    objects::of(item).is_some() || Runner::of(item).is_some() || OTHERS.contains(&item)
}
/// The sheet of a pet whose item names something else, and the size of a sheet's cells.
pub(super) fn sheet(item: u16) -> (Option<&'static str>, f32) {
    match item {
        NEWS_VAN => (Some("game/pets/p_tvan.rttex"), 32.),
        WASP => (Some("game/pets/p_pows.rttex"), 32.),
        MANTA_RAY => (Some("game/tf_page1.rttex"), 64.),
        LEGENDARY_OWL => (Some("game/ld_lolw.rttex"), 64.),
        _ => (None, 32.),
    }
}

/// Whether drawing it makes it face as its owner does for a while (`ForceFacing`, 0.2 s).
pub(super) fn turns(pet: &Pet, owner: &Owner) -> bool {
    match pet.item {
        PIRATE_SHIP | PINEAPPLE => owner.punch.is_some(),
        CAPUCHIN => owner.punch.is_some() || pet.idle_time <= 5. && owner.speed[1] == 0. && owner.speed[0] != 0.,
        item => Runner::of(item).is_some() && (punches(item, owner) || Gait::of(pet).runs(item)),
    }
}
/// Whether the pet, and its second, count as being at rest.
pub(super) fn rests(pet: &Pet, owner: &Owner) -> [bool; 2] {
    let busy = if pet.item == GOOSE { !owner.resting || owner.asleep } else { owner.punch.is_some() };
    [Gait::of(pet), Gait::second(pet, owner)].map(|g| {
        let still = if pet.item == BUTLER { !g.flies(BUTLER) && !g.runs(BUTLER) } else { g.speed == [0.; 2] };
        !busy && still
    })
}

/// Everything to draw, back to front. Empty for a pet this module does not know.
pub(super) fn parts(pet: &Pet, owner: &Owner, ms: u64) -> Vec<Part> {
    let part = |cell, at, left| Part { cell, at, left, alpha: 1., plain: false };
    if let Some(object) = objects::of(pet.item) {
        let (cell, left) = object.look(pet, owner, ms);
        let pets = std::iter::once(pet.pos).chain(pet.twin.filter(|_| object.has_twin()));
        let pets = pets.map(|at| Part { plain: object.plain(), ..part(cell, at, left) });
        if pet.item != HOUND {
            return pets.collect();
        }
        let alpha = if owner.punch.is_some() { 0. } else { glow(pet.calm[0]) };
        return pets.flat_map(|p| [p, Part { cell: [10, 14], alpha, ..p }]).collect();
    }
    if let Some(runner) = Runner::of(pet.item) {
        let left = if turns(pet, owner) { owner.left } else { pet.face_step() };
        let at = [pet.pos[0] + offset(pet, owner), pet.pos[1]];
        let second = pet.twin.map(|twin| {
            let at = if runner.follows { twin } else { beside(at[0], owner) };
            part(runner.cell(pet.item, owner, Gait::second(pet, owner), ms), at, owner.left)
        });
        let first = part(runner.cell(pet.item, owner, Gait::of(pet), ms), at, left);
        return std::iter::once(first).chain(second).collect();
    }
    let Some((cells, left)) = other(pet, owner) else { return Vec::new() };
    let plain = matches!(pet.item, GUZZLER | SPIRIT);
    let alpha = if pet.item == SPIRIT { ((distance(pet.pos, owner.feet) - 28.) / 9.).clamp(0., 1.) } else { 1. };
    let first = Part { plain, alpha, ..part(cells.at(ms), pet.pos, left) };
    let [x, y] = pet.pos;
    let (at, twin) = match pet.item {
        PIRATE_SHIP => {
            let twin = Part { left: pet.left, ..first };
            ([x + offset(pet, owner), y], Some(Part { at: [x + 4. * offset(pet, owner), y], ..twin }))
        }
        MANTA_RAY | PUNCHING_GHOST => (pet.pos, None),
        AURORA => (pet.pos, Some(Part { at: [x + 28., y], ..first })),
        PINEAPPLE => (pet.pos, Some(Part { at: [x - 32. * owner.dir(), y], ..first })),
        CAPUCHIN => (pet.pos, Some(Part { at: beside(x, owner), ..first })),
        _ => (pet.pos, pet.twin.map(|at| Part { at, ..first })),
    };
    std::iter::once(Part { at, ..first }).chain(twin.filter(|_| pet.twin.is_some())).collect()
}
/// `GetOffsetFromPlayer`: eight pixels toward the pet's back.
fn offset(pet: &Pet, owner: &Owner) -> f32 {
    let passed = pet.vel == [0.; 2] && owner.feet[0] > pet.pos[0];
    if pet.left && !passed { 8. } else { -8. }
}
fn beside(x: f32, owner: &Owner) -> [f32; 2] {
    [x + 16. * owner.dir(), owner.feet[1]]
}
/// How bright the Celestial Hound's marks are after this many seconds of rest.
fn glow(calm: f32) -> f32 {
    match (calm / 5.).fract() {
        _ if calm <= 0. => 0.,
        t if t < 0.2 => t / 0.2,
        t if t < 0.6 => 1.,
        t if t < 0.8 => (0.8 - t) / 0.2,
        _ => 0.,
    }
}

/// Cells and mirroring of the pets that share no rule.
fn other(pet: &Pet, owner: &Owner) -> Option<(Cells, bool)> {
    let step = pet.steps[0];
    let [vx, vy] = step.speed;
    let punch = owner.punch.map(|(at, _)| at);
    // `IsItemPunch`, for the items that name a punch of their own and for the others.
    let own = punch.filter(|_| owner.punch_type == HAND_PUNCH);
    let bare = punch.filter(|_| owner.punch_type == 0);
    let toward = |target: Option<[f32; 2]>, or: bool| target.map_or(or, |at| at[0] < pet.pos[0]);
    let punching = punch.is_some();
    let air = |row: i32, up: &'static [i32], down: &'static [i32], ms| Cells(row, if vy < 0. { up } else { down }, ms);
    Some(match pet.item {
        GUZZLER => {
            let cells = if punching {
                Cells(0, &[5], 200)
            } else if !step.grounded {
                air(0, &[3], &[4], 200)
            } else if vx.abs() < 0.1 {
                Cells(0, GUZZLER_IDLE, 200)
            } else {
                Cells(0, GUZZLER_WALK[(pet.tick / 0.1) as usize & 3], 200)
            };
            (cells, pet.face_step())
        }
        SPIRIT => (Cells(0, &[0], 1), pet.left),
        // `LegendaryOwlRenderObject::GetCurrentAnimation`, 5.43 1408665b0.
        LEGENDARY_OWL => {
            let row = if punching { 3 } else { 1 + i32::from(vx.abs() > 0.1) };
            (Cells(row, &[0, 1, 2, 3], 100), step.left)
        }
        PIRATE_SHIP if punching => (Cells(0, &[3, 4], 200), owner.left),
        PIRATE_SHIP => (Cells(0, &[0, 1, 2], 200), pet.face_step()),
        PARROT => {
            let cells = if punching {
                Cells(0, &[100], 200)
            } else if vy != 0. {
                air(0, &[6], &[7], 200)
            } else if vx != 0. {
                Cells(0, &[3, 4, 5], 200)
            } else {
                Cells(0, &[0, 1, 2], 200)
            };
            (cells, toward(bare, owner.left))
        }
        SHAMROCK => {
            let ms = if owner.resting && !owner.asleep { 200 } else { 100 };
            let cells = if punching {
                Cells(17, &[14, 15], ms)
            } else if !step.grounded && vy != 0. {
                air(17, &[11], &[12, 13], ms)
            } else if step.grounded && vx != 0. {
                Cells(17, &[5, 6, 7, 8, 9, 10], ms)
            } else {
                Cells(17, &[1, 2, 3, 4], ms)
            };
            (cells, toward(punch, owner.left))
        }
        SEAL => {
            let cells = if punching {
                Cells(13, &[12], 100)
            } else if vy != 0. {
                air(13, &[10], &[11], 100)
            } else if vx != 0. {
                Cells(13, &[4, 5, 6], 150)
            } else if owner.talking {
                Cells(13, &[7, 8, 9], 100)
            } else {
                Cells(13, &[0, 1, 2, 3], 100)
            };
            (cells, toward(bare, owner.left))
        }
        REPLICATOR => {
            const PUNCH: &[i32] = &[5, 5, 5, 5, 4, 6, 6, 6, 6, 4, 7, 7, 7, 7, 4, 8, 8, 8, 8, 4];
            let cells = if punching { Cells(12, PUNCH, 100) } else { Cells(12, &[0, 1, 2, 3], 100) };
            (cells, toward(own, owner.left))
        }
        AVOCADO => {
            let cells = if punching {
                Cells(20, &[7], 100)
            } else if vy != 0. {
                air(20, &[5], &[6], 100)
            } else if vx != 0. {
                Cells(20, &[2, 3, 4, 3], 100)
            } else {
                Cells(20, &[0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1], 100)
            };
            (cells, toward(bare, owner.left))
        }
        MANTA_RAY | PUNCHING_GHOST => {
            let (idle, walk, hit) = if pet.item == MANTA_RAY {
                let walk = Cells(15, &[5, 6, 7, 8, 9, 10], 100);
                (Cells(15, &[0, 1, 2, 3, 4], 200), walk, Cells(15, &[11, 12, 13, 14, 15], 100))
            } else {
                (Cells(5, &[0, 1, 2], 100), Cells(5, &[3, 4, 5], 200), Cells(5, &[6, 7, 8], 100))
            };
            let cells = if punching {
                hit
            } else if owner.speed != [0.; 2] {
                walk
            } else {
                idle
            };
            (cells, toward(if pet.item == MANTA_RAY { bare } else { punch }, pet.left))
        }
        WASP => {
            let stings = punch.filter(|_| owner.punch_type == 229);
            let cells = if stings.is_some() { Cells(0, &[3, 4], 100) } else { Cells(0, &[0, 1, 2], 50) };
            (cells, toward(stings, pet.left))
        }
        AURORA => (Cells(17, &[0], 1), toward(punch, pet.left)),
        PINEAPPLE if punching => (Cells(0, &[3], 200), owner.left),
        PINEAPPLE => (Cells(0, &[0, 1, 2], 200), pet.left),
        CAPUCHIN => {
            let cells = if punching {
                Cells(0, &[0, 100], 200)
            } else if pet.idle_time > 7. {
                Cells(0, &[101, 102], 200)
            } else if pet.idle_time > 5. {
                Cells(0, &[0, 1, 2], 200)
            } else if owner.speed[1] != 0. {
                Cells(0, if owner.speed[1] > 0. { &[6] } else { &[7] }, 200)
            } else if owner.speed[0] != 0. {
                Cells(0, &[3, 4, 5], 200)
            } else {
                Cells(0, &[0], 200)
            };
            (cells, if turns(pet, owner) { owner.left } else { pet.left })
        }
        _ => return None,
    })
}

#[cfg(test)]
#[path = "pet_sprites_tests.rs"]
mod tests;
