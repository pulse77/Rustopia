use super::*;

const NOW: Duration = Duration::from_secs(10);

/// A row of tiles from column 2 in row 5, on a 10 by 10 map.
fn scene(row: &[u16]) -> (World, ItemDatabase, Steam, Particles) {
    let mut items = crate::hazards::tests::database(6000);
    for id in [STOMPER, VALVE, VENT, COLLECTOR, SCRAMBLER, FUNNEL, FUNNEL_UP, FUNNEL_DOWN, CROSSOVER, CRANK] {
        items.records[id as usize].action = 69;
    }
    items.records[ORGAN as usize].action = 71;
    for id in [STOMPER, ORGAN, VALVE, DOOR] {
        items.records[id as usize].extra_file = b"audio/steam.wav".to_vec();
        items.records[id as usize].audio_volume = 250;
    }
    let mut world = crate::avatar::tests::scene().0;
    (world.width, world.height) = (10, 10);
    world.tiles = vec![crate::hazards::tests::empty_tile(); 100];
    for (x, id) in row.iter().enumerate() {
        world.tiles[52 + x].foreground = *id;
    }
    (world, items, Steam::default(), Particles::default())
}
fn alive(steam: &Steam) -> Vec<([i32; 2], usize)> {
    steam.puffs.iter().filter(|p| p.life != 0).map(|p| (p.at, p.dir)).collect()
}

#[test]
fn a_puff_follows_the_pipes_and_dies_at_the_end() {
    let (mut w, items, mut s, mut p) = scene(&[ENGINE, FUNNEL, FUNNEL_UP]);
    w.tiles[44].foreground = LAMP;
    s.updated = NOW;
    let sounds = s.receive(18, [2, 5], &mut w, &items, &mut p, NOW);
    assert!(sounds.is_empty(), "no sound file");
    assert_eq!(alive(&s), [([2, 5], 0)]);
    let mut path = Vec::new();
    for i in 1..6 {
        s.update(&mut w, &items, &mut p, NOW + Duration::from_millis(101 * i));
        path.extend(alive(&s));
    }
    assert_eq!(path, [([3, 5], 0), ([4, 5], 0), ([4, 4], 3)]);
}

#[test]
fn a_valve_holds_a_puff_until_the_server_opens_it() {
    let (mut w, items, mut s, mut p) = scene(&[FUNNEL, VALVE, FUNNEL]);
    w.tiles[53].flags = FLIPPED;
    s.updated = NOW;
    s.add([2, 5], 0);
    let at = |i: u32| NOW + Duration::from_millis(100) * i + Duration::from_millis(1);
    s.update(&mut w, &items, &mut p, at(1));
    s.update(&mut w, &items, &mut p, at(2));
    s.update(&mut w, &items, &mut p, at(3));
    assert_eq!(alive(&s), [([3, 5], 0)]);
    // Event 1: not flipped, on. A puff heading right then goes on, and the valve turns.
    assert_eq!(s.receive(1, [3, 5], &mut w, &items, &mut p, at(3)).len(), 1);
    assert_eq!(w.tiles[53].flags, ON);
    s.update(&mut w, &items, &mut p, at(4));
    assert_eq!(alive(&s), [([4, 5], 0)]);
    assert_eq!(w.tiles[53].flags, FLIPPED);
    // Without a puff it turns when its three seconds are over.
    s.receive(2, [3, 5], &mut w, &items, &mut p, at(4));
    s.update(&mut w, &items, &mut p, at(20));
    assert_eq!(w.tiles[53].flags, FLIPPED | ON);
    s.update(&mut w, &items, &mut p, at(40));
    assert_eq!(w.tiles[53].flags, ON);
}

#[test]
fn a_scrambler_sends_the_puff_where_the_server_says_or_drops_it() {
    for (event, expected) in [(6, vec![([4, 5], 0)]), (7, vec![([3, 6], 1)]), (17, vec![])] {
        let (mut w, items, mut s, mut p) = scene(&[FUNNEL, SCRAMBLER, PIPE]);
        w.tiles[63].foreground = PIPE;
        s.updated = NOW;
        s.add([3, 5], 0);
        s.update(&mut w, &items, &mut p, NOW + Duration::from_millis(101));
        assert_eq!(alive(&s), [([3, 5], 0)]);
        s.receive(event, [3, 5], &mut w, &items, &mut p, NOW);
        s.update(&mut w, &items, &mut p, NOW + Duration::from_millis(202));
        assert_eq!(alive(&s), expected, "event {event}");
        assert_eq!(w.tiles[53].flags & (ON | KILL), 0);
    }
}

#[test]
fn an_organ_plays_its_note_once_per_effect_time() {
    let (mut w, items, mut s, mut p) = scene(&[FUNNEL, ORGAN]);
    let mut bytes = vec![3];
    bytes.extend(9i32.to_le_bytes());
    w.tiles[53].extra = Some(TileExtra::Known { kind: 30, bytes });
    s.updated = NOW;
    s.add([3, 5], 0);
    s.add([3, 5], 0);
    let sounds = s.update(&mut w, &items, &mut p, NOW + Duration::from_millis(101));
    assert_eq!(sounds, [("audio/notes/drum_2.wav".to_string(), None)]);
    assert!(remaining_ms(&w.tiles[53], NOW + Duration::from_millis(101)) > 0);
}

