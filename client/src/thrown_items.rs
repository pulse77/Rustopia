// SPDX-License-Identifier: MIT
//! Punches that throw a beach ball, a watermelon or snow, the balls and the yo-yo in the hand, the
//! arms that carry a battle egg or beat with hand-held wings, the flashes of the Superstar Shades,
//! and the after-images and the ring that `AvatarRenderer::OnRender` draws around an avatar.
//!
//! 5.63: punches 1403b6850, 1403b71a0 and 1403b6c00, splash 1403b73f0, particles 1408416b0 (start),
//! 140858220 (movement) and 1408467a0 (picture), `RenderFrontArm` 140410d40, `RenderStaticBeachBall`
//! 140423600, egg 1403dda22, `UpdateJump` 1403e6770, `UpdateSuperstarShades` 1403f1530, `OnRender`
//! 140400bc0. Statements marked "5.43" were not checked in 5.63, and nothing here was compared with
//! the running game.
//!
//! Only what a punch draws is here. Projectiles that the server or the client moves through the
//! world and that hit something are another system and are not ported.
use crate::{
    assets::TextureData,
    avatar::{Camera, Player},
    avatar_animation::{AnimationState, approach_angle},
    clothing::effects::{Figure, Sprite},
    emotes::{Emote, Rand},
    items::ItemDatabase,
    particles::{self, Add, Particle},
    render::Canvas,
    weapon_punch::Shot,
};
use crate::render::Rect;
use std::{collections::HashMap, f32::consts::TAU, ops::Range};

const MAIN: &str = "game/particles.rttex";
const PARTICLES2: &str = "game/particles2.rttex";
const BALL_SHEET: &str = "game/player_handitem5_icon.rttex";
/// Sheets that no item names as its own.
pub const ASSETS: [&str; 3] = [MAIN, PARTICLES2, BALL_SHEET];

const BEACH_BALL_PUNCH: u8 = 82;
const WATERMELON_PUNCH: u8 = 83;
const SNOWFLAKE_PUNCH: u8 = 100;

const BEACH_BALL_SHOT: i32 = 0xf4;
const SNOW: i32 = 0x108;
const SNOW_FLASH: i32 = 0x109;
/// The pellets and the flash of a shotgun, which `particles` has.
const PELLET: i32 = 0x1e;
const PELLET_FLASH: i32 = 0x10;

const SHIRT: usize = 1;
const SHOES: usize = 3;
const FACE: usize = 4;
const HAND: usize = 5;
const BACK: usize = 6;
const HAIR: usize = 7;

const BASKETBALL: u16 = 2890;
const YO_YO: u16 = 4278;
const BEACH_BALL: u16 = 6308;
const TURKEY_WINGS: u16 = 7350;
const FLAMINGO_WINGS: u16 = 9742;
const SUPERSTAR_SHADES: u16 = 9250;
/// A back item with which the flash of the shades fades faster.
const FASTER_FADE: u16 = 12638;
const ANGELIC_AURA: u16 = 13408;
const UV_AURA: u16 = 11050;
const RING_OF_WATER: u16 = 2970;
const CHAOS_CORRUPTION: u16 = 8488;
const URANIUM_CHAIR: u16 = 9080;
const STEALTH_DEVICE: u16 = 10048;

const GHOST: u32 = 1 << 16;
/// The avatar shakes in green, as it does on the Uranium Chair.
const IRRADIATED: u32 = 1 << 19;
/// `m_battleFlagInHand` of somebody with an egg.
const EGG: u8 = 5;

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
/// A sine of the given period.
fn pulse(ms: u64, period: u64) -> f32 {
    ((ms % period) as f32 / period as f32 * TAU).sin()
}
fn ghost(player: &Player) -> bool {
    player.state[0] & GHOST != 0
}

// ---- Punches ----

/// The sound of the three punches, before `weapon_sfx` replaces it.
pub fn sound(kind: u8) -> Option<&'static str> {
    match kind {
        BEACH_BALL_PUNCH => Some("audio/arrow_thwip.wav"),
        WATERMELON_PUNCH | SNOWFLAKE_PUNCH => Some("audio/splat.wav"),
        _ => None,
    }
}

