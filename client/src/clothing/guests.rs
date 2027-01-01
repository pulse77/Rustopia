// SPDX-License-Identifier: MIT
//! Worn items that turn the wearer into somebody else: the Brawlhalla, Assassin's Creed, Destiny and
//! Rabbids guests, the street animals, the Red Panda Spirit, the Shadow Soul and the Beastformers.
//!
//! `TransformItemsRenderObject` (5.43 140740920 and the functions around it). The frames, rates and
//! flags of every item were read from the tables of 5.63 (`Transformation` of each class, for
//! example Bodvar 1415e1df8; flags at +0x428 of the class), the sheets of Gwyn, Dal, Rabbid Buddy,
//! Aurora and the Red Panda Spirit from 5.43. Unit tests only; never compared with the running game.
//!
//! Missing: the wings and the trail of the Beastformers.
use super::{
    emitter_callbacks::{alpha, one, scale},
    emitters::paint,
    item_hits::shard,
    transformations::punching,
};
use crate::{
    avatar::Player,
    avatar_animation::AnimationState,
    particle_v2::{
        Emit, ParticleSettings,
        settings::{ADDITIVE, CENTER, EmitterFn, PREMULTIPLIED, ParticleFn, Recipe},
    },
    punch_effects::Body,
};
use std::sync::Arc;

const PAGE_1: &str = "game/tf_page1.rttex";
const PAGE_2: &str = "game/tf_page2.rttex";
const PAGE_3: &str = "game/tf_page3.rttex";
const LARGE_8: &str = "game/particles_large8.rttex";
const LARGE_11: &str = "game/particles_large11.rttex";
const PARTICLES_11: &str = "game/particles11.rttex";
const LARGE_12: &str = "game/particles_large12.rttex";
pub const ASSETS: [&str; 5] = [PAGE_1, PAGE_2, PAGE_3, LARGE_8, LARGE_12];

/// Milliseconds for each frame (`GetFrameRate`).
#[derive(Clone, Copy, Debug)]
enum Rate {
    Each(u64),
    /// This while standing idle, else 100.
    Standing(u64),
    Gwyn,
    Rok,
    Jankom,
    Aurora,
}

/// Cells of 64 pixels, written as row and column: `0x5c` is row 5, column 12.
#[derive(Debug)]
struct Guest {
    item: u16,
    /// The bit of `charFlagsMay2019` of the changed wearer.
    flag: u32,
    sheet: &'static str,
    rate: Rate,
    /// Emitters of every change, there and back.
    bursts: &'static [u32],
    idle: &'static [u8],
    walk: &'static [u8],
    punch: &'static [u8],
    /// A punch in the air.
    air: &'static [u8],
    /// The native code never lets this one move on.
    up: u8,
    down: &'static [u8],
}

