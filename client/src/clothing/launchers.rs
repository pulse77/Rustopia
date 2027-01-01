// SPDX-License-Identifier: MIT
//! `LauncherRenderObject`: the Winter Light Launcher, the Cactus Cannon and the Draconic Soul
//! Cannon. They lie level on both arms, whatever the arms do otherwise, and the last two are held
//! up over the head during a punch.
//!
//! From the 5.63 code: RenderFrontArm 140059b50, RenderBackArm 140057080 and the offset
//! 140050e70. Nothing was compared with the running game.
use crate::{avatar::Player, avatar_animation::AnimationState};

const WINTER: u16 = 10442;
const CACTUS: u16 = 10800;
pub const SOUL: u16 = 11622;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hold {
    /// How far both arms and the item are moved.
    pub shift: [f32; 2],
    /// The angles the arms are drawn at, back arm first.
    pub arms: [f32; 2],
    /// Where the item is from the root of the front arm.
    pub item: [f32; 2],
}

pub fn hold(player: &Player, ms: u64) -> Option<Hold> {
    let id = player.looks()[5];
    if !matches!(id, WINTER | CACTUS | SOUL) {
        return None;
    }
    let dir = if player.facing_left { -1. } else { 1. };
    let action = player.pose.interaction.as_ref();
    let punches = action.is_some_and(|a| !a.build);
    let builds = action.is_some_and(|a| a.build);
    let state = player.pose.state;
    let level = punches || builds || matches!(state, AnimationState::Idle | AnimationState::Walk | AnimationState::Air);
    let [back, front] = player.pose.angles;
    let signed = |angle: f32| (angle + 180.).rem_euclid(360.) - 180.;
    let ready = level && -40. < signed(back) && signed(back) < -20. && -5. < signed(front) && signed(front) < 15.;
    let up = punches && id != WINTER;
    let shift = if punches {
        [super::aimed::wave(200, ms) * dir, 0.]
    } else if !builds && state == AnimationState::Walk {
        [0., player.pose.bob[0]]
    } else {
        [0.; 2]
    };
    let arms = [
        match () {
            _ if builds || punches && crate::weapon_punch::full_type(player) == 0 => back,
            _ if up => -112.,
            _ if punches || ready => 0.,
            _ => front,
        },
        if up { -180. } else if level { 0. } else { front },
    ];
    let item = [if id == CACTUS { 8. * dir } else { 0. }, if id == SOUL { 0. } else { -2.5 } - if up { 12. } else { 0. }];
    Some(Hold { shift, arms, item })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wearing(id: u16) -> Player {
        let mut player = crate::avatar::tests::scene().2;
        player.clothing = [0; 9];
        player.clothing[5] = id;
        player
    }

    #[test]
    fn a_launcher_lies_level_and_is_held_up_to_fire() {
        assert_eq!(hold(&wearing(18), 0), None);
        let mut p = wearing(WINTER);
        p.pose.angles = [330., 5.];
        assert_eq!(hold(&p, 0).unwrap().arms, [0.; 2]);
        p.pose.angles = [90., 50.];
        assert_eq!(hold(&p, 0).unwrap().arms, [50., 0.]);
        for (id, arms, item) in [(CACTUS, [-112., -180.], [8., -14.5]), (SOUL, [-112., -180.], [0., -12.]), (WINTER, [0.; 2], [0., -2.5])] {
            let mut p = wearing(id);
            p.extra.punch_type = 237;
            p.pose.interact([p.position[0] + 100., p.position[1]], false);
            let hold = hold(&p, 0).unwrap();
            assert_eq!((hold.arms, hold.item), (arms, item), "{id}");
        }
    }
}
