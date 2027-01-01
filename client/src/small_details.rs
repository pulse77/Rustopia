// SPDX-License-Identifier: MIT
//! Small things an everyday player sees: what Legendbot-009 (1780) does when its wearer builds,
//! facepalms or shakes the head, the shadow that the Cape of Shadows (2642) leaves behind on a jump,
//! the role head of a portrait, and items whose picture has a second layer or a colour.
//! Provenance, 5.63: OnTileCreate `1403d9cc0`, OnFacePalm `1403c2510`, OnShakeMyHead `1403d9870`,
//! OnJump `1403c2b40`, Particle::Init `1408416b0` (0x6f at `1408426de`), Particle::Update
//! `14085975c`, Particle::Render `140854199`, ParticleSystem::RenderShadows `1409d2800`,
//! RenderPortrait `14041b0a0`, WorldRenderer::DrawObject `14045a280`, FishMaxSize `140836650`,
//! RenderGUIItem `1404383a0`.
use crate::{
    assets::TextureData,
    avatar::{Camera, Player, Players},
    emotes::{Emote, Rand},
    items::{ItemDatabase, ItemInfo},
    particles::{Add, Particle},
    render::{Canvas, Rect},
    tile_visuals::{icon_destination, icon_source, item_color, rainbow_color},
    world::TileExtra,
};
use std::{collections::HashMap, time::Duration};

type Textures = HashMap<String, TextureData>;

/// The pictures of root cuttings.
pub const ASSETS: [&str; 1] = ["game/rts.rttex"];

const SHIRT: usize = 1;
const BACK: usize = 6;
const LEGENDBOT: u16 = 1780;
const CAPE_OF_SHADOWS: u16 = 2642;
const GHOST: u32 = 1 << 16;

// ---- Legendbot-009 ----

fn legendbot(player: &Player) -> bool {
    player.looks()[SHIRT] == LEGENDBOT && player.state[0] & GHOST == 0
}

/// The sound of placing an ordinary block. Seeds and consumables return before it.
pub fn build_sound(player: &Player) -> Option<&'static str> {
    legendbot(player).then_some("audio/lb_sfx2.wav")
}

/// Notices when `/fp` or `/smh` starts.
#[derive(Clone, Debug, Default)]
pub struct Launch {
    last: Option<(Emote, f32)>,
}
impl Launch {
    /// Call once an update, after the pose has moved. True on the first update of either emote,
    /// also when it is started again before it ended.
    fn started(&mut self, player: &Player) -> bool {
        let now = player
            .pose
            .emote()
            .filter(|emote| matches!(emote, Emote::Facepalm | Emote::Smh))
            .map(|emote| (emote, player.pose.timer));
        let old = std::mem::replace(&mut self.last, now);
        match (old, now) {
            (_, None) => false,
            (None, Some(_)) => true,
            (Some(old), Some(new)) => old.0 != new.0 || new.1 < old.1,
        }
    }
    /// Two missiles and their smoke from Legendbot's back. `put` adds a particle; the result is
    /// the sound to play, which is heard even while particles are hidden.
    pub fn update(&mut self, player: &Player, mut put: impl FnMut(i32, [f32; 2], Add)) -> Option<&'static str> {
        if !self.started(player) || !legendbot(player) {
            return None;
        }
        if !player.invisible && !crate::clothing::look_changes::particles_hidden(player, false) {
            for (kind, at, add) in missiles(player) {
                put(kind, at, add);
            }
        }
        Some("audio/mlaunch.wav")
    }
}

/// Both missiles aim at the same point above the back.
fn missiles(player: &Player) -> [(i32, [f32; 2], Add); 4] {
    const MISSILE: i32 = 0x54;
    const SMOKE: i32 = 0x55;
    let side = if player.facing_left { -1. } else { 1. };
    let offset = crate::clothing::look_changes::particle_offset(player, [0.; 2]);
    let middle = player.position[0] + player.size[0] * 0.5;
    let y = player.position[1] + player.size[1] - 30. + offset[1];
    let target = [middle + (offset[0] + 8.) * side, y + 10.];
    let first = target[0] - 18. * side;
    let missile = Add { angle: target[0], value: target[1], ..Add::default() };
    let smoke = Add { value: 1., ..Add::default() };
    let [a, b] = [[first, y], [first + 26. * side, y]];
    [(MISSILE, a, missile), (SMOKE, a, smoke), (MISSILE, b, missile), (SMOKE, b, smoke)]
}

