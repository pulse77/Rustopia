// SPDX-License-Identifier: MIT
//! The emitters of a block that is hit or broken: the item switch inside
//! `AvatarRenderData::OnDamagedTile` (5.63 `1403bd030`) and `OnDestroyedTile` (`1403bf840`).
//! `weapon_feedback` has the older particles of the same two functions; [`damaged`] and
//! [`destroyed`] say whether those follow.
//!
//! Kinds and order were read in 5.43 and compared with the calls in 5.63: every `AddEmitter`
//! (`1409d1650`), `ToggleEmitter` (`1409d36a0`) and callback in `OnDamagedTile` is the same, and
//! `OnDestroyedTile` has the same calls in the same number.
//!
//! Left out: the render object of a worn item, which the original asks first (vtable +0x348 and
//! +0x388); the Celestial Dragon Charm's burst (0x214), whose picture depends on which dragon
//! punched; and items that are unused numbers in the 5.63 catalog (9544, 9546, 9550, 9552, 10018).

use crate::{
    avatar::Player,
    emotes::Rand,
    items::ItemDatabase,
    particle_v2::{Emit, Recipe, System},
    weapon_feedback::Struck,
};

const HAT: usize = 0;
const SHOES: usize = 3;
const FACE: usize = 4;
const HAND: usize = 5;
const BACK: usize = 6;
const HAIR: usize = 7;
const CHEST: usize = 8;

/// `m_charFlags`: the avatar is shown without its items' effects.
const PLAIN: u32 = 0x1_0000;
/// `m_charFlagsMay2019`: the hand item is in its special mode.
const SPECIAL_HAND: u32 = 1 << 18;
const PIRATE_FIRE: u32 = 1 << 12;
/// The tenth clothing value of the Ancient Shards.
const SHARDS: u16 = 9236;

/// Emitters of tiles use this in place of a net id, so they never meet those of avatars.
pub const TILE: i32 = -1;
const STAMPS: i32 = -3;

/// Who hits.
#[derive(Clone, Copy, Debug, Default)]
pub struct By {
    /// `Player::looks`.
    pub looks: [u16; 9],
    /// `m_punchType`, and the type the last punch really started with.
    pub punch: u8,
    pub started: u8,
    pub flags: u32,
    pub may_2019: u32,
    pub shards: bool,
    /// The crystal of the Radiant Doom Staff.
    pub crystal: Option<[f32; 2]>,
    /// `m_currentDragonIndex` of the Celestial Dragon Charm.
    pub dragon: i32,
    pub left: bool,
    /// The middle of the feet.
    pub feet: [f32; 2],
    /// Disguised as a block: no particles at all.
    pub quiet: bool,
}
impl By {
    pub fn of(player: &Player) -> Self {
        let looks = player.looks();
        let (flags, may_2019) = (player.state[0], player.body.may_2019);
        Self {
            looks,
            punch: player.extra.punch_type,
            started: started(player.extra.punch_type, &looks, flags, may_2019),
            flags,
            may_2019,
            shards: player.custom.other == SHARDS,
            dragon: player.custom.dragon.current,
            crystal: player.clothing_punches.staff.crystal(player.facing_left),
            left: player.facing_left,
            feet: [player.position[0] + player.size[0] * 0.5, player.position[1] + player.size[1]],
            quiet: player.extra.disguise != 0,
        }
    }
}

/// `m_LastOnPunchStartOverridePunchType`, as far as the cases below ask for it.
fn started(punch: u8, looks: &[u16; 9], flags: u32, may_2019: u32) -> u8 {
    let kind = if flags & PLAIN != 0 && !matches!(punch, 18 | 72) || may_2019 & 1 << 7 != 0 { 0 } else { punch };
    if may_2019 & SPECIAL_HAND == 0 {
        return kind;
    }
    match looks[HAND] {
        10952 => 207,
        10954 => 215,
        10956 => 213,
        10958 => 214,
        10960 => 212,
        _ => kind,
    }
}

/// An emitter, and the settings a caller changes after starting it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burst {
    pub emit: Emit,
    /// `m_particlesPerEmission`.
    pub count: Option<i32>,
    /// `m_particlesFrames`.
    pub cell: Option<[i32; 2]>,
    /// `m_lifeTime`: such an emitter belongs to the tile and stops when the tile breaks.
    pub lasts: Option<f32>,
}
impl From<Emit> for Burst {
    fn from(emit: Emit) -> Self {
        Self { emit, count: None, cell: None, lasts: None }
    }
}

