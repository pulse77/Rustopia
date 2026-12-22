//! Windows 2.994 dropped object appearance. See docs/research/dropped-item-animation.
use crate::{
    assets::TextureData,
    avatar::Camera,
    items::{ItemDatabase, ItemInfo},
    render::{Canvas, Rect, Resources},
    world::{World, WorldObject},
};
use std::{collections::HashMap, time::Duration};

pub const BOX_ASSET: &str = "game/pickup_box.rttex";

/// Native GetScaleEffect also releases an unacknowledged pickup after3s.
pub fn expire_pickups(world: &mut World, now: Duration) {
    for object in &mut world.objects {
        if object
            .picked_at
            .is_some_and(|at| now.saturating_sub(at) > Duration::from_secs(3))
        {
            object.picked_at = None;
            object.flags &= !1;
        }
    }
}

/// Windows140091658/1400904ec/1402b8104: phase depends on item ID, not UID.
pub fn bob(item: u16, now: Duration) -> f32 {
    let phase = item as u32 * 10;
    let period = phase % 600 + 1000;
    let ticks = (now.as_millis() as u32).wrapping_add(phase);
    let angle = (ticks % period) as f32 / period as f32 * (3.141592 * 2.);
    (angle.sin() + 1.) * 1.5
}

/// Windows14029df94. Map-loaded objects lack a spawn clock. Subtype14 spawns
/// grow quadratically for630ms; pickup attempts override that growth for3s.
pub fn scale(object: &WorldObject, now: Duration) -> f32 {
    if let Some(at) = object.picked_at {
        let age = now.saturating_sub(at).as_secs_f32();
        if age <= 3. {
            return if object.flags & 1 == 0 {
                0.995
            } else {
                (1. - age).max(0.)
            };
        }
    }
    object.spawned_at.map_or(1., |at| {
        (now.saturating_sub(at).as_secs_f32() / 0.630)
            .min(1.)
            .powi(2)
    })
}

/// Windows140236750. Ordinary seeds bypass the box call entirely.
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

/// DrawFrame exclusions of 5.63 ItemInfo::DontDrawFrame (14065be50; caller DrawObject
/// 14045ae28): items 112, 611, 1626, 5996, 2034, 2036, 4455, 4490 and 12250, plus the
/// dontDrawFrame flag (+0x134). In 5.43 that flag comes only from the server's "NOFRAME"
/// item config, never from items.dat, so the client has no source for it and treats it as clear.
pub fn dont_draw_frame(id: u32) -> bool {
    matches!(id, 112 | 611 | 1626 | 5996 | 2034 | 2036 | 4455 | 4490 | 12250)
}

/// 5.63 DrawObject (14045a39f..14045a3df; 5.43 WorldRenderer 0x8900000000 mask): an object
/// whose centre lies on a closed (flag 0x40 clear) TILE_COLLISION_IF_OFF (4) tile whose
/// foreground is a chest (32), pinata (35) or lab (39) is not drawn at all.
pub fn hidden_in_container(world: &World, db: &ItemDatabase, object: &crate::world::WorldObject) -> bool {
    let (x, y) = ((object.x + 8.) / 32., (object.y + 8.) / 32.);
    if x < 0. || y < 0. || x >= world.width as f32 || y >= world.height as f32 {
        return false;
    }
    let Some(tile) = world.tiles.get(y as usize * world.width as usize + x as usize) else {
        return false;
    };
    let Some(item) = db.records.get(tile.foreground as usize) else { return false };
    item.collision_type == 4 && tile.flags & 0x40 == 0 && matches!(item.action, 32 | 35 | 39)
}

