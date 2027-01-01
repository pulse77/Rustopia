// SPDX-License-Identifier: MIT
//! The ParticleV2 emitters of punches: everything `AvatarRenderData::OnPunchStart` (5.63
//! `1403c42d0`) hands to AddEmitter (`1409d1650`) or `EmitPunchParticle`, and what `UpdatePunch`
//! (`1403e78b0`) adds while the punch lasts. The older particles, sounds and poses are in
//! `weapon_punch` and `punch_effects`.
//!
//! [`TABLE`] holds the punch types that only place emitters; [`special`] and the functions after
//! it hold the ones that compute something. Kinds, offsets and frames were compared with the
//! 5.63 code of every case (dispatch tables `1403d5f0c` and `1403d5d10`, types 1 to 248), and
//! so were the callbacks that place the kinds of types 213, 218, 222, 227, 229, 231, 233 and 235
//! (`1403f38f0` to `1403f4330`). Where the shoes of types 225 and 232 hold their guns, and the
//! helpers `EmitPunchParticles_*`, are 5.43 only, unverified in 5.63. Nothing here was compared
//! with the running game.
use crate::{
    avatar::Player,
    emotes::Rand,
    items::ItemDatabase,
    particle_v2::Emit,
    punch_effects::{Body, bearing, near, step},
};
use std::f32::consts::TAU;

const HAT: usize = 0;
const SHIRT: usize = 1;
const SHOES: usize = 3;
const FACE: usize = 4;
const HAND: usize = 5;
const BACK: usize = 6;
const HAIR: usize = 7;
const CHEST: usize = 8;

const MUSIC: u8 = 18;
const HONOR_GUARD: u8 = 85;
const PUNCHING_HAIR: u8 = 151;
const DAYLIGHT_DRAGON: u8 = 175;
const FOX_SPIRIT: u8 = 183;
const PINEAPPLE_PIZZA: u8 = 199;
const PET_LASER: u8 = 144;

const GOLEM_STONES: u16 = 0x273c;
const ALL_SEEKER: u16 = 0x2526;
const EMERALD_DAGGERS: u16 = 0x2538;
/// `IsWinterBotSet`: shirt, trousers, shoes, hand and back.
const WINTER_BOT: [(usize, u16); 5] = [(1, 0x23da), (2, 0x23dc), (3, 0x23d6), (5, 0x23d8), (6, 0x23d4)];

/// The first slot number of emitters this file keeps running.
const SLOT: u32 = u32::MAX - 15;

/// How long bursts go on after the start of a punch.
const BURST: f32 = 0.2;

/// What a player's punches remember from one to the next.
#[derive(Clone, Debug, Default)]
pub struct State {
    /// `m_punchCount`.
    count: i32,
    /// `m_consecutivePunchTime`, in milliseconds.
    streak: f32,
    /// `m_punchParticleFrameToggle`, 0 or 1.
    toggle: i32,
    /// `m_starFighterGun`: the shoes with two guns fire them in turn.
    gun: bool,
    /// `m_currentStonePunchID` and `m_currentCrystalPunchID`.
    stone: usize,
    crystal: usize,
    /// When the Summoning Horns may call again.
    horns: u64,
    /// The type of the running punch, before types with a stretched fist become 0.
    kind: u8,
    /// Time until the next burst, and its frame.
    timer: f32,
    frame: i32,
    /// An emitter that runs until the punch ends.
    lasting: Option<Emit>,
    /// An emitter that goes with the avatar or its pet until the punch ends, and its place from
    /// there.
    follows: Option<(Emit, [f32; 2])>,
    /// `bFireRate`: an emitter that is sent again every so many seconds.
    repeats: Option<(Emit, f32)>,
    /// The level of a Rayman's Fist that is being charged, and its target.
    charge: Option<(u8, [f32; 2])>,
}

impl State {
    /// Forgets what the last punch left running.
    pub fn reset(&mut self) {
        (self.lasting, self.follows, self.repeats, self.timer) = (None, None, None, 0.);
    }
}

// ---- The table ----

