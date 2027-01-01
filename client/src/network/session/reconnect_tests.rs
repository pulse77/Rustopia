//! 5.63 networking rules from docs/research/5.43-audit/5.63-check-networking.md:
//! reconnect scheduling, bad-packet tolerance, logon_fail/logoff, packet 24 and
//! the login/enter_game values. No server or socket is used.
use super::*;
use crate::network::auth::{AccountInfo, AuthSession, SessionToken};

/// Live acceptance slot 4 of the 5.59 capture 20261014T225447848Z-pid24316, as
/// listed in docs/evidence/5.43-audit-5.63-check/networking/app-check-packet24-capture-check.txt.
const SLOT4: [(&str, u32); 23] = [
    ("cc.cz.madkite.freedom", 3510452716),
    ("org.aqua.gg", 3589707898),
    ("idv.aqua.bulldog", 3634583572),
    ("com.cih.gamecih2", 2299325557),
    ("com.cih.gamecih", 474507106),
    ("com.cih.game_cih", 2299188427),
    ("cn.maocai.gamekiller", 4120017832),
    ("com.gmd.speedtime", 1671636716),
    ("org.dax.attack", 4078291921),
    ("com.x0.strai.frep", 1491921671),
    ("com.x0.strai.free", 1491921660),
    ("org.cheatengine.cegui", 1668973425),
    ("org.sbtools.gamehack", 4096469273),
    ("com.skgames.traffikrider", 3405322998),
    ("org.sbtoods.gamehaca", 4094372111),
    ("com.skype.ralder", 3671833144),
    ("org.cheatengine.cegui.xx.multi1458919170111", 928595800),
    ("com.prohiro.macro", 148686249),
    ("me.autotouch.autotouch", 1359827249),
    ("com.cygery.repetitouch.free", 1867372246),
    ("com.cygery.repetitouch.pro", 2340067005),
    ("com.proziro.zacro", 162465193),
    ("com.slash.gamebuster", 259500774),
];
const HASH: u32 = 966734738;

fn slot4() -> Vec<u8> {
    SLOT4.iter().map(|(name, _)| *name).collect::<Vec<_>>().join(" ").into_bytes()
}

fn session(auth: bool) -> Session {
    let (_, db, _) = crate::avatar::tests::scene();
    let mut s = Session::with_options(
        "Probe",
        None,
        ConnectionOptions {
            profile: ProtocolVersion::Modern562,
            auth_session: auth.then(|| AuthSession {
                token: SessionToken::new("fixture-token"),
                account: AccountInfo::new("TestOne", "growtopia", 2),
                expires_in: Duration::from_secs(3600),
            }),
            ..Default::default()
        },
    )
    .unwrap();
    s.items = Some(Arc::new(db));
    s.state = State::AwaitAcceptance;
    s
}

fn callback(name: &[u8]) -> [Option<Variant>; 7] {
    let mut slots: [Option<Variant>; 7] = std::array::from_fn(|_| None);
    slots[0] = Some(Variant::String(name.to_vec()));
    slots
}

fn accept(s: &mut Session, list: Option<Vec<u8>>) {
    let mut slots = callback(ACCEPT);
    slots[1] = Some(Variant::UInt(HASH));
    slots[4] = list.map(Variant::String);
    s.callback_for(-1, slots).unwrap();
}

/// OnSendToServer with the given lmode, then the new connection awaiting acceptance.
fn transfer(s: &mut Session, user: i32, token: i32, route: &str, lmode: i32) {
    let mut cb = callback(b"OnSendToServer");
    cb[1] = Some(Variant::Int(17042));
    cb[2] = Some(Variant::Int(token));
    cb[3] = Some(Variant::Int(user));
    cb[4] = Some(Variant::String(route.as_bytes().to_vec()));
    cb[5] = Some(Variant::Int(lmode));
    s.callback_for(-1, cb).unwrap();
    s.take_redirect().unwrap();
    s.outgoing.clear();
    s.connected(Duration::ZERO);
    s.state = State::AwaitAcceptance;
}

fn drain(s: &mut Session) -> Vec<Vec<u8>> {
    std::iter::from_fn(|| s.take_outgoing()).collect()
}

fn is_app_check(packet: &[u8]) -> bool {
    packet.len() == 61 && packet[0] == 4 && packet[4] == 24
}

