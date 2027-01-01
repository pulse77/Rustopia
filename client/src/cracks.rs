// SPDX-License-Identifier: MIT
//! Cracks of damaged tiles. What is drawn depends on the item that did the damage
//! (`Tile::m_damageSource`, which the damage packet names).
//!
//! Read in 5.63: the second half of `WorldRenderer::DrawTiles` (`140468c10` to `140469c60`), the
//! classes' `RenderDamagedTileStamp` (vtable +0x390; the function is named at each item),
//! `TileStampManager::DrawStamp` (`1409f8b30`) and `Tile::ApplyDamage` (`140693de0`).
//! Not compared with the running game.
use crate::{
    avatar::Player,
    clothing::item_hits::puncher,
    dungeon_shots::{Effect, effect},
    emotes::Rand,
    item_particles::Context,
    item_renderer::TileStamp,
    items::{ItemDatabase, ItemInfo},
    particle_v2::{Emit, System},
    render::{Canvas, Rect},
    world::{Tile, TileDamage, World},
};
use std::{
    borrow::Cow,
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

const CRACK: &str = "game/crack.rttex";
const SHATTERED: &str = "game/io_rcrack.rttex";
const P6: &str = "game/particles6.rttex";
const P7: &str = "game/particles7.rttex";
const P8: &str = "game/particles8.rttex";
const P9: &str = "game/particles9.rttex";
const P10: &str = "game/particles10.rttex";
const P11: &str = "game/particles11.rttex";
const LARGE10: &str = "game/particles_large10.rttex";
const LARGE11: &str = "game/particles_large11.rttex";
/// Stamps of item files add only sheets of this list and `game/particles12.rttex`.
pub const ASSETS: &[&str] =
    &[CRACK, SHATTERED, P6, P7, P8, P9, P10, P11, "game/particles12.rttex", LARGE10, LARGE11];

/// `ITEM_TYPE_PINATA` never shows cracks.
const PINATA: u8 = 35;
const SHATTERER: i32 = 0x2586;
const ZODIAC_RING: i32 = 0x2b96;
const MINOKAWA: i32 = 12640;
const DAGGER: i32 = 13190;
const YOYO: u16 = 11542;
const YOYO_BLACK: u16 = 12860;
const MAGIC: u16 = 12432;
const MAGIC_ROYAL: u16 = 12434;
const SCARF: u16 = 11818;
const GARUDA: u16 = 12356;
const WINGS: u16 = 12842;
const HORNS: u16 = 12302;
const SICKLES: u16 = 13572;

/// Where the picture hangs at the tile's place.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Hold {
    #[default]
    Corner,
    /// The picture's middle at the tile's middle.
    Middle,
    /// The middle of its left side at the tile's corner.
    Left,
}
#[derive(Clone, Debug, PartialEq)]
struct Picture<'a> {
    sheet: Cow<'a, str>,
    cell: [i32; 2],
    size: [f32; 2],
    scale: [f32; 2],
    offset: [f32; 2],
    hold: Hold,
    /// Sideways and upside down.
    flip: [bool; 2],
    alpha: u8,
    angle: f32,
    additive: bool,
}
fn at<'a>(sheet: impl Into<Cow<'a, str>>, x: i32, y: i32) -> Picture<'a> {
    Picture {
        sheet: sheet.into(),
        cell: [x, y],
        size: [32.; 2],
        scale: [1.; 2],
        offset: [0.; 2],
        hold: Hold::Corner,
        flip: [false; 2],
        alpha: 255,
        angle: 0.,
        additive: false,
    }
}
impl Picture<'_> {
    fn flipped(self, flip: [bool; 2]) -> Self {
        Self { flip, ..self }
    }
    fn middle(self) -> Self {
        Self { hold: Hold::Middle, ..self }
    }
}

/// `Tile::GetHealthPercent`.
fn health(damage: &TileDamage, hits: u8) -> f32 {
    if damage.amount == 0 || hits == 0 { 1. } else { 1. - f32::from(damage.amount.min(hits)) / f32::from(hits) }
}
fn plain<'a>(sheet: &'static str, h: f32) -> Picture<'a> {
    Picture { alpha: 128, ..at(sheet, 4 - (h * 4. + 1.) as i32, 0) }
}
/// `Hash1D` of one number twice (`140d000a0`).
fn hash(v: f32) -> f32 {
    let wave = (v * 9843.43 + v * 8783.65).sin() * 54353.9;
    wave - wave.floor()
}

