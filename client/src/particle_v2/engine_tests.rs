use super::*;
use crate::particle_v2::settings::{Curve, Secondary, CENTER};

const AT: [f32; 2] = [100., 200.];

fn run(system: &mut System, frames: usize, dt: f32) {
    for _ in 0..frames {
        system.advance(dt);
    }
}
fn one(kind: u32) -> System {
    let mut system = System::seeded(7);
    assert!(system.add(Emit::new(kind, AT)), "{kind:#x}");
    system.advance(0.01);
    system
}
/// A recipe of kind 0 with one endless emitter every `every` seconds.
fn plain(every: f32, particle: impl Fn(&mut ParticleSettings, &Birth, &mut Rand) + Send + Sync + 'static) -> Recipe {
    Recipe {
        emitter: Box::new(move |v, _| {
            (v.inf_particles, v.inf_life_time, v.emission_interval) = (true, true, every);
        }),
        particle: Box::new(particle),
        ..Recipe::new(0)
    }
}
fn cell(size: u32) -> TextureData {
    TextureData {
        key: Default::default(),
        width: size,
        height: size,
        original_width: size,
        original_height: size,
        rgba: vec![255; (size * size * 4) as usize],
    }
}

#[test]
fn every_line_of_the_table_is_read_and_all_its_names_are_known() {
    let missing: Vec<u32> = (1..=table::LAST).filter(|&k| table::kind(k).is_none()).collect();
    assert_eq!(missing, [0u32; 0]);
    assert!(table::kind(0).is_none() && table::kind(table::LAST + 1).is_none() && table::kind(u32::MAX).is_none());
    // Unknown names would trip the debug assertions here.
    let [own, emitters] = table::names();
    let mut e = Emitter {
        id: 1,
        slot: 0,
        kind: 1,
        recipe: None,
        vars: EmitterVars::default(),
        first: EmitterVars::default(),
        count: 0,
        alive: 0,
        sound: false,
        behind: false,
        owner: None,
        keyed: false,
        waits: false,
        held: false,
        parent: None,
        home: None,
        shift: [0.; 2],
    };
    for name in emitters {
        e.set(name, 1.);
    }
    for name in own {
        settle(&mut ParticleSettings::default(), &Made { fields: vec![(name, 1.)], ..Made::default() });
        if let Some(name) = name.strip_prefix("emitter.") {
            e.set(name, 1.);
        }
    }
    for kind in (1..=table::LAST).filter_map(table::kind) {
        for sheet in &kind.sheets {
            assert!(sheet.starts_with("game/") && sheet.ends_with(".rttex"), "{sheet}");
        }
    }
}

#[test]
fn every_kind_runs_for_a_while_without_trouble() {
    let mut started = 0;
    for kind in 1..=table::LAST {
        let mut system = System::seeded(kind);
        let mut emit = Emit::new(kind, AT);
        (emit.target, emit.angle, emit.sound) = ([260., 180.], 90., true);
        started += usize::from(system.add(emit));
        for _ in 0..40 {
            system.advance(0.05);
            assert!(system.particles.len() <= MAX_PARTICLES && system.emitters.len() <= MAX_EMITTERS);
            for p in system.particles() {
                assert!(finite(&p.at) && finite(&p.scale) && finite(&[p.alpha, p.angle]), "{kind:#x}");
            }
        }
    }
    // The others have no settings of their own.
    assert!((1550..1816).contains(&started), "{started}");
}

#[test]
fn a_red_splash_has_the_values_of_the_original() {
    let mut system = System::seeded(7);
    assert!(system.add(Emit { sound: true, ..Emit::new(1, AT) }));
    system.advance(0.01);
    assert_eq!(system.sounds, [("audio/squish.wav", AT)]);
    assert_eq!(system.particles().count(), 10);
    for p in system.particles() {
        let away = (p.at[0] - AT[0]).hypot(p.at[1] - AT[1]);
        let speed = p.settings.initial_velocity[0].hypot(p.settings.initial_velocity[1]);
        assert!((7.99..16.01).contains(&away) && (24.99..50.01).contains(&speed), "{away} {speed}");
        assert_eq!((p.settings.initial_rgb, p.settings.final_scale), ([1., 0., 0.], [0.25; 2]));
        assert_eq!((p.settings.anim_frames.as_slice(), p.settings.life_time), (&[[15, 11]][..], 1.));
    }
    let before = system.particles().next().map(|p| (p.at, p.settings.initial_velocity)).unwrap();
    system.advance(0.5);
    let after = system.particles().next().unwrap();
    // Velocity plus gravity times age, for this frame, and half way through every change.
    assert!((after.at[1] - before.0[1] - (before.1[1] + 15.) * 0.5).abs() < 1e-3);
    assert!((after.alpha - 0.5).abs() < 1e-5 && (after.scale[0] - 0.625).abs() < 1e-5);
    system.advance(0.51);
    assert_eq!((system.particles().count(), system.emitter_count()), (0, 0));
}