/// What a hit starts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shown {
    pub bursts: Vec<Burst>,
    /// The older particles of `weapon_feedback` come too.
    pub older: bool,
}
impl Shown {
    fn one(&mut self, kind: u32, at: [f32; 2]) -> &mut Burst {
        self.bursts.push(Emit { sound: true, ..Emit::new(kind, at) }.into());
        let last = self.bursts.len() - 1;
        &mut self.bursts[last]
    }
    fn all(&mut self, kinds: &[u32], at: [f32; 2]) {
        for &kind in kinds {
            self.one(kind, at);
        }
    }
    /// The calls that ask for no sound.
    fn mute(&mut self, kinds: &[u32], at: [f32; 2]) {
        for &kind in kinds {
            self.one(kind, at).emit.sound = false;
        }
    }
    /// The calls that turn it a little and aim it at the tile.
    fn aimed(&mut self, kind: u32, at: [f32; 2]) -> &mut Burst {
        let burst = self.one(kind, at);
        (burst.emit.sound, burst.emit.angle, burst.emit.target) = (false, 0.3, at);
        burst
    }
    fn then_older(mut self) -> Self {
        self.older = true;
        self
    }
}

/// A Scimitar of light, of any colour.
fn scimitar(id: u16) -> bool {
    (9116..9123).contains(&id)
}

/// Kinds a hit starts on its own, by the punch type that started it. Everything else goes on.
fn shards_of(started: u8) -> &'static [u32] {
    match started {
        207 => &[0x305],
        215 => &[0x32d],
        213 => &[0x320],
        214 => &[0x327],
        212 => &[0x333],
        218 => &[0x342, 0x343],
        _ => &[],
    }
}

/// `OnDamagedTile`. `heals` is how many seconds the tile takes to heal.
pub fn damaged(by: &By, tile: &Struck, heals: f32, rand: &mut Rand) -> Shown {
    let mut s = Shown::default();
    if by.quiet {
        return s;
    }
    let (at, worn) = (tile.at, &by.looks);
    let (hand, plain) = (worn[HAND], by.flags & PLAIN != 0);
    s.all(shards_of(by.started), at);
    match (hand, by.started) {
        (9606, _) => {
            s.one(0x16f, at).count = Some(4);
            return s;
        }
        (10722, 196) => {
            s.all(&[0x2c8, 0x2ca, 0x2cb], at);
            return s;
        }
        (11120, 219) => {
            s.all(&[0x347, 0x349], at);
            return s;
        }
        _ => {}
    }
    if worn[CHEST] == 10246 && by.punch == 175 {
        let [x, y] = if (0..=2).contains(&by.dragon) { [by.dragon, 2] } else { [0; 2] };
        s.one(0x214, at).cell = Some([x + crate::emotes::Rand::default().int(0, 2), y]);
        return s;
    }
    if hand == 9738 && !plain {
        s.one(0x192, at).count = Some(1);
        return s;
    }
    if matches!(hand, 11440 | 11442) {
        let burst = s.one(0x3f8, at);
        (burst.emit.variant, burst.emit.target) = (hand.into(), at);
    }
    // The first of these that fits is the whole effect.
    let whole: &[u32] = if matches!(worn[HAIR], 9462 | 9464) {
        &[0x154]
    } else if hand == 6110 {
        &[0x40]
    } else if worn[CHEST] == 7192 {
        &[0x79]
    } else {
        &[]
    };
    if !whole.is_empty() {
        s.all(whole, at);
        return s;
    }
    if hand == 9410 {
        doomstaff(&mut s, by, at, rand);
        return s;
    }
    if hand == 7912 {
        return s.then_older();
    }
    if let Some(kind) = match hand {
        7044 => Some(0x68),
        7650 => Some(0xb1),
        8438 => Some(0xf6),
        8432 => Some(0xf8),
        8436 => Some(0xf7),
        8434 => Some(0xf9),
        _ => None,
    } {
        s.one(kind, at);
        return s;
    }
    if matches!(worn[FACE], 8816 | 8818 | 8820 | 8822) {
        return s.then_older();
    }
    if !weapon(&mut s, by, at, heals, rand) {
        return s;
    }
    if by.shards {
        s.one(0x137, at);
        return s;
    }
    if tile.pinata && tile.foreground == 10294 {
        s.mute(&[0x231], at);
        s.bursts.last_mut().expect("just added").emit.angle = 3.;
        return s;
    }
    s.then_older()
}

