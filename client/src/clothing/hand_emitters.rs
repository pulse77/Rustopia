// SPDX-License-Identifier: MIT
//! ParticleV2 emitters that belong to one item in the hand (or the shirt of the Tactical Stealth
//! Espionage Device) and are drawn by the item's own class: what runs while it is worn, what a
//! punch adds, and what a hit leaves on the tile. `punch_emitters` has the ones of punch types.
//!
//! Compared with the 5.63 code: the Torch of Enlightenment (`140089500`), the Doomsday Warhammer
//! (`1402d08b0`), the Bow of the Rainbow (`140338820`) and Mek'leth (`14017d6d0`, but not its
//! callback). Everything else is 5.43 only, unverified in 5.63: Neptune's Trident `140817ab0`,
//! the Mystic Battle Lance, the staff 10018, the Staff of Deepest Winter's hit and the shirt.
//! Nothing here was compared with the running game.
use crate::{
    avatar::Player,
    avatar_animation::AnimationState,
    emotes::Rand,
    particle_v2::Emit,
    punch_effects::{Body, bearing, step},
};

const SHIRT: usize = 1;
const HAND: usize = 5;
const TROUSERS: usize = 2;

const WARHAMMER: u16 = 9606;
const TRIDENT: u16 = 9758;
/// Has no name in the catalog; its class is `ScorpionLordStaffRenderObject`.
const SCORPION_STAFF: u16 = 10018;
/// A shirt.
const STEALTH_DEVICE: u16 = 10048;
const TORCH: u16 = 10278;
const WINTER_STAFF: u16 = 10406;
const LANCE: u16 = 10578;
const RAINBOW_BOW: u16 = 10670;
pub const MEKLETH: u16 = 12022;

/// `PUNCH_TYPE_CUSTOMIZED_PUNCH_FROM_HAND`, `_TACTICAL_STEALTH_DEVICE`, `_AVRO_DEFINED_HAND`.
const CUSTOMIZED: u8 = 111;
const STEALTH: u8 = 167;
pub const OWN_CLASS: u8 = 237;

/// The time since the last emitter of a punch, `m_HandItemPunchParticleEmitTimer`.
#[derive(Clone, Debug, Default)]
pub struct State {
    since: f32,
    rand: Rand,
}

fn slot(item: u16, index: u32) -> u32 {
    u32::from(item) * 16 + index
}
/// The target of the running punch.
fn punching(player: &Player) -> Option<[f32; 2]> {
    player.pose.interaction.as_ref().filter(|a| !a.build).map(|a| a.target)
}
fn ghost(player: &Player) -> bool {
    player.state[0] & 0x10000 != 0
}

/// One frame of a worn item. Emitters that are not asked for again stop, so taking the item off
/// needs no code.
pub fn update(player: &mut Player, dt: f32) {
    if !dt.is_finite() || dt <= 0. || player.invisible || player.dead || ghost(player) {
        return;
    }
    let mut state = std::mem::take(&mut player.hand_emitters);
    state.since += dt;
    let (net_id, facing_left) = (player.net_id, player.facing_left);
    let own = |emit: Emit| Emit { net_id, facing_left, ..emit };
    for (slot, emit) in worn(player) {
        player.v2.hold(slot, own(emit));
    }
    if let Some(emit) = strike(player, &mut state) {
        player.v2.emit(own(emit));
    }
    player.hand_emitters = state;
}

fn worn(player: &Player) -> Vec<(u32, Emit)> {
    let looks = player.looks();
    let (body, [sx, sy]) = (Body::of(player), crate::clothing::area_items::scale(player));
    let hand = looks[HAND];
    let walks = player.grounded && player.pose.interaction.is_none() && player.pose.state == AnimationState::Walk;
    match hand {
        WARHAMMER if walks && looks[TROUSERS] != 0x1896 => {
            let x = -34. * sx;
            // The original starts new sparks for as long as the last ones run; here one emitter
            // keeps running.
            vec![
                (slot(hand, 0), Emit { angle: f32::from(player.facing_left), ..Emit::new(0x158, body.at(x, 16.)) }),
                (slot(hand, 1), Emit::new(0x159, body.at(x, 0.))),
            ]
        }
        SCORPION_STAFF if walks && player.velocity[0] != 0. => {
            let angle = if player.facing_left { 180. } else { 10. };
            vec![(slot(hand, 0), Emit { angle, scale: sx, ..Emit::new(0x1c4, crate::clothing::emitters::slot_place(player)) })]
        }
        TORCH if looks[SHIRT] != 0x2740 && !crate::furniture::sleeping_on_bed(player) => {
            let seat = &player.extra.seat;
            let at = match crate::furniture::chair_position(player) {
                Some(_) if seat.item == 0x644 => return Vec::new(),
                Some([x, y]) => [x - 8. + if player.facing_left { 8. } else { -6. }, y - 40.],
                None => body.at(-7. * sx, -40. * sy),
            };
            let angle = if punching(player).is_some() { 1.5 } else { 1. };
            vec![(slot(hand, 0), Emit { angle, target: at, ..Emit::new(0x21c, crate::clothing::emitters::slot_place(player)) })]
        }
        _ => Vec::new(),
    }
}

