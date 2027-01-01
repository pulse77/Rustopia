// SPDX-License-Identifier: MIT
//! Effects of held weapons with a class of their own: what the start of a punch sends out, what
//! burns while the weapon is worn or strikes, and what their hits leave on a tile.
//!
//! Read in the 5.63 runtime dump; the function is named at each item. The sizes of emitters that
//! the kinds' own table already knows are not repeated here. Nothing was compared with the running
//! game.
use crate::{
    avatar::Player,
    clothing::{
        effects::{Figure, Sprite},
        item_hits::{FORMS, shard},
        own_punches::{Sent, Shot, beside, fly, picture, recipe},
    },
    emotes::Rand,
    items::ItemDatabase,
    particle_v2::{
        Curve, Emit, Field, ParticleSettings, Recipe,
        settings::{ADDITIVE, PREMULTIPLIED},
    },
    punch_effects::{Body, bearing, step},
    world::World,
};
use std::sync::Arc;

const HAND: usize = 5;
pub const KATANA: u16 = 13710;
const VEINS: u16 = 12420;
const SCEPTER: u16 = 13712;
const POLEARM: u16 = 14046;
const MUMMY: u16 = 12410;
const FREEZE_RAY: u16 = 14082;
const DRUM: u16 = 13060;
const MIDAS: u16 = 13330;
const MONKEY: u16 = 11630;
pub const SPEAR: u16 = 12628;
const ULTRAVIOLET: u16 = 13606;
const ULTRAVIOLET_BLACK: u16 = 14026;
const CLAWS: u16 = 12404;
const FLUTE: u16 = 11674;
const STEALTH_DEVICE: u16 = 10048;
const GROWFORMER: u16 = 7384;
/// On this seat nothing glows and the scepter strikes from the tile.
const HIDING_SEAT: u16 = 0x644;
/// The fire a Dark Magic Katana leaves on a tile: one per tile, until that breaks.
pub const KATANA_FIRE: u32 = 0x69d;

const P8: &str = "game/particles8.rttex";
const P10: &str = "game/particles10.rttex";
const P11: &str = "game/particles11.rttex";
const LARGE9: &str = "game/particles_large9.rttex";
const LARGE10: &str = "game/particles_large10.rttex";
const LARGE11: &str = "game/particles_large11.rttex";

pub(super) fn curve(p: &mut ParticleSettings, field: Field, keys: &[(f32, f32)]) {
    p.curves.push(Curve { field, keys: keys.iter().map(|&(at, v)| (at, [v; 4])).collect() });
}
pub(super) fn jitter(p: &mut ParticleSettings, rand: &mut Rand, by: [f32; 2]) {
    for i in 0..2 {
        p.world_pos[i] += rand.float(-by[i], by[i]);
    }
}
pub(super) fn large(p: &mut ParticleSettings, sheet: &'static str, cell: [i32; 2]) {
    picture(p, sheet, &[cell]);
    p.cell = [64.; 2];
}

/// `CalculateEdgeCasesOffset` of these classes: higher in the shoes of a Growformer.
fn edge(player: &Player) -> f32 {
    if player.looks()[3] == GROWFORMER && !player.extra.seat.sitting { -6. } else { 0. }
}
/// The end of the back arm. The original asks for the front arm of someone who looks the other way.
fn back_hand(body: Body, arm: f32, ahead: f32) -> [f32; 2] {
    Body { dir: -body.dir, ..body }.hand(-arm, ahead, 0.)
}
/// `CalculateRenderFrontArmHandSpotForLongHand`.
fn long_hand(body: Body, arm: f32) -> [f32; 2] {
    step(body.shoulder(), body.dir * arm + 90., 8. * body.scale[0])
}
fn tile_centre(at: [f32; 2]) -> [f32; 2] {
    at.map(|v| (v / 32.).floor() * 32. + 16.)
}

