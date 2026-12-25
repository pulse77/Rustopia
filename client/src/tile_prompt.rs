// SPDX-License-Identifier: MIT
//! See docs/research/tile-prompts.md for the 2.994 branches and 5.62 references.
use super::{Canvas, ItemDatabase, Rect, Resources, WHITE, World};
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

fn vending(name: Option<&[u8]>, price: i32) -> String {
    let Some(name) = name.filter(|n| !n.is_empty() && price != 0) else {
        return "`2Vending Machine``\n`wOUT OF ORDER``".into();
    };
    let rate = if price < 0 {
        format!("{} per World Lock", price.unsigned_abs())
    } else {
        format!("{price} World Locks each")
    };
    format!(
        "`2{} Vending Machine``\n`w{rate}``",
        String::from_utf8_lossy(name)
    )
}

pub(super) fn underfoot(
    world: &World,
    index: usize,
    db: &ItemDatabase,
    user: Option<i32>,
    now: std::time::Duration,
    avatar_flags: u32,
) -> Option<Prompt> {
    let tile = world.tiles.get(index)?;
    if let Some(result) = special::caption(world, index, db, user, now) {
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
        TileExtra::Door { label, flags, .. } => {
            let locked = flags & 8 != 0 && !world.can_edit(index, user).unwrap_or(false);
            (
                if locked && label.is_empty() {
                    "`w<Locked>``".into()
                } else {
                    String::from_utf8_lossy(label).into_owned()
                },
                if locked { RESTRICTED } else { DOOR },
            )
        }
        TileExtra::Sign { label, .. } => (
            // 5.63 140519b76: an empty sign or one holding a single space shows nothing.
            if label.is_empty() || label.as_slice() == b" " {
                return None;
            } else if tile.foreground == 0x1176 && avatar_flags & 0x10000 == 0 {
                // 5.63 140519bb4: the zombie sign (4470) reads normally only when avatar
                // flags +0x190 bit 16 is set; IsModOrSuperModAndGhost (14050b6e0) also
                // reads it but is not modelled.
                ZOMBIE_SIGN.into()
            } else {
                String::from_utf8_lossy(label).into_owned()
            },
            if tile.foreground == 0x1176 {
                (0x3b5b3aff, 0x42e48bff)
            } else {
                SIGN
            },
        ),
        // 5.63 leaves the checkout counter out of the vending bubble.
        TileExtra::Known { kind: 24, .. } if tile.foreground == crate::checkout::COUNTER => return None,
        TileExtra::Known { kind: 24, .. } => {
            let state = tile.vending()?;
            let name = db
                .records
                .get(state.item as usize)
                .filter(|_| !state.out_of_order())
                .map(|i| i.name.as_slice());
            (vending(name, state.price), MACHINE)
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
            (extra.item_label()?, crate::tile_info::named_colors(tile.foreground, action))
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
    pub(super) fn draw(&self, c: &mut Canvas, res: &Resources, [cx, top]: [f32; 2], zoom: f32, alpha: f32) {
        // Fixed UI text size. Only the attachment point moves with the world camera.
        let unit = (c.width as f32 / 940.)
            .min(c.height as f32 / 600.)
            .clamp(0.5, 2.);
        let h = 30. * unit;
        let (font, scale) = res.font(h);
        let lines: Vec<_> = self.text.lines().take(8).collect();
        let width = lines
            .iter()
            .map(|s| font.text_width(s, scale))
            .fold(0., f32::max);
        if width <= 0. {
            return;
        }
        let fit = ((c.width as f32 - 30. * unit) / width).clamp(0.01, 1.);
        let line = h * fit;
        let w = width * fit + 28. * unit;
        let height = line * lines.len() as f32 + 22. * unit;
        let r = Rect {
            x: (cx - w * 0.5)
                .clamp(0., (c.width as f32 - w).max(0.))
                .round(),
            y: (top - 22. * zoom - 20. * unit - height)
                .clamp(0., (c.height as f32 - height).max(0.))
                .round(),
            w,
            h: height,
        };
        let fade = |mut color: [u8; 4]| {
            color[3] = (f32::from(color[3]) * alpha) as u8;
            color
        };
        let color = |value| fade(crate::tile_visuals::item_color(value));
        let pad = 5. * unit;
        c.rect(
            Rect {
                x: r.x + pad,
                y: r.y + pad,
                w: w - 2. * pad,
                h: height - 2. * pad,
            },
            color(self.colors.0),
        );
        crate::world_hud::frame(
            c,
            res.tex("game/gui_box_white.rttex"),
            r,
            color(self.colors.1),
            unit,
        );
        // The whole caption is one text in the original, so a colour lasts past its line.
        let mut colors = String::new();
        for (i, s) in lines.iter().enumerate() {
            let x = r.x + (w - font.text_width(s, scale * fit)) * 0.5;
            c.text(
                font,
                &format!("{colors}{s}"),
                x.round(),
                (r.y + 9. * unit + i as f32 * line).round(),
                scale * fit,
                fade(WHITE),
                false,
            );
            font.walk(s, |step| match step {
                crate::assets::TextStep::Push(code) => colors.extend(['`', code]),
                crate::assets::TextStep::Pop => colors.truncate(colors.len().saturating_sub(2)),
                _ => {}
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vending_state_and_price_direction() {
        assert_eq!(vending(None, 5), vending(Some(b"Dirt"), 0));
        assert!(vending(None, 0).contains("OUT OF ORDER"));
        assert!(vending(Some(b"Dirt"), -3).contains("Dirt Vending Machine``\n`w3 per World Lock"));
        assert!(vending(Some(b"Dirt"), 2).contains("2 World Locks each"));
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
            (350., vending(None, 0), MACHINE),
            (500., vending(Some(b"Dirt"), -3), MACHINE),
        ] {
            Prompt { text, colors }.draw(&mut c, &res, [470., top], 1.5, 1.);
        }
        assert!(c.pixels.chunks_exact(4).any(|p| p == [30, 30, 30, 255]));
        c.write_png(std::path::Path::new("target/tile-prompts.png"))
            .unwrap();
    }
}
