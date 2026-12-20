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

/// The kind of cycle a tile under the avatar's centre runs, by foreground item.
/// Windows 1402508f8, 5.62 140b0ab70 and 5.63 14051b730 (unchanged); the numbers are
/// milliseconds still remaining.
struct Cycle {
    length: u64,
    /// The band is exclusive in the native tests (`> 1000`, `< 2000`).
    lethal: std::ops::Range<i64>,
}

fn cycle(id: u16) -> Option<Cycle> {
    let (length, lethal) = match id {
        LASER_GRID => (3000, 1001..2000),
        // Looming Shadows, Triffid, Vapor Vent, Pineapple and Growtopian-Eating Plant.
        LOOMING_SHADOWS | 6402 | 7116 | 8526 | 8712 => (3000, 1001..1500),
        // Morbid Hand, 5.62 only.
        MORBID_HAND => (1500, 501..750),
        // Hanging Bats only animate.
        5240 => (3000, 0..0),
        _ => return None,
    };
    Some(Cycle { length, lethal })
}
const LOOMING_SHADOWS: u16 = 5238;
const DEMENTED_COWL: u16 = 5234;
const MORBID_HAND: u16 = 10208;
/// Both pour onto the tile below them, and are triggered by an avatar standing there.
const MURDER_HOLE: u16 = 7286;
const DUNKING_BUCKET: u16 = 7524;
const POUR_MS: u64 = 2000;
const POUR_LETHAL: std::ops::Range<i64> = 251..1250;
const MAIN_DOOR: u16 = 6;

/// Avatars that cannot request a death locally re-arm inside 1001..=1020.
const FOREIGN_REARM_MAX_MS: i64 = 1020;
const FOREIGN_REARM_MS: u64 = 1500;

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
pub(crate) fn center_tile(world: &World, position: [f32; 2], size: [f32; 2]) -> Option<usize> {
    let x = (position[0] + size[0] * 0.5).div_euclid(32.) as i32;
    let y = (position[1] + size[1] * 0.5).div_euclid(32.) as i32;
    (x >= 0 && y >= 0 && (x as u32) < world.width && (y as u32) < world.height)
        .then(|| y as usize * world.width as usize + x as usize)
}

/// Strict 32x32 tile rectangle overlap, matching the native `DoesWorldRectCollide`
/// gate and the ordinary contact checks in `avatar.rs`.
pub(crate) fn overlaps_tile(position: [f32; 2], size: [f32; 2], tile: [i32; 2]) -> bool {
    let left = tile[0] as f32 * 32.;
    let top = tile[1] as f32 * 32.;
    position[0] + size[0] > left
        && position[0] < left + 32.
        && position[1] + size[1] > top
        && position[1] < top + 32.
}

/// Atlas cell of a tile that animates with its own effect timer, replacing the catalog cell.
/// Windows 1402aed48, 5.62 140a55894 to 140a560b7.
pub fn timed_frame(tile: &Tile, now: Duration) -> Option<[u32; 2]> {
    let remaining = remaining_ms(tile, now);
    let (column, row) = match tile.foreground {
        LOOMING_SHADOWS | LASER_GRID => (0, 3),
        6402 => (8, 2),
        7116 | 8712 => (8, 3),
        8526 => (4, 0),
        MORBID_HAND => {
            let elapsed = if remaining > 0 { 1500 - remaining } else { 0 };
            return Some([(14 - elapsed / 187).max(7) as u32, 31]);
        }
        MURDER_HOLE => return Some([pour_column(remaining), 13]),
        DUNKING_BUCKET if remaining > 0 => return Some([pour_column(remaining), 9]),
        _ => return None,
    };
    // The phase ramps up to the middle of the cycle and back down afterwards.
    let phase = if remaining < HEAT_INVERT_MS { remaining } else { (3000 - remaining).max(0) };
    Some([column + (7 - phase / HEAT_STEP_MS).clamp(0, 7) as u32, row])
}

fn pour_column(remaining: i64) -> u32 {
    let elapsed = if remaining > 0 { POUR_MS as i64 - remaining } else { 0 };
    (7 - elapsed / 251).clamp(0, 7) as u32
}

/// Second cell of a pouring tile, drawn over the tile below it.
pub fn spill_frame(tile: &Tile, now: Duration) -> Option<[u32; 2]> {
    matches!(tile.foreground, MURDER_HOLE | DUNKING_BUCKET)
        .then(|| timed_frame(tile, now))
        .flatten()
        .map(|[column, row]| [column, row + 1])
}

