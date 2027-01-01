use super::*;

fn modern() -> Session {
    let (world, mut db, player) = crate::avatar::tests::scene();
    let template = db.records[0].clone();
    for id in db.records.len()..10000 {
        let mut item = template.clone();
        item.id = id as u32;
        item.max_amount = 200;
        item.action = 17;
        db.records.push(item);
    }
    db.records[18].action = 0;
    db.records[32].action = 0;
    db.records[5].action = 19;
    db.records[15].action = 19;
    db.records[370].action = 20;
    let mut s = Session::with_options(
        "Probe",
        None,
        ConnectionOptions {
            profile: ProtocolVersion::Modern562,
            ..Default::default()
        },
    )
    .unwrap();
    s.state = State::WorldLoaded;
    // Live acceptance enables the u16 inventory count (5.63 140b09287 / 140688050).
    s.server.settings = Some(server_calls::parse_settings(b"bigBackpack=1", Duration::ZERO));
    s.items = Some(Arc::new(db));
    s.world = Some(world);
    s.avatars.local_id = Some(1);
    s.avatars.actors.insert(1, player);
    s.inventory.ready = true;
    s.inventory.capacity = 16;
    s
}
fn slots(name: &str) -> [Option<Variant>; 7] {
    let mut slots: [Option<Variant>; 7] = std::array::from_fn(|_| None);
    slots[0] = Some(Variant::String(name.as_bytes().to_vec()));
    slots
}
fn update(subtype: u8, extension: &[u8]) -> Vec<u8> {
    let mut b = crate::interaction::request(subtype, 0, [0., 0.], [0, 0]);
    b.truncate(60);
    b[16..20].copy_from_slice(&8u32.to_le_bytes());
    b[56..60].copy_from_slice(&(extension.len() as u32).to_le_bytes());
    b.extend(extension);
    b.push(0);
    b
}
#[test]
fn restored_login_map_is_skipped_until_player_chooses_a_world() {
    let mut s = modern();
    s.state = State::AwaitWorldSelect;
    s.world = None;
    for _ in 0..2 {
        s.receive(&update(4, b"unreadable restored map"), Duration::ZERO).unwrap();
    }
    assert_eq!(s.state, State::AwaitWorldSelect);
    assert!(s.world.is_none() && s.avatars.local().is_none());
    assert_eq!(s.take_outgoing().unwrap(), wire::text_packet(3, "action|quit_to_exit"));
    assert!(s.take_outgoing().is_none());
    let mut menu = slots("OnRequestWorldSelectMenu");
    menu[1] = Some(Variant::String(b"add_filter|\n".to_vec()));
    s.callback_for(-1, menu).unwrap();
    assert_eq!(s.state, State::WorldSelectReady);
    s.join_world("TEST").unwrap();
    // Media completion after a transfer returns to AwaitWorldSelect.
    s.state = State::AwaitWorldSelect;
    let mut map = 27u16.to_le_bytes().to_vec();
    map.extend(64u32.to_le_bytes());
    map.extend(b"\x04\x00TEST");
    for _ in 0..3 {
        map.extend(1u32.to_le_bytes());
    }
    map.extend([0; 5]);
    map.extend([0, 0, 0, 0, 0, 0, 1, 0, 52]);
    let kind_offset = map.len() - 1;
    map.extend([0; 36]);
    s.receive(&update(4, &map), Duration::ZERO).unwrap();
    assert_eq!(s.state, State::WorldLoaded);
    for (callback, value, expected) in [
        ("OnSetBaseWeather", 3, 3),
        ("OnSetCurrentWeather", 2, 2),
        ("OnSetBaseWeather", 5, 2),
        ("OnSetCurrentWeather", 0, 5),
    ] {
        let mut cb = slots(callback);
        cb[1] = Some(Variant::Int(value));
        s.callback_for(-1, cb).unwrap();
        let state = s.world.as_ref().unwrap().serialization.as_ref().unwrap();
        assert_eq!(state.active_weather(), expected);
    }
    // Only a changed or refreshable current weather plays the terraform effect.
    let mut weather = |callback: &str, value: i32| {
        s.sounds.clear();
        let revision = s.scene_revision;
        let mut cb = slots(callback);
        cb[1] = Some(Variant::Int(value));
        s.callback_for(-1, cb).unwrap();
        (s.scene_revision != revision, s.sounds.len())
    };
    assert_eq!(weather("OnSetCurrentWeather", 28), (true, 1));
    assert_eq!(weather("OnSetCurrentWeather", 28), (true, 1));
    assert_eq!(weather("OnSetCurrentWeather", 11), (true, 1));
    assert_eq!(weather("OnSetCurrentWeather", 11), (false, 0));
    assert_eq!(weather("OnSetBaseWeather", 0), (false, 0));
    assert_eq!(weather("OnSetCurrentWeather", 0), (true, 1));
    assert_eq!(weather("OnSetCurrentWeather", 4), (true, 0));
    assert_eq!(weather("OnSetBaseWeather", 3), (false, 0));
    s.join_world("OTHER").unwrap();
    map[kind_offset] = 255;
    s.receive(&update(4, &map), Duration::ZERO).unwrap();
    assert_eq!(s.state, State::AwaitWorldSelect);
    assert!(s.world.is_none());
    assert!(s.world_entry_error.as_deref().unwrap().contains("extra 255"));
    let mut menu = slots("OnRequestWorldSelectMenu");
    menu[1] = Some(Variant::String(b"add_filter|\n".to_vec()));
    s.callback_for(-1, menu).unwrap();
    assert_eq!(s.state, State::WorldSelectReady);
    s.join_world("TEST").unwrap();
    assert!(s.world_entry_error.is_none());
    s.receive(&update(4, &map[..12]), Duration::ZERO).unwrap();
    assert_eq!(s.state, State::AwaitWorldSelect);
    assert!(s.world_entry_error.is_some());
    assert!(!s.logon_rejected);
}
#[test]
fn a_server_can_move_the_player_to_another_world_without_a_request() {
    // 5.63 140566b6f loads any map that arrives in the game screen (curse, cross-world pull).
    let mut s = modern();
    let mut map = 27u16.to_le_bytes().to_vec();
    map.extend(64u32.to_le_bytes());
    map.extend(b"\x04\x00HELL");
    for _ in 0..3 {
        map.extend(1u32.to_le_bytes());
    }
    map.extend([0; 5]);
    map.extend([0, 0, 0, 0, 0, 0, 1, 0, 52]);
    map.extend([0; 36]);
    assert_eq!(s.state, State::WorldLoaded);
    s.trade = Some(Default::default());
    let revision = s.scene_revision;
    let items = s.inventory.stacks.len();
    s.receive(&update(4, &map), Duration::from_secs(9)).unwrap();
    assert_eq!(s.state, State::WorldLoaded);
    assert_eq!(s.world.as_ref().unwrap().name, b"HELL");
    // The old world's people and windows are gone; the backpack stays.
    assert!(s.avatars.actors.is_empty() && s.trade.is_none() && s.dialog.is_none());
    assert_ne!(s.scene_revision, revision);
    assert_eq!(s.inventory.stacks.len(), items);
    // On the world menu there is no game screen, so the map is skipped.
    s.state = State::WorldSelectReady;
    s.world = None;
    s.receive(&update(4, &map), Duration::from_secs(10)).unwrap();
    assert_eq!(s.state, State::WorldSelectReady);
    assert!(s.world.is_none());
}
#[test]
fn inventory_count_is_one_byte_without_big_backpack() {
    // 5.63 140688050: without acceptance `bigBackpack=1` the count is a single byte even
    // when the version byte is set.
    let mut s = modern();
    s.server.settings = None;
    s.receive(&update(9, &[1, 16, 0, 0, 0, 2, 2, 0, 7, 0, 18, 0, 1, 0]), Duration::ZERO).unwrap();
    assert_eq!(s.inventory.quantity(2), 7);
    assert_eq!(s.inventory.quantity(18), 1);
}
#[test]
fn modern_inventory_arrives_before_world_and_survives_world_selection() {
    let mut s = modern();
    s.world = None;
    s.state = State::AwaitWorldSelect;
    let extension = include_str!("../../../test-fixtures/modern559/inventory.hex");
    let bytes = hex(extension);
    s.receive(&update(9, &bytes), Duration::ZERO).unwrap();
    assert_eq!(s.inventory.quantity(2), 133);
    assert_eq!(s.inventory.stacks.len(), 15);
    let mut cb = slots("OnRequestWorldSelectMenu");
    cb[1] = Some(Variant::String(b"add_filter|\n".to_vec()));
    s.callback_for(-1, cb).unwrap();
    assert_eq!(s.inventory.quantity(2), 133);
    s.join_world("worldtesting123").unwrap();
    assert_eq!(
        s.take_outgoing().unwrap(),
        wire::text_packet(
            3,
            "action|join_request\nname|worldtesting123\ninvitedWorld|0\n"
        )
    );
    assert_eq!(s.inventory.quantity(2), 133);
}
fn hex(s: &str) -> Vec<u8> {
    let s: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}
