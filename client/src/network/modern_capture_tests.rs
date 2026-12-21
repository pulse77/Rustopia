// SPDX-License-Identifier: MIT
//! Ignored local-only replay. Generate the private fixture with
//! `python scripts/modern559-prepare-replay.py`, then run
//! `cargo test modern_full_capture_replay -- --ignored --nocapture`.
//! This tests receive-handler interoperability and matching native cache validation.
//! It does not authenticate, validate media,
//! simulate recorded input physics or open a network connection.
use super::*;
use std::path::PathBuf;

struct ReplayReader<'a> {
    bytes: &'a [u8],
    at: usize,
}
impl<'a> ReplayReader<'a> {
    fn take(&mut self, size: usize) -> &'a [u8] {
        let end = self.at.checked_add(size).expect("replay length overflow");
        let value = self
            .bytes
            .get(self.at..end)
            .expect("truncated private replay");
        self.at = end;
        value
    }
    fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.take(4).try_into().unwrap())
    }
    fn u64(&mut self) -> u64 {
        u64::from_le_bytes(self.take(8).try_into().unwrap())
    }
}

fn fixture_path() -> PathBuf {
    std::env::var_os("GT_MODERN559_REPLAY")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(
                std::env::var_os("LOCALAPPDATA")
                    .expect("LOCALAPPDATA or GT_MODERN559_REPLAY required"),
            )
            .join("GrowtopiaRewrite/analysis/5.59-packets/replay-20261014T225447848Z-pid24316.bin")
        })
}

fn text_value<'a>(text: &'a [u8], key: &[u8]) -> &'a str {
    let value = wire::field(text, key).or_else(|| {
        text.split(|b| *b == b'\n').find_map(|line| {
            let line = line.strip_prefix(b"|")?;
            let split = line.iter().position(|b| *b == b'|')?;
            (&line[..split] == key).then_some(&line[split + 1..])
        })
    });
    std::str::from_utf8(value.expect("recorded action missing field"))
        .expect("recorded action field not UTF8")
}

fn drive_action(session: &mut Session, packet: &[u8], seq: u32) -> bool {
    let text = &packet[4..packet.len() - 1]; // Exclude precisely one allocation byte.
    match wire::field(text, b"action").unwrap_or(b"") {
        b"join_request" => session
            .join_world(text_value(text, b"name"))
            .unwrap_or_else(|error| panic!("TX{seq}: join transition: {error}")),
        b"quit_to_exit" => session
            .leave_world()
            .unwrap_or_else(|error| panic!("TX{seq}: leave transition: {error}")),
        b"dialog_return" => {
            let dialog = session
                .dialog
                .as_mut()
                .unwrap_or_else(|| panic!("TX{seq}: no parsed dialog"));
            assert_eq!(
                dialog.name,
                text_value(text, b"dialog_name"),
                "TX{seq}: dialog identity"
            );
            for input in &mut dialog.inputs {
                if let Some(value) = wire::field(text, input.name.as_bytes()) {
                    input.value = std::str::from_utf8(value).unwrap().into();
                }
            }
            for checkbox in &mut dialog.checkboxes {
                if let Some(value) = wire::field(text, checkbox.name.as_bytes()) {
                    checkbox.checked = value == b"1";
                }
            }
            if let Some(button) = wire::field(text, b"buttonClicked") {
                let index = dialog.records.iter().position(|record| {
                    matches!(record, crate::dialog::Record::Button { name, .. } if name.as_bytes() == button)
                }).expect("missing captured button");
                assert_eq!(
                    dialog.button_response(index).unwrap().as_bytes(),
                    text,
                    "TX{seq} button"
                );
                assert!(session.click_dialog_button(index));
                return true;
            }
            // Returns without clicked buttons exercise the
            // same parser/serializer and close path used by the client UI.
            assert_eq!(
                dialog.response().as_bytes(),
                text,
                "TX{seq}: dialog response bytes"
            );
            session.close_dialog(true);
            return true;
        }
        b"complete_seeddiary_tutorial" => session.close_dialog(true),
        b"storenavigate" => session.hud_request("featured_gems").unwrap(),
        b"killstore" => session.close_dialog(false),
        b"validate_world" => {
            session.validate_world(text_value(text, b"name")).unwrap();
        }
        b"respawn" => session.hud_request("respawn").unwrap(),
        b"trash" | b"drop" => {
            let id = text_value(text, b"itemID").parse().unwrap();
            assert!(
                session.inventory.select(id),
                "TX{seq}: inventory item unavailable"
            );
            session.hud_request(text_value(text, b"action")).unwrap();
        }
        b"wrench" => {
            assert!(session.inventory.select(32));
            assert!(
                session.wrench_self().unwrap(),
                "TX{seq}: self wrench request unavailable"
            );
        }
        b"input" => assert!(session.send_chat(text_value(text, b"text")).unwrap()),
        b"friends" => session.hud_request("friends").unwrap(),
        b"store" if wire::field(text, b"location") == Some(b"gem") => {
            session.hud_request("gem_store").unwrap()
        }
        b"store" => session.hud_request("store").unwrap(),
        b"setSkin" => session
            .set_skin(text_value(text, b"color").parse().unwrap())
            .unwrap(),
        b"buy" => session.browse_store(text_value(text, b"item")).unwrap(),
        b"quit" => session.quit(),
        // Enter-game is generated by the acceptance/media gate.
        _ => {}
    }
    if wire::field(text, b"action") != Some(&b"enter_game"[..]) {
        assert!(
            session.outgoing.0.iter().any(|p| p.bytes.len() >= 5
                && p.bytes[..4] == packet[..4]
                && p.bytes[4..p.bytes.len() - 1] == *text),
            "TX{seq}: generated meaningful request bytes differ from capture"
        );
    }
    false
}

