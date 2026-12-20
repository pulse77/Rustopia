//! Regression tests for the 5.63 movement items of docs/research/5.43-audit/avatar-movement.md
//! (double-tap dash, Gravity Well pull, freeze state 2, negative-gravity jumps, glide and
//! air-jump flags, GameTimer stepping, ProcessFloor scan order, ghost descent, auto-run,
//! the 16-second key release and the jump counter).
use super::tests::scene;
use super::*;

const FRAME: f32 = 0.017;

fn tick(p: &mut Player, world: &World, items: &ItemDatabase, input: Input) {
    p.step(input, world, items, FRAME, Duration::ZERO).unwrap();
}

fn right(down: bool) -> Input {
    Input { right: down, ..Default::default() }
}

/// Tap right, release, press again: returns the x velocities from the second press on.
fn double_tap(flags: u8) -> Vec<f32> {
    let (world, items, mut p) = scene();
    p.position[0] = 0.;
    p.apply_jump_flags(flags);
    tick(&mut p, &world, &items, right(true));
    tick(&mut p, &world, &items, right(false));
    (0..20)
        .map(|_| {
            tick(&mut p, &world, &items, right(true));
            p.velocity[0]
        })
        .collect()
}

#[test]
fn double_tap_dash_runs_at_700_for_250_ms_then_stops() {
    let speeds = double_tap(2);
    // 140515902: clock - tick < 250 ms, 17 ms frames → 15 dash frames.
    let dashing = speeds.iter().take_while(|v| **v == DASH_SPEED).count();
    assert_eq!(dashing, 15, "{speeds:?}");
    assert_eq!(speeds[15], 0.);
    // Holding on accelerates normally again, without a second dash.
    assert!(speeds[16..].iter().all(|v| *v > 0. && *v <= 250.), "{speeds:?}");
    // Without packet 45 bit 1 there is no dash.
    assert!(double_tap(0).iter().all(|v| *v <= 250.));
    assert!(double_tap(1 | 4).iter().all(|v| *v <= 250.));
}

#[test]
fn a_slow_second_tap_or_a_long_first_press_does_not_dash() {
    let (world, items, mut p) = scene();
    p.position[0] = 0.;
    p.apply_jump_flags(2);
    // First press longer than 0.5 s is not a tap.
    for _ in 0..40 {
        tick(&mut p, &world, &items, right(true));
    }
    tick(&mut p, &world, &items, right(false));
    tick(&mut p, &world, &items, right(true));
    assert!(p.velocity[0] < DASH_SPEED);
    // A gap of 0.5 s or more between the taps resets.
    let (world, items, mut p) = scene();
    p.position[0] = 0.;
    p.apply_jump_flags(2);
    tick(&mut p, &world, &items, right(true));
    for _ in 0..31 {
        tick(&mut p, &world, &items, right(false));
    }
    tick(&mut p, &world, &items, right(true));
    assert!(p.velocity[0] < DASH_SPEED);
}

#[test]
fn packet_20_clears_the_dash_flag() {
    let (_, _, mut p) = scene();
    p.apply_jump_flags(2);
    assert!(p.double_tap_dash);
    p.apply_character_state([0, 0], [125., 1200., 200., 310., 1000.]);
    assert!(!p.double_tap_dash && p.dash.tick.is_none());
}

/// The scene with enough records for a Gravity Well at tile (3, 1).
fn well_scene(range: Option<u32>, flags: u16) -> (World, ItemDatabase, Player) {
    let (mut world, mut items, p) = scene();
    while items.records.len() <= GRAVITY_WELL as usize {
        let mut item = items.records[0].clone();
        item.id = items.records.len() as u32;
        items.records.push(item);
    }
    items.records[GRAVITY_WELL as usize].extension_v10 = range.map(|r| [r, 0]);
    let tile = &mut world.tiles[8 + 3];
    (tile.foreground, tile.flags) = (GRAVITY_WELL, flags);
    (world, items, p)
}

