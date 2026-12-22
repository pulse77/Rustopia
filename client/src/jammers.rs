// SPDX-License-Identifier: MIT
//! What the 5.63 client itself does with the one-per-world switch blocks.
//!
//! `Tile::OnTileCreated` (14069a8a0) stores the latest tile of each kind in the world and
//! `Tile::UnregisterIfNeeded` (14069d060) clears it again. Only two of those tiles are ever
//! read back: the Punch Jammer (`World::GetPunchJammerTile` 140ed71f0, called by `OnPunched`
//! and `OnGotPunched`) and the Antigravity Generator (`GetGravityJammerTile` 140ed6e50, called
//! by `OnJump`, `ProcessJumpKey` and `gravity`). Both count for the whole world while tile
//! flag 0x40 is set. Signal Jammer, Zombie Jammer, Ghost Charm, Guardian Pineapple, Mini-Mod
//! and Balloon Jammer are stored without a reader; their rules are the server's.
use crate::avatar::Player;
use crate::avatar_render::Layer;
use crate::items::ItemDatabase;
use crate::world::World;

pub const GUARDIAN_PINEAPPLE: u16 = 3616;
/// Second state word, bit 12: `AvatarRenderer::Render` 1404050ef.
pub const PINEAPPLE_AURA: u32 = 1 << 12;
/// Movement flag of an avatar that was just hit: `SetVisualState` 140522b27.
pub const GOT_PUNCHED: u32 = 0x1000;

/// `World::GetGravityJammerTile` with its switch. The world's entry banner plays no part: it
/// is server text that stays the same after the generator is broken.
pub fn antigravity_on(world: &World) -> bool {
    world.tiles.iter().rfind(|t| t.foreground == 4992).is_some_and(|t| t.flags & 0x40 != 0)
}

/// `AvatarRenderData::OnGotPunched` (1403c2a60): the sound of being hit, or the one that
/// `OnWepSfx` set for this avatar. A switched-on Punch Jammer silences it.
pub fn got_punched(player: &mut Player, jammed: bool) {
    if jammed {
        return;
    }
    let own = &player.extra.weapon_sfx[1];
    if own.is_empty() {
        player.sound("audio/punch.wav");
    } else {
        let own = own.clone();
        player.sound(own);
    }
}

/// The faint pineapple in front of a protected avatar (1404050eb-140405238): the two cells
/// right of the block's own, 200 ms each, its size swinging between 0.2 and 0.6 every second.
/// Lying, sitting and the other whole-body poses do not reach this code.
pub fn aura<'a>(player: &Player, db: &'a ItemDatabase, ms: u64) -> Option<Layer<'a>> {
    if player.state[1] & PINEAPPLE_AURA == 0 {
        return None;
    }
    let item = db.records.get(usize::from(GUARDIAN_PINEAPPLE))?;
    // SinGamePulseByMS (140d0f9c0) is a plain sine, -1 to 1.
    let pulse = ((ms % 1000) as f32 / 1000. * std::f32::consts::TAU).sin();
    let side = if player.facing_left { -3. } else { 3. };
    Some(Layer {
        asset: std::str::from_utf8(&item.texture).ok()?,
        cell: [u32::from(item.texture_x) + 1 + (ms / 200 & 1) as u32, u32::from(item.texture_y)],
        size: [32, 32],
        anchor: [
            player.position[0] + player.size[0] * 0.5 + side,
            player.position[1] + player.size[1] - 13.,
        ],
        alignment: 1,
        scale: [pulse * 0.2 + 0.4; 2],
        tint: [255, 255, 255, 0x96],
        angle: 0.,
        pivot_offset: [0.; 2],
        custom: None,
        mirror: Some(player.facing_left),
        additive: false,
    })
}

#[cfg(test)]
#[path = "jammers_tests.rs"]
mod tests;
