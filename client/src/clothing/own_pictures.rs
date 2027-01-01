// SPDX-License-Identifier: MIT
//! Pictures of worn items whose 5.63 class draws more than the ordinary one: lights that come and
//! go, hoods that fall back, wings with a colour that wanders. Read in the named 5.43 classes.
//!
//! Found again in 5.63: the cells of the Volcanic Pauldrons (`140059440`), the back piece of the
//! Mantle of Chang'e (`1401894d0`), the places of the Showman's
//! Mantle (`1400b2a00`), the fading second cell of the season crowns (`1402fc7c0`) and of the
//! Diamond Warrior Pauldrons (`1402f24a0`), the flames in the Flare Fedora (`1402fc470`), the height
//! of the Crown of S'mores (`1402fb3f0`), the blocks that charge Static Hair (`14047c3e3`), the
//! panda's cells (`1401a5910`) and the colours of the Aurora Wings (`14010de2c`, `1402ddebb`). The
//! rest is 5.43 only. Nothing was compared with the running game.
use crate::{
    avatar::Player,
    avatar_animation::AnimationState,
    avatar_render::color,
    clothing::{
        effects::{Figure, Motion, Sprite, pulse},
        timed::Pen,
    },
    emotes::Rand,
    particle_v2::{Emit, Recipe},
    punch_effects::Body,
    world::World,
};
use std::sync::Arc;

const STATIC_HAIR: u16 = 5266;
const BRAWLER_HAIR: u16 = 9462;
const PONYTAIL: u16 = 9464;
const AURORA_WINGS: u16 = 6144;
const DARK_WINGS: u16 = 7104;
const ROBOTIC_WINGS: u16 = 7582;
const SQUIRREL: u16 = 6754;
const TUNIC: u16 = 6892;
const HOOD: u16 = 7080;
const HOOD_2: u16 = 7560;
const TEA_BASKET: u16 = 8908;
const LEOPARD_SHAWL: u16 = 10438;
const FINGER_GUN: u16 = 11162;
const DIAMOND_PAULDRONS: u16 = 11470;
const NORTHERN_LIGHTS: u16 = 11480;
const PANDA_MASK: u16 = 13192;
const PANDA_ONESIE: u16 = 13194;
const SHOWMAN: u16 = 13394;
const VOLCANIC: u16 = 13428;
const VOLCANIC_BLUE: u16 = 13430;
const FEDORA: u16 = 13682;
const MANTLE: u16 = 13830;
const SMORES: u16 = 14078;
/// Who wears it is not seen wearing anything else.
const ASTRAL: u16 = 14146;
const ROYAL_ASTRAL: u16 = 14148;
const STEALTH_DEVICE: u16 = 10048;
const DOOM_STAFF: u16 = 9410;

const COSMETICS1: &str = "game/player_cosmetics1.rttex";
const COSMETICS2: &str = "game/player_cosmetics2.rttex";
const COSMETICS3: &str = "game/player_cosmetics3.rttex";
const HAIR3: &str = "game/player_hair3.rttex";
const HAIR4: &str = "game/player_hair4.rttex";
const SHIRT4: &str = "game/player_shirt4.rttex";
const PARTICLES6: &str = "game/particles6.rttex";
const PARTICLES9: &str = "game/particles9.rttex";
const PARTICLES8: &str = "game/particles8.rttex";
const PARTICLES11: &str = "game/particles11.rttex";
const LARGE12: &str = "game/particles_large12.rttex";
const LARGE9: &str = "game/particles_large9.rttex";
const AURORA: &str = "game/gd_wn.rttex";
const DARK_AURORA: &str = "game/ev_aw.rttex";
const ROBOTIC: &str = "game/gd_tic.rttex";
const TAIL: &str = "game/gd_tl.rttex";
const GOLD_BOARD: u16 = 13334;
const BLACK_BOARD: u16 = 14024;
const PARTICLES_BOARD: &str = "game/player_feet16_icon.rttex";
const PUNCHING_HAIR: &str = "game/io_phari.rttex";

