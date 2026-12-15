// SPDX-License-Identifier: MIT
//! Underwater controller support. See docs/research/swimming.md.
use super::{Camera, Player, World};
use crate::render::{Canvas, Rect};
use std::time::Duration;

pub fn center_tile<'a>(world: &'a World, player: &Player) -> Option<&'a crate::world::Tile> {
    let center =
        [0, 1].map(|axis| ((player.position[axis] + 0.5 * player.size[axis]) / 32.).floor() as i32);
    world
        .tiles
        .get(crate::interaction::index(world, center).ok()?)
}

/// `World::GetGravityJammerTile` with its toggle bit. The entry banner only covers
/// worlds whose generator is not among the parsed tiles.
pub fn antigravity(world: &World) -> bool {
    match world.tiles.iter().find(|t| t.foreground == 4992) {
        Some(tile) => tile.flags & 0x40 != 0,
        None => world
            .serialization
            .as_ref()
            .is_some_and(|m| m.modifiers.iter().any(|v| v == "ANTIGRAVITY")),
    }
}

/// Approximate rising air from the avatar. Presentation only, no RNG or network state.
pub fn draw_bubbles(c: &mut Canvas, camera: &Camera, player: &Player, now: Duration) {
    let [x, y] = camera.project([
        player.position[0] + player.size[0] * 0.5,
        player.position[1] + 7.,
    ]);
    let z = camera.zoom;
    for i in 0..4 {
        let phase = (now.as_secs_f32() * 1.25 + i as f32 * 0.25).fract();
        let left = x + z
            * ((phase * 5. + i as f32 * 1.9).sin() * 4.
                + if player.facing_left { -5. } else { 5. });
        let top = y - z * phase * 22.;
        let r = z * (0.9 + phase);
        for (dx, dy) in [(0., -1.), (-1., 0.), (1., 0.), (0., 1.)] {
            c.rect(
                Rect {
                    x: left + dx * r,
                    y: top + dy * r,
                    w: r,
                    h: r,
                },
                [209, 244, 255, ((1. - phase) * 190.) as u8],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::avatar::{Input, Players};
    use crate::render::Resources;
    use crate::tile_visuals::WATER;
    use std::path::Path;
    fn pool() -> (World, crate::items::ItemDatabase, Player) {
        let (mut w, db, mut p) = crate::avatar::tests::scene();
        for (i, t) in w.tiles.iter_mut().enumerate() {
            t.foreground = if i >= 56 { 1 } else { 0 };
            if (2..=6).contains(&(i / 8)) && (1..=6).contains(&(i % 8)) {
                t.flags = WATER;
            }
        }
        p.position = [118., 155.];
        p.grounded = false;
        (w, db, p)
    }
    fn jump(pressed: bool) -> Input {
        Input {
            jump: true,
            jump_pressed: pressed,
            ..Default::default()
        }
    }
    #[test]
    fn midwater_stroke_is_edge_triggered_and_dry_air_stays_dry() {
        let (mut w, db, mut p) = pool();
        p.step(jump(true), &w, &db, 0.017, Duration::ZERO).unwrap();
        assert_eq!(p.velocity[1], -270.);
        assert_eq!(p.pending_flags & 0x100080, 0x100080);
        p.step(jump(false), &w, &db, 0.017, Duration::ZERO).unwrap();
        assert!((p.velocity[1] + 264.9).abs() < 0.01);
        p.step(Input::default(), &w, &db, 0.017, Duration::ZERO)
            .unwrap();
        p.step(jump(true), &w, &db, 0.017, Duration::ZERO).unwrap();
        assert!(p.velocity[1] > -270. && p.velocity[1] < 0.);
        // Releasing accelerates deceleration, then a new press while sinking works.
        for _ in 0..9 {
            p.step(Input::default(), &w, &db, 0.017, Duration::ZERO)
                .unwrap();
        }
        assert!(p.velocity[1] > 0.);
        p.step(jump(true), &w, &db, 0.017, Duration::ZERO).unwrap();
        assert_eq!(p.velocity[1], -270.);
        for tile in &mut w.tiles {
            tile.flags = 0;
        }
        p.velocity[1] = 0.;
        p.step(jump(true), &w, &db, 0.017, Duration::ZERO).unwrap();
        assert_eq!(p.velocity[1], 17.);
    }
    #[test]
    fn low_gravity_allows_repeated_falling_jumps_and_mars_does_not() {
        let (mut w, db, mut p) = pool();
        for tile in &mut w.tiles {
            tile.flags = 0;
        }
        let fall = |w: &World, p: &mut Player| {
            p.velocity[1] = 0.;
            p.air_jump = false;
            p.step(Input::default(), w, &db, 0.016, Duration::ZERO).unwrap();
            (p.velocity[1] * 100.).round() / 100.
        };
        assert_eq!(fall(&w, &mut p), 16.);
        w.environment = Some(crate::world::WorldEnvironment { fields: [7, 0, 0, 0], value: 0 });
        assert_eq!(fall(&w, &mut p), 12.);
        p.step(jump(true), &w, &db, 0.016, Duration::ZERO).unwrap();
        assert!(p.velocity[1] > 0.);
        // A switched-off generator changes nothing; an active one overrides Mars.
        w.tiles[0].foreground = 4992;
        assert_eq!(fall(&w, &mut p), 12.);
        w.tiles[0].flags = 0x40;
        assert_eq!(fall(&w, &mut p), 6.);
        for _ in 0..2 {
            p.velocity[1] = 5.;
            p.step(jump(true), &w, &db, 0.016, Duration::ZERO).unwrap();
            assert_eq!(p.velocity[1], -450.);
            assert_eq!(p.pending_flags & 0x100000, 0);
            assert!(!p.air_jump);
            // Still rising: the charge was spent, so another press is ignored.
            p.step(jump(true), &w, &db, 0.016, Duration::ZERO).unwrap();
            assert!(p.velocity[1] > -450.);
        }
    }
    #[test]
    fn water_cap_and_character_gravity() {
        let (w, db, mut p) = pool();
        p.apply_character_state([0; 2], [125., 1200., 200., 310., 700.]);
        p.step(Input::default(), &w, &db, 0.017, Duration::ZERO)
            .unwrap();
        assert!((p.velocity[1] - 3.57).abs() < 0.001);
        for _ in 0..7 {
            p.step(
                Input {
                    right: true,
                    ..Default::default()
                },
                &w,
                &db,
                0.017,
                Duration::ZERO,
            )
            .unwrap();
        }
        assert_eq!(p.velocity[0], 125.);
        // Exact cap enters the existing native drag branch, even with right held.
        p.step(
            Input {
                right: true,
                ..Default::default()
            },
            &w,
            &db,
            0.017,
            Duration::ZERO,
        )
        .unwrap();
        assert!((p.velocity[0] - 104.6).abs() < 0.001);
        p.velocity[1] = 300.;
        p.step(Input::default(), &w, &db, 0.017, Duration::ZERO)
            .unwrap();
        assert!((p.velocity[1] - 120.).abs() < 0.001);
    }
    #[test]
    fn swimming_render() {
        let root = Path::new("../gameFiles/Growtopia v2-994");
        if !root.join("items.dat").exists() {
            return;
        }
        let db = crate::items::ItemDatabase::parse_network(
            &std::fs::read(root.join("items.dat")).unwrap(),
        )
        .unwrap();
        let (mut w, _, mut p) = pool();
        for tile in &mut w.tiles {
            if tile.foreground == 1 {
                tile.foreground = 2;
            }
        }
        let res = Resources::load(root).unwrap();
        let mut renderer = crate::world_view::WorldRenderer::default();
        renderer
            .load(&w, &db, root, Path::new("target/swim-empty"))
            .unwrap();
        let mut actors = Players::default();
        actors.local_id = Some(1);
        actors.zoom = 3.;
        let mut hud = crate::world_hud::Hud::default();
        hud.inventory_y = 1000.;
        hud.console_open = false;
        for step in 0..10 {
            actors.visual_time = Duration::from_millis(17 * step);
            p.step(jump(step == 0), &w, &db, 0.017, actors.visual_time)
                .unwrap();
        }
        assert!(p.position[1] < 120.);
        actors.actors.insert(1, p);
        let mut c = Canvas::new(768, 540);
        renderer.draw_with_hud(
            &mut c,
            &res,
            &w,
            &db,
            &actors,
            &Default::default(),
            &hud,
            &[],
        );
        c.write_png(Path::new("target/swimming.png")).unwrap();
    }
}
