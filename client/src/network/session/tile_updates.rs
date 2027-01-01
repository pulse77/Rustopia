//! The server's changes to the world and the backpack: maps, tiles, locks, trees, damage and
//! dropped objects.
use super::effects::{queue_at, struck};
use super::*;
use crate::{
    interaction::{index, special_foreground},
    inventory::{Inventory, QuickSlotEvent},
    net_health,
    sound::TreeSound,
    world::{TileExtra, World, WorldObject, take_load_notes},
};

impl Session {
    /// Game packet 4: a whole world.
    pub(super) fn receive_map(&mut self, update: &Update, now: Duration) -> Result<(), String> {
        let modern = self.profile.modern();
        // A server may restore the last world before the first menu.
        // Don't decode or install its map. Wait for the real selector callback.
        if modern && self.state == State::AwaitWorldSelect && !self.world_requested {
            if !self.selector_exit_sent {
                self.request_selector();
            }
            return Ok(());
        }
        if modern && self.state == State::WorldSelectReady {
            // The game screen does not exist here, so the original skips the packet.
            self.log.event(format_args!("map ignored: no game screen"));
            return Ok(());
        }
        // 5.63 loads a map whenever one arrives in the game screen (140566b6f; 5.43
        // ProcessTankUpdatePacket case 4 only looks for "ConsoleLogParent"): a door,
        // a curse or a moderator's pull sends it without a join_request.
        let transfer = modern && self.state == State::WorldLoaded;
        let expected = self.state == State::JoiningWorld || modern && self.state == State::AwaitWorldSelect;
        if !transfer && !expected {
            self.log.event(format_args!(
                "map rejected: unsolicited world data state={}",
                crate::network::auth::diagnostics::stage(&self.state)
            ));
            return Err("unsolicited world data".into());
        }
        let Some(world) = self.read_map(update.extension)? else { return Ok(()) };
        if transfer {
            self.activation_reply("map");
            self.reset_for_world_entry();
            self.doors.awaiting_transfer_spawn = true;
        }
        self.enter_world(world, now)
    }

    /// None when the map cannot be shown and the player goes back to the selector.
    fn read_map(&mut self, bytes: &[u8]) -> Result<Option<World>, String> {
        let items = self.items.as_ref().ok_or("world data requires item metadata")?;
        let parsed = World::parse_for_profile(bytes, items, self.profile);
        // 5.63 repairs unknown items and extra flags while loading; log each repair.
        for note in take_load_notes() {
            self.log.event(format_args!("map load: {note}"));
        }
        match parsed {
            Err(error) if self.profile.modern() => {
                self.activation_reply("map rejected");
                self.log.event(format_args!("map rejected: bytes={} error={error}", bytes.len()));
                save_rejected_map(bytes);
                self.refuse_world(error);
                Ok(None)
            }
            parsed => parsed.map(Some),
        }
    }

    fn enter_world(&mut self, mut world: World, now: Duration) -> Result<(), String> {
        for tile in &mut world.tiles {
            tile.received_at = now;
            if let Some(TileExtra::Tree(tree) | TileExtra::Provider(tree)) = &mut tile.extra {
                tree.rebase(now);
            }
        }
        world.respawn_timeout = self.respawn_timeout;
        self.world = Some(world);
        self.server.item_arrow.stop();
        bump(&mut self.scene_revision);
        self.pending_destination = None;
        self.state = State::WorldLoaded;
        self.avatars.clear_passages();
        self.avatars.dungeon = self.avatars.dungeon.carry();
        self.gem_counter = net_health::GemCounter::new(self.gems);
        self.step_effects.clear();
        let zoom = self.guide.camera.enter_world(self.best_zoom()).unwrap_or(10000.);
        self.start_zoom(zoom, &Some(Variant::UInt(crate::guide_popups::ENTRY_ZOOM_MS)))?;
        self.deadline = None;
        Ok(())
    }

    /// Content this client cannot show ends the visit, not the connection.
    fn refuse_world(&mut self, error: String) {
        self.world_entry_error = Some(error);
        self.request_selector();
    }

    /// The game packets about a loaded world.
    pub(super) fn receive_world_update(&mut self, update: &Update, now: Duration) -> Result<(), String> {
        let items = self.items.clone().ok_or("interaction requires item metadata")?;
        match update.subtype {
            3 => self.tile_changed(update, &items, now)?,
            5 => self.receive_tile(update, &items, now)?,
            6 => self.receive_tiles(update, &items, now)?,
            8 => self.tile_damaged(update, &items, now)?,
            9 => self.receive_old_backpack(update, &items)?,
            12 => self.tree_changed(update, &items, now)?,
            13 => self.backpack_changed(update, &items)?,
            14 => self.object_changed(update, &items, now)?,
            _ => self.lock_placed(update, &items)?,
        }
        // A tile that cannot be shown has ended the visit.
        if self.state == State::WorldLoaded {
            bump(&mut self.scene_revision);
        }
        Ok(())
    }

