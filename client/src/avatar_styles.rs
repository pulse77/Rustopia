// SPDX-License-Identifier: MIT
//! Avatar looks the server sets with a call of their own: role skins and icons, the death and
//! respawn animations, the Mad Hatter and Balloon Bunny hats, the styles of the Grow Air Balloon
//! and the Plasma Globe Heart, the modes of the Pure Being, the bites taken out of the Pineapple
//! Pizza Paddle, and the billboard.
//!
//! 5.63: `CheckSkinSurfaces` 1403fd930, role sheets 14068ad50, `DrawPlayerNameLabel` 140506950,
//! `CheckUpdateDead` 1403f86f0, `UpdateDead` 1403e3d80, `UpdateDead_PVE` 1403e42d0, Seasons Close
//! 1407fcd30, Coming Home 1407fa2a0, Death Standing 1407fc5e0, Angel of Mercy 1407f9b80,
//! `UpdateCharFlagRenderers` 1403e1330, overlay hats 1402fd9d0, Air Balloon 1401cbd60, 140211270
//! and 1403daed9, Plasma Heart 1400ec050, 14010cc20, 14011d2e0, 140120560 and 140130c90,
//! `GetColorTransformMatrix` 1403bb240, `RenderBillboard` 14040d370.
//! Statements marked "5.43" were not checked in the 5.63 code.
//!
//! The animations' pictures, the hearts' trails and the paddle's slices are new-style particles
//! (`ParticleV2`) and are not here.
use crate::{
    avatar::{CountryBadges, Player},
    clothing::{
        self,
        effects::{Figure, Sprite},
    },
    emotes::Rand,
    furniture,
    items::ItemDatabase,
    render::Rect,
    world_view::sin_pulse_by_ms,
};
use std::time::Duration;

const BALLOONS: &str = "game/particles_large2.rttex";
const BASKET: &str = "game/player_feet_monthly1.rttex";
const HEART: &str = "game/player_cosmetics2.rttex";
const PLASMA: &str = "game/sf_goct.rttex";
const STARS: &str = "game/particles7.rttex";
const SIT_SKINS: &str = "game/player_sit_skins.rttex";
const SLEEP_SKINS: &str = "game/player_head_sleep.rttex";
const ORDINARY_BODY: &str = "game/player_head.rttex";
/// By role: farmer, builder, surgeon, fisher, cook, startopian. The numbers are not in order.
const ROLE_SKINS: [&str; 6] = [
    "game/player_head_skin1.rttex",
    "game/player_head_skin3.rttex",
    "game/player_head_skin2.rttex",
    "game/player_head_skin4.rttex",
    "game/player_head_skin6.rttex",
    "game/player_head_skin5.rttex",
];
const ROLE_ICONS: [&str; 6] = [
    "game/gui_rol_1.rttex",
    "game/gui_rol_3.rttex",
    "game/gui_rol_2.rttex",
    "game/gui_rol_4.rttex",
    "game/gui_rol_6.rttex",
    "game/gui_rol_5.rttex",
];
/// The cell of `SIT_SKINS` and `SLEEP_SKINS`, by role.
const RESTING: [[u32; 2]; 6] = [[0, 0], [2, 0], [1, 0], [3, 0], [1, 1], [0, 1]];
/// Sheets no item names.
pub const ASSETS: [&str; 19] = [
    BALLOONS,
    BASKET,
    HEART,
    PLASMA,
    STARS,
    SIT_SKINS,
    SLEEP_SKINS,
    ROLE_SKINS[0],
    ROLE_SKINS[1],
    ROLE_SKINS[2],
    ROLE_SKINS[3],
    ROLE_SKINS[4],
    ROLE_SKINS[5],
    ROLE_ICONS[0],
    ROLE_ICONS[1],
    ROLE_ICONS[2],
    ROLE_ICONS[3],
    ROLE_ICONS[4],
    ROLE_ICONS[5],
];

const SHIRT: usize = 1;
const PANTS: usize = 2;
const SHOES: usize = 3;
const FACE: usize = 4;
const HAND: usize = 5;
const HAIR: usize = 7;

const AIR_BALLOON: u16 = 10666;
const PLASMA_HEART: u16 = 10810;
const PIZZA_PADDLE: u16 = 10888;
const PURE_BEING: u16 = 10914;
/// Shoes whose dead wearer is gone at once.
const VANISHING_SHOES: u16 = 7762;

