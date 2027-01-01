//! Clothes that 5.63 gives behaviour of their own by item ID: flapping wings, parasols, jetpacks,
//! the Rayman set, hovering shoes, trails and jump effects. Also the animation and glow flags an
//! item carries in items.dat. Items with a `GameData/ItemRenderers` file are in
//! `clothing/render.rs`. See docs/research/clothing.md for the sources and the gaps.
//!
//! 5.63: AvatarRenderer `RenderBackpack` 14040af50, `RenderFrontpack` 140414c60, `RenderFrontArm`
//! 140410d40, `RenderBackArm` 1404089f0; AvatarRenderData `OnJump` 1403c2b40, `OnUpdate`
//! 1403da160, `AddClothingParticles` 1403a90f0, `GetClotingAvatarOffset` 1403b9d70. The item IDs
//! were checked there; most distances and particle motion were read in the 5.43 client.
use crate::{
    assets::TextureData,
    avatar::{Camera, Player},
    emotes::{Emote, Rand},
    items::{ItemDatabase, ItemInfo},
    particles::{self, Add, Particles},
    render::Canvas,
};
use std::{collections::HashMap, f32::consts::TAU};

const HAT: usize = 0;
const SHIRT: usize = 1;
const PANTS: usize = 2;
const SHOES: usize = 3;
const FACE: usize = 4;
const HAND: usize = 5;
const BACK: usize = 6;
const HAIR: usize = 7;
const CHEST: usize = 8;

/// Movement flags for an open glider in the hand and on the back.
pub const HAND_ACTIVE: u32 = 0x40000;
pub const BACK_ACTIVE: u32 = 0x80000;

const RAYMAN_FIST: u16 = 5480;
const RAYMAN_HAIR: u16 = 5482;
const RAYMAN_SHEET: &str = "game/transmografication.rttex";
/// Sheets no item names. The particle sheets are loaded by `particles.rs`.
pub const ASSETS: [&str; 5] =
    ["game/ld_wn.rttex", "game/ld_wn2.rttex", "game/sp_lefor.rttex", RAYMAN_SHEET, "game/mi_minbot.rttex"];

/// The sheet item `id` draws besides its own, when this module uses it.
pub fn item_sheets(db: &ItemDatabase, id: u16) -> Vec<String> {
    if !matches!(id, 7734 | 7834 | 8552 | 8586) {
        return Vec::new();
    }
    db.records.get(id as usize).and_then(extra_sheet).map(str::to_owned).into_iter().collect()
}
fn extra_sheet(item: &ItemInfo) -> Option<&str> {
    std::str::from_utf8(&item.extra_file).ok().filter(|name| name.ends_with(".rttex"))
}

/// One picture of a worn item. Unlike an ordinary avatar layer it says itself whether it is
/// mirrored, because the two halves of a pair of wings are mirrored separately.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sprite<'a> {
    pub asset: &'a str,
    pub cell: [u32; 2],
    pub size: [u32; 2],
    pub anchor: [f32; 2],
    /// 1 centre, 2 bottom centre, 5 top centre.
    pub alignment: u8,
    pub scale: [f32; 2],
    pub tint: [u8; 4],
    pub angle: f32,
    pub pivot: [f32; 2],
    pub flipped: bool,
    pub additive: bool,
}
impl<'a> Sprite<'a> {
    pub fn new(asset: &'a str, cell: [u32; 2], anchor: [f32; 2], alignment: u8, tint: [u8; 4]) -> Self {
        Self {
            asset,
            cell,
            size: [32; 2],
            anchor,
            alignment,
            scale: [1.; 2],
            tint,
            angle: 0.,
            pivot: [0.; 2],
            flipped: false,
            additive: false,
        }
    }
}

/// Where and how the figure is being drawn: the middle of its feet, and the tint its clothes get.
#[derive(Clone, Copy, Debug)]
pub struct Figure {
    pub center: f32,
    pub bottom: f32,
    pub tint: [u8; 4],
    pub shadow: bool,
    pub ms: u64,
}

/// What the wearer is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Motion {
    pub on_ground: bool,
    /// Down is positive.
    pub velocity: [f32; 2],
    pub wet: bool,
    pub punching: bool,
    pub dancing: bool,
    pub left: bool,
    pub hidden: bool,
    /// State bit 16, a ghost.
    pub ghost: bool,
    /// Only known for the local player; `of` leaves it false.
    pub jump_held: bool,
}
impl Motion {
    pub fn of(player: &Player) -> Self {
        Self {
            on_ground: player.grounded,
            velocity: player.velocity,
            wet: player.pose.medium.wet,
            punching: player.pose.interaction.as_ref().is_some_and(|a| !a.build),
            dancing: player.pose.emote() == Some(Emote::Dance),
            left: player.facing_left,
            hidden: player.invisible,
            ghost: player.state[0] & 1 << 16 != 0,
            jump_held: false,
        }
    }
    fn side(&self) -> f32 {
        if self.left { -1. } else { 1. }
    }
}

/// A particle to add to the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spawn {
    pub kind: i32,
    pub at: [f32; 2],
    pub add: Add,
}

/// What a player's clothes remember between updates.
#[derive(Clone, Debug)]
pub struct Effects {
    /// Frame of the wings, 0 to 3.9, and the step of their flap.
    pub(super) wing: f32,
    flap: u8,
    /// `m_bHandItemActive` and `m_bBackItemActive`.
    active: [bool; 2],
    /// Seconds a trail keeps running after a jump.
    bubble: f32,
    jumps: u8,
    fast: f32,
    slow: f32,
    crazy: f32,
    /// Angles of `classes::SWAYING`.
    pub(super) sway: [f32; 4],
    /// Seconds since the last movement up or down and since the last landing.
    pub(super) afloat: f32,
    /// Seconds of standing still, for the Snow Aura.
    pub(super) still: f32,
    rand: Rand,
    spawns: Vec<Spawn>,
}
impl Default for Effects {
    fn default() -> Self {
        Self {
            wing: 3.9,
            flap: 0,
            active: [false; 2],
            bubble: 0.,
            jumps: 0,
            fast: 0.,
            slow: 0.,
            crazy: 0.,
            sway: [0.; 4],
            afloat: 3600.,
            still: 0.,
            rand: Rand::default(),
            spawns: Vec::new(),
        }
    }
}

const FAST_TICK: f32 = 0.1;
const SLOW_TICK: f32 = 0.3;
const CRAZY_TICK: f32 = 0.05;
const MAX_SPAWNS: usize = 64;

/// Advances a repeating timer. A long frame counts as one tick, as in the original.
fn tick(clock: &mut f32, period: f32, dt: f32) -> bool {
    *clock += dt;
    if *clock < period {
        return false;
    }
    *clock %= period;
    true
}