#[rustfmt::skip]
const GUESTS: &[Guest] = &[
    // Bodvar.
    Guest {
        item: 11554, flag: 1 << 20, sheet: PAGE_1, rate: Rate::Each(100), bursts: &[0x42d, 0x42e],
        idle: &[
            0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x00, 0x06, 0x02, 0x03, 0x04, 0x05, 0x00, 0x01, 0x02, 0x07,
            0x04, 0x05, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x00, 0x06, 0x02, 0x07, 0x04, 0x05, 0x00, 0x01,
            0x02, 0x03, 0x04, 0x05,
        ],
        walk: &[0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0b],
        punch: &[0x10, 0x11, 0x12, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e],
        air: &[0x13, 0x14, 0x13, 0x15],
        up: 0x0e, down: &[0x0f],
    },
    // Val.
    Guest {
        item: 11556, flag: 1 << 20, sheet: PAGE_1, rate: Rate::Each(100), bursts: &[0x42f, 0x430],
        idle: &[
            0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x20, 0x26, 0x22, 0x23, 0x24, 0x25, 0x20, 0x21, 0x22, 0x27,
            0x24, 0x25, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x20, 0x26, 0x22, 0x27, 0x24, 0x25, 0x20, 0x21,
            0x22, 0x23, 0x24, 0x25,
        ],
        walk: &[0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2b],
        punch: &[0x30, 0x31, 0x32, 0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e],
        air: &[0x33, 0x34, 0x33, 0x35],
        up: 0x2e, down: &[0x2f],
    },
    // Sam Fisher.
    Guest {
        item: 11558, flag: 1 << 20, sheet: PAGE_1, rate: Rate::Each(100), bursts: &[0x454, 0x455],
        idle: &[
            0x40, 0x41, 0x42, 0x43, 0x44, 0x45, 0x40, 0x41, 0x42, 0x43, 0x44, 0x45, 0x40, 0x41, 0x42, 0x43,
            0x44, 0x45, 0x46, 0x47, 0x57, 0x58, 0x59, 0x5a, 0x5b, 0x5b, 0x5b, 0x5a, 0x59, 0x58, 0x57, 0x57,
            0x58, 0x59, 0x5a, 0x5b, 0x5b, 0x5b, 0x5a, 0x59, 0x58, 0x57, 0x57, 0x58, 0x59, 0x5a, 0x5b, 0x5b,
            0x5b, 0x5a, 0x59, 0x58, 0x57, 0x47, 0x46,
        ],
        walk: &[0x48, 0x49, 0x4a, 0x4b, 0x4c, 0x4d, 0x4b],
        punch: &[0x50, 0x51, 0x50, 0x52],
        air: &[0x53, 0x54, 0x53, 0x55],
        up: 0x4e, down: &[0x4f],
    },
    // Ezio.
    Guest {
        item: 11560, flag: 1 << 20, sheet: PAGE_1, rate: Rate::Each(100), bursts: &[0x431, 0x432],
        idle: &[
            0x60, 0x60, 0x61, 0x61, 0x62, 0x62, 0x63, 0x63, 0x64, 0x64, 0x65, 0x65, 0x66, 0x66, 0x67, 0x67,
        ],
        walk: &[0x68, 0x69, 0x6a, 0x6b, 0x6c, 0x6d, 0x6b],
        punch: &[0x70, 0x71, 0x72, 0x77, 0x78, 0x79, 0x7a, 0x7b, 0x7c, 0x7d, 0x7e],
        air: &[0x73, 0x74, 0x73, 0x75],
        up: 0x6e, down: &[0x6f, 0x7f],
    },
    // Dal's Phasers.
    Guest {
        item: 12014, flag: 1 << 21, sheet: PAGE_2, rate: Rate::Standing(200), bursts: &[0x4cb],
        idle: &[
            0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x00, 0x01, 0x0d, 0x03, 0x04, 0x05, 0x06, 0x07,
            0x00, 0x01, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x06, 0x07, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06,
            0x07,
        ],
        walk: &[0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e],
        punch: &[0x10, 0x11, 0x12],
        air: &[0x13, 0x14, 0x15],
        up: 0x0e, down: &[0x0f],
    },
    // Gwyn's Heirloom.
    Guest {
        item: 12016, flag: 1 << 21, sheet: PAGE_2, rate: Rate::Gwyn, bursts: &[0x4c3],
        idle: &[0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28],
        walk: &[0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e],
        punch: &[0x30, 0x31, 0x32],
        air: &[0x33, 0x34, 0x35],
        up: 0x2e, down: &[0x2f],
    },
    // Rok's Fists.
    Guest {
        item: 12018, flag: 1 << 21, sheet: PAGE_2, rate: Rate::Rok, bursts: &[0x4ce],
        idle: &[0x40, 0x41, 0x42, 0x43, 0x44],
        walk: &[0x57, 0x58, 0x59, 0x5a, 0x5b, 0x5c],
        punch: &[0x50, 0x51, 0x52],
        air: &[0x53, 0x54, 0x55],
        up: 0x4e, down: &[0x4f],
    },
    // Jankom Pog's Multi-Mitt.
    Guest {
        item: 12020, flag: 1 << 21, sheet: PAGE_2, rate: Rate::Jankom, bursts: &[0x4cd],
        idle: &[
            0x60, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67, 0x60, 0x68, 0x69, 0x6a, 0x6b, 0x6c, 0x6d, 0x60,
            0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67,
        ],
        walk: &[0x77, 0x78, 0x79, 0x7a, 0x7b, 0x7c],
        punch: &[0x70, 0x71, 0x72],
        air: &[0x73, 0x74, 0x75],
        up: 0x6e, down: &[0x6f],
    },
    // Altair.
    Guest {
        item: 12646, flag: 1 << 23, sheet: PAGE_2, rate: Rate::Each(100), bursts: &[0x56f, 0x570],
        idle: &[
            0xe0, 0xe0, 0xe1, 0xe1, 0xe2, 0xe2, 0xe3, 0xe3, 0xe4, 0xe4, 0xe5, 0xe5, 0xe6, 0xe6, 0xe7, 0xe7,
        ],
        walk: &[0xe8, 0xe9, 0xea, 0xeb, 0xec, 0xed, 0xeb],
        punch: &[0xf0, 0xf1, 0xf2, 0xf7, 0xf8, 0xf9, 0xfa, 0xfb, 0xfc, 0xfd, 0xfe],
        air: &[0xf3, 0xf4, 0xf3, 0xf5],
        up: 0xee, down: &[0xef, 0xff],
    },
    // Eivor.
    Guest {
        item: 12648, flag: 1 << 23, sheet: PAGE_2, rate: Rate::Each(100), bursts: &[0x57e, 0x57f],
        idle: &[
            0xc0, 0xc0, 0xc1, 0xc1, 0xc2, 0xc2, 0xc3, 0xc3, 0xc4, 0xc4, 0xc5, 0xc5, 0xc6, 0xc6, 0xc7, 0xc7,
        ],
        walk: &[0xc8, 0xc9, 0xca, 0xcb, 0xcc, 0xcd, 0xcb],
        punch: &[0xd0, 0xd1, 0xd2, 0xd7, 0xd8, 0xd9, 0xda, 0xdb, 0xdc, 0xdd, 0xde],
        air: &[0xd3, 0xd4, 0xd3, 0xd5],
        up: 0xce, down: &[0xcf, 0xdf],
    },
    // Bayek.
    Guest {
        item: 12650, flag: 1 << 23, sheet: PAGE_2, rate: Rate::Each(100), bursts: &[0x577, 0x578],
        idle: &[
            0xa0, 0xa0, 0xa1, 0xa1, 0xa2, 0xa2, 0xa3, 0xa3, 0xa4, 0xa4, 0xa5, 0xa5, 0xa6, 0xa6, 0xa7, 0xa7,
        ],
        walk: &[0xa8, 0xa9, 0xaa, 0xab, 0xac, 0xad, 0xab],
        punch: &[0xb0, 0xb1, 0xb2, 0xb7, 0xb8, 0xb9, 0xba, 0xbb, 0xbc, 0xbd, 0xbe],
        air: &[0xb3, 0xb4, 0xb3, 0xb5],
        up: 0xae, down: &[0xaf, 0xbf],
    },
    // Street Dog.
    Guest {
        item: 12866, flag: 1 << 25, sheet: PAGE_3, rate: Rate::Each(100), bursts: &[0x577, 0x578],
        idle: &[
            0x20, 0x20, 0x21, 0x21, 0x22, 0x22, 0x23, 0x23, 0x24, 0x24, 0x25, 0x25, 0x26, 0x26, 0x27, 0x27,
        ],
        walk: &[0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2b],
        punch: &[0x30, 0x31, 0x32, 0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e],
        air: &[0x33, 0x34, 0x33, 0x35],
        up: 0x2e, down: &[0x2f, 0x3f],
    },
    // Street Rabbit.
    Guest {
        item: 12868, flag: 1 << 25, sheet: PAGE_3, rate: Rate::Each(100), bursts: &[0x5b8, 0x5b6],
        idle: &[0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07],
        walk: &[0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d],
        punch: &[0x10, 0x11, 0x12, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e],
        air: &[0x13, 0x14, 0x15],
        up: 0x0e, down: &[0x0f, 0x1f],
    },
    // Rabbid Buddy.
    Guest {
        item: 13196, flag: 1 << 20, sheet: PAGE_3, rate: Rate::Standing(200), bursts: &[0x613, 0x614],
        idle: &[
            0x40, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x40, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47,
            0x40, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4a, 0x4b, 0x4c, 0x4d, 0x4e, 0x4f,
        ],
        walk: &[0x50, 0x51, 0x52, 0x53, 0x54, 0x52],
        punch: &[0x58, 0x59],
        air: &[0x58, 0x59],
        up: 0x55, down: &[0x56, 0x57],
    },
    // Aurora and Igniculus.
    Guest {
        item: 13220, flag: 1 << 20, sheet: PAGE_3, rate: Rate::Aurora, bursts: &[0x61a],
        idle: &[0x60, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67],
        walk: &[0x68, 0x69, 0x6a, 0x6b],
        punch: &[0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x7b],
        air: &[0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x7b],
        up: 0x6c, down: &[0x6e, 0x6f],
    },
    // Basim.
    Guest {
        item: 13892, flag: 1 << 23, sheet: PAGE_3, rate: Rate::Each(100), bursts: &[],
        idle: &[0xa0, 0xa1, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7],
        walk: &[0xa8, 0xa9, 0xaa, 0xab, 0xac, 0xad, 0xab],
        punch: &[0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba, 0xbb, 0xbc, 0xbd, 0xbe],
        air: &[0xb0, 0xb1, 0xb0, 0xb2],
        up: 0xae, down: &[0xaf, 0xbf],
    },
    // Connor.
    Guest {
        item: 13894, flag: 1 << 23, sheet: PAGE_3, rate: Rate::Each(100), bursts: &[0x6b8, 0x6b9],
        idle: &[0xe0, 0xe1, 0xe2, 0xe3, 0xe4, 0xe5, 0xe6, 0xe7],
        walk: &[0xe8, 0xe9, 0xea, 0xeb, 0xec, 0xed],
        punch: &[0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9, 0xfa, 0xfb, 0xfc, 0xfd, 0xfe],
        air: &[0xf0, 0xf1, 0xf2],
        up: 0xee, down: &[0xef, 0xff],
    },
    // Kassandra.
    Guest {
        item: 13896, flag: 1 << 23, sheet: PAGE_3, rate: Rate::Each(100), bursts: &[0x6a7, 0x6a8],
        idle: &[
            0xc0, 0xc0, 0xc1, 0xc1, 0xc2, 0xc2, 0xc3, 0xc3, 0xc4, 0xc4, 0xc5, 0xc5, 0xc6, 0xc6, 0xc7, 0xc7,
        ],
        walk: &[0xc8, 0xc9, 0xca, 0xcb, 0xcc, 0xcd],
        punch: &[0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xdb, 0xdc, 0xdd, 0xde],
        air: &[0xd0, 0xd1, 0xd2],
        up: 0xce, down: &[0xcf, 0xdf],
    },
    // Red Panda Spirit.
    Guest {
        item: 12872, flag: 1 << 26, sheet: LARGE_8, rate: Rate::Each(100), bursts: &[0x5ca],
        idle: &[
            0x30, 0x30, 0x31, 0x30, 0x30, 0x30, 0x30, 0x31, 0x30, 0x30, 0x30, 0x30, 0x32, 0x33, 0x34, 0x35,
            0x36, 0x37, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37,
            0x38, 0x39, 0x3a, 0x3b, 0x30, 0x30, 0x30,
        ],
        walk: &[0x40, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47],
        punch: &[0x3c, 0x3d, 0x3e, 0x3f],
        air: &[0x3c, 0x3d, 0x3e, 0x3f],
        up: 0x48, down: &[0x49, 0x4a],
    },
    // Royal Red Panda Spirit.
    Guest {
        item: 12874, flag: 1 << 26, sheet: LARGE_8, rate: Rate::Each(100), bursts: &[0x5ca],
        idle: &[
            0x50, 0x50, 0x51, 0x50, 0x50, 0x50, 0x50, 0x51, 0x50, 0x50, 0x50, 0x50, 0x52, 0x53, 0x54, 0x55,
            0x56, 0x57, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x52, 0x53, 0x54, 0x55, 0x56, 0x57,
            0x58, 0x59, 0x5a, 0x5b, 0x50, 0x50, 0x50,
        ],
        walk: &[0x60, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67],
        punch: &[0x5c, 0x5d, 0x5e, 0x5f],
        air: &[0x5c, 0x5d, 0x5e, 0x5f],
        up: 0x68, down: &[0x69, 0x6a],
    },
    // Shadow Soul.
    Guest {
        item: 14028, flag: 1 << 27, sheet: LARGE_12, rate: Rate::Each(100), bursts: &[],
        idle: &[0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27],
        walk: &[0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27],
        punch: &[0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27],
        air: &[0x28, 0x29],
        up: 0x2a, down: &[0x28, 0x29],
    },
    // Beastformer!, without its wings.
    Guest {
        item: 14068, flag: 1 << 28, sheet: PAGE_3, rate: Rate::Each(200), bursts: &[],
        idle: &[0x80, 0x81, 0x82, 0x83],
        walk: &[0x84, 0x85],
        punch: &[0x86, 0x87],
        air: &[0x86, 0x87],
        up: 0x84, down: &[0x84, 0x85],
    },
    // Royal Beastformer!, without its wings.
    Guest {
        item: 14070, flag: 1 << 28, sheet: PAGE_3, rate: Rate::Each(200), bursts: &[],
        idle: &[0x90, 0x91, 0x92, 0x93],
        walk: &[0x94, 0x95],
        punch: &[0x96, 0x97],
        air: &[0x96, 0x97],
        up: 0x94, down: &[0x94, 0x95],
    },
];
const BASIM: u16 = 13892;
const SHADOW_SOUL: u16 = 14028;
const BEASTFORMER: u16 = 14068;
const ROYAL_BEASTFORMER: u16 = 14070;
/// Of the emitters that keep running.
const SLOT: u32 = 0x7_0000;

