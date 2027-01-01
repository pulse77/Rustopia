// SPDX-License-Identifier: MIT
use super::*;

fn wearing(slot: usize, item: u16, flag: u32) -> Player {
    let mut player = crate::avatar::tests::scene().2;
    player.clothing[slot] = item;
    player.body.may_2019 = 1 << flag;
    (player.grounded, player.velocity) = (true, [0.; 2]);
    player
}

#[test]
fn only_the_flag_of_the_item_changes_the_wearer() {
    let mut player = wearing(8, 11560, 20);
    let ezio = guest(&player).unwrap();
    assert_eq!(GUESTS[ezio].sheet, PAGE_1);
    player.body.may_2019 = 1 << 23;
    assert_eq!(guest(&player), None);
    player.clothing[8] = 12646;
    assert!(guest(&player).is_some());
}
#[test]
fn the_figure_follows_the_movement() {
    let mut player = wearing(5, 12016, 21);
    let gwyn = guest(&player).unwrap();
    assert_eq!(picture(&player, gwyn, 200), (PAGE_2, [1, 2]));
    player.velocity = [100., 0.];
    assert_eq!(picture(&player, gwyn, 50), (PAGE_2, [8, 3]));
    (player.grounded, player.velocity) = (false, [0., -50.]);
    assert_eq!(picture(&player, gwyn, 50), (PAGE_2, [14, 2]));
    player.velocity = [0., 50.];
    assert_eq!(picture(&player, gwyn, 50), (PAGE_2, [15, 2]));
}
#[test]
fn a_change_and_a_respawn_flash() {
    let mut player = wearing(8, 11554, 20);
    let kinds = |player: &mut Player| {
        super::super::transformations::update(player, [0.; 2], 0.016);
        std::mem::take(&mut player.v2.once).iter().map(|emit| emit.kind).collect::<Vec<_>>()
    };
    assert_eq!(kinds(&mut player), [0x42d, 0x42e]);
    assert!(kinds(&mut player).is_empty());
    player.dead = true;
    assert!(kinds(&mut player).is_empty());
    player.dead = false;
    assert_eq!(kinds(&mut player), [0x42d, 0x42e]);
    player.body.may_2019 = 0;
    assert_eq!(kinds(&mut player), [0x42d, 0x42e]);
}