/// Where an emitter is put. Distances are ahead of the avatar and below its feet.
#[derive(Clone, Copy, Debug, PartialEq)]
enum At {
    /// The end of a gun held at the shoulder: 16 ahead along the shot and 4 above it.
    Muzzle,
    /// The shoulder, so many pixels towards the target.
    Shoulder(f32),
    /// From the feet, or from the seat for types that look for one.
    Feet(f32, f32),
    /// `CalulateHandPosV2` with the drawn arm: along it and above it.
    Hand(f32, f32),
    /// A pet's mouth, and eight pixels below it.
    Mouth,
    BelowMouth,
    /// The middle of a pet, moved forward.
    Pet(f32),
    Target,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Aim {
    /// 0.
    Level,
    /// The direction to the target.
    There,
    /// 1 to the right and -1 to the left.
    Facing,
    /// `(float)m_bFacingLeft`.
    IsLeft,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Frames {
    Own,
    Fixed([i32; 2]),
    /// The number of the punch, modulo `.0`, plus `.1`; the second frame is `.2`.
    Count(i32, i32, i32),
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Row {
    punch: u8,
    kind: u32,
    at: At,
    aim: Aim,
    /// How far the target strays, for this row alone.
    stray: f32,
    frames: Frames,
    /// `EmitPunchParticle`: exactly one particle.
    single: bool,
    /// Only with this item in this slot.
    worn: Option<(usize, u16)>,
}
impl Row {
    const fn aim(self, aim: Aim) -> Self {
        Self { aim, ..self }
    }
    const fn frames(self, frames: Frames) -> Self {
        Self { frames, ..self }
    }
    const fn worn(self, slot: usize, item: u16) -> Self {
        Self { worn: Some((slot, item)), ..self }
    }
    /// `EmitPunchParticle` at a target that strays by up to six pixels.
    const fn single(self) -> Self {
        Self { single: true, stray: 6., ..self }
    }
    const fn stray(self, stray: f32) -> Self {
        Self { stray, ..self }
    }
}
const fn row(punch: u8, kind: u32, at: At) -> Row {
    Row { punch, kind, at, aim: Aim::There, stray: 0., frames: Frames::Own, single: false, worn: None }
}

use Aim::{Facing, IsLeft, Level};
use At::{BelowMouth, Feet, Hand, Mouth, Muzzle, Pet, Shoulder, Target};

static TABLE: &[Row] = &[
    // Guns and what is held like one, 5.63 1403c5696.
    row(78, 0xb, Muzzle).aim(Level).single(),
    row(86, 0x67, Muzzle).aim(Level).single(),
    row(94, 0x7d, Muzzle).aim(IsLeft).single(),
    row(118, 0xe0, Muzzle).aim(IsLeft).single(),
    row(137, 0x114, Muzzle).aim(IsLeft).single(),
    row(108, 0xb6, Muzzle).aim(IsLeft).single().stray(0.),
    row(97, 0x8f, Muzzle).aim(Level).worn(HAND, 0x1cee),
    row(97, 0x8e, Muzzle).worn(HAND, 0x1cee),
    row(97, 0x155, Muzzle).aim(Level).worn(HAND, 0x24ea),
    row(97, 0x157, Muzzle).worn(HAND, 0x24ea),
    // Bows, 1403c9c7c.
    row(4, 0x182, Feet(7., -14.)).aim(Level).worn(HAND, 0x2512),
    row(4, 0x184, Feet(7., -14.)).aim(Level).worn(HAND, 0x2520),
    row(4, 0x185, Feet(7., -14.)).aim(Level).worn(HAND, 0x2520),
    row(4, 0x2b, Hand(6., 4.)).aim(Level).worn(HAND, 0x1530),
    row(4, 0x32, Hand(6., 4.)).aim(Level).worn(HAND, 0x1550),
    row(4, 0x17b, Hand(6., 4.)).aim(Level).worn(HAND, 0x2508),
    row(4, 0x1de, Hand(6., 4.)).aim(Level).worn(HAND, 0x2792),
    // Swung and thrown weapons, 1403caca0.
    row(60, 0x189, Feet(-8., -16.)).aim(Level).frames(Frames::Fixed([0xd, 6])).worn(HAND, 0x2606),
    row(101, 0x94, Shoulder(0.)),
    row(103, 0x9b, Shoulder(0.)),
    row(103, 0x9d, Shoulder(40.)),
    row(103, 0x9e, Shoulder(24.)),
    row(103, 0x9f, Shoulder(24.)),
    row(104, 0xa6, Shoulder(0.)),
    row(104, 0xa5, Shoulder(0.)),
    row(104, 0xa9, Shoulder(40.)),
    row(104, 0xaa, Shoulder(24.)),
    row(104, 0xab, Shoulder(24.)),
    row(130, 0x10b, Shoulder(0.)),
    row(152, 0x20c, Shoulder(0.)).worn(HAND, 0x2586),
    row(153, 0x172, Shoulder(0.)),
    row(216, 0x339, Shoulder(0.)),
    // One case each.
    row(MUSIC, 0x2e5, Target).aim(Level).worn(HAND, 0x2594),
    row(26, 0x8f, BelowMouth).aim(Level).worn(SHOES, 0x23e8),
    row(26, 0x8e, BelowMouth).worn(SHOES, 0x23e8),
    // The head of the bull, 14010ae90.
    row(88, 0x66, Feet(20., -10.)).aim(IsLeft).single(),
    row(91, 0x78, Feet(0., -12.)).aim(IsLeft).single(),
    row(95, 0x86, Feet(0., -12.)).aim(IsLeft).single(),
    row(95, 0x85, Feet(0., 0.)).aim(Level),
    row(99, 0x93, Feet(0., -15.)),
    row(114, 0xdb, Feet(2., -20.)).aim(Level),
    row(121, 0xe2, Feet(0., -16.)),
    row(147, 0x141, Target).aim(Level),
    row(168, 0x1d5, BelowMouth),
    row(169, 0x1d6, Feet(0., -15.)),
    row(170, 0x1d7, Pet(0.)),
    row(171, 0x1e6, Mouth).aim(Level),
    row(172, 0x208, Feet(0., -16.)).aim(Facing).stray(10.),
    row(172, 0x209, Feet(0., -16.)).aim(Facing).stray(10.),
    row(176, 0x21d, Feet(-7., -40.)).aim(Level),
    row(178, 0x225, Feet(16., -54.)),
    row(180, 0x236, Feet(0., -16.)).aim(Level),
    row(184, 0x253, Feet(16., -7.5)),
    row(185, 0x25f, Mouth).aim(Level),
    row(186, 0x264, Feet(0., -40.)).aim(Level),
    row(186, 0x265, Feet(0., -40.)).aim(Level),
    row(198, 0x2d8, Feet(24., -20.)).aim(Facing),
    row(198, 0x2d7, Feet(24., -20.)),
    row(200, 0x2eb, Feet(8., -16.)).frames(Frames::Count(i32::MAX, 0, 0)),
    row(202, 0x2f7, Feet(22., -21.)).frames(Frames::Count(i32::MAX, 0, 0)),
    row(203, 0x2fb, Feet(0., -16.)).aim(Level),
    row(208, 0x308, Pet(-1.)).aim(Level),
    row(209, 0x30b, Feet(0., -16.)).aim(Level),
    row(210, 0x313, Feet(-8., -42.)).aim(Level),
    row(220, 0x34e, Feet(0., -33.)).aim(Level),
    row(224, 0x37d, Feet(-8., -16.)).aim(Level),
    row(228, 0x38b, Feet(8., -16.)),
    row(234, 0x3c4, Hand(6., 4.)).aim(Facing).worn(HAND, 0x2c34),
    row(234, 0x3c5, Hand(6., 4.)).worn(HAND, 0x2c34),
];

/// Types that add up to six pixels of error to the punch itself, besides those of `weapon_punch`.
fn strays(punch: u8) -> bool {
    matches!(punch, 170 | 189 | 198 | 200 | 204)
}
/// Types that start from the seat of a sitting avatar.
fn seated(punch: u8) -> bool {
    matches!(punch, 172 | 178 | 184 | 189 | 191 | 193 | 200 | 204 | 217 | 218 | 228 | 235)
}
/// Types whose hand and every other spot are counted from the seat too (5.43: the staffs, the masks and
/// arms with a function of their own, the peanuts and coins, two guns; `CalculateBasePosInSittingCustomize`).
fn sits(punch: u8, hand: u16) -> bool {
    matches!(punch, 112 | 114 | 154 | 156 | 159..=161 | 192 | 194..=196 | 219)
        || punch == 116 && hand == 0x1f56
        || matches!((punch, hand), (60, 0x2606) | (_, 0x22f6))
}
/// Kinds whose caller also passes on the avatar's size.
fn scaled(kind: u32) -> bool {
    matches!(
        kind,
        0x1c0 | 0x1d6 | 0x1d7 | 0x211 | 0x212 | 0x225 | 0x253 | 0x276 | 0x2ab | 0x2c5 | 0x2d7 | 0x2d8 | 0x2eb
            | 0x2f7 | 0x2fe | 0x300 | 0x302 | 0x31d | 0x31f | 0x33b | 0x340 | 0x386 | 0x3c4 | 0x3c5 | 0x3cd
            | 0x134 | 0x152 | 0x153
    )
}
/// Types that draw the bullet of `weapon_punch::fire` only without these items.
pub fn replaces_bullet(kind: u8, worn: &[u16; 9]) -> bool {
    let hand = worn[HAND];
    worn[BACK] == 0x1a62
        || matches!(hand, 0x1a94 | 0x1f42)
        || matches!((kind, hand), (97, 0x1cee | 0x24ea) | (106, 0x1dde) | (116, 0x1f56))
}
/// The bows whose arrow is an emitter.
pub fn replaces_arrow(hand: u16) -> bool {
    matches!(hand, 0x1530 | 0x1550 | 0x2508 | 0x2512 | 0x2520 | 0x2744 | 0x2792)
}

// ---- The start of a punch ----

/// One punch, while its emitters are being collected.
struct Punch<'a> {
    player: &'a Player,
    worn: [u16; 9],
    state: &'a mut State,
    rand: &'a mut Rand,
    now_ms: u64,
    body: Body,
    /// The body at its seat, or `body` when it stands.
    seat: Body,
    scale: [f32; 2],
    target: [f32; 2],
    /// The arm that holds the weapon.
    arm: f32,
    out: Vec<Emit>,
}

impl Punch<'_> {
    fn left(&self) -> bool {
        self.player.facing_left
    }
    /// A point ahead of and below the feet; it moves with the avatar's size.
    fn feet(&self, body: Body, x: f32, y: f32) -> [f32; 2] {
        body.at(x * self.scale[0], y * self.scale[1])
    }
    /// 16 ahead along the shot and 4 above it.
    fn muzzle(&self, from: [f32; 2]) -> [f32; 2] {
        let aim = bearing(from, self.target);
        step(step(from, aim, 16.), aim - 90. * self.body.dir, 4.)
    }
    fn mouth(&self) -> [f32; 2] {
        if self.player.pet.item == 0 { self.body.at(0., -15.) } else { self.player.pet.mouth() }
    }
    fn place(&self, at: At, body: Body) -> [f32; 2] {
        let shoulder = self.body.shoulder();
        match at {
            At::Muzzle => self.muzzle(shoulder),
            At::Shoulder(by) => step(shoulder, bearing(shoulder, self.target), by),
            At::Feet(x, y) => self.feet(body, x, y),
            At::Hand(ahead, above) => self.body.hand(self.arm, ahead, above),
            At::Mouth => self.mouth(),
            At::BelowMouth => {
                let [x, y] = self.mouth();
                [x, y + 8.]
            }
            At::Pet(ahead) => {
                let [x, y] = self.player.pet.pos;
                [x + if self.player.pet.left { -ahead } else { ahead }, y - 16.]
            }
            At::Target => self.target,
        }
    }
    /// An emitter at `at` that aims for the target.
    fn aimed(&self, kind: u32, at: [f32; 2], angle: f32) -> Emit {
        Emit { angle, target: self.target, ..Emit::new(kind, at) }
    }
    fn add(&mut self, kind: u32, at: [f32; 2], angle: f32) {
        let emit = self.aimed(kind, at, angle);
        self.out.push(emit);
    }
    fn add_frames(&mut self, kind: u32, at: [f32; 2], angle: f32, frames: [i32; 2]) {
        let emit = Emit { frames: Some(frames), ..self.aimed(kind, at, angle) };
        self.out.push(emit);
    }
    /// `EmitPunchParticle` with a target that strays by up to six pixels.
    fn single(&mut self, kind: u32, at: [f32; 2], angle: f32) {
        let target = near(self.rand, self.target, 6.);
        let emit = Emit { target, single: true, ..self.aimed(kind, at, angle) };
        self.out.push(emit);
    }
    /// The frame that alternates between punches.
    fn turn(&mut self) -> i32 {
        let now = self.state.toggle;
        self.state.toggle = 1 - now;
        now
    }

    fn rows(&mut self, kind: u8) {
        let body = if seated(kind) { self.seat } else { self.body };
        for row in TABLE.iter().filter(|r| r.punch == kind) {
            if row.worn.is_some_and(|(slot, item)| self.worn[slot] != item) {
                continue;
            }
            let at = self.place(row.at, body);
            let angle = match row.aim {
                Aim::Level => 0.,
                Aim::There => {
                    // All of a thrown weapon's emitters share the line from the shoulder.
                    let from = if let At::Shoulder(_) = row.at { self.body.shoulder() } else { at };
                    bearing(from, self.target)
                }
                Aim::Facing => self.body.dir,
                Aim::IsLeft => f32::from(self.left()),
            };
            let target = if row.stray > 0. { near(self.rand, self.target, row.stray) } else { self.target };
            let frames = match row.frames {
                Frames::Own => None,
                Frames::Fixed(frames) => Some(frames),
                Frames::Count(cycle, first, second) => Some([self.state.count % cycle + first, second]),
            };
            self.out.push(Emit { target, frames, single: row.single, ..self.aimed(row.kind, at, angle) });
        }
    }
}

/// Collects the emitters of a punch that has just begun. `raw` is its type and `kind` the same,
/// or 0 when the fist stretches. Called at the end of `punch_effects::begin`, after the arms
/// were set.
pub fn begin(player: &mut Player, items: &ItemDatabase, raw: u8, kind: u8, now_ms: u64, rand: &mut Rand) {
    let Some(mut target) = player.pose.interaction.as_ref().filter(|a| !a.build).map(|a| a.target) else {
        return;
    };
    let mut state = std::mem::take(&mut player.punches);
    state.count = state.count.wrapping_add(1) & i32::MAX;
    state.kind = raw;
    if player.invisible {
        player.punches = state;
        return;
    }
    let scale = crate::clothing::area_items::scale(player);
    if strays(kind) {
        target = near(rand, target, 6.);
        if let Some(action) = &mut player.pose.interaction {
            action.target = target;
        }
    }
    if kind == 227 {
        player.pose.angles[1] = gatling_arm(player, target);
    }
    let body = Body::of(player);
    let seat = body.on_seat(player);
    let body = if sits(kind, player.clothing[HAND]) { seat } else { body };
    let mut punch = Punch {
        worn: player.clothing,
        arm: player.pose.angles[1],
        player: &*player,
        state: &mut state,
        rand: &mut *rand,
        now_ms,
        body,
        seat,
        scale,
        target,
        out: Vec::new(),
    };
    carried(&mut punch, raw);
    if kind != 0 {
        punch.rows(kind);
        special(&mut punch, kind, items);
    }
    let Punch { mut out, .. } = punch;
    if let Some(index) = out.iter().position(|e| FOLLOWS.contains(&(kind, e.kind))) {
        let emit = out.remove(index);
        let [x, y] = root(player, kind);
        state.follows = Some((emit, [emit.at[0] - x, emit.at[1] - y]));
    }
    for emit in out {
        send(player, emit);
    }
    let own = if crate::clothing::own_punches::tonfa(raw) { raw } else { kind };
    for (recipe, emit) in crate::clothing::own_punches::begin(player, own, target, state.count, rand).0 {
        match recipe {
            Some(recipe) => {
                let emit = finish(player, emit);
                player.v2.emit_recipe(recipe, emit);
            }
            None => send(player, emit),
        }
    }
    player.punches = state;
}

/// The flashes that `UpdatePunch` moves along on every frame (`1403e78b0`): their punch type and
/// their kind.
const FOLLOWS: [(u8, u32); 6] = [(205, 0x302), (225, 0x375), (227, 0x386), (229, 0x392), (231, 0x399), (232, 0x3b4)];

/// What such a flash is fastened to: the pet for type 229, or else the avatar.
fn root(player: &Player, kind: u8) -> [f32; 2] {
    if kind == 229 { player.pet.pos } else { Body::of(player).at(0., 0.) }
}

/// Hands an emitter over, with what every emitter of an avatar carries.
fn send(player: &mut Player, emit: Emit) {
    let emit = finish(player, emit);
    player.v2.emit(emit);
}
pub(crate) fn finish(player: &Player, emit: Emit) -> Emit {
    let scale = if scaled(emit.kind) { crate::clothing::area_items::scale(player)[0] } else { emit.scale };
    let net_id = if emit.kind == crate::clothing::hand_shots::SYMBOL { emit.net_id } else { player.net_id };
    Emit { net_id, facing_left: player.facing_left, scale, ..emit }
}
/// The emitter that a customized punch describes (`op_particle2`), sent from `punch_effects`.
/// One that is not `single` runs until the punch ends, and `rate` sends it again every so many
/// seconds (5.63 `1403ea021` and `1403ea4a1`).
pub fn custom(player: &mut Player, emit: Emit, rate: f32) {
    if emit.single {
        send(player, emit);
    } else {
        player.punches.lasting = Some(emit);
    }
    if rate > 0. {
        (player.punches.repeats, player.punches.timer) = (Some((emit, rate)), rate);
    }
}

/// Helpers that fire beside the punch, whatever becomes of the fist.
fn carried(p: &mut Punch, raw: u8) {
    let left = p.left();
    let dir = p.body.dir;
    // `OnPunchStart_FoxSpirit` and `OnPunchStart_GolemsElementalStone`; both look for a seat.
    let base = match p.player.extra.seat.sitting {
        true => [p.seat.middle - if left { 2. } else { 10. }, p.seat.bottom],
        false => [p.body.middle, p.body.bottom],
    };
    if raw == PINEAPPLE_PIZZA {
        // `OnPunchStart_PineapplePizzaPadle`.
        let hand = p.body.hand(p.arm, 0., 0.);
        let (x, y) = (p.rand.float(-6., 18.), p.rand.float(-8., 8.));
        let from = [hand[0] + x * dir * p.scale[0], hand[1] + y * p.scale[1]];
        let target = [p.target[0], p.target[1] + p.rand.float(-8., 8.)];
        let angle = bearing(from, target);
        let emit = Emit { angle, target, ..Emit::new(0x2ef, from) };
        p.out.push(emit);
        let frames = Some([p.turn(), 0]);
        p.out.push(Emit { kind: 0x2ee, frames, ..emit });
    } else if raw == FOX_SPIRIT {
        const CRYSTALS: [[f32; 2]; 3] = [[40., 12.], [30., 42.], [10., 60.]];
        let [x, y] = CRYSTALS[2 - p.state.crystal % 3];
        p.state.crystal = (p.state.crystal + 1) % 3;
        p.add(0x24a, [base[0] - x * dir * p.scale[0], base[1] - y * p.scale[1]], f32::from(left));
    } else if p.worn[SHOES] == GOLEM_STONES {
        const STONES: [[f32; 2]; 5] = [[30., 12.], [30., 36.], [0., 56.], [-30., 36.], [-30., 12.]];
        let [x, y] = STONES[4 - p.state.stone % 5];
        p.state.stone = (p.state.stone + 1) % 5;
        let bit = |n: u32| p.player.state[1] >> n & 1 != 0;
        let frames = match () {
            _ if bit(6) => Some([6, 11]),
            _ if bit(7) => Some([13, 11]),
            _ if bit(8) => Some([11, 10]),
            _ => None,
        };
        let at = [base[0] - x * p.scale[0], base[1] - y * p.scale[1]];
        let emit = Emit { frames, ..p.aimed(0x1cf, at, f32::from(left)) };
        p.out.push(emit);
    }
    if raw == DAYLIGHT_DRAGON && p.player.looks()[CHEST] == crate::clothing::custom::DRAGON_CHARM {
        // The dragon beside the wearer breathes, 5.63 1403c4eb3. The frames are 5.43 only.
        let at = p.body.at(6., -40.);
        let frames = match p.player.custom.dragon.current {
            index @ 0..=2 => [index, 2],
            _ => [0; 2],
        };
        let emit = Emit { frames: Some(frames), ..p.aimed(0x215, at, bearing(at, p.target)) };
        p.out.push(emit);
    }
}

/// The punch types that need more than a place and an angle.
fn special(p: &mut Punch, kind: u8, items: &ItemDatabase) {
    let (dir, hand) = (p.body.dir, p.worn[HAND]);
    let level = if dir > 0. { 0. } else { 180. };
    match kind {
        3 | 97 | 106 | 107 | 116 | 123 | 132 => gun(p, kind, items),
        90 => {
            let at = p.muzzle(p.body.shoulder());
            let left = f32::from(p.left());
            if hand == 0x2348 {
                p.single(0x11e, at, left);
            } else if hand == 0x252c {
                p.single(0x186, at, left);
                p.add(0x187, at, bearing(at, p.target));
            } else if p.worn[HAT] != 0x2720 {
                p.single(0x70, at, left);
            }
        }
        89 => {
            // Eight pixels back from the shoulder.
            let from = p.body.at(-7., -12.);
            let at = step(from, bearing(from, p.target), -8.);
            let emit = Emit { single: true, ..p.aimed(0x6f, at, f32::from(p.left())) };
            p.out.push(emit);
        }
        PUNCHING_HAIR => punching_hair(p),
        4 if hand == 0x2512 => {
            let third = (p.state.streak * 4. + 0.5) as i32 % 3 == 0;
            let at = p.feet(p.body, 7., -14.);
            p.add_frames(0x181, at, 0., [i32::from(third), 0]);
        }
        4 if hand == 0x2744 => {
            let spot = near(p.rand, p.body.hand(p.arm, 6., 4.), 2.);
            let at = step(spot, dir * p.arm + 90., 10.);
            p.add(0x1c9, at, 0.);
            p.add(0x1ca, at, 0.);
        }
        6 | 11 | 16 | 23 | 32 | 38 | 56 | 77 | 84 | 92 | 154 | 156 | 159..=161 | 196 | 219 => staff(p),
        87 => {
            let at = p.feet(p.body, 8., -26.);
            p.single(0x65, at, 0.);
            // `GetTunicColor`: off the ground the tunic keeps the colour of its own seed.
            let color = items.records.get(0x1aed).map(|seed| crate::avatar_render::color(seed.seed_color));
            if let (Some([r, g, b, _]), Some(emit)) = (color, p.out.last_mut()) {
                emit.tint = [r, g, b].map(|c| f32::from(c) / 255.);
            }
        }
        96 => {
            // `IsMagesOrbType2` 1403fe780.
            let orb = 0x88 + u32::from(p.now_ms % 3000 < 1500);
            let at = p.feet(p.body, 0., -12.);
            p.single(orb, at, f32::from(p.left()));
        }
        110 => {
            // `GetCharFlag2`: the colour of the Sprite Rope.
            let bit = |n: u32| p.player.state[1] >> n & 1 != 0;
            let tint = match (bit(22), bit(23), bit(24)) {
                (_, true, _) => [0.345_098, 1., 1.],
                (_, _, true) => [0.250_980, 1., 0.494_118],
                (true, ..) => [1., 0.960_784, 0.094_118],
                _ => return,
            };
            let emit = Emit { tint, ..p.aimed(0xbb, p.body.shoulder(), 0.) };
            p.out.push(emit);
        }
        112 => {
            // `OnPunchStart_FireElepantPeanut`.
            let root = p.body.at(5., -20.);
            let aim = bearing(root, p.target);
            let at = step(step(root, aim, 15. * p.scale[0]), aim - 90. * dir, -3. * p.scale[1]);
            p.add(if p.worn[FACE] == 0x1ea2 { 0xce } else { 0xcc }, at, 0.);
        }
        113 if !p.player.extra.seat.sitting => {
            // `CalculateCannon`, twice: first the aim, then the end of the barrel.
            let root = p.body.at(10., -11.);
            let at = step(root, bearing(root, p.target), 15. * p.scale[0]);
            let emit = Emit { single: true, ..p.aimed(0xd4, at, bearing(at, p.target)) };
            p.out.push(emit);
        }
        129 => leaves(p),
        139 | 140 => {
            p.state.gun = !p.state.gun;
            let side = if p.state.gun { 7. } else { -7. };
            let (ahead, up, kinds) = if kind == 139 { (22., -16., [0x126, 0x125]) } else { (28., -10., [0x122, 0x121]) };
            for (i, emitter) in kinds.into_iter().enumerate() {
                let at = p.feet(p.body, ahead + side, up + 4. * i as f32);
                p.add(emitter, at, level);
            }
        }
        141 | 145 => {
            let bot = WINTER_BOT.iter().all(|&(slot, item)| p.worn[slot] == item);
            let offset = if bot { [24., -23.] } else { [12., -16.] };
            thrown(p, if kind == 141 { 0x12a } else { 0x136 }, offset, None);
        }
        // The original asks for its own newer protocol here.
        155 if p.player.styles.pve => {
            let frames = [p.turn() + 1, 4];
            thrown(p, 0x176, [12., -16.], Some(frames));
        }
        149 if !p.player.extra.seat.sitting => {
            let at = p.feet(p.body, 32., -32.);
            let target = near(p.rand, p.target, 6.);
            let emit = Emit { target, ..p.aimed(0x145, at, 0.) };
            p.out.push(emit);
        }
        172 => {
            let at = p.feet(p.seat, 0., -16.);
            let [x, y] = near(p.rand, p.target, 10.);
            let emit = Emit { target: [x, y + 12.], ..p.aimed(0x20a, at, dir) };
            p.out.push(emit);
        }
        174 => {
            let size = (1. + 0.1 * (p.state.streak / 2000.).floor()).min(1.9);
            let emit = Emit { scale: size, ..p.aimed(0x219, p.feet(p.body, -4., -16.), 0.) };
            p.out.push(emit);
        }
        // The hat squirts until the punch ends, `UpdatePunch` 1403e8995.
        179 => {
            let angle = f32::from(p.left());
            p.state.lasting = Some(Emit { angle, scale: p.scale[0], ..Emit::new(0x235, p.body.at(0., 0.)) });
        }
        // The Legendary Owl, from before its face (5.43 `LegendaryOwlRenderObject::Update`).
        223 if p.worn[FACE] == 11142 => {
            let pet = &p.player.pet;
            let ahead = if pet.left { -15. } else { 15. };
            let at = [pet.pos[0] + ahead, pet.pos[1] + 2. + p.rand.float(-4., 4.)];
            let frames = Some([p.state.count % 2, 0]);
            p.out.push(Emit { frames, ..p.aimed(0x36b, at, bearing(at, p.target)) });
        }
        // A second emitter that belongs to the hand item.
        180 | 203 => {
            let at = p.body.at(0., 0.);
            p.add(if kind == 180 { 0x237 } else { 0x2fc }, at, -dir);
        }
        187 => pirate_ship(p),
        188 => {
            let at = if p.worn[SHIRT] == 0x2740 { p.body.at(-7., -12.) } else { p.body.at(0., 0.) };
            p.add(0x276, at, dir);
        }
        189 if p.now_ms >= p.state.horns => {
            p.state.horns = p.now_ms + 600;
            let at = p.feet(p.seat, 8., -50.);
            p.add(0x1c0, at, bearing(at, p.target));
        }
        191 => {
            let tile = tile_centre(p.target);
            let from = p.seat.at(0., -16.);
            let at = step(from, bearing(from, tile), -32.);
            let emit = Emit { target: tile, ..p.aimed(if hand == 0x29b4 { 0x296 } else { 0x1b6 }, at, 0.) };
            p.out.push(emit);
        }
        192 => {
            // `OnPunchStart_CernunnosMask`: spring, summer, autumn, winter.
            let season = match p.player.custom.seasons.particle {
                1 => 0x2bb,
                2 => 0x293,
                3 => 0x2bc,
                4 => 0x2ba,
                _ => 0x2bd,
            };
            let at = p.feet(p.body, 16., -16.);
            p.add(season, at, 0.);
        }
        193 | 217 => {
            let [x, y] = p.feet(p.seat, 8., -16.);
            let (sin, cos) = bearing([x, y], p.target).to_radians().sin_cos();
            let at = [x - p.rand.float(-16., 16.) * sin, y + p.rand.float(-16., 0.) * dir * cos];
            p.add(if kind == 193 { 0x2ab } else { 0x33b }, at, bearing(at, p.target));
        }
        194 => {
            let at = p.feet(p.body, 16., -16.);
            p.add(0x2be, at, 0.);
        }
        195 => {
            p.target[1] += p.rand.float(-12., 12.);
            let at = p.feet(p.body, 20., -16.);
            p.add(0x2c4, at, dir);
            p.add(0x2c5, at, dir);
        }
        201 => {
            let at = p.feet(p.body, -3., -19.5);
            for shot in 0..3 {
                let emit = Emit { delay: shot as f32 * 0.1, ..p.aimed(0x2f3, at, bearing(at, p.target)) };
                p.out.push(emit);
            }
            let emit = Emit { target: at, ..p.aimed(0x2f5, at, dir) };
            p.out.push(emit);
        }
        204 => {
            // It starts at the target and flies to the avatar.
            let own = p.feet(p.seat, 8., -16.);
            let frames = Some([i32::from(p.player.extra.pure_being), 0]);
            let angle = bearing(own, p.target);
            p.out.push(Emit { angle, target: own, frames, ..Emit::new(0x2fe, p.target) });
        }
        205 => {
            // The flash points where the wagon drives.
            let speed = p.player.velocity[0];
            let angle = if speed.abs() > 0.1 { if speed < 0. { -180. } else { 0. } } else { -level };
            let at = p.feet(p.body, 29., -22.);
            p.add(0x302, at, angle);
            p.add(0x300, at, bearing(at, p.target));
        }
        206 => {
            let [x, y] = p.mouth();
            let at = [x + if p.player.pet.left { -14. } else { 14. }, y];
            let emit =
                Emit { frames: Some([1, 0]), variant: 0x2af6, ..p.aimed(0x300, at, bearing(at, p.target)) };
            p.out.push(emit);
        }
        210 => {
            let at = p.feet(p.body, -8., -42.);
            p.out.insert(0, Emit { angle: 270., ..Emit::new(0x314, at) });
        }
        211 => {
            let up = p.rand.float(-12., -7.);
            let at = p.body.at(18., up);
            let frames = [p.state.count % 4 + 3, 0xe];
            p.add_frames(0x31d, at, dir, frames);
        }
        213 => {
            // `OnPunchStartTMNT`, 5.43 lambda 9fdc7c7a.
            let raised = if p.player.body.may_2019 & 1 << 18 != 0 { 8. * p.scale[1] } else { 0. };
            let centre = p.body.at(0., -15.);
            let (sin, cos) = bearing(centre, p.target).to_radians().sin_cos();
            let off = p.rand.float(-6., 6.);
            let at = [centre[0] - sin * off * p.scale[0], centre[1] - raised + cos * off * p.scale[1]];
            let frames = [p.state.count % 2, 0];
            p.add_frames(0x31f, at, dir, frames);
        }
        218 => {
            // The blade and its goal are moved sideways together, 5.43 lambda 8fd3b8aa.
            let centre = if p.player.extra.seat.sitting { p.seat.at(0., 0.) } else { p.body.at(0., -15.) };
            let (sin, cos) = bearing(centre, p.target).to_radians().sin_cos();
            let off = p.rand.float(-12., 12.);
            let aside = |[x, y]: [f32; 2]| [x - sin * off, y + cos * off];
            p.out.push(Emit { target: aside(p.target), ..Emit::new(0x340, aside(centre)) });
        }
        221 => {
            let at = step(p.body.at(-7., -12.), dir * p.arm + 90., 7.);
            let tile = tile_centre(p.target);
            p.out.push(Emit { target: tile, ..Emit::new(0x360, at) });
            p.out.push(Emit { target: tile, frames: Some([zodiac_today(), 6]), ..Emit::new(0x35c, at) });
            p.out.push(Emit::new(0x361, at));
        }
        222 => {
            let mut spot = p.body.hand(p.arm, 6., 4.);
            if p.player.extra.seat.sitting {
                spot[1] += if (dir * p.arm).rem_euclid(360.) < 180. { 4. } else { -4. };
            }
            let at = step(spot, dir * p.arm + 90., 20.);
            p.add(0x365, at, 0.);
        }
        225 => {
            p.state.gun = !p.state.gun;
            let at = if p.state.gun { p.body.at(-5., 8.) } else { p.body.at(30., 10.) };
            p.out.push(Emit::new(0x375, at));
            let toggle = p.state.gun;
            let emit = Emit { toggle, ..p.aimed(0x376, at, dir) };
            p.out.push(emit);
        }
        227 => {
            let (bullet, muzzle) = gatling(p.player, p.body, p.target);
            let frames = Some([p.state.count % 3, 0]);
            p.out.push(Emit { frames, ..Emit::new(0x387, p.target) });
            let emit = Emit { frames, ..p.aimed(0x385, bullet, 0.) };
            p.out.push(emit);
            // The arm is kept below 360; the original's is -20, 0 or 320.
            let arm = if p.arm > 330. { p.arm - 360. } else { p.arm };
            p.out.push(Emit { angle: (arm + 20.) * dir + level, ..Emit::new(0x386, muzzle) });
        }
        229 => {
            let pet = p.player.pet.pos;
            let side = if matches!(bearing(pet, p.target), a if a > 90. && a < 270.) { -1. } else { 1. };
            let at = [pet[0] + 7. * side, pet[1] - 12.];
            p.add(0x390, at, bearing(at, p.target));
            p.out.push(Emit { angle: side, ..Emit::new(0x392, at) });
        }
        231 => {
            // `CalculateUmbrellaTipPos`: 42 px up the shaft. `punch_effects` has set the arm.
            let [x, y] = p.body.hand(p.arm, 6., 4.);
            let turn = if p.player.grounded { 0. } else { 90_f32 };
            let (sin, cos) = turn.to_radians().sin_cos();
            let at = [x + dir * (cos * 42. - sin * 3.), y - 4. + sin * 3. - sin * 42.];
            p.add(0x399, at, 0.);
        }
        232 => {
            p.state.gun = !p.state.gun;
            let at = p.body.at(if p.state.gun { -5. } else { 26. }, -4.);
            let variant = i32::from(p.worn[SHOES]);
            p.out.push(Emit { variant, ..Emit::new(0x3b4, at) });
            let emit = Emit { variant, ..p.aimed(0x3b2, at, dir) };
            p.out.push(emit);
        }
        233 => {
            let at = p.feet(p.body, -8., -38.);
            p.add(0x3bd, at, 0.);
            p.out.push(Emit { angle: f32::from(!p.left()), ..Emit::new(0x3be, at) });
        }
        235 => {
            let from = {
                let [x, y] = p.feet(p.seat, 0., -16.);
                [x, y - 4.]
            };
            let angle = bearing(from, p.target);
            let target = [p.target[0], p.target[1] - 8.];
            let at = step(from, bearing(from, target), 24.);
            p.out.push(Emit { angle, target, offset: [0., 8.], ..Emit::new(0x3cd, at) });
        }
        crate::clothing::hand_emitters::OWN_CLASS if hand == crate::clothing::hand_emitters::MEKLETH => {
            let emit = crate::clothing::hand_emitters::mekleth(p.player, p.target, p.state.count, p.rand);
            p.out.push(emit);
        }
        _ => {}
    }
}

fn tile_centre(at: [f32; 2]) -> [f32; 2] {
    at.map(|v| (v / 32.).floor() * 32. + 16.)
}

/// What some items fire in place of a bullet, 5.63 1403ce663 to 1403d0482.
fn gun(p: &mut Punch, kind: u8, items: &ItemDatabase) {
    let (dir, hand) = (p.body.dir, p.worn[HAND]);
    let level = if dir > 0. { 0. } else { 180. };
    let from = match kind {
        123 => p.body.at(30., 1.),
        107 => p.mouth(),
        _ => p.body.shoulder(),
    };
    let mut at = p.muzzle(from);
    match hand {
        _ if p.worn[BACK] == 0x1a62 => p.single(0x4e, at, 0.),
        0x1a94 | 0x1f42 => p.single(0x4f, at, 0.),
        0x18d6 => {}
        0x22f6 => {
            at = p.body.hand(p.arm, 44., 5.);
            let angle = bearing(at, p.target);
            for part in [0x9d, 0x9e, 0x9f] {
                p.out.push(Emit { angle, ..Emit::new(part, at) });
            }
        }
        0x1f56 if kind == 116 => {
            let at = p.body.hand(p.arm, 15., 5.);
            let emit = Emit { single: true, ..p.aimed(0xde, at, junk(items, p.now_ms) as f32) };
            p.out.push(emit);
        }
        0x1dde if kind == 106 => {
            // `CalulateHandPos` from a shoulder two pixels higher.
            let [x, y] = p.body.hand(p.arm, 0., -2.);
            p.add(0xb5, [x, y - 2.], 0.);
        }
        _ => {}
    }
    if kind != 123 {
        return;
    }
    let set = match hand {
        0x20f6 => 0,
        0x20f4 => 1,
        0x20f0 => 2,
        0x20f2 => 3,
        _ => return,
    };
    if p.worn[BACK] != 0x1a62 {
        p.add(0xea + set, at, 0.);
        let back = step(at, bearing(from, p.target), -3.);
        for part in [0xee, 0xef] {
            p.out.push(Emit { angle: level, ..Emit::new(part + 2 * set, back) });
        }
    }
    let spark = [at[0] - 3. * dir * p.scale[0], at[1] - 4. * p.scale[1]];
    p.out.push(Emit { angle: 180. - level, ..Emit::new(0xe6 + set, spark) });
}

/// `TryFetchJunkCannonItemID`: an ordinary block that changes every 300 ms, passed on as the
/// angle. The excluded ranges are 5.43 only, unverified in 5.63.
fn junk(items: &ItemDatabase, now_ms: u64) -> u32 {
    /// `ITEM_TYPE_NORMAL`.
    const BLOCK: u8 = 17;
    let usable = |id: u32| {
        !matches!(id, 0x16ca..=0x172c | 0x1320..=0x1336 | 0x14b4..=0x14c4 | 0x14c8 | 0x14cc..=0x14e2)
            && !matches!(id, 0x1d6e..=0x1d84 | 0x18a | 0x18c | 0x576 | 0x64e | 0x177e | 0x180c | 0x1ac4)
            && !matches!(id, 0x1bb8 | 0x1bcc | 0x1ca8 | 0x1caa | 0x1cac | 0x1d36)
            && id < 0x1f62
    };
    let list: Vec<u32> = (items.records.iter().skip(2).step_by(2))
        .filter(|i| i.action == BLOCK && i.flags & 0x400 == 0 && usable(i.id))
        .filter(|i| i.extension_v9.is_none_or(|words| words[0] & 0x200 == 0))
        .map(|i| i.id)
        .collect();
    let pick = (now_ms / 300).wrapping_mul(13);
    if list.is_empty() { 2 } else { list[(pick % list.len() as u64) as usize] }
}

/// Hair that punches: a flash, and strands that reach out until the punch ends.
fn punching_hair(p: &mut Punch) {
    if !matches!(p.worn[HAIR], 0x24f6 | 0x24f8) {
        return;
    }
    let (dir, [sx, sy]) = (p.body.dir, p.scale);
    let mut offset = [6. * dir * sx, -39. * sy];
    if p.worn[SHIRT] == 0x6f4 {
        offset = [offset[0] + 11. * dir, offset[1] - 26.];
    }
    let (mut flash, mut strands) = (offset, offset);
    if p.player.extra.seat.sitting {
        strands[1] -= sy;
        flash[1] -= 4. * sy;
        if p.left() {
            strands[0] -= 4. * sx;
            flash[0] -= 4. * sx;
        } else {
            strands[0] += 6. * sx;
            flash[0] += 12. * sx;
        }
    }
    let tint = match p.player.pose.appearance.hair_dye {
        0 => [1.; 3],
        dye => {
            let [r, g, b, _] = crate::avatar_render::color(dye);
            [r, g, b].map(|c| f32::from(c) / 255.)
        }
    };
    let at = p.body.at(0., 0.);
    let emit = Emit { offset: flash, tint, ..p.aimed(0x153, at, dir) };
    p.out.push(emit);
    let emit = Emit { kind: 0x152, offset: strands, ..emit };
    p.state.lasting = Some(emit);
}

/// Staffs send their spell from above the shoulder. The first four ask for a server protocol of
/// 999999 or more, which 5.63 `1403c96b0` checks too.
fn staff(p: &mut Punch) {
    let (dir, hand) = (p.body.dir, p.worn[HAND]);
    let root = p.body.at(-7., -12.);
    let above = |x: f32, y: f32| [root[0] + x, root[1] + y];
    let modern = p.player.styles.pve;
    match hand {
        0x2548 | 0x254e if modern => {
            let at = above(0., -20.);
            let (kind, first) = if hand == 0x2548 { (0x174, 10) } else { (0x179, 0xe) };
            let frames = [p.turn() + first, 3];
            p.add_frames(kind, at, bearing(at, p.target), frames);
        }
        0x2550 | 0x2722 if modern => {
            let aim = bearing(root, p.target).to_radians();
            let at = above(aim.cos() * 8. * dir, -22.);
            p.add(if hand == 0x2550 { 0x1b8 } else { 0x1c2 }, at, f32::from(p.left()));
        }
        0x29e2 | 0x2b70 => {
            let (kind, ahead, up, first) =
                if hand == 0x29e2 { (0x2c7, 5., -22., 0xc) } else { (0x346, 4., -25., 0xe) };
            let at = above(ahead * dir, up + p.rand.float(-4., 4.));
            let frames = [p.turn() + first, if hand == 0x29e2 { 5 } else { 3 }];
            p.add_frames(kind, at, bearing(at, p.target), frames);
        }
        0x1e4a | 0x237e => {
            let at = p.mouth();
            p.add(if hand == 0x1e4a { 0xca } else { 0x115 }, at, 0.);
        }
        _ => {}
    }
}

/// An emitter at the feet whose offset is where the weapon is, `GetPunchOffset`.
fn thrown(p: &mut Punch, kind: u32, offset: [f32; 2], frames: Option<[i32; 2]>) {
    let target = near(p.rand, p.target, 6.);
    let offset = [offset[0] * p.body.dir * p.scale[0], offset[1] * p.scale[1]];
    p.out.push(Emit { target, offset, frames, ..Emit::new(kind, p.body.at(0., 0.)) });
}

/// The Leaf Blower: up to five leaves whose goals drift apart, and the wind.
fn leaves(p: &mut Punch) {
    let at = p.feet(p.body, 16., -6.);
    let angle = bearing(at, p.target);
    let mut goal = [p.target[0] + 16. * p.body.dir, p.target[1]];
    for _ in 0..p.rand.int(1, 6) {
        if p.rand.int(0, 100) < 90 {
            goal = near(p.rand, goal, 9.);
            let from = [at[0], at[1] + p.rand.float(-2., 2.) * p.scale[1]];
            p.out.push(Emit { angle, target: goal, ..Emit::new(0x109, from) });
        }
    }
    let target = near(p.rand, goal, 9.);
    p.out.push(Emit { angle, target, ..Emit::new(0x10a, at) });
}

/// The guns of the pirate ship, flown as a pet or sailed by its owner (flag 12 of
/// `m_charFlagsMay2019`).
fn pirate_ship(p: &mut Punch) {
    let dir = p.body.dir;
    let (at, size) = if p.player.body.may_2019 & 0x1000 != 0 {
        let wave = (((p.now_ms + 100) % 1000) as f32 / 1000. * TAU).sin();
        (p.feet(p.body, 32. + p.player.velocity[0] * 0.1 * dir, wave * 2. - 16.), 1.5)
    } else {
        (p.mouth(), 1.)
    };
    let smoke = |kind| Emit { angle: size * dir * 0.5, target: at, ..Emit::new(kind, at) };
    p.out.push(smoke(0x270));
    p.add(0x26f, at, size * dir);
    p.out.extend([smoke(0x271), smoke(0x270)]);
}

/// The arm of `SetupMachineGunFire`, which has only three angles: raised, level or down.
fn gatling_arm(player: &Player, target: [f32; 2]) -> f32 {
    let body = Body::of(player);
    let (_, muzzle) = gatling_rest(player, body);
    let mut aim = bearing(muzzle, target);
    if aim > 180. {
        aim -= 360.;
    }
    match aim {
        a if (-160. ..-20.).contains(&a) => 320.,
        a if a > 20. && a < 160. => 0.,
        _ => 340.,
    }
}
/// The bullet and the end of the barrel while the arm hangs.
fn gatling_rest(player: &Player, body: Body) -> ([f32; 2], [f32; 2]) {
    let seat = &player.extra.seat;
    let (ahead, below) = match (seat.sitting, seat.flipped) {
        (false, _) => (8., 5.),
        (true, false) => (2., 3.),
        (true, true) => (14., 7.),
    };
    let [x, y] = body.hand(0., 6., 4.);
    ([x + 13.15 * body.dir, y + below], [x + ahead * body.dir, y + below])
}
fn gatling(player: &Player, body: Body, target: [f32; 2]) -> ([f32; 2], [f32; 2]) {
    let hand = body.hand(0., 6., 4.);
    let (bullet, muzzle) = gatling_rest(player, body);
    let (sin, cos) = (gatling_arm(player, target) * body.dir).to_radians().sin_cos();
    let turned = |[x, y]: [f32; 2]| {
        let (x, y) = (x - hand[0], y - hand[1]);
        [hand[0] + x * cos - y * sin, hand[1] + x * sin + y * cos]
    };
    (turned(bullet), turned(muzzle))
}

/// `ZodiacCalendar::ParseZodiacDate` with today's date (UTC): 0 Aries to 11 Pisces.
pub(crate) fn zodiac_today() -> i32 {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let (month, day) = month_and_day((seconds / 86_400) as i64);
    zodiac(month, day)
}
fn zodiac(month: u32, day: u32) -> i32 {
    // The last day of the sign that a month begins with.
    const LAST: [u32; 12] = [19, 18, 20, 19, 20, 20, 22, 22, 22, 22, 21, 21];
    let index = (month as usize + 11) % 12;
    let first = (index as i32 + 9) % 12;
    (first + i32::from(day > LAST[index])) % 12
}
/// The month (1 to 12) and day of a day counted from 1970-01-01.
fn month_and_day(days: i64) -> (u32, u32) {
    // Years are counted from 1 March, in cycles of 400 years.
    let day_of_era = (days + 719_468).rem_euclid(146_097);
    let year = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year + year / 4 - year / 100);
    let month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month + 2) / 5 + 1;
    ((if month < 10 { month + 3 } else { month - 9 }) as u32, day as u32)
}

