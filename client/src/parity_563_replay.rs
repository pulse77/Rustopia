// SPDX-License-Identifier: MIT
//! Replays the packed Windows 5.63 traces in docs/evidence/parity-563 through the Rust
//! controller, one native update at a time. `tools/parity-563/FORMAT.md` has the format.
//! Passes while no trace is recorded. `TRACE=name` runs only the scenarios with that name.
use super::native_replay::{apply, blank_world};
use super::*;
use serde_json::Value;
use std::collections::BTreeSet;

/// Action and collision type of what the blank scene holds, from the installed 5.63 catalog.
const BLANK_ITEMS: [(usize, [u8; 2]); 3] = [(0, [17, 0]), (2, [17, 1]), (6, [13, 0])];

/// The blank scene with the scenario's server control lines.
pub(crate) fn world_for(scene: &[Value], columns: &[&str], items: &ItemDatabase) -> World {
    let mut world = blank_world();
    world.tiles[24 * 100 + 50].foreground = 6;
    let commands = scene.iter().filter_map(|line| {
        let text = line.as_str().unwrap();
        match text.split(' ').next().unwrap() {
            // Only the server knows where a door leads.
            "pos" | "give" | "door" | "wear" | "jumps" | "puppet" => None,
            // Character state is read from the trace's own columns.
            "raw" if columns.contains(&"s0") => None,
            "weather" => Some(Value::from(text.replacen("weather", "cur", 1))),
            // The extra data is read below.
            "tile" => Some(Value::from(text.split(' ').take(6).collect::<Vec<_>>().join(" "))),
            _ => Some(line.clone()),
        }
    });
    apply(&mut world, &Value::Array(commands.collect()));
    for line in scene {
        let ["tile", x, y, fg, bg, flags, hex] = line.as_str().unwrap().split(' ').collect::<Vec<_>>()[..] else {
            continue;
        };
        let mut wire = Vec::new();
        for value in [fg, bg, "0", flags] {
            wire.extend(value.parse::<u16>().unwrap().to_le_bytes());
        }
        wire.extend((0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()));
        let at = y.parse::<usize>().unwrap() * 100 + x.parse::<usize>().unwrap();
        let profile = crate::protocol::ProtocolVersion::Modern562;
        world.replace_tile_for_profile(at, &wire, items, Duration::ZERO, profile).unwrap();
    }
    world
}

/// What the controller reads about the items in the worlds. A file may name them as
/// `"items": {"ID": [action, collision, body part, traction, climbing]}`, where the last three
/// default to 0; the installed catalog knows the rest.
pub(crate) fn items_for(file: &Value) -> ItemDatabase {
    let traces = file["traces"].as_object().unwrap().values();
    let lines = traces.flat_map(|trace| trace["scene"].as_array().unwrap()).map(|line| line.as_str().unwrap());
    let used = lines.flat_map(|line| match line.split(' ').collect::<Vec<_>>()[..] {
        ["tile", _, _, id, ..] => vec![id],
        ["wear", ref worn @ ..] => worn.to_vec(),
        _ => vec![],
    });
    let mut known: BTreeMap<usize, [u8; 5]> =
        BLANK_ITEMS.map(|(id, [action, collision])| (id, [action, collision, 0, 0, 0])).into();
    for (id, v) in file["items"].as_object().into_iter().flatten() {
        known.insert(id.parse().unwrap(), [0, 1, 2, 3, 4].map(|i| v[i].as_u64().unwrap_or(0) as u8));
    }
    let missing: BTreeSet<usize> =
        used.map(|id| id.parse::<usize>().unwrap()).filter(|id| !known.contains_key(id)).collect();
    let mut items = if missing.is_empty() {
        let (_, mut items, _) = super::tests::scene();
        let blank = items.records[0].clone();
        items.records.resize(known.keys().max().unwrap() + 1, blank);
        items
    } else {
        let folder = std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from).unwrap_or_default();
        let bytes = std::fs::read(folder.join("Growtopia/cache/items.dat"));
        let bytes = bytes.unwrap_or_else(|_| panic!("no metadata for items {missing:?}: add them to the file"));
        let items = ItemDatabase::parse_offline(&bytes).unwrap();
        let entry = |id: &usize| {
            let i = &items.records[*id];
            let worn = format!(",{},{},{}", i.clothing_type, i.traction, u8::from(i.climbing));
            format!("\"{id}\":[{},{}{}]", i.action, i.collision_type, if i.action == 20 { &worn } else { "" })
        };
        let entries: Vec<_> = missing.iter().map(entry).collect();
        eprintln!("taken from the installed catalog: \"items\":{{{}}}", entries.join(","));
        items
    };
    for (id, [action, collision, part, traction, climbing]) in known {
        let item = &mut items.records[id];
        (item.id, item.action, item.collision_type) = (id as u32, action, collision);
        (item.clothing_type, item.traction, item.climbing) = (part, traction, climbing != 0);
    }
    items
}

