//! The name over an avatar and what stands beside it: `NetAvatar::DrawPlayerNameLabel` (5.43
//! `140b73990`, 5.63 `140506950`).
//!
//! The name keeps its size on the screen when the camera zooms: the window holds 46 lines of it
//! (`GetLinesPerScreen` of a tablet-sized screen, which Windows desktops count as; the 5.63
//! client at 1024x768 draws "Pulse" 36 pixels wide). The original also never enlarges its font,
//! which would stop the growth at windows taller than 1380 pixels; it does not know the
//! desktop's scaling though, so here the share of the window counts.
use crate::{
    assets::TextureData,
    avatar::{Camera, Player},
    avatar_styles, battle,
    clothing::name_height,
    items::ItemDatabase,
    render::{Canvas, Rect, Resources, WHITE},
};
use std::{collections::HashMap, time::Duration};

const SUPER_SUPPORTER: u32 = 1 << 24;
/// Avatars with one of these wear the sixth battle icon.
const BATTLE_MARKS: u32 = 3 << 21;
const GOBLIN_MASK: u16 = 4260;

/// Lines of names a window holds.
fn lines(player: &Player, width: f32) -> f32 {
    let phone = cfg!(any(target_os = "ios", target_os = "android"));
    let lines = match phone {
        true if width > 2300. => 28.,
        _ => 46.,
    };
    if player.badges.master || player.name.len() >= 12 && player.name.ends_with(" of Legend``") {
        lines * 0.6
    } else if player.state[0] & SUPER_SUPPORTER != 0 {
        lines * 0.8
    } else {
        lines
    }
}

/// Whether the guild shows beside the name: for oneself a setting, for others the server's word.
fn shows_guild(player: &Player, hide_own: bool) -> bool {
    if player.local { !hide_own } else { player.badges.show_guild }
}

/// The text over `player`; `lives` are those of an adventure.
pub fn text(player: &Player, lives: &str, hide_own_guild: bool) -> String {
    let name = if player.looks()[4] == GOBLIN_MASK { "`9*Present Goblin*``" } else { &player.name };
    // `GuildRoleToShortString`
    let role = match player.extra.guild[3] {
        1 => " `9(GE)``",
        2 => " `6(GC)``",
        3 => " `e(GL)``",
        _ => "",
    };
    format!("{name}{lives}{}", if shows_guild(player, hide_own_guild) { role } else { "" })
}

/// Where a name is, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Label {
    /// The middle of the text before the flag makes room.
    pub middle: [f32; 2],
    /// Its left upper corner.
    pub at: [f32; 2],
    pub width: f32,
    /// From its top to the lowest letter; the flag and the wrench have this size.
    pub height: f32,
    /// The line of the font.
    pub line: f32,
    /// One pixel of a 1024x768 window.
    pub unit: [f32; 2],
}

/// `text` is what the text measures in lines of its font, `world` the world's size in tiles.
pub fn place(player: &Player, world: [u32; 2], camera: &Camera, view: [f32; 2], text: [f32; 2]) -> Label {
    let line = view[1] / lines(player, view[0]);
    let [width, height] = text.map(|v| v * line);
    let up = player.wardrobe.name_offset() + name_height::offset(player);
    let centre = player.visual_position();
    let end = world.map(|tiles| tiles as f32 * 32.);
    let x = centre[0].max(width * 0.5).min(end[0] - width * 0.5);
    let y = (centre[1] - 32. - up).max(height).min(end[1] - height * 0.5);
    let middle = camera.project([x, y]);
    let room = if player.country.is_some() { height * 0.5 } else { 0. };
    Label {
        middle,
        at: [(middle[0] - width * 0.5 + room).round(), (middle[1] - height * 0.5).round()],
        width,
        height,
        line,
        unit: [view[0] / 1024., view[1] / 768.],
    }
}

