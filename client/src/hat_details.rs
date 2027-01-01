// SPDX-License-Identifier: MIT
//! What swings at three hats, the arm that five held items keep raised, and how seven instruments
//! are held.
//!
//! 5.63: the angles `1403db034`-`1403db33d` (`AvatarRenderData::Update`), the pictures
//! `1404170ac`-`1404172ed` (`AvatarRenderer::RenderHat`; the carrot read in 5.43 `140a86df0`), the
//! arm `1404111d3` (`RenderFrontArm`).
use crate::{
    avatar::Player,
    avatar_animation::{AnimationState, approach_angle},
    clothing::effects::{Figure, Sprite},
    emotes::Emote,
    items::ItemInfo,
};

const HAT: usize = 0;
const HAND: usize = 5;
/// The second id of the Pinata Hat family is Unlucky Pinata Hat.
const PINATA_HATS: [u16; 2] = [0x620, 0xa22];
const COMET_BEANIE: u16 = 2044;
const CARROT_ON_A_STICK: u16 = 9454;
const POMS: &str = "game/pom.rttex";
const CARROT: &str = "game/particles4.rttex";
pub const ASSETS: [&str; 2] = [POMS, CARROT];

/// `m_pomAngle`, `m_carrotAngle` and what the second one is made of.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hanging {
    pom: f32,
    carrot: f32,
    jump: f32,
    /// When the wearer started to walk, a second early.
    swings_since: Option<u64>,
}

/// Captain's Log, Loot Detector, Flower Pot, Magic Stones and Delicate Desk Lamp are held out in
/// front: every drawn frame puts the arm there and the pose turns it away again.
pub fn holds_out(hand: u16) -> bool {
    matches!(hand, 9092 | 9096 | 9238 | 9356 | 13110)
}

/// Before the pose moves the arms.
pub fn before_pose(player: &mut Player) {
    if holds_out(player.looks()[HAND]) && !player.invisible {
        player.pose.angles[1] = 270.;
    }
    // `14041226e`, `1404112e6`: somebody who sits lowers an instrument, except to cheer.
    if is_instrument(player.looks()[HAND]) && player.extra.seat.sitting && player.pose.emote() != Some(Emote::Cheer) {
        player.pose.angles[1] = 330.;
    }
}

const LYRE: u16 = 7246;
const BAGPIPES: u16 = 7996;
fn is_instrument(id: u16) -> bool {
    matches!(id, 1570 | 1710 | 1712 | 6044 | LYRE | 10526 | BAGPIPES)
}
/// Where an instrument hangs (its upper middle) and how it is turned: 5.63 RenderFrontArm
/// `14041222e`-`140412482` and, for the bagpipes, `1404112a7`-`140411399`. `root` is the shoulder
/// of the front arm, 14 px above `bottom`, `angle` how the arm is turned on the screen.
pub fn instrument(player: &Player, root: [f32; 2], bottom: f32, angle: f32) -> Option<([f32; 2], f32)> {
    let id = player.looks()[HAND];
    let side = if player.facing_left { -1. } else { 1. };
    if id == BAGPIPES {
        let center = root[0] + 7. * side;
        return Some(([center - 3. * side, bottom - 20.], 0.));
    }
    if !is_instrument(id) {
        return None;
    }
    let dances = matches!(
        player.pose.emote(),
        Some(Emote::Dance | Emote::Dab | Emote::Floss | Emote::March | Emote::Dance3)
    );
    let (y, angle) = match id {
        LYRE if dances => (-2., 260. * side),
        _ if dances => (-12., 330. * side),
        // The Electric Guitar of a tall avatar is held higher.
        10526 if player.pose.height > 1. => (-12. - 5., angle),
        _ => (-12., angle),
    };
    let ahead = angle.to_radians();
    Some(([root[0] + ahead.cos() * 6. * side, bottom + y + ahead.sin() * 6. * side], angle))
}

