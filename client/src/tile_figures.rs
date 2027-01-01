// SPDX-License-Identifier: MIT
//! Avatars standing in tiles: mannequins (action 49) and portraits (action 88).
//! Provenance: 5.63 WorldRenderer::DrawTile `14045da90` (branches `140462446` and
//! `140466639`) and AvatarRenderer::RenderPortrait `14041b0a0`; the body sheets come from
//! AvatarRenderer's 5.43 surface loader and the installed TileRenderers XML files.
use crate::{
    assets::TextureData,
    avatar::{Camera, Player},
    avatar_render::Body,
    items::{ItemDatabase, ItemInfo},
    render::Canvas,
    world::{Tile, TileExtra},
};
use std::{collections::HashMap, time::Duration};

/// Optional sheets: a missing one only hides its layer.
pub(crate) const ASSETS: [&str; 15] = [
    "game/player_severedhead.rttex",
    "game/player_head_sno.rttex",
    "game/player_arm_sno.rttex",
    "game/player_head_snd.rttex",
    "game/player_arm_snd.rttex",
    "game/player_head_skin10.rttex",
    "game/player_arm2.rttex",
    "game/player_extraleg2.rttex",
    "game/player_head_skin11.rttex",
    "game/player_arm3.rttex",
    "game/player_extraleg3.rttex",
    "game/player_head_skin12.rttex",
    "game/player_arm4.rttex",
    "game/player_extraleg4.rttex",
    "game/player_feet16.rttex",
];

const HOLOGRAPHIC: u16 = 6214;
const SNOWTOPIAN: u16 = 9202;
const SHINY: u16 = 13000;
const SANDTOPIAN: u16 = 13602;
/// From PeralShinyMannequin.xml and DiamondMannequin.xml, the only mannequin XML files.
const PEARL: u16 = 15498;
const DIAMOND: u16 = 15820;
const WHITE: u32 = 0xffff_ffff;
/// The avatar face cell without features.
const MANNEQUIN_FACE: u8 = 25;

/// Whether DrawTile adds the tile's next frame behind and in front of the avatar.
pub(crate) fn stands(item_id: u16) -> (bool, bool) {
    let back = matches!(
        item_id,
        1420 | HOLOGRAPHIC | SHINY | 10072 | 10074 | 10076 | 10078 | PEARL | DIAMOND
    );
    (back, matches!(item_id, SNOWTOPIAN | SANDTOPIAN))
}

struct Figure {
    player: Player,
    body: Body,
    scale: f32,
}

/// An avatar at rest with its feet at `feet`.
fn standing(feet: [f32; 2], clothes: [u16; 9], flipped: bool) -> Option<Player> {
    let mut player = Player::spawn(
        b"spawn|avatar\nnetID|-1\nname|\ntype|remote\ninvis|0\nmstate|0\nsmstate|0\nposXY|0|0\ncolrect|0|0|20|30\n",
    )
    .ok()?;
    player.size = [0.; 2];
    player.position = feet;
    player.clothing = clothes;
    player.facing_left = flipped;
    Some(player)
}

fn figure(item: &ItemInfo, extra: &TileExtra, centre: [f32; 2], flipped: bool, now: Duration) -> Option<Figure> {
    let look = extra.look()?;
    let kind = match extra {
        TileExtra::Known { kind, .. } => *kind,
        _ => return None,
    };
    match (item.action, kind) {
        (49, 14) => {
            let mut player = standing([centre[0], centre[1] + 14.], look.clothes, flipped)?;
            let (body, skin, face, emotion) = mannequin(item.id as u16, now);
            player.skin = skin;
            player.pose.body_frame = face;
            crate::small_gaps::dress_mannequin(&mut player);
            player.pose.mood.kind = emotion;
            // The stored dye counts only when it is opaque.
            player.pose.appearance.hair_dye = if look.dye & 0xff == 0xff { look.dye } else { WHITE };
            Some(Figure { player, body, scale: 1. })
        }
        (88, 48) if look.picture != 0 => {
            let scale = if look.clothes[0] == 7216 { 0.5 } else { 0.6 };
            let feet = [centre[0], centre[1] + 14. + 5. * scale];
            let mut player = standing(feet, look.clothes, flipped)?;
            player.skin = look.skin;
            player.pose.mood.kind = u8::try_from(look.picture.wrapping_sub(1)).unwrap_or(0);
            player.pose.appearance.hair_dye = look.dye;
            player.styles.role_skin = crate::small_details::portrait_role(extra, &look.clothes);
            let body = Body { portrait: Some(scale), ..Default::default() };
            Some(Figure { player, body, scale })
        }
        _ => None,
    }
}

