// SPDX-License-Identifier: MIT
//! What `NetAvatar::DrawPlayerNameLabel` (5.63 `140506950`) draws before a name: the light behind
//! a player in the spotlight (state bit 20, `CHAR_FLAG_SPOTLIGHT` in 5.43), and in a world with a
//! Royal Lock the arrows at the edge of the screen to everybody outside it, for who has access.
//! The cell of the arrow was read in 5.43 only.
use crate::{
    assets::TextureData,
    avatar::{Camera, Player, Players},
    particles::sprite,
    render::{Canvas, Rect, WHITE},
    world::World,
};
use std::{collections::HashMap, time::Duration};

type Textures = HashMap<String, TextureData>;

const SHEET: &str = "game/particles.rttex";
const SPOTLIGHT: u32 = 1 << 20;
const ROYAL_LOCK: u16 = 4802;

pub fn spotlight(c: &mut Canvas, textures: &Textures, camera: &Camera, player: &Player, now: Duration) {
    if player.state[0] & SPOTLIGHT == 0 {
        return;
    }
    let Some(texture) = textures.get(SHEET) else { return };
    let angle = (now.as_millis() % 10000) as f32 * 360. / 5000.;
    let before = std::mem::replace(&mut c.additive, true);
    sprite(c, texture, camera, [4, 7], player.center_point(), [3.; 2], [255, 255, 255, 100], angle, false);
    c.additive = before;
}

/// Whether the local player sees the arrows.
pub fn sees_everybody(world: &World, players: &Players) -> bool {
    let royal = world.world_lock.and_then(|index| world.tiles.get(index)).is_some_and(|t| t.foreground == ROYAL_LOCK);
    royal && players.local().is_some_and(|me| crate::world_music::has_key(world, me.user_id))
}

/// The arrow to a player outside the screen of this size.
pub fn arrow(c: &mut Canvas, textures: &Textures, camera: &Camera, player: &Player, screen: [f32; 2]) {
    let (from, size) = (camera.project(player.position), player.size.map(|v| v * camera.zoom));
    let Some((at, angle)) = edge([from[0], from[1], from[0] + size[0], from[1] + size[1]], screen) else { return };
    let Some(texture) = textures.get(SHEET) else { return };
    let wide = 32. * camera.zoom;
    let to = Rect { x: at[0] - wide * 0.5, y: at[1] - wide * 0.5, w: wide, h: wide };
    c.blit_rotated(texture, Rect { x: 448., y: 352., w: 32., h: 32. }, to, WHITE, false, angle, at);
}

/// Where the line from the middle of `body` to the middle of the screen enters the screen, 16
/// pixels further in, and its direction in degrees.
fn edge(body: [f32; 4], screen: [f32; 2]) -> Option<([f32; 2], f32)> {
    if (0..2).all(|i| body[i + 2] > 0. && body[i] < screen[i]) {
        return None;
    }
    let from = [0, 1].map(|i| (body[i] + body[i + 2]) * 0.5);
    let way = [0, 1].map(|i| screen[i] * 0.5 - from[i]);
    // The share of the way after which both coordinates are on the screen.
    let share = (0..2)
        .map(|i| (way[i].abs() - screen[i] * 0.5).max(0.) / way[i].abs().max(f32::EPSILON))
        .fold(0., f32::max);
    let angle = way[1].atan2(way[0]);
    let at = [from[0] + way[0] * share + angle.cos() * 16., from[1] + way[1] * share + angle.sin() * 16.];
    Some((at, angle.to_degrees()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_sit_at_the_edge_nearest_to_a_player_outside() {
        let screen = [800., 600.];
        let at = |x: f32, y: f32| edge([x - 10., y - 15., x + 10., y + 15.], screen);
        assert!(at(400., 300.).is_none() && at(-5., 300.).is_none());
        let (left, angle) = at(-400., 300.).unwrap();
        assert!((left[0] - 16.).abs() < 0.01 && (left[1] - 300.).abs() < 0.01 && angle == 0.);
        let (below, angle) = at(400., 900.).unwrap();
        assert!((below[0] - 400.).abs() < 0.01 && (below[1] - 584.).abs() < 0.01);
        assert!((angle + 90.).abs() < 0.01);
        let (corner, _) = at(1200., 900.).unwrap();
        assert!(corner[0] < 800. && corner[1] < 600. && corner[0] > 780. && corner[1] > 580.);
    }

    #[test]
    fn only_players_in_the_spotlight_shine() {
        let mut player = crate::avatar::tests::scene().2;
        let art = Textures::from([(SHEET.to_owned(), TextureData {
            key: Default::default(),
            width: 512,
            height: 512,
            original_width: 512,
            original_height: 512,
            rgba: vec![255; 512 * 512 * 4],
        })]);
        let camera = Camera { origin: [player.position[0] - 50., player.position[1] - 50.], zoom: 1. };
        let drawn = |player: &Player| {
            let mut c = Canvas::new(128, 128);
            c.pixels.fill(0);
            spotlight(&mut c, &art, &camera, player, Duration::ZERO);
            assert!(!c.additive);
            c.pixels.iter().any(|p| *p != 0)
        };
        assert!(!drawn(&player));
        player.state[0] |= SPOTLIGHT;
        assert!(drawn(&player));
    }
}
