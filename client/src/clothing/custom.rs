//! Worn items whose look the server sets with a message of their own: Rift Cape and Wings,
//! Infinity Crown, Aura and Fist, Equinox Scarf, EQ Aura, Minokawa Wings, Crown of Seasons,
//! Celestial Dragon Charm and Banner Bandolier.
//!
//! 5.63 `...RenderObjectVars::Set`: RiftCape 14048a310, RiftWings 14048a700, InfinityCrown
//! 140489750, InfinityAura 1404892b0, InfinityWeapon 140489cf0, ScarfOfSeasons 14048a990, EqAura
//! 140489200, MinokawaWings 14048a1a0, CernuousMask 140489150, BannerBandolier 1404890c0,
//! MusicalMaestro 14048a200, and SetDaylightDragon 1403dee60. They copy a value's 32 bits
//! without looking at its type; a missing value is 0.
//!
//! The bits, cells, places and colours were measured by running the 5.63 render objects.
//! Statements marked "5.43" were only read in that version. Not drawn: everything these items do
//! with the second particle system (muzzles, lasers, light rays), except the emitters of the Rift
//! Cape, the Rift Wings and the Minokawa Wings that `clothing::emitters` runs; the scarf's marks on
//! punched tiles, and the Minokawa pet.
use crate::{
    avatar::Player,
    avatar_render::color,
    clothing::effects::{Effects, Figure, Motion, Sprite},
    emotes::Emote,
    items::ItemDatabase,
    network::wire::Variant,
};
use std::f32::consts::TAU;

pub const RIFT_CAPE: u16 = 10424;
pub const RIFT_WINGS: u16 = 11478;
pub const INFINITY_CROWN: u16 = 12958;
pub const INFINITY_AURA: u16 = 14086;
pub const INFINITY_FIST: u16 = 15022;
pub const EQUINOX_SCARF: u16 = 11818;
pub const EQ_AURA: u16 = 12634;
pub const MINOKAWA: u16 = 12640;
pub const SEASONS_CROWN: u16 = 10674;
pub const DRAGON_CHARM: u16 = 10246;
pub const BANDOLIER: u16 = 11748;

const RIFT: &str = "game/io_rif.rttex";
const LARGE1: &str = "game/particles_large1.rttex";
const LARGE4: &str = "game/particles_large4.rttex";
const LARGE5: &str = "game/particles_large5.rttex";
const LARGE7: &str = "game/particles_large7.rttex";
const PARTICLES3: &str = "game/particles3.rttex";
const PARTICLES6: &str = "game/particles6.rttex";
const PARTICLES9: &str = "game/particles9.rttex";
const PARTICLES10: &str = "game/particles10.rttex";
const COSMETICS2: &str = "game/player_cosmetics2.rttex";
const HAIR5: &str = "game/player_hair5.rttex";
const PHARI: &str = "game/io_phari.rttex";
const BANNERS: &str = "game/gd_page1.rttex";

const WHITE: u32 = 0xffffffff;
const SHIRT: usize = 1;
const PANTS: usize = 2;
const SHOES: usize = 3;
const HAND: usize = 5;
/// This shirt and state bit 16 change the whole figure, and nothing here is drawn around it.
const COVERING_SHIRT: u16 = 10048;
/// A seat that hides the wearer's back.
const DEEP_SEAT: u16 = 1604;

fn sprite(asset: &str, px: u32, cell: [u32; 2], anchor: [f32; 2], alignment: u8, tint: [u8; 4]) -> Sprite<'_> {
    Sprite {
        asset,
        cell,
        size: [px; 2],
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
/// A colour of a message on top of the figure's own tint.
fn dyed(fig: Figure, value: u32) -> [u8; 4] {
    let own = color(value);
    std::array::from_fn(|i| (u16::from(fig.tint[i]) * u16::from(own[i]) / 255) as u8)
}
fn faded(mut tint: [u8; 4], share: f32) -> [u8; 4] {
    tint[3] = (share.clamp(0., 1.) * 255.) as u8;
    tint
}
fn wave(ms: u64, period: u64) -> f32 {
    ((ms % period) as f32 / period as f32 * TAU).sin()
}
fn step(ms: u64, each: u64, count: u64) -> u32 {
    (ms / each % count) as u32
}
/// A line through corners of time and value.
fn along(corners: &[[f32; 2]], t: f32) -> f32 {
    for pair in corners.windows(2) {
        let ([t0, a], [t1, b]) = (pair[0], pair[1]);
        if t < t1 {
            return a + (b - a) * ((t - t0) / (t1 - t0)).max(0.);
        }
    }
    corners.last().map_or(0., |c| c[1])
}

// ---------------------------------------------------------------- the messages

fn raw(args: &[Option<Variant>], slot: usize) -> u32 {
    match args.get(slot) {
        Some(Some(Variant::UInt(v))) => *v,
        Some(Some(Variant::Int(v))) => *v as u32,
        Some(Some(Variant::Float(v))) => v.to_bits(),
        _ => 0,
    }
}
fn text(args: &[Option<Variant>], slot: usize) -> &[u8] {
    match args.get(slot) {
        Some(Some(Variant::String(text))) => text,
        _ => b"",
    }
}
/// `strtoul` with base 0: 0x for hexadecimal, a leading 0 for octal; 0 when there is no number.
fn unsigned(text: &str) -> u32 {
    let text = text.trim_start();
    let (minus, text) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    let (base, digits) = if let Some(hex) = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        (16, hex)
    } else if text.starts_with('0') {
        (8, text)
    } else {
        (10, text)
    };
    let mut value = 0u32;
    for digit in digits.chars().map_while(|c| c.to_digit(base)) {
        match value.checked_mul(base).and_then(|v| v.checked_add(digit)) {
            Some(next) => value = next,
            None => return u32::MAX,
        }
    }
    if minus { value.wrapping_neg() } else { value }
}
/// The comma separated numbers of a text. The original reads past the end of a list that is too
/// short; here such a list changes nothing.
fn list<const N: usize>(args: &[Option<Variant>], slot: usize) -> Option<[u32; N]> {
    let text = String::from_utf8_lossy(text(args, slot));
    let values: Vec<_> = text.split(',').map(unsigned).collect();
    values.get(..N)?.try_into().ok()
}
/// Two bits, one for each preset.
fn both(bits: u32, first: u32) -> [bool; 2] {
    [bits >> first & 1 != 0, bits >> (first + 1) & 1 != 0]
}
/// A choice of three in two bits: neither is none, both is the third.
fn choice(bits: u32, first: u32) -> Option<u8> {
    match bits >> first & 3 {
        0 => None,
        n => Some(n as u8 - 1),
    }
}

