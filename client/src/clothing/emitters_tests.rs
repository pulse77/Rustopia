use super::*;
use crate::{clothing::effects::Motion, particle_v2::System};

const FEET: [f32; 2] = [100., 192.];
fn wearing(slot: usize, id: u16) -> Body {
    if slot == TENTH {
        return Body { artifact: id, ..wearing(BACK, 0) };
    }
    let mut worn = [0; 9];
    worn[slot] = id;
    let motion = Motion { on_ground: true, ..Motion::default() };
    Body { wearer: Wearer { worn, feet: FEET, size: [20., 30.], motion, net_id: 7, ..Wearer::default() }, ..Body::default() }
}
fn walking(mut body: Body, vx: f32) -> Body {
    body.wearer.motion.velocity = [vx, 0.];
    body.wearer.motion.left = vx < 0.;
    body
}
fn emitters() -> Emitters {
    Emitters { rand: Rand::seeded(5), ..Emitters::default() }
}
/// One update of someone who wears it for the second frame.
fn once(body: &Body) -> Vec<Ask> {
    let mut state = emitters();
    state.ask(body, FRAME);
    state.ask(body, FRAME)
}
fn kinds(asks: &[Ask]) -> Vec<u32> {
    asks.iter().map(|a| a.emit.kind).collect()
}
/// What the emitter of `ask` starts with.
fn vars(ask: &Ask) -> EmitterVars {
    let mut vars = EmitterVars::default();
    (ask.recipe.as_ref().unwrap().emitter)(&mut vars, &mut Rand::seeded(1));
    vars
}

#[test]
fn the_typewriter_sends_a_note_for_every_second_line() {
    let (mut state, body) = (emitters(), walking(wearing(HAT, 12298), 100.));
    let sent: Vec<_> = (0..96).map(|_| state.ask(&body, 1. / 48.).len()).collect();
    assert_eq!(sent.iter().sum::<usize>(), 3, "{sent:?}");
    assert!(sent[..21].contains(&1), "the first line has one");
}

#[test]
fn volcanic_trails_only_pause_when_the_wearer_stops() {
    let (mut state, still) = (emitters(), wearing(BACK, 10806));
    state.ask(&walking(still.clone(), 100.), FRAME);
    let asks = state.ask(&still, FRAME);
    let paused: Vec<_> = asks.iter().filter(|a| a.emit.paused).map(|a| a.emit.kind).collect();
    assert_eq!(paused, [0x2e1, 0x2df]);
    assert!(asks.iter().any(|a| a.emit.kind == 0x2de && !a.emit.paused));
}

#[test]
fn rows_are_well_formed() {
    assert!(ROWS.len() < 0xfff0, "slots must not reach the ones after the table");
    for row in ROWS {
        assert!(row.slot <= TENTH && !row.items.is_empty());
        assert!((1..=0x71a).contains(&row.kind), "{:#x}", row.kind);
        let [low, high] = row.interval.unwrap_or([0.; 2]);
        assert!(low <= high && low >= 0., "{:#x}", row.kind);
        assert_eq!(row.bits[1] & !row.bits[0], 0);
        assert_eq!(row.may[1] & !row.may[0], 0);
    }
}

#[test]
fn every_row_runs_under_its_condition_and_not_for_other_items() {
    /// The eight states take 0.168 s, which divides none of the intervals of the rows. With
    /// 0.02 s the ticks of 0.8 s all fell into the same state.
    const STEP: f32 = 0.021;
    for row in ROWS {
        for &id in row.items {
            let mut body = wearing(row.slot, id);
            for (slot, id) in [row.with, row.also].into_iter().flatten() {
                body.wearer.worn[slot] = id;
            }
            body.state[1] = row.bits[1];
            body.may = row.may[1];
            body.winged = true;
            if row.ascended {
                body.artifact = 5134;
            }
            let mut state = emitters();
            // Comes back to life and rests for six seconds.
            state.respawn();
            let mut found = (0..300).any(|_| state.ask(&body, STEP).iter().any(|a| a.emit.kind == row.kind));
            // Stands, walks, dances, punches, jumps up, falls and lands on another block.
            body.gliding = true;
            for step in 0..1200 {
                let m = &mut body.wearer.motion;
                (m.velocity, m.on_ground, m.dancing, m.punching) = match step % 8 {
                    0 => ([0., 0.], true, false, false),
                    1 => ([100., 0.], true, false, false),
                    2 => ([0., 0.], true, true, false),
                    3 => ([0., 0.], true, false, true),
                    4 | 5 => ([0., -100.], false, false, false),
                    _ => ([0., 100.], false, false, false),
                };
                if step % 8 == 4 {
                    state.jump();
                }
                if step % 8 == 3 {
                    body.punches = body.punches.map(|n| n + 1);
                }
                body.wearer.feet[0] = FEET[0] + (step / 8 % 2 * 32) as f32;
                // `STEP` does not divide the ticks, so that each of them meets every state.
                found |= state.ask(&body, STEP).iter().any(|a| a.emit.kind == row.kind);
            }
            assert!(found, "{id} {:#x}", row.kind);
        }
    }
    assert!(once(&walking(wearing(SHOES, 2), 100.)).is_empty());
}

