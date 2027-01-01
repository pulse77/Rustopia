//! What 5.63 DrawTile (`14045da90`) draws inside or over a tile's own sprite: crystal colours,
//! mounted fish, Forge glow, Display Block items, item suckers, auto-action blocks and the Art
//! Canvas. Mannequins and portraits are in `tile_figures`, fish tanks in `fish_tank`.
use crate::{
    assets::TextureData,
    emotes::Rand,
    items::{ItemDatabase, ItemInfo},
    render::{Canvas, Rect, WHITE},
    world::{Tile, TileExtra},
};
use std::{collections::HashMap, time::Duration};

type Textures = HashMap<String, TextureData>;

const CHI_HARMONIZER: u16 = 5258;
const CHEMSYNTH_TANK: u16 = 4432;
/// The labels of the chemicals, 8 by 4 pixels each.
pub(crate) const CHEMICALS: &str = "game/chem_col.rttex";
const DISPLAY_BLOCK: u16 = 2946;
const ART_CANVAS: u16 = 3528;

/// One tile as DrawTile sees it.
pub(crate) struct Place<'a> {
    pub tile: &'a Tile,
    /// Index in the world's tile list; only seeds the Forge flicker.
    pub index: usize,
    /// The foreground item.
    pub item: &'a ItemInfo,
    /// The foreground's sheet.
    pub sheet: &'a TextureData,
    /// The base sprite's cell in that sheet, after wrapping.
    pub frame: [u32; 2],
    /// The tile on screen: 32 px times the zoom.
    pub rect: Rect,
    pub tint: [u8; 4],
    pub flipped: bool,
    pub detail: f32,
    pub now: Duration,
}

impl Place<'_> {
    fn zoom(&self) -> f32 {
        self.rect.w / 32.
    }
    /// DrawTile animates these tiles in steps of 200 ms.
    fn tick(&self) -> u32 {
        (self.now.as_millis() as u32) / 200
    }
    fn cell(&self, c: &mut Canvas, cell: [u32; 2], tint: [u8; 4], flipped: bool) {
        blit_cell(c, self.sheet, cell, self.rect, tint, flipped);
    }
    /// The frame `add` places after the base sprite, wrapping at the sheet's edge.
    fn next_frame(&self, add: u32) -> [u32; 2] {
        offset_frame(self.frame, add, self.sheet.original_width / 32)
    }
}

fn blit_cell(c: &mut Canvas, t: &TextureData, cell: [u32; 2], r: Rect, tint: [u8; 4], flipped: bool) {
    let src = Rect { x: cell[0] as f32 * 32., y: cell[1] as f32 * 32., w: 32., h: 32. };
    if src.x + 32. <= t.original_width as f32 && src.y + 32. <= t.original_height as f32 {
        c.blit_oriented(t, src, r, tint, false, flipped);
    }
}

fn offset_frame(frame: [u32; 2], add: u32, columns: u32) -> [u32; 2] {
    let columns = columns.max(1);
    let x = frame[0] + add;
    [x % columns, frame[1] + x / columns]
}

fn known(tile: &Tile, wanted: u8) -> Option<&[u8]> {
    match tile.extra.as_ref()? {
        TileExtra::Known { kind, bytes } if *kind == wanted => Some(bytes),
        _ => None,
    }
}
fn word(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at.checked_add(4)?)?.try_into().ok()?))
}
/// A u16 length and that many bytes from the start; also returns where they end.
fn text(bytes: &[u8]) -> Option<(&[u8], usize)> {
    let end = 2 + usize::from(u16::from_le_bytes(bytes.get(..2)?.try_into().ok()?));
    Some((bytes.get(2..end)?, end))
}
fn item_id(value: u32) -> u16 {
    u16::try_from(value).unwrap_or(0)
}

// ---- Crystals (extra 20) -------------------------------------------------------------------

/// TurnAngleToward_Degrees (5.63 `140d01b90`; body read in 5.43 `1412872e0`) by half the
/// shorter way, as CalcCrystalColor calls it.
fn turn_halfway(hue: f32, target: f32) -> f32 {
    let gap = (target - hue).abs();
    let step = (if gap > 180. { 360. - gap } else { gap }) * 0.5;
    if gap < 180. {
        return if hue < target { hue + step } else { hue - step };
    }
    if hue <= target {
        let hue = hue - step;
        if hue < 0. { hue + 360. } else { hue }
    } else {
        (hue + step) % 360.
    }
}

/// `14046c1a0`: HSV to RGB, each channel truncated.
fn hsv(hue: f32, s: f32, v: f32) -> [u8; 3] {
    let (r, g, b) = if s <= 0. {
        (v, v, v)
    } else {
        let sector = if hue >= 360. { 0. } else { (hue / 60.).trunc() };
        let f = if hue >= 360. { 0. } else { hue / 60. - sector };
        let (p, q, t) = ((1. - s) * v, (1. - f * s) * v, (1. - (1. - f) * s) * v);
        match sector as i32 {
            0 => (v, t, p),
            1 => (q, v, p),
            2 => (p, v, t),
            3 => (p, q, v),
            4 => (t, p, v),
            _ => (v, p, q),
        }
    };
    [r, g, b].map(|x| (x * 255.) as u8)
}

