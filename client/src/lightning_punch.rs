// SPDX-License-Identifier: MIT
//! Lightning weapons and the other punches that need only the older particles.
//! Addresses are in the 5.63 runtime dump; "5.43" marks what was read only there.
//!
//! - The spear family (47, 49, 148, 150) `1403ef150`, the Sun Blade (131) `1403efc50` and the
//!   spirit spear (135) `1403eb930`.
//! - Red, blue, purple and spirit lightning in `Particle::Init` `1408416b0` (`14084474b`,
//!   `140844673`), `Update` `140858220` (`14085c709`, `14085c476`) and `Render` `1408467a0`.
//! - Shots of the shoulder items `1403e8192`, their particle `14084345b`, `14085aa24`, `140851483`.
//! - Punch types that clothes replace `1403c49fb`, `1403e7f0f`.
//! - Eye beam arms `1403ebe20`, missile feet `1403ed5f0`.
//! - The floating hand items 3124 and 9356 `1404140be`.
//! - Riders that sit higher `140403197`.
use crate::{
    assets::TextureData,
    avatar::{Camera, Player},
    avatar_animation::approach_angle,
    clothing::effects::Sprite,
    emotes::Rand,
    items::ItemInfo,
    particles::{Add, Particle, Scene, sprite},
    render::Canvas,
    weapon_punch::Shot,
};
use std::{collections::HashMap, f32::consts::TAU};

const HAT: usize = 0;
const PANTS: usize = 2;
const SHOES: usize = 3;
const FACE: usize = 4;
const HAND: usize = 5;
const CHEST: usize = 8;

const SPEAR: u8 = 47;
const TRIDENT: u8 = 49;
const SUN_BLADE: u8 = 131;
const LIGHTNING_BALL: u8 = 133;
const SPIRIT_SPEAR: u8 = 135;
const GAUNTLETS: u8 = 148;
const DOOM_STAFF: u8 = 150;

const WATER: i32 = 0x47;
const RED_BEAM: i32 = 0x8b;
const RED_BALL: i32 = 0x8c;
const BLUE_BEAM: i32 = 0x147;
const BLUE_BALL: i32 = 0x148;
const SPIRIT_BEAM: i32 = 0x14a;
const SPIRIT_BALL: i32 = 0x14b;
const PURPLE_BEAM: i32 = 0x16b;
const PURPLE_BALL: i32 = 0x16c;
const SCARF_FLAME: i32 = 0x5e;
const AMULET_FORCE: i32 = 0xf2;

const CELESTIAL_LANCE: u16 = 5276;
const SUN_BLADE_ITEM: u16 = 8944;