#[test]
fn a_trail_follows_the_feet_and_the_side_the_wearer_looks() {
    let right = once(&walking(wearing(SHOES, 10990), 100.));
    assert_eq!(kinds(&right), [0x303]);
    let emit = right[0].emit;
    assert_eq!((emit.at, emit.offset, emit.angle, emit.net_id), (FEET, [-29., -4.], 1., 7));
    let mut left = walking(wearing(SHOES, 10990), -100.);
    left.wearer.feet = [300., 64.];
    let asks = once(&left);
    let emit = asks[0].emit;
    assert_eq!((emit.at, emit.offset, emit.angle, emit.facing_left), ([300., 64.], [29., -4.], -1., true));
    assert_eq!(right[0].slot, asks[0].slot);
}

#[test]
fn a_held_emitter_stops_with_its_condition_or_its_wearer() {
    let walk = walking(wearing(SHOES, 11164), 100.);
    let mut state = emitters();
    assert_eq!(kinds(&state.ask(&walk, FRAME)), [0x364]);
    let mut air = walk;
    air.wearer.motion.on_ground = false;
    assert!(state.ask(&air, FRAME).is_empty());
    assert!(state.ask(&walking(walk, 0.), FRAME).is_empty());
    assert!(state.ask(&Body { gone: true, ..walk }, FRAME).is_empty());
    assert!(state.ask(&walking(wearing(SHOES, 0), 100.), FRAME).is_empty());
    assert_eq!(state.ask(&walk, FRAME).len(), 1);
}

#[test]
fn an_air_jump_sends_its_burst_once_and_a_ground_jump_does_not() {
    let mut body = wearing(BACK, 12234);
    body.wearer.motion.on_ground = false;
    body.winged = true;
    let mut state = emitters();
    assert!(state.ask(&body, FRAME).is_empty());
    state.jump();
    let burst = state.ask(&body, FRAME);
    assert_eq!(kinds(&burst), [0x504, 0x504]);
    assert!(burst.iter().all(|a| a.slot.is_none()));
    assert_eq!(burst[0].emit.target, [120., 162.]);
    assert_eq!(burst[1].emit.target, [80., 162.]);
    let vars = vars(&burst[0]);
    assert_eq!((vars.particles_per_emission, vars.particles_to_emit), (6, 1));
    assert!(state.ask(&body, FRAME).is_empty(), "still in the air");
    body.winged = false;
    state.jump();
    assert!(state.ask(&body, FRAME).is_empty());
}

#[test]
fn rocket_shoes_burn_in_the_air_and_for_five_seconds_after_a_landing() {
    let (ground, mut air) = (wearing(SHOES, 11356), wearing(SHOES, 11356));
    air.wearer.motion.on_ground = false;
    let mut state = emitters();
    assert!(state.ask(&ground, FRAME).is_empty());
    assert_eq!(state.ask(&air, FRAME).len(), 8);
    // A frame never counts for more than a quarter of a second.
    for _ in 0..19 {
        assert_eq!(state.ask(&ground, 0.25).len(), 8);
    }
    state.ask(&ground, 0.25);
    assert!(state.ask(&ground, 0.25).is_empty());
}

#[test]
fn landing_and_stepping_are_seen_once() {
    let mut body = wearing(SHOES, 11670);
    body.wearer.motion.on_ground = false;
    let mut state = emitters();
    state.ask(&body, FRAME);
    body.wearer.motion.on_ground = true;
    assert_eq!(kinds(&state.ask(&body, FRAME)), [0x46a, 0x46a]);
    assert!(state.ask(&body, FRAME).is_empty());

    let mut body = wearing(SHOES, 12888);
    let mut state = emitters();
    assert_eq!(kinds(&state.ask(&body, FRAME)), [0x5d1]);
    body.wearer.motion.on_ground = false;
    assert!(state.ask(&body, FRAME).is_empty());
    body.wearer.motion.on_ground = true;
    assert!(state.ask(&body, FRAME).is_empty(), "the same block as before");
    body.wearer.feet[0] += 32.;
    let steps = state.ask(&body, FRAME);
    assert_eq!(kinds(&steps), [0x5d1]);
    assert_eq!(steps[0].emit.at, [144., 208.], "the middle of the block underfoot");
    assert!(state.ask(&body, FRAME).is_empty());
}

#[test]
fn callbacks_change_timing_frames_and_speed() {
    let sparks = once(&walking(wearing(SHOES, 11784), 100.));
    let v = vars(&sparks[0]);
    assert_eq!((v.randomize_interval, v.interval_min, v.interval_max, v.particles_per_emission), (true, 0.05, 0.2, 2));
    assert_eq!(sparks[0].emit.angle, -1.);
    let steady = vars(&once(&walking(wearing(SHOES, 11670), 100.))[0]);
    assert_eq!((steady.randomize_interval, steady.emission_interval), (false, 0.1));
    assert_eq!(vars(&once(&walking(wearing(SHOES, 11834), 100.))[0]).particles_frames, [13, 18]);
    assert_eq!(vars(&once(&walking(wearing(SHOES, 12238), -80.))[0]).scale_modifier, [-80., 0.]);
    let wings = once(&walking(wearing(BACK, 12892), 50.));
    assert_eq!(vars(&wings[0]).speed_ref, [1., 0.]);
    assert!(wings[1].recipe.is_none(), "a plain kind needs no recipe");
}