    /// Game packet 3: somebody built or broke something.
    fn tile_changed(&mut self, update: &Update, items: &ItemDatabase, now: Duration) -> Result<(), String> {
        let world = self.world.as_mut().ok_or("tile change requires world")?;
        let at = update.tile()?;
        let i = index(world, at)?;
        let shown = |world: &World| [world.tiles[i].foreground, world.tiles[i].background];
        let before = shown(world);
        let struck = struck(world, items, at);
        let id = update.int(20)?;
        let item = items.records.get(id as usize);
        // 5.63 0x140565235: the local player's echo spends one of a non-fist
        // item before the change applies, whether or not the change takes.
        if self.avatars.local_id == Some(update.net_id)
            && item.is_some_and(|item| item.action != 0 && item.max_amount != 0)
            && update.float(40)? == 0.
        {
            self.inventory.remove(id as u16, 1)?;
        }
        interaction::tile_change_at(world, items, update.payload, now)?;
        let after = shown(world);
        let file = item.and_then(|item| {
            // 5.63 0x1405529d0: a remote that holds a seed plants.
            let plants = item.action == 112 && crate::magplant::build_action(item, self.planter, items) == 19;
            let plants = plants.then_some("audio/tree_plant.wav");
            plants.or_else(|| crate::sound::tile_change(items, item, before, after))
        });
        if let Some(file) = file {
            self.play_at(file, tile_corner(at));
        }
        let punched = item.is_some_and(|item| item.action == 0);
        if punched
            && before != [0, 0]
            && let Some(struck) = struck
        {
            self.hit_effects(update.net_id, &struck, true, now);
        }
        self.interaction_hint.clear();
        Ok(())
    }

    /// Game packet 5: one tile as it is now.
    fn receive_tile(&mut self, update: &Update, items: &ItemDatabase, now: Duration) -> Result<(), String> {
        let world = self.world.as_mut().ok_or("tile update requires world")?;
        let at = update.tile()?;
        let i = index(world, at)?;
        let replaced = world.replace_tile_for_profile(i, update.extension, items, now, self.profile);
        for note in take_load_notes() {
            self.log.event(format_args!("tile update {at:?}: {note}"));
        }
        if let Err(error) = replaced {
            return self.unreadable_tile(format_args!("tile update {at:?}"), error);
        }
        let tile = &world.tiles[i];
        if let Some(fg) = items.records.get(tile.foreground as usize)
            && special_foreground(fg.action)
        {
            self.log.event(format_args!(
                "tile update tile={at:?} foreground={} action={} extra={:?} flags={:#x}",
                tile.foreground,
                fg.action,
                tile.extra.as_ref().map(TileExtra::kind),
                tile.flags
            ));
        }
        Ok(())
    }

    /// Game packet 6: several tiles.
    fn receive_tiles(&mut self, update: &Update, items: &ItemDatabase, now: Duration) -> Result<(), String> {
        let world = self.world.as_mut().ok_or("tile update requires world")?;
        let replaced = world.replace_tiles_for_profile(update.extension, items, now, self.profile);
        for note in take_load_notes() {
            self.log.event(format_args!("tile list: {note}"));
        }
        match replaced {
            Ok(tiles) => self.log.event(format_args!("tile list updated {} tiles", tiles.len())),
            Err(error) => return self.unreadable_tile(format_args!("tile list"), error),
        }
        Ok(())
    }

    fn unreadable_tile(&mut self, what: std::fmt::Arguments, error: String) -> Result<(), String> {
        if !self.profile.modern() || !error.starts_with("unsupported modern tile extra ") {
            return Err(error);
        }
        self.log.event(format_args!("{what}: {error}"));
        self.refuse_world(error);
        Ok(())
    }

