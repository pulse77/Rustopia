//! Windows 2.994 connected tile frames. Provenance: docs/research/tile-connections.md.
use crate::{
    items::{ItemDatabase, ItemInfo},
    world::{Tile, World},
};

/// Native packed color has alpha in the low byte, then red, green, blue.
pub fn item_color(color: u32) -> [u8; 4] {
    [
        (color >> 8) as u8,
        (color >> 16) as u8,
        (color >> 24) as u8,
        color as u8,
    ]
}
/// Paint from tile flags 0x2000 (red), 0x4000 (green) and 0x8000 (blue): 5.63 `140696d10`.
/// A set bit gives its channel 0xff and a clear bit 0x3c; all three together give charcoal.
/// DrawTile (5.63 `14045de50`) uses it for both layers when no explicit color is passed.
pub fn paint_color(flags: u16) -> Option<[u8; 4]> {
    if flags & 0xe000 == 0 {
        return None;
    }
    if flags & 0xe000 == 0xe000 {
        return Some([0x3c, 0x3c, 0x3c, 0xff]);
    }
    let channel = |bit: u16| if flags & bit != 0 { 0xff } else { 0x3c };
    Some([channel(0x2000), channel(0x4000), channel(0x8000), 0xff])
}

/// Item flag 0x40: DrawTile (5.63 `14045dd6b`) returns early when it is asked for a
/// translucent tint, which only the shadow pass does, so these items cast no shadow.
pub fn casts_shadow(item: &ItemInfo) -> bool {
    item.flags & 0x40 == 0
}

/// Windows140234710: seeds use two16px layers, not their block texture.
pub fn draw_icon(
    c: &mut crate::render::Canvas,
    textures: &std::collections::HashMap<String, crate::assets::TextureData>,
    item: &ItemInfo,
    r: crate::render::Rect,
) {
    draw_icon_alpha(c, textures, item, r, 1.);
}

/// The flying seed renderer supplies a fading alpha to the same native item draw helper.
pub fn draw_icon_alpha(
    c: &mut crate::render::Canvas,
    textures: &std::collections::HashMap<String, crate::assets::TextureData>,
    item: &ItemInfo,
    r: crate::render::Rect,
    opacity: f32,
) {
    draw_icon_tinted(c, textures, item, r, [255, 255, 255, (255. * opacity) as u8]);
}

/// RenderGUIItem with a colour: the tint multiplies every layer (seed colours included).
pub fn draw_icon_tinted(
    c: &mut crate::render::Canvas,
    textures: &std::collections::HashMap<String, crate::assets::TextureData>,
    item: &ItemInfo,
    r: crate::render::Rect,
    colour: [u8; 4],
) {
    use crate::render::Rect;
    let mul = |a: [u8; 4]| -> [u8; 4] {
        std::array::from_fn(|k| (u16::from(a[k]) * u16::from(colour[k]) / 255) as u8)
    };
    let opacity = 1.;
    if item.action == 19 && !matches!(item.id, 0x263 | 0x1167) {
        if let Some(t) = textures.get("game/seed.rttex") {
            let dst = Rect {
                x: r.x + r.w * 0.25,
                y: r.y + r.h * 0.25,
                w: r.w * 0.5,
                h: r.h * 0.5,
            };
            for (column, row, color, alpha) in [
                (item.seed_base, 0, item.seed_color, 1.),
                (item.seed_overlay, 1, item.seed_overlay_color, 0.6),
            ] {
                let mut tint = item_color(color);
                tint[3] = (tint[3] as f32 * alpha * opacity) as u8;
                let tint = mul(tint);
                c.blit(
                    t,
                    Rect {
                        x: column as f32 * 16.,
                        y: row as f32 * 16.,
                        w: 16.,
                        h: 16.,
                    },
                    dst,
                    tint,
                    false,
                );
            }
        }
    } else {
        if let Some((t, src)) = icon_source(textures, item) {
            c.blit(t, src, icon_destination(src, r), colour, false);
        }
    }
}

/// `game/<stem>_icon.<ext>` for an item sheet name, as 5.63 LoadTileSheetByIDIcon (`14044df30`)
/// builds it: `"game/" + basename + "_icon" + "." + ext`. `None` without an extension.
pub fn icon_texture_path(texture: &str) -> Option<String> {
    let (stem, ext) = texture.rsplit_once('.')?;
    (!stem.is_empty()).then(|| format!("game/{stem}_icon.{ext}"))
}

/// Frame size of an item's main sheet (5.63 LoadTileSheetByID `14044dbf0`): 64x64 for items
/// 5020 and 8306, 64x32 for LONG_HAND_ITEM64x32 (flags2 0x10000), otherwise 32x32.
pub fn main_frame_size(item: &ItemInfo) -> [f32; 2] {
    if matches!(item.id, 5020 | 8306) {
        [64., 64.]
    } else if item.extension_v9.is_some_and(|v9| v9[0] & 0x10000 != 0) {
        [64., 32.]
    } else {
        [32., 32.]
    }
}

/// The sheet and source cell every item icon is drawn from: RenderGUIItem (5.63 `140438d62`)
/// and WorldRenderer::DrawObject (5.63 `14045aa0d`) call `GetTileSheetByID(id, icon=true)`.
/// That is `<stem>_icon.<ext>` with 32x32 frames when the file exists, else the main sheet
/// with its own frame size. Held items, worn clothes and placed tiles use the main sheet.
pub fn icon_source<'a>(
    textures: &'a std::collections::HashMap<String, crate::assets::TextureData>,
    item: &ItemInfo,
) -> Option<(&'a crate::assets::TextureData, crate::render::Rect)> {
    let name = std::str::from_utf8(&item.texture).ok()?;
    let [x, y] = icon_frame(item).map(|v| v as f32);
    if let Some(t) = icon_texture_path(name).and_then(|path| textures.get(&path)) {
        let src = crate::render::Rect { x: x * 32., y: y * 32., w: 32., h: 32. };
        return Some((t, src));
    }
    let t = textures.get(&format!("game/{name}"))?;
    let [w, h] = main_frame_size(item);
    Some((t, crate::render::Rect { x: x * w, y: y * h, w, h }))
}

/// A 32x32 icon fills `r`. A larger fallback frame (a long item without an `_icon` sheet) keeps
/// its proportions about the centre of `r`; the native alignment of that case is unverified.
pub fn icon_destination(src: crate::render::Rect, r: crate::render::Rect) -> crate::render::Rect {
    let (w, h) = (r.w * src.w / 32., r.h * src.h / 32.);
    crate::render::Rect { x: r.x + (r.w - w) * 0.5, y: r.y + (r.h - h) * 0.5, w, h }
}

/// Tile `+0x56` as 5.63 Tile::SetPos (`1406943d0`) stores it: the u16 tile index y*width+x.
pub(crate) fn tile_seed(index: usize) -> u32 {
    u32::from(index as u16)
}

/// Texture type 6 picks one of four columns from the tile index (PickVisualOnTheFly
/// `14046f970`: `(seed * -0xbc03 - 0x1613d) >> 16 & 3`).
fn random_variant(index: usize) -> u32 {
    (tile_seed(index).wrapping_mul(0xbc03u32.wrapping_neg()).wrapping_sub(0x1613d) >> 16) & 3
}

/// Visual effect 40/41 tilt in degrees (DrawTile `14045da90`): an LCG step of the tile index,
/// `((seed * 0x343fd + 0x269ec3) >> 16 & 0x7fff) % 10 - 5`.
pub(crate) fn random_tilt(index: usize) -> f32 {
    (((tile_seed(index).wrapping_mul(0x343fd).wrapping_add(0x269ec3) >> 16) & 0x7fff) % 10) as f32
        - 5.
}

/// Visual effect 25 colour (DrawTile `14045da90`, `14046c1a0` HSV→RGB, s = v = 1). The hue is
/// x*5 + y*8 + the renderer hue clock (`+0x3678`, OnUpdate `14046ef10`: +20 degrees a second).
pub(crate) fn rainbow_color(x: u32, y: u32, clock: std::time::Duration) -> [u8; 4] {
    let hue = ((x * 5) as f32 + (clock.as_secs_f32() * 20.) % 360. + (y * 8) as f32) % 360.;
    let sector = (hue / 60.) as u32;
    let f = hue / 60. - sector as f32;
    let (p, q, t) = (0., 1. - f, f);
    // `14046c1a0` returns standard (r, g, b); DrawTile packs them as b<<24|g<<16|r<<8|0xff,
    // which `item_color` reads back as the same (r, g, b).
    let (r, g, b) = match sector {
        0 => (1., t, p),
        1 => (q, 1., p),
        2 => (p, 1., t),
        3 => (p, q, 1.),
        4 => (t, p, 1.),
        _ => (1., p, q),
    };
    let byte = |v: f32| (v * 255.) as u8;
    [byte(r), byte(g), byte(b), 255]
}

/// A gem drop shows its value (GemsToIconFrame, 5.63 14067c9a0; values at 141b177d0).
pub fn gem_icon(item: &ItemInfo, count: i32) -> ItemInfo {
    let value = [1, 5, 10, 50, 100].iter().position(|&v| v == count).unwrap_or(0);
    ItemInfo { texture_x: 22 + value as u8, texture_y: 1, texture_type: 1, ..item.clone() }
}

/// Icon frame: GetFramesFromItemInfo (5.43 `140aa3670`, inlined in 5.63 RenderGUIItem
/// `1404383a0` and DrawObject) plus RenderGUIItem's offhand rule. Storage 1/6 -> (x, y);
/// 2/5 -> (x+4, y+1); 3/7/8/9/10 -> (x+3, y); 4 -> (x+4, y); any other storage -> (0, 0).
/// Clothes (action 20) worn as shoes (body part 3) double y (5.63 `1404385e4`); visual
/// effect 30 (OFFHAND) or item 3200 (0xc80) move one cell right (5.63 `140438eb6`).
pub fn icon_frame(item: &ItemInfo) -> [u32; 2] {
    let [x, y] = [item.texture_x as u32, item.texture_y as u32];
    let [mut x, mut y] = match item.texture_type {
        1 | 6 => [x, y],
        2 | 5 => [x + 4, y + 1],
        3 | 7 | 8 | 9 | 10 => [x + 3, y],
        4 => [x + 4, y],
        _ => [0, 0],
    };
    if item.action == 20 && item.clothing_type == 3 {
        y *= 2;
    }
    if item.visual_effect == 30 || item.id == 3200 {
        x += 1;
    }
    [x, y]
}

fn tile_at(world: &World, x: i32, y: i32) -> Option<&Tile> {
    if x < 0 || y < 0 || x >= world.width as i32 || y >= world.height as i32 {
        return None;
    }
    world
        .tiles
        .get(y as usize * world.width as usize + x as usize)
}