/// Everything drawn on a damaged tile, back to front. `own_sheet` is the second sheet an item
/// names in the catalogue.
fn pictures<'a>(damage: &TileDamage, h: f32, ms: u64, own_sheet: &dyn Fn(u16) -> Option<&'a str>) -> Vec<Picture<'a>> {
    let source = damage.source;
    let steps = |n: f32| (h * n) as i32;
    let flip = [damage.flip == 1, damage.flip == 2];
    let timer = damage.expires.as_millis() as u32;
    let mut out = Vec::new();
    if damage.shattered {
        // Only the Minokawa Wings have a picture of their own here (`140189d70`).
        out.push(match source {
            MINOKAWA => at(P10, 20 - steps(3.), 2),
            SHATTERER => plain(SHATTERED, h),
            _ => plain(CRACK, h),
        });
    } else {
        match source {
            10406 => out.push(at(P6, 3 - (h * 3. + 1.) as i32, 6)),
            10676 => out.push(at(P7, 4 - steps(4.), 1)),
            ZODIAC_RING => {
                out.extend(damage.mark_of(source).map(|n| at(P8, i32::from(n & 3) * 4 + 3 - steps(4.), i32::from(n / 4) + 7)));
            }
            10694 => out.push(at(P7, 9 - steps(3.), 3)),
            10722 => out.push(at(P7, 13 - steps(3.), 4)),
            11116 => out.push(at(P8, 15 - steps(4.), 1)),
            11248 => out.push(at(P8, 0, 10)),
            11324 => out.push(at(P9, 30 - steps(3.), 3)),
            11240 => out.push(at(P8, 5 - steps(3.), 11)),
            11284 => out.push(Picture { angle: (timer % 180) as f32, ..at(P8, 15 - steps(3.), 13).middle() }),
            11458 => out.push(at(P9, 11 - steps(3.), 7).middle()),
            11312 => out.push(at(P8, (timer & 1) as i32 + 14, 15)),
            11384 => out.push(at(P9, 21 - steps(3.), 6)),
            _ => match damage.stamp {
                Some(stamp) => file(stamp, h, ms, &mut out),
                None => class(damage, h, ms, own_sheet, &mut out),
            },
        }
    }
    match source {
        10442 => out.push(at(P6, 14, 8 + (ms / 500 & 1) as i32).flipped(flip)),
        // Fades during its last second.
        10578 => {
            let left = damage.expires.as_millis().saturating_sub(ms.into()) as f32 / 1000.;
            out.push(Picture { alpha: (left.min(1.) * 255.) as u8, ..at(P6, (ms / 100 % 12) as i32, 12) });
        }
        10800 => out.push(at(P7, 13 + i32::from(hash(timer as f32) >= 0.5), 8).flipped(flip)),
        _ => {}
    }
    out
}