/// CalcCrystalColor (5.63 `140457520`): '1' red, '2' green, '3' blue, '4' white, '5' black.
/// Any other character gives colour 0x00000080. An empty name comes out red.
pub(crate) fn crystal_color(name: &[u8]) -> [u8; 4] {
    // A negative hue, saturation or value means unset.
    let (mut hue, mut s, mut v) = (-1f32, -1f32, -1f32);
    let mut left = [0u32; 3];
    for &c in name {
        match c {
            b'1'..=b'3' => {
                if s < 0. {
                    (s, v) = (1., 1.);
                }
                left[usize::from(c - b'1')] += 1;
            }
            b'4' if s < 0. => (s, v) = (0., 1.),
            b'4' => (s, v) = (s * 0.5, (v + 1.) * 0.5),
            b'5' if s < 0. => (s, v) = (0., 0.1),
            b'5' => v = (v + 0.1) * 0.5,
            _ => return [0, 0, 0, 0x80],
        }
    }
    while left != [0; 3] {
        for (count, target) in left.iter_mut().zip([0., 120., 240.]) {
            if *count == 0 {
                continue;
            }
            *count -= 1;
            hue = if hue < 0. { target } else { turn_halfway(hue, target) };
            (s, v) = if s < 0. { (1., 1.) } else { ((s + 1.) * 0.5, (v + 1.) * 0.5) };
        }
    }
    if s < 0. || v < 0. {
        (s, v) = (1., 1.);
    }
    let [r, g, b] = hsv(hue.max(0.), s, v);
    [r, g, b, 0xff]
}

/// A crystal's colour in the ordinary pass: its name, unless the tile is painted
/// (`14045dde4`..`14045de6c`). `None` for tiles without a crystal extra (Tile::IsCrystal).
pub(crate) fn crystal_tint(tile: &Tile) -> Option<[u8; 4]> {
    let (name, _) = text(known(tile, 20)?)?;
    Some(crate::tile_visuals::paint_color(tile.flags).unwrap_or_else(|| crystal_color(name)))
}

/// `14045dd85`: flag 0x200 only matters when DrawTile is given a colour, as the shadow pass
/// does. Such a crystal then uses white at half opacity instead of that colour.
pub(crate) fn crystal_shadow_tint(tile: &Tile) -> Option<[u8; 4]> {
    (known(tile, 20).is_some() && tile.flags & 0x200 != 0).then_some([255, 255, 255, 0x80])
}

/// Column in the Chi Harmonizer's sheet (row 3): 10, 12, 13, 14, 15, one step per 200 ms.
fn chi_column(tick: u32) -> u32 {
    let n = tick % 5;
    10 + if n > 0 { n + 1 } else { 0 }
}

/// `140464624`: a crystal with a five-character name on a Chi Harmonizer background.
fn draw_chi(c: &mut Canvas, textures: &Textures, db: &ItemDatabase, p: &Place) {
    if p.item.action != 56 || p.tile.background != CHI_HARMONIZER {
        return;
    }
    if known(p.tile, 20).and_then(text).is_none_or(|(name, _)| name.len() != 5) {
        return;
    }
    let sheet = db
        .records
        .get(usize::from(CHI_HARMONIZER))
        .and_then(|item| textures.get(&format!("game/{}", String::from_utf8_lossy(&item.texture))));
    if let Some(sheet) = sheet {
        let bad = [0, 0, 0, 0x80];
        let tint = if p.tint == bad { bad } else { WHITE };
        blit_cell(c, sheet, [chi_column(p.tick()), 3], p.rect, tint, p.flipped);
    }
}

// ---- Fish mounts (action 87, extra 47) -----------------------------------------------------

fn mounted_fish(tile: &Tile) -> Option<u16> {
    let bytes = known(tile, 47)?;
    let (_, end) = text(bytes)?;
    Some(item_id(word(bytes, end)?)).filter(|id| *id != 0)
}

/// `14047c280`: crabs hang a little higher.
fn mount_offset(fish: u16) -> [f32; 2] {
    let [x, y] = match fish {
        0xd7a | 0xd82 => [0., -0.27],
        0xd7c => [-0.05, -0.15],
        0xd7e | 0xd80 | 0xd84 => [0., -0.1],
        _ => [0., 0.],
    };
    [x * 32., y * 32.]
}

/// `140466a72`: the fish at 0.7 scale, with a shadow one pixel down-right above half detail.
fn draw_mount(c: &mut Canvas, textures: &Textures, db: &ItemDatabase, p: &Place) {
    let Some(item) = mounted_fish(p.tile).and_then(|id| db.records.get(usize::from(id))) else {
        return;
    };
    let zoom = p.zoom();
    let offset = mount_offset(item.id as u16);
    let edge = 32. * 0.7 * zoom;
    for (inset, colour) in [(5.8, [0, 0, 0, 100]), (4.8, WHITE)] {
        if inset == 5.8 && p.detail <= 0.5 {
            continue;
        }
        let r = Rect {
            x: p.rect.x + (offset[0] + inset) * zoom,
            y: p.rect.y + (offset[1] + inset) * zoom,
            w: edge,
            h: edge,
        };
        icon(c, textures, item, r, colour, p.flipped);
    }
}

/// RenderGUIItem without a box or a count, optionally mirrored (flag 0x10).
fn icon(c: &mut Canvas, textures: &Textures, item: &ItemInfo, r: Rect, colour: [u8; 4], flipped: bool) {
    if !flipped || item.action == 19 {
        crate::tile_visuals::draw_icon_tinted(c, textures, item, r, colour);
    } else if let Some((t, src)) = crate::tile_visuals::icon_source(textures, item) {
        c.blit_oriented(t, src, crate::tile_visuals::icon_destination(src, r), colour, false, true);
    }
}

// ---- Forge (action 66, extra 27) -----------------------------------------------------------