impl Effects {
    pub fn hand_active(&self) -> bool {
        self.active[0]
    }
    /// Whether the boots fire in the air.
    pub fn jetting(&self) -> bool {
        self.active[1] || self.bubble > 0.
    }
    pub fn back_active(&self) -> bool {
        self.active[1]
    }
    /// The gliders a movement flag word says are open. Call it on every step or packet.
    pub fn set_active(&mut self, flags: u32) {
        self.active = [flags & HAND_ACTIVE != 0, flags & BACK_ACTIVE != 0];
    }
    /// The particles asked for since the last call.
    pub fn take(&mut self) -> Vec<Spawn> {
        std::mem::take(&mut self.spawns)
    }
    pub(super) fn spawn(&mut self, kind: i32, at: [f32; 2], angle: f32, value: f32, value2: f32) {
        if self.spawns.len() < MAX_SPAWNS {
            self.spawns.push(Spawn { kind, at, add: Add { angle, value, value2, hit: 0 } });
        }
    }
    fn near(&mut self, at: [f32; 2], x: f32, y: f32) -> [f32; 2] {
        [at[0] + self.rand.float(-x, x), at[1] + self.rand.float(-y, y)]
    }

    /// `AvatarRenderData::OnJump`: every jump, on the ground or in the air. `feet` is the middle
    /// of the bottom edge of the wearer's box and `size` that box.
    pub fn jumped(&mut self, worn: &[u16; 9], m: Motion, feet: [f32; 2], size: [f32; 2]) {
        self.flap = 2;
        self.jumps = if m.on_ground { 1 } else { self.jumps.saturating_add(1) };
        if m.hidden {
            return;
        }
        let [x, y] = feet;
        let half = size[0] * 0.5;
        match worn[BACK] {
            1166 | 3112 => {
                let angle = self.rand.float(135., 405.);
                self.spawn(0x33, feet, angle, f32::from(u8::from(worn[BACK] == 3112)), 0.);
            }
            1738 if !m.wet => self.spawn(0x4f, feet, 0., 0., 0.),
            1824 | 9422 => {
                let kind = if worn[BACK] == 1824 { 0x5b } else { 0x16d };
                for x in [x - half, x + half] {
                    self.spawn(kind, [x, y], 0., 3., 0.);
                }
                self.bubble = 0.5;
            }
            4534 => {
                self.spawn(0x6d, [x - 20., y - 10.], 135., 32., 0.);
                self.spawn(0x6d, [x + 20., y - 10.], 45., 32., 0.);
            }
            1674 | 1762 | 1936 | 1970 | 3104 | 4880 | 6334 | 9114 | 9394 | 9610 => self.bubble = 0.5,
            1550 | 1938 if !m.ghost => self.bubble = 1.,
            _ => {}
        }
        match worn[SHOES] {
            1940 => {
                for x in [x - 8., x + 8.] {
                    self.spawn(0x65, [x, y], 90., 0., 0.);
                }
            }
            2574 => self.spawn(0x13, feet, 90., 1., 0.),
            2216 | 6372 => self.bubble = self.bubble.max(0.5),
            _ => {}
        }
        if worn[PANTS] == 4946 || worn[SHIRT] == 1780 {
            self.bubble = self.bubble.max(0.5);
        }
    }

    /// One frame of `OnUpdate` and `AddClothingParticles`.
    pub fn update(&mut self, worn: &[u16; 9], m: Motion, feet: [f32; 2], size: [f32; 2], dt: f32) {
        let dt = if dt.is_finite() { dt.clamp(0., 0.25) } else { 0. };
        if m.on_ground {
            self.active = [false; 2];
            self.jumps = 0;
        }
        self.beat(worn, m, dt);
        self.afloat = if m.velocity[1] != 0. || !m.on_ground { 0. } else { self.afloat + dt };
        let still = worn[BACK] == 10500 && worn[1] != 10048 && m.velocity == [0.; 2] && !m.ghost;
        self.still = if still { self.still + dt } else { 0. };
        // LerpFloat by a tenth on every frame.
        let kept = 0.9_f32.powf(dt * 60.);
        for (angle, (_, target)) in self.sway.iter_mut().zip(super::classes::SWAYING) {
            let target = target(m.velocity);
            *angle = target + (*angle - target) * kept;
        }
        let bubbling = self.bubble > 0.;
        self.bubble = (self.bubble - dt).max(0.);
        let fast = tick(&mut self.fast, FAST_TICK, dt);
        let slow = tick(&mut self.slow, SLOW_TICK, dt);
        let crazy = tick(&mut self.crazy, CRAZY_TICK, dt);
        if m.hidden {
            return;
        }
        if fast && bubbling {
            self.jump_trail(worn, m, feet, size);
        }
        if crazy && !m.wet {
            self.jets(worn, m, feet, bubbling);
        }
        // Crystal Cape: sparkles behind the walker's lower half.
        if fast && worn[BACK] == 1738 && m.velocity[0] != 0. {
            let x = feet[0] - m.side() * self.rand.float(0., size[0] * 0.5);
            let y = feet[1] - self.rand.float(0., size[1] * 0.5);
            self.spawn(0x4e, [x, y], 0., 0., 0.);
        }
        // Ring of Winds: its whirl follows the wearer.
        if slow && worn[HAND] == 1876 {
            let angle = self.rand.float(0., 360.);
            self.spawn(0x5f, feet, angle, m.velocity[0], m.velocity[1]);
        }
        // Draconic Rocket Parasol (DJumpUmbrellaRenderObject::AddClothingParticles).
        if worn[HAND] == 7696 && self.active[0] && !m.wet && !m.ghost && m.velocity[1] > 0. {
            let x = feet[0] + self.rand.float(-16., 16.);
            self.spawn(0x10c, [x, feet[1] - 50.], m.velocity[0], m.velocity[1], 0.);
        }
        // Wings 8302 puff now and then, and all the time while the jump key is down.
        if worn[BACK] == 8302 {
            for x in [20., -10.] {
                if self.rand.int(0, 30) == 0 || m.jump_held {
                    let angle = self.rand.float(0., 360.);
                    self.spawn(0x14, [feet[0] + x, feet[1] - 10.], angle, 0., 0.);
                }
            }
        }
        // Robotic Tentacles kick up dust while walking.
        if worn[BACK] == 8586 && m.on_ground && m.velocity[0] != 0. && fast && self.rand.int(0, 4) == 0 {
            self.spawn(0x14, feet, if m.left { 0. } else { 180. }, 0., 0.);
        }
    }

    /// The wing frame. A jump snaps the wings down (2) and up again (3); then they stay folded
    /// or, on some items, keep beating.
    fn beat(&mut self, worn: &[u16; 9], m: Motion, dt: f32) {
        let back = worn[BACK];
        if m.on_ground {
            if back != 9422 {
                self.flap = 0;
            } else if self.flap < 2 {
                self.flap = 6;
            }
        } else {
            if self.flap == 0 {
                self.flap = 1;
            }
            let beats = self.active[1] && back == 1784
                || worn[CHEST] == 9344
                || matches!(back, 11462 | 11544 | 11660 | 11662);
            if self.flap == 1 && beats {
                self.flap = 4;
            }
        }
        if self.flap == 4 && !self.active[1] {
            self.flap = 1;
        }
        let speed = match self.flap {
            0 => 16.,
            1 => -16.,
            2 => -90.,
            3 => 48.,
            4 => 24.,
            5 => -24.,
            6 => 12.,
            _ => -12.,
        };
        self.wing = (self.wing + speed * dt).clamp(0., 3.9);
        self.flap = match self.flap {
            2 if self.wing <= 0. => 3,
            3 if self.wing >= 3. => 1,
            4 if self.wing >= 3. => 5,
            5 if self.wing <= 0. => 4,
            6 if self.wing >= 3. => 7,
            7 if self.wing <= 0. => 6,
            same => same,
        };
    }
    pub fn wing_frame(&self) -> u32 {
        self.wing as u32
    }