/// What a punch throws, and the angle it gives to the front arm.
#[derive(Clone, Debug, PartialEq)]
pub struct Throw {
    pub shots: Vec<Shot>,
    pub arm: Option<f32>,
}

/// `None` for every other punch type.
pub fn throw(kind: u8, player: &Player, target: [f32; 2], rand: &mut Rand) -> Option<Throw> {
    let middle = player.position[0] + player.size[0] * 0.5;
    let bottom = player.position[1] + player.size[1];
    let side = if player.facing_left { -1. } else { 1. };
    let [pellet, flash] = match kind {
        BEACH_BALL_PUNCH => {
            let at = [middle - 7. * side, bottom - 14.];
            let add = Add { angle: bearing(at, target), value: length(at, target), ..Add::default() };
            return Some(Throw { shots: vec![Shot { kind: BEACH_BALL_SHOT, at, add }], arm: None });
        }
        WATERMELON_PUNCH => [PELLET, PELLET_FLASH],
        SNOWFLAKE_PUNCH => [SNOW, SNOW_FLASH],
        _ => return None,
    };
    let (from, arm) = match crate::furniture::chair_position(player) {
        Some([x, y]) => {
            let left = middle > target[0];
            let flipped = player.extra.seat.flipped;
            let x = x + if left { -3. } else { 3. } + if flipped { -10. } else { -1.5 };
            ([x, y - 20.], if left == flipped { 330. } else { 30. })
        }
        None => ([middle + 5. * side, bottom - 20.], 30.),
    };
    Some(Throw { shots: splash(pellet, flash, from, target, rand), arm: Some(arm) })
}

/// `AddParticle_SplashShotgunBullets`: five scattered pellets and a flash.
fn splash(pellet: i32, flash: i32, from: [f32; 2], target: [f32; 2], rand: &mut Rand) -> Vec<Shot> {
    let (angle, reach) = (bearing(from, target), length(from, target));
    let mut shots = Vec::with_capacity(6);
    for _ in 0..5 {
        let angle = angle + rand.float(-15., 15.);
        let aim = direction(angle);
        let at = [0, 1].map(|i| from[i] + aim[i] * 10. + rand.float(-4., 4.));
        let value = reach + rand.float(-10., 10.);
        shots.push(Shot { kind: pellet, at, add: Add { angle, value, ..Add::default() } });
    }
    shots.push(Shot { kind: flash, at: from, add: Add { angle, value: reach, ..Add::default() } });
    shots
}

// ---- Their particles ----

/// Whether this module has the particle type.
pub fn known(kind: i32) -> bool {
    matches!(kind, BEACH_BALL_SHOT | SNOW | SNOW_FLASH)
}

/// Fills in a new particle, which has its position, angle and `hit`. False for a type of another
/// module.
pub fn init(p: &mut Particle, arg: Add, rand: &mut Rand) -> bool {
    match p.kind {
        BEACH_BALL_SHOT => {
            p.life = 0.25;
            p.value = 1.;
            p.frame = 0;
            p.vel = direction(arg.angle).map(|v| v * arg.value * 4.);
            p.angle = rand.float(0., 360.);
        }
        SNOW => {
            p.life = 0.5;
            p.value2 = 1.;
            p.frame = 0;
            p.vel = direction(arg.angle).map(|v| v * arg.value * 4.);
        }
        SNOW_FLASH => {
            p.life = 0.1;
            p.value = 1.;
        }
        _ => return false,
    }
    true
}

