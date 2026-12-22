//! The MAGPLANT 5000 Remote (item action 112). The server names what the remote plants or builds
//! and which block it drains (OnPlanterActivated, 5.63 14055c360); the session keeps those three
//! numbers. Wrenching a magplant is an ordinary tile request answered with an ordinary dialog.
use crate::{
    items::{ItemDatabase, ItemInfo},
    render::Rect,
    world::{TileExtra, World},
};

/// ITEM_TYPE_ITEM_PLANTER.
const REMOTE: u8 = 112;
const SEED: u8 = 19;

fn stored(planter: [u32; 3], db: &ItemDatabase) -> Option<&ItemInfo> {
    db.records.get(planter[0] as usize).filter(|item| item.id != 0)
}

/// Small picture of the stored item over the remote's icon, wherever the icon is drawn
/// (RenderGUIItem 1404383a0). `r` is the 32x32 icon's place.
pub fn badge(item: &ItemInfo, planter: [u32; 3], db: &ItemDatabase, r: Rect) -> Option<(u16, Rect)> {
    if item.action != REMOTE {
        return None;
    }
    let stored = stored(planter, db)?;
    let (scale, right) = if stored.action == SEED && stored.id != 0x263 { (0.75, 14.) } else { (0.5, 30.) };
    let unit = r.w / 32. * scale;
    Some((stored.id as u16, Rect { x: r.x + right * unit, y: r.y, w: 32. * unit, h: 32. * unit }))
}

/// A remote that game packet 13 just added goes into quick slot 1 and into the hand at once.
pub fn received(payload: &[u8], db: &ItemDatabase) -> Option<u16> {
    let id = u32::from_le_bytes(payload.get(20..24)?.try_into().ok()?);
    let gained = payload[2] == 0;
    let item = db.records.get(id as usize)?;
    (gained && item.action == REMOTE).then_some(id as u16)
}

/// What the player's own build animation shows (OnTileCreate 1403d9cc0): the held item, or a
/// remote's stored seed. None when the remote's block is gone or empty: then nothing shows,
/// although the request is still sent.
pub fn shown_build(item: &ItemInfo, planter: [u32; 3], world: &World, db: &ItemDatabase) -> Option<(u16, u8)> {
    if item.action != REMOTE {
        return Some((item.id as u16, item.action));
    }
    if source_count(planter, world)? == 0 {
        return None;
    }
    Some(match stored(planter, db) {
        Some(seed) if seed.action == SEED => (seed.id as u16, SEED),
        _ => (item.id as u16, item.action),
    })
}

/// How many items the block at the planter's tile holds: extras 62 and 71 carry that record.
fn source_count(planter: [u32; 3], world: &World) -> Option<i32> {
    let [_, x, y] = planter;
    if x >= world.width || y >= world.height {
        return None;
    }
    let tile = world.tiles.get((y * world.width + x) as usize)?;
    let (bytes, at) = match tile.extra.as_ref()? {
        TileExtra::Known { kind: 62, bytes } => (bytes, 4),
        TileExtra::Known { kind: 71, bytes } => (bytes, 20),
        _ => return None,
    };
    Some(i32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

/// The action an item plants or builds with: a remote acts as its stored item (1405529d0,
/// 140552250).
pub fn build_action(item: &ItemInfo, planter: [u32; 3], db: &ItemDatabase) -> u8 {
    if item.action == REMOTE { stored(planter, db).map_or(REMOTE, |stored| stored.action) } else { item.action }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Item 4 is the remote, 3 a seed and 2 a block. A magplant with `count` items is at (1, 2).
    fn setting(count: i32) -> (World, ItemDatabase) {
        let (mut world, ..) = crate::avatar::tests::scene();
        let mut db = crate::hazards::tests::database(0x1700);
        db.records[4].action = REMOTE;
        db.records[3].action = SEED;
        db.records[2].action = 17;
        let mut bytes = 3u32.to_le_bytes().to_vec();
        bytes.extend(count.to_le_bytes());
        bytes.extend([1, 1, 0x88, 0x13, 0, 0]);
        let at = (2 * world.width + 1) as usize;
        world.tiles[at].extra = Some(TileExtra::Known { kind: 62, bytes });
        (world, db)
    }

    #[test]
    fn the_remote_shows_what_it_holds() {
        let (_, db) = setting(1);
        let r = Rect { x: 10., y: 20., w: 64., h: 64. };
        let shape = |id| badge(&db.records[4], [id, 1, 2], &db, r).map(|(id, r)| (id, [r.x, r.y, r.w]));
        assert_eq!(shape(2), Some((2, [40., 20., 32.])));
        assert_eq!(shape(3), Some((3, [31., 20., 48.])));
        assert_eq!(shape(0), None);
        assert!(badge(&db.records[2], [3, 1, 2], &db, r).is_none());
    }

    #[test]
    fn a_new_remote_goes_into_the_hand() {
        let (_, db) = setting(1);
        let mut payload = [0u8; 56];
        payload[0] = 13;
        payload[3] = 1;
        payload[20] = 4;
        assert_eq!(received(&payload, &db), Some(4));
        payload[2] = 1;
        assert_eq!(received(&payload, &db), None, "removed");
        payload[2] = 0;
        payload[20] = 2;
        assert_eq!(received(&payload, &db), None, "another item");
        assert_eq!(received(&payload[..10], &db), None);
    }

    #[test]
    fn planting_shows_the_stored_seed_unless_the_block_is_empty() {
        let (world, db) = setting(6);
        let remote = &db.records[4];
        assert_eq!(shown_build(remote, [3, 1, 2], &world, &db), Some((3, SEED)));
        assert_eq!(shown_build(remote, [2, 1, 2], &world, &db), Some((4, REMOTE)));
        assert_eq!(shown_build(remote, [3, 2, 2], &world, &db), None, "no block there");
        assert_eq!(shown_build(remote, [3, 99, 2], &world, &db), None);
        assert_eq!(shown_build(&db.records[2], [0; 3], &world, &db), Some((2, 17)));
        let (empty, _) = setting(0);
        assert_eq!(shown_build(remote, [3, 1, 2], &empty, &db), None);
    }

    #[test]
    fn a_remote_acts_as_its_stored_item() {
        let (_, db) = setting(1);
        assert_eq!(build_action(&db.records[4], [3, 1, 2], &db), SEED);
        assert_eq!(build_action(&db.records[4], [0, 0, 0], &db), REMOTE);
        assert_eq!(build_action(&db.records[2], [3, 1, 2], &db), 17);
    }
}
