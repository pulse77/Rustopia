//! Checked ordinary interaction state. Windows provenance: docs/research/interaction-research.
use crate::{
    items::{ItemDatabase, ItemInfo},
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

/// 5.63 HandleTouchAtWorldCoordinates 14057c969: consumables (8), clothes (20), chemicals
/// (37), ancestral items (107) and root cuttings (129) pass LevelTouchComponent::CanUseItemAgain
/// (14057c130), one 333 ms deadline shared by all of them, before the touch goes on.
pub fn reuse_delayed(action: u8) -> bool {
    matches!(action, 8 | 20 | 37 | 107 | 129)
}

/// 5.63 14057c2df..14057c37e: components (37), pet fish (64) and root cuttings (129) act only
/// on these foregrounds or on an oven (action 98); any other touch ends here.
pub fn needs_oven(action: u8) -> bool {
    matches!(action, 37 | 64 | 129)
}
pub fn oven_target(foreground: u16, action: u8) -> bool {
    action == 98 || matches!(foreground, 0x76e | 0xb82 | 0x101c | 0x1652 | 0x10a8 | 0x11e6)
}

/// NetAvatar::DoPunchFuelCheck (5.43 140b73170, 5.63 1405060b0): the text shown when a hand
/// item (slot 5) lacks its pack (back slot 6). OnPunchStart then plays no punch.
pub fn missing_pack(clothing: &[u16; 9]) -> Option<&'static str> {
    let fuel = matches!(clothing[6], 0x6d2 | 0x7a8 | 0xac6 | 0x2146); // IsFuelPack 140668ba0
    match clothing[5] {
        0x6d4 | 0xcca | 0x1f78 if !fuel => Some("`!(Equip a Fuel Pack!)``"),
        0xe84 | 0x17c6 if clothing[6] != 0xe82 => Some("`!(Equip a Neutron Pack!)``"),
        _ => None,
    }
}

