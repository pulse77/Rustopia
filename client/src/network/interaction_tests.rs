//! Session-level protocol checks; authoritative updates must precede state edits.
use super::{
    session::{CONSOLE_HISTORY_LIMIT, Session, State},
    wire::{self, Message},
};
use std::{sync::Arc, time::Duration};

fn packet(subtype: u8, actor: i32) -> Vec<u8> {
    let mut bytes = vec![0; 60];
    bytes[..4].copy_from_slice(&4u32.to_le_bytes());
    bytes[4] = subtype;
    integer(&mut bytes, 4, actor);
    bytes
}
fn integer(bytes: &mut [u8], offset: usize, value: i32) {
    bytes[offset + 4..offset + 8].copy_from_slice(&value.to_le_bytes());
}
fn float(bytes: &mut [u8], offset: usize, value: f32) {
    bytes[offset + 4..offset + 8].copy_from_slice(&value.to_le_bytes());
}
fn inventory_packet(entries: &[(u16, u8, u8)]) -> Vec<u8> {
    let mut bytes = packet(9, 1);
    integer(&mut bytes, 12, 8);
    integer(&mut bytes, 52, (6 + entries.len() * 4) as i32);
    bytes.push(0);
    bytes.extend_from_slice(&20u32.to_le_bytes());
    bytes.push(entries.len() as u8);
    for (id, amount, flags) in entries {
        bytes.extend_from_slice(&id.to_le_bytes());
        bytes.extend_from_slice(&[*amount, *flags]);
    }
    bytes
}
fn tile_packet(actor: i32, id: i32, tile: [i32; 2]) -> Vec<u8> {
    let mut bytes = packet(3, actor);
    integer(&mut bytes, 20, id);
    integer(&mut bytes, 44, tile[0]);
    integer(&mut bytes, 48, tile[1]);
    bytes
}
fn object_packet(actor: i32, value: i32, amount: f32, position: [f32; 2], uid: i32) -> Vec<u8> {
    let mut bytes = packet(14, actor);
    integer(&mut bytes, 8, uid);
    integer(&mut bytes, 20, value);
    float(&mut bytes, 16, amount);
    float(&mut bytes, 24, position[0]);
    float(&mut bytes, 28, position[1]);
    bytes
}
fn session() -> Session {
    let (world, mut items, player) = crate::avatar::tests::scene();
    let template = items.records[0].clone();
    for id in 2..113 {
        let mut item = template.clone();
        item.id = id;
        item.max_amount = 200;
        items.records.push(item);
    }
    items.records[2].action = 17; // ordinary foreground
    items.records[2].break_hits = 18;
    items.records[2].reset_time = 8;
    items.records[4].action = 18; // ordinary background
    items.records[4].break_hits = 60;
    items.records[4].reset_time = 5;
    let mut session = Session::new("Probe").unwrap();
    session.state = State::WorldLoaded;
    session.items = Some(Arc::new(items));
    session.world = Some(world);
    session.avatars.local_id = Some(1);
    session.avatars.actors.insert(1, player);
    session
        .receive(
            &inventory_packet(&[(18, 99, 0), (32, 99, 0), (2, 5, 1), (4, 5, 0)]),
            Duration::ZERO,
        )
        .unwrap();
    session
}

fn protected_session(owner: i32, access: Vec<i32>) -> Session {
    let mut s = session();
    s.avatars.actors.get_mut(&1).unwrap().user_id = Some(77);
    let db = Arc::make_mut(s.items.as_mut().unwrap());
    let template = db.records[2].clone();
    db.records.resize(1405, template);
    for (id, action) in [(3, 19), (242, 3), (1404, 8)] {
        db.records[id].id = id as u32;
        db.records[id].action = action;
    }
    let world = s.world.as_mut().unwrap();
    world.tiles[10].foreground = 242;
    world.tiles[10].extra = Some(crate::world::TileExtra::Lock(crate::world::LockData {
        flags: 0,
        owner,
        access,
        guild: None,
        modern_tail: None,
    }));
    world.refresh_world_lock();
    receive(
        &mut s,
        &inventory_packet(&[
            (18, 1, 0),
            (32, 1, 0),
            (2, 5, 0),
            (3, 5, 0),
            (4, 5, 0),
            (242, 1, 0),
            (1404, 1, 0),
        ]),
    );
    s
}

#[test]
fn world_permissions_gate_placement_but_consumable_attempts_are_server_mediated() {
    for user in [Some(77), Some(1), None] {
        for id in [18, 2, 4, 3, 242, 1404] {
            let mut s = protected_session(1, vec![1]); // netID is not userID.
            s.avatars.actors.get_mut(&1).unwrap().user_id = user;
            s.inventory.select(id);
            let world = s.world.as_mut().unwrap();
            // Public target tiles/door flags never grant permission to modify the world.
            world.tiles[26].flags = 0x80;
            if id == 18 {
                world.tiles[26].foreground = 2;
            }
            let quantity = s.inventory.quantity(id);
            let revision = s.scene_revision;
            if user == Some(1) || matches!(id, 18 | 1404) {
                assert!(s.edit_tile([2, 3]).unwrap(), "owner item {id}");
                assert!(s.take_outgoing().is_some());
            } else {
                assert!(
                    s.edit_tile([2, 3])
                        .unwrap_err()
                        .contains("do not have access")
                );
                assert!(s.take_outgoing().is_none());
                assert!(s.avatars.local().unwrap().pose.interaction.is_none());
                assert!(s.avatars.effects.seed_flights().next().is_none());
            }
            assert_eq!(s.inventory.quantity(id), quantity);
            assert_eq!(s.scene_revision, revision);
            assert_eq!(
                s.world.as_ref().unwrap().tiles[26].foreground,
                if id == 18 { 2 } else { 0 }
            );
        }
    }
    for (owner, access, public) in [
        (77, vec![], false),
        (99, vec![77], false),
        (99, vec![], true),
    ] {
        for id in [18, 2, 4, 3, 242, 1404] {
            let mut s = protected_session(owner, access.clone());
            if public {
                s.world.as_mut().unwrap().tiles[10].flags |= 0x80;
            }
            if id == 18 {
                // A fist on empty air sends nothing (5.63 14057d49b).
                let world = s.world.as_mut().unwrap();
                let index = 3 * world.width as usize + 2;
                world.tiles[index].foreground = 2;
            }
            s.inventory.select(id);
            assert!(s.edit_tile([2, 3]).unwrap(), "authorized item {id}");
        }
    }
}

#[test]
fn area_locks_override_world_access_and_invalid_references_fail_closed() {
    let mut s = protected_session(77, vec![]);
    let world = s.world.as_mut().unwrap();
    world.tiles[11].foreground = 202;
    world.tiles[11].extra = Some(crate::world::TileExtra::Lock(crate::world::LockData {
        flags: 0,
        owner: 99,
        access: vec![],
        guild: None,
        modern_tail: None,
    }));
    world.tiles[26].parent = 11;
    s.inventory.select(2);
    assert!(s.edit_tile([2, 3]).is_err());
    s.world.as_mut().unwrap().tiles[26].parent = 63;
    assert!(s.edit_tile([2, 3]).is_err());
    s.world.as_mut().unwrap().tiles[63].extra = Some(crate::world::TileExtra::Sign {
        label: vec![],
        owner: 77,
        guild: None,
    });
    assert!(s.edit_tile([2, 3]).unwrap_err().contains("not a lock"));
    s.world.as_mut().unwrap().tiles[26].parent = 60000;
    assert!(s.edit_tile([2, 3]).is_err());
    assert!(s.take_outgoing().is_none());
    s.world.as_mut().unwrap().tiles[26].parent = 0;
    assert!(s.edit_tile([2, 3]).unwrap());
}

#[test]
fn locked_pickups_only_wait_for_authoritative_replies() {
    let mut s = protected_session(99, vec![]);
    receive(&mut s, &object_packet(-1, 2, 3., [32., 98.], 99));
    s.tick(Duration::from_millis(630)).unwrap();
    assert!(s.collect_object(1).unwrap());
    assert!(s.take_outgoing().is_some());
    assert_eq!(s.inventory.quantity(2), 5);
    receive(&mut s, &object_packet(1, 1, 0., [0., 0.], 0));
    assert_eq!(s.inventory.quantity(2), 8);
}

#[test]
fn a_planter_holding_a_seed_follows_the_seed_rules() {
    // 5.63 IsSeedOrSuckerPlantingSeed 1405529d0: action 112 plants as GameLogic+0xdc
    // (OnPlanterActivated 14055c360) when that item is a seed.
    for (stored, ground, sent) in [(3, false, false), (3, true, true), (2, false, true)] {
        let mut s = protected_session(77, vec![]);
        let db = Arc::make_mut(s.items.as_mut().unwrap());
        db.records[4].action = 112;
        db.records[2].collision_type = 1;
        s.profile = crate::protocol::ProtocolVersion::Modern562;
        s.planter = [stored, 0, 0];
        let world = s.world.as_mut().unwrap();
        let width = world.width as usize;
        world.tiles[3 * width + 2].foreground = 0;
        world.tiles[4 * width + 2].foreground = if ground { 2 } else { 0 };
        s.inventory.select(4);
        assert_eq!(s.edit_tile([2, 3]).unwrap(), sent, "stored {stored} ground {ground}");
    }
}

#[test]
fn seeds_are_not_planted_in_the_air() {
    // 5.63 HandleTouchAtWorldCoordinates 14057cfb7 -> WorldTileMap::CanTreeGrowHere 1406bc6f0.
    let mut s = protected_session(77, vec![]);
    let width = s.world.as_ref().unwrap().width as usize;
    let below = 4 * width + 2;
    let mut now = Duration::ZERO;
    for (collision, flags, plants) in
        [(0, 0, false), (5, 0, false), (1, 0, true), (2, 0, true), (4, 0x40, false), (4, 0, true), (9, 0, false), (9, 0x40, true)]
    {
        Arc::make_mut(s.items.as_mut().unwrap()).records[2].collision_type = collision;
        let world = s.world.as_mut().unwrap();
        world.tiles[3 * width + 2].foreground = 0;
        world.tiles[below].foreground = 2;
        world.tiles[below].flags = flags;
        s.inventory.select(3);
        now += Duration::from_millis(300);
        s.tick(now).unwrap();
        while s.take_outgoing().is_some() {}
        assert_eq!(s.edit_tile([2, 3]).unwrap(), plants, "collision {collision} flags {flags:#x}");
        assert_eq!(s.take_outgoing().is_some(), plants);
    }
}

#[test]
fn display_boxes_release_drops_only_to_players_who_can_edit() {
    // 5.63 OnActivateObject: Tile::IsDisplayBox then Tile::PlayerHasAccessToEdit.
    for (owner, super_mod, collects) in [(77, false, true), (99, false, false), (99, true, true)] {
        let mut s = protected_session(owner, vec![]);
        let db = Arc::make_mut(s.items.as_mut().unwrap());
        let mut display = db.records[2].clone();
        display.id = 1422;
        display.collision_type = 0;
        db.records.resize(1423, display);
        receive(&mut s, &object_packet(-1, 2, 3., [32., 98.], 99));
        s.tick(Duration::from_millis(630)).unwrap();
        let world = s.world.as_mut().unwrap();
        let index = 3 * world.width as usize + 1;
        world.tiles[index].foreground = 1422;
        world.tiles[index].parent = 10;
        let local = s.avatars.local_id.unwrap();
        s.avatars.actors.get_mut(&local).unwrap().extra.is_super_mod = super_mod;
        assert_eq!(s.collect_object(1).unwrap(), collects, "owner {owner} super mod {super_mod}");
    }
}

#[test]
fn face_item_4260_and_pants_7138_refuse_ordinary_pickups() {
    // 5.63 GameLogicComponent::OnActivateObject 0x140553300.
    for (slot, id) in [(4, 4260u16), (2, 7138)] {
        let mut s = protected_session(99, vec![]);
        receive(&mut s, &object_packet(-1, 2, 3., [32., 98.], 99));
        s.tick(Duration::from_millis(630)).unwrap();
        let local = s.avatars.local_id.unwrap();
        s.avatars.actors.get_mut(&local).unwrap().clothing[slot] = id;
        assert!(!s.collect_object(1).unwrap(), "item {id}");
        s.avatars.actors.get_mut(&local).unwrap().clothing[slot] = 0;
        assert!(s.collect_object(1).unwrap());
    }
}

#[test]
fn the_magic_compass_collects_only_its_tracked_item_once_one_is_set() {
    // 5.63 OnActivateObject 140553440: hand item 8304, then gems, 9186 or GameLogic+0xe8.
    for (tracked, collects) in [(0, true), (5, false), (2, true)] {
        let mut s = protected_session(99, vec![]);
        receive(&mut s, &object_packet(-1, 2, 3., [32., 98.], 99));
        s.tick(Duration::from_millis(630)).unwrap();
        let local = s.avatars.local_id.unwrap();
        s.avatars.actors.get_mut(&local).unwrap().clothing[5] = 8304;
        s.magic_compass_item = tracked;
        assert_eq!(s.collect_object(1).unwrap(), collects, "tracked {tracked}");
    }
}

