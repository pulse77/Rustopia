// SPDX-License-Identifier: MIT
//! Underwater controller support. See docs/research/swimming.md.
use super::{Player, World};

pub fn center_tile<'a>(world: &'a World, player: &Player) -> Option<&'a crate::world::Tile> {
    let center =
        [0, 1].map(|axis| ((player.position[axis] + 0.5 * player.size[axis]) / 32.).floor() as i32);
    world
        .tiles
        .get(crate::interaction::index(world, center).ok()?)
}

/// Contact state kept between updates (+185, +186, +162f and +14c in Windows 2.994).
#[derive(Debug, Clone, Copy, Default)]
pub struct Footing {
    pub slick: bool,
    pub sticky: bool,
    water_time: Option<f32>,
    board: bool,
    board_lasts: bool,
}

const HAT: usize = 0;
const SHIRT: usize = 1;
const PANTS: usize = 2;
const FEET: usize = 3;
const FACE: usize = 4;
const HAND: usize = 5;
const BACK: usize = 6;
const HAIR: usize = 7;
const NECK: usize = 8;

/// Whether the clothes slide as on ice, and whether they prevent all sliding.
pub fn traction(items: &crate::items::ItemDatabase, worn: &[u16; 9]) -> (bool, bool) {
    let any = |kind| worn.iter().any(|&id| items.records.get(id as usize).is_some_and(|i| i.traction == kind));
    // 5.62 140b06b40 adds the coat, the penguin, the chucks and the catalog's own traction byte.
    let slick = (worn[SHIRT] == 7408 && worn[HAT] == 7410)
        || worn[NECK] == 8374
        || worn[SHIRT] == 9078
        || matches!(worn[FEET], 10404 | 14076)
        || any(1);
    (slick, worn[FEET] == 5418 || any(2))
}

impl Footing {
    /// Windows 140242268: both flags last until the next landing, so they also apply in the air.
    pub fn land(&mut self, tile: &crate::world::Tile, items: &crate::items::ItemDatabase, worn: &[u16; 9]) {
        let action = items.records.get(tile.foreground as usize).map_or(0, |i| i.action);
        let (slick, grip) = traction(items, worn);
        self.slick = (action == 29 || tile.foreground == 5602 || slick) && !grip;
        self.sticky = action == 128;
    }
    /// Windows 14024b4bc, 5.63 14051c465 in ProcessTileWeAreOverLocalOrNot (14051bc90):
    /// boards hold the player at the surface for three seconds (5.63 constant 0x141b14790)
    /// after entering water; dinghies and jet skis on the feet have no time limit.
    /// Touching ground ends it.
    /// `file` is for a board whose render file says so, in the same slots.
    pub fn enter_water(&mut self, wet: bool, grounded: bool, worn: &[u16; 9], file: bool, dt: f32) {
        if grounded {
            self.board = false;
        }
        if !wet {
            self.water_time = None;
            return;
        }
        let board = |id| floats(id) || floating_class(id);
        if self.water_time.is_none() {
            self.board |= file || board(worn[HAND]) || board(worn[FEET]) || matches!(worn[FEET], 7518 | 7530);
        }
        let elapsed = self.water_time.map_or(0., |t| t + dt);
        self.water_time = Some(elapsed);
        // 5.63 14051c59b checks the feet slot only.
        self.board_lasts = matches!(worn[FEET], 6996 | 7518 | 7530);
        if elapsed > 3. && !self.board_lasts {
            self.board = false;
        }
    }
    pub fn floating(&self) -> bool {
        self.board && self.water_time.is_some()
    }
    /// `m_IsSurfing`, which also lasts through a jump out of the water.
    pub fn surfing(&self) -> bool {
        self.board
    }
    /// 5.43 `NetAvatar::OnSetClothing` (Net/NetAvatar.c:10096): other clothes end the ride unless
    /// a board is among them. A file counts in the hand only.
    pub fn dressed(&mut self, worn: &[u16; 9], file: bool) {
        self.board &= file || floats(worn[HAND]) || floats(worn[FEET]) || floating_class(worn[HAND]);
    }
}