const GHOST: u32 = 1 << 16;
const SUPER_SUPPORTER: u32 = 1 << 24;
/// Bits of the second state word that keep the two hats on.
const MAD_HAT: u32 = 1 << 17;
const BUNNY_HAT: u32 = 1 << 26;
/// Render flags of items.dat.
const OVERLAY: u32 = 4;
const LIFTED: u32 = 8;
const GLOWS: u32 = 0x1000;

const WHITE: [u8; 4] = [255; 4];

fn sprite(asset: &str, cell: [u32; 2], size: u32, anchor: [f32; 2], alignment: u8, tint: [u8; 4]) -> Sprite<'_> {
    Sprite {
        asset,
        cell,
        size: [size; 2],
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
fn faded(alpha: f32) -> [u8; 4] {
    [255, 255, 255, (alpha.clamp(0., 1.) * 255.) as u8]
}
fn ghost(player: &Player) -> bool {
    player.state[0] & GHOST != 0
}

// ---- Role skins and icons ----

/// The body sheet for `role`, in place of `current`, the sheet the avatar would have. It has the
/// cells of the ordinary one and takes the skin colour like it. A body that something else has
/// changed already stays, and so do the skins that come with three items.
pub fn role_body(player: &Player, role: u32, current: &str) -> Option<&'static str> {
    let own = role_skin_allowed(player) && current == ORDINARY_BODY;
    ROLE_SKINS.get(role as usize).copied().filter(|_| own)
}
fn role_skin_allowed(player: &Player) -> bool {
    let worn = player.looks();
    worn[HAIR] != 7258 && worn[PANTS] != 7302 && worn[SHIRT] != 7948
}
/// Sheet and 32 px cell of a sitting body with a role skin.
pub fn role_seated(player: &Player, role: u32) -> Option<(&'static str, [u32; 2])> {
    RESTING.get(role as usize).filter(|_| role_skin_allowed(player)).map(|&cell| (SIT_SKINS, cell))
}
/// The same for somebody asleep in a bed.
pub fn role_asleep(player: &Player, role: u32) -> Option<(&'static str, [u32; 2])> {
    RESTING.get(role as usize).filter(|_| role_skin_allowed(player)).map(|&cell| (SLEEP_SKINS, cell))
}

/// One picture of a role icon. `sheet` is `None` for the player's country flag, which the
/// original draws behind the icon of a donor.
#[derive(Clone, Copy, Debug)]
pub struct NameIcon {
    pub sheet: Option<&'static str>,
    pub rect: Rect,
    pub tint: [u8; 4],
    pub additive: bool,
}

/// The icon of `role` left of a name, back to front. Role 6 and unknown roles have none.
///
/// `flag` is the middle of the flag beside the name, `height` the height of the name and `gap`
/// seven interface pixels. The title pictures of `title_icons.rs` hang on the name itself, so
/// neither moves the other: a title on the left covers the flag's place and the icon is
/// further left.
pub fn role_icon(player: &Player, role: i32, flag: [f32; 2], height: f32, gap: f32, now: Duration) -> Vec<NameIcon> {
    let Some(&sheet) = usize::try_from(role).ok().and_then(|role| ROLE_ICONS.get(role)) else {
        return Vec::new();
    };
    let CountryBadges { max_level, master, donor, .. } = player.badges;
    let mut x = flag[0] - gap - height;
    let mut scale = height / 32.;
    if player.state[0] & SUPER_SUPPORTER != 0 {
        scale *= 1.25;
        x -= gap * 1.25;
    }
    let swell = |ms| sin_pulse_by_ms(now, ms).abs();
    let icon = |sheet, scale: f32, tint, additive| {
        let edge = 32. * scale;
        let rect = Rect { x: x - edge * 0.5, y: flag[1] - edge * 0.5, w: edge, h: edge };
        NameIcon { sheet, rect, tint, additive }
    };
    let mut out = Vec::new();
    if max_level || master {
        out.push(icon(Some(sheet), scale + swell(8000.) * 0.3, WHITE, true));
    } else if donor {
        let part = |ms| (swell(ms) * 127. + 128.) as u8;
        let tint = [part(20000.), part(12000.), part(16000.), 255];
        out.push(icon(None, scale + swell(8000.) * 0.25, tint, true));
    }
    out.push(icon(Some(sheet), scale, WHITE, false));
    out
}

// ---- Dying and coming back ----

/// What happens to a dead avatar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Death {
    /// Spinning arms, pale, shrinking after a second.
    Ordinary,
    /// `body_effects::Airlock` moves it.
    Airlock,
    /// Killed while holding one of the gauntlets: the arms shake and it shrinks twice as fast.
    Gauntlet,
    /// It keeps its size: MAW weather, or the Radiant Doomstaff (`special_deaths`).
    Held,
    /// Gone at once.
    Gone,
    /// It stays as it was, in its ordinary colours, until it respawns.
    Frozen,
    SeasonsClose,
    ComingHome,
    Standing,
}