#[test]
fn emissions_keep_their_number_and_interval() {
    // Kind 0x3e8: four particles every 0.05 s for half a second, each living 0.3 s.
    let mut system = System::seeded(7);
    system.add(Emit::new(0x3e8, AT));
    let mut counts = Vec::new();
    for _ in 0..4 {
        system.advance(0.03);
        counts.push(system.particles().count());
    }
    // At 0.03, 0.09 and 0.15: a timer starts anew at the update that finds it run out.
    assert_eq!(counts, [4, 4, 8, 8]);
    run(&mut system, 40, 0.03);
    assert_eq!((system.particles().count(), system.emitter_count()), (0, 0));
}

#[test]
fn a_delay_comes_before_the_first_emission_and_the_lifetime() {
    let mut system = System::seeded(7);
    system.add(Emit { delay: 0.1, ..Emit::new(1, AT) });
    run(&mut system, 3, 0.03);
    assert_eq!((system.particles().count(), system.emitter_count()), (0, 1));
    run(&mut system, 1, 0.03);
    assert_eq!(system.particles().count(), 10);
}

#[test]
fn a_held_emitter_lives_as_long_as_it_is_held_and_starts_again() {
    let mut system = System::seeded(7);
    let key = (5, 32);
    let hold = |system: &mut System, x: f32| {
        system.hold(key, Emit::new(6, [x, 200.]));
        system.advance(0.05);
        system.emitter_count()
    };
    for i in 0..10 {
        assert_eq!(hold(&mut system, 100. + i as f32), 1);
    }
    // One drop every 0.1 s of the last 0.4 s, from where the emitter is.
    assert!((4..=5).contains(&system.particles().count()));
    let last = system.particles.iter().flatten().map(|p| p.s.world_pos[0]).fold(0., f32::max);
    assert!(last <= 109. + 8.);
    system.advance(0.05);
    assert_eq!(system.emitter_count(), 0);
    assert!(system.particles().count() > 0);
    run(&mut system, 10, 0.05);
    assert_eq!(system.particles().count(), 0);
    assert_eq!(hold(&mut system, 100.), 1);
    // Another kind takes its place, and a stop ends it at once.
    system.hold(key, Emit::new(7, AT));
    assert_eq!((system.emitter_count(), system.emitters.iter().flatten().next().unwrap().kind), (1, 7));
    system.stop(key);
    assert_eq!(system.emitter_count(), 0);
}

#[test]
fn an_avatar_that_left_takes_its_emitters_along() {
    let mut system = System::seeded(7);
    system.hold((5, 1), Emit::new(6, AT));
    system.hold((6, 1), Emit::new(6, AT));
    system.add(Emit { net_id: 5, ..Emit::new(0x3e8, AT) });
    system.add(Emit::new(0x3e8, AT));
    system.leave(5);
    assert_eq!(system.emitter_count(), 2);
    system.advance(0.01);
    let before = system.particles().count();
    system.remove((6, 1));
    assert_eq!((system.emitter_count(), system.particles().count()), (1, before - 1));
}

#[test]
fn a_particle_that_moves_with_its_emitter_ends_with_it() {
    let mut system = System::seeded(7);
    let key = (1, 1);
    system.hold(key, Emit::new(7, AT));
    system.advance(0.05);
    system.hold(key, Emit::new(7, [130., 200.]));
    system.advance(0.05);
    assert_eq!(system.particles().next().map(|p| (p.at, p.scale)), Some(([130., 180.], [2.; 2])));
    system.advance(0.05);
    assert_eq!(system.particles().count(), 0);
}

#[test]
fn the_pools_have_the_original_sizes() {
    let mut system = System::seeded(7);
    for _ in 0..MAX_EMITTERS + 20 {
        assert!(system.add(Emit::new(1, AT)));
    }
    assert_eq!(system.emitter_count(), MAX_EMITTERS);
    system.advance(0.01);
    assert_eq!(system.particles().count(), MAX_PARTICLES);
}

