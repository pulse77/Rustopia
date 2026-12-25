//! The panels of a dungeon (`GameData/UI/DungeonWorldUI`) and the installed lists its numbers
//! refer to. The rules live in `dungeon.rs`, the NPCs in `npc_renderers.rs`.
//!
//! 5.63: players panel `140b77560`, souls `140b77d20` and `140b77ce0`, backpack `140b77d60`.
//! Sizes and colours are those of the installed rcss file, in dp.
use crate::{
    assets::TextureData,
    avatar::{Camera, Players},
    dungeon::{Dungeon, Member},
    item_renderer::{Node, flag, number, parse},
    items::ItemDatabase,
    npc_renderers::{folder, looks, setting},
    render::{Action, Canvas, Hit, Rect, Resources},
};
use std::{
    collections::{BTreeMap, HashMap},
    sync::OnceLock,
    time::Duration,
};

const WHITE: [u8; 4] = [255; 4];

// ---------------------------------------------------------------- lists

/// An ability of `SpecialAbilitiesAndBuffs.xml`.
#[derive(Debug)]
pub struct Ability {
    pub slot: Option<String>,
    pub temporary: bool,
    /// The abilities a group stands for.
    pub parts: Vec<String>,
    pub kind: Kind,
}
#[derive(Debug)]
pub enum Kind {
    /// A punch fires one of these effects, by level.
    Fire { reload: Duration, effects: Vec<String> },
    /// Only the server acts on it.
    Other,
}
pub fn read_abilities(xml: &str) -> Result<BTreeMap<String, Ability>, String> {
    let read = |buff: &Node| {
        let kind = if buff.get("Type") == Some("FireProjectile") {
            let reload = setting(buff, "timeoutMilliseconds").map_or(0., |t| number(&t)).clamp(0., 60_000.);
            let effects = setting(buff, "particleType").unwrap_or_default();
            Kind::Fire {
                reload: Duration::from_millis(reload as u64),
                effects: effects.split('|').filter(|n| !n.is_empty()).map(str::to_owned).collect(),
            }
        } else {
            Kind::Other
        };
        let parts = buff.child("SubBuffs").map_or("", |p| p.text.as_str()).split(',').map(str::trim);
        let ability = Ability {
            slot: setting(buff, "abilitySlot").filter(|s| !s.is_empty()),
            temporary: setting(buff, "Temporary").is_some_and(|t| flag(&t)),
            parts: parts.filter(|p| !p.is_empty()).map(str::to_owned).collect(),
            kind,
        };
        Some((buff.get("Name")?.to_owned(), ability))
    };
    Ok(parse(xml)?.children.iter().filter(|n| n.tag == "Buff").filter_map(read).collect())
}
/// Read once; empty without an installed game.
pub fn abilities() -> &'static BTreeMap<String, Ability> {
    static FILE: OnceLock<BTreeMap<String, Ability>> = OnceLock::new();
    FILE.get_or_init(|| {
        let path = crate::storage::game_files("GameData/SpecialAbilitiesAndBuffs/SpecialAbilitiesAndBuffs.xml").next();
        let text = path.and_then(|p| std::fs::read_to_string(p).ok());
        text.and_then(|t| read_abilities(&t).ok()).unwrap_or_default()
    })
}
/// What the server's numbers mean when it sent no list, in the order of `dungeon::Names`.
pub fn installed_names(list: usize) -> &'static [String] {
    static LISTS: OnceLock<[Vec<String>; 3]> = OnceLock::new();
    let lists = LISTS.get_or_init(|| {
        let mut effects: Vec<_> = folder("GameData/WorldRenderers").iter().map(|f| f.name("name")).collect();
        effects.sort();
        [looks().keys().cloned().collect(), effects, abilities().keys().cloned().collect()]
    });
    &lists[list]
}

pub fn draw_npcs(
    c: &mut Canvas,
    textures: &HashMap<String, TextureData>,
    camera: &Camera,
    dungeon: &Dungeon,
    front: bool,
) {
    for layer in dungeon.npcs.values().flat_map(|n| n.layers(front)) {
        layer.draw(c, textures, camera, WHITE);
    }
}

// ---------------------------------------------------------------- panels

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Click {
    /// Shows or hides the other players.
    Players,
    Backpack,
}