/// What a touch with anything but a fist does, before the time gates
/// (HandleTouchAtWorldCoordinates, 5.43 140bdcab0, 5.63 14057c78a..14057d3dd).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Touch {
    /// Nothing is sent.
    Ignore,
    /// audio/cant_place_tile.wav, nothing sent.
    CantPlace,
    /// A seed with nothing to grow on.
    InTheAir,
    /// NetAvatar::OnTileCreate and a request, behind the 80 ms gate.
    Create,
    /// A request without the build animation.
    Use,
}
pub struct TouchTile {
    pub foreground: u16,
    pub background: u16,
    pub editable: bool,
    pub tree: bool,
    pub grows: bool,
}
/// `build` is the action of the item built, the planter's stored item for a planter.
pub fn touch(item: u16, action: u8, build: u8, tile: &TouchTile, pressed: bool) -> Touch {
    let seed = build == 19;
    if item == 3156 && tile.background == 0 {
        return Touch::Ignore; // 14057c743
    }
    // IsFishPort 140668a60: a fishing port goes only on background 3004.
    if matches!(item, 3002 | 5530) && tile.background != 3004 {
        return Touch::CantPlace;
    }
    if item == 32 {
        return if tile.foreground != 0 && tile.editable { Touch::Use } else { Touch::CantPlace };
    }
    let same = background(build) && tile.background == item;
    if takes_placement_route(tile.foreground, item) {
        return match (same, seed) {
            (true, _) => Touch::Ignore,
            (_, true) if !tile.grows => Touch::InTheAir,
            _ => Touch::Create,
        };
    }
    if background(build) {
        return if same { Touch::Ignore } else { Touch::Create };
    }
    if tile.editable {
        // 14057c957: an item is used on a wrenchable tile only by a new press.
        return if pressed { Touch::Use } else { Touch::Ignore };
    }
    if !seed && !matches!(action, 8 | 20 | 107) {
        return Touch::CantPlace;
    }
    if seed && (tile.tree || tile.foreground == 0x262) {
        return Touch::Create;
    }
    Touch::Use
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

/// AvatarRenderData action byte (5.63 +0x2620, 5.43 +0x25c8) set by OnDamage (7) and
/// OnKilled (10). 8 and 9 never refuse a punch.
pub const AVATAR_ACTION_DAMAGED: u8 = 7;
pub const AVATAR_ACTION_KILLED: u8 = 10;

/// 5.63 `AvatarRenderData::CanPunchOrBuildNow` (1403b8290; 5.43 140a29310). `reloading` is
/// the punch reload (NetAvatar +0x84) still above 0; a punch power-up (+0x3720) bypasses it.
/// Then action 7/10 refuse, 8/9 allow, otherwise face item 4260 refuses. The 4260 slot is
/// `clothingItems[4]` (face; the touch handler 14057c218 tests the same slot).
pub fn can_punch_or_build_now(
    reloading: bool,
    punch_power_up: bool,
    action: u8,
    clothing: &[u16; 9],
) -> bool {
    if reloading && !punch_power_up {
        return false;
    }
    match action {
        AVATAR_ACTION_DAMAGED | AVATAR_ACTION_KILLED => false,
        8 | 9 => true,
        _ => clothing[4] != 4260,
    }
}

/// The early returns of the 5.63 touch handler `HandleTouchAtWorldCoordinates` (14057c170)
/// that the client models, in native order: an open dialog/menu (DialogIsOpened 14054d1a0:
/// ControllerDialog, GenericDialog, Store, Help, Ubiclub, Survey, CommunityHub, Daily,
/// PauseMenu, PuzzleParent) at 14057c1f6; face item 4260 at 14057c218; then
/// CanPunchOrBuildNow at 14057c252. Not modelled here: no local player, pet battle and
/// pinching (callers handle the first; the others have no client state).
pub fn touch_gates_pass(
    dialog_open: bool,
    reloading: bool,
    punch_power_up: bool,
    action: u8,
    clothing: &[u16; 9],
) -> bool {
    !dialog_open
        && clothing[4] != 4260
        && can_punch_or_build_now(reloading, punch_power_up, action, clothing)
}

/// 5.63 touch handler 14057c3c8: a tap with a FIST-type item (18, or no item: item 0 has
/// type 0) on the door tile the avatar stands over (GetTileWeAreOver 14050a680) uses the
/// door (OnUseDoor 1405165d0) instead of punching. `Tile::IsDoor` (14069a0e0) is a type-1
/// (door) tile extra; Sungate (type 43) is excluded.
// The session applies this rule through `standing_door` plus the active item type.
#[cfg(test)]
pub fn fist_tap_uses_door(
    tap: bool,
    item_type: u8,
    standing_on_tile: bool,
    tile: &crate::world::Tile,
    tile_type: u8,
) -> bool {
    tap && item_type == 0
        && standing_on_tile
        && matches!(tile.extra, Some(crate::world::TileExtra::Door { .. }))
        && tile_type != 43
}

/// Water Bucket. 5.63 14057c858: an empty foreground **or** this item enters the
/// placement branch 14057cec6, so it is not refused on an occupied tile.
pub const WATER_BUCKET: u16 = 822;
pub fn takes_placement_route(foreground: u16, item: u16) -> bool {
    foreground == 0 || item == WATER_BUCKET
}

/// 5.63 14057c4c1: with no active item, use the wrench (32) on an editable tile
/// (`Tile::IsEditable` 14069a130), otherwise the fist (18) if the inventory has one, else 0.
/// The door and repeat-touch tests use the type of the original item (0), not this result.
pub fn touch_item(active: u16, tile_editable: bool, owns_fist: bool) -> u16 {
    if active != 0 {
        active
    } else if tile_editable {
        32
    } else if owns_fist {
        18
    } else {
        0
    }
}

/// Touch-handler state the server drives on the local avatar (5.63 NetAvatar fields read by
/// `HandleTouchAtWorldCoordinates` 14057c170).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct TouchState {
    /// Avatar +0x182 `m_bIsSuperMod`: written by SetSecurityStates (1405226e0, from OnSpawn
    /// `smstate`, call 14055fc30) and OnDataConfig (14050d630, variant 1). It bypasses the
    /// punch/build range (14057c685).
    pub supermod: bool,
    /// Avatar +0x1ac punch type: game packet 20 header byte 1 (SetCharacterState 140521904).
    pub punch_type: u8,
    /// GameLogic +0x3d4, set by `OnFTUEWorldSwitchSetActive` (handler 14055a130: variant 0
    /// != 0); one half of IsInFTUE (1405522f0).
    pub ftue_switch: bool,
    pub inventory_percent: Option<f32>,
}