#[test]
fn packet24_sums_slot4_names_without_hashing_the_nul() {
    let mut sum = 0u32;
    let mut with_nul = 0u32;
    for (name, expected) in SLOT4 {
        assert_eq!(crate::network::official_login::hash_bytes(name.as_bytes()), expected, "{name}");
        sum = sum.wrapping_add(expected);
        with_nul = with_nul.wrapping_add(crate::network::official_login::hash_string(name) as u32);
    }
    assert_eq!(sum, 1125432991);
    assert_eq!(modern::app_check_sum(&slot4()), 1125432991);
    // The NUL-hashing variant is the wrong one (the report's control value).
    assert_eq!(with_nul, 1654117727);
    // An empty token ends the list, as in the native split loop.
    assert_eq!(modern::app_check_sum(b"org.aqua.gg  com.cih.gamecih"), 3589707898);
    assert_eq!(modern::app_check_sum(b""), 0);
    let packet = modern::app_check_packet(&slot4());
    assert!(is_app_check(&packet));
    assert_eq!(i32::from_le_bytes(packet[8..12].try_into().unwrap()), -1);
    assert_eq!(u32::from_le_bytes(packet[24..28].try_into().unwrap()), 1125432991);
    assert!(packet[12..24].iter().chain(&packet[28..]).all(|&b| b == 0));
}

#[test]
fn packet24_is_sent_on_every_accept_only_when_slot4_is_a_string() {
    // logonMode 0: packet 24 first, then the item check (refresh_item_data).
    let mut s = session(false);
    accept(&mut s, Some(slot4()));
    let sent = drain(&mut s);
    assert!(is_app_check(&sent[0]));
    assert_eq!(sent[1], wire::text_packet(2, "action|refresh_item_data\n"));
    assert_eq!(sent.len(), 2);
    // No string in slot 4: nothing is sent.
    let mut s = session(false);
    accept(&mut s, None);
    assert!(drain(&mut s).iter().all(|p| !is_app_check(p)));
    let mut s = session(false);
    let mut slots = callback(ACCEPT);
    slots[1] = Some(Variant::UInt(HASH));
    slots[4] = Some(Variant::Int(5));
    s.callback_for(-1, slots).unwrap();
    assert!(drain(&mut s).iter().all(|p| !is_app_check(p)));
    // Every accept on every connection sends it again.
    let mut s = session(false);
    for lmode in [1, 2, 3] {
        transfer(&mut s, 5, 7, "127.0.0.1|door|uuid", lmode);
        accept(&mut s, Some(slot4()));
        assert_eq!(drain(&mut s).iter().filter(|p| is_app_check(p)).count(), 1, "lmode {lmode}");
    }
}

#[test]
fn enter_game_form_follows_logon_mode_not_the_redirect_count() {
    // lmode 1 with matching items and media: 24, then the short form (capture seq 16/17).
    let mut s = session(false);
    s.modern_item_hash = HASH;
    s.modern_media_hash = Some(HASH);
    transfer(&mut s, 5, 7, "127.0.0.1|door|uuid", 1);
    accept(&mut s, Some(slot4()));
    let sent = drain(&mut s);
    assert!(is_app_check(&sent[0]));
    assert_eq!(sent[1], wire::text_packet(2, "action|enter_game\n"));
    assert_eq!(s.state, State::AwaitWorldSelect);

    // lmode 2 on the very first redirect: no item/media check, long enter_game at
    // once, then 24 (capture seq 58/59).
    let mut s = session(false);
    transfer(&mut s, 5, 7, "127.0.0.1|door|uuid", 2);
    assert_eq!(s.redirect_count, 1);
    accept(&mut s, Some(slot4()));
    let sent = drain(&mut s);
    assert_eq!(sent[0], wire::text_packet(2, "action|enter_game\ninvitedWorld|\ncrossplaySetting|0\n"));
    assert!(is_app_check(&sent[1]));
    assert_eq!(sent.len(), 2);
    assert_eq!(s.state, State::AwaitWorldSelect);

    // lmode 1 on a later redirect still takes the item check and the short form.
    let mut s = session(false);
    for _ in 0..3 {
        transfer(&mut s, 5, 7, "127.0.0.1|door|uuid", 1);
    }
    assert_eq!(s.redirect_count, 3);
    accept(&mut s, None);
    assert!(matches!(s.state, State::AwaitItems { .. }));
    s.state = State::CheckingMedia;
    s.outgoing.clear();
    s.media_ready(Duration::ZERO).unwrap();
    assert_eq!(drain(&mut s), [wire::text_packet(2, "action|enter_game\n")]);
}