/// Items that float on water from the hand or feet slot: 5.63 FUN_140669d60. 2.994
/// 14024b4bc knew only the four Surfboards and the Fishing Dinghy.
pub fn floats(id: u16) -> bool {
    matches!(
        id,
        4822 | 4824 | 4826 | 4828 | 6996 | 9648 | 10390 | 10688 | 11670 | 12888 | 13322 | 13604
    )
}

/// The classes that say yes when 5.63 asks the item's render object (vtable +0x290) and are not in
/// that list: Cruisin' Crab and Snowboard. Render files have the option `IsSurfboard`.
pub fn floating_class(id: u16) -> bool {
    matches!(id, 12238 | 12878)
}

/// Windows 140240ecc speed cap: sticky ground 60%, glue without a background 50%, ghosts 330.
pub fn speed_limit(limit: f32, ghost: bool, sticky: bool, center: Option<&crate::world::Tile>) -> f32 {
    if ghost {
        return 330.;
    }
    limit
        * if sticky { 0.6 } else { 1. }
        * if center.is_some_and(|t| t.flags & 0x800 != 0 && t.background == 0) { 0.5 } else { 1. }
}

/// Action 60 (fans and conveyors): full speed along the arrow, at most 100 against it.
pub fn conveyor(
    vx: f32,
    limit: f32,
    center: Option<&crate::world::Tile>,
    items: &crate::items::ItemDatabase,
) -> f32 {
    let Some(tile) = center else { return vx };
    if items.records.get(tile.foreground as usize).is_none_or(|i| i.action != 60) {
        return vx;
    }
    let side = if tile.flags & 0x20 == 0 { 1. } else { -1. };
    let along = vx * side;
    let pushed = if along < -100. {
        -100.
    } else if (0. ..1000.).contains(&along) {
        1000.
    } else {
        along
    };
    pushed.min(limit) * side
}

/// Belts move whole pixels once per native update (about 17 ms), 100 pixels per second.
/// `time` carries shorter frames over, so the speed does not depend on the refresh rate.
pub fn belt_step(tile: &crate::world::Tile, time: &mut f32, dt: f32) -> i32 {
    *time += dt;
    if *time < 0.0155 {
        return 0;
    }
    let pixels = (std::mem::take(time) * 100.).round() as i32;
    if tile.flags & 0x20 == 0 { pixels } else { -pixels }
}

/// Items that hold on to a climbing wall (Windows 140243f2c, 5.62 140b01f10).
/// Will of the Wild also needs its power, which the server grants in the second state mask.
pub fn climbs(items: &crate::items::ItemDatabase, worn: &[u16; 9], powers: u32) -> bool {
    matches!(worn[HAND], 3588 | 8042)
        || matches!(worn[FEET], 3590 | 5440 | 7094 | 8018 | 9034)
        || (worn[HAIR] == 5712 && powers & 0x100 != 0)
        || worn.iter().any(|&id| items.records.get(id as usize).is_some_and(|i| i.climbing))
}

/// Hay and Snow Blocks weaken jumps; Snowshoes cancel the snow. Windows 140246228 prefers
/// the middle of the feet, then the left and right edges.
pub fn soft_ground(
    world: &World,
    items: &crate::items::ItemDatabase,
    player: &Player,
) -> Result<bool, String> {
    let y = player.position[1] + player.size[1] + 1.;
    let x = player.position[0];
    let mut below = None;
    for at in [x + player.size[0] * 0.5, x, x + player.size[0] - 1.] {
        let cell = [(at / 32.).floor() as i32, (y / 32.).floor() as i32];
        let Ok(index) = crate::interaction::index(world, cell) else { continue };
        let tile = &world.tiles[index];
        let solid = items.records.get(tile.foreground as usize).is_some_and(|i| i.collision_type != 0);
        if solid {
            below = Some(tile.foreground);
            break;
        }
    }
    Ok(below == Some(5108) || (below == Some(5396) && player.clothing[FEET] != 5420))
}