#[test]
fn endless_emitters_get_the_life_of_their_particles_on_every_update() {
    let mut bear = wearing(SHIRT, 10648);
    bear.wearer.worn[HAT] = 10650;
    let mut guardian = wearing(SHIRT, 11760);
    guardian.wearer.worn[HAND] = 11762;
    let lives = |body: &Body, kind: u32| {
        let (mut state, mut system) = (emitters(), System::seeded(3));
        for _ in 0..200 {
            for ask in state.ask(body, 0.02) {
                if let (true, Some(slot), Some(recipe)) = (ask.emit.kind == kind, ask.slot, &ask.recipe) {
                    system.hold_recipe((7, slot), recipe, ask.emit);
                }
            }
            system.advance(0.02);
        }
        let lives: Vec<f32> = system.particles().map(|p| p.settings.life_time).collect();
        assert!(!lives.is_empty(), "{kind:#x} after four seconds");
        lives
    };
    // The bear's particles live for the emitter's life times 1.2.
    for kind in [0x278, 0x279] {
        assert!(lives(&bear, kind).iter().all(|l| (l - 2.4).abs() < 1e-3));
        assert!(lives(&walking(bear, 100.), kind).iter().all(|l| (l - 0.6).abs() < 1e-3));
    }
    assert!(lives(&guardian, 0x499).iter().all(|l| (1.149..1.451).contains(l)));
    guardian.wearer.motion.punching = true;
    assert!(lives(&guardian, 0x499).iter().all(|l| (l - 0.6).abs() < 1e-3));
}

#[test]
fn sets_seats_and_state_bits_choose_the_row() {
    let mut shirt = walking(wearing(SHIRT, 11362), 100.);
    assert!(once(&shirt).is_empty());
    (shirt.wearer.worn[HAT], shirt.wearer.worn[PANTS]) = (11360, 11364);
    assert_eq!(kinds(&once(&shirt)), [0x3da]);

    let boots = wearing(SHOES, 7298);
    assert_eq!(once(&boots)[0].emit.angle, 90.);
    assert!(once(&Body { sitting: true, ..boots }).is_empty());

    let color = |bits| once(&Body { state: [0, bits], ..wearing(SHIRT, 7584) })[0].emit.tint;
    assert_eq!(color(0), [1., 0.9607843, 0.09411765]);
    assert_eq!(color(GOLD), [0.34509805, 1., 1.]);
    assert_eq!(color(TEAL), [0.2509804, 1., 0.49411765]);
    assert_eq!(color(GOLD | TEAL), [0.2509804, 1., 0.49411765]);

    let mut armour = wearing(SHIRT, 9178);
    assert_eq!(once(&armour)[0].emit.offset, [0., 0.]);
    for (slot, id) in WINTER_ARMOUR {
        armour.wearer.worn[slot] = id;
    }
    let shirt = once(&armour).into_iter().find(|a| a.emit.kind == 0x12f).unwrap();
    assert_eq!(shirt.emit.offset, [0., -13.]);
}

#[test]
fn odds_and_ticks_do_not_depend_on_the_frame_rate() {
    let count = |id, rate: f32| {
        let (body, mut state) = (wearing(SHOES, id), emitters());
        (0..(20. * rate) as usize).map(|_| state.ask(&body, 1. / rate).len()).sum::<usize>()
    };
    // One in three of 1200 frames.
    for rate in [30., 60., 144.] {
        let all = count(7762, rate);
        assert!((330..470).contains(&all), "{rate}: {all}");
    }
}

#[test]
fn the_rift_items_follow_their_settings() {
    let mut body = walking(wearing(BACK, RIFT_WINGS), 100.);
    assert!(once(&body).is_empty());
    body.wing_trail = Some(2);
    assert_eq!(kinds(&once(&body)), [0x41b]);
    (body.winged, body.wing_stamp) = (true, true);
    let mut state = emitters();
    state.jump();
    assert_eq!(kinds(&state.ask(&body, FRAME)), [0x41b, 0x41c, 0x41d]);

    let mut cape = wearing(BACK, RIFT_CAPE);
    cape.cape_aura = Some(0);
    assert!(once(&cape).is_empty());
    cape.cape_aura = Some(1);
    let star = once(&cape);
    assert_eq!((star[0].emit.kind, star[0].emit.offset), (0x250, [-16., -16.]));
    assert_eq!(kinds(&once(&walking(cape, 100.))), [0x250, 0x251]);
}

#[test]
fn artifacts_and_the_charged_state_have_a_glow() {
    let glow = |id| once(&Body { artifact: id, ..Body::default() });
    for (id, kind) in [(5078, 0x11), (5130, 0x1d), (5196, 0x1c), (7168, 0x76), (9212, 0x77), (5162, 0x14), (5146, 0x1e)] {
        assert_eq!(kinds(&glow(id)), [kind], "{id}");
    }
    assert_eq!(kinds(&glow(11134)), [0x34b]);
    let mut hidden = Body { artifact: 5078, state: [1 << 29, 0], ..Body::default() };
    assert_eq!(kinds(&once(&hidden)), [0x11, 0x26]);
    hidden.wearer.motion.hidden = true;
    assert!(once(&hidden).is_empty());
}

