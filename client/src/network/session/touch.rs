//! What a click or a touch in the world does (5.63 HandleTouchAtWorldCoordinates 14057c170).
use super::outgoing::tile_request;
use super::*;
use crate::{
    interaction::{Touch, TouchTile},
    items::ItemInfo,
    magplant,
    world::TileExtra,
};

/// Only a punch sets NetAvatar::m_punchReload (C_PUNCH_RELOAD_TIME, 0.2 s).
const PUNCH_RELOAD: Duration = Duration::from_millis(200);
/// 5.63 14057fa23: a held touch stops repeating after 0x2af8 ms.
const HOLD_LIMIT: Duration = Duration::from_millis(11_000);
/// CanSendAnimPacketAgain (14057c0f0).
const CREATE_PAUSE: Duration = Duration::from_millis(80);
/// Windows1401bc6c8 / 5.63 14057c130: shared deadline = tick + 0x14d.
const REUSE_PAUSE: Duration = Duration::from_millis(333);
const WORLD_LOCK: u16 = 242;

impl Session {
    /// Build reach in pixels: the client setting plus the server modifier.
    pub fn build_reach(&self) -> f32 {
        self.interaction.build_reach() + self.reach_bonus[1] * 32.
    }

    /// Reach for `item` in pixels (fist uses the punch range), plus the server modifier.
    pub fn reach_for(&self, item: u16) -> f32 {
        let bonus = if item == FIST { self.reach_bonus[0] } else { self.reach_bonus[1] };
        self.interaction.reach_for(item) + bonus * 32.
    }

    pub fn remote_at(&self, [x, y]: [f32; 2]) -> Option<i32> {
        let under = |p: &&crate::avatar::Player| {
            (p.position[0]..p.position[0] + p.size[0]).contains(&x)
                && (p.position[1]..p.position[1] + p.size[1]).contains(&y)
        };
        let shown = self.avatars.actors.values().filter(|p| !p.local && !p.invisible);
        shown.filter(under).map(|p| p.net_id).min()
    }

    /// The selected item while the inventory still holds it, else 0 (no active item).
    pub(super) fn active_item(&self) -> u16 {
        let id = self.inventory.selected;
        if self.inventory.quantity(id) > 0 { id } else { 0 }
    }

    /// Item type of the active item; item 0 (no item) has type 0 like the fist.
    fn active_item_type(&self) -> u8 {
        self.item(self.active_item()).map_or(0, |item| item.action)
    }

    /// 5.63 IsInFTUE (1405522f0): GameLogic +0x3d4 (OnFTUEWorldSwitchSetActive) or the local
    /// avatar's packet-20 secondary flags (+0x194) bit 0x8000.
    pub fn in_ftue(&self) -> bool {
        self.touch.ftue_switch || self.avatars.local().is_some_and(|player| player.state[1] & 0x8000 != 0)
    }

    /// Primary pointer input repeats while held for ordinary edits. Enter the
    /// door underfoot only on the press, never falling through to a punch.
    pub fn primary_pointer(&mut self, point: [f32; 2], pressed: bool) -> Result<bool, String> {
        // 5.63 14057c3c8: any FIST-type active item (the fist, or no item at all) taps the door.
        if self.active_item_type() == 0
            && let Some(door) = self.standing_door()
            && point.iter().all(|v| v.is_finite())
            && tile_at(point) == door
        {
            return if pressed { self.activate_tile(door) } else { Ok(false) };
        }
        if self.dungeon_punch(Some(point)) {
            return Ok(true);
        }
        self.touch_pressed = pressed;
        if pressed {
            self.hold_repeat = true;
            self.last_tile_touched = None; // OnTouchStart 14057ee57
            self.hold_started = self.clock;
        } else if self.clock.saturating_sub(self.hold_started) >= HOLD_LIMIT {
            self.hold_repeat = false;
        }
        if self.hold_repeat { self.interact_at(point) } else { Ok(false) }
    }

    /// The pointer went up over the world. A Rayman's Fist charge ends with one fist request
    /// for the tile it started on (5.43 OnPowerUpPunchEnd 140b7bf70 -> RequestTileChange 18).
    pub fn pointer_released(&mut self) -> Result<bool, String> {
        if self.state != State::WorldLoaded {
            return Ok(false);
        }
        let Some(player) = self.avatars.local_mut() else { return Ok(false) };
        let Some(tile) = player.release_punch() else { return Ok(false) };
        let packet = tile_request(player, FIST, tile);
        // UpdatePunchRayman sends only when a tile exists at the target.
        let world = self.world.as_ref().ok_or("no loaded world")?;
        if interaction::index(world, tile).is_err() {
            return Ok(false);
        }
        self.outgoing.push_back(packet);
        Ok(true)
    }

