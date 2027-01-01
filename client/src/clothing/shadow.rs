// SPDX-License-Identifier: MIT
//! What is different while the shadow of a wearer is drawn.
//!
//! `NetAvatar` draws the whole avatar a second time, four pixels to the left and below, in black,
//! with `RENDER_MOD_PLAYER_SHADOW` set (5.43 `NetAvatar.c:10530`). Many classes ask for that mod or
//! look at the colour and leave their lights out; some ignore the place, some the colour. The cells
//! below were found by running the drawing methods of every 5.63 class with the mod set and without.
//! Each belongs to one effect only.
use crate::avatar_render::Layer;

/// Sheet, first and last column, row.
type Cells = (&'static str, u32, u32, u32);

const LEFT_OUT: &[Cells] = &[
    ("game/particles10.rttex", 10, 17, 3),
    ("game/particles10.rttex", 26, 27, 9),
    ("game/particles3.rttex", 0, 7, 2),
    ("game/particles3.rttex", 7, 7, 3),
    ("game/particles3.rttex", 4, 7, 7),
    ("game/particles3.rttex", 7, 7, 0),
    ("game/particles4.rttex", 8, 11, 15),
    ("game/particles6.rttex", 0, 0, 7),
    ("game/particles6.rttex", 0, 3, 10),
    ("game/particles7.rttex", 0, 0, 6),
    ("game/particles7.rttex", 0, 2, 7),
    ("game/particles_large10.rttex", 0, 7, 12),
    ("game/particles_large10.rttex", 0, 7, 13),
    ("game/particles_large10.rttex", 0, 7, 14),
    ("game/particles_large11.rttex", 0, 7, 13),
    ("game/particles_large2.rttex", 0, 3, 0),
    ("game/particles_large2.rttex", 4, 7, 5),
    ("game/particles_large2.rttex", 4, 4, 6),
    ("game/particles_large3.rttex", 0, 0, 2),
    ("game/particles_large3.rttex", 0, 0, 3),
    ("game/particles_large4.rttex", 0, 7, 7),
    ("game/particles_large4.rttex", 15, 15, 7),
    ("game/particles_large5.rttex", 9, 10, 2),
    ("game/particles_large6.rttex", 15, 15, 3),
    ("game/particles_large6.rttex", 15, 15, 4),
    ("game/particles_large7.rttex", 7, 14, 2),
    ("game/player_chestitem2.rttex", 5, 5, 5),
    ("game/player_cosmetics1.rttex", 9, 12, 12),
    ("game/player_cosmetics1.rttex", 4, 4, 24),
    ("game/player_cosmetics1.rttex", 4, 4, 29),
    ("game/player_cosmetics2.rttex", 17, 17, 0),
    ("game/player_cosmetics2.rttex", 28, 28, 5),
    ("game/player_cosmetics2.rttex", 28, 28, 6),
    ("game/player_cosmetics2.rttex", 4, 4, 8),
    ("game/player_cosmetics2.rttex", 17, 17, 16),
    ("game/player_faceitem7.rttex", 0, 0, 1),
    ("game/player_feet_monthly1.rttex", 3, 3, 4),
    ("game/player_feet_monthly1.rttex", 3, 3, 5),
];
/// Exactly below the picture itself.
const IN_PLACE: &[Cells] = &[
    ("game/d_aura.rttex", 0, 3, 0),
    ("game/d_aura.rttex", 0, 3, 1),
    ("game/player_cosmetics1.rttex", 9, 9, 22),
    ("game/particles_large4.rttex", 15, 15, 15),
    ("game/particles_large5.rttex", 9, 9, 6),
    ("game/particles_large5.rttex", 11, 11, 6),
    ("game/particles_large5.rttex", 10, 11, 3),
    ("game/particles9.rttex", 0, 4, 22),
    ("game/particles9.rttex", 10, 14, 22),
    ("game/particles10.rttex", 10, 17, 17),
    ("game/particles_large9.rttex", 12, 12, 7),
    ("game/particles_large11.rttex", 0, 7, 8),
    ("game/particles11.rttex", 15, 16, 1),
    ("game/particles11.rttex", 15, 16, 2),
    ("game/particles11.rttex", 15, 16, 3),
    ("game/particles11.rttex", 15, 16, 4),
];
/// In their own colours and as strong as the picture itself.
const IN_COLOUR: &[Cells] = &[
    ("game/particles_large5.rttex", 10, 11, 3),
    ("game/particles11.rttex", 16, 16, 1),
    ("game/particles11.rttex", 16, 16, 2),
    ("game/particles11.rttex", 16, 16, 3),
    ("game/particles11.rttex", 16, 16, 4),
    ("game/player_cosmetics2.rttex", 26, 26, 12),
    ("game/player_cosmetics2.rttex", 19, 19, 15),
    ("game/player_cosmetics2.rttex", 10, 10, 25),
    ("game/player_cosmetics3.rttex", 16, 16, 3),
];

fn among(list: &[Cells], asset: &str, cell: [u32; 2]) -> bool {
    list.iter().any(|&(sheet, first, last, row)| row == cell[1] && (first..=last).contains(&cell[0]) && sheet == asset)
}

/// Puts the layers of a shadow right. `strength` is the opacity the shadow is drawn with.
pub(crate) fn settle(layers: &mut Vec<Layer>, strength: u8) {
    layers.retain(|l| !among(LEFT_OUT, l.asset, l.cell));
    for l in layers {
        if among(IN_PLACE, l.asset, l.cell) {
            l.anchor = [l.anchor[0] + 4., l.anchor[1] - 4.];
        }
        if among(IN_COLOUR, l.asset, l.cell) {
            let own = (u32::from(l.tint[3]) * 255).div_ceil(u32::from(strength.max(1)));
            l.tint = [255, 255, 255, own.min(255) as u8];
        }
    }
}

#[cfg(test)]
#[path = "shadow_tests.rs"]
mod tests;