// ---- Shadow copies ----

/// A black copy of a player: it grows, drifts a little and shrinks again.
pub const SHADOW_COPY: i32 = 0x6f;
/// The same for the wearer of Chaos Corruption: full size, and shorter (`14084264e`).
pub const CHAOS_COPY: i32 = 0x12e;
/// Its smoke comes this long after it started (5.43: on two of its drawn frames).
const CHAOS_SMOKE: [f32; 2] = [0.1, 0.1 + 10. / 60.];

/// What a jump adds. Call for every jump of anybody, on the ground or in the air.
pub fn jumped(player: &Player) -> Option<(i32, [f32; 2], Add)> {
    let hidden = player.invisible || crate::clothing::look_changes::particles_hidden(player, false);
    (player.looks()[BACK] == CAPE_OF_SHADOWS && !hidden)
        .then(|| (SHADOW_COPY, player.position, Add { hit: player.net_id, ..Add::default() }))
}

pub fn known(kind: i32) -> bool {
    matches!(kind, SHADOW_COPY | CHAOS_COPY)
}
/// Where chaos copies let out smoke (the emitter 0xff) in an update that took `dt`.
pub fn smoke<'a>(all: impl Iterator<Item = &'a Particle>, dt: f32) -> Vec<[f32; 2]> {
    all.filter(|p| p.kind == CHAOS_COPY)
        .flat_map(|p| {
            let age = 1. - p.life;
            let times = CHAOS_SMOKE.iter().filter(|&&at| age > at && age - dt <= at).count();
            std::iter::repeat_n([p.pos[0], p.pos[1] - 16.], times)
        })
        .collect()
}
/// Fills in a new particle. False for a type of another module.
pub fn init(p: &mut Particle, rand: &mut Rand) -> bool {
    if !known(p.kind) {
        return false;
    }
    p.life = if p.kind == CHAOS_COPY { 1. } else { 3. };
    p.value = 0.;
    p.vel = [rand.float(-10., 10.), rand.float(-10., 10.)];
    true
}
/// Moves on by `dt`, after its life went down. The result is whether it lives on; `None` for a
/// type of another module.
pub fn update(p: &mut Particle, dt: f32, rand: &mut Rand) -> Option<bool> {
    if !known(p.kind) {
        return None;
    }
    if p.life > 0.5 {
        p.value = (p.value + 2. * dt).min(1.);
    } else {
        p.value -= 2. * dt;
    }
    for v in &mut p.vel {
        *v += rand.float(-10., 10.) * dt;
    }
    Some(p.life > 0. && p.value > 0.)
}

/// Darkness of the copy, from 0 to 255: half the opacity of the owner's skin.
fn darkness(skin: u32) -> u32 {
    (skin & 0xff) / 2
}

/// Draws all copies: after the shadows of the avatars and before the avatars, and only when
/// shadows are drawn at all. Each looks and moves like its owner does now.
pub fn draw_shadows(
    c: &mut Canvas,
    textures: &Textures,
    camera: &Camera,
    players: &Players,
    db: &ItemDatabase,
    now: Duration,
) {
    for p in players.effects.native.iter().filter(|p| known(p.kind) && p.value > 0.) {
        let Some(player) = players.actors.get(&p.hit) else { continue };
        let dark = darkness(player.skin);
        if dark == 0 {
            continue;
        }
        // The original takes the corner of the player's box for its middle, so the copy stands
        // half a player to the left.
        let chaos = p.kind == CHAOS_COPY;
        let feet = [p.pos[0], p.pos[1] + if chaos { 0. } else { 32. }];
        let scale = if chaos { 1. } else { p.value };
        darken(c, camera, feet, dark, |c| {
            crate::avatar_render::draw_black(c, textures, camera, player, db, feet, scale, now);
        });
    }
}