    pub fn interact_at(&mut self, point: [f32; 2]) -> Result<bool, String> {
        if point.iter().any(|value| !value.is_finite() || value.abs() > 1_000_000.) {
            return Err("invalid interaction point".into());
        }
        // Nameplate wrench hits are consumed in screen space. Body clicks
        // target the underlying world, including wrenchable foreground tiles.
        self.edit_tile_at(tile_at(point), point)
    }

    pub fn wrench_self(&mut self) -> Result<bool, String> {
        self.avatars.local_id.map_or(Ok(false), |id| self.wrench_player(id))
    }

    pub(crate) fn wrench_player(&mut self, id: i32) -> Result<bool, String> {
        // The clicked marker came from the previous frame. The actor may
        // already have left, become hidden or entered a death animation.
        if !self.avatars.actors.get(&id).is_some_and(|p| (p.local || !p.invisible) && !p.dead) {
            return Ok(false);
        }
        if self.state != State::WorldLoaded
            || !self.inventory.ready
            || self.inventory.selected != WRENCH
            || self.clock < self.next_edit
        {
            return Ok(false);
        }
        let player = self.avatars.local().ok_or("no local avatar")?;
        if player.frozen || player.dead {
            return Ok(false);
        }
        self.outgoing.text(&format!("action|wrench\n|netid|{id}\n"));
        self.reload();
        self.interaction_hint.clear();
        Ok(true)
    }

    /// Touches `tile` at its centre; see [`Self::edit_tile_at`].
    pub fn edit_tile(&mut self, tile: [i32; 2]) -> Result<bool, String> {
        self.last_tile_touched = None;
        self.touch_pressed = true;
        let before = self.charging();
        let sent = self.edit_tile_at(tile, tile_center(tile))?;
        // This is a whole click. Nobody else would let go of a Rayman's Fist charged by it, and
        // a charging player can do nothing else.
        if !before && self.charging() { self.pointer_released() } else { Ok(sent) }
    }

    /// The touch handler for `tile`, touched at world `point` (native
    /// HandleTouchAtWorldCoordinates takes the world point).
    pub fn edit_tile_at(&mut self, tile: [i32; 2], point: [f32; 2]) -> Result<bool, String> {
        if self.state != State::WorldLoaded || !self.inventory.ready || !self.hands_free()? {
            return Ok(false);
        }
        let Some(id) = self.item_for_touch(tile)? else { return Ok(false) };
        self.record(self.clock, GameAction::Edit { tile, item: id });
        let items = self.items.clone();
        let item = items.as_ref().and_then(|items| items.records.get(usize::from(id)));
        let item = item.ok_or("selected item missing metadata")?;
        self.check_touch(id, item, tile)?;
        if id == FIST {
            if let Some(sent) = self.punch_before_tile(item, tile, point)? {
                return Ok(sent);
            }
            self.swing_at(tile);
            self.send_edit(id, item, tile)?;
        } else {
            let Some(creates) = self.place(id, item, tile)? else { return Ok(false) };
            self.send_edit(id, item, tile)?;
            if creates {
                self.show_build(item, tile);
            }
        }
        self.interaction_hint.clear();
        Ok(true)
    }

    /// Whether the avatar can touch anything now.
    fn hands_free(&mut self) -> Result<bool, String> {
        let player = self.avatars.local().ok_or("no local avatar")?;
        // 5.63 14057c1d6: a running pet battle (+0x36e4 >= 0) ignores touches.
        if player.extra.pet_battle {
            return Ok(false);
        }
        // 5.63 touch handler 14057c170 gates: open dialog, face item 4260, CanPunchOrBuildNow
        // (reload, actions 7 damaged / 10 killed); a Rayman's Fist charge bypasses the reload.
        if !interaction::touch_gates_pass(
            self.dialog.is_some(),
            self.clock < self.next_edit,
            player.punch_power.charging,
            interaction::avatar_action(player.dead, player.hurt_flash, player.grounded),
            &player.clothing,
        ) {
            return Ok(false);
        }
        // 5.63 14057c2a5: a freeze state (+0x140) or the frozen state bit 11 refuses the
        // touch; the bit also says so in the avatar's bubble.
        let (id, frozen, iced) = (player.net_id, player.frozen, player.state[0] & (1 << 11) != 0);
        if iced {
            self.push_bubble(id, "`!(Can't, you are frozen!)``".into(), [0, 1]);
        }
        Ok(!frozen && !iced)
    }