/// Which of an item's two presets shows, and the effect that hides the change.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn {
    preset: usize,
    since: u64,
    started: Option<u64>,
    turned: bool,
    /// New, or a message came: start over at the next update.
    fresh: bool,
}
impl Default for Turn {
    fn default() -> Self {
        Self { preset: 0, since: 0, started: None, turned: false, fresh: true }
    }
}
impl Turn {
    /// `flip` milliseconds into an effect of `end` the other preset shows.
    fn update(&mut self, now: u64, on: bool, seconds: u32, flip: u64, end: u64) {
        if !on {
            self.preset = 0;
        }
        if std::mem::take(&mut self.fresh) {
            (self.since, self.started) = (now, None);
        }
        let due = now.saturating_sub(self.since) > u64::from(seconds) * 1000;
        if on && self.started.is_none() && due {
            self.begin(now);
        }
        self.advance(now, flip, end);
    }
    fn begin(&mut self, now: u64) {
        (self.started, self.turned) = (Some(now), false);
    }
    fn advance(&mut self, now: u64, flip: u64, end: u64) {
        let Some(started) = self.started else { return };
        let t = now.saturating_sub(started);
        if !self.turned && (t > flip || flip == 0) {
            self.turned = true;
            self.preset ^= 1;
            self.since = now;
        }
        if t > end {
            self.started = None;
        }
    }
    fn elapsed(&self, now: u64) -> Option<u64> {
        self.started.map(|started| now.saturating_sub(started))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cape {
    collar: [bool; 2],
    closed: [bool; 2],
    /// A closed cape opens while its wearer moves.
    opens: [bool; 2],
    aura_on: [bool; 2],
    aura: [Option<u8>; 2],
    change: bool,
    tint: [u32; 2],
    collar_tint: [u32; 2],
    seconds: u32,
    /// Seconds towards the next change. With hand item 2278 they pass half as fast.
    timer: f32,
    turn: Turn,
    /// When the wearer last moved.
    moved: u64,
}
impl Default for Cape {
    fn default() -> Self {
        Self {
            collar: [false; 2],
            closed: [false; 2],
            opens: [false; 2],
            aura_on: [false; 2],
            aura: [None; 2],
            change: false,
            tint: [WHITE; 2],
            collar_tint: [WHITE; 2],
            seconds: 10,
            timer: 0.,
            turn: Turn::default(),
            moved: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Wings {
    open: [bool; 2],
    closed: [bool; 2],
    kind: [Option<u8>; 2],
    /// What an air jump leaves behind, and what a moving wearer trails.
    stamp: [bool; 2],
    trail_on: [bool; 2],
    trail: [Option<u8>; 2],
    change: bool,
    tint: [u32; 2],
    metal: [u32; 2],
    seconds: u32,
    turn: Turn,
}
impl Default for Wings {
    fn default() -> Self {
        Self {
            open: [false; 2],
            closed: [false; 2],
            kind: [Some(0), Some(1)],
            stamp: [true, false],
            trail_on: [true; 2],
            trail: [Some(0), Some(1)],
            change: true,
            tint: [0xc8165dff, 0x2b1e89ff],
            metal: [0xff48dcff, 0x3f2322ff],
            seconds: 15,
            turn: Turn::default(),
        }
    }
}

impl Cape {
    /// The aura around the wearer, when it is on.
    pub fn aura(&self) -> Option<u8> {
        self.aura[self.turn.preset].filter(|_| self.aura_on[self.turn.preset])
    }
}
impl Wings {
    /// Portal, stars or lightning behind a moving wearer; none while the presets change.
    pub fn trail(&self) -> Option<u8> {
        let preset = self.turn.preset;
        self.trail[preset].filter(|_| self.trail_on[preset] && self.turn.started.is_none())
    }
    pub fn stamp(&self) -> bool {
        self.stamp[self.turn.preset]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Crown {
    crystal: [bool; 2],
    floating: [bool; 2],
    change: bool,
    seconds: u32,
    /// Circlet, gem and crystal of each preset.
    tints: [[u32; 3]; 2],
    turn: Turn,
}
impl Default for Crown {
    fn default() -> Self {
        Self {
            crystal: [true; 2],
            floating: [false, true],
            change: true,
            seconds: 15,
            tints: [[WHITE, 0xff00ffff, 0xf9cd00ff], [0x25c8ffff, 0x4000ffff, 0x8c2d1aff]],
            turn: Turn::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Aura {
    fire: [bool; 2],
    wind: [bool; 2],
    lightning: [bool; 2],
    rocks: [bool; 2],
    speedlines: [bool; 2],
    spikes: [bool; 2],
    floating: [bool; 2],
    change: bool,
    seconds: u32,
    /// Fire, wind and spikes of each preset.
    tints: [[u32; 3]; 2],
    turn: Turn,
}
impl Default for Aura {
    fn default() -> Self {
        Self {
            fire: [true; 2],
            wind: [true; 2],
            lightning: [true; 2],
            rocks: [true; 2],
            speedlines: [true; 2],
            spikes: [true, false],
            floating: [false, true],
            change: true,
            seconds: 15,
            tints: [[0xfffb3fff, WHITE, WHITE], [0x963296ff, 0x3232ffff, 0x181859ff]],
            turn: Turn::default(),
        }
    }
}

/// `InfinityWeapon::ProjectileTypes`.
const FIRE: u32 = 0;
const LASER: u32 = 1;
const SLASH: u32 = 2;

#[derive(Clone, Debug, PartialEq)]
pub struct Fist {
    change: bool,
    seconds: u32,
    dilation: u32,
    /// Base, accent and power source of each preset.
    tints: [[u32; 3]; 2],
    projectile: [u32; 2],
    turn: Turn,
}
impl Default for Fist {
    fn default() -> Self {
        Self {
            change: true,
            seconds: 15,
            dilation: WHITE,
            tints: [[0xfa0a7aff, 0x414141ff, 0x00ff4eff], [0x2b1e89ff, 0x4e2f2aff, 0xfff00cff]],
            projectile: [SLASH, LASER],
            turn: Turn::default(),
        }
    }
}

/// The dragon beside the wearer: 0 sunny, 1 sunset, 2 night.
#[derive(Clone, Debug, PartialEq)]
pub struct Dragon {
    pub current: i32,
    /// The dragon that is fading in, or -1.
    next: i32,
    total: f32,
    timer: f32,
}
impl Default for Dragon {
    fn default() -> Self {
        Self { current: -1, next: -1, total: 0., timer: 0. }
    }
}

/// The settings of a player's items. Kept whether or not the items are worn.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    /// The tenth clothing slot, which holds auras: the first number of OnSetClothing's value 5.
    pub other: u16,
    pub cape: Cape,
    pub wings: Wings,
    pub crown: Crown,
    pub aura: Aura,
    pub fist: Fist,
    /// Colour, and what a punch throws.
    pub scarf: [u32; 2],
    /// 0 wings, 1 a pet, 2 both.
    pub minokawa: i32,
    /// Aura and particle: 0 none, 1 spring, 2 summer, 3 autumn, 4 winter.
    pub seasons: Seasons,
    /// The item whose music the EQ Aura plays.
    pub eq_item: i32,
    /// The block whose music the Royal Musical Maestro plays.
    pub maestro: i32,
    /// The item on the banner and the pattern behind it.
    pub banner: [i32; 2],
    pub dragon: Dragon,
    now: u64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seasons {
    pub(crate) aura: u32,
    pub(crate) particle: u32,
    /// Seconds of punching, up to 2.
    ticker: f32,
}
impl Default for Seasons {
    fn default() -> Self {
        Self { aura: 2, particle: 2, ticker: 0. }
    }
}

impl State {
    /// Items besides the nine worn ones whose pictures are needed.
    pub fn shown_items(&self) -> [u16; 2] {
        [self.other, u16::try_from(self.banner[0]).unwrap_or(0)]
    }
    /// Takes one of the messages; `args[0]` is its name, as in the session's callback slots.
    /// Returns whether it was one of them.
    pub fn receive(&mut self, name: &[u8], args: &[Option<Variant>]) -> bool {
        let raw = |slot| raw(args, slot);
        let bits = raw(1);
        match name {
            b"OnRiftCape" => {
                self.cape = Cape {
                    collar: both(bits, 0),
                    closed: both(bits, 2),
                    opens: both(bits, 4),
                    aura_on: both(bits, 6),
                    aura: [choice(bits, 8), choice(bits, 10)],
                    change: bits >> 12 & 1 != 0,
                    tint: [raw(2), raw(3)],
                    collar_tint: [raw(4), raw(5)],
                    seconds: raw(6),
                    timer: 0.,
                    turn: Turn { preset: self.cape.turn.preset, ..Turn::default() },
                    moved: self.cape.moved,
                }
            }
            b"OnRiftWings" => {
                self.wings = Wings {
                    open: both(bits, 0),
                    closed: both(bits, 2),
                    kind: [choice(bits, 12), choice(bits, 14)],
                    stamp: both(bits, 4),
                    trail_on: both(bits, 6),
                    trail: [choice(bits, 8), choice(bits, 10)],
                    change: bits >> 16 & 1 != 0,
                    tint: [raw(2), raw(3)],
                    metal: [raw(4), raw(5)],
                    seconds: raw(6),
                    turn: Turn { preset: self.wings.turn.preset, ..Turn::default() },
                }
            }
            b"OnInfinityCrown" => {
                // Bits 0, 1 and 4, 5 are the punch and the light rays.
                let crown = &mut self.crown;
                crown.crystal = both(bits, 2);
                crown.floating = both(bits, 6);
                crown.change = bits >> 8 & 1 != 0;
                crown.seconds = raw(2);
                for (i, tints) in crown.tints.iter_mut().enumerate() {
                    *tints = list(args, 3 + i).unwrap_or(*tints);
                }
                crown.turn.fresh = true;
            }
            b"OnInfinityAura" => {
                let aura = &mut self.aura;
                let parts = [
                    &mut aura.fire,
                    &mut aura.wind,
                    &mut aura.lightning,
                    &mut aura.rocks,
                    &mut aura.speedlines,
                    &mut aura.spikes,
                    &mut aura.floating,
                ];
                for (i, part) in parts.into_iter().enumerate() {
                    *part = both(bits, i as u32 * 2);
                }
                aura.change = bits >> 14 & 1 != 0;
                aura.seconds = raw(2).max(1);
                for (i, tints) in aura.tints.iter_mut().enumerate() {
                    *tints = list(args, 3 + i).unwrap_or(*tints);
                }
                aura.turn.fresh = true;
            }
            b"OnInfinityWeapon" => {
                let fist = &mut self.fist;
                fist.change = bits != 0;
                if let Some([seconds, tint]) = list(args, 2) {
                    (fist.seconds, fist.dilation) = (seconds.max(1), tint);
                }
                for (i, tints) in fist.tints.iter_mut().enumerate() {
                    *tints = list(args, 3 + i).unwrap_or(*tints);
                }
                fist.projectile = list(args, 5).unwrap_or(fist.projectile);
                fist.turn.fresh = true;
            }
            b"OnScarfOfSeasons" => self.scarf = [raw(1), raw(2)],
            b"OnEqAura" => self.eq_item = raw(1) as i32,
            b"OnMinokawaWings" => self.minokawa = raw(1) as i32,
            b"OnCernuousMask" => {
                let (aura, particle) = (raw(1), raw(2));
                self.seasons.aura = if aura > 4 || particle > 4 { 2 } else { aura };
                self.seasons.particle = particle;
            }
            b"OnBannerBandolier" => self.banner = [raw(1) as i32, raw(2) as i32],
            b"OnDaylightDragon" => {
                let dragon = &mut self.dragon;
                let index = raw(1) as i32;
                if index != dragon.current && raw(3) == 1 {
                    (dragon.total, dragon.timer) = (raw(4) as f32, raw(5) as f32);
                    if dragon.current == -1 {
                        dragon.current = raw(6) as i32;
                    }
                    dragon.next = index;
                } else if index != dragon.current && (raw(2) == 1 || dragon.current == -1) {
                    *dragon = Dragon { current: index, ..Dragon::default() };
                }
            }
            // Only sound: which item's music plays, and the notes of the piano wings.
            _ => return false,
        }
        true
    }
}

// ---------------------------------------------------------------- the figure

fn wears(player: &Player, id: u16) -> bool {
    player.custom.other == id || player.looks().contains(&id)
}
/// The figure is one that has room for effects around it.
fn plain(player: &Player) -> bool {
    player.state[0] & 1 << 16 == 0 && player.looks()[SHIRT] != COVERING_SHIRT
}
fn sits_deep(player: &Player) -> bool {
    player.extra.seat.sitting && player.extra.seat.item == DEEP_SEAT
}
fn stands(m: &Motion) -> bool {
    m.on_ground && m.velocity[0] == 0.
}
fn dancing(player: &Player) -> bool {
    matches!(player.pose.emote(), Some(Emote::Dance | Emote::Floss | Emote::March | Emote::Dance3))
}

/// Moves timers on. Call once a frame for every player, after its movement; `now_ms` is the clock
/// the figure is drawn with.
pub fn update(player: &mut Player, now_ms: u64, dt: f32) {
    let dt = if dt.is_finite() { dt.max(0.) } else { 0. };
    let looks = player.looks();
    let motion = Motion::of(player);
    let around = plain(player);
    let cape_shows = around && !sits_deep(player);
    let worn = |id| looks.contains(&id);
    let state = &mut player.custom;
    state.now = now_ms;

    let cape = &mut state.cape;
    let preset = cape.turn.preset;
    if motion.velocity != [0.; 2] && cape.closed[preset] && cape.opens[preset] {
        cape.moved = now_ms;
    }
    if worn(RIFT_CAPE) && cape_shows && cape.change {
        if cape.timer < cape.seconds as f32 {
            cape.timer += if looks[HAND] == 2278 { dt * 0.5 } else { dt };
        } else {
            cape.timer = 0.;
            cape.turn.begin(now_ms);
        }
        cape.turn.advance(now_ms, 500, 1000);
    }
    if worn(RIFT_WINGS) && around {
        state.wings.turn.update(now_ms, state.wings.change, state.wings.seconds, 500, 1000);
    }
    if worn(INFINITY_CROWN) && around {
        state.crown.turn.update(now_ms, state.crown.change, state.crown.seconds, 750, 1500);
    }
    state.aura.turn.update(now_ms, state.aura.change, state.aura.seconds, 0, 350);
    state.fist.turn.update(now_ms, state.fist.change, state.fist.seconds, 0, 350);

    let ticker = &mut state.seasons.ticker;
    *ticker = (*ticker + if motion.punching { dt } else { -dt }).clamp(0., 2.);

    let dragon = &mut state.dragon;
    if worn(DRAGON_CHARM) && dragon.next >= 0 {
        // 5.43 DaylightDragonRenderObject::Update 14097d8d0 and RenderBehind 140961a70.
        dragon.timer += dt;
        if dragon.timer > dragon.total {
            dragon.current = std::mem::replace(&mut dragon.next, -1);
        }
    }
}

/// What the items draw during `list`, one of the original's `Render...` steps, back to front.
pub fn layers<'a>(list: &str, player: &Player, db: &'a ItemDatabase, fig: Figure, fx: &Effects) -> Vec<Sprite<'a>> {
    let mut out = Vec::new();
    if player.invisible {
        return out;
    }
    let looks = player.looks();
    let motion = Motion::of(player);
    let state = &player.custom;
    for id in looks.into_iter().chain([state.other]) {
        match (id, list) {
            (RIFT_CAPE, _) => cape(list, player, &motion, fig, &mut out),
            (RIFT_WINGS, _) => wings(list, player, &motion, fig, fx, &mut out),
            (INFINITY_CROWN, _) => crown(list, player, &motion, fig, &mut out),
            (SEASONS_CROWN, _) => seasons(list, player, &motion, fig, &mut out),
            (MINOKAWA, "RenderBackpack") if matches!(state.minokawa, 0 | 2) => {
                let column = if motion.on_ground { 6 + step(fig.ms, 200, 6) } else { 15 - fx.wing_frame().min(3) };
                pair(LARGE7, [column, 4], fig, 6., fig.tint, &mut out);
            }
            (EQUINOX_SCARF, "RenderChestBackItem" | "RenderChestItem") => scarf(state.scarf[0], &motion, fig, &mut out),
            (EQ_AURA, "RenderBehind" | "RenderInFront") => eq_aura(list, player, &motion, fig, &mut out),
            (DRAGON_CHARM, "RenderBehind") => dragons(player, &motion, fig, &mut out),
            (BANDOLIER, "RenderChestBackItem") => banner(player, db, fig, &mut out),
            _ => {}
        }
    }
    out
}

/// Two 64 px wings, the right one mirrored. They do not turn with the wearer.
fn pair(asset: &'static str, cell: [u32; 2], fig: Figure, y: f32, tint: [u8; 4], out: &mut Vec<Sprite<'_>>) {
    let left = sprite(asset, 64, cell, [fig.center - 32., fig.bottom + y], 2, tint);
    out.extend([left, Sprite { anchor: [fig.center + 32., left.anchor[1]], flipped: true, ..left }]);
}

/// The shut cape hangs in front of the body and its front arm.
fn cape_shut(player: &Player, m: &Motion, ms: u64) -> bool {
    let cape = &player.custom.cape;
    let preset = cape.turn.preset;
    cape.closed[preset] && (!cape.opens[preset] || stands(m) && ms.saturating_sub(cape.moved) >= 400)
}
/// 5.63 RiftCapeRenderObject, vectors set by 140114ca0.
fn cape(list: &str, player: &Player, m: &Motion, fig: Figure, out: &mut Vec<Sprite<'_>>) {
    if !plain(player) || sits_deep(player) {
        return;
    }
    let cape = &player.custom.cape;
    let preset = cape.turn.preset;
    let (closed, opens) = (cape.closed[preset], cape.opens[preset]);
    let at = |up: f32| [fig.center, fig.bottom - up];
    let part = |cell, tint| Sprite { flipped: m.left, ..sprite(RIFT, 64, cell, at(32.), 1, tint) };
    let aura = cape.aura[preset].filter(|_| cape.aura_on[preset] && !fig.shadow);
    match list {
        "RenderBackpack" => {
            let tint = dyed(fig, cape.tint[preset]);
            let cells = if !m.on_ground {
                vec![if m.velocity[1] <= 0. { [2, 2] } else { [3 + step(fig.ms, 200, 2), 2] }]
            } else if closed && !opens {
                if stands(m) { vec![[5, 0]] } else { Vec::new() }
            } else if closed && stands(m) {
                match fig.ms.saturating_sub(cape.moved) / 200 {
                    0 => vec![[0, 0]],
                    1 => vec![[4, 0], [5, 2]],
                    _ => vec![[5, 0]],
                }
            } else {
                vec![[step(fig.ms, 200, 4), 1]]
            };
            out.extend(cells.into_iter().map(|cell| part(cell, tint)));
        }
        "RenderFrontpack" => {
            if cape_shut(player, m, fig.ms) {
                out.push(part([5, 0], dyed(fig, cape.tint[preset])));
            }
            if cape.collar[preset] {
                out.push(part([4, 1], dyed(fig, cape.collar_tint[preset])));
            }
        }
        "RenderBehind" => {
            let Some(aura) = aura else { return };
            // 5.43: seated, the aura is around the seat.
            let middle = crate::furniture::chair_position(player).unwrap_or(at(0.));
            let n = step(fig.ms, 100, 8);
            let (cell, up) = match aura {
                0 => ([n, 3], 16.),
                1 => ([2 + step(fig.ms, 100, 6), 2], 16.),
                _ => ([[7, 0], [4, 7], [5, 7], [6, 7], [7, 7]][step(fig.ms, 100, 5) as usize], 32.),
            };
            let anchor = [middle[0], middle[1] - up];
            out.push(Sprite { flipped: m.left, ..sprite(LARGE1, 64, cell, anchor, 1, fig.tint) });
        }
        "RenderInFront" if !fig.shadow => {
            if aura == Some(2) {
                let cell = [8 + step(fig.ms, 100, 5), 7];
                out.push(Sprite { flipped: m.left, ..sprite(PARTICLES6, 32, cell, at(16.), 1, fig.tint) });
            }
            if let Some(t) = cape.turn.elapsed(player.custom.now) {
                // Only the first cell was seen in 5.63, the others are from 5.43.
                let n = (t / 100).min(9) as u32;
                let cell = if n < 8 { [n, 1] } else { [n - 8, 2] };
                out.push(sprite(LARGE1, 64, cell, at(28.), 1, fig.tint));
            }
        }
        _ => {}
    }
}

/// 5.63 RiftWingsRenderObject::UpdateState 14013f700. The wing goes below its metal.
fn wings(list: &str, player: &Player, m: &Motion, fig: Figure, fx: &Effects, out: &mut Vec<Sprite<'_>>) {
    // Cells of the wings at rest, 200 ms each.
    const REST: [&[[u32; 2]]; 3] = [
        &[[4, 9], [10, 12], [11, 12], [12, 12], [11, 12], [10, 12]],
        &[
            [8, 9],
            [8, 9],
            [8, 9],
            [8, 9],
            [8, 9],
            [7, 12],
            [8, 12],
            [9, 12],
            [9, 12],
            [9, 12],
            [9, 12],
            [9, 12],
            [8, 12],
            [7, 12],
        ],
        &[
            [12, 9],
            [12, 9],
            [12, 9],
            [12, 9],
            [12, 9],
            [12, 11],
            [13, 11],
            [14, 11],
            [14, 11],
            [14, 11],
            [14, 11],
            [14, 11],
            [13, 11],
            [12, 11],
        ],
    ];
    let wings = &player.custom.wings;
    let preset = wings.turn.preset;
    let turning = wings.turn.elapsed(player.custom.now).filter(|_| plain(player));
    match list {
        "RenderBackpack" if !turning.is_some_and(|t| (150..=750).contains(&t)) => {
            let open = wings.open[preset];
            let frame = if open {
                0
            } else if !m.on_ground && !wings.closed[preset] {
                fx.wing_frame().min(3)
            } else {
                3
            };
            // The original divides by zero without a wing type; here only the metal is left.
            if let Some(kind) = wings.kind[preset].map(usize::from) {
                let cell = if !open && m.velocity == [0.; 2] {
                    REST[kind][step(fig.ms, 200, REST[kind].len() as u64) as usize]
                } else {
                    [kind as u32 * 4 + 7 - frame, 9]
                };
                pair(LARGE4, cell, fig, 16., dyed(fig, wings.tint[preset]), out);
            }
            pair(LARGE4, [frame, 9], fig, 16., dyed(fig, wings.metal[preset]), out);
        }
        "RenderInFront" if !fig.shadow => {
            if let Some(t) = turning {
                let cell = [(t / 100).min(9) as u32, 10];
                let anchor = [fig.center, fig.bottom - 28.];
                out.push(Sprite { scale: [1.3; 2], ..sprite(LARGE4, 64, cell, anchor, 1, fig.tint) });
            }
        }
        _ => {}
    }
}

/// 5.63 InfinityCrownRenderObject: RenderInFront 140222480, UpdateState 14023e0d0.
fn crown(list: &str, player: &Player, m: &Motion, fig: Figure, out: &mut Vec<Sprite<'_>>) {
    let crown = &player.custom.crown;
    let preset = crown.turn.preset;
    match list {
        "RenderHat" => {
            let float = if crown.floating[preset] { wave(fig.ms, 1000) * 2. - 4. } else { 0. };
            let head = player.pose.head;
            let anchor = [fig.center + head[0] * 0.5, fig.bottom + head[1] * 0.5 - 16. + float];
            let glow = along(&[[0., 0.], [500., 1.], [1500., 1.], [2000., 0.], [2500., 0.]], (fig.ms % 2500) as f32);
            let coloured = !fig.shadow && fig.tint == [255; 4] && !sits_deep(player);
            let [circlet, gem, crystal] = crown.tints[preset];
            let crystal = crown.crystal[preset].then_some((PARTICLES10, [24, 8], crystal));
            for (asset, cell, own) in
                crystal.into_iter().chain([(COSMETICS2, [0, 28], circlet), (PARTICLES10, [22, 8], gem)])
            {
                let tint = if coloured { color(own) } else { fig.tint };
                let part = Sprite { flipped: m.left, ..sprite(asset, 32, cell, anchor, 2, tint) };
                out.push(part);
                if coloured {
                    out.push(Sprite { cell: [cell[0] + 1, cell[1]], tint: faded(tint, glow), ..part });
                }
            }
        }
        "RenderInFront" if !fig.shadow && plain(player) => {
            let Some(t) = crown.turn.elapsed(player.custom.now) else { return };
            // The gem's colour before the change.
            let before = if crown.turn.turned { preset ^ 1 } else { preset };
            let share = along(&[[0., 0.], [0.33, 1.], [0.67, 1.], [1., 0.]], t as f32 / 1500.);
            let tint = faded(color(crown.tints[before][1]), share);
            let anchor = [fig.center, fig.bottom - 32.];
            out.push(Sprite { flipped: m.left, ..sprite(LARGE7, 64, [15, 2], anchor, 1, tint) });
        }
        _ => {}
    }
}

/// 5.63 ScarfOfSeasonsRenderObject::RenderChestItem 140122c40; both passes draw the same.
fn scarf(colour: u32, m: &Motion, fig: Figure, out: &mut Vec<Sprite<'_>>) {
    let colour = if colour < 4 { colour } else { 0 };
    let side = if m.left { -1. } else { 1. };
    for (cell, at) in
        [([step(fig.ms, 100, 15), 14 + colour], [8., 2.]), ([colour * 3 + step(fig.ms, 200, 3), 13], [-5., 1.])]
    {
        let anchor = [fig.center + at[0] * side, fig.bottom + at[1]];
        out.push(Sprite { flipped: m.left, ..sprite(PARTICLES9, 32, cell, anchor, 2, fig.tint) });
    }
}

/// 5.63 CernunnosMaskRenderObject.
fn seasons(list: &str, player: &Player, m: &Motion, fig: Figure, out: &mut Vec<Sprite<'_>>) {
    const COLOURS: [u32; 4] = [0xac76ffe1, 0x506f1ee1, 0x147eece1, 0xa47662e1];
    let season = |n: u32| COLOURS.get((n as usize).wrapping_sub(1)).copied();
    let state = player.custom.seasons;
    // 5.43: seated, around the seat.
    let middle = crate::furniture::chair_position(player).unwrap_or([fig.center, fig.bottom]);
    match list {
        "RenderHat" => {
            let tint = dyed(fig, season(state.particle).unwrap_or(WHITE));
            let head = player.pose.head;
            let anchor = [fig.center + head[0] * 0.5, fig.bottom + head[1] * 0.5 - 16.];
            let part = |column, tint| Sprite { flipped: m.left, ..sprite(HAIR5, 32, [column, 0], anchor, 2, tint) };
            if m.punching {
                out.push(part(5, tint));
                out.push(part(6, faded(tint, wave(fig.ms, 1000) * 0.5 + 0.5)));
            } else {
                out.push(part(4, tint));
            }
        }
        "RenderBehind" if m.punching && !fig.shadow => {
            let Some(aura) = season(state.aura) else { return };
            let column = [0, 1, 2, 3, 3, 4, 5, 6, 7][step(fig.ms, 200, 9) as usize];
            let anchor = [middle[0], middle[1] + 1.];
            out.push(Sprite { flipped: m.left, ..sprite(PHARI, 64, [column, 3], anchor, 2, color(aura)) });
        }
        "RenderInFront" if state.ticker > 0. && !fig.shadow => {
            let Some(aura) = season(state.aura) else { return };
            let tint = faded(color(aura), state.ticker * 0.5);
            let anchor = [middle[0], middle[1] + 9.];
            let cell = [4 + step(fig.ms, 200, 4), 2];
            out.push(Sprite { flipped: m.left, ..sprite(PHARI, 64, cell, anchor, 2, tint) });
        }
        _ => {}
    }
}

/// 5.63 EqAuraRenderObject::RenderInFront 1402fe030. It wakes up while its wearer dances or its
/// music plays.
fn eq_aura(list: &str, player: &Player, m: &Motion, fig: Figure, out: &mut Vec<Sprite<'_>>) {
    let awake = dancing(player) || player.custom.eq_item > 0;
    let looks = player.looks();
    if list == "RenderBehind" {
        if fig.shadow {
            return;
        }
        let seat = crate::furniture::chair_position(player);
        // 5.43: higher on these shoes.
        let robot = looks[SHOES] == 7384 && looks[PANTS] != 0xd88 && looks[SHIRT] != COVERING_SHIRT;
        let up = if robot && seat.is_none() { 22. } else { 16. };
        let middle = seat.unwrap_or([fig.center, fig.bottom]);
        let cell = [if awake { 1 + step(fig.ms, 100, 5) } else { 0 }, 4];
        out.push(sprite(LARGE7, 64, cell, [middle[0], middle[1] - up], 1, [255; 4]));
    } else if looks[SHIRT] != COVERING_SHIRT && player.body.may_2019 & 1 << 6 == 0 {
        let anchor = [fig.center + if m.left { 0.6 } else { 0. }, fig.bottom];
        let cell = [28 + u32::from(awake), 24];
        out.push(Sprite { flipped: m.left, ..sprite(COSMETICS2, 32, cell, anchor, 2, fig.tint) });
    }
}

struct Beast {
    background: [u32; 2],
    clouds: Option<[u32; 2]>,
    flight: [[u32; 2]; 6],
    punch: [[u32; 2]; 2],
    /// Where the dragon and its clouds are, from the background's middle.
    at: [f32; 2],
    clouds_at: [f32; 2],
}
static BEASTS: [Beast; 3] = [
    Beast {
        background: [0, 5],
        clouds: Some([2, 5]),
        flight: [[0, 7], [4, 5], [5, 5], [6, 5], [5, 5], [4, 5]],
        punch: [[0, 7], [1, 7]],
        at: [-2., 3.],
        clouds_at: [-2., -5.],
    },
    Beast {
        background: [0, 6],
        clouds: Some([3, 5]),
        flight: [[2, 7], [4, 6], [5, 6], [6, 6], [5, 6], [4, 6]],
        punch: [[2, 7], [3, 7]],
        at: [0., 0.],
        clouds_at: [0., 0.],
    },
    Beast {
        background: [2, 6],
        clouds: None,
        flight: [[5, 0], [4, 3], [5, 3], [6, 3], [5, 3], [4, 3]],
        punch: [[5, 0], [6, 0]],
        at: [4., 2.],
        clouds_at: [0., 0.],
    },
];
/// 5.63 DaylightDragonRenderObject::RenderBehind; the fading is from 5.43.
fn dragons(player: &Player, m: &Motion, fig: Figure, out: &mut Vec<Sprite<'_>>) {
    const PUNCH: u8 = 175;
    if fig.shadow || player.state[0] & 1 << 16 != 0 || fig.tint[3] <= 0xe0 {
        return;
    }
    let dragon = &player.custom.dragon;
    let beast = |index: i32| usize::try_from(index).ok().and_then(|i| BEASTS.get(i));
    let Some(current) = beast(dragon.current) else { return };
    let next = beast(dragon.next);
    let share = if dragon.total > 0. { (dragon.timer / dragon.total).clamp(0., 1.) } else { 1. };
    let shown: Vec<_> = match next {
        Some(next) => vec![(current, 225. * (1. - share)), (next, 225. * share)],
        None => vec![(current, 225.)],
    };
    let side = if m.left { -1. } else { 1. };
    let base = match crate::furniture::chair_position(player) {
        // 5.43.
        Some([x, y]) => [x - if m.left { 0. } else { 8. }, y - 24.],
        None => [fig.center - 8. * side, fig.bottom - 33.],
    };
    let mut push = |cell, by: [f32; 2], alpha: f32| {
        let anchor = [base[0] + by[0] * side, base[1] + by[1]];
        let tint = [255, 255, 255, alpha as u8];
        out.push(Sprite { flipped: m.left, ..sprite(PARTICLES3, 64, cell, anchor, 1, tint) });
    };
    // The item's effect time is 5000 ms; the pulse runs 4340 ms ahead.
    let pulse = (wave(fig.ms + 4340, 5000) + 1.) * 0.5;
    let sway = (wave(fig.ms, 3000) + 1.) * 0.5;
    for (b, alpha) in &shown {
        push(b.background, [0.; 2], *alpha);
    }
    for (b, alpha) in &shown {
        push([b.background[0] + 1, b.background[1]], [0.; 2], alpha * pulse);
    }
    for (b, alpha) in &shown {
        let cell = if m.punching && player.extra.punch_type == PUNCH {
            b.punch[step(fig.ms, 250, 2) as usize]
        } else {
            b.flight[step(fig.ms, 100, 6) as usize]
        };
        push(cell, [b.at[0], b.at[1] - 4. * sway], *alpha);
    }
    for (b, alpha) in &shown {
        if let Some(cell) = b.clouds {
            push(cell, [b.clouds_at[0], b.clouds_at[1] + 3. * sway], *alpha);
        }
    }
}

/// 5.63 BannerBandolierRenderObject 140325eb0. The item's own picture is an ordinary chest item;
/// the pole and the banner stand behind the wearer and never turn.
fn banner<'a>(player: &Player, db: &'a ItemDatabase, fig: Figure, out: &mut Vec<Sprite<'a>>) {
    const PATTERNS: [[u32; 2]; 5] = [[6, 1], [12, 1], [0, 2], [4, 3], [0, 3]];
    let [id, pattern] = player.custom.banner;
    let record = |id: i32| usize::try_from(id).ok().filter(|&id| id > 0).and_then(|id| db.records.get(id));
    let item = record(id);
    // The colours of the item's seed.
    let seed = item.and_then(|_| record(id.saturating_add(1)));
    let colours = seed.map(|seed| (seed.seed_color, seed.seed_overlay_color));
    let (back, front) = colours.unwrap_or((WHITE, 0x505050ff));
    let bare = fig.shadow || player.state[0] & 1 << 16 != 0;
    let dye = |own| if bare { fig.tint } else { dyed(fig, own) };
    let raise = if player.state[1] & 1 << 10 != 0 { 6. } else { 0. };
    let y = fig.bottom - 14. - raise;
    out.push(sprite(LARGE5, 64, [14, 2], [fig.center, y], 2, fig.tint));
    let [x, row] = usize::try_from(pattern).ok().and_then(|p| PATTERNS.get(p)).copied().unwrap_or([0, 0]);
    let second = if [x, row] == [0, 0] { 0 } else { x + 1 };
    for (cell, tint) in [([0, 1], dye(back)), ([1, 1], dye(back)), ([x, row], dye(front)), ([second, row], dye(front))]
    {
        out.push(sprite(BANNERS, 32, cell, [fig.center, y - 18.], 2, tint));
    }
    if let Some(item) = item.filter(|_| !bare)
        && let Ok(sheet) = std::str::from_utf8(&item.texture)
        && !sheet.is_empty()
    {
        let cell = crate::tile_visuals::icon_frame(item);
        out.push(Sprite { scale: [0.5; 2], ..sprite(sheet, 32, cell, [fig.center, y - 36.], 1, fig.tint) });
    }
}

// ---------------------------------------------------------------- for the other modules

/// Whether the ordinary picture of the item in `slot` is not drawn. The bandolier and the dragon
/// charm keep theirs.
pub fn replaces(player: &Player, slot: usize) -> bool {
    matches!(
        player.looks()[slot],
        RIFT_CAPE | RIFT_WINGS | INFINITY_CROWN | SEASONS_CROWN | MINOKAWA | EQUINOX_SCARF | EQ_AURA
    )
}
/// The front arm is behind the shut cape (5.43 RenderFrontArm).
pub fn hides_front_arm(player: &Player, ms: u64) -> bool {
    player.looks().contains(&RIFT_CAPE)
        && plain(player)
        && !sits_deep(player)
        && cape_shut(player, &Motion::of(player), ms)
}
/// The Infinity Aura's floating preset keeps the legs still (5.43 DisableWalkAnimation 140861930).
pub fn stops_walk(player: &Player) -> bool {
    let aura = &player.custom.aura;
    wears(player, INFINITY_AURA) && player.state[0] & 1 << 16 == 0 && aura.floating[aura.turn.preset]
}
/// How much higher the name stands (BannerBandolier GetUserNameOffset).
pub fn name_offset(player: &Player) -> f32 {
    if player.looks().contains(&BANDOLIER) { 35. } else { 0. }
}
/// `gate` for the sprites of the two render files, without and with a shadow pass.
pub fn gates(player: &Player) -> Vec<(&'static str, [Gate; 2])> {
    const AURA: &[&str] = &["lightningSprite", "timeDilation"];
    const FIST: &[&str] =
        &["s_gauntletBase", "s_gauntletAccent", "s_gauntletPower", "s_timeDilation", "s_punchLaser"];
    let mut all = Vec::new();
    for (id, names) in [(INFINITY_AURA, AURA), (INFINITY_FIST, FIST)] {
        if wears(player, id) {
            all.extend(names.iter().filter_map(|&name| {
                let plain = gate(player, id, name, false)?;
                // Without a say of its own a shadow keeps the file's look.
                let open = Gate { on: true, tint: None, scale: 1., jitter: 0. };
                Some((name, [plain, gate(player, id, name, true).unwrap_or(open)]))
            }));
        }
    }
    all
}
/// The sheets item `id` needs besides its own.
pub fn sheets(id: u16) -> &'static [&'static str] {
    match id {
        RIFT_CAPE => &[RIFT, LARGE1, PARTICLES6],
        RIFT_WINGS => &[LARGE4],
        INFINITY_CROWN => &[COSMETICS2, PARTICLES10, LARGE7],
        SEASONS_CROWN => &[HAIR5, PHARI],
        MINOKAWA => &[LARGE7],
        EQUINOX_SCARF => &[PARTICLES9],
        EQ_AURA => &[LARGE7, COSMETICS2],
        DRAGON_CHARM => &[PARTICLES3],
        BANDOLIER => &[LARGE5, BANNERS],
        _ => &[],
    }
}

/// What a message changes on a sprite or particle system of an item's render file.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gate {
    pub on: bool,
    /// Replaces the tint the rule would use.
    pub tint: Option<[u8; 4]>,
    /// Times the rule's own scale.
    pub scale: f32,
    /// How far the end of a line jumps about, in pixels.
    pub jitter: f32,
}
/// The Infinity Aura's and Fist's own say over the parts of their files (5.43 140850fe0 and
/// 140850af0; the values they read come from 5.63 UpdateFlags 140238fb0 and 140239130). `name`
/// is the sprite's or particle system's name; `None` leaves the part alone.
pub fn gate(player: &Player, id: u16, name: &str, shadow: bool) -> Option<Gate> {
    let ghost = player.state[0] & 1 << 16 != 0;
    let gate = |on, tint: Option<u32>| Some(Gate { on, tint: tint.map(color), scale: 1., jitter: 0. });
    let now = player.custom.now;
    let turning = |turn: &Turn, tint: u32, fade: &[[f32; 2]], grow: [f32; 2]| {
        let t = turn.elapsed(now).map(|t| t as f32 / 350.);
        let at = t.unwrap_or(1.);
        Some(Gate {
            on: t.is_some() && !ghost && !shadow,
            tint: Some(faded(color(tint), along(fade, at))),
            scale: grow[0] + (grow[1] - grow[0]) * at,
            jitter: 0.,
        })
    };
    match id {
        INFINITY_AURA => {
            let aura = &player.custom.aura;
            let preset = aura.turn.preset;
            let [fire, wind, spikes] = aura.tints[preset];
            match name {
                "lightningSprite" => gate(aura.lightning[preset] && !shadow, None),
                // The flash has the colour of the fire that is coming, which now burns.
                "timeDilation" => turning(&aura.turn, fire, &[[0., 1.], [1., 0.]], [0.7, 1.]),
                "fireParticle1" | "fireParticle2" => gate(aura.fire[preset] && !ghost, Some(fire)),
                "windBackParticle" | "windFrontParticle" => gate(aura.wind[preset] && !ghost, Some(wind)),
                "windFeetLeftParticle" | "windFeetRightParticle" => gate(aura.spikes[preset] && !ghost, Some(spikes)),
                "rocksParticle" => gate(aura.rocks[preset] && !ghost, None),
                "speedLinesParticle" => gate(aura.speedlines[preset] && !ghost, None),
                _ => None,
            }
        }
        INFINITY_FIST => {
            let fist = &player.custom.fist;
            let preset = fist.turn.preset;
            let [base, accent, power] = fist.tints[preset];
            let throws = |kind| fist.projectile[preset] == kind && !ghost && !shadow;
            let own = |tint| if ghost || shadow { None } else { gate(true, Some(tint)) };
            match name {
                "s_gauntletBase" => own(base),
                "s_gauntletAccent" => own(accent),
                "s_gauntletPower" => own(power),
                "s_timeDilation" => turning(&fist.turn, fist.dilation, &[[0., 1.], [0.5, 1.], [1., 0.]], [1., 2.]),
                "s_punchLaser" => gate(throws(LASER), Some(power)).map(|g| Gate { jitter: 4., ..g }),
                "ps_punchFire" => gate(throws(FIRE), Some(power)),
                "ps_punchSlash" => gate(throws(SLASH), Some(power)),
                "ps_hitFlash" => gate(!ghost && !shadow, Some(power)),
                _ => None,
            }
        }
        _ => None,
    }
}

#[cfg(test)]
#[path = "custom_tests.rs"]
mod tests;