/// One native pass over the tile under the avatar's centre.
///
/// Returns `(restarted, lethal)`: the cycle restarted (the draw pass then plays the
/// item's state-change sound) and this avatar must request death now.
fn run_cycle(tile: &mut Tile, cycle: &Cycle, now: Duration, can_die: bool) -> (bool, bool) {
    let remaining = remaining_ms(tile, now);
    if remaining == 0 {
        set_effect_timer(tile, cycle.length, now);
        return (true, false);
    }
    if !cycle.lethal.contains(&remaining) {
        return (false, false);
    }
    if can_die {
        return (false, true);
    }
    // Only avatars that can die own the request; the others nudge the deadline.
    // The shorter Morbid Hand cycle has the same branch with bounds that never meet.
    if cycle.length == 3000 && remaining <= FOREIGN_REARM_MAX_MS {
        set_effect_timer(tile, FOREIGN_REARM_MS, now);
    }
    (false, false)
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
    // The sound repeats at most every 150 ms per avatar (the shared audio gate).
    if player.can_play_audio_again(now.as_millis() as u64) {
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
        player.last_center = None;
        return;
    };
    let at = [
        (index % world.width as usize) as i32,
        (index / world.width as usize) as i32,
    ];
    // 5.63 ProcessTileWeAreDirectlyOver 1405183f0..1405184b9 (5.43 NetAvatar.c:14114-14125): a
    // non-ghost avatar whose centre tile collides for it and overlaps its rect is touched
    // deadly, like a spike. OnTouchedDeadly is a no-op while frozen, so it fires once.
    if player.local
        && player.state[0] & 1 == 0
        && !player.controls.noclip
        && player.controls.contact.lethal
        && player.freeze_state == 0
        && stuck_in(world, items, player, index)
        && overlaps_tile(player.position, player.size, at)
    {
        player.touched_deadly(at);
    }
    // The tile above the avatar's head, half its height up from the top edge.
    let above = [player.position[0], player.position[1] - player.size[1]];
    // 5.63 14051b730 looks both tiles up first and returns before any effect when either
    // is outside the world. The last-tile record (+0x36d0) belongs to 14051bc90 and still moves.
    let Some(above) = center_tile(world, above, player.size) else {
        player.last_center = Some(index);
        return;
    };
    let mut play = |id: u16| {
        if let Some(item) = items.records.get(id as usize)
            && !item.extra_file.is_empty()
            && sounds.len() < 16
        {
            sounds.push_back(TileSound {
                file: String::from_utf8_lossy(&item.extra_file).into_owned(),
                at: at.map(|v| v as f32 * 32.),
            });
        }
    };
    let mut lethal = false;
    let tile = &mut world.tiles[index];
    let centre = tile.foreground;
    if let Some(cycle) = cycle(centre) {
        // Demented Cowl (hair) makes its wearer welcome among the Looming Shadows.
        let welcome = centre == LOOMING_SHADOWS && player.clothing[7] == DEMENTED_COWL;
        let (restarted, kills) = run_cycle(tile, &cycle, now, player.local && !welcome);
        lethal = kills;
        // Only the Laser Grid's item names a state-change sound.
        if restarted {
            play(centre);
        }
    }
    {
        let tile = &mut world.tiles[above];
        let remaining = remaining_ms(tile, now);
        match tile.foreground {
            MURDER_HOLE if remaining == 0 => set_effect_timer(tile, POUR_MS, now),
            MURDER_HOLE if POUR_LETHAL.contains(&remaining) => {
                // 5.62 spares an avatar in the Main Door and stops the pour instead.
                if centre != MAIN_DOOR {
                    lethal |= player.local;
                } else if remaining <= 400 {
                    tile.effect_timer = Duration::ZERO;
                }
            }
            DUNKING_BUCKET if remaining == 0 && tile.flags & 0x40 != 0 => {
                set_effect_timer(tile, POUR_MS, now);
            }
            _ => {}
        }
    }
    // Bubble Wrap, chocolate and Zen Garden backgrounds react to whoever stands in them.
    // Windows 1402bf59e, 5.62 140a65fc9: gardens on entry, the others on every update.
    let tile = &mut world.tiles[index];
    if tile.background != 0
        && let Some(item) = items.records.get(tile.background as usize)
        && item.action == 22
    {
        if item.texture_type == 5 {
            if player.last_center != Some(index) {
                tile.flags |= TRODDEN;
                play(tile.background);
            }
        } else {
            if tile.popped_until <= now {
                play(tile.background);
            }
            tile.popped_until = now + Duration::from_millis(item.audio_volume.into());
        }
    }
    player.last_center = Some(index);
    // The native request checks the overlap and the avatar's own death state.
    if lethal && player.controls.contact.lethal && overlaps_tile(player.position, player.size, at) {
        player.touched_deadly(at);
    }
}