/// `PUNCH_TYPE_MUSIC`: a FIST-type touch only starts the punch (14057c50b, OnPunchStart).
pub const PUNCH_TYPE_MUSIC: u8 = 18;

impl TouchState {
    /// OnSpawn of the local avatar: a new NetAvatar starts with PUNCH_TYPE_NORMAL and takes
    /// `smstate` through SetSecurityStates.
    pub fn local_spawn(&mut self, spawn: &[u8]) {
        let field = |key: &[u8]| {
            spawn.split(|b| *b == b'\n').find_map(|line| {
                line.strip_prefix(key)
                    .and_then(|rest| rest.strip_prefix(b"|"))
                    .map(|v| String::from_utf8_lossy(v).trim().parse::<i64>().unwrap_or(0))
            })
        };
        self.supermod = field(b"smstate").is_some_and(|v| v != 0);
        self.punch_type = 0;
    }
}

/// 5.63 `IsAdventureItem` (14062b930): 1694..1702 even, 4716 and 4738.
pub fn adventure_item(id: u16) -> bool {
    ((0x69e..=0x6a6).contains(&id) && id & 1 == 0) || matches!(id, 0x126c | 0x1282)
}

/// 5.63 `PlayerAdventure` (avatar +0x2f0) of the local player: five held adventure-item tiles
/// and the used Tomb Robber as tile indices, and the adventure's progress.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Adventure {
    slots: [Option<usize>; 5],
    robber: Option<usize>,
    pub brazier: bool,
    pub idol: bool,
    pub tomb_gates: bool,
    /// Between The Adventure Begins and its end.
    pub begun: bool,
    pub lives: i32,
    /// Refreshed on every step.
    pub access: crate::access_zoom::LocalAccess,
}

/// What an adventure event shows: particles as (type, position, angle, value), a held item
/// thrown to the player from its tile, and a sound at the player.
#[derive(Debug, Default, PartialEq)]
pub struct AdventureShow {
    pub particles: Vec<(i32, [f32; 2], f32, f32)>,
    pub item: Option<(u16, [f32; 2])>,
    pub sound: Option<&'static str>,
}