/// `RenderDamagedTileStamp` of the item's class, or the ordinary cracks.
fn class<'a>(damage: &TileDamage, h: f32, ms: u64, own_sheet: &dyn Fn(u16) -> Option<&'a str>, out: &mut Vec<Picture<'a>>) {
    let steps = |n: f32| (h * n) as i32;
    let quarters_up = (h * 4.).ceil() as i32;
    let four = i32::from(damage.hits & 3);
    let two = i32::from(damage.hits & 1);
    let Ok(source) = u16::try_from(damage.source) else {
        out.push(plain(CRACK, h));
        return;
    };
    // Those with a table of their own show nothing on a tile that is not in it.
    let mark = damage.mark_of(damage.source).map(i32::from);
    let own = |x: i32, y: i32| own_sheet(source).map(|sheet| at(sheet, x, y));
    match source {
        // 14018a530.
        YOYO | YOYO_BLACK => {
            let cells = if source == YOYO { [[30, 7], [27, 8], [31, 8]] } else { [[11, 5], [15, 5], [19, 5]] };
            out.extend(mark.and_then(|n| cells.get(n as usize)).map(|&[x, y]| at(P10, x - steps(3.), y)));
        }
        // 1401240e0.
        SCARF => out.extend(mark.and_then(|row| own(5 - steps(3.), row))),
        11994 => out.extend(own(15 - steps(3.), 23)),                         // 140123d40
        12024 => out.push(at(P9, 28 - steps(3.), 17)),                        // 14018a410
        12180 => out.push(at(P9, 11 - steps(4.), 24)),                        // 1402141d0
        12184 => out.push(at(P9, 7 - steps(3.), 27)),                         // 14018a6f0
        HORNS => out.push(at(P9, 17 - steps(3.), 31)),                        // 14018a020
        12344 => out.push(at(P9, 31 - steps(3.), 28)),                        // 140189ec0
        12346 => out.push(at(P9, 31 - steps(3.), 30)),                        // 140189ec0
        12350 => out.push(at(P9, 31 - steps(3.), 27)),                        // 140123940
        // 140214010.
        GARUDA => out.extend(mark.map(|left| at(P9, two + 27, 20).flipped([left != 0, false]))),
        12404 => out.push(at(P10, 9 - steps(4.), 4)),                         // 1400597b0
        12410 => out.push(at(P9, 25 - steps(3.), 21)),                        // 140214480
        // 14018a140.
        MAGIC => out.extend(mark.map(|n| at(P10, n, 3))),
        MAGIC_ROYAL => out.extend(mark.map(|n| at(P10, n, 1))),
        // 1402142f0.
        12642 => out.push(Picture { additive: true, ..at(P10, 3 - steps(3.), 10) }),
        12644 => out.push(Picture { additive: true, ..at(P10, 3 - steps(3.), 13) }),
        // 1400b35f0.
        WINGS => out.extend(mark.map(|left| at(P10, 17 - steps(4.), 6).flipped([left != 0, false]))),
        12870 => out.extend(own(15 - quarters_up, 7)),                        // 1403600a0
        12886 => out.extend(own(25 - quarters_up, 7)),                        // 1402145a0
        12990 => out.push(at(P10, 8 + four, 9)),                              // 1402f46e0
        13058 => out.push(at(P10, 10 - steps(3.), 11)),                       // 140123e60
        13190 => out.push(at(P10, dagger(h), 16)),                            // 140123f80
        13324 => out.push(at(P10, 28 - quarters_up, 18)),                     // 1400598d0
        13330 => out.push(at(P10, 24 - steps(4.), 19)),                       // 14018a2f0
        // 1402f4390, and so are the Snowglobe Staff and the popper: on top of the cracks.
        13486 | 13488 | 13490 | 13492 | 13494 => {
            out.extend([plain(CRACK, h), at(P10, four + 2, 22 + i32::from(source - 13486) / 2)]);
        }
        13552 | 13554 => out.push(at(P10, 3 - steps(3.), 27)),                // 14035fd00
        // 140123a60. The flame, and the cut on it.
        SICKLES => {
            if let Some(left) = mark {
                let flip = [left != 0, false];
                out.push(Picture { hold: Hold::Left, ..at(P10, 20 + (ms / 100 % 12) as i32, 26).flipped(flip) });
                out.push(at(P10, two + 21, 24).flipped(flip));
            }
        }
        // 1400b3810.
        13606 => out.push(Picture { size: [64.; 2], ..at(LARGE10, 8 - steps(4.), 8).middle() }),
        14026 => out.push(Picture { size: [64.; 2], ..at(LARGE11, 15 - steps(4.), 12).middle() }),
        13710 => out.push(at(P10, four + 9, 29)),                             // 1402f4270
        13712 => out.push(at(P10, 30 - steps(4.), 28)),                       // 1402f45b0
        14072 => out.push(at(P11, 26 - steps(4.), 10)),                       // 14035ff80
        14082 => out.push(Picture { alpha: 210, ..at(P11, 3 - steps(4.), 13) }), // 140213ef0
        // 1400b33b0.
        14092 => {
            let flip = [damage.flip == 1, damage.flip == 2];
            out.extend([plain(CRACK, h), at(P11, 4 + (ms / 500 & 1) as i32, 12).flipped(flip)]);
        }
        14146 => out.push(at(P11, 3 - steps(4.), 8).middle()),                // 14035fe20
        14148 => out.push(at(P11, 3 - steps(4.), 9).middle()),
        14154 => out.extend([plain(CRACK, h), at(P11, 8, 16)]),               // 1402f4080
        // These say that they draw it themselves, and do not.
        11306 | 11308 | 11548 | 11552 | 14028 | 14068 | 14070 | 13964 => {}
        _ => out.push(plain(CRACK, h)),
    }
}
/// The dagger's picture; the sands flash whenever it changes.
fn dagger(h: f32) -> i32 {
    21 - (h * 4.) as i32
}