#[test]
fn gravity_well_pull_strength_and_multipliers() {
    let (world, items, _) = well_scene(Some(3), 0x40);
    let well = [3. * 32. + 16., 32. + 16.];
    let pull = |dx: f32, dy: f32, vy: f32| gravity_well_pull(&world, &items, [well[0] - dx, well[1] - dy], vy);
    // Strength 60 towards the well; ×3 sideways while falling (0x14152ab24).
    assert_eq!(pull(40., 0., -10.), ([60., 0.], false));
    assert_eq!(pull(40., 0., 10.), ([180., 0.], false));
    // Straight below: upward ×7 (0x14152ab40).
    assert_eq!(pull(0., -40., 0.), ([0., -420.], false));
    // More than 16 px across: no upward pull.
    let (force, _) = pull(20., -40., 0.);
    assert_eq!(force[1], 0.);
    assert!((force[0] - 60. * 20. / 20f32.hypot(40.)).abs() < 1e-3);
    // Within 16 px it reports the snap.
    assert!(pull(5., 5., 0.).1);
    // m_TileRange is 3 tiles: 100 px away is outside.
    assert_eq!(pull(100., 0., 0.), ([0., 0.], false));
    // Inactive (tile flag 0x40 clear) or without a range (one tile).
    let (world, items, _) = well_scene(Some(3), 0);
    assert_eq!(gravity_well_pull(&world, &items, [well[0] - 40., well[1]], 0.).0, [0., 0.]);
    let (world, items, _) = well_scene(None, 0x40);
    assert_eq!(gravity_well_pull(&world, &items, [well[0] - 40., well[1]], 0.).0, [0., 0.]);
    assert_eq!(gravity_well_pull(&world, &items, [well[0] - 20., well[1]], 0.).0, [60., 0.]);
}

#[test]
fn a_gravity_well_lifts_the_avatar_without_changing_its_velocity() {
    let (world, items, mut p) = well_scene(Some(4), 0x40);
    // Centre straight below the well (x 112).
    p.position[0] = 102.;
    let start = p.position[1];
    for _ in 0..5 {
        tick(&mut p, &world, &items, Input::default());
    }
    assert!(p.position[1] < start - 20., "{:?}", p.position);
    assert!(p.velocity[1] >= 0.);
}

#[test]
fn freeze_state_2_keeps_gravity_and_collision_but_not_input() {
    let (world, items, mut p) = scene();
    p.position[1] = 40.;
    p.grounded = false;
    p.set_freeze_state(2);
    let input = Input { right: true, jump: true, jump_pressed: true, ..Default::default() };
    for _ in 0..120 {
        tick(&mut p, &world, &items, input);
    }
    assert_eq!(p.position, [32., 98.]);
    assert!(p.grounded && p.velocity[0] == 0.);
    // State 1 stops everything.
    let (world, items, mut p) = scene();
    p.position[1] = 40.;
    p.set_freeze_state(1);
    for _ in 0..30 {
        tick(&mut p, &world, &items, input);
    }
    assert_eq!(p.position, [32., 40.]);
    // A dead avatar keeps falling.
    let (world, items, mut p) = scene();
    p.position[1] = 40.;
    p.dead = true;
    p.freeze_state = 2;
    for _ in 0..120 {
        tick(&mut p, &world, &items, input);
    }
    assert_eq!(p.position, [32., 98.]);
}

#[test]
fn negative_gravity_jumps_report_but_do_not_lift() {
    let press = Input { jump: true, jump_pressed: true, ..Default::default() };
    let (world, items, mut p) = scene();
    p.apply_character_state([0, 0], [125., 1200., 200., 310., -500.]);
    tick(&mut p, &world, &items, press);
    assert!(p.velocity[1] > -50., "{:?}", p.velocity);
    assert_ne!(p.pending_flags & 0x80, 0);
    assert_eq!(p.air_jump_run, 0);
    // Positive gravity lifts and counts.
    let (world, items, mut p) = scene();
    p.apply_character_state([0, 0], [125., 1200., 200., 310., 1000.]);
    tick(&mut p, &world, &items, press);
    assert_eq!(p.velocity[1], -450.);
    assert_eq!(p.air_jump_run, 1);
}

