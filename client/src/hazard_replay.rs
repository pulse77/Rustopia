// SPDX-License-Identifier: MIT
//! Replays Windows 2.994 traces of the timed hazards (docs/evidence/action-gaps/native-hazards.json)
//! through `process_center_tile`, one native update at a time, starting each update from the
//! recorded native state: the tile deadlines, the clock and whether the avatar is alive.
use super::*;
use serde_json::Value;

#[test]
fn timed_hazards_match_every_recorded_native_update() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/evidence/action-gaps/native-hazards.json");
    let file: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let columns: Vec<&str> = file["columns"].as_array().unwrap().iter().map(|c| c.as_str().unwrap()).collect();
    let items = tests::database(16_000);
    let (mut updates, mut deaths, mut rearms, mut failures) = (0, 0, 0, vec![]);
    for (name, trace) in file["traces"].as_object().unwrap() {
        let mut world = World {
           respawn_timeout: false,
           adventure: Default::default(),
           battle_weather: None,
            version: 3, flags: 0, name: b"TEST".to_vec(), width: 100, height: 60,
            tiles: vec![tests::empty_tile(); 6000], world_lock: None, objects: vec![], last_object_uid: 0,
            environment: None, serialization: None,
        };
        for command in trace["before"].as_array().unwrap() {
            let words: Vec<u32> = command.as_str().unwrap().split(' ').skip(1).map(|w| w.parse().unwrap()).collect();
            let tile = &mut world.tiles[(words[1] * 100 + words[0]) as usize];
            (tile.foreground, tile.background, tile.flags) = (words[2] as u16, words[3] as u16, words[4] as u16);
        }
        let (centre, above) = (24 * 100 + 50, 23 * 100 + 50);
        let (_, _, mut player) = crate::avatar::tests::scene();
        for (slot, id) in trace["worn"].as_array().unwrap().iter().enumerate() {
            player.clothing[slot] = id.as_u64().unwrap() as u16;
        }
        let start: Vec<Value> = [const { Value::Null }; 5].into_iter().chain(trace["start"].as_array().unwrap().iter().cloned()).collect();
        let mut before = start;
        for (i, row) in trace["rows"].as_array().unwrap().iter().enumerate() {
            let get = |row: &[Value], key: &str| row[columns.iter().position(|c| *c == key).unwrap()].as_u64().unwrap();
            let (b, a) = (&before[..], row.as_array().unwrap().as_slice());
            let deadline = |ms: u64| Duration::from_millis(ms);
            world.tiles[centre].effect_timer = deadline(get(b, "timer"));
            world.tiles[above].effect_timer = deadline(get(b, "timer_up"));
            player.position = [get(b, "x") as f32, get(b, "y") as f32];
            player.dead = get(b, "life") != 0;
            player.contact_death = None;
            let now = deadline(get(a, "tick"));
            process_center_tile(&mut world, &items, &mut player, now, &mut VecDeque::new());
            updates += 1;
            let died = get(b, "life") == 0 && get(a, "life") == 2;
            deaths += u32::from(died);
            let remaining = |tile: usize, key| {
                let native = get(a, key).saturating_sub(get(a, "tick"));
                (remaining_ms(&world.tiles[tile], now) as u64, native)
            };
            let [(ours, native), (ours_up, native_up)] = [remaining(centre, "timer"), remaining(above, "timer_up")];
            rearms += u32::from(native > get(b, "timer").saturating_sub(get(a, "tick")));
            // 2.994 drops whoever stands in a Main Door under a Murder Hole. 5.62 spares them.
            let expected = died && name != "murder_hole_door";
            // 5.62 140b0ab70 also ends that pour early, at 400 ms; 2.994 lets it run out.
            let stopped = name == "murder_hole_door" && ours_up == 0 && native_up <= 400;
            if player.contact_death.is_some() != expected || ours != native || (ours_up != native_up && !stopped) {
                failures.push(format!("{name} {i}: died {} want {died}, timer {ours} want {native}, above {ours_up} want {native_up}",
                    player.contact_death.is_some()));
            }
            before = row.as_array().unwrap().clone();
        }
    }
    eprintln!("{updates} native updates replayed, {deaths} deaths, {rearms} re-armed deadlines");
    failures.truncate(30);
    assert!(failures.is_empty(), "{} differ:\n{}", failures.len(), failures.join("\n"));
    assert!(updates > 2500 && deaths >= 9 && rearms >= 15);
}
