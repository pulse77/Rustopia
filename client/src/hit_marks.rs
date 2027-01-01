// SPDX-License-Identifier: MIT
//! Emitters that belong to an avatar but to none of its clothes: the mark that a weapon leaves on
//! whoever it hit (`OnHitVFX`, 5.63 14050e110 and 1403b63a0) and the puffs of the double-tap dash
//! (1405159ac, 1405159e4).
//!
//! 5.63 can also show a mark from an XML file that the item names (ItemInfo +0x7a8, for the time
//! at +0x7c8). That is not done here.
use crate::{avatar::Player, particle_v2::Emit};

/// Far from the slots of worn items, which are item ids times 16.
const SLOT: u32 = u32::MAX - 31;

/// `m_onHitEffectType` and what is left of `m_onHitEffectDuration`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HitMark {
    kind: u32,
    left: f32,
}
impl HitMark {
    /// `by` is the weapon, `other` its `otherPlayerHitParticle`.
    pub fn new(by: i32, other: i32) -> Self {
        let kind = match by {
            10442 => 599,
            10578 => 619,
            10800 => 732,
            11312 => 955,
            14154 => 1798,
            _ => u32::try_from(other).unwrap_or(0),
        };
        Self { kind, left: if by == 10578 { 8. } else { 3. } }
    }
}

/// `m_renderData.m_pos`: the point between the feet.
fn feet(player: &Player) -> [f32; 2] {
    [(player.position[0] + player.size[0] * 0.5).floor(), (player.position[1] + player.size[1]).floor()]
}

/// Once per frame: the mark follows its avatar until its time is over.
pub fn update(player: &mut Player, dt: f32) {
    let mark = &mut player.extra.hit_mark;
    if mark.kind == 0 {
        return;
    }
    mark.left -= dt;
    if mark.left <= 0. {
        *mark = HitMark::default();
        return;
    }
    let kind = mark.kind;
    let [x, y] = feet(player);
    let offset = [0., crate::avatar_render::body_lift(player)];
    player.v2.hold(SLOT, Emit { offset, ..Emit::new(kind, [x, y - 16.]) });
}

/// Every frame of a double-tap dash.
pub fn dash(player: &mut Player) {
    let at = feet(player);
    let angle = if player.facing_left { 1. } else { -1. };
    player.v2.emit(Emit { angle, net_id: player.net_id, ..Emit::new(0x1dd, at) });
    player.v2.emit(Emit { angle, ..Emit::new(0x1c8, at) });
}

#[cfg(test)]
#[path = "hit_marks_tests.rs"]
mod tests;