#[test]
fn glide_and_air_jump_flags_name_the_gear() {
    let worn = |slot: usize, id: u16| {
        let mut w = [0; 9];
        w[slot] = id;
        w
    };
    assert_eq!(swimming::glide_flags(&[0; 9], false), 0);
    assert_eq!(swimming::glide_flags(&worn(5, 1020), false), 0x40000);
    assert_eq!(swimming::glide_flags(&worn(3, 3074), false), 0x40000);
    assert_eq!(swimming::glide_flags(&worn(6, 1762), false), 0x80000);
    assert_eq!(swimming::glide_flags(&worn(4, 7840), false), 0x80000);
    // State bit 16 blocks everything but the Leaf Propeller.
    assert_eq!(swimming::glide_flags(&worn(6, 1762), true), 0);
    assert_eq!(swimming::glide_flags(&worn(0, swimming::LEAF_PROPELLER), true), 0x80000);
    assert_eq!(swimming::air_jump_flags(&[0; 9], 0), 0);
    assert_eq!(swimming::air_jump_flags(&worn(6, 7582), 0), 0x80000);
    assert_eq!(swimming::air_jump_flags(&worn(6, 8580), 0), 0x80000);
    assert_eq!(swimming::air_jump_flags(&worn(6, 7680), 0), 0x4000000);
    assert_eq!(swimming::air_jump_flags(&worn(5, 7696), 0), 0x4000000);
    assert_eq!(swimming::air_jump_flags(&worn(8, 11048), 0), 0x4000000);
    assert_eq!(swimming::air_jump_flags(&[0; 9], 2), 0x4000000);
}

#[test]
fn a_falling_glide_sends_its_flag() {
    let (world, items, mut p) = scene();
    p.clothing[5] = 1020;
    p.position[1] = 20.;
    p.velocity[1] = 50.;
    p.grounded = false;
    tick(&mut p, &world, &items, Input { jump: true, ..Default::default() });
    assert_ne!(p.pending_flags & 0x40000, 0);
    // Not while rising.
    let (world, items, mut p) = scene();
    p.clothing[5] = 1020;
    p.position[1] = 20.;
    p.velocity[1] = -200.;
    p.grounded = false;
    tick(&mut p, &world, &items, Input { jump: true, ..Default::default() });
    assert_eq!(p.pending_flags & 0x40000, 0);
}

#[test]
fn an_airborne_double_jump_shows_the_wings() {
    let (world, items, mut p) = scene();
    p.apply_character_state([2, 0], [125., 1200., 200., 310., 1000.]);
    p.clothing[6] = 7680;
    tick(&mut p, &world, &items, Input { jump: true, jump_pressed: true, ..Default::default() });
    assert_eq!(p.pending_flags & 0x4000000, 0, "a ground jump does not");
    tick(&mut p, &world, &items, Input { jump: true, ..Default::default() });
    tick(&mut p, &world, &items, Input { jump: true, jump_pressed: true, ..Default::default() });
    assert_ne!(p.pending_flags & 0x4000000, 0);
}

#[test]
fn game_timer_whole_milliseconds_averaged_and_capped() {
    let mut timer = GameTimer::default();
    for _ in 0..7 {
        assert_eq!(timer.update(0.016), 0.016);
    }
    // 20 ms against an average of 16.5: 16, and 4 ms carried.
    assert_eq!(timer.update(0.020), 0.016);
    // The carry makes the next frame 20 ms: [16 × 6, 20, 20] averages 17.
    assert_eq!(timer.update(0.016), 0.017);
    // f32 frame times keep their whole milliseconds.
    let mut timer = GameTimer::default();
    assert_eq!(timer.update(0.019), 0.019);
    // At most 100 ms.
    let mut timer = GameTimer::default();
    assert_eq!(timer.update(0.5), 0.1);
    assert_eq!(timer.update(0.016), 0.058);
}

#[test]
fn physics_runs_one_pass_per_frame_by_default() {
    assert_eq!(controls::PhysicsTuning::default().step_seconds, 0.);
    let fall = |split: f32| {
        let (world, items, mut p) = scene();
        p.controls.tuning.step_seconds = split;
        p.position[1] = 20.;
        p.grounded = false;
        p.step(Input::default(), &world, &items, 0.05, Duration::ZERO).unwrap();
        (p.position, p.velocity)
    };
    assert_eq!(fall(0.), fall(0.05));
    assert_ne!(fall(0.), fall(0.01));
}