/// The sheets item `id` needs; empty for items this file does not draw.
pub fn sheets(id: u16) -> &'static [&'static str] {
    match id {
        STATIC_HAIR => &[HAIR3],
        BRAWLER_HAIR | PONYTAIL => &[PUNCHING_HAIR],
        AURORA_WINGS => &[AURORA],
        DARK_WINGS => &[DARK_AURORA],
        ROBOTIC_WINGS => &[ROBOTIC],
        SQUIRREL => &[TAIL],
        TUNIC => &[SHIRT4],
        HOOD => &[HAIR4],
        TEA_BASKET | LEOPARD_SHAWL => &[COSMETICS1],
        HOOD_2 | DIAMOND_PAULDRONS | 11820 | 11822 | 11824 | 11826 => &[COSMETICS2],
        FINGER_GUN => &[PARTICLES8],
        PANDA_ONESIE => &[LARGE9],
        SHOWMAN => &[COSMETICS2, LARGE9],
        ROLLERS => &[PARTICLES6],
        BLACK_ROLLERS => &[PARTICLES9],
        BOOSTED_BOOTS => &[PARTICLES10],
        VOLCANIC | VOLCANIC_BLUE | MANTLE | SMORES => &[COSMETICS3],
        FEDORA => &[COSMETICS3, PARTICLES11],
        ASTRAL | ROYAL_ASTRAL => &[COSMETICS3, PARTICLES11, LARGE12],
        GOLD_BOARD | BLACK_BOARD => &[PARTICLES_BOARD],
        _ => &[],
    }
}
/// Whether the ordinary picture is left out. Two of them only add to it, and the Northern Lights
/// are particles and nothing else.
pub fn replaces(id: u16) -> bool {
    id == NORTHERN_LIGHTS || !matches!(id, FINGER_GUN | PANDA_ONESIE | ROLLERS | BLACK_ROLLERS | BOOSTED_BOOTS | GOLD_BOARD | BLACK_BOARD) && !sheets(id).is_empty()
}
/// Shoes whose class keeps to one cell although items.dat says they have two.
pub fn one_cell(id: u16) -> bool {
    matches!(id, WIDE_SHOES | HIP_HOPS)
}
const WIDE_SHOES: u16 = 11708;
const HIP_HOPS: u16 = 11784;
/// Rollers turn only while their wearer walks (5.43 `RadicalRollerRidersRenderObject::RenderShoes`).
pub fn rests(player: &Player) -> bool {
    matches!(player.looks()[3], ROLLERS | BLACK_ROLLERS) && player.pose.state != AnimationState::Walk
}
/// The light under one foot of a skater who dances, `DrawRollerLight`; `fig.bottom` is where that
/// foot stands. The cells are from 5.63, `14010c630` and `140343f20`.
pub fn roller_light(player: &Player, fig: Figure, second: bool) -> Option<Sprite<'static>> {
    let (sheet, cells) = match player.looks()[3] {
        ROLLERS => (PARTICLES6, ROLLER_CELLS),
        BLACK_ROLLERS => (PARTICLES9, BLACK_ROLLER_CELLS),
        _ => return None,
    };
    if !Motion::of(player).dancing || fig.shadow || fig.tint[..3] == [0; 3] {
        return None;
    }
    let side = if player.facing_left != second { -4. } else { 4. };
    let at = [fig.center + side, fig.bottom + 10.];
    let cell = cells[(fig.ms / 150 % 3) as usize];
    let light = Sprite::new(sheet, cell, at, 2, [255; 4]);
    Some(Sprite { flipped: player.facing_left, additive: true, ..light })
}
const BOOSTED_BOOTS: u16 = 13104;
const PARTICLES10: &str = "game/particles10.rttex";
/// The flame under one of the Boosted Boots, drawn before that boot
/// (`BoostedBootsRenderObject::RenderShoes`, 5.63 `14036b670`).
pub fn thruster(player: &Player, fig: Figure, second: bool) -> Option<Sprite<'static>> {
    let burns = player.looks()[3] == BOOSTED_BOOTS && !fig.shadow && player.clothing_punches.late.thrusts();
    burns.then(|| {
        let side = if player.facing_left != second { -6. } else { 6. };
        let cell = [26 + (fig.ms / 50 % 5) as u32, 10];
        let flame = Sprite::new(PARTICLES10, cell, [fig.center + side, fig.bottom - 1.], 5, fig.tint);
        Sprite { flipped: player.facing_left, ..flame }
    })
}
const ROLLERS: u16 = 10492;
const BLACK_ROLLERS: u16 = 11382;
const ROLLER_CELLS: [[u32; 2]; 3] = [[4, 11], [5, 11], [6, 11]];
const BLACK_ROLLER_CELLS: [[u32; 2]; 3] = [[7, 4], [8, 4], [9, 4]];
/// How far ahead of the feet shoes are drawn.
pub fn shoes_ahead(player: &Player) -> f32 {
    match (player.looks()[3], player.facing_left) {
        (HIP_HOPS, true) => -2.,
        (HIP_HOPS, false) => 2.,
        _ => 0.,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Hood {
    moving: bool,
    /// Milliseconds since the wearer last stopped and since they last set off.
    stopped: f32,
    started: f32,
    cell: u32,
}
impl Default for Hood {
    fn default() -> Self {
        Self { moving: false, stopped: f32::MAX, started: 0., cell: 0 }
    }
}
impl Hood {
    /// 5.43 `AnimatedHoodRenderObject::Update` 1409e9ef0: two seconds of rest put it up again.
    fn step(&mut self, moving: bool, ms: f32) {
        self.stopped += ms;
        self.started += ms;
        if moving {
            if !self.moving {
                self.started = 0.;
            }
            if self.stopped > 2000. {
                self.cell = if self.started > 100. { 2 } else { 1 };
            }
        } else {
            if self.moving {
                self.stopped = 0.;
            }
            if self.stopped > 2000. {
                self.cell = 0;
            }
        }
        self.moving = moving;
    }
}

/// What these items remember from one frame to the next.
#[derive(Clone, Debug, Default)]
pub struct State {
    worn: [u16; 9],
    /// Milliseconds since the clothes changed, since the punch and the dance began.
    clock: f64,
    punch: Option<f32>,
    dance: Option<f32>,
    hood: Hood,
    /// How bright the Flare Fedora burns.
    flare: f32,
    /// A block that charges Static Hair is near.
    charged: bool,
    /// Which colour the Aurora Wings are leaving, and how far they have come.
    colour: (usize, f32),
    /// Seconds into the flash of the Finger Gun, and its angle.
    flash: (f32, f32),
    /// Milliseconds the punching hair has been left alone, and which of its three games it plays.
    bored: Option<(f32, usize)>,
    shaking: bool,
    /// Milliseconds the Astral Crest has glowed, and which picture of its sun or moon shows.
    crest: (f32, f32),
    rand: Rand,
}

/// After this long without a move the punching hair starts to play.
const BORED_MS: f32 = 5000.;
/// Two cells for each game (5.43 `SetIdleFrames` 1407a0d40).
const GAMES: [[[[u32; 2]; 2]; 3]; 2] =
    [[[[2, 0], [3, 0]], [[4, 0], [5, 0]], [[6, 0], [7, 0]]], [[[4, 1], [5, 1]], [[6, 1], [7, 1]], [[2, 2], [3, 2]]]];

/// The cell of hair that punches (`PunchHairRenderObject::Update`, 5.43 1407a8e90).
fn punching_hair_cell(id: u16, state: &State, punching: bool, ms: u64) -> [u32; 2] {
    let pony = usize::from(id == PONYTAIL);
    let [rest, punch] = [[[0, 0], [1, 0]], [[2, 1], [3, 1]]][pony];
    match state.bored {
        _ if punching => punch,
        Some((t, game)) if t >= BORED_MS => GAMES[pony][game][(ms / 500 % 2) as usize],
        _ => rest,
    }
}

const AURORA_COLOURS: [u32; 4] = [0x7eff_00ff, 0xffc1_00ff, 0xff38_00ff, 0xff00_86ff];
const DARK_COLOURS: [u32; 4] = [0x0000_00ff, 0x620e_44ff, 0x890f_06ff, 0x0a04_72ff];

/// The cell of a pair of Aurora Wings (5.43 `GetAnimationFrame`).
fn wing_cell(id: u16, player: &Player, ms: u64) -> [u32; 2] {
    let (step, still): (u64, &[_]) =
        if id == ROBOTIC_WINGS { (50, &[[1, 1], [0, 1], [1, 0]]) } else { (160, &[[1, 1]]) };
    let cells: &[[u32; 2]] = match player.pose.state {
        _ if Motion::of(player).punching => still,
        AnimationState::Air if player.jumps() > 1 => &[[0, 0]],
        AnimationState::Air | AnimationState::Walk => &[[1, 1], [0, 1], [1, 0]],
        _ => still,
    };
    cells[(ms / step % cells.len() as u64) as usize]
}

/// One update. `world` tells Static Hair what stands around it.
pub fn update(player: &mut Player, world: &World, dt: f32, now_ms: u64) {
    let worn = player.looks();
    let ours = |id: &u16| !sheets(*id).is_empty();
    if !dt.is_finite() || !worn.iter().any(ours) {
        if player.clothing_punches.pictures.worn != [0; 9] {
            player.clothing_punches.pictures = State::default();
        }
        return;
    }
    let mut state = std::mem::take(&mut player.clothing_punches.pictures);
    let m = Motion::of(player);
    let ms = dt * 1000.;
    if state.worn != worn {
        state = State { worn, rand: state.rand, ..State::default() };
    }
    state.clock += f64::from(ms);
    let since = |before: Option<f32>, on: bool| on.then(|| before.map_or(0., |t| t + ms));
    (state.punch, state.dance) = (since(state.punch, m.punching), since(state.dance, m.dancing));
    let idle = player.pose.state == AnimationState::Idle && !m.punching;
    state.hood.step(!idle, ms);
    let draws = super::draws(player) as f32;
    state.flare = (state.flare + if m.punching { 1.5 } else { -1.5 } * dt * draws).clamp(0., 1.);
    state.colour.1 += dt * 0.1;
    if state.colour.1 >= 1. {
        state.colour = ((state.colour.0 + 1) % AURORA_COLOURS.len(), 0.);
    }
    // It glows steadily in the air, and its sun turns twice as fast in a punch.
    if m.velocity[1] == 0. {
        state.crest.0 = (state.crest.0 + ms) % 5000.;
    }
    state.crest.1 = (state.crest.1 + ms / if m.punching { 50. } else { 100. }) % 8.;
    if m.punching {
        state.flash.0 += dt;
        if state.flash.0 > 0.2 {
            state.flash = (0., state.rand.int(0, 360) as f32);
        }
    }
    if matches!(worn[7], BRAWLER_HAIR | PONYTAIL) {
        let still = idle && player.grounded && player.velocity == [0.; 2];
        // The head shakes while the hair punches.
        if let Some(t) = state.punch.filter(|_| player.extra.punch_type == 151) {
            player.pose.head = [(t * draws / 400. * std::f32::consts::TAU).sin(), 0.];
            state.shaking = true;
        } else if std::mem::take(&mut state.shaking) {
            player.pose.head = [0.; 2];
        }
        let before = state.bored;
        state.bored = still.then(|| before.map_or_else(|| (0., state.rand.int(0, 3) as usize), |(t, n)| (t + ms, n)));
        let starts = state.bored.is_some_and(|b| b.0 >= BORED_MS) && before.is_some_and(|b| b.0 < BORED_MS);
        if !m.hidden && !m.ghost {
            let body = Body::of(player);
            if starts {
                player.v2.emit(Emit { net_id: player.net_id, ..Emit::new(0x151, body.at(16., -44.)) });
            }
            let tint = match player.pose.appearance.hair_dye {
                0 => [1.; 3],
                dye => [0, 1, 2].map(|i| f32::from(color(dye)[i]) / 255.),
            };
            let slot = 0x6_0000 | u32::from(worn[7]);
            player.v2.hold(slot, Emit { tint, net_id: player.net_id, ..Emit::new(0x156, body.at(0., -6.)) });
        }
    }
    if worn.contains(&STATIC_HAIR) {
        state.charged = charged(player, world);
    }
    if !m.hidden && !m.ghost && matches!(worn[6], AURORA_WINGS | DARK_WINGS | ROBOTIC_WINGS) {
        wing_sparks(player, worn[6], now_ms);
    }
    player.clothing_punches.pictures = state;
}

/// 5.43 `ProximityTileHairRenderObject::RenderHair`: one of two blocks within three tiles.
fn charged(player: &Player, world: &World) -> bool {
    let middle = [player.position[0] + player.size[0] * 0.5, player.position[1] + player.size[1] * 0.5];
    let [x, y] = middle.map(|v| (v / 32.).floor() as i32);
    (-3..=3).any(|dx| {
        (-3..=3).any(|dy| {
            crate::interaction::index(world, [x + dx, y + dy]).is_ok_and(|at| {
                let tile = &world.tiles[at];
                matches!(if tile.foreground != 0 { tile.foreground } else { tile.background }, 5204 | 410)
            })
        })
    })
}

/// 5.43 `AuroraWingsLogics::AddClothingParticles` 1409a96c0 and the one of the Mk. IV, 140765ee0.
/// The angle of these kinds says how far the wings are open.
fn wing_sparks(player: &mut Player, id: u16, now_ms: u64) {
    if matches!(player.pose.state, AnimationState::Dead | AnimationState::Emote(crate::emotes::Emote::Sleep)) {
        return;
    }
    let feet = Body::of(player).at(0., 0.);
    let cell = wing_cell(id, player, now_ms);
    let (open, count) = match cell {
        [1, 1] => (0., 2),
        [0, 1] => (1., 4),
        [1, 0] => (2., 8),
        _ => (3., 10),
    };
    let slot = 0x6_0000 | u32::from(id);
    let kind = match id {
        AURORA_WINGS => 67,
        DARK_WINGS => 116,
        _ if player.pose.state == AnimationState::Air && player.effects.back_active() => {
            player.v2.hold(slot, Emit { net_id: player.net_id, ..Emit::new(164, feet) });
            return;
        }
        _ => 162,
    };
    let mut recipe = Recipe::new(kind);
    recipe.emitter = Box::new(move |vars, _| vars.particles_per_emission = count);
    // The wings write a higher place, which `AvatarRenderData::AddClothingParticles` overwrites with
    // the wearer's for every emitter in a clothing slot before it runs; read live in 5.63.
    let emit = Emit { angle: open, net_id: player.net_id, facing_left: player.facing_left, ..Emit::new(kind, feet) };
    player.v2.hold_recipe(slot, &Arc::new(recipe), emit);
}

/// Between two keys, in seconds or parts of the whole.
pub(super) fn curve(keys: &[(f32, f32)], t: f32) -> f32 {
    let next = keys.iter().position(|key| key.0 > t).unwrap_or(keys.len());
    match (next.checked_sub(1).map(|n| keys[n]), keys.get(next)) {
        (Some(a), Some(b)) => a.1 + (b.1 - a.1) * (t - a.0) / (b.0 - a.0),
        (Some(a), None) => a.1,
        (None, Some(b)) => b.1,
        _ => 0.,
    }
}
/// The light of the season crowns and the Diamond Warrior Pauldrons.
pub(super) const SHINE: &[(f32, f32)] = &[(0., 0.), (0.5, 0.), (1., 1.), (2., 1.), (2.5, 0.)];
pub(super) const EMBERS: &[(f32, f32)] = &[(0., 0.), (0.2, 0.), (0.4, 1.), (0.8, 1.), (1., 0.)];

/// What item `id` adds to the step `list` of drawing its wearer.
pub(super) fn draw(id: u16, list: &str, player: &Player, m: Motion, fig: Figure, out: &mut Vec<Sprite<'static>>) {
    if sheets(id).is_empty() {
        return;
    }
    let state = &player.clothing_punches.pictures;
    let ms = fig.ms;
    let opaque = !fig.shadow && fig.tint[3] > 0xe0;
    let mut pen = Pen { fig, left: m.left, out };
    let zero = [0.; 2];
    match (id, list) {
        (STATIC_HAIR, "RenderHair") => {
            let on = state.charged || m.punching && player.looks()[5] == DOOM_STAFF;
            pen.put(HAIR3, 32, [if on { 1 + (ms % 3) as u32 } else { 0 }, 1], [0., -16.], 1.);
        }
        (BRAWLER_HAIR | PONYTAIL, "RenderHair") => {
            let punching = m.punching && player.extra.punch_type == 151;
            pen.put(PUNCHING_HAIR, 64, punching_hair_cell(id, state, punching, ms), zero, 1.);
        }
        (AURORA_WINGS | DARK_WINGS, "RenderBackpack") if opaque => {
            let cell = wing_cell(id, player, ms);
            let tint = if m.ghost || player.extra.seat.sitting && player.extra.seat.item == 1604 {
                fig.tint
            } else {
                let colours = if id == AURORA_WINGS { AURORA_COLOURS } else { DARK_COLOURS };
                let (n, t) = state.colour;
                let [a, b] = [colours[n], colours[(n + 1) % 4]].map(color);
                let mix = |i: usize| (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t) as u8;
                [mix(0), mix(1), mix(2), 255]
            };
            let sheet = if id == AURORA_WINGS { AURORA } else { DARK_AURORA };
            for (left, x) in [(false, -40.), (true, 40.)] {
                wing(&mut pen, sheet, cell, x, left, tint);
                wing(&mut pen, sheet, [cell[0] + 2, cell[1]], x, left, fig.tint);
            }
        }
        (ROBOTIC_WINGS, "RenderBackpack") if opaque => {
            let cell = wing_cell(id, player, ms);
            if player.pose.state == AnimationState::Air && player.jumps() < 2 && !m.punching {
                wing(&mut pen, ROBOTIC, [2, 2], -40., false, fig.tint);
                wing(&mut pen, ROBOTIC, [2, 2], 40., true, fig.tint);
            }
            for (left, x) in [(false, -40.), (true, 40.)] {
                wing(&mut pen, ROBOTIC, cell, x, left, fig.tint);
                wing(&mut pen, ROBOTIC, [cell[0] + 2, cell[1]], x, left, fig.tint);
            }
        }
        (SQUIRREL, "RenderBackpack") => {
            // 5.43 `SquirrelKingLogics::RenderBackpack` 14071c270.
            let step = ms / 250;
            let cell = match player.pose.state {
                _ if m.punching => [(step % 4) as u32, (step / 4 % 2) as u32],
                AnimationState::Walk => [(step % 2) as u32, 3],
                AnimationState::Air if m.velocity[1] > 0. => [(step % 2) as u32, 2],
                AnimationState::Air => [2 + (step % 2) as u32, 2],
                _ => [(step % 4) as u32, (step / 4 % 2) as u32],
            };
            if let Some(tail) = pen.put(TAIL, 64, cell, [-18., -11.], 1.) {
                tail.alignment = 1;
            }
        }
        (TUNIC, "RenderShirt") => {
            pen.put(SHIRT4, 32, [5, 1], zero, 1.);
            let tile = player.clothing_punches.late.tint();
            if let Some(stars) = pen.put(SHIRT4, 32, [4, 1], zero, 1.).filter(|_| !m.ghost && !fig.shadow) {
                for (part, by) in stars.tint.iter_mut().zip(tile) {
                    *part = (f32::from(*part) + by * 255. - 255.).clamp(0., 255.) as u8;
                }
            }
        }
        (HOOD | HOOD_2, "RenderHat") => {
            let (sheet, x, y) = if id == HOOD { (HAIR4, 1, 5) } else { (COSMETICS2, 0, 2) };
            pen.put(sheet, 32, [x + state.hood.cell, y], [0., -12.], 1.);
        }
        (TEA_BASKET, "RenderBackpack") => {
            pen.put(COSMETICS1, 32, [0, 12], zero, 1.);
            if let Some(t) = state.punch.filter(|&t| t < 1000.) {
                pen.put(COSMETICS1, 32, [2, 12], zero, pulse(t as u64, 1000).max(0.));
            }
        }
        (TEA_BASKET, "RenderFrontpack") => {
            pen.put(COSMETICS1, 32, [1, 12], zero, 1.);
        }
        (LEOPARD_SHAWL, "RenderBackpack") => {
            pen.put(COSMETICS1, 32, [15, 29], zero, 1.);
        }
        (LEOPARD_SHAWL, "RenderFrontpack") => {
            pen.put(COSMETICS1, 32, [16, 29], zero, 1.);
        }
        // Chest items are drawn behind the wearer and again over them.
        (DIAMOND_PAULDRONS, "RenderChestBackItem" | "RenderChestItem") => {
            pen.put(COSMETICS2, 32, [12, 8], zero, 1.);
            if opaque && !m.ghost {
                pen.put(COSMETICS2, 32, [13, 8], zero, state.shine());
            }
        }
        (11820 | 11822 | 11824 | 11826, "RenderHat") => {
            let x = 12 + u32::from(id - 11820);
            for (cell, alpha) in [(x, 1.), (x + 1, state.shine())] {
                if cell != x && (!opaque || m.ghost) {
                    continue;
                }
                pen.put(COSMETICS2, 32, [cell, 13], [0., -16.], alpha);
            }
        }
        (VOLCANIC | VOLCANIC_BLUE, "RenderChestBackItem" | "RenderChestItem") => {
            let x = if id == VOLCANIC { 26 } else { 24 };
            pen.put(COSMETICS3, 32, [x, 1], zero, 1.);
            if !fig.shadow {
                pen.put(COSMETICS3, 32, [x + 1, 1], zero, curve(EMBERS, (state.clock % 5000.) as f32 / 5000.));
            }
        }
        (MANTLE, "RenderChestBackItem") => {
            pen.put(COSMETICS3, 32, [5, 6], [0., -11.], 1.);
            pen.put(COSMETICS3, 32, [4, 6], zero, 1.);
        }
        (MANTLE, "RenderChestItem") => {
            pen.put(COSMETICS3, 32, [4, 6], zero, 1.);
        }
        (SHOWMAN, "RenderChestBackItem") => {
            // It lies half a pixel further out when its wearer faces right.
            let x = if m.left { 1. } else { 1.5 };
            pen.put(LARGE9, 64, [6 + (ms / 100 % 2) as u32, 12], [x, 0.], 1.);
        }
        (SHOWMAN, "RenderChestItem") => {
            pen.put(COSMETICS2, 32, [8, 31], zero, 1.);
        }
        // 5.43 `AstralCrest::RenderBehind` 1409d0df0 and `RenderCharm` 1409d3710. A seat of its own
        // place is not done.
        (ASTRAL | ROYAL_ASTRAL, "RenderBehind" | "RenderChestItem") => {
            let royal = id == ROYAL_ASTRAL;
            let glow = if m.velocity[1] == 0. { curve(EMBERS, state.crest.0 / 5000.) } else { 1. };
            if list == "RenderChestItem" {
                let x = if royal { 19 } else { 21 };
                pen.put(COSMETICS3, 32, [x, 9], [1., 0.], 1.);
                if !fig.shadow {
                    pen.put(COSMETICS3, 32, [x + 1, 9], [1., 0.], glow);
                }
                return;
            }
            let x = if royal { 2 } else { 0 };
            for (cell, alpha) in [(x, 1.), (x + 1, glow)] {
                if cell != x && fig.shadow {
                    continue;
                }
                if let Some(ring) = pen.put(LARGE12, 64, [cell, 7], [0., -32. - 2. * pulse(ms, 2000)], alpha) {
                    ring.alignment = 1;
                }
            }
            if !fig.shadow {
                let cell = [8 + state.crest.1 as u32, 12 + u32::from(royal)];
                pen.put(PARTICLES11, 32, cell, [0., -32. - 2. * pulse(ms + 10, 2000)], 1.);
            }
        }
        (FEDORA, "RenderHat") => {
            pen.put(COSMETICS3, 32, [22, 4], [0., -16.], 1.);
            if !fig.shadow && !m.ghost {
                pen.put(COSMETICS3, 32, [23 + (ms / 200 % 8) as u32, 4], [0., -16.], state.flare);
            }
        }
        (FEDORA, "RenderBehind") if !fig.shadow && !m.ghost && !player.dead => {
            pen.fig.tint = [255; 4];
            pen.put(PARTICLES11, 32, [8 + (ms / 200 % 8) as u32, 0], [11., 0.], state.flare);
        }
        (SMORES, "RenderHat") if player.looks()[1] != STEALTH_DEVICE => {
            pen.put(COSMETICS3, 32, [29, 8], [0., -30.], 1.);
        }
        // `GenericSkateboardRenderObject`: the board turns with the arm, and spins in a second jump.
        (GOLD_BOARD | BLACK_BOARD, "RenderInFront")
            if super::mounts::holds_board(player) && player.looks()[2] != 3464 =>
        {
            let side = if m.left { -1. } else { 1. };
            let arm = player.pose.angles[1];
            let body = Body { middle: fig.center, bottom: fig.bottom, dir: side, scale: [1.; 2], lift: 0. };
            let at = body.hand(arm, 6., 4.);
            let turn = if player.jumps() > 1 { (ms % 720) as f32 * 0.5 } else { 0. };
            let cell = if id == GOLD_BOARD { [26, 6] } else { [20, 12] };
            let board = Sprite::new(PARTICLES_BOARD, cell, at, 1, fig.tint);
            pen.out.push(Sprite { angle: side * (arm + turn), flipped: m.left, ..board });
        }
        // The panda that dances along, whichever way its wearer looks.
        (PANDA_ONESIE, "RenderBehind") if !fig.shadow && player.looks()[0] == PANDA_MASK => {
            if let Some(t) = state.dance {
                pen.fig.tint = [255; 4];
                pen.left = false;
                if let Some(panda) = pen.put(LARGE9, 64, [(t / 100.) as u32 % 16, 6], [-36., -32.], t / 500.) {
                    panda.alignment = 1;
                }
            }
        }
        _ => {}
    }
}
fn wing(pen: &mut Pen, sheet: &'static str, cell: [u32; 2], x: f32, flipped: bool, tint: [u8; 4]) {
    let anchor = [pen.fig.center + x, pen.fig.bottom - 15.];
    pen.out.push(Sprite { size: [64; 2], flipped, ..Sprite::new(sheet, cell, anchor, 1, tint) });
}
impl State {
    fn shine(&self) -> f32 {
        curve(SHINE, (self.clock % 2500.) as f32 / 1000.)
    }
}

/// The flash at the barrel of the Finger Gun (5.43 `FingerGunRenderObject::RenderFrontArm`).
pub fn flash(player: &Player, fig: Figure) -> Option<Sprite<'static>> {
    let m = Motion::of(player);
    if player.looks()[5] != FINGER_GUN || !m.punching || m.ghost || fig.shadow {
        return None;
    }
    let (time, angle) = player.clothing_punches.pictures.flash;
    let body = Body { middle: fig.center, bottom: fig.bottom, dir: if m.left { -1. } else { 1. }, scale: [1.; 2], lift: 0. };
    let arm = player.pose.angles[1];
    let hand = body.hand(arm, 6., 4.);
    let along = body.dir * arm + 90.;
    let at = crate::punch_effects::step(hand, along, 20.);
    let mut tint = fig.tint;
    tint[3] = ((1. - time / 0.2).clamp(0., 1.) * 255.) as u8;
    Some(Sprite { angle, ..Sprite::new(PARTICLES8, [14, 6], at, 1, tint) })
}

#[cfg(test)]
#[path = "own_pictures_tests.rs"]
mod tests;