#[test]
fn the_ancient_shards_sparkle() {
    let mut body = Body { artifact: 9236, ms: 20_000, ..Body::default() };
    body.wearer.feet = FEET;
    let mut state = emitters();
    let all: Vec<_> = (0..6000).flat_map(|_| state.ask(&body, FRAME)).collect();
    // 1 in 16 frames for the big one and 1 in 6 for each small one, both behind at this time.
    let (big, small): (Vec<_>, Vec<_>) = all.iter().partition(|a| a.emit.angle == 0.);
    assert!((300..=450).contains(&big.len()) && (1800..=2200).contains(&small.len()), "{} {}", big.len(), small.len());
    assert!(all.iter().all(|a| a.emit.kind == 0x135 && a.slot.is_none()));
    assert!(big.iter().all(|a| (a.emit.at[1] - FEET[1] + 46.).abs() <= 4.));
    assert!(small.iter().all(|a| a.emit.angle == 180. && (a.emit.at[1] - FEET[1] + 16.33).abs() <= 1.01));
    body.in_bed = true;
    assert!((0..600).all(|_| state.ask(&body, FRAME).is_empty()));
}

#[test]
fn slots_follow_the_lift_and_the_seat() {
    let mut body = walking(wearing(SHOES, 8900), 100.);
    body.lift = -5.;
    let place = |body: &Body| {
        once(body).iter().filter(|a| a.emit.kind == 0x107).map(|a| (a.emit.at, a.emit.offset)).next().unwrap()
    };
    let feet = body.wearer.feet;
    assert_eq!(place(&body), (feet, [0., -5.]));
    body.seat = Some([48., 56.]);
    assert_eq!(place(&body), ([48., 56.], [0., 0.]));
}

#[test]
fn a_truck_smokes_at_the_ground_and_bangs_only_when_it_leaps() {
    let mut body = walking(wearing(SHOES, 13260), 100.);
    body.lift = -12.;
    let smoke = once(&body).into_iter().find(|a| a.emit.kind == 0x62b).unwrap();
    assert_eq!((smoke.emit.at, smoke.emit.offset), (body.wearer.feet, [6., -5.]));
    let booms: Vec<_> = ROWS.iter().filter(|r| r.items.contains(&13260) && r.kind == 0x62a).collect();
    assert_eq!(booms.len(), 2, "from the ground and in the air");
}

#[test]
fn dandys_hair_leaves_a_trail_next_to_a_level_6_artifact() {
    let trail = |artifact, vx| {
        let body = Body { artifact, ..walking(wearing(HAIR, 9334), vx) };
        once(&body).iter().filter(|a| a.emit.kind == 0x140).map(|a| a.emit.offset).collect::<Vec<_>>()
    };
    // The class asks for six behind, but the emitters of the slots start at the feet.
    assert_eq!(trail(5134, 100.), [[0., 0.]]);
    assert_eq!(trail(9212, -100.), [[0., 0.]]);
    assert!(trail(5134, 0.).is_empty() && trail(5132, 100.).is_empty());
}

#[test]
fn pets_and_hands_give_off_theirs_from_where_they_are() {
    let mut body = wearing(CHEST, DRAGON_AMULET);
    let mut state = emitters();
    assert!((0..60).all(|_| state.ask(&body, FRAME).is_empty()), "no pet");
    body.wearer.pet = Some([500., 400.]);
    let all: Vec<_> = (0..61).flat_map(|_| state.ask(&body, FRAME)).collect();
    assert!((3..=4).contains(&all.len()), "{}", all.len());
    assert!(all.iter().all(|a| (a.emit.at[0] - 500.).abs() <= 10. && (a.emit.at[1] - 400.).abs() <= 10.));
}

#[test]
fn own_particles_are_filled_in() {
    let mut state = emitters();
    let mut body = wearing(BACK, 13960);
    (body.wearer.motion.on_ground, body.winged) = (false, true);
    state.jump();
    let asks = state.ask(&body, FRAME);
    assert_eq!(kinds(&asks), [0x6cb, 0x6cc]);
    let particle = |ask: &Ask, index| {
        let mut p = ParticleSettings::default();
        let birth = Birth { index, ..Birth::default() };
        (ask.recipe.as_ref().unwrap().particle)(&mut p, &birth, &mut Rand::seeded(3));
        p
    };
    let stamp = particle(&asks[0], 0);
    assert_eq!((stamp.cell, stamp.is_background_particle), ([64.; 2], true));
    assert_eq!(stamp.anim_frames, [[4, 14]]);
    // The ring opens away from the middle on both sides.
    assert!(particle(&asks[1], 0).initial_velocity[0] <= -50.);
    assert!(particle(&asks[1], 15).initial_velocity[0] >= 49.);
}

#[test]
fn the_outbox_gets_kinds_and_recipes() {
    let mut out = Outbox::default();
    let mut state = emitters();
    state.update(&walking(wearing(SHOES, 11700), 100.), FRAME, &mut out);
    assert_eq!((out.held.len(), out.orders().len(), out.once.len()), (1, 1, 0));
    assert_eq!(out.held[0].1.kind, 0x46c);
}