/// The flag, the guild's emblem or the battle icon left of `pen`, then the icon of a role.
pub struct Beside<'a> {
    pub textures: &'a HashMap<String, TextureData>,
    pub res: &'a Resources,
    pub db: &'a ItemDatabase,
    pub battle: bool,
    pub hide_own_guild: bool,
    pub now: Duration,
}
impl Beside<'_> {
    pub fn draw(&self, c: &mut Canvas, player: &Player, label: &Label, pen: [f32; 2]) {
        let gap = 7. * label.unit[0];
        let height = label.height;
        let big = if player.state[0] & SUPER_SUPPORTER != 0 { 1.25 } else { 1. };
        let country = player.country.as_ref();
        let flag = country.and_then(|code| self.res.textures.get(&format!("interface/flags/{code}.rttex")));
        let [_, _, emblem, _] = player.extra.guild;
        let team = player.extra.battle.team;
        let mut pen = pen;
        if self.battle && team < 5 || player.state[0] & BATTLE_MARKS != 0 {
            pen[0] -= gap;
            if let Some(icons) = self.res.textures.get(battle::ICONS) {
                let dst = Rect { x: pen[0] - height, y: pen[1], w: height, h: height };
                let own = if self.battle { team.min(5) } else { 5 };
                c.blit(icons, battle::icon(own), dst, WHITE, false);
            }
        } else if shows_guild(player, self.hide_own_guild) && player.extra.guild[0] != 0 && emblem != 0 {
            pen = self.emblem(c, emblem, height * 1.5, [pen[0] - gap, pen[1]]);
        } else if let Some(flag) = flag {
            let wide = height * flag.original_width as f32 / flag.original_height.max(1) as f32;
            pen = [pen[0] - gap - wide * 0.5, pen[1] + height * 0.5];
            let [w, h] = [wide * big, height * big];
            c.texture(flag, Rect { x: pen[0] - w * 0.5, y: pen[1] - h * 0.5, w, h }, WHITE);
        }
        let Some(role) = player.styles.role_icon else { return };
        for icon in avatar_styles::role_icon(player, role, pen, height, gap, self.now) {
            if let Some(texture) = icon.sheet.map_or(flag, |sheet| self.textures.get(sheet)) {
                let additive = std::mem::replace(&mut c.additive, icon.additive);
                c.texture(texture, icon.rect, icon.tint);
                c.additive = additive;
            }
        }
    }

    /// The two items of a guild's emblem, `edge` pixels wide, left of `right`. Gives the corner
    /// of the last one.
    fn emblem(&self, c: &mut Canvas, emblem: u32, edge: f32, right: [f32; 2]) -> [f32; 2] {
        let at = [right[0] - edge, right[1] - edge * 0.25];
        let mut corner = at;
        let items = match [emblem >> 16, emblem & 0xffff] {
            [0, only] => vec![(only, 1.)],
            [back, front] => vec![(back, 1.), (front, 0.6)],
        };
        for (id, part) in items {
            let size = edge * part;
            corner = at.map(|v| v + (edge - size) * 0.5);
            if let Some(item) = self.db.records.get(id as usize) {
                let rect = Rect { x: corner[0], y: corner[1], w: size, h: size };
                crate::tile_visuals::draw_icon(c, self.textures, item, rect);
            }
        }
        corner
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEW: [f32; 2] = [1024., 768.];

    fn player() -> Player {
        let mut player = crate::avatar::tests::scene().2;
        player.name = "Pulse".into();
        player.clothing = [0; 9];
        player.country = None;
        player.position = [320., 320.];
        player
    }
    fn camera(zoom: f32) -> Camera {
        Camera { origin: [100., 100.], zoom }
    }

    #[test]
    fn a_name_keeps_its_size_when_the_camera_zooms() {
        let p = player();
        let at = |zoom| place(&p, [100, 60], &camera(zoom), VIEW, [2., 1.]);
        assert_eq!(at(2.).height, 768. / 46.);
        assert_eq!(at(2.).height, at(0.5).height);
        // 32 pixels of the world above the middle of the body.
        let middle = camera(2.).project([p.center_point()[0], p.center_point()[1] - 32.]);
        assert_eq!(at(2.).middle, middle);
    }

    #[test]
    fn legends_and_supporters_are_larger() {
        let mut p = player();
        let height = |p: &Player| place(p, [100, 60], &camera(2.), VIEW, [2., 1.]).height;
        let plain = height(&p);
        p.state[0] |= SUPER_SUPPORTER;
        assert!((height(&p) / plain - 1.25).abs() < 1e-4);
        p.badges.master = true;
        assert!((height(&p) / plain - 1. / 0.6).abs() < 1e-4);
    }

    #[test]
    fn a_name_stays_inside_the_world() {
        let mut p = player();
        p.position = [0., 0.];
        let label = place(&p, [100, 60], &camera(2.), VIEW, [4., 1.]);
        assert_eq!(label.middle, camera(2.).project([label.width * 0.5, label.height]));
    }

    #[test]
    fn a_flag_moves_the_name_by_half_a_line() {
        let mut p = player();
        let bare = place(&p, [100, 60], &camera(2.), VIEW, [2., 1.]);
        p.country = Some("us".into());
        let moved = place(&p, [100, 60], &camera(2.), VIEW, [2., 1.]);
        assert!((moved.at[0] - bare.at[0] - bare.height * 0.5).abs() <= 1.);
    }

    #[test]
    fn guild_officers_and_goblins_have_their_own_text() {
        let mut p = player();
        p.local = false;
        p.extra.guild = [5, 1, 0, 2];
        assert_eq!(text(&p, "", false), "Pulse");
        p.badges.show_guild = true;
        assert_eq!(text(&p, "", false), "Pulse `6(GC)``");
        p.local = true;
        assert_eq!(text(&p, " `1(3 lives)``", true), "Pulse `1(3 lives)``");
        p.clothing[4] = GOBLIN_MASK;
        assert_eq!(text(&p, "", true), "`9*Present Goblin*``");
    }

    /// Names with the installed game's art (read only): `target/names-*.png`.
    #[test]
    #[ignore = "writes a picture from the installed game's art"]
    fn picture_of_names() {
        let root = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("Growtopia");
        let db = ItemDatabase::parse_offline(&std::fs::read(root.join("cache/items.dat")).unwrap()).unwrap();
        let res = Resources::load(&root).unwrap();
        let (mut world, ..) = crate::avatar::tests::scene();
        (world.width, world.height) = (40, 20);
        world.tiles.resize(800, world.tiles[0].clone());
        let mut renderer = crate::world_view::WorldRenderer::default();
        renderer.load(&world, &db, &root, &root.join("cache")).unwrap();
        let mut players = crate::avatar::Players::default();
        players.local_id = Some(1);
        for n in 0..5 {
            let mut p = player();
            p.net_id = n + 1;
            p.local = n == 0;
            p.position = [200. + 90. * n as f32, 200.];
            p.country = Some("gb".into());
            match n {
                1 => p.state[0] |= SUPER_SUPPORTER,
                2 => (p.extra.guild, p.badges.show_guild) = ([5, 1, 2 << 16 | 4, 3], true),
                3 => p.state[0] |= 1 << 21,
                4 => p.country = None,
                _ => {}
            }
            players.actors.insert(p.net_id, p);
        }
        let hud = crate::world_hud::Hud { inventory_y: 2000., console_open: false, ..Default::default() };
        let mut bag = crate::inventory::Inventory::default();
        bag.selected = 32;
        for zoom in [2., 1.] {
            players.zoom = zoom;
            let mut c = Canvas::new(1024, 768);
            renderer.draw_with_hud(&mut c, &res, &world, &db, &players, &bag, &hud, &[]);
            c.write_png(std::path::Path::new(&format!("target/names-{zoom}.png"))).unwrap();
        }
    }
}