/// Runs `draw` on white and darkens what was there by the result, so that limbs that lie over
/// each other do not show.
fn darken(c: &mut Canvas, camera: &Camera, feet: [f32; 2], dark: u32, draw: impl FnOnce(&mut Canvas)) {
    let middle = camera.project([feet[0], feet[1] - 16.]);
    let reach = 64. * camera.zoom;
    let range = |at: f32, end: u32| [at - reach, at + reach].map(|v| v.clamp(0., end as f32) as usize);
    let ([x0, x1], [y0, y1]) = (range(middle[0], c.width), range(middle[1], c.height));
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    if c.list.is_some() {
        let area = Rect { x: x0 as f32, y: y0 as f32, w: (x1 - x0) as f32, h: (y1 - y0) as f32 };
        return c.layer(area, crate::gpu_list::flat([0.; 3]), dark.min(255) as f32 / 255., draw);
    }
    let rows: Vec<_> = c.held_rows(y0, y1).map(|y| c.row_start(y) + x0 * 4..c.row_start(y) + x1 * 4).collect();
    let saved: Vec<u8> = rows.iter().flat_map(|row| c.pixels[row.clone()].iter().copied()).collect();
    for row in &rows {
        c.pixels[row.clone()].fill(255);
    }
    draw(c);
    for (row, old) in rows.into_iter().zip(saved.chunks_exact((x1 - x0) * 4)) {
        for (pixel, old) in c.pixels[row].chunks_exact_mut(4).zip(old.chunks_exact(4)) {
            let keep = 255 * 255 - dark * (255 - u32::from(pixel[0]));
            for i in 0..3 {
                pixel[i] = (u32::from(old[i]) * keep / (255 * 255)) as u8;
            }
            pixel[3] = old[3];
        }
    }
}

// ---- Portraits ----

/// The role skin stored in a portrait, the last word of its record. `clothes` are those of the
/// record; with an Infinity Crown (12958) a text follows the word.
pub fn portrait_role(extra: &TileExtra, clothes: &[u16; 9]) -> Option<u32> {
    const INFINITY_CROWN: u16 = 12958;
    let TileExtra::Known { kind: 48, bytes } = extra else { return None };
    let at = if clothes[0] == INFINITY_CROWN {
        // Text, four words, face, hat and hair, then two words with some clothes.
        let text = usize::from(u16::from_le_bytes(bytes.get(..2)?.try_into().ok()?));
        let state = [clothes[4], clothes[0], clothes[7]].iter().any(|id| matches!(id, 5712 | 10044));
        2 + text + 22 + if state { 8 } else { 0 }
    } else {
        bytes.len().checked_sub(4)?
    };
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

/// The head of a portrait with a role skin, sheet and 32 px cell, in place of the severed head.
pub fn portrait_head(player: &Player) -> Option<(&'static str, [u32; 2])> {
    crate::avatar_styles::role_asleep(player, player.styles.role_skin?)
}

// ---- Items with a second layer or a colour ----

/// One picture of an item: the cell, counted from the item's own, and its colour.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Layer {
    cell: [u32; 2],
    tint: [u8; 4],
}
const WHITE: [u8; 4] = [255; 4];

/// The layers of an item with a special picture, back to front; `None` for an ordinary item.
/// `next` is the item after it, its seed, which holds the colours.
fn layers(item: &ItemInfo, next: Option<&ItemInfo>, clock: Option<Duration>) -> Option<Vec<Layer>> {
    let colour = |pick: fn(&ItemInfo) -> u32| next.map_or(WHITE, |seed| item_color(pick(seed)));
    let own = |tint| Layer { cell: [0, 0], tint };
    // `14045aef8`, `1404393c7`: the glass of the Justice Lens over its frame; `14045bef3`: the
    // tail of a Comet Beanie that lies in the world.
    if item.id == 15698 {
        return Some(vec![own(WHITE), Layer { cell: [1, 0], tint: colour(|seed| seed.seed_color) }]);
    }
    if item.id == 2044 && clock.is_some() {
        return Some(vec![own(WHITE), Layer { cell: [1, 0], tint: WHITE }]);
    }
    Some(match item.visual_effect {
        // Super clothes, crystal wings, high heels and silkworms: two colours.
        effect @ (20 | 22 | 27 | 38 | 39) => {
            let top = if effect == 38 { WHITE } else { colour(|seed| seed.seed_overlay_color) };
            vec![own(colour(|seed| seed.seed_color)), Layer { cell: [1, 0], tint: top }]
        }
        25 => vec![own(rainbow_color(0, 0, clock?))],
        // What lies behind the item is in the row below.
        26 => vec![Layer { cell: [0, 1], tint: WHITE }, own(WHITE)],
        36 => vec![own(colour(|seed| seed.seed_overlay_color))],
        _ => return None,
    })
}

