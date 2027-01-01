// SPDX-License-Identifier: MIT
//! Worn items that act on the players nearby (Conquest's Helm, Howling Pineapple Crown, Royal
//! Mean Machine, the two marching batons), the instruments and other dance items, the sizes the
//! Mirage Platform and similar things give an avatar, and the slide down a Slippery Flag Pole.
//! The items that make others dance are in `body_effects`.
//!
//! 5.63: helm 1403f6d00, crown 1403f7090, truck 1403f7250, batons 1403f61b0 / 1403f78e0,
//! `UpdateDance` 1403e1f00 with bongo 1403e2a80, guitar 1403e2d70, lyre 1403e2ff0, pan flute
//! 1403e3290, saxophone 1403e3500, tambourine 1403e3860 and trumpet 1403e3a30,
//! `StopDancingIfTimerIsUp` 1403dfd80, `TryUpdateSpecialDance` 1403fa410, dance waves
//! 1403f9da0, maracas 1403f9e60 / 1403fa120, `UpdateDanceMarch` 1403fb090, magnifier 1403b8b10,
//! `ActiveSlipperyJumpDown` 1403a85b0.
//! Statements marked "5.43" were not checked in the 5.63 code.
use crate::{
    avatar::Player,
    avatar_animation::{approach_angle, AnimationState, PlayerAnimation},
    emotes::{Emote, EmoteEffect, Mood},
    items::ItemDatabase,
    world::World,
};
use std::{collections::BTreeMap, f32::consts::TAU};

const HAT: usize = 0;
const SHOES: usize = 3;
const HAND: usize = 5;
const BACK: usize = 6;

const CROWN: u16 = 8516;
/// Band Leader's Baton and Parade Leader's Baton; 5.43 only knows the first.
const BATONS: [u16; 2] = crate::clothing::baton::ITEMS;
const MARACAS: u16 = 3594;
const PARTY_BLASTER: u16 = 3300;
const DABSTEP_SHOES: u16 = 6780;
const FLOATING_SPEAKERS: u16 = 7670;
/// Centaur Legs and Jet Ski Chariot: their wearers dance without moving the feet.
const STILL_FEET: [u16; 2] = [13120, 10390];
/// Mirage Platform, Funhouse Mirror and The Fattenator.
const MIRAGE_PLATFORM: u16 = 6296;
const FUNHOUSE_MIRROR: u16 = 1872;
const FATTENATOR: u16 = 8498;
const FLAG_POLE: u16 = 7952;

const NOTE: i32 = 0x16;
const SECOND_NOTE: i32 = 0x17;
const SONIC_WAVE: i32 = 0xa3;
const TRUMPET_NOTE: i32 = 0x172;
const BONGO_NOTE: i32 = 0x173;

/// How long a music punch keeps an instrument playing.
const MUSIC_PUNCH_MS: u64 = 1500;

/// What an item does to the others within its reach.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Aura {
    Helm = 0,
    Crown = 1,
    Truck = 2,
    Baton = 3,
}
const AURA_ITEMS: [(usize, u16, Aura); 5] = [
    (HAT, 7102, Aura::Helm),
    (HAT, CROWN, Aura::Crown),
    (SHOES, 13260, Aura::Truck),
    (HAND, BATONS[0], Aura::Baton),
    (HAND, BATONS[1], Aura::Baton),
];

/// How long the avatar has been within reach, and whether it has reacted already.
#[derive(Clone, Copy, Debug, Default)]
struct Affected {
    time: f32,
    been: bool,
}

#[derive(Clone, Debug)]
pub struct State {
    /// Helm, crown and truck.
    affected: [Affected; 3],
    /// Marching because of a baton.
    marching: bool,
    /// Maracas sounds to play: the item's own (true) or the clatter.
    shakes: Vec<bool>,
    /// When a music punch stops the instrument, on the pose's clock.
    stop: Option<u64>,
    /// Seconds the slide down a flag pole is still shown.
    slide: f32,
    scale: [f32; 2],
    wanted: [f32; 2],
}
impl Default for State {
    fn default() -> Self {
        Self {
            affected: Default::default(),
            marching: false,
            shakes: Vec::new(),
            stop: None,
            slide: 0.,
            scale: [1.; 2],
            wanted: [1.; 2],
        }
    }
}

// ---- Items that act on others ----