/// `140466bd8`: growth * 255 / 1000 in signed 32-bit arithmetic, at most 255.
fn forge_alpha(growth: u32) -> i32 {
    ((growth as i32).wrapping_mul(255) / 1000).min(255)
}

/// Opacity and mirroring of the glow: half to full opacity, mirrored at random.
fn forge_glow(growth: u32, flipped: bool, rand: &mut Rand) -> Option<(u8, bool)> {
    let alpha = forge_alpha(growth);
    if alpha <= 0 {
        return None;
    }
    let flipped = flipped ^ (rand.int(0, 2) != 0);
    Some((rand.int(alpha / 2, alpha) as u8, flipped))
}

fn draw_forge(c: &mut Canvas, p: &Place) {
    let Some(growth) = known(p.tile, 27).and_then(|bytes| word(bytes, 0)) else { return };
    // The original rolls again for every frame it draws.
    let seed = (p.now.as_millis() as u32).wrapping_mul(0x85eb_ca6b)
        ^ (p.index as u32).wrapping_mul(0x9e37_79b1);
    let Some((alpha, flipped)) = forge_glow(growth, p.flipped, &mut Rand::seeded(seed)) else {
        return;
    };
    // The column wraps but the row stays the base sprite's.
    let cell = [p.next_frame(1)[0], p.frame[1]];
    p.cell(c, cell, [255, 255, 255, alpha], flipped);
}

// ---- Display Block (item 2946, extra 23) ---------------------------------------------------

/// The first pet of a Battle Pet Cage (5.43 `BattleCageData`).
fn caged_pet(tile: &Tile) -> Option<u16> {
    const CAGE: u16 = 3548;
    if tile.foreground != CAGE {
        return None;
    }
    let pet = tile.component_value()?.ok()?.get("pet")?.item(0)?.as_i64()?;
    u16::try_from(pet).ok().filter(|id| *id != 0)
}
/// Its picture from `BattlePets.xml`, or else the pet as an item.
fn draw_caged(c: &mut Canvas, textures: &Textures, db: &ItemDatabase, p: &Place) {
    let Some(id) = caged_pet(p.tile) else { return };
    let cage = crate::pet_battle::def(id).and_then(|d| d.cage.as_ref());
    if let Some((cage, t)) = cage.and_then(|cage| Some((cage, textures.get(&cage.file)?))) {
        let [w, h] = cage.size.map(|v| v as f32);
        let src = Rect { x: cage.frame[0] as f32 * w, y: cage.frame[1] as f32 * h, w, h };
        c.blit(t, src, p.rect, WHITE, false);
    } else if let Some(item) = db.records.get(usize::from(id)) {
        if !crate::small_details::draw_item(c, textures, db, item, p.rect, WHITE, Some(p.now), false) {
            icon(c, textures, item, p.rect, WHITE, false);
        }
    }
}

fn draw_displayed(c: &mut Canvas, textures: &Textures, db: &ItemDatabase, p: &Place) {
    let id = known(p.tile, 23).and_then(|bytes| word(bytes, 0)).map_or(0, item_id);
    if let Some(item) = db.records.get(usize::from(id)).filter(|_| id != 0) {
        if !crate::small_details::draw_item(c, textures, db, item, p.rect, WHITE, Some(p.now), false) {
            icon(c, textures, item, p.rect, WHITE, false);
        }
    }
}

// ---- Item suckers (action 111) and auto-action blocks (123, 124, 125) ----------------------

/// The +0xd0 ItemSucker record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Sucker {
    item: u32,
    count: i32,
    sucking: bool,
    planting: bool,
}
impl Sucker {
    fn read(bytes: &[u8], at: usize) -> Option<Self> {
        let flags = bytes.get(at + 8..at + 10)?;
        Some(Self {
            item: word(bytes, at)?,
            count: word(bytes, at + 4)? as i32,
            sucking: flags[0] != 0,
            planting: flags[1] != 0,
        })
    }
}

/// Extra 62: the record, then m_otherData, the capacity.
fn sucker(tile: &Tile) -> Option<(Sucker, i32)> {
    let bytes = known(tile, 62)?;
    Some((Sucker::read(bytes, 0)?, word(bytes, 10)? as i32))
}

/// `1404614ff`: frames after the item's own, drawn over the floating item in this order.
fn sucker_frames(id: u16, s: Sucker, capacity: i32, tick: u32) -> Vec<u32> {
    let small = matches!(id, 0x1b22 | 0x1b24);
    let even = tick & 1 == 0;
    let mut frames = vec![0];
    if s.item != 0 {
        frames.push(if s.planting { 2 + (tick & 3) } else { 1 });
        if s.sucking {
            frames.push(if small { 2 } else { 6 } + (tick & 3));
        }
    }
    if s.count != 0 && s.count > capacity.wrapping_sub(25) && even {
        frames.push(if small { 7 } else { 0xb });
    }
    if s.count == 0 && s.item != 0 && even {
        if small {
            frames.push(6);
        } else if s.planting {
            frames.push(0xa);
        }
    }
    frames
}

/// Extras 69, 70 and 71: fuel, last use, the item worked on and whether it is running.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct AutoAction {
    fuel: i32,
    item: u32,
    active: bool,
    /// m_ownerID, which 125 adds to `item` for the item it shows.
    add: u32,
    sucker: Sucker,
}