#[test]
fn a_fist_on_an_empty_tile_is_sent_only_when_it_touches_a_player() {
    // 5.63 HandleTouchAtWorldCoordinates 14057d49b / GetObjectByWorldPos 140533570.
    let mut s = session();
    receive(&mut s, &inventory_packet(&[(18, 1, 0)]));
    s.inventory.select(18);
    let world = s.world.as_mut().unwrap();
    let index = 3 * world.width as usize + 3;
    world.tiles[index].foreground = 0;
    world.tiles[index].background = 0;
    let local = s.avatars.local().unwrap();
    let size = local.size;
    let tile = [3, 3];
    // Nobody stands at the touch point: the punch animates but nothing is sent.
    s.avatars.local_mut().unwrap().facing_left = true;
    assert!(s.edit_tile_at(tile, [3. * 32. + 1., 3. * 32. + 1.]).unwrap());
    let player = s.avatars.local().unwrap();
    assert!(player.pose.interaction.is_some() && !player.facing_left, "it still swings and turns");
    assert!(s.take_outgoing().is_none());
    // Move the local avatar onto that tile: its collision rect now holds the point.
    let id = s.avatars.local_id.unwrap();
    s.avatars.actors.get_mut(&id).unwrap().position = [3. * 32., 3. * 32.];
    s.tick(Duration::from_millis(400)).unwrap();
    assert!(s.edit_tile_at(tile, [3. * 32. + size[0], 3. * 32. + size[1]]).unwrap());
    assert!(s.take_outgoing().is_some());
}

#[test]
fn punching_a_lock_animates_without_predicting_removal() {
    for public in [false, true] {
        let mut s = protected_session(99, vec![77]);
        if public {
            s.world.as_mut().unwrap().tiles[10].flags |= 0x80;
        }
        assert!(s.edit_tile([2, 1]).unwrap());
        assert!(s.avatars.local().unwrap().pose.interaction.is_some());
        assert_eq!(s.world.as_ref().unwrap().tiles[10].foreground, 242);
    }
}

#[test]
fn permission_replies_take_effect_immediately_and_wrench_inspection_stays_available() {
    let mut s = protected_session(99, vec![]);
    s.inventory.select(2);
    assert!(s.edit_tile([2, 3]).is_err());
    // A checked subtype5 reply grants access without rejoining.
    let mut extra = vec![3, 0];
    extra.extend(99i32.to_le_bytes());
    extra.extend(1u32.to_le_bytes());
    extra.extend(77i32.to_le_bytes());
    let mut tile = Vec::new();
    for n in [242u16, 0, 0, 1] {
        tile.extend(n.to_le_bytes());
    }
    tile.extend(extra);
    let mut update = packet(5, -1);
    integer(&mut update, 12, 8);
    integer(&mut update, 44, 2);
    integer(&mut update, 48, 1);
    integer(&mut update, 52, tile.len() as i32);
    update.extend(tile);
    receive(&mut s, &update);
    assert!(s.edit_tile([2, 3]).unwrap());
    s.take_outgoing().unwrap();
    s.tick(Duration::from_millis(200)).unwrap();
    // Removing access through the same authoritative reply blocks the next attempt.
    update.truncate(60 + 18);
    integer(&mut update, 52, 18);
    update[74..78].copy_from_slice(&0u32.to_le_bytes());
    s.receive(&update, Duration::from_millis(200)).unwrap();
    assert!(s.edit_tile([2, 3]).is_err());
    assert!(s.take_outgoing().is_none());
    s.inventory.select(32);
    let locked = s.world.as_ref().unwrap().tiles[26].foreground as usize;
    Arc::make_mut(s.items.as_mut().unwrap()).records[locked].flags |= 2;
    s.world.as_mut().unwrap().tiles[26].foreground = 2;
    Arc::make_mut(s.items.as_mut().unwrap()).records[2].flags |= 2;
    assert!(s.edit_tile([2, 3]).unwrap());
    assert!(s.take_outgoing().is_some());
    s.tick(Duration::from_millis(400)).unwrap();
    // An authoritative removal returns the world to its unowned policy.
    s.receive(&tile_packet(2, 18, [2, 1]), Duration::from_millis(400))
        .unwrap();
    assert!(s.world.as_ref().unwrap().world_lock.is_none());
    s.inventory.select(2);
    assert!(s.edit_tile([2, 3]).unwrap());
}

#[test]
fn door_checkbox_waits_for_authoritative_tile_reply_and_bad_updates_are_atomic() {
    let mut s = session();
    let tile = &mut s.world.as_mut().unwrap().tiles[26];
    tile.foreground = 2;
    tile.flags = 0;
    let source = b"embed_data|tilex|2\nembed_data|tiley|3\nadd_checkbox|public|Public|0\nend_dialog|door_edit|Cancel|Save";
    s.dialog = Some(crate::dialog::Dialog::parse(source).unwrap());
    s.dialog.as_mut().unwrap().checkboxes[0].checked = true;
    s.close_dialog(false);
    assert!(s.take_outgoing().is_none());
    s.dialog = Some(crate::dialog::Dialog::parse(source).unwrap());
    s.dialog.as_mut().unwrap().checkboxes[0].checked = true;
    let revision = s.scene_revision;
    s.close_dialog(true);
    assert_eq!(
        s.take_outgoing().unwrap(),
        wire::text_packet(
            2,
            "action|dialog_return\ndialog_name|door_edit\ntilex|2|\ntiley|3|\npublic|1\n"
        )
    );
    assert_eq!(s.world.as_ref().unwrap().tiles[26].flags, 0);
    assert_eq!(s.scene_revision, revision);
    let mut update = packet(5, -1);
    integer(&mut update, 12, 8);
    integer(&mut update, 44, 2);
    integer(&mut update, 48, 3);
    integer(&mut update, 52, 8);
    for n in [2u16, 0, 0, 0x80] {
        update.extend(n.to_le_bytes());
    }
    receive(&mut s, &update);
    assert_eq!(s.world.as_ref().unwrap().tiles[26].flags, 0x80);
    assert_eq!(s.scene_revision, revision + 1);
    let mut malformed = update.clone();
    malformed[66..68].copy_from_slice(&1u16.to_le_bytes()); // Extra flag with no body.
    assert!(s.receive(&malformed, Duration::ZERO).is_err());
    assert_eq!(s.world.as_ref().unwrap().tiles[26].flags, 0x80);
    assert_eq!(s.scene_revision, revision + 1);
    integer(&mut update, 44, 999);
    assert!(s.receive(&update, Duration::ZERO).is_err());
    assert_eq!(s.world.as_ref().unwrap().tiles[26].flags, 0x80);
}
fn receive(session: &mut Session, bytes: &[u8]) {
    session.receive(bytes, Duration::ZERO).unwrap();
}

fn consumable_callback(s: &mut Session, args: &[wire::Variant]) -> Result<(), String> {
    let mut extension = vec![args.len() as u8];
    for (index, value) in args.iter().enumerate() {
        extension.push(index as u8);
        match value {
            wire::Variant::String(text) => {
                extension.push(2);
                extension.extend((text.len() as u32).to_le_bytes());
                extension.extend(text);
            }
            wire::Variant::Int(value) => {
                extension.push(9);
                extension.extend(value.to_le_bytes());
            }
            wire::Variant::Float(value) => {
                extension.push(1);
                extension.extend(value.to_le_bytes());
            }
            wire::Variant::Vec2(value) => {
                extension.push(3);
                for component in value {
                    extension.extend(component.to_le_bytes());
                }
            }
            _ => panic!("unsupported callback fixture"),
        }
    }
    let mut bytes = packet(1, -1);
    integer(&mut bytes, 12, 8);
    integer(&mut bytes, 52, extension.len() as i32);
    bytes.extend(extension);
    s.receive(&bytes, Duration::ZERO)
}

#[test]
fn crystals_are_added_to_a_crystal_tile_but_not_to_other_blocks() {
    // 5.63 14057d39d: action 56 on a tile with extra kind 20 goes on to RequestTileChange.
    for (kind, wrenchable, sent) in [(20, true, true), (20, false, false), (21, false, false)] {
        let mut s = session();
        let db = Arc::make_mut(s.items.as_mut().unwrap());
        db.records[99].action = 56;
        db.records[2].flags = if wrenchable { 2 } else { 0 };
        receive(&mut s, &inventory_packet(&[(18, 1, 0), (99, 1, 0)]));
        s.profile = crate::protocol::ProtocolVersion::Modern562;
        let tile = &mut s.world.as_mut().unwrap().tiles[26];
        tile.foreground = 2;
        tile.extra = Some(crate::world::TileExtra::Known { kind, bytes: vec![] });
        s.inventory.select(99);
        assert_eq!(s.edit_tile([2, 3]).unwrap(), sent, "extra kind {kind}");
    }
}

#[test]
fn holding_the_pointer_repeats_punches_for_11_seconds_but_consumables_once() {
    // 5.63 LevelTouchComponent::OnUpdate 14057f9a2 (+0xc8, 0x2af8 ms) and 14057c9a0.
    let mut s = protected_session(77, vec![]);
    let width = s.world.as_ref().unwrap().width as usize;
    let point = [2. * 32. + 8., 3. * 32. + 8.];
    s.world.as_mut().unwrap().tiles[3 * width + 2].foreground = 2;
    s.inventory.select(18);
    assert!(s.primary_pointer(point, true).unwrap());
    s.take_outgoing().unwrap();
    s.tick(Duration::from_millis(400)).unwrap();
    assert!(s.primary_pointer(point, false).unwrap(), "held punches repeat");
    s.take_outgoing().unwrap();
    s.tick(Duration::from_millis(11_000)).unwrap();
    assert!(!s.primary_pointer(point, false).unwrap(), "repeat ends after 11 s");
    // A consumable (1404, action 8) is used once per press.
    let mut s = protected_session(77, vec![]);
    s.world.as_mut().unwrap().tiles[3 * width + 2].foreground = 2;
    s.inventory.select(1404);
    assert!(s.primary_pointer(point, true).unwrap());
    s.take_outgoing().unwrap();
    s.tick(Duration::from_millis(400)).unwrap();
    assert!(!s.primary_pointer(point, false).unwrap(), "consumables do not repeat");
}

#[test]
fn refused_pickups_seeds_and_frozen_touches_say_why() {
    // 5.63 OnActivateObject 140553300: one text per 3 s stamp, shown for 2 s.
    for (stack, limit, text) in [(0, 0, "`4(Backpack full)``"), (5, 5, "`!(item maxed)``")] {
        let mut s = protected_session(99, vec![]);
        receive(&mut s, &object_packet(-1, 2, 3., [32., 98.], 99));
        s.tick(Duration::from_millis(630)).unwrap();
        Arc::make_mut(s.items.as_mut().unwrap()).records[2].max_amount = limit;
        s.inventory.stacks.remove(&2);
        s.inventory.capacity = 0;
        if stack > 0 {
            s.inventory.stacks.insert(2, crate::inventory::Stack { amount: stack, flags: 0 });
        }
        assert!(!s.collect_object(1).unwrap());
        assert!(s.take_outgoing().is_none());
        assert_eq!((s.tile_texts.len(), s.tile_texts[0].text), (1, text));
        s.tick(Duration::from_millis(1130)).unwrap();
        assert_eq!(s.visible_tile_texts().next().unwrap().1.alpha, 1.);
        s.tick(Duration::from_millis(2700)).unwrap();
        assert!(s.tile_texts.is_empty(), "gone after 2 s and not repeated before 3 s");
    }
    // State bit 11 refuses the touch and says so (5.63 14057c2a5).
    let mut s = protected_session(77, vec![]);
    s.inventory.select(18);
    let local = s.avatars.local_id.unwrap();
    s.avatars.actors.get_mut(&local).unwrap().state[0] = 1 << 11;
    assert!(!s.edit_tile([2, 3]).unwrap());
    assert!(s.take_outgoing().is_none());
    assert_eq!(s.talk_bubbles.back().unwrap().text, "`!(Can't, you are frozen!)``");
}

#[test]
fn blocks_are_used_on_wrenchable_tiles_and_building_is_paced_at_80_ms() {
    let mut s = protected_session(99, vec![]);
    s.profile = crate::protocol::ProtocolVersion::Modern562;
    s.inventory.select(2);
    let at = |x: f32| [x * 32. + 8., 2. * 32. + 8.];
    // RequestTileChange has no access check, and a build sets no punch reload.
    assert!(s.primary_pointer(at(1.), true).unwrap());
    assert!(!s.primary_pointer(at(2.), false).unwrap(), "80 ms gate");
    s.tick(Duration::from_millis(80)).unwrap();
    assert!(!s.primary_pointer(at(2.), false).unwrap(), "the refused touch used up this tile");
    assert!(s.primary_pointer(at(3.), false).unwrap());
    while s.take_outgoing().is_some() {}
    // 5.63 14057c957: a wrenchable foreground takes the item on a new press only.
    s.tick(Duration::from_millis(400)).unwrap();
    Arc::make_mut(s.items.as_mut().unwrap()).records[6].flags = 2;
    s.world.as_mut().unwrap().tiles[26].foreground = 6;
    let point = [2. * 32. + 8., 3. * 32. + 8.];
    assert!(!s.primary_pointer(point, false).unwrap(), "held");
    assert!(s.primary_pointer(point, true).unwrap(), "pressed");
    assert!(s.take_outgoing().is_some());
    // 5.63 14057cbab: an ordinary block refuses it.
    s.world.as_mut().unwrap().tiles[26].foreground = 5;
    assert!(!s.primary_pointer(point, true).unwrap());
    assert!(s.take_outgoing().is_none());
}

