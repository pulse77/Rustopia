// SPDX-License-Identifier: MIT
//! The Radiant Doom Staff floats behind its bearer, trails after them and comes forward for a
//! punch. `RadiantDoomStaffRenderObject`, 5.63 `RenderInFront` `140128980` and 5.43
//! `AddClothingParticles`. The dead bearer's staff is in `special_deaths`. Nothing was compared
//! with the running game.
use super::late_emitters::{Held, Seen, slot};
use crate::{
    avatar::Player,
    avatar_animation::AnimationState,
    clothing::effects::{Figure, Sprite, pulse},
    particle_v2::Emit,
    punch_effects::step,
};

pub const STAFF: u16 = 9410;
/// Flames behind a staff that moves, and the sparks of its crystal.
const TRAIL: u32 = 0x14b;
const SPARKS: u32 = 0x14c;

#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    /// The middle of the staff in the world.
    at: Option<[f32; 2]>,
    size: [f32; 2],
    moving: bool,
    clock: f64,
}
impl State {
    /// How far the staff leans, for who faces right.
    fn angle(&self) -> f32 {
        -90. * (1. + 0.08 * pulse(self.clock as u64, 8000))
    }
    /// The crystal (`m_radiantStaffFireSpot`).
    pub fn crystal(&self, left: bool) -> Option<[f32; 2]> {
        let back = if left { 16. } else { -16. };
        self.at.map(|[x, y]| [x + back * self.size[1], y - 34. * self.size[1]])
    }
}

pub(super) fn update(player: &mut Player, seen: &Seen, dt: f32, held: &mut Held) {
    if player.looks()[5] != STAFF || player.dead {
        player.clothing_punches.staff = State::default();
        return;
    }
    let mut state = player.clothing_punches.staff;
    let ([sx, sy], [x, y]) = (seen.scale, seen.base);
    let dir = if player.facing_left { -1. } else { 1. };
    // The original moves it by a share of the way every frame, taken as 60 frames a second.
    let kept = |share: f32| share.powf(dt * 60.);
    let [was_x, was_y] = state.at.unwrap_or([x, y]);
    let now = if seen.punching {
        let ahead = if player.velocity[0] == 0. { 55. } else { 70. };
        let keep = kept(0.75);
        [was_x * keep + (x + ahead * dir * sy) * (1. - keep), y - 5. * sx]
    } else {
        let bob = pulse(state.clock as u64, 4000) * 0.5 + 0.5;
        let (slow, keep) = (kept(0.95), kept(0.75));
        // At rest the bob pulls it three times as far as one frame does.
        let rest = y - 5. * sx - 15. * bob * sx;
        [was_x * slow + (x - 30. * dir) * (1. - slow), was_y * keep + rest * (1. - keep)]
    };
    state.moving = (now[0] - was_x).abs() > 0.1 * dt * 60.;
    (state.at, state.size) = (Some(now), seen.scale);
    state.clock += f64::from(dt) * 1000.;
    player.clothing_punches.staff = state;
    if player.pose.state == AnimationState::Swim {
        return;
    }
    let Some(crystal) = state.crystal(player.facing_left) else { return };
    let angle = state.angle() * dir;
    if state.moving {
        let at = [crystal[0], crystal[1] + 10. * sy];
        held.push((slot(STAFF, 0), Emit { angle, scale: sx, ..Emit::new(TRAIL, at) }, None));
    }
    // The crystal leans with the staff, around the point below it.
    let at = step([crystal[0], now[1]], angle + 90. * dir - 90., 34. * sy);
    held.push((slot(STAFF, 1), Emit { angle, scale: sx, ..Emit::new(SPARKS, at) }, None));
}

/// Moves the picture of the staff to where it floats. A mannequin's stays where the table has it.
pub(super) fn place(player: &Player, out: &mut [Sprite<'static>], fig: Figure) {
    let state = &player.clothing_punches.staff;
    let Some([x, y]) = state.at.filter(|_| player.looks()[5] == STAFF) else { return };
    let body = crate::punch_effects::Body::of(player);
    for staff in out {
        staff.anchor = [fig.center + x - body.middle, fig.bottom + y - body.bottom];
        staff.angle = state.angle() * if player.facing_left { -1. } else { 1. };
    }
}

#[cfg(test)]
#[path = "doom_staff_tests.rs"]
mod tests;