// ---- While the punch lasts ----

/// One frame: the emitters that keep running or come again during a punch, and the glow of a
/// Rayman's Fist. Called before `weapon_punch::update`.
pub fn update(player: &mut Player, rand: &mut Rand, dt: f32) {
    if !dt.is_finite() || dt <= 0. {
        return;
    }
    let mut state = std::mem::take(&mut player.punches);
    rayman(player, &mut state);
    match player.pose.interaction.as_ref().filter(|a| !a.build).map(|a| (a.target, a.elapsed)) {
        Some((target, elapsed)) => {
            state.streak += dt * 1000.;
            if !player.invisible {
                burst(player, &mut state, target, elapsed, rand, dt);
            }
        }
        None => {
            state.streak = 0.;
            state.reset();
        }
    }
    player.punches = state;
}

fn burst(player: &mut Player, state: &mut State, target: [f32; 2], elapsed: f32, rand: &mut Rand, dt: f32) {
    let body = Body::of(player);
    let scale = crate::clothing::area_items::scale(player);
    let hand = player.clothing[HAND];
    if let Some(emit) = state.lasting {
        let emit = Emit { at: body.at(0., 0.), target, ..emit };
        let emit = finish(player, emit);
        player.v2.hold(SLOT, emit);
    }
    if let Some((emit, [x, y])) = state.follows {
        let from = root(player, state.kind);
        let speed = player.velocity[0];
        let angle = if state.kind == 205 && speed.abs() > 0.1 {
            if speed < 0. { -180. } else { 0. }
        } else {
            emit.angle
        };
        let emit = finish(player, Emit { at: [from[0] + x, from[1] + y], angle, ..emit });
        player.v2.hold(SLOT + 3, emit);
    }
    match state.kind {
        PET_LASER => {
            // 5.63 1403e78b0. The offset is a place in the world, as in the original.
            let spot = body.hand(player.pose.angles[1], 6., 4.);
            let offset = step(spot, bearing(spot, target), 8.);
            let angle = if player.facing_left { 180. } else { 0. };
            let emit = finish(player, Emit { offset, angle, target, ..Emit::new(0x134, body.at(0., 0.)) });
            player.v2.hold(SLOT + 1, emit);
        }
        // Once, on the first frame.
        HONOR_GUARD if elapsed < 0.005 => {
            send(player, Emit { target, ..Emit::new(0x4c, body.at(0., -12.)) });
        }
        _ => {}
    }
    state.timer -= dt;
    if state.timer > 0. {
        return;
    }
    match state.kind {
        // Ultra Sportsball Bat: balls from the floating bat, 5.43 only.
        173 if elapsed < BURST => {
            let Some(bat) = player.clothing_punches.aimed.bat() else { return };
            state.timer += 0.04;
            let side = 6. * body.dir;
            let at = [bat[0] + side, bat[1]];
            let angle = bearing(at, target);
            send(player, Emit { angle, ..Emit::new(0x21f, at) });
            send(player, Emit { angle, target, ..Emit::new(0x211, at) });
            send(player, Emit { angle, target, offset: [side, 0.], ..Emit::new(0x212, bat) });
        }
        // Turkey Sucker, `AddPunchParticles` (5.43 only): both run from the target, or from four
        // tiles towards it, to the wearer.
        177 => {
            state.timer = 0.1;
            let seat = body.on_seat(player);
            let to = seat.at(0., (body.lift - 14.) * scale[1]);
            let away = (target[0] - to[0]).hypot(target[1] - to[1]);
            let at = if away > 128. { step(to, bearing(to, target), 128.) } else { target };
            for kind in [0x220, 0x221] {
                send(player, Emit { target: to, ..Emit::new(kind, at) });
            }
        }
        // The Battle Wyvern, 1403e8cc6.
        190 if elapsed < BURST => {
            state.timer = 0.075;
            state.frame = (state.frame + 1) % 3;
            let at = body.at(28. * scale[0], -10. * scale[1]);
            send(player, Emit { angle: state.frame as f32, target, ..Emit::new(0x286, at) });
        }
        111 if hand == EMERALD_DAGGERS => {
            // `EmitPunchParticles_EmeraldDaggers`, 5.43 only, unverified in 5.63.
            state.timer = 0.125;
            let from = body.at(0., -13.);
            let aim = bearing(from, target);
            let frames = Some([12 + rand.int(0, 2), 4]);
            let goal = step(from, aim, 32.);
            send(player, Emit { angle: aim, target: goal, frames, ..Emit::new(0x17d, step(from, aim, 14.)) });
        }
        111 if hand == ALL_SEEKER => {
            // `EmitPunchParticles_AllSeeker`, 5.43 only, unverified in 5.63.
            state.timer = 0.125;
            let at = near(rand, target, 4.);
            send(player, Emit::new(0x17f, at));
        }
        _ => {
            if let Some((emit, rate)) = state.repeats.filter(|_| elapsed < BURST) {
                state.timer = rate;
                send(player, Emit { at: body.at(0., 0.), angle: 0., target, single: true, ..emit });
            }
        }
    }
}

/// `UpdatePunchRayman`: a glow behind the fist that turns with the level, and the fist that
/// flies off when the button is let go (0x37 at 5.63 `1403eed97`).
fn rayman(player: &mut Player, state: &mut State) {
    let body = Body::of(player);
    let at = body.at(-16., -16.);
    let power = &player.punch_power;
    if power.charging {
        let level = power.level;
        let target = power.target.map(|v| v as f32 * 32. + 16.);
        state.charge = Some((level, target));
        if !player.invisible {
            let back = if player.facing_left { 180. } else { 0. };
            let emit = finish(player, Emit { angle: f32::from(level) * 45. + back, ..Emit::new(0x34, at) });
            player.v2.hold(SLOT + 2, emit);
        }
    } else if let Some((level, target)) = state.charge.take() {
        // A ghost drops the charge without a punch.
        if player.state[0] & 0x10000 == 0 && !player.invisible {
            let angle = if level >= 2 { 180. } else { 0. };
            send(player, Emit { angle, target, ..Emit::new(0x37, at) });
        }
    }
}

#[cfg(test)]
#[path = "punch_emitters_tests.rs"]
mod tests;