#[test]
fn weapons_without_their_pack_do_not_punch() {
    // 5.63 DoPunchFuelCheck 1405060b0 and the request gate at 14057d3dd.
    for (hand, back, text) in [
        (1748, 0, Some("`!(Equip a Fuel Pack!)``")),
        (1748, 1746, None),
        (3716, 0, Some("`!(Equip a Neutron Pack!)``")),
        (3716, 3714, None),
    ] {
        let mut s = protected_session(77, vec![]);
        s.inventory.select(18);
        s.world.as_mut().unwrap().tiles[26].foreground = 2;
        let local = s.avatars.local_id.unwrap();
        let player = s.avatars.actors.get_mut(&local).unwrap();
        player.clothing[5] = hand;
        player.clothing[6] = back;
        assert_eq!(s.edit_tile([2, 3]).unwrap(), text.is_none());
        assert_eq!(s.take_outgoing().is_some(), text.is_none());
        assert_eq!(s.talk_bubbles.back().map(|b| b.text.as_str()), text);
    }
}

#[test]
fn a_held_block_builds_once_per_tile() {
    // 5.43 m_lastTileIndexTouched: OnTouchStart resets it, only FIST-type items ignore it.
    let mut s = protected_session(77, vec![]);
    Arc::make_mut(s.items.as_mut().unwrap()).records[2].action = 17;
    receive(&mut s, &inventory_packet(&[(18, 1, 0), (2, 10, 0)]));
    s.inventory.select(2);
    let at = |x: f32| [x * 32. + 8., 2. * 32. + 8.];
    assert!(s.primary_pointer(at(2.), true).unwrap());
    s.tick(Duration::from_millis(300)).unwrap();
    assert!(!s.primary_pointer(at(2.), false).unwrap(), "same tile, still held");
    assert!(s.primary_pointer(at(3.), false).unwrap(), "dragged to the next tile");
    s.tick(Duration::from_millis(600)).unwrap();
    assert!(s.primary_pointer(at(3.), true).unwrap(), "a new press resets it");
}

#[test]
fn clothes_and_chemicals_share_the_consumable_reuse_delay() {
    // 5.63 14057c969: actions 8, 20, 37, 107 and 129 pass one 333 ms CanUseItemAgain deadline.
    let mut s = session();
    let db = Arc::make_mut(s.items.as_mut().unwrap());
    db.records[99].action = 20;
    db.records[100].action = 37;
    // Chemicals act only on an oven (action 98), which is wrenchable (14057c2df, 14057c94a).
    db.records[2].action = 98;
    db.records[2].flags = 2;
    receive(&mut s, &inventory_packet(&[(18, 1, 0), (99, 1, 0), (100, 1, 0)]));
    s.world.as_mut().unwrap().tiles[26].foreground = 2;
    s.inventory.select(99);
    assert!(s.edit_tile([2, 3]).unwrap());
    s.take_outgoing().unwrap();
    s.inventory.select(100);
    s.tick(Duration::from_millis(332)).unwrap();
    assert!(!s.edit_tile([2, 3]).unwrap());
    s.tick(Duration::from_millis(333)).unwrap();
    assert!(s.edit_tile([2, 3]).unwrap());
}

#[test]
fn consumables_share_repeat_gate_across_item_switches_and_debit_only_on_delta() {
    let mut s = session();
    let db = Arc::make_mut(s.items.as_mut().unwrap());
    for id in [99, 100] {
        db.records[id].action = 8;
    }
    receive(
        &mut s,
        &inventory_packet(&[(18, 1, 0), (99, 1, 0), (100, 1, 0)]),
    );
    s.world.as_mut().unwrap().tiles[26].foreground = 2;
    s.inventory.select(99);
    assert!(
        s.edit_tile([2, 3]).unwrap(),
        "generic action8 on occupied tile"
    );
    s.take_outgoing().unwrap();
    assert!(s.avatars.local().unwrap().pose.interaction.is_none());
    assert_eq!(s.world.as_ref().unwrap().tiles[26].foreground, 2);
    assert_eq!(s.inventory.quantity(99), 1);
    s.inventory.select(100);
    s.tick(Duration::from_millis(332)).unwrap();
    assert!(!s.edit_tile([2, 3]).unwrap());
    assert!(s.take_outgoing().is_none());
    s.tick(Duration::from_millis(333)).unwrap();
    assert!(s.edit_tile([2, 3]).unwrap());
    s.take_outgoing().unwrap();
    assert_eq!(s.inventory.quantity(100), 1);
    let mut delta = packet(13, -1);
    delta[6] = 1;
    integer(&mut delta, 20, 100);
    s.receive(&delta, Duration::from_millis(334)).unwrap();
    assert_eq!(s.inventory.quantity(100), 0);
    assert_eq!(s.inventory.selected, 18);
    assert_eq!(s.inventory.quantity(99), 1);
    assert_eq!(s.world.as_ref().unwrap().tiles[26].foreground, 2);
}

#[test]
fn authoritative_consumable_tile_placement_retains_native_placement_debit_rules() {
    for (actor, no_debit) in [(1, 0.), (1, 1.), (2, 0.)] {
        let mut s = session();
        Arc::make_mut(s.items.as_mut().unwrap()).records[99].action = 8;
        s.inventory.add(99, 2, s.items.as_ref().unwrap()).unwrap();
        let mut update = tile_packet(actor, 99, [2, 3]);
        float(&mut update, 40, no_debit);
        receive(&mut s, &update);
        assert_eq!(s.world.as_ref().unwrap().tiles[26].foreground, 99);
        assert_eq!(
            s.inventory.quantity(99),
            if actor == 1 && no_debit == 0. { 1 } else { 2 }
        );
    }
}

#[test]
fn native_consumable_feedback_callbacks_work_in_legacy_without_mutating_inventory() {
    use wire::Variant::{Float, Int, String as Text, Vec2};
    let mut s = session();
    let before = s.inventory.clone();
    consumable_callback(
        &mut s,
        &[
            Text(b"OnTalkBubble".to_vec()),
            Int(1),
            Text(b"Can't use here".to_vec()),
            Int(0),
            Int(0),
        ],
    )
    .unwrap();
    assert_eq!(s.talk_bubbles.back().unwrap().text, "Can't use here");
    consumable_callback(
        &mut s,
        &[
            Text(b"OnTalkBubble".to_vec()),
            Int(999),
            Text(b"Missing actor".to_vec()),
            Int(0),
            Int(0),
        ],
    )
    .unwrap();
    assert_eq!(s.talk_bubbles.len(), 1);
    consumable_callback(
        &mut s,
        &[
            Text(b"OnTalkBubble".to_vec()),
            Int(1),
            Text(b"Optional flags".to_vec()),
        ],
    )
    .unwrap();
    assert_eq!(s.talk_bubbles.back().unwrap().flags, [0, 0]);
    for selector in [1, 36] {
        consumable_callback(
            &mut s,
            &[
                Text(b"OnParticleEffect".to_vec()),
                Int(selector),
                Vec2([80., 112.]),
                Float(0.),
                Float(1.),
            ],
        )
        .unwrap();
    }
    consumable_callback(
        &mut s,
        &[
            Text(b"OnParticleEffect".to_vec()),
            Int(300),
            Vec2([80., 112.]),
        ],
    )
    .unwrap();
    assert!(s.interaction_hint.contains("not implemented"));
    assert!(
        consumable_callback(
            &mut s,
            &[
                Text(b"OnParticleEffect".to_vec()),
                Int(1),
                Vec2([f32::NAN, 0.])
            ]
        )
        .is_err()
    );
    assert_eq!(s.inventory, before);
    assert!(s.take_outgoing().is_none());
}

#[test]
fn consumable_extended_reach_and_global_range_exceptions_still_bound_world_coordinates() {
    for (id, gear, target, allowed) in [
        (228, 0, [4, 3], false),
        (0x12ec, 0, [4, 3], true),
        (0x12ec, 0, [6, 3], false),
        (0x12ec, 0x12e8, [6, 3], true),
        (0xe78, 0, [7, 7], true),
    ] {
        let mut s = session();
        let db = Arc::make_mut(s.items.as_mut().unwrap());
        let mut item = db.records[2].clone();
        item.id = id;
        item.action = 8;
        db.records.resize(id as usize + 1, item.clone());
        db.records[id as usize] = item;
        s.inventory.add(id as u16, 1, db).unwrap();
        s.inventory.select(id as u16);
        s.avatars.actors.get_mut(&1).unwrap().clothing[5] = gear;
        assert_eq!(s.edit_tile(target).is_ok(), allowed, "item{id} gear{gear}");
    }
    let mut s = session();
    Arc::make_mut(s.items.as_mut().unwrap()).records[99].action = 8;
    s.inventory.add(99, 1, s.items.as_ref().unwrap()).unwrap();
    s.inventory.select(99);
    assert!(s.edit_tile([-1, 3]).is_err());
    assert!(s.edit_tile([8, 3]).is_err());
    assert!(s.take_outgoing().is_none());
}

#[test]
fn hand_feedback_precedes_reply_without_predicting_map_or_inventory_and_remote_use_is_visible() {
    let mut s = session();
    s.inventory.select(2);
    assert!(s.edit_tile([2, 3]).unwrap());
    let movement = s
        .avatars
        .actors
        .get_mut(&1)
        .unwrap()
        .packet(Duration::ZERO)
        .unwrap();
    assert_eq!(crate::interaction::integer(&movement[4..], 20).unwrap(), 2);
    assert!(
        s.avatars
            .local()
            .unwrap()
            .pose
            .interaction
            .as_ref()
            .unwrap()
            .build
    );
    assert_eq!(s.world.as_ref().unwrap().tiles[26].foreground, 0);
    assert_eq!(s.inventory.quantity(2), 5);
    s.step_players(Default::default(), 0.05, Duration::from_millis(50))
        .unwrap();
    let mut remote = s.avatars.local().unwrap().clone();
    remote.net_id = 2;
    remote.local = false;
    remote.pose.respawned();
    s.avatars.actors.insert(2, remote);
    let mut action = packet(0, 2);
    integer(&mut action, 12, 0xa00);
    integer(&mut action, 44, 2);
    integer(&mut action, 48, 3);
    s.receive(&action, Duration::from_millis(60)).unwrap();
    assert!(
        !s.avatars.actors[&2]
            .pose
            .interaction
            .as_ref()
            .unwrap()
            .build
    );
    s.leave_world().unwrap();
    assert!(s.avatars.actors.is_empty());
}

#[test]
fn seed_placement_is_authoritative_and_occupied_foreground_is_ignored() {
    let mut s = session();
    Arc::make_mut(s.items.as_mut().unwrap()).records[3].action = 19;
    s.receive(
        &inventory_packet(&[(18, 99, 0), (3, 5, 0)]),
        Duration::from_secs(5),
    )
    .unwrap();
    s.inventory.select(3);
    s.world.as_mut().unwrap().tiles[26].foreground = 0;
    assert!(s.edit_tile([2, 3]).unwrap());
    assert!(s.avatars.local().unwrap().pose.interaction.is_none());
    let flight = s.avatars.effects.seed_flights().next().unwrap();
    assert_eq!(flight.item, 3);
    assert_eq!(flight.destination, [80., 124.8]);
    let movement = s
        .avatars
        .actors
        .get_mut(&1)
        .unwrap()
        .packet(Duration::ZERO)
        .unwrap();
    assert_eq!(
        crate::interaction::integer(&movement[4..], 12).unwrap() & 0xc00,
        0xc00
    );
    assert_eq!(crate::interaction::integer(&movement[4..], 20).unwrap(), 3);
    assert_eq!(crate::interaction::integer(&movement[4..], 44).unwrap(), 2);
    let idle = s
        .avatars
        .actors
        .get_mut(&1)
        .unwrap()
        .packet(Duration::from_secs(1))
        .unwrap();
    assert_eq!(crate::interaction::integer(&idle[4..], 20).unwrap(), 0);
    assert_eq!(s.inventory.quantity(3), 5);
    assert!(s.world.as_ref().unwrap().tiles[26].extra.is_none());
    s.receive(&tile_packet(1, 3, [2, 3]), Duration::from_secs(5))
        .unwrap();
    assert_eq!(s.inventory.quantity(3), 4);
    let tile = &s.world.as_ref().unwrap().tiles[26];
    assert_eq!(tile.foreground, 3);
    assert_eq!(tile.flags & 0x10, 0x10);
    assert!(matches!(tile.extra, Some(crate::world::TileExtra::Tree(_))));
    s.tick(Duration::from_millis(6999)).unwrap();
    let Some(crate::world::TileExtra::Tree(tree)) = &s.world.as_ref().unwrap().tiles[26].extra
    else {
        panic!("missing tree");
    };
    assert_eq!(tree.elapsed, 1);
    assert_eq!(tree.fruit_count, 0);
    s.receive(&tile_packet(1, 3, [2, 3]), Duration::from_secs(7))
        .unwrap();
    // 5.63 0x1405652c7 debits the echo before SetTile, which then ignores the occupied tile.
    assert_eq!(s.inventory.quantity(3), 3);
    assert_eq!(s.world.as_ref().unwrap().tiles[26].foreground, 3);
    s.receive(&tile_packet(1, 18, [2, 3]), Duration::from_secs(7))
        .unwrap();
    let tile = &s.world.as_ref().unwrap().tiles[26];
    assert_eq!(tile.foreground, 0);
    assert!(tile.extra.is_none());
}

