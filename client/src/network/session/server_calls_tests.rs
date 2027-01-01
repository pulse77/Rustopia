//! 5.63 server messages handled by `server_calls`: the packet-1 registry, packet
//! types 5/9/10/12, game packets 29/36-40, play_music/add_notification and
//! acceptance slots 5/6. See docs/research/5.43-audit/networking.md.
use super::server_calls::{self, Handling, MusicEvent, Scope};
use super::*;

fn session() -> Session {
    let (world, db, mut player) = crate::avatar::tests::scene();
    player.local = true;
    let mut s = Session::with_options(
        "Probe",
        None,
        ConnectionOptions { profile: ProtocolVersion::Modern562, ..Default::default() },
    )
    .unwrap();
    s.state = State::WorldLoaded;
    s.items = Some(Arc::new(db));
    s.world = Some(world);
    s.avatars.local_id = Some(1);
    s.avatars.actors.insert(1, player);
    s
}

fn call(name: &str) -> [Option<Variant>; 7] {
    let mut slots: [Option<Variant>; 7] = std::array::from_fn(|_| None);
    slots[0] = Some(Variant::String(name.as_bytes().to_vec()));
    slots
}

/// A type 4 game packet: header fields at payload offsets (+4 net ID, +0x14 delay/value,
/// +0x18/+0x1c floats) plus an optional extension.
fn game(subtype: u8, net_id: i32, value: i32, pos: [f32; 2], extension: &[u8]) -> Vec<u8> {
    let mut b = vec![0u8; 60];
    b[0] = 4;
    b[4] = subtype;
    b[8..12].copy_from_slice(&net_id.to_le_bytes());
    b[24..28].copy_from_slice(&value.to_le_bytes());
    b[28..32].copy_from_slice(&pos[0].to_le_bytes());
    b[32..36].copy_from_slice(&pos[1].to_le_bytes());
    if !extension.is_empty() {
        b[16..20].copy_from_slice(&8u32.to_le_bytes());
        b[56..60].copy_from_slice(&(extension.len() as u32).to_le_bytes());
        b.extend(extension);
    }
    b
}

fn drain(s: &mut Session) -> Vec<Vec<u8>> {
    std::iter::from_fn(|| s.take_outgoing()).collect()
}

#[test]
fn registry_lists_every_5_63_name_once_per_owner_with_consistent_handling() {
    let calls = server_calls::CALLS;
    assert_eq!(calls.len(), 219);
    assert_eq!(calls.iter().filter(|c| c.scope == Scope::Avatar).count(), 66);
    for (i, a) in calls.iter().enumerate() {
        assert!(calls[..i].iter().all(|b| b.name != a.name || b.owner != a.owner), "{}", a.name);
        // The first row decides; duplicates must agree.
        assert_eq!(server_calls::lookup(a.name.as_bytes()).unwrap().handling, a.handling, "{}", a.name);
        assert!((0x140001000..0x14151e000).contains(&a.handler), "{}", a.name);
    }
    // Bare-`ret` handlers (e.g. 0x14055a2f0 OnFriendOnlineID).
    for name in ["OnFriendOnlineID", "OnThrowToStartMenu", "OnWrongDetails", "InviteEnterFailed"] {
        assert_eq!(server_calls::lookup(name.as_bytes()).unwrap().handling, Handling::Empty);
    }
    // Names this client already handles elsewhere stay there.
    for name in ["OnSetPos", "OnDataConfig", "OnConsoleMessage", "OnSendToServer", "OnAddNotification"] {
        assert_eq!(server_calls::lookup(name.as_bytes()).unwrap().handling, Handling::Existing, "{name}");
    }
    // 5.43 names absent from 5.63 are not registered.
    for name in ["OnEventButtonsListSet", "OnInitNewWorld", "OnGemsCountChange", "OnAddLog"] {
        assert!(server_calls::lookup(name.as_bytes()).is_none(), "{name}");
    }
}

