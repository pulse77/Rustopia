use super::*;
#[test]
fn avatar_rpc_targeting_corrections_removal_and_delayed_lifecycle() {
    let (world, items, player) = crate::avatar::tests::scene();
    let mut session = Session::new("Probe").unwrap();
    session.state = State::WorldLoaded;
    session.world = Some(world);
    session.items = Some(Arc::new(items));
    session.avatars.local_id = Some(1);
    session.avatars.actors.insert(1, player);
    let mut correction = std::array::from_fn(|_| None);
    correction[0] = Some(Variant::String(b"OnSetPos".to_vec()));
    correction[1] = Some(Variant::Vec2([64., 98.]));
    session.pending.push((Duration::from_millis(50), 1, correction));
    session.tick(Duration::from_millis(49)).unwrap();
    assert_eq!(session.avatars.local().unwrap().position, [32., 98.]);
    session.tick(Duration::from_millis(50)).unwrap();
    assert_eq!(session.avatars.local().unwrap().position, [64., 98.]);
    let mut remove = std::array::from_fn(|_| None);
    remove[0] = Some(Variant::String(b"OnRemove".to_vec()));
    remove[1] = Some(Variant::String(b"netID|1".to_vec()));
    session.callback(remove).unwrap();
    assert!(session.avatars.local().is_none());
    assert!(session.avatars.actors.is_empty());
    session.state = State::AwaitWorldSelect;
    menu(&mut session);
    assert!(session.pending.is_empty());
}
fn menu(s: &mut Session) {
    let mut slots = std::array::from_fn(|_| None);
    slots[0] = Some(Variant::String(b"OnRequestWorldSelectMenu".to_vec()));
    slots[1] = Some(Variant::String(b"default|TEST\n".to_vec()));
    s.callback(slots).unwrap();
}
#[test]
fn validation_is_text_join_is_independent_and_disconnect_clears_requests() {
    let mut s = Session::new("Probe").unwrap();
    assert!(!s.validate_world("TEST").unwrap());
    assert!(s.join_world("TEST").is_err());
    s.state = State::AwaitWorldSelect;
    menu(&mut s);
    assert!(s.validate_world(" TESTs ").unwrap());
    assert_eq!(s.take_outgoing().unwrap(), wire::text_packet(3, "action|validate_world\nname|TESTs\n"));
    assert!(!s.validate_world("NEW").unwrap());
    s.receive(&wire::text_packet(3, "action|world_validated\navailable|1\nworld_name|TESTs\n"), Duration::ZERO)
        .unwrap();
    assert_eq!(s.validation, Some(("TESTs".into(), 1)));
    assert!(s.validate_world("NEW").unwrap());
    s.take_outgoing();
    s.join_world("NEW").unwrap();
    assert_eq!(s.take_outgoing().unwrap(), wire::text_packet(3, "action|join_request\nname|NEW\n"));
    assert!(s.join_world("NEW").is_err());
    let mut failed = std::array::from_fn(|_| None);
    failed[0] = Some(Variant::String(b"OnFailedToEnterWorld".to_vec()));
    s.callback(failed).unwrap();
    assert_eq!(s.state, State::WorldSelectReady);
    assert!(s.take_outgoing().is_none());
    s.world_button("MENU_TOP").unwrap();
    assert_eq!(s.take_outgoing().unwrap(), wire::text_packet(3, "action|world_button\nname|MENU_TOP\n"));
    assert_eq!(world_name("BUYBLUE|LOL"), Ok("BUYBLUE|LOL"));
    assert!(world_name("X\nname|OTHER").is_err());
    assert!(world_name(&"X".repeat(33)).is_err());
    s.disconnected();
    assert!(s.take_outgoing().is_none());
}
#[test]
fn world_commit_requires_join_and_failed_parse_preserves_no_partial_map() {
    let mut s = Session::new("Probe").unwrap();
    s.items = Some(Arc::new(ItemDatabase::parse_network(&fixture()).unwrap()));
    s.state = State::AwaitWorldSelect;
    menu(&mut s);
    let mut extension = 1u16.to_le_bytes().to_vec();
    extension.extend([0; 4]);
    extension.extend(4u16.to_le_bytes());
    extension.extend(b"TEST");
    for _ in 0..3 {
        extension.extend(1u32.to_le_bytes());
    }
    extension.extend([0; 16]);
    let mut packet = vec![0; 60];
    packet[0] = 4;
    packet[4] = 4;
    packet[16] = 8;
    packet[56..60].copy_from_slice(&(extension.len() as u32).to_le_bytes());
    packet.extend(&extension);
    assert!(s.receive(&packet, Duration::ZERO).is_err());
    s.join_world("TEST").unwrap();
    s.take_outgoing();
    let mut bad = packet.clone();
    bad[60] = 255;
    assert!(s.receive(&bad, Duration::ZERO).is_err());
    assert!(s.world.is_none());
    s.receive(&packet, Duration::ZERO).unwrap();
    assert_eq!(s.state, State::WorldLoaded);
    assert_eq!(s.world.as_ref().unwrap().tiles.len(), 1);
    assert!(s.take_outgoing().is_none()); // No unconditional map acknowledgment.
    s.leave_world().unwrap();
    assert_eq!(s.take_outgoing().unwrap(), wire::text_packet(3, "action|quit_to_exit\n"));
    menu(&mut s);
    assert_eq!(s.state, State::WorldSelectReady);
    assert!(s.world.is_none());
}
pub fn acceptance(delay: i32) -> Vec<u8> {
    let mut extension = vec![2, 0, 2];
    extension.extend((ACCEPT.len() as u32).to_le_bytes());
    extension.extend(ACCEPT);
    extension.extend([1, 5]);
    extension.extend(123u32.to_le_bytes());
    let mut packet = vec![0; 60];
    packet[0] = 4;
    packet[4] = 1;
    packet[8..12].copy_from_slice(&(-1i32).to_le_bytes());
    packet[16] = 8;
    packet[24..28].copy_from_slice(&delay.to_le_bytes());
    packet[56..60].copy_from_slice(&(extension.len() as u32).to_le_bytes());
    packet.extend(extension);
    packet
}
#[test]
fn login_is_gated_by_transport_then_application_hello() {
    let mut s = Session::new("Probe").unwrap();
    let now = Duration::ZERO;
    s.receive(&[1, 0, 0, 0], now).unwrap();
    assert!(s.take_outgoing().is_none());
    s.connected(now);
    assert_eq!(s.state, State::AwaitHello);
    s.receive(&[1, 0, 0, 0, 0], now).unwrap();
    let login = s.take_outgoing().unwrap();
    assert_eq!(&login[..4], &[2, 0, 0, 0]);
    assert_eq!(wire::field(&login[4..], b"protocol"), Some(&b"63"[..]));
    s.receive(&[1, 0, 0, 0], now).unwrap();
    assert!(s.take_outgoing().is_none());
    s.receive(&acceptance(-1), now).unwrap();
    assert_eq!(s.state, State::AwaitItems { hash: 123 });
    assert_eq!(s.take_outgoing().unwrap(), wire::text_packet(2, "action|refresh_item_data\n"));
    s.tick(Duration::from_secs(100)).unwrap();
    assert!(matches!(s.state, State::Failed(_)));
}
#[test]
fn loopback_enet_connect_without_hello() {
    use crate::network::Connection;
    use rusty_enet::{Host, HostSettings, RangeCoder};
    let socket = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let endpoint = socket.local_addr().unwrap();
    let mut server = Host::new(
        socket,
        HostSettings {
            checksum: Some(Box::new(rusty_enet::crc32)),
            compressor: Some(Box::new(RangeCoder::new())),
            ..Default::default()
        },
    )
    .unwrap();
    let mut client = Connection::connect(endpoint, "Probe", None, None).unwrap();
    let start = std::time::Instant::now();
    while client.session.state == State::Connecting && start.elapsed() < Duration::from_secs(3) {
        server.service().unwrap();
        client.poll();
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(client.session.state, State::AwaitHello);
    client.session.tick(Duration::from_secs(15)).unwrap();
    assert!(matches!(client.session.state, State::Failed(ref e) if e.contains("server hello")));
}

#[test]
fn modern_loopback_hello_reaches_login() {
    use crate::network::{Connection, ConnectionOptions};
    use rusty_enet::{Event, Host, HostSettings, Packet, RangeCoder};
    let socket = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let endpoint = socket.local_addr().unwrap();
    let mut server = Host::new(
        socket,
        HostSettings {
            checksum: Some(Box::new(rusty_enet::crc32)),
            compressor: Some(Box::new(RangeCoder::new())),
            ..Default::default()
        },
    )
    .unwrap();
    let options = ConnectionOptions { profile: crate::protocol::ProtocolVersion::Modern562, ..Default::default() };
    let mut client = Connection::connect_with_options(endpoint, "Probe", None, None, options).unwrap();
    let start = std::time::Instant::now();
    let mut sent = false;
    while start.elapsed() < Duration::from_secs(3) {
        match server.service().unwrap() {
            Some(Event::Connect { peer, .. }) => {
                peer.send(0, &Packet::reliable(vec![1, 0, 0, 0])).unwrap();
                sent = true;
            }
            Some(Event::Receive { packet, .. }) => {
                assert!(sent);
                assert!(packet.data().starts_with(&[2, 0, 0, 0]));
                assert_eq!(client.session.state, State::AwaitAcceptance);
                return;
            }
            _ => {}
        }
        client.poll();
        std::thread::sleep(Duration::from_millis(1));
    }
    panic!("local hello sent={sent}, client state={:?}", client.session.state);
}

#[test]
fn delayed_acceptance_disconnect_rejection_and_timeouts() {
    let mut s = Session::new("Probe").unwrap();
    s.connected(Duration::ZERO);
    s.receive(&[1, 0, 0, 0], Duration::ZERO).unwrap();
    s.receive(&acceptance(500), Duration::ZERO).unwrap();
    s.tick(Duration::from_millis(499)).unwrap();
    assert_eq!(s.state, State::AwaitAcceptance);
    s.tick(Duration::from_millis(500)).unwrap();
    assert_eq!(s.state, State::AwaitItems { hash: 123 });
    s.disconnected();
    assert_eq!(s.state, State::Disconnected);
    let mut s = Session::new("Probe").unwrap();
    s.tick(Duration::from_secs(10)).unwrap();
    assert!(matches!(s.state, State::Failed(ref e) if e.contains("ENet connection")));
    let mut s = Session::new("Probe").unwrap();
    s.receive(&wire::text_packet(3, "action|logon_fail\n"), Duration::ZERO).unwrap();
    assert!(matches!(s.state, State::Failed(_)));
    assert!(Session::new("bad\nprotocol|99").is_err());
}
fn fixture() -> Vec<u8> {
    let mut bytes = vec![3, 0, 1, 0, 0, 0];
    bytes.extend([0; 65]); // One minimal v3 network record, id zero, empty strings.
    bytes
}
fn login(cache: Option<Vec<u8>>, expected: u32) -> Session {
    let mut s = Session::with_cache("Probe", cache).unwrap();
    s.connected(Duration::ZERO);
    s.receive(&[1, 0, 0, 0], Duration::ZERO).unwrap();
    s.take_outgoing().unwrap();
    let mut accepted = acceptance(-1);
    let end = accepted.len();
    accepted[end - 4..].copy_from_slice(&expected.to_le_bytes());
    s.receive(&accepted, Duration::ZERO).unwrap();
    s
}
fn update(bytes: &[u8]) -> Vec<u8> {
    let mut packet = vec![0; 60];
    packet[0] = 4;
    packet[4] = 16;
    packet[16] = 8;
    packet[56..60].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
    packet.extend(bytes);
    packet
}
#[test]
fn matching_cache_validates_without_refresh_or_enter_game() {
    let bytes = fixture();
    let hash = items::hash(&bytes);
    let mut s = login(Some(bytes), hash);
    assert!(matches!(s.state, State::ItemsValidated { count: 1, version: 3, source: ItemSource::Cached, .. }));
    assert_eq!(s.items.as_ref().unwrap().records.len(), 1);
    assert!(s.take_outgoing().is_none());
    s.tick(Duration::from_secs(100)).unwrap();
    assert!(matches!(s.state, State::ItemsValidated { .. }));
}
#[test]
fn stale_cache_refreshes_once_and_download_is_atomic() {
    let bytes = fixture();
    let hash = items::hash(&bytes);
    let mut s = login(Some(vec![99]), hash);
    assert_eq!(s.take_outgoing().unwrap(), wire::text_packet(2, "action|refresh_item_data\n"));
    assert!(s.take_outgoing().is_none());
    let mut corrupt = bytes.clone();
    corrupt[10] ^= 1;
    assert!(s.receive(&update(&corrupt), Duration::ZERO).is_err());
    assert!(s.items.is_none());
    assert!(matches!(s.state, State::AwaitItems { .. }));
    s.receive(&update(&bytes), Duration::ZERO).unwrap();
    assert!(matches!(s.state, State::ItemsValidated { count: 1, version: 3, source: ItemSource::Downloaded, .. }));
    assert!(s.take_outgoing().is_none()); // Media completion is separate.
    assert!(s.receive(&update(&bytes), Duration::ZERO).is_err());
}
#[test]
fn matching_hash_does_not_make_malformed_database_valid() {
    let bytes = vec![3, 0, 1, 0, 0, 0]; // Missing advertised record.
    let mut s = login(None, items::hash(&bytes));
    s.take_outgoing();
    assert!(s.receive(&update(&bytes), Duration::ZERO).is_err());
    assert!(s.items.is_none());
    let mut s = Session::with_cache("Probe", Some(bytes.clone())).unwrap();
    s.state = State::AwaitAcceptance;
    let mut accepted = acceptance(-1);
    let end = accepted.len();
    accepted[end - 4..].copy_from_slice(&items::hash(&bytes).to_le_bytes());
    assert!(s.receive(&accepted, Duration::ZERO).is_err());
    assert!(s.items.is_none());
}
#[test]
fn media_gate_sends_enter_once_then_accepts_world_select_callback() {
    let bytes = fixture();
    let mut s = login(Some(bytes.clone()), items::hash(&bytes));
    assert!(s.media_ready(Duration::ZERO).is_err());
    s.begin_media(Duration::ZERO).unwrap();
    assert!(s.take_outgoing().is_none());
    // Premature server callbacks cannot skip validation.
    let mut slots = std::array::from_fn(|_| None);
    slots[0] = Some(Variant::String(b"OnRequestWorldSelectMenu".to_vec()));
    slots[1] = Some(Variant::String(b"default|TEST\n".to_vec()));
    s.callback(slots.clone()).unwrap();
    assert_eq!(s.state, State::CheckingMedia);
    assert!(s.world_select.is_none());
    s.media_ready(Duration::from_secs(1)).unwrap();
    assert_eq!(s.take_outgoing().unwrap(), wire::text_packet(2, "action|enter_game\n"));
    assert!(s.take_outgoing().is_none());
    assert!(s.media_ready(Duration::from_secs(2)).is_err());
    s.callback(slots).unwrap();
    assert_eq!(s.state, State::WorldSelectReady);
    assert_eq!(s.world_select.as_deref(), Some(&b"default|TEST\n"[..]));
    s.tick(Duration::from_secs(1000)).unwrap();
    assert_eq!(s.state, State::WorldSelectReady);
}
#[test]
fn media_gate_has_a_hard_limit_independent_of_confirmation() {
    let bytes = fixture();
    let mut s = login(Some(bytes.clone()), items::hash(&bytes));
    s.begin_media(Duration::ZERO).unwrap();
    s.tick(Duration::from_secs(121)).unwrap();
    assert_eq!(s.state, State::CheckingMedia);
    s.tick(Duration::from_secs(900)).unwrap();
    assert!(matches!(s.state, State::Failed(_)));
    assert!(s.media_ready(Duration::from_secs(901)).is_err());
}
#[test]
fn cancelled_or_failed_media_never_enters_game() {
    let bytes = fixture();
    for disconnected in [true, false] {
        let mut s = login(Some(bytes.clone()), items::hash(&bytes));
        s.begin_media(Duration::ZERO).unwrap();
        if disconnected {
            s.disconnected();
        } else {
            s.fail("bad media hash");
        }
        assert!(s.media_ready(Duration::ZERO).is_err());
        assert!(s.take_outgoing().is_none());
    }
}
