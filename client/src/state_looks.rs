// SPDX-License-Identifier: MIT
//! Looks that come from an avatar's state bits: holding on to a wall, and the flat colours of
//! the world-locked and zombified states. Addresses are in the 5.63 runtime dump.
//!
//! - `AvatarRenderData::OnWallHang` 1403de800, `UpdateWallHang` 1403f2b30,
//!   `NetAvatar::SetVisualState` 140522900.
//! - `AvatarRenderer::CalcColors` 1403fd0c0 (bits read at 1403fd1d3).
use crate::{avatar::Player, avatar_animation::AnimationState, emotes::Emote};

const HANGING: AnimationState = AnimationState::Emote(Emote::WallHang);
/// These shoes give a hanging avatar face 4 instead of 3.
const GRIN_SHOES: u16 = 7086;

/// Seconds left after the avatar let go (+0x2c28). Until they pass, a new grip is silent.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WallGrip(f32);
impl WallGrip {
    const TIME: f32 = 0.1;
    /// Takes hold; whether that makes the sound.
    pub fn grab(&mut self) -> bool {
        let first = self.0 <= 0.;
        self.0 = Self::TIME;
        first
    }
    pub fn age(&mut self, hanging: bool, dt: f32) {
        self.0 = if hanging { Self::TIME } else { (self.0 - dt).max(0.) };
    }
}

/// `OnWallHang`: called on every touch that holds the avatar to a wall.
pub fn on_wall_hang(player: &mut Player) {
    if player.dead {
        return;
    }
    if player.extra.grip.grab() {
        player.sound("audio/rock_hit.wav");
    }
    player.pose.wall_hang();
}

/// `SetVisualState` for another player, while its last packet is under a second old: movement
/// flag 0x200000 holds it to the wall, and its absence drops it into the air state.
pub fn show_remote_hang(player: &mut Player, flags: u32) {
    if flags & 0x20_0000 != 0 {
        on_wall_hang(player);
    } else if player.pose.state == HANGING {
        player.pose.state = AnimationState::Air;
    }
}

/// After the pose update of a frame.
pub fn after_pose(player: &mut Player, dt: f32) {
    let hanging = player.pose.state == HANGING;
    player.extra.grip.age(hanging, dt);
    if hanging && player.looks()[3] == GRIN_SHOES {
        player.pose.body_frame = 4;
    }
}

/// The colour that replaces both the skin's and the clothes', hurt and death included: grey
/// for a world-locked avatar (state bit 12) or hair 1216, else green for a zombified one
/// (bit 16).
pub fn forced_colour(player: &Player) -> Option<u32> {
    forced(player.state[0], player.looks()[7])
}
fn forced(flags: u32, hair: u16) -> Option<u32> {
    if flags & 0x1000 != 0 || hair == 1216 {
        Some(0x8080_80ff)
    } else {
        (flags & 0x1_0000 != 0).then_some(0x2dd9_6fff)
    }
}

#[cfg(test)]
#[path = "state_looks_tests.rs"]
mod tests;