/// `OnPunchStart`. False for an item that is not here.
pub(super) fn start(
    player: &Player,
    item: u16,
    target: [f32; 2],
    count: i32,
    rand: &mut Rand,
    out: &mut Sent,
) -> bool {
    let (body, [sx, sy]) = (Body::of(player), crate::clothing::area_items::scale(player));
    let (seat, worn) = (&player.extra.seat, player.looks());
    let middle = |up: f32| [body.middle, body.bottom + (edge(player) - up) * sy];
    let aimed = |kind: u32, at: [f32; 2]| Emit { target, angle: body.dir, scale: sx, ..Emit::new(kind, at) };
    match item {
        // 1402e8720, 1402d8070.
        KATANA => {
            let emit = Emit { frames: Some([8 - (count & 1), 29]), ..aimed(0x69c, middle(14.)) };
            out.0.push((Some(recipe(0x69c, Some(0.4), blade)), emit));
        }
        // 1402e8960.
        VEINS => out.0.push((None, aimed(0x541, middle(12.)))),
        // 1402e9010, 140312fa0.
        SCEPTER => {
            let line = bearing(body.shoulder(), target);
            let hand = long_hand(body, if player.facing_left { 180. - line } else { line });
            let (from, reach) = match (seat.sitting, seat.item) {
                (true, HIDING_SEAT) => (seat.tile.map(|v| v as f32 * 32. + 16.), 16.),
                (false, _) if worn[1] == STEALTH_DEVICE => (hand, 0.),
                _ => (hand, 32.),
            };
            let by = step([0.; 2], bearing(from, target), reach * sx);
            let emit = aimed(0x69f, [hand[0] + by[0], hand[1] + by[1]]);
            out.0.push((Some(recipe(0x69f, None, bolt)), emit));
        }
        // 1402e9c30.
        POLEARM => out.0.push((Some(recipe(0x6e5, None, feather)), aimed(0x6e5, middle(16.)))),
        // 14017dff0.
        MONKEY => {
            let line = bearing([body.middle, body.bottom - 16. * sy], target);
            let root = crate::furniture::chair_position(player).unwrap_or([body.middle, body.bottom]);
            let from = step([root[0], root[1] + (body.lift - 16.) * sy], line, 8. * sx.hypot(sy));
            let at = beside(from, target, 8., [1.; 2], rand);
            out.0.push((None, Emit { angle: line, ..aimed(0x45c, at) }));
        }
        // 14017c7b0.
        DRUM => {
            let hand = body.on_seat(player).hand(player.pose.angles[1], 6., 4.);
            out.0.push((None, aimed(0x5f6, beside(hand, target, 6., [sx, sy], rand))));
        }
        // 14017da20, 1401a9c70: glitter at the hand and at what it touches. The rays are in `hold`.
        MIDAS => {
            for at in [golden_hand(player, body, target), target] {
                out.0.push((Some(recipe(0x639, None, glitter)), aimed(0x639, at)));
            }
        }
        // 1400a8150, 140091370.
        ULTRAVIOLET | ULTRAVIOLET_BLACK => {
            let [x, y] = if item == ULTRAVIOLET { [26, 27] } else { [22, 7] };
            let sheet = if item == ULTRAVIOLET { slash } else { black_slash };
            let emit = Emit { frames: Some([x + (count & 1), y]), ..aimed(0x687, tile_centre(target)) };
            out.0.push((Some(recipe(0x687, None, sheet)), emit));
        }
        // 140055db0.
        CLAWS => {
            let at = [body.middle + 8. * body.dir * sx, body.bottom + (body.lift - 16.) * sy];
            let target = tile_centre(target).map(|v| v + rand.float(-8., 8.));
            out.0.push((None, Emit { target, ..aimed(0x53d, at) }));
        }
        // 1402e98d0.
        FLUTE => {
            let (at, offset) = match crate::furniture::chair_position(player) {
                Some(seat) => (seat, [12. * body.dir * sx, -8. * sy]),
                None => ([body.middle, body.bottom + body.lift], [17. * body.dir * sx, -16. * sy]),
            };
            out.0.push((None, Emit { offset, ..aimed(0x466, at) }));
        }
        _ => return false,
    }
    true
}