    /// What wings and shoes leave behind for a moment after a jump.
    fn jump_trail(&mut self, worn: &[u16; 9], m: Motion, feet: [f32; 2], size: [f32; 2]) {
        let [x, y] = feet;
        let (left, right) = (x - size[0] * 0.5, x + size[0] * 0.5);
        let middle = y - size[1] * 0.5;
        match worn[BACK] {
            1824 | 9422 => {
                let at = self.near(feet, size[0] * 0.5, 0.);
                self.spawn(if worn[BACK] == 1824 { 0x5b } else { 0x16d }, at, 0., 3., 0.);
            }
            1550 => {
                let at = self.near(feet, 5., 5.);
                self.spawn(8, at, 0., 0., 0.);
            }
            1938 => {
                let at = self.near(feet, 16., 5.);
                self.spawn(0x5d, at, 0., 0., 0.);
            }
            1970 | 9114 => {
                let at = self.near(feet, 16., 5.);
                self.spawn(0x6b, at, 0., 0., 0.);
            }
            6334 => {
                for x in [left, right] {
                    self.spawn(0x5d, [x, middle + 16.], 0., 1.2, 0.5);
                }
            }
            1674 | 9394 => {
                let out = if worn[BACK] == 9394 { 8. } else { 0. };
                for x in [left - out, right + out] {
                    self.spawn(0x2b, [x, middle], 0., -1., 0.);
                }
            }
            3104 => {
                let at = self.near(feet, 10., 0.);
                self.spawn(0x2b, at, 0., 0., 0.);
            }
            1936 => {
                let away = if m.velocity == [0.; 2] {
                    90.
                } else {
                    (-m.velocity[1]).atan2(-m.velocity[0]).to_degrees()
                };
                for x in [left, right] {
                    let angle = away + self.rand.float(-20., 20.);
                    let speed = self.rand.float(50., 100.);
                    self.spawn(0x64, [x, middle], angle, speed, 0.);
                }
            }
            _ => {}
        }
        if worn[SHOES] == 2216 {
            let at = [self.rand.float(left, right), y - 4.];
            self.spawn(0x2b, at, 0., -1., 0.);
        }
        if worn[SHIRT] == 1780 {
            let at = [x - 20. * m.side(), y - 20.];
            for angle in if m.left { [45., 35.] } else { [135., 145.] } {
                self.spawn(0x57, at, angle, 30., 0.);
            }
        }
    }

    /// Two streams under a jetpack while it carries its wearer or has just kicked.
    fn jets(&mut self, worn: &[u16; 9], m: Motion, feet: [f32; 2], bubbling: bool) {
        if !self.active[1] && !bubbling {
            return;
        }
        let ([x, y], [vx, vy]) = (feet, m.velocity);
        match worn[BACK] {
            1762 => {
                for x in [x, x - 9. * m.side()] {
                    self.spawn(0x52, [x, y - 4.], vx, vy, 0.);
                }
            }
            9610 if self.jumps > 1 || self.active[1] => {
                let y = y - if self.active[1] { 14. } else { 4. };
                for x in [x, x - 9. * m.side()] {
                    self.spawn(0x171, [x, y], vx, vy, 0.);
                }
            }
            4880 => {
                let first = x + if m.left { 1. } else { 9. };
                for x in [first, first - 20.] {
                    self.spawn(0xee, [x, y - 12.], vx, vy, 1.);
                }
            }
            _ => {}
        }
        let legs = [(worn[PANTS] == 4946).then_some(0xee), (worn[SHOES] == 6372).then_some(0xfd)];
        for kind in legs.into_iter().flatten() {
            let (first, apart) = if m.left { (x + 8., 19.) } else { (x + 10., 16.) };
            for x in [first, first - apart] {
                self.spawn(kind, [x, y - 12.], vx, vy, 1.);
            }
        }
    }
}

pub(crate) fn pulse(ms: u64, period: u64) -> f32 {
    if period == 0 {
        return 0.;
    }
    ((ms % period) as f32 / period as f32 * TAU).sin()
}
/// A frame of `count` that swings back and forth with a sine.
fn swing(ms: u64, period: u64, count: u32) -> u32 {
    (((pulse(ms, period) * 0.5 + 0.5) * count as f32) as u32).min(count.saturating_sub(1))
}

/// The render flags of items.dat v7.
pub fn render_flags(item: &ItemInfo) -> u32 {
    item.extension_v7.as_ref().map_or(0, |v| v.0)
}
const ANIMATED: u32 = 1;
const SWINGS: u32 = 2;
const OVERLAY: u32 = 4;
const TWO_LAYERS: u32 = 0x10;
const ANIMATED2: u32 = 0x20;
const SWINGS2: u32 = 0x40;
const SKIN: u32 = 0x80;
const RAINBOW2: u32 = 0x800;
const GLOWS: u32 = 0x1000;
const NO_ARMS: u32 = 0x2000;
const PUNCHES_WITH_ARM: u32 = 0x4000;
const OFF_HAND: u32 = 0x8000;
const ONLY_GLIDING: u32 = 0x10000;
const REPLACES: u32 = 0x20000;
const ORBS: u32 = 0x40000;
const CAPE_IN_FRONT: u32 = 0x80000;
const VARIANT: u32 = 0x100000;

/// Items with frame flags whose own class picks the frame or draws the part itself. Their frame
/// lists mean something else there, so they keep the plain picture until the class is ported.
/// From docs/research/coverage/clothing-classes.tsv.
const OWN_CLASS: [u16; 130] = [
    5482, 6300, 6338, 6868, 6870, 6872, 6874, 6876, 6878, 7044, 7098, 7102, 7106, 7192, 7196, 7214, 7216, 7406,
    7648, 7696, 7836, 7838, 7840, 7842, 8018, 8372, 8418, 8420, 8422, 8424, 8432, 8434, 8436, 8438, 8486, 8496,
    8576, 8578, 8580, 8582, 8588, 8810, 8908, 8954, 9006, 9034, 9116, 9118, 9120, 9122, 9132, 9134, 9190, 9320,
    9322, 9344, 9348, 9376, 9378, 9410, 9446, 9450, 9606, 9652, 9730, 10184, 10210, 10278, 10502,
    10632, 10634, 10648, 10670, 10684, 10714, 10800, 10886, 10994, 11012, 11116, 11140, 11168, 11240,
    11250, 11290, 11300, 11310, 11316, 11318, 11320, 11380, 11386, 11438, 11536, 11546, 11594, 11622,
    11668, 11762, 11814, 11820, 11822, 11824, 11826, 12000, 12024, 12186, 12236, 12294, 12304, 12402, 12630,
    12634, 12848, 12864, 12890, 12958, 13058, 13140, 13320, 13322, 13370, 13394, 13406, 13498, 13632, 13834,
    14022, 14052, 14156,
];

