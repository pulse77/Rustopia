// SPDX-License-Identifier: MIT
//! What skates, jet skis, the star fighters and mud throw up under their wearer.
//!
//! Read from 5.43 only: `AddClothingParticles` 140a1bd60 (ARD:3566 figure skates, ARD:4229 water
//! and mud), `AddClothingParticles_CheckJetSki` 140a26430, `_CheckStarFighter` 140a26d20 and
//! `_CheckNarwhalTuskStaff` 140a268d0. The kinds are in the 5.63 particle tables.
use crate::{
    avatar::Player,
    clothing::particles::Wearer,
    items::ItemDatabase,
    particle_v2::{Emit, Outbox},
    world::Tile,
};

const SHOES: usize = 3;
const HAND: usize = 5;
const FIGURE_SKATES: u16 = 5418;
const JET_SKI: u16 = 7518;
const GOLDEN_JET_SKI: u16 = 7530;
const SLEDDING_PENGUIN: u16 = 10404;
const GO_ANYWHERE: u16 = 9648;
const NEPTUNES_CHARIOT: u16 = 11012;
const REBEL: u16 = 9136;
const IMPERIAL: u16 = 9138;
/// Slots of `particle_v2::Key` beside those of `emitters`.
const RIDE: u32 = (1 << 24) + 0xfffd;
/// `META_PE_SPLASH_WATER` and `META_PE_SPLASH_MUD`.
const WATER: i32 = 0xe8;
const MUD: i32 = 0x119;
/// `META_PE_SPLASH360`.
const SPLASH: i32 = 0x24;
/// The ticks of `AddClothingParticles`.
const FAST: f32 = 0.1;

/// What the wearer landed on last.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Floor {
    #[default]
    Plain,
    Mud,
    /// Ice, in the colour of its seed.
    Ice([u8; 4]),
}
impl Floor {
    pub fn of(tile: &Tile, items: &ItemDatabase) -> Self {
        let id = usize::from(tile.foreground);
        match items.records.get(id).map_or(0, |item| item.action) {
            128 => Self::Mud,
            action if action == 29 || id == 5602 => {
                let seed = items.records.get(id + 1).map_or(u32::MAX, |seed| seed.seed_color);
                Self::Ice(crate::avatar_render::color(seed))
            }
            _ => Self::Plain,
        }
    }
}

/// What `update` cannot see for itself, and its clock.
#[derive(Clone, Copy, Debug)]
pub struct State {
    pub floor: Floor,
    /// The colour of the worn shoes' seed.
    jet: [u8; 4],
    clock: f32,
    /// Off the ground since a jump.
    jumped: bool,
}
impl Default for State {
    fn default() -> Self {
        Self { floor: Floor::Plain, jet: [255; 4], clock: 0., jumped: false }
    }
}
impl State {
    pub fn shod(&mut self, shoes: u16, items: &ItemDatabase) {
        let seed = items.records.get(usize::from(shoes) + 1);
        self.jet = seed.map_or([255; 4], |seed| crate::avatar_render::color(seed.seed_color));
    }
}
fn rgb([r, g, b, _]: [u8; 4]) -> [f32; 3] {
    [r, g, b].map(|v| f32::from(v) / 255.)
}

