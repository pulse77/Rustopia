// SPDX-License-Identifier: MIT
use super::*;
use ProtocolVersion::{Legacy2994, Modern562};

#[test]
fn recorded_modern_jump_header_matches_all_sixty_one_bytes() {
    // Sequence116, blob offset88020: sanitized movement-only payload.
    let expected: Vec<u8> = "040000000000000000000000000000008000000000000000000000000020c44400c03f4400007a430000bfc300000000ffffffffffffffff0000000000"
        .as_bytes().chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect();
    let (_, _, mut player) = tests::scene();
    player.position = [1569., 767.];
    player.velocity = [250., -382.];
    player.grounded = false;
    player.pending_flags = 0x80;
    let packet = player
        .packet_for_profile(Duration::ZERO, Modern562)
        .unwrap();
    assert_eq!(packet, expected);
    assert!(!player.last_packet_reliable());
}

/// A jump of a flying route is reported at once, once, and restarts the 200 ms timer.
#[test]
fn a_position_sent_now_is_an_ordinary_packet_and_is_not_sent_twice() {
    let (_, _, mut player) = tests::scene();
    let ms = Duration::from_millis;
    player.packet_for_profile(ms(0), Modern562).unwrap();
    player.correct([70., 33.]).unwrap();
    assert!(player.packet_for_profile(ms(50), Modern562).is_none(), "a change alone waits for the timer");
    player.send_now();
    let packet = player.packet_for_profile(ms(60), Modern562).unwrap();
    assert_eq!(f32::from_le_bytes(packet[28..32].try_into().unwrap()), 70.);
    assert_eq!(packet[16] & 4, 0, "not marked as a position reset");
    assert_eq!(packet[36..44], [0; 8], "no speed");
    for at in [61, 200, 259] {
        assert!(player.packet_for_profile(ms(at), Modern562).is_none(), "sent again after {at} ms");
    }
}

/// Multiple instant-flight hops go out at once with the ASAP flag even inside a movement slot.
#[test]
fn blink_packets_carry_flag_800_at_distinct_positions_without_waiting() {
    let (_, _, mut player) = tests::scene();
    let ms = Duration::from_millis;
    player.packet_for_profile(ms(0), Modern562).unwrap();
    let start = player.position;
    let hops = [[96., 32.], [192., 32.], [288., 32.]];
    let mut packets = Vec::new();
    for hop in hops {
        let packet = player.blink_packet(ms(50), hop, Modern562).unwrap();
        assert_eq!(u32::from_le_bytes(packet[16..20].try_into().unwrap()) & 0x800, 0x800);
        assert_eq!(f32::from_le_bytes(packet[28..32].try_into().unwrap()), hop[0]);
        assert_eq!(f32::from_le_bytes(packet[32..36].try_into().unwrap()), hop[1]);
        assert_eq!(packet[36..44], [0; 8], "a hop keeps no speed");
        assert!(!player.last_packet_reliable());
        assert_eq!(player.position, start, "intermediate hops leave the local avatar in place");
        packets.push(packet);
    }
    assert_ne!(packets[0], packets[1]);
    assert_ne!(packets[1], packets[2]);
    assert_eq!(player.server_position(), Some([288., 32.]));
    assert!(player.packet_for_profile(ms(50), Modern562).is_none(), "the hops do not schedule another state");
    player.correct([288., 32.]).unwrap();
    assert_eq!(player.position, [288., 32.]);
}