/// Equipment that slows a fall while jump is held: 5.63 gravity step 140530170
/// (2.994 1402418a4 had a shorter list). IDs are the 5.63 checks, slot by slot.
pub fn glides(worn: &[u16; 9]) -> bool {
    matches!(worn[HAND], 1020 | 1876 | 7034 | 7696 | 9424 | 10186 | 10714 | 11292 | 13694 | 14238)
        || matches!(worn[FEET], 3074 | 6372 | 7144 | 10666)
        || matches!(worn[HAT], 5278 | 5322 | 9132 | 13370 | 13610 | 14022)
        || matches!(
            worn[BACK],
            1762 | 1784 | 4880 | 5206 | 6758 | 8286 | 8552 | 9088 | 10718 | 10754
        )
        || worn[PANTS] == 4946
        || matches!(worn[FACE], 7836..=7842)
        || worn[HAIR] == 5482
        || matches!(worn[NECK], 5200 | 10632 | 10634 | 11318)
}

/// Leaf Propeller (hat): 5.63 140530170 glides with it even while state bit 16 is set.
pub const LEAF_PROPELLER: u16 = 13610;

/// Movement flags the gravity step 140530170 adds while a glider slows the fall (falling,
/// jump held, not underwater, positive gravity). Hand gliders, the Grow Air Balloon feet
/// (7144), the back 10718, the feet 3074 and the hat 5278 send 0x40000 (14053040d,
/// 1405304b0); the other back, pants, feet, hat, hair, neck, hand 10714 and Elephant faces
/// send 0x80000 (14053066a), as do the Leaf Propeller (1405306f2, even with state bit 16)
/// and the neck 5200 (140530781). `restricted` is state bit 16, which disables all but the
/// Leaf Propeller.
pub fn glide_flags(worn: &[u16; 9], restricted: bool) -> u32 {
    let mut flags = 0;
    if worn[HAT] == LEAF_PROPELLER {
        flags |= 0x80000;
    }
    if restricted {
        return flags;
    }
    if matches!(worn[HAND], 1020 | 1876 | 7034 | 7696 | 9424 | 10186 | 11292 | 13694 | 14238)
        || worn[FEET] == 7144
        || worn[BACK] == 10718
        || worn[FEET] == 3074
        || worn[HAT] == 5278
    {
        flags |= 0x40000;
    }
    if matches!(worn[BACK], 1762 | 1784 | 4880 | 5206 | 6758 | 8286 | 8552 | 9088 | 10754)
        || worn[PANTS] == 4946
        || matches!(worn[FEET], 6372 | 10666)
        || matches!(worn[HAT], 5322 | 9132 | 13370 | 14022)
        || worn[HAIR] == 5482
        || matches!(worn[NECK], 5200 | 10632 | 10634 | 11318)
        || worn[HAND] == 10714
        || matches!(worn[FACE], 7836..=7842)
    {
        flags |= 0x80000;
    }
    flags
}

/// Movement flags OnJump (5.63 14050e65d, 5.43 :8175-8195) adds to an airborne jump: capes
/// on the back (7582, 8576-8582) send 0x80000; double-jump wings and the like (hand,
/// back, neck lists, the back range 7676-7682) or state bit 1 send 0x4000000.
pub fn air_jump_flags(worn: &[u16; 9], state: u32) -> u32 {
    let mut flags = 0;
    if worn[BACK] == 7582 || (8576..=8582).contains(&worn[BACK]) {
        flags |= 0x80000;
    }
    if matches!(worn[HAND], 7696 | 10186 | 11292)
        || matches!(
            worn[BACK],
            7734 | 7834 | 9320 | 9322 | 9408 | 9760 | 10054 | 10182 | 10184 | 10188 | 10534
                | 10754 | 10806 | 11050 | 11288 | 11294 | 11300 | 11350 | 11352 | 11462
                | 11478 | 11544 | 11660 | 11662 | 12234 | 12856 | 7676..=7682
        )
        || matches!(worn[NECK], 10632 | 10634 | 11048 | 11302 | 11318 | 11988)
        || state & 2 != 0
    {
        flags |= 0x4000000;
    }
    flags
}

