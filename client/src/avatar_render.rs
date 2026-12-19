//! Layered Windows avatar. See docs/research/avatar-rendering-research/.
use crate::{
    assets::TextureData,
    avatar::{Camera, Player},
    emotes::Emote,
    items::ItemDatabase,
    render::{Canvas, Rect, WHITE},
};
use std::collections::HashMap;

pub const BASE_ASSETS: [(&str, [u32; 2]); 10] = [
    ("game/player_puncharm.rttex", [200, 48]),
    ("game/particles.rttex", [288, 32]),
    ("game/player_head.rttex", [128, 64]),
    ("game/player_arm.rttex", [6, 10]),
    ("game/player_arm_thumbsup.rttex", [16, 10]),
    ("game/player_sleeve.rttex", [128, 128]),
    ("game/player_extraleg.rttex", [16, 16]),
    ("game/player_face.rttex", [256, 256]),
    ("game/player_eyes.rttex", [256, 256]),
    ("game/player_eyes2.rttex", [256, 256]),
];

pub struct Layer<'a> {
    pub asset: &'a str,
    pub cell: [u32; 2],
    pub size: [u32; 2],
    pub anchor: [f32; 2],
    /// 0 top left, 1 center, 2 center bottom, 5 center top (Windows alignment enum).
    pub alignment: u8,
    pub scale: [f32; 2],
    pub tint: [u8; 4],
    pub angle: f32,
    pub pivot_offset: [f32; 2],
}
impl<'a> Layer<'a> {
    fn base(
        asset: &'a str,
        size: [u32; 2],
        anchor: [f32; 2],
        alignment: u8,
        tint: [u8; 4],
    ) -> Self {
        Self {
            asset,
            cell: [0, 0],
            size,
            anchor,
            alignment,
            scale: [1., 1.],
            tint,
            angle: 0.,
            pivot_offset: [0., 0.],
        }
    }
}

/// Native SetupForRender packs alpha in byte0, red/green/blue in bytes1/2/3.
fn color(value: u32) -> [u8; 4] {
    let b = value.to_le_bytes();
    [b[1], b[2], b[3], b[0]]
}

#[cfg(test)]
fn layers<'a>(
    player: &Player,
    db: &'a ItemDatabase,
    offset: [f32; 2],
    shadow: bool,
) -> Vec<Layer<'a>> {
    outfit_layers(player, db, offset, shadow, 0)
}