/// A stamp from an item's file (`1409f8b30`).
fn file<'a>(stamp: &'a TileStamp, h: f32, ms: u64, out: &mut Vec<Picture<'a>>) {
    if stamp.cracks {
        out.push(plain(CRACK, h));
    }
    if let Some(sheet) = &stamp.file {
        let x = stamp.cell[0] - (stamp.count as f32 * h) as i32;
        out.push(Picture { size: stamp.size, offset: stamp.offset, ..at(sheet.as_str(), x, stamp.cell[1]) });
    }
    let count = stamp.sprites.len();
    let Some(sprite) = stamp.sprites.get(((count as f32 - h * count as f32) as usize).min(count.saturating_sub(1))) else {
        return;
    };
    let frame = if sprite.ms > 0 { ms / sprite.ms % sprite.frames.len().max(1) as u64 } else { 0 };
    let [x, y] = sprite.frames.get(frame as usize).copied().unwrap_or_default();
    // It grows around the tile's middle.
    let offset = [0, 1].map(|i| stamp.offset[i] - sprite.size[i] * (sprite.scale[i] - 1.) * 0.5);
    out.push(Picture { size: sprite.size, scale: sprite.scale, offset, ..at(sprite.file.as_str(), x, y) });
}

/// Draws the damage of a tile whose upper left corner is at `corner`.
pub fn draw(
    c: &mut Canvas,
    textures: &HashMap<String, crate::assets::TextureData>,
    db: &ItemDatabase,
    tile: &Tile,
    item: &ItemInfo,
    corner: [f32; 2],
    zoom: f32,
    now: std::time::Duration,
) {
    let h = health(&tile.damage, item.break_hits);
    if h >= 1. || item.action == PINATA {
        return;
    }
    let own_sheet = |id: u16| db.records.get(usize::from(id)).and_then(|i| std::str::from_utf8(&i.extra_file).ok());
    for p in pictures(&tile.damage, h, now.as_millis() as u64, &own_sheet) {
        let Some(sheet) = textures.get(p.sheet.as_ref()) else { continue };
        if p.cell.iter().any(|&v| v < 0) {
            continue;
        }
        let [w, high] = [0, 1].map(|i| p.size[i] * p.scale[i] * zoom);
        let [x, y] = match p.hold {
            Hold::Corner => corner,
            Hold::Middle => [corner[0] + 16. * zoom - w * 0.5, corner[1] + 16. * zoom - high * 0.5],
            Hold::Left => [corner[0], corner[1] - high * 0.5],
        };
        let dst = Rect { x: x + p.offset[0] * zoom, y: y + p.offset[1] * zoom, w, h: high };
        let src = Rect { x: p.cell[0] as f32 * p.size[0], y: p.cell[1] as f32 * p.size[1], w: p.size[0], h: p.size[1] };
        // Upside down is half a turn of the mirrored picture.
        let (flipped, angle) = (p.flip[0] != p.flip[1], p.angle + if p.flip[1] { 180. } else { 0. });
        let middle = [dst.x + w * 0.5, dst.y + high * 0.5];
        let additive = std::mem::replace(&mut c.additive, p.additive);
        c.blit_rotated(sheet, src, dst, [255, 255, 255, p.alpha], flipped, angle, middle);
        c.additive = additive;
    }
}

// ---------------------------------------------------------------- hits