/// Whether item `id` turns its wearer into one of `GUESTS`.
pub fn belongs(id: u16) -> bool {
    GUESTS.iter().any(|guest| guest.item == id)
}

/// Which of `GUESTS` the avatar is now. Ghosts are for the caller.
pub fn guest(player: &Player) -> Option<usize> {
    let looks = player.looks();
    GUESTS.iter().position(|guest| {
        player.body.may_2019 & guest.flag != 0
            && (looks.contains(&guest.item) || player.custom.other == guest.item)
    })
}

/// The sheet and the cell of the figure (`UpdateReplacementSprite`, 5.43 140744940).
pub fn picture(player: &Player, index: usize, ms: u64) -> (&'static str, [u32; 2]) {
    let guest = &GUESTS[index];
    let [vx, vy] = player.velocity;
    let punch = punching(player);
    let idle = !punch && player.pose.state == AnimationState::Idle;
    let rate = match guest.rate {
        Rate::Each(rate) => rate,
        Rate::Standing(rate) if idle => rate,
        Rate::Standing(_) => 100,
        Rate::Gwyn if punch => 100,
        Rate::Gwyn => if vx != 0. { 50 } else { 200 },
        Rate::Rok if punch => 100,
        Rate::Rok => if idle { 400 } else { 200 },
        Rate::Jankom => if vx != 0. && player.grounded { 100 } else { 200 },
        Rate::Aurora => if vy == 0. && vx != 0. && player.grounded { 150 } else { 100 },
    };
    let cells = match (player.grounded, punch) {
        (false, true) => guest.air,
        (false, false) if vy <= 0. => std::slice::from_ref(&guest.up),
        (false, false) => guest.down,
        (true, true) => guest.punch,
        (true, false) => if vx == 0. { guest.idle } else { guest.walk },
    };
    let mut step = (ms / rate) as usize % cells.len();
    // `JankomMultiMittRenderObject::Update`, 5.63 `1402372e0`: the arm goes out once and stays.
    if let Some(action) = player.pose.interaction.as_ref().filter(|_| punch && guest.item == super::mitt::MITT) {
        step = ((action.elapsed * 10.) as usize).min(2);
    }
    let cell = cells[step];
    (guest.sheet, [u32::from(cell & 15), u32::from(cell >> 4)])
}