fn golden_hand(player: &Player, body: Body, target: [f32; 2]) -> [f32; 2] {
    let arm = body.arm(body.hand(player.pose.angles[1], 6., 4.), target);
    let [x, y] = back_hand(body, arm, 10.);
    [x, y + edge(player) * body.scale[1]]
}

fn blade(p: &mut ParticleSettings, shot: Shot, _: &mut Rand) {
    fly(p, shot.target, 0.4);
    p.rotate_with_velocity = true;
    picture(p, P10, &[shot.frames]);
}
/// 1402eb4d0.
fn bolt(p: &mut ParticleSettings, shot: Shot, _: &mut Rand) {
    fly(p, shot.target, 0.25);
    p.rotate_with_velocity = true;
    picture(p, P8, &[[0, 11]]);
}
/// 1402eb5c0. Start and end are moved by the same amount.
fn feather(p: &mut ParticleSettings, shot: Shot, rand: &mut Rand) {
    fly(p, shot.target, 0.25);
    let from = p.world_pos;
    jitter(p, rand, [8.; 2]);
    p.target_pos = [0, 1].map(|i| shot.target[i] + p.world_pos[i] - from[i]);
    (p.rotate_with_velocity, p.blending_mode) = (true, PREMULTIPLIED);
    (p.initial_alpha, p.final_alpha, p.interpolate_alpha) = (0., 1., true);
    (p.pingpong_alpha, p.pingpong_alpha_start, p.pingpong_alpha_end) = (true, 0.1, 1.);
    curve(p, Field::Scale, &[(0., 1.), (1., 1.5)]);
    picture(p, P10, &[[8, 6]]);
}
/// 1401ae650.
fn glitter(p: &mut ParticleSettings, _: Shot, rand: &mut Rand) {
    p.life_time = 0.75;
    p.initial_angle = rand.float(-75., 75.);
    p.initial_velocity = [0., -rand.float(60., 90.)];
    jitter(p, rand, [3., 2.]);
    curve(p, Field::Alpha, &[(0., 1.), (1., 0.)]);
    p.initial_scale = [rand.float(0.5, 1.5); 2];
    coins(p);
}
fn coins(p: &mut ParticleSettings) {
    (p.anim_frame_interval, p.blending_mode) = (0.1, ADDITIVE);
    picture(p, P10, &[[18, 19], [19, 19], [20, 19]]);
}
fn slash(p: &mut ParticleSettings, shot: Shot, rand: &mut Rand) {
    (p.life_time, p.initial_scale) = (0.5, [2.; 2]);
    p.initial_angle = rand.float(0., 360.);
    jitter(p, rand, [14.; 2]);
    curve(p, Field::Alpha, &[(0., 0.), (0.5, 1.), (1., 0.)]);
    picture(p, P10, &[shot.frames]);
}
fn black_slash(p: &mut ParticleSettings, shot: Shot, rand: &mut Rand) {
    slash(p, shot, rand);
    picture(p, P11, &[shot.frames]);
}