/// The original moves the body of the bought animations only on a server whose protocol is above
/// 999999 (`pve`). Known servers are near 200, and there any animation, known or not, only
/// switches the ordinary death off: the particles play around an avatar that stands still.
/// Airlock and gauntlet come first.
pub fn death(player: &Player, pve: bool) -> Option<Death> {
    if !player.dead {
        return None;
    }
    if crate::special_deaths::held(player) {
        return Some(Death::Held);
    }
    let worn = player.looks();
    let id = player.extra.death_anim;
    // The callback's number is signed.
    let chosen = id as i32 > 0;
    Some(if (6874..=6878).contains(&worn[HAND]) {
        Death::Gauntlet
    } else if player.body.airlock().is_some() {
        Death::Airlock
    } else if worn[SHOES] == VANISHING_SHOES {
        Death::Gone
    } else if !chosen {
        Death::Ordinary
    } else {
        match id {
            1 if pve => Death::SeasonsClose,
            2 if pve => Death::ComingHome,
            3 if pve => Death::Standing,
            _ => Death::Frozen,
        }
    })
}

/// How a dead avatar is posed when it is not the ordinary way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeathPose {
    /// Body frame of the face; `None` keeps the one it had.
    pub face: Option<u8>,
    /// The arms, in the order of `Pose::angles`; `None` keeps them.
    pub arms: Option<[f32; 2]>,
    /// Down is positive, in world pixels.
    pub offset: f32,
    pub alpha: f32,
    pub shadow: bool,
}

const SMALLEST: f32 = 0.01;
/// Milliseconds an Angel of Mercy keeps the avatar out of sight.
const ANGEL_HIDES: f32 = 600.;
const ANGEL_OF_MERCY: u32 = 3;

/// The clock of a death and of the return from it.
#[derive(Clone, Debug)]
struct Passing {
    dead: bool,
    respawns: u32,
    time: f32,
    /// `m_scaleAdjust`, equal for both axes here.
    scale: f32,
    alpha: f32,
    arms: [f32; 2],
    /// `subAction`: which way the arms point, and the time to the next change.
    sub: i32,
    shake: f32,
    hidden: f32,
}
impl Default for Passing {
    fn default() -> Self {
        Self { dead: false, respawns: 0, time: 0., scale: 1., alpha: 1., arms: [0.; 2], sub: 0, shake: 0., hidden: 0. }
    }
}

fn toward(value: f32, target: f32, step: f32) -> f32 {
    value + (target - value).clamp(-step, step)
}
/// `TurnAngleToward_Degrees` 140d01b90: the short way round.
fn turn(angle: f32, target: f32, step: f32) -> f32 {
    let away = (target - angle + 180.).rem_euclid(360.) - 180.;
    (angle + away.clamp(-step, step)).rem_euclid(360.)
}

impl Passing {
    fn update(&mut self, player: &Player, kind: Option<Death>, rand: &mut Rand, dt: f32) {
        let respawns = player.extra.respawns;
        if respawns != self.respawns {
            // It always grows back from nothing.
            *self = Self { respawns, scale: SMALLEST, ..Self::default() };
            if player.extra.respawn_anim == ANGEL_OF_MERCY {
                self.hidden = ANGEL_HIDES;
            }
        }
        let Some(kind) = kind else {
            if self.dead {
                // The death ran out: it grows back from the size it had. An airlock keeps that
                // size itself and stops at a length of 0.1.
                let scale = if player.body.airlock().is_some() { 0.07 } else { self.scale };
                *self = Self { respawns, scale, ..Self::default() };
            }
            self.scale = toward(self.scale, 1., 2. * dt);
            if self.hidden > 0. {
                self.hidden -= dt * 1000.;
                self.scale = SMALLEST;
            }
            return;
        };
        if !self.dead {
            *self = Self { dead: true, respawns, scale: self.scale, arms: player.pose.angles, ..Self::default() };
        }
        self.time += dt;
        let shrinks_after = match kind {
            Death::Ordinary | Death::Gauntlet => 1.,
            Death::SeasonsClose | Death::ComingHome => 0.5,
            Death::Gone => {
                self.scale = SMALLEST;
                return;
            }
            Death::Standing => {
                let scale = 1. - (self.time - 0.2).max(0.) / 1.3;
                if scale > 0.1 {
                    self.scale = scale;
                    self.alpha = (1. - (1. - scale) / 0.75).max(0.);
                } else {
                    self.alpha = 0.;
                }
                return;
            }
            Death::Airlock | Death::Frozen | Death::Held => f32::INFINITY,
        };
        let wanted = if self.time > shrinks_after { SMALLEST } else { 1. };
        let rate = if kind == Death::Gauntlet { 4. } else { 2. };
        self.scale = toward(self.scale, wanted, rate * dt);
        if matches!(kind, Death::ComingHome | Death::Gauntlet) {
            let target = if self.sub < 0x80 { 180. + self.sub as f32 } else { 180. - (self.sub - 0x80) as f32 };
            self.arms = [turn(self.arms[0], target, 900. * dt), turn(self.arms[1], 360. - target, 900. * dt)];
            self.shake += dt;
            if self.shake > 0.06 {
                self.shake -= 0.06;
                self.sub = if self.sub < 0x80 { rand.int(0x80, 0x94) } else { rand.int(0, 0x14) };
            }
        }
    }
}