    /// The item that a touch of `tile` uses, or None for a touch that ends here.
    fn item_for_touch(&mut self, tile: [i32; 2]) -> Result<Option<u16>, String> {
        let world = self.world.as_ref().ok_or("no loaded world")?;
        let index = interaction::index(world, tile)?;
        let block = &world.tiles[index];
        // The type of the original active item (0 for none), before the no-item fallback.
        let kind = self.active_item_type();
        // 5.63 HandleTouchAtWorldCoordinates (5.43 m_lastTileIndexTouched against
        // Tile::m_mapIndex): any item but a FIST type acts once per tile, so a held touch
        // builds or wrenches again only after moving to another tile.
        if kind != 0 && self.last_tile_touched == Some(index) {
            return Ok(None);
        }
        if interaction::needs_oven(kind) {
            let action = self.item(block.foreground).map_or(0, |item| item.action);
            if !interaction::oven_target(block.foreground, action) {
                return Ok(None);
            }
        }
        self.last_tile_touched = Some(index);
        if self.touch_pressed && kind == 0 && interaction::adventure_activation(world, index) {
            // RequestTileActivate 140568f20; the touch continues afterwards.
            self.outgoing.push_back(interaction::request(7, 0, [0.; 2], tile));
        }
        // 5.63 14057c4c1: with no active item, the wrench on an editable tile, else the fist.
        let editable = self.items.as_ref().is_some_and(|items| interaction::tile_editable(block, items));
        let id = interaction::touch_item(self.active_item(), editable, self.inventory.quantity(FIST) > 0);
        // 5.63 14057c4f9: a FIST-type touch with PUNCH_TYPE_MUSIC only starts the punch
        // (OnPunchStart 140510650: reload and animation); no tile packet is sent.
        if id != 0 && kind == 0 && self.touch.punch_type == interaction::PUNCH_TYPE_MUSIC {
            self.swing_at(tile);
            return Ok(None);
        }
        Ok(Some(id).filter(|id| *id != 0))
    }

    /// Refuses a tile out of reach, and what version 2.994 does not do.
    fn check_touch(&self, id: u16, item: &ItemInfo, tile: [i32; 2]) -> Result<(), String> {
        let player = self.avatars.local().ok_or("no local avatar")?;
        let consumable = interaction::consumable(item.action);
        // Neither the 5.63 touch handler nor RequestTileChange (140568fa0) checks access: the
        // server refuses the request.
        if !self.profile.modern() && !matches!(id, FIST | WRENCH) {
            let world = self.world.as_ref().ok_or("no loaded world")?;
            // Native consumables send use attempts even in another player's world.
            // The separate no-consumables predicate14029a7e4 returns false in2.994
            // (verified XOR AL,AL). The server still decides permissions and success.
            if !consumable && !world.can_edit(interaction::index(world, tile)?, player.user_id)? {
                return Err("This tile is locked: you do not have access.".into());
            }
            // World Lock uses its separate action3 route; action8 shares consumable use.
            let special_request = id == WORLD_LOCK && item.action == 3;
            if !special_request
                && !interaction::reuse_delayed(item.action)
                && !interaction::placeable(item.action, false)
            {
                return Err("This item needs a special interaction that is not implemented yet.".into());
            }
        }
        // Windows1401bb140 expands the collider by the fist's punch range or the build
        // range (both 2 blocks = 64px without modifiers).
        let reach = if self.touch.supermod {
            // 5.63 14057c685: a supermod (+0x182) is always in range.
            None
        } else if consumable {
            interaction::consumable_reach(id, &player.clothing, self.build_reach())
        } else {
            Some(self.reach_for(id))
        };
        let corner = tile_corner(tile);
        let near = |axis: usize, reach: f32| {
            let start = player.position[axis];
            corner[axis] + 32. > start - reach && corner[axis] < start + player.size[axis] + reach
        };
        if reach.is_some_and(|reach| !near(0, reach) || !near(1, reach)) {
            return Err("Move closer to this tile.".into());
        }
        Ok(())
    }