/// The long middle of `OnDamagedTile`. True when the ordinary effect of the tile follows.
fn weapon(s: &mut Shown, by: &By, at: [f32; 2], heals: f32, rand: &mut Rand) -> bool {
    let worn = &by.looks;
    let (hand, chest) = (worn[HAND], worn[CHEST]);
    if hand == 9716 {
        s.one(0x173, at);
        return true;
    }
    if by.started == 226 {
        s.one(0x382, at);
        s.one(0x384, at).lasts = Some(heals + 0.5);
        return false;
    }
    if by.started == 220 {
        s.one(0x351, at);
        return false;
    }
    if scimitar(hand) {
        s.one(0x11a, at);
        return true;
    }
    if chest == 11232 {
        s.one(0x37f, at);
        return true;
    }
    if hand == 11006 {
        s.one(0x30d, at);
        return true;
    }
    if chest == 9254 {
        s.one(0x132, at);
    } else if hand == 9194 {
        s.one(0x12d, at);
    } else if hand == 9342 {
        s.one(0x13f, at);
    } else if worn[HAT] == 9326 {
        let up = rand.int(-10, 10) as f32;
        let along = rand.int(-5, 5) as f32;
        s.one(0x141, [at[0] + along, at[1] + up]);
    } else if hand == 9340 && by.punch == 111 {
        // Its roses are older particles.
        s.older = true;
    } else if matches!(worn[FACE], 7402 | 7404) {
        s.mute(&[0xa1, 0xa1], at);
    } else if hand == 10694 {
        s.one(0x2ae, at);
    } else if matches!(worn[SHOES], 11306 | 11308) && by.started == 232 {
        s.one(0x3b6, at).emit.variant = worn[SHOES].into();
        return true;
    } else if worn[SHOES] == 11140 && by.started == 225 {
        s.all(&[0x37a, 0x379], at);
    } else if hand == 11084 {
        s.all(&[0x33e, 0x33f], at);
    } else if worn[HAT] == 11250 {
        s.one(0x38e, at);
    } else if hand == 9176 {
        s.one(0x12b, at);
    } else if chest == 9376 || hand == 10130 {
        if by.flags & PLAIN == 0 {
            s.one(0xa8, at);
        }
    } else {
        return punched(s, by, at);
    }
    false
}

/// The cases that only look at how the punch started.
fn punched(s: &mut Shown, by: &By, at: [f32; 2]) -> bool {
    match by.started {
        170 | 227 => {}
        174 => s.one(0x21a, at).emit.target = at,
        187 if by.may_2019 & PIRATE_FIRE != 0 => {
            s.aimed(0x270, at);
            s.aimed(0x270, at);
        }
        191 if by.looks[HAND] == 10676 => {
            s.aimed(0x298, at);
        }
        221 => s.all(&[0x361, 0x362], at),
        111 if by.looks[HAND] == 10680 => s.all(&[0x29e], at),
        197 => s.all(&[0x2d0, 0x2d1], at),
        198 => s.all(&[0x2db], at),
        199 => s.all(&[0x2f0], at),
        210 => {
            let water = s.one(0x315, at);
            (water.count, water.emit.angle) = (Some(10), 360.);
            s.one(0x316, at);
        }
        233 => {
            s.one(0x3bf, at);
            let splash = s.one(0x3be, at);
            (splash.count, splash.emit.angle) = (Some(10), 270.);
        }
        200 => s.all(&[0x2ed], at),
        205 => s.all(&[0x301], at),
        216 => {
            s.one(0x33a, at);
            return true;
        }
        _ => return true,
    }
    false
}

/// Five sparks between the staff that floats behind its bearer and the tile. (5.43
/// `140798020`).
fn doomstaff(s: &mut Shown, by: &By, at: [f32; 2], rand: &mut Rand) {
    let still = [by.feet[0] + if by.left { 46. } else { -46. }, by.feet[1] - 39.];
    let from = by.crystal.unwrap_or(still);
    let angle = (from[1] - at[1]).atan2(from[0] - at[0]).to_degrees().rem_euclid(360.);
    for _ in 0..5 {
        let y = rand.float(from[1], at[1]);
        let x = rand.float(from[0], at[0]);
        s.one(0x14d, [x, y]).emit.angle = angle;
    }
}