fn outfit_layers<'a>(
    player: &Player,
    db: &'a ItemDatabase,
    offset: [f32; 2],
    shadow: bool,
    phase: u32,
) -> Vec<Layer<'a>> {
    if player.dead && player.pose.death_time > 1. {
        return Vec::new();
    }
    let center = (player.position[0] + player.size[0] * 0.5).floor() + offset[0];
    let bottom = (player.position[1] + player.size[1]).floor() + offset[1] + player.pose.lift;
    let emote = player.pose.emote();
    let head = player.pose.head;
    let f = u32::from(player.facing_left) as f32;
    let skin = if shadow {
        [0, 0, 0, 255]
    } else if emote == Some(Emote::Furious) {
        // 1400da540 replaces the skin color with 0x6464ffff.
        [255, 100, 100, 255]
    } else {
        color(player.skin)
    };

    let mut result = Vec::with_capacity(11);
    let tint = if shadow { skin } else { WHITE };
    let wearable = |slot: usize| {
        let id = player.clothing[slot];
        let item = db.records.get(id as usize)?;
        let asset = std::str::from_utf8(&item.texture).ok()?;
        if id == 0 || asset.is_empty() {
            return None;
        }
        let mut layer = Layer::base(asset, [32, 32], [center, bottom], 2, tint);
        layer.cell = [item.texture_x as u32, item.texture_y as u32];
        // Windows 1400eb55c (hair), 1400ebc04 (hat), 1400eaff4 (face),
        // 1400ea728 (chest). The atlas includes transparent padding.
        let effect = item.visual_effect;
        layer.anchor[1] -= match (slot, effect) {
            (7, 12 | 17) => 0.,
            (7, 47 | 48) => 6.,
            (0 | 7, _) | (4 | 8, 23 | 24) => 16.,
            _ => 0.,
        };
        // Face items move with the face, hair and hats half as far.
        let share = match slot {
            4 => 1.,
            0 | 7 => 0.5,
            _ => 0.,
        };
        layer.anchor[0] += head[0] * share;
        layer.anchor[1] += head[1] * share;
        // SKINTINT (14): 5.43 RenderShirt 140a8bf40 (AR:16006) and RenderFaceItem 140a803e0
        // (AR:10391) take the skin colour; RenderPants 140a8a3d0 has no skin parameter.
        if !shadow && effect == 14 && matches!(slot, 1 | 4) {
            layer.tint = skin;
        }
        // Common two-frame animations use the shared 200 ms clock.
        layer.cell[0] += match (slot, effect) {
            (0..=4 | 6..=8, 4 | 7) | (4 | 8, 24) | (7, 16) => phase,
            (6, 22) => phase * 2,
            _ => 0,
        };
        Some(layer)
    };
    // 1400e0e6c and 1400e4a9c use the shirt material as a linear sleeve
    // index. 14027d68c selects which materials have a second colored cell.
    let push_arm = |result: &mut Vec<Layer<'a>>, arm: Layer<'a>| {
        let anchor = arm.anchor;
        let angle = arm.angle;
        let scale = arm.scale;
        let ordinary = arm.asset != "game/player_puncharm.rttex";
        result.push(arm);
        let id = player.clothing[1] as usize;
        if shadow || !ordinary || id == 0 {
            return;
        }
        let (Some(shirt), Some(seed)) = (db.records.get(id), db.records.get(id + 1)) else {
            return;
        };
        let index = u32::from(shirt.material);
        if index == 1 || index >= 16 {
            return;
        }
        for (cell, value) in [
            (index, seed.seed_color),
            (index + 1, seed.seed_overlay_color),
        ] {
            let mut sleeve = Layer::base(
                "game/player_sleeve.rttex",
                [32, 32],
                anchor,
                1,
                color(value),
            );
            sleeve.cell = [cell % 4, cell / 4];
            sleeve.angle = angle;
            sleeve.scale = scale;
            sleeve.pivot_offset = [0., 1.];
            result.push(sleeve);
            if !matches!(index, 0 | 2 | 4 | 6 | 10) {
                break;
            }
        }
    };
    result.extend(wearable(6));
    let mut arm = Layer::base(
        "game/player_arm.rttex",
        [6, 10],
        [center + 8. - 16. * f, bottom - 14.],
        5,
        skin,
    );
    arm.angle = (1. - 2. * f) * player.pose.angles[0];
    arm.pivot_offset = [0., 1.];
    if let Some(action) = &player.pose.interaction {
        arm.asset = "game/player_puncharm.rttex";
        arm.size = [20, 48];
        arm.cell = [9, 0];
        arm.scale = action.scale;
        // Native special arm passes the absolute angle directly, unlike ordinary limbs.
        arm.angle = player.pose.angles[0];
    }
    if let Some(thumb @ (Emote::Yes | Emote::No)) = emote {
        // 1400e4a9c: thumbs up or down, in the color of a long sleeve.
        arm.asset = "game/player_arm_thumbsup.rttex";
        arm.size = [8, 10];
        (arm.cell, arm.pivot_offset) =
            if thumb == Emote::Yes { ([0, 0], [2. * f - 1., 1.]) } else { ([1, 0], [0., 2.]) };
        let shirt = player.clothing[1] as usize;
        if let (false, Some(2), Some(seed)) =
            (shadow, db.records.get(shirt).map(|shirt| shirt.material), db.records.get(shirt + 1))
        {
            arm.tint = color(seed.seed_overlay_color);
        }
    }
    // Raised shoulders: a shrug lifts both arms, folding draws them in and in front.
    let (raise, inward) = match emote {
        Some(Emote::Shrug) => (head[1] * -4., 0.),
        Some(Emote::Fold) => (head[1], (1. - 2. * f) * 2. * head[1]),
        _ => (0., 0.),
    };
    arm.anchor = [arm.anchor[0] - inward, arm.anchor[1] + raise];
    // 1400efe28: folding and dabbing cross this arm over the chest. Guitars hide a dab.
    let guitar = matches!(player.clothing[5], 1570 | 1710 | 1712 | 6044);
    let folded = if emote == Some(Emote::Fold) || emote == Some(Emote::Dab) && !guitar {
        Some(arm)
    } else {
        push_arm(&mut result, arm);
        None
    };
    // 1400e60c8 selects the exposed skin by shirt and pants presence.
    let mut body = Layer::base(
        "game/player_head.rttex",
        [32, 32],
        [center, bottom],
        2,
        skin,
    );
    body.cell[0] = u32::from(player.clothing[1] != 0) | (u32::from(player.clothing[2] != 0) << 1);
    result.push(body);
    for (i, bob) in [player.pose.bob[1], player.pose.bob[0]]
        .into_iter()
        .enumerate()
    {
        let height = bob + 2.;
        if height <= 0. {
            continue;
        }
        let x = if i == 0 {
            center - 8. + 8. * f
        } else {
            center - 8. * f
        };
        let mut leg = Layer::base(
            "game/player_extraleg.rttex",
            [8, 16],
            [x, bottom - 4.],
            0,
            skin,
        );
        leg.cell = [i as u32, 0];
        leg.scale = [1., height];
        result.push(leg);
    }
    let mut expression = player.pose.face_cell(player.pose.clock);
    if player.pose.mood.kind == 0 && emote != Some(Emote::Sleep) && player.pose.body_frame != 5 {
        // 1400e6794: these face items bring their own expression.
        expression = match player.clothing[4] {
            1170 => 23,
            1336 => 24,
            2698 => 7,
            _ => expression,
        };
    }
    let cell = [expression % 8, expression / 8];
    let face_at = [center + head[0], bottom + head[1]];
    if !shadow {
        for (asset, tint) in [
            ("game/player_eyes.rttex", WHITE),
            ("game/player_face.rttex", WHITE),
            ("game/player_eyes2.rttex", [0, 0, 0, 255]),
        ] {
            let mut face = Layer::base(asset, [32, 32], face_at, 2, tint);
            face.cell = cell;
            result.push(face);
            if expression == 30 {
                // Pupils circle once every two seconds.
                let (sin, cos) = (-player.pose.timer * std::f32::consts::PI).sin_cos();
                let at = [face_at[0] + 2. * cos * (1. - 2. * f), face_at[1] + 2. * sin];
                let mut pupils = Layer::base(asset, [32, 32], at, 2, tint);
                pupils.cell = [7, cell[1]];
                result.push(pupils);
            }
        }
        let mut face = Layer::base(
            "game/player_face.rttex",
            [32, 32],
            face_at,
            2,
            skin,
        );
        face.cell = [cell[0], cell[1] + 4];
        result.push(face);
        if expression == 0 && player.pose.blink >= 1. {
            let mut lids = Layer::base("game/player_face.rttex", [32, 32], face_at, 2, skin);
            lids.cell = [5, 3];
            result.push(lids);
        }
    }
    // Native zero-footwear: texture250 + metadata832. Paired feet share a column;
    // the two rows select right/left bare feet. Adjacent columns are DIFFERENT shoes.
    let push_shoes = |result: &mut Vec<Layer<'a>>| if let Some(shoe) = wearable(3) {
        for i in 0..2 {
            let mut foot = Layer::base(
                shoe.asset,
                [32, 32],
                [center, bottom + player.pose.bob[i]],
                2,
                tint,
            );
            foot.cell = [shoe.cell[0], shoe.cell[1] * 2 + 1 - i as u32];
            result.push(foot);
        }
    } else if let (Some(texture), Some(metadata)) = (db.records.get(250), db.records.get(832)) {
        if let Ok(asset) = std::str::from_utf8(&texture.texture) {
            if !asset.is_empty() {
                for i in 0..2 {
                    let mut foot = Layer::base(
                        asset,
                        [32, 32],
                        [center, bottom + player.pose.bob[i]],
                        2,
                        skin,
                    );
                    foot.cell = [
                        metadata.texture_x as u32,
                        metadata.texture_y as u32 * 2 + 1 - i as u32,
                    ];
                    result.push(foot);
                }
            }
        }
    };
    // 5.43 AvatarRenderer::Render 140a71f70 (AR:4303-4390), ordinary path: shoes unless
    // IsForeground (item flag 0x2000, 140c992b0), pants, foreground shoes, shirt, then the
    // chest item. Mount and vehicle shoe special cases are not reproduced.
    let shoes_in_front = db
        .records
        .get(player.clothing[3] as usize)
        .is_some_and(|item| item.flags & 0x2000 != 0);
    if !shoes_in_front {
        push_shoes(&mut result);
    }
    result.extend(wearable(2));
    if shoes_in_front {
        push_shoes(&mut result);
    }
    result.extend(wearable(1));
    result.extend(wearable(8));
    // 1400da838 puts glasses above ordinary hair for effects 15..17.
    let hair_over_face = !db
        .records
        .get(player.clothing[7] as usize)
        .is_some_and(|item| matches!(item.visual_effect, 15..=17));
    let order = if hair_over_face { [4, 7, 0] } else { [7, 4, 0] };
    for slot in order {
        result.extend(wearable(slot));
    }
    let mut arm = Layer::base(
        "game/player_arm.rttex",
        [6, 10],
        [center - 7. + 14. * f + inward, bottom - 14. + raise],
        5,
        skin,
    );
    arm.angle = (1. - 2. * f) * player.pose.angles[1];
    arm.pivot_offset = [0., 1.];
    if emote == Some(Emote::Facepalm) && !guitar && !matches!(player.clothing[5], 2890 | 4278 | 4644 | 6308 | 7246 | 7996) {
        // 1400ec798 enlarges the hand in front of the face, unless it holds an instrument.
        arm.scale = [1.8; 2];
    }
    // 1400ec798 ordinary held item shares the front arm's top pivot.
    let held = wearable(5).map(|mut layer| {
        layer.anchor = arm.anchor;
        layer.alignment = arm.alignment;
        layer.angle = arm.angle;
        layer.pivot_offset = arm.pivot_offset;
        layer
    });
    let hand_scale = arm.scale;
    push_arm(&mut result, arm);
    result.extend(held.map(|mut layer| {
        layer.scale = hand_scale;
        layer
    }));
    if let Some(arm) = folded {
        push_arm(&mut result, arm);
    }
    if player.hurt_flash > 0. && !shadow {
        for layer in &mut result {
            layer.tint[1] = (layer.tint[1] as u16 * 128 / 255) as u8;
            layer.tint[2] = (layer.tint[2] as u16 * 128 / 255) as u8;
        }
    }
    result
}