/// The flash and the sparks of a change (`AddClothingParticles`, 5.43 1406f7570).
pub fn burst(player: &mut Player, index: usize) {
    let side = if player.facing_left { -1. } else { 1. };
    let guest = &GUESTS[index];
    for &kind in guest.bursts {
        player.v2.emit(own(player, kind));
    }
    for (number, (emitter, particle)) in own_bursts(guest.item, side).into_iter().enumerate() {
        let mut recipe = Recipe::new(0);
        (recipe.emitter, recipe.particle) = (emitter, particle);
        player.v2.emit_recipe(&Arc::new(recipe), Emit { variant: number as i32, ..own(player, 0) });
    }
}
fn own(player: &Player, kind: u32) -> Emit {
    Emit {
        angle: if player.facing_left { -1. } else { 1. },
        facing_left: player.facing_left,
        net_id: player.net_id,
        // The kinds that never end by themselves come once for each change.
        single: kind != 0,
        ..Emit::new(kind, player.center_point())
    }
}

/// So many emissions of so many particles, one every `every` seconds.
fn times(emissions: i32, particles: i32, every: f32) -> EmitterFn {
    Box::new(move |vars, _| {
        vars.particles_to_emit = emissions;
        vars.particles_per_emission = particles;
        vars.emission_interval = every;
        vars.life_time = every * emissions as f32;
    })
}

