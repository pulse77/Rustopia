// SPDX-License-Identifier: MIT
//! See docs/research/tile-prompts.md for the 2.994 branches and 5.62 references.
use super::{Canvas, ItemDatabase, Resources, World};
use crate::avatar::{Player, Players};
use crate::world::TileExtra;
#[path = "special_prompts.rs"]
mod special;

pub(super) struct Prompt {
    pub(super) text: String,
    pub(super) colors: (u32, u32),
}

const MACHINE: (u32, u32) = (0x1e1e1eff, 0xc8c8c8ff);
const DOOR: (u32, u32) = (0x7e1e84ff, 0xd733e1ff);
const RESTRICTED: (u32, u32) = (0x5245b5ff, 0x1a05b9ff);
const SIGN: (u32, u32) = (0x22364aff, 0x598fc4ff);
/// 5.63 string 0x1415f6f48.
const ZOMBIE_SIGN: &str = "Only zombies can read this mess of slimy handprints!";

/// 5.63 14051b2a0: `block` and `name` are base names (`ItemInfo::GetBaseName`).
fn vending(block: &str, name: Option<&str>, price: i32) -> String {
    let Some(name) = name.filter(|_| price != 0) else {
        return format!("`2{block}``\n`wOUT OF ORDER``");
    };
    let rate = if price < 0 {
        format!("{} per World Lock", price.unsigned_abs())
    } else {
        format!("{price} World Locks each")
    };
    format!("`2{name} {block}``\n`w{rate}``")
}

/// Stored texts hold up to four parts; captions show the first (5.63 1405183b0).
fn first_part(text: &[u8]) -> String {
    String::from_utf8_lossy(text).split("__&%@PL@%&__").next().unwrap_or_default().to_owned()
}

/// The options that hide captions.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Hidden {
    /// "Disable player text on signs and bulletin boards" (bit 4).
    pub(crate) player_text: bool,
    /// "Disable Billboard" (bit 0x100).
    pub(crate) billboards: bool,
}

/// Whether the option for player text hides the caption of this tile. It leaves doors, heart
/// monitors and other named blocks alone (5.63 `App::GetClientSettingBit(4)` in 1405183b0).
fn is_player_text(id: u16, action: u8, extra: &TileExtra) -> bool {
    matches!(extra, TileExtra::Sign { .. } | TileExtra::Known { kind: 14, .. })
        || matches!(id, 3548 | 3810 | 5624 | 6328)
        || action == 88
}

/// The caption of another player's billboard: the first player whose body touches the tile
/// (`1405333e0`). It is set after the tile's own text on the same tile, so it takes its place.
fn billboard(tile: [usize; 2], db: &ItemDatabase, players: &Players) -> Option<Prompt> {
    let corner = tile.map(|t| t as f32 * 32.);
    let touches = |p: &Player| (0..2).all(|i| p.position[i] < corner[i] + 32. && corner[i] < p.position[i] + p.size[i]);
    let player = players.actors.values().find(|p| !p.local && p.styles.billboard.enabled && touches(p))?;
    let board = player.styles.billboard;
    let item = db.records.get(usize::from(board.item)).filter(|item| item.id != 0)?;
    let deal = if board.buying { "Buying" } else { "Selling" };
    let rate = if board.each { "World Locks each." } else { "per World Lock." };
    Some(Prompt {
        text: format!(
            "Player {}\n{deal} `2{}``\n`5{} {rate}``",
            player.name,
            String::from_utf8_lossy(&item.name),
            board.price.unsigned_abs()
        ),
        colors: (0x072c6fff, 0x07d9ffff),
    })
}

/// `ProcessTileWeAreDirectlyOver` 1405183b0 for the tile under the local player's middle.
pub(super) fn current(
    world: &World,
    db: &ItemDatabase,
    players: &Players,
    swear: &crate::swear_filter::SwearFilter,
    hidden: Hidden,
    captions: &crate::tile_info::Fading<Prompt>,
) -> Option<(usize, Prompt)> {
    let player = players.local()?;
    let tile = [0, 1].map(|i| ((player.position[i] + player.size[i] * 0.5) / 32.).floor() as i32);
    let index = crate::interaction::index(world, tile).ok()?;
    if let Some(caption) =
        (!hidden.billboards).then(|| billboard(tile.map(|t| t as usize), db, players)).flatten()
    {
        return Some((index, caption));
    }
    let shown = &world.tiles[index];
    let action = db.records.get(usize::from(shown.foreground)).map_or(0, |item| item.action);
    let extra = shown.extra.as_ref();
    if hidden.player_text && extra.is_some_and(|extra| is_player_text(shown.foreground, action, extra)) {
        return None;
    }
    let viewer = Viewer {
        user: player.user_id,
        // 14050b6e0: a moderator who is a ghost.
        zombie: player.state[0] & 0x10000 != 0
            || (player.extra.is_mod || player.extra.is_super_mod) && player.state[0] & 1 != 0,
        war: player.extra.balloon.war,
    };
    let mut caption = underfoot(world, index, db, &viewer, players.visual_time)?;
    if extra.is_some_and(written_by_player) {
        caption.text = swear.written(&caption.text, captions.born(index, players.visual_time));
    }
    Some((index, caption))
}