fn auto_action(tile: &Tile, action: u8) -> Option<AutoAction> {
    let TileExtra::Known { kind: 69..=71, bytes } = tile.extra.as_ref()? else { return None };
    let harvest_suck = action == 125;
    Some(AutoAction {
        fuel: word(bytes, 0)? as i32,
        item: word(bytes, 8)?,
        active: word(bytes, 12)? != 0,
        add: if harvest_suck { word(bytes, 26)? } else { 0 },
        sucker: if harvest_suck { Sucker::read(bytes, 16)? } else { Sucker::default() },
    })
}

/// GetMaxSuckerItemCount (5.63 `140663140`), by the block's own id.
fn max_sucked(id: u16) -> i32 {
    match id {
        0x1b22 | 0x1b24 => 1500,
        0x1b2a => 3000,
        _ => 5000,
    }
}

/// `140461c15`: frames after the item's own, in drawing order.
fn auto_frames(id: u16, action: u8, a: AutoAction, tick: u32) -> Vec<u32> {
    let even = tick & 1 == 0;
    let mut frames = vec![0];
    if a.item != 0 {
        frames.push(1 + if a.active { tick & 3 } else { 0 });
    }
    if action != 125 {
        if a.fuel == 0 {
            frames.push(5);
        }
        return frames;
    }
    let s = a.sucker;
    if a.fuel > 0 && a.active && s.item != 0 {
        frames.push(6 + (tick & 3));
    }
    if s.count != 0 && s.count >= max_sucked(id) - 25 && even {
        frames.push(0xb);
    }
    if s.count == 0 && s.item != 0 && even {
        frames.push(0xa);
    }
    if a.fuel == 0 {
        frames.push(0xc);
    }
    frames
}

/// Same table as `dropped_items::box_frame`.
fn box_frame(item: &ItemInfo) -> u32 {
    match item.action {
        3 => 6,
        8 => 5,
        18 | 22 | 23 | 28 => 1,
        19 => 3,
        20 => 8,
        _ => 0,
    }
}

/// WorldRenderer::DrawObject for one item centred at `at` (pixels from the tile's corner).
/// `bare` leaves out the box, tilts the item 10 degrees and draws it at 0.7 opacity.
#[allow(clippy::too_many_arguments)]
fn object(
    c: &mut Canvas,
    textures: &Textures,
    db: &ItemDatabase,
    p: &Place,
    id: u32,
    at: [f32; 2],
    scale: f32,
    colour: [u8; 4],
    bare: bool,
) {
    let Some(item) = db.records.get(id as usize).filter(|_| id != 0) else { return };
    let zoom = p.zoom();
    let centre = [p.rect.x + at[0] * zoom, p.rect.y + at[1] * zoom];
    let square = |edge: f32| {
        let edge = edge * scale * zoom;
        Rect { x: centre[0] - edge * 0.5, y: centre[1] - edge * 0.5, w: edge, h: edge }
    };
    if item.action == 19 && !matches!(id, 0x263 | 0x1167) {
        // draw_icon_tinted halves seeds, which are 16 px here.
        crate::tile_visuals::draw_icon_tinted(c, textures, item, square(32.), colour);
        return;
    }
    let Some((t, src)) = crate::tile_visuals::icon_source(textures, item) else { return };
    let dst = crate::tile_visuals::icon_destination(src, square(16.));
    if bare {
        let colour = [colour[0], colour[1], colour[2], (f32::from(colour[3]) * 0.7) as u8];
        c.blit_rotated(t, src, dst, colour, false, -10., centre);
        return;
    }
    if !crate::small_details::draw_item(c, textures, db, item, square(16.), colour, Some(p.now), false) {
        c.blit(t, src, dst, colour, false);
    }
    if !crate::dropped_items::dont_draw_frame(id) && !crate::small_details::boxless(item) {
        if let Some(t) = textures.get(crate::dropped_items::BOX_ASSET) {
            let src = Rect { x: box_frame(item) as f32 * 20., y: 0., w: 20., h: 20. };
            c.blit(t, src, square(20.), colour, false);
        }
    }
}

// ---- Art Canvas (item 3528, extra 35) ------------------------------------------------------

/// `1404657b8`: two layers from the rows below the canvas in the painted item's seed colours,
/// then the item itself with a shadow. The second value is each part's lowest detail.
fn draw_canvas(c: &mut Canvas, textures: &Textures, db: &ItemDatabase, p: &Place) {
    let id = known(p.tile, 35).and_then(|bytes| word(bytes, 0)).unwrap_or(0);
    if id == 0 {
        return;
    }
    if p.detail > 0.5 {
        if let Some(seed) = db.records.get((id / 2 * 2 + 1) as usize) {
            for (row, colour) in [(1, seed.seed_color), (2, seed.seed_overlay_color)] {
                let cell = [p.frame[0], p.frame[1] + row];
                p.cell(c, cell, crate::tile_visuals::item_color(colour), false);
            }
        }
    }
    if p.detail > 0.25 {
        object(c, textures, db, p, id, [18., 15.], 1., [0, 0, 0, 0x40], true);
    }
    object(c, textures, db, p, id, [16., 13.], 1., WHITE, true);
}

// ---- Entry points --------------------------------------------------------------------------

/// Items whose sheets these tiles need.
pub(crate) fn items(tile: &Tile, action: u8) -> Vec<u16> {
    let first = |kind| known(tile, kind).and_then(|bytes| word(bytes, 0)).unwrap_or(0);
    let mut ids = vec![
        mounted_fish(tile).unwrap_or(0),
        item_id(first(23)),
        item_id(first(35)),
    ];
    if action == 111 {
        ids.push(sucker(tile).map_or(0, |(s, _)| item_id(s.item)));
    }
    if let Some(a) = auto_action(tile, action) {
        ids.extend([a.item, u32::from(shown(a)), a.sucker.item].map(item_id));
    }
    ids.extend(caged_pet(tile));
    ids.retain(|id| *id != 0);
    ids
}