/// One frame, after the particle moved and aged. `None` for a type of another module, otherwise
/// whether it lives on.
pub fn update(p: &mut Particle, dt: f32, rand: &mut Rand) -> Option<bool> {
    match p.kind {
        // The ball flies to the target, then bounces back and fades.
        BEACH_BALL_SHOT => {
            let turn = if p.vel[0] >= 0. { 720. } else { -720. };
            p.angle = (p.angle + dt * turn).rem_euclid(360.);
            if p.frame != 0 {
                p.vel[1] += dt * 100.;
                p.value -= dt;
            } else if p.life <= 0. {
                p.frame = 1;
                p.life = 1.;
                let back = rand.float(5., 150.);
                p.vel = [if p.vel[0] <= 0. { back } else { -back }, rand.float(-150., 0.)];
            }
        }
        // Halfway through its life the flake has arrived and bursts.
        SNOW if p.life <= 0.25 => {
            p.vel = [0.; 2];
            p.frame = 1;
            p.value2 -= dt * 4.;
            p.angle = rand.float(0., 360.);
        }
        SNOW => {}
        SNOW_FLASH => p.value -= dt * 10.,
        _ => return None,
    }
    Some(p.life > 0.)
}

struct Look {
    sheet: &'static str,
    cell: [u32; 2],
    size: f32,
    opacity: f32,
    angle: f32,
    flipped: bool,
}
fn look(p: &Particle) -> Option<Look> {
    let snow = |cell, size, opacity, angle| Look { sheet: PARTICLES2, cell, size, opacity, angle, flipped: false };
    Some(match p.kind {
        BEACH_BALL_SHOT => Look {
            sheet: BALL_SHEET,
            cell: [3, 6],
            size: 1.,
            opacity: p.value,
            angle: p.angle,
            flipped: p.vel[0] < 0.,
        },
        SNOW if p.frame == 0 => snow([9, 7], 1., 1., p.angle - 90.),
        SNOW => snow([10, 7], p.value2, 1., p.angle),
        SNOW_FLASH => snow([11, 7], 1., p.value, p.angle - 90.),
        _ => return None,
    })
}

/// Draws a particle. False for a type of another module.
pub fn draw(p: &Particle, canvas: &mut Canvas, textures: &HashMap<String, TextureData>, camera: &Camera) -> bool {
    let Some(look) = look(p) else { return false };
    if let Some(texture) = textures.get(look.sheet) {
        let tint = [255, 255, 255, (look.opacity.clamp(0., 1.) * 255.) as u8];
        particles::sprite(canvas, texture, camera, look.cell, p.pos, [look.size; 2], tint, look.angle, look.flipped);
    }
    true
}

// ---- Balls in the hand ----

fn rests_in_hand(player: &Player) -> bool {
    matches!(player.looks()[HAND], BASKETBALL | YO_YO | BEACH_BALL)
}
/// The front arm of somebody who sits with a ball or a yo-yo, in place of the pose's own.
pub fn sitting_arm(player: &Player) -> Option<f32> {
    let punching = player.pose.interaction.as_ref().is_some_and(|a| !a.build);
    (player.extra.seat.sitting && !punching && rests_in_hand(player)).then_some(240.)
}