#[test]
fn unknown_unsupported_and_broken_calls_do_nothing() {
    let mut system = System::seeded(7);
    let bad = [f32::NAN, f32::INFINITY];
    for kind in [0, table::LAST + 1, u32::MAX, 0x714] {
        assert!(!system.add(Emit::new(kind, AT)), "{kind:#x}");
        system.hold((1, 1), Emit::new(kind, AT));
    }
    assert!(!system.add(Emit::new(1, bad)));
    assert!(!system.add(Emit { angle: f32::NAN, ..Emit::new(1, AT) }));
    assert!(!system.add(Emit { target: bad, ..Emit::new(1, AT) }));
    assert_eq!(system.emitter_count(), 0);
    system.hold((1, 1), Emit::new(6, AT));
    system.hold((1, 1), Emit::new(6, bad));
    for dt in [f32::NAN, -1., 0., f32::INFINITY] {
        system.advance(dt);
    }
    assert_eq!((system.emitter_count(), system.particles().count()), (1, 0));
    system.advance(1e9);
    assert!(system.particles().all(|p| finite(&p.at)));
    // Values a file could hold.
    let wild = Arc::new(Recipe {
        emitter: Box::new(|v, _| (v.particles_per_emission, v.inf_particles, v.inf_life_time) = (i32::MAX, true, true)),
        particle: Box::new(|s, _, _| {
            (s.life_time, s.initial_scale, s.anim_frames) = (f32::MAX, [f32::MAX; 2], vec![[i32::MIN, i32::MAX]]);
            (s.num_switch_frames, s.is_switch_particle, s.pulse_rate) = (i32::MIN, true, i32::MIN);
            s.initial_velocity = [f32::MAX; 2];
        }),
        ..Recipe::new(0)
    });
    assert!(system.add_recipe(&wild, Emit::new(0, AT)));
    let textures = HashMap::from([(SHEET.to_owned(), cell(32))]);
    let mut canvas = Canvas::new(64, 64);
    for _ in 0..5 {
        system.advance(0.5);
        for layer in [Layer::Under, Layer::Behind, Layer::Front] {
            system.draw(&mut canvas, &textures, &Camera { origin: [0.; 2], zoom: 1. }, layer);
        }
    }
    assert!(system.particles().count() <= MAX_PARTICLES);
}

#[test]
fn the_same_seed_gives_the_same_picture() {
    let picture = |seed| {
        let mut system = System::seeded(seed);
        for kind in [1, 6, 0x21, 0x3e8, 0x589] {
            system.add(Emit::new(kind, AT));
        }
        run(&mut system, 20, 0.033);
        system.particles().map(|p| (p.kind, p.at.map(f32::to_bits), p.angle.to_bits())).collect::<Vec<_>>()
    };
    assert_eq!(picture(3), picture(3));
    assert_ne!(picture(3), picture(4));
}

#[test]
fn the_crown_throws_its_stars_in_rows_of_four() {
    let system = one(table::STARS);
    let all: Vec<_> = system.particles().collect();
    assert_eq!(all.len(), 32);
    for row in all.chunks(4) {
        let speed = |p: &Shown| p.settings.initial_velocity[0].hypot(p.settings.initial_velocity[1]);
        for (i, p) in row.iter().enumerate() {
            assert_eq!(p.settings.anim_frames, row[0].settings.anim_frames);
            assert!((p.settings.initial_scale[0] - (0.4 + 0.2 * i as f32)).abs() < 1e-5);
            assert!((speed(p) - speed(&row[0]) - 16. * i as f32).abs() < 1e-2);
        }
    }
}

#[test]
fn a_kind_that_adds_another_emitter_takes_it_along() {
    // Kind 8 throws eight pieces with an emitter of kind 9 on each.
    let mut system = one(8);
    assert_eq!(system.particles().filter(|p| p.kind == 8).count(), 8);
    system.advance(0.05);
    let pieces: Vec<_> = system.particles().filter(|p| p.kind == 8).map(|p| p.at).collect();
    let carried: Vec<_> = system.emitters.iter().flatten().filter(|e| e.kind == 9).map(|e| e.vars.pos).collect();
    assert_eq!(pieces, carried);
}

#[test]
fn a_recipe_describes_emitter_and_particles() {
    let mut system = System::seeded(7);
    let recipe = Arc::new(plain(0.1, |s, birth, _| {
        s.initial_velocity = [10., 0.];
        s.initial_scale = [birth.counter as f32 + 1.; 2];
        s.life_time = 5.;
        s.world_pos[1] += 3.;
        s.curves = vec![Curve { field: Field::Alpha, keys: vec![(0., [0.; 4]), (0.2, [1.; 4]), (1., [0.; 4])] }];
    }));
    for _ in 0..5 {
        system.hold_recipe((1, 2), &recipe, Emit { offset: [1., 2.], ..Emit::new(0, AT) });
        system.advance(0.05);
    }
    let shown: Vec<_> = system.particles().collect();
    assert_eq!(shown.iter().map(|p| p.scale[0]).collect::<Vec<_>>(), [1., 2., 3.]);
    assert!((shown[0].at[0] - 103.).abs() < 1e-3 && shown[0].at[1] == 205.);
    // 0.2 s of 5: a fifth of the way up.
    assert!((shown[0].alpha - 0.2).abs() < 1e-4, "{}", shown[0].alpha);
    system.advance(0.05);
    assert_eq!(system.emitter_count(), 0);
}