/// `OnDestroyedTile`. `colour` is the seed colour of the broken item, `sign` the zodiac sign of
/// the server's date (0 is Aries).
pub fn destroyed(by: &By, tile: &Struck, colour: Option<u32>, sign: i32, rand: &mut Rand) -> Shown {
    let mut s = Shown::default();
    if by.quiet || tile.foreground == 0 && tile.background == 0 {
        return s;
    }
    let (at, worn) = (tile.at, &by.looks);
    let (hand, chest) = (worn[HAND], worn[CHEST]);
    if hand == 10498 {
        return s.then_older();
    }
    if hand == 10722 && by.started == 196 {
        s.one(0x2cc, at);
        return s;
    }
    if matches!(hand, 11440 | 11442) {
        let burst = s.one(0x3f9, at);
        (burst.emit.variant, burst.emit.target) = (hand.into(), at);
    }
    if hand == 11120 && by.started == 219 {
        s.all(&[0x34a, 0x349], at);
        return s;
    }
    if hand == 6110 {
        s.all(&[0x4, 0x41, 0x42], at);
        return s;
    }
    if worn[HAT] == 11250 {
        s.one(0x38f, at);
    }
    let whole: &[u32] = if hand == 9738 && by.flags & PLAIN == 0 {
        &[0x192]
    } else if chest == 7192 {
        &[0x7a]
    } else if matches!(worn[FACE], 8816 | 8818 | 8820 | 8822) {
        return s.then_older();
    } else if hand == 7650 {
        &[0xb4, 0xb2, 0xb3]
    } else if hand == 10888 {
        &[0x2f0]
    } else if worn[HAT] == 9326 {
        &[0x141]
    } else if hand == 7044 {
        &[0x6b, 0x69, 0x6a]
    } else {
        &[]
    };
    if !whole.is_empty() {
        s.all(whole, at);
        return s;
    }
    if hand == 7406 || matches!(worn[FACE], 7402 | 7404) || worn[SHOES] == 9192 {
        s.one(0x90, at).emit.scale = 0.5;
        s.all(&[0x91, 0x92], at);
        return s;
    }
    if !broken_by_item(&mut s, by, at, sign) {
        return s;
    }
    ordinary(&mut s, by, tile, colour, rand);
    s
}

/// The middle of `OnDestroyedTile`. True when the ordinary effect follows.
fn broken_by_item(s: &mut Shown, by: &By, at: [f32; 2], sign: i32) -> bool {
    let worn = &by.looks;
    let (hand, chest) = (worn[HAND], worn[CHEST]);
    if worn[HAT] == 11116 && by.started == 220 {
        s.one(0x352, at);
        return true;
    }
    if hand == 11248 && by.started == 226 {
        s.one(0x382, at);
        return true;
    }
    if chest == 11324 && by.started == 235 {
        s.one(0x3d0, at);
        return true;
    }
    if matches!(worn[SHOES], 11306 | 11308) && by.started == 232 {
        s.one(0x3b7, at).emit.variant = worn[SHOES].into();
        return true;
    }
    match hand {
        7586 | 7940 => s.all(&[0xac, 0xad], at),
        11240 => {
            s.mute(&[0x389, 0x388], at);
            return true;
        }
        11710 => {
            s.mute(&[0x471], at);
            return true;
        }
        11312 => {
            s.one(0x3bc, at);
            return true;
        }
        11076 if by.started == 216 => {
            s.one(0x33a, at);
            return true;
        }
        _ if worn[HAT] == 10330 => s.mute(&[0x227], at),
        10442 => s.mute(&[0x256], at),
        9176 => s.all(&[0x12b], at),
        _ if scimitar(hand) => s.all(&[0x11b, 0x11c], at),
        _ if chest == 9254 => {
            // Its firework is an older particle.
            s.one(0x131, at);
            s.older = true;
        }
        8946 => s.all(&[0x10e], at),
        // The fruit and the sweets these throw are older particles.
        _ if worn[SHOES] == 7950 || worn[HAT] == 8372 => s.older = true,
        11158 => {
            s.aimed(0x363, at).cell = Some([sign * 4 % 16 + 3, sign / 4 + 7]);
        }
        10676 => {
            for kind in [0x29b, 0x299, 0x29a] {
                s.aimed(kind, at);
            }
        }
        10694 => s.all(&[0x2af, 0x2b0], at),
        _ if worn[BACK] == 10754 => {
            s.mute(&[0x2d2], at);
            s.bursts.last_mut().expect("just added").emit.angle = if by.left { -1. } else { 1. };
        }
        10952 => s.all(&[0x338, 0x337], at),
        10956 => s.all(&[0x321, 0x322], at),
        10954 => s.all(&[0x32e, 0x32f], at),
        10958 => s.all(&[0x328, 0x329], at),
        10960 => s.all(&[0x334, 0x335], at),
        11118 => s.all(&[0x344, 0x345], at),
        _ => {
            let kind = match (hand, worn[BACK], worn[FACE]) {
                (11284, ..) => Some(0x391),
                (_, 11458, _) => Some(0x408),
                (.., 11142) => Some(0x36e),
                _ => None,
            };
            if let Some(kind) = kind {
                s.one(kind, at);
            }
            return true;
        }
    }
    false
}

