// SPDX-License-Identifier: MIT
//! Replays frame-exact Windows 2.994 trajectories (docs/evidence/parity-2994) through
//! the Rust controller: same start state, inputs and frame times, compared every update.
use super::*;
use serde_json::Value;

/// Applies the fixture's `tile x y fg bg flags` and `cur id` commands.
fn apply(w: &mut World, commands: &Value) {
    for command in commands.as_array().unwrap() {
        let words: Vec<&str> = command.as_str().unwrap().split(' ').collect();
        match words[..] {
            ["pos", ..] => {}
            ["cur", id] => w.environment.as_mut().unwrap().fields[2] = id.parse().unwrap(),
            ["tile", x, y, fg, bg, flags] => {
                let at = y.parse::<usize>().unwrap() * 100 + x.parse::<usize>().unwrap();
                let tile = &mut w.tiles[at];
                tile.foreground = fg.parse().unwrap();
                tile.background = bg.parse().unwrap();
                tile.flags = flags.parse().unwrap();
            }
            _ => panic!("unmapped fixture command {command}"),
        }
    }
}

#[test]
fn controller_matches_every_recorded_native_update() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../docs/evidence/parity-2994/native-trajectories.json");
    let traces: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let (mut base, mut items, template) = super::tests::scene();
    let blank = items.records[0].clone();
    items.records.resize(17000, blank);
    for (id, v) in traces["items"].as_object().unwrap() {
        let item = &mut items.records[id.parse::<usize>().unwrap()];
        item.action = v[0].as_u64().unwrap() as u8;
        item.collision_type = v[1].as_u64().unwrap() as u8;
    }
    let empty = crate::world::Tile { foreground: 0, flags: 0, ..base.tiles[0].clone() };
    (base.width, base.height) = (100, 60);
    base.tiles = vec![empty; 6000];
    for tile in &mut base.tiles[2500..] {
        tile.foreground = 2;
    }
    base.environment = Some(crate::world::WorldEnvironment { fields: [0; 4], value: 0 });
    apply(&mut base, &traces["setup"]);
    let only = std::env::var("TRACE").ok();
    let (mut failures, mut updates, mut cap_rounding) = (vec![], 0, 0);
    let mut counts = std::collections::BTreeMap::new();
    for (name, trace) in traces["traces"].as_object().unwrap() {
        if only.as_ref().is_some_and(|o| !name.contains(o.as_str())) {
            continue;
        }
        let mut world = base.clone();
        apply(&mut world, &trace["before"]);
        let f = |v: &Value, i: usize| v[i].as_f64().unwrap() as f32;
        let mut p = template.clone();
        let state = [0, 1].map(|i| trace["state"][i].as_u64().unwrap() as u32);
        let m = &trace["params"];
        p.state = state;
        p.movement = Some(MovementParameters {
            acceleration: f(m, 0), speed_limit: f(m, 1), swim_limit: f(m, 2), gravity: f(m, 3),
        });
        p.clothing = std::array::from_fn(|i| trace["worn"][i].as_u64().unwrap() as u16);
        let mut before: [f32; 12] = std::array::from_fn(|i| f(&trace["start"], i));
        for (i, row) in trace["rows"].as_array().unwrap().iter().enumerate() {
            // Restart from the native state so every update is judged on its own.
            p.position = [before[0], before[1]];
            p.velocity = [before[2], before[3]];
            p.remainder = [before[4], before[5]];
            p.grounded = before[6] != 0.;
            p.air_jump = before[8] != 0.;
            p.footing.slick = before[9] != 0.;
            p.footing.sticky = before[10] != 0.;
            p.pending_flags = 0;
            let on = |n: usize| row[n].as_u64().unwrap() != 0;
            p.step(
                Input { left: on(1), right: on(2), jump: on(3), jump_pressed: on(4), ..Default::default() },
                &world, &items, f(row, 0) / 1000., Duration::ZERO,
            ).unwrap();
            updates += 1;
            let after: [f32; 12] = std::array::from_fn(|n| f(row, n + 6));
            let got = [p.position[0] + p.remainder[0], p.position[1] + p.remainder[1], p.velocity[0],
                p.velocity[1], p.grounded as u8 as f32, p.air_jump as u8 as f32];
            let want = [after[0] + after[4], after[1] + after[5], after[2], after[3], after[6], after[8]];
            // Native scalars are stored against a random per-process key, so 0.3 was
            // 0.2998 in this capture. The tolerance covers that rounding and nothing more.
            let tolerance = [0.004, 0.004, 0.01, 0.1, 0., 0.];
            // Native re-encodes the speed cap with a new random key on every call. Its rounding
            // sometimes lands just above the current speed, which skips that frame's friction.
            let mut differs = [0, 1, 2, 3, 4, 5].map(|n| (got[n] - want[n]).abs() > tolerance[n]);
            let friction = 1.2 * f(row, 0);
            if before[2].abs() > 50.
                && (want[2] - before[2]).abs() < 0.01
                && (got[2] - before[2] * (1. - friction / before[2].abs())).abs() < 0.01
            {
                cap_rounding += 1;
                (differs[0], differs[2]) = (false, false);
            }
            if differs.contains(&true) && { let n = counts.entry(name.clone()).or_insert(0); *n += 1; *n <= 2 } {
                failures.push(format!("{name} update {i}: dt/left/right/jump/press {:?} from {before:?}\n  rust   {got:?}\n  native {want:?}", &row.as_array().unwrap()[..5]));
            }
            before = after;
        }
    }
    eprintln!("{updates} native updates replayed, {cap_rounding} with cap rounding");
    let shown = failures.len().min(40);
    let total = format!("{counts:?}");
    failures.truncate(shown);
    assert!(cap_rounding * 100 < updates, "{cap_rounding} skipped friction frames");
    assert!(updates > 0 && failures.is_empty(), "{total} of {updates} updates differ:\n{}", failures.join("\n"));
}