// ---- Air Balloon and Plasma Heart ----

/// How the balloon hangs over its basket, and the flame that lights it while it climbs or falls.
#[derive(Clone, Copy, Debug)]
struct Balloon {
    sway: f32,
    target: f32,
    burning: bool,
    /// Seconds since `burning` changed.
    since: f32,
}
impl Default for Balloon {
    fn default() -> Self {
        Self { sway: 0., target: 13., burning: false, since: 1. }
    }
}
impl Balloon {
    fn update(&mut self, velocity: [f32; 2], dt: f32) {
        let burning = velocity[1] != 0.;
        if burning != self.burning {
            (self.burning, self.since) = (burning, 0.);
        }
        self.since = (self.since + dt).min(1.);
        let rate = if velocity[0] == 0. {
            if self.sway <= -12. {
                self.target = 12.;
            } else if self.sway >= 12. {
                self.target = -12.;
            }
            0.25
        } else {
            self.target = 16f32.copysign(velocity[0]);
            if self.sway * velocity[0].signum() >= 16. {
                return;
            }
            2.
        };
        self.sway += self.target * 2. * dt * rate;
    }
    fn glow(&self) -> f32 {
        if self.burning { self.since } else { 1. - self.since }
    }
}

const PLASMA_COLOURS: [[u8; 3]; 3] = [[0x0f, 0x37, 0xd2], [0xca, 0x4a, 0x02], [0x91, 0xf5, 0xff]];
/// Milliseconds one style takes to turn into another.
const PLASMA_FADE: f32 = 5000.;

#[derive(Clone, Copy, Debug)]
struct Plasma {
    style: usize,
    last: usize,
    fade: f32,
    /// Runs down from 1000 ms to 0.
    aura: f32,
    aura_angle: f32,
    spark_angles: [f32; 2],
    spark_frame: u64,
    star: f32,
    brighter: bool,
}
impl Default for Plasma {
    fn default() -> Self {
        Self {
            style: 0,
            last: 0,
            fade: PLASMA_FADE,
            aura: 0.,
            aura_angle: 0.,
            spark_angles: [0.; 2],
            spark_frame: 1,
            star: 0.,
            brighter: true,
        }
    }
}
impl Plasma {
    fn update(&mut self, now_ms: u64, dt: f32, rand: &mut Rand) {
        let ms = dt * 1000.;
        self.fade += ms;
        if self.fade >= PLASMA_FADE {
            self.last = self.style;
        }
        self.aura -= ms;
        if self.aura <= 0. {
            self.aura = 1000.;
            self.aura_angle = rand.int(0, 361) as f32;
        }
        let frame = now_ms / 200 % 4;
        if frame == 0 && self.spark_frame != 0 {
            self.spark_angles = [0; 2].map(|_: i32| rand.int(0, 361) as f32);
        }
        self.spark_frame = frame;
        if self.star >= 1000. {
            self.brighter = false;
        } else if self.star <= 0. {
            self.brighter = true;
        }
        self.star = (self.star + if self.brighter { ms } else { -ms }).clamp(0., 1000.);
    }
    /// The styles to draw and how strong each is.
    fn shares(&self) -> impl Iterator<Item = (usize, f32)> {
        let new = if self.style == self.last { 1. } else { (self.fade / PLASMA_FADE).clamp(0., 1.) };
        [(self.last, 1. - new), (self.style, new)].into_iter().filter(|s| s.1 > 0.)
    }
}

// ---- Billboard ----