/// Native IsThis (2.994 1402a2a98, 5.63 `1406c3190`); direction 0=ordinary, 1=below, 2=above.
fn connects(
    world: &World,
    db: &ItemDatabase,
    x: i32,
    y: i32,
    id: u16,
    background: bool,
    direction: u8,
    flip: Option<bool>,
) -> bool {
    let Some(tile) = tile_at(world, x, y) else {
        return true;
    };
    let other = if background {
        tile.background
    } else {
        tile.foreground
    };
    // Native boundary/flag behavior; a nonempty flagged block joins any neighbor.
    if other != 0 && (background || other & 1 == 0) && tile.flags & 0x800 != 0 {
        return true;
    }
    if let Some(flip) = flip {
        return other == id && (tile.flags & 0x20 != 0) == flip;
    }
    if background {
        // IsThisBG (5.63 `1406c3620`): a willow's branches and the sides of two houses.
        let joins = match id {
            0x22e2 => direction == 0 && other == 0x22e0,
            0x4aa => other == 0x27d4 || direction == 2 && other == 0x27d6,
            0xde4 => other == 0x24ae,
            _ => false,
        };
        return joins || other == id;
    }
    let special = match id {
        0xdec => {
            (match direction {
                0 => other == 0xdf4 || other == 0xe02,
                1 => other == 0xdee || other == 0xdf2,
                _ => other == 0xdee || other == 0xdf0,
            }) || (0xdfc..=0xe00).contains(&other)
        }
        0xdee if direction == 2 => other == 0xdf4,
        0xe08 => {
            db.records
                .get(other as usize)
                .is_some_and(|i| matches!(i.action, 0x45..=0x47))
                || matches!(other, 0xcd6 | 0xdaa | 0xe08 | 0xe8c | 0xebc | 0xeba)
        }
        0x1062 => other == 0x1064 || (other == 0x106e && direction != 2),
        0x106a => other == 0x106e && direction == 0,
        8 | 0x1ccc => other == 0xeb0,
        0xeb0 => matches!(other, 8 | 0x1ccc),
        0x125e => other == 0x126e,
        2 => other == 0x13a8,
        0x16c6 | 0x16c8 if direction != 0 => (0x16ca..=0x172c).contains(&other),
        0x1ea6 => other == 0x1eac,
        // Pairs added after 2.994, read from 5.63 WorldTileMap::IsThis `1406c3190`.
        0x3f4e => other == 0x3f50,
        0x3f50 => other == 0x3f4e,
        0x3a3c => other == 0x3a3e,
        0x3a3e => other == 0x3a3c,
        0x22e6 if direction == 2 => other == 0x22e4,
        0x245c if direction == 2 => other == 0x245a,
        0x2098 if direction == 2 => other == 0x2342,
        0x24a4 | 0x24a8 | 0x24aa => matches!(other, 0x24a4 | 0x24a8 | 0x24aa),
        0x2964 => other == 0x29a8,
        _ => false,
    };
    special || other == id
}

/// E, SE, S, SW, W, NW, N, NE; Windows 1402a2228.
pub const WATER: u16 = 0x400;
/// Burning tiles hurt on contact, whatever their foreground.
pub const FIRE: u16 = 0x1000;

pub fn water_frame(world: &World, x: i32, y: i32) -> u16 {
    flag_frame(world, x, y, WATER)
}

/// 5.43 WorldTileMap::ChooseVisual_Flag 140d19560 (WTM.c:700): the 8-neighbour atlas cell of
/// a tile flag, used by DrawWater for water (0x400) and fire (0x1000). Cells outside the map
/// count as set only for water. DrawWater uses the flag atlas even on tiles with no foreground.
pub fn flag_frame(world: &World, x: i32, y: i32, flag: u16) -> u16 {
    let neighbors = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];
    smart_edge(neighbors.map(|(dx, dy)| match tile_at(world, x + dx, y + dy) {
        Some(tile) => tile.flags & flag != 0,
        None => flag == WATER,
    }))
}

fn smart_edge(n: [bool; 8]) -> u16 {
    let [e, se, s, sw, w, nw, north, ne] = n;
    let card = e as u8 | (s as u8) << 1 | (w as u8) << 2 | (north as u8) << 3;
    match card {
        15 => [
            27, 26, 25, 17, 23, 22, 20, 14, 24, 19, 21, 13, 18, 15, 16, 0,
        ][se as usize | (sw as usize) << 1 | (nw as usize) << 2 | (ne as usize) << 3],
        // 5.43 ChooseVisual_Flag: no SE gives 39 - SW, SE alone 37 (mirrors the N row 40..42).
        7 => [39, 37, 38, 1][se as usize | (sw as usize) << 1],
        13 => [42, 41, 40, 2][nw as usize | (ne as usize) << 1],
        11 => [33, 31, 32, 3][se as usize | (ne as usize) << 1],
        14 => [36, 34, 35, 4][sw as usize | (nw as usize) << 1],
        3 => {
            if se {
                5
            } else {
                45
            }
        }
        6 => {
            if sw {
                6
            } else {
                46
            }
        }
        9 => {
            if ne {
                7
            } else {
                43
            }
        }
        12 => {
            if nw {
                8
            } else {
                44
            }
        }
        10 => 9,
        2 => 10,
        8 => 11,
        0 => 12,
        5 => 28,
        1 => 29,
        4 => 30,
        _ => unreachable!(),
    }
}
fn strip(first: bool, second: bool) -> u16 {
    match (first, second) {
        (true, false) => 0,
        (true, true) => 1,
        (false, true) => 2,
        (false, false) => 3,
    }
}

/// Windows DrawTile 1402aed48 checks ItemInfo+0x72 before applying orientation.
pub fn mirrored(world: &World, db: &ItemDatabase, index: usize) -> bool {
    let tile = &world.tiles[index];
    let item = &db.records[tile.foreground as usize];
    // 5.63 PickVisualOnTheFly (14046f970) rewrites the flip bit of action 145 and of
    // Adventure Rope Piton 4700 from the left neighbour on every draw; DrawTile then
    // mirrors flag bit 0, action 145 and 4700 when the bit is set.
    if item.action == 145 || item.id == 0x125c {
        return climbing_sides(world, db, index)[0];
    }
    tile.flags & 0x20 != 0 && item.flags & 1 != 0
}

/// Compute from current map each draw; no stale adjacency cache after tile updates.
pub fn timed_world_frame(
    world: &World,
    db: &ItemDatabase,
    index: usize,
    background: bool,
    now: std::time::Duration,
) -> [u32; 2] {
    let mut frame = world_frame(world, db, index, background);
    let tile = &world.tiles[index];
    if background {
        let item = &db.records[tile.background as usize];
        if item.action == 22 && (now < tile.popped_until || tile.flags & crate::hazards::TRODDEN != 0) {
            // Zen Garden names its footprint cell directly; the others have it next to them.
            if item.texture_type == 5 {
                let mut frame = [item.audio_volume, 0];
                effect_pass(item, tile.flags & 0x40 != 0, now.as_millis() as u32, false, &mut frame);
                return frame;
            }
            frame[0] += 1;
        }
        if tile.flags & 0x100 != 0 {
            // 5.62 140a65df4: cave and stone walls have a second look, and lit Art Walls animate.
            frame[0] += item.second_look
                + match item.id {
                    3556 => 0x20,
                    7458 | 9382 | 9722 | 9724 => 0x40,
                    _ => 0,
                };
            if item.action == 23 {
                frame[0] += 2 - (now.as_millis() as u32).checked_div(item.audio_volume).unwrap_or(0) % 2;
            }
        }
        // Kaleidoscopic Wallpaper, 5.63 DrawTile `140463a84`.
        if item.id == 5272 {
            frame[0] += now.as_millis() as u32 / 300 % 10;
        }
        // Field Grass alternates in pairs of columns.
        if item.id == 6668 {
            frame[0] += (index as u32 % world.width >> 1) & 1;
        }
        // 5.43 PickVisualOnTheFly 140ad8700: the background branch also falls through to the
        // shared effect pass at LAB_140ad9739 (WR.c:12761), with the background item.
        effect_pass(item, tile.flags & 0x40 != 0, now.as_millis() as u32, false, &mut frame);
        return frame;
    }
    let item = &db.records[tile.foreground as usize];
    // Timer-driven hazards: the cell comes from the tile's own effect deadline,
    // never from tile flags, and replaces the catalog cell.
    if let Some(frame) = crate::hazards::timed_frame(tile, now) {
        return frame;
    }
    let active = tile.flags & 0x40 != 0;
    let ms = now.as_millis() as u32;
    // Windows 2.994 1402bd8e4, 5.62 140a64df8. ItemInfo+0x10c doubles as a frame interval.
    let step = ms.checked_div(item.audio_volume).unwrap_or(0);
    let phase = step & 1;
    let blink = |interval: u32| (ms / interval) & 1;
    let timer = crate::hazards::remaining_ms(tile, now);
    // Tall and wide families keep their second state on the next row.
    let next = usize::from(matches!(item.texture_type, 3 | 7 | 10));
    let listed = if active { &item.on_frames } else { &item.off_frames };
    let listed = (item.texture_type == 1 && !listed.is_empty() && (active || item.action == 122))
        .then(|| listed[step as usize % listed.len()]);
    frame = listed.unwrap_or(frame);
    frame[0] += switched_look(tile, item.id) + if active { item.second_look } else { 0 };
    // 5.43 PickVisualOnTheFly 140ad8700: item 13014 (0x32b6) shows its next cell, the open
    // look, while there is no respawn timeout (it is passable then; see World::solid_for).
    frame[0] += u32::from(item.id == 13014 && !world.respawn_timeout);
    // The local player's adventure (5.43 PickVisualOnTheFly): the lit brazier flickers, the
    // pedestal holds the idol, the piton its rope, and each gate opens unless its flag shuts it.
    let adventure = &world.adventure;
    let gate = |progress: bool| u32::from(progress && !active);
    frame[0] += match item.id {
        4704 if adventure.brazier => 1 + (ms / 100 & 1),
        4708 => u32::from(adventure.idol),
        4706 => gate(adventure.brazier),
        4710 => gate(adventure.idol),
        4744 => gate(adventure.tomb_gates),
        _ => 0,
    };
    frame[1] += u32::from(item.id == 4700 && adventure.has_item(world, 1694));
    // Steam Organ (3282) while its note sounds.
    frame[0] += u32::from(item.id == 3282 && timer > 0);
    match item.action {
        12 if active && item.id == 4380 => {
            frame[0] += match ms % 800 {
                75..=174 => 3,
                250.. => 1,
                _ => 2,
            };
        }
        12 | 27 if active && item.audio_volume != 0 => frame[0] += 2 - phase,
        122 if active && listed.is_none() => frame[0] += 2 - phase,
        21 => frame[0] += phase,
        31 | 32 | 39 if active && !matches!(item.id, 0x1262 | 0x1266 | 0x1288) => {
            frame[next] += 1;
            if item.visual_effect == 4 {
                frame[0] += phase;
            }
        }
        // The puppet of a Jack-in-the-Box jumps over its box instead (`tile_contents::draw_over`).
        7 if item.id == 5364 => {}
        // 1402bf30a: bumpers and springs show their hit frame until the effect timer ends.
        7 | 24 | 108 if timer > 0 => {
            if item.visual_effect == 20 { frame[0] += 2 } else { frame[next] += 1 }
        }
        11 if timer > 0 => frame[0] += if item.visual_effect == 4 { 1 + blink(200) } else { 1 },
        33 | 47 | 48 | 70 | 75 | 110 | 119 if active => frame[0] += 1,
        36 => {
            if timer > 0 {
                frame[0] += (timer / 400 % 6) as u32;
            } else if let Some(face) = extra_bytes(tile, 8).and_then(|b| b.first()).filter(|&&v| v < 6) {
                frame[0] += u32::from(*face);
            }
        }
        // Animals and other providers: busy, then ready to collect. 5.63 PVOTF `14047099e`:
        // a ripe provider gets +2 only while its effect timer is idle and skips the effect pass.
        38 => {
            let ready = matches!(&tile.extra, Some(crate::world::TileExtra::Provider(clock)) if clock.fraction(item.grow_time) >= 1.);
            frame[0] += if timer > 0 { 1 } else if ready { 2 } else { 0 };
            if ready {
                return frame;
            }
        }
        // The weather machine that is in charge lights up. Two machines keep their own state.
        41 | 81 | 89 | 134 => {
            let weather = u32::from(crate::world_view::active_weather(world));
            let on = match item.id {
                5958 | 10058 => active,
                _ => weather == item.audio_volume || (weather == 0 && item.audio_volume == 4),
            };
            if on {
                frame[0] += 1 + blink(300);
            }
        }
        // Cracked Stone Slab, 1402be47d. Its open state is also its broken look.
        127 if active && item.id == 7394 => frame[0] += 1,
        145 if climbing_sides(world, db, index) == [true; 2] => frame[0] += 1,
        // The Angry Adventure Gorilla calms down when it is off.
        45 if item.id == 0x1268 => frame[0] += blink(400) + if active { 0 } else { 2 },
        45 if active && item.id != 0xebc => frame[0] += 1,
        46 => frame[0] += 2 * u32::from(active) + blink(500),
        // Sungate (5.63 PVOTF case 0x2b, 5.43 WR.c:12407): one cell per lit obelisk (item 974
        // with a running effect timer, CountObelisks 140ac1410) up to six; from seven on,
        // cells 7/8 alternate every frame interval. The flag 0x40 and sound side effects are
        // not reproduced.
        43 => {
            let lit = lit_obelisks(world, now);
            frame[0] += if lit < 7 { lit } else { 7 + phase };
        }
        // 5.63 PVOTF case 0x3e (`14046f970`): with server protocol > 0x1d a vending machine
        // whose flag 0x40 is clear shows the next cell, and the effect pass is skipped. The
        // protocol is taken as modern when the world uses the modern serialization.
        62 => {
            if world.serialization.is_some() && !active {
                frame[0] += 1;
            }
            return frame;
        }
        // Solar Collector: ripe after a day.
        65 if extra_age(tile, 26, 1, now).is_some_and(|age| age >= 86_400) => frame[0] += 1,
        // Spirit Storage. 5.63 PVOTF has no case for 71 (STEAM_ORGAN), nor did 5.43.
        82 if timer > 0 => frame[0] += 1,
        90 if active => frame[0] += 16,
        // Fossil Prep Station counts down while it works.
        91 if active => {
            if let Some(left) = extra_word(tile, 50, 0) {
                let passed = now.saturating_sub(tile.received_at).as_secs();
                frame[0] += if u64::from(left) > passed { 2 - blink(500) } else { 3 };
            }
        }
        92 => frame[0] += (ms / 200) & 3,
        93 if item.id == 8020 => frame[0] += if active { 1 + blink(500) } else { 0 },
        93 => frame[0] += match timer {
            0 => 0,
            401..=950 => 2,
            _ => 1,
        },
        94 => frame[0] += if active { 2 } else { phase },
        95 if active => frame[0] += 1 + blink(200),
        // Chemsynth Tank: being changed, or holding the right chemical.
        96 if active => frame[0] += 1,
        96 => {
            let [target, held] = [0, 4].map(|at| extra_word(tile, 53, at).unwrap_or(0));
            frame[0] += if held != 0 && held == target { 2 } else { 0 };
        }
        98 if extra_word(tile, 55, 0).is_some_and(|heat| heat as i32 > 0) => frame[0] += 1,
        // Geiger Charger flickers more often the fuller it is.
        100 if active => {
            let age = extra_age(tile, 57, 0, now).unwrap_or(0).min(3600);
            let full = ms.wrapping_mul(0x9e37_79b1) >> 16;
            frame[0] += if age == 3600 || full % 100 < age / 36 { 2 } else { 1 };
        }
        103 => frame[0] += extra_bytes(tile, 60).and_then(|b| b.get(4)).map_or(0, |&team| team.into()),
        _ => {}
    }
    // Robots (113) with otherData > 0: +2, but only inside the ANIM branch of the effect pass.
    let robot = item.action == 113
        && extra_bytes(tile, 63).and_then(|b| b.last_chunk::<4>()).is_some_and(|b| i32::from_le_bytes(*b) > 0);
    effect_pass(item, active, ms, robot, &mut frame);
    frame
}