#[test]
#[ignore = "requires local private capture; prepare with scripts/modern559-prepare-replay.py"]
fn modern_full_capture_replay() {
    let path = fixture_path();
    let bytes = std::fs::read(&path)
        .expect("prepare private replay with scripts/modern559-prepare-replay.py");
    let mut reader = ReplayReader {
        bytes: &bytes,
        at: 0,
    };
    assert_eq!(reader.take(8), b"GT559RP1");
    let frequency = reader.u64();
    assert!(frequency > 0);
    let count = reader.u32();
    assert!(count < 100_000);
    let catalog_size = reader.u32() as usize;
    assert!(catalog_size <= items::MAX_DATABASE_BYTES);
    // Source SHA256s are retained in the private header for operator provenance.
    // The standard-library-only replay does not substitute an unverified crypto
    // implementation; generator checks and reports the hashes before writing.
    let _source_digests = reader.take(96);
    let catalog_bytes = reader.take(catalog_size);
    let catalog = ItemDatabase::parse_for_profile(catalog_bytes, ProtocolVersion::Modern562)
        .expect("matching native cache");
    let multiplayer = count == 2458;
    let december = count == 2326 || multiplayer;
    let mut peak = 0;
    if december {
        assert_eq!((catalog.version, catalog.records.len()), (27, 16606));
    }
    let expected_hash = items::hash(catalog_bytes);
    if !december {
        assert_eq!((catalog.version, catalog.records.len()), (27, 16434));
        assert_eq!(items::hash(catalog_bytes), 966734738);
    }
    let mut session = Session::with_options(
        "Replay",
        Some(catalog_bytes.to_vec()),
        ConnectionOptions {
            profile: ProtocolVersion::Modern562,
            // Offline Session only. Recorded redirects contain public addresses.
            // No Connection or socket is created by this replay.
            transport: crate::network::TransportMode::StandardPublic,
            ..Default::default()
        },
    )
    .unwrap();
    let mut purchase_before = [0; 2];
    let mut checked_actions = 0;
    let mut rx = 0;
    let mut maps = 0;
    let mut inventory = 0;
    let mut dialogs = 0;
    let mut submitted = 0;
    let mut stores = 0;
    let mut accepts = 0;
    let mut redirects = 0;
    let mut connection = 0;
    let mut last_time = Duration::ZERO;
    let mut previous_seq = 0;
    let mut delayed_position_seen = false;
    let mut delayed_position_applied = false;
    for _ in 0..count {
        let seq = reader.u32();
        let conn = reader.u32();
        let ticks = reader.u64();
        let direction = reader.take(1)[0];
        let size = reader.u32() as usize;
        assert!(size <= wire::MAX_PACKET);
        let packet = reader.take(size);
        assert!(seq > previous_seq);
        previous_seq = seq;
        let now = Duration::from_secs(ticks / frequency)
            + Duration::from_nanos(((ticks % frequency) * 1_000_000_000) / frequency);
        assert!(now >= last_time);
        last_time = now;
        if conn != connection {
            connection = conn;
            session.connected(now);
        }
        session
            .tick(now)
            .unwrap_or_else(|error| panic!("record{seq}: delayed handler: {error}"));
        assert!(
            !matches!(session.state, State::Failed(_) | State::Disconnected),
            "record{seq}: unexpected state {:?}",
            session.state
        );
        if delayed_position_seen && !delayed_position_applied && now.as_secs_f64() >= 104.0 {
            let player = session.avatars.local().expect("respawn local player");
            assert_eq!(player.position, [1440., 736.]);
            assert!(!player.dead && !player.frozen);
            delayed_position_applied = true;
        }
        if direction == 2 {
            if packet.get(4) == Some(&0) && packet[..4] == 4u32.to_le_bytes() {
                // Replay captured local positions instead of claiming input/physics
                // reconstruction. Server-authoritative changes still use receive().
                if let Some(player) = session
                    .avatars
                    .local_id
                    .and_then(|id| session.avatars.actors.get_mut(&id))
                {
                    let movement = crate::avatar::Movement::read(&packet[4..]).unwrap();
                    player.position = movement.position;
                    player.velocity = movement.velocity;
                    player.grounded = movement.flags & 0x20 != 0;
                    player.facing_left = movement.flags & 0x10 != 0;
                }
            } else {
                if multiplayer {
                    let text = &packet[4..packet.len() - 1];
                    match wire::field(text, b"action").unwrap() {
                        b"join_request" => session.join_world(text_value(text, b"name")).unwrap(),
                        b"quit_to_exit" => session.leave_world().unwrap(),
                        _ => {}
                    }
                } else {
                    submitted += usize::from(drive_action(&mut session, packet, seq));
                }
                checked_actions += 1;
                if december && seq == 1157 {
                    assert_eq!(session.gems, 25);
                    purchase_before = [12, 20].map(|id| session.inventory.quantity(id));
                }
            }
        } else {
            assert_eq!(direction, 1);
            rx += 1;
            let message = wire::decode_for_profile(packet, session.profile).unwrap();
            let mut name = Vec::new();
            if let Message::Update(update) = &message {
                if update.subtype == 1 {
                    let values =
                        wire::variants_for_profile(update.extension, session.profile).unwrap();
                    if let Some(Variant::String(value)) = &values[0] {
                        name = value.clone();
                    }
                    if name == ACCEPT {
                        let Some(Variant::UInt(hash)) = values[1] else {
                            panic!("accept hash")
                        };
                        assert_eq!(hash, expected_hash);
                        accepts += 1;
                    }
                    if !december && name == b"OnSetPos" && update.delay == 2000 {
                        assert_eq!(session.avatars.local().unwrap().position, [563., 578.]);
                        delayed_position_seen = true;
                    }
                }
                if update.subtype == 4 {
                    maps += 1;
                    // The recordings follow restored worlds. Opt into decoding those
                    // maps for replay only. Production skips them before selection.
                    if session.state == State::AwaitWorldSelect {
                        session.world_requested = true;
                    }
                }
                if update.subtype == 9 {
                    inventory += 1;
                }
            }
            session
                .receive(packet, now)
                .unwrap_or_else(|error| panic!("RX{seq}: handler failed: {error}"));
            if matches!(session.state, State::ItemsValidated { .. }) {
                // Headless replay validates cache bytes normally, then explicitly
                // advances only the media gate (no media fixtures are embedded).
                session.begin_media(now).unwrap();
                session.media_ready(now).unwrap();
            }
            if multiplayer {
                peak = peak.max(session.avatars.actors.len());
                if name == b"OnDialogRequest" {
                    dialogs += 1;
                    if seq == 94 {
                        assert!(session.pending.iter().any(|(_,_,values)|matches!(&values[0],Some(Variant::String(n)) if n==b"OnDialogRequest")));
                    } else {
                        assert!(
                            session.dialog.is_some(),
                            "RX{seq} {}",
                            session.interaction_hint
                        );
                    }
                }
                if seq == 659 {
                    assert_eq!(
                        session
                            .world
                            .as_ref()
                            .unwrap()
                            .serialization
                            .as_ref()
                            .unwrap()
                            .modifiers
                            .len(),
                        5
                    );
                }
                if seq == 1302 {
                    assert_eq!(session.doors.checkpoint, Some(3355));
                }
                if seq == 1470 {
                    assert!(session.trade.is_some());
                }
                if seq == 1808 {
                    assert!(session.trade.is_none());
                }
                if session.take_redirect().is_some() {
                    redirects += 1;
                }
                while session.take_outgoing().is_some() {}
                while session.take_sound().is_some() {}
                continue;
            }
            if name == b"OnDialogRequest" {
                dialogs += 1;
                let delay = match &message {
                    Message::Update(update) => update.delay,
                    _ => 0,
                };
                if delay > 0 {
                    assert!(session.pending.iter().any(|(_, _, values)|
                        matches!(&values[0], Some(Variant::String(name)) if name == b"OnDialogRequest")),
                        "RX{seq}: delayed dialog was not scheduled");
                } else {
                    assert!(
                        session.dialog.is_some(),
                        "RX{seq}: dialog unsupported: {}",
                        session.interaction_hint
                    );
                }
            }
            if name == b"OnStoreRequest" {
                stores += 1;
                assert!(session.dialog.as_ref().is_some_and(|dialog| dialog.store));
            }
            if december {
                match seq {
                    69 => {
                        let world = session.world.as_ref().unwrap();
                        assert_eq!(
                            (
                                world.objects.len(),
                                world.objects[0].item,
                                world.last_object_uid
                            ),
                            (1, 223, 1)
                        );
                    }
                    95 => assert_eq!(
                        session
                            .world
                            .as_ref()
                            .unwrap()
                            .serialization
                            .as_ref()
                            .unwrap()
                            .npcs
                            .0
                            .len(),
                        13
                    ),
                    1172 => {
                        assert_eq!(
                            [12, 20].map(|id| session.inventory.quantity(id)),
                            purchase_before.map(|n| n + 1)
                        );
                        assert!(session.console.back().unwrap().contains("Received"));
                    }
                    2083 => assert!(session.avatars.local().unwrap().dead),
                    2516 => {
                        let player = session.avatars.local().unwrap();
                        assert!(!player.dead && !player.frozen);
                        assert!(
                            session
                                .talk_bubbles
                                .iter()
                                .any(|b| b.text == "good bye mate!!!!")
                        );
                    }
                    _ => {}
                }
                if session.take_redirect().is_some() {
                    redirects += 1;
                }
                while session.take_outgoing().is_some() {}
                while session.take_sound().is_some() {}
                continue;
            }
            if let Message::Update(update) = message {
                if update.subtype == 4 {
                    assert_eq!(session.world.as_ref().unwrap().tiles.len(), 6000);
                }
                if update.subtype == 9 {
                    assert_eq!(
                        (session.inventory.capacity, session.inventory.stacks.len()),
                        (16, 15)
                    );
                    assert_eq!(session.inventory.quantity(2), 133);
                }
            }
            match seq {
                257 | 269 => {
                    let tile = &session.world.as_ref().unwrap().tiles[22 * 100 + 57];
                    assert_eq!(tile.foreground, if seq == 257 { 5 } else { 381 });
                    let Some(crate::world::TileExtra::Tree(tree)) = &tile.extra else {
                        panic!("RX{seq}: missing tree")
                    };
                    assert_eq!(tree.fruit_count, if seq == 257 { 2 } else { 4 });
                }
                283 => assert!(session.pending.iter().any(|(_,_,v)|matches!(&v[0],Some(Variant::String(name)) if name==b"OnSetClothing")),"delayed clothing callback must wait for its timer"),
                294 => assert_eq!(session.avatars.local().unwrap().clothing,[0;9]),
                298 => assert_eq!(session.inventory.quantity(5028), 0),
                306 => assert_eq!(session.inventory.quantity(223), 0),
                323 => assert!(
                    matches!(&session.world.as_ref().unwrap().tiles[22*100+58].extra,
                    Some(crate::world::TileExtra::Sign{label,..}) if label==b"hello world this is a sign!!!")
                ),
                372 | 385 => assert_eq!(
                    session.world.as_ref().unwrap().tiles[22 * 100 + 45].flags & 0x80 != 0,
                    seq == 372
                ),
                394 => assert_eq!(
                    session.world.as_ref().unwrap().tiles[25 * 100 + 48].foreground,
                    0
                ),
                403 | 407 => {
                    let uid = if seq == 403 { 4 } else { 3 };
                    assert!(
                        !session
                            .world
                            .as_ref()
                            .unwrap()
                            .objects
                            .iter()
                            .any(|o| o.uid == uid)
                    );
                    if seq == 407 {
                        assert_eq!(session.inventory.quantity(20), 1);
                    }
                }
                453 => assert_eq!(session.avatars.local().unwrap().skin, 2864971775),
                871 => assert_eq!(
                    session.world.as_ref().unwrap().tiles[22 * 100 + 68].foreground,
                    10
                ),
                876 => assert_eq!(
                    session.world.as_ref().unwrap().tiles[25 * 100 + 64]
                        .damage
                        .amount,
                    6
                ),
                _ => {}
            }
            if session.take_redirect().is_some() {
                redirects += 1;
            }
        }
        // No network is connected. Discard generated login/action packets without
        // formatting or logging their potentially private fields.
        while session.take_outgoing().is_some() {}
        while session.take_sound().is_some() {}
    }
    assert_eq!(reader.at, bytes.len());
    if multiplayer {
        assert_eq!((rx, maps, redirects, dialogs), (2240, 4, 7, 6));
        assert!(peak >= 22);
        eprintln!("Multiplayer replay passed, peak {peak} actors");
        return;
    }
    if december {
        eprintln!(
            "December RX {rx} maps {maps} inventory {inventory} dialogs {dialogs} stores {stores} accepts {accepts} redirects {redirects}"
        );
        assert_eq!(
            (
                rx,
                maps,
                inventory,
                dialogs,
                stores,
                accepts,
                redirects,
                checked_actions
            ),
            (1804, 1, 1, 7, 20, 2, 2, 37)
        );
        assert_eq!(submitted, 5);
        assert_eq!(session.gems, 10);
        return;
    }
    assert_eq!(
        (
            rx, maps, inventory, dialogs, submitted, stores, accepts, redirects
        ),
        (562, 2, 1, 7, 7, 2, 4, 4)
    );
    assert!(delayed_position_seen && delayed_position_applied);
    assert_eq!(session.gems, 25);
    eprintln!(
        "private replay passed: {rx} RX, {maps} maps, {inventory} inventory, {dialogs} dialogs/{submitted} submissions, {stores} stores, {redirects} redirects; matching native cache hash verified; native authentication/media/physics unverified"
    );
}