#[test]
fn a_super_duper_broadcast_is_logged_and_offers_a_visit() {
    let mut s = session();
    let mut broadcast = call("OnSDBroadcast");
    broadcast[1] = Some(Variant::String(b"Ada\nTEST\none\ntwo\nthree".to_vec()));
    broadcast[2] = Some(Variant::UInt(5));
    s.callback_for(-1, broadcast.clone()).unwrap();
    let lines: Vec<_> = s.console.iter().rev().take(4).rev().cloned().collect();
    assert_eq!(lines, [
        "`w** `2Super Duper Broadcast`` from `$Ada`` (in `$TEST``) ** :``",
        "`w**** `#one``", "`w**** `#two``", "`w**** `#three``",
    ]);
    let dialog = s.dialog.take().unwrap();
    assert_eq!((dialog.ok.as_str(), dialog.cancel.as_str()), ("GO!", "Cancel"));
    assert_eq!(dialog.response(), "action|dialog_return\ndialog_name|sdbrespond\nworldname|TEST|\n");
    // A jammed world only offers OK, and an open dialog is never replaced.
    broadcast[2] = Some(Variant::UInt(0));
    s.callback_for(-1, broadcast.clone()).unwrap();
    assert_eq!(s.dialog.as_ref().unwrap().ok, "");
    broadcast[2] = Some(Variant::UInt(5));
    s.callback_for(-1, broadcast).unwrap();
    assert_eq!(s.dialog.as_ref().unwrap().ok, "");
}
#[test]
fn the_swear_filter_covers_what_arrives_and_what_is_sent() {
    use crate::swear_filter::SwearFilter;
    let mut s = session();
    s.swear = SwearFilter::with(true, &["turnip"], &["YAM"]);
    let say = |s: &mut Session, name: &str, text: &str| {
        let mut slots = call(name);
        slots[1] = Some(Variant::String(text.as_bytes().to_vec()));
        s.callback_for(-1, slots).unwrap();
        s.console.back().unwrap().clone()
    };
    let has = |line: &str, word: &str| line.to_ascii_lowercase().contains(word);
    // The database only counts for chat, the patterns for every line.
    let line = say(&mut s, "OnConsoleMessage", "CP:0_PL:0_OID:_CT:[W]_ <Ada> turnip yam");
    assert!(!has(&line, "turnip") && !has(&line, "yam"), "{line}");
    let line = say(&mut s, "OnConsoleMessage", "a turnip yam");
    assert!(has(&line, "turnip") && !has(&line, "yam"), "{line}");
    let line = say(&mut s, "OnSDBroadcast", "Yam\nTEST\n\n\na turnip yam");
    assert!(!has(&line, "turnip") && !has(&line, "yam"), "{line}");
    assert!(s.console.iter().any(|line| line.contains("`$Yam``")));

    let mut bubble = call("OnTalkBubble");
    bubble[1] = Some(Variant::Int(1));
    bubble[2] = Some(Variant::String(b"a turnip yam".to_vec()));
    bubble[3] = Some(Variant::Int(0));
    s.callback_for(-1, bubble).unwrap();
    let text = &s.talk_bubbles.back().unwrap().text;
    assert!(has(text, "turnip") && !has(text, "yam"), "{text}");

    drain(&mut s);
    s.send_chat("good yam").unwrap();
    assert_eq!(drain(&mut s), vec![wire::text_packet(2, "action|input\n|text|good yam")]);
    s.send_chat("good turnip").unwrap();
    let sent = String::from_utf8_lossy(&drain(&mut s)[0]).into_owned();
    assert!(!sent.contains("turnip") && sent.contains("\n|[FT##]|1"), "{sent}");
    // Moderators are not checked.
    s.avatars.local_mut().unwrap().extra.is_mod = true;
    s.send_chat("good turnip").unwrap();
    assert_eq!(drain(&mut s), vec![wire::text_packet(2, "action|input\n|text|good turnip")]);
}
#[test]
fn stored_calls_keep_the_last_arguments_per_object_and_never_consume() {
    let mut s = session();
    let mut token = call("OnSetDungeonToken");
    token[1] = Some(Variant::UInt(7));
    s.callback_for(-1, token).unwrap();
    assert_eq!(s.server.last("OnSetDungeonToken"), Some(&[Variant::UInt(7)][..]));
    let mut anim = call("OnChangeDeathAnim");
    anim[1] = Some(Variant::Int(3));
    s.callback_for(1, anim).unwrap();
    assert_eq!(s.server.last_for(1, "OnChangeDeathAnim"), Some(&[Variant::Int(3)][..]));
    assert!(s.server.last("OnChangeDeathAnim").is_none());
    // Long strings are bounded.
    let mut long = call("OnSDBroadcast");
    long[1] = Some(Variant::String(vec![b'x'; 10_000]));
    s.callback_for(-1, long).unwrap();
    assert!(matches!(&s.server.last("OnSDBroadcast").unwrap()[0], Variant::String(b) if b.len() == 4096));
    // An unregistered name changes nothing and does not fail.
    s.callback_for(-1, call("OnAddLog")).unwrap();
    assert!(s.server.last("OnAddLog").is_none());
    assert_eq!(s.state, State::WorldLoaded);
}