#[test]
fn modern_redirect_retains_sentinel_credentials_and_never_logs_them() {
    let mut s = modern();
    s.options.login = Some("protocol|228\ngame_version|5.62\nrequestedName|Probe\n".into());
    let mut cb = slots("OnSendToServer");
    cb[1] = Some(Variant::Int(17042));
    cb[2] = Some(Variant::Int(123));
    cb[3] = Some(Variant::Int(456));
    cb[4] = Some(Variant::String(b"127.0.0.1|0|test-uuid".to_vec()));
    cb[5] = Some(Variant::Int(1));
    cb[6] = Some(Variant::String(b"Probe".to_vec()));
    s.callback_for(-1, cb).unwrap();
    assert_eq!(s.take_outgoing().unwrap()[4], 26);
    s.server_message = Some("Old server".into());
    assert_eq!(s.take_redirect().unwrap().port(), 17042);
    assert!(s.server_message.is_none());
    s.connected(Duration::ZERO);
    s.receive(&[1, 0, 0, 0, 0], Duration::ZERO).unwrap();
    let login = s.take_outgoing().unwrap();
    assert_eq!(wire::field(&login[4..], b"token"), Some(&b"123"[..]));
    let mut cb = slots("OnSendToServer");
    cb[1] = Some(Variant::Int(17043));
    cb[2] = Some(Variant::Int(-1));
    cb[3] = Some(Variant::Int(456));
    cb[4] = Some(Variant::String(b"127.0.0.1||-1".to_vec()));
    s.callback_for(-1, cb).unwrap();
    s.take_outgoing();
    s.take_redirect();
    let text = s.login_text().unwrap();
    assert!(text.contains("token|123\n"));
    assert!(text.contains("UUIDToken|test-uuid\n"));
    assert!(!text.contains("doorID|"));
    assert!(s.console.is_empty());
}
#[test]
fn modern_respawn_delays_position_and_teleport_sound_and_clears_freeze() {
    let mut s = modern();
    let old = s.avatars.local().unwrap().position;
    let mut cb = slots("OnSetFreezeState");
    cb[1] = Some(Variant::Int(2));
    s.callback_for(1, cb).unwrap();
    s.callback_for(1, slots("OnKilled")).unwrap();
    let mut cb = slots("OnSetPos");
    cb[1] = Some(Variant::Vec2([1440., 736.]));
    s.pending.push((Duration::from_millis(2000), 1, cb));
    let mut cb = slots("OnPlayPositioned");
    cb[1] = Some(Variant::String(b"audio/teleport.wav".to_vec()));
    s.pending.push((Duration::from_millis(2020), 1, cb));
    s.tick(Duration::from_millis(1999)).unwrap();
    assert_eq!(s.avatars.local().unwrap().position, old);
    assert!(s.take_sound().is_none());
    s.tick(Duration::from_millis(2000)).unwrap();
    let p = s.avatars.local().unwrap();
    assert_eq!(p.position, [1440., 736.]);
    assert!(!p.dead && !p.frozen);
    s.tick(Duration::from_millis(2019)).unwrap();
    assert!(s.take_positioned_sounds().is_empty());
    s.tick(Duration::from_millis(2020)).unwrap();
    let sounds = s.take_positioned_sounds();
    assert_eq!((&*sounds[0].file, sounds[0].at), ("audio/teleport.wav", [1440., 736.]));
}
#[test]
fn outfit_replaces_stale_flags_even_after_inventory_refresh() {
    let mut s = modern();
    let db = Arc::make_mut(s.items.as_mut().unwrap());
    for id in [122, 1206, 98, 1470, 44] {
        db.records[id].action = 20;
    }
    let snapshot = update(
        9,
        &[
            1, 16, 0, 0, 0, 4, 0, 122, 0, 1, 2, 44, 0, 1, 1, 182, 4, 59, 0, 18, 0, 1, 1,
        ],
    );
    s.receive(&snapshot, Duration::ZERO).unwrap();
    assert_eq!(s.inventory.stacks[&44].flags, 1);
    let mut cb = slots("OnSetClothing");
    cb[1] = Some(Variant::Vec3([122., 0., 0.]));
    cb[2] = Some(Variant::Vec3([0., 0., 98.]));
    cb[3] = Some(Variant::Vec3([1206., 0., 1470.]));
    s.callback_for(1, cb.clone()).unwrap();
    assert_eq!(
        s.avatars.local().unwrap().clothing,
        [122, 0, 0, 0, 0, 98, 1206, 0, 1470]
    );
    assert_eq!(s.inventory.stacks[&44].flags, 0);
    assert_eq!(s.inventory.stacks[&122].flags, 3);
    s.receive(&snapshot, Duration::ZERO).unwrap();
    assert_eq!(s.inventory.stacks[&1206].flags, 1);
    assert_eq!(s.inventory.stacks[&44].flags, 0);
    assert_eq!(s.inventory.stacks[&18].flags, 1);
    cb[1] = Some(Variant::Vec3([0.; 3]));
    s.callback_for(1, cb).unwrap();
    assert_eq!(s.inventory.stacks[&122].flags, 2);
    assert_eq!(s.inventory.stacks[&1206].amount, 59);
}

#[test]
fn modern_skin_balance_and_clothing_requests_are_authoritative() {
    let mut s = modern();
    let before = s.avatars.local().unwrap().skin;
    s.set_skin(2864971775).unwrap();
    assert_eq!(s.avatars.local().unwrap().skin, before);
    assert_eq!(
        s.take_outgoing().unwrap(),
        wire::text_packet(2, "action|setSkin\ncolor|2864971775\n")
    );
    let mut cb = slots("OnChangeSkin");
    cb[1] = Some(Variant::UInt(2864971775));
    s.callback_for(1, cb).unwrap();
    assert_eq!(s.avatars.local().unwrap().skin, 2864971775);
    let mut cb = slots("OnSetBux");
    cb[1] = Some(Variant::UInt64(25));
    s.callback_for(-1, cb).unwrap();
    assert_eq!(s.gems, 25);
    let mut cb = slots("OnMagicCompassTrackingItemIDChanged");
    cb[1] = Some(Variant::Int(242));
    s.callback_for(-1, cb).unwrap();
    assert_eq!(s.magic_compass_item, 242);
    let mut cb = slots("OnPlanterActivated");
    cb[1] = Some(Variant::Int(3));
    cb[2] = Some(Variant::Int(7));
    s.callback_for(-1, cb).unwrap();
    assert_eq!(s.planter, [3, 7, 0]);
    s.inventory.add(370, 4, s.items.as_ref().unwrap()).unwrap();
    let selected = 370;
    assert_ne!(s.inventory.selected, selected);
    assert!(s.select_item(selected).unwrap());
    assert_eq!(s.inventory.selected, selected);
    assert!(s.take_outgoing().is_none());
    assert!(s.select_item(selected).unwrap());
    let p = s.take_outgoing().unwrap();
    assert_eq!(p[4], 10);
    assert_eq!(u32::from_le_bytes(p[24..28].try_into().unwrap()), 370);
    assert_eq!(s.inventory.selected, selected);
}
#[test]
fn modern_gazette_dismissal_and_store_category_use_distinct_requests() {
    let mut s = modern();
    let mut cb = slots("OnDialogRequest");
    cb[1] = Some(Variant::String(
        include_bytes!("../../dialog_fixtures/modern-96.txt").to_vec(),
    ));
    s.callback_for(-1, cb).unwrap();
    assert_eq!(s.take_outgoing().unwrap()[4], 18);
    s.close_dialog(false);
    assert_eq!(s.take_outgoing().unwrap()[48], 0);
    assert_eq!(
        s.take_outgoing().unwrap(),
        wire::text_packet(2, "action|dialog_return\ndialog_name|gazette\n")
    );
    s.browse_store("locks").unwrap();
    assert_eq!(
        s.take_outgoing().unwrap(),
        wire::text_packet(2, "action|buy\nitem|locks\n")
    );
    let mut cb = slots("OnStoreRequest");
    cb[1]=Some(Variant::String(b"set_description_text|Locks\nenable_tabs|1\nadd_tab_button|locks_menu|Locks|interface/large/btn_shop2.rttex||1|1|0|0||||-1|-1|||0|0|CustomParams:|\n".to_vec()));
    s.callback_for(-1, cb).unwrap();
    assert!(s.dialog.as_ref().unwrap().store);
    s.take_outgoing();
    s.close_dialog(false);
    assert_eq!(
        s.take_outgoing().unwrap(),
        wire::text_packet(2, "action|killstore\nitem|\n")
    );
    assert_eq!(s.take_outgoing().unwrap()[48], 0);
}
#[test]
fn modern_validation_discards_only_the_allocation_byte_and_sound_is_scheduled() {
    let mut s = modern();
    s.state = State::WorldSelectReady;
    let mut b = wire::text_packet(3, "action|world_validated\navailable|0\nworld_name|P");
    *b.last_mut().unwrap() = b'l';
    s.receive(&b, Duration::ZERO).unwrap();
    assert_eq!(s.validation, Some(("P".into(), 0)));
    let b = wire::text_packet(3, "action|play_sfx\nfile|audio/success.wav\ndelayMS|200");
    s.receive(&b, Duration::ZERO).unwrap();
    assert!(s.take_sound().is_none());
    s.tick(Duration::from_millis(200)).unwrap();
    assert_eq!(s.take_sound().unwrap().file, "audio/success.wav");
    assert!(
        s.queue_sound(b"audio/../../private", Duration::ZERO)
            .is_err()
    );
}

#[test]
fn modern_ping_reports_server_reach_state_bits_and_air_jump_record() {
    let mut s = modern();
    let mut parameters = crate::interaction::request(20, 0, [1200., 200.], [0, 0]);
    // Header byte 2 = build modifier, byte 3 = fist modifier, both biased by 0x80.
    parameters[6] = 0x81;
    parameters[7] = 0x83;
    parameters[8..12].copy_from_slice(&1i32.to_le_bytes());
    parameters[20..24].copy_from_slice(&125f32.to_le_bytes());
    // itemID: the character state bits the ping echoes back.
    parameters[24..28].copy_from_slice(&0x40u32.to_le_bytes());
    parameters[36..40].copy_from_slice(&250f32.to_le_bytes());
    parameters[40..44].copy_from_slice(&1000f32.to_le_bytes());
    s.receive(&parameters, Duration::ZERO).unwrap();
    assert_eq!(s.reach_bonus, [3., 1.]);
    assert_eq!((s.reach_for(18), s.reach_for(2)), (160., 96.));
    s.avatars.local_mut().unwrap().air_jump_record = 2;
    // An open dialog no longer changes the reply.
    let mut cb = slots("OnDialogRequest");
    cb[1] = Some(Variant::String(b"end_dialog|popup||Continue|\n".to_vec()));
    s.callback_for(-1, cb).unwrap();
    s.take_outgoing();
    let prompt = crate::interaction::request(22, 992, [0., 0.], [0, 0]);
    s.receive(&prompt, Duration::from_millis(133995)).unwrap();
    let avatar = modern559_ping::PingAvatar {
        state_bits: 0x40,
        max_air_jumps: 2,
        integrity_code: 0,
        physics: Some([1000., 250.]),
    };
    let state = modern559_ping::PingState {
        punch_reach: 160.,
        build_reach: 96.,
        avatar: Some(avatar),
    };
    assert_eq!(s.take_outgoing().unwrap(), modern559_ping::reply(992, 133995, state));
    s.parameter_blocks.clear();
    s.receive(&prompt, Duration::from_millis(134000)).unwrap();
    let state = modern559_ping::PingState {
        avatar: Some(modern559_ping::PingAvatar { physics: None, ..avatar }),
        ..state
    };
    assert_eq!(s.take_outgoing().unwrap(), modern559_ping::reply(992, 134000, state));
}

