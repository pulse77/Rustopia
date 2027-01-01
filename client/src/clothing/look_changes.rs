// SPDX-License-Identifier: MIT
//! Worn items whose look changes by itself: rainbow colours, pulses, face items that some
//! expressions hide, the legs of motorcycle riders, items a server flag puts on, wearers that
//! flash black or white, the Mage's Orb, and when and where clothing particles may appear.
//!
//! 5.63 functions: `CalculateRainbowShift` 1403fd390, `RenderFaceItem` 1404102a0, motorcycle
//! legs 140404184..140404557 and 14041a530, `UpdateCharFlagRenderers` 1403e1330, overlays
//! 1402bd340, 14030c800 and 1402fd9d0, `GetColorTransformMatrix` 1403bb240, its clocks 1403784a0
//! and 14019fed0, Mage's Orb 1404127a1, pulses 14040e9d0, 14041079c, 14041c33d, 1404141e5 and
//! 140412f47. Statements marked "5.43" were not checked in the 5.63 code.
//!
//! Galaxy Skin's dust, stars and trails are new-style particles (`ParticleV2`) and are not here.
use crate::{
    avatar::Player,
    avatar_animation::AnimationState,
    avatar_render::color,
    avatar_styles::Pure,
    clothing::{
        self,
        effects::{Effects, Figure, Sprite},
        mounts::Trousers,
    },
    furniture,
    items::{ItemDatabase, ItemInfo},
};
use std::{f32::consts::TAU, time::Duration};

const SHIRT: usize = 1;
const PANTS: usize = 2;
const SHOES: usize = 3;
const FACE: usize = 4;
const HAND: usize = 5;
const BACK: usize = 6;
const HAIR: usize = 7;

const SIT: &str = "game/player_sit.rttex";
const SIT2: &str = "game/player_sit2.rttex";
const HORSE_PANTS: &str = "game/player_horsepants.rttex";
const ORB: &str = "game/player_handitem7.rttex";
const SPARKS: &str = "game/particles10.rttex";
/// Sheets that may be needed although no worn item names them: a server flag or a flash uses them.
pub const ASSETS: [&str; 7] = [
    SIT,
    SIT2,
    HORSE_PANTS,
    "game/player_faceitem6.rttex",
    "game/player_hair3.rttex",
    "game/player_cosmetics1.rttex",
    SPARKS,
];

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
/// A sine of the given period.
fn wave(ms: u64, period: u64) -> f32 {
    ((ms % period) as f32 / period as f32 * TAU).sin()
}
fn opaque(tint: u32) -> bool {
    tint & 0xff > 0xe0
}
/// ColorCombine 140d0e070: every byte a + b - 255; a white second colour changes nothing.
fn combine(a: u32, b: u32) -> u32 {
    let (x, y) = (a.to_le_bytes(), b.to_le_bytes());
    if b == u32::MAX {
        return a;
    }
    u32::from_le_bytes(std::array::from_fn(|i| (u16::from(x[i]) + u16::from(y[i])).saturating_sub(255) as u8))
}
fn ghost(player: &Player) -> bool {
    player.state[0] & 1 << 16 != 0
}
fn side(player: &Player) -> f32 {
    if player.facing_left { -1. } else { 1. }
}

// ---- Rainbow ----

const RAINBOW: u8 = 25;

/// The colour of a worn item with visual effect 25; other items keep `colour`. The hue is the
/// one of rainbow tiles, but its speed depends on the item: `m_effectTimeMS` / 200 times theirs.
pub fn rainbow(item: &ItemInfo, colour: u32, ms: u64) -> u32 {
    if item.visual_effect != RAINBOW || !opaque(colour) {
        return colour;
    }
    let clock = (ms % 18_000) as f32 * 0.02;
    let hue = (clock * item.audio_volume as f32 * 0.005).rem_euclid(360.);
    let [r, g, b, a] = crate::tile_visuals::rainbow_color(0, 0, Duration::from_secs_f32(hue / 20.));
    combine(u32::from_le_bytes([a, r, g, b]), colour)
}

// ---- Face items ----