#[test]
fn consumable_requests_allow_all_targets_and_wait_for_independent_server_updates() {
    let mut s = session();
    let db = Arc::make_mut(s.items.as_mut().unwrap());
    db.records[3].action = 19;
    db.records[3].grow_time = 3600;
    db.records.resize(229, db.records[0].clone());
    db.records[228].id = 228;
    db.records[228].action = 8;
    receive(&mut s, &inventory_packet(&[(18, 1, 0), (228, 2, 0)]));
    s.inventory.select(228);
    for (attempt, foreground) in [0, 2, 3].into_iter().enumerate() {
        s.world.as_mut().unwrap().tiles[26].foreground = foreground;
        assert!(s.edit_tile([2, 3]).unwrap());
        assert!(s.take_outgoing().is_some());
        assert_eq!(s.inventory.quantity(228), 2);
        assert_eq!(s.world.as_ref().unwrap().tiles[26].foreground, foreground);
        s.tick(Duration::from_millis((attempt as u64 + 1) * 333))
            .unwrap();
    }
    let tile = &mut s.world.as_mut().unwrap().tiles[26];
    tile.flags = 0x11;
    tile.extra = Some(crate::world::TileExtra::Tree(
        crate::world::TreeGrowth::new(10, 4, Duration::ZERO),
    ));
    assert!(s.edit_tile([2, 3]).unwrap());
    let request = s.take_outgoing().unwrap();
    assert_eq!(request[4], 3);
    assert_eq!(crate::interaction::integer(&request[4..], 20).unwrap(), 228);
    assert_eq!(s.inventory.quantity(228), 2);
    let Some(crate::world::TileExtra::Tree(tree)) = &s.world.as_ref().unwrap().tiles[26].extra
    else {
        panic!("tree")
    };
    assert_eq!(tree.elapsed, 10, "no predicted instant growth");
    assert!(!s.edit_tile([2, 3]).unwrap(), "cooldown");
    let mut update = tile_packet(-1, 4, [2, 3]);
    update[4] = 12;
    update[7] = 1;
    integer(&mut update, 8, 3600);
    let used_at = Duration::from_millis(999);
    s.receive(&update, used_at + Duration::from_millis(250))
        .unwrap();
    let mut delta = tile_packet(1, 228, [0, 0]);
    delta[4] = 13;
    delta[6] = 1;
    s.receive(&delta, used_at + Duration::from_millis(250))
        .unwrap();
    assert_eq!(s.inventory.quantity(228), 1);
    let Some(crate::world::TileExtra::Tree(tree)) = &s.world.as_ref().unwrap().tiles[26].extra
    else {
        panic!("tree")
    };
    assert_eq!((tree.elapsed, tree.fruit_count), (3600, 4));
    s.tick(used_at + Duration::from_millis(332)).unwrap();
    assert!(!s.edit_tile([2, 3]).unwrap());
    s.tick(used_at + Duration::from_millis(333)).unwrap();
    assert!(
        s.edit_tile([2, 3]).unwrap(),
        "server decides mature-tree eligibility"
    );
    assert!(s.take_outgoing().is_some());
    assert_eq!(s.inventory.quantity(228), 1);
}

#[test]
fn seed_splice_waits_for_independent_server_updates_in_either_order() {
    for inventory_first in [false, true] {
        let mut s = session();
        let db = Arc::make_mut(s.items.as_mut().unwrap());
        for id in [3, 5, 7] {
            db.records[id].action = 19;
        }
        receive(&mut s, &inventory_packet(&[(18, 1, 0), (3, 1, 0)]));
        s.inventory.select(3);
        let tile = &mut s.world.as_mut().unwrap().tiles[26];
        tile.foreground = 5;
        tile.flags = 0x11;
        tile.extra = Some(crate::world::TileExtra::Tree(
            crate::world::TreeGrowth::new(10, 2, Duration::ZERO),
        ));
        assert!(s.edit_tile([2, 3]).unwrap());
        let request = s.take_outgoing().unwrap();
        assert_eq!(request[4], 3);
        assert_eq!(crate::interaction::integer(&request[4..], 20).unwrap(), 3);
        assert_eq!(crate::interaction::integer(&request[4..], 44).unwrap(), 2);
        assert_eq!(crate::interaction::integer(&request[4..], 48).unwrap(), 3);
        assert_eq!(s.inventory.quantity(3), 1);
        assert_eq!(s.world.as_ref().unwrap().tiles[26].foreground, 5);
        assert_eq!(s.avatars.effects.seed_flights().next().unwrap().item, 3);
        assert!(!s.edit_tile([2, 3]).unwrap()); // reload still applies
        assert!(s.take_outgoing().is_none());

        let mut delta = tile_packet(1, 3, [0, 0]);
        delta[4] = 13;
        delta[6] = 1;
        // Synthetic legacy tile serialization, not a captured recipe or modern fixture.
        let mut replacement = tile_packet(-1, 0, [2, 3]);
        replacement[4] = 5;
        let body = [7, 0, 0, 0, 0, 0, 0x11, 0, 4, 0, 0, 0, 0, 4];
        integer(&mut replacement, 12, 8);
        integer(&mut replacement, 52, body.len() as i32);
        replacement.extend_from_slice(&body);
        let (first, second) = if inventory_first {
            (&delta, &replacement)
        } else {
            (&replacement, &delta)
        };
        s.receive(first, Duration::from_millis(100)).unwrap();
        assert_eq!(s.inventory.quantity(3), if inventory_first { 0 } else { 1 });
        assert_eq!(
            s.world.as_ref().unwrap().tiles[26].foreground,
            if inventory_first { 5 } else { 7 }
        );
        s.receive(second, Duration::from_millis(150)).unwrap();
        assert_eq!(s.inventory.quantity(3), 0);
        assert_eq!(s.inventory.selected, 18);
        let tile = &s.world.as_ref().unwrap().tiles[26];
        assert_eq!(tile.foreground, 7);
        let Some(crate::world::TileExtra::Tree(tree)) = &tile.extra else {
            panic!("missing spliced tree");
        };
        assert_eq!((tree.elapsed, tree.fruit_count), (0, 4));
    }
}

#[test]
fn seed_splice_preserves_state_without_acceptance_and_rejects_non_trees() {
    let mut s = protected_session(77, vec![]);
    s.inventory.select(3);
    let tile = &mut s.world.as_mut().unwrap().tiles[26];
    tile.foreground = 3;
    tile.flags = 0x11;
    tile.extra = Some(crate::world::TileExtra::Tree(
        crate::world::TreeGrowth::new(10, 2, Duration::ZERO),
    ));
    // Recipe eligibility, including same-seed attempts, belongs to the server.
    assert!(s.edit_tile([2, 3]).unwrap());
    s.take_outgoing().unwrap();
    s.tick(Duration::from_millis(200)).unwrap();
    assert_eq!(s.inventory.quantity(3), 5);
    assert_eq!(s.world.as_ref().unwrap().tiles[26].foreground, 3);
    // Existing reach and access checks must also gate occupied-tree attempts.
    s.avatars.actors.get_mut(&1).unwrap().position = [1000., 1000.];
    assert!(s.edit_tile([2, 3]).unwrap_err().contains("closer"));
    s.avatars.actors.get_mut(&1).unwrap().position = [32., 98.];
    let Some(crate::world::TileExtra::Lock(lock)) = &mut s.world.as_mut().unwrap().tiles[10].extra
    else {
        panic!("lock");
    };
    lock.owner = 99;
    assert!(s.edit_tile([2, 3]).unwrap_err().contains("locked"));
    s.world.as_mut().unwrap().world_lock = None;
    for foreground in [2, 3] {
        let tile = &mut s.world.as_mut().unwrap().tiles[26];
        tile.foreground = foreground;
        tile.extra = None; // An odd seed ID alone is not a planted tree.
        let flights = s.avatars.effects.seed_flights().count();
        // 5.63 14057cc97: the request still goes out, without NetAvatar::OnTileCreate.
        assert!(s.edit_tile([2, 3]).unwrap());
        assert!(s.take_outgoing().is_some());
        assert_eq!(s.avatars.effects.seed_flights().count(), flights);
        s.tick(Duration::from_millis(400)).unwrap();
    }
    assert_eq!(s.inventory.quantity(3), 5);
}

#[test]
fn remote_seed_build_uses_packet_item_and_world_leave_clears_flight() {
    let mut s = session();
    Arc::make_mut(s.items.as_mut().unwrap()).records[3].action = 19;
    let mut remote = s.avatars.local().unwrap().clone();
    remote.net_id = 2;
    remote.local = false;
    remote.pose.respawned();
    s.avatars.actors.insert(2, remote);
    let mut action = packet(0, 2);
    integer(&mut action, 12, 0x400);
    integer(&mut action, 20, 3);
    integer(&mut action, 44, 2);
    integer(&mut action, 48, 3);
    s.receive(&action, Duration::from_millis(60)).unwrap();
    assert!(s.avatars.actors[&2].pose.interaction.is_none());
    assert_eq!(s.avatars.effects.seed_flights().count(), 1);
    integer(&mut action, 20, 2);
    s.receive(&action, Duration::from_millis(80)).unwrap();
    assert!(
        s.avatars.actors[&2]
            .pose
            .interaction
            .as_ref()
            .unwrap()
            .build
    );
    assert_eq!(s.avatars.effects.seed_flights().count(), 1);
    s.leave_world().unwrap();
    assert_eq!(s.avatars.effects.seed_flights().count(), 0);
}

#[test]
fn seed_tree_update_replaces_age_flags_and_fruit_then_removes_after_harvest() {
    let mut s = session();
    Arc::make_mut(s.items.as_mut().unwrap()).records[3].action = 19;
    s.world.as_mut().unwrap().tiles[26].foreground = 0;
    s.receive(&tile_packet(2, 3, [2, 3]), Duration::from_secs(5))
        .unwrap();
    let mut update = packet(12, 2);
    integer(&mut update, 44, 2);
    integer(&mut update, 48, 3);
    integer(&mut update, 8, 40);
    integer(&mut update, 20, 3);
    update[6] = 1; // header byte2 => tileflag8
    update[7] = 1; // header byte3 => tileflag0x10
    s.receive(&update, Duration::from_millis(6250)).unwrap();
    let tile = &s.world.as_ref().unwrap().tiles[26];
    let Some(crate::world::TileExtra::Tree(tree)) = &tile.extra else {
        panic!("missing tree");
    };
    assert_eq!(
        (tree.elapsed, tree.fruit_count, tile.flags & 0x18),
        (40, 3, 0x18)
    );
    s.tick(Duration::from_secs(7)).unwrap();
    let Some(crate::world::TileExtra::Tree(tree)) = &s.world.as_ref().unwrap().tiles[26].extra
    else {
        panic!("missing tree");
    };
    assert_eq!(tree.elapsed, 41); // replacement preserved the quarter-second remainder
    integer(&mut update, 44, -1);
    assert!(s.receive(&update, Duration::from_secs(7)).is_err());
    assert_eq!(s.world.as_ref().unwrap().tiles[26].foreground, 3);
    integer(&mut update, 44, 2);
    integer(&mut update, 8, -1);
    s.receive(&update, Duration::from_secs(7)).unwrap();
    assert_eq!(s.world.as_ref().unwrap().tiles[26].foreground, 0);
    assert!(s.world.as_ref().unwrap().tiles[26].extra.is_none());
}