/// What the puncher's item notes about the tile it damaged (`OnDamagedTile`, vtable +0x368).
/// `sign` is today's sign of the zodiac.
pub fn leave(player: Option<&Player>, damage: &mut TileDamage, centre: f32, sign: Option<i32>) {
    if damage.source == ZODIAC_RING {
        damage.mark = sign.map(|n| (ZODIAC_RING as u16, n as u8));
        return;
    }
    let Some(player) = player.filter(|p| p.extra.disguise == 0) else { return };
    let Some(item) = puncher(player) else { return };
    let plain = player.state[0] & 1 << 16 != 0 || player.state[1] & 1 << 19 != 0;
    let left = u8::from(player.center_point()[0] > centre);
    let mark = match item {
        // These four leave ordinary cracks without their look: 1401fb030, 1400a2370, 14017a140,
        // 140115df0.
        GARUDA | WINGS | HORNS | SICKLES if plain => {
            damage.source = 0;
            return;
        }
        GARUDA | WINGS | SICKLES => left,
        // 14017a220: the source is the artifact, whatever the server said. Its symbol changes with
        // every punch.
        MAGIC | MAGIC_ROYAL if !plain => {
            damage.source = item.into();
            (player.clothing_punches.count() % 3) as u8
        }
        YOYO | YOYO_BLACK => crate::clothing::weapons::yoyo(player),
        SCARF if player.state[0] & 1 << 16 == 0 && player.extra.item_transform == 0 => {
            18 + Some(player.custom.scarf[1]).filter(|&p| p < 4).unwrap_or(0) as u8
        }
        _ => return,
    };
    damage.mark = Some((item, mark));
}
/// Whether the sands of the dagger flash on this tile now (particle 0x611).
pub fn flashes(tile: &mut Tile, db: &ItemDatabase) -> bool {
    let id = if tile.foreground != 0 { tile.foreground } else { tile.background };
    let h = health(&tile.damage, db.records.get(usize::from(id)).map_or(0, |i| i.break_hits));
    if tile.damage.source != DAGGER || tile.damage.stamp.is_some() || tile.damage.shattered || h >= 1. {
        return false;
    }
    let cell = dagger(h);
    let before = tile.damage.mark_of(DAGGER).unwrap_or(0);
    tile.damage.mark = Some((DAGGER as u16, cell as u8));
    cell > before.into()
}

// ---------------------------------------------------------------- objects on tiles

/// The owner of their emitters in the effects system. No avatar has this id.
const OWNER: i32 = i32::MIN + 1;
/// `RenderObjectName`: particles that burn on a tile as long as it is damaged.
///
/// The original adds another object with every hit and only ever takes the last one away
/// (`1409f86d0`, `1409f92c0`). Whether the others end by themselves is not known; here a tile has one.
#[derive(Clone, Debug, Default)]
pub struct Objects {
    tiles: BTreeMap<usize, (&'static str, Vec<u32>)>,
    next: u32,
    rand: Rand,
}
impl Objects {
    pub fn update(&mut self, world: &World, db: &ItemDatabase, ms: u64, system: &mut System) {
        self.burn(world, db, ms, system, effect);
    }
    fn burn(
        &mut self,
        world: &World,
        db: &ItemDatabase,
        ms: u64,
        system: &mut System,
        find: impl Fn(&str) -> Option<&'static Effect>,
    ) {
        let wanted = |i: usize| -> Option<&'static str> {
            let tile = world.tiles.get(i)?;
            let id = if tile.foreground != 0 { tile.foreground } else { tile.background };
            let object = tile.damage.stamp?.object.as_deref()?;
            (health(&tile.damage, db.records.get(usize::from(id))?.break_hits) < 1.).then_some(object)
        };
        self.tiles.retain(|&i, (name, _)| wanted(i) == Some(*name));
        for i in (0..world.tiles.len()).filter(|&i| world.tiles[i].damage.stamp.is_some()) {
            let Some(name) = wanted(i) else { continue };
            let Some(effect) = find(name) else { continue };
            let slots = &mut self.tiles.entry(i).or_insert_with(|| (name, Vec::new())).1;
            let width = world.width as usize;
            let at = [i % width, i / width].map(|v| v as f32 * 32. + 16.);
            let context = Arc::new(Context { at, own: at, ms, ..Context::default() });
            for (n, (emitter, recipe)) in effect.running(&context, &mut self.rand).into_iter().enumerate() {
                if slots.len() <= n {
                    self.next = self.next.wrapping_add(1);
                    slots.push(self.next);
                }
                system.hold_recipe((OWNER, slots[n]), &recipe, Emit::new(0, emitter));
            }
        }
    }
}

#[cfg(test)]
#[path = "cracks_tests.rs"]
mod tests;