/// Effects of a change that the class describes itself (5.43 only).
fn own_bursts(item: u16, side: f32) -> Vec<(EmitterFn, ParticleFn)> {
    let flames = |first: [i32; 4], behind: bool| -> ParticleFn {
        Box::new(move |p, _, _| {
            p.life_time = 0.8;
            p.initial_scale = [1.5; 2];
            (p.vel_relative_to_emitter, p.parent_offset) = (true, [0., -16.]);
            p.is_background_particle = behind;
            p.render_alignment = CENTER;
            p.anim_frame_interval = 0.2;
            paint(p, LARGE_12, 64., first.map(|x| [x, 4]));
        })
    };
    match item {
        // `UpdateRespawnSilhouetteParticle` 1409f3260.
        BASIM => vec![(
            times(1, 1, 1.),
            Box::new(move |p, _, _| {
                p.life_time = 0.3;
                (p.vel_relative_to_emitter, p.parent_offset) = (true, [0., -16.]);
                p.blending_mode = ADDITIVE;
                p.flip_x = side < 0.;
                scale(p, &[(0., 1.), (1., 1.5)]);
                alpha(p, &[(0., 1.), (1., 0.)]);
                one(p, PAGE_3, 64., [3, 11]);
            }),
        ), (
            times(1, 8, 1.),
            Box::new(|p, _, rand| {
                shard(p, rand, 1., 1.);
                one(p, PARTICLES_11, 32., [rand.int(22, 24), 0]);
            }),
        )],
        // `RespawnFgCallback` 1409e1d80, `RespawnBgCallback`, `RespawnBlobsCallback` 1409e1c20.
        BEASTFORMER | ROYAL_BEASTFORMER => vec![
            (times(1, 1, 1.), flames([3, 0, 1, 2], false)),
            (times(1, 1, 1.), flames([7, 4, 5, 6], true)),
            (
                times(4, 24, 0.2),
                Box::new(|p, _, rand| {
                    p.life_time = 0.8;
                    p.initial_scale = [0.2; 2];
                    alpha(p, &[(0., 1.), (1., 0.)]);
                    p.is_background_particle = true;
                    p.world_pos = p.world_pos.map(|v| v + rand.float(-32., 32.));
                    p.initial_velocity = [0., -64.];
                    one(p, PARTICLES_11, 32., [30, 2]);
                }),
            ),
        ],
        // `TransformFlashParticleCallback` 14073aff0, `TransformOrbsParticleCallback` 14073b1c0.
        SHADOW_SOUL => vec![
            (
                times(1, 1, 1.),
                Box::new(|p, _, rand| {
                    p.life_time = 0.5;
                    scale(p, &[(0., 1.), (1., 1.3)]);
                    alpha(p, &[(0., 1.), (1., 0.)]);
                    p.initial_angle = rand.int(0, 360) as f32;
                    p.blending_mode = PREMULTIPLIED;
                    one(p, LARGE_11, 64., [14, 3]);
                }),
            ),
            (
                times(1, 4, 1.),
                Box::new(|p, _, rand| {
                    p.life_time = 1.;
                    let (sin, cos) = (rand.int(0, 360) as f32).to_radians().sin_cos();
                    let speed = rand.int(80, 200) as f32;
                    p.initial_velocity = [speed * cos, speed * sin];
                    (p.use_gravity, p.gravity_vector, p.rotate_with_velocity) = (true, [0., 100.], true);
                    scale(p, &[(0., 1.), (1., 0.3)]);
                    alpha(p, &[(0., 1.), (1., 0.)]);
                    p.blending_mode = PREMULTIPLIED;
                    one(p, PARTICLES_11, 32., [rand.int(2, 5), 10]);
                }),
            ),
        ],
        _ => Vec::new(),
    }
}

