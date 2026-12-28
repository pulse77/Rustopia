//! Punching: with the pointer, with the punch key, and what takes a punch before the tile does.
use super::outgoing::tile_request;
use super::*;
use crate::{
    avatar::PunchStart,
    hazards,
    items::ItemInfo,
    world::{TileExtra, World},
};

/// The hand item whose punches are sent for empty tiles as well.
pub(super) const REACHES_EMPTY_TILES: u16 = 3716;
/// The hand item whose punches are sent without the fuel they need.
const PUNCHES_WITHOUT_FUEL: u16 = 0x1f78;

/// What the punch key hits.
struct Aim {
    tile: [i32; 2],
    /// Whether the tile holds a block to punch.
    filled: bool,
    /// The last tile looked at.
    farthest: Option<[i32; 2]>,
}

impl Session {
    /// The punch key (Space with the `useSpacebarForPunch` option), called every update while
    /// held: 5.43 NetControllerLocal::OnPunch 140b9a6f0 -> NetAvatar::OnPressedPunchButton
    /// 140b7bff0 (5.63 14050f9b0). It needs a Fist in the inventory and the punch reload
    /// (CanPunchOrBuildNow). Standing in a door (door tile extra) uses it; the music punch
    /// type punches the tile underfoot; otherwise the tiles 32 and 64 px ahead of the
    /// avatar's x at its top edge are scanned: the first with a foreground or background
    /// gets a fist request, else the first holding another avatar, else the farthest tile is
    /// punched without a request. Not modelled: the Rayman's Fist button
    /// charge bits and avatar flag 0x800.
    pub fn punch_button(&mut self) -> Result<bool, String> {
        if self.dungeon_punch(None) {
            return Ok(true);
        }
        let before = self.charging();
        let sent = self.punch_ahead()?;
        if !before && let Some(player) = self.avatars.local_mut().filter(|p| p.punch_power.charging) {
            player.punch_power.button = true;
        }
        Ok(sent)
    }

    /// The punch key, once per frame. A Rayman's Fist charged with it aims at what is ahead of the
    /// avatar (UpdatePunchedTile) and strikes when the key is let go.
    pub fn punch_held(&mut self, held: bool) -> Result<bool, String> {
        let Some(id) = self.avatars.local_id else { return Ok(false) };
        if !self.avatars.local().is_some_and(|p| p.punch_power.charging && p.punch_power.button) {
            return if held { self.punch_button() } else { Ok(false) };
        }
        let world = self.world.as_ref();
        let target = world.and_then(|w| crate::world_details::charge_target(w, &self.avatars.actors, id));
        if let (Some(tile), Some(player)) = (target, self.avatars.local_mut()) {
            player.punch_power.target = tile;
        }
        if held { Ok(false) } else { self.pointer_released() }
    }

    /// Whether a Rayman's Fist gathers strength.
    pub(super) fn charging(&self) -> bool {
        self.avatars.local().is_some_and(|p| p.punch_power.charging)
    }

    fn punch_ahead(&mut self) -> Result<bool, String> {
        if self.state != State::WorldLoaded || !self.inventory.ready || self.inventory.quantity(FIST) == 0 {
            return Ok(false);
        }
        let Some(player) = self.avatars.local() else { return Ok(false) };
        let ready = interaction::touch_gates_pass(
            false,
            self.clock < self.next_edit,
            player.punch_power.charging,
            if player.dead { interaction::AVATAR_ACTION_KILLED } else { 0 },
            &player.clothing,
        );
        if !ready || player.frozen || player.freeze_state != 0 {
            return Ok(false);
        }
        let world = self.world.as_ref().ok_or("no loaded world")?;
        let over = tile_at(player.center_point());
        if self.is_door(world, over) {
            return self.activate_tile(over);
        }
        let Some(Aim { tile, filled, farthest }) = self.aim_ahead(world, player, over) else {
            return Ok(false);
        };
        // OnPunchStart -> DoPunchFuelCheck, as for a touch.
        if self.lacks_fuel() {
            return Ok(false);
        }
        match self.start_punch(tile) {
            PunchStart::Plain => {}
            PunchStart::Started => return Ok(true),
            PunchStart::Charging => return Ok(false),
        }
        self.swing_at(tile);
        if filled {
            if let Some(player) = self.avatars.local() {
                self.outgoing.push_back(tile_request(player, FIST, tile));
            }
            self.record(self.clock, GameAction::Edit { tile, item: FIST });
        } else if let Some(packet) = farthest.and_then(|tile| self.punch_npc(tile_center(tile))) {
            // With no filled tile ahead, the NPCs get the centre of the last one scanned.
            self.outgoing.push_back(packet);
        }
        self.interaction_hint.clear();
        Ok(true)
    }

    /// `Tile::IsDoor` (5.63 14069a0e0), without the Sungate (action 43).
    fn is_door(&self, world: &World, tile: [i32; 2]) -> bool {
        let Ok(index) = interaction::index(world, tile) else { return false };
        let block = &world.tiles[index];
        matches!(block.extra, Some(TileExtra::Door { .. }))
            && self.item(block.foreground).is_none_or(|item| item.action != 43)
    }