const GUILD_LOCK: u32 = 5814;
/// The patterns of guild flags, each two cells after the one before.
const PATTERNS: [&str; 10] = [
    "", "(Filigree)", "(Harlequin)", "(Plaid)", "(Cross)", "(Slant)", "(Panel)", "(Stripe)", "(Flame)", "(Division)",
];

/// The pictures of guild items, cells of their sheet of `columns`, back to front: 5.63 DrawObject
/// `14045b203`-`14045be90`, RenderGUIItem `14043976a`-`14043a04f`. Cloth and pattern have the
/// colours of the seed on an icon of the interface (`icon`), and none in the world.
fn guild_layers(item: &ItemInfo, next: Option<&ItemInfo>, columns: u32, icon: bool) -> Option<Vec<Layer>> {
    let own = [u32::from(item.texture_x), u32::from(item.texture_y)];
    let plain = |cell| Layer { cell, tint: WHITE };
    let linear = |at: u32, tint| Layer { cell: [at % columns.max(1), at / columns.max(1)], tint };
    let [cloth, pattern] = match next.filter(|_| icon) {
        Some(seed) => [item_color(seed.seed_color), item_color(seed.seed_overlay_color)],
        None => [WHITE; 2],
    };
    Some(match item.id {
        GUILD_LOCK => vec![plain(own), plain([4, 0]), plain([7, 0])],
        5822 | 5824 | 5826 | 5828 => {
            let first = own[1] * columns + 12;
            vec![
                linear(first, cloth),
                linear(first + 1, cloth),
                linear(first + 2, pattern),
                linear(first + 3, pattern),
            ]
        }
        5830 | 5832 if !icon => vec![plain([own[0] + 4, own[1]])],
        5834..=5932 if item.id % 2 == 0 => {
            let first = own[1] * columns + own[0];
            let name = String::from_utf8_lossy(&item.name);
            let index = PATTERNS.iter().skip(1).position(|p| name.contains(p)).map_or(0, |i| i as u32 + 1);
            let top = first + 2 + index * 2;
            vec![
                plain([8, 12]),
                plain([15, 15]),
                linear(first, cloth),
                linear(first + 1, cloth),
                linear(top, pattern),
                linear(top + 1, pattern),
            ]
        }
        _ => return None,
    })
}

/// What an icon of the interface needs to know besides its item.
#[derive(Clone, Copy, Debug, Default)]
pub struct IconState {
    pub clock: Duration,
    /// The own player's skin, packed like an item's colour; 0 before there is one.
    pub skin: u32,
}
impl IconState {
    /// Visual effects 14 and 25 colour the whole icon (`RenderGUIItem`, 5.43 `ItemRendering.c` 575).
    pub fn tint(&self, item: &ItemInfo) -> [u8; 4] {
        match item.visual_effect {
            14 if self.skin != 0 => {
                let [r, g, b, _] = crate::avatar_render::color(self.skin);
                [r, g, b, 255]
            }
            25 if item.action == 20 => {
                let ms = self.clock.as_millis() as u64;
                crate::avatar_render::color(crate::clothing::look_changes::rainbow(item, u32::MAX, ms))
            }
            25 => rainbow_color(0, 0, self.clock),
            _ => WHITE,
        }
    }
}

const STEAM_TUBES: usize = 3260;