/// How items.dat says a worn item looks right now (`GenericAvatarRenderObject::Update`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    /// Replaces the item's ordinary cell.
    pub cell: Option<[u32; 2]>,
    /// A second picture over the first, at the same place.
    pub over: Option<[u32; 2]>,
    /// The second picture runs through the rainbow (`tile_visuals::rainbow_color(0, 0, clock)`).
    pub over_rainbow: bool,
    /// The first picture takes the skin colour.
    pub skin: bool,
    /// Draw `glow` before the item.
    pub glows: bool,
}
/// Milliseconds a frame lasts: `m_effectTimeMS`, or 200 when the item has none.
fn frame_ms(item: &ItemInfo) -> u64 {
    if item.audio_volume == 0 { 200 } else { u64::from(item.audio_volume) }
}
fn frame(list: &[[u32; 2]], ms: u64, rate: u64, swings: bool) -> Option<[u32; 2]> {
    let count = list.len() as u64;
    if count == 0 {
        return None;
    }
    let at = if swings { u64::from(swing(ms, (count * rate).saturating_sub(1), count as u32)) } else { ms / rate % count };
    list.get(at as usize).copied()
}
/// The present frame of the item's second list.
pub fn second_cell(item: &ItemInfo, ms: u64) -> Option<[u32; 2]> {
    frame(&item.off_frames, ms, frame_ms(item), render_flags(item) & SWINGS2 != 0)
}
/// `None` when the item is an ordinary picture. `back_active` is `Effects::back_active`.
pub fn look(item: &ItemInfo, ms: u64, back_active: bool) -> Option<Look> {
    let flags = render_flags(item);
    if flags & (ANIMATED | TWO_LAYERS | GLOWS | SKIN | CAPE_IN_FRONT) == 0
        || flags & (OVERLAY | VARIANT | REPLACES | ORBS) != 0
        || OWN_CLASS.binary_search(&(item.id as u16)).is_ok()
        || !item.item_renderer.is_empty()
    {
        return None;
    }
    let rate = frame_ms(item);
    let clock = if flags & ONLY_GLIDING != 0 && !back_active { 0 } else { ms };
    let cell =
        if flags & ANIMATED != 0 { frame(&item.on_frames, clock, rate, flags & SWINGS != 0) } else { None };
    let over = if flags & TWO_LAYERS != 0 && flags & ANIMATED2 != 0 {
        frame(&item.off_frames, ms, rate, flags & SWINGS2 != 0)
    } else {
        None
    };
    Some(Look {
        cell,
        over,
        over_rainbow: over.is_some() && flags & RAINBOW2 != 0,
        skin: flags & SKIN != 0,
        glows: flags & GLOWS != 0,
    })
}

/// Four faint additive copies around a glowing item. They go before the item itself, and only
/// when the item's tint is opaque.
pub fn glow<'a>(sprite: Sprite<'a>, ms: u64) -> Vec<Sprite<'a>> {
    if sprite.tint[3] <= 0xe0 {
        return Vec::new();
    }
    let grown = (pulse(ms, 1000) * 0.5 + 0.5) * 0.0625;
    let [r, g, b, _] = sprite.tint;
    [[0.5, 0.5], [-0.5, 0.5], [-0.5, -0.5], [0.5, -0.5]]
        .into_iter()
        .map(|by| Sprite {
            anchor: [sprite.anchor[0] + by[0], sprite.anchor[1] + by[1]],
            scale: sprite.scale.map(|s| s + grown),
            tint: [r / 4, g / 4, b / 4, 0x7f],
            additive: true,
            ..sprite
        })
        .collect()
}

fn worn_item(db: &ItemDatabase, id: u16) -> Option<(&ItemInfo, &str)> {
    let item = db.records.get(id as usize).filter(|_| id != 0)?;
    let sheet = std::str::from_utf8(&item.texture).ok().filter(|name| !name.is_empty())?;
    Some((item, sheet))
}
fn cell(item: &ItemInfo) -> [u32; 2] {
    [u32::from(item.texture_x), u32::from(item.texture_y)]
}
/// The frame the item's visual effect gives an ordinary back item.
fn plain_frame(item: &ItemInfo, ms: u64) -> u32 {
    let phase = (ms / 200 & 1) as u32;
    match item.visual_effect {
        4 | 7 => phase,
        22 => phase * 2,
        _ => 0,
    }
}
/// Two pictures standing on `y`, `apart` pixels to each side; the right one is mirrored.
fn pair<'a>(sheet: &'a str, cells: [[u32; 2]; 2], fig: Figure, apart: f32, y: f32) -> Vec<Sprite<'a>> {
    let left = Sprite::new(sheet, cells[0], [fig.center - apart, y], 2, fig.tint);
    let right = Sprite { cell: cells[1], anchor: [fig.center + apart, y], flipped: true, ..left };
    vec![left, right]
}
/// A pair of 64x64 wings from a two by two sheet.
fn big_wings<'a>(sheet: &'a str, n: u32, fig: Figure, apart: f32, y: f32) -> Vec<Sprite<'a>> {
    let left = Sprite {
        size: [64; 2],
        ..Sprite::new(sheet, [n % 2, n / 2], [fig.center - apart, y], 1, fig.tint)
    };
    vec![left, Sprite { anchor: [fig.center + apart, y], flipped: true, ..left }]
}

/// The first auras: sheet, size of its cells, first of two cells. `IsAura` (5.63 `140668570`) also
/// names the Prismatic Aura, which has its own class.
fn classic_aura(item: u16) -> Option<(&'static str, u32, [u32; 2])> {
    const ONE: &str = "game/particles.rttex";
    const TWO: &str = "game/particles2.rttex";
    Some(match item {
        2722 => (ONE, 32, [7, 7]),
        3114 => (ONE, 32, [9, 8]),
        4970 => (ONE, 32, [4, 12]),
        4972 => (ONE, 32, [6, 12]),
        6284 => (TWO, 16, [2, 1]),
        8024 => (TWO, 16, [6, 14]),
        8026 => (TWO, 16, [4, 14]),
        _ => return None,
    })
}

/// `AvatarRenderer::Render` 5.63 `140402468`: an aura flickers behind the body, a little wider and
/// higher or lower in every picture. All but the Black Aura add light; that one only darkens, and
/// its picture is pure black, so the usual blending gives the same.
pub fn aura(player: &Player, fig: Figure) -> Option<Sprite<'static>> {
    let item = player.looks()[BACK];
    let (asset, size, [x, y]) = classic_aura(item)?;
    if fig.shadow || player.invisible || Motion::of(player).ghost {
        return None;
    }
    // `SinPulseByMS(100)` above zero.
    let second = u32::from((1..50).contains(&(fig.ms % 100)));
    let mut rand = Rand::seeded(fig.ms as u32);
    let high = rand.float(1.4, 1.6);
    let scale = [rand.float(1.4, 1.6), high];
    let at = [fig.center, fig.bottom - 24.];
    let sprite = Sprite::new(asset, [x + second, y], at, 1, [255, 255, 255, 128]);
    Some(Sprite { size: [size; 2], scale, flipped: false, additive: item != 3114, ..sprite })
}