/// The ball or yo-yo in the hand of `player`, back to front, in place of the ordinary picture of
/// the item. `None` for any other item; nothing at all while it is thrown.
pub fn ball<'a>(player: &Player, db: &'a ItemDatabase, fig: Figure, scale: [f32; 2]) -> Option<Vec<Sprite<'a>>> {
    let id = player.looks()[HAND];
    if !rests_in_hand(player) {
        return None;
    }
    let pose = &player.pose;
    if pose.interaction.as_ref().is_some_and(|a| !a.build) {
        return Some(Vec::new());
    }
    let item = db.records.get(usize::from(id))?;
    let asset = std::str::from_utf8(&item.texture).ok()?;
    let left = player.facing_left;
    let side = if left { -1. } else { 1. };
    let sitting = player.extra.seat.sitting;
    let arm = side * sitting_arm(player).unwrap_or(pose.angles[1]);
    let hand = [fig.center - 7. * side, fig.bottom - 12.];
    let mut ball = Sprite {
        asset,
        cell: [u32::from(item.texture_x), u32::from(item.texture_y)],
        size: [32; 2],
        anchor: hand,
        alignment: 1,
        scale,
        tint: fig.tint,
        angle: 0.,
        pivot: [0.; 2],
        flipped: false,
        additive: false,
    };
    // `by` pixels down the arm, then `up` pixels higher.
    let down_arm = |by: f32, up: f32| {
        let aim = direction(arm + 90.);
        [hand[0] + aim[0] * by * scale[0], hand[1] + (aim[1] * by - up) * scale[1]]
    };
    if id == BEACH_BALL {
        ball.angle = arm;
        if sitting {
            ball.anchor = if left { down_arm(23., 0.) } else { down_arm(9., 9.) };
        } else {
            let across = direction(arm);
            ball.anchor = [0, 1].map(|i| hand[i] + across[i] * 2. * side * scale[i]);
            ball.alignment = 5;
            ball.pivot = [0., 1.];
            ball.flipped = left;
        }
        return Some(vec![ball]);
    }
    let ms = fig.ms;
    let still = pose.interaction.is_none() && matches!(pose.state, AnimationState::Idle | AnimationState::Walk);
    let held = down_arm(8., 3.);
    ball.anchor = held;
    if id == BASKETBALL {
        if still && !sitting {
            let bounce = (pulse(ms, 400) + 1.) * 0.5;
            ball.anchor = [fig.center + 6. * side, fig.bottom - 12. + 8. * bounce];
            ball.angle = (ms * 360 / 2000 % 360) as f32;
        }
        return Some(vec![ball]);
    }
    ball.flipped = left;
    let dance = pose.emote().filter(|emote| {
        matches!(emote, Emote::Dance | Emote::Dab | Emote::Floss | Emote::March | Emote::Dance3)
    });
    // The silhouette rests in the hand (read as the meaning of the forced colour, inferred).
    if sitting || fig.shadow || !(still || dance.is_some()) {
        return Some(vec![ball]);
    }
    let low = fig.bottom - 12.;
    ball.anchor = match dance {
        Some(Emote::Dance) => [fig.center + 24. * pulse(ms + 400, 800), low + 24. * pulse(ms, 800)],
        Some(Emote::Dab) if matches!(pose.phase, 1 | 3) => {
            // Facing right the clock runs backwards, as an unsigned 32-bit number.
            let turned = if left { ms as u32 } else { (ms as u32).wrapping_neg() }.wrapping_add(400);
            [fig.center - 10. * side + 24. * pulse(turned.into(), 800), low + 24. * pulse(ms, 800)]
        }
        _ => [fig.center + 6. * pulse(ms, 1600), low + 8. * (pulse(ms, 800) + 1.)],
    };
    ball.cell[0] += (ms / 100 & 1) as u32;
    // The string is one white pixel of the particle sheet, stretched.
    let string = Sprite {
        asset: MAIN,
        cell: [146, 4],
        size: [1; 2],
        anchor: [0, 1].map(|i| (held[i] + ball.anchor[i]) * 0.5),
        alignment: 1,
        scale: [1., length(held, ball.anchor)],
        tint: [235, 235, 235, 255],
        angle: bearing(held, ball.anchor) - 90.,
        pivot: [0.; 2],
        flipped: false,
        additive: false,
    };
    Some(vec![string, ball])
}

// ---- Arms ----

/// Both arms hold the egg of a battle. Runs last, after everything else that moves the arms.
pub fn carry_egg(player: &mut Player, dt: f32) {
    if player.extra.battle.flag == EGG {
        for (angle, target) in player.pose.angles.iter_mut().zip([270., 280.]) {
            approach_angle(angle, target, dt * 5000.);
        }
    }
}

/// Target and degrees per second of each arm that beats with wings held in the hand. `before` are
/// the arm angles from before the pose update.
pub fn wing_arms(player: &Player, before: [f32; 2]) -> [Option<(f32, f32)>; 2] {
    let wings = matches!(player.looks()[HAND], TURKEY_WINGS | FLAMINGO_WINGS);
    if !wings || ghost(player) || player.pose.state != AnimationState::Air {
        return [None; 2];
    }
    // The ordinary target, which only counts when an arm is exactly between the two.
    let plain = if player.velocity[1] <= 0. { 200. } else { 330. };
    let beat = |angle: f32, middle: f32, below: f32, above: f32| {
        let target = if angle < middle {
            below
        } else if angle > middle {
            above
        } else {
            plain
        };
        Some((target, 500.))
    };
    [beat(before[0], 270., 270., 180.), beat(before[1], 90., 135., 45.)]
}

