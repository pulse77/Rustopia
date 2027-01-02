// SPDX-License-Identifier: MIT
use super::*;

const TARGET: [f32; 2] = [1070., 480.];

/// A player with its feet at (1000, 500) whose punch of this type has just begun.
fn punching(slot: usize, item: u16, kind: u8) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    (p.size, p.position, p.facing_left) = ([20., 30.], [990., 470.], false);
    p.clothing = [0; 9];
    p.clothing[slot] = item;
    p.pose.angles = [0.; 2];
    strike(&mut p, kind);
    p
}
fn strike(p: &mut Player, kind: u8) {
    p.pose.interact(TARGET, false);
    let action = p.pose.interaction.as_mut().unwrap();
    action.begun = true;
    action.weapon.kind = kind;
}
/// One frame: what was sent out once, and what is held.
fn frame(p: &mut Player) -> (Vec<Emit>, Vec<Emit>) {
    update(p);
    if let Some(action) = &mut p.pose.interaction {
        action.elapsed += 0.02;
    }
    let held = std::mem::take(&mut p.v2.held).into_iter().map(|(_, emit)| emit).collect();
    (std::mem::take(&mut p.v2.once), held)
}
fn kinds(emits: &[Emit]) -> Vec<u32> {
    emits.iter().map(|e| e.kind).collect()
}

#[test]
fn a_punch_starts_once() {
    let mut p = punching(4, 11384, MATRIX_VISOR);
    let (once, held) = frame(&mut p);
    assert_eq!((kinds(&once), held.len()), (vec![0x3ff, 0x400], 0));
    assert_eq!((once[1].at, once[1].target), ([1004., 473.], TARGET));
    assert_eq!((once[0].at, once[0].offset), ([1000., 500.], [4., -27.]));
    assert!(once.iter().all(|e| e.waits));
    assert!(frame(&mut p).0.is_empty());
    strike(&mut p, MATRIX_VISOR);
    assert_eq!(kinds(&frame(&mut p).0), [0x3ff, 0x400]);
}

#[test]
fn a_held_one_ends_a_quarter_of_a_second_after_the_punch() {
    let mut p = punching(8, 12000, 248);
    assert_eq!(kinds(&frame(&mut p).1), [0x4d8]);
    // `OnPunchStop` comes a quarter of a second after the punch, whatever the arm does.
    p.pose.end_hand();
    let (once, held) = frame(&mut p);
    assert_eq!((once.len(), kinds(&held)), (0, vec![0x4d8]));
    p.pose.clock += 251;
    let (once, held) = frame(&mut p);
    assert!(once.is_empty() && held.is_empty());
}

#[test]
fn the_visor_rises_with_the_shoes() {
    let mut p = punching(4, 11384, MATRIX_VISOR);
    p.clothing[SHOES] = BUMBLE_BOT;
    assert_eq!(visor(&p), [4., -33.]);
    p.clothing[PANTS] = LOW_PANTS;
    assert_eq!(visor(&p), [4., -27.]);
    p.clothing[PANTS] = 6294;
    p.clothing[SHOES] = 0;
    p.facing_left = true;
    assert_eq!(visor(&p), [-4., -30.]);
}

#[test]
fn another_type_another_item_or_a_hidden_player_sends_nothing() {
    for (slot, item, kind) in [(4, 11384, 245), (4, 11386, MATRIX_VISOR), (5, 11458, SANTAS_SACK)] {
        let (once, held) = frame(&mut punching(slot, item, kind));
        assert!(once.is_empty() && held.is_empty(), "{item}");
    }
    let mut p = punching(4, 11384, MATRIX_VISOR);
    p.invisible = true;
    let (once, held) = frame(&mut p);
    assert!(once.is_empty() && held.is_empty());
}

#[test]
fn the_sack_throws_three_things_in_turn() {
    let mut p = punching(6, 11458, SANTAS_SACK);
    let mut seen = Vec::new();
    for _ in 0..3 {
        strike(&mut p, SANTAS_SACK);
        let emit = frame(&mut p).0[0];
        assert!(emit.at[0] == 1000. && (488. ..=493.).contains(&emit.at[1]));
        seen.push(emit.frames.unwrap());
    }
    assert_eq!(seen, [[7, 7], [8, 7], [6, 7]]);
    p.facing_left = true;
    strike(&mut p, SANTAS_SACK);
    let emit = frame(&mut p).0[0];
    assert_eq!((emit.at[0], emit.angle), (1018., 1.));
}