/// `Tile::IsCollidable(tile, netID, world, true)` (5.63 140699970) for the centre tile, the
/// same predicate tile contact uses. A tile without metadata does not kill.
fn stuck_in(world: &World, items: &ItemDatabase, player: &crate::avatar::Player, index: usize) -> bool {
    items
        .records
        .get(world.tiles[index].foreground as usize)
        .is_some_and(|item| {
            crate::avatar::collides_ignoring_one_way(world, index, item.collision_type, player.user_id)
                .unwrap_or(false)
        })
}

/// Tile flag the client itself sets on a Zen Garden that somebody walked through.
pub const TRODDEN: u16 = 0x100;

#[cfg(test)]
#[path = "hazard_replay.rs"]
mod hazard_replay;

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

    pub(crate) fn empty_tile() -> Tile {
        Tile {
            component: None,
            foreground: 0,
            background: 0,
            parent: 0,
            flags: 0,
            extra: None,
            damage: TileDamage::default(),
            received_at: Duration::ZERO,
            effect_timer: Duration::ZERO,
            popped_until: Duration::ZERO,
        }
    }

    /// 8x8 map whose row 3 is a laser grid under a 20x30 avatar at (32, 98).
    fn scene() -> (World, ItemDatabase, Players) {
        let items = database(LASER_GRID as u32 + 1);
        let mut tiles = vec![
            Tile {
                component: None,
                foreground: 0,
                background: 0,
                parent: 0,
                flags: 0,
                extra: None,
                damage: TileDamage::default(),
                received_at: std::time::Duration::ZERO,
                effect_timer: Duration::ZERO,
                popped_until: Duration::ZERO,
            };
            64
        ];
        for y in 3..4 {
            for x in 0..8 {
                tiles[y * 8 + x].foreground = LASER_GRID;
            }
        }
        let world = World {
           respawn_timeout: false,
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
        // The gate is strict: 150 ms later is still too soon (CanPlayAudioAgain).
        assert_eq!(bounce([1, 1], 1002, 1150, &mut world, player), 1);
        assert_eq!(bounce([1, 1], 1002, 1151, &mut world, player), 2);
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
    fn nothing_runs_when_the_tile_above_the_head_is_outside_the_world() {
        // 5.63 14051b730 returns before any effect when the second lookup fails.
        let (mut world, items, mut avatars) = scene();
        world.tiles[1].foreground = LASER_GRID;
        let player = avatars.actors.get_mut(&1).unwrap();
        (player.position, player.size) = ([32., 2.], [20., 30.]);
        let (deaths, sounds) = run(&mut world, &items, &mut avatars, Duration::from_secs(10));
        assert!(deaths.is_empty() && sounds.is_empty());
        assert_eq!(world.tiles[1].effect_timer, Duration::ZERO);
        assert_eq!(avatars.actors[&1].last_center, Some(1));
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

    /// 5.63 1405183f0: an avatar stuck in a collidable centre tile dies once, like a spike.
    #[test]
    fn stuck_in_a_solid_block_reports_one_spike_death() {
        let (mut world, mut items, mut avatars) = scene();
        items.records[2].collision_type = 1;
        let at = tile_index([32., 98.]);
        world.tiles[at].foreground = 2;
        let mut deaths = Vec::new();
        for frame in 0..5 {
            let now = Duration::from_millis(10_000 + frame * 16);
            deaths.extend(run(&mut world, &items, &mut avatars, now).0);
        }
        assert_eq!(deaths, vec![[1, 3]]);
        let player = &avatars.actors[&1];
        assert!(player.dead);
        assert_eq!(player.freeze_state, 2);
        // The server's respawn clears the freeze; a still-stuck avatar dies again.
        avatars.actors.get_mut(&1).unwrap().set_freeze_state(0);
        let (deaths, _) = run(&mut world, &items, &mut avatars, Duration::from_secs(11));
        assert_eq!(deaths, vec![[1, 3]]);
    }

    #[test]
    fn ghosts_one_way_tiles_and_frozen_avatars_are_not_killed_by_a_block() {
        let cases: [(u16, fn(&mut crate::avatar::Player)); 5] = [
            (2, |p| p.state[0] |= 1),
            (2, |p| p.controls.noclip = true),
            (2, |p| p.set_freeze_state(1)),
            (2, |p| p.local = false),
            (3, |_| {}),
        ];
        for (case, (id, setup)) in cases.into_iter().enumerate() {
            let (mut world, mut items, mut avatars) = scene();
            items.records[2].collision_type = 1;
            items.records[3].collision_type = 2;
            let at = tile_index([32., 98.]);
            setup(avatars.actors.get_mut(&1).unwrap());
            world.tiles[at].foreground = id;
            let (deaths, _) = run(&mut world, &items, &mut avatars, Duration::from_secs(10));
            assert!(deaths.is_empty(), "case {case}");
            assert!(!avatars.actors[&1].dead, "case {case}");
        }
    }

    #[test]
    fn enabled_pulling_machines_in_range_pull_toward_their_centre() {
        // 5.43 ContributePullingForceToSpeed 140b99c20.
        let (mut world, _, mut avatars) = scene();
        let mut items = database(6773);
        items.records[6772].extension_v10 = Some([5, 0]);
        for tile in &mut world.tiles {
            tile.foreground = 0;
        }
        let machine = 2 * 8 + 5;
        world.tiles[machine].foreground = 6772;
        let player = avatars.actors.get_mut(&1).unwrap();
        let place = |p: &mut crate::avatar::Player, center: [f32; 2]| {
            p.position = [center[0] - p.size[0] / 2., center[1] - p.size[1] / 2.];
        };
        place(player, [2. * 32. + 16., 2. * 32. + 16.]);
        player.velocity = [0.; 2];
        assert_eq!(player.pulling_force(&world, &items), [0.; 2], "switched off");
        world.tiles[machine].flags |= 0x40;
        assert_eq!(player.pulling_force(&world, &items), [60., 0.]);
        player.velocity[1] = 100.;
        assert_eq!(player.pulling_force(&world, &items), [180., 0.], "tripled while falling");
        // Straight below: a strong upward pull.
        place(player, [5. * 32. + 16., 5. * 32. + 16.]);
        player.velocity = [0.; 2];
        assert_eq!(player.pulling_force(&world, &items), [0., -420.]);
        // At the machine a falling avatar is held, with no side pull.
        place(player, [5. * 32. + 20., 2. * 32. + 26.]);
        player.velocity = [0., 50.];
        assert_eq!(player.pulling_force(&world, &items), [0., -50.]);
        // Out of range.
        items.records[6772].extension_v10 = Some([1, 0]);
        place(player, [1. * 32. + 16., 2. * 32. + 16.]);
        assert_eq!(player.pulling_force(&world, &items), [0.; 2]);
    }

    #[test]
    fn frozen_local_avatar_is_not_killed_twice() {
        // 5.43 OnTouchedDeadly 140b7f690 returns while frozen; being dead alone does not stop it.
        let (mut world, items, mut avatars) = scene();
        world.tiles[tile_index([32., 98.])].effect_timer = Duration::from_millis(11_500);
        let player = avatars.actors.get_mut(&1).unwrap();
        player.killed();
        player.set_freeze_state(2);
        let (deaths, _) = run(&mut world, &items, &mut avatars, Duration::from_secs(10));
        assert!(deaths.is_empty());
        let (mut world, items, mut avatars) = scene();
        world.tiles[tile_index([32., 98.])].effect_timer = Duration::from_millis(11_500);
        avatars.actors.get_mut(&1).unwrap().killed();
        let (deaths, _) = run(&mut world, &items, &mut avatars, Duration::from_secs(10));
        assert_eq!(deaths.len(), 1);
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
            timed_frame(&world.tiles[index], Duration::from_secs(10)).unwrap()
        };
        assert_eq!(frame(3000), [7, 3]);
        assert_eq!(frame(2812), [6, 3]);
        assert_eq!(frame(2000), [2, 3]);
        assert_eq!(frame(1500), [0, 3]);
        assert_eq!(frame(1000), [2, 3]);
        assert_eq!(frame(0), [7, 3]);
    }
}