/// What `RenderGUIItem` puts over an icon: tubes on steam machines (cell from 5.63 `1404393b1`). The
/// planter's item is in `magplant::badge`; the country on a flag and the item on a Magic Magnet are
/// missing.
pub fn icon_extras(c: &mut Canvas, textures: &Textures, db: &ItemDatabase, item: &ItemInfo, r: Rect) {
    if matches!(item.action, 69 | 71) {
        let sheet = db.records.get(STEAM_TUBES).and_then(|tubes| std::str::from_utf8(&tubes.texture).ok());
        if let Some(sheet) = sheet.and_then(|name| textures.get(&format!("game/{name}"))) {
            c.blit(sheet, Rect { x: 12. * 32., y: 32., w: 32., h: 32. }, r, WHITE, false);
        }
    }
}

const ROOT_CUTTING: u8 = 129;

/// Draws an item with a special picture into `r`, the place of a 32 px icon. `colour` is
/// multiplied into every layer. False, and nothing drawn, for ordinary items: those keep the
/// caller's own drawing. `clock` is that of the world, `None` for icons of the interface, where
/// rainbow items stay plain and the top of a root cutting is solid. A shadow is one layer.
#[allow(clippy::too_many_arguments)]
pub fn draw_item(
    c: &mut Canvas,
    textures: &Textures,
    db: &ItemDatabase,
    item: &ItemInfo,
    r: Rect,
    colour: [u8; 4],
    clock: Option<Duration>,
    shadow: bool,
) -> bool {
    let times = |a: [u8; 4]| -> [u8; 4] {
        std::array::from_fn(|i| (u16::from(a[i]) * u16::from(colour[i]) / 255) as u8)
    };
    let next = db.records.get(item.id as usize + 1);
    if item.action == ROOT_CUTTING {
        let (Some(sheet), Some(seed)) = (textures.get(ASSETS[0]), next) else { return false };
        let top = if clock.is_some() { 0.6 } else { 1. };
        for (column, row, tint, opacity) in
            [(seed.seed_base, 0., seed.seed_color, 1.), (seed.seed_overlay, 1., seed.seed_overlay_color, top)]
        {
            let src = Rect { x: f32::from(column) * 32., y: row * 32., w: 32., h: 32. };
            let mut tint = times(item_color(tint));
            tint[3] = (f32::from(tint[3]) * opacity) as u8;
            c.blit(sheet, src, r, if shadow { colour } else { tint }, false);
            if shadow {
                break;
            }
        }
        return true;
    }
    let Some((sheet, mut src)) = icon_source(textures, item) else { return false };
    let guild = guild_layers(item, next, sheet.original_width / src.w as u32, clock.is_none());
    let guild_item = guild.is_some();
    if guild_item {
        (src.x, src.y) = (0., 0.);
    }
    let Some(mut layers) = guild.or_else(|| layers(item, next, clock)) else { return false };
    if shadow {
        // A guild item's shadow is as dark as its layers together.
        if guild_item {
            layers.iter_mut().for_each(|layer| layer.tint = WHITE);
        } else {
            layers = vec![Layer { cell: [0, 0], tint: WHITE }];
        }
    }
    for layer in layers {
        let src = Rect { x: src.x + layer.cell[0] as f32 * src.w, y: src.y + layer.cell[1] as f32 * src.h, ..src };
        // A sheet of icons may have no second cell.
        if src.x + src.w <= sheet.original_width as f32 && src.y + src.h <= sheet.original_height as f32 {
            c.blit(sheet, src, icon_destination(src, r), times(layer.tint), false);
        }
    }
    true
}

/// Dropped root cuttings lie without a box.
pub fn boxless(item: &ItemInfo) -> bool {
    item.action == ROOT_CUTTING
}

/// The count under a dropped item, whether it is a perfect catch, which is written in green, and
/// how many pixels further right it is. A fish shows its weight.
pub fn count_text(item: &ItemInfo, amount: u32) -> (String, bool, f32) {
    const FISH: u8 = 64;
    if item.action != FISH {
        return (amount.to_string(), false, 0.);
    }
    let perfect = i64::from(amount) >= i64::from(crate::fish_tank::max_size(item.id as i32));
    (format!("{amount}lb"), perfect, 3.)
}

#[cfg(test)]
#[path = "small_details_tests.rs"]
mod tests;