/// The offer an avatar carries. The price is in its caption (`tile_prompt`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Billboard {
    pub item: u16,
    pub enabled: bool,
    pub buying: bool,
    /// World Locks for one item, else items for one World Lock.
    pub each: bool,
    pub price: i32,
}
impl Billboard {
    /// `OnBillboardChange` 14050c810: the item, the text "enabled,buying", the price and its
    /// kind. Without an item the old one stays.
    pub fn set(&mut self, item: u32, text: &str, price: i32, each: bool) {
        (self.price, self.each) = (price, each);
        let mut flags = text.split(',').map(|part| part.trim().parse::<i32>().unwrap_or(0) != 0);
        self.enabled = flags.next().unwrap_or(false);
        self.buying = flags.next().unwrap_or(false);
        if let Some(item) = u16::try_from(item).ok().filter(|&item| item > 0) {
            self.item = item;
        }
    }
}

/// An item picture around its middle, 32 px times `scale` wide, for `tile_visuals::draw_icon_tinted`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoardIcon {
    pub item: u16,
    pub centre: [f32; 2],
    pub scale: f32,
    pub tint: [u8; 4],
}

/// The board beside the head of an avatar, back to front, whose feet are at `feet` in the world.
/// It is drawn over everything the avatar wears, also over the figures of `body_effects::whole`.
pub fn billboard(board: Billboard, db: &ItemDatabase, feet: [f32; 2]) -> Vec<BoardIcon> {
    const BLACK: [u8; 4] = [0, 0, 0, 255];
    if !board.enabled || board.item == 0 {
        return Vec::new();
    }
    let [x, y] = [feet[0] - 24., feet[1] - 32.];
    let icon = |item, x, y, scale, tint| BoardIcon { item, centre: [x, y], scale, tint };
    let sign = if board.buying { 8282 } else { 12438 };
    let mut out = vec![icon(sign, x - 1., y + 1., 0.7, BLACK), icon(sign, x, y, 0.7, WHITE)];
    if let Some(item) = db.records.get(usize::from(board.item)) {
        // The original also moves seeds, because its item drawing puts them off the middle;
        // `draw_icon_tinted` does not.
        let seed = item.action == 19 && !matches!(board.item, 0x263 | 0x1167);
        let scale = if seed { 0.6 } else { 0.42 };
        out.push(icon(board.item, x - 2., y, scale, BLACK));
        out.push(icon(board.item, x - 1., y - 1., scale, WHITE));
    }
    out
}

// ---- One avatar ----

/// What the looks of this file remember for one avatar. Set the public fields when their call
/// arrives, not on every update: some of them change by themselves afterwards.
#[derive(Clone, Debug, Default)]
pub struct State {
    /// `OnMadHatterUpdate` and `OnBalloonBunnyUpdate`: item IDs.
    pub mad_hat: i32,
    pub bunny_hat: i32,
    /// `OnChangeAirBalloonStyle`.
    pub balloon_style: i32,
    /// `OnPineapplePizzaPaddleUpdate`: the bites taken. Every punch takes one more.
    pub paddle: i32,
    pub billboard: Billboard,
    /// `OnChangeRoleSkin` and `OnChangeRoleIcon`.
    pub role_skin: Option<u32>,
    pub role_icon: Option<i32>,
    /// The server's protocol is above 999999, see `death`.
    pub pve: bool,
    /// Whether the hats have been put on.
    hats_on: [bool; 2],
    balloon: Balloon,
    plasma: Plasma,
    /// Seconds into the punch seen last.
    punch: Option<f32>,
    passing: Passing,
    sound: Option<&'static str>,
    rand: Rand,
}