/// 125 shows m_otherData + m_ownerID, added as 16-bit numbers.
fn shown(a: AutoAction) -> u16 {
    (a.item as u16).wrapping_add(a.add as u16)
}

/// Tiles that replace the base sprite. Returns true when it drew the tile, in which case
/// neither the base sprite nor [`draw_over`] applies.
pub(crate) fn draw_instead(c: &mut Canvas, textures: &Textures, db: &ItemDatabase, p: &Place) -> bool {
    let id = p.item.id as u16;
    let bob = |item: u32| crate::dropped_items::bob(item as u16, p.now);
    let frames = match p.item.action {
        111 => {
            let Some((s, capacity)) = sucker(p.tile) else { return false };
            if s.item != 0 {
                object(c, textures, db, p, s.item, [16., 15. + bob(s.item)], 1., WHITE, false);
            }
            sucker_frames(id, s, capacity, p.tick())
        }
        action @ 123..=125 => {
            let Some(a) = auto_action(p.tile, action) else { return false };
            if a.item != 0 {
                let lift = bob(a.item);
                if action == 125 {
                    let y = (8. + lift) * 0.5;
                    object(c, textures, db, p, shown(a).into(), [12., 7. + y], 0.5, WHITE, false);
                    object(c, textures, db, p, a.sucker.item, [20., 11.5 + y], 0.5, WHITE, false);
                } else {
                    object(c, textures, db, p, a.item, [16., 15. + lift], 1., WHITE, false);
                }
            }
            auto_frames(id, action, a, p.tick())
        }
        _ => return false,
    };
    let base = [u32::from(p.item.texture_x), u32::from(p.item.texture_y)];
    for add in frames {
        p.cell(c, [base[0] + add, base[1]], p.tint, p.flipped);
    }
    true
}

/// `14045e1a6`: below half detail a Display Block draws its item first and then its next
/// frame, the glass, in place of the base sprite. Returns true when it drew the tile.
pub(crate) fn draw_behind_glass(c: &mut Canvas, textures: &Textures, db: &ItemDatabase, p: &Place) -> bool {
    if p.item.id != u32::from(DISPLAY_BLOCK) || p.detail >= 0.5 {
        return false;
    }
    draw_displayed(c, textures, db, p);
    p.cell(c, p.next_frame(1), p.tint, p.flipped);
    true
}

/// The Winterfest Dancefloor and its five colours share the pictures beside the first one.
pub(crate) const DANCEFLOOR: u16 = 5398;
pub(crate) fn dancefloor(item: u16) -> bool {
    item == DANCEFLOOR || (5470..=5478).contains(&item) && item % 2 == 0
}

/// Tiles that draw their own pictures in place of the usual one: cell, how far up in world
/// pixels, and whether paint colours it.
pub(crate) fn stacked(tile: &Tile, db: &ItemDatabase, index: usize, now: Duration) -> Option<Vec<([u32; 2], f32, bool)>> {
    let lit = crate::hazards::remaining_ms(tile, now) > 0;
    let id = tile.foreground;
    let item = db.records.get(usize::from(if dancefloor(id) { DANCEFLOOR } else { id }))?;
    let cell = |add: u32| [u32::from(item.texture_x) + add, u32::from(item.texture_y)];
    if dancefloor(id) {
        // `140460382`: dark glass, and a light while somebody steps on it. The first floor takes
        // another of the five colours every time its light goes out.
        let colour = if id == DANCEFLOOR {
            let seed = (index as u32).wrapping_mul(0x9e37_79b1) ^ tile.effect_timer.as_millis() as u32;
            Rand::seeded(seed).next() as u32 % 5
        } else {
            u32::from(id - 5470) / 2
        };
        let mut all = vec![(cell(6), 0., false)];
        all.extend(lit.then(|| (cell(1 + colour), 0., false)));
        return Some(all);
    }
    // `140460b9e`: the puppet of a Jack-in-the-Box jumps out.
    (id == 5364).then(|| {
        let mut all = vec![(cell(0), 0., true)];
        all.extend(lit.then(|| (cell(1), 30., true)));
        all
    })
}

/// The colour of a chemical in a Chemsynth Tank.
fn chemical(item: u32) -> u32 {
    match item {
        0x39c => 1,
        0x392 => 2,
        0x398 => 3,
        0x396 => 4,
        _ => 0,
    }
}

/// `14045e386`: what a Chemsynth Tank holds, behind its glass.
pub(crate) fn draw_behind(c: &mut Canvas, p: &Place) {
    if p.item.id != u32::from(CHEMSYNTH_TANK) {
        return;
    }
    if let Some(held) = known(p.tile, 53).and_then(|bytes| word(bytes, 0)).filter(|&item| item != 0) {
        p.cell(c, [7 + chemical(held), 9], p.tint, false);
    }
}

/// `140465669`: the label with the chemical a Chemsynth Tank has to hold.
fn draw_wanted(c: &mut Canvas, textures: &Textures, p: &Place) {
    let wanted = known(p.tile, 53).and_then(|bytes| word(bytes, 4)).filter(|&item| item != 0);
    let (Some(wanted), Some(sheet)) = (wanted.map(chemical), textures.get(CHEMICALS)) else { return };
    let (k, from) = (p.zoom(), [(wanted & 1) as f32 * 8., (wanted >> 1) as f32 * 4.]);
    let to = Rect { x: p.rect.x + 12. * k, y: p.rect.y + 27. * k, w: 8. * k, h: 4. * k };
    c.blit(sheet, Rect { x: from[0], y: from[1], w: 8., h: 4. }, to, WHITE, false);
}