#[test]
fn modern_seed_splice_requests_occupied_tree_and_waits_for_two_authoritative_updates() {
    let mut s = modern();
    let tile = &mut s.world.as_mut().unwrap().tiles[3 * 8 + 2];
    tile.foreground = 5;
    tile.flags = 0x11;
    tile.extra = Some(crate::world::TileExtra::Tree(
        crate::world::TreeGrowth::new(0, 2, Duration::ZERO),
    ));
    s.inventory.add(15, 4, s.items.as_ref().unwrap()).unwrap();
    s.inventory.select(15);
    assert!(s.edit_tile([2, 3]).unwrap());
    assert_eq!(
        s.take_outgoing().unwrap(),
        crate::interaction::request(3, 15, [32., 98.], [2, 3])
    );
    assert_eq!(s.inventory.quantity(15), 4);
    assert_eq!(s.world.as_ref().unwrap().tiles[26].foreground, 5);
    let mut delta = crate::interaction::request(13, 15, [0., 0.], [0, 0]);
    delta[6] = 1;
    s.receive(&delta, Duration::from_millis(150)).unwrap();
    assert_eq!(s.inventory.quantity(15), 3);
    assert_eq!(s.world.as_ref().unwrap().tiles[26].foreground, 5);
    let bytes = hex(include_str!(
        "../../../test-fixtures/modern559/splice-tile.hex"
    ));
    let mut replacement = update(5, &bytes);
    replacement[48..52].copy_from_slice(&2i32.to_le_bytes());
    replacement[52..56].copy_from_slice(&3i32.to_le_bytes());
    s.receive(&replacement, Duration::from_millis(150)).unwrap();
    assert_eq!(s.world.as_ref().unwrap().tiles[26].foreground, 381);
    assert_eq!(s.inventory.quantity(15), 3);
}

#[test]
fn modern_gem_pickup_uses_uid_checksum_without_creating_an_inventory_stack() {
    let mut s = modern();
    s.gems = 24;
    s.world
        .as_mut()
        .unwrap()
        .objects
        .push(crate::world::WorldObject {
            item: 112,
            x: 32.,
            y: 105.,
            amount: 1,
            flags: 0,
            uid: 4,
            spawned_at: None,
            picked_at: None,
        });
    assert!(s.collect_object(4).unwrap());
    assert_eq!(
        s.take_outgoing().unwrap(),
        crate::interaction::request(11, 4, [32., 98.], [134, 0])
    );
    let mut removal = crate::interaction::request(14, 4, [0., 0.], [0, 0]);
    removal[8..12].copy_from_slice(&1i32.to_le_bytes());
    removal[12..16].copy_from_slice(&(-1i32).to_le_bytes());
    s.receive(&removal, Duration::from_millis(150)).unwrap();
    assert!(s.world.as_ref().unwrap().objects.is_empty());
    assert_eq!(s.inventory.quantity(112), 0);
    assert_eq!(s.gems, 25, "the client counts it at once");
    let mut cb = slots("OnSetBux");
    cb[1] = Some(Variant::UInt64(25));
    s.callback_for(-1, cb).unwrap();
    assert_eq!(s.gems, 25);
}

// Packet 24 / enter_game ordering moved to reconnect_tests.rs (5.63 accept rules).

#[test]
fn modern_transfer_reuses_only_completed_media_validation() {
    let mut s = modern();
    s.modern_item_hash = 966734738;
    s.state = State::AwaitAcceptance;
    let mut accepted = slots(std::str::from_utf8(ACCEPT).unwrap());
    accepted[1] = Some(Variant::UInt(966734738));
    s.callback_for(-1, accepted.clone()).unwrap();
    // Items alone do not establish media readiness after an interrupted transfer.
    assert!(matches!(s.state, State::AwaitItems { .. }));
    s.state = State::CheckingMedia;
    s.media_ready(Duration::ZERO).unwrap();
    s.state = State::AwaitAcceptance;
    s.callback_for(-1, accepted).unwrap();
    assert_eq!(s.state, State::AwaitWorldSelect);
}

#[test]
fn modern_departed_parameter_blocks_do_not_accumulate_across_worlds() {
    let mut s = modern();
    s.parameter_blocks.insert(1, [0.; 5]);
    let mut remove = slots("OnRemove");
    remove[1] = Some(Variant::String(b"netID|1".to_vec()));
    s.callback_for(-1, remove).unwrap();
    assert!(!s.parameter_blocks.contains_key(&1));
    s.parameter_blocks.insert(2, [0.; 5]);
    s.leave_world().unwrap();
    assert!(s.parameter_blocks.is_empty());
}

#[test]
fn a_join_of_the_world_the_player_is_in_keeps_it() {
    let mut s = modern();
    let name = String::from_utf8(s.world.as_ref().unwrap().name.clone()).unwrap();
    while s.take_outgoing().is_some() {}
    s.join_world(&format!("{}|456", name.to_lowercase())).unwrap();
    let sent = format!("action|join_request\nname|{}|456\ninvitedWorld|0\n", name.to_lowercase());
    assert_eq!(s.take_outgoing().unwrap(), wire::text_packet(3, &sent));
    assert_eq!(s.state, State::WorldLoaded);
    assert!(s.world.is_some());
}

#[test]
fn modern_world_category_validation_and_direct_travel() {
    let mut s = modern();
    assert!(s.send_chat("/go AYONGG").unwrap());
    assert_eq!(
        s.take_outgoing().unwrap(),
        wire::text_packet(3, "action|join_request\nname|AYONGG\ninvitedWorld|0\n")
    );
    assert!(s.world.is_none());
    s.callback_for(-1, slots("OnFailedToEnterWorld")).unwrap();
    assert_eq!(s.state, State::WorldSelectReady);
    s.world_button("_catselect_").unwrap();
    assert_eq!(
        s.take_outgoing().unwrap(),
        wire::text_packet(3, "action|world_button\nname|_catselect_\n")
    );
    assert!(s.validate_world("buyworld").unwrap());
    s.receive(
        &wire::text_packet(3, "action|world_validated\navailable|1\nworld_name|old"),
        Duration::ZERO,
    )
    .unwrap();
    assert!(s.validation.is_none());
    s.receive(
        &wire::text_packet(
            3,
            "action|world_validated\navailable|0\nworld_name|BUYWORLD",
        ),
        Duration::ZERO,
    )
    .unwrap();
    assert_eq!(s.validation, Some(("BUYWORLD".to_owned(), 0)));
}

#[test]
fn current_profile_login_version_and_token_shape() {
    let mut s = modern();
    assert!(
        s.login_text()
            .unwrap()
            .contains("protocol|228\ngame_version|5.63\n")
    );
    s.options.login = Some("protocol|227\ngame_version|5.59\n".into());
    assert_eq!(s.login_text().unwrap(), "protocol|228\ngame_version|5.63\n");
    s.options.login = Some("protocol|227\nltoken|example\n".into());
    assert_eq!(s.login_text().unwrap(), "protocol|228\nltoken|example\n");
}

