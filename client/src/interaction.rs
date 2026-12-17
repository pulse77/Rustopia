//! Checked ordinary interaction state. Windows provenance: docs/research/interaction-research.
use crate::{
    items::ItemDatabase,
    world::{World, WorldObject},
};

pub fn integer(b: &[u8], offset: usize) -> Result<i32, String> {
    Ok(i32::from_le_bytes(
        b.get(offset..offset + 4)
            .ok_or("truncated interaction header")?
            .try_into()
            .unwrap(),
    ))
}
fn float(b: &[u8], offset: usize) -> Result<f32, String> {
    let value = f32::from_bits(integer(b, offset)? as u32);
    if !value.is_finite() || value.abs() > 1_000_000. {
        return Err("invalid interaction float".into());
    }
    Ok(value)
}
pub fn index(world: &World, tile: [i32; 2]) -> Result<usize, String> {
    if tile[0] < 0 || tile[1] < 0 || tile[0] as u32 >= world.width || tile[1] as u32 >= world.height
    {
        return Err("tile coordinates outside world".into());
    }
    Ok(tile[1] as usize * world.width as usize + tile[0] as usize)
}
pub fn background(action: u8) -> bool {
    matches!(action, 18 | 22 | 23 | 28)
}
// These actions use ordinary placement on both profiles.
pub fn ordinary(action: u8) -> bool {
    matches!(
        action,
        6 | 7 | 9 | 14 | 16 | 17 | 18 | 21 | 22 | 24 | 25 | 28 | 29 | 136
    )
}

pub fn door_or_portal(action: u8) -> bool {
    matches!(action, 2 | 26)
}

/// Catalog action families with a tile target. The server owns their state.
/// Exclude tools, rewards, ingredients, wearables, reserved and unknown actions.
pub fn special_foreground(action: u8) -> bool {
    door_or_portal(action) || matches!(action, 3 | 5 | 10..=12 | 27 | 31..=36 | 38..=43 | 45..=47
        | 49..=63 | 65..=106 | 108..=111
        | 113 | 116..=118 | 120 | 122..=128 | 130..=132 | 134..=135 | 138 | 140..=142 | 144..=145)
}

pub fn placeable(action: u8, modern: bool) -> bool {
    ordinary(action) || action == 19 || (modern && (action == 23 || special_foreground(action)))
}

/// Windows cursor1401bb140 classifies consumables by ItemInfo action, not ID.
/// Success, target-specific rules and inventory debits belong to server replies.
pub fn consumable(action: u8) -> bool {
    action == 8
}

/// Windows1401bb140: special ray items extend the build rectangle (`build`, native 64)
/// by 32, or 96 with clothing 0x12e8. Equipment getter140246ce0 returns avatar+33c;
/// its +10 is wire clothing slot5. Build-range modifiers come from the caller.
pub fn consumable_reach(id: u16, clothing: &[u16; 9], build: f32) -> Option<f32> {
    if matches!(id, 0xe78 | 0x10bc | 0x18b6) {
        None
    } else if (0x12ec..0x12f1).contains(&id) {
        Some(build + if clothing[5] == 0x12e8 { 96. } else { 32. })
    } else {
        Some(build)
    }
}