#[test]
fn a_player_asks_for_the_emitters_of_what_it_wears() {
    let mut player = crate::avatar::tests::scene().2;
    player.clothing = [0; 9];
    player.clothing[SHOES] = 11708;
    let body = Body::of(&player, false);
    assert_eq!(kinds(&once(&body)), [0x483, 0x482]);
    player.invisible = true;
    assert!(once(&Body::of(&player, false)).is_empty());
    player.invisible = false;
    player.state[0] |= 1 << 16;
    assert!(once(&Body::of(&player, false)).is_empty());
}

#[test]
fn crowns_and_stages_wait_for_their_pose() {
    let mut crown = wearing(HAT, 13580);
    assert!(once(&crown).is_empty());
    crown.wearer.motion.punching = true;
    assert_eq!(kinds(&once(&crown)), [0x67c, 0x67d]);
    let mut stage = wearing(SHOES, 11532);
    stage.wearer.motion.dancing = true;
    let asks = once(&stage);
    assert_eq!(kinds(&asks), [0x426, 0x427]);
    assert!(asks.iter().all(|a| a.emit.offset == [-2., 8.]));
}

#[test]
fn the_glow_of_pure_being_makes_way_for_other_auras() {
    let mut body = wearing(PANTS, 10914);
    assert_eq!(kinds(&once(&body)), [0x2f8]);
    body.wearer.worn[BACK] = 5020;
    assert_eq!(kinds(&once(&body)), [0x10]);
}

#[test]
fn an_air_jump_sends_the_second_burst_of_one_pair_of_quartz_wings_only() {
    for (id, bursts) in [(11660, 1), (11662, 2)] {
        let body = Body { winged: true, ..wearing(BACK, id) };
        let mut state = emitters();
        state.jump();
        assert_eq!(state.ask(&body, FRAME).iter().filter(|a| a.emit.kind == 0x45b).count(), bursts, "{id}");
    }
}

/// The kinds asked for on each of `count` updates of a sixtieth of a second.
fn run(state: &mut Emitters, body: &Body, count: usize) -> Vec<u32> {
    (0..count).flat_map(|_| kinds(&state.ask(body, FRAME))).collect()
}

#[test]
fn a_respawn_replaces_the_phoenix_glow_for_a_second() {
    let (body, mut state) = (wearing(SHIRT, 11008), emitters());
    assert_eq!(run(&mut state, &body, 1), [0x309], "nobody came back to life yet");
    state.respawn();
    assert_eq!(run(&mut state, &body, 1), [0x311, 0x30a, 0x312]);
    assert_eq!(run(&mut state, &body, 1), [0x311, 0x30a]);
    run(&mut state, &body, 60);
    assert_eq!(run(&mut state, &body, 1), [0x309]);
    let mut state = emitters();
    state.respawn();
    let egg = state.ask(&wearing(HAT, 13068), FRAME);
    assert_eq!(kinds(&egg), [0x1a0, 0x1a2, 0x1a3, 0x1a1]);
    assert!(egg.iter().all(|a| a.slot.is_none() && a.emit.offset == [0., -26.]));
}

#[test]
fn setting_off_is_seen_once() {
    let (still, moving) = (wearing(SHOES, 12268), walking(wearing(SHOES, 12268), 50.));
    let mut state = emitters();
    assert!(run(&mut state, &still, 2).is_empty());
    assert_eq!(run(&mut state, &moving, 1), [0x511, 0x510, 0x512]);
    assert_eq!(run(&mut state, &moving, 1), [0x511, 0x512]);
    run(&mut state, &still, 1);
    assert!(run(&mut state, &moving, 1).contains(&0x510));
}

#[test]
fn the_cauldron_smokes_after_five_seconds_of_rest() {
    let (still, mut state) = (wearing(BACK, 11314), emitters());
    assert!(run(&mut state, &still, 290).is_empty());
    assert_eq!(run(&mut state, &still, 20).last(), Some(&0x3c0));
    // Nothing switches it off: it burns down.
    let walks = walking(still, 50.);
    assert_eq!(run(&mut state, &walks, 30).len(), 30);
    run(&mut state, &walks, 20);
    assert!(run(&mut state, &walks, 1).is_empty());
    assert!(run(&mut state, &still, 60).is_empty());
}

#[test]
fn full_speed_changes_the_exhaust() {
    let mut body = walking(wearing(SHOES, 12636), 50.);
    assert_eq!(kinds(&once(&body)), [0x581]);
    body.may = SPEEDING;
    let sparks = once(&body);
    assert_eq!(kinds(&sparks), [0x582, 0x582]);
    assert_eq!([sparks[0].emit.offset, sparks[1].emit.offset], [[-16., -8.], [16., -8.]]);
    body.wearer.worn[PANTS] = 3464;
    assert!(once(&body).is_empty());
}

#[test]
fn leaves_trail_behind_the_wyvern_wings() {
    let still = once(&wearing(BACK, WYVERN_WINGS)).remove(0);
    assert_eq!((still.emit.kind, still.emit.target), (0x394, still.emit.at));
    assert_eq!(vars(&still).emission_interval, 0.2);
    let moving = once(&walking(wearing(BACK, WYVERN_WINGS), 80.)).remove(0);
    let [x, y] = moving.emit.at;
    assert!((-32. ..=-8.).contains(&(x - FEET[0])) && (-28. ..=-4.).contains(&(y - FEET[1])));
    assert!((moving.emit.target[0] - (x - 1.)).abs() < 1e-3 && moving.emit.target[1] == y);
    assert_eq!(vars(&moving).emission_interval, 0.);
}