    /// Game packet 8: a punch that broke nothing yet.
    fn tile_damaged(&mut self, update: &Update, items: &ItemDatabase, now: Duration) -> Result<(), String> {
        let world = self.world.as_mut().ok_or("tile damage requires world")?;
        let hit = interaction::tile_damage(world, items, update.payload, now)?;
        let at = update.tile()?;
        if let Some(i) = hit {
            let tile = &world.tiles[i];
            // 5.63 0x140564a35: no sound unless the punching avatar is known.
            if self.avatars.actors.contains_key(&update.net_id) {
                let id = if tile.foreground != 0 { tile.foreground } else { tile.background };
                for file in crate::sound::tile_hit(&items.records[id as usize], tile.flags, tile.damage.amount) {
                    queue_at(&mut self.positioned_sounds, file, tile_corner(at));
                }
                // An open airlock sucks in `PE_AIRLOCK_SMOKE_SUCK`, 5.43 ProcessTankUpdatePacket.
                if id == 6398 && tile.flags & 0x40 != 0 {
                    let native = &mut self.avatars.effects.native;
                    for _ in 0..10 {
                        let (value, angle) = (native.rand().float(16., 48.), native.rand().float(0., 360.));
                        let centre = at.map(|v| v as f32 * 32. + 16.);
                        native.add(0xff, centre, crate::particles::Add { angle, value, ..Default::default() });
                    }
                }
            }
            if !interaction::ordinary(items.records[tile.foreground as usize].action) {
                self.log.event(format_args!(
                    "tile hit tile={at:?} foreground={} flags={:#x} damage={}",
                    tile.foreground, tile.flags, tile.damage.amount
                ));
            }
        }
        if let Some(struck) = struck(world, items, at) {
            self.hit_effects(update.net_id, &struck, false, now);
        }
        if let Some(i) = hit {
            self.mark_tile(i, update.net_id, at, items);
        }
        Ok(())
    }

    /// Game packet 12: a tree was hit, harvested or grows on.
    fn tree_changed(&mut self, update: &Update, items: &ItemDatabase, now: Duration) -> Result<(), String> {
        // 5.63 0x1405660d2: the sound comes before the tree update applies.
        let at = update.tile()?;
        match crate::sound::tree(update.int(8)?) {
            Some(TreeSound::Hit) => self.play_at("audio/wood_damage.wav", tile_corner(at)),
            Some(TreeSound::Harvest) => {
                if let Some(player) = self.avatars.actors.get_mut(&update.net_id) {
                    player.sound("audio/tree_harvest.wav");
                }
                if let Some(struck) = self.world.as_ref().and_then(|world| struck(world, items, at)) {
                    self.hit_effects(update.net_id, &struck, true, now);
                }
            }
            None => {}
        }
        interaction::tree_change(self.world.as_mut().ok_or("tree update requires world")?, update.payload, now)
    }

    /// Game packet 15: a lock and the tiles it covers.
    fn lock_placed(&mut self, update: &Update, items: &ItemDatabase) -> Result<(), String> {
        let world = self.world.as_mut().ok_or("lock update requires world")?;
        let at = update.tile()?;
        let i = index(world, at)?;
        let item = u16::try_from(update.int(20)?).map_err(|_| "lock item outside u16")?;
        let count = usize::try_from(update.int(8)?).map_err(|_| "negative lock area count")?;
        let area: Vec<usize> = update
            .extension
            .get(..count.checked_mul(2).ok_or("lock area overflow")?)
            .ok_or("truncated lock area")?
            .chunks_exact(2)
            .map(|w| usize::from(u16::from_le_bytes([w[0], w[1]])))
            .collect();
        let owner = update.net_id;
        world.apply_lock_for_profile(i, item, owner, &area, items, self.profile)?;
        self.log.event(format_args!("lock placed tile={at:?} item={item} owner={owner} area={}", area.len()));
        Ok(())
    }

    /// Game packet 14: an object fell, changed, or was picked up.
    fn object_changed(&mut self, update: &Update, items: &ItemDatabase, now: Duration) -> Result<(), String> {
        let at = [update.float(24)?, update.float(28)?];
        // 5.63 0x140567401: spawns (-1) and changes (-3) share a 150 ms gap.
        if matches!(update.net_id, -1 | -3) && self.object_sound_until < self.clock {
            self.play_at("audio/object_spawn2.wav", at);
            self.object_sound_until = self.clock + Duration::from_millis(crate::sound::OBJECT_SPAWN_GAP_MS);
        }
        let world = self.world.as_mut().ok_or("object change requires world")?;
        if let Some(object) = interaction::object_change(world, items, update.payload, now)? {
            self.object_taken(&object, update.net_id, items)?;
        }
        // A dropped item flies from the player who dropped it.
        let dropper = update.int(8)?;
        if update.net_id != -3
            && dropper != -1
            && let Some(player) = self.avatars.actors.get(&dropper)
            && let Some(item) = items.records.get(update.int(20)? as usize)
        {
            let from = player.center_point();
            self.avatars.effects.fly_to(item, update.float(16)? as i32, from, at);
        }
        Ok(())
    }

