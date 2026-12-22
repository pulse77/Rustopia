// SPDX-License-Identifier: MIT
//! Entrances that ask who the player is, the remembered zoom, and what a used door does first.
//! Addresses are in the 5.63 runtime dump.
//!
//! - Guild and team entrances: `Tile::IsCollidable` 140699970; the player's side of it comes
//!   from `OnGuildDataChanged` 14050e040, `OnSetFriendOfWorldOwner` 140511e00 and
//!   `OnFactionDataChanged`.
//! - Remember Zoom: `OnZoomCamera` 140563980, `ModExistingZoom` 1405530e0, `InitNewWorld`
//!   140551b00.
//! - Doors: `OnUseDoor` 1405165d0, `KillGenericDialogMenu` 140746e50.
use crate::world::{AccessViewer, TileExtra};

/// What entrances and locks read from the local avatar. It is refreshed every step, so it can
/// live in state that is reset with the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalAccess {
    pub user_id: Option<i32>,
    pub guild_id: i32,
    pub guild_role: i32,
    pub friend_of_owner: bool,
    /// `OnFactionDataChanged`: the player's team, and whether the war is running.
    pub side: i32,
    pub war: bool,
}
impl Default for LocalAccess {
    fn default() -> Self {
        Self { user_id: None, guild_id: -1, guild_role: -1, friend_of_owner: false, side: 0, war: false }
    }
}
impl LocalAccess {
    /// `guild` is `OnGuildDataChanged`'s guild ID, world ID, emblem and role. Guild 0 is none.
    pub fn new(user_id: Option<i32>, guild: [u32; 4], friend_of_owner: bool, faction: &crate::balloon_warz::Faction) -> Self {
        let (guild_id, guild_role) = if guild[0] == 0 { (-1, -1) } else { (guild[0] as i32, guild[3] as i32) };
        Self { user_id, guild_id, guild_role, friend_of_owner, side: faction.side, war: faction.war }
    }
    fn is(&self, user_id: Option<i32>) -> bool {
        user_id.is_some() && user_id == self.user_id
    }
    /// Who asks: the local player with everything known, anyone else by user ID alone.
    pub fn viewer(&self, user_id: Option<i32>) -> AccessViewer {
        if !self.is(user_id) {
            return AccessViewer::user(user_id);
        }
        AccessViewer {
            user_id,
            guild_id: self.guild_id,
            guild_role: self.guild_role,
            friend_of_owner: self.friend_of_owner,
        }
    }
    /// The local player's team while the war runs.
    pub fn war_side(&self, user_id: Option<i32>) -> Option<i32> {
        (self.war && self.is(user_id)).then_some(self.side)
    }
}

/// The guild flags and guild ID of a guild item: the parsed trailer, or the last 17 bytes of an
/// extra kept as raw bytes (Guild Entrances 5818 and 5820 arrive that way).
pub fn guild_trailer(extra: &TileExtra) -> Option<(u8, i32)> {
    let parsed = match extra {
        TileExtra::Lock(lock) => lock.guild.as_ref(),
        TileExtra::Door { guild, .. } | TileExtra::Sign { guild, .. } => guild.as_ref(),
        TileExtra::Known { bytes, .. } => {
            let tail = &bytes[bytes.len().checked_sub(17)?..];
            return Some((tail[0], i32::from_le_bytes(tail[1..5].try_into().unwrap())));
        }
        _ => None,
    };
    parsed.map(|g| (g.flags, g.fields[0] as i32))
}

/// The lowest guild role a Guild Entrance lets in (member 0, elder 1, co-leader 2, leader 3).
fn entrance_role(flags: u8) -> i32 {
    match (flags & 0x40 != 0, flags & 0x80 != 0) {
        (true, true) => 0,
        (false, true) => 1,
        (true, false) => 2,
        (false, false) => 3,
    }
}

/// Collision type 11. `open` is a public tile or one the player may edit.
pub fn guild_entrance_solid(extra: Option<&TileExtra>, viewer: &AccessViewer, open: bool) -> bool {
    let Some(extra) = extra else { return true };
    let member = guild_trailer(extra)
        .is_some_and(|(flags, guild)| guild != 0 && guild == viewer.guild_id && viewer.guild_role >= entrance_role(flags));
    !member && !open
}

/// The team of a Team Entrance: byte 4 of extra kind 60 (after a 4-byte value), else by item.
/// 1 is Punch, 2 Grow and 3 Build.
pub fn entrance_team(foreground: u16, extra: Option<&TileExtra>) -> i32 {
    match extra {
        Some(TileExtra::Known { kind: 60, bytes }) if bytes.len() >= 5 => i32::from(bytes[4]),
        _ => match foreground {
            4834 => 1,
            4836 => 2,
            4838 => 3,
            _ => 0,
        },
    }
}

/// Collision type 10. During the war even those with access need to be on the entrance's team.
pub fn team_entrance_solid(team: i32, war_side: Option<i32>, open: bool) -> bool {
    !open || war_side.is_some_and(|side| side != team)
}

/// "Remember Zoom Through Doors": save records `rememberZoom` (integer) and `zoomSave` (float).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ZoomMemory {
    pub remember: bool,
    /// The last zoom chosen by hand. The original records it whether or not the option is on.
    pub saved: f32,
}
impl ZoomMemory {
    /// Where `OnZoomCamera(scale)` goes. Only 10000, the screen's best zoom, is replaced by
    /// the remembered one, which is never below half the best.
    pub fn target(&self, scale: f32, best: f32) -> f32 {
        if scale != 10000. {
            scale.clamp(0.01, 64.)
        } else if self.remember && self.saved.is_finite() && self.saved != 0. {
            self.saved.clamp(best * 0.5, 8.8)
        } else {
            best
        }
    }
}

/// Whether using this tile runs `OnUseDoor`: doors, portals and the main door (item 6). An open
/// dialog does not stop those; it is closed without an answer.
pub fn uses_door(action: u8, foreground: u16) -> bool {
    crate::interaction::door_or_portal(action) || foreground == 6
}

pub const TUTORIAL_MESSAGE: &str = "You must complete the tutorial first!";
pub const TUTORIAL_MESSAGE_TIME: std::time::Duration = std::time::Duration::from_millis(1500);

/// The main door stays shut while the second state word has bit 15, the running tutorial.
pub fn tutorial_blocks(flags2: u32, foreground: u16) -> bool {
    foreground == 6 && flags2 & 0x8000 != 0
}

#[cfg(test)]
#[path = "access_zoom_tests.rs"]
mod tests;