impl Adventure {
    /// Foregrounds of the held tiles, in slot order (`GetItem` 14062b870).
    pub fn held<'a>(&'a self, world: &'a World) -> impl Iterator<Item = u16> + 'a {
        self.slots.iter().flatten().filter_map(|&i| world.tiles.get(i)).map(|t| t.foreground).filter(|&id| adventure_item(id))
    }
    /// `OnDied` (14062ba20).
    pub fn died(&mut self) {
        self.lives = (self.lives - 1).max(0);
    }
    /// What `DrawPlayerNameLabel` (140506950) adds to the local name during an adventure.
    pub fn lives_label(&self) -> Option<String> {
        match self.lives {
            _ if !self.begun => None,
            ..=0 => None,
            1 => Some(" `4(last life!)``".into()),
            lives => Some(format!(" `1({lives} lives)``")),
        }
    }
    /// 5.63 `PlayerAdventure::HasItemID` (14062b8d0): a held tile's foreground is `id`.
    pub fn has_item(&self, world: &World, id: u16) -> bool {
        self.slots
            .iter()
            .flatten()
            .any(|&i| world.tiles.get(i).is_some_and(|t| t.foreground == id))
    }
    /// Game packet 35 (5.63 HandleSpecialEvent 140550e30). Byte 3 is the event: 0 with net-ID
    /// field -1 resets (Reset 14062ba30), otherwise SetItem (14062bfc0) puts the tile at
    /// (+0x2c, +0x30) in slot net-ID; 1 the brazier (14062bcc0), 2 the idol (14062be10) and
    /// 5 the tomb gates (14062b780) are set while +0x2c is 1; 3 begins with +0x2c lives
    /// (14062b770); 4 uses up the Tomb Robber at the tile (14062c190).
    pub fn special_event(world: &mut World, b: &[u8]) -> Result<AdventureShow, String> {
        let mut state = std::mem::take(&mut world.adventure);
        let show = state.handle(world, b);
        world.adventure = state;
        show
    }
    fn handle(&mut self, world: &mut World, b: &[u8]) -> Result<AdventureShow, String> {
        let mut show = AdventureShow::default();
        let on = integer(b, 0x2c)? == 1;
        let at = [f32::from_bits(integer(b, 0x18)? as u32), f32::from_bits(integer(b, 0x1c)? as u32)];
        let tile = index(world, [integer(b, 0x2c)?, integer(b, 0x30)?]).ok();
        let width = world.width as usize;
        let center = |i: usize| [(i % width) as f32 * 32. + 16., (i / width) as f32 * 32. + 16.];
        let mut flag = |i: Option<usize>, items: fn(u16) -> bool, set: bool| {
            let i = i?;
            let tile = world.tiles.get_mut(i).filter(|t| items(t.foreground))?;
            tile.flags = if set { tile.flags | 0x40 } else { tile.flags & !0x40 };
            Some((tile.foreground, center(i)))
        };
        let robber: fn(u16) -> bool = |id| id == 4742;
        let smoke = |at| (1, at, 0., 1.);
        match b.get(3) {
            Some(0) if integer(b, 4)? == -1 => {
                for held in self.slots {
                    flag(held, adventure_item, false);
                }
                show.particles.extend(flag(self.robber, robber, false).map(|(_, at)| smoke(at)));
                *self = Self::default();
            }
            Some(0) => {
                let slot = usize::try_from(integer(b, 4)?).ok().filter(|s| *s < 5);
                let slot = slot.ok_or("adventure slot outside 0..5")?;
                // A tile that is no adventure item is ignored; no tile empties the slot.
                let held = flag(tile, adventure_item, true);
                if tile.is_some() && held.is_none() {
                    return Ok(show);
                }
                if self.slots[slot] != tile {
                    flag(self.slots[slot], adventure_item, false);
                }
                show.item = held;
                show.particles.extend(held.map(|(_, at)| (0x2c, at, 0., 0.)));
                self.slots[slot] = tile;
            }
            Some(1) => {
                if on && !self.brazier {
                    show.sound = Some("audio/flame_go.wav");
                    show.particles.push((0x14, at, 270., 0.));
                }
                self.brazier = on;
            }
            Some(2) => {
                if on != self.idol {
                    show.sound = Some("audio/gong.wav");
                    // Ten sparkles, each up to 32 pixels away.
                    show.particles.extend([(0x12, at, 0., 0.); 10]);
                }
                self.idol = on;
            }
            Some(3) => {
                self.begun = true;
                self.lives = integer(b, 0x2c)?;
            }
            Some(4) => {
                show.particles.extend(flag(self.robber, robber, false).map(|(_, at)| smoke(at)));
                show.particles.extend(flag(tile, robber, true).map(|(_, at)| smoke(at)));
                self.robber = tile;
            }
            Some(5) => {
                self.tomb_gates = on;
                show.sound = Some(if on { "audio/door_open.wav" } else { "audio/door_shut.wav" });
            }
            _ => {}
        }
        Ok(show)
    }
}

/// 5.63 14057c42d..14057c4bc (5.43 LevelTouchComponent.c:266-287): a FIST-type tap on the
/// Angry Adventure Gorilla 4712 while holding 1700, or on 7962 while holding 7960, with tile
/// flag 0x40, sends RequestTileActivate (140568f20: packet 7 with the tile). Native then
/// continues with the ordinary touch.
pub fn adventure_activation(world: &World, tile: usize) -> bool {
    let target = &world.tiles[tile];
    let adventure = &world.adventure;
    target.flags & 0x40 != 0
        && match target.foreground {
            0x1268 => adventure.has_item(world, 0x6a4),
            0x1f1a => adventure.has_item(world, 0x1f18),
            _ => false,
        }
}

