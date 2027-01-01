// SPDX-License-Identifier: MIT
//! The Star Spangled Shield and the Pearl Sparkled Shield, which fly to what their wearer
//! punches and back to the hand.
//!
//! Read in 5.63: `StarSpangledShieldRenderObject::AddClothingParticles` `140087110`, its state
//! (`140068e70`) and `State::UpdateState` `1400d7930`, `PearlSparkledShieldRenderObject::
//! AddClothingParticles` `1400f7480`, and the cells each of them names (vtable +0x440 to +0x460).
//! `OnPunchStart` and `OnPunchStop` are from 5.43. Not compared with the running game.
use crate::{
    avatar::Player,
    particle_v2::Emit,
    punch_effects::Body,
};

const HAND: usize = 5;
const STAR: u16 = 12846;
const PEARL: u16 = 13578;
/// How much of the way is left behind in a second.
const SPEED: f32 = 5.;
/// Seconds of the way back.
const BACK: f32 = 0.2;
const SHIELD: u32 = 0x591;
const FLASH: u32 = 0x590;
const TRAIL: u32 = 0x592;
/// Seconds a flash lasts.
const FLASHES: f32 = 0.25;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Where {
    #[default]
    InHand,
    Thrown,
    /// The seconds since it turned round.
    Returning(f32),
}
#[derive(Clone, Debug, Default)]
pub struct State {
    item: u16,
    place: Where,
    at: [f32; 2],
    /// The flash at the hand: its number and the seconds left.
    flash: (u32, f32),
}

/// The cell of the item when the shield is not in the hand.
pub fn empty_hand(player: &Player) -> Option<[u32; 2]> {
    let id = player.looks()[HAND];
    let state = &player.clothing_punches.shield;
    if state.item != id || state.place == Where::InHand {
        return None;
    }
    match id {
        STAR => Some([1, 25]),
        PEARL => Some([20, 2]),
        _ => None,
    }
}

/// One update. Returns what runs, with a number for each emitter.
pub fn update(player: &mut Player, dt: f32) -> Vec<(u32, Emit)> {
    let id = player.looks()[HAND];
    let s = &mut player.clothing_punches.shield;
    if !matches!(id, STAR | PEARL) {
        *s = State::default();
        return Vec::new();
    }
    if s.item != id {
        *s = State { item: id, ..State::default() };
    }
    let mut s = std::mem::take(s);
    let hand = Body::of(player).hand(player.pose.angles[1], 6., 4.);
    let draws = super::draws(player);
    let target = player.pose.interaction.as_ref().filter(|a| !a.build).map(|a| a.target);
    s.flash.1 -= dt;
    if s.place == Where::InHand && target.is_some() {
        (s.place, s.flash) = (Where::Thrown, (s.flash.0 ^ 1, FLASHES));
    }
    // The way is measured before the state changes.
    let goal = target.filter(|_| s.place == Where::Thrown).unwrap_or(hand);
    let way = [0, 1].map(|i| goal[i] - s.at[i]);
    match &mut s.place {
        Where::Returning(age) => {
            *age += dt;
            if *age > BACK {
                (s.place, s.flash) = (Where::InHand, (s.flash.0 ^ 1, FLASHES));
            }
        }
        Where::Thrown if target.is_none() => s.place = Where::Returning(0.),
        _ => {}
    }
    s.at = if s.place == Where::InHand {
        hand
    } else {
        let first = [0, 1].map(|i| s.at[i] + SPEED * way[i] * dt);
        (1..draws).fold(first, |at, _| [0, 1].map(|i| at[i] + SPEED * (goal[i] - at[i]) * dt))
    };

    let (shield, flash, trail, pictures) = match id {
        STAR => ([13, 4], [13, 0], [14, 4], 2),
        _ => ([8, 13], [13, 1], [9, 13], 3),
    };
    let mut out = Vec::new();
    // The pearl one stays away from whoever has turned into something else, except on a seat.
    let changed = id == PEARL
        && !player.extra.seat.sitting
        && crate::clothing::transformations::form(player).is_some();
    if !changed {
        if s.place != Where::InHand {
            out.push((0, Emit { frames: Some(shield), ..Emit::new(SHIELD, s.at) }));
            if way[0].hypot(way[1]) > 2. {
                out.push((1, Emit { frames: Some(trail), variant: pictures, ..Emit::new(TRAIL, s.at) }));
            }
        }
        if s.flash.1 > 0. {
            let emit = Emit { frames: Some(flash), variant: id.into(), ..Emit::new(FLASH, hand) };
            out.push((2 + s.flash.0, emit));
        }
    }
    player.clothing_punches.shield = s;
    out
}

#[cfg(test)]
#[path = "shields_tests.rs"]
mod tests;