    fn object_taken(&mut self, object: &WorldObject, by: i32, items: &ItemDatabase) -> Result<(), String> {
        self.pickup_pending.remove(&object.uid);
        let mine = self.avatars.local_id == Some(by);
        let (from, count) = ([object.x, object.y], object.amount.into());
        if let Some(item) = items.records.get(object.item as usize) {
            if mine {
                if let Some(view) = self.view {
                    self.avatars.effects.pick_up_local(item, count, from, view);
                }
            } else if let Some(player) = self.avatars.actors.get(&by) {
                let to = player.center_point();
                self.avatars.effects.pick_up_remote(item, count, from, by, to);
            }
        }
        if !mine {
            return Ok(());
        }
        // OnSetBux gives the whole balance later, so nothing is counted twice.
        if !net_health::collected(object.item, object.amount, &mut self.gems, &mut self.pearls) {
            return self.inventory.pick_up(object.item, object.amount, items);
        }
        if object.item == net_health::GEMS && self.view.is_none() {
            self.gem_counter.wake();
        }
        Ok(())
    }

    /// Game packet 9: the whole backpack, which also comes before the first world.
    pub(super) fn receive_backpack(&mut self, update: &Update) -> Result<(), String> {
        let Some(items) = self.items.clone() else { return Ok(()) };
        // 5.63 140688050: the u16 count needs acceptance `bigBackpack=1`.
        let settings = self.server.settings.as_ref();
        let big_backpack = settings.is_some_and(|s| s.get("bigBackpack") == Some("1"));
        let (mut inventory, warnings) = Inventory::read_snapshot(update.extension, &items, big_backpack)?;
        for warning in warnings {
            self.log.event(format_args!("{warning}"));
        }
        inventory.select(self.inventory.selected);
        // Favourites live in a separate PlayerItems map (+0x78) that the server
        // fills by callback. Assumed to survive a list snapshot (not yet checked
        // against PlayerItems::Serialize).
        inventory.favourites = std::mem::take(&mut self.inventory.favourites);
        inventory.favourite_limit = self.inventory.favourite_limit;
        inventory.supporter = self.inventory.supporter;
        inventory.favourite_pending = std::mem::take(&mut self.inventory.favourite_pending);
        self.inventory = inventory;
        self.sync_worn_items(&items);
        bump(&mut self.scene_revision);
        Ok(())
    }

    /// The same packet as version 2.994 sends it.
    fn receive_old_backpack(&mut self, update: &Update, items: &ItemDatabase) -> Result<(), String> {
        let mut inventory = Inventory::read_for_profile(update.extension, items, self.profile)?;
        inventory.select(self.inventory.selected);
        self.inventory = inventory;
        Ok(())
    }

    /// Game packet 13: some more or fewer of one item.
    fn backpack_changed(&mut self, update: &Update, items: &ItemDatabase) -> Result<(), String> {
        self.inventory.apply_delta(update.payload, items)?;
        if let Some(id) = crate::magplant::received(update.payload, items) {
            self.inventory.select(id);
            self.inventory.quick_event(QuickSlotEvent::First(id));
        }
        if self.profile.modern() {
            self.sync_worn_items(items);
        }
        Ok(())
    }

    fn sync_worn_items(&mut self, items: &ItemDatabase) {
        if let Some(player) = self.avatars.local().filter(|p| p.clothing_received) {
            self.inventory.sync_clothing(&player.clothing, items);
        }
    }

    /// Cracks close, trees grow and picked up objects disappear.
    pub(super) fn tick_tiles(&mut self, now: Duration) {
        let Some(world) = &mut self.world else { return };
        crate::dropped_items::expire_pickups(world, now);
        let mut changed = false;
        for tile in &mut world.tiles {
            changed |= tile.damage.expire(now);
            if let Some(TileExtra::Tree(tree) | TileExtra::Provider(tree)) = &mut tile.extra {
                changed |= tree.advance(now);
            }
        }
        if changed {
            bump(&mut self.scene_revision);
        }
    }
}

/// Keeps a rejected world map in this user's own LocalAppData for offline
/// diagnosis. Maps can contain world and player names, so the files stay
/// private and are never uploaded or committed.
fn save_rejected_map(bytes: &[u8]) {
    if cfg!(test) {
        return;
    }
    let dir = crate::storage::root().join("logs/rejected-maps");
    let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis();
    if std::fs::create_dir_all(&dir).is_ok() {
        let _ = std::fs::write(dir.join(format!("map-{ms}.bin")), bytes);
    }
}
