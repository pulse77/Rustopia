// SPDX-License-Identifier: MIT
//! Disguises: while an avatar stands still on the block it copies, the empty tile it stands in
//! looks like that block and the avatar itself is not drawn.
//!
//! 5.63: OnDisguiseChanged `14050d860`, UpdateDisguise `140527160`, RemoveDisguise `14051d350`,
//! Tile::GetItemID `140696020`, WorldRenderer::SetDisguise `140474950` and RemoveDisguise
//! `1404732b0`.
use crate::{avatar::Player, avatar_animation::AnimationState, items::ItemDatabase, world::World};
use std::borrow::Cow;

/// Runs once per avatar update, after it moved. Moving, acting, or standing on anything but the
/// copied block ends the disguise until the server sends another.
pub fn update(player: &mut Player, world: &World) {
    let id = player.extra.disguise;
    if id == 0 {
        player.extra.disguise_tile = None;
        return;
    }
    let idle = player.pose.state == AnimationState::Idle && player.pose.interaction.is_none() && !player.dead;
    let [x, y] = [player.position[0] + player.size[0] * 0.5, player.position[1] + player.size[1]];
    let tile = |x: f32, y: f32| {
        crate::interaction::index(world, [(x / 32.).floor() as i32, (y / 32.).floor() as i32]).ok()
    };
    // The bottom edge of a standing avatar lies on the top edge of the block below it.
    let below = tile(x, (y + 0.5).floor()).and_then(|i| world.tiles.get(i));
    if !idle || below.is_none_or(|t| u32::from(t.foreground) != id) {
        player.extra.disguise = 0;
        player.extra.disguise_tile = None;
    } else if let Some(i) = tile(x, player.position[1] + player.size[1] * 0.5) {
        player.extra.disguise_tile = Some(i);
    }
}

/// The world as it is drawn. Only empty tiles take on a disguise; collisions, punches and
/// everything else keep using the real world.
pub fn dress<'a, 'p>(
    world: &'a World,
    db: &ItemDatabase,
    players: impl Iterator<Item = &'p Player>,
) -> Cow<'a, World> {
    let mut world = Cow::Borrowed(world);
    for player in players {
        let (Some(tile), Ok(id)) = (player.extra.disguise_tile, u16::try_from(player.extra.disguise)) else {
            continue;
        };
        let known = id != 0 && (id as usize) < db.records.len();
        if known && world.tiles.get(tile).is_some_and(|t| t.foreground == 0) {
            world.to_mut().tiles[tile].foreground = id;
        }
    }
    world
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Row 4 of the scene is solid ground (item 1); the avatar stands on it in tile (1, 3).
    fn disguised() -> (World, ItemDatabase, Player) {
        let (world, db, mut player) = crate::avatar::tests::scene();
        player.position = [38., 98.];
        player.pose.state = AnimationState::Idle;
        player.extra.disguise = 1;
        (world, db, player)
    }

    #[test]
    fn standing_on_the_copied_block_disguises_the_empty_tile() {
        let (world, db, mut player) = disguised();
        update(&mut player, &world);
        assert_eq!(player.extra.disguise_tile, Some(25));
        let drawn = dress(&world, &db, std::iter::once(&player));
        assert_eq!((drawn.tiles[25].foreground, world.tiles[25].foreground), (1, 0));
        // Walking along the same ground moves the disguise.
        player.position[0] += 32.;
        update(&mut player, &world);
        assert_eq!(player.extra.disguise_tile, Some(26));
    }

    #[test]
    fn anything_else_ends_the_disguise() {
        let (world, _, player) = disguised();
        let mut airborne = player.clone();
        airborne.position[1] -= 40.;
        let mut dancing = player.clone();
        dancing.pose.state = AnimationState::Emote(crate::emotes::Emote::Dance);
        let mut other = player.clone();
        other.extra.disguise = 2;
        for mut player in [airborne, dancing, other] {
            update(&mut player, &world);
            assert_eq!((player.extra.disguise, player.extra.disguise_tile), (0, None));
        }
    }

    #[test]
    fn furniture_and_unknown_items_are_never_covered() {
        let (mut world, db, mut player) = disguised();
        update(&mut player, &world);
        world.tiles[25].foreground = 1;
        assert!(matches!(dress(&world, &db, std::iter::once(&player)), Cow::Borrowed(_)));
        assert!(matches!(dress(&world, &db, std::iter::once(&player)), Cow::Borrowed(_)));
        world.tiles[25].foreground = 0;
        for unknown in [500, 0x1_0001] {
            player.extra.disguise = unknown;
            assert!(matches!(dress(&world, &db, std::iter::once(&player)), Cow::Borrowed(_)));
        }
    }
}