/// What a changed Shadow Soul leaves behind (`TransformTrailParticleCallback`, 5.43).
fn soul_trail(player: &mut Player) {
    let side = if player.facing_left { -1. } else { 1. };
    let falls = player.velocity[1];
    let offset = match falls {
        0. => [-16. * side, 0.],
        up if up < 0. => [16. * side, 16.],
        _ => [16. * side, -16.],
    };
    let mut recipe = Recipe::new(0);
    recipe.emitter = Box::new(|vars, _| {
        (vars.inf_life_time, vars.inf_particles) = (true, true);
        (vars.particles_per_emission, vars.emission_interval) = (8, 0.1);
    });
    recipe.particle = Box::new(move |p, _, rand| {
        p.life_time = 1.;
        p.flip_x = side < 0.;
        scale(p, &[(0., 1.), (1., 0.3)]);
        alpha(p, &[(0., 1.), (1., 0.)]);
        p.initial_velocity = [-side * rand.float(20., 25.), 0.];
        let [x, y] = p.world_pos;
        p.world_pos = [x - rand.float(-2., 32.) * side, y + rand.float(-40., -8.)];
        p.blending_mode = PREMULTIPLIED;
        one(p, PARTICLES_11, 32., [rand.int(2, 5), 10]);
    });
    let at = Body::of(player).at(0., crate::avatar_render::body_lift(player));
    player.v2.hold_recipe(SLOT + 2, &Arc::new(recipe), Emit { at, offset, ..own(player, 0) });
}
/// Whether the Shadow Soul has changed its wearer.
pub(crate) fn soul_changed(player: &Player) -> bool {
    player.custom.other == SHADOW_SOUL && player.body.may_2019 & 1 << 27 != 0
}