/// The back item, when it is not an ordinary picture behind the wearer. An empty list means it
/// is not drawn here at all.
pub fn back<'a>(player: &Player, db: &'a ItemDatabase, fig: Figure, fx: &Effects) -> Option<Vec<Sprite<'a>>> {
    let id = player.looks()[BACK];
    let (item, sheet) = worn_item(db, id)?;
    let m = Motion::of(player);
    let Figure { center, bottom, tint, ms, .. } = fig;
    let base = cell(item);
    let plus = |n: u32| [base[0] + n, base[1]];
    let plain = plus(plain_frame(item, ms));
    // A pose for wings that only have an up and a down picture.
    let stroke = if m.punching {
        0
    } else if m.on_ground {
        1
    } else {
        u32::from(m.velocity[1] <= 0.)
    };
    let sheet_wings = |name: &'a str| Some(big_wings(name, fx.wing_frame(), fig, 39., bottom - 16.));
    match id {
        1784 => sheet_wings(ASSETS[0]),
        8286 => sheet_wings(ASSETS[1]),
        9422 => sheet_wings(ASSETS[2]),
        7734 | 7834 => sheet_wings(extra_sheet(item)?),
        // Angel of Mercy's Wings: the pack, then the wings.
        8552 => {
            let n = if !m.on_ground {
                if m.velocity[1] < 0. { 4 } else { 5 }
            } else if m.velocity[0] != 0. {
                2 + (ms / 200 & 1) as u32
            } else {
                swing(ms, 1500, 4)
            };
            let x = center + 16. - if m.left { 15. } else { 17. };
            let pack = Sprite { flipped: m.left, ..Sprite::new(sheet, plus(n), [x, bottom - 36.], 1, tint) };
            let mut all = vec![pack];
            all.extend(big_wings(extra_sheet(item)?, fx.wing_frame(), fig, 32., bottom - 24.));
            Some(all)
        }
        // Orbs float over both shoulders.
        820 | 1934 => Some(orbs(sheet, plain, fig, m.left)),
        _ if render_flags(item) & ORBS != 0 && item.item_renderer.is_empty() => {
            let cell = frame(&item.on_frames, ms, frame_ms(item), false).unwrap_or(plain);
            Some(orbs(sheet, cell, fig, m.left))
        }
        4534 | 8620 | 8862 | 9394 | 9172 | 9182 => {
            // The picture between the two is the straps in front of most of them.
            let cell = if m.dancing { plain } else { plus(if id == 9182 { stroke } else { stroke * 2 }) };
            let (apart, up) = if id == 9172 { (16., 6.) } else { (20., 0.) };
            Some(pair(sheet, [cell; 2], fig, apart, bottom - up))
        }
        8302 | 8308 => Some(pair(sheet, [plain; 2], fig, 20., bottom)),
        9088 => {
            let n = swing(ms, 1500, 4);
            let wings = pair(sheet, [plus(n), plus(3 - n)], fig, 20., bottom);
            let mut all = Vec::new();
            if !fig.shadow {
                all.extend(wings.iter().flat_map(|wing| glow(*wing, ms)));
            }
            all.extend(wings);
            Some(all)
        }
        1958 => Some(rings(sheet, plain, fig, m.left)),
        3512 => {
            Some(vec![Sprite { flipped: m.left, ..Sprite::new(sheet, plain, [center, bottom + 8.], 2, tint) }])
        }
        // Robotic Tentacles.
        8586 => {
            let rate = frame_ms(item);
            let cell = if m.punching {
                [0, 2]
            } else if !m.on_ground {
                [if m.velocity[1] <= 0. { 2 } else { 3 }, 1]
            } else if m.velocity[0] == 0. {
                [(ms / (2 * rate) & 1) as u32, 1]
            } else {
                [(ms / rate & 3) as u32, 0]
            };
            let lower = if matches!(player.looks()[PANTS], 6294 | 9950) { 3. } else { 0. };
            // They stand on the ground while the wearer hangs four pixels above it.
            let y = bottom - 32. + lower - hover(&player.looks(), player.wardrobe.any("ShouldHover"), ms);
            Some(vec![Sprite {
                size: [64; 2],
                flipped: m.left,
                ..Sprite::new(extra_sheet(item)?, cell, [center, y], 1, tint)
            }])
        }
        // Drawn elsewhere by the original, or not at all.
        3134 | 6004 | 7304 | 7910 | 9732 | 9956 => Some(Vec::new()),
        _ if classic_aura(id).is_some() => Some(Vec::new()),
        _ => None,
    }
}
fn orbs<'a>(sheet: &'a str, cell: [u32; 2], fig: Figure, left: bool) -> Vec<Sprite<'a>> {
    let x = fig.center - (20. + 2. * pulse(fig.ms, 1800));
    let y = fig.bottom - (26. + 4. * pulse(fig.ms, 1000));
    let first = Sprite { flipped: left, ..Sprite::new(sheet, cell, [x, y], 2, fig.tint) };
    vec![first, Sprite { anchor: [x + 35., y], ..first }]
}
fn rings<'a>(sheet: &'a str, cell: [u32; 2], fig: Figure, left: bool) -> Vec<Sprite<'a>> {
    if fig.shadow || fig.tint[3] <= 0xe0 {
        return Vec::new();
    }
    let ring = |ms, scale| Sprite {
        angle: pulse(ms, 4000) * 10. + 5.,
        scale: [scale; 2],
        flipped: left,
        ..Sprite::new(sheet, cell, [fig.center, fig.bottom - 16.], 1, fig.tint)
    };
    // The larger one is half see-through and never coloured.
    vec![ring(fig.ms, 1.), Sprite { tint: [255, 255, 255, 128], ..ring(fig.ms + 100, 1.3) }]
}

/// The part of a back item that is drawn over the body.
pub fn front<'a>(player: &Player, db: &'a ItemDatabase, fig: Figure) -> Vec<Sprite<'a>> {
    let id = player.looks()[BACK];
    let Some((item, sheet)) = worn_item(db, id) else { return Vec::new() };
    let base = cell(item);
    if id == 1958 {
        let n = plain_frame(item, fig.ms) + 1;
        return rings(sheet, [base[0] + n, base[1]], fig, player.facing_left);
    }
    // FrontBackCapeRenderObject 1401c7630: the second list lies over the shoulders.
    let flags = render_flags(item);
    if flags & CAPE_IN_FRONT == 0 || look(item, fig.ms, false).is_none() {
        return Vec::new();
    }
    let Some(cell) = frame(&item.off_frames, fig.ms, frame_ms(item), flags & SWINGS2 != 0) else {
        return Vec::new();
    };
    vec![Sprite {
        flipped: player.facing_left,
        ..Sprite::new(sheet, cell, [fig.center, fig.bottom], 2, fig.tint)
    }]
}