#[test]
fn planets_and_letters_know_the_direction() {
    let mut state = emitters();
    let body = walking(wearing(HAT, 10496), -50.);
    for ask in (0..600).flat_map(|_| state.ask(&body, FRAME)) {
        if ask.emit.kind == 0x262 {
            assert!((1. ..=9.).contains(&ask.emit.angle) && (-32. ..=0.).contains(&ask.emit.offset[1]));
        }
    }
    for (speed, variant) in [(50., 1), (-50., -1)] {
        let (mut state, body) = (emitters(), walking(wearing(HAT, 12298), speed));
        let all: Vec<Ask> = (0..100).flat_map(|_| state.ask(&body, FRAME)).collect();
        assert_eq!((kinds(&all), all[0].emit.variant), (vec![0x519; 2], variant));
    }
}

#[test]
fn a_jump_keeps_its_emitters_until_the_landing_or_for_a_time() {
    // The rays of the Lembuswana end with the landing.
    let (ground, mut state) = (wearing(SHOES, 13642), emitters());
    let mut air = ground;
    air.wearer.motion.on_ground = false;
    assert!(run(&mut state, &air, 2).is_empty(), "falling is not jumping");
    state.jump();
    assert_eq!(run(&mut state, &air, 2), [0x694, 0x694]);
    assert!(run(&mut state, &ground, 1).is_empty());

    // The Soulforge Wings draw their ring for a jump in the air only.
    let (mut wings, mut state) = (wearing(BACK, 13938), emitters());
    state.jump();
    assert_eq!(run(&mut state, &wings, 1), [0x6c4, 0x6c4, 0x6c5, 0x6c6]);
    run(&mut state, &wings, 70);
    assert!(run(&mut state, &wings, 1).is_empty());
    wings.winged = true;
    state.jump();
    assert!(run(&mut state, &wings, 1).contains(&0x6c7));
    wings.wearer.worn[FACE] = 4288;
    assert!(run(&mut state, &wings, 1).is_empty());
}

#[test]
fn synthwaves_wait_a_second_after_a_respawn() {
    let (ground, mut state) = (wearing(SHOES, 13940), emitters());
    let mut air = ground;
    air.wearer.motion.on_ground = false;
    state.respawn();
    run(&mut state, &air, 2);
    assert!(run(&mut state, &ground, 1).is_empty());
    run(&mut state, &air, 70);
    let waves = state.ask(&ground, FRAME);
    assert_eq!(kinds(&waves), [0x6c8]);
    let vars = vars(&waves[0]);
    assert!((3..5).contains(&vars.particles_per_emission));
    assert_eq!((vars.particles_to_emit, vars.check_particle_num_to_emit), (1, true));
}

#[test]
fn emitters_with_a_life_repeat_and_endless_ones_do_not_end() {
    let wings = vars(&once(&wearing(BACK, 14288))[0]);
    assert_eq!((wings.inf_particles, wings.inf_life_time, wings.life_time), (true, false, 3.));
    assert_eq!((wings.emission_interval, wings.randomize_interval), (1.3, false));
    let ghosts = vars(&once(&walking(wearing(HAT, 13964), -1.))[0]);
    assert_eq!((ghosts.inf_particles, ghosts.inf_life_time, ghosts.particles_per_emission), (true, true, 4));
    assert_eq!((ghosts.speed_up_particles, ghosts.speed_up_particles_value), (true, -4.));
}

#[test]
fn the_owl_trails_sparkles_and_glows_when_its_wearer_punches() {
    let mut body = wearing(FACE, LEGENDARY_OWL);
    assert!(once(&body).is_empty(), "no pet yet");
    body.wearer.pet = Some([50., 60.]);
    let still = once(&body);
    assert_eq!((kinds(&still), still[0].emit.at), (vec![0x367], [50., 60.]));
    assert_eq!(vars(&still[0]).emission_interval, 0.3);
    body.wearer.motion.punching = true;
    // The trail is that of the pet, which starts later than its owner.
    assert_eq!(kinds(&once(&walking(body.clone(), 90.))), [0x367, 0x368]);
    body.wearer.pet_speed = [90., 0.];
    let asks = once(&body);
    assert_eq!(kinds(&asks), [0x367, 0x368, 0x369, 0x36a]);
    assert_eq!((vars(&asks[0]).emission_interval, vars(&asks[0]).particles_frames), (0.12, [1, 0]));
    assert_eq!(asks.iter().map(|a| UNDER.contains(&a.emit.kind)).collect::<Vec<_>>(), [false, true, false, false]);
}

#[test]
fn ordered_particles_lie_behind_the_wearer() {
    for (slot, id) in [(SHOES, 12344), (HAND, 13936), (TENTH, 13680)] {
        let asks = once(&walking(wearing(slot, id), 90.));
        assert!(!asks.is_empty() && asks.iter().all(|a| UNDER.contains(&a.emit.kind)), "{id}");
    }
}