#[test]
fn modern_idle_pair_resends_and_reliability_preserve_recorded_shape() {
    // 5.63 AvatarPacketSender::OnUpdate 0x1404f2600 and the idle check at 0x14051c3e0.
    let (mut world, items, mut player) = tests::scene();
    let first = player
        .packet_for_profile(Duration::ZERO, Modern562)
        .unwrap();
    assert_eq!(first.len(), 61);
    assert_eq!(&first[8..16], &[0; 8]);
    assert!(!player.last_packet_reliable());
    assert!(
        player
            .packet_for_profile(Duration::from_millis(199), Modern562)
            .is_none()
    );
    // One reliable duplicate, then silence.
    assert_eq!(
        player
            .packet_for_profile(Duration::from_millis(200), Modern562)
            .unwrap(),
        first
    );
    assert!(player.last_packet_reliable());
    assert!(
        player
            .packet_for_profile(Duration::from_millis(400), Modern562)
            .is_none()
    );
    // Standing on a solid block: no forced resend.
    player.idle_resend_check(&world, &items, Duration::from_millis(2001));
    assert!(
        player
            .packet_for_profile(Duration::from_millis(2001), Modern562)
            .is_none()
    );
    // Over a non-solid tile, the state is forced out after 2000 ms, then duplicated.
    let center = [
        ((player.position[0] + player.size[0] * 0.5) / 32.) as usize,
        ((player.position[1] + player.size[1] * 0.5) / 32.) as usize,
    ];
    world.tiles[(center[1] + 1) * world.width as usize + center[0]].foreground = 0;
    player.idle_resend_check(&world, &items, Duration::from_millis(2000));
    assert!(
        player
            .packet_for_profile(Duration::from_millis(2000), Modern562)
            .is_none()
    );
    player.idle_resend_check(&world, &items, Duration::from_millis(2001));
    assert_eq!(
        player
            .packet_for_profile(Duration::from_millis(2001), Modern562)
            .unwrap(),
        first
    );
    assert!(!player.last_packet_reliable());
    assert_eq!(
        player
            .packet_for_profile(Duration::from_millis(2201), Modern562)
            .unwrap(),
        first
    );
    assert!(player.last_packet_reliable());
    // A changed state is sent at the next movement interval.
    player.position[0] += 10.;
    player.velocity[0] = 250.;
    player
        .packet_for_profile(Duration::from_millis(2401), Modern562)
        .unwrap();
    assert!(!player.last_packet_reliable());
}

#[test]
fn modern_unchanged_moving_state_is_duplicated_once() {
    // 5.63 compares the whole state; velocity does not exempt it.
    let (_, _, mut player) = tests::scene();
    player.velocity = [250., 0.];
    player.packet_for_profile(Duration::ZERO, Modern562).unwrap();
    player.packet_for_profile(Duration::from_millis(200), Modern562).unwrap();
    assert!(player.last_packet_reliable());
    assert!(player.packet_for_profile(Duration::from_millis(400), Modern562).is_none());
    // Hurt flags wait for the slot; punch flags (0x800) go at once.
    player.pending_flags |= 0x10000;
    assert!(player.packet_for_profile(Duration::from_millis(450), Modern562).is_none());
    assert!(player.packet_for_profile(Duration::from_millis(600), Modern562).is_some());
    player.pending_flags |= 0xa00;
    assert!(player.packet_for_profile(Duration::from_millis(610), Modern562).is_some());
}

#[test]
fn modern_jump_pulse_waits_for_snapshot_and_does_not_become_airborne_boolean() {
    let (world, items, mut player) = tests::scene();
    player
        .packet_for_profile(Duration::ZERO, Modern562)
        .unwrap();
    player
        .step(
            Input {
                jump: true,
                jump_pressed: true,
                ..Default::default()
            },
            &world,
            &items,
            1. / 60.,
            Duration::from_millis(10),
        )
        .unwrap();
    assert!(
        player
            .packet_for_profile(Duration::from_millis(10), Modern562)
            .is_none()
    );
    let jump = player
        .packet_for_profile(Duration::from_millis(200), Modern562)
        .unwrap();
    assert_ne!(Movement::read(&jump[4..]).unwrap().flags & 0x80, 0);
    assert_eq!(Movement::read(&jump[4..]).unwrap().flags & 0x20, 0);
    assert!(!player.last_packet_reliable());
    player.grounded = false;
    player.position[1] -= 10.;
    let airborne = player
        .packet_for_profile(Duration::from_millis(400), Modern562)
        .unwrap();
    assert_eq!(Movement::read(&airborne[4..]).unwrap().flags & 0x80, 0);
    assert_eq!(&airborne[48..56], &[255; 8]);
}