/// A particle of a hit whose look is not one of the shared ones. `scale` is the avatar's.
pub(super) fn hit(kind: u32, p: &mut ParticleSettings, rand: &mut Rand, item: u16, scale: f32) {
    match kind {
        // 1402d88a0.
        KATANA_FIRE => {
            (p.life_time, p.blending_mode, p.initial_velocity) = (0.4, PREMULTIPLIED, [0., -64.]);
            jitter(p, rand, [8.; 2]);
            curve(p, Field::Alpha, &[(0., 1.), (1., 0.)]);
            p.initial_scale = [rand.float(0.4, 0.8); 2];
            picture(p, P10, &[[rand.int(13, 15), 29]]);
        }
        // 1402d7650: one turn while it burns out.
        0x69e => {
            let from = rand.float(0., 360.);
            (p.life_time, p.anim_frame_interval) = (0.5, 0.05);
            curve(p, Field::Angle, &[(0., from), (1., from + 180.)]);
            picture(p, P10, &std::array::from_fn::<_, 10, _>(|i| [5 + i as i32, 28]));
        }
        // 1401b0510.
        0x63c => {
            (p.life_time, p.blending_mode) = (1., ADDITIVE);
            p.initial_angle = rand.float(-75., 75.);
            shine(p, scale);
            large(p, LARGE9, [14, 5]);
        }
        // 14015abc0.
        0x63a => {
            shard(p, rand, 1., 3.);
            coins(p);
        }
        // 14008fdc0.
        0x689 => {
            (p.life_time, p.blending_mode) = (0.5, ADDITIVE);
            curve(p, Field::Scale, &[(0., 0.), (1., 2. * scale)]);
            curve(p, Field::Alpha, &[(0., 1.), (1., 0.)]);
            if item == ULTRAVIOLET { large(p, LARGE10, [9, 8]) } else { large(p, LARGE11, [12, 13]) }
        }
        // 14008f9f0.
        0x688 => {
            (p.life_time, p.blending_mode) = (1., ADDITIVE);
            p.initial_scale = [rand.float(0.25, 0.5); 2];
            jitter(p, rand, [25.; 2]);
            p.initial_velocity = [rand.float(-8., 8.), rand.float(-40., -30.)];
            curve(p, Field::Alpha, &[(0., 1.), (1., 0.)]);
            if item == ULTRAVIOLET { picture(p, P10, &[[25, 27]]) } else { picture(p, P11, &[[21, 7]]) }
        }
        _ => {}
    }
}
/// Grows, and fades in the second half.
fn shine(p: &mut ParticleSettings, scale: f32) {
    curve(p, Field::Alpha, &[(0., 1.), (0.5, 1.), (1., 0.)]);
    curve(p, Field::Scale, &[(0., 0.75 * scale), (1., 1.25 * scale)]);
}

/// Where the Hands of the Mummy hit: a corner of the tile for each quarter of its health
/// (`HitSpotOffset` 1401f32a0).
fn corner(health: Option<f32>) -> [f32; 2] {
    match health {
        None => [0.; 2],
        Some(h) if h >= 0.75 => [8., 8.],
        Some(h) if h > 0.5 => [8., -8.],
        Some(h) if h > 0.25 => [-8., 8.],
        _ => [-8., -8.],
    }
}

/// What these weapons remember between updates.
#[derive(Clone, Debug, Default)]
pub struct State {
    /// Where the Hands of the Mummy hit, from the target.
    corner: [f32; 2],
    /// Milliseconds the clouds at the moon of the Werewolf Claws still drift.
    clouds: f32,
    spear: Spear,
    /// When the drum or the flute may sound again.
    song: u64,
    /// Whether the helicopter's punch hits a block or a wall.
    solid: bool,
}
impl State {
    pub(super) fn solid(&self) -> bool {
        self.solid
    }
    #[cfg(test)]
    pub(super) fn set_solid(&mut self, solid: bool) {
        self.solid = solid;
    }
    pub(super) fn corner(&self) -> [f32; 2] {
        self.corner
    }
    /// Whether this weapon keeps quiet because its last tune still plays: two seconds for the
    /// drum. How long the flute's file lasts is not known here; it takes the same time.
    pub fn quiet(&mut self, item: u16, now_ms: u64) -> bool {
        if !matches!(item, DRUM | FLUTE) {
            return false;
        }
        let plays = self.song < now_ms;
        if plays {
            self.song = now_ms + 2000;
        }
        !plays
    }
}

/// Which of its three colours a Neon Party Yo-Yo has: the next one after every punch
/// (`OnPunchStop`, 5.43 `1407f4730`).
pub fn yoyo(player: &Player) -> u8 {
    let strikes = player.pose.interaction.as_ref().is_some_and(|a| !a.build && a.announced);
    (player.clothing_punches.count() - i32::from(strikes)).rem_euclid(3) as u8
}