/// The aura and the wisps of a Shadow Soul that stands still, changed or not (5.43 1406efb50).
pub fn aura(player: &mut Player) {
    if soul_changed(player) {
        soul_trail(player);
    }
    if player.custom.other != SHADOW_SOUL || player.velocity != [0.; 2] {
        return;
    }
    let at = Body::of(player).at(0., -16.);
    let side = if player.facing_left { -1. } else { 1. };
    let parts: [(f32, ParticleFn); 2] = [
        (
            1.3,
            Box::new(|p, _, rand| {
                p.life_time = rand.float(2.3, 2.9);
                p.initial_angle = rand.float(0., 360.);
                scale(p, &[(0., 0.75), (0.7, 1.25), (1., 1.25)]);
                alpha(p, &[(0., 0.), (0.3, 1.), (0.7, 1.), (1., 0.)]);
                soul(p, [rand.int(13, 15), 2]);
            }),
        ),
        (
            0.5,
            Box::new(move |p, _, rand| {
                p.life_time = 1.5;
                scale(p, &[(0., 1.), (0.7, 1.15), (1., 1.15)]);
                alpha(p, &[(0., 0.), (0.1, 0.7), (0.7, 0.7), (1., 0.)]);
                p.flip_x = side < 0.;
                soul(p, [rand.int(13, 15), 1]);
            }),
        ),
    ];
    for (slot, (every, particle)) in (SLOT..).zip(parts) {
        let mut recipe = Recipe::new(0);
        recipe.emitter = Box::new(move |vars, _| {
            (vars.inf_life_time, vars.inf_particles) = (true, true);
            (vars.particles_per_emission, vars.emission_interval) = (1, every);
        });
        recipe.particle = particle;
        player.v2.hold_recipe(slot, &Arc::new(recipe), Emit { at, ..own(player, 0) });
    }
}
fn soul(p: &mut ParticleSettings, cell: [i32; 2]) {
    p.vel_relative_to_emitter = true;
    p.is_background_particle = true;
    p.blending_mode = PREMULTIPLIED;
    one(p, LARGE_11, 64., cell);
}

#[cfg(test)]
#[path = "guests_tests.rs"]
mod tests;