#[test]
fn doors_spikes_launchers_and_storage_change_state() {
    let (mut w, items, mut s, mut p) = scene(&[DOOR, SPIKES, LAUNCHER, STORAGE]);
    let flags = |w: &World, i: usize| w.tiles[52 + i].flags;
    s.receive(4, [2, 5], &mut w, &items, &mut p, NOW);
    assert_eq!((flags(&w, 0), p.iter().count()), (ON, 10));
    s.receive(5, [2, 5], &mut w, &items, &mut p, NOW);
    assert_eq!(flags(&w, 0), 0);
    let hiss = s.receive(24, [3, 5], &mut w, &items, &mut p, NOW);
    assert_eq!((hiss[0].0.as_str(), flags(&w, 1)), ("audio/hiss3.wav", ON));
    s.receive(25, [3, 5], &mut w, &items, &mut p, NOW);
    s.receive(14, [4, 5], &mut w, &items, &mut p, NOW);
    assert_eq!((flags(&w, 1), flags(&w, 2)), (0, ON));
    s.receive(22, [5, 5], &mut w, &items, &mut p, NOW);
    assert_eq!(w.tiles[55].foreground, STORAGE_BROKEN);
    // Events for another item, or outside the map, do nothing.
    s.receive(4, [3, 5], &mut w, &items, &mut p, NOW);
    s.receive(0, [-1, 99], &mut w, &items, &mut p, NOW);
    assert_eq!((flags(&w, 1), alive(&s).len()), (0, 0));
}

#[test]
fn moving_machines_stretch_and_pump() {
    let (mut w, mut items, _, _) = scene(&[SPIKES, REVOLVER, LAUNCHER, ENGINE, LAMP]);
    for id in [REVOLVER, LAUNCHER] {
        items.records[id as usize].audio_volume = 1000;
    }
    let get = |w: &World, i: usize, front: bool| {
        let tile = &w.tiles[52 + i];
        frames(tile, &items.records[tile.foreground as usize], [2 + i, 4], front, false, NOW, 0)
    };
    // Spikes: hidden, halfway out, out, halfway in.
    assert_eq!(get(&w, 0, false), Some(vec![]));
    w.tiles[52].flags = ON;
    set_effect_timer(&mut w.tiles[52], 250, NOW);
    assert_eq!(get(&w, 0, false), Some(vec![[0., 16., 32., 16.]]));
    w.tiles[52].effect_timer = Duration::ZERO;
    assert_eq!(get(&w, 0, false), Some(vec![[0., 0., 32., 32.]]));
    w.tiles[52].flags = 0;
    set_effect_timer(&mut w.tiles[52], 125, NOW);
    assert_eq!(get(&w, 0, false), Some(vec![[0., 24., 32., 8.]]));
    // The revolver is still until it is used, and never thinner than a tenth.
    assert_eq!(get(&w, 1, false), None);
    set_effect_timer(&mut w.tiles[53], 1000, NOW);
    assert_eq!(get(&w, 1, false), Some(vec![[0., 0., 32., 32.]]));
    set_effect_timer(&mut w.tiles[53], 938, NOW);
    let thin = get(&w, 1, false).unwrap()[0];
    assert!((thin[2] - 3.2).abs() < 0.01 && (thin[0] - 14.4).abs() < 0.01, "{thin:?}");
    // The launcher jumps up and sinks to half its height, where it stays while it is on.
    assert_eq!(get(&w, 2, false), None);
    w.tiles[54].flags = ON;
    set_effect_timer(&mut w.tiles[54], 1000, NOW);
    assert_eq!(get(&w, 2, false), Some(vec![[0., 0., 32., 32.]]));
    w.tiles[54].effect_timer = Duration::ZERO;
    assert_eq!(get(&w, 2, false), Some(vec![[0., 16., 32., 16.]]));
    // The engine has two pistons in front; heat makes them pump.
    assert_eq!(get(&w, 3, false), None);
    assert_eq!(get(&w, 3, true), Some(vec![[-3., 9., 32., 32.], [-9., 9., 32., 32.]]));
    w.tiles[55].extra = Some(TileExtra::Known { kind: 38, bytes: 500u32.to_le_bytes().to_vec() });
    let hot = get(&w, 3, true).unwrap();
    assert!(hot[0][1] != 9. && (hot[0][1] + hot[1][1] - 18.).abs() < 0.001);
    let engine = &items.records[ENGINE as usize];
    let cold = frames(&w.tiles[55], engine, [5, 5], true, true, NOW, 1);
    assert_eq!(cold, Some(vec![[3., 9., 32., 32.], [9., 9., 32., 32.]]));
    assert_eq!(get(&w, 4, false), None);
    // A quarter of the two seconds in, these two are all the way out; back in they barely move.
    for (id, out, back) in [(SIDE_SLIDER, [10., 0.], [-1., 0.]), (UP_SLIDER, [0., -10.], [0., 1.])] {
        w.tiles[55].foreground = id;
        for (ms, at, flip) in [(500, out, 1.), (1500, back, 1.), (500, [-out[0], out[1]], -1.)] {
            let drawn = frames(&w.tiles[55], engine, [0, 0], true, flip < 0., Duration::from_millis(ms), 0).unwrap()[0];
            assert!((drawn[0] - at[0]).abs() < 0.001 && (drawn[1] - at[1]).abs() < 0.001, "{id} {ms}: {drawn:?}");
        }
        assert_eq!(frames(&w.tiles[55], engine, [0, 0], false, false, NOW, 0), None);
    }
    // Bellows squeeze to two fifths and swell a little, around their middle.
    for (id, ms, size) in [(BELLOWS, 500, 12.8), (BELLOWS, 1500, 34.88), (RISER_BELLOWS, 500, 12.8)] {
        w.tiles[55].foreground = id;
        let r = frames(&w.tiles[55], engine, [0, 0], true, false, Duration::from_millis(ms), 0).unwrap()[0];
        let (from, got) = if id == BELLOWS { (r[0], r[2]) } else { (r[1], r[3]) };
        assert!((got - size).abs() < 0.01 && (from + got * 0.5 - 16.).abs() < 0.01, "{id} {ms}: {r:?}");
    }
}
