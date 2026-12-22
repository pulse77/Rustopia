// SPDX-License-Identifier: MIT
//! What an avatar leaves behind when it dies and comes back: the ghost, the bats, flames and
//! wisps of certain backs and hats, the Radiant Doomstaff that swallows its bearer, and the
//! sounds of the gauntlets. Also the two back items that have a sound of their own in the air.
//!
//! All of it depends on what the victim wears; the killer and the packet play no part.
//!
//! 5.63: `AvatarRenderData::OnKilled` 1403c3840, `OnRespawned` 1403d9500 with its burst in
//! `OnUpdate` 1403da160, `CheckUpdateDead` 1403f86f0, `IsGauntletDeath` 1403f8e10, the doomstaff
//! death 1403e43b0 and its picture 140120740, the gauntlets' sounds 1401ff550 and 140204090,
//! the hidden bodies in `AvatarRenderer::Render` (140402eb9), and the wing sounds 1403b87b0 and
//! 1403b8bd0. Ids, counts, angles and times were read there. Statements marked 5.43 were not
//! checked in the 5.63 code, and nothing here was compared with the running game.
//!
//! Not drawn, because they are emitters of the later particle system: the gauntlets' bursts, the
//! deaths of items 5278 and 7392, the doomstaff's sparks, and the feathers of wings 7734 and 7834.
use crate::{
    avatar::Player,
    clothing_effects::{BACK_ACTIVE, Figure, Spawn, Sprite},
    emotes::Rand,
    particles::Add,
};

const HAT: usize = 0;
const SHOES: usize = 3;
const HAND: usize = 5;
const BACK: usize = 6;
const CHEST: usize = 8;

const PHOENIX_CROWN: u16 = 4820;
const DOOMSTAFF: u16 = 9410;
const DOOMSTAFF_SHEET: &str = "game/player_longhanditem2.rttex";
const VANISHING_SHOES: u16 = 7762;
const ROBOTIC_WINGS: u16 = 7582;
const DRAGON_KNIGHT_WINGS: u16 = 7734;
/// Movement flag of a jump in mid-air, see `swimming::air_jump_flags`.
const DOUBLE_JUMP: u32 = 0x400_0000;
/// How long the death lasts, in seconds.
const DEATH: f32 = 2.5;

// Particle types.
const SMOKE: i32 = 1;
const ANGEL: i32 = 3;
const FLAME: i32 = 0x2b;
const BAT: i32 = 0x33;
const GHOST: i32 = 0x6a;
const BLACK_HOLE: i32 = 0x6c;
const ETHERBOARD: i32 = 0x135;
const CURSED_SPIRIT: i32 = 0x152;

/// The Radiant Doomstaff draws its bearer in.
#[derive(Clone, Debug)]
pub struct Doomstaff {
    pub offset: [f32; 2],
    /// The drawn scale, about the feet.
    pub scale: [f32; 2],
    wanted: f32,
    time: f32,
}
impl Default for Doomstaff {
    fn default() -> Self {
        Self { offset: [0.; 2], scale: [1.; 2], wanted: 1., time: 0. }
    }
}
impl Doomstaff {
    /// The native code moves a fixed distance per frame; here a frame is a 60th of a second.
    fn update(&mut self, feet: [f32; 2], height: f32, left: bool, ms: u64, dt: f32) {
        self.time += dt;
        if self.time > DEATH {
            return;
        }
        let frames = dt * 60.;
        let at = [0, 1].map(|i| feet[i] + self.offset[i]);
        let staff = staff(feet, left);
        let mut target = [staff[0], staff[1] - height * 0.5 * (1. - self.scale[1])];
        if (target[0] - at[0]).hypot(target[1] - at[1]) < 10. {
            let (sin, cos) = ((ms % 360) as f32).to_radians().sin_cos();
            target = [target[0] + cos * 10., target[1] + sin * 10.];
        }
        for axis in 0..2 {
            let away = target[axis] - at[axis];
            if away.abs() >= 2. {
                self.offset[axis] += 1.5 * frames * away.signum();
            }
        }
        let wanted = self.wanted * if self.time <= 0.3 { 0.95f32 } else { 0.98 }.powf(frames);
        // The native test is on the length of the scale vector, whose halves are equal.
        if wanted * std::f32::consts::SQRT_2 > 0.5 {
            self.wanted = wanted;
        }
        for scale in &mut self.scale {
            *scale += (self.wanted - *scale).clamp(-2. * dt, 2. * dt);
        }
    }
    /// Where a layer anchored at `anchor` goes, for an avatar whose feet are drawn at `feet`.
    pub fn place(&self, anchor: [f32; 2], feet: [f32; 2]) -> [f32; 2] {
        [0, 1].map(|i| feet[i] + (anchor[i] - feet[i]) * self.scale[i] + self.offset[i])
    }
}