/// Draws a fixture command list exactly as the native client shows it: 1024x768, zoom 2,
/// camera on the player. `SCENE` is the command file; `WX=1,2` repeats it per weather.
/// `POSE` is a file written by swim-animation/frames.py or emote-animation/frames.py and poses
/// the avatar. `OUT` names the picture.
#[test]
#[ignore = "requires the supplied game installation"]
fn parity_scene() {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let root = repo.join("gameFiles/Growtopia v2-994");
    let db = ItemDatabase::parse_offline(&std::fs::read(root.join("items.dat")).unwrap()).unwrap();
    let res = crate::render::Resources::load(&root).unwrap();
    let text = std::fs::read_to_string(std::env::var("SCENE").unwrap()).unwrap();
    let commands: Value = text.lines().collect::<Vec<_>>().into();
    let traces: Value =
        serde_json::from_str(include_str!("../../docs/evidence/parity-2994/native-trajectories.json")).unwrap();
    let (mut w, _, mut p) = super::tests::scene();
    let empty = crate::world::Tile { foreground: 0, flags: 0, ..w.tiles[0].clone() };
    (w.width, w.height) = (100, 60);
    w.tiles = vec![empty; 6000];
    for tile in &mut w.tiles[2500..] {
        tile.foreground = 2;
    }
    w.environment = Some(crate::world::WorldEnvironment { fields: [0; 4], value: 0 });
    apply(&mut w, &traces["setup"]);
    apply(&mut w, &commands);
    p.position = [1600., 770.];
    let mut emotes = Vec::new();
    if let Ok(path) = std::env::var("POSE") {
        let v: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        let f = |key: &str| v[key].as_f64().unwrap() as f32;
        p.position = [f("x"), f("y")];
        p.grounded = f("grounded") != 0.;
        p.pose.bob = [f("a"), f("b")];
        p.pose.angles = [f("ra"), f("rb")];
        p.pose.body_frame = f("face") as u8;
        if v.get("particles").is_some() {
            emotes = p.pose.load_native(&v);
            p.facing_left = f("left") != 0.;
        }
    }
    let mut players = Players::default();
    players.zoom = 2.;
    players.local_id = Some(1);
    players.actors.insert(1, p);
    players.effects.set_emotes(emotes);
    let mut hud = crate::world_hud::Hud::default();
    (hud.inventory_y, hud.console_y) = (1004., 527.);
    if std::env::var("WX").is_ok() {
        // Uncover the sky: hide the panels but keep the camera between the same edges.
        (hud.console_open, hud.inventory_y) = (false, 1531.);
    }
    let ids = std::env::var("WX").unwrap_or_default();
    for id in ids.split(',') {
        if let Ok(id) = id.parse() {
            w.environment.as_mut().unwrap().fields[2] = id;
        }
        let mut renderer = crate::world_view::WorldRenderer::default();
        renderer.load(&w, &db, &root, &root.join("cache")).unwrap();
        let size = [1024., 768.];
        let camera = crate::world_view::WorldRenderer::camera_with_hud(&w, &db, &players, size, &hud);
        for _ in 0..480 {
            renderer.advance_sky(1. / 60., 1., &w, &camera, size);
        }
        let mut c = crate::render::Canvas::new(1024, 768);
        renderer.draw_with_hud(&mut c, &res, &w, &db, &players, &Default::default(), &hud, &[]);
        let out = std::env::var("OUT").unwrap_or(format!("target/parity-scene{id}.png"));
        c.write_png(std::path::Path::new(&out)).unwrap();
    }
}