#[test]
fn dynamite_sparks_take_turns_in_side_and_colour() {
    let mut state = emitters();
    let body = walking(wearing(TENTH, DYNAMITE_SPARKS), 100.);
    let sent: Vec<_> = (0..90).flat_map(|_| state.ask(&body, FRAME)).collect();
    assert!((5..=6).contains(&sent.len()), "{}", sent.len());
    let what: Vec<_> = sent.iter().take(5).map(|a| (a.emit.angle, a.emit.variant)).collect();
    assert_eq!(what, [(-1., 12), (1., 13), (-1., 14), (1., 15), (-1., 12)]);
    assert_eq!((kinds(&sent)[0], sent[0].emit.offset, sent[0].emit.target), (0x604, [0., -24.], FEET));
    assert!((0..60).all(|_| state.ask(&wearing(TENTH, DYNAMITE_SPARKS), FRAME).is_empty()), "standing still");
}

#[test]
fn both_sickles_burn_until_they_are_thrown() {
    let still = once(&wearing(HAND, PHOENIX_SICKLES));
    assert_eq!(kinds(&still), [0x67f; 2]);
    let from_feet = |a: &Ask| [a.emit.at[0] - FEET[0], a.emit.at[1] - FEET[1]];
    assert_eq!((from_feet(&still[0]), from_feet(&still[1])), ([28., -28.], [-27., -28.]));
    assert_eq!(vars(&still[0]).emission_interval, 0.2);
    let mut punching = wearing(HAND, PHOENIX_SICKLES);
    punching.wearer.motion.punching = true;
    assert!(once(&punching).is_empty());
    let mut state = emitters();
    let mut leaping = wearing(HAND, PHOENIX_SICKLES);
    (leaping.wearer.motion.on_ground, leaping.wearer.motion.velocity) = (false, [0., -200.]);
    state.jump();
    assert_eq!(vars(&state.ask(&leaping, FRAME)[0]).emission_interval, 0.05);
}

#[test]
fn the_ghastly_robe_and_zephyr_helm_smoke_by_the_holiday() {
    let robe = wearing(SHIRT, 5088);
    let only = |body: &Body, slot: u32| {
        once(body).into_iter().filter(|a| a.slot == Some(slot * 16)).map(|a| (a.emit.kind, a.emit.angle)).collect::<Vec<_>>()
    };
    assert_eq!(only(&robe, 5088), [(0x19, 0.)]);
    assert_eq!(only(&walking(robe, 50.), 5088), [(0x1a, 90.)]);
    assert_eq!(only(&Body { holiday: 8, ..walking(robe, -50.) }, 5088), [(0x20, 270.)]);
    let mut ghost = robe;
    ghost.wearer.motion.ghost = true;
    assert!(only(&ghost, 5088).is_empty());

    let helm = wearing(HAT, 5322);
    assert!(only(&helm, 5322).is_empty());
    assert_eq!(only(&walking(helm, 50.), 5322), [(0x29, 0.)]);
    assert_eq!(only(&Body { holiday: 9, ..walking(helm, 50.) }, 5322), [(0x2a, 0.)]);
    assert!(only(&Body { fighter: true, ..walking(helm, 50.) }, 5322).is_empty());
}

#[test]
fn vehicles_world_locks_and_open_capes_leave_trails() {
    for (shoes, kind) in [(8898, 0x106), (8900, 0x107), (8902, 0x105), (8904, 0x108), (5422, 0x2d), (7432, 0x95)] {
        assert!(once(&wearing(SHOES, shoes)).is_empty());
        let sent = once(&walking(wearing(SHOES, shoes), -60.));
        assert_eq!((sent[0].emit.kind, sent[0].emit.angle), (kind, 180.), "{shoes}");
    }
    let mut cape = wearing(BACK, 8578);
    (cape.gliding, cape.wearer.motion.on_ground) = (true, false);
    assert_eq!(once(&cape)[0].emit.kind, 0x101);
    cape.gliding = false;
    assert!(once(&cape).is_empty());
    let mut scythe = wearing(HAND, 11464);
    assert_eq!(once(&scythe)[0].emit.kind, 0x409);
    scythe.wearer.motion.on_ground = false;
    assert!(once(&scythe).is_empty());
}

#[test]
fn what_was_sent_once_rides_with_its_wearer() {
    let mut body = wearing(BACK, 11660);
    let (mut state, mut system, mut out) = (emitters(), System::seeded(3), crate::particle_v2::Outbox::default());
    body.wearer.motion.on_ground = false;
    state.update(&body, FRAME, &mut out);
    state.jump();
    state.update(&body, FRAME, &mut out);
    system.collect(7, &mut out);
    system.advance(FRAME);
    let x = |system: &System| system.particles().filter(|p| p.kind == 0x45b).map(|p| p.at[0]).sum::<f32>();
    let (before, count) = (x(&system), system.particles().filter(|p| p.kind == 0x45b).count());
    assert!(count > 0);
    body.wearer.feet[0] += 50.;
    state.update(&body, FRAME, &mut out);
    system.collect(7, &mut out);
    system.advance(FRAME);
    let moved = (x(&system) - before) / count as f32;
    assert!((moved - 50.).abs() < 6., "{moved}");
}

