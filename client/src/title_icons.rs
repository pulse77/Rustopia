// SPDX-License-Identifier: MIT
//! The title pictures beside a player's name and the custom wrench marker.
//! 5.63: NetAvatar::SetTitleIcon `140522840`, OnNameChanged `14050f440`, TitleManager add
//! `140a0aa60` and remove `140a0af10`, the JSON reader `140a0b750` with its wrench part
//! `140a0beb0`, the picture `140a0af50` and its places in DrawPlayerNameLabel `140506950`.
use crate::assets::TextureData;
use crate::avatar::CountryBadges;
use crate::items::ItemDatabase;
use crate::render::{Canvas, Rect, WHITE};
use std::collections::HashMap;
use std::time::Duration;

type Textures = HashMap<String, TextureData>;

/// TitleManager keeps a fixed array of this many players.
const SLOTS: i32 = 0x100;
/// From this server protocol on the text is JSON; before it, `texture|x|y`.
const JSON_PROTOCOL: u32 = 0xce;
/// The emoticon whose size places the pictures ("(pizza)"), as the server maps it.
const MEASURE: char = '\u{129}';

/// One cell of a sheet: an item's own sheet, or a file the server names.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Picture {
    Item(u16),
    File { name: String, cell: [i32; 2] },
}

#[derive(Clone, Debug, PartialEq)]
struct Title {
    picture: Option<Picture>,
    /// 0 both sides, 1 left only, 2 right only.
    side: i32,
    scale: f32,
    legendary: bool,
    smooth: bool,
    /// `BlendMode`; only adding differs from the usual way here.
    additive: bool,
    wrench: Option<u16>,
    wrench_front: Option<u16>,
    /// The front part swings with a super supporter's wrench.
    front_swings: bool,
}