/// Common effect pass after action and neighbour selection, shared by foregrounds and
/// backgrounds (5.43 PVOTF LAB_140ad9739, WR.c:12761-12790). NEXT_FRAME_IF_ON (42) needs tile
/// flag 0x40; ANIM/WAVEY_ANIM (4/10) skip types 11 and 39. 5.63 PickVisualOnTheFly
/// `14047099e` steps a row for texture types 3, 4 and 7 to 10 (2.994 stopped at 9); in the
/// column branch an animated robot (action 0x71, extra otherData > 0) first gains 2 cells.
fn effect_pass(item: &crate::items::ItemInfo, active: bool, ms: u32, robot: bool, frame: &mut [u32; 2]) {
    let phase = ms.checked_div(item.audio_volume).unwrap_or(0) & 1;
    match item.visual_effect {
        42 if active => frame[0] += 1,
        4 | 10 if !matches!(item.action, 11 | 39) => match item.texture_type {
            3 | 4 | 7..=10 => frame[1] += phase,
            5 => frame[1] += 2 * phase,
            _ => frame[0] += phase + if robot { 2 } else { 0 },
        },
        _ => {}
    }
}

/// The cell weather 34 draws into an empty background cell (5.43 DrawBackgroundTiles
/// 140ac2c60; 5.63 `140459980` has the same structure). One visual for the whole world:
/// 1 for horizontal/vertical strips (types 3, 7, 8, 10), 3 for clings (4, 9), else 0; with
/// ANIM (4) the strips and clings step a row, the outer edge (5) two rows, others a cell.
/// The result is a linear index into a sheet `columns` cells wide, as DrawTile reads it.
pub fn blocks_frame(item: &ItemInfo, columns: u32, index: usize, ms: u32) -> u32 {
    let kind = item.texture_type;
    let mut visual: i32 = match kind {
        3 | 7 | 8 | 10 => 1,
        4 | 9 => 3,
        _ => 0,
    };
    if item.visual_effect == 4 {
        let phase = (ms.checked_div(item.audio_volume).unwrap_or(0) & 1) as i32;
        visual += match kind {
            3 | 4 | 7..=10 => phase * columns as i32,
            5 => phase * columns as i32 * 2,
            _ => phase,
        };
    }
    let (fx, fy, cols) = (item.texture_x as i32, item.texture_y as i32, columns as i32);
    let linear = match kind {
        2 | 5 => (visual & 7) + (fy + (visual >> 3)) * cols + fx,
        1 | 3 | 4 | 7..=10 => fy * cols + visual + fx,
        6 => fy * cols + visual + random_variant(index) as i32 + fx,
        _ => visual,
    };
    linear.max(0) as u32
}

/// WorldRenderer::CountObelisks (5.43 140ac1410): Obelisks (974) whose effect timer runs.
fn lit_obelisks(world: &World, now: std::time::Duration) -> u32 {
    world
        .tiles
        .iter()
        .filter(|t| t.foreground == 974 && crate::hazards::remaining_ms(t, now) > 0)
        .count() as u32
}

/// Item flag 0x2000 (`ITEM_INFO_FLAG_FOREGROUND`). 5.63 DrawTiles `140467fb0` (`1404689d0`:
/// `ItemInfo+0x72 >> 0xd & 1`) skips such foregrounds before the avatars and draws them in the
/// second pass with BACKFORE (26) tiles; a background with it is drawn by the foreground pass
/// (`1404685fb`) instead of DrawBackgroundTiles, which treats it as empty.
pub fn in_front(item: &ItemInfo) -> bool {
    item.flags & 0x2000 != 0
}

/// WorldTileMap::IsThisSteampunk (5.43 140d1ff90): inside the map and either a nonempty even
/// foreground with tile flag 0x800, or a solid tile that accepts steam (other than 0xdaa).
fn is_steampunk(world: &World, db: &ItemDatabase, x: i32, y: i32) -> bool {
    let Some(tile) = tile_at(world, x, y) else {
        return false;
    };
    let id = tile.foreground;
    if id != 0 && id & 1 == 0 && tile.flags & 0x800 != 0 {
        return true;
    }
    let Some(item) = db.records.get(id as usize) else {
        return false;
    };
    let steam = matches!(item.action, 0x45..=0x47) || matches!(id, 0xcd6 | 0xdaa | 0xe08 | 0xe8c | 0xebc | 0xeba);
    steam && item.collision_type == 1 && id != 0xdaa
}

/// The steam pipe overlay of steampunk (69) and steam organ (71) tiles: 5.63 DrawTile
/// `140466dd4` takes ChooseVisual_SmartEdge(tile, VISUAL_STEAMPUNK) (`1406bd050`) and draws
/// sheet item 0xcbc at cell (((v % 8) + 8) % framesX, v / 8), upper-left, camera scale, the
/// tile colour, never flipped. Returns `v`.
pub fn steampunk_visual(world: &World, db: &ItemDatabase, x: i32, y: i32) -> u16 {
    let p = |dx, dy| is_steampunk(world, db, x + dx, y + dy);
    smart_edge([p(1, 0), p(1, 1), p(0, 1), p(-1, 1), p(-1, 0), p(-1, -1), p(0, -1), p(1, -1)])
}

/// WorldTileMap::ChooseVisual_SmartEdgeDiagonal (5.43 140d1a5d0), foreground only. Unflipped
/// tiles probe SW and NE, flipped (tile flag 0x20) ones SE and NW. A probe holds outside the
/// map, on a nonempty even foreground with tile flag 0x800, or on the same item with the same
/// flip. Returns 0..3 for the frame column. 5.43 only, unverified in 5.63.
fn diagonal(world: &World, x: i32, y: i32, id: u16, flipped: bool) -> u16 {
    let probe = |dx: i32, dy: i32| match tile_at(world, x + dx, y + dy) {
        None => true,
        Some(t) => {
            (t.foreground != 0 && t.foreground & 1 == 0 && t.flags & 0x800 != 0)
                || (t.foreground == id && (t.flags & 0x20 != 0) == flipped)
        }
    };
    let (low, high) = if flipped { (probe(1, 1), probe(-1, -1)) } else { (probe(-1, 1), probe(1, -1)) };
    match (low, high) {
        (false, true) => 0,
        (false, false) => 3,
        (true, true) => 1,
        (true, false) => 2,
    }
}

fn extra_bytes(tile: &Tile, wanted: u8) -> Option<&[u8]> {
    match &tile.extra {
        Some(crate::world::TileExtra::Known { kind, bytes }) if *kind == wanted => Some(bytes),
        _ => None,
    }
}
fn extra_word(tile: &Tile, kind: u8, at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(extra_bytes(tile, kind)?.get(at..at + 4)?.try_into().ok()?))
}
/// Seconds on a tile clock that the server last reported and the client keeps counting.
fn extra_age(tile: &Tile, kind: u8, at: usize, now: std::time::Duration) -> Option<u32> {
    let passed = now.saturating_sub(tile.received_at).as_secs() as u32;
    Some(extra_word(tile, kind, at)?.saturating_add(passed))
}