/// Every avatar of the world once per update, after `body_effects::update_dances`: reacts to
/// the items others wear within reach, and plays the maracas.
///
/// An item reaches its tile range times 32 px, between the middles of the two avatars, and
/// never its own wearer. Helm, crown and truck act once after 0.1 s on someone who stands
/// still, and again only after that player left the reach.
pub fn update(actors: &mut BTreeMap<i32, Player>, db: &ItemDatabase, dt: f32) {
    let file = |id: u16| {
        db.records.get(id as usize).map(|i| String::from_utf8_lossy(&i.extra_file).into_owned()).filter(|f| !f.is_empty())
    };
    let mut sources = Vec::new();
    for (&id, player) in actors.iter() {
        let looks = player.looks();
        for (_, item, aura) in AURA_ITEMS.into_iter().filter(|&(slot, item, _)| looks[slot] == item) {
            let tiles = db.records.get(item as usize).and_then(|i| i.extension_v10).map_or(0, |v| v[0]);
            sources.push((id, player.center_point(), tiles as f32 * 32., aura));
        }
    }
    for (&id, player) in actors.iter_mut() {
        for own in std::mem::take(&mut player.area.shakes) {
            match own.then(|| file(MARACAS)) {
                None => player.sound("audio/clatter2.wav"),
                Some(Some(name)) => player.sound(name),
                Some(None) => {}
            }
        }
        let at = player.center_point();
        let near = |wanted: Aura| {
            sources.iter().any(|&(source, from, range, aura)| {
                source != id && aura == wanted && (from[0] - at[0]).hypot(from[1] - at[1]) < range
            })
        };
        let still = player.velocity == [0.; 2] && player.grounded && !player.dead && !player.extra.seat.sitting;
        for aura in [Aura::Helm, Aura::Crown, Aura::Truck] {
            let idle = idle(player);
            let affected = &mut player.area.affected[aura as usize];
            if !still || !idle && affected.time <= 0. {
                continue;
            }
            if !near(aura) {
                *affected = Affected::default();
                continue;
            }
            affected.time += dt;
            if !idle || affected.time <= 0.1 || affected.been {
                continue;
            }
            affected.been = true;
            match aura {
                Aura::Truck => player.pose.squish(),
                Aura::Crown => {
                    // 5.43: the scream when the item names no file.
                    player.sound(file(CROWN).unwrap_or_else(|| "audio/wscream.wav".into()));
                    player.pose.act(b"/omg");
                }
                _ => {
                    player.pose.act(b"/omg");
                }
            }
        }
        march_along(player, still, near(Aura::Baton));
    }
}

fn idle(player: &Player) -> bool {
    player.pose.state == AnimationState::Idle && player.pose.interaction.is_none()
}

/// 5.63 1403f61b0: a baton starts the march at once and ends it with its reach.
fn march_along(player: &mut Player, still: bool, near: bool) {
    let marches = player.pose.emote() == Some(Emote::March);
    if !still {
        if marches {
            player.pose.state = AnimationState::Idle;
        }
        player.area.marching = false;
    } else if player.area.marching && !marches {
        player.area.marching = false;
    } else if near {
        if !player.area.marching && idle(player) {
            player.area.marching = true;
            player.pose.act(b"/march");
        }
    } else if player.area.marching {
        player.pose.state = AnimationState::Idle;
        player.area.marching = false;
    }
}

// ---- Instruments ----

/// An instrument in the hand has a dance of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Instrument {
    /// The Lightning Guitar (true) shows no notes.
    Guitar(bool),
    Tambourine,
    Saxophone,
    Bongo,
    Trumpet,
    PanFlute,
    Lyre,
    Bagpipes,
}
pub fn instrument(player: &Player) -> Option<Instrument> {
    Some(match player.looks()[HAND] {
        1570 | 1710 | 1712 | 6044 | 10526 => Instrument::Guitar(false),
        12992 => Instrument::Guitar(true),
        1714 => Instrument::Tambourine,
        4644 => Instrument::Saxophone,
        9618 => Instrument::Bongo,
        9620 => Instrument::Trumpet,
        10816 => Instrument::PanFlute,
        7246 => Instrument::Lyre,
        7996 => Instrument::Bagpipes,
        _ => return None,
    })
}

/// Arm speed of the instruments: slow between the two ends of a stroke, fast on the way there.
fn stroke(angle: f32, low: f32, high: f32) -> f32 {
    if (low..=high).contains(&angle) { 20. } else { 600. }
}