#[test]
fn legacy_spawn_settle_and_immediate_jump_follow_capture_reliability() {
    let (world, items, mut player) = tests::scene();
    player.grounded = false;
    player.velocity = [0., 17.];
    let first = player.packet(Duration::ZERO).unwrap();
    assert_eq!(&first[16..20], &4u32.to_le_bytes());
    assert!(player.last_packet_reliable());
    player.grounded = true;
    player.velocity = [0., 0.];
    let landed = player.packet(Duration::from_millis(200)).unwrap();
    assert_eq!(&landed[16..20], &0x20u32.to_le_bytes());
    assert!(!player.last_packet_reliable());
    assert_eq!(player.packet(Duration::from_millis(400)).unwrap(), landed);
    assert!(player.last_packet_reliable());
    assert!(player.packet(Duration::from_millis(600)).is_none());
    player
        .step(
            Input {
                jump: true,
                jump_pressed: true,
                ..Default::default()
            },
            &world,
            &items,
            1. / 60.,
            Duration::from_millis(610),
        )
        .unwrap();
    assert!(player.packet(Duration::from_millis(610)).is_some());
    assert!(!player.last_packet_reliable());
}

#[test]
fn modern_position_reset_marker_and_death_are_reliable() {
    let (_, _, mut player) = tests::scene();
    player
        .correct_for_profile([1440., 736.], Modern562)
        .unwrap();
    let bytes = player
        .packet_for_profile(Duration::ZERO, Modern562)
        .unwrap();
    let state = Movement::read(&bytes[4..]).unwrap();
    assert_eq!(state.position, [1440., 736.]);
    assert_ne!(state.flags & 4, 0);
    assert!(player.last_packet_reliable());
    player.killed();
    let death = player
        .packet_for_profile(Duration::from_millis(10), Modern562)
        .unwrap();
    assert_eq!(Movement::read(&death[4..]).unwrap().flags & 0x904, 0x904);
    assert!(player.last_packet_reliable());
}

/// Recorded on 5.63 with door and OnSetPos: the state after a reset keeps the 200 ms rhythm.
#[test]
fn a_position_reset_waits_for_the_next_movement_slot() {
    let (_, _, mut player) = tests::scene();
    let at = |ms| Duration::from_millis(ms);
    player.packet_for_profile(at(0), Modern562).unwrap();
    player.correct_for_profile([1440., 736.], Modern562).unwrap();
    assert!(player.packet_for_profile(at(20), Modern562).is_none());
    assert!(player.packet_for_profile(at(199), Modern562).is_none());
    let state = Movement::read(&player.packet_for_profile(at(200), Modern562).unwrap()[4..]).unwrap();
    assert_eq!(state.position, [1440., 736.]);
    assert_ne!(state.flags & 4, 0);
    assert!(player.last_packet_reliable());
}

/// The server's own idea of our position follows our packets and its corrections, not local moves.
#[test]
fn the_server_position_follows_packets_and_corrections() {
    let (_, _, mut player) = tests::scene();
    assert_eq!(player.server_position(), None);
    player.correct([70.5, 33.]).unwrap();
    assert_eq!((player.server_position(), player.placements()), (None, 0), "a local move is not reported yet");
    player.packet_for_profile(Duration::ZERO, Modern562).unwrap();
    assert_eq!(player.server_position(), Some([71., 33.]));
    player.correct_for_profile([10., 20.], Modern562).unwrap();
    assert_eq!((player.server_position(), player.placements()), (Some([10., 20.]), 1));
}