// ---- Superstar Shades ----

/// How the picture of an avatar is recoloured.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tone {
    saturation: f32,
    brightness: f32,
    contrast: f32,
}
impl Tone {
    const PLAIN: Self = Self { saturation: 1., brightness: 1., contrast: 0. };
    const FLASH: Self = Self { saturation: 0.5, brightness: 4., contrast: -0.75 };

    fn of([saturation, brightness, contrast]: [f32; 3]) -> Self {
        Self { saturation, brightness, contrast }
    }
    /// `apply` as a matrix; the clamp is left to the shader.
    fn colours(self) -> crate::gpu_list::Colours {
        let weights = [0.3086, 0.6094, 0.082];
        std::array::from_fn(|i| {
            std::array::from_fn(|j| match j {
                3 => self.contrast,
                _ => self.brightness * (f32::from(u8::from(i == j)) * self.saturation + weights[j] * (1. - self.saturation)),
            })
        })
    }
    /// Colours are from 0 to 1.
    fn apply(self, colour: [f32; 3]) -> [f32; 3] {
        let [r, g, b] = colour.map(|v| v * self.brightness);
        let grey = (r * 0.3086 + g * 0.6094 + b * 0.082) * (1. - self.saturation);
        [r, g, b].map(|v| (v * self.saturation + grey + self.contrast).clamp(0., 1.))
    }
}

/// The camera flashes on somebody with the Superstar Shades. Their two emitters are in
/// `clothing::hand_emitters::flash`.
#[derive(Clone, Debug)]
pub struct Shades {
    tone: Tone,
    /// Clock of the next flash.
    next: u64,
    /// Flashes left before the next long pause.
    left: i32,
    rand: Rand,
}
impl Default for Shades {
    fn default() -> Self {
        Self { tone: Tone::PLAIN, next: 0, left: 0, rand: Rand::default() }
    }
}
impl Shades {
    /// `now` is the application clock in milliseconds. True when a camera flashes.
    pub fn update(&mut self, player: &Player, now: u64, dt: f32) -> bool {
        if !dt.is_finite() || dt <= 0. {
            return false;
        }
        let looks = player.looks();
        let flashes = looks[FACE] == SUPERSTAR_SHADES && now > self.next;
        if flashes {
            self.tone = Tone::FLASH;
            let wait = if self.left == 0 {
                self.left = self.rand.int(0, 5);
                self.rand.int(1000, 5000)
            } else {
                self.left -= 1;
                self.rand.int(0, 500)
            };
            self.next = now + wait as u64;
        }
        // The original moves a tenth of the way every frame; 60 frames a second are assumed.
        let share: f32 = if looks[BACK] == FASTER_FADE { 0.2 } else { 0.1 };
        let share = 1. - (1. - share).powf(dt * 60.);
        let tone = &mut self.tone;
        tone.saturation += (1. - tone.saturation) * share;
        tone.brightness += (1. - tone.brightness) * share;
        tone.contrast -= tone.contrast * share;
        flashes
    }
    /// What the files of worn items set while the avatar was drawn (`RenderData`: Just Dance
    /// Filter, Selfie Stick). Like the flash it fades from the next frame on; what a file leaves
    /// out stays.
    pub fn set(&mut self, [saturation, brightness, contrast]: [Option<f32>; 3]) {
        let tone = &mut self.tone;
        tone.saturation = saturation.unwrap_or(tone.saturation);
        tone.brightness = brightness.unwrap_or(tone.brightness);
        tone.contrast = contrast.unwrap_or(tone.contrast);
    }
    pub fn rand(&mut self) -> &mut Rand {
        &mut self.rand
    }
    /// `None` when the avatar has its ordinary colours.
    pub fn tone(&self) -> Option<Tone> {
        let Tone { saturation, brightness, contrast } = self.tone;
        let off = (saturation - 1.).abs().max((brightness - 1.).abs()).max(contrast.abs());
        (off > 0.01).then_some(self.tone)
    }
}