impl State {
    /// `OnChangePlasmaGlobeHeartStyle`: the style, and whether it fades in over five seconds.
    /// Unknown styles look like the first.
    pub fn set_plasma(&mut self, style: i32, fades: bool) {
        let style = known(style, PLASMA_COLOURS.len());
        if style == self.plasma.style {
            return;
        }
        self.plasma.last = if fades { self.plasma.style } else { style };
        self.plasma.style = style;
        self.plasma.fade = 0.;
    }
    /// The style `set_plasma` was given.
    pub fn plasma_style(&self) -> i32 {
        self.plasma.style as i32
    }
    /// `OnClothingModified` takes both hats off (5.43).
    pub fn clothing_changed(&mut self) {
        (self.mad_hat, self.bunny_hat, self.hats_on) = (0, 0, [false; 2]);
    }
    /// A sound to play since the last call.
    pub fn take_sound(&mut self) -> Option<&'static str> {
        self.sound.take()
    }

    /// One step. `pve` is whether the server's protocol is above 999999.
    pub fn update(&mut self, player: &Player, pve: bool, now_ms: u64, dt: f32) {
        if !dt.is_finite() || dt <= 0. {
            return;
        }
        let bits = [MAD_HAT, BUNNY_HAT].map(|bit| player.state[1] & bit != 0);
        for (i, id) in [&mut self.mad_hat, &mut self.bunny_hat].into_iter().enumerate() {
            if bits[i] {
                self.hats_on[i] |= *id != 0;
            } else if self.hats_on[i] {
                (*id, self.hats_on[i]) = (0, false);
            }
        }
        let worn = player.looks();
        if worn[SHOES] == AIR_BALLOON {
            self.balloon.update(player.velocity, dt);
        }
        if worn[SHIRT] == PLASMA_HEART {
            self.plasma.update(now_ms, dt, &mut self.rand);
        }
        let punch = player.pose.interaction.as_ref().filter(|a| !a.build).map(|a| a.elapsed);
        let begun = punch.is_some_and(|now| self.punch.is_none_or(|before| now < before));
        self.punch = punch;
        if worn[HAND] == PIZZA_PADDLE {
            self.paddle = self.paddle.saturating_add(i32::from(begun));
            if !(0..PADDLE_CELLS).contains(&self.paddle) {
                self.paddle = 0;
            }
        }
        let kind = death(player, pve);
        // Death Standing's sound does not need the special server.
        if kind.is_some() && !self.passing.dead && player.extra.death_anim == 3 {
            self.sound = Some("audio/gauntlet_spawn.wav");
        }
        self.passing.update(player, kind, &mut self.rand, dt);
    }

    /// How large the avatar is drawn, about its feet. An airlock has a scale of its own.
    pub fn scale(&self) -> f32 {
        self.passing.scale
    }
    /// Items whose pictures are needed.
    pub fn shown_items(&self) -> [u16; 3] {
        [self.mad_hat, self.bunny_hat, self.billboard.item.into()].map(|id| u16::try_from(id).unwrap_or(0))
    }
    /// Too small to be seen: the end of a death, or an Angel of Mercy that has not let go yet.
    pub fn vanished(&self) -> bool {
        self.passing.scale <= SMALLEST || self.passing.alpha <= 0.
    }
    /// Where a layer anchored at `anchor` goes, for an avatar whose feet are drawn at `feet`.
    pub fn place(&self, anchor: [f32; 2], feet: [f32; 2]) -> [f32; 2] {
        [0, 1].map(|i| feet[i] + (anchor[i] - feet[i]) * self.passing.scale)
    }
    /// The pose of a dead avatar; `None` for the living and for the deaths posed elsewhere.
    pub fn death_pose(&self, player: &Player, pve: bool) -> Option<DeathPose> {
        let still = DeathPose { face: None, arms: None, offset: 0., alpha: 1., shadow: true };
        match death(player, pve)? {
            Death::Frozen | Death::SeasonsClose => Some(still),
            Death::ComingHome | Death::Gauntlet => Some(DeathPose { face: Some(11), arms: Some(self.passing.arms), ..still }),
            Death::Standing => Some(DeathPose {
                face: Some(11),
                arms: Some([180.; 2]),
                offset: (1. - self.passing.scale) * -32.,
                alpha: self.passing.alpha,
                shadow: false,
            }),
            Death::Ordinary | Death::Airlock | Death::Held | Death::Gone => None,
        }
    }
}

/// The original would read past its tables with an unknown style.
fn known(style: i32, count: usize) -> usize {
    usize::try_from(style).ok().filter(|&style| style < count).unwrap_or(0)
}

/// The two hats, over everything else the avatar wears.
pub fn hats<'a>(player: &Player, state: &State, db: &'a ItemDatabase, fig: Figure) -> Vec<Sprite<'a>> {
    let mut out = Vec::new();
    if fig.shadow || ghost(player) || fig.tint[3] <= 0xe0 {
        return out;
    }
    for (on, id) in state.hats_on.into_iter().zip([state.mad_hat, state.bunny_hat]) {
        let item = usize::try_from(id).ok().filter(|&id| on && id > 0).and_then(|id| db.records.get(id));
        let Some(item) = item else { continue };
        let flags = clothing::effects::render_flags(item);
        let Ok(sheet) = std::str::from_utf8(&item.texture) else { continue };
        if flags & OVERLAY == 0 || sheet.is_empty() {
            continue;
        }
        let tall = matches!(id, 7314 | 7316 | 7318 | 8070 | 8072 | 8074) || (0x151e..=0x1524).contains(&id);
        let lift = if flags & LIFTED == 0 {
            0.
        } else if tall {
            32.
        } else {
            16.
        };
        let cell = [u32::from(item.texture_x), u32::from(item.texture_y)];
        let hat = Sprite {
            flipped: player.facing_left,
            ..sprite(sheet, cell, 32, [fig.center, fig.bottom - lift], 1, WHITE)
        };
        if flags & GLOWS != 0 {
            out.extend(clothing::effects::glow(hat, fig.ms));
        }
        out.push(hat);
    }
    out
}