#[test]
fn on_logout_kills_the_connection_without_reconnecting() {
    let mut s = session();
    s.logged_on = true;
    let mut logout = call("OnLogout");
    logout[1] = Some(Variant::UInt(1));
    s.callback_for(-1, logout).unwrap();
    assert!(s.server.clear_login_data);
    assert_eq!(drain(&mut s), vec![wire::text_packet(3, "action|quit")]);
    assert!(s.disconnect_requested);
    s.disconnected();
    assert_eq!(s.reconnect_delay(), None);
    // arg0 0 keeps the login data.
    let mut s = session();
    let mut logout = call("OnLogout");
    logout[1] = Some(Variant::UInt(0));
    s.callback_for(-1, logout).unwrap();
    assert!(!s.server.clear_login_data);
}

#[test]
fn on_redirect_server_stores_the_open_beta_target_and_reconnects_at_once() {
    let mut s = session();
    s.logged_on = true;
    let mut redirect = call("OnRedirectServer");
    redirect[1] = Some(Variant::String(b"beta.example.test".to_vec()));
    redirect[2] = Some(Variant::Int(17091));
    redirect[3] = Some(Variant::String(b"synthetic-token".to_vec()));
    s.callback_for(-1, redirect).unwrap();
    let beta = s.server.open_beta.as_ref().unwrap();
    assert_eq!((beta.host.as_str(), beta.port), ("beta.example.test", 17091));
    assert_eq!(beta.login_token, b"synthetic-token");
    assert!(!s.server.clear_login_data);
    assert_eq!(drain(&mut s), vec![wire::text_packet(3, "action|quit")]);
    s.disconnected();
    assert_eq!(s.reconnect_delay(), Some(Duration::ZERO));
}

#[test]
fn server_on_reconnect_restarts_the_login() {
    let mut s = session();
    s.logged_on = true;
    s.callback_for(-1, call("OnReconnect")).unwrap();
    assert_eq!(s.state, State::Disconnected);
    assert_eq!(s.reconnect_delay(), Some(Duration::ZERO));
}

#[test]
fn packet_types_5_9_10_12_are_kept_and_others_still_ignored() {
    let mut s = session();
    let mut five = 5u32.to_le_bytes().to_vec();
    five.extend(b"Server says hi\0junk");
    s.receive(&five, Duration::ZERO).unwrap();
    assert_eq!(s.server.error_text.as_deref(), Some("Server says hi"));
    for kind in [9u32, 10] {
        let mut b = kind.to_le_bytes().to_vec();
        b.extend([1, 2, 3]);
        s.receive(&b, Duration::ZERO).unwrap();
        assert_eq!(s.server.other_packet(kind), Some(&[1, 2, 3][..]));
    }
    // 12 needs server protocol >= 0xe5 (0x140429590).
    let mut twelve = 12u32.to_le_bytes().to_vec();
    twelve.extend([9]);
    s.options.server_proto = 0xe4;
    s.receive(&twelve, Duration::ZERO).unwrap();
    assert!(s.server.other_packet(12).is_none());
    s.options.server_proto = 0xe5;
    s.receive(&twelve, Duration::ZERO).unwrap();
    assert_eq!(s.server.other_packet(12), Some(&[9][..]));
    s.receive(&8u32.to_le_bytes(), Duration::ZERO).unwrap();
    assert!(s.server.other_packet(8).is_none());
    assert_eq!(s.state, State::WorldLoaded);
}

#[test]
fn packet_29_moves_the_avatar_and_plays_the_door_sound() {
    let mut s = session();
    s.receive(&game(29, 1, 0, [64., 96.], &[]), Duration::ZERO).unwrap();
    assert_eq!(s.avatars.local().unwrap().position, [64., 96.]);
    let sounds = s.take_positioned_sounds();
    assert_eq!(sounds.len(), 1);
    assert_eq!(sounds[0].file, "audio/door_open.wav");
    assert_eq!(sounds[0].at, [64., 96.]);
    s.receive(&game(29, 1, 1, [32., 32.], &[]), Duration::ZERO).unwrap();
    assert_eq!(s.take_positioned_sounds()[0].file, "audio/teleport.wav");
    // Unknown net ID: nothing happens.
    s.receive(&game(29, 99, 0, [0., 0.], &[]), Duration::ZERO).unwrap();
    assert!(s.take_positioned_sounds().is_empty());
}

