//! What NPC event 5 does to a player: popcorn, puke, burps and swimming.
//! HandleNPCEvent (5.43 `140bb3600`, 5.63 `140550390`). Names from 5.43.

use crate::avatar::Player;
use crate::avatar_animation::{AnimationState, PlayerAnimation, approach_angle};
use crate::emotes::{Emote, EmoteEffect, Mood};
use crate::npcs::{Event, MINION, NpcList, TRICKSTER, TURKEY};
use crate::particle_v2::Emit;

/// Particle types.
const POPCORN: i32 = 0xce;
const PUKE: i32 = 0xdb;
/// The face with its mouth wide open.
const SICK_FACE: u32 = 11;
const BELCHES: [&str; 4] = ["audio/belch1.wav", "audio/belch2.wav", "audio/belch3.wav", "audio/belch4.wav"];

/// Seconds left of being sick: with the face for it (`m_pukeTimer`), and of the particles alone
/// (`m_pukeParticleTimer`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Queasy {
    pub face: f32,
    pub spray: f32,
}

/// Event 5 for the player `pose` belongs to: `kind` is packet byte 1 and `amount` byte 2. True
/// when pow stones (kind 1) met a burp, which kills the avatar if it is the local one.
pub fn receive(pose: &mut PlayerAnimation, kind: u8, amount: u8) -> bool {
    match kind {
        1 => return pose.emote() == Some(Emote::Burp),
        2 => _ = pose.start(Emote::Popcorn, 0, 0.),
        3 => pose.queasy.face = f32::from(amount) * 0.1,
        4 => {
            // SWIMMING, the emotion of ":O.O".
            pose.mood = Mood { kind: 21, left: f32::from(amount) };
            pose.queasy.spray = f32::from(amount);
            pose.effects.push(EmoteEffect::Sound("audio/barf.wav"));
        }
        _ => {
            if pose.start(Emote::Burp, amount, 1.) {
                pose.effects.push(EmoteEffect::Sound(BELCHES[0]));
            }
        }
    }
    false
}

/// The Turkey Sucker and its punch type.
const TURKEY_SUCKER: u16 = 10292;
const SUCKER_PUNCH: u8 = 177;

/// The emitters of turkeys and tricksters for an event that `npcs` has not taken yet:
/// ClientNPCList::Die (5.63 `140820770`, event 7) and ClientNPC::GotPacket (`140820fc0`, event 9).
pub fn emitters(event: &Event, npcs: &NpcList, local: Option<&Player>) -> Vec<Emit> {
    let Some(npc) = npcs.get(event.npc.id) else { return Vec::new() };
    let at = event.npc.pos;
    match (event.event, npc.kind) {
        (7, TURKEY | MINION) => {
            let mut all = vec![Emit { angle: 5., ..Emit::new(0x80, at) }];
            if let Some(player) = local.filter(|p| p.looks()[5] == TURKEY_SUCKER) {
                let away = (player.position[0] - at[0]).hypot(player.position[1] - at[1]);
                if away <= 32. * std::f32::consts::SQRT_2 {
                    // It went into the sucker.
                    let x = player.position[0] + player.size[0] * 0.5;
                    let y = player.position[1] + player.size[1] - 16.;
                    all.extend([0x222, 0x223].map(|kind| Emit::new(kind, [x, y])));
                }
            }
            all
        }
        (7, TRICKSTER) => vec![Emit::new(0xb2, at), Emit::new(0xdf, at)],
        (9, TURKEY | MINION) if local.is_none_or(|p| p.extra.punch_type != SUCKER_PUNCH) => {
            vec![Emit::new(0x80, at)]
        }
        _ => Vec::new(),
    }
}

impl PlayerAnimation {
    /// StartBurp (5.63 `1403dfb60`) and StartPopcorn (`1403dfc00`).
    fn start(&mut self, emote: Emote, count: u8, feet: f32) -> bool {
        if self.state == AnimationState::Dead {
            return false;
        }
        self.interaction = None;
        self.state = AnimationState::Emote(emote);
        (self.sub, self.phase, self.timer) = (count, 0, 0.25);
        self.targets = [feet; 2];
        self.angles = [0.; 2];
        true
    }

    /// UpdateBurp (5.63 `1403e0e90`): both arms rise slowly, then tremble. `sub` counts down.
    pub(crate) fn burp(&mut self, dt: f32) {
        self.approach_bob(dt * 30.);
        self.body_frame = 1;
        if self.phase == 0 {
            self.angles[1] += dt * 30.;
            self.angles[0] -= dt * 30.;
            if self.angles[0] < 0. {
                self.angles[0] += 360.;
            }
            if self.angles[1] > 120. {
                self.phase = 1;
            }
        } else {
            let tremble = ((self.clock % 100) as f32 / 100. * std::f32::consts::TAU).sin() * 5.;
            self.angles = [240. + tremble, 120. + tremble];
        }
        self.timer -= dt;
        if self.timer <= 0. {
            self.timer += self.rand.float(-0.15, 0.05) + 0.25;
            // An amount of 0 wraps, as in the original.
            self.sub = self.sub.wrapping_sub(1);
            if self.sub == 0 {
                self.state = AnimationState::Idle;
            } else {
                let belch = self.rand.int(1, 5) as usize - 1;
                self.effects.push(EmoteEffect::Sound(BELCHES[belch]));
            }
        }
    }

