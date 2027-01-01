// SPDX-License-Identifier: MIT
//! Jankom Pog's Multi-Mitt shoots its fist along a wire at the target and back, twice a second.
//! `JankomMultiMittRenderObject::RenderFistPunch`, 5.63 `140216940`; for the changed wearer
//! `RenderBehind` `140212090`. Nothing was compared with the running game.
use crate::{
    avatar::Player,
    clothing::{
        effects::{Figure, Sprite, pulse},
        hands::OWN,
    },
    punch_effects::{Body, bearing},
};

pub const MITT: u16 = 12020;
pub const SHEET: &str = "game/particles9.rttex";
/// Milliseconds until the changed wearer's arm is out (0.9 of 200).
const READY: f32 = 180.;

/// The wire, then the fist. `changed` is for the wearer who has become Jankom.
pub fn layers(player: &Player, changed: bool, fig: Figure) -> Vec<Sprite<'static>> {
    let ghost = player.state[0] & 1 << 16 != 0;
    let action = player.pose.interaction.as_ref().filter(|a| !a.build && a.weapon.kind == OWN && !ghost);
    let Some(action) = action.filter(|a| player.looks()[5] == MITT && (!changed || a.elapsed * 1000. >= READY)) else {
        return Vec::new();
    };
    let body = Body::of(player);
    let [sx, sy] = body.scale;
    let [x, y] = match changed {
        true => [13. * sx, (if player.grounded { -19. } else { -22. }) * sy],
        false => [-7. * sx, -12. * sy],
    };
    let start = [x * body.dir, y];
    let goal = [action.target[0] - body.middle - start[0], action.target[1] - body.bottom - start[1]];
    let length = goal[0].hypot(goal[1]);
    if length < 0.001 {
        return Vec::new();
    }
    let way = 0.5 - 0.5 * pulse(fig.ms, 500);
    let to = |from: f32, until: f32| from + (until - from) * way;
    let [nx, ny] = goal.map(|v| v / length);
    let stretch = to(0.5, length / 32. - 0.3);
    let gone = to(8., length - 16.);
    let angle = bearing([0.; 2], goal);
    // Both hang on their left edge, which is half a picture before the middle.
    let place = |along: f32| [fig.center + start[0] + nx * along, fig.bottom + start[1] - 2. * sy + ny * along];
    let one = |cell, along, scale| Sprite { scale, angle, ..Sprite::new(SHEET, cell, place(along), 1, fig.tint) };
    let wire = one([30, 19], 16. * stretch, [stretch, sx]);
    let fist = one([31, 19], gone + 16. * sx, [sx, sy]);
    // Upside down for who faces left: mirrored and turned half around.
    let over = if player.facing_left { 180. } else { 0. };
    vec![wire, Sprite { flipped: player.facing_left, angle: angle + over, ..fist }]
}

#[cfg(test)]
#[path = "mitt_tests.rs"]
mod tests;