/// Whether there is anything where the player strikes. Called before the punch is begun.
pub fn see(player: &mut Player, world: &World) {
    let Some(target) = player.pose.interaction.as_ref().filter(|a| !a.build).map(|a| a.target) else { return };
    let index = crate::interaction::index(world, target.map(|v| (v / 32.).floor() as i32));
    player.clothing_punches.weapons.solid =
        index.is_ok_and(|i| world.tiles[i].foreground != 0 || world.tiles[i].background != 0);
}

/// What depends on the tile the wearer hits.
pub fn look(player: &mut Player, world: &World, items: &ItemDatabase) {
    let hand = player.looks()[HAND];
    if !matches!(hand, MUMMY | FREEZE_RAY) {
        return;
    }
    let Some(action) = player.pose.interaction.as_mut().filter(|a| !a.build) else { return };
    let target = action.target;
    // `FreezeRayRenderObject::OnPunchStart`: once, when the punch begins.
    if hand == FREEZE_RAY && std::mem::replace(&mut action.aimed, true) {
        return;
    }
    let index = crate::interaction::index(world, target.map(|v| (v / 32.).floor() as i32)).ok();
    let health = index.map(|i| &world.tiles[i]).filter(|t| t.foreground != 0 || t.background != 0).map(|t| {
        let id = if t.foreground != 0 { t.foreground } else { t.background };
        let hits = items.records.get(usize::from(id)).map_or(1, |i| i.break_hits.max(1));
        1. - f32::from(t.damage.amount.min(hits)) / f32::from(hits)
    });
    if hand == FREEZE_RAY {
        let down = health.unwrap_or(1.).clamp(0.1, 0.9);
        if let Some(action) = player.pose.interaction.as_mut() {
            action.target[1] = ((target[1] / 32.).floor() + down) * 32.;
        }
        return;
    }
    player.clothing_punches.weapons.corner = corner(health);
}

type Held = Vec<(u32, Emit, Option<Recipe>)>;

