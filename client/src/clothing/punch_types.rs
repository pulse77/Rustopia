// SPDX-License-Identifier: MIT
//! Clothes that change the type of a punch before `OnPunchStart` looks at it (5.63 `1403c447b`
//! to `1403c4ea1`), and the few that change only its pose, in `UpdatePunch` (`1403e78b0`).
//!
//! Missing: a hand pet beside the Blood Dragon or a Mystic Wolf gives the punch to that pet. The
//! original asks the hand item's own visual effect, which a player here does not know.
use crate::avatar::Player;

const SHIRT: usize = 1;
const PANTS: usize = 2;
const SHOES: usize = 3;
const FACE: usize = 4;
const HAND: usize = 5;
const CHEST: usize = 8;

/// The punch types of classes: the hand, the hat, the shoes, the back and the chest.
const BY_HAND: u8 = 237;
const BY_HAT: u8 = 241;
const BY_SHOES: u8 = 244;
const BY_BACK: u8 = 246;
const BY_CHEST: u8 = 248;

const STEALTH_DEVICE: u16 = 10048;
/// The type of the Stealth Device's own punch.
const STEALTH: u8 = 167;

/// The type of an item in this slot (`ItemInfo::GetPunchType`). An item only plays its punch
/// while the player's punch has its type, so two never play at once.
pub fn of_slot(slot: usize) -> u8 {
    match slot {
        0..=4 => BY_HAT + slot as u8,
        HAND => BY_HAND,
        6..=8 => BY_BACK - 6 + slot as u8,
        _ => 0,
    }
}

/// The type after the worn clothes and the transformations of their wearer. `looks` are read
/// throughout, as in the original.
pub fn change(player: &Player, mut kind: u8) -> u8 {
    let looks = player.looks();
    let sitting = player.extra.seat.sitting;
    let formed = |bit: u32| player.body.may_2019 & 1 << bit != 0;
    let stealth = looks[SHIRT] == STEALTH_DEVICE;
    let plain = if stealth { STEALTH } else { 0 };

    if kind == BY_HAND && stealth && !sitting && looks[HAND] == 13934 {
        kind = STEALTH;
    }
    // Clothes that only punch once they have transformed their wearer.
    if kind == BY_CHEST && !formed(20) && matches!(looks[CHEST], 11554 | 11556 | 11558 | 11560 | 13196 | 13220) {
        kind = plain;
    }
    if formed(25) {
        kind = BY_HAND;
    }
    if formed(20) {
        kind = BY_CHEST;
    }
    let assassin = matches!(looks[CHEST], 12646 | 12648 | 12650 | 13892 | 13894 | 13896);
    if kind == BY_CHEST && !formed(23) && assassin {
        kind = plain;
    }
    if kind == BY_SHOES && !formed(28) && matches!(looks[SHOES], 14068 | 14070) {
        kind = plain;
    }
    for (bit, own) in [(23, BY_CHEST), (28, BY_SHOES), (21, BY_HAND), (26, BY_HAT), (27, BY_BACK)] {
        if formed(bit) {
            kind = own;
        }
    }
    if kind == 0 && matches!(looks[HAND], 13412 | 13414) {
        kind = BY_HAND;
    }
    if sitting && (matches!(kind, 167 | 190 | 205 | 225 | 232) || matches!(looks[SHOES], 13824 | 13826)) {
        return 0;
    }
    by_class(&looks, sitting, kind)
}

/// `changePunchTypeForRenderObject` of the two classes that have one; files are in
/// `Wardrobe::punch_type`.
fn by_class(looks: &[u16; 9], sitting: bool, kind: u8) -> u8 {
    let stealth = looks[SHIRT] == STEALTH_DEVICE;
    // Seed Gatling Gun, 1400e0660.
    if kind == BY_HAND && looks[HAND] == 11240 {
        return 227;
    }
    match (kind, looks[SHOES], looks[CHEST]) {
        (BY_SHOES, 13498, _) if sitting => 0,
        (BY_SHOES, 13498, _) if stealth => STEALTH,
        (BY_CHEST, _, 13630 | 13632) if stealth => {
            if sitting {
                0
            } else {
                STEALTH
            }
        }
        (BY_CHEST, _, 13630 | 13632) if matches!(looks[FACE], 0x10a4 | 0x10c0) => 0,
        _ => kind,
    }
}

/// What a gun in the hand makes of any type at the end of `OnPunchStart`'s rules, whatever the
/// server says (5.63 `1403c5652`). A ghost keeps its own.
pub fn by_gun(hand: u16) -> Option<u8> {
    match hand {
        // Super Snowball Launcher and Hot Cross Bun Launcher.
        0x1cee | 0x24ea => Some(97),
        // The four Galactic Miniaturizers.
        0x20f0 | 0x20f2 | 0x20f4 | 0x20f6 => Some(123),
        _ => None,
    }
}

/// The type that chooses the pose, where that is not the type of the punch.
pub fn pose(player: &Player, kind: u8) -> u8 {
    let looks = player.looks();
    if kind == STEALTH && looks[PANTS] == 12392 {
        0
    } else if looks[SHIRT] == STEALTH_DEVICE && looks[HAND] == 11542 {
        STEALTH
    } else {
        kind
    }
}

#[cfg(test)]
#[path = "punch_types_tests.rs"]
mod tests;