#[cfg(test)]
pub fn draw(
    c: &mut Canvas,
    textures: &HashMap<String, TextureData>,
    camera: &Camera,
    player: &Player,
    db: &ItemDatabase,
) {
    // Native14023dc70 silhouette offset(-4,+4), followed by the ordinary OnRender pass.
    for shadow in [true, false] {
        draw_pass(
            c,
            textures,
            camera,
            player,
            db,
            shadow,
            std::time::Duration::ZERO,
        );
    }
}

pub fn draw_pass(
    c: &mut Canvas,
    textures: &HashMap<String, TextureData>,
    camera: &Camera,
    player: &Player,
    db: &ItemDatabase,
    shadow: bool,
    time: std::time::Duration,
) {
    if !shadow {
        return draw_layers(c, textures, camera, player, db, false, time);
    }
    // Native frames show one even tone where limbs overlap: the silhouette is blended
    // once, at half opacity. Draw it solid on white, then darken the saved background.
    let center = camera.project([player.position[0] + player.size[0] * 0.5, player.position[1] + player.size[1] * 0.5]);
    let reach = 64. * camera.zoom;
    let (w, h) = (c.width as f32, c.height as f32);
    let [x0, x1] = [center[0] - reach, center[0] + reach].map(|v| v.clamp(0., w) as usize);
    let [y0, y1] = [center[1] - reach, center[1] + reach].map(|v| v.clamp(0., h) as usize);
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let stride = c.width as usize * 4;
    let rows: Vec<_> = (y0..y1).map(|y| y * stride + x0 * 4..y * stride + x1 * 4).collect();
    let saved: Vec<u8> = rows.iter().flat_map(|row| c.pixels[row.clone()].iter().copied()).collect();
    for row in &rows {
        c.pixels[row.clone()].fill(255);
    }
    draw_layers(c, textures, camera, player, db, true, time);
    for (row, old) in rows.into_iter().zip(saved.chunks_exact((x1 - x0) * 4)) {
        for (pixel, old) in c.pixels[row].chunks_exact_mut(4).zip(old.chunks_exact(4)) {
            let keep = 255 * 255 - 128 * (255 - u32::from(pixel[0]));
            for i in 0..3 {
                pixel[i] = (u32::from(old[i]) * keep / (255 * 255)) as u8;
            }
            pixel[3] = old[3];
        }
    }
}

