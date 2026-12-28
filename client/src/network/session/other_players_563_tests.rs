// SPDX-License-Identifier: MIT
//! Another player as Windows 5.63 showed it, frame by frame, against ours: the same movement
//! packets in the same frames (docs/evidence/parity-563/others, tools/parity-563/scenarios/others.py).
use super::*;
use crate::{
    avatar::{
        Input, Movement,
        parity_563_replay::{items_for, world_for},
    },
    avatar_animation::AnimationState,
    emotes::Emote,
};
use serde_json::Value;

const PUPPET: i32 = 900_000;

fn spawn(s: &mut Session, id: i32, kind: &str, at: [f64; 2]) {
    let text = format!(
        "spawn|avatar\nnetID|{id}\nname|Player{id}\ntype|{kind}\ninvis|0\nmstate|0\nsmstate|0\nposXY|{}|{}\ncolrect|0|0|20|30\n",
        at[0], at[1]
    );
    super::player_tests::rpc(s, -1, -1, "OnSpawn", Variant::String(text.into_bytes()));
}

fn bytes(hex: &str) -> Vec<u8> {
    (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect()
}

/// The action byte of 5.63 for what our avatar does.
fn action(player: &crate::avatar::Player) -> f32 {
    match (&player.pose.interaction, player.pose.state) {
        (Some(hand), _) if hand.build => 9.,
        (Some(_), _) => 8.,
        (_, AnimationState::Idle) => 0.,
        (_, AnimationState::Walk) => 1.,
        (_, AnimationState::Air) => 3.,
        (_, AnimationState::Swim) => 19.,
        (_, AnimationState::Emote(Emote::WallHang)) => 25.,
        (_, state) => panic!("{state:?} was never recorded"),
    }
}

#[test]
fn another_player_looks_as_in_563() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/evidence/parity-563/others/players.json");
    let Ok(file) = std::fs::read(path) else { return };
    let file: Value = serde_json::from_slice(&file).unwrap();
    let items = Arc::new(items_for(&file));
    let only = std::env::var("TRACE").ok();
    let (mut report, mut frames) = (vec![], 0);
    for (name, trace) in file["traces"].as_object().unwrap() {
        if only.as_ref().is_some_and(|only| !name.contains(only.as_str())) {
            continue;
        }
        let columns: Vec<&str> = trace["columns"].as_array().unwrap().iter().map(|c| c.as_str().unwrap()).collect();
        let cell = |row: &Value, key: &str| row[columns.iter().position(|c| *c == key).unwrap()].as_f64().unwrap();
        let mut s = Session::new("Probe").unwrap();
        s.profile = ProtocolVersion::Modern562;
        s.state = State::WorldLoaded;
        s.deadline = None;
        s.world = Some(world_for(trace["scene"].as_array().unwrap(), &columns, &items));
        s.items = Some(items.clone());
        let rows = trace["rows"].as_array().unwrap();
        spawn(&mut s, 1, "local", [0, 1].map(|i| trace["pos"][i].as_f64().unwrap()));
        spawn(&mut s, PUPPET, "remote", [cell(&rows[0], "x"), cell(&rows[0], "y")]);
        let mut packets = trace["packets"].as_array().unwrap().iter();
        let mut last = cell(&rows[0], "received_at");
        let mut was_building = false;
        let mut counts = BTreeMap::<&str, (usize, String)>::new();
        for (i, row) in rows.iter().enumerate() {
            let a = |key: &str| cell(row, key) as f32;
            s.clock = Duration::from_millis(cell(row, "clock") as u64);
            if cell(row, "received_at") != last {
                last = cell(row, "received_at");
                // Everything up to the newest packet arrived in this frame.
                loop {
                    let packet = bytes(packets.next().expect("more packets than were sent").as_str().unwrap());
                    s.receive(&packet, s.clock).unwrap();
                    let m = Movement::read(&packet[4..]).unwrap();
                    let same = m.position == [a("packet_x"), a("packet_y")]
                        && m.velocity == [a("packet_vx"), a("packet_vy")]
                        && m.tile == [a("packet_tile_x") as i32, a("packet_tile_y") as i32];
                    if same {
                        break;
                    }
                }
            }
            s.view = Some(["view_left", "view_top", "view_right", "view_bottom"].map(a));
            // The pose of 5.63 runs on the plain time between two frames (1403da160 +0x2708). Ours
            // runs on the averaged time of the game clock, so the averaging is left out here.
            s.avatars.game_timer = Default::default();
            s.step_players(Input::default(), a("elapsed"), s.clock).unwrap();
            frames += 1;
            // The last frame of a build still shakes, but already shows the next action.
            let now_building = a("action") == 9.;
            let building = now_building || std::mem::replace(&mut was_building, now_building);
            let p = &s.avatars.actors[&PUPPET];
            let turn = |got: f32, want: f32| ((got - want + 180.).rem_euclid(360.) - 180.).abs();
            let off = |got: f32, want: f32, by: f32| (got - want).abs() > by;
            for (key, differs, got) in [
                ("x", off(p.position[0] + p.remainder[0], a("x") + a("rx"), 0.01), p.position[0]),
                ("y", off(p.position[1] + p.remainder[1], a("y") + a("ry"), 0.01), p.position[1]),
                ("vx", off(p.velocity[0], a("vx"), 0.01), p.velocity[0]),
                ("vy", off(p.velocity[1], a("vy"), 0.01), p.velocity[1]),
                ("ground", f32::from(p.grounded) != a("ground"), p.grounded.into()),
                ("facing_left", f32::from(p.facing_left) != a("facing_left"), p.facing_left.into()),
                ("action", action(p) != a("action"), action(p)),
                ("face", f32::from(p.pose.body_frame) != a("face"), p.pose.body_frame.into()),
                // A build shakes the arm and the feet at random.
                ("arm1", turn(p.pose.angles[0], a("arm1")) > if building { 45. } else { 0.1 }, p.pose.angles[0]),
                ("arm2", turn(p.pose.angles[1], a("arm2")) > 0.1, p.pose.angles[1]),
                ("foot1", !building && off(p.pose.bob[0], a("foot1"), 0.01), p.pose.bob[0]),
                ("foot2", !building && off(p.pose.bob[1], a("foot2"), 0.01), p.pose.bob[1]),
            ] {
                if differs {
                    let count = counts.entry(key).or_insert_with(|| (0, format!("frame {i}: ours {got}, 5.63 {}", a(key))));
                    count.0 += 1;
                }
            }
            if building {
                // Continue from the random pose that 5.63 ended up in.
                let pose = &mut s.avatars.actors.get_mut(&PUPPET).unwrap().pose;
                pose.angles[0] = a("arm1");
                pose.bob = [a("foot1"), a("foot2")];
                pose.targets = pose.bob;
            }
        }
        assert!(packets.next().is_none(), "{name}: packets were left over");
        report.extend(counts.iter().map(|(key, (n, first))| format!("{name} {key}: {n} frames differ, first {first}")));
    }
    assert!(report.is_empty(), "{frames} frames\n{}", report.join("\n"));
}