#[test]
fn particles_rise_with_a_lifted_wearer_where_their_class_says_so() {
    let at = |id, slot| {
        let body = Body { lift: -8., ..walking(wearing(slot, id), 100.) };
        once(&body).iter().map(|a| (a.emit.kind, a.emit.offset[1])).collect::<Vec<_>>()
    };
    assert!(at(11750, CHEST).iter().any(|&(kind, y)| kind == 0x4b2 && (-12. ..=-4.).contains(&y)));
    let flat = once(&walking(wearing(SHOES, 11356), 300.));
    let raised = once(&Body { lift: -8., ..walking(wearing(SHOES, 11356), 300.) });
    for (flat, raised) in flat.iter().zip(&raised) {
        let by = if flat.emit.kind == 0x303 { 0. } else { -8. };
        assert_eq!(raised.emit.offset[1] - flat.emit.offset[1], by, "{:#x}", flat.emit.kind);
    }
}

#[test]
fn immortal_beams_follow_the_flight_on_either_side() {
    let mut body = wearing(BACK, 11588);
    body.wearer.motion.on_ground = false;
    body.wearer.motion.velocity = [0., -200.];
    let mut state = emitters();
    let mut sides = [false; 2];
    for _ in 0..40 {
        let asks = state.ask(&body, FRAME);
        let beam = asks.iter().find(|a| a.emit.kind == 0x456).unwrap();
        assert!((beam.emit.angle - 90.).abs() < 0.01);
        sides[usize::from(beam.emit.offset[0] > 0.)] = true;
    }
    assert_eq!(sides, [true; 2]);
    body.wearer.motion.velocity = [100., 100.];
    let asks = state.ask(&body, FRAME);
    assert!((asks.iter().find(|a| a.emit.kind == 0x456).unwrap().emit.angle - 45.).abs() < 0.01);
}

#[test]
fn star_rays_last_and_come_back_while_punching() {
    let mut state = emitters();
    let mut body = wearing(BACK, 11352);
    let mut slots = Vec::new();
    for frame in 0..180 {
        body.wearer.motion.punching = (10..80).contains(&frame);
        body.punches[0] = i32::from(frame >= 10);
        slots.push(state.ask(&body, FRAME).iter().find(|a| a.emit.kind == 0x3d6).map(|a| a.slot.unwrap() & 1));
    }
    assert!(slots[..10].iter().all(Option::is_none));
    let (first, second) = (slots[12].unwrap(), slots[70].unwrap());
    assert_ne!(first, second);
    assert!(slots[85].is_some() && slots[120].is_none());
}

#[test]
fn pegasus_wings_keep_their_feathers_under_water() {
    let mut body = wearing(BACK, 9760);
    body.wearer.motion.on_ground = false;
    assert!(kinds(&once(&body)).contains(&0x18b));
    body.wearer.motion.wet = true;
    assert!(!kinds(&once(&body)).contains(&0x18b));
}

#[test]
fn most_particles_burn_on_in_a_death_and_shrink_with_the_body() {
    let dead = |slot, id| Body { stops: DEAD, growth: -0.5, ..wearing(slot, id) };
    for id in [10576, 11322] {
        let asks = once(&dead(CHEST, id));
        assert!(!asks.is_empty() && asks.iter().all(|a| a.emit.scale == 0.5), "{id}");
    }
    assert!(once(&dead(CHEST, 11750)).is_empty());
    assert!(once(&Body { stops: GHOST, ..wearing(CHEST, 10576) }).is_empty());
}

#[test]
fn a_clock_outlives_its_wearer() {
    let (_, _, mut player) = crate::avatar::tests::scene();
    player.clothing[5] = 10714;
    let fig = crate::clothing::effects::Figure { center: 50., bottom: 60., tint: [9; 4], shadow: false, ms: 0 };
    let alone = |player: &Player| crate::clothing::timed::clock_alone(player, fig);
    assert!(alone(&player).is_empty());
    player.dead = true;
    let clock = alone(&player);
    assert!(clock.len() >= 3 && clock[0].scale == [1.; 2] && clock[0].tint == [255; 4]);
    player.state[0] |= 1 << 16;
    assert!(alone(&player).is_empty());
}

#[test]
fn the_smoke_of_the_hype_train_burns_out_its_second_after_a_stop() {
    let (still, mut state) = (wearing(SHOES, 13406), emitters());
    let smokes = |state: &mut Emitters, body: &Body| kinds(&state.ask(body, 0.1)).contains(&0x654);
    assert!(!smokes(&mut state, &still));
    assert!(smokes(&mut state, &walking(still, 100.)));
    let after = (0..20).filter(|_| smokes(&mut state, &still)).count();
    assert!((8..=10).contains(&after), "{after}");
}

#[test]
fn a_sleep_ends_the_particles_of_classes_that_ask_for_it() {
    for (id, sleeps) in [(10166, true), (11462, true), (13422, false)] {
        assert_eq!(stops(id) & SLEEP != 0, sleeps, "{id}");
    }
    let body = Body { stops: SLEEP, ..wearing(HAT, PUMPKIN) };
    assert!(once(&body).is_empty() && !once(&wearing(HAT, PUMPKIN)).is_empty());
}
