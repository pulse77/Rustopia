// SPDX-License-Identifier: MIT
//! Surfing: what floats, and how a surfer stands, sits above the water and holds the board.
//!
//! What floats is from 5.63 `14051c465` and the render objects' vtables (+0x290). The pose
//! (`UpdateSwim` 140a62190), the height (`GetClotingAvatarOffset` 140a2ac40) and the pictures
//! (`RenderShoes` 140a8cc60, `RenderHandItem` AR:11562) are from 5.43 only.
use crate::{
    avatar::{Player, swimming},
    clothing::mounts,
};

const SHOES: usize = 3;
const HAND: usize = 5;
const DINGHY: u16 = 6996;
const WINTER_BOOTS: u16 = 12888;
const GO_ANYWHERE: u16 = 9648;
const SNOWBOARD: u16 = 12878;

/// How a surfer stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stance {
    #[default]
    None,
    Standing,
    /// The Fishing Dinghy: the arms hang down.
    Seated,
    /// The Boots of Deepest Winter walk on the water.
    Walking,
}
impl Stance {
    pub fn of(player: &Player) -> Self {
        match player.looks()[SHOES] {
            _ if !player.surfing() => Self::None,
            DINGHY => Self::Seated,
            WINTER_BOOTS => Self::Walking,
            _ => Self::Standing,
        }
    }
}

/// The board somebody rides who carries it in the hand.
pub fn carried_board(player: &Player) -> Option<u16> {
    let id = player.looks()[HAND];
    swimming::floats(id).then_some(id)
}
/// Whether a board in the hand is there, and not under the feet.
pub fn board_in_hand(player: &Player) -> bool {
    carried_board(player).is_some() && !player.surfing()
}
/// Whether surfing hides the worn shoes, or the bare feet.
pub fn hides_shoes(player: &Player) -> bool {
    let id = player.looks()[SHOES];
    let file = player.wardrobe.surfboard(SHOES, id);
    player.surfing() && !(swimming::floats(id) || swimming::floating_class(id) || matches!(id, 7518 | 7530) || file)
}
/// How much higher a surfer is drawn.
pub fn lift(player: &Player) -> f32 {
    let id = player.looks()[SHOES];
    if !player.surfing() || player.body.may_2019 & 1 << 7 != 0 || matches!(id, 3230 | 1740 | GO_ANYWHERE) {
        0.
    } else if mounts::raised(id) {
        -1.
    } else {
        -4.
    }
}
/// The cells of the two halves of board `id` on its own sheet, the one drawn first at 0.
pub fn cells(id: u16) -> [[u32; 2]; 2] {
    if id == GO_ANYWHERE { [[2, 6], [2, 7]] } else { [[2, 5], [3, 5]] }
}
/// Where the arms of somebody who swims on a mount go, and how fast. `None` is the crawl.
pub fn mounted_arms(player: &Player, foot: f32) -> Option<([f32; 2], f32)> {
    let id = player.looks()[SHOES];
    if mounts::is_horse(id) {
        Some(([(foot + 1.) * 10. - 45.; 2], 900.))
    } else if id == 760 {
        Some(([0.; 2], 900.))
    } else if mounts::is_board(id) && !matches!(id, 3230 | 8948) {
        Some(([315., 45.], 300.))
    } else if mounts::drives(id) || matches!(id, 3230 | 7654 | 8948) {
        Some(([330., 300.], 900.))
    } else {
        None
    }
}

/// The arms of somebody who glides along on the Go Anywhere Surfboard or the Snowboard swing at
/// once (`GoAnywhereSurfboardRenderObject::Update`, `SnowboardRenderObject::Update`, 5.43).
pub fn sway(player: &mut Player) {
    use crate::avatar_animation::AnimationState::{Air, Swim};
    const STEALTH_DEVICE: u16 = 10048;
    let (looks, state) = (player.looks(), player.pose.state);
    let snow = looks[SHOES] == SNOWBOARD;
    if !snow && looks[SHOES] != GO_ANYWHERE || player.state[0] & 1 << 16 != 0 {
        return;
    }
    let held = !snow && (state == Swim || player.extra.seat.sitting);
    if player.velocity[0] != 0. && player.velocity[1] == 0. && player.pose.interaction.is_none() && !held {
        let swing = ((player.pose.clock % 300) as f32 / 300. * std::f32::consts::TAU).sin() * 20.;
        player.pose.angles = [270. + swing, 90. + swing];
    }
    if snow && state != Air && looks[1] != STEALTH_DEVICE {
        player.pose.bob = [0.; 2];
    }
}

#[cfg(test)]
#[path = "surfing_tests.rs"]
pub(super) mod tests;