/// Everything DrawTile adds after the base sprite, in its order.
pub(crate) fn draw_over(c: &mut Canvas, textures: &Textures, db: &ItemDatabase, p: &Place) {
    draw_chi(c, textures, db, p);
    if p.item.id == u32::from(ART_CANVAS) {
        draw_canvas(c, textures, db, p);
    }
    match p.item.action {
        87 => draw_mount(c, textures, db, p),
        66 => draw_forge(c, p),
        96 => draw_wanted(c, textures, p),
        _ => {}
    }
    if p.item.id == u32::from(DISPLAY_BLOCK) && p.detail >= 0.5 {
        draw_displayed(c, textures, db, p);
    }
    draw_caged(c, textures, db, p);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tile(kind: u8, bytes: Vec<u8>) -> Tile {
        Tile {
            foreground: 2,
            background: 0,
            parent: 0,
            flags: 0,
            extra: Some(TileExtra::Known { kind, bytes }),
            component: None,
            received_at: Duration::ZERO,
            damage: Default::default(),
            effect_timer: Duration::ZERO,
            popped_until: Duration::ZERO,
        }
    }
    fn named(name: &[u8]) -> Vec<u8> {
        let mut bytes = (name.len() as u16).to_le_bytes().to_vec();
        bytes.extend(name);
        bytes
    }
    fn words(values: &[u32]) -> Vec<u8> {
        values.iter().flat_map(|v| v.to_le_bytes()).collect()
    }

    #[test]
    fn a_battle_cage_shows_its_first_pet() {
        let cage = |body: &[u8]| {
            let mut t = tile(36, vec![]);
            (t.foreground, t.component) = (3548, Some(body.to_vec()));
            t
        };
        // {"pet": [3000, 2, 3]}
        let full = [0xa1, 0x63, b'p', b'e', b't', 0x83, 0x19, 0x0b, 0xb8, 2, 3];
        assert_eq!(caged_pet(&cage(&full)), Some(3000));
        assert_eq!(items(&cage(&full), 0), [3000]);
        assert_eq!(caged_pet(&cage(&[0xa1, 0x63, b'p', b'e', b't', 0x83, 0, 0, 0])), None);
        assert_eq!(caged_pet(&cage(&[0xa0])), None);
        let mut other = cage(&full);
        other.foreground = 2;
        assert_eq!(caged_pet(&other), None);
    }

    #[test]
    fn crystal_names_mix_their_colours() {
        for (name, colour) in [
            (&b"1"[..], [255, 0, 0, 255]),
            (b"2", [0, 255, 0, 255]),
            (b"3", [0, 0, 255, 255]),
            // White alone has full value; black alone a tenth of it.
            (b"4", [255, 255, 255, 255]),
            (b"5", [25, 25, 25, 255]),
            // Red then halfway to green is yellow; blue is then exactly opposite, so the hue
            // goes down through red and ends at 330.
            (b"12", [255, 255, 0, 255]),
            (b"21", [255, 255, 0, 255]),
            (b"123", [255, 0, 127, 255]),
            // Red and blue meet at 300 by the short way round.
            (b"13", [255, 0, 255, 255]),
            (b"", [255, 0, 0, 255]),
            (b"16", [0, 0, 0, 128]),
        ] {
            assert_eq!(crystal_color(name), colour, "{}", String::from_utf8_lossy(name));
        }
        // White halves the saturation, and the colour pass brings it halfway back.
        assert_eq!(crystal_color(b"14"), [255, 63, 63, 255]);
    }

    #[test]
    fn paint_wins_over_the_crystal_and_the_flag_only_changes_its_shadow() {
        let mut t = tile(20, named(b"1"));
        assert_eq!(crystal_tint(&t), Some([255, 0, 0, 255]));
        assert_eq!(crystal_shadow_tint(&t), None);
        t.flags = 0x200;
        assert_eq!(crystal_tint(&t), Some([255, 0, 0, 255]));
        assert_eq!(crystal_shadow_tint(&t), Some([255, 255, 255, 128]));
        t.flags = 0x4000;
        assert_eq!(crystal_tint(&t), crate::tile_visuals::paint_color(0x4000));
        assert_eq!(crystal_tint(&tile(21, named(b"1"))), None);
        assert_eq!((0..6).map(chi_column).collect::<Vec<_>>(), [10, 12, 13, 14, 15, 10]);
    }

    #[test]
    fn mounts_read_the_fish_and_raise_crabs() {
        let mut bytes = named(b"Bob");
        bytes.extend(words(&[0xd7a]));
        bytes.push(9);
        assert_eq!(mounted_fish(&tile(47, bytes)), Some(0xd7a));
        assert_eq!(mount_offset(0xd7a), [0., -0.27 * 32.]);
        assert_eq!(mount_offset(0xd7c), [-0.05 * 32., -0.15 * 32.]);
        assert_eq!(mount_offset(0xd84), [0., -0.1 * 32.]);
        assert_eq!(mount_offset(3000), [0., 0.]);
    }

    #[test]
    fn the_forge_glows_with_its_growth() {
        assert_eq!([0, 3, 4, 500, 1000, 5000].map(forge_alpha), [0, 0, 1, 127, 255, 255]);
        let mut rand = Rand::seeded(1);
        assert_eq!(forge_glow(3, false, &mut rand), None);
        let rolls: Vec<_> = (0..200).map(|_| forge_glow(1000, false, &mut rand).unwrap()).collect();
        assert!(rolls.iter().all(|(alpha, _)| (127..255).contains(alpha)));
        assert!(rolls.iter().any(|(_, flipped)| *flipped) && rolls.iter().any(|(_, flipped)| !flipped));
    }

    #[test]
    fn sucker_frames_follow_the_state() {
        let s = |item, count, sucking, planting| Sucker { item, count, sucking, planting };
        assert_eq!(sucker_frames(5638, s(0, 0, true, true), 5000, 0), [0]);
        assert_eq!(sucker_frames(5638, s(2, 10, false, false), 5000, 1), [0, 1]);
        assert_eq!(sucker_frames(5638, s(2, 10, true, true), 5000, 3), [0, 5, 9]);
        assert_eq!(sucker_frames(0x1b22, s(2, 10, true, false), 1500, 3), [0, 1, 5]);
        // Full lamp: more than 25 below capacity stays dark, and odd ticks are off.
        assert_eq!(sucker_frames(5638, s(2, 4975, false, false), 5000, 0), [0, 1]);
        assert_eq!(sucker_frames(5638, s(2, 4976, false, false), 5000, 0), [0, 1, 0xb]);
        assert_eq!(sucker_frames(5638, s(2, 4976, false, false), 5000, 1), [0, 1]);
        assert_eq!(sucker_frames(0x1b24, s(2, 1500, false, false), 1500, 0), [0, 1, 7]);
        // Empty lamp: the big one needs planting on.
        assert_eq!(sucker_frames(5638, s(2, 0, false, false), 5000, 0), [0, 1]);
        assert_eq!(sucker_frames(5638, s(2, 0, false, true), 5000, 0), [0, 2, 0xa]);
        assert_eq!(sucker_frames(0x1b22, s(2, 0, false, false), 1500, 0), [0, 1, 6]);
    }

    #[test]
    fn auto_action_frames_follow_the_state() {
        let idle = AutoAction { fuel: 5, item: 2, ..Default::default() };
        assert_eq!(auto_frames(1, 123, idle, 3), [0, 1]);
        assert_eq!(auto_frames(1, 124, AutoAction { active: true, ..idle }, 3), [0, 4]);
        assert_eq!(auto_frames(1, 123, AutoAction { fuel: 0, ..idle }, 3), [0, 1, 5]);
        assert_eq!(auto_frames(1, 123, AutoAction::default(), 3), [0, 5]);
        let running = AutoAction {
            active: true,
            sucker: Sucker { item: 3, count: 4975, ..Default::default() },
            ..idle
        };
        assert_eq!(auto_frames(1, 125, running, 2), [0, 3, 8, 0xb]);
        let empty = AutoAction { fuel: 0, sucker: Sucker { item: 3, ..Default::default() }, ..running };
        assert_eq!(auto_frames(1, 125, empty, 2), [0, 3, 0xa, 0xc]);
        assert_eq!([0x1b22, 0x1b24, 0x1b2a, 5638].map(max_sucked), [1500, 1500, 3000, 5000]);
    }

    #[test]
    fn extras_decode_and_short_ones_are_ignored() {
        let mut bytes = words(&[2, 40]);
        bytes.extend([1, 0]);
        bytes.extend(words(&[5000]));
        let read = Sucker { item: 2, count: 40, sucking: true, planting: false };
        assert_eq!(sucker(&tile(62, bytes.clone())), Some((read, 5000)));
        assert_eq!(items(&tile(62, bytes.clone()), 111), [2]);
        let mut auto = words(&[7, 0, 10, 1]);
        assert_eq!(items(&tile(69, auto.clone()), 123), [10, 10]);
        auto.extend(&bytes[..10]);
        auto.extend(words(&[1, 0]));
        let harvest = tile(71, auto.clone());
        let a = auto_action(&harvest, 125).unwrap();
        assert_eq!((a.fuel, a.item, a.active, a.add, a.sucker), (7, 10, true, 1, read));
        assert_eq!(shown(a), 11);
        assert_eq!(items(&harvest, 125), [10, 11, 2]);
        for cut in 0..bytes.len() {
            assert_eq!(sucker(&tile(62, bytes[..cut].to_vec())), None);
        }
        for cut in 0..30 {
            assert_eq!(auto_action(&tile(71, auto[..cut].to_vec()), 125), None);
        }
        // A name length past the end, and a mount cut inside its item.
        assert_eq!(crystal_tint(&tile(20, vec![9, 0, b'1'])), None);
        assert_eq!(crystal_tint(&tile(20, vec![1])), None);
        assert_eq!(mounted_fish(&tile(47, vec![1, 0, b'a', 5, 0])), None);
        assert!(items(&tile(23, vec![2, 0]), 61).is_empty());
    }

    #[test]
    fn frames_wrap_at_the_sheet_edge() {
        assert_eq!(offset_frame([31, 2], 1, 32), [0, 3]);
        assert_eq!(offset_frame([4, 2], 1, 32), [5, 2]);
        assert_eq!(offset_frame([0, 0], 1, 0), [0, 1]);
    }

    /// Every kind of tile that shows contents, drawn with the installed game's art (read only)
    /// for looking at: `target/tile-contents.png`.
    #[test]
    #[ignore = "writes a picture from the installed game's art"]
    fn picture_of_tiles_with_contents() {
        let root = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("Growtopia");
        let db = ItemDatabase::parse_offline(&std::fs::read(root.join("cache/items.dat")).unwrap()).unwrap();
        let res = crate::render::Resources::load(&root).unwrap();
        let (mut w, _, _) = crate::avatar::tests::scene();
        (w.width, w.height) = (20, 12);
        let mut empty = w.tiles[0].clone();
        empty.foreground = 0;
        w.tiles = vec![empty; 240];
        for i in 0..20 {
            w.tiles[220 + i].foreground = 2;
        }
        let first = |action: u8| db.records.iter().find(|i| i.action == action).unwrap().id as u16;
        let mut put = |x: usize, y: usize, id: u16, kind: u8, bytes: Vec<u8>| {
            let t = &mut w.tiles[y * 20 + x];
            t.foreground = id;
            t.extra = Some(TileExtra::Known { kind, bytes });
        };
        // Mannequins: bare in the top row, dressed below.
        let dressed: [u16; 9] = std::array::from_fn(|slot| {
            let wearable = |i: &&ItemInfo| i.action == 20 && usize::from(i.clothing_type) == slot;
            if slot == 5 { 0 } else { db.records.iter().find(wearable).map_or(0, |i| i.id as u16) }
        });
        let look = |clothes: [u16; 9]| {
            let mut bytes = named(b"");
            bytes.push(0);
            bytes.extend(words(&[0xffff_ffff]));
            bytes.extend(clothes.iter().flat_map(|id| id.to_le_bytes()));
            bytes
        };
        for (i, id) in [1420, 6214, 13000, 10072, 10074, 9202, 13602, 15498, 15820].into_iter().enumerate() {
            put(1 + 2 * i, 1, id, 14, look([0; 9]));
            put(1 + 2 * i, 3, id, 14, look(dressed));
        }
        for (i, emotion) in [1u32, 3, 10].into_iter().enumerate() {
            let mut bytes = named(b"");
            bytes.extend(words(&[emotion, 0, 0, 0xb48a_78ff]));
            bytes.extend([0; 10]);
            put(1 + 2 * i, 5, first(88), 48, bytes);
        }
        for (i, name) in [&b"1"[..], b"2", b"3", b"4", b"5", b"12345"].into_iter().enumerate() {
            put(7 + i, 5, first(56), 20, named(name));
        }
        for (i, fish) in [3000, 0xd7a].into_iter().enumerate() {
            let mut bytes = named(b"");
            bytes.extend(words(&[fish]));
            bytes.push(0);
            put(14 + i, 5, first(87), 47, bytes);
        }
        put(16, 5, first(66), 27, words(&[1000]));
        put(17, 5, DISPLAY_BLOCK, 23, words(&[2]));
        let mut bytes = words(&[2, 100]);
        bytes.extend([1, 0]);
        bytes.extend(words(&[5000]));
        put(18, 5, first(111), 62, bytes);
        // A 3x3 tank with three fish, and a Fishgotchi.
        let mut bytes = vec![0x10];
        bytes.extend(words(&[6, 3000, 15, 3026, 40, 3034, 120]));
        put(3, 8, 3002, 25, bytes);
        for y in 7..10 {
            for x in 2..5 {
                w.tiles[y * 20 + x].background = 3004;
            }
        }
        let mut renderer = crate::world_view::WorldRenderer::default();
        renderer.load(&w, &db, &root, &root.join("cache")).unwrap();
        for _ in 0..60 {
            renderer.fish.advance(1. / 60., &w, &db);
        }
        let mut players = crate::avatar::Players::default();
        players.zoom = 2.;
        let mut hud = crate::world_hud::Hud::default();
        hud.inventory_y = 900.;
        hud.console_open = false;
        let mut c = Canvas::new(1280, 768);
        renderer.draw_with_hud(&mut c, &res, &w, &db, &players, &Default::default(), &hud, &[]);
        c.write_png(std::path::Path::new("target/tile-contents.png")).unwrap();
    }

    #[test]
    fn dancefloors_and_jacks_draw_their_own_pictures() {
        let mut db = crate::hazards::tests::database(6000);
        (db.records[5398].texture_x, db.records[5398].texture_y) = (6, 14);
        (db.records[5364].texture_x, db.records[5364].texture_y) = (14, 6);
        let mut t = tile(0, vec![]);
        let get = |t: &Tile| stacked(t, &db, 7, Duration::from_secs(1));
        assert_eq!(get(&t), None);
        for (id, lit) in [(5470, 7), (5472, 8), (5474, 9), (5476, 10), (5478, 11)] {
            t.foreground = id;
            t.effect_timer = Duration::ZERO;
            assert_eq!(get(&t), Some(vec![([12, 14], 0., false)]));
            t.effect_timer = Duration::from_secs(2);
            assert_eq!(get(&t), Some(vec![([12, 14], 0., false), ([lit, 14], 0., false)]));
        }
        // The first floor changes its colour from one light to the next.
        t.foreground = DANCEFLOOR;
        let mut seen = std::collections::HashSet::new();
        for ms in 0..60 {
            t.effect_timer = Duration::from_millis(2000 + ms * 250);
            seen.insert(get(&t).unwrap()[1].0[0]);
        }
        assert_eq!(seen, (7..12).collect());
        t.foreground = 5364;
        assert_eq!(get(&t), Some(vec![([14, 6], 0., true), ([15, 6], 30., true)]));
        t.effect_timer = Duration::ZERO;
        assert_eq!(get(&t), Some(vec![([14, 6], 0., true)]));
        assert!(!dancefloor(5471) && !dancefloor(5480));
        assert_eq!([0x392, 0x394, 0x396, 0x398, 0x39c].map(chemical), [2, 0, 4, 3, 1]);
    }
}