// ---- Copies of the whole avatar ----

#[derive(Clone, Copy, Debug, PartialEq)]
enum Paint {
    /// One even colour.
    Flat([u8; 3]),
    /// The avatar without its tints, times a colour and its opacity, in the colours of a tone.
    Toned([u8; 4], Tone),
}
/// How a copy of an avatar is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coat {
    /// Black, and where a shadow lies: 4 px left and down.
    Black,
    /// Every sprite in its own colours, without the tints of skin and clothes.
    Bare,
}

/// A copy of the avatar behind itself.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Echo {
    /// Size, growing from the feet.
    scale: f32,
    /// World pixels.
    shift: [f32; 2],
    paint: Paint,
}

/// The colours an avatar has itself: the flash of the shades, or what its outlines left behind.
pub fn own_tone(player: &Player) -> Option<Tone> {
    if crate::clothing::animated::blinks(player) {
        return Some(Tone { saturation: 0., brightness: 10., contrast: 1.5 });
    }
    let left = if player.looks()[BACK] == UV_AURA && !ghost(player) {
        Tone { contrast: 0.1, ..Tone::PLAIN }
    } else {
        Tone::of(player.wardrobe.outlines().1)
    };
    if left == Tone::PLAIN { player.shades.tone() } else { Some(left) }
}

/// The copies behind an avatar, back to front.
fn echoes(player: &Player, ms: u64) -> Vec<Echo> {
    let looks = player.looks();
    let mut all = Vec::new();
    // Consecutive clocks must not give similar numbers.
    let mut rand = Rand::seeded((ms as u32 ^ player.net_id as u32).wrapping_mul(0x9e37_79b9));
    let mut shaken = |colour| {
        let shift = [rand.float(-3., 3.), rand.float(-3., 3.)];
        Echo { scale: 1., shift, paint: Paint::Toned(colour, Tone::PLAIN) }
    };
    // Growing away from the avatar, by a tenth in colour and by half of that in white.
    let halo = |colour| {
        let grown = (ms % 1500) as f32 / 1500.;
        [(0.1, colour), (0.05, [255; 3])].map(|(by, colour)| {
            let scale = 1. + by * grown;
            Echo { scale, shift: [0., (scale - 1.) * 16.], paint: Paint::Flat(colour) }
        })
    };
    let seat = &player.extra.seat;
    if player.state[0] & IRRADIATED != 0 || seat.sitting && seat.item == URANIUM_CHAIR {
        all.push(shaken([0x80, 0xff, 0xa0, 0x80]));
    }
    let set = [(HAIR, 5482), (FACE, 5488), (SHIRT, 5484), (HAND, 5480), (SHOES, 5486)];
    let covered = set.into_iter().all(|(slot, id)| looks[slot] == id) || looks[SHIRT] == STEALTH_DEVICE;
    if looks[BACK] == ANGELIC_AURA && !covered && !ghost(player) {
        all.extend(halo([0xff, 0xeb, 0x57]));
    }
    let grown = |scale: f32, colour, tone| Echo {
        scale,
        shift: [0., (scale - 1.) * 16.],
        paint: Paint::Toned(colour, tone),
    };
    // The original takes the time from the aura's emitter; the clock stands in for it.
    if looks[BACK] == UV_AURA && !ghost(player) {
        const COLOURS: [[u8; 4]; 3] = [[255, 0, 255, 255], [255, 0, 0, 255], [0, 255, 255, 255]];
        let share = (ms % 1500) as f32 / 1500.;
        let bright = Tone { saturation: 10., brightness: 1., contrast: 1. };
        all.push(grown(1. + 0.1 * share, COLOURS[(ms / 1500 % 3) as usize], bright));
        let white = Tone { saturation: 1., brightness: 10., contrast: 1. };
        all.push(grown(1. + 0.05 * share, [255; 4], white));
    }
    all.extend(player.wardrobe.outlines().0.iter().map(|o| grown(o.scale, o.colour, Tone::of(o.tone))));
    if looks[SHIRT] == CHAOS_CORRUPTION {
        all.push(shaken([0xdc, 0x3c, 0x28, 0x80]));
    }
    all
}