#[test]
fn curves_run_in_order_of_time_whatever_order_their_points_have() {
    let key = |t: f32, v: f32| (t, [v; 4]);
    let keys = [key(0.2, 1.), key(0.6, 3.)];
    let at = |t| curve_at(&keys, t).unwrap()[0];
    // Flat outside of the points, and again from the start after 1.
    assert_eq!([at(0.), at(0.2), at(0.6), at(1.), at(2.), at(1.1)], [1., 1., 3., 3., 3., 1.]);
    assert!((at(0.4) - 2.).abs() < 1e-5 && (at(1.4) - 2.).abs() < 1e-5);
    assert_eq!(curve_at(&[], 0.5), None);
    // The last point of kind 0x3c3 has the time 0 too, so it stays at a half.
    let mut system = System::seeded(7);
    let recipe = Arc::new(plain(9., move |s, _, _| {
        s.life_time = 1.;
        s.curves = vec![Curve { field: Field::Alpha, keys: vec![key(0., 0.), key(0.25, 0.5), key(0.75, 0.5), key(0., 0.)] }];
    }));
    system.add_recipe(&recipe, Emit::new(0, AT));
    run(&mut system, 10, 0.1);
    assert!((system.particles().next().unwrap().alpha - 0.5).abs() < 1e-5);
    // These have the end of their fading first.
    for kind in [0x39d, 0x39e, 0x3a9] {
        let mut system = System::seeded(7);
        assert!(system.add(Emit { frames: Some([1, 2]), ..Emit::new(kind, AT) }));
        run(&mut system, 2, 0.01);
        assert!(system.particles().all(|p| p.alpha > 0.95), "{kind:#x}");
        assert!(system.particles().count() > 0, "{kind:#x}");
    }
}

#[test]
fn particles_know_the_life_and_the_count_of_their_emitter() {
    // A second of delay, then a picture for as long as the emitter has left.
    let mut system = System::seeded(7);
    system.add(Emit::new(0x1a6, AT));
    run(&mut system, 11, 0.1);
    assert_eq!(system.particles().next().unwrap().settings.life_time, 0.5);
    // The arrows of 0x497 count down.
    let mut system = System::seeded(7);
    system.add(Emit { target: [260., 180.], ..Emit::new(0x497, AT) });
    run(&mut system, 4, 0.06);
    let mut cells: Vec<_> = system.particles().map(|p| p.settings.anim_frames[0]).collect();
    cells.sort();
    assert_eq!(cells, [[15, 17], [16, 17], [17, 17]]);
}

#[test]
fn a_kind_with_a_rare_particle_shows_it() {
    // One in 16, 8 and 5; the others have no life at all.
    for (kind, life) in [(0x1c, 2.), (0x56, 2.), (0xae, 0.9)] {
        let mut system = System::seeded(7);
        let mut seen = false;
        for _ in 0..400 {
            system.hold((1, 1), Emit::new(kind, AT));
            system.advance(0.05);
            seen |= system.particles().any(|p| p.settings.life_time == life);
        }
        assert!(seen, "{kind:#x}");
    }
}

#[test]
fn a_short_emitter_that_is_held_keeps_its_particles() {
    // Kind 0x4b5 sends one particle, which goes along with its emitter, and is over.
    let mut system = System::seeded(7);
    for i in 0..5 {
        system.hold((1, 1), Emit::new(0x4b5, [100. + i as f32, 200.]));
        system.advance(0.02);
    }
    assert_eq!(system.particles().count(), 5);
    assert_eq!(system.particles().filter(|p| p.at == [104., 200.]).count(), 5);
    // Another kind in the same place does not help them, and neither does nobody.
    let mut other = system.clone();
    other.hold((1, 1), Emit::new(6, AT));
    other.advance(0.02);
    assert_eq!(other.particles().filter(|p| p.kind == 0x4b5).count(), 0);
    system.advance(0.02);
    assert_eq!(system.particles().count(), 0);
}

#[test]
fn a_recipe_can_run_on_without_being_held_until_it_is_stopped() {
    let mut system = System::seeded(7);
    let recipe = Arc::new(Recipe { runs_on: true, ..plain(0.1, |_, _, _| {}) });
    system.hold_recipe((1, 2), &recipe, Emit::new(0, AT));
    run(&mut system, 10, 0.05);
    assert_eq!(system.emitter_count(), 1);
    system.stop((1, 2));
    assert_eq!(system.emitter_count(), 0);
    assert!(system.particles().count() > 0);
}