fn tank(subtype: u8, extension: &[u8]) -> Vec<u8> {
    let mut packet = vec![0; 60];
    packet[0] = 4;
    packet[4] = subtype;
    packet[16] = 8;
    packet[56..60].copy_from_slice(&(extension.len() as u32).to_le_bytes());
    packet.extend(extension);
    packet
}

#[test]
fn bad_packets_are_logged_and_ignored() {
    let mut s = session(false);
    accept(&mut s, None);
    let state = s.state.clone();
    let mut short_tank = tank(1, &[]);
    short_tank.truncate(30);
    let mut truncated_extension = tank(1, &[1, 0, 2]);
    truncated_extension[56..60].copy_from_slice(&100u32.to_le_bytes());
    for packet in [
        vec![],
        vec![3, 0, 0],
        vec![99, 0, 0, 0, 1, 2],
        vec![0, 0, 0, 0],
        short_tank,
        truncated_extension,
        // Unreadable variant lists: bad count, unknown type, truncated string.
        tank(1, &[9]),
        tank(1, &[1, 0, 77]),
        tank(1, &[1, 0, 2, 255, 0, 0, 0]),
    ] {
        assert_eq!(s.receive(&packet, Duration::ZERO), Ok(()), "{packet:?}");
        assert_eq!(s.state, state);
    }
    // The session is still usable afterwards.
    s.receive(&wire::text_packet(3, "action|log\nmsg|still here\n"), Duration::ZERO).unwrap();
    assert!(s.console.iter().any(|line| line == "still here"));
    // The legacy 2.994 profile is not covered by the 5.63 check and stays strict.
    let mut legacy = Session::new("Probe").unwrap();
    legacy.state = State::AwaitAcceptance;
    assert!(legacy.receive(&[1, 0], Duration::ZERO).is_err());
}

#[test]
fn logon_fail_quits_on_first_connection_and_reconnects_after_a_transfer() {
    // logonMode 0: Kill sends action|quit and the session ends for good.
    let mut s = session(false);
    s.receive(&wire::text_packet(3, "action|logon_fail\n"), Duration::ZERO).unwrap();
    assert!(matches!(s.state, State::Failed(_)));
    assert!(s.logon_rejected);
    assert_eq!(drain(&mut s), [wire::text_packet(3, "action|quit")]);
    assert_eq!(s.reconnect_delay(), None);
    s.disconnected();
    assert_eq!(s.reconnect_delay(), None);

    // logonMode > 0: Disconnect(false) -> reconnect after 2000 ms, no quit.
    let mut s = session(false);
    transfer(&mut s, 5, 7, "127.0.0.1|door|uuid", 1);
    s.receive(&wire::text_packet(3, "action|logon_fail\n"), Duration::ZERO).unwrap();
    assert_eq!(s.state, State::Disconnected);
    assert!(!s.logon_rejected);
    assert!(s.disconnect_requested);
    assert!(drain(&mut s).is_empty());
    assert_eq!(s.reconnect_delay(), Some(Duration::from_millis(2000)));
}

#[test]
fn logoff_only_disconnects_the_peer_and_the_disconnect_event_decides() {
    // Logged on: the peer is disconnected; the DISCONNECT event then reconnects.
    let mut s = session(false);
    accept(&mut s, None);
    let state = s.state.clone();
    s.receive(&wire::text_packet(3, "action|logoff\n"), Duration::ZERO).unwrap();
    assert!(s.disconnect_requested);
    assert_eq!(s.state, state);
    assert!(!s.logon_rejected);
    assert_eq!(s.reconnect_delay(), None);
    s.disconnected();
    assert_eq!(s.reconnect_delay(), Some(connection::RECONNECT_DELAY));

    // Not logged on: the disconnect is final.
    let mut s = session(false);
    s.receive(&wire::text_packet(3, "action|logoff\n"), Duration::ZERO).unwrap();
    assert!(s.disconnect_requested);
    assert!(s.logon_rejected);
    s.disconnected();
    assert_eq!(s.state, State::Disconnected);
    assert!(s.logon_rejected);
    assert_eq!(s.reconnect_delay(), None);
}