#[test]
fn floor_probe_scans_columns_first_and_drops_off_misaligned_jump_through_tiles() {
    let (mut world, mut items, _) = scene();
    items.records[1].collision_type = 2;
    let mut solid = items.records[1].clone();
    (solid.id, solid.collision_type) = (2, 1);
    items.records.push(solid);
    world.tiles[3 * 8 + 2].foreground = 2;
    // Columns 1 and 2: column 1's jump-through tile (row 4) comes before column 2's
    // solid tile (row 3).
    assert_eq!(floor_tile(&world, &items, [50., 97.5], [20., 30.], None).unwrap(), Some((4 * 8 + 1, true)));
    // A jump-through top one pixel lower than the feet does not hold the avatar.
    let (mut world, mut items, mut p) = scene();
    items.records[1].collision_type = 2;
    world.tiles[3 * 8 + 2].foreground = 0;
    p.position[1] = 97.5;
    p.grounded = true;
    tick(&mut p, &world, &items, Input::default());
    assert!(!p.grounded);
    // Aligned, it does.
    let (_, _, mut p) = scene();
    p.position[1] = 98.;
    tick(&mut p, &world, &items, Input::default());
    assert!(p.grounded && p.position[1] == 98.);
}

#[test]
fn a_ghost_holding_down_sinks_through_the_floor() {
    let ghost = |down: bool| {
        let (world, items, mut p) = scene();
        p.apply_character_state([1, 0], [125., 1200., 200., 310., 1000.]);
        p.down_key = down;
        for _ in 0..60 {
            tick(&mut p, &world, &items, Input::default());
        }
        p.position[1]
    };
    assert_eq!(ghost(false), 98.);
    assert!(ghost(true) > 130.);
}

#[test]
fn auto_run_clothing_keeps_the_avatar_moving() {
    for (slot, id) in [(4, AUTORUN_FACE), (3, AUTORUN_FEET)] {
        let (world, items, mut p) = scene();
        p.clothing[slot] = id;
        tick(&mut p, &world, &items, Input::default());
        assert!(p.velocity[0] > 0.);
        let (world, items, mut p) = scene();
        p.clothing[slot] = id;
        p.position[0] = 200.;
        p.facing_left = true;
        tick(&mut p, &world, &items, Input::default());
        assert!(p.velocity[0] < 0.);
    }
    let (world, items, mut p) = scene();
    tick(&mut p, &world, &items, Input::default());
    assert_eq!(p.velocity[0], 0.);
}

#[test]
fn a_direction_key_held_16_seconds_is_released_until_pressed_again() {
    let (world, items, mut p) = scene();
    let hold = |p: &mut Player, down: bool, n: usize| {
        for _ in 0..n {
            p.step(right(down), &world, &items, 0.1, Duration::ZERO).unwrap();
        }
    };
    hold(&mut p, true, 160);
    assert!(!p.key_released[1]);
    hold(&mut p, true, 1);
    assert!(p.key_released[1]);
    hold(&mut p, true, 5);
    assert!(p.key_released[1] && p.velocity[0] == 0.);
    hold(&mut p, false, 1);
    hold(&mut p, true, 1);
    assert!(!p.key_released[1]);
    // Auto-run clothing is exempt.
    let (world, items, mut p) = scene();
    p.clothing[4] = AUTORUN_FACE;
    for _ in 0..170 {
        p.step(right(true), &world, &items, 0.1, Duration::ZERO).unwrap();
    }
    assert!(!p.key_released[1]);
}

#[test]
fn jump_counter_counts_jumps_and_landing_keeps_the_most() {
    let (world, items, mut p) = scene();
    let press = Input { jump: true, jump_pressed: true, ..Default::default() };
    tick(&mut p, &world, &items, press);
    assert_eq!((p.air_jump_run, p.air_jump_record), (1, 0));
    for _ in 0..120 {
        tick(&mut p, &world, &items, Input::default());
    }
    assert!(p.grounded);
    assert_eq!((p.air_jump_run, p.air_jump_record), (0, 1));
    // An air jump counts on top of the ground jump.
    let (world, items, mut p) = scene();
    p.apply_character_state([2, 0], [125., 1200., 200., 310., 1000.]);
    tick(&mut p, &world, &items, press);
    tick(&mut p, &world, &items, Input { jump: true, ..Default::default() });
    tick(&mut p, &world, &items, press);
    assert_eq!(p.air_jump_run, 2);
}