#[test]
fn packet_36_schedules_on_particle_effect_v2() {
    let mut s = session();
    s.receive(&game(36, 12, 500, [10., 20.], &[]), Duration::ZERO).unwrap();
    assert!(s.server.last("OnParticleEffectV2").is_none());
    s.tick(Duration::from_millis(500)).unwrap();
    let args = s.server.last("OnParticleEffectV2").unwrap();
    assert_eq!(args[0], Variant::UInt(12));
    assert_eq!(args[1], Variant::Vec2([10., 20.]));
}

#[test]
fn packet_36_shows_a_war_balloon_splash_with_its_sound() {
    let mut s = session();
    s.state = State::WorldLoaded;
    let mut splash = game(36, 3, 0, [10., 20.], &[]);
    // +0x20 is 1 for the first splash of a balloon only.
    splash[36..40].copy_from_slice(&1f32.to_le_bytes());
    s.receive(&splash, Duration::ZERO).unwrap();
    s.avatars.v2.advance(0.01);
    assert_eq!(s.avatars.v2.particles().count(), 10);
    assert_eq!(std::mem::take(&mut s.avatars.v2.sounds), [("audio/squish.wav", [10., 20.])]);
    s.receive(&game(36, 3, 0, [10., 20.], &[]), Duration::ZERO).unwrap();
    s.avatars.v2.advance(0.01);
    assert_eq!(s.avatars.v2.particles().count(), 20);
    assert!(s.avatars.v2.sounds.is_empty());
}

#[test]
fn packet_28_starts_a_battle_with_the_state_behind_its_fields() {
    let mut s = session();
    let mut state = b"\x02\0TD\x3c\0\0\0\x02".to_vec();
    state.extend([3i32, 5].map(i32::to_le_bytes).concat());
    s.receive(&game(28, -1, 0, [0.; 2], &state), Duration::ZERO).unwrap();
    let battle = &s.avatars.battle;
    assert_eq!((battle.active, battle.name.as_str(), battle.teams), (true, "TD", 2));
    assert_eq!(battle.scores, [3, 5, 0, 0]);
    let music = MusicEvent::Play { file: "audio/mp3/battle_theme_loop.mp3".into(), at: Duration::ZERO };
    assert_eq!(s.server.take_music(Duration::ZERO), Some(music));
}

#[test]
fn packets_37_38_40_and_unmodelled_subtypes_keep_their_state() {
    let mut s = session();
    let mut arrow = game(37, 42, 0, [0., 0.], &[]);
    arrow[5] = 1;
    s.receive(&arrow, Duration::ZERO).unwrap();
    let mut wanted = crate::find_arrow::Arrow::default();
    wanted.find(1, 42, Duration::ZERO);
    assert_eq!(s.server.item_arrow, wanted);
    s.receive(&game(37, 0, 0, [0., 0.], &[]), Duration::ZERO).unwrap();
    assert_eq!(s.server.item_arrow, Default::default());
    s.receive(&game(38, 5, 0, [0., 0.], &[]), Duration::from_secs(1)).unwrap();
    let selected = s.server.selected_tile.as_ref().unwrap();
    assert_eq!((selected.index, selected.until), (5, Duration::from_secs(31)));
    s.receive(&game(40, 0, 2, [0., 0.], &[]), Duration::ZERO).unwrap();
    assert_eq!(s.server.ftue_quick_item, Some(2));
    s.receive(&game(41, 0, 0, [0., 0.], b"kept"), Duration::ZERO).unwrap();
    assert!(s.server.game_packet(41).unwrap().ends_with(b"kept"));
}

#[test]
fn ftue_quick_slot_fills_the_first_empty_tool_slot_except_clothes() {
    let mut slots = [Some(18), None, Some(5), None];
    assert!(server_calls::ftue_quick_slot(&mut slots, 7, Some(17)));
    assert_eq!(slots, [Some(18), Some(7), Some(5), None]);
    assert!(!server_calls::ftue_quick_slot(&mut slots, 9, Some(0x14)));
    assert!(server_calls::ftue_quick_slot(&mut slots, 9, None));
    assert!(!server_calls::ftue_quick_slot(&mut slots, 11, None));
    assert_eq!(slots, [Some(18), Some(7), Some(5), Some(9)]);
}

