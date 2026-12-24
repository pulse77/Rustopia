//! The Magic Magnet (item 8304, the "magic compass" of `OnMagicCompassTrackingItemIDChanged`):
//! the picture of the item it follows over its own icon in the inventory.
//!
//! 5.63 reads the tracked item (GameLogicComponent +0xe8) in two places: the pickup filter
//! `140553440`, ported in `network/session.rs`, and `RenderGUIItem` `1404383a0`, ported here.
//! Nothing in the world points at the item: there is no arrow, glow or distance, and the client
//! sends nothing for it. See `docs/research/dungeons-and-finders.md`.
use crate::{items::ItemDatabase, render::Rect};

pub const MAGIC_MAGNET: u16 = 8304;
const SEED: u8 = 19;

/// The tracked item and its place over the 32x32 icon `r`. The original draws it only at the
/// scale of the inventory window (`140769100`).
pub fn badge(item: u16, tracked: u32, db: &ItemDatabase, r: Rect) -> Option<(u16, Rect)> {
    if item != MAGIC_MAGNET || tracked == 0 {
        return None;
    }
    let shown = db.records.get(usize::try_from(tracked).ok()?)?;
    let (scale, right) = if shown.action == SEED && tracked != 0x263 { (0.75, 14.) } else { (0.5, 30.) };
    let unit = r.w / 32. * scale;
    Some((u16::try_from(tracked).ok()?, Rect { x: r.x + right * unit, y: r.y, w: 32. * unit, h: 32. * unit }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_magnet_shows_what_it_follows() {
        let (_, mut db, _) = crate::avatar::tests::scene();
        let mut seed = db.records[1].clone();
        (seed.id, seed.action) = (2, SEED);
        db.records.push(seed);
        let icon = Rect { x: 100., y: 50., w: 64., h: 64. };
        let (id, r) = badge(MAGIC_MAGNET, 1, &db, icon).unwrap();
        assert_eq!((id, r.x, r.y, r.w, r.h), (1, 130., 50., 32., 32.));
        let (id, r) = badge(MAGIC_MAGNET, 2, &db, icon).unwrap();
        assert_eq!((id, r.x, r.w), (2, 121., 48.));
        for (item, tracked) in [(MAGIC_MAGNET, 0), (1, 1), (MAGIC_MAGNET, 99_999), (MAGIC_MAGNET, u32::MAX)] {
            assert!(badge(item, tracked, &db, icon).is_none(), "{item} {tracked}");
        }
    }
}
