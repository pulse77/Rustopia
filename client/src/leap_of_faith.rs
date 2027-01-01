// SPDX-License-Identifier: MIT
//! Ezio's outfit: whoever wears all eight pieces and falls ten blocks into a Hay Cart tells the
//! server so. 5.63 `AnimatedCapeLogics::Update` `140375720`-`1403757b0` (5.43 `1409e9890`).
use crate::{avatar::Player, world::World};

/// In the order of the clothing slots.
const OUTFIT: [(usize, u16); 8] =
    [(0, 7080), (1, 7082), (2, 7086), (3, 7094), (4, 7090), (5, 7088), (6, 7084), (7, 7092)];
const HAY_CART: u16 = 7096;
const BLOCKS: usize = 10;
/// The movement flag that reports it, with the one that sends at once.
const LEAP: u32 = 0x200_0800;

/// The block in which the fall began.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fall(Option<usize>);

/// Once an update for the local player, after the movement.
pub fn update(player: &mut Player, world: &World) {
    let worn = OUTFIT.iter().all(|&(slot, id)| player.clothing[slot] == id);
    let falls = player.velocity[1] > 0. && !player.dead;
    if !worn || !falls {
        player.fall = Fall::default();
        return;
    }
    let width = world.width as usize;
    let feet = [player.position[0] + player.size[0] * 0.5, player.position[1] + player.size[1]];
    if feet[0] < 0. || feet[1] < 0. || feet[0] >= width as f32 * 32. {
        return;
    }
    let here = (feet[1] / 32.) as usize * width + (feet[0] / 32.) as usize;
    if world.tiles.get(here).is_none() {
        return;
    }
    let start = *player.fall.0.get_or_insert(here);
    let Some(depth) = (here / width).checked_sub(start / width) else {
        player.fall = Fall::default();
        return;
    };
    let landing = world.tiles.get(here + width).is_some_and(|tile| tile.foreground == HAY_CART);
    if depth + 1 >= BLOCKS && landing {
        player.report(LEAP);
        player.fall = Fall::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_blocks_into_a_hay_cart_are_reported() {
        let (mut world, _, mut p) = crate::avatar::tests::scene();
        let width = world.width as usize;
        world.tiles.iter_mut().for_each(|t| (t.foreground, t.background, t.flags) = (0, 0, 0));
        let air = world.tiles[0].clone();
        world.tiles.resize(14 * width, air);
        world.height = 14;
        let mut fall = |p: &mut Player, from: usize| {
            world.tiles[11 * width + 2].foreground = HAY_CART;
            p.velocity = [0., 200.];
            p.take_reported();
            p.fall = Fall::default();
            p.position[0] = 80. - p.size[0] * 0.5;
            for row in from..11 {
                p.position[1] = row as f32 * 32. + 16. - p.size[1];
                update(p, &world);
            }
            p.take_reported() & LEAP == LEAP
        };
        assert!(!fall(&mut p, 1));
        OUTFIT.iter().for_each(|&(slot, id)| p.clothing[slot] = id);
        assert!(fall(&mut p, 1));
        assert!(!fall(&mut p, 2));
    }
}