/// Atlas cells added for items whose tile flags select another look (5.62 140a66290 onwards).
/// The Turkey Fight Entrance and the Sungate depend on
/// world progress that the client does not track; they keep their plain look.
fn switched_look(tile: &Tile, id: u32) -> u32 {
    let on = |flag: u16, cells: u32| if tile.flags & flag != 0 { cells } else { 0 };
    match id {
        3564 => on(0x40, 0x20),
        3768 | 3770 => on(0x40, 1),
        7866 | 9030 | 9200 => on(0x100, 1) + on(0x200, 2),
        9270 => on(0x20, 1) + 1 - on(0x40, 1),
        9346 => extra_word(tile, 75, 0).unwrap_or(0),
        9380 => on(0x100, 0x40),
        _ => 0,
    }
}

/// Atlas cells added to a lock: 5.62 140a66a10. Yours, one you have access to, or someone else's.
/// A lock that only a guild rank opens still looks closed, as the client lacks that data.
pub fn lock_look(tile: &Tile, user: Option<i32>) -> u32 {
    let Some(crate::world::TileExtra::Lock(lock)) = &tile.extra else {
        return 2;
    };
    let look = match user {
        Some(user) if lock.owner == user => 3,
        Some(user) if lock.access.contains(&user) => 1,
        _ => 2,
    };
    // A Builder's Lock that restricts building has its own row.
    look + if tile.foreground == 4994 && lock.flags & 0x40 != 0 { 16 } else { 0 }
}

/// Whether the tiles left and right of a climbing tile are solid (5.62 140a660d1). Its holds
/// face the left one if there is one, and a double-sided cell fills a shaft.
fn climbing_sides(world: &World, db: &ItemDatabase, index: usize) -> [bool; 2] {
    let width = world.width as usize;
    // 5.63 140699d30: type 4 unless open (flag 0x40), type 9 only when flag 0x40 is set,
    // every other type except 0 and 5 (Tile+0x5c). No access or platform exceptions.
    let solid = |index: usize| {
        let tile = &world.tiles[index];
        match db.records[tile.foreground as usize].collision_type {
            0 | 5 => false,
            4 => tile.flags & 0x40 == 0,
            9 => tile.flags & 0x40 != 0,
            _ => true,
        }
    };
    [index % width > 0 && solid(index - 1), index % width + 1 < width && solid(index + 1)]
}

// Windows 1402bd8e4 / Android PickVisualOnTheFly, separate from ChooseVisual.
// Probe the current map on every draw, including after support removal.
fn attachment(world: &World, db: &ItemDatabase, x: i32, y: i32, background: bool, kind: u8) -> u16 {
    let mut backing = None;
    for (dx, dy, frame) in [(0, 1, 3), (0, -1, 1), (-1, 0, 0), (1, 0, 2)] {
        let Some(tile) = tile_at(world, x + dx, y + dy) else {
            continue;
        };
        if background && tile.background != 0 {
            backing.get_or_insert(frame);
        }
        let Some(item) = db.records.get(tile.foreground as usize) else {
            continue;
        };
        if tile.foreground == 0 || item.action == 6 {
            continue;
        }
        // IsCollidable uses user zero and ignores platforms on all but the bottom probe.
        let solid = match item.collision_type {
            5 => false,
            2 | 7 => dy == 1,
            kind => {
                let index = (y + dy) as usize * world.width as usize + (x + dx) as usize;
                world.solid_for(index, kind, Some(0)).unwrap_or(true)
            }
        };
        if solid {
            return frame;
        }
    }
    backing.unwrap_or(if background || kind == 4 { 4 } else { 3 })
}

