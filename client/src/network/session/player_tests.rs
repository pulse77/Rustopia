//! Multiplayer application packet fixtures exercise the real session and renderer.
//! They do not claim live server interoperability or native runtime parity.
use super::*;

fn session() -> Session {
    let (world, items, _) = crate::avatar::tests::scene();
    let mut s = Session::new("Probe").unwrap();
    s.state = State::WorldLoaded;
    s.deadline = None;
    s.world = Some(world);
    s.items = Some(Arc::new(items));
    s
}

#[test]
fn targeted_killed_correction_and_unfreeze_restore_only_the_target_actor() {
    let mut s = session();
    spawn(&mut s, 1, true, 32.);
    spawn(&mut s, 2, false, 64.);
    rpc(&mut s, 1, 0, "OnSetFreezeState", Variant::UInt(2));
    rpc(&mut s, 1, 0, "OnKilled", Variant::UInt(0));
    assert!(s.avatars.actors[&1].dead);
    assert!(!s.avatars.actors[&2].dead);
    rpc(&mut s, 1, 0, "OnSetPos", Variant::Vec2([96., 98.]));
    assert!(s.avatars.actors[&1].dead);
    rpc(&mut s, 1, 0, "OnSetFreezeState", Variant::UInt(0));
    assert!(!s.avatars.actors[&1].dead);
    assert_eq!(s.avatars.actors[&1].position, [96., 98.]);
    movement(&mut s, 2, [64., 98.], [0., 0.], 0x100);
    assert!(s.avatars.actors[&2].dead);
    movement(&mut s, 2, [96., 98.], [0., 0.], 0x2004);
    assert!(!s.avatars.actors[&2].dead);
    assert_eq!(s.avatars.actors[&2].position, [96., 98.]);
}

#[test]
fn the_recorder_keeps_the_keys_of_a_planned_walk() {
    use crate::avatar::{Input, Script};
    let mut s = session();
    spawn(&mut s, 1, true, 32.);
    s.journal = Some(diagnostics::Journal::default());
    let right = Input { right: true, ..Input::default() };
    let jump = Input { right: true, jump: true, jump_pressed: true, ..Input::default() };
    let script = Script { dt: 0.015, inputs: vec![right, jump] };
    s.avatars.local_mut().unwrap().script = Some(script);
    s.step_players(Input::default(), 0.03, Duration::from_secs(1)).unwrap();
    s.step_players(Input::default(), 0.03, Duration::from_secs(2)).unwrap();
    let kept = s.journal.unwrap().entries.into_iter().map(|(at, action)| match action {
        diagnostics::GameAction::Input(input) => (at.as_millis(), input),
        other => panic!("{other:?}"),
    });
    assert_eq!(kept.collect::<Vec<_>>(), [(1000, right), (1015, jump), (2000, Input::default())]);
}

pub(super) fn rpc(s: &mut Session, target: i32, delay: i32, name: &str, value: Variant) {
    rpc_list(s, target, delay, name, vec![value]);
}

fn rpc_list(s: &mut Session, target: i32, delay: i32, name: &str, values: Vec<Variant>) {
    let mut extension = vec![1 + values.len() as u8];
    for (index, value) in std::iter::once(Variant::String(name.as_bytes().to_vec()))
        .chain(values)
        .enumerate()
    {
        extension.push(index as u8);
        match value {
            Variant::String(bytes) => {
                extension.push(2);
                extension.extend((bytes.len() as u32).to_le_bytes());
                extension.extend(bytes);
            }
            Variant::Vec2(v) => {
                extension.push(3);
                for f in v {
                    extension.extend(f.to_le_bytes());
                }
            }
            Variant::UInt(v) => {
                extension.push(5);
                extension.extend(v.to_le_bytes());
            }
            Variant::Float(v) => {
                extension.push(1);
                extension.extend(v.to_le_bytes());
            }
            _ => panic!("unsupported test variant"),
        }
    }
    let mut packet = vec![0; 60];
    packet[0] = 4;
    packet[4] = 1;
    packet[8..12].copy_from_slice(&target.to_le_bytes());
    packet[16] = 8;
    packet[24..28].copy_from_slice(&delay.to_le_bytes());
    packet[56..60].copy_from_slice(&(extension.len() as u32).to_le_bytes());
    packet.extend(extension);
    s.receive(&packet, s.clock).unwrap();
}