/// The glowing head of an animal over somebody who wears its spirit, last of all (5.43 `Render`
/// 140a74f9f). The picture is the back item's own.
pub fn spirit<'a>(player: &Player, db: &'a ItemDatabase, fig: Figure) -> Option<Sprite<'a>> {
    let id = player.looks()[BACK];
    let m = Motion::of(player);
    if !matches!(id, 3134 | 6004 | 7304 | 7910) || fig.shadow || m.ghost || player.invisible {
        return None;
    }
    let (item, sheet) = worn_item(db, id)?;
    let up = if id == 6004 { 31. } else { 34. };
    // It gets longer the faster the wearer falls or rises.
    let long = (m.velocity[1] / 2000.).abs().min(0.5);
    let shade = |mid: f32, by: f32, period| (mid + by * pulse(fig.ms, period)) as u8;
    Some(Sprite {
        flipped: player.facing_left,
        additive: true,
        scale: [pulse(fig.ms, 3000) * 0.05 + 1.3 - long, pulse(fig.ms, 2500) * 0.05 + 1.3 + long],
        ..Sprite::new(
            sheet,
            cell(item),
            [fig.center, fig.bottom - up],
            1,
            [255, shade(235., 20., 7000), shade(235., 20., 5000), shade(140., 30., 4000)],
        )
    })
}
/// The robot behind the Mining Mech's pilot (`MiningMechRenderObject::RenderBehind` 1407fc1a0).
pub fn mech(player: &Player, db: &ItemDatabase, fig: Figure) -> Option<Sprite<'static>> {
    let m = Motion::of(player);
    if player.looks()[CHEST] != 9376 || m.ghost || player.extra.seat.sitting {
        return None;
    }
    let item = db.records.get(9376)?;
    let frames = if m.punching { &item.off_frames } else { &item.on_frames };
    let cell = frame(frames, fig.ms, frame_ms(item), render_flags(item) & SWINGS != 0)?;
    let ahead = if player.facing_left { -2. } else { 2. };
    Some(Sprite {
        size: [64; 2],
        flipped: player.facing_left,
        ..Sprite::new(ASSETS[4], cell, [fig.center + ahead, fig.bottom], 2, fig.tint)
    })
}

/// The whole figure of somebody who wears all five Rayman items, instead of the ordinary avatar.
pub fn rayman(player: &Player, db: &ItemDatabase, fig: Figure, fx: &Effects) -> Option<Sprite<'static>> {
    let worn = player.looks();
    let set = [(HAIR, RAYMAN_HAIR), (SHIRT, 5484), (SHOES, 5486), (FACE, 5488), (HAND, RAYMAN_FIST)];
    let m = Motion::of(player);
    if m.ghost || set.iter().any(|&(slot, id)| worn[slot] != id) {
        return None;
    }
    let rate = db.records.get(5481).map_or(200, frame_ms);
    let step = fig.ms / rate;
    // One time in four the figure blinks when it reaches the marked frame.
    let row = |from: [u32; 2], count: u64, blinks: &[(u64, [u32; 2])]| {
        let n = step % count;
        let blinking = Rand::seeded((step / count) as u32 ^ n as u32).next() & 3 == 0;
        match blinks.iter().find(|b| b.0 == n && blinking) {
            Some(&(_, cell)) => cell,
            None => [from[0] + n as u32, from[1]],
        }
    };
    let cell = if m.on_ground {
        if m.punching {
            row([3, 2], 3, &[(0, [2, 2])])
        } else if m.velocity[0] == 0. {
            row([0, 0], 6, &[(2, [6, 0]), (5, [7, 0])])
        } else {
            row([0, 1], 8, &[(3, [0, 2])])
        }
    } else if m.velocity[1] <= 0. {
        [5, 3]
    } else if fx.back_active() {
        let n = (step % 10) as u32;
        [n % 8, 4 + n / 8]
    } else {
        row([4, 5], 3, &[])
    };
    // Render passes the height less 24 (5.63 140402b14) and the figure takes off 8 more, which
    // puts the feet on the ground.
    Some(Sprite {
        size: [64; 2],
        flipped: m.left,
        ..Sprite::new(RAYMAN_SHEET, cell, [fig.center, fig.bottom - 32.], 1, fig.tint)
    })
}

/// Whether the hand item stands in for both arms (floating fists, big gloves).
pub fn hides_arms(player: &Player, db: &ItemDatabase) -> bool {
    worn_item(db, player.looks()[HAND]).is_some_and(|(item, _)| render_flags(item) & NO_ARMS != 0)
}
/// Whether the hand item leaves the hand while it punches, as Rayman's Fist does.
pub fn hand_away(player: &Player, db: &ItemDatabase) -> bool {
    crate::punch_effects::hides_hand(player)
        || crate::clothing::aimed::mallet_away(player)
        || Motion::of(player).punching
            && worn_item(db, player.looks()[HAND])
                .is_some_and(|(item, _)| render_flags(item) & PUNCHES_WITH_ARM != 0)
}
/// The second glove, held by the arm behind the body.
pub fn off_hand<'a>(player: &Player, db: &'a ItemDatabase, fig: Figure) -> Option<Sprite<'a>> {
    let (item, sheet) = worn_item(db, player.looks()[HAND])?;
    if render_flags(item) & OFF_HAND == 0 || !item.item_renderer.is_empty() {
        return None;
    }
    let side = if player.facing_left { -1. } else { 1. };
    let [x, y] = cell(item);
    Some(Sprite {
        angle: side * player.pose.angles[0],
        pivot: [0., 7.],
        flipped: player.facing_left,
        ..Sprite::new(sheet, [x + 1, y], [fig.center + 7. * side, fig.bottom - 20.], 5, fig.tint)
    })
}

/// Rayman's Hair turns into a helicopter in the air (JumpHairRenderObject 1415a64b0).
pub fn hair_cell(player: &Player, ms: u64, fx: &Effects) -> Option<[u32; 2]> {
    if player.looks()[HAIR] != RAYMAN_HAIR {
        return None;
    }
    let m = Motion::of(player);
    Some(if m.on_ground {
        [1, 3]
    } else if m.velocity[1] <= 0. {
        [2, 3]
    } else if fx.back_active() {
        [3 + (ms / 100 & 1) as u32, 3]
    } else {
        [5, 3]
    })
}