#[test]
fn damage_accumulates_without_removal_and_expires_after_last_hit() {
    let mut s = session();
    s.world.as_mut().unwrap().tiles[26].foreground = 2;
    let mut damage = tile_packet(2, 6, [2, 3]);
    damage[4] = 8;
    s.receive(&damage, Duration::from_millis(100)).unwrap();
    let tile = &s.world.as_ref().unwrap().tiles[26];
    assert_eq!(tile.foreground, 2);
    assert_eq!(tile.damage.amount, 6);
    assert_eq!(tile.damage.crack_frame(18), Some(1));
    s.receive(&damage, Duration::from_millis(200)).unwrap();
    assert_eq!(
        s.world.as_ref().unwrap().tiles[26].damage.crack_frame(18),
        Some(2)
    );
    let revision = s.scene_revision;
    s.tick(Duration::from_millis(8200)).unwrap(); // strict expiry < now
    assert_eq!(s.world.as_ref().unwrap().tiles[26].damage.amount, 12);
    assert_eq!(s.scene_revision, revision);
    s.tick(Duration::from_millis(8201)).unwrap();
    assert_eq!(s.world.as_ref().unwrap().tiles[26].damage.amount, 0);
    assert_eq!(s.scene_revision, revision + 1);
    s.receive(&damage, Duration::from_millis(8300)).unwrap();
    s.receive(&damage, Duration::from_millis(8500)).unwrap();
    s.receive(&damage, Duration::from_millis(8700)).unwrap();
    assert_eq!(s.world.as_ref().unwrap().tiles[26].damage.amount, 18);
    assert_eq!(
        s.world.as_ref().unwrap().tiles[26].damage.crack_frame(18),
        Some(3)
    );
    assert_eq!(s.world.as_ref().unwrap().tiles[26].foreground, 2);
    assert!(s.world.as_ref().unwrap().objects.is_empty());
    receive(&mut s, &tile_packet(2, 18, [2, 3]));
    assert_eq!(s.world.as_ref().unwrap().tiles[26].damage.amount, 0);
}

#[test]
fn damage_uses_exposed_layer_caps_increment_and_rejects_bad_packets_atomically() {
    let mut s = session();
    s.world.as_mut().unwrap().tiles[26].background = 4;
    let mut damage = tile_packet(2, 6, [2, 3]);
    damage[4] = 8;
    receive(&mut s, &damage);
    assert_eq!(
        s.world.as_ref().unwrap().tiles[26].damage.crack_frame(60),
        Some(0)
    );
    for (value, coords) in [(-1, [2, 3]), (256, [2, 3]), (6, [-1, 3])] {
        let mut malformed = tile_packet(2, value, coords);
        malformed[4] = 8;
        assert!(s.receive(&malformed, Duration::ZERO).is_err());
        assert_eq!(s.world.as_ref().unwrap().tiles[26].damage.amount, 6);
    }
    integer(&mut damage, 20, 255);
    receive(&mut s, &damage);
    assert_eq!(s.world.as_ref().unwrap().tiles[26].damage.amount, 60);
    receive(&mut s, &tile_packet(2, 2, [2, 3]));
    assert_eq!(s.world.as_ref().unwrap().tiles[26].damage.amount, 0);
    receive(&mut s, &tile_packet(2, 18, [2, 3]));
    assert_eq!(s.world.as_ref().unwrap().tiles[26].background, 4);
    assert_eq!(s.inventory.quantity(2), 5);
}

#[test]
fn snapshot_delta_and_requests_wait_for_authoritative_updates() {
    let mut session = session();
    assert_eq!(session.inventory.quantity(18), 1);
    assert_eq!(session.inventory.stacks[&2].flags, 1);
    let revision = session.scene_revision;
    assert!(session.inventory.select(2));
    assert!(session.edit_tile([2, 3]).unwrap());
    assert_eq!(session.inventory.quantity(2), 5);
    assert_eq!(session.world.as_ref().unwrap().tiles[26].foreground, 0);
    assert_eq!(session.scene_revision, revision);
    let outgoing = session.take_outgoing().unwrap();
    let Message::Update(update) = wire::decode(&outgoing).unwrap() else {
        panic!("expected update")
    };
    assert_eq!(update.subtype, 3);
    assert_eq!(crate::interaction::integer(update.payload, 20).unwrap(), 2);
    receive(&mut session, &tile_packet(1, 2, [2, 3]));
    assert_eq!(session.world.as_ref().unwrap().tiles[26].foreground, 2);
    assert_eq!(session.inventory.quantity(2), 4);
    let mut delta = packet(13, 1);
    delta[6] = 2;
    delta[7] = 200;
    integer(&mut delta, 20, 2);
    receive(&mut session, &delta);
    assert_eq!(session.inventory.quantity(2), 2); // removal wins over addition
}

#[test]
fn action_zero_breaks_foreground_then_background_including_fist() {
    let mut session = session();
    let tile = &mut session.world.as_mut().unwrap().tiles[26];
    tile.foreground = 2;
    tile.background = 4;
    tile.parent = 1;
    tile.flags = 0xffff;
    tile.extra = Some(crate::world::TileExtra::Door {
        guild: None,
        label: b"TEST".to_vec(),
        flags: 0,
    });
    receive(&mut session, &tile_packet(2, 18, [2, 3]));
    let tile = &session.world.as_ref().unwrap().tiles[26];
    assert_eq!((tile.foreground, tile.background, tile.parent), (0, 4, 1));
    assert_eq!(tile.flags, 0xffff & !(1 | 4 | 0x40 | 0x80 | 0x200));
    assert!(tile.extra.is_none());
    receive(&mut session, &tile_packet(2, 0, [2, 3]));
    assert_eq!(session.world.as_ref().unwrap().tiles[26].background, 0);
    assert_eq!(session.world.as_ref().unwrap().tiles[26].flags & 0x100, 0);
    assert_eq!(session.inventory.quantity(18), 1);
}

#[test]
fn background_placement_preserves_foreground_and_consumes_only_local_inventory() {
    let mut session = session();
    session.world.as_mut().unwrap().tiles[26].foreground = 2;
    session.world.as_mut().unwrap().tiles[26].flags = 0xffff;
    receive(&mut session, &tile_packet(2, 4, [2, 3]));
    assert_eq!(session.inventory.quantity(4), 5);
    receive(&mut session, &tile_packet(1, 4, [2, 3]));
    let tile = &session.world.as_ref().unwrap().tiles[26];
    assert_eq!((tile.foreground, tile.background), (2, 4));
    assert_eq!(tile.flags, 0xffff);
    assert_eq!(session.inventory.quantity(4), 4);
    let mut no_consume = tile_packet(1, 4, [2, 3]);
    float(&mut no_consume, 40, 1.);
    receive(&mut session, &no_consume);
    assert_eq!(session.inventory.quantity(4), 4);
}

#[test]
fn a_far_pickup_is_checked_first_and_sent_after_the_hops() {
    let mut session = session();
    receive(&mut session, &object_packet(-1, 2, 3., [32., 98.], 99));
    let there = session.avatars.local().unwrap().position;
    let far = [there[0] + 600., there[1]];
    session.avatars.local_mut().unwrap().position = far;
    assert!(session.collectable_from(there, &[1]).unwrap().is_empty(), "too fresh");
    session.clock = Duration::from_millis(630);
    while session.take_outgoing().is_some() {}
    assert!(session.collectable_from(far, &[1]).unwrap().is_empty(), "out of reach");
    // A check sends nothing, moves nothing and can be repeated.
    for _ in 0..2 {
        assert_eq!(session.collectable_from(there, &[1]).unwrap(), [1]);
    }
    assert_eq!(session.avatars.local().unwrap().position, far);
    assert!(session.take_outgoing_packet().is_none());

    session.avatars.local_mut().unwrap().position = there;
    session.collect_after(vec![vec![1], vec![2]], &[1]).unwrap();
    for hop in [vec![1], vec![2]] {
        let sent = session.take_outgoing_packet().unwrap();
        assert_eq!((sent.bytes, sent.reliable), (hop, true));
    }
    let pickup = session.take_outgoing_packet().unwrap();
    assert!(pickup.reliable);
    assert_eq!(pickup.bytes[4], 11);
    assert!(session.take_outgoing_packet().is_none());
    assert!(!session.collect_object(1).unwrap(), "waits before the next try");
}

#[test]
fn objects_spawn_modify_and_award_only_local_collection() {
    let mut session = session();
    receive(&mut session, &object_packet(-1, 2, 3., [32., 98.], 99));
    assert_eq!(session.world.as_ref().unwrap().objects[0].uid, 1);
    assert_eq!(session.inventory.quantity(2), 5);
    assert!(!session.collect_object(1).unwrap()); // native spawn scale is still below1
    session.tick(Duration::from_millis(629)).unwrap();
    assert!(!session.collect_object(1).unwrap());
    session.tick(Duration::from_millis(630)).unwrap();
    assert!(session.collect_object(1).unwrap());
    assert!(!session.collect_object(1).unwrap());
    assert_eq!(session.world.as_ref().unwrap().objects.len(), 1);
    assert_eq!(session.inventory.quantity(2), 5);
    let outgoing = session.take_outgoing().unwrap();
    let Message::Update(update) = wire::decode(&outgoing).unwrap() else {
        panic!("expected update")
    };
    assert_eq!(update.subtype, 11);
    assert_eq!(crate::interaction::integer(update.payload, 20).unwrap(), 1);
    assert_eq!(
        crate::interaction::integer(update.payload, 44).unwrap(),
        134
    );
    receive(&mut session, &object_packet(-3, 2, 7., [35., 100.], 1));
    assert_eq!(session.world.as_ref().unwrap().objects.len(), 1);
    assert_eq!(session.world.as_ref().unwrap().objects[0].amount, 7);
    assert_eq!(
        session.world.as_ref().unwrap().objects[0].spawned_at,
        Some(Duration::ZERO)
    );
    assert_eq!(
        session.world.as_ref().unwrap().objects[0].picked_at,
        Some(Duration::from_millis(630))
    );
    receive(&mut session, &object_packet(2, 1, 0., [0., 0.], 0));
    assert!(session.world.as_ref().unwrap().objects.is_empty());
    assert_eq!(session.inventory.quantity(2), 5);
    receive(&mut session, &object_packet(-1, 2, 3., [32., 98.], 0));
    receive(&mut session, &object_packet(1, 2, 0., [0., 0.], 0));
    assert!(session.world.as_ref().unwrap().objects.is_empty());
    assert_eq!(session.inventory.quantity(2), 8);
    receive(&mut session, &object_packet(1, 2, 0., [0., 0.], 0));
    assert_eq!(session.inventory.quantity(2), 8); // repeated removal cannot double-award
}

#[test]
fn malformed_authoritative_edits_leave_scene_and_inventory_unchanged() {
    let mut session = session();
    let scene = format!("{:?}", session.world);
    let inventory = session.inventory.clone();
    let revision = session.scene_revision;
    for packet in [
        tile_packet(1, 2, [-1, 3]),
        tile_packet(1, 2, [8, 3]),
        tile_packet(1, 113, [2, 3]),
        object_packet(-1, 113, 1., [32., 98.], 0),
        object_packet(-1, 2, 1., [f32::NAN, 98.], 0),
        object_packet(-1, 2, 1., [256., 98.], 0),
    ] {
        assert!(session.receive(&packet, Duration::ZERO).is_err());
        assert_eq!(format!("{:?}", session.world), scene);
        assert_eq!(session.inventory, inventory);
        assert_eq!(session.scene_revision, revision);
    }
}

/// The mod menu's pickup radius reaches items the avatar does not touch.
#[test]
fn the_pickup_radius_reaches_items_beside_the_avatar() {
    let mut session = session();
    receive(&mut session, &object_packet(-1, 2, 3., [60., 98.], 0));
    session.tick(Duration::from_millis(630)).unwrap();
    assert!(!session.collect_object(1).unwrap());
    session.interaction.pickup_margin = 8.; // the item starts 8 pixels past the avatar's edge
    assert!(!session.collect_object(1).unwrap());
    session.interaction.pickup_margin = 9.;
    assert!(session.collect_object(1).unwrap());
}

#[test]
fn automatic_pickup_requires_overlap_clear_center_and_inventory_room() {
    let mut session = session();
    receive(&mut session, &object_packet(-1, 2, 3., [52., 98.], 0));
    session.tick(Duration::from_millis(630)).unwrap();
    assert!(!session.collect_object(1).unwrap()); // collider edge contact is not overlap
    receive(&mut session, &object_packet(-3, 2, 3., [32., 98.], 1));
    session.tick(Duration::from_millis(630)).unwrap();
    session.world.as_mut().unwrap().tiles[25].foreground = 1;
    assert!(!session.collect_object(1).unwrap()); // object center inside solid tile
    session.world.as_mut().unwrap().tiles[25].foreground = 0;
    session
        .inventory
        .add(2, 195, session.items.as_ref().unwrap())
        .unwrap();
    assert!(!session.collect_object(1).unwrap()); // existing stack cannot fit award
    session.inventory.remove(2, 195).unwrap();
    // The refusal stamped the object too (WorldObject::m_timeTouched): 3 s until a retry.
    session.tick(Duration::from_millis(3630)).unwrap();
    session
        .step_players(
            crate::avatar::Input::default(),
            0.,
            Duration::from_millis(3630),
        )
        .unwrap();
    let mut pickups = 0;
    while let Some(bytes) = session.take_outgoing() {
        if let Message::Update(update) = wire::decode(&bytes).unwrap() {
            pickups += usize::from(update.subtype == 11);
        }
    }
    assert_eq!(pickups, 1);
    assert!(!session.collect_object(1).unwrap());
    assert_eq!(session.inventory.quantity(2), 5);
    assert_eq!(session.world.as_ref().unwrap().objects.len(), 1);
    // Pending native object scale keeps retries suppressed through3s.
    session
        .receive(
            &wire::text_packet(3, "action|log\nmsg|clock\n"),
            Duration::from_millis(6630),
        )
        .unwrap();
    assert!(!session.collect_object(1).unwrap());
    session.tick(Duration::from_millis(6631)).unwrap();
    assert!(session.collect_object(1).unwrap());
}