/// `AddClothingParticles` and `UpdatePunch`: what goes on as long as it is asked for.
pub(super) fn hold(player: &mut Player, dt: f32, held: &mut Held) {
    let item = player.looks()[HAND];
    if !matches!(item, VEINS | MUMMY | MIDAS | CLAWS | SPEAR) {
        player.clothing_punches.weapons = State { song: player.clothing_punches.weapons.song, solid: player.clothing_punches.weapons.solid, ..State::default() };
        return;
    }
    let mut state = std::mem::take(&mut player.clothing_punches.weapons);
    let (body, [sx, sy]) = (Body::of(player), crate::clothing::area_items::scale(player));
    let (feet, lift) = (body.at(0., 0.), edge(player) * sy);
    let action = player.pose.interaction.as_ref().filter(|a| !a.build);
    let punch = action.map(|a| (a.target, a.elapsed));
    let asleep = crate::furniture::sleeping_on_bed(player);
    let plain = player.body.may_2019 & FORMS == 0 && player.extra.item_transform == 0;
    let unseen = player.looks()[1] == STEALTH_DEVICE;
    let slot = |n: u32| u32::from(item) * 16 + n;
    let base = Emit { angle: body.dir, scale: sx, ..Emit::new(0, feet) };
    match item {
        // 1402ccf30: a pulse and sparkles at both hands.
        VEINS if plain && !asleep && !unseen && !player.dead => {
            let arms = player.pose.angles;
            for (arm, [x, y]) in [body.hand(arms[1], 6., 0.), back_hand(body, arms[0], 6.)].into_iter().enumerate() {
                for n in 0..2 {
                    let offset = [x - feet[0], y + lift - feet[1]];
                    held.push((slot(arm as u32 * 2 + n), Emit { kind: 0x53f + n, offset, ..base }, None));
                }
            }
        }
        // 1401e09c0: a mist; 14023c450: the bandage reaches the target in a fifth of a second.
        MUMMY => {
            let seat = &player.extra.seat;
            if plain && !asleep && !player.dead && !(seat.sitting && seat.item == HIDING_SEAT) {
                held.push((slot(0), Emit { kind: 0x559, offset: [0., lift], ..base }, None));
            }
            if let Some((target, elapsed)) = punch {
                let from = [body.middle - 7. * body.dir * sx, body.bottom + lift + (body.lift - 12.) * sy];
                let target = [target[0] + state.corner[0], target[1] + state.corner[1]];
                let t = (elapsed / 0.2).clamp(0., 1.);
                let at = [0, 1].map(|i| from[i] + (target[i] - from[i]) * t);
                held.push((slot(1), Emit { kind: 0x557, at, target, ..base }, None));
            }
        }
        // 1401ae1f0, 1401af8b0.
        MIDAS => {
            if let Some((target, _)) = punch {
                let at = golden_hand(player, body, target);
                let line = bearing(at, target);
                let rays = Recipe {
                    emitter: Box::new(|vars, _| {
                        (vars.inf_particles, vars.life_time) = (true, 15.);
                        (vars.emission_interval, vars.particles_per_emission) = (0.1, 1);
                    }),
                    particle: Box::new(move |p, _, rand| {
                        (p.life_time, p.blending_mode) = (0.5, ADDITIVE);
                        (p.vel_relative_to_emitter, p.initial_angle) = (true, line);
                        shine(p, sx);
                        large(p, LARGE9, [rand.int(10, 14), 5]);
                    }),
                    ..Recipe::new(0x63b)
                };
                held.push((slot(0), Emit { kind: 0x63b, at, target, ..base }, Some(rays)));
            }
        }
        // 14004c050: clouds pass the moon once a quarter of it is there.
        CLAWS => {
            let shows = punch.is_some() && player.clothing_punches.timed.moon() > 0.25;
            state.clouds = if shows { 1500. } else { state.clouds - dt * 1000. };
            if state.clouds > 0. {
                let variant = i32::from(punch.is_some());
                let offset = [32., body.lift - 44.];
                held.push((slot(0), Emit { kind: 0x53e, offset, variant, ..base }, None));
            }
        }
        SPEAR => {
            let hand = if unseen { body.at(0., -8.) } else { long_hand(body, player.pose.angles[1]) };
            state.spear.step(punch.map(|p| p.0), hand, dt);
            if state.spear.flash > 0. {
                held.push((slot(4), Emit { kind: 0x564, at: hand, ..base }, None));
            }
            if state.spear.stage != Stage::Whole {
                for (n, (at, ..)) in state.spear.blades(hand, body.dir).into_iter().enumerate() {
                    held.push((slot(n as u32), Emit { kind: 0x563, at, ..base }, None));
                }
            }
        }
        _ => {}
    }
    player.clothing_punches.weapons = state;
}

/// Where the blades of the Shattered Spear are.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Stage {
    /// On the spear.
    #[default]
    Whole,
    Leaving,
    Circling,
    Returning,
}
/// `ShatteredSpearRenderObject::State`, 1400d1110.
#[derive(Clone, Copy, Debug, Default)]
struct Spear {
    stage: Stage,
    /// How far the blades have left the shaft, and how near they are to the target.
    apart: f32,
    near: f32,
    /// The middle of the blades from the hand, and where it was when the punch began.
    middle: [f32; 2],
    from: [f32; 2],
    punching: Option<[f32; 2]>,
    target: [f32; 2],
    /// Milliseconds of the clock everything circles by.
    clock: f32,
    /// How long the flash at the hand still shows.
    flash: f32,
}
/// The pictures of the blades, how they turn at first, when each circles, and where they lie
/// beside the shaft and around the target (1b0f640, 1b0f6a0, 1b0f688, 1b0f658, 1b0f670).
const BLADES: [(u32, f32, f32, [f32; 2], [f32; 2]); 4] = [
    (10, 90., 0., [-19., -2.], [0., -1.]),
    (11, 0., 125., [-19., 4.], [1., 0.]),
    (12, 0., 375., [19., -1.], [-1., 0.]),
    (13, 90., 250., [19., 5.], [0., 1.]),
];
/// Seconds of a change, of a turn, and of the flash.
const CHANGE: f32 = 0.2;
const TURN: f32 = 500.;
const FLASH: f32 = 0.21;

