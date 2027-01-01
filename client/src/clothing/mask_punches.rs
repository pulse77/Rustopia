// SPDX-License-Identifier: MIT
//! Emitters that follow a wearer for as long as the punch lasts: the Eye of Balor (11720),
//! Neurovision (11882, 11884), the Crimson Thief Mask (13116) and the Scorched Wings (13968).
//! And the leap of the Mystic Wolves (11704, 11706). `clothing::punches` calls all but the leap.
//!
//! Read in 5.63: the Eye's offset, Shirt case and calls (`140311630`), the place of the drones
//! (`141a5c3b8`) and of the thief's muzzle (`141a5c340`). The rest is 5.43 only, unverified in
//! 5.63. Left out: the special place on a chair, the drones' slow bobbing, and the glowing ball
//! that takes the place of the drones' hit on an empty tile. Nothing here was compared with the
//! running game.
use crate::{
    avatar::Player,
    emotes::Rand,
    particle_v2::{
        Emit, ParticleSettings, Recipe,
        settings::{ADDITIVE, Secondary},
    },
    punch_effects::Body,
};
use std::sync::{Arc, LazyLock, Mutex};

const SHIRT: usize = 1;
const PANTS: usize = 2;
const SHOES: usize = 3;
const BACK: usize = 6;

pub const EYE_OF_BALOR: u16 = 11720;
pub const NEUROVISION: u16 = 11882;
pub const NEUROVISION_DARK: u16 = 11884;
pub const CRIMSON_MASK: u16 = 13116;
const SCORCHED_WINGS: u16 = 13968;
const WOLVES: [u16; 2] = [11704, 11706];

/// `PUNCH_TYPE_FALL_WINGS`, and the type of the wolves' class.
const FALL_WINGS: u8 = 230;
const WOLF: u8 = 243;
const STEALTH_DEVICE: u16 = 10048;
/// Shoes that lift the face of their wearer.
const BUMBLE_BOT: u16 = 7384;

/// `dronesOffset`: the five drones around the head.
const DRONES: [[f32; 2]; 5] = [[0., -32.], [-30., -12.], [30., -12.], [-30., 12.], [30., 12.]];

/// The emitters held during a punch at `target`, with a number each.
pub fn held(player: &Player, item: u16, target: [f32; 2]) -> Vec<(u32, Emit)> {
    let (body, [sx, sy]) = (Body::of(player), crate::clothing::area_items::scale(player));
    let aimed = |kind, at| Emit { angle: body.dir, target, ..Emit::new(kind, at) };
    let all = match item {
        // UpdateParticles 140311630: the laser, and the sparks four pixels ahead of it.
        EYE_OF_BALOR => {
            let raised = if player.looks()[SHIRT] == 0x6f4 { [13., -26.] } else { [0.; 2] };
            let at = body.at(raised[0] * sx, raised[1] * sy);
            let laser = Emit { offset: [0., -24. * sy], ..aimed(0x474, at) };
            vec![laser, Emit { kind: 0x475, offset: [4. * body.dir, -24. * sy], ..laser }]
        }
        NEUROVISION | NEUROVISION_DARK => drones(player, item, target),
        CRIMSON_MASK if player.pet.item != 0 => vec![Emit { target: [0.; 2], ..aimed(0x60d, thief(player)) }],
        _ => Vec::new(),
    };
    (0..).zip(all).collect()
}

fn drones(player: &Player, item: u16, target: [f32; 2]) -> Vec<Emit> {
    let (body, [sx, sy]) = (Body::of(player), crate::clothing::area_items::scale(player));
    let [laser, boom] = if item == NEUROVISION { [[5, 22], [14, 4]] } else { [[15, 22], [15, 4]] };
    let shrunk = player.state[1] & 1 << 10 != 0;
    let around = if shrunk { [sx, sy] } else { [1.; 2] };
    let lifted = if player.looks()[SHOES] == BUMBLE_BOT { -6. } else { 0. };
    let feet = body.at(0., 0.);
    // The mouth of a drone is on the side of the target.
    let side = if target[0] < feet[0] { -1. } else { 1. };
    let mut all: Vec<_> = DRONES
        .iter()
        .map(|drone| {
            let x = feet[0] + drone[0] * around[0] + side * 3. * sx;
            let y = feet[1] + (-20. + lifted) * sy + drone[1] * around[1] - 3. * sy;
            Emit { target, frames: Some(laser), ..Emit::new(0x4bf, [x, y]) }
        })
        .collect();
    // `m_isPunching`: only at the first of a row of punches.
    let offset = [0., -20. * sy];
    all.push(Emit { offset, angle: body.dir, frames: Some(boom), runs_on: true, ..Emit::new(0x4c0, feet) });
    all
}
/// What each punch of the drones ends in: a ball that glows over an empty tile, or a hit.
pub(super) fn drones_hit(player: &Player, item: u16, target: [f32; 2]) -> Emit {
    let column = if item == NEUROVISION { 6 } else { 16 };
    let (kind, row) = if player.clothing_punches.weapons.solid() { (0x4c1, 22) } else { (0x4c2, 23) };
    Emit { target, frames: Some([column, row]), ..Emit::new(kind, target) }
}

/// `punchRoot` of the little thief who follows the wearer of the mask.
pub fn thief(player: &Player) -> [f32; 2] {
    let ([sx, sy], pet) = (crate::clothing::area_items::scale(player), &player.pet);
    let side = if pet.left { -1. } else { 1. };
    [pet.pos[0] + side * 28. * sx, pet.pos[1] - 16. - 7. * sy]
}