#[test]
fn modern_auth_session_uses_ltoken_and_builds_native_transfer_login() {
    use crate::network::auth::{AccountInfo, AuthSession, SessionToken};
    let session = AuthSession {
        token: SessionToken::new("fixture-token"),
        account: AccountInfo::new("TestOne", "growtopia", 2),
        expires_in: Duration::from_secs(120),
    };
    let mut s = Session::with_options(
        "Guest",
        None,
        ConnectionOptions {
            profile: ProtocolVersion::Modern562,
            auth_session: Some(session),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        s.login_text().unwrap(),
        "protocol|228\nltoken|fixture-token\nplatformID|0,1,1\nadc|0\n"
    );
    assert!(!s.status().contains("fixture-token"));
    let mut slots: [Option<Variant>; 7] = std::array::from_fn(|_| None);
    slots[0] = Some(Variant::String(b"OnSendToServer".to_vec()));
    slots[1] = Some(Variant::Int(17236));
    slots[2] = Some(Variant::Int(7));
    slots[3] = Some(Variant::Int(42));
    slots[4] = Some(Variant::String(b"127.0.0.1|door-1|uuid-1".to_vec()));
    slots[6] = Some(Variant::String(b"TestOne".to_vec()));
    s.callback_for(-1, slots).unwrap();
    let endpoint = s.take_redirect().unwrap();
    assert_eq!(endpoint.port(), 17236);
    let transfer = s.login_text().unwrap();
    for expected in [
        "tankIDName|TestOne\n",
        "tankIDPass|\n",
        "user|42\n",
        "token|7\n",
        "UUIDToken|uuid-1\n",
        "doorID|door-1\n",
        "game_version|5.63\n",
    ] {
        assert!(
            transfer.contains(expected),
            "missing {expected:?} in {transfer:?}"
        );
    }
    assert!(!transfer.contains("ltoken|"));
}

#[test]
fn account_session_cannot_be_combined_with_legacy_fields_or_templates() {
    use crate::network::auth::{AccountInfo, AuthSession, SessionToken};
    let session = || AuthSession {
        token: SessionToken::new("token"),
        account: AccountInfo::new("TestOne", "growtopia", 2),
        expires_in: Duration::from_secs(120),
    };
    let mut options = ConnectionOptions {
        profile: ProtocolVersion::Modern562,
        auth_session: Some(session()),
        ..Default::default()
    };
    assert!(options.validate().is_ok());
    options.login = Some("protocol|228\n".into());
    assert!(options.validate().is_err());
    options.login = None;
    options.grow_id = Some(("Name".into(), "pw".into()));
    assert!(options.validate().is_err());
    let legacy = ConnectionOptions {
        auth_session: Some(session()),
        ..Default::default()
    };
    assert!(legacy.validate().is_err());
}

#[test]
fn modern_redirect_rejects_public_transfer_endpoints() {
    let mut s = Session::with_options(
        "Probe",
        None,
        ConnectionOptions {
            profile: ProtocolVersion::Modern562,
            ..Default::default()
        },
    )
    .unwrap();
    let mut slots: [Option<Variant>; 7] = std::array::from_fn(|_| None);
    slots[0] = Some(Variant::String(b"OnSendToServer".to_vec()));
    slots[1] = Some(Variant::Int(17091));
    slots[2] = Some(Variant::Int(7));
    slots[3] = Some(Variant::Int(42));
    slots[4] = Some(Variant::String(b"8.8.8.8||uuid".to_vec()));
    slots[6] = Some(Variant::String(b"Probe".to_vec()));
    let error = s.callback_for(-1, slots).unwrap_err();
    assert!(error.contains("non-private"), "{error}");
}

#[test]
fn redirect_clears_previous_identity_confirmation() {
    let mut s = Session::with_options(
        "Probe",
        None,
        ConnectionOptions {
            profile: ProtocolVersion::Modern562,
            ..Default::default()
        },
    )
    .unwrap();
    s.confirmed_account = Some("TestOne".into());
    s.account_update = Some(("TestOne".into(), None));
    s.has_grow_id = true;
    s.world_select = Some(vec![0]);
    s.admission.note("tracking");
    let mut slots: [Option<Variant>; 7] = std::array::from_fn(|_| None);
    slots[0] = Some(Variant::String(b"OnSendToServer".to_vec()));
    slots[1] = Some(Variant::Int(17236));
    slots[2] = Some(Variant::Int(7));
    slots[3] = Some(Variant::Int(42));
    slots[4] = Some(Variant::String(b"127.0.0.1|door|uuid".to_vec()));
    slots[6] = Some(Variant::String(b"TestOne".to_vec()));
    s.callback_for(-1, slots).unwrap();
    s.take_redirect().unwrap();
    assert!(s.confirmed_account.is_none());
    assert!(s.account_update.is_none());
    assert!(!s.has_grow_id);
    assert!(s.world_select.is_none());
    assert!(s.admission.summary().is_empty());
}

#[test]
fn account_expiry_during_transport_discards_identity_before_hello() {
    use crate::network::auth::{AccountInfo, AuthSession, SessionToken};
    for disconnect in [false, true] {
        let mut s = Session::with_options(
            "Guest",
            None,
            ConnectionOptions {
                profile: ProtocolVersion::Modern562,
                auth_session: Some(AuthSession {
                    token: SessionToken::new("synthetic"),
                    account: AccountInfo::new("TestOne", "fixture", 0),
                    expires_in: Duration::from_millis(50),
                }),
                ..Default::default()
            },
        )
        .unwrap();
        s.connected(Duration::ZERO);
        if disconnect {
            s.disconnected();
        } else {
            s.receive(&[1, 0, 0, 0], Duration::from_millis(50)).unwrap();
            assert!(matches!(s.state, State::Failed(_)));
        }
        assert!(s.options.auth_session.is_none());
        assert!(s.take_outgoing().is_none());
        assert!(!s.logon_rejected);
    }
}

#[test]
fn confirmation_clock_requires_game_admission() {
    for state in [
        State::Connecting,
        State::AwaitHello,
        State::AwaitAcceptance,
        State::Disconnected,
        State::Failed("timeout".into()),
    ] {
        assert!(!state.admitted());
    }
    for state in [
        State::AwaitItems { hash: 1 },
        State::CheckingMedia,
        State::WorldSelectReady,
        State::WorldLoaded,
    ] {
        assert!(state.admitted());
    }
}

#[test]
fn verification_ends_pending_login_and_survives_disconnect() {
    for console in [false, true] {
        let mut s = modern();
        s.state = State::AwaitAcceptance;
        s.deadline = Some(Duration::from_secs(10));
        let message = "`4Advanced Account Protection:`` A verification email was sent.";
        if console {
            let mut cb = slots("OnConsoleMessage");
            cb[1] = Some(Variant::String(message.as_bytes().to_vec()));
            s.callback_for(-1, cb).unwrap();
        } else {
            s.receive(&wire::text_packet(3, &format!("action|log\nmsg|{message}\n")), Duration::ZERO).unwrap();
        }
        s.disconnected();
        s.tick(Duration::from_secs(11)).unwrap();
        assert!(s.logon_rejected);
        assert!(s.status().contains("verification required"));
        assert!(s.deadline.is_none());
    }
}

#[test]
fn admission_timeout_preserves_notice_without_claiming_rejection() {
    let mut s = modern();
    s.state = State::AwaitAcceptance;
    s.deadline = Some(Duration::from_secs(10));
    s.receive(&wire::text_packet(3, "action|log\nmsg|Please wait\n"), Duration::ZERO).unwrap();
    s.tick(Duration::from_secs(11)).unwrap();
    assert!(s.status().contains("timed out"));
    assert!(s.status().contains("Please wait"));
    assert_eq!(s.admission_timeout_detail, Some("Messages arrived without login confirmation."));
    assert!(!s.logon_rejected);
}

#[test]
fn redirect_starts_a_fresh_admission_window() {
    let mut s = modern();
    s.state = State::AwaitAcceptance;
    s.deadline = Some(Duration::from_secs(10));
    s.receive(&wire::text_packet(3, "action|log\nmsg|Previous notice\n"), Duration::from_secs(8)).unwrap();
    let mut cb = slots("OnSendToServer");
    cb[1] = Some(Variant::Int(17042));
    cb[2] = Some(Variant::Int(123));
    cb[3] = Some(Variant::Int(456));
    cb[4] = Some(Variant::String(b"127.0.0.1|0|test-uuid".to_vec()));
    s.callback_for(-1, cb).unwrap();
    s.take_redirect().unwrap();
    s.connected(Duration::from_secs(9));
    s.receive(&[1, 0, 0, 0], Duration::from_secs(11)).unwrap();
    s.tick(Duration::from_secs(20)).unwrap();
    assert_eq!(s.state, State::AwaitAcceptance);
    s.tick(Duration::from_secs(21)).unwrap();
    assert!(s.status().contains("after transfer"));
    assert!(s.status().contains("No application message"));
    assert!(!s.status().contains("Previous notice"));
}

#[test]
fn admission_summary_is_bounded_and_does_not_include_payloads() {
    let mut s = modern();
    s.state = State::AwaitAcceptance;
    for tag in [2, 6, 6, 99] {
        s.receive(&wire::text_packet(tag, "sensitive"), Duration::ZERO).unwrap();
    }
    assert_eq!(s.admission.summary(), "generic text=1, tracking=2, unknown=1");
    assert!(s.server_message.is_none());
    let mut notice = slots("OnAddNotification");
    notice[2] = Some(Variant::String(b"SERVER OVERLOADED sensitive".to_vec()));
    s.callback_for(-1, notice).unwrap();
    assert_eq!(s.status(), "Server overloaded. Try again later.");
    assert_eq!(s.state, State::AwaitAcceptance);
}

#[test]
fn generic_notice_and_rejection_are_handled_without_echoing_payloads() {
    let mut s = modern();
    s.state = State::AwaitAcceptance;
    s.receive(&wire::text_packet(2, "action|log\r\nmsg|SERVER OVERLOADED private-data\r\n"), Duration::ZERO).unwrap();
    assert_eq!(s.status(), "Server overloaded. Try again later.");
    assert!(s.console.iter().all(|line| !line.contains("private-data")));
    s.receive(&wire::text_packet(2, "action|logon_fail\r\nmsg|private-data\r\n"), Duration::ZERO).unwrap();
    assert!(s.logon_rejected);
    assert!(matches!(s.state, State::Failed(_)));
    assert_eq!(s.status(), "Server overloaded. Try again later.");
}

#[test]
fn update_notice_keeps_only_the_required_version() {
    for packet in [
        "action|log\r\nmsg|`4UPDATE REQUIRED!`` : The `$V5.63`` update is now available. private-data\r\n",
        "action|logon_fail\r\nmsg|`4UPDATE REQUIRED!`` : The `$V5.63`` update is now available.\r\n",
    ] {
        let mut s = modern();
        s.state = State::AwaitAcceptance;
        s.receive(&wire::text_packet(2, packet), Duration::ZERO).unwrap();
        assert_eq!(s.required_version.as_deref(), Some("5.63"));
        assert!(s.console.iter().all(|line| !line.contains("private-data")));
    }
    let mut s = modern();
    s.state = State::AwaitAcceptance;
    let mut notice = slots("OnAddNotification");
    notice[2] = Some(Variant::String(b"Update required: get V5.64 now".to_vec()));
    s.callback_for(-1, notice).unwrap();
    assert_eq!(s.required_version.as_deref(), Some("5.64"));
    // Outside admission a notice never changes the version.
    let mut s = modern();
    s.state = State::WorldLoaded;
    s.receive(&wire::text_packet(2, "action|log\r\nmsg|Update required V5.70\r\n"), Duration::ZERO).unwrap();
    assert_eq!(s.required_version, None);
}

#[test]
fn tracking_is_informational_and_preserves_last_good_values() {
    let mut s = modern();
    s.state = State::AwaitAcceptance;
    for text in [
        "eventName|100_MOBILE.START\r\nLevel| 6 \r\nGlobal_Playtime|121\nAwesomeness|42",
        "eventName|player_progression_level\nlevel|7",
        "eventName|player_progression_level\nlevel|4294967296",
        "eventName|102_PLAYER.AUTHENTICATION\nAuthentication_error|1",
        "Level|invalid\nGlobal_Playtime|-3",
    ] {
        s.receive(&wire::text_packet(6, text), Duration::ZERO).unwrap();
    }
    assert_eq!(s.stats.level, Some(7));
    assert_eq!(s.stats.global_playtime, Some(121));
    assert_eq!(s.stats.awesomeness, Some(42));
    assert_eq!(s.state, State::AwaitAcceptance);
    assert!(!s.logon_rejected);
    assert!(s.admission.summary().contains("authentication warning=1"));
    assert_eq!(s.console.iter().filter(|line| line.starts_with("Level up!")).count(), 1);
}

#[test]
fn log_requests_are_ignored_and_generic_text_cannot_trigger_world_actions() {
    let mut s = modern();
    s.state = State::AwaitAcceptance;
    s.receive(&wire::text_packet(7, "private"), Duration::ZERO).unwrap();
    s.receive(&wire::text_packet(2, "action|ignored\0action|logon_fail"), Duration::ZERO).unwrap();
    assert_eq!(s.admission.summary(), "generic text=1, log request=1");
    assert_eq!(s.state, State::AwaitAcceptance);
    assert!(s.take_outgoing().is_none());
}

#[test]
fn account_transfer_matches_working_reference_field_shape() {
    use crate::network::auth::{AccountInfo, AuthSession, SessionToken};
    let mut s = Session::with_options(
        "Probe",
        None,
        ConnectionOptions {
            profile: ProtocolVersion::Modern562,
            auth_session: Some(AuthSession {
                token: SessionToken::new("fixture-token"),
                account: AccountInfo::new("TestOne", "growtopia", 2),
                expires_in: Duration::from_secs(120),
            }),
            meta: Some("fixture-meta".into()),
            player_age: Some(22),
            gdpr: Some(1),
            ..Default::default()
        },
    )
    .unwrap();
    let mut cb = slots("OnSendToServer");
    cb[1] = Some(Variant::Int(17042));
    cb[2] = Some(Variant::Int(7));
    cb[3] = Some(Variant::Int(42));
    cb[4] = Some(Variant::String(b"127.0.0.1|door-1|uuid-1".to_vec()));
    cb[5] = Some(Variant::Int(1));
    cb[6] = Some(Variant::String(b"TestOne".to_vec()));
    s.callback_for(-1, cb).unwrap();
    s.take_redirect().unwrap();
    let text = s.login_text().unwrap();
    let keys: Vec<_> = text
        .lines()
        .map(|line| line.split_once('|').unwrap().0)
        .collect();
    assert_eq!(
        keys,
        [
            "tankIDName",
            "tankIDPass",
            "requestedName",
            "f",
            "protocol",
            "game_version",
            "fz",
            "cbits",
            "player_age",
            "GDPR",
            "FCMToken",
            "category",
            "totalPlaytime",
            "klv",
            "hash2",
            "meta",
            "fhash",
            "rid",
            "platformID",
            "deviceVersion",
            "country",
            "hash",
            "mac",
            "wk",
            "zf",
            "lmode",
            "user",
            "token",
            "UUIDToken",
            "doorID",
            "aat",
        ]
    );
    for expected in [
        "protocol|228\n",
        "game_version|5.63\n",
        "platformID|0,1,1\n",
        "lmode|1\n",
        "user|42\n",
        "token|7\n",
        "UUIDToken|uuid-1\n",
        "doorID|door-1\n",
        "aat|2\n",
        "meta|fixture-meta\n",
        "player_age|22\n",
        "GDPR|1\n",
    ] {
        assert!(text.contains(expected), "missing {expected:?} in {text:?}");
    }
    let klv = text
        .lines()
        .find_map(|line| line.strip_prefix("klv|"))
        .unwrap();
    assert_eq!(klv.len(), 32);
    assert!(klv.bytes().all(|b| b.is_ascii_hexdigit()));
}

#[test]
fn account_transfer_device_identity_is_stable_across_redirects() {
    use crate::network::auth::{AccountInfo, AuthSession, SessionToken};
    let mut s = Session::with_options(
        "Probe",
        None,
        ConnectionOptions {
            profile: ProtocolVersion::Modern562,
            auth_session: Some(AuthSession {
                token: SessionToken::new("fixture-token"),
                account: AccountInfo::new("TestOne", "growtopia", 2),
                expires_in: Duration::from_secs(120),
            }),
            ..Default::default()
        },
    )
    .unwrap();
    let transfer = |s: &mut Session, port: i32, token: i32, route: &[u8]| {
        let mut cb = slots("OnSendToServer");
        cb[1] = Some(Variant::Int(port));
        cb[2] = Some(Variant::Int(token));
        cb[3] = Some(Variant::Int(42));
        cb[4] = Some(Variant::String(route.to_vec()));
        cb[5] = Some(Variant::Int(1));
        cb[6] = Some(Variant::String(b"TestOne".to_vec()));
        s.callback_for(-1, cb).unwrap();
        s.take_redirect().unwrap();
        s.login_text().unwrap()
    };
    let first = transfer(&mut s, 17042, 7, b"127.0.0.1|door|uuid");
    let second = transfer(&mut s, 17043, -1, b"127.0.0.1||-1");
    let field = |text: &str, key: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(&format!("{key}|")))
            .unwrap()
            .to_string()
    };
    for key in ["mac", "hash", "hash2", "wk", "rid", "klv"] {
        assert_eq!(field(&first, key), field(&second, key), "{key} changed");
    }
    assert_eq!(field(&second, "token"), "7");
    assert_eq!(field(&second, "UUIDToken"), "uuid");
}