    /// Whether an item other than the fist acts on `tile`, and if so whether with the build
    /// animation.
    fn place(&mut self, id: u16, item: &ItemInfo, tile: [i32; 2]) -> Result<Option<bool>, String> {
        let world = self.world.as_ref().ok_or("no loaded world")?;
        let items = self.items.as_deref().ok_or("selected item missing metadata")?;
        let block = &world.tiles[interaction::index(world, tile)?];
        let target = TouchTile {
            foreground: block.foreground,
            background: block.background,
            editable: interaction::tile_editable(block, items),
            tree: matches!(block.extra, Some(TileExtra::Tree(_))),
            grows: interaction::can_tree_grow_here(world, Some(items), tile),
        };
        // 5.63 IsBackgroundOrSuckerBuildingBackground (140552250) and IsSeedOrSuckerPlantingSeed
        // (1405529d0): a planter (action 112) builds and plants as the item OnPlanterActivated
        // stored at GameLogic+0xdc.
        let action = magplant::build_action(item, self.planter, items);
        let mut touch = interaction::touch(id, item.action, action, &target, self.touch_pressed);
        // 5.63 14057d39d: a crystal (action 56) on a tile whose extra is kind 20
        // (140699e10) also plays NetAvatar::OnTileCreate.
        let crystals = block.extra.as_ref().is_some_and(|extra| extra.kind() == 20);
        if touch == Touch::Use && item.action == 56 && crystals {
            touch = Touch::Create;
        }
        let placing = interaction::takes_placement_route(block.foreground, id);
        match touch {
            Touch::Create | Touch::Use => {}
            Touch::Ignore => return Ok(None),
            Touch::CantPlace => {
                self.queue_sound(b"audio/cant_place_tile.wav", self.clock)?;
                return Ok(None);
            }
            Touch::InTheAir => {
                if self.touch_pressed {
                    self.add_tile_text(tile, "(Can't plant a tree in the air!)");
                }
                return Ok(None);
            }
        }
        // 5.63 14057d0b1 / 14057d493: the reuse-delayed actions, and a lock (3) on an empty
        // tile, clear the hold-repeat flag (+0xc8).
        let reuse_delayed = interaction::reuse_delayed(item.action);
        if reuse_delayed || item.action == 3 && placing {
            self.hold_repeat = false;
        }
        // CanSendAnimPacketAgain paces OnTileCreate and a reuse-delayed item on an editable
        // tile; CanUseItemAgain (14057c130) every reuse-delayed item. A refused touch still
        // counts as this tile's touch.
        let creates = touch == Touch::Create;
        let paced = creates || reuse_delayed && target.editable;
        if paced && self.clock < self.next_create || reuse_delayed && self.clock < self.next_consumable {
            return Ok(None);
        }
        if paced {
            self.next_create = self.clock + CREATE_PAUSE;
        }
        if reuse_delayed {
            self.next_consumable = self.clock + REUSE_PAUSE;
        }
        Ok(Some(creates))
    }

    fn send_edit(&mut self, id: u16, item: &ItemInfo, tile: [i32; 2]) -> Result<(), String> {
        let world = self.world.as_ref().ok_or("no loaded world")?;
        let player = self.avatars.local().ok_or("no local avatar")?;
        let block = &world.tiles[interaction::index(world, tile)?];
        let touched = self.item(block.foreground).filter(|_| matches!(id, FIST | WRENCH));
        if interaction::special_foreground(item.action)
            || touched.is_some_and(|touched| interaction::special_foreground(touched.action))
        {
            let (action, foreground) = (item.action, block.foreground);
            self.log.event(format_args!(
                "tile edit queued tile={tile:?} item={id} action={action} foreground={foreground}"
            ));
        }
        let filled = block.foreground != 0 || block.background != 0;
        if item.action == 0 && (filled || player.clothing[5] == punch::REACHES_EMPTY_TILES) {
            self.replies.sent(self.clock);
        }
        self.outgoing.push_back(tile_request(player, id, tile));
        Ok(())
    }

    /// The build animation. An empty magplant has nothing to show.
    fn show_build(&mut self, item: &ItemInfo, tile: [i32; 2]) {
        let (Some(world), Some(items)) = (&self.world, &self.items) else { return };
        let Some((id, action)) = magplant::shown_build(item, self.planter, world, items) else { return };
        let avatars = &mut self.avatars;
        if let Some(player) = avatars.local_id.and_then(|id| avatars.actors.get_mut(&id)) {
            player.begin_build_with_action(tile, id, action, &mut avatars.effects);
        }
    }

    pub(super) fn reload(&mut self) {
        self.next_edit = self.clock + PUNCH_RELOAD;
    }
}
