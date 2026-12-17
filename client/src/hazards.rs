//! Timer-driven tile hazards recovered from the native client.
//!
//! Windows `FUN_1402508f8` = Android `NetAvatar::ProcessTileWeAreDirectlyOverForTileEffects`
//! (`00a95ff8`). Addresses, constants and the catalog evidence behind them are in
//! `docs/research/hazards-research/laser-grid.md`.
//!
//! These hazards are keyed on the tile's foreground item ID, not on the item
//! `action` category: a Laser Grid has `action` 17 (an ordinary block) and is
//! never seen by the contact dispatch in `avatar.rs`.
//!
//! The whole cycle is client-local. `Tile+0x3c` is an absolute millisecond
//! deadline that the client arms itself; no wire field carries it, so phases
//! differ between clients and after any tile replacement.
use crate::{
    items::ItemDatabase,
    world::{Tile, World},
};
use std::{collections::VecDeque, time::Duration};

/// Catalog ID of `Laser Grid`.
pub const LASER_GRID: u16 = 5666;

/// Cycle length re-armed by `Tile::SetEffectTimer` (Windows `FUN_140292ab0`).
const CYCLE_MS: u64 = 3000;
/// Lethal band of the laser grid cycle. Native tests are `remaining > 1999`
/// (safe) and `remaining < 1001` (safe), so the band is 1001..=1999.
const LETHAL_LOW_MS: i64 = 1001;
const LETHAL_HIGH_MS: i64 = 1999;
/// Avatars that cannot request a death locally re-arm inside 1001..=1020.
const FOREIGN_REARM_MAX_MS: i64 = 1020;
const FOREIGN_REARM_MS: u64 = 1500;

/// Heat frames live in row 3 of the tile atlas, stepping left from column 7.
pub const LASER_GRID_ROW: u32 = 3;
pub const LASER_GRID_BASE_COLUMN: i64 = 7;
/// Phase boundary and step of the heat ramp (native `0x5dd` and `/188`).
const HEAT_INVERT_MS: i64 = 1501;
const HEAT_STEP_MS: i64 = 188;

/// Positioned tile audio requested by a tile state change (native DrawTile plays
/// the item's `extra_file` when it consumes `Tile+0x4c`).
#[derive(Debug, Clone, PartialEq)]
pub struct TileSound {
    pub file: String,
    /// Tile origin in world pixels.
    pub at: [f32; 2],
}

/// Remaining milliseconds of the tile's effect deadline; zero once expired.
pub fn remaining_ms(tile: &Tile, now: Duration) -> i64 {
    let deadline = tile.effect_timer.as_millis() as i64;
    let now = now.as_millis() as i64;
    if now < deadline { deadline - now } else { 0 }
}

fn set_effect_timer(tile: &mut Tile, ms: u64, now: Duration) {
    tile.effect_timer = now + Duration::from_millis(ms);
}

/// Index of the tile under the centre of the avatar collision rect, which is the
/// tile the native pass queries first.
fn center_tile(world: &World, position: [f32; 2], size: [f32; 2]) -> Option<usize> {
    let x = (position[0] + size[0] * 0.5).div_euclid(32.) as i32;
    let y = (position[1] + size[1] * 0.5).div_euclid(32.) as i32;
    (x >= 0 && y >= 0 && (x as u32) < world.width && (y as u32) < world.height)
        .then(|| y as usize * world.width as usize + x as usize)
}

/// Strict 32x32 tile rectangle overlap, matching the native `DoesWorldRectCollide`
/// gate and the ordinary contact checks in `avatar.rs`.
fn overlaps_tile(position: [f32; 2], size: [f32; 2], tile: [i32; 2]) -> bool {
    let left = tile[0] as f32 * 32.;
    let top = tile[1] as f32 * 32.;
    position[0] + size[0] > left
        && position[0] < left + 32.
        && position[1] + size[1] > top
        && position[1] < top + 32.
}

/// Heat frame of an armed laser grid: the native `phase` ramps up to the middle
/// of the cycle (`remaining` 3000..1500) and back down afterwards.
pub fn laser_grid_frame(tile: &Tile, now: Duration) -> [u32; 2] {
    let remaining = remaining_ms(tile, now);
    let phase = if remaining < HEAT_INVERT_MS {
        remaining
    } else {
        (CYCLE_MS as i64 - remaining).max(0)
    };
    let column = (LASER_GRID_BASE_COLUMN - phase / HEAT_STEP_MS).clamp(0, LASER_GRID_BASE_COLUMN);
    [column as u32, LASER_GRID_ROW]
}