/// Floaties and water wings push the wearer back to the surface.
pub fn buoyant(worn: &[u16; 9]) -> bool {
    matches!(worn[NECK], 1666 | 7516) || matches!(worn[HAND], 1668 | 6320)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::avatar::{Input, Players};
    use crate::render::{Canvas, Resources};
    use crate::tile_visuals::WATER;
    use std::path::Path;
    use std::time::Duration;

    #[test]
    fn boards_follow_the_5_63_list_and_feet_slot() {
        let mut worn = [0; 9];
        // Added by 5.63, e.g. Go Anywhere Surfboard and Wind Surfer on the feet.
        for id in [9648, 13604] {
            worn[FEET] = id;
            let mut footing = Footing::default();
            footing.enter_water(true, false, &worn, false, 0.017);
            assert!(footing.floating(), "{id}");
            // Ordinary boards sink after three seconds.
            footing.enter_water(true, false, &worn, false, 3.1);
            assert!(!footing.floating(), "{id}");
        }
        // A Jet Ski on the feet lasts.
        worn[FEET] = 7518;
        let mut footing = Footing::default();
        footing.enter_water(true, false, &worn, false, 0.017);
        footing.enter_water(true, false, &worn, false, 10.);
        assert!(footing.floating());
        // Only the hand and feet slots float.
        worn = [0; 9];
        worn[BACK] = 9648;
        let mut footing = Footing::default();
        footing.enter_water(true, false, &worn, false, 0.017);
        assert!(!footing.floating());
    }

    #[test]
    fn glide_items_follow_the_5_63_slot_checks() {
        let wear = |slot: usize, id: u16| {
            let mut worn = [0; 9];
            worn[slot] = id;
            glides(&worn)
        };
        // Older entries still glide.
        assert!(wear(HAND, 1020) && wear(BACK, 1784) && wear(FACE, 7840));
        // Added by 5.63: Lace Parasol, Grow Air Balloon, Leaf Propeller,
        // Grow X Rocket Wings and Silk Scarf.
        assert!(wear(HAND, 14238) && wear(FEET, 10666) && wear(HAT, 13610));
        assert!(wear(BACK, 10718) && wear(NECK, 10632));
        // The slot matters: a parasol in the back slot does not count.
        assert!(!wear(BACK, 14238) && !wear(FACE, 7843));
    }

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
    fn splashes_match_the_recorded_native_ones() {
        let data: serde_json::Value =
            serde_json::from_str(include_str!("../../docs/evidence/swim-animation/native-splash.json")).unwrap();
        let mut count = 0;
        for event in data.as_object().unwrap().values().flat_map(|v| v.as_array().unwrap()) {
            let (_, _, mut p) = pool();
            let num = |v: &serde_json::Value| v.as_f64().unwrap() as f32;
            let wet = event["leaving"] == 0;
            p.in_water = !wet;
            p.velocity = [num(&event["v"][0]), num(&event["v"][1])];
            p.position = [0, 1].map(|i| num(&event["tile"][i]) * 32. + 16. - p.size[i] * 0.5);
            p.splash_quiet = num(&event["busy"]);
            p.cross_water(wet, 0.);
            let drops = event["drops"].as_array().unwrap();
            assert_eq!(p.splash.is_some(), !drops.is_empty(), "{event}");
            let Some((point, angle)) = p.splash else { continue };
            assert_eq!(p.pending_sounds.is_empty(), num(&event["busy"]) > 0.);
            count += 1;
            for drop in drops {
                for i in 0..2 {
                    assert!((num(&drop[3 + i]) - point[i]).abs() <= 8., "{point:?} {event}");
                }
                let gap = (num(&drop[7]) - angle + 540.).rem_euclid(360.) - 180.;
                assert!(gap.abs() <= 80.01, "{angle} {event}");
            }
        }
        assert_eq!(count, 9);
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