/// All values, or None if one of them was not recorded.
fn all<const N: usize>(values: [Option<f32>; N]) -> Option<[f32; N]> {
    values.iter().all(Option::is_some).then(|| values.map(Option::unwrap))
}

#[test]
fn controller_matches_every_recorded_563_update() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/evidence/parity-563");
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    let mut paths: Vec<_> = entries.map(|entry| entry.unwrap().path()).collect();
    paths.retain(|path| path.extension().is_some_and(|e| e == "json"));
    paths.sort();
    let only = std::env::var("TRACE").ok();
    let (mut failures, mut counts) = (vec![], BTreeMap::new());
    let (mut updates, mut skipped, mut cap_noise) = (0, 0, 0);
    for path in paths {
        let file: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(file["format"], 1, "{}", path.display());
        let items = items_for(&file);
        let stem = path.file_stem().unwrap().to_string_lossy();
        for (scenario, trace) in file["traces"].as_object().unwrap() {
            let name = format!("{stem}/{scenario}");
            if only.as_ref().is_some_and(|o| !name.contains(o.as_str())) {
                continue;
            }
            let columns: Vec<&str> = trace["columns"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
            let world = world_for(trace["scene"].as_array().unwrap(), &columns, &items);
            // None for a column that this client does not have or could not read.
            let cell = |row: &Value, key: &str, skip: usize| -> Option<f32> {
                let index = columns.iter().position(|c| *c == key)?.checked_sub(skip)?;
                row[index].as_f64().map(|v| v as f32)
            };
            let (_, _, mut p) = super::tests::scene();
            for line in trace["scene"].as_array().unwrap() {
                match line.as_str().unwrap().split(' ').collect::<Vec<_>>()[..] {
                    ["wear", ref worn @ ..] => {
                        for id in worn.iter().map(|id| id.parse::<usize>().unwrap()) {
                            p.clothing[usize::from(items.records[id].clothing_type)] = id as u16;
                        }
                    }
                    ["jumps", flags] => p.apply_jump_flags(flags.parse().unwrap()),
                    _ => {}
                }
            }
            // `start` leaves out the five input columns.
            let mut before = (&trace["start"], 5);
            for (i, row) in trace["rows"].as_array().unwrap().iter().enumerate() {
                let (from, skip) = before;
                before = (row, 0);
                let b = |key: &str| cell(from, key, skip);
                let a = |key: &str| cell(row, key, 0);
                let state = all(["x", "y", "vx", "vy", "rx", "ry", "ground"].map(b));
                let input = all(["dt", "left", "right", "jump", "pressed"].map(a));
                let (Some([x, y, vx, vy, rx, ry, ground]), Some([dt, left, right, jump, pressed])) = (state, input)
                else {
                    skipped += 1;
                    continue;
                };
                // Restart from the native state so every update is judged on its own. What the
                // trace does not hold carries on from our own previous update.
                (p.position, p.velocity, p.remainder) = ([x, y], [vx, vy], [rx, ry]);
                p.grounded = ground != 0.;
                p.facing_left = b("facing_left").map_or(p.facing_left, |v| v != 0.);
                p.air_jump = b("extra").map_or(p.air_jump, |v| v != 0.);
                p.footing.slick = b("slick").map_or(p.footing.slick, |v| v != 0.);
                p.footing.sticky = b("sticky").map_or(p.footing.sticky, |v| v != 0.);
                p.hurt_control = b("hurt").map_or(p.hurt_control, |v| v != 0.);
                if let (Some(held), Some([jelly, pull])) = (b("held"), all(["jelly", "jelly_pull"].map(b))) {
                    // A bounce lets go of jump by itself.
                    p.jump_dropped = jump != 0. && held == 0.;
                    p.jelly = if jelly != 0. { pull } else { 0. };
                }
                if b("freeze").is_some_and(|v| v != 0.) || a("freeze") == Some(1.) {
                    // Dead or frozen until the server answers. State 1 comes from using a door,
                    // which is not part of the controller, and it stops the same update.
                    skipped += 1;
                    continue;
                }
                if let Some(state) = all(["s0", "s1"].map(b)) {
                    p.state = state.map(|v| v as u32);
                }
                if let Some([acceleration, speed_limit, swim_limit, gravity]) =
                    all(["accel", "cap", "swim", "gravity"].map(b))
                {
                    p.movement = Some(MovementParameters { acceleration, speed_limit, swim_limit, gravity });
                }
                p.pending_flags = 0;
                let input =
                    Input { left: left != 0., right: right != 0., jump: jump != 0., jump_pressed: pressed != 0. };
                p.step(input, &world, &items, dt / 1000., Duration::ZERO).unwrap();
                updates += 1;
                let sum = |keys: [&str; 2]| all(keys.map(a)).map(|[whole, rest]| whole + rest);
                // No wider than the 2.994 replay: only the rounding of native's stored scalars.
                let checks = [
                    ("x", p.position[0] + p.remainder[0], sum(["x", "rx"]), 0.004),
                    ("y", p.position[1] + p.remainder[1], sum(["y", "ry"]), 0.004),
                    ("vx", p.velocity[0], a("vx"), 0.01),
                    ("vy", p.velocity[1], a("vy"), 0.1),
                    ("ground", p.grounded.into(), a("ground"), 0.),
                    ("facing_left", p.facing_left.into(), a("facing_left"), 0.),
                    ("extra", p.air_jump.into(), a("extra"), 0.),
                    ("slick", p.footing.slick.into(), a("slick"), 0.),
                    ("sticky", p.footing.sticky.into(), a("sticky"), 0.),
                    ("hurt", p.hurt_control.into(), a("hurt"), 0.),
                    ("held", (jump != 0. && !p.jump_dropped).into(), a("held"), 0.),
                    ("freeze", p.freeze_state.into(), a("freeze"), 0.),
                ];
                // Native stores the speed limit against a new random key on every call. At exactly
                // that speed the rounding decides whether an update keeps it or loses one update
                // of friction (or the other way round).
                let slowing = 1.2 * dt;
                let at_cap = |v: f32, cap: f32| (v.abs() - cap).abs() < 0.01 || (v.abs() - cap + slowing).abs() < 0.01;
                let runs = p.clothing[4] == super::AUTORUN_FACE || p.clothing[3] == super::AUTORUN_FEET;
                let noisy = (left != right || runs)
                    && [1., SLINGSHOT_SCALE].iter().any(|scale| {
                        let cap = b("cap").unwrap_or(250.) * scale;
                        (vx.abs() - cap).abs() < 0.01
                            && a("vx").is_some_and(|v| at_cap(v, cap) && v * vx > 0.)
                            && at_cap(p.velocity[0], cap)
                    });
                let differs: Vec<String> = checks
                    .into_iter()
                    .filter(|(key, ..)| !noisy || !matches!(*key, "x" | "vx"))
                    .filter_map(|(key, got, want, tolerance)| {
                        let want = want.filter(|want| (got - want).abs() > tolerance)?;
                        Some(format!("{key} rust {got} native {want}"))
                    })
                    .collect();
                cap_noise += u32::from(noisy && (p.velocity[0] - a("vx").unwrap()).abs() > 0.01);
                if !differs.is_empty() {
                    let count = counts.entry(name.clone()).or_insert(0);
                    *count += 1;
                    if *count <= 2 {
                        let keys = &row.as_array().unwrap()[..5];
                        failures.push(format!(
                            "{name} update {i}: dt/left/right/jump/pressed {keys:?}\n  from {from}\n  {}",
                            differs.join("\n  ")
                        ));
                    }
                }
                p.springs.clear();
                (p.dead, p.frozen, p.freeze_state) = (false, false, 0);
            }
        }
    }
    eprintln!("{updates} native 5.63 updates replayed, {skipped} skipped for missing values or while dead, {cap_noise} with speed limit rounding");
    assert!(only.is_some() || cap_noise * 100 <= updates, "{cap_noise} of {updates} updates at the speed limit differ");
    failures.truncate(40);
    assert!(failures.is_empty(), "{counts:?} of {updates} updates differ:\n{}", failures.join("\n"));
    assert!(updates > 0 || skipped == 0, "no trace holds the state an update starts from");
}