/// The middle of the staff that stands behind its dead bearer.
fn staff(feet: [f32; 2], left: bool) -> [f32; 2] {
    [feet[0] + if left { -2. } else { 2. }, feet[1] - 39.]
}

/// What this file remembers for one avatar.
#[derive(Clone, Debug, Default)]
pub struct State {
    /// The world has the weather of the Growganoth event (9). There every death looks the same:
    /// the arms spin, nothing is left behind and the body does not shrink. Set it before
    /// `update`, at least while the avatar is dead.
    pub maw: bool,
    dead: bool,
    doomstaff: Option<Doomstaff>,
    rand: Rand,
    spawns: Vec<Spawn>,
}
impl State {
    pub fn doomstaff(&self) -> Option<&Doomstaff> {
        self.doomstaff.as_ref()
    }
    /// Particles to add since the last call.
    pub fn take(&mut self) -> Vec<Spawn> {
        std::mem::take(&mut self.spawns)
    }

    fn put(&mut self, kind: i32, at: [f32; 2], angle: f32, value: f32) {
        self.spawns.push(Spawn { kind, at, add: Add { angle, value, ..Add::default() } });
    }
    /// `count` particles anywhere in the box, each flying its own way.
    fn scatter(&mut self, count: usize, kind: i32, area: Area, angles: [f32; 2], values: [f32; 2]) {
        for _ in 0..count {
            let value = self.rand.float(values[0], values[1]);
            let angle = self.rand.float(angles[0], angles[1]);
            let y = area.at[1] + self.rand.float(0., area.size[1]);
            let x = area.at[0] + self.rand.float(0., area.size[0]);
            self.put(kind, [x, y], angle, value);
        }
    }
    /// Sixteen flames and a puff of smoke.
    fn burst(&mut self, area: Area) {
        self.scatter(16, FLAME, area, [0., 360.], [20.; 2]);
        self.put(SMOKE, area.middle(), 0., 1.);
    }
}

/// The box the avatar collides with.
#[derive(Clone, Copy)]
struct Area {
    at: [f32; 2],
    size: [f32; 2],
}
impl Area {
    fn of(player: &Player) -> Self {
        Self { at: player.position, size: player.size }
    }
    fn middle(&self) -> [f32; 2] {
        [0, 1].map(|i| (self.at[i] + self.size[i] * 0.5).floor())
    }
}

/// The body keeps its size for the whole death: `avatar_styles` must not shrink it.
pub fn held(player: &Player) -> bool {
    player.dead && (player.deaths.maw || player.deaths.doomstaff.is_some())
}

/// Nothing of the dead avatar is drawn, because its item left something in its place.
pub fn hidden(player: &Player) -> bool {
    if !player.dead {
        return false;
    }
    let worn = player.looks();
    let gone = matches!(worn[BACK], 1166 | 1674 | 1970 | 2642 | 9114) || player.wardrobe.any("HideAvatarOnDeath");
    worn[HAT] == PHOENIX_CROWN || gone && !player.deaths.maw
}

/// The doomstaff behind its dead bearer. It is not pulled along, so it belongs below the layers
/// that were already placed. The staff floating in front is not drawn meanwhile, see `staff_away`.
pub fn behind(player: &Player, fig: Figure) -> Option<Sprite<'static>> {
    if !staff_away(player) || fig.shadow || hidden(player) {
        return None;
    }
    let left = player.facing_left;
    // Up and down through four cells, 25 ms a step; the outer two last longer.
    let cell = match fig.ms / 25 % 64 {
        0..5 | 27..32 => 2,
        5..27 => 3,
        32..37 | 59.. => 1,
        _ => 0,
    };
    Some(Sprite {
        asset: DOOMSTAFF_SHEET,
        cell: [cell, 5],
        size: [64, 32],
        anchor: staff([fig.center, fig.bottom], left),
        alignment: 1,
        scale: [1.; 2],
        tint: [255; 4],
        angle: if left { 90. } else { -90. },
        pivot: [0.; 2],
        flipped: left,
        additive: false,
    })
}

/// A dead bearer's doomstaff stands behind them instead of floating at their side.
pub fn staff_away(player: &Player) -> bool {
    player.dead && player.looks()[HAND] == DOOMSTAFF
}