/// The pixels around an avatar, put aside while a copy of it is drawn in their place.
struct Patch {
    area: Rect,
    rows: Vec<Range<usize>>,
    saved: Vec<u8>,
}
impl Patch {
    fn around(c: &Canvas, camera: &Camera, player: &Player) -> Option<Self> {
        let center = [0, 1].map(|i| player.position[i] + player.size[i] * 0.5);
        let center = camera.project(center);
        let reach = 128. * camera.zoom;
        let [x0, x1] = [center[0] - reach, center[0] + reach].map(|v| v.clamp(0., c.width as f32) as usize);
        let [y0, y1] = [center[1] - reach, center[1] + reach].map(|v| v.clamp(0., c.height as f32) as usize);
        if x0 >= x1 || y0 >= y1 {
            return None;
        }
        let rows: Vec<_> = c.held_rows(y0, y1).map(|y| c.row_start(y) + x0 * 4..c.row_start(y) + x1 * 4).collect();
        let area = Rect { x: x0 as f32, y: y0 as f32, w: (x1 - x0) as f32, h: (y1 - y0) as f32 };
        let mut patch = Self { area, rows, saved: Vec::new() };
        patch.saved = patch.read(c);
        Some(patch)
    }
    fn read(&self, c: &Canvas) -> Vec<u8> {
        self.rows.iter().flat_map(|row| c.pixels[row.clone()].iter().copied()).collect()
    }
    /// What `draw` paints on an even background.
    fn drawn(&self, c: &mut Canvas, background: u8, draw: impl FnOnce(&mut Canvas)) -> Vec<u8> {
        for row in &self.rows {
            c.pixels[row.clone()].fill(background);
        }
        draw(c);
        self.read(c)
    }
    /// Puts the saved pixels back, covered by `over`: the colour and opacity of each pixel.
    fn restore(&self, c: &mut Canvas, over: impl Fn(usize) -> ([f32; 3], f32)) {
        let pixels = self.rows.iter().flat_map(|row| row.clone().step_by(4));
        for ((to, old), i) in pixels.zip(self.saved.chunks_exact(4)).zip((0..).step_by(4)) {
            let (colour, opacity) = over(i);
            for k in 0..3 {
                let old = f32::from(old[k]);
                c.pixels[to + k] = (old + (colour[k] * 255. - old) * opacity).round().clamp(0., 255.) as u8;
            }
            c.pixels[to + 3] = old[3];
        }
    }
}

/// Draws the avatar with its colours changed. Its colours and opacity are recovered from how it
/// looks on black and on white.
fn recolour(
    c: &mut Canvas,
    patch: &Patch,
    opacity: f32,
    mut draw: impl FnMut(&mut Canvas),
    change: impl Fn([f32; 3]) -> [f32; 3],
) {
    let black = patch.drawn(c, 0, &mut draw);
    let white = patch.drawn(c, 255, &mut draw);
    patch.restore(c, |i| {
        let through = (0..3).map(|k| white[i + k].saturating_sub(black[i + k])).min().unwrap_or(0);
        let cover = f32::from(255 - through);
        if cover == 0. {
            return ([0.; 3], 0.);
        }
        let colour = [0, 1, 2].map(|k| (f32::from(black[i + k]) / cover).min(1.));
        (change(colour), cover / 255. * opacity)
    });
}