#[test]
fn interaction_cooldowns_and_leave_disconnect_clear_pending_actions() {
    let mut session = session();
    // A fist on empty air sends nothing (5.63 14057d49b), so punch a block.
    let world = session.world.as_mut().unwrap();
    let index = 3 * world.width as usize + 2;
    world.tiles[index].foreground = 2;
    assert!(session.edit_tile([2, 3]).unwrap());
    assert!(!session.edit_tile([2, 3]).unwrap());
    // receive advances the session clock without changing scene state.
    session
        .receive(
            &wire::text_packet(3, "action|log\nmsg|clock\n"),
            Duration::from_millis(200),
        )
        .unwrap();
    assert!(session.edit_tile([2, 3]).unwrap());
    session.leave_world().unwrap();
    assert!(!session.inventory.ready);
    assert!(session.world.is_none());
    assert!(!session.edit_tile([2, 3]).unwrap());
    assert!(!session.collect_object(1).unwrap());
    session.disconnected();
    assert!(session.take_outgoing().is_none());
    assert_eq!(session.state, State::Disconnected);
    session
        .receive(&inventory_packet(&[(2, 5, 0)]), Duration::from_secs(1))
        .unwrap();
    assert!(!session.inventory.ready);
}

#[test]
fn map_objects_before_local_spawn_do_not_fail_movement_poll() {
    let mut session = session();
    receive(&mut session, &object_packet(-1, 2, 1., [32., 98.], 0));
    session.avatars.actors.clear();
    session.avatars.local_id = None;
    session
        .step_players(Default::default(), 0.017, Duration::ZERO)
        .unwrap();
    assert!(session.take_outgoing().is_none());
    assert_eq!(session.world.as_ref().unwrap().objects.len(), 1);
    assert_eq!(session.inventory.quantity(2), 5);
}

#[test]
fn hud_requests_preserve_inventory_and_use_recovered_forms() {
    let mut s = session();
    let before = s.inventory.clone();
    s.hud_request("respawn").unwrap();
    assert_eq!(
        s.take_outgoing().unwrap(),
        wire::text_packet(2, "action|respawn\n")
    );
    s.hud_request("growid").unwrap();
    assert_eq!(
        s.take_outgoing().unwrap(),
        wire::text_packet(2, "action|growid\n")
    );
    s.hud_request("store").unwrap();
    assert_eq!(
        s.take_outgoing().unwrap(),
        wire::text_packet(2, "action|store\nlocation|bottommenu\n")
    );
    for (action, body) in [
        ("friends", "action|friends\n"),
        ("gem_store", "action|store\nlocation|gem\n"),
    ] {
        s.hud_request(action).unwrap();
        assert_eq!(s.take_outgoing().unwrap(), wire::text_packet(2, body));
    }
    assert!(s.hud_request("drop").is_err());
    assert!(s.take_outgoing().is_none());
    s.inventory.select(2);
    for (action, body) in [
        ("drop", "action|drop\n|itemID|2\n"),
        ("trash", "action|trash\n|itemID|2\n"),
        ("info", "action|info\n|itemID|2\n|count|5\n"),
    ] {
        s.hud_request(action).unwrap();
        assert_eq!(s.take_outgoing().unwrap(), wire::text_packet(2, body));
    }
    assert_eq!(s.inventory.stacks, before.stacks);
}

#[test]
fn chat_and_commands_use_native_text_envelope() {
    let mut s = session();
    for text in ["Hello world!", "/help", "/give 4 7", "Hello \u{1f980}"] {
        assert!(s.send_chat(text).unwrap());
        assert_eq!(
            s.take_outgoing().unwrap(),
            wire::text_packet(2, &format!("action|input\n|text|{text}"))
        );
        assert!(s.take_outgoing().is_none());
    }
    assert!(!s.send_chat("   ").unwrap());
    for text in [
        "bad|field",
        "bad\nfield",
        "bad\rfield",
        "bad\0field",
        &"a".repeat(257),
    ] {
        assert!(s.send_chat(text).is_err());
        assert!(s.take_outgoing().is_none());
    }
    assert!(s.send_chat(&"a".repeat(256)).unwrap());
    s.take_outgoing();
    s.state = State::WorldSelectReady;
    assert!(s.send_chat("/help").is_err());
    assert!(s.take_outgoing().is_none());
}

#[test]
fn text_log_replies_reach_bounded_chat_history() {
    let mut s = session();
    for index in 0..94 {
        s.receive(
            &wire::text_packet(3, &format!("action|log\nmsg|Reply {index}")),
            Duration::ZERO,
        )
        .unwrap();
    }
    assert_eq!(s.console.len(), 94);
    assert_eq!(s.console.front().unwrap(), "Reply 0");
    assert_eq!(s.console.back().unwrap(), "Reply 93");
    for index in 94..CONSOLE_HISTORY_LIMIT + 5 {
        s.receive(
            &wire::text_packet(3, &format!("action|log\nmsg|Reply {index}")),
            Duration::ZERO,
        )
        .unwrap();
    }
    assert_eq!(s.console.len(), CONSOLE_HISTORY_LIMIT);
    assert_eq!(s.console.front().unwrap(), "Reply 5");
    assert_eq!(
        s.console.back().unwrap(),
        &format!("Reply {}", CONSOLE_HISTORY_LIMIT + 4)
    );
}

#[test]
fn wrench_self_is_a_text_request_and_never_edits_the_world() {
    let mut s = session();
    s.inventory.select(32);
    let before = s.inventory.clone();
    let revision = s.scene_revision;
    let player = s.avatars.local().unwrap();
    let point = [
        player.position[0] + player.size[0] * 0.5,
        player.position[1] + player.size[1] * 0.5,
    ];
    assert!(s.wrench_player(1).unwrap());
    assert_eq!(
        s.take_outgoing().unwrap(),
        wire::text_packet(2, "action|wrench\n|netid|1\n")
    );
    assert!(!s.wrench_player(1).unwrap());
    assert!(s.take_outgoing().is_none());
    s.tick(Duration::from_millis(200)).unwrap();
    assert!(!s.wrench_player(999).unwrap());
    Arc::make_mut(s.items.as_mut().unwrap()).records[2].flags = 2;
    let world = s.world.as_mut().unwrap();
    let under = (point[1] / 32.) as usize * world.width as usize + (point[0] / 32.) as usize;
    world.tiles[under].foreground = 2;
    assert!(s.interact_at(point).unwrap());
    let body = s.take_outgoing().unwrap();
    assert_eq!(body[4], 3, "body clicks should target the underlying tile");
    s.tick(Duration::from_millis(400)).unwrap();
    s.avatars.actors.get_mut(&1).unwrap().frozen = true;
    assert!(!s.wrench_self().unwrap());
    s.avatars.actors.get_mut(&1).unwrap().frozen = false;
    s.avatars.actors.get_mut(&1).unwrap().dead = true;
    assert!(!s.wrench_self().unwrap());
    s.avatars.actors.get_mut(&1).unwrap().dead = false;
    s.state = State::WorldSelectReady;
    assert!(!s.wrench_self().unwrap());
    assert_eq!(s.inventory.stacks, before.stacks);
    assert_eq!(s.scene_revision, revision);
    assert!(s.interact_at([f32::NAN, 0.]).is_err());
}

#[test]
fn tile_wrench_targets_occupied_tiles_without_build_flags_or_inventory_changes() {
    let mut s = session();
    s.inventory.select(32);
    // 5.63 14057c88a: only Tile::IsEditable tiles take the wrench; others buzz.
    assert!(!s.edit_tile([2, 3]).unwrap(), "empty tile");
    s.world.as_mut().unwrap().tiles[26].foreground = 2;
    assert!(!s.edit_tile([2, 3]).unwrap(), "not wrenchable");
    assert!(s.take_outgoing().is_none());
    Arc::make_mut(s.items.as_mut().unwrap()).records[2].flags = 2;
    assert!(s.edit_tile([2, 3]).unwrap());
    let bytes = s.take_outgoing().unwrap();
    assert_eq!(bytes.len(), 61);
    assert_eq!(bytes[60], 0);
    let Message::Update(update) = wire::decode(&bytes).unwrap() else {
        panic!("expected update")
    };
    assert_eq!(update.subtype, 3);
    assert_eq!(crate::interaction::integer(update.payload, 20).unwrap(), 32);
    assert_eq!(crate::interaction::integer(update.payload, 44).unwrap(), 2);
    assert_eq!(s.world.as_ref().unwrap().tiles[26].foreground, 2);
    assert_eq!(s.inventory.quantity(32), 1);
    let movement = s
        .avatars
        .actors
        .get_mut(&1)
        .unwrap()
        .packet(Duration::ZERO)
        .unwrap();
    assert_eq!(
        u32::from_le_bytes(movement[16..20].try_into().unwrap()) & 0xe00,
        0
    );
}

#[test]
fn captured_special_item_requests_do_not_predict_successful_placement() {
    for (id, action, position, tile, captured_hex) in [
        // Current matched2.994 native consumable recording,2026-10-17.
        (
            228u16,
            8,
            [1772., 770.],
            [57, 24],
            "040000000300000000000000000000000000000000000000e40000000080dd440080404400000000000000000000000039000000180000000000000000",
        ),
        (
            822u16,
            8,
            [1772., 770.],
            [56, 23],
            "040000000300000000000000000000000000000000000000360300000080dd440080404400000000000000000000000038000000170000000000000074",
        ),
        (
            242u16,
            3,
            [1898., 770.],
            [60, 23],
            "040000000300000000000000000000000000000000000000f20000000040ed44008040440000000000000000000000003c000000170000000000000060",
        ),
        (
            1404u16,
            8,
            [1464., 770.],
            [44, 23],
            "0400000003000000000000000000000010000000000000007c0500000000b744008040440000000000000000000000002c000000170000000000000000",
        ),
    ] {
        let mut s = session();
        let db = Arc::make_mut(s.items.as_mut().unwrap());
        let mut item = db.records[2].clone();
        item.id = u32::from(id);
        item.action = action;
        db.records.resize(id as usize + 1, item.clone());
        db.records[id as usize] = item;
        let world = s.world.as_mut().unwrap();
        world.width = 100;
        world.height = 60;
        world.tiles.resize(6000, world.tiles[0].clone());
        let player = s.avatars.actors.get_mut(&1).unwrap();
        player.position = position;
        // The captured avatar already faced the side it built on.
        player.facing_left = id == 1404;
        s.inventory.add(id, 200, s.items.as_ref().unwrap()).unwrap();
        s.inventory.select(id);
        let revision = s.scene_revision;
        assert!(s.edit_tile(tile).unwrap());
        let bytes = s.take_outgoing().unwrap();
        let captured = (0..captured_hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&captured_hex[i..i + 2], 16).unwrap())
            .collect::<Vec<_>>();
        // Native seq694's unwritten trailer contains 0x60; compare the meaningful frame.
        assert_eq!(&bytes[..60], &captured[..60]);
        assert_eq!(bytes[60], 0);
        assert_eq!(bytes.len(), 61);
        assert_eq!(
            u32::from_le_bytes(bytes[24..28].try_into().unwrap()),
            id as u32
        );
        assert_eq!(
            i32::from_le_bytes(bytes[48..52].try_into().unwrap()),
            tile[0]
        );
        assert_eq!(
            i32::from_le_bytes(bytes[52..56].try_into().unwrap()),
            tile[1]
        );
        assert_eq!(bytes[16], if id == 1404 { 0x10 } else { 0 });
        assert_eq!(s.inventory.quantity(id), 200);
        assert_eq!(
            s.world.as_ref().unwrap().tiles[(tile[1] * 100 + tile[0]) as usize].foreground,
            0
        );
        assert_eq!(s.scene_revision, revision);
    }
}