impl PlayerAnimation {
    /// `UpdateDance` and the floss for someone who holds an instrument. False when the ordinary
    /// dance goes on: the pan flute only plays in `/dance`.
    pub(crate) fn play(&mut self, instrument: Instrument, emote: Emote, dt: f32) -> bool {
        if instrument == Instrument::PanFlute && emote != Emote::Dance {
            return false;
        }
        self.timer += dt;
        if !matches!(instrument, Instrument::Guitar(_)) {
            self.phase &= 1;
        }
        let first = self.sub == 0;
        let either = |a: f32, b: f32| if first { a } else { b };
        // Target and speed of each arm, and whether the second arm's arrival turns the stroke.
        let (arms, turns) = match instrument {
            Instrument::Guitar(_) => {
                self.body_frame = 26 + (self.phase & 1);
                ([(260., 600.), (either(315., 345.), 200.)], true)
            }
            Instrument::Tambourine => {
                self.body_frame = 8;
                let target = if self.phase == 0 { either(135., 160.) } else { either(45., 70.) };
                ([(330., 70.), (target, 300.)], true)
            }
            Instrument::Saxophone => {
                self.body_frame = 28;
                let speeds = [stroke(self.angles[0], 120., 140.), stroke(self.angles[1], 290., 300.)];
                ([(either(120., 140.), speeds[0]), (either(300., 290.), speeds[1])], true)
            }
            Instrument::Bongo | Instrument::Trumpet => {
                self.body_frame = if instrument == Instrument::Bongo { 0 } else { 28 };
                // The trumpet is held higher or lower by an avatar of another height.
                let raise = match instrument {
                    Instrument::Trumpet if self.height > 1. => -20.,
                    Instrument::Trumpet if self.height < 1. => 20.,
                    _ => 0.,
                };
                let speeds =
                    [stroke(self.angles[0], raise - 140., raise - 130.), stroke(self.angles[1], -10., 10.)];
                ([(either(-130., -140.) + raise, speeds[0]), (either(10., -10.), speeds[1])], false)
            }
            Instrument::PanFlute => {
                self.body_frame = 28;
                ([(self.angles[0], 0.), (self.angles[1], 0.)], false)
            }
            Instrument::Lyre | Instrument::Bagpipes => {
                self.body_frame = 26 + self.phase;
                ([(0., 600.), (either(300., 290.), stroke(self.angles[1], 290., 300.))], true)
            }
        };
        for (angle, (target, speed)) in self.angles.iter_mut().zip(arms) {
            approach_angle(angle, target, speed * dt);
        }
        if instrument == Instrument::Saxophone {
            let nod = self.angles[1] - 295.;
            self.head = [(nod / 10.).clamp(-1., 1.), (nod / 5.).clamp(-2., 2.)];
        }
        self.approach_bob(10. * dt);
        let target = arms[1].0;
        if turns && (target - 1. ..=target + 1.).contains(&self.angles[1]) {
            self.sub = 1 - self.sub.min(1);
        }
        if self.bob[0] == self.targets[0] {
            self.targets[0] = if self.targets[0] == -2. { 1. } else { -2. };
        }
        self.bob[1] = self.bob[0];
        self.targets[1] = self.targets[0];
        if self.timer >= 1. {
            self.timer -= 1.;
            self.phase = match instrument {
                Instrument::Guitar(_) if self.phase >= 3 => 0,
                Instrument::Guitar(_) => self.phase + 1,
                _ => 1 - self.phase,
            };
            let note = match instrument {
                Instrument::Guitar(false) => Some((NOTE, 8., -23.)),
                Instrument::Saxophone | Instrument::Lyre | Instrument::Bagpipes => Some((NOTE, 16., -8.)),
                Instrument::Bongo => Some((BONGO_NOTE, 21., -8.)),
                Instrument::Trumpet | Instrument::PanFlute => Some((TRUMPET_NOTE, 26., -18.)),
                Instrument::Guitar(true) | Instrument::Tambourine => None,
            };
            if let Some((kind, x, y)) = note {
                let x = if self.left { -x } else { x };
                self.show(kind, [x, y], f32::from(u8::from(self.left)), 0.);
            }
        }
        if instrument == Instrument::Bagpipes {
            // The cheeks stay blown up, and notes escape from the bag.
            self.mood = Mood { kind: 21, left: 0.1 };
            let at = [self.rand.float(-4., 4.) - 20., self.rand.float(-4., 4.) - 40.];
            if self.rand.int(0, 6) == 0 {
                let kind = if self.rand.int(0, 3) == 0 { NOTE } else { SECOND_NOTE };
                self.show(kind, at, 0., 1.);
            }
        }
        true
    }

    fn show(&mut self, kind: i32, point: [f32; 2], angle: f32, scale: f32) {
        self.effects.push(EmoteEffect::Particle { kind, point, angle, scale });
    }
}

