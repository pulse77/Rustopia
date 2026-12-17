// SPDX-License-Identifier: MIT
//! Windows 2.994 1402bd8e4 and 1402aed48. See docs/research/tile-prompts.md.
use super::{Canvas, ItemDatabase, Rect, WHITE, WorldRenderer};
use crate::{assets::TextureData, items::ItemInfo, world::VendingState};

impl WorldRenderer {
    pub(super) fn draw_vending(
        &self,
        c: &mut Canvas,
        db: &ItemDatabase,
        atlas: &TextureData,
        machine: &ItemInfo,
        state: VendingState,
        dst: Rect,
    ) {
        let layer = |c: &mut Canvas, offset: u32| {
            let x = (machine.texture_x as u32 + offset) * 32;
            let y = machine.texture_y as u32 * 32;
            if x + 32 <= atlas.original_width && y + 32 <= atlas.original_height {
                c.blit(
                    atlas,
                    Rect {
                        x: x as f32,
                        y: y as f32,
                        w: 32.,
                        h: 32.,
                    },
                    dst,
                    WHITE,
                    false,
                );
            }
        };
        layer(c, state.cabinet);
        if let Some(stock) = db
            .records
            .get(state.item as usize)
            .filter(|_| state.item != 0)
        {
            // Center a 16px object in the window, left of the keypad. The icon
            // helper halves ordinary seed sprites, so give those a 32px box.
            let size = if stock.action == 19 && !matches!(stock.id, 0x263 | 0x1167) {
                32.
            } else {
                16.
            };
            let scale = dst.w / 32.;
            self.draw_item(
                c,
                db,
                state.item,
                Rect {
                    x: dst.x + (14. - size / 2.) * scale,
                    y: dst.y + (13. - size / 2.) * scale,
                    w: size * scale,
                    h: size * scale,
                },
            );
        }
        if state.show_lock {
            layer(c, 3);
        }
        if state.out_of_order() {
            layer(c, 2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Tile, TileExtra};

    fn state(flags: u16, id: u32, price: i32) -> VendingState {
        let mut bytes = id.to_le_bytes().to_vec();
        bytes.extend(price.to_le_bytes());
        Tile {
            component: None,
            foreground: 2978,
            background: 0,
            parent: 0,
            flags: flags | 1,
            damage: Default::default(),
            received_at: std::time::Duration::ZERO,
            effect_timer: std::time::Duration::ZERO,
            popped_until: std::time::Duration::ZERO,
            extra: Some(TileExtra::Known { kind: 24, bytes }),
        }
        .vending()
        .unwrap()
    }

    #[test]
    fn independent_vending_flags_and_price() {
        let s = state(0x240, 2, -3);
        assert!(s.show_lock && !s.out_of_order());
        assert_eq!(s.cabinet, 0);
        let s = state(0, 2, 0);
        assert!(!s.show_lock && s.out_of_order());
        assert_eq!(s.cabinet, 1);
        assert!(state(0, 0, 3).out_of_order());
    }

    #[test]
    #[ignore = "requires installed modern catalog and atlases"]
    fn vending_atlas_layers() {
        let root =
            std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("Growtopia");
        let cache = root.join("cache");
        let db =
            ItemDatabase::parse_offline(&std::fs::read(cache.join("items.dat")).unwrap()).unwrap();
        let mut renderer = WorldRenderer::default();
        for id in [2, 242, 2978, 9268] {
            renderer.load_item(id, &db, &root, &cache).unwrap();
        }
        let mut c = Canvas::new(576, 192);
        c.fill([90, 180, 200, 255]);
        for (row, id) in [2978, 9268].into_iter().enumerate() {
            let m = &db.records[id];
            let atlas =
                &renderer.textures[&format!("game/{}", String::from_utf8_lossy(&m.texture))];
            for (col, s) in [
                state(0, 0, 0),
                state(512, 0, 0),
                state(64, 2, -3),
                state(576, 2, -3),
                state(64, 242, 1),
                state(64, 242, 0),
            ]
            .into_iter()
            .enumerate()
            {
                renderer.draw_vending(
                    &mut c,
                    &db,
                    atlas,
                    m,
                    s,
                    Rect {
                        x: col as f32 * 96.,
                        y: row as f32 * 96.,
                        w: 96.,
                        h: 96.,
                    },
                );
            }
            for (a, b) in [(0, 1), (2, 3), (2, 4), (4, 5)] {
                assert!((row * 96..row * 96 + 96).any(|y| {
                    let line = &c.pixels[y * 576 * 4..];
                    line[a * 384..(a + 1) * 384] != line[b * 384..(b + 1) * 384]
                }));
            }
        }
        c.write_png(std::path::Path::new("target/vending-preview.png"))
            .unwrap();
    }
}