pub fn tile_change_at(
    world: &mut World,
    db: &ItemDatabase,
    b: &[u8],
    now: std::time::Duration,
) -> Result<Option<u16>, String> {
    let i = index(world, [integer(b, 44)?, integer(b, 48)?])?;
    let id = u16::try_from(integer(b, 20)?).map_err(|_| "invalid tile change item")?;
    let item = db
        .records
        .get(id as usize)
        .ok_or("tile change item outside catalog")?;
    let modern = world.serialization.is_some();
    let tile = &mut world.tiles[i];
    // Only apply confirmed bucket changes. A full tile refresh replaces the flag directly.
    if modern && id == 822 && item.action == 8 {
        tile.flags ^= crate::tile_visuals::WATER;
        return Ok(Some(id));
    }
    // 14029f630 branches on action type zero; fist18 and blank0 both clear.
    if item.action == 0 {
        tile.damage = Default::default();
        if tile.foreground != 0 {
            tile.effect_timer = Default::default();
            tile.foreground = 0;
            tile.extra = None;
            if world.world_lock == Some(i) {
                world.world_lock = None;
            }
            tile.flags &= !(1 | 4 | 0x40 | 0x80 | 0x200);
        } else {
            tile.background = 0;
            tile.flags &= !0x100;
        }
        Ok(None)
    } else if item.action == 19 {
        // Windows14029f630 ->1402900b8: occupied foreground is ignored.
        if tile.foreground != 0 {
            if let Some(crate::world::TileExtra::Tree(tree)) = &mut tile.extra {
                tree.fruit_count = b[3];
                tile.flags = (tile.flags & !8) | if b[2] == 1 { 8 } else { 0 } | 0x10;
            }
            return Ok(None);
        }
        tile.foreground = id;
        tile.flags = (tile.flags & !8) | if b[2] == 1 { 8 } else { 0 } | 1 | 0x10;
        tile.damage = Default::default();
        // Initialize(action19) defaults fruit count3, but PlantSeed overwrites it0.
        tile.extra = Some(crate::world::TileExtra::Tree(
            crate::world::TreeGrowth::new(0, b[3], now),
        ));
        Ok(Some(id))
    } else {
        // A server subtype3 is explicitly placement, even for an action8 ID.
        // It is distinct from merely sending a consumable-use request.
        if !placeable(item.action, modern) && !consumable(item.action) {
            return Err(format!(
                "unsupported placement action {} for item {id}",
                item.action
            ));
        }
        tile.damage = Default::default();
        if background(item.action) {
            tile.background = id;
        } else {
            tile.effect_timer = Default::default();
            tile.foreground = id;
            tile.extra = None;
            tile.flags &= !1;
            if world.world_lock == Some(i) {
                world.world_lock = None;
            }
        }
        Ok(Some(id))
    }
}

/// Windows14029a1c4 subtype12: tree age/count/flags, or harvested removal.
pub fn tree_change(world: &mut World, b: &[u8], now: std::time::Duration) -> Result<(), String> {
    let i = index(world, [integer(b, 44)?, integer(b, 48)?])?;
    let age = integer(b, 8)?;
    let fruit_count = b[20];
    let tile = &mut world.tiles[i];
    let Some(crate::world::TileExtra::Tree(tree)) = &mut tile.extra else {
        return Ok(());
    };
    if age == -1 {
        tile.foreground = 0;
        tile.extra = None;
        tile.damage = Default::default();
        tile.flags &= !(1 | 4 | 0x40 | 0x80 | 0x200 | 0xe000);
    } else {
        tree.set_elapsed(age as u32, now);
        tree.fruit_count = fruit_count;
        tile.flags = (tile.flags & !(8 | 0x10))
            | if b[2] == 1 { 8 } else { 0 }
            | if b[3] == 1 { 0x10 } else { 0 };
    }
    Ok(())
}

/// Ordinary subtype8 increments; Windows14029a1c4 ->14028fcd8.
// Tile::ApplyDamage (Android 0093c8d4, Windows 14028fcd8).
// One transition per received hit, independent of the damage magnitude.
fn switches_on_hit(action: u8, id: u16, first: bool) -> bool {
    match action {
        12 | 122 => match id {
            0x774 => false,
            0x1314 | 0xe20 | 0x1380 => first,
            _ => true,
        },
        31 | 32 | 39 | 45 => {
            let adventure = ((0x69e..=0x6a6).contains(&id) && id % 2 == 0)
                || matches!(id, 0x126c | 0x1282);
            !adventure && !(action == 45 && matches!(id, 0xebc | 0x1268))
        }
        _ => id == 0xeb8,
    }
}

