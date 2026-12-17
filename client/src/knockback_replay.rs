// SPDX-License-Identifier: MIT
//! Replays Windows 2.994 traces of hurting, bouncing and deadly tiles
//! (docs/evidence/knockback-tiles) and of climbing (docs/evidence/action-gaps) through the Rust controller, one native update at a time.
use super::*;
use serde_json::Value;

/// Contact bits of the movement flags that 2.994 can report.
const CONTACT: u32 = 0x40 | 0x10000 | 0x8000 | 0x20000;

fn load(file: &str) -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/evidence").join(file);
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

fn world_for<'a>(commands: impl Iterator<Item = &'a Value>) -> World {
    let (mut w, _, _) = super::tests::scene();
    let empty = crate::world::Tile { foreground: 0, flags: 0, ..w.tiles[0].clone() };
    (w.width, w.height) = (100, 60);
    w.tiles = vec![empty; 6000];
    for tile in &mut w.tiles[2500..] {
        tile.foreground = 2;
    }
    w.environment = Some(crate::world::WorldEnvironment { fields: [0; 4], value: 0 });
    for command in commands {
        let words: Vec<&str> = command.as_str().unwrap().split(' ').collect();
        match words[..] {
            ["tile", x, y, fg, _, flags] => {
                let at = y.parse::<usize>().unwrap() * 100 + x.parse::<usize>().unwrap();
                (w.tiles[at].foreground, w.tiles[at].flags) = (fg.parse().unwrap(), flags.parse().unwrap());
            }
            ["cur", id] => w.environment.as_mut().unwrap().fields[2] = id.parse().unwrap(),
            // Character state is read from the trace's own columns.
            ["raw", _] => {}
            _ => panic!("unmapped fixture command {command}"),
        }
    }
    w
}

#[test]
fn contact_tiles_match_every_recorded_native_update() {
    let [updates, contacts, ..] = replay("knockback-tiles/native.json");
    assert!(std::env::var("TRACE").is_ok() || (updates > 6000 && contacts > 60));
}

#[test]
fn climbing_matches_every_recorded_native_update() {
    let [updates, _, climbs] = replay("action-gaps/native-movement.json");
    assert!(std::env::var("TRACE").is_ok() || (updates > 2500 && climbs > 400), "{updates} {climbs}");
}