/// Whether the worn face item is not drawn with the present expression.
pub fn face_hidden(player: &Player) -> bool {
    let (mood, face) = (player.pose.shown_mood(), player.pose.body_frame);
    match player.looks()[FACE] {
        // Stitchlips.
        8458 => mood == 15,
        // Ezio's Beard.
        7090 => mood != 0 || matches!(face, 4 | 8 | 12 | 15),
        // Love Lips and its other kind.
        9312 | 9314 => {
            mood != 0
                || matches!(face, 1..=5 | 8 | 11 | 12 | 15 | 26..=28)
                || player.pose.state == AnimationState::Swim
        }
        // Big Goofy Teeth.
        8040 => {
            matches!(face, 1 | 2 | 5 | 10 | 11 | 13 | 14 | 18 | 19 | 22 | 26 | 27)
                || matches!(mood, 3 | 4 | 6 | 7 | 11 | 12 | 15 | 19 | 20)
        }
        _ => false,
    }
}

// ---- Motorcycles ----

const RAPTOR_LEGS: u16 = 6294;

/// `GetMotorcycleItemTypes`, with the Riding Silkworms that 5.63 counts too.
pub fn is_motorcycle(shoes: u16) -> bool {
    matches!(shoes, 1950 | 2230 | 3650..=3666 | 4152 | 6376 | 8958 | 9426)
}
/// How far a rider's trousers are from their usual place.
pub fn trouser_offset(player: &Player) -> [f32; 2] {
    match player.looks()[SHOES] {
        1950 | 4152 | 6376 | 8958 | 9426 => [0.; 2],
        shoes if is_motorcycle(shoes) => [-side(player), 2.],
        _ => [0.; 2],
    }
}

/// What a motorcycle rider has instead of the ordinary trousers.
#[derive(Clone, Debug, PartialEq)]
pub struct RiderLegs {
    /// Drawn before the shoes, which are the vehicle.
    pub far: Sprite<'static>,
    /// Drawn after the shoes.
    pub near: Sprite<'static>,
    /// The shoes go between the two legs even if their item flag 0x2000 puts them in front.
    pub always_between: bool,
}

/// The colour of trousers that are not drawn with their own picture: the seed colour of the item,
/// or bare skin.
fn trouser_tint(player: &Player, db: &ItemDatabase, fig: Figure, other: u32, skin: u32) -> [u8; 4] {
    let pants = player.looks()[PANTS];
    let seed = db.records.get(usize::from(pants) + 1).filter(|_| pants != 0);
    let mut colour = seed.map_or(skin, |seed| combine(seed.seed_color, other));
    if let Some(item) = db.records.get(usize::from(pants)).filter(|_| !matches!(pants, 0 | RAPTOR_LEGS)) {
        colour = rainbow(item, colour, fig.ms);
    }
    if fig.shadow { [0, 0, 0, 255] } else { color(player.extra.balloon.wash(colour)) }
}
/// The trousers of somebody who rides, `down` below their place. `None` for the worn picture.
pub fn mounted_legs(
    player: &Player,
    db: &ItemDatabase,
    fig: Figure,
    [other, skin]: [u32; 2],
    picture: Trousers,
    down: f32,
) -> Option<Sprite<'static>> {
    let (sheet, cell, size, low) = match picture {
        Trousers::Worn => return None,
        Trousers::Astride(column) => (HORSE_PANTS, [column, 0], 16, 0.),
        Trousers::Seated(cell) => (SIT, cell, 32, 8.),
        Trousers::Deep(cell) => (SIT2, cell, 32, 8.),
    };
    if player.invisible || player.state[0] & 4 != 0 && player.looks()[PANTS] == 0 {
        return None;
    }
    let tint = trouser_tint(player, db, fig, other, skin);
    Some(Sprite {
        flipped: player.facing_left,
        ..sprite(sheet, cell, size, [fig.center, fig.bottom + down + low], 2, tint)
    })
}

/// `None` for everybody who does not ride a motorcycle. `other` and `skin` are the clothes' and
/// the skin colour of the figure.
pub fn rider_legs(player: &Player, db: &ItemDatabase, fig: Figure, other: u32, skin: u32) -> Option<RiderLegs> {
    let worn = player.looks();
    if !is_motorcycle(worn[SHOES]) || ghost(player) || player.invisible || player.state[0] & 4 != 0 {
        return None;
    }
    let raptor = worn[PANTS] == RAPTOR_LEGS;
    let tint = trouser_tint(player, db, fig, other, skin);
    let [dx, dy] = if raptor { [0.; 2] } else { trouser_offset(player) };
    let at = [fig.center + dx, fig.bottom + dy - 1.];
    let leg = |sheet, cell, size, down| Sprite {
        flipped: player.facing_left,
        ..sprite(sheet, cell, size, [at[0], at[1] + down], 2, tint)
    };
    Some(RiderLegs {
        far: leg(SIT, [2, 1], 32, 8.),
        near: leg(HORSE_PANTS, [1, 0], 16, 0.),
        always_between: raptor,
    })
}

