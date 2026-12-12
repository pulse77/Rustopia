// SPDX-License-Identifier: MIT
use super::*;
use ProtocolVersion::{Legacy2994, Modern559};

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
        .packet_for_profile(Duration::ZERO, Modern559)
        .unwrap();
    assert_eq!(packet, expected);
    assert!(!player.last_packet_reliable());
}

#[test]
fn modern_idle_pair_resends_and_reliability_preserve_recorded_shape() {
    let (_, _, mut player) = tests::scene();
    let first = player
        .packet_for_profile(Duration::ZERO, Modern559)
        .unwrap();
    assert_eq!(first.len(), 61);
    assert_eq!(&first[8..16], &[0; 8]);
    assert!(!player.last_packet_reliable());
    assert!(
        player
            .packet_for_profile(Duration::from_millis(199), Modern559)
            .is_none()
    );
    assert_eq!(
        player
            .packet_for_profile(Duration::from_millis(200), Modern559)
            .unwrap(),
        first
    );
    assert!(player.last_packet_reliable());
    assert!(
        player
            .packet_for_profile(Duration::from_millis(400), Modern559)
            .is_none()
    );
    assert!(
        player
            .packet_for_profile(Duration::from_millis(1999), Modern559)
            .is_none()
    );
    assert_eq!(
        player
            .packet_for_profile(Duration::from_millis(2000), Modern559)
            .unwrap(),
        first
    );
    assert!(!player.last_packet_reliable());
    assert_eq!(
        player
            .packet_for_profile(Duration::from_millis(2200), Modern559)
            .unwrap(),
        first
    );
    assert!(player.last_packet_reliable());
    // A changed state bypasses idle suppression at the next movement interval.
    player.position[0] += 10.;
    player.velocity[0] = 250.;
    player
        .packet_for_profile(Duration::from_millis(2400), Modern559)
        .unwrap();
    assert!(!player.last_packet_reliable());
}

#[test]
fn modern_jump_pulse_waits_for_snapshot_and_does_not_become_airborne_boolean() {
    let (world, items, mut player) = tests::scene();
    player
        .packet_for_profile(Duration::ZERO, Modern559)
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
            .packet_for_profile(Duration::from_millis(10), Modern559)
            .is_none()
    );
    let jump = player
        .packet_for_profile(Duration::from_millis(200), Modern559)
        .unwrap();
    assert_ne!(Movement::read(&jump[4..]).unwrap().flags & 0x80, 0);
    assert_eq!(Movement::read(&jump[4..]).unwrap().flags & 0x20, 0);
    assert!(!player.last_packet_reliable());
    player.grounded = false;
    player.position[1] -= 10.;
    let airborne = player
        .packet_for_profile(Duration::from_millis(400), Modern559)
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
        .correct_for_profile([1440., 736.], Modern559)
        .unwrap();
    let bytes = player
        .packet_for_profile(Duration::ZERO, Modern559)
        .unwrap();
    let state = Movement::read(&bytes[4..]).unwrap();
    assert_eq!(state.position, [1440., 736.]);
    assert_ne!(state.flags & 4, 0);
    assert!(player.last_packet_reliable());
    player.killed();
    let death = player
        .packet_for_profile(Duration::from_millis(10), Modern559)
        .unwrap();
    assert_eq!(Movement::read(&death[4..]).unwrap().flags & 0x904, 0x904);
    assert!(player.last_packet_reliable());
}