impl Spear {
    fn step(&mut self, punching: Option<[f32; 2]>, hand: [f32; 2], dt: f32) {
        // `OnPunchStart`: the blades go on from where they are.
        if let Some(target) = punching.filter(|t| self.punching != Some(*t)) {
            (self.from, self.near, self.target) = (self.middle, 0., target);
        }
        self.punching = punching;
        let strikes = punching.is_some();
        (self.clock, self.flash) = ((self.clock + dt * 1000.) % (TURN * 360.), (self.flash - dt).max(0.));
        match self.stage {
            Stage::Whole if strikes => {
                (self.stage, self.apart, self.flash) = (Stage::Leaving, 0., FLASH);
            }
            Stage::Whole => {}
            Stage::Leaving => {
                if self.apart >= 1. {
                    (self.stage, self.apart) = (Stage::Circling, 1.);
                }
                if !strikes {
                    self.stage = Stage::Returning;
                }
            }
            Stage::Circling if !strikes => (self.stage, self.from) = (Stage::Returning, [0.; 2]),
            Stage::Circling => {}
            Stage::Returning => {
                if self.apart <= 0. {
                    (self.stage, self.apart, self.flash) = (Stage::Whole, 0., FLASH);
                }
                if strikes {
                    (self.stage, self.apart, self.near, self.from) = (Stage::Leaving, 0., 0., [0.; 2]);
                }
            }
        }
        let by = dt / CHANGE;
        match self.stage {
            Stage::Whole => {}
            Stage::Leaving => (self.apart, self.near) = (self.apart + by, (self.near + by).min(1.)),
            Stage::Circling => self.near = (self.near + by).min(1.),
            Stage::Returning => (self.apart, self.near) = (self.apart - by, (self.near - by).max(0.)),
        }
        if self.stage != Stage::Whole {
            self.middle = [0, 1].map(|i| self.from[i] + (self.target[i] - self.from[i] - hand[i]) * self.near);
        }
    }
    /// Place, picture and angle of each blade, 1400c4d50.
    fn blades(&self, hand: [f32; 2], dir: f32) -> [([f32; 2], u32, f32); 4] {
        BLADES.map(|(cell, angle, late, beside, around)| {
            let beside = [beside[0] * dir, beside[1]];
            let mut at =
                [0, 1].map(|i| hand[i] + self.middle[i] + beside[i] + (around[i] * 8. - beside[i]) * self.apart);
            if self.stage != Stage::Circling {
                return (at, cell, 0.);
            }
            let (sin, cos) = ((self.clock + late) / TURN * std::f32::consts::TAU).sin_cos();
            at = [at[0] + cos * 8., at[1] + sin * 8.];
            (at, cell, angle + self.clock % TURN / TURN * 360.)
        })
    }
}

/// Whether the shaft is in the hand without its blades.
pub fn bare_shaft(player: &Player) -> bool {
    player.looks()[HAND] == SPEAR && player.clothing_punches.weapons.spear.stage != Stage::Whole
}
/// The blades away from the spear (`RenderInFront` 1400bc5c0).
pub fn blades(player: &Player, fig: Figure) -> Vec<Sprite<'static>> {
    if !bare_shaft(player) || fig.shadow {
        return Vec::new();
    }
    let dir = if player.facing_left { -1. } else { 1. };
    let body = Body { middle: fig.center, bottom: fig.bottom, dir, ..Body::of(player) };
    let unseen = player.looks()[1] == STEALTH_DEVICE;
    let hand = if unseen { body.at(0., -8.) } else { long_hand(body, player.pose.angles[1]) };
    let spear = &player.clothing_punches.weapons.spear;
    spear
        .blades(hand, dir)
        .map(|(at, x, angle)| Sprite {
            angle,
            flipped: player.facing_left,
            ..Sprite::new(P10, [x, 1], at, 1, fig.tint)
        })
        .into()
}
pub fn sheets(id: u16) -> &'static [&'static str] {
    if id == SPEAR { &[P10] } else { &[] }
}

#[cfg(test)]
#[path = "weapons_tests.rs"]
mod tests;