// ---- Items a server flag puts on ----

const NEON_GUM: usize = 5262;
/// Bits of the second state word and the items they show: four Winterfest paper crowns, Webbed
/// Hand, Blob of Goop, Inflamed Nose and Dirt Grass Hair.
const FLAGGED: [(u32, usize); 8] =
    [(0, 5406), (1, 5408), (2, 5410), (3, 5412), (27, 8418), (28, 8420), (30, 8422), (31, 8424)];
/// The gum's colour for each of the state bits 28 to 31.
const GUM_COLOURS: [[u8; 4]; 4] = [[255, 64, 255, 255], [127, 64, 255, 255], [255, 255, 127, 255], [64, 255, 127, 255]];

/// The items the state words put on somebody, over everything they wear. `fx`, `arms` and `skin`
/// are what `clothing::hands::layers` gets. The Mad Hats and Bunny Hats are in `avatar_styles`.
pub fn flag_looks<'a>(
    player: &Player,
    db: &'a ItemDatabase,
    fig: Figure,
    fx: &Effects,
    arms: [f32; 2],
    skin: [u8; 4],
) -> Vec<Sprite<'a>> {
    let mut out = Vec::new();
    let [first, second] = player.state;
    if fig.shadow || ghost(player) || fig.tint[3] <= 0xe0 || first >> 28 == 0 && !FLAGGED.iter().any(|f| second & 1 << f.0 != 0) {
        return out;
    }
    // The last bit that is set decides.
    if let Some(bit) = (0..4).rev().find(|bit| first & 1 << (28 + bit) != 0) {
        out.extend(overlay(player, db, fig, NEON_GUM, 16., GUM_COLOURS[bit]));
    }
    for (bit, id) in FLAGGED {
        if second & 1 << bit == 0 {
            continue;
        }
        let slot = match id {
            8418 => HAND,
            8420 | 8422 => FACE,
            8424 => HAIR,
            _ => {
                out.extend(overlay(player, db, fig, id, 32., [255; 4]));
                continue;
            }
        };
        // These have a class that also draws them when they are worn.
        let mut wearer = player.clone();
        wearer.clothing = [0; 9];
        wearer.clothing[slot] = id as u16;
        out.extend(if slot == HAND {
            crate::clothing::hands::layers("RenderInFront", &wearer, fig, fx, arms, skin)
        } else {
            crate::clothing::classes::layers("RenderInFront", &wearer, fig, fx)
        });
    }
    out
}

/// `DefaultOverlayRenderObject`: the item's second sheet if it has one, and its frames.
fn overlay<'a>(
    player: &Player,
    db: &'a ItemDatabase,
    fig: Figure,
    id: usize,
    lift: f32,
    tint: [u8; 4],
) -> Vec<Sprite<'a>> {
    let Some(item) = db.records.get(id) else { return Vec::new() };
    let second = item.extension_v8.as_ref().map(|v| &v.0).filter(|name| !name.is_empty());
    let Ok(sheet) = std::str::from_utf8(second.unwrap_or(&item.texture)) else { return Vec::new() };
    if sheet.is_empty() {
        return Vec::new();
    }
    let rate = if item.audio_volume == 0 { 200 } else { u64::from(item.audio_volume) };
    let cell = match item.on_frames.len() {
        0 => [u32::from(item.texture_x), u32::from(item.texture_y)],
        count => item.on_frames[(fig.ms / rate % count as u64) as usize],
    };
    let picture = Sprite {
        flipped: player.facing_left,
        ..sprite(sheet, cell, 32, [fig.center, fig.bottom - lift], 1, tint)
    };
    let mut out = Vec::new();
    // Render flag 0x1000, the gold crown.
    if clothing::effects::render_flags(item) & 0x1000 != 0 {
        out = clothing::effects::glow(picture, fig.ms);
    }
    out.push(picture);
    out
}

// ---- Colour flashes ----