#[test]
fn recipes_follow_their_particles_and_come_after_them() {
    let trail = Arc::new(plain(0.05, |s, birth, _| {
        s.life_time = 0.01;
        s.initial_angle = birth.parent.map_or(-1., |p| p.angle);
    }));
    let end = Arc::new(Recipe {
        emitter: Box::new(|v, _| v.particles_to_emit = 1),
        particle: Box::new(|s, birth, _| {
            s.life_time = 9.;
            s.initial_angle = birth.parent.map_or(-1., |p| p.angle);
        }),
        ..Recipe::new(0)
    });
    let shot = Arc::new(Recipe {
        emitter: Box::new(|v, _| v.particles_to_emit = 1),
        particle: Box::new(|s, _, _| {
            (s.life_time, s.initial_velocity, s.rotate_with_velocity) = (0.2, [0., 100.], true);
        }),
        secondary: Some(trail),
        on_finish: vec![end],
        ..Recipe::new(0)
    });
    let mut system = System::seeded(7);
    system.add_recipe(&shot, Emit::new(0, AT));
    system.advance(0.05);
    assert_eq!(system.emitter_count(), 1, "the trail follows the shot");
    system.advance(0.05);
    assert_eq!(system.emitters.iter().flatten().next().unwrap().vars.pos, [100., 205.]);
    run(&mut system, 5, 0.05);
    assert_eq!(system.emitter_count(), 0);
    let left: Vec<_> = system.particles().collect();
    assert_eq!(left.len(), 1);
    assert!((left[0].at[1] - 220.).abs() < 6. && (left[0].angle - 90.).abs() < 1e-3);
}

#[test]
fn a_single_emission_comes_at_once_and_leaves_no_emitter() {
    let mut system = System::seeded(7);
    assert!(system.add(Emit { single: true, ..Emit::new(0x3e8, AT) }));
    assert_eq!((system.particles().count(), system.emitter_count()), (4, 0));
}

#[test]
fn bouncing_and_homing_particles_stay_on_their_way() {
    let bounce = Arc::new(plain(9., |s, birth, _| {
        (s.life_time, s.initial_velocity) = (60., [300., 170.]);
        s.animations = vec![Motion::Bounce { at: birth.emitter, bounds: [80., 180., 140., 230.] }];
    }));
    let homing = Arc::new(plain(9., |s, _, _| {
        (s.life_time, s.initial_velocity, s.is_homing_missile) = (60., [100., 0.], true);
        s.target_pos = [100., 320.];
    }));
    let mut system = System::seeded(7);
    system.add_recipe(&bounce, Emit::new(0, AT));
    run(&mut system, 200, 0.016);
    let [x, y] = system.particles().next().unwrap().at;
    assert!((74. ..146.).contains(&x) && (174. ..236.).contains(&y), "{x} {y}");
    let mut system = System::seeded(7);
    system.add_recipe(&homing, Emit::new(0, AT));
    let mut nearest = f32::MAX;
    for _ in 0..300 {
        system.advance(0.016);
        nearest = system.particles().map(|p| (p.at[0] - 100.).hypot(p.at[1] - 320.)).fold(nearest, f32::min);
    }
    assert!(nearest <= 7., "{nearest}");
    // Another one may follow after nine seconds, not before: the first ended at its target.
    assert_eq!(system.particles().count(), 0);
}

#[test]
fn the_picture_is_aligned_mirrored_and_layered() {
    let mut texture = cell(64);
    // The first cell is red with a green top left corner; rows are stored from the bottom up.
    for y in 0..64u32 {
        for x in 0..64u32 {
            let corner = x < 8 && y >= 56;
            let i = ((y * 64 + x) * 4) as usize;
            texture.rgba[i..i + 4].copy_from_slice(if corner { &[0, 255, 0, 255] } else { &[255, 0, 0, 255] });
        }
    }
    let textures = HashMap::from([(SHEET.to_owned(), texture)]);
    let camera = Camera { origin: [0.; 2], zoom: 1. };
    let draw = |change: fn(&mut ParticleSettings), behind: bool, layer: Layer| {
        let mut system = System::seeded(7);
        let recipe = Arc::new(plain(9., move |s, _, _| {
            s.life_time = 9.;
            change(s);
        }));
        system.add_recipe(&recipe, Emit { behind, ..Emit::new(0, [50., 50.]) });
        run(&mut system, 2, 0.01);
        let mut canvas = Canvas::new(100, 100);
        canvas.fill([0, 0, 0, 255]);
        system.draw(&mut canvas, &textures, &camera, layer);
        assert!(!canvas.additive);
        let at = |x: usize, y: usize| {
            let i = (y * 100 + x) * 4;
            <[u8; 4]>::try_from(&canvas.pixels[i..i + 4]).unwrap()
        };
        // The four corners of the centred cell.
        [at(36, 36), at(63, 36), at(36, 63), at(63, 63)]
    };
    const G: [u8; 4] = [0, 255, 0, 255];
    const R: [u8; 4] = [255, 0, 0, 255];
    const N: [u8; 4] = [0, 0, 0, 255];
    assert_eq!(ParticleSettings::default().render_alignment, CENTER);
    let front = |change: fn(&mut ParticleSettings)| draw(change, false, Layer::Front);
    assert_eq!(front(|_| {}), [G, R, R, R]);
    assert_eq!(front(|s| s.flip_x = true), [R, G, R, R]);
    assert_eq!(front(|s| s.flip_y = true), [R, R, G, R]);
    assert_eq!(front(|s| s.initial_scale = [-1., 1.]), [R, G, R, R]);
    assert_eq!(front(|s| s.initial_angle = 180.), [R, R, R, G]);
    assert_eq!(front(|s| s.render_alignment = 0), [N, N, N, R]);
    assert_eq!(front(|s| s.render_alignment = 7), [R, N, N, N]);
    assert_eq!(front(|s| s.grid = Some([64, 64])), [N; 4]);
    assert_eq!(draw(|_| {}, true, Layer::Front), [N; 4]);
    assert_eq!(draw(|_| {}, true, Layer::Behind), [G, R, R, R]);
    assert_eq!(draw(|s| s.is_background_particle = true, false, Layer::Under), [G, R, R, R]);
}