#[test]
fn unknown_modern_replacement_returns_to_selection() {
    let mut s = modern();
    s.receive(&update(5, &[2, 0, 0, 0, 0, 0, 1, 0, 255]), Duration::ZERO)
        .unwrap();
    assert_eq!(s.state, State::AwaitWorldSelect);
    assert!(s.world.is_none());
    assert!(
        s.world_entry_error
            .unwrap()
            .contains("extra 255 at tile 0; item 2")
    );
}

#[test]
fn special_requests_use_the_active_action_and_wait_for_confirmation() {
    for action in [23, 34, 49, 61, 62, 83, 91, 103, 116] {
        let mut s = modern();
        let db = Arc::make_mut(s.items.as_mut().unwrap());
        db.records[900].action = action;
        db.records[900].name = b"Translated".to_vec();
        s.inventory.add(900, 2, db).unwrap();
        s.inventory.select(900);
        assert!(s.edit_tile([2, 3]).unwrap());
        assert_eq!(
            s.take_outgoing().unwrap(),
            crate::interaction::request(3, 900, [32., 98.], [2, 3])
        );
        assert_eq!(s.inventory.quantity(900), 2);
        assert_eq!(s.world.as_ref().unwrap().tiles[26].foreground, 0);
    }
}

#[test]
fn delayed_world_burst_preserves_deadlines_and_arrival_order() {
    let mut s = modern();
    let mut packet = update(1, &hex("020002080000004f6e536574506f730103000000420000c442"));
    packet[8..12].copy_from_slice(&1i32.to_le_bytes());
    packet[24..28].copy_from_slice(&200i32.to_le_bytes());
    for i in 0..512 {
        packet[77..81].copy_from_slice(&(32.0 + i as f32 / 16.).to_le_bytes());
        s.receive(&packet, Duration::ZERO).unwrap();
    }
    assert_eq!(s.pending.len(), 512);
    s.tick(Duration::from_millis(199)).unwrap();
    assert_eq!(s.avatars.local().unwrap().position, [32., 98.]);
    s.tick(Duration::from_millis(200)).unwrap();
    assert!(s.pending.is_empty());
    assert_eq!(s.avatars.local().unwrap().position, [32. + 511. / 16., 98.]);
    s.request_selector();
    s.receive(&packet, Duration::from_millis(201)).unwrap();
    assert!(s.pending.is_empty());
}

#[test]
fn standing_door_pointer_sends_one_activation_instead_of_punching() {
    for id in [1682, 12, 11136] {
        let mut s = modern();
        s.inventory.selected = 18;
        s.world.as_mut().unwrap().tiles[25].foreground = id;
        assert_eq!(s.standing_door(), Some([1, 3]));
        assert!(s.primary_pointer([48., 112.], true).unwrap());
        assert_eq!(s.take_outgoing().unwrap(), crate::interaction::request(7, 0, [0.; 2], [1, 3]));
        s.tick(Duration::from_millis(300)).unwrap();
        assert!(!s.primary_pointer([48., 112.], false).unwrap());
        assert!(s.take_outgoing().is_none());
    }
}

#[test]
fn checkpoint_contact_waits_for_local_confirmation_and_ignores_portal_cooldown() {
    let mut s = modern();
    Arc::make_mut(s.items.as_mut().unwrap()).records[1770].action = 27;
    let tiles = &mut s.world.as_mut().unwrap().tiles;
    tiles[25].foreground = 1770;
    tiles[26].foreground = 410;
    tiles[24].foreground = 12;
    assert!(s.activate_tile([0, 3]).unwrap());
    s.take_outgoing().unwrap();
    assert_eq!(s.standing_door(), None);
    s.activation_contact();
    s.activation_contact();
    assert_eq!(s.take_outgoing().unwrap(), crate::interaction::request(7, 0, [0.; 2], [1, 3]));
    assert!(s.take_outgoing().is_none());
    assert_eq!(s.doors.checkpoint, None);
    let mut reply = slots("SetRespawnPos");
    reply[1] = Some(Variant::UInt(25));
    s.callback_for(2, reply.clone()).unwrap();
    assert_eq!(s.doors.checkpoint, None);
    s.callback_for(1, reply).unwrap();
    assert_eq!(s.doors.checkpoint, Some(25));
    s.avatars.actors.get_mut(&1).unwrap().position[0] = 64.;
    s.activation_contact();
    assert_eq!(s.take_outgoing().unwrap(), crate::interaction::request(7, 0, [0.; 2], [2, 3]));
    assert_eq!(s.doors.checkpoint, Some(25));
}

#[test]
fn an_ignored_portal_only_works_when_clicked() {
    let mut s = modern();
    Arc::make_mut(s.items.as_mut().unwrap()).records[2000].action = 26;
    s.world.as_mut().unwrap().tiles[25].foreground = 2000;
    while s.take_outgoing().is_some() {}
    s.avatars.actors.get_mut(&1).unwrap().controls.contact.portals = false;
    s.activation_contact();
    assert!(s.take_outgoing().is_none());
    // Turning the switch off while in the portal does not use it either.
    s.avatars.actors.get_mut(&1).unwrap().controls.contact.portals = true;
    s.activation_contact();
    assert!(s.take_outgoing().is_none());
    s.avatars.actors.get_mut(&1).unwrap().controls.contact.portals = false;
    assert_eq!(s.standing_door(), Some([1, 3]));
    assert!(s.activate_tile([1, 3]).unwrap());
    assert_eq!(s.take_outgoing().unwrap(), crate::interaction::request(7, 0, [0.; 2], [1, 3]));
}

#[test]
fn confirmed_checkpoint_moves_glow_and_plays_sound_once() {
    let mut s = modern();
    let db = Arc::make_mut(s.items.as_mut().unwrap());
    for id in [410, 1770] {
        let item = &mut db.records[id];
        item.action = 27;
        item.audio_volume = if id == 410 { 100 } else { 400 };
        item.extra_file = b"audio/teleport.wav".to_vec();
    }
    let tiles = &mut s.world.as_mut().unwrap().tiles;
    tiles[25].foreground = 410;
    tiles[26].foreground = 1770;
    let frame = |s: &Session, index, ms| {
        crate::tile_visuals::timed_world_frame(
            s.world.as_ref().unwrap(), s.items.as_ref().unwrap(), index, false,
            Duration::from_millis(ms),
        )[0]
    };
    let base = frame(&s, 25, 0);
    let mut reply = slots("SetRespawnPos");
    reply[1] = Some(Variant::UInt(25));
    s.callback_for(1, reply.clone()).unwrap();
    assert_eq!(frame(&s, 25, 99), base + 2);
    assert_eq!(frame(&s, 25, 100), base + 1);
    s.callback_for(1, reply.clone()).unwrap();
    assert_eq!(s.sounds.len(), 1);
    reply[1] = Some(Variant::UInt(26));
    s.callback_for(1, reply).unwrap();
    assert_eq!(frame(&s, 25, 200), base);
    assert_eq!(frame(&s, 26, 399), base + 2);
    assert_eq!(frame(&s, 26, 400), base + 1);
}

