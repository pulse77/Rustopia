// SPDX-License-Identifier: MIT
//! What `furniture.rs` leaves out: the Dining Table's far end, the Burrito Broncho Chair that
//! bucks under its rider, the Hiding Horse, the rotten pineapple, and the two fists of Oldsock's
//! Old Mate Ricky.
//!
//! 5.63: table 1403e544e (`UpdateFromNetAvatar`), burrito 14051bfca (`ProcessTileWeAreOver`), bed
//! overlay 1404180d3 with `ShouldSleepHidesPlayer` 14069cf50, pineapple 140418730, and for the
//! kangaroo its state 14014c330, start of a punch 14017f3e0, drawing 1401869a2 and 14019381a, and
//! update 1401a4ed0. The Hiding Horse follows the installed `TileRenderers/HidingHorse.xml`.
//! Nothing here was compared with the running game.
use crate::{avatar::Player, items::ItemDatabase, tile_extras_view, world::World};

const DINING_TABLE: u16 = 0x280e;
const BURRITO: u16 = 0x258e;
/// Not in 5.63 `IsBed` 140668650; its renderer file says that it is a bed.
pub const HIDING_HORSE: u16 = 16438;
/// The closed horse, drawn by the sleeper over the whole tile.
const CLOSED_HORSE: (&str, [u32; 2]) = ("game/tiles_page17.rttex", [3, 20]);

/// Tile flag: switched on.
const ON: u16 = 0x40;
/// Bit of the `OnFlagMay2019` word.
const ROTTEN: u32 = 1 << 2;
const PANTS: usize = 2;
const RICKY: u16 = 0x3068;
/// Ricky changes hands if the last change was longer ago than this.
const SAME_HAND_MS: u64 = 75;

/// Whether the seat at `index` turns its sitter round: the end of a Dining Table whose only
/// neighbour is behind it.
pub fn turns_round(world: &World, db: &ItemDatabase, index: usize) -> bool {
    if world.tiles.get(index).is_none_or(|tile| tile.foreground != DINING_TABLE) {
        return false;
    }
    let Some(item) = db.records.get(usize::from(DINING_TABLE)) else { return false };
    let look = crate::tile_visuals::world_frame(world, db, index, false)[0];
    look.checked_sub(u32::from(item.texture_x)) == Some(2)
}

/// The burrito under the avatar is switched on while somebody sits on it, which plays the frames
/// of its item. Call it after `furniture::update`.
pub fn ride(player: &Player, world: &mut World) {
    let seat = &player.extra.seat;
    if seat.item != BURRITO {
        return;
    }
    let Ok(index) = crate::interaction::index(world, seat.tile) else { return };
    if let Some(tile) = world.tiles.get_mut(index).filter(|tile| tile.foreground == BURRITO) {
        tile.flags = if seat.sitting { tile.flags | ON } else { tile.flags & !ON };
    }
}

/// The picture that covers a bed and hides whoever sleeps in it.
pub fn lid(bed: u16) -> Option<(&'static str, [u32; 2])> {
    match bed {
        tile_extras_view::VAMPIRE_BED => Some(tile_extras_view::COFFIN_LID),
        HIDING_HORSE => Some(CLOSED_HORSE),
        _ => None,
    }
}

/// Somebody sleeps in the Hiding Horse at `cell`, so the open one is not drawn.
pub fn horse_is_shut<'a>(mut players: impl Iterator<Item = &'a Player>, cell: [usize; 2]) -> bool {
    players.any(|player| {
        let seat = &player.extra.seat;
        seat.item == HIDING_HORSE
            && seat.tile == cell.map(|v| v as i32)
            && (!player.invisible || player.local)
            && crate::furniture::sleeping_on_bed(player)
    })
}

/// The body of an avatar in a pineapple.
pub fn pineapple_sheet(player: &Player) -> &'static str {
    if player.body.may_2019 & ROTTEN != 0 { "game/pbodrot.rttex" } else { "game/pbod.rttex" }
}

/// Which hand Ricky punches with.
#[derive(Clone, Debug, PartialEq)]
pub struct Paws {
    left: bool,
    changed: u64,
}
impl Default for Paws {
    fn default() -> Self {
        Self { left: true, changed: 0 }
    }
}
impl Paws {
    /// Ricky's column while he punches, and where the wearer's head goes.
    pub fn frame(&self) -> (u32, [f32; 2]) {
        let left = u8::from(self.left);
        (14 + u32::from(left), [8. + f32::from(left), 6.])
    }
}

/// Call once at the start of each punch.
pub fn punched(player: &mut Player, now_ms: u64) {
    if player.looks()[PANTS] != RICKY {
        return;
    }
    let paws = &mut player.extra.paws;
    if now_ms.saturating_sub(paws.changed) > SAME_HAND_MS {
        *paws = Paws { left: !paws.left, changed: now_ms };
    }
}

#[cfg(test)]
#[path = "seat_details_tests.rs"]
mod tests;