/// One step of an avatar, before `avatar_styles` moves it. It notices by itself when the avatar
/// died or came back. `now_ms` is the game clock.
pub fn update(player: &mut Player, now_ms: u64, dt: f32) {
    if player.dead != player.deaths.dead {
        player.deaths.dead = player.dead;
        if player.dead {
            killed(player);
        } else {
            respawned(player);
        }
    }
    if !dt.is_finite() || dt <= 0. {
        return;
    }
    let feet = [player.position[0] + player.size[0] * 0.5, player.position[1] + player.size[1]];
    let (height, left) = (player.size[1], player.facing_left);
    if let Some(doomstaff) = &mut player.deaths.doomstaff {
        doomstaff.update(feet, height, left, now_ms, dt);
    }
}

fn killed(player: &mut Player) {
    player.deaths.doomstaff = None;
    if player.deaths.maw {
        return;
    }
    leave(player);
    if matches!(player.looks()[HAND], 6874 | 6876 | 6878) {
        player.sound("audio/gauntlet_death.wav");
    }
}

/// What stays where the avatar died. The first item that has something of its own decides.
fn leave(player: &mut Player) {
    let worn = player.looks();
    let area = Area::of(player);
    let middle = area.middle();
    // `m_bNoParticles`; 5.43 sets it for an avatar disguised as a block.
    let quiet = player.extra.disguise != 0;
    let special = player.body.airlock().is_some()
        || (6874..=6878).contains(&worn[HAND])
        || worn[SHOES] == VANISHING_SHOES
        || player.extra.death_anim as i32 > 0;
    let angel_hidden = player.wardrobe.any("HideAngelOnDeath");
    let state = &mut player.deaths;
    if !quiet {
        match (worn[BACK], worn[HAT], worn[HAND]) {
            (back @ (1166 | 3112), ..) => {
                let pale = f32::from(u8::from(back == 3112));
                state.scatter(16, BAT, area, [135., 405.], [pale; 2]);
                return state.put(SMOKE, middle, 0., 1.);
            }
            (1674 | 3104, ..) | (_, PHOENIX_CROWN, _) => {
                state.burst(area);
                if worn[HAT] == PHOENIX_CROWN {
                    state.put(2, middle, 1., 1.);
                }
                return;
            }
            (1970 | 9114, ..) => return state.put(BLACK_HOLE, middle, 0., 0.),
            // Only an emitter of the later particle system.
            (_, _, 7392) => return,
            (1934, ..) => return state.scatter(8, 0x63, area, [0., 360.], [20.; 2]),
            (1936, ..) => return state.scatter(8, 0x64, area, [0., 360.], [50., 150.]),
            (2642, ..) => return state.put(BLACK_HOLE, middle, 0., 0.),
            _ => {}
        }
    }
    // Hat 5278 too has only an emitter of the later system.
    if worn[HAT] == 5278 || special {
        return;
    }
    if worn[HAND] == DOOMSTAFF {
        state.doomstaff = Some(Doomstaff::default());
        return;
    }
    if quiet {
        return;
    }
    if worn[SHOES] == 8834 {
        return state.scatter(10, ETHERBOARD, area, [0., 360.], [20.; 2]);
    }
    let kind = match worn[CHEST] {
        9008 | 9010 | 9012 | 9014 => CURSED_SPIRIT,
        _ if angel_hidden => return,
        3106 => GHOST,
        _ => ANGEL,
    };
    state.put(kind, middle, 0., 0.);
}

fn respawned(player: &mut Player) {
    let worn = player.looks();
    let area = Area::of(player);
    player.deaths.maw = false;
    player.deaths.doomstaff = None;
    if worn[HAT] == PHOENIX_CROWN {
        player.deaths.burst(area);
    }
    // 6874 and 6876 sound only when they die.
    if worn[HAND] == 6878 {
        player.sound("audio/gauntlet_spawn.wav");
    }
}

/// The sound of an accepted jump that comes on top of the ordinary one. `flags` are the movement
/// flags the jumper shows to others: `BACK_ACTIVE` for an active back item, and the double jump.
pub fn jumped(player: &mut Player, flags: u32) {
    match player.looks()[BACK] {
        ROBOTIC_WINGS if flags & BACK_ACTIVE != 0 => player.sound("audio/metalwingz.wav"),
        DRAGON_KNIGHT_WINGS if flags & DOUBLE_JUMP != 0 => player.sound("audio/wing_flap.wav"),
        _ => {}
    }
}

#[cfg(test)]
#[path = "special_deaths_tests.rs"]
mod tests;