#[test]
fn modern_character_state_targets_the_actor_and_validates_before_applying() {
    let mut s = modern();
    let mut packet = crate::interaction::request(20, 0x01000002, [1200., 200.], [0, 0]);
    packet[8..12].copy_from_slice(&2i32.to_le_bytes());
    packet[16..20].copy_from_slice(&0x00040000u32.to_le_bytes());
    packet[36..40].copy_from_slice(&310f32.to_le_bytes());
    packet[40..44].copy_from_slice(&700f32.to_le_bytes());
    s.receive(&packet, Duration::ZERO).unwrap();
    assert_eq!(s.avatars.local().unwrap().state, [0, 0]);
    packet[8..12].copy_from_slice(&1i32.to_le_bytes());
    s.receive(&packet, Duration::ZERO).unwrap();
    assert_eq!(s.avatars.local().unwrap().state, [0x01000002, 0x40000]);
    packet[24..28].fill(0);
    packet[40..44].copy_from_slice(&f32::NAN.to_le_bytes());
    assert!(s.receive(&packet, Duration::ZERO).is_err());
    assert_eq!(s.avatars.local().unwrap().state, [0x01000002, 0x40000]);
}

#[test]
fn picker_preserves_vending_context_and_back_is_local() {
    let mut s = modern();
    s.inventory.add(370, 3, s.items.as_ref().unwrap()).unwrap();
    let d = crate::dialog::Dialog::parse_for_profile(
        b"embed_data|tilex|7\nembed_data|tiley|41\nadd_item_picker|itemID|Select Item|Select an item|\nend_dialog|vending|Cancel||",
        ProtocolVersion::Modern562,
    ).unwrap();
    let i = d.records.len() - 1;
    s.dialog = Some(d.clone());
    assert!(s.click_dialog_button(i));
    assert!(s.take_outgoing().is_none());
    s.close_dialog(false);
    assert_eq!(s.dialog, Some(d));
    assert!(s.click_dialog_button(i));
    assert!(s.picking_item());
    assert!(!s.pick_inventory_item(999));
    assert!(!s.pick_inventory_item(18));
    assert!(s.take_outgoing().is_none());
    let selected = s.inventory.selected;
    let reply = s.dialog.as_ref().unwrap().picker_response(370).unwrap();
    assert!(reply.contains("tilex|7") && reply.contains("tiley|41") && reply.ends_with("itemID|370\n"), "{reply}");
    assert!(!reply.contains("buttonClicked"));
    assert!(s.pick_inventory_item(370));
    assert!(!s.pick_inventory_item(370));
    assert!(!s.picking_item());
    assert_eq!(s.inventory.selected, selected);
    assert_eq!(s.inventory.quantity(370), 3);
}

#[test]
fn lock_double_click_requests_one_activation_and_waits_for_server() {
    let mut s = modern();
    for id in [242, 1796, 7188] {
        Arc::make_mut(s.items.as_mut().unwrap()).records[id as usize].action = 3;
        s.inventory.add(id, 100, s.items.as_ref().unwrap()).unwrap();
        s.select_item(id).unwrap();
        s.avatars.visual_time += Duration::from_secs(1);
        assert!(s.take_outgoing().is_none());
        s.select_item(id).unwrap();
        assert_eq!(s.take_outgoing().unwrap(), crate::interaction::request(10, id.into(), [0.,0.], [0,0]));
        assert_eq!(s.inventory.quantity(id), 100);
        s.select_item(id).unwrap();
        assert!(s.take_outgoing().is_none());
    }
}

#[test]
fn explicit_join_survives_one_transfer_selector_only() {
    let mut s = modern();
    s.join_world("OTHER").unwrap();
    let request = s.take_outgoing().unwrap();
    let mut menu = slots("OnRequestWorldSelectMenu");
    menu[1] = Some(Variant::String(b"add_filter|\n".to_vec()));
    s.state = State::AwaitWorldSelect;
    s.callback_for(-1, menu.clone()).unwrap();
    assert_eq!(s.state, State::JoiningWorld);
    assert_eq!(s.take_outgoing().unwrap(), request);
    s.state = State::AwaitWorldSelect;
    s.callback_for(-1, menu).unwrap();
    assert_eq!(s.state, State::WorldSelectReady);
    assert!(s.take_outgoing().is_none());
}