#[test]
fn sheets_are_asked_for_when_a_kind_appears() {
    let mut system = System::seeded(7);
    assert!(system.missing_sheets(&HashMap::new()).is_empty());
    system.add(Emit::new(0x3e8, AT));
    let names = |s: &System, have: &HashMap<String, TextureData>| -> Vec<String> {
        s.missing_sheets(have).iter().map(|f| f.to_string()).collect()
    };
    assert_eq!(names(&system, &HashMap::new()), [SHEET, "game/particles9.rttex"]);
    let have = HashMap::from([(SHEET.to_owned(), cell(1)), ("game/particles9.rttex".to_owned(), cell(1))]);
    assert!(names(&system, &have).is_empty());
}

#[test]
fn a_second_effect_at_the_end_gets_the_direction() {
    let shot = Arc::new(Recipe {
        emitter: Box::new(|v, _| v.particles_to_emit = 1),
        particle: Box::new(|s, _, _| {
            (s.life_time, s.initial_velocity) = (0.1, [0., -50.]);
            s.secondary = Secondary { used: true, at_end: true, kind: 0xe9, target_pos: Some([1., 2.]), ..Secondary::default() };
        }),
        ..Recipe::new(0)
    });
    let mut system = System::seeded(7);
    system.add_recipe(&shot, Emit::new(0, AT));
    // Kind 0xe9 points where its emitter does.
    run(&mut system, 3, 0.06);
    let p = system.particles().find(|p| p.kind == 0xe9).unwrap();
    assert!((p.angle + 90.).abs() < 1e-3, "{}", p.angle);
}

/// Draws every kind with the original's own sheets. Lists the sheets that cannot be read and the
/// kinds that never colour a pixel; `GT_EFFECTS_OUT` names a folder for pictures of all kinds.
/// Set GT_ASSETS to the game folder and run with `--release -- --ignored`.
#[test]
#[ignore = "needs original assets: set GT_ASSETS"]
fn every_kind_draws_with_the_original_sheets() {
    const SIDE: usize = 120;
    const TIMES: [f32; 4] = [0.05, 0.15, 0.35, 0.8];
    let root = std::path::PathBuf::from(std::env::var_os("GT_ASSETS").expect("set GT_ASSETS"));
    let mut textures = HashMap::new();
    let (mut lost, mut blank) = (std::collections::BTreeSet::new(), Vec::new());
    let mut cells: Vec<(u32, Canvas)> = Vec::new();
    for kind in (1..=table::LAST).filter(|&k| table::kind(k).is_some()) {
        let mut system = System::seeded(7);
        let mut emit = Emit::new(kind, [0.; 2]);
        emit.target = [40., -20.];
        if !system.add(emit) {
            continue;
        }
        let mut cell = Canvas::new((SIDE * TIMES.len()) as u32, SIDE as u32);
        cell.pixels.chunks_exact_mut(4).for_each(|p| p.copy_from_slice(&[40, 60, 90, 255]));
        let clean = cell.pixels.clone();
        let mut now = 0.;
        for (i, until) in TIMES.into_iter().enumerate() {
            while now < until {
                system.advance(1. / 60.);
                now += 1. / 60.;
                for sheet in system.missing_sheets(&textures) {
                    // Downloaded updates come before the installed files, as in the client.
                    let load = |base: &std::path::Path| crate::assets::load_texture(base.join(&*sheet));
                    match load(&root.join("cache")).or_else(|_| load(&root)) {
                        Ok(t) => _ = textures.insert(sheet.to_string(), t),
                        Err(_) => _ = lost.insert(sheet.to_string()),
                    }
                }
            }
            let left = (SIDE * i) as f32;
            cell.clip = Some(Rect { x: left, y: 0., w: SIDE as f32, h: SIDE as f32 });
            let camera = Camera { origin: [-(left + SIDE as f32 / 2.), -(SIDE as f32 / 2.)], zoom: 1. };
            system.draw(&mut cell, &textures, &camera, Layer::Under);
            system.draw(&mut cell, &textures, &camera, Layer::Behind);
            system.draw(&mut cell, &textures, &camera, Layer::Front);
        }
        if cell.pixels == clean {
            blank.push(kind);
            // Why: what the first frames hold, and whether the cells have a picture at all.
            let mut system = System::seeded(7);
            system.add(emit);
            for _ in 0..6 {
                system.advance(1. / 60.);
            }
            let why = system.particles().next().map(|p| {
                let (at, cell) = (p.settings.anim_frames.first().copied().unwrap_or([0; 2]), p.settings.cell);
                let sheet = p.settings.texture.as_deref().unwrap_or(SHEET);
                let inked = textures.get(sheet).is_some_and(|t| {
                    let inside = |v: usize, i: usize| (v as f32 / cell[i]).floor() == at[i] as f32;
                    (0..(t.width * t.height) as usize)
                        .any(|n| inside(n % t.width as usize, 0) && inside((t.height as usize - 1) - n / t.width as usize, 1) && t.rgba[n * 4 + 3] > 0)
                });
                format!("{sheet} {at:?} inked {inked} at {:?} scale {:?} alpha {} life {}", p.at, p.scale, p.alpha, p.settings.life_time)
            });
            eprintln!("{kind:#x}: emitters {}, {}", system.emitter_count(), why.unwrap_or("no particle".into()));
        }
        cells.push((kind, cell));
    }
    eprintln!("drawn: {}, blank: {}, sheets: {}", cells.len(), blank.len(), textures.len());
    eprintln!("lost sheets: {lost:?}");
    eprintln!("blank kinds: {:x?}", blank);
    if let Some(out) = std::env::var_os("GT_EFFECTS_OUT") {
        for (page, group) in cells.chunks(48).enumerate() {
            let (w, h) = (SIDE * TIMES.len() * 4, SIDE * 12);
            let mut sheet = vec![0u8; w * h * 4];
            for (n, (_, cell)) in group.iter().enumerate() {
                let (x, y, row) = ((n % 4) * SIDE * TIMES.len(), (n / 4) * SIDE, SIDE * TIMES.len() * 4);
                for line in 0..SIDE - 1 {
                    let to = ((y + line) * w + x) * 4;
                    sheet[to..to + row - 4].copy_from_slice(&cell.pixels[line * row..(line + 1) * row - 4]);
                }
            }
            let name = format!("effects-{:03x}-{:03x}.png", group[0].0, group[group.len() - 1].0);
            let path = std::path::Path::new(&out).join(name);
            image::save_buffer(path, &sheet, w as u32, h as u32, image::ColorType::Rgba8).unwrap();
        }
    }
    assert!(lost.is_empty(), "{lost:?}");
}