/// Returns the updates compared, and those that reported a contact or held on to a wall.
fn replay(name: &str) -> [u32; 3] {
    let file = load(name);
    let none = vec![];
    let setup = file["setup"].as_array().unwrap_or(&none);
    let columns: Vec<&str> = file["columns"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    let (_, mut items, template) = super::tests::scene();
    let blank = items.records[0].clone();
    items.records.resize(14000, blank);
    for (id, v) in file["items"].as_object().unwrap() {
        let id: usize = id.parse().unwrap();
        let item = &mut items.records[id];
        let v: [u8; 3] = std::array::from_fn(|i| v[i].as_u64().unwrap() as u8);
        (item.id, item.action, item.collision_type) = (id as u32, v[0], v[1]);
        item.extension_v9 = Some(std::array::from_fn(|i| if i == 0 && v[2] != 0 { 0x8000 } else { 0 }));
    }
    // The catalog already calls Acid action 136, which the 2.994 executable does not know.
    items.records[726].action = 17;
    let only = std::env::var("TRACE").ok();
    let (mut failures, mut updates, mut contacts, mut climbs, mut cap_noise, mut long) = (vec![], 0, 0, 0, 0, 0);
    let mut counts = std::collections::BTreeMap::new();
    for (name, trace) in file["traces"].as_object().unwrap() {
        if only.as_ref().is_some_and(|o| !name.contains(o.as_str())) {
            continue;
        }
        let mut world = world_for(setup.iter().chain(trace["before"].as_array().unwrap()));
        // Rows start with five input columns; "left" is both a key and the facing state.
        let get = |row: &Value, key: &str, skip: usize| {
            row[columns.iter().rposition(|c| *c == key).unwrap() - skip].as_f64().unwrap() as f32
        };
        let mut p = template.clone();
        for (slot, id) in trace["worn"].as_array().unwrap_or(&none).iter().enumerate() {
            p.clothing[slot] = id.as_u64().unwrap() as u16;
        }
        let mut before = (&trace["start"], 5);
        for (i, row) in trace["rows"].as_array().unwrap().iter().enumerate() {
            let b = |key| get(before.0, key, before.1);
            let a = |key| get(row, key, 0);
            let on = |n: usize| row[n].as_u64().unwrap() != 0;
            if b("life") != 0. {
                break; // Dead avatars are frozen until the server answers.
            }
            assert_eq!(b("shown_vy"), b("vy"), "{name} {i}");
            if row[0].as_f64().unwrap() > 19. {
                // `step` splits such frames on purpose, so they say nothing about contact.
                long += 1;
                before = (row, 0);
                continue;
            }
            p.position = [b("x"), b("y")];
            p.velocity = [b("vx"), b("vy")];
            p.remainder = [b("rx"), b("ry")];
            p.grounded = b("ground") != 0.;
            p.air_jump = b("extra") != 0.;
            p.facing_left = b("left") != 0.;
            p.footing.slick = b("slick") != 0.;
            p.footing.sticky = b("sticky") != 0.;
            p.hurt_control = b("hurt") != 0.;
            p.jelly = if b("jelly") != 0. { b("jelly_pull") } else { 0. };
            p.state = [b("s0") as u32, b("s1") as u32];
            p.movement = Some(MovementParameters {
                acceleration: b("accel"), speed_limit: b("cap"), swim_limit: b("swim"), gravity: b("gravity"),
            });
            p.jump_dropped = on(3) && b("held") == 0.;
            p.pending_flags = 0;
            let input = Input { left: on(1), right: on(2), jump: on(3), jump_pressed: on(4) };
            p.step(input, &world, &items, row[0].as_f64().unwrap() as f32 / 1000., Duration::ZERO).unwrap();
            updates += 1;
            for (at, id) in std::mem::take(&mut p.springs) {
                if id == u32::from(STEAM_LAUNCHER) {
                    world.tiles[at[1] as usize * 100 + at[0] as usize].flags &= !0x40;
                }
            }
            let jelly = |on: f32, pull: f32| if on != 0. { pull } else { 0. };
            let got = [p.position[0] + p.remainder[0], p.position[1] + p.remainder[1], p.velocity[0], p.velocity[1],
                p.jelly, p.grounded.into(), p.hurt_control.into(), p.footing.slick.into(),
                (input.jump && !p.jump_dropped).into(), p.facing_left.into(), p.dead.into()];
            let want = [a("x") + a("rx"), a("y") + a("ry"), a("vx"), a("vy"), jelly(a("jelly"), a("jelly_pull")),
                a("ground"), a("hurt"), a("slick"), a("held"), a("left"), (a("life") == 2.).into()];
            // Native scalars are stored against a random key; only that rounding is forgiven.
            let tolerance = [0.004, 0.004, 0.01, 0.1, 0.001, 0., 0., 0., 0., 0., 0.];
            let raised = a("flags") as u32 & !(b("flags") as u32) & CONTACT;
            contacts += u32::from(raised != 0);
            // A climber is supported inside a climbing tile with no floor below.
            let centre = |x: f32, y: f32| world.tiles.get((y / 32.) as usize * 100 + (x / 32.) as usize);
            let tile = centre(a("x") + 10., a("y") + 15.).map_or(0, |t| t.foreground);
            let floor = centre(a("x") + 10., a("y") + 34.).map_or(0, |t| t.foreground);
            climbs += u32::from(a("ground") != 0. && floor != 2 && items.records[tile as usize].action == 145);
            let steering = f32::from(on(2)) - f32::from(on(1));
            let mut differs: Vec<usize> = (0..11).filter(|&n| (got[n] - want[n]).abs() > tolerance[n]).collect();
            // Native re-encodes the cap with a random key on every call, so a player exactly at
            // the cap either keeps that speed or loses one update of friction.
            let cap = if b("s0") as u32 & 1 != 0 { 330. } else { b("cap") };
            let slowed = cap - 1.2 * row[0].as_f64().unwrap() as f32;
            if steering != 0. && differs.iter().all(|n| matches!(n, 0 | 2))
                && (b("vx") * steering - cap).abs() < 0.002
                && [cap, slowed].iter().any(|v| (a("vx") * steering - v).abs() < 0.002) {
                cap_noise += u32::from(!differs.is_empty());
                differs.clear();
            }
            if !differs.is_empty() || p.pending_flags & raised != raised {
                let n = counts.entry(name.clone()).or_insert(0);
                *n += 1;
                if *n <= 2 {
                    failures.push(format!("{name} update {i}: {:?}\n  from   {}\n  rust   {got:?} {:x}\n  native {want:?} {raised:x}",
                        &row.as_array().unwrap()[..5], before.0, p.pending_flags));
                }
            }
            p.dead = false;
            p.frozen = false;
            p.freeze_state = 0;
            before = (row, 0);
        }
    }
    eprintln!("{name}: {updates} native updates replayed, {contacts} reporting a contact, {climbs} climbing, {cap_noise} with cap rounding, {long} long frames skipped");
    failures.truncate(30);
    assert!(failures.is_empty(), "{counts:?} of {updates} updates differ:\n{}", failures.join("\n"));
    assert!(only.is_some() || (cap_noise * 100 < updates && long * 50 < updates));
    [updates, contacts, climbs]
}