fn direction(degrees: f32) -> [f32; 2] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [cos, sin]
}
fn bearing(from: [f32; 2], to: [f32; 2]) -> f32 {
    (to[1] - from[1]).atan2(to[0] - from[0]).to_degrees().rem_euclid(360.)
}
fn length(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
fn wave(ms: u64, period: u64) -> f32 {
    ((ms % period) as f32 / period as f32 * TAU).sin()
}
fn ghost(player: &Player) -> bool {
    player.state[0] & 1 << 16 != 0
}
fn side(player: &Player) -> f32 {
    if player.facing_left { -1. } else { 1. }
}
/// The middle of the player's feet.
fn feet_spot(player: &Player) -> [f32; 2] {
    [player.position[0] + player.size[0] * 0.5, player.position[1] + player.size[1]]
}
fn near(rand: &mut Rand, at: [f32; 2], reach: f32) -> [f32; 2] {
    at.map(|v| v + rand.float(-reach, reach))
}

// ---- Particles ----

fn beam(kind: i32) -> bool {
    matches!(kind, RED_BEAM | BLUE_BEAM | SPIRIT_BEAM | PURPLE_BEAM)
}
fn ball(kind: i32) -> bool {
    matches!(kind, RED_BALL | BLUE_BALL | SPIRIT_BALL | PURPLE_BALL)
}
/// Whether this module has the particle type.
pub fn known(kind: i32) -> bool {
    beam(kind) || ball(kind) || kind == AMULET_FORCE
}

/// `frame` of a beam: two bits that mirror it, and one that picks blue's second cell. All are
/// new every frame.
const ACROSS: i32 = 1;
const UPRIGHT: i32 = 2;
const SECOND: i32 = 4;
/// `frame` of red lightning: the owner's weapon gives it other cells.
const RECOLOURED: i32 = 8;

/// Fills in a new particle. False for a type of another module.
pub fn init(p: &mut Particle, arg: Add, rand: &mut Rand) -> bool {
    match p.kind {
        kind if beam(kind) => {
            p.life = 0.2;
            p.value = arg.value / 32.;
            p.value2 = 1.;
            p.frame = rand.int(0, 8);
        }
        kind if ball(kind) => {
            p.life = 0.3;
            p.angle = rand.float(0., 360.);
        }
        AMULET_FORCE => {
            let aim = direction(arg.angle + rand.float(-5., 5.));
            p.vel = aim.map(|v| rand.float(-20., 20.) + v * arg.value / 0.2);
            p.angle = 0.;
            p.value = 0.1;
            p.value2 = 1.;
            p.life = 0.4;
        }
        _ => return false,
    }
    true
}

/// One frame, after the particle moved and aged. `None` for a type of another module, otherwise
/// whether it lives on.
pub fn update(p: &mut Particle, dt: f32, scene: &Scene, rand: &mut Rand) -> Option<bool> {
    match p.kind {
        kind if beam(kind) => {
            p.value2 -= dt * 5.;
            p.frame = rand.int(0, 8);
        }
        kind if ball(kind) => {
            p.angle += dt * 360.;
            p.value -= dt * 6.;
            p.frame = 0;
            if p.value < 0. {
                return Some(false);
            }
        }
        AMULET_FORCE => {
            p.value += dt * 5.;
            p.value2 -= dt * 2.5;
            if p.value2 < 0. {
                return Some(false);
            }
            if p.life < 0.2 {
                p.vel = [0., -60.];
            }
        }
        _ => return None,
    }
    let hand = match p.kind {
        RED_BEAM | RED_BALL => (scene.hold)(p.hit).map_or(0, |hold| hold.item),
        _ => 0,
    };
    if hand == CELESTIAL_LANCE || p.kind == RED_BEAM && hand == SUN_BLADE_ITEM {
        p.frame |= RECOLOURED;
    }
    Some(p.life > 0.)
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Part {
    sheet: &'static str,
    cell: [u32; 2],
    at: [f32; 2],
    size: [f32; 2],
    opacity: f32,
    additive: bool,
}

fn part(p: &Particle) -> Option<Part> {
    const ONE: &str = "game/particles.rttex";
    const TWO: &str = "game/particles2.rttex";
    let recoloured = p.frame & RECOLOURED != 0;
    if p.kind == AMULET_FORCE {
        let (size, opacity) = ([p.value; 2], p.value2);
        return Some(Part { sheet: ONE, cell: [4, 1], at: p.pos, size, opacity, additive: false });
    }
    if beam(p.kind) {
        let (sheet, cell, thick) = match p.kind {
            RED_BEAM => (ONE, [7, if recoloured { 14 } else { 7 }], 1.),
            BLUE_BEAM => (TWO, [if p.frame & SECOND != 0 { 3 } else { 2 }, 4], 0.5),
            SPIRIT_BEAM => (TWO, [0, 4], 1.),
            _ => (TWO, [2, 14], 1.),
        };
        // It reaches from its position to the target.
        let aim = direction(p.angle);
        let at = [p.pos[0] + aim[0] * p.value * 16., p.pos[1] + aim[1] * p.value * 16.];
        return Some(Part { sheet, cell, at, size: [p.value, thick], opacity: p.value2, additive: true });
    }
    if !ball(p.kind) {
        return None;
    }
    let (sheet, cell) = match p.kind {
        RED_BALL => (ONE, if recoloured { [8, 14] } else { [11, 7] }),
        BLUE_BALL => (TWO, [11, 4]),
        SPIRIT_BALL => (TWO, [1, 4]),
        _ => (TWO, [3, 14]),
    };
    // It grows to half a cell and is gone.
    Some(Part { sheet, cell, at: p.pos, size: [(1. - p.value) * 0.5; 2], opacity: 1., additive: true })
}

/// Draws a particle. False for a type of another module.
pub fn draw(p: &Particle, canvas: &mut Canvas, textures: &HashMap<String, TextureData>, camera: &Camera) -> bool {
    let Some(part) = part(p) else { return false };
    if let Some(texture) = textures.get(part.sheet) {
        let (across, upright) = (p.frame & ACROSS != 0, p.frame & UPRIGHT != 0);
        // Upside down is a mirror image turned by half a circle.
        let turn = if upright { 180. } else { 0. };
        let tint = [255, 255, 255, (part.opacity.clamp(0., 1.) * 255.) as u8];
        canvas.additive = part.additive;
        sprite(canvas, texture, camera, part.cell, part.at, part.size, tint, p.angle + turn, across != upright);
        canvas.additive = false;
    }
    true
}

// ---- Shots ----

/// Lightning strikes this often while the weapon is held out.
const STRIKE: f32 = 0.04;

/// One strike of a lightning weapon and the time until the next. `None` for other punches.
/// Call it while the punch is younger than 0.2 s.
pub fn burn(kind: u8, player: &Player, target: [f32; 2], elapsed: f32, rand: &mut Rand) -> Option<(Vec<Shot>, f32)> {
    let ([middle, bottom], dir) = (feet_spot(player), side(player));
    let shot = |kind, at, angle, value, hit| Shot { kind, at, add: Add { angle, value, value2: 0., hit } };
    let id = player.net_id;
    // A beam that starts 4 px behind its ball.
    let pair = |[red, ball]: [i32; 2], at: [f32; 2], angle, reach| {
        vec![shot(red, [at[0] - 4. * dir, at[1]], angle, reach, id), shot(ball, at, angle, 1., id)]
    };
    let shots = match kind {
        SPEAR | TRIDENT | GAUNTLETS | SUN_BLADE => {
            let ahead = if kind == SUN_BLADE { 10. } else { 5. };
            let from = [middle + ahead * dir, bottom - 20.];
            let aim = near(rand, target, 12.);
            let (angle, reach) = (bearing(from, aim), length(from, aim));
            match kind {
                TRIDENT => {
                    let [x, y] = near(rand, from, 3.);
                    vec![shot(WATER, [x - 4. * dir, y], angle, reach, 0)]
                }
                // Aimed from the shoulder but drawn from the hands.
                GAUNTLETS => pair([BLUE_BEAM, BLUE_BALL], [from[0], bottom - 13.], angle, reach),
                _ => pair([RED_BEAM, RED_BALL], from, angle, reach),
            }
        }
        DOOM_STAFF => {
            // The staff needs a moment to come forward.
            if elapsed < 0.05 {
                return Some((Vec::new(), 0.));
            }
            // Where the floating staff ends up: 55 px ahead, 70 while its owner walks, with the
            // crystal 16 px behind and 34 px above. The original's staff eases there.
            let ahead = if player.velocity[0] == 0. { 55. - 16. } else { 70. - 16. + 10. };
            let from = [middle + ahead * dir, bottom - 39.];
            let aim = near(rand, target, 12.);
            let (angle, reach) = (bearing(from, aim), length(from, aim));
            vec![shot(PURPLE_BEAM, from, angle, reach, id), shot(PURPLE_BALL, from, angle, 1., id)]
        }
        // The Lightning Ball, from anywhere around the head (`1403e78b0`, type 133).
        LIGHTNING_BALL => {
            let [sx, sy] = crate::clothing::area_items::scale(player);
            let (ahead, above) = (rand.int(0, 18) as f32, rand.int(0, 8) as f32 + 32.);
            let from = [middle + ahead * dir * sx, bottom - above * sy];
            let aim = near(rand, target, 12.);
            pair([BLUE_BEAM, BLUE_BALL], from, bearing(from, aim), length(from, aim))
        }
        SPIRIT_SPEAR => {
            if player.extra.seat.sitting {
                return Some((Vec::new(), STRIKE));
            }
            // The spirit behind the wearer is 1.3 times as big and stretched by a fall. It also
            // breathes by 0.05, which is left out here.
            let stretch = (player.velocity[1] / 2000.).abs().min(0.5);
            let (sx, sy) = (1.3 - stretch, 1.3 + stretch);
            let y = bottom - sy * 14. - sy * 40.;
            [middle - 6. * sx * dir, middle + 8. * sx * dir]
                .into_iter()
                .flat_map(|x| {
                    let (angle, reach) = (bearing([x, y], target), length([x, y], target));
                    [shot(SPIRIT_BEAM, [x, y], angle, reach, id), shot(SPIRIT_BALL, [x, y], angle, 1., id)]
                })
                .collect()
        }
        _ => return None,
    };
    Some((shots, STRIKE))
}

/// The scarf and the amulet that fire along with every punch. The original does so each time its
/// timer of 0.1 s runs out (5.43); here the time counts from the start of the punch.
pub fn shoulder_shots(
    kind: u8,
    player: &Player,
    target: [f32; 2],
    elapsed: f32,
    dt: f32,
    rand: &mut Rand,
) -> Vec<Shot> {
    let (shot, height) = match player.clothing[CHEST] {
        4590 => (SCARF_FLAME, 40.),
        6260 => (AMULET_FORCE, 12.),
        _ => return Vec::new(),
    };
    let due = elapsed == 0. || (elapsed / 0.1).floor() != ((elapsed - dt) / 0.1).floor();
    let transformed = matches!(
        crate::clothing::transformations::form(player),
        Some(crate::clothing::transformations::Form::Robot | crate::clothing::transformations::Form::Diamond)
    );
    if !due
        || kind == crate::weapon_punch::MUSIC
        || ghost(player)
        || player.invisible
        || player.looks()[FACE] == 0x10c0
        || transformed
        || crate::body_effects::fighter(player)
    {
        return Vec::new();
    }
    let [middle, bottom] = feet_spot(player);
    let from = [middle + 4. * side(player), bottom - height];
    let aim = near(rand, target, 6.);
    let add = Add { angle: bearing(from, aim), value: length(from, aim), ..Add::default() };
    vec![Shot { kind: shot, at: from, add }]
}

/// `shoulder_shots` of a plain punch, which `weapon_punch::update` has nothing else to do for.
pub fn plain_shots(player: &Player, rand: &mut Rand, dt: f32) -> Vec<Shot> {
    match player.pose.interaction.as_ref() {
        Some(a) if !a.build && a.elapsed <= 0.25 => shoulder_shots(0, player, a.target, a.elapsed, dt, rand),
        _ => Vec::new(),
    }
}

// ---- Punch types ----

/// The punch type after shoes, hats and transformations have had their say. The chaos wand and
/// the balloons come after this.
pub fn punch_type(player: &Player, kind: u8) -> u8 {
    use crate::clothing::transformations::{Form, form};
    let looks = player.looks();
    let mut kind = if player.extra.seat.sitting && matches!(kind, 139 | 140) { 0 } else { kind };
    if crate::body_effects::fighter(player)
        && (crate::body_effects::fighter_hides_body(player) || looks[HAND] == 10288 && kind == 17)
    {
        kind = if looks[SHOES] == 9136 { 139 } else { 140 };
    }
    let changed = player.body.may_2019 & (0x297a | 1 << 6 | 1 << 11) != 0 || player.state[1] & 1 << 19 != 0;
    if looks[HAT] == 10232 && matches!(looks[SHOES], 9136 | 9138) && !changed {
        kind = 41;
    }
    match form(player) {
        Some(Form::Robot) => 98,
        Some(Form::Diamond) => 181,
        _ => kind,
    }
}

/// What replaces the punch type last of all, before a disguise takes it away.
pub fn late_type(player: &Player, kind: u8) -> u8 {
    let may = player.body.may_2019;
    if may & 1 << 7 != 0 || kind == 151 && player.state[1] & 1 << 10 != 0 {
        return 0;
    }
    if may & 1 << 19 != 0 {
        return 245;
    }
    match player.clothing[HAND] {
        0x2ac8 if may & 1 << 18 != 0 => 207,
        0x2aca if may & 1 << 18 != 0 => 215,
        0x2acc if may & 1 << 18 != 0 => 213,
        0x2ace if may & 1 << 18 != 0 => 214,
        0x2ad0 if may & 1 << 18 != 0 => 212,
        _ => kind,
    }
}

// ---- Poses ----

/// Turns the arms for one frame. False for punches of `weapon_punch::arms`. `looks` are the
/// clothes as they are shown.
pub fn arms(arm: &mut [f32; 2], kind: u8, looks: &[u16; 9], dt: f32) -> bool {
    match kind {
        // They stay where the start of the punch put them.
        SPEAR | TRIDENT | SUN_BLADE | GAUNTLETS => {}
        DOOM_STAFF => {
            approach_angle(&mut arm[1], 250., dt * 1800.);
        }
        // Eyes on stalks look by themselves; the arm goes down.
        1 | 10 | 87 if looks[FACE] == 8354 => {
            approach_angle(&mut arm[0], 0., dt * 900.);
            approach_angle(&mut arm[1], 0., dt * 900.);
        }
        _ => return false,
    }
    true
}

/// Missiles press their shooter down for a moment. False for other punches.
pub fn missile_feet(kind: u8, elapsed: f32, bob: &mut [f32; 2], targets: &mut [f32; 2], dt: f32) -> bool {
    if !matches!(kind, 20 | 98) {
        return false;
    }
    let (to, speed) = if elapsed < 0.2 { (2., 100.) } else { (0., 600.) };
    *targets = [to; 2];
    for bob in bob {
        *bob = if elapsed > 0.25 { 0. } else { *bob + (to - *bob).clamp(-dt * speed, dt * speed) };
    }
    true
}

// ---- Floating hand items ----

/// The Soul Orb and the Magic Stones float around the hand instead of being held: the picture
/// and, for items that pulse, the next cell over it. `root` is where held items are fastened.
/// An Orb of Time changes the Soul Orb (`clothing::ancestral::soul_orb`).
pub fn stones<'a>(
    player: &Player,
    item: &'a ItemInfo,
    root: [f32; 2],
    tint: [u8; 4],
    ms: u64,
) -> Option<Vec<Sprite<'a>>> {
    if !matches!(item.id, 3124 | 9356) {
        return None;
    }
    let dir = side(player);
    let arm = dir * player.pose.angles[1] + 90.;
    let (out, across) = (direction(arm), direction(arm - 90. * dir));
    // The hand: 6 px down the arm from a point 2 px below `root`, and 4 px to its side.
    let hand = [root[0] + out[0] * 6. + across[0] * 4., root[1] + 2. + out[1] * 6. + across[1] * 4.];
    let aside = match item.id {
        9356 if player.facing_left => -20.,
        9356 => 14.,
        _ => 0.,
    };
    let anchor = [
        hand[0] + wave(ms, 3000) * 4. + out[0] * 8. + aside,
        hand[1] + wave(ms, 2753) * 4. + out[1] * 8. - 3.,
    ];
    let first = Sprite {
        asset: std::str::from_utf8(&item.texture).unwrap_or_default(),
        cell: [u32::from(item.texture_x), u32::from(item.texture_y)],
        size: [32; 2],
        anchor,
        alignment: 1,
        scale: [1.; 2],
        tint,
        angle: 0.,
        pivot: [0.; 2],
        flipped: false,
        additive: false,
    };
    let mut pictures = vec![first];
    if matches!(item.visual_effect, 19 | 45) {
        let period = if item.audio_volume == 0 { 2500 } else { u64::from(item.audio_volume) };
        let alpha = (wave(ms + period / 10 + period / 13 * 10, period) + 1.) * 0.5 * 255.;
        let [r, g, b, _] = tint;
        let cell = [first.cell[0] + 1, first.cell[1]];
        pictures.push(Sprite { cell, tint: [r, g, b, alpha as u8], ..first });
    }
    Some(crate::clothing::ancestral::soul_orb(player, item.id as u16, ms, pictures))
}

// ---- Riders ----

/// How far down the figure is drawn on these vehicles (negative is up). The vehicle stays.
pub fn rider_lift(player: &Player) -> f32 {
    let looks = player.looks();
    if ghost(player) || crate::clothing::transformations::form(player).is_some() {
        return 0.;
    }
    match looks[SHOES] {
        8898 | 8900 | 8902 | 8904 => -2.,
        6376 | 7950 => -3.,
        7296 | 7298 | 7918 | 8952 => -4.,
        7384 if looks[PANTS] != 0xd88 => -6.,
        _ => 0.,
    }
}
/// How far below its place the vehicle itself is drawn.
pub fn rider_shoes(player: &Player) -> f32 {
    match player.looks()[SHOES] {
        8956 | 8958 if !ghost(player) => 2.,
        _ => 0.,
    }
}

#[cfg(test)]
#[path = "lightning_punch_tests.rs"]
mod tests;