const LIGHTNING_WINGS: u16 = 12638;
const BLOODMOON_WINGS: [u16; 2] = [14004, 14006];
/// Seconds each step of a flash lasts at least.
const FLASH_STEP: f32 = 0.1;

/// The flash of Lightning Wings and the two Bloodmoon Wings: step 1 while the second jump lasts,
/// then 2 and 3.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct State {
    step: u8,
    since: f32,
}
impl State {
    /// `second_jump` is movement flag 0x4000000 of the player.
    pub fn update(&mut self, player: &Player, second_jump: bool, dt: f32) {
        let back = player.looks()[BACK];
        if back != LIGHTNING_WINGS && !BLOODMOON_WINGS.contains(&back) {
            *self = Self::default();
            return;
        }
        self.since += dt;
        // Bloodmoon Wings stop their clock together with their particles.
        if back != LIGHTNING_WINGS && particles_hidden(player, false) {
            return;
        }
        let jumping = second_jump && player.pose.state == AnimationState::Air;
        let next = match self.step {
            0 if jumping => 1,
            1 if !jumping => 2,
            2 => 3,
            3 => 0,
            _ => return,
        };
        if self.step == 0 || self.since >= FLASH_STEP {
            *self = Self { step: next, since: 0. };
        }
    }
}

/// The flat colour the whole figure has now. A Pure Being (`avatar_styles::pure_being`) and Galaxy
/// Skin come first.
pub fn flash(player: &Player, state: &State) -> Option<Pure> {
    let back = player.looks()[BACK];
    if state.step == 0 || galaxy_skin(player) {
        None
    } else if back == LIGHTNING_WINGS {
        Some(if state.step == 2 { Pure::Shadow } else { Pure::Light })
    } else {
        BLOODMOON_WINGS.contains(&back).then_some(Pure::Shadow)
    }
}

/// The shock over the black step of Lightning Wings. It keeps its own colours, so it has to be
/// added after the figure was made black.
pub fn shock(player: &Player, state: &State, fig: Figure) -> Option<Sprite<'static>> {
    let on = player.looks()[BACK] == LIGHTNING_WINGS && state.step == 2 && !player.grounded && !fig.shadow;
    on.then(|| Sprite {
        flipped: player.facing_left,
        ..sprite(SPARKS, [9, 3], 32, [fig.center, fig.bottom], 2, [255; 4])
    })
}

/// Galaxy Skin makes the body black; `galaxy_blackens` has the clothes that turn black with it.
pub fn galaxy_skin(player: &Player) -> bool {
    player.looks()[SHIRT] == 14414
}
/// Shirt, trousers, shoes, back and chest items. The face, face item, hair, hat and held item
/// keep their colours; that the face does is from 5.43.
pub fn galaxy_blackens(player: &Player, slot: usize) -> bool {
    galaxy_skin(player) && matches!(slot, 1 | 2 | 3 | 6 | 8)
}

// ---- Mage's Orb ----

const MAGES_ORB: u16 = 7392;

/// The orb that floats around the hand instead of being held. `root` is where held items are
/// fastened, `angle` the front arm's, and `tint` the clothes' colour. That the hand is 2 px below
/// `root` is from 5.43.
pub fn mages_orb(
    player: &Player,
    item: &ItemInfo,
    root: [f32; 2],
    angle: f32,
    tint: [u8; 4],
    ms: u64,
) -> Option<Sprite<'static>> {
    if player.looks()[HAND] != MAGES_ORB {
        return None;
    }
    let (sin, cos) = (side(player) * angle + 90.).to_radians().sin_cos();
    let (across, down) = (wave(ms, 3000), wave(ms, 2753));
    let rate = if item.audio_volume == 0 { 200 } else { u64::from(item.audio_volume) };
    let frame = (ms / rate & 3) as u32 + if across > 0. { 4 } else { 0 };
    let at = [root[0] + across * 15. + cos * 8., root[1] + 2. + down * 15. + sin * 8. - 8.];
    let cell = [u32::from(item.texture_x) + frame, u32::from(item.texture_y)];
    Some(sprite(ORB, cell, 32, at, 1, tint))
}

// ---- Pulses ----

/// A second picture over a worn item, at the same place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pulse {
    /// Columns to the right of the item's present picture.
    pub step: u32,
    pub tint: [u8; 4],
}