/// What captions depend on about the local player.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Viewer {
    pub(super) user: Option<i32>,
    /// Can read the zombie sign.
    pub(super) zombie: bool,
    /// `OnFactionDataChanged`: the Balloon Warz are on.
    pub(super) war: bool,
}

pub(super) fn underfoot(
    world: &World,
    index: usize,
    db: &ItemDatabase,
    viewer: &Viewer,
    now: std::time::Duration,
) -> Option<Prompt> {
    let user = viewer.user;
    let tile = world.tiles.get(index)?;
    if let Some(result) = special::caption(world, index, db, viewer, now) {
        return result;
    }
    let extra = tile.extra.as_ref()?;
    let (text, colors) = match extra {
        TileExtra::Provider(clock) => {
            let item = db.records.get(tile.foreground as usize)?;
            let remaining = item.grow_time.saturating_sub(clock.elapsed);
            let text = crate::tile_info::provider(item, remaining, world.can_edit(index, user).unwrap_or(false));
            (text, (0x404040ff, 0x969696ff))
        }
        TileExtra::Known { kind: 15, .. } if tile.foreground == 610 => {
            (crate::tile_info::egg(tile.egg_size()?), crate::tile_info::EGG)
        }
        // A door without a label shows nothing, also when it is locked. 9358 never shows its own.
        TileExtra::Door { label, .. } if label.is_empty() => return None,
        TileExtra::Door { flags, .. }
            if flags & 8 != 0 && !world.can_edit(index, user).unwrap_or(false) =>
        {
            ("`w<Locked>``".into(), RESTRICTED)
        }
        TileExtra::Door { .. } if tile.foreground == 0x248e => return None,
        TileExtra::Door { label, .. } => (first_part(label), DOOR),
        // Tile::IsSign 14069a560: signs and mannequins.
        TileExtra::Sign { .. } | TileExtra::Known { kind: 14, .. } => {
            let name = match extra {
                TileExtra::Sign { label, .. } => first_part(label),
                _ => first_part(extra.item_label()?.as_bytes()),
            };
            // 5.63 140519b76: an empty sign or one holding a single space shows nothing.
            if name.is_empty() || name == " " {
                return None;
            }
            if tile.foreground == 0x1176 {
                // 5.63 140519bb4.
                (if viewer.zombie { name } else { ZOMBIE_SIGN.into() }, (0x3b5b3aff, 0x42e48bff))
            } else {
                (name, SIGN)
            }
        }
        // 5.63 leaves the checkout counter out of the vending bubble.
        TileExtra::Known { kind: 24, .. } if tile.foreground == crate::checkout::COUNTER => return None,
        TileExtra::Known { kind: 24, .. } => {
            let state = tile.vending()?;
            let base = |id: usize| db.records.get(id).map(|item| crate::tile_info::base_name(item, true));
            let name = base(state.item as usize).filter(|_| !state.out_of_order());
            (vending(&base(tile.foreground.into())?, name.as_deref(), state.price), MACHINE)
        }
        TileExtra::HeartMonitor { name, .. } => (
            format!(
                "{}\nStatus: {}",
                String::from_utf8_lossy(name),
                if tile.flags & 64 != 0 {
                    "Online"
                } else {
                    "`4Offline``"
                }
            ),
            (0x1d6b21ff, 0x23b12aff),
        ),
        _ => {
            let action = db.records.get(tile.foreground as usize).map_or(0, |i| i.action);
            let colors = crate::tile_info::named_colors(tile.foreground, action, extra)?;
            (extra.item_label()?, colors)
        }
    };
    (!text.is_empty()).then_some(Prompt { text, colors })
}

/// Whether the swear filter goes over the caption: signs, heart monitors and blocks with a
/// stored name (5.63 140519ba2, 140519dbb, 140519ee4, 140519ff2, 14051a15f), but not doors.
pub(super) fn written_by_player(extra: &TileExtra) -> bool {
    matches!(extra, TileExtra::Sign { .. } | TileExtra::HeartMonitor { .. }) || extra.item_label().is_some()
}