/// The damaged action (7). 5.63 OnDamage (1403bcf10) sets action byte +0x2620 = 7 unless
/// the avatar is dead (10); 5.43 AvatarRenderData::Update case 7 (AvatarRenderData.c:17557)
/// returns it to 0 once the avatar is on the ground or underwater, so it lasts while a hurt
/// avatar is airborne. The client has no action byte; a hurt flash (set with every hurt,
/// `Player::hurt_visual`) while airborne stands in for it. The 5.63 end condition was not
/// re-located: 5.43 only, unverified in 5.63.
pub fn avatar_action(dead: bool, hurt_flash: f32, grounded: bool) -> u8 {
    if dead {
        AVATAR_ACTION_KILLED
    } else if hurt_flash > 0. && !grounded {
        AVATAR_ACTION_DAMAGED
    } else {
        0
    }
}

/// 5.43 `Tile::IsEditable` (Tile.c:7250; 5.63 14069a130): the foreground item's
/// `ItemInfo::IsEditable` flag (flags bit 1).
pub fn tile_editable(tile: &crate::world::Tile, db: &ItemDatabase) -> bool {
    crate::surgery::table_is_surge(tile)
        || db.records.get(tile.foreground as usize).is_some_and(|item| item.flags & 2 != 0)
}

/// 5.63 `Tile::Set` (14069c340) gives these actions a default extra and tile flag 1.
fn creates_extra(item: &ItemInfo) -> bool {
    let id = item.id;
    matches!(item.action,
        2 | 3 | 10 | 13 | 19 | 26 | 33 | 34 | 36 | 38 | 40 | 43 | 46..=57 | 59 | 61..=63
        | 65..=68 | 71..=89 | 91..=93 | 96..=106 | 109 | 111 | 113 | 115..=118 | 123..=127
        | 130 | 131 | 133 | 134 | 137 | 140..=142)
        || item.action == 15 && matches!(id, 0xeb0 | 0x1992 | 0x3a3e | 0x3f50)
        || item.flags & 0x200 != 0
}

/// 5.63 `Tile::Set` (14069c340) for a foreground placement or removal (`id` 0).
pub(crate) fn set_foreground(world: &mut World, i: usize, item: &ItemInfo) {
    let id = item.id as u16;
    let tile = &mut world.tiles[i];
    tile.damage = Default::default();
    tile.effect_timer = Default::default();
    tile.extra = None;
    tile.foreground = id;
    if world.world_lock == Some(i) {
        world.world_lock = None;
    }
    if id == 0 {
        tile.flags &= !(4 | 0x40 | 0x80 | 0x200);
    }
    if item.action == 13 || item.action == 3 {
        tile.flags &= 0x1fff;
    }
    // Packet placements pass param_5 = 0, which always clears flag 1 first.
    tile.flags &= !1;
    if id != 0 && creates_extra(item) {
        tile.flags |= 1;
    }
}

/// 5.63 `FUN_14069cd40`: the background setter. The Transdimensional Vaporizer Ray (3156)
/// is a background item that sets the background to nothing.
fn set_background(tile: &mut crate::world::Tile, id: u16) {
    let id = if id == 3156 { 0 } else { id };
    if id == 0 {
        tile.flags &= !0x100;
    }
    tile.popped_until = Default::default();
    tile.damage = Default::default();
    tile.background = id;
}