/// Body, skin, face cell and emotion of each mannequin.
fn mannequin(id: u16, now: Duration) -> (Body, u32, u8, u8) {
    let plain = Body::default();
    let bare = Body::NO_FEET | Body::NO_LEGS | Body::NO_FACE;
    let feet = |column, pair| Some(("game/player_feet16.rttex", [column, pair]));
    let grey = 0xe6e6_e6ff;
    match id {
        HOLOGRAPHIC => {
            let skin = if now.as_millis() / 50 % 2 == 0 { 0xd2aa_14b4 } else { 0xffaa_1478 };
            (plain, skin, 0, 0)
        }
        10072 => (plain, grey, 0, 4),
        10074 => (plain, grey, 0, 2),
        10076 => (plain, grey, 0, 8),
        10078 => (plain, grey, 0, 15),
        SNOWTOPIAN => {
            let body = Body {
                head: "game/player_head_sno.rttex",
                arm: "game/player_arm_sno.rttex",
                flags: bare,
                ..plain
            };
            (body, WHITE, MANNEQUIN_FACE, 0)
        }
        SANDTOPIAN => {
            let body = Body {
                head: "game/player_head_snd.rttex",
                arm: "game/player_arm_snd.rttex",
                flags: bare,
                ..plain
            };
            (body, WHITE, MANNEQUIN_FACE, 0)
        }
        SHINY | PEARL | DIAMOND => {
            let (head, arm, leg, feet) = match id {
                SHINY => (
                    "game/player_head_skin10.rttex",
                    "game/player_arm2.rttex",
                    "game/player_extraleg2.rttex",
                    feet(31, 2),
                ),
                PEARL => (
                    "game/player_head_skin11.rttex",
                    "game/player_arm3.rttex",
                    "game/player_extraleg3.rttex",
                    feet(19, 11),
                ),
                _ => (
                    "game/player_head_skin12.rttex",
                    "game/player_arm4.rttex",
                    "game/player_extraleg4.rttex",
                    feet(16, 12),
                ),
            };
            let body = Body { head, arm, leg, feet, flags: Body::NO_FACE, portrait: None };
            // MannequinData's own default is the ordinary grey, and neither XML sets SkinColor.
            (body, if id == SHINY { WHITE } else { grey }, MANNEQUIN_FACE, 0)
        }
        _ => (plain, grey, MANNEQUIN_FACE, 0),
    }
}