/// `put` adds one of the older particles: its kind, place, angle and both values.
pub fn update(
    player: &Player,
    state: &mut State,
    dt: f32,
    out: &mut Outbox,
    mut put: impl FnMut(i32, [f32; 2], f32),
) {
    state.clock += if dt.is_finite() { dt.clamp(0., 0.25) } else { 0. };
    let fast = state.clock > FAST;
    if fast {
        state.clock %= FAST;
    }
    let floor = state.floor;
    // 5.43 sets this in `OnJump`; springs count here too.
    state.jumped |= player.velocity[1] < 0.;
    let landed = player.velocity[1] == 0. && std::mem::take(&mut state.jumped);
    if player.invisible || player.dead {
        return;
    }
    let w = Wearer::of(player);
    let m = w.motion;
    let [x, y] = w.feet;
    let (rolling, behind) = (m.velocity[0] != 0., if m.left { 0. } else { 180. });
    let wake = [x - if m.left { -15. } else { 15. }, y];
    if player.surfing() && m.wet && rolling && fast {
        put(WATER, wake, behind);
    }
    if floor == Floor::Mud && rolling && player.state[1] & 1 == 0 {
        put(MUD, wake, behind);
    }
    if landed && w.worn[SHOES] == GO_ANYWHERE && !m.wet && !m.ghost && !player.extra.seat.sitting {
        put(SPLASH, [x, y - 8.], 0.);
    }
    if landed && w.worn[SHOES] == NEPTUNES_CHARIOT && !m.ghost && w.worn[1] != super::shots::STEALTH_DEVICE {
        put(SPLASH, [x, y - 8.], 0.);
    }
    let emit = |kind: u32| Emit { net_id: w.net_id, facing_left: m.left, ..Emit::new(kind, w.feet) };
    let shoes = w.worn[SHOES];
    match (shoes, floor) {
        (FIGURE_SKATES, Floor::Ice(colour)) if m.on_ground && rolling => {
            out.hold(RIDE, Emit { tint: rgb(colour), angle: 180. - behind, ..emit(0x30) });
        }
        (JET_SKI | GOLDEN_JET_SKI | SLEDDING_PENGUIN, _) if (player.surfing() || m.on_ground) && rolling => {
            out.hold(RIDE, jet(player, shoes, state.jet, emit(if shoes == SLEDDING_PENGUIN { 0x238 } else { 0x96 })));
        }
        _ => {}
    }
    if crate::body_effects::fighter(player) && m.velocity != [0.; 2] {
        let (exhaust, trail, back) = if shoes == REBEL { (0x123, 0x124, 20.) } else { (0x11f, 0x120, 24.) };
        let dir = if m.left { -1. } else { 1. };
        out.hold(RIDE, Emit { offset: [-32. * dir, -15.], ..emit(exhaust) });
        // The original starts one beside each new exhaust, which lasts half a second; both of them
        // are one emission every 0.05 s.
        let at = [x - back * dir, y + 7.];
        out.hold(RIDE - 1, Emit { at, angle: if m.left { 180. } else { 90. }, ..emit(trail) });
        debug_assert!(matches!(shoes, REBEL | IMPERIAL));
    }
    narwhal(player, &w, out);
}

fn jet(player: &Player, shoes: u16, colour: [u8; 4], emit: Emit) -> Emit {
    let left = player.facing_left;
    let lean = if shoes == GOLDEN_JET_SKI { 13. } else { 10. };
    Emit {
        angle: 90. + if left { lean } else { -lean },
        tint: if shoes == SLEDDING_PENGUIN { [1.; 3] } else { rgb(colour) },
        offset: [0., if shoes == SLEDDING_PENGUIN && player.state[0] & 1 << 16 != 0 { -10. } else { 0. }],
        ..emit
    }
}

/// The Narwhal Tusk Staff and the fish one: a splash, or a splash and a fish, every frame of the
/// punch.
fn narwhal(player: &Player, w: &Wearer, out: &mut Outbox) {
    const WATERFALL: u8 = 102;
    let Some(action) = player.pose.interaction.as_ref().filter(|a| !a.build && a.weapon.kind == WATERFALL) else {
        return;
    };
    let kinds: &[u32] = match w.worn[HAND] {
        7470 => &[0x9a],
        9738 if player.state[0] & 1 << 16 == 0 => &[0x23, 0x191],
        _ => return,
    };
    let sitting = player.extra.seat.sitting && w.worn[HAND] == 9738;
    let side = if w.motion.left { 10. } else { -10. };
    let at = if sitting { [w.feet[0], w.feet[1] - 30.] } else { [w.feet[0] + side, w.feet[1] - 24.] };
    let target = action.target;
    let angle = (target[1] - at[1]).atan2(target[0] - at[0]).to_degrees();
    for &kind in kinds {
        let emit = Emit { at, angle, target, net_id: w.net_id, facing_left: w.motion.left, ..Emit::new(kind, at) };
        out.emit(Emit { single: true, ..emit });
    }
}

#[cfg(test)]
#[path = "trails_tests.rs"]
mod tests;