/// Writes one sheet as a picture: GT_ASSETS, GT_SHEET (such as `game/particles5.rttex`) and GT_EFFECTS_OUT.
#[test]
#[ignore = "needs original assets: set GT_ASSETS, GT_SHEET and GT_EFFECTS_OUT"]
fn one_sheet_as_a_picture() {
    let get = |name| std::path::PathBuf::from(std::env::var_os(name).expect(name));
    let t = crate::assets::load_texture(get("GT_ASSETS").join(get("GT_SHEET"))).unwrap();
    eprintln!("{}x{}, original {}x{}", t.width, t.height, t.original_width, t.original_height);
    // The rows are stored from the bottom up.
    let mut rgba: Vec<u8> = t.rgba.chunks_exact(t.width as usize * 4).rev().flatten().copied().collect();
    for p in rgba.chunks_exact_mut(4) {
        let a = u32::from(p[3]);
        for (c, back) in p.iter_mut().zip([40u32, 60, 90]) {
            *c = ((u32::from(*c) * a + back * (255 - a)) / 255) as u8;
        }
        p[3] = 255;
    }
    image::save_buffer(get("GT_EFFECTS_OUT").join("sheet.png"), &rgba, t.width, t.height, image::ColorType::Rgba8).unwrap();
}

#[test]
fn some_kinds_throw_the_picture_of_an_item() {
    let Some(root) = std::env::var_os("LOCALAPPDATA").map(|v| std::path::PathBuf::from(v).join("Growtopia")) else { return };
    let Ok(bytes) = std::fs::read(root.join("cache/items.dat")) else { return };
    let db = Arc::new(crate::items::ItemDatabase::parse_offline(&bytes).unwrap());
    for (kind, hats) in [(0x7d, [7314usize, 7316, 7318]), (0xe0, [8070, 8072, 8074])] {
        let mut system = System { items: Some(db.clone()), ..System::seeded(3) };
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..40 {
            system.add(Emit { target: [100., 50.], single: true, ..Emit::new(kind, [0.; 2]) });
        }
        for p in system.particles() {
            let is = |id: &&usize| {
                let item = &db.records[**id];
                let sheet = format!("game/{}", String::from_utf8_lossy(&item.texture));
                p.settings.texture.as_deref() == Some(sheet.as_str())
                    && p.settings.anim_frames == [[i32::from(item.texture_x), i32::from(item.texture_y)]]
            };
            seen.insert(*hats.iter().find(is).expect("one of the hats"));
            assert_eq!(p.settings.initial_velocity, [500., 250.]);
        }
        assert_eq!(seen.len(), 3, "{kind:#x}");
        assert!(!system.missing_sheets(&HashMap::new()).is_empty());
    }
    // The item number is the angle; it flies 500 pixels a second.
    let mut system = System { items: Some(db.clone()), ..System::seeded(3) };
    system.add(Emit { angle: 2., target: [0., 250.], single: true, ..Emit::new(0xde, [0.; 2]) });
    let p = system.particles().next().unwrap();
    assert_eq!((p.settings.initial_velocity, p.settings.life_time, p.scale), ([0., 500.], 0.5, [0.5; 2]));
    assert_eq!(p.settings.initial_rotation_rate, 760.);
}

