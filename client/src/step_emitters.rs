// SPDX-License-Identifier: MIT
//! The emitters of tiles that an avatar walks through, sits on or stands on: the rest of
//! `ProcessTileWeAreOverLocalOrNot` (5.63 14051bc90) beside `avatar_details::StepEffects`.
use crate::{avatar::Player, emotes::Rand, particle_v2::Emit, world::World};
use std::collections::HashMap;

/// Sends out its particles while somebody sits on it.
const BURRITO: u16 = 9614;
/// The Doppelganger Projector.
const PROJECTOR: u16 = 7580;
/// Puffs when somebody steps on it.
const UNDERFOOT: u16 = 5376;

#[derive(Clone, Debug, Default)]
pub struct StepEmitters {
    /// `m_pLastTileOver` and `m_pLastTileUnderUs` of each avatar.
    over: HashMap<i32, usize>,
    under: HashMap<i32, Option<usize>>,
    rand: Rand,
}
impl StepEmitters {
    pub fn clear(&mut self) {
        self.over.clear();
        self.under.clear();
    }
    /// Once per update for each avatar, after it moved.
    pub fn update(&mut self, world: &World, player: &Player) -> Vec<Emit> {
        let mut out = Vec::new();
        let Some(over) = crate::hazards::center_tile(world, player.position, player.size) else { return out };
        let width = world.width as usize;
        let at = |index: usize, dy: f32| {
            [(index % width) as f32 * 32. + 16., (index / width) as f32 * 32. + 16. + dy]
        };
        let entered = self.over.insert(player.net_id, over) != Some(over);
        let tile = world.tiles[over].foreground;
        let trampled = match tile {
            7046 => Some((0x5f, 0.)),
            7990 => Some((0xda, 0.)),
            7444 => Some((0xa1, 16.)),
            13138 => Some((0x5fa, 16.)),
            _ => None,
        };
        if let Some((kind, dy)) = trampled.filter(|_| entered) {
            out.push(Emit::new(kind, at(over, dy)));
        }
        if tile == BURRITO && player.extra.seat.sitting {
            out.push(Emit::new(0x15a, at(over, 10.)));
        }
        if tile == PROJECTOR && self.rand.int(0, 10) == 0 {
            out.push(Emit::new(0xba, at(over, 16.)));
        }
        if player.grounded {
            let below = Some(over + width).filter(|i| *i < world.tiles.len());
            let last = self.under.insert(player.net_id, below).flatten();
            if let Some(index) = below.filter(|i| last != Some(*i) && world.tiles[*i].foreground == UNDERFOOT) {
                out.push(Emit::new(0x31, at(index, -16.)));
            }
        }
        out
    }
}

#[cfg(test)]
#[path = "step_emitters_tests.rs"]
mod tests;