#[test]
fn cards_and_hands_take_turns() {
    let mut p = punching(0, 11814, 241);
    let mut seen = Vec::new();
    for _ in 0..5 {
        strike(&mut p, 241);
        seen.push(frame(&mut p).0[0].variant);
    }
    assert_eq!(seen, [0, 1, 2, 3, 0]);
    let mut p = punching(2, 12392, 0);
    let once = frame(&mut p).0;
    assert_eq!(kinds(&once), [0x54a, 0x549]);
    assert_eq!((once[0].at, once[1].at), ([1012., 476.], [1002., 478.]));
    strike(&mut p, 0);
    assert_eq!(frame(&mut p).0[1].at, [1020., 468.]);
}

#[test]
fn the_scarf_throws_what_its_owner_chose() {
    for (choice, kind, variant) in [(0, 0x49a, 0x12), (1, 0x49f, 0x13), (2, 0x4a4, 0x14), (3, 0x4a9, 0x15), (9, 0x49a, 0x12)] {
        let mut p = punching(8, 11818, 248);
        p.custom.scarf[1] = choice;
        let emit = frame(&mut p).0[0];
        assert_eq!((emit.kind, emit.variant, emit.at), (kind, variant, [1000., 500.]));
    }
}

#[test]
fn charms_and_horns() {
    let (once, held) = frame(&mut punching(8, 12000, 248));
    assert_eq!((once[0].kind, held[0].kind), (0x4d5, 0x4d8));
    assert_eq!((once[0].offset, held[0].offset), ([20., -40.], [20., -40.]));
    let (once, held) = frame(&mut punching(0, 12302, 241));
    assert_eq!((kinds(&once), held.len()), (vec![0x525, 0x524], 0));
    assert_eq!(once[1].offset, [0., -42.]);
    let once = frame(&mut punching(8, 12564, 248)).0;
    assert_eq!((once[0].at, once[0].frames), ([1006., 486.], Some([22, 17])));
    assert_eq!(once[0].target, [1072., 496.]);
    let once = frame(&mut punching(4, 11768, 0)).0;
    assert_eq!((once[0].kind, once[0].at), (0x497, [1000., 472.]));
    assert!(frame(&mut punching(0, 13324, 241)).0[0].single);
}

#[test]
fn the_aura_stays_where_the_punch_began() {
    let mut p = punching(8, 12240, 248);
    assert_eq!(frame(&mut p).1[0].at, [1000., 484.]);
    p.position[0] += 40.;
    assert_eq!(frame(&mut p).1[0].at, [1000., 484.]);
}

#[test]
fn pets_fire_from_where_they_are() {
    assert!(frame(&mut punching(4, 11562, 245)).0.is_empty(), "no pet yet");
    let mut p = punching(4, 11562, 245);
    (p.pet.item, p.pet.pos, p.pet.left) = (11562, [960., 480.], true);
    let (once, held) = frame(&mut p);
    assert_eq!((kinds(&once), held.len()), (vec![0x43f, 0x440], 0));
    assert_eq!((once[1].at, once[1].offset, once[1].target), ([960., 448.], [-20., -2.], TARGET));
    let mut p = punching(2, 11706, 243);
    (p.pet.item, p.pet.pos) = (11706, [960., 480.]);
    let emit = frame(&mut p).0[0];
    assert_eq!((emit.kind, emit.variant, emit.angle), (0x484, 1, 0.));
    let mut p = punching(5, 10996, SPACE_ROVER);
    (p.pet.item, p.pet.pos, p.pet.left) = (10996, [960., 480.], false);
    let [x, y] = p.pet.mouth();
    let (once, held) = frame(&mut p);
    assert_eq!((once.len(), held[0].kind, held[0].at), (0, 0x3fe, [x - 12., y - 12.]));
}

#[test]
fn sounds() {
    let mut worn = [0; 9];
    (worn[4], worn[6]) = (11768, 11458);
    assert_eq!(voice(0, &worn), Some(Voice::File("audio/click_8bit.wav")));
    assert_eq!(voice(SANTAS_SACK, &worn), Some(Voice::Item(11458)));
    assert_eq!((voice(MATRIX_VISOR, &worn), voice(245, &worn)), (None, None));
}