#[test]
fn a_dash_leaves_the_avatar_behind_and_two_kinds_add_older_particles() {
    let mut system = System::seeded(3);
    system.add(Emit { net_id: 7, ..Emit::new(0x1dd, [100., 200.]) });
    system.advance(0.01);
    system.advance(0.01);
    let (id, at, colour) = system.avatars(Layer::Behind).next().unwrap();
    assert_eq!((id, at), (7, [100., 200.]));
    assert!((110..=127).contains(&colour[3]), "{colour:?}");
    system.advance(0.25);
    system.advance(0.25);
    assert_eq!(system.avatars(Layer::Behind).count(), 0);

    let mut system = System::seeded(3);
    system.add(Emit { scale: 3478., single: true, ..Emit::new(0xd2, [5., 6.]) });
    assert_eq!(system.older, [(0xa8, [5., 6.], 0., 0x171b_ef00u32 as f32)]);
    system.older.clear();
    system.add(Emit { single: true, ..Emit::new(0xfe, [50., 60.]) });
    let (kind, [x, y], _, value) = system.older[0];
    assert!(kind == 0x12f && (42.0..=58.).contains(&x) && (52.0..=68.).contains(&y) && value == 16.);
}

#[test]
fn ordered_particles_of_an_effect_that_is_off_vanish_linger_or_wait_for_the_next() {
    let seen = |system: &System| system.particles.iter().flatten().filter(|p| !p.unseen).count();
    // A usual kind, one of `LINGERS` and one of `RENEWED`: seen while on, off and on again.
    for (kind, off, again) in [(0x666, false, true), (0x5d1, true, true), (0x562, true, false)] {
        let recipe = Arc::new(Recipe {
            kind,
            ..plain(0.1, |p, _, _| (p.in_specific_order, p.life_time) = (true, 60.))
        });
        let mut system = System::seeded(7);
        for _ in 0..6 {
            system.hold_recipe((5, 32), &recipe, Emit::new(kind, AT));
            system.advance(0.05);
        }
        let on = seen(&system);
        assert!(on > 0, "{kind:#x}");
        system.advance(0.05);
        assert_eq!((seen(&system), on), (if off { on } else { 0 }, on), "{kind:#x}");
        assert!(off || seen(&system) == 0);
        system.hold_recipe((5, 32), &recipe, Emit::new(kind, AT));
        system.advance(0.01);
        let hidden = system.particles.iter().flatten().any(|p| p.unseen);
        assert_eq!(!hidden, again, "{kind:#x}");
    }
}

#[test]
fn a_paused_emitter_keeps_what_it_sent_and_one_that_runs_on_is_not_started() {
    let key = Key::default();
    let mut system = System::seeded(7);
    let emit = Emit::new(0x2e1, AT);
    system.hold(key, Emit { paused: true, ..emit });
    system.hold(key, Emit { runs_on: true, ..emit });
    assert_eq!(system.alive().count(), 0);
    for _ in 0..30 {
        system.hold(key, emit);
        system.advance(1. / 60.);
    }
    let sent = system.alive().count();
    assert!(sent > 2);
    for _ in 0..12 {
        system.hold(key, Emit { paused: true, ..emit });
        system.advance(1. / 60.);
    }
    assert_eq!(system.alive().count(), sent);
    for _ in 0..30 {
        system.hold(key, Emit { runs_on: true, ..emit });
        system.advance(1. / 60.);
    }
    assert!(system.alive().count() > sent);
}

#[test]
fn artifact_sparkles_change_sides_with_the_clock_and_come_every_three_updates() {
    let mut system = System::seeded(7);
    system.hold((1, 1), Emit::new(0x1d, AT));
    let (mut left, mut right, mut most) = (0, 0, 0);
    for _ in 0..120 {
        system.hold((1, 1), Emit::new(0x1d, AT));
        system.advance(1. / 60.);
        let places: Vec<f32> = system.particles.iter().flatten().map(|p| p.s.world_pos[0] - AT[0]).collect();
        left += places.iter().filter(|x| **x < -7.).count();
        right += places.iter().filter(|x| **x > 7.).count();
        most = most.max(places.len());
    }
    assert!(left > 300 && right > 300, "{left} {right}");
    // Fifteen that live 0.75 seconds, and a few of the others.
    assert!(most >= 16, "{most}");
}
