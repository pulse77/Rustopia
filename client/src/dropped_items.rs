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
        let factor = scale(object, now);
        // DrawObject's native early exit also suppresses the quantity label.
        if factor < 0.1 {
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
            if let Some(t) =
                textures.get(&format!("game/{}", String::from_utf8_lossy(&item.texture)))
            {
                let frame = crate::tile_visuals::icon_frame(item);
                c.blit(
                    t,
                    Rect {
                        x: frame[0] as f32 * 32.,
                        y: frame[1] as f32 * 32.,
                        w: 32.,
                        h: 32.,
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
            if !matches!(item.id, 112 | 615 | 1626 | 5996 | 2034 | 2036 | 4455 | 4490) {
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
            let text = object.amount.to_string();
            let font_scale = camera.zoom * 0.3;
            let x = center[0] + 7. * camera.zoom - res.normal.text_width(&text, font_scale);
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