pub fn tile_damage(
    world: &mut World,
    db: &ItemDatabase,
    b: &[u8],
    now: std::time::Duration,
) -> Result<Option<usize>, String> {
    let i = index(world, [integer(b, 44)?, integer(b, 48)?])?;
    let increment =
        u8::try_from(integer(b, 20)?).map_err(|_| "tile damage increment outside 0..255")?;
    let tile = &mut world.tiles[i];
    let id = if tile.foreground != 0 {
        tile.foreground
    } else {
        tile.background
    };
    if id == 0 {
        return Ok(None);
    }
    let item = db
        .records
        .get(id as usize)
        .ok_or("damaged item outside catalog")?;
    let switch = tile.foreground != 0 && switches_on_hit(item.action, id, true);
    if world.serialization.is_none() && !switch && (!ordinary(item.action) || tile.extra.is_some()) {
        return Err(format!("unsupported damage behavior for item {id}"));
    }
    let expires = now
        .checked_add(std::time::Duration::from_secs(item.reset_time as u64))
        .ok_or("tile damage expiry overflow")?;
    tile.damage.expire(now);
    if switch && switches_on_hit(item.action, id, tile.damage.amount == 0) {
        tile.flags ^= 0x40;
    }
    if item.break_hits == 0 {
        return Ok(Some(i));
    }
    tile.damage.amount =
        (tile.damage.amount as u16 + increment as u16).min(item.break_hits as u16) as u8;
    tile.damage.expires = expires;
    Ok(Some(i))
}

pub fn request(subtype: u8, value: u32, position: [f32; 2], tile: [i32; 2]) -> Vec<u8> {
    // Native sender includes one unwritten framing byte; sanitize it deterministically.
    let mut b = vec![0; 61];
    b[0] = 4;
    b[4] = subtype;
    b[24..28].copy_from_slice(&value.to_le_bytes());
    for (offset, value) in [(28, position[0]), (32, position[1])] {
        b[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }
    for (offset, value) in [(48, tile[0]), (52, tile[1])] {
        b[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }
    b
}

/// Subtype14: spawn (-1), modify (-3), or removal/collection by an actor.
/// Returns the removed object so the session can award it only to the local actor.
pub fn object_change(
    world: &mut World,
    db: &ItemDatabase,
    b: &[u8],
    now: std::time::Duration,
) -> Result<Option<WorldObject>, String> {
    let actor = integer(b, 4)?;
    let value = integer(b, 20)?;
    if actor == -1 || actor == -3 {
        let id = u16::try_from(value).map_err(|_| "invalid dropped item ID")?;
        if id as usize >= db.records.len() {
            return Err("dropped item outside catalog".into());
        }
        let amount = float(b, 16)?;
        if amount < 1. || amount > 255. {
            return Err("invalid dropped item count".into());
        }
        let x = float(b, 24)?;
        let y = float(b, 28)?;
        if x < 0. || y < 0. || x >= world.width as f32 * 32. || y >= world.height as f32 * 32. {
            return Err("dropped object outside world".into());
        }
        let uid = if actor == -1 {
            world
                .last_object_uid
                .checked_add(1)
                .ok_or("object UID overflow")?
        } else {
            integer(b, 8)? as u32
        };
        let object = WorldObject {
            item: id,
            x,
            y,
            amount: amount as u8,
            flags: *b.get(1).ok_or("truncated object flags")?,
            uid,
            spawned_at: (actor == -1).then_some(now),
            picked_at: None,
        };
        if actor == -3 {
            if let Some(existing) = world.objects.iter_mut().find(|o| o.uid == uid) {
                // Native modification changes payload fields, retaining both visual clocks.
                *existing = WorldObject {
                    spawned_at: existing.spawned_at,
                    picked_at: existing.picked_at,
                    ..object
                };
            }
        } else {
            if world.objects.len() >= 65_000 || world.objects.iter().any(|o| o.uid == uid) {
                return Err("object limit or duplicate UID".into());
            }
            world.objects.push(object);
            world.last_object_uid = uid;
        }
        Ok(None)
    } else {
        let uid = value as u32;
        Ok(world
            .objects
            .iter()
            .position(|o| o.uid == uid)
            .map(|i| world.objects.remove(i)))
    }
}