    /// UpdatePopcorn (5.63 `1403e73c0`): lifts the bag, throws popcorn for five seconds and
    /// lowers it again. `sub` is that step, `phase` whether the hand goes back for more.
    pub(crate) fn popcorn(&mut self, dt: f32) {
        self.approach_bob(dt * 30.);
        let near = |angle: f32, target: f32| (angle - target).abs() < 1.;
        match self.sub {
            0 => {
                self.body_frame = 8;
                approach_angle(&mut self.angles[0], 270., dt * 360.);
                if near(self.angles[0], 270.) {
                    (self.sub, self.phase, self.timer) = (1, 0, 5.);
                }
            }
            1 => {
                self.body_frame = if self.clock % 200 < 100 { 14 } else { 13 };
                if self.phase == 0 {
                    approach_angle(&mut self.angles[1], 225., dt * 600.);
                    if near(self.angles[1], 225.) {
                        self.phase = 1;
                        self.throw_popcorn();
                    }
                } else {
                    approach_angle(&mut self.angles[1], 280., dt * 900.);
                    if near(self.angles[1], 280.) {
                        self.phase = 0;
                    }
                }
                self.timer -= dt;
                if self.timer <= 0. {
                    self.sub = 2;
                }
            }
            _ => {
                self.body_frame = 0;
                approach_angle(&mut self.angles[0], 0., dt * 360.);
                approach_angle(&mut self.angles[1], 0., dt * 180.);
                if near(self.angles[0], 0.) {
                    self.state = AnimationState::Idle;
                }
            }
        }
    }

    fn throw_popcorn(&mut self) {
        let dir = if self.facing.unwrap_or(self.left) { -1. } else { 1. };
        // GetHandSpot: the shoulder, 6 px along the arm and 4 px to its side.
        let arm = (dir * self.angles[1] + 90.).to_radians();
        let side = arm - dir * std::f32::consts::FRAC_PI_2;
        let hand = [
            -7. * dir + arm.cos() * 6. + side.cos() * 4.,
            -12. + arm.sin() * 6. + side.sin() * 4.,
        ];
        for _ in 0..2 {
            let speed = self.rand.float(20., 80.);
            let angle = self.rand.float(160., 380.);
            let y = self.rand.float(-5., 5.);
            let x = self.rand.float(-5., 5.);
            let point = [hand[0] + x + 10. * dir, hand[1] + y];
            self.effects.push(EmoteEffect::Particle { kind: POPCORN, point, angle, scale: speed });
        }
        let clatter = if self.rand.int(0, 2) == 0 { "audio/clatter2.wav" } else { "audio/clatter.wav" };
        self.effects.push(EmoteEffect::Sound(clatter));
    }

    /// The size of the popcorn bag (RenderAccoutrements): it grows as the arm comes up.
    pub fn popcorn_bag(&self) -> Option<f32> {
        if self.emote() != Some(Emote::Popcorn) {
            return None;
        }
        let size = if self.sub == 1 { 1. } else { 1. - (self.angles[0] - 270.) / 90. };
        (size > 0. && size <= 1.).then_some(size)
    }

    /// Runs in every state, after `expression`. One bit of puke leaves the mouth per update.
    pub(crate) fn queasy_update(&mut self, dt: f32) {
        self.queasy.face = (self.queasy.face - dt).max(0.);
        self.queasy.spray = (self.queasy.spray - dt).max(0.);
        if self.queasy == Queasy::default() {
            return;
        }
        let left = self.facing.unwrap_or(self.left);
        let (x, angle) =
            if left { (-8., self.rand.float(170., 190.)) } else { (8., self.rand.float(350., 370.) % 360.) };
        let point = [x, self.lift - 21.];
        self.effects.push(EmoteEffect::Particle { kind: PUKE, point, angle, scale: 0. });
    }

    /// The face cell that being sick forces (RenderFace).
    pub fn sick_face(&self) -> Option<u32> {
        (self.queasy.face > 0.).then_some(SICK_FACE)
    }

    /// Whether the face shakes by up to a pixel each way: a burp or being sick (RenderFace).
    pub fn face_shakes(&self) -> bool {
        self.emote() == Some(Emote::Burp) || self.queasy.face > 0.
    }
}

#[cfg(test)]
#[path = "npc_effects_tests.rs"]
mod tests;