#[test]
fn talk_bubble_windows_fades_and_history() {
    use wire::Variant::{Int, String as Text};
    let mut s = session();
    let mut send = |text: &str| {
        consumable_callback(
            &mut s,
            &[
                Text(b"OnTalkBubble".to_vec()),
                Int(1),
                Text(text.as_bytes().to_vec()),
                Int(0),
                Int(0),
            ],
        )
        .unwrap();
    };
    for msg in ["discard", "a", "b", "c", "d", ""] {
        send(msg);
    }
    assert_eq!(s.talk_bubbles.len(), 4);
    for (ms, alpha) in [
        (0, 0.),
        (150, 0.5),
        (300, 1.),
        (3000, 1.),
        (3500, 0.5),
        (3950, 0.),
        (4000, 0.),
    ] {
        s.tick(Duration::from_millis(ms)).unwrap();
        let mut visible = s.visible_bubbles();
        if alpha == 0. {
            assert!(visible.next().is_none());
        } else {
            let (actor, bubble) = visible.next().unwrap();
            assert_eq!(actor, 1);
            assert_eq!((bubble.items.concat().as_str(), bubble.chat), ("abcd", false));
            assert!((bubble.alpha - alpha).abs() < 0.001);
            assert!(visible.next().is_none());
        }
    }
    assert!(s.talk_bubbles.is_empty());
}

// 5.63 tile-touch handler gates (HandleTouchAtWorldCoordinates 14057c170).
#[test]
fn touch_gates_follow_dialog_reload_power_up_action_and_face_4260() {
    use crate::interaction::{AVATAR_ACTION_DAMAGED, AVATAR_ACTION_KILLED, touch_gates_pass};
    let plain = [0u16; 9];
    let mut face = plain;
    face[4] = 4260;
    // An open dialog/menu (DialogIsOpened 14054d1a0) ignores the touch.
    assert!(touch_gates_pass(false, false, false, 0, &plain));
    assert!(!touch_gates_pass(true, false, false, 0, &plain));
    // Reload (0.2 s) refuses unless a punch power-up is active.
    assert!(!touch_gates_pass(false, true, false, 0, &plain));
    assert!(touch_gates_pass(false, true, true, 0, &plain));
    // Action states: 7 (damaged) and 10 (killed) refuse; 8 and 9 always allow.
    for action in [AVATAR_ACTION_DAMAGED, AVATAR_ACTION_KILLED] {
        assert!(!touch_gates_pass(false, false, false, action, &plain));
        assert!(!touch_gates_pass(false, true, true, action, &plain));
    }
    assert!(crate::interaction::can_punch_or_build_now(false, false, 8, &face));
    assert!(crate::interaction::can_punch_or_build_now(false, false, 9, &face));
    assert!(!crate::interaction::can_punch_or_build_now(false, false, 0, &face));
    // The touch handler tests face 4260 before CanPunchOrBuildNow, so 8/9 do not help.
    assert!(!touch_gates_pass(false, false, false, 8, &face));
}

#[test]
fn fist_or_empty_hand_tap_on_own_door_uses_it_except_sungate() {
    use crate::interaction::fist_tap_uses_door;
    let mut door = crate::hazards::tests::empty_tile();
    door.foreground = 12;
    door.extra = Some(crate::world::TileExtra::Door { label: Vec::new(), flags: 0, guild: None });
    // Fist (type 0) and no item (item 0 has type 0) both use the door on a tap.
    assert!(fist_tap_uses_door(true, 0, true, &door, 2));
    // Not a tap, another item type, another tile, a sungate, or no door extra: punch.
    assert!(!fist_tap_uses_door(false, 0, true, &door, 2));
    assert!(!fist_tap_uses_door(true, 17, true, &door, 2));
    assert!(!fist_tap_uses_door(true, 0, false, &door, 2));
    assert!(!fist_tap_uses_door(true, 0, true, &door, 43));
    let mut block = door.clone();
    block.extra = None;
    assert!(!fist_tap_uses_door(true, 0, true, &block, 2));
}

#[test]
fn water_bucket_takes_the_placement_route_on_an_occupied_tile() {
    use crate::interaction::{WATER_BUCKET, takes_placement_route};
    assert!(takes_placement_route(0, 2));
    assert!(!takes_placement_route(2, 2));
    assert!(takes_placement_route(2, WATER_BUCKET));
    // Session: an ordinary block on an occupied tile only animates; 822 sends the request.
    let mut s = session();
    let db = Arc::make_mut(s.items.as_mut().unwrap());
    let template = db.records[2].clone();
    db.records.resize(WATER_BUCKET as usize + 1, template);
    db.records[WATER_BUCKET as usize].id = WATER_BUCKET as u32;
    db.records[WATER_BUCKET as usize].action = 8;
    receive(&mut s, &inventory_packet(&[(18, 1, 0), (2, 5, 0), (822, 5, 0)]));
    s.world.as_mut().unwrap().tiles[26].foreground = 2;
    s.inventory.selected = 2;
    assert!(!s.edit_tile([2, 3]).unwrap());
    assert!(s.take_outgoing().is_none());
    s.tick(Duration::from_millis(400)).unwrap();
    s.inventory.selected = WATER_BUCKET;
    assert!(s.edit_tile([2, 3]).unwrap());
    let sent = s.take_outgoing().unwrap();
    assert_eq!(sent[4], 3);
    assert_eq!(u32::from_le_bytes(sent[24..28].try_into().unwrap()), 822);
}

#[test]
fn no_active_item_falls_back_to_wrench_on_editable_tiles_then_fist() {
    use crate::interaction::{tile_editable, touch_item};
    assert_eq!(touch_item(2, true, true), 2);
    assert_eq!(touch_item(0, true, false), 32);
    assert_eq!(touch_item(0, false, true), 18);
    assert_eq!(touch_item(0, false, false), 0);
    let mut db = crate::hazards::tests::database(10000);
    db.records[12].flags = 2; // ItemInfo::IsEditable
    let mut tile = crate::hazards::tests::empty_tile();
    tile.foreground = 12;
    assert!(tile_editable(&tile, &db));
    tile.foreground = 11;
    assert!(!tile_editable(&tile, &db));
}

// 5.63 quick slots: the session records PlayerItems events the HUD applies.
#[test]
fn session_inventory_changes_drive_quick_slots() {
    use crate::inventory::QuickSlotEvent;
    let mut s = session();
    assert_eq!(s.inventory.quick_events, [QuickSlotEvent::Snapshot]);
    let mut hud = crate::world_hud::Hud::default();
    hud.quick = [None; 4];
    hud.sync_quick_slots(&mut s.inventory, s.items.as_deref());
    // Fist (type 0) is skipped by the refill, so items 2 and 4 fill slots 0 and 1.
    assert_eq!(hud.quick, [Some(2), Some(4), None, None]);
    // A placement debit that empties a stack (RemoveItem 140687f00) clears its slot.
    receive(&mut s, &inventory_packet(&[(18, 1, 0), (2, 1, 0), (4, 5, 0)]));
    hud.sync_quick_slots(&mut s.inventory, s.items.as_deref());
    receive(&mut s, &tile_packet(1, 2, [2, 3]));
    assert_eq!(s.inventory.quick_events, [QuickSlotEvent::Removed(2)]);
    hud.sync_quick_slots(&mut s.inventory, s.items.as_deref());
    assert_eq!(hud.quick, [None, Some(4), None, None]);
}

// Measured on the original 5.63 client (tools/parity-563/scenarios/build.py, "turn").
#[test]
fn a_punch_turns_the_avatar_before_its_request_and_building_after_it() {
    let mut s = session();
    let player = s.avatars.local_mut().unwrap();
    player.position = [2. * 32. + 6., 32.];
    player.facing_left = false;
    let world = s.world.as_mut().unwrap();
    let row = world.width as usize;
    world.tiles[row + 1].foreground = 2;
    s.inventory.select(18);
    assert!(s.edit_tile([1, 1]).unwrap());
    assert_eq!(s.take_outgoing().unwrap()[16] & 0x10, 0x10);
    s.clock += Duration::from_secs(1);
    s.world.as_mut().unwrap().tiles[row + 3].foreground = 0;
    s.inventory.add(2, 200, s.items.as_ref().unwrap()).unwrap();
    s.inventory.select(2);
    assert!(s.edit_tile([3, 1]).unwrap());
    let request = s.take_outgoing().unwrap();
    assert_eq!((request[24], request[16] & 0x10), (2, 0x10), "still facing left");
    assert!(!s.avatars.local().unwrap().facing_left);
}

// 5.43 HandleTouchAtWorldCoordinates 140bdcab0 / LevelTouchComponent::OnTouchEnd 140bdf230.
#[test]
fn raymans_fist_sends_one_punch_on_release() {
    let mut s = session();
    s.inventory.select(18);
    s.avatars.local_mut().unwrap().clothing[5] = crate::avatar::RAYMANS_FIST;
    assert!(s.interact_at([80., 48.]).unwrap());
    assert!(s.take_outgoing().is_none(), "the press only starts the charge");
    // The charge bypasses the punch reload, but a press while charging sends nothing.
    assert!(!s.interact_at([112., 48.]).unwrap());
    assert!(s.take_outgoing().is_none());
    assert!(s.pointer_released().unwrap());
    let packet = s.take_outgoing().expect("release punches");
    assert_eq!(packet, {
        let p = s.avatars.local().unwrap();
        let mut b = crate::interaction::request(3, 18, p.position, [2, 1]);
        if 2. * 32. + 16. < p.position[0] + p.size[0] * 0.5 {
            b[16] |= 0x10;
        }
        b
    });
    assert!(!s.pointer_released().unwrap());
    // A script's edit is a whole click: it lets go by itself, but not of the player's own charge.
    s.clock += Duration::from_secs(1);
    assert!(s.edit_tile([2, 1]).unwrap());
    assert!(s.take_outgoing().is_some());
    assert!(!s.avatars.local().unwrap().punch_power.charging);
    s.clock += Duration::from_secs(1);
    assert!(s.interact_at([80., 48.]).unwrap());
    assert!(!s.edit_tile([3, 1]).unwrap());
    assert!(s.avatars.local().unwrap().punch_power.charging);
    // Without the fist item a press punches at once.
    let mut s = session();
    let world = s.world.as_mut().unwrap();
    let index = world.width as usize + 2;
    world.tiles[index].foreground = 2;
    s.inventory.select(18);
    assert!(s.edit_tile([2, 1]).unwrap());
    assert!(s.take_outgoing().is_some());
}

#[test]
fn remote_punch_on_the_local_tile_knocks_back_and_reports_the_hit() {
    // 5.43 OnPunched 140b7d0b0 via SetVisualState; 5.63 0x14051c830 packet 0x17.
    let mut s = session();
    let local_id = s.avatars.local_id.unwrap();
    let at = s.avatars.local().unwrap().position;
    let tile = [((at[0] + 10.) / 32.) as i32, ((at[1] + 15.) / 32.) as i32];
    let mut remote = s.avatars.local().unwrap().clone();
    remote.net_id = 2;
    remote.local = false;
    remote.position = [at[0] - 64., at[1]];
    remote.extra.knockback_power = 300.;
    s.avatars.actors.insert(2, remote);
    while s.take_outgoing().is_some() {}
    let mut punch = packet(0, 2);
    integer(&mut punch, 12, 0x200);
    integer(&mut punch, 24, (at[0] - 64.).to_bits() as i32);
    integer(&mut punch, 28, at[1].to_bits() as i32);
    integer(&mut punch, 44, tile[0]);
    integer(&mut punch, 48, tile[1]);
    s.receive(&punch, Duration::from_millis(60)).unwrap();
    let local = &s.avatars.actors[&local_id];
    assert!((local.velocity[0] - 300.).abs() < 0.01, "{:?}", local.velocity);
    let sent: Vec<_> = std::iter::from_fn(|| s.take_outgoing()).collect();
    let reply = sent.iter().find(|p| p[4] == 0x17).expect("hit report");
    assert_eq!(i32::from_le_bytes(reply[12..16].try_into().unwrap()), 2);
    let width = s.world.as_ref().unwrap().width as i32;
    assert_eq!(i32::from_le_bytes(reply[24..28].try_into().unwrap()), tile[1] * width + tile[0]);

    // A music punch, or a frozen target, is not a hit.
    while s.take_outgoing().is_some() {}
    s.avatars.actors.get_mut(&2).unwrap().extra.punch_type = 18;
    s.receive(&punch, Duration::from_millis(80)).unwrap();
    assert!(std::iter::from_fn(|| s.take_outgoing()).all(|p| p[4] != 0x17));
    s.avatars.actors.get_mut(&2).unwrap().extra.punch_type = 0;
    s.avatars.actors.get_mut(&local_id).unwrap().set_freeze_state(1);
    s.receive(&punch, Duration::from_millis(100)).unwrap();
    assert!(std::iter::from_fn(|| s.take_outgoing()).all(|p| p[4] != 0x17));
}