/// How an open parasol is held.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Held {
    pub cell: [u32; 2],
    /// `Some`: the item is upright and centred here. `None`: it stays in the hand as usual.
    pub upright: Option<[f32; 2]>,
}
/// The hand item, when it opens in the air. `None` leaves the ordinary picture.
pub fn held(player: &Player, db: &ItemDatabase, fig: Figure, fx: &Effects) -> Option<Held> {
    let id = player.looks()[HAND];
    if !matches!(id, 1020 | 1876 | 7034 | 7696 | 9424 | 13694) {
        return None;
    }
    let (item, _) = worn_item(db, id)?;
    let m = Motion::of(player);
    let [x, y] = cell(item);
    let side = m.side();
    // Eight pixels along the arm from the hand spot.
    let reach = |up: f32| {
        let along = (side * player.pose.angles[1] + 90.).to_radians();
        [fig.center - 7. * side + along.cos() * 8., fig.bottom - 12. + along.sin() * 8. - up]
    };
    let open = fx.hand_active() && m.velocity[1] >= 0.;
    match id {
        1020 | 7034 | 9424 if open => Some(Held { cell: [x + 1, y], upright: Some(reach(3.)) }),
        1876 if open => Some(Held { cell: [x + 1, y], upright: None }),
        13694 if fx.hand_active() => Some(Held { cell: [x + 1, y], upright: None }),
        // Draconic Rocket Parasol opens on every jump.
        7696 if !m.on_ground => Some(Held {
            cell: frame(&item.off_frames, fig.ms, frame_ms(item), false)?,
            upright: Some(reach(14.)),
        }),
        _ => None,
    }
}
/// The angle the arms swing to while falling: up, not back, under an open parasol.
pub fn falling_arm(hand_active: bool) -> f32 {
    if hand_active { 200. } else { 330. }
}

/// Items whose class sets flag 4 of its render object, which makes the wearer float as
/// `ShouldHover` does in a render file. 5.43; measured beside the running 5.63 client for each of
/// them: 3 to 7 pixels above where the wearer otherwise is.
#[rustfmt::skip]
/// The Mighty Legend set (5.63 `1402330d0`).
pub fn floating_set(worn: &[u16; 9]) -> bool {
    [worn[HAT], worn[SHIRT], worn[PANTS], worn[SHOES]] == [12422, 12424, 12426, 12428]
}
const FLOATING: &[u16] = &[
    5088, 10810, 11006, 11300, 11700, 11750, 11752, 11882, 11884, 12432, 12434, 12634, 12848, 13320, 13412, 13414,
    13458, 13460, 13714, 13942, 14004, 14006, 14048, 14288, 14290,
];
pub fn floats(player: &Player) -> bool {
    floating_set(&player.looks()) || player.looks().iter().any(|id| FLOATING.contains(id)) || FLOATING.contains(&player.custom.other)
}

/// How far below its place the avatar is drawn (negative is up) because of what it wears. Do not
/// use it for somebody who sits, lies in bed or is transformed. `carried` is for an item whose
/// file says `ShouldHover` (5.43 `GetClotingAvatarOffset` 140a2ac40, flag 4).
pub fn hover(worn: &[u16; 9], carried: bool, ms: u64) -> f32 {
    let floats = worn[HAND] == 1876
        || matches!(worn[SHOES], 1740 | 1758 | 3074 | 6372 | 8834 | 9252 | 11628)
        || worn[PANTS] == 4946
        || worn[CHEST] == 6064
        || matches!(worn[HAT], 8496 | 10016);
    if worn[SHOES] == 1496 {
        return -8. + 2. * pulse(ms, 1000);
    }
    if floats {
        return -5. + 2. * pulse(ms, 1000);
    }
    let lift = if carried { -5. + 2. * pulse(ms, 1000) } else { 0. };
    let shoes = match worn[SHOES] {
        9360 | 10066 | 10404 | 11310 => -8.,
        10668 => -10.,
        10990 => -7.,
        10248 => -6.,
        4998 | 8314 | 8356 | 8368 | 8608 | 8812 | 9056 | 9426 | 9470 | 10236 | 10890 => -5.,
        6038 | 6040 | 6194 | 6196 | 7562 | 7640 | 7642 | 7906 | 8054 | 9208 | 10720 | 11012 => -4.,
        10504 => -3.,
        11356 => -2.,
        8018 | 9034 => -1.,
        7756 | 8494 => 3.,
        _ => 0.,
    };
    if shoes != 0. {
        return shoes + lift;
    }
    lift + match (worn[HAND], worn[BACK]) {
        (11326, _) => -10.,
        (13936, _) => -5.,
        (_, 8586) => -4.,
        _ => 0.,
    }
}

/// A particle of a kind `particles.rs` does not have.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Trail {
    kind: i32,
    at: [f32; 2],
    vel: [f32; 2],
    angle: f32,
    value: f32,
    value2: f32,
    life: f32,
    start: f32,
}
/// Kinds `Trails` moves and draws itself.
pub const OWN_KINDS: [i32; 13] =
    [0x13, 0x33, 0x4e, 0x52, 0x5d, 0x5f, 0x65, 0x6b, 0xee, 0xfd, 0x10c, 0x16d, 0x171];
const MAX_TRAILS: usize = 512;