/// Once a frame, after the movement and the pose.
pub fn update(player: &mut Player, dt: f32) {
    let dt = dt.max(0.);
    let [vx, vy] = if player.dead { [0.; 2] } else { player.velocity };
    let (now, state) = (player.pose.clock, player.pose.state);
    let mut h = player.hanging;
    let dances = matches!(
        player.pose.emote(),
        Some(Emote::Dance | Emote::Floss | Emote::March | Emote::Dance3 | Emote::Cheer)
    );
    if dances {
        let to = (player.pose.timer * 720.).rem_euclid(360.);
        approach_angle(&mut h.pom, to, dt * 300.);
        approach_angle(&mut h.carrot, to, dt * 300.);
    } else {
        let mut swing = 0.;
        if vx != 0. {
            if vx < 0. {
                approach_angle(&mut h.pom, 270., 10.);
            } else {
                approach_angle(&mut h.pom, 90., vx * dt * 3.);
            }
            let since = *h.swings_since.get_or_insert(now.saturating_sub(1000));
            let turn = (now.saturating_sub(since) % 1000) as f32 / 1000.;
            swing = (turn * std::f32::consts::TAU).sin() * -20.;
        }
        if vy != 0. {
            let to = if vy < 0. { 0. } else { 180. };
            approach_angle(&mut h.pom, to, vy.abs() * dt * 6.);
            approach_angle(&mut h.jump, to, vy.abs() * dt * 6.);
        }
        approach_angle(&mut h.jump, 0., dt * 300.);
        h.carrot = swing + h.jump;
        let moves = player.pose.interaction.is_none() && matches!(state, AnimationState::Walk | AnimationState::Air);
        if !moves {
            approach_angle(&mut h.carrot, 0., dt * 100.);
            h.swings_since = None;
        }
        approach_angle(&mut h.pom, 0., dt * 300.);
    }
    player.hanging = h;
}

/// How far ahead the hat sits, and the cells it is after its own.
pub fn hat(player: &Player) -> (f32, u32) {
    let ahead = if player.looks()[HAT] == CARROT_ON_A_STICK { 8. } else { 0. };
    match player.looks()[HAT] {
        // `140416bc5`: the other side of Tragicomic Mask and Jack's Hat.
        7126 | 7256 => (ahead, u32::from(!player.facing_left)),
        // `140416be3`: the eyes of Possessed Witch Hat blink with the wearer's.
        2418 => (ahead, u32::from(player.pose.body_frame == 0 && player.pose.blink >= 1.)),
        _ => (ahead, 0),
    }
}

/// The carrot goes behind the hat.
pub fn behind_hat(player: &Player, fig: Figure) -> Option<Sprite<'static>> {
    let side = if player.facing_left { -1. } else { 1. };
    (player.looks()[HAT] == CARROT_ON_A_STICK).then(|| Sprite {
        angle: player.hanging.carrot,
        flipped: player.facing_left,
        ..Sprite::new(CARROT, [10, 14], [fig.center + 23. * side, fig.bottom - 40.], 5, fig.tint)
    })
}

/// What hangs at the hat drawn at `anchor`, over it.
pub fn over_hat<'a>(player: &Player, item: &'a ItemInfo, fig: Figure, anchor: [f32; 2]) -> Vec<Sprite<'a>> {
    let id = player.looks()[HAT];
    if PINATA_HATS.contains(&id) {
        return (0..6)
            .map(|i| {
                let x = i as f32 * 5. - 12.;
                let x = if player.facing_left { fig.center + 1. - x } else { fig.center + x };
                Sprite {
                    size: [4, 8],
                    angle: player.hanging.pom,
                    ..Sprite::new(POMS, [i % 5, 0], [x, fig.bottom - 30.], 5, fig.tint)
                }
            })
            .collect();
    }
    if id != COMET_BEANIE {
        return Vec::new();
    }
    let Ok(sheet) = std::str::from_utf8(&item.texture) else { return Vec::new() };
    let turn = (fig.ms % 3000) as f32 / 3000. * std::f32::consts::TAU;
    let cell = [u32::from(item.texture_x) + 1, u32::from(item.texture_y)];
    vec![Sprite {
        angle: turn.sin() * 30.,
        pivot: [0., -24.],
        flipped: player.facing_left,
        ..Sprite::new(sheet, cell, anchor, 2, fig.tint)
    }]
}

#[cfg(test)]
#[path = "hat_details_tests.rs"]
mod tests;