/// Packet 3, 5.63 `WorldTileMap::SetTile` (1406c44e0) and the tile handler 140ed7280.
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
    let placed = if item.action == 0 {
        // 1406c44e0: a fist clears the foreground, else the background, else nothing.
        if world.tiles[i].foreground != 0 {
            set_foreground(world, i, &db.records[0]);
        } else if world.tiles[i].background != 0 {
            set_background(&mut world.tiles[i], 0);
        }
        None
    } else if item.action == 19 {
        // Tile::PlantTree only on an empty foreground; 140ed7280 then updates any tree.
        let planted = world.tiles[i].foreground == 0;
        if planted {
            set_foreground(world, i, item);
            world.tiles[i].extra = Some(crate::world::TileExtra::Tree(
                crate::world::TreeGrowth::new(0, 0, now),
            ));
        }
        let tile = &mut world.tiles[i];
        if let Some(crate::world::TileExtra::Tree(tree)) = &mut tile.extra {
            tile.flags = (tile.flags & !8) | if b[2] == 1 { 8 } else { 0 } | 0x10;
            tree.fruit_count = b[3];
        }
        planted.then_some(id)
    } else if background(item.action) {
        set_background(&mut world.tiles[i], id);
        Some(id)
    } else {
        set_foreground(world, i, item);
        crate::small_gaps::placed(world, i, item);
        if id == 4712 {
            world.tiles[i].flags |= 0x40;
        }
        Some(id)
    };
    // 140ed73d6: flippable items take their facing from the packet flags.
    if item.flags & 1 != 0 {
        let tile = &mut world.tiles[i];
        tile.flags = (tile.flags & !0x20) | if integer(b, 12)? & 0x10 != 0 { 0x20 } else { 0 };
    }
    Ok(placed)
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
        // 140ed746d: clear 0xe000, then Tile::Set(0).
        tile.foreground = 0;
        tile.extra = None;
        tile.damage = Default::default();
        tile.effect_timer = Default::default();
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
            // 5.63 140693f37 stops Balloon Jammer and Guardian Pineapple early when the damage
            // minus this hit is still positive; otherwise they toggle like any switch.
            0x1314 | 0xe20 => true,
            // The Antigravity Generator toggles only on the hit that starts the damage.
            0x1380 => first,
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
    // Every hit on an Ultra Pinata counts as one (Android 2.994 ApplyDamage, 5.63 140693dfe).
    let increment = if tile.foreground == ULTRA_PINATA { 1 } else { increment };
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
    let first = tile.damage.amount == 0;
    if item.break_hits != 0 {
        tile.damage.amount =
            (tile.damage.amount as u16 + increment as u16).min(item.break_hits as u16) as u8;
        tile.damage.expires = expires;
    }
    // 5.63 140693de0: the packet names the item; the picture turns when a whole tile is hit.
    let source = integer(b, 8)?;
    if first {
        tile.damage.hits = 0;
    } else {
        tile.damage.hits = tile.damage.hits.wrapping_add(1);
    }
    if source != 0 && tile.damage.source == -1 {
        tile.damage.flip = (expires.as_micros() / 7 % 3) as u8;
    }
    tile.damage.source = source;
    tile.damage.shattered = integer(b, 12)? as u32 >> 27 & 1 != 0;
    // 5.63 140693f37: these two only switch on the hit that starts the damage, and a later
    // hit skips the background reactions below as well.
    if switch && matches!(id, 0x1314 | 0xe20) && i32::from(tile.damage.amount) - i32::from(increment) > 0 {
        return Ok(Some(i));
    }
    if switch && switches_on_hit(item.action, id, first) {
        tile.flags ^= 0x40;
        // 5.43 Tile::ApplyDamage: the fountain's big splash waits for the next drawn frame.
        if id == crate::tile_emitters::FOUNTAIN && tile.flags & 0x40 != 0 {
            tile.effect_timer = now + std::time::Duration::from_millis(1);
        }
    }
    if tile.foreground != 0 {
        match item.action {
            // Waving Inflatable Arm Guy, new in 5.63 (140693f9f): switch and stamp the time.
            138 => {
                tile.flags ^= 0x40;
                tile.effect_timer = now;
            }
            // Toilets and the like (11), dice (36) and providers (38) react at most once per
            // `audio_volume` ms (Android 2.994 ApplyDamage, 5.63 140694054).
            11 | 36 | 38 if tile.effect_timer < now => {
                tile.flags ^= 0x40;
                let mut wait = u64::from(item.audio_volume);
                if id == TOTALLY_HARMLESS_DOLL {
                    // Native adds Random(5000); the client derives it from the clock.
                    wait += u64::from(now.subsec_nanos() % 5000);
                }
                tile.effect_timer = now + std::time::Duration::from_millis(wait);
            }
            _ => {}
        }
    }
    // The background reacts too (5.63 1406940d7): an Art Wall (23) switches its look and a
    // Zen Garden (22, texture type 5) loses its footprint.
    if tile.background != 0
        && let Some(back) = db.records.get(tile.background as usize)
    {
        if back.action == 23 {
            tile.flags ^= 0x100;
        } else if back.action == 22 && back.texture_type == 5 {
            tile.flags &= !crate::hazards::TRODDEN;
        }
    }
    Ok(Some(i))
}