pub fn world_frame(world: &World, db: &ItemDatabase, index: usize, background: bool) -> [u32; 2] {
    let tile = &world.tiles[index];
    let id = if background {
        tile.background
    } else {
        tile.foreground
    };
    let item = &db.records[id as usize];
    let x = (index % world.width as usize) as i32;
    let y = (index / world.width as usize) as i32;
    let flippable = matches!(item.texture_type, 3 | 7)
        && item.flags & 1 != 0
        && (!background || item.texture_type == 3);
    // Storage 10 always compares orientation (5.43 ChooseVisual 140d192a0, 5.63 1406bc780).
    let flip = (flippable || item.texture_type == 10).then_some(tile.flags & 0x20 != 0);
    let c =
        |dx, dy, direction| connects(world, db, x + dx, y + dy, id, background, direction, flip);
    let variant = match item.texture_type {
        4 | 9 => attachment(world, db, x, y, background, item.texture_type),
        2 => smart_edge([
            c(1, 0, 0),
            c(1, 1, 0),
            c(0, 1, 0),
            c(-1, 1, 0),
            c(-1, 0, 0),
            c(-1, -1, 0),
            c(0, -1, 0),
            c(1, -1, 0),
        ]),
        5 => {
            let mask = c(1, 0, 0) as usize
                | (c(0, 1, 1) as usize) << 1
                | (c(-1, 0, 0) as usize) << 2
                | (c(0, -1, 2) as usize) << 3;
            [12, 14, 10, 5, 15, 13, 6, 1, 11, 7, 9, 3, 8, 2, 4, 0][mask]
        }
        10 if !background => diagonal(world, x, y, id, tile.flags & 0x20 != 0),
        3 | 10 => {
            let first = c(1, 0, 0);
            let second = c(-1, 0, 0);
            // ChooseVisual_SmartEdgeHoriz: the ends of two stairs under their railing.
            let railed = !background
                && matches!(id, 8984 | 10476)
                && first != second
                && connects(world, db, x, y - 1, id + 2, false, 0, None);
            if railed {
                if first { 4 } else { 5 }
            } else if flip == Some(true) {
                strip(second, first)
            } else {
                strip(first, second)
            }
        }
        7 => strip(c(0, -1, 2), c(0, 1, 1)),
        8 => {
            let right = tile_at(world, x + 1, y).is_some_and(|t| t.foreground == 0xdec);
            let left = tile_at(world, x - 1, y).is_some_and(|t| t.foreground == 0xdec);
            if connects(world, db, x, y + 1, 0xdee, false, 0, None) {
                9
            } else {
                match (left, right) {
                    (true, true) => 6,
                    (true, false) => {
                        if c(1, 0, 0) {
                            4
                        } else {
                            7
                        }
                    }
                    (false, true) => {
                        if c(-1, 0, 0) {
                            5
                        } else {
                            8
                        }
                    }
                    _ => strip(c(1, 0, 0), c(-1, 0, 0)),
                }
            }
        }
        6 => random_variant(index) as u16,
        _ => 0,
    } as u32;
    let base = [item.texture_x as u32, item.texture_y as u32];
    match item.texture_type {
        2 | 5 => [base[0] + variant % 8, base[1] + variant / 8],
        // Storage 10 uses a four-frame row like 3/7/8/9: its icon is x+3 (GetFramesFromItemInfo),
        // the frame with no neighbours; inferred, not read from DrawTile.
        3 | 4 | 6 | 7 | 8 | 9 | 10 => [base[0] + variant, base[1]],
        _ => base,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// 5.63 DrawTile/PickVisualOnTheFly hashes of the tile index (`+0x56`).
    #[test]
    fn some_backgrounds_join_others() {
        let (mut world, db, _) = crate::avatar::tests::scene();
        let mut joins = |id, other, direction| {
            world.tiles[0].background = other;
            connects(&world, &db, 0, 0, id, true, direction, None)
        };
        assert!(joins(8930, 8928, 0) && !joins(8930, 8928, 1) && !joins(8928, 8930, 0));
        assert!(joins(1194, 10196, 0) && joins(1194, 10196, 1) && joins(1194, 10198, 2));
        assert!(!joins(1194, 10198, 0) && joins(3556, 9390, 2) && joins(3556, 3556, 0));
    }
    #[test]
    fn stairs_end_differently_under_a_railing() {
        let (mut world, _, _) = crate::avatar::tests::scene();
        let mut db = crate::hazards::tests::database(9000);
        db.records[8984].texture_type = 3;
        let width = world.width as usize;
        world.tiles.iter_mut().for_each(|t| (t.foreground, t.background, t.flags) = (0, 0, 0));
        let at = 2 * width + 3;
        world.tiles[at].foreground = 8984;
        world.tiles[at + 1].foreground = 8984;
        assert_eq!([at, at + 1].map(|i| world_frame(&world, &db, i, false)[0]), [0, 2]);
        world.tiles[at - width].foreground = 8986;
        world.tiles[at + 1 - width].foreground = 8986;
        assert_eq!([at, at + 1].map(|i| world_frame(&world, &db, i, false)[0]), [4, 5]);
    }
    #[test]
    fn tile_index_hashes_and_rainbow_follow_563() {
        let lcg = |i: u32| ((i.wrapping_mul(0x343fd).wrapping_add(0x269ec3) >> 16) & 0x7fff) % 10;
        assert_eq!(random_tilt(0), 3.);
        for i in [1usize, 77, 6000, 65_535] {
            assert_eq!(random_tilt(i), lcg(i as u32) as f32 - 5.);
            assert!((-5. ..=4.).contains(&random_tilt(i)));
        }
        // The index is a u16, so 65536 wraps to 0.
        assert_eq!(random_tilt(65_536), random_tilt(0));
        assert_eq!(random_variant(0), 2);
        assert!((0..20_000).all(|i| random_variant(i) < 4));
        let zero = std::time::Duration::ZERO;
        assert_eq!(rainbow_color(0, 0, zero), [255, 0, 0, 255]);
        assert_eq!(rainbow_color(24, 0, zero), [0, 255, 0, 255]);
        assert_eq!(rainbow_color(0, 30, zero), [0, 0, 255, 255]);
        // The hue clock advances 20 degrees a second.
        assert_eq!(rainbow_color(0, 0, std::time::Duration::from_secs(6)), [0, 255, 0, 255]);
    }
    #[test]
    fn native_smart_edge_surface_and_corners() {
        assert_eq!(smart_edge([true; 8]), 0);
        assert_eq!(
            smart_edge([true, true, true, true, true, false, false, false]),
            1
        );
        assert_eq!(smart_edge([false; 8]), 12);
        assert_eq!(
            smart_edge([false, false, false, false, false, false, true, false]),
            11
        );
        assert_eq!(
            smart_edge([true, false, true, false, false, false, false, false]),
            45
        );
        assert_eq!(
            smart_edge([true, true, true, false, false, false, false, false]),
            5
        );
        let mut variants = std::collections::BTreeSet::new();
        for mask in 0..256 {
            variants.insert(smart_edge(std::array::from_fn(|i| mask & (1 << i) != 0)));
        }
        assert_eq!(
            variants.into_iter().collect::<Vec<_>>(),
            (0..47).collect::<Vec<_>>()
        );
    }
}

#[cfg(test)]
mod map_tests {
    use super::*;
    /// 5.43 PickVisualOnTheFly 140ad8700: backgrounds reach the shared effect pass.
    #[test]
    fn animated_backgrounds_follow_543_effect_pass() {
        let (mut w, mut db) = fixture();
        let ms = std::time::Duration::from_millis;
        w.tiles[12].background = 1;
        let bg = |w: &World, db: &ItemDatabase, t| timed_world_frame(w, db, 12, true, ms(t));
        assert_eq!(bg(&w, &db, 0), [8, 20]);
        // ANIM (4) alternates columns every effect interval.
        (db.records[1].visual_effect, db.records[1].audio_volume) = (4, 200);
        assert_eq!(bg(&w, &db, 0), [8, 20]);
        assert_eq!(bg(&w, &db, 250), [9, 20]);
        assert_eq!(bg(&w, &db, 450), [8, 20]);
        // WAVEY_ANIM (10) on a vertical strip steps a row instead.
        (db.records[1].visual_effect, db.records[1].texture_type) = (10, 7);
        assert_eq!(bg(&w, &db, 250)[1], bg(&w, &db, 0)[1] + 1);
        // NEXT_FRAME_IF_ON (42) needs tile flag 0x40.
        (db.records[1].visual_effect, db.records[1].texture_type) = (42, 1);
        assert_eq!(bg(&w, &db, 250), [8, 20]);
        w.tiles[12].flags |= 0x40;
        assert_eq!(bg(&w, &db, 250), [9, 20]);
    }
    /// 5.43 ChooseVisual_Flag 140d19560 / ChooseVisual_SmartEdge 140d19bf0, E+S+W without N.
    #[test]
    fn smart_edge_open_top_row_follows_543() {
        let open_top = |se: bool, sw: bool| smart_edge([true, se, true, sw, true, false, false, false]);
        assert_eq!(open_top(false, false), 39);
        assert_eq!(open_top(false, true), 38);
        assert_eq!(open_top(true, false), 37);
        assert_eq!(open_top(true, true), 1);
        // The mirrored open-bottom row (E+W+N without S) that already matched.
        let open_bottom = |nw: bool, ne: bool| smart_edge([true, false, false, false, true, nw, true, ne]);
        assert_eq!([open_bottom(false, false), open_bottom(true, false), open_bottom(false, true)], [42, 41, 40]);
    }
    fn modern(w: &mut World) {
        w.serialization = Some(crate::world::ModernWorldSerialization {
            pre_tiles: [0; 5],
            base_weather: 0,
            current_weather: 0,
            suffix: [0; 36],
            v28_tail: None,
            modifiers: vec![],
            npcs: Default::default(),
            steam: Default::default(),
            object_counter_verified: false,
        });
    }
    /// 5.63 PickVisualOnTheFly `14046f970` cases 0x3e (vending), 0x2b (sungate), 0x26 and
    /// 0x52, and the robot step inside the ANIM branch (`14047099e`).
    #[test]
    fn foreground_action_frames_follow_563_pvotf() {
        let (mut w, mut db) = fixture();
        let ms = std::time::Duration::from_millis;
        let fg = |w: &World, db: &ItemDatabase, t| timed_world_frame(w, db, 12, false, ms(t));
        db.records[2].texture_type = 1;
        // Vending: next cell while flag 0x40 is clear, on the modern protocol only.
        db.records[2].action = 62;
        assert_eq!(fg(&w, &db, 0), [8, 20]);
        modern(&mut w);
        assert_eq!(fg(&w, &db, 0), [9, 20]);
        w.tiles[12].flags |= 0x40;
        assert_eq!(fg(&w, &db, 0), [8, 20]);
        // Vending skips the effect pass.
        (db.records[2].visual_effect, db.records[2].audio_volume) = (4, 100);
        assert_eq!(fg(&w, &db, 150), [8, 20]);
        w.tiles[12].flags = 0;
        // Action 71 has no timer case; 82 still steps while its effect timer runs.
        (db.records[2].visual_effect, db.records[2].action) = (0, 71);
        w.tiles[12].effect_timer = ms(5000);
        assert_eq!(fg(&w, &db, 0), [8, 20]);
        db.records[2].action = 82;
        assert_eq!(fg(&w, &db, 0), [9, 20]);
        w.tiles[12].effect_timer = ms(0);
        // Robot: +2 only in the ANIM branch.
        db.records[2].action = 113;
        w.tiles[12].extra = Some(crate::world::TileExtra::Known { kind: 63, bytes: 1i32.to_le_bytes().to_vec() });
        assert_eq!(fg(&w, &db, 0), [8, 20]);
        (db.records[2].visual_effect, db.records[2].audio_volume) = (4, 100);
        assert_eq!(fg(&w, &db, 0), [10, 20]);
        assert_eq!(fg(&w, &db, 150), [11, 20]);
        w.tiles[12].extra = None;
        db.records[2].visual_effect = 0;
        // Sungate: one cell per lit obelisk (974) below seven.
        db.records[2].action = 43;
        db.records.resize(975, item(3, 1));
        db.records[974] = item(974, 1);
        for i in [0, 1, 2] {
            w.tiles[i].foreground = 974;
            w.tiles[i].effect_timer = ms(1000);
        }
        w.tiles[3].foreground = 974;
        assert_eq!(fg(&w, &db, 0), [11, 20]);
        for i in 0..7 {
            w.tiles[i].foreground = 974;
            w.tiles[i].effect_timer = ms(1000);
        }
        db.records[2].audio_volume = 100;
        assert_eq!(fg(&w, &db, 0), [15, 20]);
        assert_eq!(fg(&w, &db, 150), [16, 20]);
    }
    /// 5.43 ChooseVisual_SmartEdgeDiagonal 140d1a5d0 for texture type 10 foregrounds, and
    /// SmartEdgeHorizFlippable for type 10 backgrounds.
    #[test]
    fn diagonal_smart_edge_follows_543() {
        let (mut w, mut db) = fixture();
        db.records[2].texture_type = 10;
        for t in &mut w.tiles {
            t.foreground = 0;
        }
        w.tiles[12].foreground = 2;
        // (2,2) unflipped probes SW (1,3) and NE (3,1).
        assert_eq!(world_frame(&w, &db, 12, false), [8 + 3, 20]);
        w.tiles[16].foreground = 2;
        assert_eq!(world_frame(&w, &db, 12, false), [8 + 2, 20]);
        w.tiles[8].foreground = 2;
        assert_eq!(world_frame(&w, &db, 12, false), [8 + 1, 20]);
        w.tiles[16].foreground = 0;
        assert_eq!(world_frame(&w, &db, 12, false), [8, 20]);
        // A neighbour flipped differently does not count; off-map does.
        w.tiles[8].flags = 0x20;
        assert_eq!(world_frame(&w, &db, 12, false), [8 + 3, 20]);
        w.tiles[4].foreground = 2;
        assert_eq!(world_frame(&w, &db, 4, false)[0], 8);
        // Flipped tiles probe SE (3,3) and NW (1,1).
        w.tiles[8].flags = 0;
        w.tiles[12].flags = 0x20;
        w.tiles[18].foreground = 2;
        w.tiles[18].flags = 0x20;
        assert_eq!(world_frame(&w, &db, 12, false), [8 + 2, 20]);
        // Backgrounds use the horizontal strip with the tile's own flip bit.
        db.records[1].texture_type = 10;
        for t in &mut w.tiles {
            t.background = 1;
            t.flags = 0;
        }
        assert_eq!(world_frame(&w, &db, 12, true), [8 + 1, 20]);
        w.tiles[13].flags = 0x20;
        assert_eq!(world_frame(&w, &db, 12, true), [8 + 2, 20]);
    }
    /// Weather 34 cell (5.43 DrawBackgroundTiles 140ac2c60).
    #[test]
    fn blocks_weather_frame_follows_543() {
        let mut record = item(14, 2);
        assert_eq!(blocks_frame(&record, 16, 0, 0), 20 * 16 + 8);
        record.texture_type = 3;
        assert_eq!(blocks_frame(&record, 16, 0, 0), 20 * 16 + 1 + 8);
        record.texture_type = 4;
        assert_eq!(blocks_frame(&record, 16, 0, 0), 20 * 16 + 3 + 8);
        (record.visual_effect, record.audio_volume) = (4, 100);
        assert_eq!(blocks_frame(&record, 16, 0, 150), 21 * 16 + 3 + 8);
        record.texture_type = 1;
        assert_eq!(blocks_frame(&record, 16, 0, 150), 20 * 16 + 1 + 8);
        record.texture_type = 0;
        assert_eq!(blocks_frame(&record, 16, 0, 150), 1);
    }
    /// IsThisSteampunk (5.43 140d1ff90) feeding the smart edge for the steam overlay.
    #[test]
    fn steampunk_overlay_follows_563() {
        let (mut w, mut db) = fixture();
        for t in &mut w.tiles {
            t.foreground = 0;
        }
        db.records[2].action = 69;
        w.tiles[12].foreground = 2;
        assert_eq!(steampunk_visual(&w, &db, 2, 2), smart_edge([false; 8]));
        w.tiles[13].foreground = 2;
        w.tiles[11].foreground = 2;
        assert_eq!(steampunk_visual(&w, &db, 2, 2), smart_edge([true, false, false, false, true, false, false, false]));
        // Non-solid steam pieces do not join.
        db.records[2].collision_type = 0;
        assert_eq!(steampunk_visual(&w, &db, 2, 2), smart_edge([false; 8]));
        assert!(in_front(&ItemInfo { flags: 0x2000, ..item(5, 1) }));
    }
    #[test]
    fn no_shadow_flag_follows_563() {
        let mut record = item(2, 0);
        assert!(casts_shadow(&record));
        record.flags = 0x40;
        assert!(!casts_shadow(&record));
        assert_eq!(paint_color(0x1fff), None);
    }
    fn item(id: u32, texture_type: u8) -> ItemInfo {
        ItemInfo {
            id,
            flags: 0,
            action: 1,
            material: 0,
            encoded_name: vec![],
            name: vec![],
            texture: vec![],
            texture_hash: 0,
            visual_effect: 0,
            cooking_time: 0,
            texture_x: 8,
            texture_y: 20,
            texture_type,
            stripey_wallpaper: 0,
            collision_type: 1,
            break_hits: 1,
            reset_time: 0,
            clothing_type: 0,
            rarity: 0,
            max_amount: 200,
            extra_file: vec![],
            extra_file_hash: 0,
            item_renderer: Vec::new(),
            audio_volume: 0,
            auxiliary_strings: vec![],
            seed_base: 0,
            seed_overlay: 0,
            tree_base: 0,
            tree_leaves: 0,
            seed_color: 0,
            seed_overlay_color: 0,
            ingredients: [0, 0],
            grow_time: 0,
            extension_v7: None,
            extension_v8: None,
            extension_v9: None,
            extension_v10: None,
            extension_v11: None,
            modern_extensions: vec![],
            traction: 0,
            climbing: false,
            on_frames: vec![],
            off_frames: vec![],
            second_look: 0,
            hides_parts: 0,
        }
    }
    fn fixture() -> (World, ItemDatabase) {
        (
            World {
                respawn_timeout: false,
                adventure: Default::default(),
                battle_weather: None,
                version: 11,
                flags: 0,
                name: vec![],
                width: 5,
                height: 5,
                tiles: vec![
                    Tile {
                        component: None,
                        foreground: 2,
                        background: 0,
                        parent: 0,
                        flags: 0,
                        extra: None,
                        damage: Default::default(),
                        received_at: std::time::Duration::ZERO,
                        effect_timer: std::time::Duration::ZERO,
                        popped_until: std::time::Duration::ZERO,
                    };
                    25
                ],
                objects: vec![],
                last_object_uid: 0,
                serialization: None,
                world_lock: None,
                environment: None,
            },
            ItemDatabase {
                version: 11,
                records: vec![item(0, 1), item(1, 1), item(2, 2)],
            },
        )
    }
    /// Frames returned by the running Windows 2.994 client for one random layout.
    #[test]
    fn attachments_match_native_picks() {
        let v: serde_json::Value = serde_json::from_str(include_str!(
            "../../docs/evidence/parity-2994/native-attachments.json"
        ))
        .unwrap();
        let n = |v: &serde_json::Value, i: usize| v[i].as_i64().unwrap();
        let (mut w, mut db) = fixture();
        db.records = (0..17000).map(|i| item(i, 1)).collect();
        for (id, it) in v["items"].as_object().unwrap() {
            let r = &mut db.records[id.parse::<usize>().unwrap()];
            (r.action, r.collision_type, r.texture_type) =
                (n(it, 0) as u8, n(it, 1) as u8, n(it, 2) as u8);
            // 2.994 does not know type 13 and treats its Friends Entrances as plain solid tiles.
            if r.collision_type == 13 {
                r.collision_type = 1;
            }
        }
        let empty = Tile { foreground: 0, background: 0, flags: 0, ..w.tiles[0].clone() };
        (w.width, w.height) = (100, 60);
        w.tiles = vec![empty; 6000];
        for t in v["tiles"].as_array().unwrap() {
            let tile = &mut w.tiles[(n(t, 1) * 100 + n(t, 0)) as usize];
            (tile.foreground, tile.background, tile.flags) =
                (n(t, 2) as u16, n(t, 3) as u16, n(t, 4) as u16);
        }
        let mut misses = vec![];
        let frames = v["frames"].as_array().unwrap();
        for f in frames {
            let background = n(f, 2) != 0;
            let id = if background { n(f, 4) } else { n(f, 3) } as usize;
            let kind = db.records[id].texture_type;
            let got = attachment(&w, &db, n(f, 0) as i32, n(f, 1) as i32, background, kind);
            if got as i64 != n(f, 6) {
                let near: Vec<_> = [(0, 1), (0, -1), (-1, 0), (1, 0)]
                    .map(|(dx, dy)| {
                        let t = tile_at(&w, (n(f, 0) + dx) as i32, (n(f, 1) + dy) as i32).unwrap();
                        (t.foreground, t.background, t.flags)
                    })
                    .into();
                misses.push(format!("{f} rust {got} below/above/left/right {near:?}"));
            }
        }
        assert!(misses.is_empty(), "{} of {}:\n{}", misses.len(), frames.len(), misses.join("\n"));
    }

    #[test]
    fn diagonal_storage_joins_along_the_flipped_diagonal() {
        // 5.43 ChooseVisual_SmartEdgeDiagonal 140d1a5d0 (Regal Bannister 8986 uses storage 10).
        let (mut w, mut db) = fixture();
        db.records[1].texture_type = 10;
        for tile in &mut w.tiles {
            tile.foreground = 0;
        }
        w.tiles[12].foreground = 1;
        // Not flipped: below-left (16) and above-right (8); flipped: below-right (18), above-left (6).
        for (flipped, below, above) in [(false, 16, 8), (true, 18, 6)] {
            w.tiles[12].flags = if flipped { 0x20 } else { 0 };
            for (b, a, frame) in [(true, true, 1), (true, false, 2), (false, true, 0), (false, false, 3)] {
                for i in [6, 8, 16, 18] {
                    w.tiles[i].foreground = 0;
                    w.tiles[i].flags = 0;
                }
                for (on, i) in [(b, below), (a, above)] {
                    if on {
                        w.tiles[i].foreground = 1;
                        w.tiles[i].flags = w.tiles[12].flags;
                    }
                }
                assert_eq!(world_frame(&w, &db, 12, false), [8 + frame, 20], "{flipped} {b} {a}");
            }
            // A neighbour with the other orientation does not join.
            w.tiles[below].foreground = 1;
            w.tiles[below].flags = w.tiles[12].flags ^ 0x20;
            assert_eq!(world_frame(&w, &db, 12, false), [8 + 3, 20]);
        }
    }

    #[test]
    fn attachment_tracks_support_priority_and_changes() {
        let (mut w, mut db) = fixture();
        db.records[1].texture_type = 4;
        db.records[1].action = 6;
        w.tiles[12].foreground = 1;
        for mask in 0..16 {
            for (bit, i) in [17, 7, 11, 13].into_iter().enumerate() {
                w.tiles[i].foreground = if mask & (1 << bit) != 0 { 2 } else { 1 };
            }
            let frame = [3, 1, 0, 2, 4][(mask | 16u32).trailing_zeros() as usize];
            assert_eq!(world_frame(&w, &db, 12, false), [8 + frame, 20]);
        }
        for kind in [2, 7] {
            db.records[2].collision_type = kind;
            assert_eq!(world_frame(&w, &db, 12, false), [11, 20]);
            w.tiles[17].foreground = 0;
            assert_eq!(world_frame(&w, &db, 12, false), [12, 20]);
            w.tiles[17].foreground = 2;
        }
        db.records[2].collision_type = 5;
        db.records[1].texture_type = 9;
        assert_eq!(world_frame(&w, &db, 12, false), [11, 20]);
        w.tiles[12].background = 1;
        w.tiles[13].background = 1;
        assert_eq!(world_frame(&w, &db, 12, true), [10, 20]);
        db.records[2].collision_type = 4;
        w.tiles[17].flags = 64;
        assert_eq!(world_frame(&w, &db, 12, true), [9, 20]);
    }

    #[test]
    #[ignore = "uses installed modern assets"]
    fn spike_support_preview() {
        use crate::render::{Canvas, Resources};
        let root =
            std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("Growtopia");
        let db = ItemDatabase::parse_offline(&std::fs::read(root.join("cache/items.dat")).unwrap())
            .unwrap();
        let res = Resources::load(&root).unwrap();
        let (mut w, _) = fixture();
        w.width = 20;
        w.height = 12;
        w.tiles.resize(240, w.tiles[0].clone());
        for t in &mut w.tiles {
            t.foreground = 0;
        }
        // Isolated cluster, diagonal contacts, wall, ceiling and floor.
        for (x, y) in [
            (3, 5),
            (4, 5),
            (3, 6),
            (4, 6),
            (6, 4),
            (7, 5),
            (8, 6),
            (10, 5),
            (16, 5),
            (12, 6),
            (13, 6),
            (14, 6),
            (5, 7),
            (6, 7),
            (15, 7),
            (16, 7),
            (17, 7),
        ] {
            w.tiles[y * 20 + x].foreground = 162;
        }
        for i in 0..20 {
            w.tiles[160 + i].foreground = 2;
        }
        for i in 11..16 {
            w.tiles[100 + i].foreground = 2;
        }
        let mut renderer = crate::world_view::WorldRenderer::default();
        renderer.load(&w, &db, &root, &root.join("cache")).unwrap();
        let mut players = crate::avatar::Players::default();
        players.zoom = 1.5;
        let mut hud = crate::world_hud::Hud::default();
        hud.inventory_y = 900.;
        hud.console_open = false;
        let mut c = Canvas::new(960, 576);
        renderer.draw_with_hud(
            &mut c,
            &res,
            &w,
            &db,
            &players,
            &Default::default(),
            &hud,
            &[],
        );
        c.write_png(std::path::Path::new("target/spike-support.png"))
            .unwrap();
    }

    #[test]
    fn tile_orientation_requires_mirror_support() {
        let (mut w, mut db) = fixture();
        w.tiles[12].foreground = 2;
        db.records[2].flags = 1;
        assert!(!mirrored(&w, &db, 12));
        w.tiles[12].flags = 0x20;
        assert!(mirrored(&w, &db, 12));
        db.records[2].flags = 0;
        assert!(!mirrored(&w, &db, 12));
        // Adventure Rope Piton ignores the server bit and faces a solid left neighbour.
        db.records[2].id = 0x125c;
        (db.records[0].collision_type, db.records[1].collision_type) = (0, 1);
        w.tiles[11].foreground = 0;
        assert!(!mirrored(&w, &db, 12));
        w.tiles[11].foreground = 1;
        w.tiles[12].flags = 0;
        assert!(mirrored(&w, &db, 12));
    }

    #[test]
    fn climbing_neighbours_follow_the_5_63_tile_test() {
        // 140699d30: every collision type but 0 and 5 counts; 4 unless open, 9 only open.
        let (mut w, mut db) = fixture();
        w.tiles[12].foreground = 2;
        db.records[2].action = 145;
        w.tiles[11].foreground = 1;
        for (kind, flags, solid) in [
            (0, 0, false), (5, 0, false), (2, 0, true), (7, 0, true), (3, 0, true),
            (4, 0, true), (4, 0x40, false), (9, 0, false), (9, 0x40, true),
        ] {
            db.records[1].collision_type = kind;
            w.tiles[11].flags = flags;
            assert_eq!(mirrored(&w, &db, 12), solid, "type {kind} flags {flags:x}");
        }
    }

    #[test]
    fn climbing_tiles_face_the_wall_beside_them() {
        let (mut w, mut db) = fixture();
        w.tiles[12].foreground = 2;
        (db.records[2].action, db.records[2].flags) = (145, 1);
        for (id, kind) in [0, 1, 0].into_iter().enumerate() {
            db.records[id].collision_type = kind;
        }
        // The server's own mirror flag does not matter.
        w.tiles[12].flags = 0x20;
        (w.tiles[11].foreground, w.tiles[13].foreground) = (0, 0);
        let base = world_frame(&w, &db, 12, false);
        for (left, right, flip, step) in [(0, 0, false, 0), (1, 0, true, 0), (0, 1, false, 0), (1, 1, true, 1)] {
            (w.tiles[11].foreground, w.tiles[13].foreground) = (left, right);
            assert_eq!(mirrored(&w, &db, 12), flip, "{left} {right}");
            let frame = timed_world_frame(&w, &db, 12, false, std::time::Duration::ZERO);
            assert_eq!(frame, [base[0] + step, base[1]], "{left} {right}");
        }
    }

    #[test]
    fn stepped_on_backgrounds_look_popped() {
        let (mut w, mut db) = fixture();
        (w.tiles[12].foreground, w.tiles[12].background) = (0, 2);
        (db.records[2].action, db.records[2].texture_type, db.records[2].audio_volume) = (22, 1, 24);
        let ms = std::time::Duration::from_millis;
        let base = world_frame(&w, &db, 12, true);
        w.tiles[12].popped_until = ms(500);
        assert_eq!(timed_world_frame(&w, &db, 12, true, ms(499)), [base[0] + 1, base[1]]);
        assert_eq!(timed_world_frame(&w, &db, 12, true, ms(500)), base);
        db.records[2].texture_type = 5;
        w.tiles[12].flags = crate::hazards::TRODDEN;
        assert_eq!(timed_world_frame(&w, &db, 12, true, ms(900)), [24, 0]);
    }

    #[test]
    fn dynamic_frames_compose_with_connections() {
        let (mut w, mut db) = fixture();
        w.tiles[12].flags = 64;
        let sample = |db: &ItemDatabase, ms| {
            timed_world_frame(&w, db, 12, false, std::time::Duration::from_millis(ms))
        };
        for (action, interval, expected) in [
            (12, 100, [2, 1]),
            (27, 150, [2, 1]),
            (21, 200, [0, 1]),
            (46, 500, [2, 3]),
            (92, 200, [0, 1]),
            (31, 400, [1, 1]),
            (33, 400, [1, 1]),
            (94, 150, [2, 2]),
            (95, 200, [1, 2]),
        ] {
            db.records[2].action = action;
            db.records[2].audio_volume = interval;
            let [x, y] = world_frame(&w, &db, 12, false);
            for (ms, offset) in [(interval - 1, expected[0]), (interval, expected[1])] {
                assert_eq!(sample(&db, ms.into()), [x + offset, y]);
            }
        }
        db.records[2].action = 0;
        db.records[2].visual_effect = 4;
        db.records[2].audio_volume = 400;
        for (kind, dx, dy) in [(1, 1, 0), (3, 0, 1), (5, 0, 2), (7, 0, 1), (9, 0, 1), (10, 0, 1)] {
            db.records[2].texture_type = kind;
            let [x, y] = world_frame(&w, &db, 12, false);
            assert_eq!(sample(&db, 400), [x + dx, y + dy]);
            db.records[2].audio_volume = 0;
            assert_eq!(sample(&db, 400), [x, y]);
            db.records[2].audio_volume = 400;
        }
    }

    #[test]
    fn bounced_tiles_show_their_hit_frame_until_the_timer_ends() {
        let (mut w, mut db) = fixture();
        w.tiles[12].foreground = 2;
        let [x, y] = world_frame(&w, &db, 12, false);
        w.tiles[12].effect_timer = std::time::Duration::from_millis(1200);
        let mut sample = |action, effect, flags, ms| {
            (db.records[2].action, db.records[2].visual_effect) = (action, effect);
            w.tiles[12].flags = flags;
            let frame = timed_world_frame(&w, &db, 12, false, std::time::Duration::from_millis(ms));
            assert_eq!(frame[1], y);
            frame[0] - x
        };
        for action in [7, 24, 108] {
            assert_eq!([sample(action, 0, 0, 1000), sample(action, 0, 0, 1200)], [1, 0]);
            assert_eq!(sample(action, 20, 0, 1000), 2);
        }
        assert_eq!([sample(70, 0, 0x40, 1000), sample(70, 0, 0, 1000)], [1, 0]);
    }

    #[test]
    fn machines_show_their_state() {
        let (mut w, mut db) = fixture();
        w.tiles[12].foreground = 2;
        let at = |w: &World, db: &ItemDatabase, ms: u64| timed_world_frame(w, db, 12, false, std::time::Duration::from_millis(ms));
        let base = world_frame(&w, &db, 12, false);
        let set = |db: &mut ItemDatabase, action: u8, volume: u32| {
            (db.records[2].action, db.records[2].audio_volume, db.records[2].texture_type) = (action, volume, 1);
        };
        // A device that was just used, and an animal that is ready.
        set(&mut db, 38, 1000);
        db.records[2].grow_time = 60;
        w.tiles[12].effect_timer = std::time::Duration::from_secs(5);
        assert_eq!(at(&w, &db, 4000)[0], base[0] + 1);
        w.tiles[12].effect_timer = Default::default();
        w.tiles[12].extra = Some(crate::world::TileExtra::Provider(crate::world::TreeGrowth::new(60, 0, Default::default())));
        assert_eq!(at(&w, &db, 4000)[0], base[0] + 2);
        // The machine of the weather in charge lights up and blinks every 300 ms.
        set(&mut db, 41, 5);
        w.tiles[12].extra = None;
        assert_eq!(at(&w, &db, 0), base);
        w.environment = Some(crate::world::WorldEnvironment { fields: [0, 0, 5, 0], value: 0 });
        assert_eq!([at(&w, &db, 0)[0], at(&w, &db, 300)[0]], [base[0] + 1, base[0] + 2]);
        // An oven that is lit, a balloon machine's team and a ripe solar collector.
        let known = |kind, bytes: &[u8]| Some(crate::world::TileExtra::Known { kind, bytes: bytes.to_vec() });
        set(&mut db, 98, 100);
        w.tiles[12].extra = known(55, &[3, 0, 0, 0]);
        assert_eq!(at(&w, &db, 0)[0], base[0] + 1);
        set(&mut db, 103, 400);
        w.tiles[12].extra = known(60, &[0, 0, 0, 0, 2]);
        assert_eq!(at(&w, &db, 0)[0], base[0] + 2);
        set(&mut db, 65, 400);
        w.tiles[12].extra = known(26, &[0, 0x7f, 0x51, 1, 0]);
        assert_eq!(at(&w, &db, 0)[0], base[0]);
        assert_eq!(at(&w, &db, 1000)[0], base[0] + 1);
        // Listed cells replace the catalog cell, while on and, for action 122, while off.
        set(&mut db, 122, 200);
        w.tiles[12].extra = None;
        (db.records[2].on_frames, db.records[2].off_frames) = (vec![[1, 1], [2, 1]], vec![[5, 5]]);
        assert_eq!(at(&w, &db, 200), [5, 5]);
        w.tiles[12].flags = 0x40;
        assert_eq!([at(&w, &db, 0), at(&w, &db, 200)], [[1, 1], [2, 1]]);
    }

    #[test]
    fn locks_show_whose_they_are() {
        let lock = |owner, access: Vec<i32>, flags| crate::world::TileExtra::Lock(crate::world::LockData {
            modern_tail: None, flags, owner, access, guild: None,
        });
        let (mut w, _) = fixture();
        let tile = &mut w.tiles[12];
        tile.extra = Some(lock(7, vec![9], 0));
        assert_eq!([Some(7), Some(9), Some(8), None].map(|user| lock_look(tile, user)), [3, 1, 2, 2]);
        tile.foreground = 4994;
        tile.extra = Some(lock(7, vec![], 0x40));
        assert_eq!(lock_look(tile, Some(7)), 19);
    }

    #[test]
    fn laser_grid_heat_frames_come_from_the_tile_effect_timer() {
        let (mut w, _) = fixture();
        let db = crate::hazards::tests::database(u32::from(crate::hazards::LASER_GRID) + 1);
        w.tiles.iter_mut().for_each(|tile| (tile.foreground, tile.background) = (0, 0));
        w.tiles[12].foreground = crate::hazards::LASER_GRID;
        let sample = |w: &World, ms: u64| {
            timed_world_frame(
                w,
                &db,
                12,
                false,
                std::time::Duration::from_millis(ms),
            )
        };
        // Unarmed tile: the restarted cycle sits at the coolest cell.
        assert_eq!(sample(&w, 4_000), [7, 3]);
        for (deadline, expected) in [
            (7_000, 7),
            (6_812, 6),
            (6_500, 5),
            (5_500, 0),
            (5_000, 2),
            (4_000, 7),
        ] {
            w.tiles[12].effect_timer = std::time::Duration::from_millis(deadline);
            assert_eq!(sample(&w, 4_000), [expected, 3], "deadline {deadline}");
        }
        // Flags never drive the laser grid: 0x40 (IS_ON) is not part of it.
        w.tiles[12].flags = 0x40;
        assert_eq!(sample(&w, 4_000), [7, 3]);
    }

    #[test]
    #[ignore = "requires installed Growtopia cache"]
    fn installed_dynamic_frames() {
        use crate::render::{Canvas, Rect};
        let root =
            std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("Growtopia");
        let db = ItemDatabase::parse_offline(&std::fs::read(root.join("cache/items.dat")).unwrap())
            .unwrap();
        let (mut w, _) = fixture();
        let mut c = Canvas::new(256, 768);
        for (row, (id, step)) in [
            (696, 100),
            (1276, 150),
            (1240, 500),
            (598, 400),
            (248, 200),
            (4380, 100),
            (4368, 150),
            (4430, 200),
            (1362, 500),
            (1372, 300),
            (1598, 400),
            (454, 300),
        ]
        .into_iter()
        .enumerate()
        {
            let item = &db.records[id];
            let path = format!("game/{}", String::from_utf8_lossy(&item.texture));
            let t = crate::assets::load_texture(root.join("cache").join(&path))
                .or_else(|_| crate::assets::load_texture(root.join(&path)))
                .unwrap();
            w.tiles[12].foreground = id as u16;
            for col in 0..4 {
                w.tiles[12].flags = if col >= 2 { 64 } else { 0 };
                let f = timed_world_frame(
                    &w,
                    &db,
                    12,
                    false,
                    std::time::Duration::from_millis((col % 2) * step),
                );
                assert!(
                    (f[0] + 1) * 32 <= t.original_width && (f[1] + 1) * 32 <= t.original_height
                );
                c.blit(
                    &t,
                    Rect {
                        x: f[0] as f32 * 32.,
                        y: f[1] as f32 * 32.,
                        w: 32.,
                        h: 32.,
                    },
                    Rect {
                        x: col as f32 * 64.,
                        y: row as f32 * 64.,
                        w: 64.,
                        h: 64.,
                    },
                    [255; 4],
                    false,
                );
            }
        }
        c.write_png(std::path::Path::new("target/dynamic-frames.png"))
            .unwrap();
    }

    #[test]
    fn grass_reappears_after_break_and_disappears_after_placement() {
        let (mut w, db) = fixture();
        assert_eq!(world_frame(&w, &db, 12, false), [8, 20]);
        for i in 0..10 {
            w.tiles[i].foreground = 0;
        }
        assert_eq!(world_frame(&w, &db, 12, false), [9, 20]); // exposed continuous surface
        assert_eq!(world_frame(&w, &db, 17, false), [8, 20]); // underground remains plain
        w.tiles[7].foreground = 2;
        assert_eq!(world_frame(&w, &db, 12, false), [9, 22]); // covered; two missing diagonal corners
        w.tiles[7].foreground = 0;
        assert_eq!(world_frame(&w, &db, 12, false), [9, 20]);
        for t in &mut w.tiles {
            t.foreground = 0;
        }
        w.tiles[12].foreground = 2;
        assert_eq!(world_frame(&w, &db, 12, false), [12, 21]);
        assert_eq!(icon_frame(&db.records[2]), [12, 21]);
    }
    #[test]
    fn background_edges_boundaries_and_other_connection_modes() {
        let (mut w, mut db) = fixture();
        // World edges connect rather than introducing a seam at the map boundary.
        assert_eq!(world_frame(&w, &db, 0, false), [8, 20]);
        for t in &mut w.tiles {
            t.foreground = 0;
            t.background = 2;
        }
        assert_eq!(world_frame(&w, &db, 12, true), [8, 20]);
        for i in 0..10 {
            w.tiles[i].background = 0;
        }
        assert_eq!(world_frame(&w, &db, 12, true), [9, 20]);
        db.records[2].texture_type = 3;
        assert_eq!(world_frame(&w, &db, 12, true), [9, 20]); // both horizontal neighbors
        w.tiles[11].background = 0;
        assert_eq!(world_frame(&w, &db, 12, true), [8, 20]);
        w.tiles[13].background = 0;
        assert_eq!(world_frame(&w, &db, 12, true), [11, 20]);
        db.records[2].texture_type = 7;
        assert_eq!(world_frame(&w, &db, 12, true), [10, 20]); // below only
        db.records[2].texture_type = 5;
        assert_eq!(world_frame(&w, &db, 12, true), [10, 21]);
    }
    #[test]
    fn connection_exceptions_and_flip_matching() {
        let (mut w, db) = fixture();
        w.tiles[12].foreground = 0x13a8;
        assert!(connects(&w, &db, 2, 2, 2, false, 0, None));
        w.tiles[12].foreground = 2;
        w.tiles[12].flags = 0x20;
        assert!(!connects(&w, &db, 2, 2, 2, false, 0, Some(false)));
        assert!(connects(&w, &db, 2, 2, 2, false, 0, Some(true)));
        w.tiles[12].foreground = 18;
        w.tiles[12].flags = 0x800;
        assert!(connects(&w, &db, 2, 2, 2, false, 0, None));
        w.tiles[12].foreground = 19;
        assert!(!connects(&w, &db, 2, 2, 2, false, 0, None));
    }
    #[test]
    fn connection_pairs_added_in_563() {
        // 5.63 WorldTileMap::IsThis 1406c3190.
        let (mut w, db) = fixture();
        let mut joins = |id: u16, other: u16, direction: u8| {
            w.tiles[12].foreground = other;
            connects(&w, &db, 2, 2, id, false, direction, None)
        };
        assert!(joins(0x3f4e, 0x3f50, 0));
        assert!(joins(0x3f50, 0x3f4e, 1));
        assert!(joins(0x3a3c, 0x3a3e, 0));
        assert!(joins(0x3a3e, 0x3a3c, 2));
        assert!(joins(0x22e6, 0x22e4, 2));
        assert!(!joins(0x22e6, 0x22e4, 0));
        assert!(joins(0x245c, 0x245a, 2));
        assert!(!joins(0x245c, 0x245a, 1));
        assert!(joins(0x2098, 0x2342, 2));
        assert!(!joins(0x2098, 0x2342, 0));
        for id in [0x24a4, 0x24a8, 0x24aa] {
            for other in [0x24a4, 0x24a8, 0x24aa] {
                assert!(joins(id, other, 0));
            }
        }
        assert!(joins(0x2964, 0x29a8, 0));
        assert!(!joins(0x29a8, 0x2964, 0));
    }

    fn solid(width: u32, height: u32, rgba: [u8; 4]) -> crate::assets::TextureData {
        crate::assets::TextureData {
            key: Default::default(),
            width,
            height,
            original_width: width,
            original_height: height,
            rgba: rgba.repeat((width * height) as usize),
        }
    }

    /// RenderGUIItem / GetFramesFromItemInfo icon cells (5.43 `140aa3670`, 5.63 `1404385e4`,
    /// `140438eb6`).
    #[test]
    fn icon_frame_applies_storage_shoe_and_offhand_rules() {
        let mut it = item(10, 1);
        (it.texture_x, it.texture_y) = (2, 3);
        assert_eq!(icon_frame(&it), [2, 3]);
        it.texture_type = 6;
        assert_eq!(icon_frame(&it), [2, 3]);
        it.texture_type = 10;
        assert_eq!(icon_frame(&it), [5, 3]);
        it.texture_type = 0;
        assert_eq!(icon_frame(&it), [0, 0]);
        it.texture_type = 11;
        assert_eq!(icon_frame(&it), [0, 0]);
        // Shoes: clothes (action 20) on body part 3 double the row.
        it.texture_type = 1;
        (it.action, it.clothing_type) = (20, 3);
        assert_eq!(icon_frame(&it), [2, 6]);
        it.clothing_type = 2;
        assert_eq!(icon_frame(&it), [2, 3]);
        // Only clothes double the row.
        (it.action, it.clothing_type) = (1, 3);
        assert_eq!(icon_frame(&it), [2, 3]);
        // Visual effect 30 (OFFHAND) or item 3200 move one cell right.
        it.visual_effect = 30;
        assert_eq!(icon_frame(&it), [3, 3]);
        it.visual_effect = 0;
        it.id = 3200;
        assert_eq!(icon_frame(&it), [3, 3]);
        it.texture_type = 2;
        assert_eq!(icon_frame(&it), [7, 4]);
    }

    #[test]
    fn icon_source_prefers_the_icon_sheet_and_falls_back_to_the_main_sheet() {
        use crate::render::Rect;
        let q = |r: Rect| [r.x, r.y, r.w, r.h];
        let mut pick = item(98, 1);
        pick.texture = b"player_handitem.rttex".to_vec();
        (pick.action, pick.clothing_type, pick.texture_x, pick.texture_y) = (20, 5, 4, 0);
        assert_eq!(
            icon_texture_path("player_handitem.rttex").as_deref(),
            Some("game/player_handitem_icon.rttex")
        );
        assert_eq!(icon_texture_path("noextension"), None);
        let mut textures = std::collections::HashMap::new();
        textures.insert("game/player_handitem.rttex".to_owned(), solid(256, 256, [255, 0, 0, 255]));
        // No `_icon` file: the main sheet at the same cell.
        let (t, src) = icon_source(&textures, &pick).unwrap();
        assert_eq!(t.rgba[..4], [255, 0, 0, 255]);
        assert_eq!(q(src), [128., 0., 32., 32.]);
        textures.insert(
            "game/player_handitem_icon.rttex".to_owned(),
            solid(256, 256, [0, 0, 255, 255]),
        );
        let (t, src) = icon_source(&textures, &pick).unwrap();
        assert_eq!(t.rgba[..4], [0, 0, 255, 255]);
        assert_eq!(q(src), [128., 0., 32., 32.]);
        // draw_icon paints the icon sheet.
        let mut c = crate::render::Canvas::new(32, 32);
        draw_icon(&mut c, &textures, &pick, Rect { x: 0., y: 0., w: 32., h: 32. });
        assert_eq!(c.pixels[16 * 32 * 4 + 16 * 4..][..4], [0, 0, 255, 255]);

        // A long item (flags2 0x10000) without an `_icon` sheet keeps its 64x32 main frames;
        // with one, the icon sheet's 32x32 frames.
        let mut long = item(7424, 1);
        long.texture = b"player_longhanditem1.rttex".to_vec();
        (long.texture_x, long.texture_y) = (1, 2);
        let mut v9 = [0; 16];
        v9[0] = 0x50000;
        long.extension_v9 = Some(v9);
        textures.insert("game/player_longhanditem1.rttex".to_owned(), solid(256, 256, [9; 4]));
        let (_, src) = icon_source(&textures, &long).unwrap();
        assert_eq!(q(src), [64., 64., 64., 32.]);
        let dst = icon_destination(src, Rect { x: 0., y: 0., w: 32., h: 32. });
        assert_eq!(q(dst), [-16., 0., 64., 32.]);
        textures.insert("game/player_longhanditem1_icon.rttex".to_owned(), solid(256, 256, [7; 4]));
        let (_, src) = icon_source(&textures, &long).unwrap();
        assert_eq!(q(src), [32., 64., 32., 32.]);
        // Items 5020 and 8306 have 64x64 main frames.
        let mut big = item(5020, 1);
        big.texture = b"big.rttex".to_vec();
        (big.texture_x, big.texture_y) = (1, 1);
        textures.insert("game/big.rttex".to_owned(), solid(256, 256, [5; 4]));
        assert_eq!(q(icon_source(&textures, &big).unwrap().1), [64., 64., 64., 64.]);
    }

    /// RenderFrontArm calls GetTileSheetByID(id, false) (5.63 `140412627`): the held item stays
    /// on the main sheet even when an `_icon` sheet is loaded.
    #[test]
    fn held_item_keeps_the_main_sheet() {
        let (_, _, mut player) = crate::avatar::tests::scene();
        let mut db = ItemDatabase { version: 11, records: (0..99).map(|i| item(i, 1)).collect() };
        let pick = &mut db.records[98];
        pick.texture = b"player_handitem.rttex".to_vec();
        (pick.action, pick.clothing_type, pick.texture_x, pick.texture_y) = (20, 5, 4, 0);
        player.clothing = [0; 9];
        player.clothing[5] = 98;
        player.position = [16., 14.];
        let mut textures = std::collections::HashMap::new();
        textures.insert("game/player_handitem.rttex".to_owned(), solid(256, 256, [255, 0, 0, 255]));
        textures.insert(
            "game/player_handitem_icon.rttex".to_owned(),
            solid(256, 256, [0, 0, 255, 255]),
        );
        let mut c = crate::render::Canvas::new(128, 128);
        let camera = crate::avatar::Camera { origin: [0., 0.], zoom: 2. };
        crate::avatar_render::draw(&mut c, &textures, &camera, &player, &db);
        let px = |p: &[u8]| p[..3] == [255, 0, 0] && p[3] > 0;
        assert!(c.pixels.chunks_exact(4).any(px), "held item drew no main-sheet pixel");
        assert!(!c.pixels.chunks_exact(4).any(|p| p[2] > 200 && p[0] < 50 && p[3] > 0));
    }

    /// Installed 5.63 assets (read only): item 98's icon is the upright pick in
    /// `player_handitem_icon.rttex` cell (4,0), not the held pose of the main sheet.
    #[test]
    fn installed_pickaxe_icon_samples_the_icon_sheet() {
        let Some(root) = std::env::var_os("LOCALAPPDATA")
            .map(|v| std::path::PathBuf::from(v).join("Growtopia"))
            .filter(|r| r.join("cache/items.dat").is_file())
        else {
            return;
        };
        let load = |path: &str| {
            crate::assets::load_texture(root.join("cache").join(path))
                .or_else(|_| crate::assets::load_texture(root.join(path)))
                .ok()
        };
        let Some(icon) = load("game/player_handitem_icon.rttex") else { return };
        let db = ItemDatabase::parse_offline(&std::fs::read(root.join("cache/items.dat")).unwrap())
            .unwrap();
        let mut textures = std::collections::HashMap::new();
        textures.insert("game/player_handitem.rttex".to_owned(), load("game/player_handitem.rttex").unwrap());
        textures.insert("game/player_handitem_icon.rttex".to_owned(), icon);
        let bbox = |item: &ItemInfo| {
            let (t, src) = icon_source(&textures, item).unwrap();
            assert!(std::ptr::eq(t, &textures["game/player_handitem_icon.rttex"]));
            let (mut x0, mut y0, mut x1, mut y1) = (32, 32, 0, 0);
            for y in 0..32 {
                for x in 0..32 {
                    // RTTEX rows start at the bottom (OpenGL origin), as Canvas samples them.
                    let (px, py) = (src.x as usize + x, src.y as usize + y);
                    let row = t.height as usize - 1 - py;
                    if t.rgba[(row * t.width as usize + px) * 4 + 3] > 0 {
                        (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
                    }
                }
            }
            (src, [x0, y0, x1, y1])
        };
        let (src, b) = bbox(&db.records[98]);
        assert_eq!([src.x, src.y], [128., 0.]);
        // Opaque box measured in the evidence (results-2026-12-19.txt): (9, 9)-(22, 24).
        assert_eq!(b, [9, 9, 22, 24]);
        let (src, b) = bbox(&db.records[1438]);
        assert_eq!([src.x, src.y], [128., 224.]);
        assert_eq!(b, [8, 7, 23, 24]);
    }
}