pub fn draw(
    c: &mut Canvas,
    res: &Resources,
    textures: &HashMap<String, TextureData>,
    world: &World,
    db: &ItemDatabase,
    camera: &Camera,
    now: Duration,
    shadow: bool,
) {
    for object in &world.objects {
        let Some(item) = db.records.get(object.item as usize) else {
            continue;
        };
        let gem;
        let item = if item.action == 4 {
            gem = crate::tile_visuals::gem_icon(item, object.amount.into());
            &gem
        } else {
            item
        };
        let factor = scale(object, now);
        // DrawObject's native early exit also suppresses the quantity label.
        if factor < 0.1 || hidden_in_container(world, db, object) {
            continue;
        }
        let offset = if shadow { [4., 12.] } else { [8., 8.] };
        let center = camera.project([
            object.x + offset[0],
            object.y + offset[1] + bob(object.item, now),
        ]);
        let size = 16. * camera.zoom * factor;
        if center[0] + 10. * camera.zoom < 0.
            || center[0] - 10. * camera.zoom > c.width as f32
            || center[1] + 10. * camera.zoom < 0.
            || center[1] - 10. * camera.zoom > c.height as f32
        {
            continue;
        }
        let ordinary_seed = item.action == 19 && !matches!(item.id, 0x263 | 0x1167);
        if ordinary_seed {
            if let Some(t) = textures.get("game/seed.rttex") {
                for (column, row, color, alpha) in [
                    (item.seed_base, 0, item.seed_color, 1.),
                    (item.seed_overlay, 1, item.seed_overlay_color, 0.6),
                ] {
                    let mut tint = if shadow {
                        [0, 0, 0, 128]
                    } else {
                        crate::tile_visuals::item_color(color)
                    };
                    tint[3] = (tint[3] as f32 * alpha) as u8;
                    c.blit(
                        t,
                        Rect {
                            x: column as f32 * 16.,
                            y: row as f32 * 16.,
                            w: 16.,
                            h: 16.,
                        },
                        Rect {
                            x: center[0] - size * 0.5,
                            y: center[1] - size * 0.5,
                            w: size,
                            h: size,
                        },
                        tint,
                        false,
                    );
                    if shadow {
                        break;
                    }
                }
            }
        } else {
            // 5.63 DrawObject `14045aa0d`: GetTileSheetByID(id, icon=true).
            let place = Rect { x: center[0] - size * 0.5, y: center[1] - size * 0.5, w: size, h: size };
            let tint = if shadow { [0, 0, 0, 128] } else { [255; 4] };
            if !crate::small_details::draw_item(c, textures, db, item, place, tint, Some(now), shadow)
                && let Some((t, src)) = crate::tile_visuals::icon_source(textures, item)
            {
                c.blit(
                    t,
                    src,
                    crate::tile_visuals::icon_destination(
                        src,
                        Rect {
                            x: center[0] - size * 0.5,
                            y: center[1] - size * 0.5,
                            w: size,
                            h: size,
                        },
                    ),
                    match item.id {
                        _ if shadow => [0, 0, 0, 128],
                        1626 => crate::battle::team_color(object.amount),
                        _ => [255; 4],
                    },
                    false,
                );
            }
            if !dont_draw_frame(item.id) && !crate::small_details::boxless(item) {
                if let Some(t) = textures.get(BOX_ASSET) {
                    let size = 20. * camera.zoom * factor;
                    c.blit(
                        t,
                        Rect {
                            x: box_frame(item) as f32 * 20.,
                            y: 0.,
                            w: 20.,
                            h: 20.,
                        },
                        Rect {
                            x: center[0] - size * 0.5,
                            y: center[1] - size * 0.5,
                            w: size,
                            h: size,
                        },
                        if shadow { [0, 0, 0, 128] } else { [255; 4] },
                        false,
                    );
                }
            }
        }
        if !shadow && object.amount > 1 && item.action != 4 && !matches!(item.id, 1626 | 5996) {
            let (text, perfect, right) = crate::small_details::count_text(item, object.amount.into());
            let font_scale = camera.zoom * 0.3;
            let x = center[0] + (7. + right) * camera.zoom - res.normal.text_width(&text, font_scale);
            let y = center[1];
            c.text(
                &res.normal,
                &text,
                x + 1.,
                y + 1.,
                font_scale,
                [0, 0, 0, 150],
                false,
            );
            let text = if perfect { format!("`2{text}``") } else { text };
            c.text(&res.normal, &text, x, y, font_scale, [255; 4], false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn object() -> WorldObject {
        WorldObject {
            item: 8,
            x: 0.,
            y: 0.,
            amount: 5,
            flags: 0,
            uid: 1,
            spawned_at: None,
            picked_at: None,
        }
    }
    #[test]
    fn native_spawn_and_pending_pickup_boundaries() {
        let mut o = object();
        assert_eq!(scale(&o, Duration::ZERO), 1.);
        o.spawned_at = Some(Duration::from_secs(1));
        assert_eq!(scale(&o, Duration::from_secs(1)), 0.);
        assert!((scale(&o, Duration::from_millis(1315)) - 0.25).abs() < 0.00001);
        assert_eq!(scale(&o, Duration::from_millis(1630)), 1.);
        o.picked_at = Some(Duration::from_secs(2));
        assert_eq!(scale(&o, Duration::from_secs(3)), 0.995);
        o.flags = 1;
        assert_eq!(scale(&o, Duration::from_millis(2500)), 0.5);
        assert_eq!(scale(&o, Duration::from_secs(5)), 0.);
        assert_eq!(scale(&o, Duration::from_millis(5001)), 1.);
        let (mut world, _, _) = crate::avatar::tests::scene();
        world.objects.push(o);
        expire_pickups(&mut world, Duration::from_secs(5));
        assert!(world.objects[0].picked_at.is_some());
        assert_eq!(world.objects[0].flags & 1, 1);
        expire_pickups(&mut world, Duration::from_millis(5001));
        assert!(world.objects[0].picked_at.is_none());
        assert_eq!(world.objects[0].flags & 1, 0);
    }
    #[test]
    fn frame_exclusions_follow_5_63_dont_draw_frame() {
        for id in [112, 611, 1626, 5996, 2034, 2036, 4455, 4490, 12250] {
            assert!(dont_draw_frame(id), "{id}");
        }
        // 615 was a transcription error for 611.
        assert!(!dont_draw_frame(615));
        assert!(!dont_draw_frame(2));
    }
    #[test]
    fn closed_chest_pinata_and_lab_tiles_hide_objects() {
        let (mut world, mut db, _) = crate::avatar::tests::scene();
        let id = db.records.len() - 1;
        let mut o = object();
        o.x = 32. * 2. + 4.;
        o.y = 32. * 1. + 4.;
        let index = world.width as usize + 2;
        world.tiles[index].foreground = id as u16;
        for (action, collision, flags, hidden) in [
            (32, 4, 0, true),
            (35, 4, 0, true),
            (39, 4, 0, true),
            (32, 4, 0x40, false),
            (32, 1, 0, false),
            (33, 4, 0, false),
        ] {
            db.records[id].action = action;
            db.records[id].collision_type = collision;
            world.tiles[index].flags = flags;
            assert_eq!(hidden_in_container(&world, &db, &o), hidden, "{action} {collision} {flags:#x}");
        }
        o.x = -100.;
        assert!(!hidden_in_container(&world, &db, &o));
    }
    #[test]
    fn bob_uses_item_specific_period_and_phase() {
        // Item8 has1080ms period and80ms phase; quartercycle hits3px.
        assert!((bob(8, Duration::from_millis(190)) - 3.).abs() < 0.00001);
        assert!(bob(8, Duration::from_millis(730)).abs() < 0.00001);
        assert!((bob(8, Duration::ZERO) - bob(8, Duration::from_millis(1080))).abs() < 0.00001);
    }
    #[test]
    fn original_assets_render_box_seed_shadow_and_bob() {
        use crate::assets;
        use std::path::Path;
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
        if !root.join("items.dat").is_file() {
            return;
        }
        let db =
            ItemDatabase::parse_network(&std::fs::read(root.join("items.dat")).unwrap()).unwrap();
        let res = Resources::load(&root).unwrap();
        let mut textures = HashMap::new();
        for name in [BOX_ASSET, "game/seed.rttex", "game/tiles_page1.rttex"] {
            textures.insert(name.into(), assets::load_texture(root.join(name)).unwrap());
        }
        let (mut world, _, _) = crate::avatar::tests::scene();
        world.objects = vec![
            WorldObject {
                x: 36.,
                y: 24.,
                ..object()
            },
            WorldObject {
                item: 3,
                x: 80.,
                y: 24.,
                amount: 30,
                ..object()
            },
        ];
        let camera = Camera {
            origin: [0., 0.],
            zoom: 5.,
        };
        let render = |time, shadow| {
            let mut c = Canvas::new(560, 260);
            c.fill([96, 215, 242, 255]);
            if shadow {
                draw(&mut c, &res, &textures, &world, &db, &camera, time, true);
            }
            draw(&mut c, &res, &textures, &world, &db, &camera, time, false);
            c
        };
        let low = render(Duration::from_millis(190), true);
        let high = render(Duration::from_millis(730), true);
        assert_ne!(low.pixels, high.pixels);
        assert_ne!(low.pixels, render(Duration::from_millis(190), false).pixels);
        low.write_png(Path::new("target/dropped-items-low-preview.png"))
            .unwrap();
        high.write_png(Path::new("target/dropped-items-high-preview.png"))
            .unwrap();
    }
}
