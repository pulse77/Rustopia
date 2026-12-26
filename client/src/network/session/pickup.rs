//! Picking up dropped items (5.63 GameLogicComponent::OnActivateObject 140553300).
use super::*;
use crate::{
    avatar::{self, Player},
    dropped_items,
    net_health::GEMS,
    world::{World, WorldObject},
};

const MAGIC_COMPASS: u16 = 8304;
/// WorldObject::GetScaleEffect (5.43 140d16e10) clears m_timeTouched after 3 s; until then the
/// object is not tried again.
const RETRY: Duration = Duration::from_secs(3);

impl Session {
    /// Picks up what the avatar touches.
    pub(super) fn collect_nearby(&mut self) -> Result<(), String> {
        // 5.43 NetAvatar::OnUpdate 140b807b0 touches world objects only without state bit 0
        // (ghost), as ProcessMapObjectsWeAreTouching (5.63 1405181e0) does.
        let Some(player) = self.avatars.local().filter(|p| p.state[0] & 1 == 0) else { return Ok(()) };
        let Some(world) = &self.world else { return Ok(()) };
        let near = world.objects.iter().filter(|o| touches(player, o, self.interaction.pickup_margin));
        let near: Vec<_> = near.take(16).map(|o| o.uid).collect();
        for uid in near {
            self.collect_object(uid)?;
        }
        Ok(())
    }

    /// Picks up an object the avatar touches.
    pub fn collect_object(&mut self, uid: u32) -> Result<bool, String> {
        let can = self.can_collect(uid)?;
        if can {
            self.send_pickup(uid)?;
        }
        Ok(can)
    }

    /// Which of the objects the avatar could pick up if it were at `position`.
    pub fn collectable_from(&mut self, position: [f32; 2], uids: &[u32]) -> Result<Vec<u32>, String> {
        let player = self.avatars.local_mut().ok_or("no local avatar")?;
        let actual = std::mem::replace(&mut player.position, position);
        let checked: Result<Vec<_>, String> = uids.iter().map(|&uid| Ok((uid, self.can_collect(uid)?))).collect();
        if let Some(player) = self.avatars.local_mut() {
            player.position = actual;
        }
        Ok(checked?.into_iter().filter(|(_, can)| *can).map(|(uid, _)| uid).collect())
    }

    /// Picks up objects that `collectable_from` allowed from where the avatar is now. The movement
    /// packets `hops` that bring it here go out first.
    pub fn collect_after(&mut self, hops: Vec<Vec<u8>>, uids: &[u32]) -> Result<(), String> {
        for hop in hops {
            self.queue_raw(hop, false);
        }
        uids.iter().try_for_each(|&uid| self.send_pickup(uid))
    }

    /// Whether the avatar can pick up the object now. A full backpack is not tried again at once.
    fn can_collect(&mut self, uid: u32) -> Result<bool, String> {
        let waits = self.pickup_pending.get(&uid).is_some_and(|deadline| self.clock < *deadline);
        if self.state != State::WorldLoaded || !self.inventory.ready || waits {
            return Ok(false);
        }
        let player = self.avatars.local().ok_or("no local avatar")?;
        if player.frozen || player.dead {
            return Ok(false);
        }
        let world = self.world.as_ref().ok_or("no loaded world")?;
        let object = world.objects.iter().find(|o| o.uid == uid).ok_or("unknown object UID")?;
        let items = self.items.as_deref().ok_or("pickup needs metadata")?;
        // Ordinary noncolliding object-center path; display-box behavior remains pending.
        let center = [object.x + 8., object.y + 8.];
        let tile = center.map(|v| (v / 32.) as i32);
        if !self.may_take(player, object) || !may_take_from(player, world, items, tile)? {
            return Ok(false);
        }
        let item = object.item;
        // 5.63 OnActivateObject 1405534a9: WorldObject::m_timeTouched is stamped, then
        // PlayerItems::CanFitItem decides. `send_pickup` stamps it for an item that fits.
        if !self.inventory.can_fit(item, items) {
            self.pickup_pending.insert(uid, self.clock + RETRY);
            let full = self.inventory.quantity(item) == 0;
            self.add_tile_text(tile, if full { "`4(Backpack full)``" } else { "`!(item maxed)``" });
            return Ok(false);
        }
        Ok(true)
    }

    /// Sends the pickup and shows it, without any check.
    fn send_pickup(&mut self, uid: u32) -> Result<(), String> {
        let position = self.avatars.local().ok_or("no local avatar")?.position;
        self.pickup_pending.insert(uid, self.clock + RETRY);
        let checksum = position[0].trunc() as i32 + position[1].trunc() as i32 + 4;
        self.outgoing.push_back(interaction::request(11, uid, position, [checksum, 0]));
        if let Some(player) = self.avatars.local_mut() {
            player.mark_pickup();
        }
        let mut objects = self.world.iter_mut().flat_map(|world| &mut world.objects);
        if let Some(object) = objects.find(|object| object.uid == uid) {
            object.picked_at = Some(self.clock);
            let center = [object.x + 8., object.y + 8.];
            self.play_at("audio/object_collect.wav", center);
        }
        Ok(())
    }

    fn may_take(&self, player: &Player, object: &WorldObject) -> bool {
        let item = object.item;
        // Separate gem balance is pending.
        (item != GEMS || self.profile.modern())
            && dropped_items::scale(object, self.clock) == 1.
            && touches(player, object, self.interaction.pickup_margin)
            && player.extra.battle.may_take(item)
            // In order: nothing while face item 4260 is worn (clothing slot 4, native +8); pants
            // 7138 in slot 2 collects only gems; the Magic Compass in hand slot 5 collects gems,
            // 9186 and, once a tracked item is set (GameLogic+0xe8), only that item.
            && player.clothing[4] != 4260
            && (player.clothing[2] != 7138 || item == GEMS)
            && (player.clothing[5] != MAGIC_COMPASS
                || matches!(item, GEMS | 9186)
                || self.magic_compass_item == 0
                || self.magic_compass_item == u32::from(item))
    }
}

fn touches(player: &Player, object: &WorldObject, margin: f32) -> bool {
    let at = [object.x, object.y];
    (0..2).all(|i| {
        let start = player.position[i];
        at[i] + 16. > start - margin && at[i] < start + player.size[i] + margin
    })
}

/// Whether the tile an item lies on lets the player take it.
fn may_take_from(player: &Player, world: &World, items: &ItemDatabase, tile: [i32; 2]) -> Result<bool, String> {
    let index = interaction::index(world, tile)?;
    let foreground = world.tiles[index].foreground;
    // Nothing on a tile Tile::IsCollidable(.., netID, world, true) calls solid for this player
    // (jump-through, one-way and jump-down excluded).
    let collision = items.records[usize::from(foreground)].collision_type;
    if avatar::collides_ignoring_one_way(world, index, collision, player.user_id)? {
        return Ok(false);
    }
    // Then Tile::IsDisplayBox (5.63 14069a000: item 1422 Display Box or 2488 Transmatter
    // Field) needs Tile::PlayerHasAccessToEdit (14069b290, the lock rule of can_edit)
    // unless the local avatar is a super mod (+0x182, set by OnDataConfig). A disguised
    // tile's shadow item is not modelled.
    Ok(!matches!(foreground, 1422 | 2488) || player.extra.is_super_mod || world.can_edit(index, player.user_id)?)
}