/// What a punch sends out again and again.
fn strike(player: &Player, state: &mut State) -> Option<Emit> {
    let target = punching(player)?;
    let looks = player.looks();
    let kind = player.extra.punch_type;
    let every = match looks[HAND] {
        TRIDENT => 0.1,
        LANCE if kind == CUSTOMIZED => 0.1,
        RAINBOW_BOW if kind == CUSTOMIZED => 0.25,
        _ if looks[SHIRT] == STEALTH_DEVICE && kind == STEALTH => 0.2,
        _ => return None,
    };
    if state.since < every {
        return None;
    }
    state.since = 0.;
    let (body, [sx, sy]) = (Body::of(player), crate::clothing::area_items::scale(player));
    // The middle of the avatar, and a step along the shot.
    let centre = match crate::furniture::chair_position(player) {
        Some([x, y]) => [x, y - 16. * sy],
        None => body.at(0., -16. * sy),
    };
    let aim = bearing(centre, target);
    let tip = step(centre, aim, 8. * sx.hypot(sy));
    // `m_spearWeaponTargetAngle`: how far the spear is turned from level.
    let level = if player.facing_left { 180. } else { 0. };
    let angle = (aim - level + 180.).rem_euclid(360.) - 180.;
    Some(match looks[HAND] {
        TRIDENT => Emit { angle, target, frames: Some([2, 7]), ..Emit::new(0x18d, tip) },
        LANCE => {
            let aside = state.rand.float(-8., 8.);
            let [at, target] = [tip, target].map(|at| step(at, aim - 90., aside));
            Emit { angle, target, frames: Some([15, 9]), ..Emit::new(0x269, at) }
        }
        RAINBOW_BOW => {
            // `CalculateArrowSpot`: 16 pixels along the arm. The class is given the kind of its
            // arrow; 0x288 is PE_NEW_RAINBOW_ARROW in 5.43.
            let at = body.hand(player.pose.angles[1], 16., 0.);
            Emit { target, single: true, ..Emit::new(0x288, at) }
        }
        _ => Emit { target, frames: Some([2, 0xd]), ..Emit::new(0x1d2, body.at(-4. * sx, -16. * sy)) },
    })
}

/// The slash of Mek'leth at the start of a punch, up to six pixels beside the line to the target.
/// `count` is the number of the punch.
pub fn mekleth(player: &Player, target: [f32; 2], count: i32, rand: &mut Rand) -> Emit {
    let (body, [sx, sy]) = (Body::of(player), crate::clothing::area_items::scale(player));
    let centre = body.at(0., -player.size[1] * 0.5);
    let (sin, cos) = bearing(centre, target).to_radians().sin_cos();
    let aside = rand.float(-6., 6.);
    Emit {
        angle: body.dir,
        target,
        scale: sx,
        frames: Some([count % 2, 0]),
        ..Emit::new(0x4dc, [centre[0] - sin * aside * sx, centre[1] + cos * aside * sy])
    }
}

/// What a hit that does not break the tile leaves in the middle of it.
pub fn hit(player: &Player, at: [f32; 2]) -> Vec<Emit> {
    if player.extra.disguise != 0 || player.invisible || ghost(player) {
        return Vec::new();
    }
    let kind = player.extra.punch_type;
    let kinds: &[u32] = match player.looks()[HAND] {
        LANCE if kind == CUSTOMIZED => &[0x26a],
        WINTER_STAFF if kind != STEALTH => &[0x23c, 0x23d],
        _ => &[],
    };
    let sound = kinds == [0x26a];
    kinds.iter().map(|&kind| Emit { sound, net_id: player.net_id, ..Emit::new(kind, at) }).collect()
}

/// `OnDamagedTile` ends with [`hit`] for these two, even when that shows nothing (5.43 only,
/// unverified in 5.63).
pub fn hits_alone(player: &Player) -> bool {
    matches!(player.looks()[HAND], LANCE | WINTER_STAFF)
}

/// `ParticleSystem` 0xd1: a ball of paint from the shooter to what it hit. `item` chooses its
/// colour (5.43 `OnTileBePaintballed` 140b7eac0 and `OnAvatarBePaintBalled` 140b78e90; 5.63
/// `14050d460` and `14050c67d`).
pub fn paintball(from: [f32; 2], target: [f32; 2], item: u32) -> Emit {
    Emit { angle: item as f32, target, ..Emit::new(0xd1, from) }
}

/// The lights around somebody with the Superstar Shades at each camera flash: one on the avatar
/// and one beside it (5.63 `1403f1530`).
pub fn flash(player: &Player, rand: &mut Rand) -> [Emit; 2] {
    let (body, [sx, sy]) = (Body::of(player), crate::clothing::area_items::scale(player));
    let net_id = player.net_id;
    let beside = [body.middle + rand.float(-32., 32.), body.bottom + rand.float(-32., 0.)];
    [
        Emit { angle: 180., scale: sx, net_id, ..Emit::new(0x138, body.at(0., -8. * sy)) },
        Emit { net_id, ..Emit::new(0x139, beside) },
    ]
}

#[cfg(test)]
#[path = "hand_emitters_tests.rs"]
mod tests;