const ULTRA_PINATA: u16 = 718;
const TOTALLY_HARMLESS_DOLL: u16 = 5246;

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

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    /// A modern 8x8 world (the hit reactions run on the modern profile) and a catalog.
    fn scene() -> (World, ItemDatabase) {
        let (mut world, _, _) = crate::avatar::tests::scene();
        world.serialization = Some(crate::world::ModernWorldSerialization {
            pre_tiles: [0; 5],
            base_weather: 0,
            current_weather: 0,
            suffix: [0; 36],
            v28_tail: None,
            modifiers: Vec::new(),
            npcs: Default::default(),
            steam: Default::default(),
            object_counter_verified: false,
        });
        let mut db = crate::hazards::tests::database(10800);
        for (id, action, volume) in [(106, 11, 3500), (456, 36, 2800), (866, 38, 1000), (10758, 138, 400), (334, 23, 400), (718, 35, 400)] {
            let item = &mut db.records[id];
            (item.action, item.audio_volume, item.break_hits) = (action, volume, 200);
        }
        db.records[8].action = 22;
        db.records[8].texture_type = 5;
        (world, db)
    }

    fn change(world: &mut World, db: &ItemDatabase, id: u16, flags: i32) -> Option<u16> {
        let mut packet = [0u8; 56];
        packet[0] = 3;
        packet[12..16].copy_from_slice(&flags.to_le_bytes());
        packet[20..22].copy_from_slice(&id.to_le_bytes());
        packet[44] = 2;
        packet[48] = 2;
        tile_change_at(world, db, &packet, Duration::ZERO).unwrap()
    }

    #[test]
    fn tile_changes_follow_5_63_set_tile() {
        let (mut world, mut db) = scene();
        let at = 2 * 8 + 2;
        let tile = &mut world.tiles[at];
        (tile.foreground, tile.background, tile.flags, tile.extra) = (0, 0, 0, None);
        // Flippable items face the way packet flag 0x10 says (140ed73d6).
        db.records[20].action = 17;
        db.records[20].flags = 1;
        change(&mut world, &db, 20, 0x10);
        assert_eq!(world.tiles[at].flags & 0x20, 0x20);
        change(&mut world, &db, 20, 0);
        assert_eq!(world.tiles[at].flags & 0x20, 0);
        // Any non-background action is placed; doors and locks drop flags 0xe000 and get
        // flag 1 for their default extra.
        world.tiles[at].flags |= 0xe000;
        db.records[21].action = 13;
        assert_eq!(change(&mut world, &db, 21, 0), Some(21));
        assert_eq!(world.tiles[at].flags & 0xe001, 1);
        db.records[22].action = 200;
        assert_eq!(change(&mut world, &db, 22, 0), Some(22));
        assert_eq!(world.tiles[at].foreground, 22);
        assert_eq!(world.tiles[at].flags & 1, 0);
        // Angry Adventure Gorilla starts with flag 0x40.
        db.records[4712].action = 17;
        change(&mut world, &db, 4712, 0);
        assert_eq!(world.tiles[at].flags & 0x40, 0x40);
        // The Transdimensional Vaporizer Ray is a background that removes the background.
        db.records[23].action = 18;
        change(&mut world, &db, 23, 0);
        world.tiles[at].flags |= 0x100;
        db.records[3156].action = 18;
        assert_eq!(change(&mut world, &db, 3156, 0), Some(3156));
        assert_eq!((world.tiles[at].background, world.tiles[at].flags & 0x100), (0, 0));
        // A fist on an empty tile changes nothing.
        world.tiles[at].foreground = 0;
        world.tiles[at].flags = 0x100;
        db.records[18].action = 0;
        change(&mut world, &db, 18, 0);
        assert_eq!(world.tiles[at].flags, 0x100);
    }

    fn hit(world: &mut World, db: &ItemDatabase, increment: u8, now: u64) {
        let mut packet = [0u8; 56];
        packet[0] = 8;
        packet[20] = increment;
        packet[44] = 2;
        packet[48] = 2;
        tile_damage(world, db, &packet, Duration::from_millis(now)).unwrap();
    }

    #[test]
    fn timed_hit_reactions_follow_5_63_apply_damage() {
        let (mut world, db) = scene();
        let at = 2 * 8 + 2;
        // Toilets, dice and providers switch at most once per audio_volume ms.
        for (id, wait) in [(106, 3500), (456, 2800), (866, 1000)] {
            world.tiles[at].foreground = id;
            world.tiles[at].flags = 0;
            world.tiles[at].effect_timer = Duration::ZERO;
            world.tiles[at].damage = Default::default();
            hit(&mut world, &db, 6, 1000);
            assert_eq!(world.tiles[at].flags & 0x40, 0x40, "{id}");
            hit(&mut world, &db, 6, 1000 + wait);
            assert_eq!(world.tiles[at].flags & 0x40, 0x40, "{id}: still waiting");
            hit(&mut world, &db, 6, 1001 + wait);
            assert_eq!(world.tiles[at].flags & 0x40, 0, "{id}");
        }
        // The Waving Inflatable Arm Guy (5.63 only) switches on every hit.
        world.tiles[at].foreground = 10758;
        world.tiles[at].flags = 0;
        hit(&mut world, &db, 6, 9000);
        hit(&mut world, &db, 6, 9001);
        hit(&mut world, &db, 6, 9002);
        assert_eq!(world.tiles[at].flags & 0x40, 0x40);
        assert_eq!(world.tiles[at].effect_timer, Duration::from_millis(9002));
        // An Ultra Pinata takes one point per hit, whatever the server reports.
        world.tiles[at].foreground = 718;
        world.tiles[at].damage = Default::default();
        hit(&mut world, &db, 6, 10_000);
        assert_eq!(world.tiles[at].damage.amount, 1);
    }

    #[test]
    fn jammers_switch_once_unless_a_capped_hit_leaves_no_earlier_damage() {
        // 5.63 140693f37: Balloon Jammer returns early while damage minus this hit is positive.
        let (mut world, mut db) = scene();
        let at = 2 * 8 + 2;
        (db.records[4884].action, db.records[4884].break_hits, db.records[4884].reset_time) = (12, 180, 30);
        world.tiles[at].foreground = 4884;
        hit(&mut world, &db, 6, 0);
        assert_eq!(world.tiles[at].flags & 0x40, 0x40, "first hit switches");
        hit(&mut world, &db, 6, 10);
        assert_eq!(world.tiles[at].flags & 0x40, 0x40, "later hits do not");
        // A hit that reaches the cap by itself leaves nothing earlier, so it switches again.
        hit(&mut world, &db, 180, 20);
        assert_eq!(world.tiles[at].flags & 0x40, 0);
    }

    #[test]
    fn hits_switch_art_walls_and_clear_zen_garden_footprints() {
        let (mut world, db) = scene();
        let at = 2 * 8 + 2;
        world.tiles[at].background = 334;
        hit(&mut world, &db, 6, 0);
        assert_eq!(world.tiles[at].flags & 0x100, 0x100);
        hit(&mut world, &db, 6, 10);
        assert_eq!(world.tiles[at].flags & 0x100, 0);
        world.tiles[at].background = 8;
        world.tiles[at].flags = crate::hazards::TRODDEN;
        hit(&mut world, &db, 6, 20);
        assert_eq!(world.tiles[at].flags & crate::hazards::TRODDEN, 0);
    }
}

/// 5.63 WorldTileMap::CanTreeGrowHere 1406bc6f0: the tile below exists and passes the
/// argument-less Tile::IsCollidable (5.63 140699d30): collision 4 unless tile flag 0x40,
/// collision 9 only with it, otherwise Tile::Set's cache (5.63 14069c5c2) of
/// `collision != 0 && collision != 5`.
pub fn can_tree_grow_here(world: &crate::world::World, items: Option<&crate::items::ItemDatabase>, tile: [i32; 2]) -> bool {
    let (x, y) = (tile[0], tile[1] + 1);
    if x < 0 || y < 0 || x as u32 >= world.width || y as u32 >= world.height {
        return false;
    }
    let below = &world.tiles[y as usize * world.width as usize + x as usize];
    let Some(item) = items.and_then(|db| db.records.get(below.foreground as usize)) else {
        return false;
    };
    let on = below.flags & 0x40 != 0;
    match item.collision_type {
        4 => !on,
        9 => on,
        kind => kind != 0 && kind != 5,
    }
}