/// Draw the avatar of a mannequin or portrait tile; false when the tile shows none.
/// The caller draws the frames named by [`stands`] before and after this.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw(
    c: &mut Canvas,
    textures: &HashMap<String, TextureData>,
    camera: &Camera,
    db: &ItemDatabase,
    item: &ItemInfo,
    tile: &Tile,
    column: usize,
    row: usize,
    flipped: bool,
    now: Duration,
) -> bool {
    // Most tiles stop here, before anything is decoded.
    if !matches!(item.action, 49 | 88) {
        return false;
    }
    let centre = [column as f32 * 32. + 16., row as f32 * 32. + 16.];
    let Some(mut shown) = tile.extra.as_ref().and_then(|extra| figure(item, extra, centre, flipped, now)) else {
        return false;
    };
    // Without this, items with a render file would show the stand-in picture items.dat has.
    let scene = crate::clothing::render::Scene {
        ms: now.as_millis() as u64,
        mods: if item.action == 49 { crate::item_renderer::MANNEQUIN } else { 0 },
        ..Default::default()
    };
    let mut wardrobe = crate::clothing::render::Wardrobe::default();
    wardrobe.update(&shown.player, db, &scene);
    shown.player.wardrobe = wardrobe;
    crate::avatar_render::draw_figure(c, textures, camera, &shown.player, db, shown.scale, &shown.body, now);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::avatar_render::{Layer, figure_layers};

    fn mannequin_extra(clothes: [u16; 9], dye: u32) -> TileExtra {
        let mut bytes = vec![2, 0, b'h', b'i', 0];
        bytes.extend(dye.to_le_bytes());
        bytes.extend(clothes.iter().flat_map(|id| id.to_le_bytes()));
        TileExtra::Known { kind: 14, bytes }
    }

    fn portrait_extra(picture: i32, face: u16, hat: u16, hair: u16) -> TileExtra {
        let mut bytes = vec![1, 0, b'x'];
        bytes.extend(picture.to_le_bytes());
        for value in [7u32, 0x1122_33ff, 0x8295_c3ff] {
            bytes.extend(value.to_le_bytes());
        }
        for id in [face, hat, hair] {
            bytes.extend(id.to_le_bytes());
        }
        bytes.extend(6u32.to_le_bytes()); // No role.
        TileExtra::Known { kind: 48, bytes }
    }

    fn database() -> ItemDatabase {
        let (_, mut db, _) = crate::avatar::tests::scene();
        let mut template = db.records[1].clone();
        template.visual_effect = 0;
        template.flags = 0;
        db.records.resize(0x3000, template);
        for (id, record) in db.records.iter_mut().enumerate() {
            record.id = id as u32;
            record.texture = format!("item{id}.rttex").into_bytes();
        }
        db
    }

    fn item(id: u16, action: u8) -> ItemInfo {
        let mut item = database().records[1].clone();
        item.id = u32::from(id);
        item.action = action;
        item
    }

    fn shown(id: u16, action: u8, extra: &TileExtra) -> Figure {
        figure(&item(id, action), extra, [16., 16.], false, Duration::ZERO).unwrap()
    }

    fn layers<'a>(figure: &Figure, db: &'a ItemDatabase) -> Vec<Layer<'a>> {
        figure_layers(&figure.player, db, [0.; 2], false, 0, &figure.body)
    }

    fn at(list: &[Layer], asset: &str) -> Option<usize> {
        list.iter().position(|l| l.asset == asset)
    }

    #[test]
    fn looks_decode_and_truncated_bodies_are_rejected() {
        let stand = mannequin_extra([1, 2, 3, 4, 5, 6, 7, 8, 9], 0x1234_56ff);
        let look = stand.look().unwrap();
        assert_eq!((look.clothes, look.dye), ([1, 2, 3, 4, 5, 6, 7, 8, 9], 0x1234_56ff));
        let portrait = portrait_extra(5, 40, 41, 42);
        let look = portrait.look().unwrap();
        assert_eq!(look.clothes, [41, 0, 0, 0, 40, 0, 0, 42, 0]);
        assert_eq!((look.picture, look.growth), (5, 7));
        assert_eq!((look.dye, look.skin), (0x1122_33ff, 0x8295_c3ff));
        assert_eq!(portrait.outfit(), Some(look.clothes));
        for (extra, needed) in [(stand, 27), (portrait, 25)] {
            let TileExtra::Known { kind, bytes } = extra else { unreachable!() };
            for end in 0..needed {
                let cut = TileExtra::Known { kind, bytes: bytes[..end].to_vec() };
                assert_eq!(cut.look(), None, "kind {kind}, {end} bytes");
            }
        }
    }

    #[test]
    fn stand_frames_follow_the_item() {
        for id in [1420, 6214, 10072, 10074, 10076, 10078, 13000, 15498, 15820] {
            assert_eq!(stands(id), (true, false), "{id}");
        }
        for id in [9202, 13602] {
            assert_eq!(stands(id), (false, true), "{id}");
        }
        assert_eq!(stands(10073), (false, false));
    }

    #[test]
    fn mannequins_take_their_pose_from_the_item() {
        let extra = mannequin_extra([0; 9], 0x1234_5600);
        let plain = shown(1420, 49, &extra);
        assert_eq!(plain.player.position, [16., 30.]);
        assert_eq!((plain.player.skin, plain.player.pose.body_frame), (0xe6e6_e6ff, 25));
        // A dye without full alpha is replaced by white.
        assert_eq!(plain.player.pose.appearance.hair_dye, WHITE);
        for (id, emotion) in [(10072, 4), (10074, 2), (10076, 8), (10078, 15)] {
            let posed = shown(id, 49, &extra).player.pose;
            assert_eq!((posed.body_frame, posed.mood.kind), (0, emotion));
        }
        let skin = |ms| mannequin(HOLOGRAPHIC, Duration::from_millis(ms)).1;
        assert_eq!([skin(0), skin(49), skin(50), skin(100)], [0xd2aa_14b4, 0xd2aa_14b4, 0xffaa_1478, 0xd2aa_14b4]);
        // The extra kind and the item's action must agree.
        assert!(figure(&item(1420, 88), &extra, [16.; 2], false, Duration::ZERO).is_none());
    }

    #[test]
    fn replaced_bodies_swap_sheets_and_hide_parts() {
        let db = database();
        let bare = mannequin_extra([0; 9], 0);
        let plain = layers(&shown(1420, 49, &bare), &db);
        for asset in ["game/player_head.rttex", "game/player_arm.rttex", "game/player_extraleg.rttex", "game/player_eyes.rttex"] {
            assert!(at(&plain, asset).is_some(), "{asset}");
        }
        let diamond = layers(&shown(DIAMOND, 49, &bare), &db);
        let feet: Vec<_> = diamond.iter().filter(|l| l.asset == "game/player_feet16.rttex").map(|l| l.cell).collect();
        assert_eq!(feet, [[16, 25], [16, 24]]);
        for asset in ["game/player_head_skin12.rttex", "game/player_arm4.rttex", "game/player_extraleg4.rttex", "game/player_face.rttex"] {
            assert!(at(&diamond, asset).is_some(), "{asset}");
        }
        for asset in ["game/player_head.rttex", "game/player_arm.rttex", "game/player_eyes.rttex", "game/player_eyes2.rttex"] {
            assert!(at(&diamond, asset).is_none(), "{asset}");
        }
        // Snow: no legs, pants, feet or shoes, but a shirt and hat stay.
        let dressed = mannequin_extra([20, 21, 22, 23, 0, 0, 0, 0, 0], 0);
        let snow = layers(&shown(SNOWTOPIAN, 49, &dressed), &db);
        for asset in ["item22.rttex", "item23.rttex", "item250.rttex", "game/player_extraleg.rttex"] {
            assert!(at(&snow, asset).is_none(), "{asset}");
        }
        for asset in ["item20.rttex", "item21.rttex", "game/player_head_sno.rttex", "game/player_arm_sno.rttex"] {
            assert!(at(&snow, asset).is_some(), "{asset}");
        }
        for id in [0x23b0, 0x23b2] {
            let kept = mannequin_extra([0, 0, 0, id, 0, 0, 0, 0, 0], 0);
            let list = layers(&shown(SANDTOPIAN, 49, &kept), &db);
            assert!(at(&list, &format!("item{id}.rttex")).is_some());
        }
    }

    #[test]
    fn portraits_draw_only_the_head_in_order() {
        let db = database();
        assert!(figure(&item(7000, 88), &portrait_extra(0, 0, 0, 0), [16.; 2], false, Duration::ZERO).is_none());
        let picture = shown(7000, 88, &portrait_extra(3, 40, 41, 42));
        assert_eq!((picture.scale, picture.player.pose.mood.kind), (0.6, 2));
        assert_eq!(picture.player.position, [16., 33.]);
        assert_eq!(shown(7000, 88, &portrait_extra(1, 0, 7216, 0)).scale, 0.5);
        let list = layers(&picture, &db);
        let order = ["game/player_severedhead.rttex", "game/player_eyes.rttex", "item40.rttex", "item42.rttex", "item41.rttex"]
            .map(|asset| at(&list, asset).expect(asset));
        assert!(order.is_sorted(), "{order:?}");
        assert_eq!((list[order[0]].size, list[order[0]].anchor), ([32, 16], [16., 17.]));
        for asset in ["game/player_head.rttex", "game/player_arm.rttex", "game/player_extraleg.rttex", "item250.rttex"] {
            assert!(at(&list, asset).is_none(), "{asset}");
        }
        // Face item 0x2dc8 and hat 0x2a34 sit ten pixels lower than others.
        // Both are drawn by `clothing::classes`, 14 and 12 pixels above the feet.
        let low = shown(7000, 88, &portrait_extra(3, 0x2dc8, 0x2a34, 0));
        let feet = low.player.position[1] + low.player.size[1];
        let heights: Vec<_> = layers(&low, &db)
            .iter()
            .filter(|l| l.asset == "game/player_cosmetics2.rttex")
            .map(|l| l.anchor[1] - feet)
            .collect();
        assert!(heights.starts_with(&[-4.]) && heights.ends_with(&[-2.]), "{heights:?}");
        // Face item 4260 replaces the whole head.
        let mask = layers(&shown(7000, 88, &portrait_extra(3, 4260, 41, 42)), &db);
        assert_eq!(mask.iter().map(|l| l.asset).collect::<Vec<_>>(), ["item4260.rttex"]);
        assert!((mask[0].anchor[1] - 23.).abs() < 0.001);
    }

    /// Dressed mannequins drawn with the installed game's art (read only) for looking at:
    /// `target/mannequins.png`, 20 a row, three tiles apart. `MANNEQUINS` lists them as
    /// `id:hat,shirt,pants,shoes,face,hand,back,hair,neck` separated by `;`.
    #[test]
    #[ignore = "writes a picture from the installed game's art"]
    fn picture_of_dressed_mannequins() {
        let root = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("Growtopia");
        let db = ItemDatabase::parse_offline(&std::fs::read(root.join("cache/items.dat")).unwrap()).unwrap();
        let list = std::env::var("MANNEQUINS").unwrap_or("6214:6782,6778,0,0,288,8942,9408,270,0".into());
        let list: Vec<(u16, [u16; 9])> = list
            .split(';')
            .map(|one| {
                let (id, clothes) = one.split_once(':').unwrap();
                let clothes: Vec<u16> = clothes.split(',').map(|v| v.trim().parse().unwrap()).collect();
                (id.trim().parse().unwrap(), clothes.try_into().unwrap())
            })
            .collect();
        let rows = list.len().div_ceil(20);
        let (mut w, _, _) = crate::avatar::tests::scene();
        (w.width, w.height) = (60, (rows * 3) as u32);
        let mut empty = w.tiles[0].clone();
        (empty.foreground, empty.background) = (0, 0);
        w.tiles = vec![empty; 60 * rows * 3];
        for (n, (id, clothes)) in list.into_iter().enumerate() {
            let tile = &mut w.tiles[(n / 20 * 3 + 1) * 60 + n % 20 * 3 + 1];
            tile.foreground = id;
            tile.extra = Some(mannequin_extra(clothes, WHITE));
        }
        let mut renderer = crate::world_view::WorldRenderer::default();
        renderer.load(&w, &db, &root, &root.join("cache")).unwrap();
        let camera = Camera { origin: [0.; 2], zoom: 2. };
        let mut c = Canvas::new(60 * 64, rows as u32 * 3 * 64);
        c.fill([96, 214, 241, 255]);
        for (n, tile) in w.tiles.iter().enumerate().filter(|(_, tile)| tile.extra.is_some()) {
            let item = &db.records[tile.foreground as usize];
            draw(&mut c, &renderer.textures, &camera, &db, item, tile, n % 60, n / 60, false, Duration::from_millis(400));
        }
        c.write_png(std::path::Path::new("target/mannequins.png")).unwrap();
    }
}