/// The end of `OnDestroyedTile`: the older particles, and the emitters that come with them.
fn ordinary(s: &mut Shown, by: &By, tile: &Struck, colour: Option<u32>, rand: &mut Rand) {
    let hand = by.looks[HAND];
    if by.started == 170 && !matches!(hand, 6312 | 7912) {
        // The Dangerous Pet Llama leaves nothing; `weapon_feedback` only knows its hit.
        return;
    }
    s.older = true;
    if matches!(hand, 6312 | 7912) {
        return;
    }
    if tile.pinata {
        if tile.foreground == 10294 {
            for _ in 0..8 {
                s.mute(&[0x231], tile.at);
                s.bursts.last_mut().expect("just added").emit.angle = 3.;
            }
        }
    } else if hand == 4840
        && let Some(colour) = colour
    {
        for _ in 0..6 {
            let y = tile.at[1] + rand.float(-4., 4.);
            let x = tile.at[0] + rand.float(-4., 4.);
            s.one(0x5, [x, y]).emit.tint = tint(colour);
        }
    }
    if by.shards {
        s.one(0x137, tile.at);
    }
}

/// A seed colour as a tint. Its lowest byte is the opacity, then red, green and blue.
pub fn tint(colour: u32) -> [f32; 3] {
    [8, 16, 24].map(|shift| (colour >> shift & 0xff) as f32 / 255.)
}

/// `ZodiacCalendar::ParseZodiacDate` (5.43 `1406b9c80`).
pub fn zodiac(month: u32, day: u32) -> i32 {
    // The last day of the sign that the month starts in.
    let last = match month {
        1 | 4 => 19,
        2 => 18,
        3 | 5 | 6 => 20,
        7..=10 => 22,
        11 | 12 => 21,
        _ => return 0,
    };
    ((month as i32 + 8) % 12 + i32::from(day > last)) % 12
}

/// The seed colour of what stood in the tile.
pub fn colour_of(items: &ItemDatabase, tile: &Struck) -> Option<u32> {
    let id = if tile.foreground != 0 { tile.foreground } else { tile.background };
    items.records.get(usize::from(id) + 1).map(|seed| seed.seed_color)
}
/// `Tile::GetItemIDThatWillTakeDamage`, and how long that takes to heal.
pub fn heals(items: &ItemDatabase, tile: &Struck) -> f32 {
    let id = if tile.foreground != 0 { tile.foreground } else { tile.background };
    items.records.get(usize::from(id)).map_or(0., |item| item.reset_time as f32)
}

/// Emitters that stay on a damaged tile until it heals or breaks.
#[derive(Clone, Debug, Default)]
pub struct Stamps {
    pub rand: Rand,
    list: Vec<Stamp>,
    next: u32,
}
#[derive(Clone, Copy, Debug)]
struct Stamp {
    slot: u32,
    emit: Emit,
    left: f32,
}
/// More than a player can keep alive by punching.
const MOST: usize = 256;

impl Stamps {
    /// Starts what a hit shows. `broken` also ends the stamps of the tile at `at`.
    pub fn show(&mut self, system: &mut System, shown: &Shown, at: [f32; 2], broken: bool) {
        if broken {
            self.list.retain(|stamp| stamp.emit.at != at);
        }
        for burst in &shown.bursts {
            match burst.lasts {
                Some(left) if self.list.len() < MOST => {
                    self.next = self.next.wrapping_add(1);
                    self.list.push(Stamp { slot: self.next, emit: burst.emit, left });
                }
                Some(_) => {}
                None => send(system, burst),
            }
        }
    }
    pub fn tick(&mut self, system: &mut System, dt: f32) {
        self.list.retain_mut(|stamp| {
            stamp.left -= dt;
            stamp.left > 0.
        });
        for stamp in &self.list {
            system.hold((STAMPS, stamp.slot), stamp.emit);
        }
    }
}

fn send(system: &mut System, burst: &Burst) {
    let &Burst { emit, count, cell, .. } = burst;
    if count.is_none() && cell.is_none() {
        system.add(emit);
        return;
    }
    let recipe = Recipe {
        emitter: Box::new(move |vars, _| {
            vars.particles_per_emission = count.unwrap_or(vars.particles_per_emission);
            vars.particles_frames = cell.unwrap_or(vars.particles_frames);
        }),
        ..Recipe::new(emit.kind)
    };
    system.add_recipe(&std::sync::Arc::new(recipe), emit);
}

#[cfg(test)]
#[path = "tile_hit_effects_tests.rs"]
mod tests;