const SOULS: &str = "interface/large/gui_store_souls_top.rttex";
const SOULS_ICON: &str = "interface/large/gui_store_souls_icon_top.rttex";
const LIFE: &str = "game/particles11.rttex";
const BAR_BACK: &str = "interface/large/gui_event_health_bar_bg.rttex";
const BAR: &str = "interface/large/gui_event_health_bar_fg.rttex";
const ARROW: &str = "interface/large/event_arrow.rttex";
const BACKPACK: &str = "interface/large/event_button4.rttex";
/// Loaded while a dungeon is shown.
pub const ART: [&str; 7] = [SOULS, SOULS_ICON, LIFE, BAR_BACK, BAR, ARROW, BACKPACK];
const BORDER: &str = "game/gui_box_white.rttex";
const FILL: &str = "game/gui_box_upwhite.rttex";
const RED: [u8; 4] = [148, 29, 2, 255];
const DARK: [u8; 4] = [102, 5, 0, 255];
const GREEN: [u8; 4] = [20, 174, 92, 255];

/// Where the parts of the left panel lie: x, y, width and height in dp.
#[derive(Clone, Debug, PartialEq)]
pub struct Panel {
    pub souls: [f32; 4],
    pub main: [f32; 4],
    pub others: Vec<[f32; 4]>,
    pub arrow: Option<[f32; 4]>,
    pub backpack: [f32; 4],
}
pub fn panel(members: &[Member], expanded: bool) -> Panel {
    const EDGE: f32 = 8.;
    const BOX: f32 = 78.;
    let top = EDGE + 10. + 34. + 10.;
    let others = members.iter().filter(|m| !m.local).count();
    let left = EDGE + BOX - 5. + 25.;
    Panel {
        souls: [EDGE, EDGE + 10., 160., 34.],
        main: [EDGE, top, BOX, BOX],
        others: (0..if expanded { others } else { 0 }).map(|i| [left + 75. * i as f32, top, 70., 70.]).collect(),
        arrow: (others > 0).then_some([EDGE + BOX * 0.73, top + BOX * 0.25, BOX * 0.5, BOX * 0.5]),
        backpack: [EDGE, top + 140. + 10., 70., 70.],
    }
}
pub fn thousands(value: i32) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut out = String::from(if value < 0 { "-" } else { "" });
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    out
}
/// A name without its colour codes.
pub fn plain(name: &str) -> String {
    let mut out = String::new();
    let mut letters = name.chars();
    while let Some(letter) = letters.next() {
        if letter == '`' {
            letters.next();
        } else {
            out.push(letter);
        }
    }
    out
}

struct Hud<'a> {
    c: &'a mut Canvas,
    res: &'a Resources,
    /// Pixels per dp.
    s: f32,
}
impl Hud<'_> {
    fn rect(&self, [x, y, w, h]: [f32; 4]) -> Rect {
        Rect { x: x * self.s, y: y * self.s, w: w * self.s, h: h * self.s }
    }
    fn image(&mut self, name: &str, [x, y, w, h]: [f32; 4], dst: [f32; 4], tint: [u8; 4]) {
        let dst = self.rect(dst);
        if let Some(texture) = self.res.textures.get(name) {
            self.c.blit(texture, Rect { x, y, w, h }, dst, tint, true);
        }
    }
    fn frame(&mut self, name: &str, dst: [f32; 4], tint: [u8; 4]) {
        let dst = self.rect(dst);
        if let Some(texture) = self.res.textures.get(name) {
            self.c.nine_slice(texture, dst, tint, 8. * self.s);
        }
    }
    /// The two ends of a bar, six wide, and the middle that fills the rest.
    fn bar(&mut self, name: &str, high: f32, [x, y, w, h]: [f32; 4], tint: [u8; 4]) {
        let end = 6_f32.min(w * 0.5);
        self.image(name, [0., 0., 6., high], [x, y, end, h], tint);
        self.image(name, [8., 0., 2., high], [x + end, y, w - 2. * end, h], tint);
        self.image(name, [11., 0., 6., high], [x + w - end, y, end, h], tint);
    }
    /// Text in the middle of a box, narrowed to it.
    fn centred(&mut self, text: &str, [x, y, w, h]: [f32; 4], size: f32) {
        let (font, scale) = self.res.font(size * self.s);
        let scale = scale * (w * self.s / font.text_width(text, scale).max(1.)).min(1.);
        let left = (x + w * 0.5) * self.s - font.text_width(text, scale) * 0.5;
        self.c.text(font, text, left, (y + (h - size) * 0.5) * self.s, scale, WHITE, true);
    }
}
/// The name plate over the lower edge of a player's box, then the life badge and the health.
fn plate([x, y, w, h]: [f32; 4]) -> [[f32; 4]; 3] {
    let name = [x, y + h * 1.02 - w * 0.12, w, h * 0.45];
    let below = name[1] + name[3];
    [name, [x, below, w * 0.45, w * 0.45], [x + w * 0.2, below + w * 0.08, w * 0.75, h * 0.1]]
}