/// A rope of the balloon, for `pets::string`: two pixels wide.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rope {
    pub from: [f32; 2],
    pub to: [f32; 2],
}
pub const ROPE_COLOUR: [u8; 4] = [0xd7, 0xd7, 0xd7, 0xff];

const BALLOON_CELLS: [&[[u32; 2]]; 4] = [&[[2, 3], [3, 3]], &[[4, 3], [5, 3]], &[[6, 3], [7, 3]], &[[6, 2]]];
/// Where the left, middle and right rope reach each balloon.
const ROPE_ENDS: [[[f32; 2]; 3]; 4] = [
    [[-16., -46.], [0., -40.], [16., -46.]],
    [[-16., -46.], [0., -40.], [16., -46.]],
    [[-15., -44.], [0., -40.], [15., -44.]],
    [[-15., -41.], [0., -40.], [15., -41.]],
];
const ROPE_STARTS: [[f32; 2]; 3] = [[-10., -4.], [0., -4.], [10., -4.]];

/// The basket and the balloon, for the shoes' step. `None` without the Grow Air Balloon. They
/// replace everything `clothing::classes` draws for it, which is the first style without a sway.
pub fn balloon(player: &Player, state: &State, fig: Figure) -> Option<Vec<Sprite<'static>>> {
    if player.looks()[SHOES] != AIR_BALLOON {
        return None;
    }
    let style = known(state.balloon_style, BALLOON_CELLS.len());
    let cells = BALLOON_CELLS[style];
    let frame = if style == 0 && player.velocity[0] == 0. { 0 } else { (fig.ms / 200) as usize % cells.len() };
    let side = if player.facing_left { -1. } else { 1. };
    let y = fig.bottom + 2.;
    let mut out = vec![
        sprite(BASKET, [7, 0], 32, [fig.center - 16. * side, y], 2, fig.tint),
        sprite(BASKET, [7, 1], 32, [fig.center + 16. * side, y], 2, fig.tint),
        sprite(BALLOONS, cells[frame], 64, [fig.center + state.balloon.sway, fig.bottom - 40.], 2, fig.tint),
    ];
    for one in &mut out {
        one.flipped = player.facing_left;
    }
    Some(out)
}

/// The flame's light and the ropes, behind the avatar, the light first.
pub fn balloon_behind(player: &Player, state: &State, fig: Figure) -> (Option<Sprite<'static>>, Vec<Rope>) {
    let worn = player.looks();
    let hidden = worn[SHOES] != AIR_BALLOON
        || fig.shadow
        || ghost(player)
        || player.extra.seat.sitting
        || furniture::sleeping_on_bed(player)
        || worn[SHIRT] == 10048
        || matches!(worn[FACE], 4260 | 4288)
        || player.body.may_2019 & 1 << 12 != 0;
    if hidden {
        return (None, Vec::new());
    }
    let sway = state.balloon.sway;
    let strength = state.balloon.glow();
    let light = (strength > 0.).then(|| Sprite {
        flipped: player.facing_left,
        ..sprite(BALLOONS, [7, 2], 64, [fig.center + sway, fig.bottom - 40.], 2, faded(strength))
    });
    let side = if player.facing_left { -1. } else { 1. };
    let ends = ROPE_ENDS[known(state.balloon_style, ROPE_ENDS.len())];
    let ropes = ROPE_STARTS.into_iter().zip(ends).map(|(from, to)| Rope {
        from: [fig.center + from[0] * side, fig.bottom + from[1]],
        to: [fig.center + to[0] * side + sway, fig.bottom + to[1]],
    });
    (light, ropes.collect())
}