/// The clothing particles of everybody in the world.
#[derive(Clone, Debug, Default)]
pub struct Trails {
    list: Vec<Trail>,
    rand: Rand,
}
impl Trails {
    /// The kind and the place of each.
    pub fn alive(&self) -> impl Iterator<Item = (i32, [f32; 2])> {
        self.list.iter().map(|t| (t.kind, t.at))
    }
    pub fn len(&self) -> usize {
        self.list.len()
    }
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }
    pub fn has(&self, kind: i32) -> bool {
        self.list.iter().any(|t| t.kind == kind)
    }
    pub fn clear(&mut self) {
        self.list.clear();
    }

    /// Adds a particle here, or to `others` when that is where its kind lives.
    pub fn spawn(&mut self, s: Spawn, others: &mut Particles) -> bool {
        if !OWN_KINDS.contains(&s.kind) {
            return others.add(s.kind, s.at, s.add);
        }
        let Add { angle, value, value2, .. } = s.add;
        if self.list.len() >= MAX_TRAILS || ![s.at[0], s.at[1], angle, value, value2].iter().all(|v| v.is_finite()) {
            return false;
        }
        let rand = &mut self.rand;
        let mut p =
            Trail { kind: s.kind, at: s.at, vel: [0.; 2], angle, value: 1., value2, life: 0.5, start: s.at[0] };
        match s.kind {
            0x13 => p.value2 = value,
            // Bats: value 1 is the pale kind.
            0x33 => {
                let (sin, cos) = angle.to_radians().sin_cos();
                p.vel = [cos * 120., sin * 120.];
                p.angle = (angle + 90. + rand.float(-30., 30.)).rem_euclid(360.);
                if p.angle > 180. {
                    p.angle -= 360.;
                }
                p.start = value;
                p.value = rand.float(0., 1.);
                p.value2 = rand.float(0.8, 1.5);
                p.life = 5.;
            }
            0x4e | 0x6b => {
                p.vel = [rand.float(-10., 10.), rand.float(-10., 10.)];
                p.angle = rand.float(0., 360.);
                p.value = if s.kind == 0x4e { rand.float(0.25, 0.75) } else { 1. };
                p.life = if s.kind == 0x4e { 1. } else { 2. };
            }
            0x5d => {
                p.value = if value == 0. { rand.float(0.5, 0.8) } else { value };
                p.value2 = if value2 == 0. { 1. } else { value2 };
                p.angle = 0.;
                p.life = 1.;
            }
            0x5f => {
                p.vel = [value * 0.4, value2 * 0.4];
                p.value2 = 0.5;
                p.life = 1.;
            }
            0x65 => {
                p.vel = [0., 150.];
                p.value = 0.5;
                p.value2 = 1.;
            }
            0x16d => {
                p.angle = 0.;
                p.value = 0.6;
                p.value2 = if rand.int(0, 2) == 0 { -90. } else { 90. };
                p.life = if value > 0. { value } else { 3. };
            }
            // Jet streams: the angle and value carry the wearer's speed.
            _ => {
                let away = (-250f32).atan2(angle);
                p.vel = [angle - away.cos() * 250., (value - away.sin() * 250.).max(0.)];
                p.angle = away.to_degrees();
            }
        }
        self.list.push(p);
        true
    }

    pub fn tick(&mut self, dt: f32) {
        let dt = if dt.is_finite() { dt.clamp(0., 0.25) } else { 0. };
        for p in &mut self.list {
            p.life -= dt;
            match p.kind {
                0x13 => p.value -= 2. * dt,
                0x33 => {
                    particles::toward(&mut p.vel[0], 0., 50. * dt);
                    p.vel[1] -= 100. * dt;
                    particles::toward(&mut p.angle, 0., 50. * dt);
                    p.value = (p.value + 2. * dt) % 1.;
                    p.value2 -= 0.2 * dt;
                    if p.value2 <= 0. {
                        p.life = 0.;
                    }
                }
                0x4e => {
                    p.angle += 720. * dt;
                    p.value -= dt;
                    particles::toward(&mut p.vel[0], 0., 20. * dt);
                    particles::toward(&mut p.vel[1], 0., 20. * dt);
                }
                0x5d => {
                    p.value -= dt;
                    p.value2 -= 1.5 * dt;
                    if p.value2 < 0. {
                        p.life = 0.;
                    }
                }
                0x5f => {
                    if p.life > 0.5 {
                        p.value2 += 1.5 * dt;
                    } else {
                        p.value2 -= dt;
                        p.value -= 2. * dt;
                    }
                }
                0x65 => {
                    p.value -= dt;
                    p.value2 -= 2. * dt;
                }
                0x6b => {
                    p.angle -= 720. * dt;
                    p.value = if p.life > 0.02 { self.rand.float(0.01, p.life * 0.5) } else { 0. };
                    particles::toward(&mut p.vel[0], 0., 20. * dt);
                    p.vel[1] -= 30. * dt;
                }
                0x16d => {
                    let pull = if p.angle > 0. { -160. } else { 160. };
                    p.value2 = (p.value2 + pull * dt).clamp(-90., 90.);
                    p.angle += p.value2 * dt;
                    p.vel[0] += self.rand.float(-30., 30.) * dt;
                    p.vel[1] += 5. * dt;
                    p.value = (p.value + dt / 3.).min(1.);
                }
                _ => {
                    let pull = if matches!(p.kind, 0xee | 0xfd) { p.value2 } else { 1. };
                    p.vel[1] += 100. * dt * pull;
                    p.angle = p.vel[1].atan2(-p.vel[0]).to_degrees().clamp(45., 135.);
                    p.value -= dt;
                }
            }
            p.at[0] += p.vel[0] * dt;
            p.at[1] += p.vel[1] * dt;
        }
        self.list.retain(|p| p.life > 0. && (p.kind == 0x33 || p.value > 0.));
    }

    pub fn draw(&self, canvas: &mut Canvas, textures: &HashMap<String, TextureData>, camera: &Camera) {
        let before = canvas.additive;
        for p in &self.list {
            let look = p.look();
            let Some(texture) = textures.get(look.sheet) else { continue };
            let alpha = (look.alpha.clamp(0., 1.) * 255.) as u8;
            canvas.additive = look.additive;
            particles::sprite(
                canvas,
                texture,
                camera,
                look.cell,
                look.at,
                look.scale,
                [255, 255, 255, alpha],
                p.angle,
                look.flipped,
            );
        }
        canvas.additive = before;
    }
}

struct TrailLook {
    sheet: &'static str,
    cell: [u32; 2],
    at: [f32; 2],
    scale: [f32; 2],
    alpha: f32,
    additive: bool,
    flipped: bool,
}
impl Trail {
    fn look(&self) -> TrailLook {
        const MAIN: &str = "game/particles.rttex";
        const SECOND: &str = "game/particles2.rttex";
        const FOURTH: &str = "game/particles4.rttex";
        let (sin, cos) = self.angle.to_radians().sin_cos();
        let v = self.value;
        let same = |s: f32| [s; 2];
        let (sheet, cell, scale, alpha, additive, flipped) = match self.kind {
            0x13 => {
                let n = self.value2.clamp(0., 7.) as u32;
                (MAIN, [7 - n, n + 1], same(1.), v, false, true)
            }
            0x33 => {
                let n = ((v * 4.) as u32).min(3);
                let n = if n == 3 { 1 } else { n };
                let cell = if self.start == 0. { [3 + n, 3] } else { [6 + n, 8] };
                (MAIN, cell, same(self.value2), 1., false, false)
            }
            0x4e => (MAIN, [10, 4], same(v), 1., false, false),
            0x5d => (MAIN, [0, 4], same(v), self.value2, true, false),
            0x5f => (MAIN, [8, 1], same(self.value2), v, false, true),
            0x65 => (MAIN, [13, 5], [2. - 2. * v, v], self.value2, true, false),
            0x6b => (MAIN, [15, 5], same(v), 1., true, false),
            0x10c => (SECOND, [14 + (self.start as i32 & 1) as u32, 9], same(1.), v, false, false),
            0x16d => (FOURTH, [12, 13], same(v), self.life * 2., false, self.start as i32 & 1 != 0),
            0x171 => (FOURTH, [15, 14], same(1.), v, false, false),
            0xee | 0xfd => {
                let wave = 0.25 * (self.life / 0.25 * TAU).sin();
                let (sheet, cell) = if self.kind == 0xee { (MAIN, [9, 11]) } else { (SECOND, [2, 2]) };
                (sheet, cell, [self.value2 + wave, 1. + wave], v * 150. / 255., false, true)
            }
            _ => (MAIN, [12, 4], same(v), v, false, false),
        };
        // Streams start at their point, falling leaves hang from it; the rest are centred.
        let at = match self.kind {
            0x52 | 0xee | 0xfd | 0x10c | 0x171 => {
                [self.at[0] + cos * 16. * scale[0], self.at[1] + sin * 16. * scale[0]]
            }
            0x16d => [self.at[0] - sin * 16. * scale[1], self.at[1] + cos * 16. * scale[1]],
            _ => self.at,
        };
        TrailLook { sheet, cell, at, scale, alpha, additive, flipped }
    }
}

#[cfg(test)]
#[path = "effects_tests.rs"]
mod tests;
