use super::*;
use crate::{clothing_effects::Motion, particle_v2::System};

const FEET: [f32; 2] = [100., 192.];
fn wearing(slot: usize, id: u16) -> Body {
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
fn rows_are_well_formed() {
    assert!(ROWS.len() < 0xfff0, "slots must not reach the ones after the table");
    for row in ROWS {
        assert!(row.slot < 9 && !row.items.is_empty());
        assert!((1..=0x71a).contains(&row.kind), "{:#x}", row.kind);
        let [low, high] = row.interval.unwrap_or([0.; 2]);
        assert!(low <= high && low >= 0., "{:#x}", row.kind);
        assert_eq!(row.bits[1] & !row.bits[0], 0);
    }
}

#[test]
fn every_row_runs_under_its_condition_and_not_for_other_items() {
    for row in ROWS {
        for &id in row.items {
            let mut body = wearing(row.slot, id);
            for (slot, id) in [row.with, row.also].into_iter().flatten() {
                body.wearer.worn[slot] = id;
            }
            body.state[1] = row.bits[1];
            body.winged = true;
            let mut state = emitters();
            let mut found = false;
            // Stands, walks, dances, punches, jumps up, falls and lands on another block.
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
                body.wearer.feet[0] = FEET[0] + (step / 8 % 2 * 32) as f32;
                // Not a multiple of the ticks, so that each of them meets every state.
                found |= state.ask(&body, 0.02).iter().any(|a| a.emit.kind == row.kind);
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
    // Jump shoes fire on both.
    let mut state = emitters();
    state.jump();
    assert_eq!(state.ask(&wearing(SHOES, 11356), FRAME).len(), 8);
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
    assert!(state.ask(&body, FRAME).is_empty(), "nothing on arrival");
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
    assert!(glow(9236).is_empty(), "the shards have none");
    assert!(glow(11134).is_empty());
    let mut hidden = Body { artifact: 5078, state: [1 << 29, 0], ..Body::default() };
    assert_eq!(kinds(&once(&hidden)), [0x11, 0x26]);
    hidden.wearer.motion.hidden = true;
    assert!(once(&hidden).is_empty());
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