/// The panels, and where they can be pressed.
pub fn draw_hud(
    c: &mut Canvas,
    res: &Resources,
    textures: &HashMap<String, TextureData>,
    players: &Players,
    db: &ItemDatabase,
    now: Duration,
) {
    let dungeon = &players.dungeon;
    let s = crate::auction_view::unit(c.width as f32, c.height as f32, 1.);
    let place = panel(&dungeon.members, dungeon.expanded);
    let mut hud = Hud { c, res, s };
    let [x, y, _, h] = place.souls;
    hud.frame(SOULS, place.souls, WHITE);
    let side = hud.rect([x, y + 1., 40., 32.]);
    hud.c.rect(side, RED);
    if let Some(icon) = res.textures.get(SOULS_ICON) {
        let at = hud.rect([x + 6., y + 3., 28., 28.]);
        hud.c.texture(icon, at, WHITE);
    }
    let (font, scale) = res.font(24. * s);
    let souls = thousands(dungeon.souls);
    hud.c.text(font, &souls, (x + 48.) * s, (y + (h - 24.) * 0.5) * s, scale, WHITE, true);

    let member = |hud: &mut Hud, member: &Member, at: [f32; 4], name_size: f32, lives_size: f32| {
        let [x, y, w, h] = at;
        hud.frame(FILL, [x, y + w * 0.02, w, h], DARK);
        if let Some(player) = players.actors.get(&i32::from(member.net_id)) {
            // PlayerPortret: the avatar's 32 pixels over 73% of the box.
            let zoom = w * 0.73 * hud.s / 32.;
            let middle = player.center_point();
            let to = [(x + w * 0.485) * hud.s, (y + h * 0.505) * hud.s];
            let camera = Camera { origin: [middle[0] - to[0] / zoom, middle[1] - to[1] / zoom], zoom };
            crate::avatar_render::draw_pass(hud.c, textures, &camera, player, db, false, now);
        }
        hud.frame(BORDER, [x, y + w * 0.02, w, h], RED);
        let [name, badge, bar] = plate(at);
        hud.frame(FILL, name, RED);
        hud.centred(&member.name, [name[0] + w * 0.06, name[1], w * 0.84, name[3]], name_size);
        hud.bar(BAR_BACK, 11., bar, WHITE);
        if member.health > 0 {
            let wide = (bar[2] * f32::from(member.health) / 255.).clamp(15., bar[2]);
            hud.bar(BAR, 9., [bar[0], bar[1], wide, bar[3]], GREEN);
        }
        hud.image(LIFE, [68., 582., 25., 25.], badge, RED);
        hud.centred(&member.lives.to_string(), badge, lives_size);
    };
    let others = dungeon.members.iter().filter(|m| !m.local);
    for (other, &at) in others.zip(&place.others) {
        member(&mut hud, other, at, 14., 15.);
    }
    if let Some(local) = dungeon.members.iter().find(|m| m.local) {
        member(&mut hud, local, place.main, 16., 17.);
    }
    if let Some(at) = place.arrow {
        // The picture at 0 is `rotated`, for a closed list.
        hud.image(ARROW, [if dungeon.expanded { 64. } else { 0. }, 0., 64., 64.], at, WHITE);
        let rect = hud.rect(place.main);
        hud.c.hits.push(Hit { rect, action: Action::Dungeon(Click::Players) });
    }
    hud.image(BACKPACK, [256., 128., 128., 128.], place.backpack, WHITE);
    let rect = hud.rect(place.backpack);
    hud.c.hits.push(Hit { rect, action: Action::Dungeon(Click::Backpack) });
}

#[cfg(test)]
#[path = "dungeon_view_tests.rs"]
mod tests;