/// What the wings throw at the target (`AddClothingParticles` 1406eee60, callback 140743f10).
pub fn wings(player: &Player, target: [f32; 2]) -> Option<(u32, Arc<Recipe>, Emit)> {
    let looks = player.looks();
    if looks[BACK] != SCORCHED_WINGS
        || player.extra.punch_type != FALL_WINGS
        || player.state[0] & 0x10000 != 0
        || crate::body_effects::fighter(player)
    {
        return None;
    }
    static FIRE: LazyLock<Arc<Recipe>> = LazyLock::new(|| Arc::new(fire()));
    let sy = crate::clothing::area_items::scale(player)[1];
    let above = if looks[SHIRT] == STEALTH_DEVICE { 16. } else { 24. };
    let emit = Emit { offset: [0., -above * sy], target, ..Emit::new(0x6d3, Body::of(player).at(0., 0.)) };
    Some((u32::from(SCORCHED_WINGS) * 16, FIRE.clone(), emit))
}
/// One flame every two seconds, from either wing.
fn fire() -> Recipe {
    // The particle does not see its emitter, which runs just before it.
    let seen = Arc::new(Mutex::new(([0.; 2], [1.; 2])));
    let noted = seen.clone();
    Recipe {
        emitter: Box::new(move |vars, _| {
            (vars.particles_to_emit, vars.particles_per_emission, vars.emission_interval) = (1, 1, 2.);
            if let Ok(mut seen) = noted.lock() {
                *seen = (vars.particle_target, vars.scale_modifier);
            }
        }),
        particle: Box::new(move |p, _, rand| {
            if let Ok((target, scale)) = seen.lock().map(|s| *s) {
                flame(p, target, scale, rand);
            }
        }),
        ..Recipe::new(0x6d3)
    }
}
fn flame(p: &mut ParticleSettings, target: [f32; 2], [sx, sy]: [f32; 2], rand: &mut Rand) {
    (p.texture, p.anim_frames) = (Some("game/particles11.rttex".into()), vec![[16, 5], [17, 5]]);
    (p.anim_frame_interval, p.anim_loop) = (0.1, true);
    (p.initial_scale, p.final_scale, p.interpolate_scale) = ([0.1; 2], [1.5; 2], true);
    // The original's wing depends on the millisecond, and its range for the height is upside
    // down, which gives -6 to 7.
    let wing = if rand.int(0, 2) == 0 { 20. } else { -20. };
    p.world_pos[0] += wing * sx;
    p.world_pos[1] += (rand.int(0, 14) - 6) as f32 * sy;
    let way = [target[0] - p.world_pos[0], target[1] - p.world_pos[1]];
    let reach = way[0].hypot(way[1]).max(1.);
    p.initial_velocity = way.map(|v| v / reach * 500.);
    p.life_time = reach / 500.;
    p.target_pos = [target[0], target[1] + rand.float(0., 8.)];
    p.blending_mode = ADDITIVE;
    p.secondary =
        Secondary { used: true, at_end: true, kind: 0x6d4, target_pos: Some(p.world_pos), ..Secondary::default() };
}

/// The leap of a Mystic Wolf at the target of its owner's punch.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wolf {
    /// How far it has come, 0 to 1; it takes 0.2 s each way.
    pub(crate) way: f32,
    goal: [f32; 2],
    clock: f32,
    /// The punch still lasts.
    out: bool,
    /// How far from its usual place the wolf is to be drawn.
    pub offset: [f32; 2],
}

impl Wolf {
    /// It is at the target.
    pub(crate) fn fights(&self) -> bool {
        self.out && self.way >= 1.
    }
}

/// Moves the wolf for one frame, and holds the sparkles that go with it. Its picture belongs to
/// `pets`. A second punch does not start the leap again, as it does in the original.
pub fn leap(player: &mut Player, dt: f32) {
    let item = player.looks()[PANTS];
    let mut wolf = player.clothing_punches.wolf;
    if !WOLVES.contains(&item) || player.pet.item != item || !dt.is_finite() {
        player.clothing_punches.wolf = Wolf::default();
        return;
    }
    let goal = player.pose.interaction.as_ref().filter(|a| !a.build && a.weapon.fired == WOLF).map(|a| a.target);
    if let Some(goal) = goal {
        wolf.goal = goal;
    }
    wolf.out = goal.is_some();
    let step = if wolf.out { dt } else { -dt };
    wolf.way = (wolf.way + step / 0.2).clamp(0., 1.);
    wolf.clock = if wolf.way > 0. { wolf.clock + dt } else { 0. };
    let home = [player.pet.pos[0], player.pet.pos[1] - 32.];
    let to = [wolf.goal[0], wolf.goal[1] - 16.];
    wolf.offset = [0, 1].map(|i| (to[i] - home[i]) * wolf.way);
    player.clothing_punches.wolf = wolf;
    if wolf.way > 0. && !player.invisible {
        let side = if player.pet.left { -1. } else { 1. };
        let emit = Emit {
            offset: [0., 16.],
            angle: (wolf.clock * 500.) % 360. * side,
            variant: i32::from(item == WOLVES[1]),
            ..Emit::new(0x485, [home[0] + wolf.offset[0], home[1] + wolf.offset[1]])
        };
        let emit = crate::clothing::punches::finish(player, emit);
        player.v2.hold(u32::from(item) * 16 + 1, emit);
    }
}

#[cfg(test)]
#[path = "mask_punches_tests.rs"]
mod tests;