/// Laser grid branch of the native pass.
///
/// Returns `(restarted, lethal)`: the cycle restarted (the draw pass then plays
/// the item's state-change sound) and this avatar must request death now.
fn laser_grid(
    tile: &mut Tile,
    now: Duration,
    local: bool,
    dead: bool,
    overlapping: bool,
) -> (bool, bool) {
    let remaining = remaining_ms(tile, now);
    if remaining != 0 {
        if remaining > LETHAL_HIGH_MS || remaining < LETHAL_LOW_MS {
            return (false, false);
        }
        if local {
            // The native request self-guards on the death state.
            return (false, overlapping && !dead);
        }
        // Only local avatars own the death request; others nudge the deadline.
        if remaining <= FOREIGN_REARM_MAX_MS {
            set_effect_timer(tile, FOREIGN_REARM_MS, now);
        }
        return (false, false);
    }
    set_effect_timer(tile, CYCLE_MS, now);
    (true, false)
}

/// Effects of a bumper or spring bounce (Windows 1402504f0, 5.62 140b03240). Returns true
/// when the local avatar used up an open Steam Launcher, which the server must be told.
pub fn spring(
    world: &mut World,
    items: &ItemDatabase,
    player: &mut crate::avatar::Player,
    (at, id): ([i32; 2], u32),
    now: Duration,
    sounds: &mut VecDeque<TileSound>,
    effects: &mut crate::interaction_effects::InteractionEffects,
) -> bool {
    let (Ok(index), Some(item)) = (crate::interaction::index(world, at), items.records.get(id as usize)) else {
        return false;
    };
    let tile = &mut world.tiles[index];
    if player.local && id == u32::from(crate::avatar::STEAM_LAUNCHER) {
        tile.flags &= !0x40;
        return true;
    }
    if !matches!(item.action, 7 | 24 | 108) {
        return false;
    }
    // The sound repeats at most every 150 ms per avatar.
    if player.spring_sound_at <= now {
        player.spring_sound_at = now + Duration::from_millis(150);
        if !item.extra_file.is_empty() && sounds.len() < 16 {
            sounds.push_back(TileSound {
                file: String::from_utf8_lossy(&item.extra_file).into_owned(),
                at: player.position,
            });
        }
    }
    if u32::from(tile.foreground) == id {
        set_effect_timer(tile, item.audio_volume.into(), now);
        if matches!(id, 1002 | 7882) {
            let y = at[1] as f32 * 32. + 16.;
            effects.emit_splash([at[0] as f32 * 32. + 6., y], 180.);
            effects.emit_splash([at[0] as f32 * 32. + 26., y], 0.);
        }
    }
    false
}