/// The pulse of visual effects 19 and 45, which only shirts, face, hand and chest items have.
/// `tint` is what the item was drawn with. Not for the shadow, nor for items a class draws.
pub fn pulse(item: &ItemInfo, slot: usize, tint: [u8; 4], ms: u64) -> Option<Pulse> {
    const SCEPTER: u32 = 6756;
    const CROSSBOW: u32 = 10052;
    // Magic Stones pulse at a place of their own, which was not recovered.
    const MAGIC_STONES: u32 = 9356;
    // Its class draws the charm without one.
    const DRAGON_CHARM: u32 = 10246;
    let pulses = matches!(item.visual_effect, 19 | 45) || item.id == SCEPTER;
    if !pulses
        || !matches!(slot, 1 | 4 | 5 | 8)
        || matches!(item.id, MAGIC_STONES | DRAGON_CHARM)
        || clothing::effects::look(item, ms, false).is_some()
    {
        return None;
    }
    let period = match item.audio_volume {
        0 => 2500,
        time => u64::from(time),
    };
    let time = ms + period / 10 + period / 13 * 10;
    let alpha = ((wave(time, period) + 1.) * 0.5 * 255.) as u8;
    let [r, g, b, _] = tint;
    Some(if item.id == CROSSBOW {
        Pulse { step: 0, tint: [r, g, b, alpha.min(127)] }
    } else {
        Pulse { step: 1, tint: [r, g, b, alpha] }
    })
}

// ---- Particles ----

/// `ShouldHideClothingParticles`. Only the items with a class of their own ask this; the ordinary
/// ones only look at `invisible` and disguises. `in_box` lets the Stealth Device's box have them.
pub fn particles_hidden(player: &Player, in_box: bool) -> bool {
    player.extra.disguise != 0
        || player.pose.state == AnimationState::Dead
        || furniture::sleeping_on_bed(player)
        || crate::body_effects::fighter(player)
        || ghost(player)
        || crate::clothing::transformations::form(player).is_some()
        || !in_box && player.looks()[SHIRT] == 10048
}

/// `SetBaseParticleOffset`: Legendbot-009's back, or the robot of the Growformer.
fn base_offset(player: &Player) -> [f32; 2] {
    let worn = player.looks();
    if worn[SHIRT] == 1780 && !ghost(player) {
        [11. * side(player), -26.]
    } else if worn[SHOES] == 7384 && player.state[1] & 1 << 19 != 0 && !ghost(player) {
        [0., -15.]
    } else if crate::body_effects::fighter(player) {
        [0., -3.]
    } else {
        [0.; 2]
    }
}

/// `AdjustParticleOffset`: how far particles of clothes are from their usual place. `lifted` is
/// how far the figure itself is moved, which a seat replaces.
pub fn particle_offset(player: &Player, lifted: [f32; 2]) -> [f32; 2] {
    let base = base_offset(player);
    let seat = &player.extra.seat;
    if !seat.sitting || seat.item == 0 || player.clothing[SHIRT] == 1780 {
        return [lifted[0] + base[0], lifted[1] + base[1]];
    }
    let from: [f32; 2] =
        std::array::from_fn(|i| seat.tile[i] as f32 * 32. + 16. - player.position[i] - player.size[i] * 0.5);
    let mirror = if seat.flipped { -1. } else { 1. };
    [(from[0] + base[0]) * mirror, from[1] - chair_height(seat) * 2.5 + base[1]]
}

/// The height `GetChairOffset` gives a seat (the numbers are from 5.43).
fn chair_height(seat: &furniture::Seat) -> f32 {
    match seat.item {
        0xda | 0x814 | 0x1160 | 0x1e3a | 0x2306 | 0x23a8 | 0x24d8 | 0x2a18 => 1.,
        0x2b30 => -7.,
        0x2a90 | 0x2d08 => 8.,
        0x2fa6 | 0x18b4 => 6.,
        0x23ec => 5.,
        0x640 | 0x1142 | 0x1812 | 0x1814 | 0x183e | 0x1ed0 | 0x1f32 | 0x2032 | 0x203a | 0x2c92 | 0x2cb6 | 0x2cfc
        | 0x2d34 | 0x2f1c => 2.,
        _ => seat.chair.as_ref().map_or(0., |chair| chair.player[1] as f32),
    }
}

#[cfg(test)]
#[path = "look_changes_tests.rs"]
mod tests;