#[test]
fn acceptance_settings_set_the_server_protocol_and_tribute_is_requested_when_stale() {
    let mut s = session();
    s.state = State::AwaitAcceptance;
    s.options.server_proto = 44;
    let mut accept = call(std::str::from_utf8(ACCEPT).unwrap());
    accept[1] = Some(Variant::UInt(0x1234));
    accept[5] = Some(Variant::String(b"proto=209|server_tick=123456|use_beta_files|m_clientBits=6|game_theme=x".to_vec()));
    accept[6] = Some(Variant::UInt(0xdead));
    s.callback_for(-1, accept).unwrap();
    let settings = s.server.settings.as_ref().unwrap();
    assert_eq!(settings.proto, 209);
    assert_eq!(s.options.server_proto, 209);
    assert_eq!(settings.server_tick.map(|t| t.0), Some(123456));
    assert_eq!(settings.client_bits, Some(6));
    assert_eq!(settings.get("use_beta_files"), Some(""));
    assert_eq!(settings.get("game_theme"), Some("x"));
    assert_eq!(s.server.tribute_hash, 0xdead);
    let sent = drain(&mut s);
    assert_eq!(sent.last().unwrap(), &wire::text_packet(2, "action|refresh_player_tribute_data\n"));

    // Packet 39 delivers the data; the next acceptance with its hash requests nothing.
    let data = b"tribute fixture".to_vec();
    s.state = State::WorldLoaded;
    s.receive(&game(39, 0, 0, [0., 0.], &data), Duration::ZERO).unwrap();
    assert_eq!(s.server.tribute.as_deref(), Some(&data[..]));
    s.state = State::AwaitAcceptance;
    let mut accept = call(std::str::from_utf8(ACCEPT).unwrap());
    accept[1] = Some(Variant::UInt(0x1234));
    accept[6] = Some(Variant::UInt(items::hash(&data)));
    s.callback_for(-1, accept).unwrap();
    // No settings string: the native default protocol 15.
    assert_eq!(s.options.server_proto, 15);
    assert!(drain(&mut s).iter().all(|p| p != &wire::text_packet(2, "action|refresh_player_tribute_data\n")));
    assert_eq!(s.server.tribute.as_deref(), Some(&data[..]));
}

#[test]
fn play_music_and_add_notification_text_actions() {
    let mut s = session();
    let text = |t: &str| wire::text_packet(3, t);
    s.receive(&text("action|play_music\nfile|audio/mp3/theme.mp3\ndelayMS|500\n"), Duration::ZERO).unwrap();
    assert_eq!(s.server.take_music(Duration::from_millis(499)), None);
    assert_eq!(
        s.server.take_music(Duration::from_millis(500)),
        Some(MusicEvent::Play { file: "audio/mp3/theme.mp3".into(), at: Duration::from_millis(500) })
    );
    s.receive(&text("action|play_music\nfile|stop\n"), Duration::ZERO).unwrap();
    assert_eq!(s.server.take_music(Duration::ZERO), Some(MusicEvent::Stop));
    // add_notification: OnAddNotification([imageFile, msg, audioFile]) after delayMS.
    s.receive(
        &text("action|add_notification\nimageFile|interface/large/x.rttex\nmsg|Hello\naudioFile|\ndelayMS|250\n"),
        Duration::ZERO,
    )
    .unwrap();
    assert_ne!(s.interaction_hint, "Hello");
    s.tick(Duration::from_millis(250)).unwrap();
    assert_eq!(s.interaction_hint, "Hello");
}

#[test]
fn some_blocks_look_different_to_who_can_see_them() {
    let mut s = session();
    s.avatars.local_id = Some(1);
    assert_eq!(s.avatars.seen_cells(10220), [2, 0]);
    s.avatars.actors.get_mut(&1).unwrap().clothing[4] = 3710;
    assert_eq!(s.avatars.seen_cells(10220), [0, 0]);
    assert_eq!(s.avatars.seen_cells(12440), [0, 1]);
    s.callback_for(-1, call("ShowWOTDCoin")).unwrap();
    assert_eq!(s.avatars.seen_cells(12440), [0, 0]);
    s.callback_for(-1, call("HideWOTDCoin")).unwrap();
    assert_eq!(s.avatars.seen_cells(12440), [0, 1]);
}