impl Default for Title {
    fn default() -> Self {
        Self {
            picture: None,
            side: 0,
            scale: 1.,
            legendary: false,
            smooth: false,
            additive: false,
            wrench: None,
            wrench_front: None,
            front_swings: false,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct TitleIcons {
    titles: HashMap<i32, Title>,
}

/// Where a name was drawn, in canvas pixels.
#[derive(Clone, Copy, Debug)]
pub struct Name {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// Pixels per font unit of the name.
    pub scale: f32,
}

fn game_file(name: &str) -> String {
    if name.contains('/') { name.to_owned() } else { format!("game/{name}") }
}

/// The original stops at a missing item, so only existing ids count.
fn item_id(value: &serde_json::Value, items: Option<&ItemDatabase>) -> Option<u16> {
    let id = u16::try_from(value.as_i64()?).ok().filter(|&id| id > 0)?;
    items.is_none_or(|db| db.records.len() > usize::from(id)).then_some(id)
}

/// `texture|x|y`. Read in 5.43 only (TitleData's constructor).
fn parse_old(text: &str) -> Option<Title> {
    let mut parts = text.split('|');
    let name = parts.next().filter(|name| !name.is_empty())?;
    let mut number = || parts.next().and_then(|v| v.trim().parse().ok()).unwrap_or(0);
    let cell = [number(), number()];
    Some(Title { picture: Some(Picture::File { name: game_file(name), cell }), ..Title::default() })
}

/// The slot and the title. The text must be JSON and name its slot in PlayerWorldID.
fn parse_json(text: &[u8], items: Option<&ItemDatabase>) -> Option<(i32, Title)> {
    let json: serde_json::Value = serde_json::from_slice(text).ok()?;
    let slot = json.get("PlayerWorldID")?.as_i64()?;
    let slot = i32::try_from(slot).ok().filter(|slot| (0..SLOTS).contains(slot))?;
    let mut title = Title::default();
    // `140a0bb2d`: with a texture of its own the item and its settings are not read.
    if let Some(name) = json.get("TitleTexture") {
        let name = name.as_str().unwrap_or_default();
        let mut cell = [0; 2];
        let text = json["TitleTextureCoordinates"].as_str().unwrap_or("0,0");
        for (out, part) in cell.iter_mut().zip(text.split(',')) {
            *out = part.trim().parse().unwrap_or(0);
        }
        title.picture = (!name.is_empty()).then(|| Picture::File { name: game_file(name), cell });
    } else if let Some(id) = item_id(&json["TitleIconID"], items) {
        title.picture = Some(Picture::Item(id));
        title.side = json["RenderType"].as_i64().unwrap_or(0) as i32;
        title.scale = json["RenderScale"].as_f64().map_or(1., |v| v as f32);
        title.legendary = json["IsLegendary"].as_bool().unwrap_or(false);
        title.smooth = json["EnableSmoothing"].as_bool().unwrap_or(false);
        // `140a0ba5a` looks the name up; whether with its first part was not seen.
        let blend = json["BlendMode"].as_str().unwrap_or_default();
        title.additive = blend.trim_start_matches("BLENDING_") == "ADDITIVE";
    }
    let wrench = &json["WrenchCustomization"];
    title.wrench = item_id(&wrench["WrenchIconID"], items);
    title.wrench_front = item_id(&wrench["WrenchForegroundID"], items);
    title.front_swings = wrench["WrenchForegroundCanRotate"].as_bool().unwrap_or(false);
    Some((slot, title))
}

/// |SinPulse(ms)|, the slow swelling of special names.
fn swell(now: Duration, ms: f32) -> f32 {
    crate::world_view::sin_pulse_by_ms(now, ms).abs()
}

impl TitleIcons {
    /// The spawn's `titleIcon` field, or OnNameChanged's second value. An empty text removes
    /// the title; a text that cannot be read changes nothing.
    pub fn set(&mut self, net_id: i32, text: &[u8], protocol: u32, items: Option<&ItemDatabase>) {
        if text.is_empty() {
            self.titles.remove(&net_id);
        } else if !(0..SLOTS).contains(&net_id) {
        } else if protocol < JSON_PROTOCOL {
            if let Some(title) = parse_old(&String::from_utf8_lossy(text)) {
                self.titles.insert(net_id, title);
            }
        } else if let Some((slot, title)) = parse_json(text, items) {
            self.titles.insert(slot, title);
        }
    }

    /// Pictures the server named, for `Resources::load_art`.
    pub fn files(&self) -> Vec<String> {
        let name = |title: &Title| match &title.picture {
            Some(Picture::File { name, .. }) => Some(name.clone()),
            _ => None,
        };
        self.titles.values().filter_map(name).collect()
    }

    /// The name's changing colour under a legendary title, in place of white.
    pub fn name_colour(&self, net_id: i32, now: Duration) -> Option<[u8; 4]> {
        self.titles.get(&net_id).filter(|title| title.legendary)?;
        let part = |ms| (swell(now, ms) * 127. + 128.) as u8;
        Some([part(20000.), part(12000.), part(16000.), 255])
    }

    /// Draws the pictures on both sides of a name. Returns how far the wrench marker moves
    /// to the right.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        c: &mut Canvas,
        art: [&Textures; 2],
        items: &ItemDatabase,
        font: &crate::assets::BitmapFont,
        net_id: i32,
        name: Name,
        badges: CountryBadges,
        now: Duration,
    ) -> [f32; 2] {
        let Some(title) = self.titles.get(&net_id) else { return [0.; 2] };
        let Some((texture, src)) = title.picture.as_ref().and_then(|p| find(art, items, p)) else {
            return [0.; 2];
        };
        let measured = font.text_width(MEASURE.encode_utf8(&mut [0; 4]), name.scale * 2.);
        let em = if measured > 0. { measured } else { name.height * 2. };
        let pulse = pulse(title, badges, now);
        let before = std::mem::replace(&mut c.additive, title.additive);
        for (rect, flipped) in places(title, name, em, pulse) {
            c.blit_oriented(texture, src, rect, WHITE, title.smooth, flipped);
        }
        c.additive = before;
        shift(title, em)
    }

    /// Draws the title's own wrench over `rect` in place of the usual marker. False when the
    /// player has none and the usual one is wanted. `supporter` is the place, colour and angle of a
    /// super supporter's wrench, which takes the colour of the picture's seed (5.63 `140506950`).
    pub fn draw_wrench(
        &self,
        c: &mut Canvas,
        art: [&Textures; 2],
        items: &ItemDatabase,
        net_id: i32,
        rect: Rect,
        alpha: u8,
        supporter: Option<(Rect, [u8; 4], f32)>,
    ) -> bool {
        let Some(title) = self.titles.get(&net_id) else { return false };
        let cell = |id: Option<u16>| find(art, items, &Picture::Item(id?));
        let usual = || {
            let texture = art.iter().find_map(|art| art.get("game/tile_grid_overlay.rttex"))?;
            Some((texture, Rect { x: 64., y: 0., w: 32., h: 32. }))
        };
        let front = cell(title.wrench_front);
        let own = cell(title.wrench);
        if own.is_none() && front.is_none() {
            return false;
        }
        let (rect, mut tint, angle) = supporter.unwrap_or((rect, [255, 255, 255, alpha], 0.));
        if supporter.is_some() && own.is_some() {
            let seed = title.wrench.and_then(|id| items.records.get(usize::from(id) + 1));
            if let Some(colour) = seed.map(|seed| seed.seed_color).filter(|colour| *colour != 0) {
                let [r, g, b] = crate::tile_hit_effects::tint(colour).map(|part| (part * 255.) as u8);
                tint = [r, g, b, tint[3]];
            }
        }
        let middle = [rect.x + rect.w * 0.5, rect.y + rect.h * 0.5];
        if let Some((texture, src)) = own.or_else(usual) {
            c.blit_rotated(texture, src, rect, tint, false, angle, middle);
        }
        if let Some((texture, src)) = front {
            let angle = if title.front_swings { angle } else { 0. };
            c.blit_rotated(texture, src, rect, WHITE, false, angle, middle);
        }
        true
    }
}

/// The sheet and cell of a picture. Cells are 32 pixels.
fn find<'a>(
    art: [&'a Textures; 2],
    items: &ItemDatabase,
    picture: &Picture,
) -> Option<(&'a TextureData, Rect)> {
    let (name, [x, y]) = match picture {
        Picture::File { name, cell } => (name.clone(), *cell),
        Picture::Item(id) => {
            let item = items.records.get(usize::from(*id))?;
            let sheet = String::from_utf8_lossy(&item.texture);
            (format!("game/{sheet}"), [item.texture_x.into(), item.texture_y.into()])
        }
    };
    let texture = art.iter().find_map(|art| art.get(&name))?;
    Some((texture, Rect { x: x as f32 * 32., y: y as f32 * 32., w: 32., h: 32. }))
}

/// A maximum-level name swells by a sixth; a donor's does so from nine tenths, unless the
/// title is legendary.
fn pulse(title: &Title, badges: CountryBadges, now: Duration) -> f32 {
    let base = match (badges.donor, title.legendary) {
        (_, true) => return 1.,
        (true, _) => 0.9,
        _ if badges.max_level => 1.,
        _ => return 1.,
    };
    base + swell(now, 8000.) * 0.175
}

/// Where the pictures go, and which of them is mirrored. `em` is the width of the measuring
/// emoticon at twice the name's size.
fn places(title: &Title, name: Name, em: f32, pulse: f32) -> Vec<(Rect, bool)> {
    let size = 32. * 1.3 * name.scale * title.scale * pulse;
    // Placed by its left edge and vertical middle.
    let at = |x: f32| Rect { x, y: name.y + (name.height - size) * 0.5, w: size, h: size };
    let mut out = Vec::new();
    if matches!(title.side, 0 | 1) {
        out.push((at(name.x - em * 0.9 * title.scale), false));
    }
    if matches!(title.side, 0 | 2) {
        out.push((at(name.x + name.width * pulse + 5.), true));
    }
    out
}

/// What comes after the name makes room for the pictures, and then what stands before it.
fn shift(title: &Title, em: f32) -> [f32; 2] {
    let shares = match title.side {
        1 => [0.25, 1.3],
        2 => [0.9, 1.],
        _ => [1.25, 2.15],
    };
    shares.map(|share| em * title.scale * share)
}

#[cfg(test)]
#[path = "title_icons_tests.rs"]
mod tests;