/// `PUNCH_TYPE_MUSIC` (5.43): the punch turns into a dance, which an instrument ends 1.5 s
/// after the last punch. Call it once per punch, after `weapon_punch::begin`.
pub fn punched(player: &mut Player) {
    let music = |a: &crate::avatar_animation::HandAction| !a.build && a.weapon.kind == crate::weapon_punch::MUSIC;
    if let Some(action) = player.pose.interaction.as_ref().filter(|a| music(a)) {
        let target = action.target;
        crate::world_music::trumpet(player, target);
        player.area.stop = Some(player.pose.clock + MUSIC_PUNCH_MS);
        player.pose.act(b"/dance");
    }
}

// ---- Around the pose update ----

/// The pose before `PlayerAnimation::update`.
pub struct Before {
    state: AnimationState,
    bob: [f32; 2],
    targets: [f32; 2],
    angles: [f32; 2],
    phase: u8,
    sub: u8,
    next_step: bool,
}

/// Call right before `PlayerAnimation::update`.
pub fn before(player: &mut Player, dt: f32) -> Before {
    player.pose.instrument = instrument(player);
    player.pose.height = player.area.scale[1];
    player.area.slide = (player.area.slide - dt).max(0.);
    let pose = &player.pose;
    Before {
        state: pose.state,
        bob: pose.bob,
        targets: pose.targets,
        angles: pose.angles,
        phase: pose.phase,
        sub: pose.sub,
        next_step: pose.next_step,
    }
}

/// Call right after `PlayerAnimation::update`: what dance items add to a dance, the march of a
/// baton's holder and the slide down a flag pole.
pub fn after(player: &mut Player, before: &Before, dt: f32) {
    if player.pose.interaction.is_some() {
        return;
    }
    let worn = player.looks();
    match player.pose.state {
        AnimationState::Emote(emote) if before.state == player.pose.state => dance(player, &worn, emote, before),
        AnimationState::Idle | AnimationState::Walk if BATONS.contains(&worn[HAND]) => {
            lead(player, before, dt);
        }
        AnimationState::Air if player.area.slide > 0. && player.velocity[1] >= 0. => {
            // 5.43 `UpdateJump`: arms out to the sides instead of up.
            let pose = &mut player.pose;
            pose.angles = before.angles;
            for (angle, target) in pose.angles.iter_mut().zip([115., 245.]) {
                approach_angle(angle, target, 200. * dt);
            }
            pose.body_frame = 3;
        }
        _ => {}
    }
}

fn dance(player: &mut Player, worn: &[u16; 9], emote: Emote, before: &Before) {
    if !matches!(emote, Emote::Dance | Emote::Dab | Emote::Floss | Emote::Dance3 | Emote::March) {
        return;
    }
    if emote == Emote::Dance && STILL_FEET.contains(&worn[SHOES]) {
        player.pose.bob = [0.; 2];
    }
    let plays = match player.pose.instrument {
        Some(Instrument::PanFlute) => emote == Emote::Dance,
        Some(_) => matches!(emote, Emote::Dance | Emote::Floss),
        None => false,
    };
    if plays {
        if player.area.stop.is_some_and(|stop| stop < player.pose.clock) {
            player.area.stop = None;
            player.pose.state = AnimationState::Idle;
        }
        return;
    }
    let loud = worn[HAND] == PARTY_BLASTER || worn[BACK] == FLOATING_SPEAKERS;
    let pose = &mut player.pose;
    // Not looked up for /dance3, which 5.43 does not have.
    if loud && emote != Emote::Dance3 {
        pose.body_frame = 17;
    }
    let odd = before.phase & 1 == 1;
    let shoes = worn[SHOES] == DABSTEP_SHOES && matches!(emote, Emote::Dab | Emote::Dance3);
    if loud || shoes {
        let angle = pose.angles[0];
        let arm = |target: f32| (target - 1. ..=target + 1.).contains(&angle);
        let wave = match emote {
            Emote::Dance => pose.sub != before.sub,
            Emote::Dab => odd && arm(100.) && pose.rand.int(0, 8) == 0,
            Emote::Dance3 => odd && arm(-135.) && pose.rand.int(0, 8) == 0,
            // Steps 4 and 9 wait for the beat with the arms in place.
            Emote::Floss => pose.phase != before.phase || matches!(before.phase, 4 | 9),
            _ => false,
        };
        if wave {
            let size = pose.rand.float(10., 100.);
            let angle = pose.rand.float(0., 360.);
            let at = if worn[HAND] == PARTY_BLASTER {
                [12., -6.]
            } else if shoes {
                [0.; 2]
            } else {
                [0., -32. + ((pose.clock % 1000) as f32 / 1000. * TAU).sin() * 4.]
            };
            pose.show(SONIC_WAVE, at, angle, size);
        }
    }
    // The maracas shake at both ends of a hop.
    if worn[HAND] == MARACAS && emote != Emote::March && pose.targets[0] != before.targets[0] {
        let landing = before.targets[0] == -2.;
        let own = match emote {
            Emote::Dance => odd == landing,
            Emote::Floss => (pose.phase & 1 == 1) != landing,
            _ => odd != landing,
        };
        player.area.shakes.push(own);
    }
}