/// The middle of the heart's plasma. Sitting and lying down move it.
fn heart(player: &Player, fig: Figure) -> [f32; 2] {
    let left = furniture::facing_left(player);
    // The chair's place is in the world; the figure may be drawn elsewhere.
    let feet = [player.position[0] + player.size[0] * 0.5, player.position[1] + player.size[1]];
    let [x, y] = if let Some(chair) = furniture::chair_position(player) {
        let x = if player.extra.seat.item == 0x644 { -12. } else { -6. };
        [chair[0] - feet[0] + x, chair[1] - feet[1] + 3.]
    } else if furniture::sleeping_on_bed(player) {
        [if left { 0. } else { -14. }, 8.]
    } else {
        [0., 4.]
    };
    [fig.center + x, fig.bottom + y - 24.]
}
fn plasma_shown(player: &Player, fig: Figure) -> bool {
    player.looks()[SHIRT] == PLASMA_HEART && !fig.shadow && !ghost(player)
}
fn plasma_piece(player: &Player, fig: Figure, cell: [u32; 2], angle: f32, tint: [u8; 4]) -> Sprite<'static> {
    Sprite {
        scale: [1.2; 2],
        angle,
        flipped: furniture::facing_left(player),
        ..sprite(PLASMA, cell, 64, heart(player, fig), 1, tint)
    }
}

/// The sparks behind the avatar.
pub fn plasma_behind(player: &Player, state: &State, fig: Figure) -> Vec<Sprite<'static>> {
    if !plasma_shown(player, fig) {
        return Vec::new();
    }
    let cell = [(fig.ms / 200 % 4) as u32, 3];
    let mut out = Vec::new();
    for (style, share) in state.plasma.shares() {
        let [r, g, b] = PLASMA_COLOURS[style];
        for (angle, strength) in state.plasma.spark_angles.into_iter().zip([0.8, 0.3]) {
            out.push(plasma_piece(player, fig, cell, angle, [r, g, b, (share * strength * 255.) as u8]));
        }
    }
    out
}
/// The aura in front of the avatar.
pub fn plasma_front(player: &Player, state: &State, fig: Figure) -> Vec<Sprite<'static>> {
    if !plasma_shown(player, fig) {
        return Vec::new();
    }
    let strength = (state.plasma.aura / 1000. + 0.2).clamp(0., 1.);
    let piece = |(style, share): (usize, f32)| {
        plasma_piece(player, fig, [style as u32 + 1, 2], state.plasma.aura_angle, faded(share * strength))
    };
    state.plasma.shares().map(piece).collect()
}
/// The shirt and its star, for the shirt's step. `None` without the Plasma Globe Heart. They
/// replace what `clothing::classes` draws for it, which is the first style.
pub fn plasma_shirt(player: &Player, state: &State, fig: Figure) -> Option<Vec<Sprite<'static>>> {
    if player.looks()[SHIRT] != PLASMA_HEART {
        return None;
    }
    if furniture::sleeping_on_bed(player) {
        return Some(Vec::new());
    }
    let left = furniture::facing_left(player);
    let mut out = vec![Sprite { flipped: left, ..sprite(HEART, [5, 1], 32, [fig.center, fig.bottom], 2, fig.tint) }];
    // The star keeps its colour in the shadow as well.
    if !ghost(player) {
        let x = fig.center + if left { -1. } else { 1. };
        let cell = [state.plasma.style as u32 * 2, 10];
        let tint = faded(state.plasma.star / 1000.);
        out.push(Sprite { flipped: left, ..sprite(STARS, cell, 32, [x, fig.bottom], 2, tint) });
    }
    Some(out)
}

pub const PADDLE_CELLS: i32 = 4;
/// The cell of the Pineapple Pizza Paddle in its own sheet, in place of the item's.
pub fn paddle_cell(player: &Player, state: &State) -> Option<[u32; 2]> {
    let bites = if (0..PADDLE_CELLS).contains(&state.paddle) { state.paddle as u32 } else { 0 };
    (player.looks()[HAND] == PIZZA_PADDLE).then_some([3 + bites, 14])
}

/// The colour a Pure Being turns to. Its pictures keep only their shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pure {
    Light,
    /// Nothing of this figure is drawn additively.
    Shadow,
}
impl Pure {
    /// The colour transform is so strong that every visible pixel ends up white or black.
    pub fn colour(self) -> [u8; 3] {
        match self {
            Self::Light => [255; 3],
            Self::Shadow => [0; 3],
        }
    }
}
/// `OnChangePureBeingMode`: 0 light, 1 shadow, anything else the ordinary avatar. Shadows of
/// avatars and the name are not changed.
pub fn pure_being(player: &Player) -> Option<Pure> {
    if player.looks()[PANTS] != PURE_BEING {
        return None;
    }
    match player.extra.pure_being {
        0 => Some(Pure::Light),
        1 => Some(Pure::Shadow),
        _ => None,
    }
}

#[cfg(test)]
#[path = "avatar_styles_tests.rs"]
mod tests;