#[test]
fn the_punch_button_hits_the_first_filled_tile_ahead() {
    // 5.43 NetAvatar::OnPressedPunchButton 140b7bff0 (5.63 14050f9b0).
    let mut s = session();
    let tile_req = |s: &mut Session| {
        std::iter::from_fn(|| s.take_outgoing())
            .find(|p| p[4] == 3)
            .map(|p| {
                let v = u32::from_le_bytes(p[24..28].try_into().unwrap());
                let t = [
                    i32::from_le_bytes(p[48..52].try_into().unwrap()),
                    i32::from_le_bytes(p[52..56].try_into().unwrap()),
                ];
                (v, t)
            })
    };
    while s.take_outgoing().is_some() {}
    // Probe at x 32, top 98: the tiles ahead are [2, 3] and [3, 3]. Empty: a swing only.
    assert!(s.punch_button().unwrap());
    assert_eq!(tile_req(&mut s), None);
    // The reload paces a held key.
    assert!(!s.punch_button().unwrap());
    s.tick(Duration::from_millis(250)).unwrap();
    s.world.as_mut().unwrap().tiles[3 * 8 + 3].foreground = 2;
    assert!(s.punch_button().unwrap());
    assert_eq!(tile_req(&mut s), Some((18, [3, 3])));
    // A background nearer wins; facing left looks the other way.
    s.tick(Duration::from_millis(500)).unwrap();
    s.world.as_mut().unwrap().tiles[3 * 8 + 2].background = 4;
    assert!(s.punch_button().unwrap());
    assert_eq!(tile_req(&mut s), Some((18, [2, 3])));
    s.tick(Duration::from_millis(750)).unwrap();
    s.avatars.local_mut().unwrap().facing_left = true;
    s.world.as_mut().unwrap().tiles[3 * 8].foreground = 2;
    assert!(s.punch_button().unwrap());
    assert_eq!(tile_req(&mut s), Some((18, [0, 3])));
    // No Fist, no punch.
    s.tick(Duration::from_millis(1000)).unwrap();
    s.receive(&inventory_packet(&[(32, 99, 0)]), Duration::ZERO).unwrap();
    assert!(!s.punch_button().unwrap());
}

// 5.63 HandleSpecialEvent 140550e30 / PlayerAdventure::SetItem 14062bfc0 and the adventure
// activation in HandleTouchAtWorldCoordinates (14057c42d).
#[test]
fn adventure_items_from_packet_35_let_a_fist_tap_activate_the_gorilla() {
    let mut s = session();
    let db = Arc::make_mut(s.items.as_mut().unwrap());
    let template = db.records[2].clone();
    db.records.resize(0x1f1b, template);
    for (id, record) in db.records.iter_mut().enumerate().skip(113) {
        record.id = id as u32;
    }
    let world = s.world.as_mut().unwrap();
    world.tiles[25].foreground = 0x6a4; // Adventure item 1700 at [1, 3]
    world.tiles[26].foreground = 0x1268; // Angry Adventure Gorilla at [2, 3]
    world.tiles[26].flags |= 0x40;
    world.tiles[27].foreground = 2; // not an adventure item
    let event = |slot: i32, tile: [i32; 2]| {
        let mut p = packet(35, slot);
        integer(&mut p, 0x2c, tile[0]);
        integer(&mut p, 0x30, tile[1]);
        p
    };
    // SetItem ignores a non-adventure tile.
    receive(&mut s, &event(0, [3, 3]));
    assert_eq!(s.world.as_ref().unwrap().tiles[27].flags & 0x40, 0);
    receive(&mut s, &event(0, [1, 3]));
    assert_eq!(s.world.as_ref().unwrap().tiles[25].flags & 0x40, 0x40);
    s.inventory.selected = 18;
    let at = [2. * 32. + 16., 3. * 32. + 16.];
    assert!(s.primary_pointer(at, true).unwrap());
    let first = s.take_outgoing().unwrap();
    assert_eq!((first[4], &first[48..56]), (7, &[2, 0, 0, 0, 3, 0, 0, 0][..]));
    // The touch continues with the punch.
    assert_eq!(s.take_outgoing().unwrap()[4], 3);
    // A held press is not a tap.
    s.tick(Duration::from_millis(400)).unwrap();
    assert!(s.primary_pointer(at, false).unwrap());
    assert_eq!(s.take_outgoing().unwrap()[4], 3);
    assert!(s.take_outgoing().is_none());
    // The other events: lives, brazier, idol, tomb gates and the used robber.
    for (i, id) in [(30, 4706), (31, 4710), (32, 4744), (33, 4742), (34, 4698)] {
        s.world.as_mut().unwrap().tiles[i].foreground = id;
    }
    let robber = { let w = s.world.as_ref().unwrap().width as i32; [33 % w, 33 / w] };
    let solid = |s: &Session, i| s.world.as_ref().unwrap().solid_for(i, 8, None).unwrap();
    assert!((30..35).all(|i| solid(&s, i)));
    for (kind, value) in [(1, [1, 0]), (2, [1, 0]), (5, [1, 0]), (3, [2, 60]), (4, robber)] {
        let mut p = event(0, value);
        p[4 + 3] = kind;
        receive(&mut s, &p);
    }
    assert!((30..33).all(|i| !solid(&s, i)) && solid(&s, 34));
    let world = s.world.as_mut().unwrap();
    assert_eq!(world.tiles[33].flags & 0x40, 0x40);
    assert_eq!(world.adventure.lives_label().unwrap(), " `1(2 lives)``");
    world.adventure.died();
    assert_eq!(world.adventure.lives_label().unwrap(), " `4(last life!)``");
    // Net ID -1 resets: the held tile loses flag 0x40 and the tap only punches.
    receive(&mut s, &event(-1, [0, 0]));
    assert_eq!(s.world.as_ref().unwrap().tiles[25].flags & 0x40, 0);
    s.tick(Duration::from_millis(800)).unwrap();
    assert!(s.primary_pointer(at, true).unwrap());
    assert_eq!(s.take_outgoing().unwrap()[4], 3);
    assert!(s.take_outgoing().is_none());
}

// 5.63 14057c4f9: packet 20 byte 1 is the punch type; PUNCH_TYPE_MUSIC (18) with a
// FIST-type item only starts the punch, without a tile packet.
#[test]
fn music_punch_type_starts_the_punch_without_a_tile_request() {
    let mut s = session();
    s.profile = crate::protocol::ProtocolVersion::Modern562;
    let mut p = packet(20, 1);
    p[5] = crate::interaction::PUNCH_TYPE_MUSIC;
    p[6] = 128;
    p[7] = 128;
    receive(&mut s, &p);
    assert_eq!(s.touch.punch_type, crate::interaction::PUNCH_TYPE_MUSIC);
    s.inventory.selected = 18;
    assert!(!s.edit_tile([2, 3]).unwrap());
    assert!(s.take_outgoing().is_none());
    // The punch reload started: another touch inside 200 ms does nothing.
    s.inventory.selected = 2;
    assert!(!s.edit_tile([2, 2]).unwrap());
    assert!(s.take_outgoing().is_none());
    // Other item types are not affected.
    s.tick(Duration::from_millis(400)).unwrap();
    assert!(s.edit_tile([2, 2]).unwrap());
    // A new local spawn resets the punch type and reads smstate.
    s.touch.local_spawn(b"spawn|avatar\nnetID|1\nmstate|0\nsmstate|1\n");
    assert_eq!((s.touch.punch_type, s.touch.supermod), (0, true));
    s.touch.local_spawn(b"spawn|avatar\nsmstate|0\n");
    assert!(!s.touch.supermod);
}

// 5.63 14057c685: a supermod (+0x182) bypasses the punch/build range; 14057c1d6: a pet
// battle ignores the touch; 14057c743: 3156 needs a background.
#[test]
fn supermod_range_pet_battle_gate_and_vaporizer_background() {
    let mut s = session();
    s.inventory.selected = 18;
    // A punch on an empty tile sends no request.
    s.world.as_mut().unwrap().tiles[7].foreground = 2;
    assert!(s.edit_tile([7, 0]).is_err());
    s.touch.supermod = true;
    assert!(s.edit_tile([7, 0]).unwrap());
    s.take_outgoing();
    s.tick(Duration::from_millis(400)).unwrap();
    s.avatars.actors.values_mut().for_each(|p| p.extra.pet_battle = true);
    assert!(!s.edit_tile([2, 3]).unwrap());
    assert!(s.take_outgoing().is_none());
    s.avatars.actors.values_mut().for_each(|p| p.extra.pet_battle = false);
    let db = Arc::make_mut(s.items.as_mut().unwrap());
    let template = db.records[4].clone();
    db.records.resize(3157, template);
    db.records[3156].id = 3156;
    receive(&mut s, &inventory_packet(&[(18, 1, 0), (3156, 5, 0)]));
    s.inventory.selected = 3156;
    s.world.as_mut().unwrap().tiles[26].background = 0;
    assert!(!s.edit_tile([2, 3]).unwrap());
    assert!(s.take_outgoing().is_none());
}

// 5.63 OnDamage 1403bcf10 sets action 7; it lasts while the hurt avatar is airborne.
#[test]
fn damaged_action_blocks_touches_while_airborne() {
    use crate::interaction::{AVATAR_ACTION_DAMAGED, AVATAR_ACTION_KILLED, avatar_action};
    assert_eq!(avatar_action(true, 0.4, false), AVATAR_ACTION_KILLED);
    assert_eq!(avatar_action(false, 0.4, false), AVATAR_ACTION_DAMAGED);
    assert_eq!(avatar_action(false, 0.4, true), 0);
    assert_eq!(avatar_action(false, 0., false), 0);
    let mut s = session();
    s.inventory.selected = 18;
    let player = s.avatars.actors.get_mut(&1).unwrap();
    player.hurt_flash = 0.3;
    player.grounded = false;
    s.world.as_mut().unwrap().tiles[26].foreground = 2;
    assert!(!s.edit_tile([2, 3]).unwrap());
    s.avatars.actors.get_mut(&1).unwrap().grounded = true;
    assert!(s.edit_tile([2, 3]).unwrap());
}

// 5.63 IsInFTUE (1405522f0): OnFTUEWorldSwitchSetActive or packet-20 secondary flag 0x8000;
// during it UpdateQuickSlotsWithUsedItem keeps the fist in slot 0.
#[test]
fn first_time_tutorial_keeps_the_fist_in_quick_slot_zero() {
    let mut s = session();
    s.profile = crate::protocol::ProtocolVersion::Modern562;
    assert!(!s.in_ftue());
    let mut p = packet(20, 1);
    p[6] = 128;
    p[7] = 128;
    integer(&mut p, 12, 0x8000);
    receive(&mut s, &p);
    assert!(s.in_ftue());
    integer(&mut p, 12, 0);
    receive(&mut s, &p);
    assert!(!s.in_ftue());
    s.touch.ftue_switch = true;
    assert!(s.in_ftue());
    let mut hud = crate::world_hud::Hud::default();
    hud.in_ftue = true;
    hud.selected(32, s.items.as_deref());
    assert_eq!(hud.quick[0], Some(18));
    hud.in_ftue = false;
    hud.selected(32, s.items.as_deref());
    assert_eq!(hud.quick[0], Some(32));
}

#[test]
fn a_fist_charged_with_the_punch_key_follows_the_avatar_and_strikes_on_release() {
    let mut s = session();
    let player = s.avatars.local_mut().unwrap();
    player.clothing[5] = crate::avatar::RAYMANS_FIST;
    player.position = [2. * 32. + 6., 32.];
    player.facing_left = false;
    let world = s.world.as_mut().unwrap();
    let row = world.width as usize;
    for x in [1, 3] {
        world.tiles[row + x].foreground = 2;
    }
    while s.take_outgoing().is_some() {}
    assert!(!s.punch_held(false).unwrap());
    s.punch_held(true).unwrap();
    assert!(s.take_outgoing().is_none(), "holding only charges");
    assert_eq!(s.avatars.local().unwrap().punch_power.target, [3, 1]);
    s.avatars.local_mut().unwrap().facing_left = true;
    s.punch_held(true).unwrap();
    assert!(s.take_outgoing().is_none());
    assert!(s.punch_held(false).unwrap());
    let sent = s.take_outgoing().expect("letting go punches");
    let mut expected = crate::interaction::request(3, 18, s.avatars.local().unwrap().position, [1, 1]);
    expected[16] |= 0x10;
    assert_eq!(sent, expected);
    assert!(!s.punch_held(false).unwrap());
    assert!(s.take_outgoing().is_none());
}

/// tools/parity-563/scenarios/locked.py, recorded on 5.63: in a stranger's world the original swings and sends every
/// request; the server refuses it.
#[test]
fn a_strangers_world_lock_stops_no_request() {
    for (id, foreground) in [(18, 2), (18, 0), (2, 0)] {
        let mut s = protected_session(1, vec![]);
        s.profile = crate::protocol::ProtocolVersion::Modern562;
        s.inventory.select(id);
        let world = s.world.as_mut().unwrap();
        assert!(!world.can_edit(26, Some(77)).unwrap());
        world.tiles[26].foreground = foreground;
        assert!(s.edit_tile([2, 3]).unwrap(), "item {id} on {foreground}");
        assert_eq!(s.take_outgoing().is_some(), foreground != 0 || id != 18, "item {id} on {foreground}");
        assert!(s.avatars.local().unwrap().pose.interaction.is_some(), "item {id} on {foreground}");
    }
}