    fn aim_ahead(&self, world: &World, player: &crate::avatar::Player, over: [i32; 2]) -> Option<Aim> {
        if player.extra.punch_type == interaction::PUNCH_TYPE_MUSIC {
            interaction::index(world, over).ok()?;
            return Some(Aim { tile: over, filled: false, farthest: None });
        }
        let others = || self.avatars.actors.iter().filter(|(id, _)| Some(**id) != self.avatars.local_id);
        let (mut occupied, mut farthest) = (None, None);
        for offset in [32., 64.] {
            let x = player.position[0] + if player.facing_left { -offset } else { offset };
            let tile = tile_at([x, player.position[1]]);
            let Ok(index) = interaction::index(world, tile) else { continue };
            farthest = Some(tile);
            if world.tiles[index].foreground != 0 || world.tiles[index].background != 0 {
                return Some(Aim { tile, filled: true, farthest });
            }
            if occupied.is_none() && others().any(|(_, p)| hazards::overlaps_tile(p.position, p.size, tile)) {
                occupied = Some(tile);
            }
        }
        Some(Aim { tile: occupied.or(farthest)?, filled: false, farthest })
    }

    /// 5.43 HandleTouchAtWorldCoordinates 140bdcab0 calls OnPunchStart for a fist in
    /// reach, then sends nothing while a Rayman's Fist charge runs. Returns whether the punch
    /// did something, or None when it goes on to the tile.
    pub(super) fn punch_before_tile(
        &mut self,
        item: &ItemInfo,
        tile: [i32; 2],
        point: [f32; 2],
    ) -> Result<Option<bool>, String> {
        let player = self.avatars.local().ok_or("no local avatar")?;
        let hand = player.clothing[5];
        let world = self.world.as_ref().ok_or("no loaded world")?;
        let block = &world.tiles[interaction::index(world, tile)?];
        let empty = block.foreground == 0 && block.background == 0;
        if self.lacks_fuel() {
            // The request is dropped too (14057d3dd), except for one hand item.
            let sends = hand == PUNCHES_WITHOUT_FUEL;
            if sends && !empty {
                self.replies.sent(self.clock);
                let player = self.avatars.local().ok_or("no local avatar")?;
                self.outgoing.push_back(tile_request(player, FIST, tile));
            }
            return Ok(Some(sends));
        }
        match self.start_punch(tile) {
            PunchStart::Plain => {}
            PunchStart::Started => {
                self.hold_repeat = false; // the charge clears +0xc8 as well
                return Ok(Some(true));
            }
            PunchStart::Charging => return Ok(Some(false)),
        }
        // The NPC list comes next (5.43 140bdcab0): a hit NPC takes the punch from the tile.
        if let Some(packet) = self.punch_npc(point) {
            self.outgoing.push_back(packet);
            self.swing_at(tile);
            return Ok(Some(true));
        }
        // 5.63 HandleTouchAtWorldCoordinates 14057d49b: a fist (item action 0) on a tile
        // with no foreground or background, unless hand item 3716 is worn, is sent only
        // when NetObjectManager::GetObjectByWorldPos (140533570) finds a net object not
        // flagged for deletion (+0x4c, NetAvatar::SetDeleteFlag) whose collision rect
        // (NetMoving::GetCollisionRectWorld: position to position + size, edges
        // inclusive) holds the touch point. The punch animation has already started.
        let on_someone = || {
            self.avatars
                .actors
                .values()
                .any(|p| (0..2).all(|i| (p.position[i]..=p.position[i] + p.size[i]).contains(&point[i])))
        };
        if item.action == 0 && empty && hand != REACHES_EMPTY_TILES && !on_someone() {
            // Recorded on 5.63: it swings, turns and reports the punch in its movement packet.
            self.swing_at(tile);
            return Ok(Some(true));
        }
        Ok(None)
    }

    /// DoPunchFuelCheck. OnPunchStart has set the reload before this stops the punch.
    fn lacks_fuel(&mut self) -> bool {
        let Some(player) = self.avatars.local() else { return false };
        let (id, Some(text)) = (player.net_id, interaction::missing_pack(&player.clothing)) else { return false };
        self.reload();
        self.push_bubble(id, text.into(), [0, 1]);
        true
    }

    /// Lets a Rayman's Fist begin to charge.
    fn start_punch(&mut self, tile: [i32; 2]) -> PunchStart {
        let Some(player) = self.avatars.local_mut() else { return PunchStart::Plain };
        let start = player.start_punch(tile);
        if matches!(start, PunchStart::Started) {
            self.reload();
        }
        start
    }

    /// The avatar's punch, without a request.
    pub(super) fn swing_at(&mut self, tile: [i32; 2]) {
        if let Some(player) = self.avatars.local_mut() {
            player.begin_hand(tile, false);
        }
        self.reload();
    }
}
