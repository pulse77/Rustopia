// SPDX-License-Identifier: MIT
//! Template: replays packed native trajectories through the Rust controller.
//! Include from avatar.rs as a #[cfg(test)] module, then adapt `world_for` to the scenarios.
use super::*;
use serde_json::Value;

/// Rebuild the scenario file's SETUP, then its `before` commands. Panic on anything unmapped.
fn world_for(before: &[Value]) -> (World, Option<u32>) {
    let (mut w, _, _) = super::tests::scene();
    let empty = crate::world::Tile { foreground: 0, flags: 0, ..w.tiles[0].clone() };
    (w.width, w.height) = (100, 60);
    w.tiles = vec![empty; 6000];
    for (i, tile) in w.tiles.iter_mut().enumerate() {
        let (x, y) = (i % 100, i / 100);
        tile.foreground = (y >= 25) as u16;
        if (56..66).contains(&x) && (10..25).contains(&y) {
            tile.flags = crate::tile_visuals::WATER;
        }
    }
    w.tiles[24 * 100 + 96].foreground = 4992;
    let mut state = None;
    for command in before {
        let words: Vec<&str> = command.as_str().unwrap().split(' ').collect();
        match words[..] {
            ["tile", x, y, fg, _, flags] => {
                let tile = &mut w.tiles[y.parse::<usize>().unwrap() * 100 + x.parse::<usize>().unwrap()];
                (tile.foreground, tile.flags) = (fg.parse().unwrap(), flags.parse().unwrap());
            }
            // Character state arrives through the trace's own s0/s1 and parameter columns.
            ["raw", _] => state = Some(0),
            _ => panic!("unmapped fixture command {command}"),
        }
    }
    (w, state)
}

#[test]
fn controller_matches_every_recorded_native_update() {
    let path = std::env::var("NATIVE_TRACES").expect("path written by parity.py pack");
    let file: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let columns: Vec<&str> = file["columns"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    let (_, mut items, template) = super::tests::scene();
    let blank = items.records[0].clone();
    items.records.resize(8000, blank);
    let (mut failures, mut updates, mut cap_noise) = (vec![], 0, 0);
    for (name, trace) in file["traces"].as_object().unwrap() {
        let (world, state) = world_for(trace["before"].as_array().unwrap());
        // `start` holds only the sampled state. Rows have five input columns before it.
        let get = |row: &Value, key: &str, skip: usize| {
            let i = columns.iter().position(|c| *c == key).unwrap() - skip;
            row[i].as_f64().unwrap() as f32
        };
        let mut p = template.clone();
        let mut before = (&trace["start"], 5);
        for (i, row) in trace["rows"].as_array().unwrap().iter().enumerate() {
            let b = |key| get(before.0, key, before.1);
            let a = |key| get(row, key, 0);
            // Restart from the native state so every update is judged on its own.
            p.position = [b("x"), b("y")];
            p.velocity = [b("vx"), b("vy")];
            p.remainder = [b("rx"), b("ry")];
            p.grounded = b("ground") != 0.;
            p.air_jump = b("extra") != 0.;
            if state.is_some() {
                p.state = [b("s0") as u32, b("s1") as u32];
                p.movement = Some(MovementParameters {
                    acceleration: b("accel"), speed_limit: b("cap"), swim_limit: b("swim"), gravity: b("gravity"),
                });
            }
            let input = Input {
                left: a("left") != 0., right: a("right") != 0., jump: a("jump") != 0.,
                jump_pressed: a("pressed") != 0., ..Default::default()
            };
            p.step(input, &world, &items, a("dt") / 1000., Duration::ZERO).unwrap();
            updates += 1;
            let got = [p.position[0] + p.remainder[0], p.position[1] + p.remainder[1], p.velocity[0], p.velocity[1],
                p.grounded as u8 as f32, p.air_jump as u8 as f32];
            let want = [a("x") + a("rx"), a("y") + a("ry"), a("vx"), a("vy"), a("ground"), a("extra")];
            // Only obfuscated-scalar rounding is forgiven. Never widen this to pass a test.
            let tolerance = [0.004, 0.004, 0.01, 0.1, 0., 0.];
            // Native adds a fresh random key to the cap on each call. Rounding sometimes makes
            // a player already at the cap look slower, which skips that update's friction.
            let cap = if a("wet") != 0. { b("swim") } else { b("cap") };
            let steering = a("right") - a("left");
            if steering != 0. && [b("vx"), a("vx")].iter().all(|v| (v * steering - cap).abs() < 0.002)
                && (1..6).all(|n| n == 2 || (got[n] - want[n]).abs() <= tolerance[n]) {
                cap_noise += 1;
            } else if (0..6).any(|n| (got[n] - want[n]).abs() > tolerance[n]) {
                failures.push(format!("{name} update {i}: dt/left/right/jump/pressed {:?}\n  rust   {got:?}\n  native {want:?}", &row.as_array().unwrap()[..5]));
            }
            before = (row, 0);
        }
    }
    let total = failures.len();
    failures.truncate(20);
    assert!(updates > 0 && total == 0, "{total} of {updates} updates differ:\n{}", failures.join("\n"));
    assert!(cap_noise * 10 < updates, "{cap_noise} of {updates} updates blamed on cap rounding");
    eprintln!("{updates} native updates match, {cap_noise} of them skipping friction at the cap");
}