#[test]
fn reconnect_is_scheduled_only_after_logon_and_never_after_a_quit() {
    // Drop after acceptance: 2000 ms.
    let mut s = session(false);
    accept(&mut s, None);
    assert_eq!(s.reconnect_delay(), None);
    s.disconnected();
    assert_eq!(s.state, State::Disconnected);
    assert_eq!(s.reconnect_delay(), Some(Duration::from_millis(2000)));

    // With the store open: 15000 ms.
    let mut s = session(false);
    accept(&mut s, None);
    let mut call: [Option<Variant>; 7] = std::array::from_fn(|_| None);
    call[0] = Some(Variant::String(b"OnStoreRequest".to_vec()));
    call[1] = Some(Variant::String(b"set_description_text|Locks\nenable_tabs|1\nadd_tab_button|locks_menu|Locks|interface/large/btn_shop2.rttex||1|1|0|0||||-1|-1|||0|0|CustomParams:|\n".to_vec()));
    s.callback_for(-1, call).unwrap();
    assert!(s.dialog.as_ref().unwrap().store);
    s.disconnected();
    assert_eq!(s.reconnect_delay(), Some(Duration::from_millis(15000)));

    // Drop before acceptance stays final.
    let mut s = session(false);
    s.disconnected();
    assert_eq!(s.reconnect_delay(), None);

    // A transfer clears the logged-on flag until the new server accepts.
    let mut s = session(false);
    accept(&mut s, None);
    transfer(&mut s, 5, 7, "127.0.0.1|door|uuid", 2);
    s.disconnected();
    assert_eq!(s.reconnect_delay(), None);

    // A user quit suppresses the reconnect.
    let mut s = session(false);
    accept(&mut s, None);
    s.quit();
    assert_eq!(drain(&mut s).last().unwrap(), &wire::text_packet(3, "action|quit"));
    s.disconnected();
    assert_eq!(s.reconnect_delay(), None);

    // 10 s connect deadline without the ENet CONNECT event: retry after 30 s.
    let mut s = session(false);
    s.state = State::Connecting;
    s.deadline = Some(Duration::from_secs(10));
    s.tick(Duration::from_millis(9999)).unwrap();
    assert_eq!(s.reconnect_delay(), None);
    s.tick(Duration::from_secs(10)).unwrap();
    assert!(matches!(s.state, State::Failed(ref e) if e.contains("ENet connection")));
    assert_eq!(s.reconnect_delay(), Some(Duration::from_millis(30000)));

    // The later deadlines are rewrite policy and do not reconnect.
    let mut s = session(false);
    s.connected(Duration::ZERO);
    s.state = State::AwaitHello;
    s.tick(Duration::from_secs(11)).unwrap();
    assert!(matches!(s.state, State::Failed(_)));
    assert_eq!(s.reconnect_delay(), None);

    // The unverified 2.994 profile keeps its final disconnect.
    let mut legacy = Session::new("Probe").unwrap();
    legacy.tick(Duration::from_secs(10)).unwrap();
    assert_eq!(legacy.reconnect_delay(), None);
}

#[test]
fn transfer_login_omits_empty_ids_and_token_login_sends_full_platform_id() {
    let mut s = session(true);
    s.state = State::AwaitHello;
    let token = s.login_text().unwrap();
    assert!(token.contains("platformID|0,1,1\n"));
    // user 0, token -1 with no earlier token, UUID -1 and no door: all omitted.
    transfer(&mut s, 0, -1, "127.0.0.1||-1", 3);
    let text = s.login_text().unwrap();
    for key in ["user|", "token|", "UUIDToken|", "doorID|"] {
        assert!(!text.lines().any(|line| line.starts_with(key)), "{key} in {text}");
    }
    assert!(text.contains("lmode|3\naat|2\n"));
    assert!(text.contains("platformID|0,1,1\n"));
    // A zero token is omitted too; nonzero values are written.
    let mut s = session(true);
    transfer(&mut s, 42, 0, "127.0.0.1|door-1|uuid-1", 1);
    let text = s.login_text().unwrap();
    assert!(text.contains("lmode|1\nuser|42\nUUIDToken|uuid-1\ndoorID|door-1\naat|2\n"));
    assert!(!text.contains("token|0"));
    // Guest transfer text: no user line for user 0.
    let mut s = session(false);
    transfer(&mut s, 0, 9, "127.0.0.1", 1);
    let text = s.login_text().unwrap();
    assert!(!text.lines().any(|line| line.starts_with("user|")));
    assert!(text.contains("token|9\n"));
}