fn spawn(s: &mut Session, id: i32, local: bool, x: f32) {
    rpc(s, -1, 0, "OnSpawn", Variant::String(format!(
        "spawn|avatar\nnetID|{id}\nname|Player{id}\ntype|{}\ninvis|0\nmstate|0\nsmstate|0\nposXY|{x}|98\ncolrect|0|0|20|30\n",
        if local { "local" } else { "remote" }
    ).into_bytes()));
}

pub(super) fn movement(s: &mut Session, id: i32, position: [f32; 2], velocity: [f32; 2], flags: u32) {
    let mut packet = vec![0; 60];
    packet[0] = 4;
    packet[8..12].copy_from_slice(&id.to_le_bytes());
    packet[16..20].copy_from_slice(&flags.to_le_bytes());
    for (offset, value) in [
        (28, position[0]),
        (32, position[1]),
        (36, velocity[0]),
        (40, velocity[1]),
    ] {
        packet[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }
    s.receive(&packet, s.clock).unwrap();
}

fn remove(s: &mut Session, id: i32) {
    rpc(
        s,
        -1,
        0,
        "OnRemove",
        Variant::String(format!("netID|{id}\n").into_bytes()),
    );
}

#[test]
fn joining_players_move_independently_and_never_take_local_control() {
    let mut s = session();
    spawn(&mut s, 2, false, 72.); // An existing player can arrive before our local spawn.
    assert!(s.avatars.local().is_none());
    spawn(&mut s, 1, true, 32.);
    spawn(&mut s, 3, false, 112.);
    movement(&mut s, 2, [92., 98.], [100., 0.], 0x30);
    movement(&mut s, 3, [122., 78.], [50., -200.], 0x80);
    movement(&mut s, 1, [200., 0.], [500., 500.], 4);
    movement(&mut s, 99, [100., 0.], [0., 0.], 4); // Unknown ID is ignored.
    s.step_players(
        crate::avatar::Input::default(),
        0.,
        Duration::from_millis(100),
    )
    .unwrap();
    assert_eq!(s.avatars.local_id, Some(1));
    assert_eq!(s.avatars.local().unwrap().position, [32., 98.]);
    assert_eq!(s.avatars.actors[&2].position, [82., 98.]);
    assert_eq!(s.avatars.actors[&3].position, [117., 88.]);
    assert!(s.avatars.actors[&2].facing_left);
    assert!(s.avatars.actors[&2].grounded);
    assert!(!s.avatars.actors[&3].grounded);
    assert_eq!(
        s.avatars.actors[&2].pose.state,
        crate::avatar_animation::AnimationState::Walk
    );
    assert_eq!(
        s.avatars.actors[&3].pose.state,
        crate::avatar_animation::AnimationState::Air
    );
    assert_eq!(s.outgoing.len(), 1); // Only the local player has a packet sender.
    movement(&mut s, 2, [190., 98.], [0., 0.], 4 | 0x20);
    assert_eq!(s.avatars.actors[&2].position, [190., 98.]);
    remove(&mut s, 2);
    assert_eq!(s.avatars.actors.len(), 2);
    assert_eq!(s.avatars.local_id, Some(1));
}

#[test]
fn correction_name_and_visibility_apply_only_to_the_addressed_player() {
    let mut s = session();
    spawn(&mut s, 1, true, 32.);
    spawn(&mut s, 2, false, 72.);
    movement(&mut s, 2, [92., 98.], [100., 0.], 0x20);
    rpc(&mut s, 2, 0, "OnSetPos", Variant::Vec2([150., 40.]));
    rpc(
        &mut s,
        2,
        0,
        "OnNameChanged",
        Variant::String(b"`2Friend``".to_vec()),
    );
    rpc(&mut s, 2, 0, "OnInvis", Variant::UInt(1));
    s.step_players(
        crate::avatar::Input::default(),
        0.,
        Duration::from_millis(100),
    )
    .unwrap();
    assert_eq!(s.avatars.actors[&2].position, [150., 40.]);
    assert_eq!(s.avatars.actors[&2].velocity, [0.; 2]);
    assert_eq!(s.avatars.actors[&2].name, "`2Friend``");
    assert!(s.avatars.actors[&2].invisible);
    assert!(!s.avatars.local().unwrap().invisible);
    rpc(&mut s, 2, 0, "OnInvis", Variant::UInt(0));
    assert!(!s.avatars.actors[&2].invisible);
}

#[test]
fn leaving_replacement_and_world_changes_discard_old_player_callbacks() {
    let mut s = session();
    spawn(&mut s, 1, true, 32.);
    spawn(&mut s, 2, false, 72.);
    rpc(&mut s, 2, 100, "OnSetPos", Variant::Vec2([200., 0.]));
    rpc(
        &mut s,
        1,
        100,
        "OnNameChanged",
        Variant::String(b"LocalChanged".to_vec()),
    );
    remove(&mut s, 2);
    spawn(&mut s, 2, false, 80.);
    s.tick(Duration::from_millis(100)).unwrap();
    assert_eq!(s.avatars.actors[&2].position, [80., 98.]);
    assert_eq!(s.avatars.local().unwrap().name, "LocalChanged");
    rpc(&mut s, 2, 100, "OnInvis", Variant::UInt(1));
    spawn(&mut s, 2, false, 90.); // Replacement without an OnRemove also clears old callbacks.
    s.tick(Duration::from_millis(200)).unwrap();
    assert!(!s.avatars.actors[&2].invisible);
    rpc(&mut s, 1, 100, "OnSetPos", Variant::Vec2([200., 0.]));
    spawn(&mut s, 4, true, 32.);
    assert!(!s.avatars.actors.contains_key(&1));
    assert!(s.pending.is_empty());
    rpc(&mut s, 2, 100, "OnSetPos", Variant::Vec2([200., 0.]));
    s.leave_world().unwrap();
    assert!(s.avatars.actors.is_empty());
    assert!(s.pending.is_empty());
    s.disconnected();
    assert!(s.avatars.local().is_none());
}

#[test]
fn remote_avatar_pixels_appear_hide_and_disappear_without_moving_camera() {
    use crate::{
        render::{Canvas, Resources},
        world_view::WorldRenderer,
    };
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
    if !root.join("game/player_head.rttex").is_file() {
        return;
    }
    let res = Resources::load(&root).unwrap();
    let mut s = session();
    spawn(&mut s, 1, true, 32.);
    let mut renderer = WorldRenderer::default();
    renderer
        .load(
            s.world.as_ref().unwrap(),
            s.items.as_ref().unwrap(),
            &root,
            std::path::Path::new("target/missing-remote-cache"),
        )
        .unwrap();
    let mut hud = crate::world_hud::Hud::default();
    hud.console_open = false;
    hud.inventory_open = false;
    let draw = |s: &Session| {
        let mut c = Canvas::new(512, 384);
        renderer.draw_with_hud(
            &mut c,
            &res,
            s.world.as_ref().unwrap(),
            s.items.as_ref().unwrap(),
            &s.avatars,
            &s.inventory,
            &hud,
            &[],
        );
        c
    };
    let camera = WorldRenderer::camera(
        s.world.as_ref().unwrap(),
        s.items.as_ref().unwrap(),
        &s.avatars,
        [512., 384.],
    );
    let before = draw(&s);
    spawn(&mut s, 2, false, 110.);
    let joined = draw(&s);
    assert_ne!(before.pixels, joined.pixels);
    let after_camera = WorldRenderer::camera(
        s.world.as_ref().unwrap(),
        s.items.as_ref().unwrap(),
        &s.avatars,
        [512., 384.],
    );
    assert_eq!(camera.origin, after_camera.origin);
    rpc(&mut s, 2, 0, "OnInvis", Variant::UInt(1));
    assert_eq!(before.pixels, draw(&s).pixels);
    rpc(&mut s, 2, 0, "OnInvis", Variant::UInt(0));
    assert_eq!(joined.pixels, draw(&s).pixels);
    remove(&mut s, 2);
    assert_eq!(before.pixels, draw(&s).pixels);
    joined
        .write_png(std::path::Path::new("target/remote-player-join.png"))
        .unwrap();
}

fn laser_grid_session() -> Session {
    let (mut world, _, _) = crate::avatar::tests::scene();
    // Only (1,3), the tile under the default spawn centre, is a laser grid.
    world.tiles[25].foreground = crate::hazards::LASER_GRID;
    let mut s = Session::new("Probe").unwrap();
    s.state = State::WorldLoaded;
    s.deadline = None;
    s.world = Some(world);
    s.items = Some(Arc::new(crate::hazards::tests::database(
        u32::from(crate::hazards::LASER_GRID) + 1,
    )));
    s
}

fn respawn_requests(s: &mut Session) -> Vec<String> {
    let mut found = Vec::new();
    while let Some(packet) = s.outgoing.pop_front() {
        let text = String::from_utf8_lossy(&packet).into_owned();
        if text.contains("action|respawn_spike") {
            found.push(text);
        }
    }
    found
}

/// A Laser Grid has `action` 17, so it never reaches the contact dispatch in
/// `avatar.rs`. Its cycle, hot window and death report belong to the per-frame
/// tile-effect pass; see docs/research/hazards-research/laser-grid.md.
#[test]
fn laser_grid_hot_window_reports_the_tile_under_the_player() {
    let mut s = laser_grid_session();
    spawn(&mut s, 1, true, 32.);
    assert!(!s.avatars.actors[&1].dead);

    // First update arms the 3 s cycle and queues the state-change sound once.
    s.step_players(
        crate::avatar::Input::default(),
        0.,
        Duration::from_millis(1_000),
    )
    .unwrap();
    assert!(!s.avatars.actors[&1].dead);
    let sounds = s.take_tile_sounds();
    assert_eq!(sounds.len(), 1);
    assert_eq!(sounds[0].file, "audio/switch2.wav");
    assert_eq!(sounds[0].at, [32., 96.]);
    assert!(respawn_requests(&mut s).is_empty());

    // 1.5 s into the cycle the tile is 1.5 s from its deadline: hot.
    s.step_players(
        crate::avatar::Input::default(),
        0.,
        Duration::from_millis(2_500),
    )
    .unwrap();
    let local = &s.avatars.actors[&1];
    assert!(local.dead);
    assert_eq!(local.freeze_state, 2);
    let requests = respawn_requests(&mut s);
    assert_eq!(requests.len(), 1, "one death report");
    assert!(requests[0].contains("tileX|1"), "{}", requests[0]);
    assert!(requests[0].contains("tileY|3"), "{}", requests[0]);

    // A hot tile that is not overlapped never kills, even in the same window.
    let mut s = laser_grid_session();
    spawn(&mut s, 1, true, 32.);
    s.step_players(
        crate::avatar::Input::default(),
        0.,
        Duration::from_millis(1_000),
    )
    .unwrap();
    s.avatars.actors.get_mut(&1).unwrap().position = [200., 98.];
    s.step_players(
        crate::avatar::Input::default(),
        0.,
        Duration::from_millis(2_500),
    )
    .unwrap();
    assert!(!s.avatars.actors[&1].dead);
    assert!(respawn_requests(&mut s).is_empty());
}

#[test]
fn modern_callbacks_run_at_once_only_for_delay_minus_one() {
    // 5.63 packet 1 (0x1405659ca): delay -1 calls directly; delay 0 is queued for the
    // message manager, which this client runs in tick after the received packets.
    let mut s = Session::with_options(
        "Probe",
        None,
        ConnectionOptions { profile: crate::protocol::ProtocolVersion::Modern562, ..Default::default() },
    )
    .unwrap();
    let fresh = session();
    s.state = State::WorldLoaded;
    s.deadline = None;
    s.world = fresh.world;
    s.items = fresh.items;
    spawn(&mut s, 1, false, 32.);
    assert!(s.avatars.actors.is_empty());
    s.tick(s.clock).unwrap();
    assert!(s.avatars.actors.contains_key(&1));
    rpc(&mut s, 1, -1, "OnSetPos", Variant::Vec2([96., 98.]));
    assert_eq!(s.avatars.actors[&1].position, [96., 98.]);
}

#[test]
fn setup_avatar_callbacks_store_their_state() {
    let mut s = session();
    spawn(&mut s, 1, true, 32.);
    spawn(&mut s, 2, false, 64.);
    rpc(&mut s, 2, 0, "OnDisguiseChanged", Variant::UInt(2));
    rpc(&mut s, 2, 0, "OnSuperSupportState", Variant::UInt(1));
    rpc(&mut s, 2, 0, "OnSetSpikeCheck", Variant::UInt(3));
    rpc(&mut s, 2, 0, "OnRaceStart", Variant::UInt(0));
    rpc(&mut s, 2, 0, "OnChangeDeathAnim", Variant::UInt(5));
    rpc(&mut s, 2, 0, "OnWepSfx", Variant::String(b"audio/zap.wav".to_vec()));
    rpc(&mut s, 2, 0, "OnSetFreezeState", Variant::UInt(7));
    let p = &s.avatars.actors[&2];
    assert_eq!(p.extra.disguise, 2);
    assert_ne!(p.state[0] & 0x1000000, 0);
    assert_eq!((p.extra.spike_check, p.extra.death_anim), (3, 5));
    assert_eq!(p.extra.weapon_sfx[0], "audio/zap.wav");
    assert!(p.race_start.is_some() && p.frozen);
    // UpdateOwnedDeathAnim 140b91640: animation 5 needs bit 4 of the owned mask.
    rpc(&mut s, 2, 0, "UpdateOwnedDeathAnim", Variant::UInt(0x10));
    assert_eq!(s.avatars.actors[&2].extra.death_anim, 5);
    rpc(&mut s, 2, 0, "UpdateOwnedDeathAnim", Variant::UInt(0x0f));
    assert_eq!(s.avatars.actors[&2].extra.death_anim, 0);
    let p = &s.avatars.actors[&2];
    rpc(&mut s, 2, 0, "OnKilled", Variant::UInt(0));
    let p = &s.avatars.actors[&2];
    assert!(p.race_start.is_none());
    assert_eq!(p.extra.spike_check, 0);
    rpc(&mut s, 2, 0, "OnSuperSupportState", Variant::UInt(0));
    assert_eq!(s.avatars.actors[&2].state[0] & 0x1000000, 0);
}

#[test]
fn paintballs_tint_the_skin_for_a_minute_and_markers_swing() {
    // 5.43 OnAvatarBePaintBalled 140b78e90 and AvatarRenderer::CalcColors 140a6d3a0.
    let mut s = session();
    spawn(&mut s, 1, true, 32.);
    spawn(&mut s, 2, false, 64.);
    let mut extension = vec![3];
    for (index, (kind, bytes)) in [
        (2u8, {
            let mut b = (21u32).to_le_bytes().to_vec();
            b.extend(b"OnAvatarBePaintBalled");
            b
        }),
        (5, 0xd96u32.to_le_bytes().to_vec()),
        (9, 2i32.to_le_bytes().to_vec()),
    ]
    .into_iter()
    .enumerate()
    {
        extension.extend([index as u8, kind]);
        extension.extend(bytes);
    }
    let mut packet = vec![0; 60];
    packet[0] = 4;
    packet[4] = 1;
    packet[8..12].copy_from_slice(&1i32.to_le_bytes());
    packet[16] = 8;
    packet[56..60].copy_from_slice(&(extension.len() as u32).to_le_bytes());
    packet.extend(extension);
    s.avatars.actors.get_mut(&2).unwrap().extra.punch_type = 115;
    s.receive(&packet, s.clock).unwrap();
    let painted = &s.avatars.actors[&1];
    assert_eq!(painted.extra.painted_color, 0x171befff);
    // The tint needs state flag 0x2000000.
    assert_eq!(painted.paint_tint(), None);
    let p = s.avatars.actors.get_mut(&1).unwrap();
    p.state[1] |= 0x200_0000;
    assert_eq!(p.paint_tint(), Some(0x171befff));
    p.pose.clock += 60_001;
    assert_eq!(p.paint_tint(), None, "it wears off after 60 s");
    assert!(s.avatars.actors[&2].pose.interaction.is_some(), "the marker shooter swings");
}

#[test]
fn role_icon_and_skin_changes_are_kept_per_avatar() {
    // 5.43 OnChangeRoleIcon 140b79860 reads the float field; OnChangeRoleSkin 140b79950.
    let mut s = session();
    s.profile = crate::protocol::ProtocolVersion::Modern562;
    spawn(&mut s, 1, true, 32.);
    s.tick(s.clock).unwrap();
    rpc(&mut s, 1, -1, "OnChangeRoleSkin", Variant::UInt(4));
    rpc(&mut s, 1, -1, "OnChangeRoleIcon", Variant::UInt(3));
    let detail = &s.social.details[&1];
    assert_eq!((detail.role_skin, detail.role_icon), (Some(4), Some(3)));
}

#[test]
fn plasma_globe_hour_requests_are_answered_and_style_callbacks_kept() {
    // 5.63 140510f20 -> 14056aa30; 5.43 OnChangeAirBalloonStyle 140b794f0,
    // OnFashionShowUpdate 140b7a4f0, OnTeaSoakedUpdate 140b7eab0.
    let mut s = session();
    s.profile = crate::protocol::ProtocolVersion::Modern562;
    spawn(&mut s, 1, true, 32.);
    s.tick(s.clock).unwrap();
    while s.take_outgoing().is_some() {}
    rpc(&mut s, 1, -1, "OnRequestPlasmaGlobeHeartLocalHour", Variant::UInt(0));
    let reply = s.take_outgoing().expect("hour reply");
    let text = String::from_utf8_lossy(&reply[4..]).trim_end_matches('\0').to_string();
    let hour = text
        .strip_prefix("action|PlasmaGlobeHeartLocalHour\nlocalHour|")
        .and_then(|rest| rest.strip_suffix('\n'))
        .and_then(|h| h.parse::<u32>().ok())
        .expect(&text);
    assert!(hour < 24);
    rpc(&mut s, 1, -1, "OnChangeAirBalloonStyle", Variant::UInt(2));
    rpc(&mut s, 1, -1, "OnFashionShowUpdate", Variant::UInt(1));
    rpc(&mut s, 1, -1, "OnTeaSoakedUpdate", Variant::UInt(0));
    let detail = &s.social.details[&1];
    assert_eq!(detail.air_balloon_style, Some(2));
    assert!(detail.in_fashion_show && detail.tea_soaked);
    // CernuousMaskRenderObjectVars::Set 140af1770: a particle past WINTER (4) makes the
    // aura SUMMER (2) and is itself kept raw.
    rpc_list(&mut s, 1, -1, "OnCernuousMask", vec![Variant::UInt(3), Variant::UInt(7)]);
    rpc_list(&mut s, 1, -1, "OnBannerBandolier", vec![Variant::UInt(5), Variant::UInt(2)]);
    let detail = &s.social.details[&1];
    assert_eq!(detail.cosmetics["CernuousMask"], [2, 7]);
    assert_eq!(detail.cosmetics["BannerBandolier"], [5, 2]);
    // OnDaylightDragon 140b79fc0 only applies a changed index; extras need slot 3 == 1.
    let dragon = |i, a| vec![Variant::UInt(i), Variant::UInt(1), Variant::UInt(0), Variant::UInt(a)];
    rpc_list(&mut s, 1, -1, "OnDaylightDragon", dragon(3, 9));
    rpc_list(&mut s, 1, -1, "OnDaylightDragon", {
        let mut v = dragon(3, 0);
        v[2] = Variant::UInt(1);
        v
    });
    assert_eq!(s.social.details[&1].daylight_dragon, Some((3, true, false, 0, 0, -1)));
}

#[test]
fn a_bomb_within_one_tile_kills_the_local_avatar_and_explodes_there() {
    // 5.43 CheckBombDetonation 140b71850 (5.63 1405047d0).
    let mut s = session();
    s.profile = crate::protocol::ProtocolVersion::Modern562;
    spawn(&mut s, 1, true, 32.);
    spawn(&mut s, 2, false, 32.);
    s.tick(s.clock).unwrap();
    let local = &s.avatars.actors[&1];
    let [cx, cy] = local.center_point();
    let (tx, ty) = ((cx / 32.) as u32, (cy / 32.) as u32);
    // A remote avatar ignores the bomb.
    rpc_list(&mut s, 2, -1, "BombDetonated", vec![Variant::UInt(tx), Variant::UInt(ty)]);
    assert!(!s.avatars.actors[&2].dead && s.positioned_sounds.is_empty());
    // Two tiles away: only the explosion sound.
    rpc_list(&mut s, 1, -1, "BombDetonated", vec![Variant::UInt(tx + 2), Variant::UInt(ty)]);
    assert!(!s.avatars.actors[&1].dead);
    let sound = s.positioned_sounds.pop_front().unwrap();
    assert_eq!(sound.file, "audio/explode.wav");
    assert_eq!(sound.at, [(tx + 2) as f32 * 32. + 16., ty as f32 * 32. + 16.]);
    // One tile diagonally: OnTouchedDeadly for the tile underfoot.
    rpc_list(&mut s, 1, -1, "BombDetonated", vec![Variant::UInt(tx + 1), Variant::UInt(ty + 1)]);
    let local = s.avatars.actors.get_mut(&1).unwrap();
    assert!(local.dead);
    assert_eq!(local.contact_death, Some([tx as i32, ty as i32]));
}

#[test]
fn camera_zoom_starts_at_half_the_best_zoom_and_eases_with_smoothstep() {
    // 5.43 OnZoomCamera 140bc6090; Variant::Interpolate 14129af20 INTERPOLATE_SMOOTHSTEP.
    let mut s = session();
    s.profile = crate::protocol::ProtocolVersion::Modern562;
    spawn(&mut s, 1, true, 32.);
    s.tick(s.clock).unwrap();
    s.avatars.zoom = 0.5;
    let start = s.clock;
    rpc_list(&mut s, -1, -1, "OnZoomCamera", vec![Variant::Float(4.), Variant::UInt(1000)]);
    assert_eq!(s.avatars.zoom, 1.);
    s.tick(start + std::time::Duration::from_millis(250)).unwrap();
    assert!((s.avatars.zoom - 1.46875).abs() < 1e-4, "{}", s.avatars.zoom);
    s.tick(start + std::time::Duration::from_millis(1000)).unwrap();
    assert_eq!(s.avatars.zoom, 4.);
}

#[test]
fn set_position_packet_moves_unfreezes_zooms_and_plays_the_door_sound() {
    // 5.63 ProcessTankUpdatePacket case 29 (140564636).
    let mut s = session();
    s.profile = crate::protocol::ProtocolVersion::Modern562;
    spawn(&mut s, 1, true, 32.);
    s.tick(s.clock).unwrap();
    s.avatars.local_mut().unwrap().set_freeze_state(2);
    s.avatars.zoom = 1.;
    for (parm, sound) in [(0, "audio/door_open.wav"), (1, "audio/teleport.wav")] {
        s.positioned_sounds.clear();
        let mut packet = vec![0; 60];
        packet[0] = 4;
        packet[4] = 29;
        packet[8..12].copy_from_slice(&1i32.to_le_bytes());
        packet[24..28].copy_from_slice(&(parm as i32).to_le_bytes());
        packet[28..32].copy_from_slice(&96f32.to_le_bytes());
        packet[32..36].copy_from_slice(&128f32.to_le_bytes());
        s.receive(&packet, s.clock).unwrap();
        let player = s.avatars.local().unwrap();
        assert_eq!(player.position, [96., 128.]);
        assert_eq!(player.freeze_state, 0);
        let played = s.positioned_sounds.back().unwrap();
        assert_eq!((played.file.as_ref(), played.at), (sound, [96., 128.]));
    }
    // Best zoom 2, raised at once to half of it, then eased over 1000 ms.
    s.tick(s.clock + std::time::Duration::from_millis(1000)).unwrap();
    assert_eq!(s.avatars.zoom, 2.);
}