fn draw_layers(
    c: &mut Canvas,
    textures: &HashMap<String, TextureData>,
    camera: &Camera,
    player: &Player,
    db: &ItemDatabase,
    shadow: bool,
    time: std::time::Duration,
) {
    let offset = if shadow { [-4., 4.] } else { [0., 0.] };
    let phase = ((time.as_millis() / 200) & 1) as u32;
    for layer in outfit_layers(player, db, offset, shadow, phase) {
        let name = if layer.asset.starts_with("game/") {
            layer.asset.to_owned()
        } else {
            format!("game/{}", layer.asset)
        };
        let Some(texture) = textures.get(&name) else {
            continue;
        };
        let src = Rect {
            x: (layer.cell[0] * layer.size[0]) as f32,
            y: (layer.cell[1] * layer.size[1]) as f32,
            w: layer.size[0] as f32,
            h: layer.size[1] as f32,
        };
        if src.x + src.w > texture.original_width as f32
            || src.y + src.h > texture.original_height as f32
        {
            continue;
        }
        let anchor = camera.project(layer.anchor);
        let w = src.w * layer.scale[0] * camera.zoom;
        let h = src.h * layer.scale[1] * camera.zoom;
        let mut dst = match layer.alignment {
            1 => Rect {
                x: anchor[0] - w * 0.5,
                y: anchor[1] - h * 0.5,
                w,
                h,
            },
            2 => Rect {
                x: anchor[0] - w * 0.5,
                y: anchor[1] - h,
                w,
                h,
            },
            5 => Rect {
                x: anchor[0] - w * 0.5,
                y: anchor[1],
                w,
                h,
            },
            _ => Rect {
                x: anchor[0],
                y: anchor[1],
                w,
                h,
            },
        };
        // Measured base body and face quads span 51 pixels at zoom 1.61051.
        // Anchor the integral sprite height at the feet before sampling.
        if layer.alignment == 2 && layer.angle == 0. {
            dst.w = w.floor().max(1.);
            dst.h = h.floor().max(1.);
            dst.x = (anchor[0] - dst.w * 0.5).round();
            dst.y = anchor[1] - dst.h;
        }
        let pivot = [
            anchor[0] + layer.pivot_offset[0] * camera.zoom,
            anchor[1] + layer.pivot_offset[1] * camera.zoom,
        ];
        c.blit_rotated(
            texture,
            src,
            dst,
            layer.tint,
            player.facing_left,
            layer.angle,
            pivot,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn modern_starter_shorts_change_rendered_pixels() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../GrowtopiaServer/GrowtopiaGame");
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
        if !root.join("items.dat").is_file() || !base.is_dir() {
            return;
        }
        let db =
            ItemDatabase::parse_offline(&std::fs::read(root.join("items.dat")).unwrap()).unwrap();
        let (_, _, mut player) = crate::avatar::tests::scene();
        player.position = [16., 14.];
        let mut textures = HashMap::new();
        for (name, _) in BASE_ASSETS {
            textures.insert(
                name.to_owned(),
                crate::assets::load_texture(base.join(name)).unwrap(),
            );
        }
        for id in [250, 370] {
            let name = format!(
                "game/{}",
                std::str::from_utf8(&db.records[id].texture).unwrap()
            );
            textures.insert(
                name.clone(),
                crate::assets::load_texture(root.join(name)).unwrap(),
            );
        }
        let mut canvas = Canvas::new(480, 240);
        let mut camera = Camera {
            origin: [0., 0.],
            zoom: 4.,
        };
        draw(&mut canvas, &textures, &camera, &player, &db);
        player.clothing[2] = 370;
        camera.origin[0] -= 60.;
        draw(&mut canvas, &textures, &camera, &player, &db);
        assert!(
            canvas
                .pixels
                .chunks_exact(480 * 4)
                .any(|row| row[..240 * 4] != row[240 * 4..])
        );
        canvas
            .write_png(std::path::Path::new("target/shorts-comparison.png"))
            .unwrap();
    }
    #[test]
    fn modern_outfit_uses_head_shoulder_and_back_anchors() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../GrowtopiaServer/GrowtopiaGame");
        if !root.join("items.dat").is_file() {
            return;
        }
        let db =
            ItemDatabase::parse_offline(&std::fs::read(root.join("items.dat")).unwrap()).unwrap();
        let root = std::env::var_os("LOCALAPPDATA")
            .map(|v| std::path::PathBuf::from(v).join("Growtopia"))
            .filter(|v| v.join("game/player_eyes.rttex").is_file())
            .unwrap_or_else(|| root.join("../../gameFiles/Growtopia v2-994"));
        let (_, _, mut player) = crate::avatar::tests::scene();
        let mut textures = HashMap::new();
        for (name, _) in BASE_ASSETS {
            textures.insert(
                name.to_owned(),
                crate::assets::load_texture(root.join(name)).unwrap(),
            );
        }
        for id in [122, 98, 1206, 1470, 250, 370, 44, 362, 38, 40, 34] {
            let name = format!(
                "game/{}",
                std::str::from_utf8(&db.records[id].texture).unwrap()
            );
            textures.insert(
                name.clone(),
                crate::assets::load_texture(root.join(name)).unwrap(),
            );
        }
        let mut canvas = Canvas::new(768, 192);
        player.skin = 0x8295c3ff;
        let camera = Camera {
            origin: [0.; 2],
            zoom: 4.,
        };
        for i in 0..4 {
            player.position = [14. + 48. * i as f32, 6.];
            player.facing_left = i % 2 == 1;
            player.clothing = if i < 2 {
                [122, 0, 0, 0, 0, 98, 1206, 0, 1470]
            } else {
                [0, 38, 370, 40, 34, 0, 362, 44, 0]
            };
            for shadow in [true, false] {
                let list = outfit_layers(&player, &db, [0.; 2], shadow, 1);
                let body = list
                    .iter()
                    .find(|l| l.asset.ends_with("player_head.rttex"))
                    .unwrap();
                assert_eq!(body.cell[0], if i < 2 { 0 } else { 3 });
                assert_eq!(list[0].cell, if i < 2 { [6, 2] } else { [1, 1] });
                let hair = list
                    .iter()
                    .find(|l| l.asset.starts_with("player_hair"))
                    .unwrap();
                assert_eq!(hair.anchor[1], body.anchor[1] - 16.);
                let sleeves = list
                    .iter()
                    .filter(|l| l.asset.ends_with("player_sleeve.rttex"))
                    .count();
                assert_eq!(sleeves, if i >= 2 && !shadow { 4 } else { 0 });
                if i < 2 {
                    let held = list.last().unwrap();
                    assert_eq!(held.anchor, list[list.len() - 2].anchor);
                    assert_eq!(held.alignment, 5);
                }
                draw_pass(
                    &mut canvas,
                    &textures,
                    &camera,
                    &player,
                    &db,
                    shadow,
                    std::time::Duration::from_millis(200 * (i % 2)),
                );
            }
        }
        canvas
            .write_png(std::path::Path::new("target/outfits.png"))
            .unwrap();
    }

    fn clothing_scene() -> (ItemDatabase, Player) {
        let (_, mut db, mut player) = crate::avatar::tests::scene();
        db.records.resize(5, db.records[1].clone());
        for (id, name) in [(1, "shirt"), (2, "pants"), (3, "shoes"), (4, "face")] {
            db.records[id].id = id as u32;
            db.records[id].texture = format!("{name}.rttex").into_bytes();
        }
        player.clothing[1] = 1;
        player.clothing[2] = 2;
        player.clothing[3] = 3;
        player.clothing[4] = 4;
        (db, player)
    }
    fn clothing_order(db: &ItemDatabase, player: &Player) -> Vec<String> {
        let mut order: Vec<String> = Vec::new();
        for layer in layers(player, db, [0., 0.], false) {
            if matches!(layer.asset, "shirt.rttex" | "pants.rttex" | "shoes.rttex")
                && order.last().map(String::as_str) != Some(layer.asset)
            {
                order.push(layer.asset.into());
            }
        }
        order
    }
    /// 5.43 AvatarRenderer::Render 140a71f70 (AR:4303-4390): shoes, pants, shirt; shoes with
    /// item flag 0x2000 (IsForeground) move above the pants but stay under the shirt.
    #[test]
    fn clothing_layers_follow_543_order() {
        let (mut db, player) = clothing_scene();
        assert_eq!(clothing_order(&db, &player), ["shoes.rttex", "pants.rttex", "shirt.rttex"]);
        db.records[3].flags |= 0x2000;
        assert_eq!(clothing_order(&db, &player), ["pants.rttex", "shoes.rttex", "shirt.rttex"]);
        // Both feet are still drawn.
        let feet = layers(&player, &db, [0., 0.], false)
            .iter()
            .filter(|l| l.asset == "shoes.rttex")
            .count();
        assert_eq!(feet, 2);
    }
    /// SKINTINT (14) colours the shirt (RenderShirt AR:16006) and the face item
    /// (RenderFaceItem AR:10391), never the pants.
    #[test]
    fn skin_tint_effect_colours_shirt_and_face_item_like_543() {
        let (mut db, mut player) = clothing_scene();
        player.skin = 0x8295c3ff;
        let skin = color(player.skin);
        for id in 1..=4 {
            db.records[id].visual_effect = 14;
        }
        let list = layers(&player, &db, [0., 0.], false);
        let tint = |asset: &str| list.iter().find(|l| l.asset == asset).unwrap().tint;
        assert_eq!(tint("shirt.rttex"), skin);
        assert_eq!(tint("face.rttex"), skin);
        assert_eq!(tint("pants.rttex"), WHITE);
        assert_eq!(tint("shoes.rttex"), WHITE);
        // Without the effect the shirt keeps the plain clothing colour.
        db.records[1].visual_effect = 0;
        let list = layers(&player, &db, [0., 0.], false);
        assert_eq!(list.iter().find(|l| l.asset == "shirt.rttex").unwrap().tint, WHITE);
    }
    #[test]
    fn equipped_pants_add_a_layer_in_both_passes() {
        let (_, mut db, mut player) = crate::avatar::tests::scene();
        db.records[1].texture = b"pants.rttex".to_vec();
        player.clothing[2] = 1;
        for shadow in [true, false] {
            assert!(
                layers(&player, &db, [0., 0.], shadow)
                    .iter()
                    .any(|l| l.asset == "pants.rttex")
            );
        }
    }
    #[test]
    fn limbs_remain_separate_and_head_cell_does_not_animate_clothing() {
        let (_, db, mut player) = crate::avatar::tests::scene();
        player.pose.update(true, 250., 0., 1. / 60.);
        let first = layers(&player, &db, [0., 0.], false);
        assert_eq!(first.first().unwrap().asset, "game/player_arm.rttex");
        assert_eq!(first.last().unwrap().asset, "game/player_arm.rttex");
        let head = first
            .iter()
            .find(|l| l.asset.ends_with("player_head.rttex"))
            .unwrap();
        assert_eq!(head.cell, [0, 0]);
        assert_eq!(head.tint, first[0].tint);
        assert!(
            first
                .iter()
                .any(|l| l.asset.ends_with("player_extraleg.rttex"))
        );
        player.pose.update(false, 0., -450., 1. / 60.);
        let jump = layers(&player, &db, [0., 0.], false);
        assert_eq!(
            jump.iter()
                .find(|l| l.asset.ends_with("player_head.rttex"))
                .unwrap()
                .cell,
            [0, 0]
        );
        assert_eq!(
            jump.iter()
                .find(|l| l.asset.ends_with("player_eyes.rttex"))
                .unwrap()
                .cell,
            [1, 0]
        );
        assert!(
            !layers(&player, &db, [-4., 4.], true)
                .iter()
                .any(|l| l.asset.ends_with("player_eyes.rttex"))
        );
    }

    #[test]
    fn clockwise_sprite_rotation_preserves_flip_and_pivot() {
        let texture = TextureData {
            width: 2,
            height: 1,
            original_width: 2,
            original_height: 1,
            rgba: vec![255, 0, 0, 255, 0, 0, 255, 255],
        };
        let mut canvas = Canvas::new(4, 4);
        let src = Rect {
            x: 0.,
            y: 0.,
            w: 2.,
            h: 1.,
        };
        let dst = Rect {
            x: 1.,
            y: 1.,
            w: 2.,
            h: 1.,
        };
        canvas.blit_rotated(&texture, src, dst, WHITE, false, 90., [1., 1.]);
        assert_eq!(&canvas.pixels[16..20], &[255, 0, 0, 255]);
        assert_eq!(&canvas.pixels[32..36], &[0, 0, 255, 255]);
        canvas.fill([0; 4]);
        canvas.blit_rotated(&texture, src, dst, WHITE, true, 90., [1., 1.]);
        assert_eq!(&canvas.pixels[16..20], &[0, 0, 255, 255]);
    }

    #[test]
    fn available_original_atlases_render_pose_sheet() {
        let root = std::path::Path::new("../gameFiles/Growtopia v2-994");
        let items = std::path::Path::new("../gameFiles/Growtopia v2-994/items.dat");
        if !root.exists() || !items.exists() {
            return;
        }
        let db = ItemDatabase::parse_network(&std::fs::read(items).unwrap()).unwrap();
        let mut textures = HashMap::new();
        for (name, _) in BASE_ASSETS {
            textures.insert(
                name.to_owned(),
                crate::assets::load_texture(root.join(name)).unwrap(),
            );
        }
        let foot_path = format!(
            "game/{}",
            std::str::from_utf8(&db.records[250].texture).unwrap()
        );
        textures.insert(
            foot_path.clone(),
            crate::assets::load_texture(root.join(foot_path)).unwrap(),
        );
        let (_, _, plain) = crate::avatar::tests::scene();
        let feet: Vec<_> = layers(&plain, &db, [0., 0.], false)
            .into_iter()
            .filter(|l| l.asset == std::str::from_utf8(&db.records[250].texture).unwrap())
            .collect();
        assert_eq!(feet.len(), 2);
        assert_eq!(feet[0].cell, [0, 1]);
        assert_eq!(feet[1].cell, [0, 0]);
        let (_, _, base) = crate::avatar::tests::scene();
        let mut canvas = Canvas::new(1920, 240);
        canvas.fill([92, 213, 235, 255]);
        canvas.rect(
            Rect {
                x: 0.,
                y: 210.,
                w: 1920.,
                h: 30.,
            },
            [120, 88, 45, 255],
        );
        let camera = Camera {
            origin: [0., 0.],
            zoom: 3.,
        };
        // Idle right/left, walk right/left, rising, falling, burn, death, hidden, revived.
        for i in 0..10 {
            let mut player = base.clone();
            player.position = [16. + i as f32 * 64., 40.];
            player.facing_left = i == 1 || i == 3;
            let (grounded, vx, vy) = match i {
                2 | 3 => (true, 250., 0.),
                4 => (false, 0., -100.),
                5 => (false, 0., 200.),
                _ => (true, 0., 0.),
            };
            for _ in 0..12 {
                player.pose.update(grounded, vx, vy, 1. / 60.);
            }
            if i == 6 {
                player.hurt_flash = 0.4;
            }
            if i == 7 || i == 8 || i == 9 {
                player.killed();
                player
                    .pose
                    .update(false, 0., 0., if i == 8 { 1.1 } else { 0.125 });
            }
            if i == 8 {
                assert!(layers(&player, &db, [0.; 2], false).is_empty());
            }
            if i == 9 {
                player.respawned();
                assert!(!layers(&player, &db, [0.; 2], false).is_empty());
            }
            draw(&mut canvas, &textures, &camera, &player, &db);
        }
        std::fs::create_dir_all("validation/avatar-atlas").unwrap();
        canvas
            .write_png(std::path::Path::new(
                "validation/avatar-atlas/reconstructed-poses.png",
            ))
            .unwrap();
        // Rendering with supplied resources must produce visible pixels below the head region.
        assert_ne!(
            &canvas.pixels[(203 * 1920 + 74) * 4..(203 * 1920 + 74) * 4 + 3],
            &[92, 213, 235]
        );
    }

    #[test]
    fn original_hand_assets_render_both_directions_and_target_heights() {
        let root = std::path::Path::new("../gameFiles/Growtopia v2-994");
        if !root.exists() {
            return;
        }
        let db =
            ItemDatabase::parse_network(&std::fs::read(root.join("items.dat")).unwrap()).unwrap();
        let mut textures = HashMap::new();
        for (name, _) in BASE_ASSETS {
            textures.insert(
                name.to_owned(),
                crate::assets::load_texture(root.join(name)).unwrap(),
            );
        }
        let feet = format!(
            "game/{}",
            std::str::from_utf8(&db.records[250].texture).unwrap()
        );
        textures.insert(
            feet.clone(),
            crate::assets::load_texture(root.join(feet)).unwrap(),
        );
        let (_, _, base) = crate::avatar::tests::scene();
        let mut canvas = Canvas::new(1440, 480);
        canvas.fill([96, 215, 242, 255]);
        let camera = Camera {
            origin: [0.; 2],
            zoom: 3.,
        };
        for i in 0..8 {
            let mut player = base.clone();
            player.position = [36. + (i % 4) as f32 * 110., 45. + (i / 4) as f32 * 80.];
            let center = player.position[0] + player.size[0] * 0.5;
            let bottom = player.position[1] + player.size[1];
            player.facing_left = i % 2 == 1;
            let target = [
                center + if player.facing_left { -48. } else { 48. },
                bottom - if i % 4 < 2 { 14. } else { 55. },
            ];
            player.pose.interact(target, i >= 4);
            player
                .pose
                .update_hand(center, bottom, player.facing_left, 0.15, [0.; 4]);
            let layer = layers(&player, &db, [0.; 2], false)
                .into_iter()
                .find(|l| l.asset.ends_with("player_puncharm.rttex"))
                .unwrap();
            assert_eq!(layer.cell, [9, 0]);
            assert!(layer.scale.iter().all(|v| v.is_finite() && *v > 0.));
            draw(&mut canvas, &textures, &camera, &player, &db);
            let mut effects = crate::interaction_effects::InteractionEffects::default();
            if i >= 4 {
                effects.emit_build(target);
            } else {
                effects.emit_punch(target);
            }
            effects.draw(&mut canvas, &textures, &camera);
        }
        std::fs::create_dir_all("validation/avatar-atlas").unwrap();
        canvas
            .write_png(std::path::Path::new(
                "validation/avatar-atlas/reconstructed-hands.png",
            ))
            .unwrap();
    }
}