/// Run after movement, before the avatar reports contact death and movement.
pub fn process_center_tile(
    world: &mut World,
    items: &ItemDatabase,
    player: &mut crate::avatar::Player,
    now: Duration,
    sounds: &mut VecDeque<TileSound>,
) {
    let Some(index) = center_tile(world, player.position, player.size) else {
        return;
    };
    let tile = &mut world.tiles[index];
    if tile.foreground != LASER_GRID {
        return;
    }
    let tile_position = [
        (index % world.width as usize) as i32,
        (index / world.width as usize) as i32,
    ];
    let overlapping = overlaps_tile(player.position, player.size, tile_position);
    let (restarted, lethal) = laser_grid(tile, now, player.local, player.dead, overlapping);
    if restarted {
        if let Some(item) = items.records.get(LASER_GRID as usize)
            && !item.extra_file.is_empty()
            && sounds.len() < 16
        {
            sounds.push_back(TileSound {
                file: String::from_utf8_lossy(&item.extra_file).into_owned(),
                at: [tile_position[0] as f32 * 32., tile_position[1] as f32 * 32.],
            });
        }
    }
    if lethal {
        player.set_freeze_state(2);
        player.killed();
        player.contact_death = Some(tile_position);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::avatar::Players;
    use crate::world::TileDamage;

    const LASER_GRID_SOUND: &[u8] = b"audio/switch2.wav";

    pub(crate) fn database(count: u32) -> ItemDatabase {
        let mut b = 1u16.to_le_bytes().to_vec();
        b.extend(count.to_le_bytes());
        for id in 0..count {
            b.extend(id.to_le_bytes());
            b.extend([0; 61]);
        }
        let mut db = ItemDatabase::parse_network(&b).unwrap();
        db.records[LASER_GRID as usize].extra_file = LASER_GRID_SOUND.to_vec();
        db
    }

    /// 8x8 map whose row 3 is a laser grid under a 20x30 avatar at (32, 98).
    fn scene() -> (World, ItemDatabase, Players) {
        let items = database(LASER_GRID as u32 + 1);
        let mut tiles = vec![
            Tile {
                foreground: 0,
                background: 0,
                parent: 0,
                flags: 0,
                extra: None,
                damage: TileDamage::default(),
                received_at: std::time::Duration::ZERO,
                effect_timer: Duration::ZERO,
            };
            64
        ];
        for y in 3..4 {
            for x in 0..8 {
                tiles[y * 8 + x].foreground = LASER_GRID;
            }
        }
        let world = World {
            version: 3,
            flags: 0,
            name: b"TEST".to_vec(),
            width: 8,
            height: 8,
            tiles,
            world_lock: None,
            objects: vec![],
            last_object_uid: 0,
            environment: None,
            serialization: None,
        };
        let (_, _, player) = crate::avatar::tests::scene();
        let mut avatars = Players::default();
        avatars.local_id = Some(1);
        avatars.actors.insert(1, player);
        (world, items, avatars)
    }

    fn run(
        world: &mut World,
        items: &ItemDatabase,
        avatars: &mut Players,
        now: Duration,
    ) -> (Vec<[i32; 2]>, VecDeque<TileSound>) {
        let mut sounds = VecDeque::new();
        let mut deaths = Vec::new();
        for player in avatars.actors.values_mut() {
            process_center_tile(world, items, player, now, &mut sounds);
            deaths.extend(player.contact_death.take());
        }
        (deaths, sounds)
    }

    fn tile_index(spawn: [f32; 2]) -> usize {
        let x = (spawn[0] + 20. * 0.5).div_euclid(32.) as usize;
        let y = (spawn[1] + 30. * 0.5).div_euclid(32.) as usize;
        y * 8 + x
    }

    #[test]
    fn springs_animate_their_tile_and_repeat_their_sound_every_150_ms() {
        let (mut world, mut items, mut avatars) = scene();
        let mut spring_item = |id: usize, action, volume| {
            items.records[id].id = id as u32;
            items.records[id].action = action;
            items.records[id].audio_volume = volume;
            items.records[id].extra_file = b"audio/boing.wav".to_vec();
        };
        spring_item(1002, 7, 200);
        spring_item(3498, 17, 0);
        world.tiles[9].foreground = 1002;
        (world.tiles[10].foreground, world.tiles[10].flags) = (3498, 0x40);
        let player = avatars.actors.get_mut(&1).unwrap();
        let mut sounds = VecDeque::new();
        let mut effects = Default::default();
        let mut bounce = |at, id, ms, world: &mut World, player: &mut crate::avatar::Player| {
            spring(world, &items, player, (at, id), Duration::from_millis(ms), &mut sounds, &mut effects)
                .then_some(0)
                .unwrap_or(sounds.len())
        };
        assert_eq!(bounce([1, 1], 1002, 1000, &mut world, player), 1);
        assert_eq!(remaining_ms(&world.tiles[9], Duration::from_millis(1000)), 200);
        assert_eq!(bounce([1, 1], 1002, 1100, &mut world, player), 1);
        assert_eq!(bounce([1, 1], 1002, 1150, &mut world, player), 2);
        // Tiles outside the world and items that do not bounce are ignored.
        assert_eq!(bounce([-1, 1], 1002, 2000, &mut world, player), 2);
        assert_eq!(bounce([1, 1], 1, 2000, &mut world, player), 2);
        // Only the local avatar uses up an open Steam Launcher.
        player.local = false;
        assert_eq!(bounce([2, 1], 3498, 2000, &mut world, player), 2);
        assert_eq!(world.tiles[10].flags, 0x40);
        player.local = true;
        assert_eq!(bounce([2, 1], 3498, 2000, &mut world, player), 0);
        assert_eq!(world.tiles[10].flags, 0);
    }

    #[test]
    fn fresh_cycle_arms_three_seconds_and_requests_the_switch_sound() {
        let (mut world, items, mut avatars) = scene();
        let (deaths, sounds) = run(&mut world, &items, &mut avatars, Duration::from_secs(10));
        assert!(deaths.is_empty());
        let tile = &world.tiles[tile_index([32., 98.])];
        assert_eq!(tile.effect_timer, Duration::from_millis(13_000));
        assert_eq!(sounds.len(), 1);
        assert_eq!(sounds[0].file, "audio/switch2.wav");
    }

    #[test]
    fn lethal_band_only_starts_after_the_heat_ramp() {
        let spawn = [32., 98.];
        let index = tile_index(spawn);
        for (remaining, lethal) in [
            (2999, false),
            (2000, false),
            (1999, true),
            (1500, true),
            (1001, true),
            (1000, false),
            (0, false),
        ] {
            let (mut world, items, mut avatars) = scene();
            world.tiles[index].effect_timer = Duration::from_millis(10_000 + remaining as u64);
            let (deaths, _) = run(&mut world, &items, &mut avatars, Duration::from_secs(10));
            assert_eq!(deaths.len(), usize::from(lethal), "remaining {remaining}");
            assert_eq!(avatars.actors[&1].dead, lethal, "remaining {remaining}");
            if lethal {
                assert_eq!(deaths[0], [1, 3]);
                assert_eq!(avatars.actors[&1].freeze_state, 2);
            }
        }
    }

    #[test]
    fn hot_tile_without_rect_overlap_does_not_kill() {
        let (mut world, items, mut avatars) = scene();
        world.tiles[tile_index([32., 98.])].effect_timer = Duration::from_millis(11_500);
        avatars.actors.get_mut(&1).unwrap().position = [160., 98.];
        let (deaths, _) = run(&mut world, &items, &mut avatars, Duration::from_secs(10));
        assert!(deaths.is_empty());
        assert!(!avatars.actors[&1].dead);
    }

    #[test]
    fn dead_local_avatar_is_not_killed_twice() {
        let (mut world, items, mut avatars) = scene();
        world.tiles[tile_index([32., 98.])].effect_timer = Duration::from_millis(11_500);
        avatars.actors.get_mut(&1).unwrap().killed();
        let (deaths, _) = run(&mut world, &items, &mut avatars, Duration::from_secs(10));
        assert!(deaths.is_empty());
    }

    #[test]
    fn remote_avatar_rearms_the_cycle_instead_of_reporting_death() {
        let (mut world, items, mut avatars) = scene();
        let player = avatars.actors.get_mut(&1).unwrap();
        player.local = false;
        world.tiles[tile_index([32., 98.])].effect_timer = Duration::from_millis(11_010);
        let (deaths, _) = run(&mut world, &items, &mut avatars, Duration::from_secs(10));
        assert!(deaths.is_empty());
        assert_eq!(
            world.tiles[tile_index([32., 98.])].effect_timer,
            Duration::from_millis(11_500)
        );

        let (mut world, items, mut avatars) = scene();
        avatars.actors.get_mut(&1).unwrap().local = false;
        world.tiles[tile_index([32., 98.])].effect_timer = Duration::from_millis(11_500);
        let (deaths, _) = run(&mut world, &items, &mut avatars, Duration::from_secs(10));
        assert!(deaths.is_empty());
        assert_eq!(
            world.tiles[tile_index([32., 98.])].effect_timer,
            Duration::from_millis(11_500)
        );
    }

    #[test]
    fn expired_cycle_restarts_and_clears_the_lethal_state() {
        let (mut world, items, mut avatars) = scene();
        let index = tile_index([32., 98.]);
        world.tiles[index].effect_timer = Duration::from_millis(9_500);
        let (deaths, sounds) = run(&mut world, &items, &mut avatars, Duration::from_secs(10));
        assert!(deaths.is_empty());
        assert_eq!(
            world.tiles[index].effect_timer,
            Duration::from_millis(13_000)
        );
        assert_eq!(sounds.len(), 1);
    }

    #[test]
    fn dead_actor_reports_once_across_two_cycles() {
        let (mut world, items, mut avatars) = scene();
        let start = Duration::from_secs(10);
        let mut frame = Duration::ZERO;
        let mut deaths = 0;
        let mut sounds = 0;
        // Two cycles at the simulated 17 ms update cadence.
        while frame < Duration::from_millis(6_000) {
            let now = start + Duration::from_millis(frame.as_millis() as u64);
            let (killed, queued) = run(&mut world, &items, &mut avatars, now);
            deaths += killed.len();
            sounds += queued.len();
            if !killed.is_empty() {
                // Death is client-reported once and the actor stays frozen until
                // the server freeze transition, exactly like the spike path.
                assert_eq!(avatars.actors[&1].freeze_state, 2);
                assert!(avatars.actors[&1].dead);
            }
            frame += Duration::from_millis(17);
        }
        assert_eq!(deaths, 1, "one report until revival");
        assert_eq!(sounds, 2, "one state-change sound per restarted cycle");
    }

    #[test]
    fn heat_frames_peak_in_the_middle_of_the_cycle() {
        let (mut world, _, _) = scene();
        let index = tile_index([32., 98.]);
        let mut frame = |remaining: u64| {
            world.tiles[index].effect_timer = Duration::from_millis(10_000 + remaining);
            laser_grid_frame(&world.tiles[index], Duration::from_secs(10))
        };
        assert_eq!(frame(3000), [7, LASER_GRID_ROW]);
        assert_eq!(frame(2812), [6, LASER_GRID_ROW]);
        assert_eq!(frame(2000), [2, LASER_GRID_ROW]);
        assert_eq!(frame(1500), [0, LASER_GRID_ROW]);
        assert_eq!(frame(1000), [2, LASER_GRID_ROW]);
        assert_eq!(frame(0), [7, LASER_GRID_ROW]);
    }
}