/// Whoever holds a baton marches instead of standing and walking, with the baton arm out while
/// standing.
fn lead(player: &mut Player, before: &Before, dt: f32) {
    use AnimationState::{Air, Idle, Walk};
    let standing = player.pose.state == Idle;
    // Ghosts stand as usual.
    if !matches!(before.state, Idle | Walk | Air) || standing && player.state[0] & 1 << 16 != 0 {
        return;
    }
    let pose = &mut player.pose;
    if standing || before.state == Walk {
        (pose.bob, pose.targets, pose.angles) = (before.bob.map(|v| v.clamp(-2., 1.)), before.targets, before.angles);
        (pose.phase, pose.sub, pose.next_step) = (before.phase, before.sub, before.next_step);
    }
    let arm = pose.angles[1];
    pose.march(dt);
    if standing {
        pose.angles[1] = arm;
        approach_angle(&mut pose.angles[1], -45., 384. * dt);
    }
    if pose.medium.wet {
        pose.body_frame = pose.wet_face();
    }
}

// ---- Slippery Flag Pole ----

/// Call while gravity acts on the avatar, with the tile its middle is in and whether that tile
/// is under water. The slide is shown for 0.1 s after the last call.
pub fn fall_over(player: &mut Player, foreground: u16, wet: bool) {
    if foreground == FLAG_POLE && !wet {
        player.area.slide = 0.1;
    }
}

// ---- Size ----

const SMALLER: [f32; 4] = [0.5, 0.55, 0.6, 0.65];
const BIGGER: [f32; 6] = [1.25, 1.3, 1.35, 1.4, 1.45, 1.5];

/// The size a Mirage Platform in column `x` gives a player: bigger over even columns, smaller
/// over odd ones, and which of the sizes depends on the column and the user ID.
fn mirage(x: usize, user_id: i32) -> f32 {
    let x = i32::from(x as u8);
    let sizes: &[f32] = if x & 1 == 0 { &BIGGER } else { &SMALLER };
    sizes[x.wrapping_add(user_id).rem_euclid(sizes.len() as i32) as usize]
}

/// Moves the avatar's size towards the one its place, state and hand item give it. Call it once
/// per update for every avatar.
///
/// 5.63 confirms the Mirage Platform and its sizes; the rest and the speed are 5.43
/// (`UpdateFromNetAvatar`, `OnUpdate`).
pub fn resize(player: &mut Player, world: &World, dt: f32) {
    if !player.dead {
        let tile = crate::hazards::center_tile(world, player.position, player.size);
        let x = tile.map_or(0, |i| i % world.width as usize);
        let tile = tile.and_then(|i| world.tiles.get(i));
        let bit = |n: u32| player.state[1] >> n & 1 != 0;
        player.area.wanted = match tile {
            _ if player.pose.emote() == Some(Emote::Squish) => [1.5, 0.75],
            Some(t) if t.foreground == MIRAGE_PLATFORM => [mirage(x, player.user_id.unwrap_or(0)); 2],
            Some(t) if t.background == FUNHOUSE_MIRROR && x & 1 == 0 => [1.5, 0.75],
            Some(t) if t.background == FUNHOUSE_MIRROR => [0.75, 1.5],
            _ if bit(29) => [1.5, 0.75],
            _ if bit(10) => [0.5; 2],
            _ if bit(13) => [1.25; 2],
            _ if player.clothing[HAND] == FATTENATOR => [1.25, 1.],
            _ => [1.; 2],
        };
    }
    let step = 2. * dt;
    for (scale, wanted) in player.area.scale.iter_mut().zip(player.area.wanted) {
        *scale = if *scale < wanted { (*scale + step).min(wanted) } else { (*scale - step).max(wanted) };
    }
}

/// How wide and tall the avatar is drawn, about its feet.
pub fn scale(player: &Player) -> [f32; 2] {
    player.area.scale
}
/// Where something at `anchor` goes for an avatar whose feet are drawn at `feet`.
pub fn place(player: &Player, anchor: [f32; 2], feet: [f32; 2]) -> [f32; 2] {
    [0, 1].map(|i| feet[i] + (anchor[i] - feet[i]) * player.area.scale[i])
}

#[cfg(test)]
#[path = "area_items_tests.rs"]
mod tests;