/// 5.63 game packet 17 (FUN_140564500 case 17 -> 140569a20) becomes an
/// OnParticleEffect call built from header fields, delayed by header +0x14.
#[test]
fn packet_17_schedules_a_particle_effect_from_header_fields() {
    fn packet(id_field: i32, delay: i32, float_id: f32) -> Vec<u8> {
        let mut b = update(17, &[]);
        b[8..12].copy_from_slice(&id_field.to_le_bytes());
        b[24..28].copy_from_slice(&delay.to_le_bytes());
        // Payload +0x18/+0x1c position, +0x20 scale, +0x24 effect (proto >= 44), +0x28.
        for (offset, value) in [(28, 80f32), (32, 112.), (36, 1.), (40, float_id), (44, 0.)] {
            b[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }
        b
    }
    let mut s = modern();
    s.receive(&packet(267, 0, 0.), Duration::ZERO).unwrap();
    assert!(s.interaction_hint.contains("Particle effect 267"), "{}", s.interaction_hint);

    let mut s = modern();
    s.receive(&packet(267, 250, 0.), Duration::ZERO).unwrap();
    assert!(s.interaction_hint.is_empty());
    let (due, net_id, slots) = s.pending.last().unwrap();
    assert_eq!((*due, *net_id), (Duration::from_millis(250), -1));
    assert_eq!(slots[1], Some(Variant::UInt(267)));
    assert_eq!(slots[2], Some(Variant::Vec2([80., 112.])));
    assert_eq!(slots[4], Some(Variant::Float(1.)));

    // From server_data proto 44 the effect comes from the float at +0x24.
    let mut s = modern();
    s.options.server_proto = 44;
    s.receive(&packet(7, 0, 267.9), Duration::ZERO).unwrap();
    assert!(s.interaction_hint.contains("Particle effect 267"), "{}", s.interaction_hint);
}

/// 5.63 packet 20 (140521790) zeroes the packet-45 flags and the jump charge.
#[test]
fn character_state_clears_extra_jump_mods() {
    let mut s = modern();
    let mut mods = update(45, &[5]);
    mods[8..12].copy_from_slice(&1i32.to_le_bytes());
    s.receive(&mods, Duration::ZERO).unwrap();
    assert!(s.avatars.actors[&1].charge_jump && s.avatars.actors[&1].drop_jump);
    let mut state = update(20, &[]);
    state[8..12].copy_from_slice(&1i32.to_le_bytes());
    state[6..8].copy_from_slice(&[0x80, 0x80]);
    s.receive(&state, Duration::ZERO).unwrap();
    assert!(!s.avatars.actors[&1].charge_jump && !s.avatars.actors[&1].drop_jump);
}

/// 5.63 packet 18 (140565fe1) stores +0x2c as the avatar's eIconState; the local
/// player sends it only on change (Android NetAvatar::SetAndBroadcastIconState).
#[test]
fn packet_18_sets_icon_state_and_local_changes_are_broadcast_once() {
    let mut s = modern();
    let mut icon = update(18, &[]);
    icon[8..12].copy_from_slice(&1i32.to_le_bytes());
    icon[48..52].copy_from_slice(&2i32.to_le_bytes());
    s.receive(&icon, Duration::ZERO).unwrap();
    assert_eq!(s.avatars.actors[&1].icon_state, 2);

    let mut s = modern();
    s.set_icon_state(1);
    let sent = s.take_outgoing().unwrap();
    assert_eq!(sent, chat::icon_state_packet(1, 1));
    assert_eq!((sent[4], &sent[8..12], &sent[48..52]), (18, &1i32.to_le_bytes()[..], &1i32.to_le_bytes()[..]));
    s.set_icon_state(1);
    assert!(s.take_outgoing().is_none());

    use crate::network::session::local_icon_state as icon_for;
    assert_eq!(icon_for(false, true, "hello"), 1);
    assert_eq!(icon_for(false, true, "/help"), 0);
    assert_eq!(icon_for(false, true, ":)"), 0);
    assert_eq!(icon_for(false, true, ""), 0);
    assert_eq!(icon_for(true, true, "hello"), 2);
    assert_eq!(icon_for(false, false, "hello"), 0);
}

/// 5.63 OnSendFavItemsList (14055a390), OnFavItemUpdated (14055a240) and the FAV
/// button (140769110): list replaces flags, update sets flag == 1, and a request for
/// the same item is refused for 1000 ms.
#[test]
fn favourites_follow_the_server_and_requests_are_rate_limited() {
    let mut s = modern();
    s.inventory.order = vec![2, 18];
    s.inventory.selected = 2;
    let mut list = slots("OnSendFavItemsList");
    list[1] = Some(Variant::String(b"2,5,99999,abc,".to_vec()));
    list[2] = Some(Variant::UInt(20));
    s.callback_for(-1, list).unwrap();
    assert_eq!(s.inventory.favourites.iter().copied().collect::<Vec<_>>(), vec![2, 5]);
    assert_eq!(s.inventory.favourite_limit, Some(20));

    let mut update = slots("OnFavItemUpdated");
    update[1] = Some(Variant::Int(5));
    update[2] = Some(Variant::Int(0));
    s.callback_for(-1, update).unwrap();
    assert!(!s.inventory.favourites.contains(&5));

    s.hud_request("favourite").unwrap();
    assert_eq!(
        s.take_outgoing().unwrap(),
        wire::text_packet(2, "action|itemfavourite\n|itemID|2\n")
    );
    s.hud_request("favourite").unwrap();
    assert!(s.take_outgoing().is_none(), "pending request blocks a second one");
    s.clock += Duration::from_millis(1001);
    s.hud_request("favourite").unwrap();
    assert!(s.take_outgoing().is_some());
}

#[test]
fn walk_in_tiles_follow_the_native_last_portal_rules() {
    let mut s = modern();
    let activate = |x: i32| crate::interaction::request(7, 0, [0.; 2], [x, 3]);
    // Single-use tile: one request until the avatar stands on another kind of tile.
    s.world.as_mut().unwrap().tiles[25].foreground = 1508;
    s.activation_contact();
    s.activation_contact();
    assert_eq!(s.take_outgoing().unwrap(), activate(1));
    assert!(s.take_outgoing().is_none());
    // 2994 is missing from the native reset exclusions, so it asks on every update
    // (after one update that still sees the 1508 index as the last portal).
    s.world.as_mut().unwrap().tiles[25].foreground = 2994;
    s.activation_contact();
    assert!(s.take_outgoing().is_none());
    s.activation_contact();
    s.activation_contact();
    assert_eq!(s.take_outgoing().unwrap(), activate(1));
    assert_eq!(s.take_outgoing().unwrap(), activate(1));
    assert!(s.take_outgoing().is_none());
    // Race flags: the start flag only outside a race, the end flag only during one.
    s.world.as_mut().unwrap().tiles[25].foreground = 430;
    s.activation_contact();
    assert!(s.take_outgoing().is_none());
    s.world.as_mut().unwrap().tiles[25].foreground = 0;
    s.activation_contact();
    let mut start = slots("OnRaceStart");
    start[0] = Some(Variant::String(b"OnRaceStart".to_vec()));
    s.callback_for(1, start).unwrap();
    s.world.as_mut().unwrap().tiles[25].foreground = 430;
    s.activation_contact();
    assert_eq!(s.take_outgoing().unwrap(), activate(1));
    // 3270 bounces a fast-falling avatar once and asks for activation.
    s.world.as_mut().unwrap().tiles[25].foreground = 3270;
    s.avatars.local_mut().unwrap().velocity[1] = 301.;
    s.activation_contact();
    assert_eq!(s.take_outgoing().unwrap(), activate(1));
    assert_eq!(s.avatars.local().unwrap().velocity[1], -225.);
    s.activation_contact();
    assert!(s.take_outgoing().is_none());
    // A moderator ghost (OnDataConfig mod flag and state bit 0) skips the race flags.
    s.world.as_mut().unwrap().tiles[25].foreground = 0;
    s.activation_contact();
    s.avatars.local_mut().unwrap().state[0] |= 1;
    let mut config = slots("OnDataConfig");
    config[1] = Some(Variant::UInt(1));
    s.callback_for(1, config).unwrap();
    assert!(s.avatars.local().unwrap().extra.is_mod);
    s.world.as_mut().unwrap().tiles[25].foreground = 430;
    s.activation_contact();
    assert!(s.take_outgoing().is_none());
}

#[test]
fn planting_and_harvesting_shoes_act_on_the_tile_underfoot() {
    let mut s = modern();
    s.inventory.add(5, 4, s.items.as_ref().unwrap()).unwrap();
    s.inventory.selected = 5;
    let width = s.world.as_ref().unwrap().width as usize;
    // Standing tile 25 is empty; make the tile below solid.
    {
        let tiles = &mut s.world.as_mut().unwrap().tiles;
        tiles[25].foreground = 0;
        tiles[25 + width].foreground = 1;
    }
    let p = s.avatars.local_mut().unwrap();
    p.clothing[3] = 5022;
    p.grounded = true;
    p.velocity = [0., 0.];
    s.activation_contact();
    assert!(s.take_outgoing().is_none(), "standing still plants nothing");
    s.avatars.local_mut().unwrap().velocity[0] = 100.;
    s.activation_contact();
    let packet = s.take_outgoing().unwrap();
    assert_eq!(packet[4], 3);
    assert_eq!(u32::from_le_bytes(packet[24..28].try_into().unwrap()), 5);
    // The punch reload blocks a second request at once.
    s.activation_contact();
    assert!(s.take_outgoing().is_none());
    // Harvesting shoes punch a ripe tree without moving.
    s.next_edit = Duration::ZERO;
    {
        let now = s.clock;
        let items = Arc::make_mut(s.items.as_mut().unwrap());
        items.records[5].grow_time = 10;
        let tile = &mut s.world.as_mut().unwrap().tiles[25];
        tile.foreground = 5;
        tile.extra = Some(crate::world::TileExtra::Tree(crate::world::TreeGrowth::new(11, 1, now)));
    }
    let p = s.avatars.local_mut().unwrap();
    p.clothing[3] = 898;
    p.velocity = [0., 0.];
    s.activation_contact();
    let packet = s.take_outgoing().unwrap();
    assert_eq!(u32::from_le_bytes(packet[24..28].try_into().unwrap()), 18);
}

#[test]
fn packet_29_positions_unfreezes_and_plays_the_door_sound() {
    let mut s = modern();
    let mut b = update(29, &[]);
    b[28..32].copy_from_slice(&64f32.to_le_bytes());
    b[32..36].copy_from_slice(&96f32.to_le_bytes());
    for (id, kind, file) in [(1i32, 0i32, "audio/door_open.wav"), (1, 1, "audio/teleport.wav")] {
        s.avatars.actors.get_mut(&id).unwrap().set_freeze_state(1);
        s.avatars.zoom = 4.;
        b[8..12].copy_from_slice(&id.to_le_bytes());
        b[24..28].copy_from_slice(&kind.to_le_bytes());
        let at = s.clock;
        s.receive(&b, at).unwrap();
        let actor = &s.avatars.actors[&id];
        assert_eq!(actor.position, [64., 96.]);
        assert!(!actor.frozen);
        // OnZoomCamera(10000, 1000) eases to the best zoom over a second.
        s.tick(at + Duration::from_millis(1100)).unwrap();
        assert_eq!(s.avatars.zoom, 2.);
        let sounds = s.take_positioned_sounds();
        assert_eq!(sounds.len(), 1);
        assert_eq!(sounds[0].file, file);
        assert_eq!(sounds[0].at, [64., 96.]);
    }
    b[8..12].copy_from_slice(&999i32.to_le_bytes());
    s.avatars.zoom = 4.;
    s.receive(&b, Duration::ZERO).unwrap();
    assert!(s.positioned_sounds.is_empty());
    assert_eq!(s.avatars.zoom, 4.);
}

#[test]
fn npcs_arrive_take_punches_and_kill() {
    let mut s = modern();
    let npc = |event: u8, kind: u8, id: u8, at: [f32; 2], b: i32| {
        let mut p = update(34, &[]);
        p[5..8].copy_from_slice(&[kind, id, event]);
        for (offset, v) in [(28, at[0]), (32, at[1]), (36, at[0]), (40, at[1])] {
            p[offset..offset + 4].copy_from_slice(&v.to_le_bytes());
        }
        p[52..56].copy_from_slice(&b.to_le_bytes());
        p
    };
    s.world.as_mut().unwrap().serialization = Some(crate::world::ModernWorldSerialization {
        pre_tiles: [0; 5],
        base_weather: 0,
        current_weather: 0,
        suffix: [0; 36],
        v28_tail: None,
        modifiers: Vec::new(),
        npcs: Default::default(),
        steam: Default::default(),
        object_counter_verified: false,
    });
    let center = s.avatars.local().unwrap().center_point();
    s.receive(&npc(2, 9, 3, center, 0), Duration::ZERO).unwrap();
    let npcs = |s: &Session| s.world.as_ref().unwrap().serialization.as_ref().unwrap().npcs.clone();
    assert_eq!(npcs(&s).get(3).unwrap().kind, 9);
    let hit = s.punch_npc(center).unwrap();
    assert_eq!(hit[4..8], [34, 0, 3, 8]);
    s.receive(&npc(9, 0, 3, center, 0), Duration::ZERO).unwrap();
    assert_eq!(s.avatars.effects.native.iter().count(), 4);
    s.receive(&npc(1, 0, 3, center, 0), Duration::ZERO).unwrap();
    assert!(npcs(&s).0.is_empty() && s.punch_npc(center).is_none());
    // Type 21 takes its name from the server's list and asks for the item it shows.
    let mut names = slots("OnSetNpcXMLIndexes");
    names[1] = Some(Variant::String(b"Chest|HiddenObject".to_vec()));
    s.callback_for(-1, names).unwrap();
    let revision = s.scene_revision;
    let mut hidden = npc(2, crate::npcs::XML, 5, center, 98);
    hidden[48..52].copy_from_slice(&2i32.to_le_bytes());
    s.receive(&hidden, Duration::ZERO).unwrap();
    assert_eq!(npcs(&s).items().collect::<Vec<_>>(), [98]);
    assert_eq!(s.scene_revision, revision + 1);
    s.receive(&npc(1, 0, 5, center, 0), Duration::ZERO).unwrap();
    // A blast on the avatar asks for a respawn without naming a tile.
    s.receive(&npc(2, 8, 4, center, 0), Duration::ZERO).unwrap();
    s.tick_npcs_and_particles(0.01);
    let player = s.avatars.local().unwrap();
    assert!(player.dead && player.npc_death && player.contact_death.is_none());
}

/// Game packet 34 event 5 for player `target`.
fn player_effect(kind: u8, amount: u8, target: i32) -> Vec<u8> {
    let mut p = update(34, &[]);
    p[5..8].copy_from_slice(&[kind, amount, 5]);
    p[48..52].copy_from_slice(&target.to_le_bytes());
    p
}

#[test]
fn pow_stones_kill_only_the_local_avatar_while_it_burps() {
    // 5.63 1405504e2 to 14055055a: kind 1 on render action 0x1a.
    let mut s = modern();
    let state = |s: &Session| s.avatars.local().map(|p| (p.dead, p.npc_death)).unwrap();
    s.receive(&player_effect(1, 0, 1), Duration::ZERO).unwrap();
    assert_eq!(state(&s), (false, false), "not burping");
    s.receive(&player_effect(0, 1, 1), Duration::ZERO).unwrap();
    s.receive(&player_effect(1, 0, 9), Duration::ZERO).unwrap();
    assert_eq!(state(&s), (false, false), "somebody else's stones");
    s.receive(&player_effect(1, 0, 1), Duration::ZERO).unwrap();
    assert_eq!(state(&s), (true, true));
    assert!(s.avatars.local().unwrap().contact_death.is_none());
}

#[test]
fn neutron_gun_punches_reach_the_server_on_empty_tiles() {
    // 5.63 14057d49b: hand item 3716 is the exception to the rule for empty tiles.
    // The bare hand does reach a tile that holds something.
    for (hand, block, sent) in [(0, 0, false), (0, 1, true), (3716, 0, true)] {
        let mut s = modern();
        s.inventory.stacks.insert(18, crate::inventory::Stack { amount: 1, flags: 0 });
        assert!(s.inventory.select(18));
        let start = s.avatars.local().unwrap().position;
        let tile = [(start[0] / 32.) as i32 + 1, (start[1] / 32.) as i32];
        let world = s.world.as_mut().unwrap();
        let i = crate::interaction::index(world, tile).unwrap();
        (world.tiles[i].foreground, world.tiles[i].background) = (block, 0);
        let player = s.avatars.local_mut().unwrap();
        (player.clothing[5], player.clothing[6]) = (hand, 3714);
        s.edit_tile(tile).unwrap();
        assert_eq!(s.take_outgoing().is_some(), sent, "hand item {hand}, block {block}");
    }
}

#[test]
fn thrown_dropped_and_collected_items_fly() {
    let mut s = modern();
    let packet = |subtype: u8, mode: u8, ints: &[(usize, i32)], floats: &[(usize, f32)]| {
        let mut p = update(subtype, &[]);
        p[7] = mode;
        for &(o, v) in ints {
            p[4 + o..8 + o].copy_from_slice(&v.to_le_bytes());
        }
        for &(o, v) in floats {
            p[4 + o..8 + o].copy_from_slice(&v.to_le_bytes());
        }
        p
    };
    let center = s.avatars.local().unwrap().center_point();
    let at = Duration::from_secs(1);
    let last = |s: &Session| {
        let f = s.avatars.effects.seed_flights().last().unwrap();
        (f.item, f.count, f.goal, f.position, f.destination)
    };
    use crate::interaction_effects::Goal;
    // Packet 19: item +0x2c, count +0x30, player +8.
    let base = [(8, 1), (0x2c, 2), (0x30, 3)];
    let run = |s: &mut Session, p: Vec<u8>, at: Duration| {
        s.receive(&p, at).unwrap();
        for (due, net_id, slots) in std::mem::take(&mut s.pending) {
            assert_eq!(due, at);
            s.callback_for(net_id, slots).unwrap();
        }
    };
    run(&mut s, packet(19, 4, &base, &[(0x18, 50.), (0x1c, 60.)]), at);
    assert_eq!(last(&s), (2, 3, Goal::Place, center, [50., 60.]));
    run(&mut s, packet(19, 5, &base, &[(0x18, 50.), (0x1c, 60.)]), at);
    assert_eq!(last(&s), (2, 3, Goal::Player(1), [50., 60.], center));
    run(&mut s, packet(19, 3, &[(4, 1), (8, 1), (0x2c, 2), (0x30, 1)], &[]), at);
    assert_eq!(last(&s), (2, 1, Goal::Player(1), center, center));
    run(&mut s, packet(19, 6, &base, &[(0x18, 50.), (0x1c, 60.), (0x20, 7.), (0x24, 8.)]), at);
    assert_eq!(last(&s), (2, 3, Goal::Place, [7., 8.], [50., 60.]));
    // A missing player or item, and the named screen element of mode 7, do nothing.
    let n = s.avatars.effects.seed_flights().count();
    for (mode, ints) in [(4, [(8, 9), (0x2c, 2), (0x30, 1)]), (4, [(8, 1), (0x2c, -5), (0x30, 1)]), (7, base)] {
        run(&mut s, packet(19, mode, &ints, &[]), at);
    }
    assert_eq!(s.avatars.effects.seed_flights().count(), n);
    // A drop flies from its owner; collecting it flies it to the bottom of the screen.
    s.view = Some([0., 0., 1024., 768.]);
    run(&mut s, packet(14, 0, &[(4, -1), (8, 1), (0x14, 2)], &[(0x10, 4.), (0x18, 40.), (0x1c, 48.)]), at);
    assert_eq!(last(&s), (2, 4, Goal::Place, center, [40., 48.]));
    let uid = s.world.as_ref().unwrap().last_object_uid as i32;
    run(&mut s, packet(19, 2, &[(8, -1), (0x2c, uid)], &[(0x18, 80.), (0x1c, 48.)]), at);
    assert_eq!(s.world.as_ref().unwrap().objects.last().unwrap().x, 80.);
    run(&mut s, packet(14, 0, &[(4, 1), (8, -1), (0x14, uid)], &[]), at);
    assert_eq!(last(&s), (2, 4, Goal::Screen, [80., 48.], [512., 768.]));
}

#[test]
fn fishing_messages_cast_and_reel_in() {
    let mut s = modern();
    let packet = |mode: u8| {
        let mut p = update(31, &[]);
        p[7] = mode;
        p[8..12].copy_from_slice(&1i32.to_le_bytes());
        p[48..52].copy_from_slice(&3i32.to_le_bytes());
        p[52..56].copy_from_slice(&4i32.to_le_bytes());
        p
    };
    s.receive(&packet(0), Duration::ZERO).unwrap();
    assert_eq!(s.avatars.local().unwrap().pose.emote(), Some(crate::emotes::Emote::Fishing));
    s.receive(&packet(1), Duration::ZERO).unwrap();
    assert!(s.avatars.local().unwrap().pose.emote().is_some());
    s.receive(&packet(2), Duration::ZERO).unwrap();
    assert_eq!(s.avatars.local().unwrap().pose.emote(), None);
}

#[test]
fn the_lock_bank_opens_from_its_route_and_shows_the_reply() {
    let mut s = modern();
    while s.take_outgoing().is_some() {}
    let mut cb = slots("OnDialogRequestRML");
    cb[1] = Some(Variant::String(b"show_world_lock_storage".to_vec()));
    s.callback_for(-1, cb).unwrap();
    assert!(s.storage.is_open() && s.dialog_open());
    let page = b"action|worldlock_storage_getpage\npageIndex|-1\n";
    let sent = s.take_outgoing().expect("asks for the first page");
    assert!(sent.windows(page.len()).any(|part| part == page));
    // No auctions, 5 free, 5 in all, none held back, first page.
    let mut cb = slots("OnWorldLockStorageResponse");
    cb[1] = Some(Variant::String(vec![0x95, 0x90, 5, 5, 0, 0]));
    s.callback_for(-1, cb).unwrap();
    assert!(s.storage.is_open());
    s.storage.close();
    assert!(!s.dialog_open());
}

#[test]
fn a_dialog_group_keeps_one_box_while_the_session_runs() {
    let mut s = modern();
    let text = b"add_checkbox|checkbox_spring0|Spring|1|\nadd_checkbox|checkbox_summer0|Summer|0|\nend_dialog|dialog_cernuous_mask|Cancel|OK|\n";
    s.dialog = Some(crate::dialog::Dialog::parse_for_profile(text, s.profile).unwrap());
    s.tick(Duration::from_millis(200)).unwrap();
    s.dialog.as_mut().unwrap().checkboxes[1].checked = true;
    s.tick(Duration::from_millis(220)).unwrap();
    let boxes = &s.dialog.as_ref().unwrap().checkboxes;
    assert_eq!([boxes[0].checked, boxes[1].checked], [false, true]);
}

#[test]
fn a_used_door_holds_the_player_until_any_answer() {
    for answer in [true, false] {
        let mut s = modern();
        Arc::make_mut(s.items.as_mut().unwrap()).records[12].action = 2;
        let tile = [1, 3];
        s.world.as_mut().unwrap().tiles[25].foreground = 12;
        let position = s.avatars.local().unwrap().position;
        assert!(s.activate_tile(tile).unwrap());
        assert_eq!(s.avatars.local().unwrap().freeze_state, 1);
        assert!(!s.activate_tile(tile).unwrap(), "no second request");
        if answer {
            let mut cb = slots("OnSetPos");
            cb[1] = Some(Variant::Vec2(position));
            let id = s.avatars.local_id.unwrap();
            s.callback_for(id, cb).unwrap();
        } else {
            let late = s.clock + Duration::from_secs(4);
            s.check_activation_timeout(late);
        }
        assert_eq!(s.avatars.local().unwrap().freeze_state, 0);
    }
}

#[test]
fn the_server_opens_the_tutorial_popup_and_locks_the_camera() {
    let mut s = modern();
    while s.take_outgoing().is_some() {}
    let mut cb = slots("ShowStartFTUEPopup");
    cb[1] = Some(Variant::String(b"Hi".to_vec()));
    cb[2] = Some(Variant::String(b"Play".to_vec()));
    s.callback_for(-1, cb).unwrap();
    assert!(s.dialog_open());
    let todo = s.guide.click(crate::guide_popups::Click::ClosePopup);
    assert_eq!(s.guide_do(todo), None);
    let answer = b"ftue_start_popup_close";
    assert!(s.take_outgoing().unwrap().windows(answer.len()).any(|part| part == answer));
    assert!(!s.dialog_open());
    let lock = |on| {
        let mut cb = slots("OnFTUECameraLock");
        cb[1] = Some(Variant::Int(on));
        cb[2] = Some(Variant::Vec2([96., 64.]));
        cb[3] = Some(Variant::Vec2([1., 1.]));
        cb[4] = Some(Variant::Int(0));
        cb
    };
    s.callback_for(-1, lock(1)).unwrap();
    s.follow_guide_camera();
    assert_eq!(s.avatars.locked_focus, Some([96., 64.]));
    s.callback_for(-1, lock(0)).unwrap();
    s.follow_guide_camera();
    assert_eq!(s.avatars.locked_focus, None);
}

#[test]
fn chat_shows_the_emoticons_the_server_listed() {
    let mut s = modern();
    let talk = || {
        let mut cb = slots("OnConsoleMessage");
        cb[1] = Some(Variant::String(b"buying (wl)".to_vec()));
        cb
    };
    s.callback_for(-1, talk()).unwrap();
    assert_eq!(s.console.back().unwrap(), "buying (wl)");
    // As captured live on 5.59: a time value, then the table.
    let mut cb = slots("OnEmoticonDataChanged");
    cb[1] = Some(Variant::Int(1));
    cb[2] = Some(Variant::String("(wl)|\u{101}|0&(yes)|\u{102}|0".as_bytes().to_vec()));
    s.callback_for(-1, cb).unwrap();
    s.callback_for(-1, talk()).unwrap();
    assert_eq!(s.console.back().unwrap(), "buying \u{101}");
    s.push_bubble(1, "(yes)".into(), [0, 0]);
    assert_eq!(s.talk_bubbles.back().unwrap().text, "\u{102}");
}

#[test]
fn the_server_sets_and_shows_the_pearls() {
    let mut s = modern();
    let mut cb = slots("OnSetPearl");
    cb[1] = Some(Variant::Int(1250));
    s.callback_for(-1, cb).unwrap();
    assert!(s.pearls == 1250 && !s.shows_pearls);
    s.callback_for(-1, slots("ShowPearlCurrency")).unwrap();
    assert!(s.shows_pearls);
    s.callback_for(-1, slots("HidePearlCurrency")).unwrap();
    assert!(!s.shows_pearls);
}