impl Prompt {
    /// `TextManager::AddTextByTile` 14044a1a0: the same object as a speech bubble. `at` is the
    /// top middle of the tile on the screen, `opacity` the option "Bubble Opacity".
    pub(super) fn draw(&self, c: &mut Canvas, res: &Resources, at: [f32; 2], alpha: f32, opacity: f32) {
        let bubble = crate::network::Bubble { items: vec![self.text.clone()], chat: false, style: 0, alpha };
        c.text_object(res, at, &bubble, opacity, self.colors);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vending_state_and_price_direction() {
        let machine = "DigiVend Machine";
        assert_eq!(vending(machine, None, 5), "`2DigiVend Machine``\n`wOUT OF ORDER``");
        assert_eq!(vending(machine, None, 5), vending(machine, Some("Dirt"), 0));
        assert_eq!(vending(machine, Some("Dirt"), -3), "`2Dirt DigiVend Machine``\n`w3 per World Lock``");
        assert!(vending(machine, Some("Dirt"), 2).contains("2 World Locks each"));
    }
    #[test]
    fn another_players_billboard_covers_the_sign_and_options_hide_both() {
        let (mut world, mut db, local) = crate::avatar::tests::scene();
        let mut players = Players::default();
        players.local_id = Some(local.net_id);
        players.actors.insert(local.net_id, local.clone());
        let tile = [0, 1].map(|i| ((local.position[i] + local.size[i] * 0.5) / 32.) as usize);
        let index = tile[1] * world.width as usize + tile[0];
        world.tiles[index].foreground = 20;
        db.records.resize(30, db.records[1].clone());
        db.records[20].action = 10;
        db.records[20].id = 20;
        db.records[1].name = b"Dirt".to_vec();
        world.tiles[index].extra = Some(TileExtra::Sign { label: b"hello".to_vec(), owner: 7, guild: None });
        let swear = crate::swear_filter::SwearFilter::default();
        let text = |players: &Players, hidden| {
            current(&world, &db, players, &swear, hidden, &Default::default()).map(|(at, caption)| {
                assert_eq!(at, index);
                caption.text
            })
        };
        assert_eq!(text(&players, Hidden::default()).as_deref(), Some("hello"));
        let hide_text = Hidden { player_text: true, billboards: false };
        assert_eq!(text(&players, hide_text), None);
        let mut other = local.clone();
        (other.local, other.net_id, other.name) = (false, local.net_id + 1, "Ann".into());
        other.styles.billboard.set(1, "1,1", -5, false);
        players.actors.insert(other.net_id, other);
        let offer = "Player Ann\nBuying `2Dirt``\n`55 per World Lock.``";
        assert_eq!(text(&players, hide_text).as_deref(), Some(offer));
        assert_eq!(text(&players, Hidden { player_text: false, billboards: true }).as_deref(), Some("hello"));
        // Side by side is not a touch.
        let other = players.actors.get_mut(&(local.net_id + 1)).unwrap();
        other.position[0] = tile[0] as f32 * 32. + 32.;
        assert_eq!(text(&players, Hidden::default()).as_deref(), Some("hello"));
    }
    /// Prints which blocks of the installed catalog the named captions are for.
    #[test]
    #[ignore = "reads the installed game's catalog"]
    fn catalog_named_blocks() {
        let root = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap());
        let bytes = std::fs::read(root.join("Growtopia/cache/items.dat")).unwrap();
        let db = ItemDatabase::parse_offline(&bytes).unwrap();
        for item in db.records.iter().filter(|i| {
            i.id % 2 == 0 && (matches!(i.action, 26 | 43 | 86 | 87 | 88) || matches!(i.id, 3528 | 3548 | 4858 | 9358))
        }) {
            println!("{} {} {}", item.id, item.action, String::from_utf8_lossy(&item.name));
        }
    }
    #[test]
    fn render_prompt_examples() {
        let root = std::path::Path::new("../gameFiles/Growtopia v2-994");
        if !root.is_dir() {
            return;
        }
        let res = Resources::load(root).unwrap();
        let mut c = Canvas::new(940, 600);
        c.fill([111, 204, 240, 255]);
        for (top, text, colors) in [
            (200., "`pRS`6P `2SHOP `4here! go".to_string(), DOOR),
            (350., vending("Vending Machine", None, 0), MACHINE),
            (500., vending("Vending Machine", Some("Dirt"), -3), MACHINE),
        ] {
            Prompt { text, colors }.draw(&mut c, &res, [470., top], 1., 1.);
        }
        assert!(c.pixels.chunks_exact(4).any(|p| p == [30, 30, 30, 255]));
        c.write_png(std::path::Path::new("target/tile-prompts.png"))
            .unwrap();
    }
}