/// Draws the after-images of an avatar, before the avatar itself. `draw(canvas, camera, scale,
/// coat)` draws the avatar at a size.
pub fn draw_echoes(
    c: &mut Canvas,
    camera: &Camera,
    player: &Player,
    ms: u64,
    mut draw: impl FnMut(&mut Canvas, &Camera, f32, Coat),
) {
    for echo in echoes(player, ms) {
        draw_echo(c, camera, player, echo, &mut draw);
    }
}
/// One copy of an avatar, times a colour.
pub fn draw_tinted(c: &mut Canvas, camera: &Camera, player: &Player, colour: [u8; 4], draw: impl FnMut(&mut Canvas, &Camera, f32, Coat)) {
    let paint = Paint::Toned(colour, Tone::PLAIN);
    draw_echo(c, camera, player, Echo { scale: 1., shift: [0.; 2], paint }, draw);
}
fn draw_echo(
    c: &mut Canvas,
    camera: &Camera,
    player: &Player,
    Echo { scale, shift, paint }: Echo,
    mut draw: impl FnMut(&mut Canvas, &Camera, f32, Coat),
) {
    {
        let Some(patch) = Patch::around(c, camera, player) else { return };
        let moved = |x: f32, y: f32| Camera { origin: [camera.origin[0] - x, camera.origin[1] - y], zoom: camera.zoom };
        match paint {
            Paint::Flat(colour) => {
                let camera = moved(shift[0] + 4. * scale, shift[1] - 4. * scale);
                if c.list.is_some() {
                    let colours = crate::gpu_list::flat(colour.map(|v| f32::from(v) / 255.));
                    c.layer(patch.area, colours, 1., |c| draw(c, &camera, scale, Coat::Black));
                    return;
                }
                let bare = patch.drawn(c, 255, |c| draw(c, &camera, scale, Coat::Black));
                let colour = colour.map(|v| f32::from(v) / 255.);
                patch.restore(c, |i| (colour, f32::from(255 - bare[i]) / 255.));
            }
            Paint::Toned([r, g, b, a], tone) => {
                let camera = moved(shift[0], shift[1]);
                let (colour, opacity) = ([r, g, b].map(|v| f32::from(v) / 255.), f32::from(a) / 255.);
                if c.list.is_some() {
                    let [r, g, b] = colour;
                    let colours = tone.colours().map(|[x, y, z, more]| [x * r, y * g, z * b, more]);
                    c.layer(patch.area, colours, opacity, |c| draw(c, &camera, scale, Coat::Bare));
                    return;
                }
                let change = |own: [f32; 3]| tone.apply([0, 1, 2].map(|k| own[k] * colour[k]));
                recolour(c, &patch, opacity, |c| draw(c, &camera, scale, Coat::Bare), change);
            }
        }
    }
}

/// Draws the avatar with `draw`, see-through as a whole.
pub fn draw_faded(c: &mut Canvas, camera: &Camera, player: &Player, opacity: f32, draw: impl FnMut(&mut Canvas)) {
    if let Some(patch) = Patch::around(c, camera, player) {
        if c.list.is_some() {
            return c.layer(patch.area, crate::gpu_list::UNCHANGED, opacity, draw);
        }
        recolour(c, &patch, opacity, draw, |own| own);
    }
}

/// Draws the avatar with `draw`, in these colours if there are any.
pub fn draw_flashing(
    c: &mut Canvas,
    camera: &Camera,
    player: &Player,
    tone: Option<Tone>,
    mut draw: impl FnMut(&mut Canvas),
) {
    let Some(tone) = tone else { return draw(c) };
    if let Some(patch) = Patch::around(c, camera, player) {
        if c.list.is_some() {
            return c.layer(patch.area, tone.colours(), 1., draw);
        }
        recolour(c, &patch, 1., draw, |own| tone.apply(own));
    }
}

/// The size of the ring of the Ring of Water, or `None` without it.
fn ring(player: &Player, ms: u64) -> Option<[f32; 2]> {
    let worn = player.looks()[HAND] == RING_OF_WATER;
    worn.then(|| [1000, 857].map(|period| 1.5 + 0.1 * pulse(ms, period)))
}
/// Draws the ring, after the avatar.
pub fn draw_ring(c: &mut Canvas, textures: &HashMap<String, TextureData>, camera: &Camera, player: &Player, ms: u64) {
    if let (Some(size), Some(texture)) = (ring(player, ms), textures.get(MAIN)) {
        let at = [0, 1].map(|i| player.position[i] + player.size[i] * 0.5);
        particles::sprite(c, texture, camera, [2, 8], at, size, [255, 255, 255, 0x78], 0., false);
    }
}

#[cfg(test)]
#[path = "thrown_items_tests.rs"]
mod tests;
