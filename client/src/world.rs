//! Windows 2.994 network world reader. See docs/research/world-loading-research.md.
use crate::{items::ItemDatabase, protocol::ProtocolVersion};

/// Replacements made while reading map or tile data, where 5.63 repairs data instead of
/// rejecting it. The reader runs on the caller's thread, so the caller drains these with
/// [`take_load_notes`] right after parsing and logs them. Only the first few examples are
/// kept per drain; the rest are counted.
#[derive(Default)]
struct LoadNotes {
    examples: Vec<String>,
    dropped: usize,
}
const LOAD_NOTE_EXAMPLES: usize = 8;
thread_local! {
    static LOAD_NOTES: std::cell::RefCell<LoadNotes> = Default::default();
}
fn load_note(note: impl FnOnce() -> String) {
    LOAD_NOTES.with(|notes| {
        let mut notes = notes.borrow_mut();
        if notes.examples.len() < LOAD_NOTE_EXAMPLES {
            let note = note();
            notes.examples.push(note);
        } else {
            notes.dropped += 1;
        }
    });
}
/// Drain the replacement notes of the last parse on this thread (see [`LoadNotes`]).
pub fn take_load_notes() -> Vec<String> {
    LOAD_NOTES.with(|notes| {
        let LoadNotes { mut examples, dropped } = std::mem::take(&mut *notes.borrow_mut());
        if dropped != 0 {
            examples.push(format!("... and {dropped} more replacements"));
        }
        examples
    })
}

#[derive(Debug, Clone)]
pub struct World {
    pub version: u16,
    pub flags: u32,
    pub name: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub tiles: Vec<Tile>,
    pub world_lock: Option<usize>,
    pub objects: Vec<WorldObject>,
    pub last_object_uid: u32,
    pub environment: Option<WorldEnvironment>,
    /// Captured modern fields with no recovered meaning; never interpreted as legacy objects/weather.
    pub serialization: Option<ModernWorldSerialization>,
    /// GameLogicComponent::HasDeathRespawnTimeout (5.43 140bb4c80), copied in by the session:
    /// adventure-collision item 13014 is solid only while it is set.
    pub respawn_timeout: bool,
    /// The local player's `PlayerAdventure`, which ends with the avatar when the world is left.
    pub adventure: crate::interaction::Adventure,
    /// The sky of the local player's pet battle.
    pub battle_weather: Option<u16>,
}
#[derive(Debug, Clone)]
pub struct ModernWorldSerialization {
    pub pre_tiles: [u8; 5],
    // Callback state only. Keep the opaque map suffix intact.
    pub base_weather: u16,
    pub current_weather: u16,
    /// Fixed bytes before and after the variable object records.
    pub suffix: [u8; 36],
    /// World version 28 (live 5.63) appends six bytes after the suffix. Their
    /// meaning is unknown; two live maps both carried `00 00 b0 0e 00 00`.
    pub v28_tail: Option<[u8; 6]>,
    pub modifiers: Vec<String>,
    /// The world's NPCs, from game packet 34.
    pub npcs: crate::npcs::NpcList,
    pub steam: crate::steam::Steam,
    /// False until modern map object-counter boundaries have independent evidence.
    pub object_counter_verified: bool,
}

impl ModernWorldSerialization {
    /// `m_terraformType`: 5.63 `World::LoadFromMem` 140ed76a0 reads it into +0x220, between the
    /// base and the current weather. 25 is a dungeon.
    pub fn terraform(&self) -> u16 {
        u16::from_le_bytes([self.suffix[22], self.suffix[23]])
    }
    pub fn active_weather(&self) -> u16 {
        if self.current_weather == 0 { self.base_weather } else { self.current_weather }
    }
}

#[derive(Debug, Clone)]
pub struct Tile {
    pub foreground: u16,
    pub background: u16,
    pub parent: u16,
    pub flags: u16,
    pub extra: Option<TileExtra>,
    /// Modern (world version 21+) component body: CBOR after a u32 length.
    /// Kept opaque; see [`has_component`].
    pub component: Option<Vec<u8>>,
    /// Session clock at map receipt or last complete tile replacement.
    pub received_at: std::time::Duration,
    /// Runtime damage is not serialized in the network map.
    pub damage: TileDamage,
    /// Native `Tile+0x3c`: absolute deadline of the timer-driven effect cycle.
    /// Never serialized or received; the client arms it itself
    /// (`Tile::SetEffectTimer`). See docs/research/hazards-research/laser-grid.md.
    pub effect_timer: std::time::Duration,
    /// Native `Tile+0x50`: how long a stepped-on background looks popped. Client-local too.
    pub popped_until: std::time::Duration,
}
/// A view of the authoritative extra and foreground flags, never cached across updates.
#[derive(Debug, Clone, Copy)]
pub struct VendingState {
    pub item: u16,
    pub price: i32,
    pub show_lock: bool,
    pub cabinet: u32,
}

impl VendingState {
    pub fn out_of_order(self) -> bool {
        self.item == 0 || self.price == 0
    }
}

impl Tile {
    pub fn egg_size(&self) -> Option<u32> {
        let TileExtra::Known { kind: 15, bytes } = self.extra.as_ref()? else {
            return None;
        };
        // 5.63 reads the raw count (1406ac710; FinalizeGrowth leaves type 15 alone).
        Some(u32::from_le_bytes(bytes.get(..4)?.try_into().ok()?))
    }

    pub fn vending(&self) -> Option<VendingState> {
        let extra = self.extra.as_ref()?;
        Some(VendingState {
            price: extra.vending_price()?,
            item: extra.displayed_items()[0],
            show_lock: self.flags & 0x200 != 0,
            cabinet: u32::from(self.flags & 0x40 == 0),
        })
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TileDamage {
    pub amount: u8,
    pub expires: std::time::Duration,
    /// `m_damageSource`: the item that did it; -1 while the tile is whole.
    pub source: i32,
    /// `m_hitCounter`: hits after the first.
    pub hits: u8,
    /// `m_flipStamp`: 1 mirrors some pictures sideways, 2 upside down.
    pub flip: u8,
    /// `m_earthShattered`.
    pub shattered: bool,
    /// What an item remembers of this tile, and which item that is.
    pub mark: Option<(u16, u8)>,
    /// `mStampData`: the stamp of the last item file that hit it.
    pub stamp: Option<&'static crate::item_renderer::TileStamp>,
}
impl Default for TileDamage {
    fn default() -> Self {
        Self {
            amount: 0,
            expires: std::time::Duration::ZERO,
            source: -1,
            hits: 0,
            flip: 0,
            shattered: false,
            mark: None,
            stamp: None,
        }
    }
}
impl TileDamage {
    pub fn expire(&mut self, now: std::time::Duration) -> bool {
        if self.amount != 0 && self.expires < now {
            *self = Self::default();
            true
        } else {
            false
        }
    }
    pub fn mark_of(&self, item: i32) -> Option<u8> {
        self.mark.filter(|m| i32::from(m.0) == item).map(|m| m.1)
    }
    /// Windows14028ffcc and1402ae953: four crack columns from health fraction.
    pub fn crack_frame(self, durability: u8) -> Option<u8> {
        if self.amount == 0 || durability == 0 {
            return None;
        }
        let health = 1. - self.amount.min(durability) as f32 / durability as f32;
        Some(4 - (health * 4. + 1.) as u8)
    }
}
#[derive(Debug, Clone)]
pub enum TileExtra {
    /// Windows extra type4: elapsed whole seconds followed by fruit count.
    Tree(TreeGrowth),
    Provider(TreeGrowth),
    Door {
        label: Vec<u8>,
        flags: u8,
        guild: Option<GuildData>,
    },
    Sign {
        label: Vec<u8>,
        owner: i32,
        guild: Option<GuildData>,
    },
    Lock(LockData),
    HeartMonitor {
        owner: u32,
        name: Vec<u8>,
    },
    /// Complete serialized body, excluding the type byte. Meanings remain unresolved.
    Known {
        kind: u8,
        bytes: Vec<u8>,
    },
}
#[derive(Debug, Clone)]
pub struct GuildData {
    pub flags: u8,
    pub fields: [u32; 4],
}
#[derive(Debug, Clone)]
pub struct LockData {
    /// Modern extra3 has eight additional captured bytes after the access list.
    pub modern_tail: Option<[u8; 8]>,
    pub flags: u8,
    pub owner: i32,
    pub access: Vec<i32>,
    pub guild: Option<GuildData>,
}
impl TileExtra {
    pub fn kind(&self) -> u8 {
        match self {
            Self::Door { .. } => 1,
            Self::Sign { .. } => 2,
            Self::Lock(_) => 3,
            Self::Tree(_) => 4,
            Self::Provider(_) => 9,
            Self::HeartMonitor { .. } => 11,
            Self::Known { kind, .. } => *kind,
        }
    }

    /// Windows1402972f0: public tile, owner, then exact user-ID membership.
    /// Guild membership/rank is not inferred from a netID or the lock owner.
    pub fn permits_user(&self, user_id: Option<i32>, tile_flags: u16) -> bool {
        self.permits_viewer(&AccessViewer::user(user_id), tile_flags)
    }

    /// 5.63 TileExtra::HasKeyToLock 1406aca00 (= 5.43 140cdf520): public tile, owner, the
    /// guild branch, then the access list.
    pub fn permits_viewer(&self, viewer: &AccessViewer, tile_flags: u16) -> bool {
        if tile_flags & 0x80 != 0 {
            return true;
        }
        if self.guild_grants(viewer) {
            return true;
        }
        let Some(user_id) = viewer.user_id else {
            return false;
        };
        match self {
            Self::Lock(lock) => lock.owner == user_id || lock.access.contains(&user_id),
            Self::Sign { owner, .. } => *owner == user_id,
            _ => false,
        }
    }

    /// m_guildID: the second word of the guild trailer (m_flags, m_guildID, m_guildEmblem,
    /// m_guildLevel, m_displayGuildEmblem). Zero when the tile has no guild trailer.
    pub fn guild_id(&self) -> i32 {
        let guild = match self {
            Self::Lock(lock) => lock.guild.as_ref(),
            Self::Door { guild, .. } | Self::Sign { guild, .. } => guild.as_ref(),
            _ => None,
        };
        guild.map_or(0, |g| g.fields[0] as i32)
    }

    /// The guild branch shared by HasKeyToLock and IsAllowedThroughFriendsEntrance (5.63
    /// 1406aca00 / 1406ad990). It runs for server protocol 0x24+, which every 5.63 server is.
    /// TileExtra m_flags (+9) bit 0x40 chooses "co-leader, or everyone when 0x80" over
    /// "elders and co-leaders when 0x80".
    fn guild_grants(&self, viewer: &AccessViewer) -> bool {
        let guild = self.guild_id();
        if guild == 0 || viewer.guild_id != guild {
            return false;
        }
        let flags = match self {
            Self::Lock(lock) => lock.flags,
            Self::Door { guild, .. } | Self::Sign { guild, .. } => guild.as_ref().map_or(0, |g| g.flags),
            _ => 0,
        };
        if flags & 0x40 != 0 {
            flags & 0x80 != 0 || viewer.guild_role == GUILD_ROLE_CO_LEADER
        } else {
            flags & 0x80 != 0 && matches!(viewer.guild_role, GUILD_ROLE_ELDER | GUILD_ROLE_CO_LEADER)
        }
    }

    /// 5.63 TileExtra::IsAllowedThroughFriendsEntrance 1406ad990 (= 5.43 140ce0480) on the
    /// kind-81 extra: ownerID (+0xc) then otherData (+0x7c). Public tile, guild branch and
    /// access list first; then only otherData == 1 admits the world owner or, when the
    /// server marked the player a friend of the owner, that player.
    pub fn friends_entrance_admits(&self, viewer: &AccessViewer, tile_flags: u16, world_owner: i32) -> bool {
        let friend = viewer.friend_of_owner && world_owner >= 0;
        if tile_flags & 0x80 != 0 || self.guild_grants(viewer) {
            return true;
        }
        let Self::Known { kind: 81, bytes } = self else {
            return false;
        };
        let other = bytes.get(4..8).map_or(0, |b| i32::from_le_bytes(b.try_into().unwrap()));
        if other != 1 {
            return false;
        }
        friend || viewer.user_id == Some(world_owner)
    }
}

/// Guild roles of the 5.43 GuildRole enum (MEMBER 0, ELDER 1, CO_LEADER 2, LEADER 3).
pub const GUILD_ROLE_ELDER: i32 = 1;
pub const GUILD_ROLE_CO_LEADER: i32 = 2;

/// The local player's state that lock checks read (NetAvatar GuildClientModelObj guildID/role
/// and m_bIsFriendOfWorldOwnerUnsafe). Native defaults without a local player are -1/-1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccessViewer {
    pub user_id: Option<i32>,
    pub guild_id: i32,
    pub guild_role: i32,
    pub friend_of_owner: bool,
}
impl AccessViewer {
    /// A player whose guild and friendship the client has not been told about.
    pub fn user(user_id: Option<i32>) -> Self {
        Self { user_id, guild_id: -1, guild_role: -1, friend_of_owner: false }
    }
}
/// 5.63 IsWorldLock 14066a950: the 23 IDs of 5.43 IsWorldLock 140c9b5e0 in native compare
/// order plus 16014 (`cmp ecx,0x3e8e` at 14066aa28). 9640 is unconditional in 5.43 and 5.63.
/// 2.994 14027c04c checks only the first 11; the later IDs do not exist in 2.994 items.dat.
pub fn is_world_lock(id: u16) -> bool {
    matches!(
        id,
        242 | 1796
            | 7188
            | 2408
            | 2950
            | 4428
            | 4802
            | 5260
            | 5814
            | 5980
            | 8470
            | 9640
            | 10410
            | 11072
            | 11550
            | 11586
            | 14296
            | 14536
            | 14538
            | 11902
            | 12654
            | 13200
            | 13636
            | 16014
    )
}
/// `World::GetPunchJammerTile` (5.63 140ed71f0, World+0x350) with its toggle bit 0x40. The
/// tile is item 1276, Punch Jammer (Tile::OnTileCreated 5.63 14069aa0a); 226 is the Signal
/// Jammer. Each new jammer replaces the stored tile, so the last in map order counts after a
/// load. Not modelled: removing any jammer clears the stored tile (UnregisterIfNeeded
/// 14069d0d4) even while another remains.
pub fn punch_jammer_on(world: &World) -> bool {
    world.tiles.iter().rfind(|t| t.foreground == 1276).is_some_and(|t| t.flags & 0x40 != 0)
}

/// The native list is the same for every profile; the profile argument is kept for callers.
pub fn is_world_lock_for_profile(id: u16, _profile: ProtocolVersion) -> bool {
    is_world_lock(id)
}

#[derive(Debug, Clone, Default)]
pub struct TreeGrowth {
    pub elapsed: u32,
    pub fruit_count: u8,
    last_tick: std::time::Duration,
}
impl TreeGrowth {
    /// Windows140292610; ordinary seed duration is ItemInfo+0xd0.
    pub fn fraction(&self, grow_time: u32) -> f32 {
        let denominator = if grow_time == 0 {
            0.0001
        } else {
            grow_time as f32
        };
        (self.elapsed as f32 / denominator).min(1.)
    }
    pub fn new(elapsed: u32, fruit_count: u8, now: std::time::Duration) -> Self {
        Self {
            elapsed,
            fruit_count,
            last_tick: now,
        }
    }
    pub fn rebase(&mut self, now: std::time::Duration) {
        self.last_tick = now;
    }
    /// Windows14029723c finalizes time before replacing age, retaining remainder.
    pub fn set_elapsed(&mut self, elapsed: u32, now: std::time::Duration) {
        self.advance(now);
        self.elapsed = elapsed;
    }
    /// Windows1402979ec: keep the subsecond remainder and add whole seconds.
    pub fn advance(&mut self, now: std::time::Duration) -> bool {
        let Some(delta) = now.checked_sub(self.last_tick) else {
            return false;
        };
        let seconds = delta.as_secs();
        if seconds == 0 {
            return false;
        }
        self.elapsed = self.elapsed.wrapping_add(seconds as u32);
        self.last_tick += std::time::Duration::from_secs(seconds);
        true
    }
}
#[derive(Debug, Clone)]
pub struct WorldObject {
    pub item: u16,
    pub x: f32,
    pub y: f32,
    pub amount: u8,
    pub flags: u8,
    pub uid: u32,
    /// Visual-only clocks are absent from the network map.
    pub spawned_at: Option<std::time::Duration>,
    pub picked_at: Option<std::time::Duration>,
}
impl WorldObject {
    /// The tile the object lies in, by its centre.
    pub fn tile(&self) -> [i32; 2] {
        [self.x, self.y].map(|v| ((v + 8.) / 32.).floor() as i32)
    }
}
#[derive(Debug, Clone)]
pub struct WorldEnvironment {
    pub fields: [u16; 4],
    pub value: u32,
}
impl World {
    /// Windows update5 reuses the same tile reader as a network map.
    pub fn replace_tile(
        &mut self,
        index: usize,
        bytes: &[u8],
        items: &ItemDatabase,
        now: std::time::Duration,
    ) -> Result<(), String> {
        self.replace_tile_for_profile(index, bytes, items, now, ProtocolVersion::Legacy2994)
    }

    pub fn replace_tile_for_profile(
        &mut self,
        index: usize,
        bytes: &[u8],
        items: &ItemDatabase,
        now: std::time::Duration,
        profile: ProtocolVersion,
    ) -> Result<(), String> {
        if index >= self.tiles.len() {
            return Err("tile update outside world".into());
        }
        if bytes.len() > 16 * 1024 * 1024 {
            return Err("tile update exceeds limit".into());
        }
        let mut reader = Reader { bytes, pos: 0 };
        let tile = read_tile(&mut reader, items, index, profile)?;
        if reader.pos != bytes.len() {
            return Err("trailing tile update bytes".into());
        }
        self.commit_tile(index, tile, now, profile);
        Ok(())
    }

    /// Type 6 (5.60 SEND_TILE_UPDATE_DATA_MULTIPLE): `i32 x, i32 y, tile record`
    /// repeated until `x == -1`, each record replaced as in type 5. The native
    /// loop has no count and reads an out-of-world record from the wrong place,
    /// so every position must be inside the world and the list must end with -1.
    /// Everything is parsed before anything is committed. Returns the indices
    /// in packet order.
    pub fn replace_tiles_for_profile(
        &mut self,
        bytes: &[u8],
        items: &ItemDatabase,
        now: std::time::Duration,
        profile: ProtocolVersion,
    ) -> Result<Vec<usize>, String> {
        if bytes.len() > 16 * 1024 * 1024 {
            return Err("tile update exceeds limit".into());
        }
        let mut reader = Reader { bytes, pos: 0 };
        let mut parsed = Vec::new();
        loop {
            let x = reader.u32().map_err(|_| "tile list has no -1 terminator")? as i32;
            if x == -1 {
                break;
            }
            let y = reader.u32()? as i32;
            if x < 0 || y < 0 || x as u32 >= self.width || y as u32 >= self.height {
                return Err(format!("tile list position ({x}, {y}) outside world"));
            }
            let index = y as usize * self.width as usize + x as usize;
            parsed.push((index, read_tile(&mut reader, items, index, profile)?));
        }
        if reader.pos != bytes.len() {
            return Err("trailing tile list bytes".into());
        }
        let indices = parsed.iter().map(|(index, _)| *index).collect();
        for (index, tile) in parsed {
            self.commit_tile(index, tile, now, profile);
        }
        Ok(indices)
    }

    /// Type 15 (5.60 SEND_LOCK, handler 0x1625a28): puts `item` on the lock tile
    /// with `owner` unless it already holds a lock with that owner, releases every
    /// tile whose parent is this lock, then gives each listed tile this lock as
    /// parent with tile flag 0x02. Native does not bounds-check the list; here
    /// a bad index rejects the whole packet before anything changes.
    pub fn apply_lock_for_profile(
        &mut self,
        index: usize,
        item: u16,
        owner: i32,
        area: &[usize],
        items: &ItemDatabase,
        profile: ProtocolVersion,
    ) -> Result<(), String> {
        if index >= self.tiles.len() {
            return Err("lock tile outside world".into());
        }
        if area.iter().any(|&i| i >= self.tiles.len()) {
            return Err("lock area index outside world".into());
        }
        let parent = u16::try_from(index).map_err(|_| "lock index exceeds u16")?;
        let same_owner = matches!(&self.tiles[index].extra, Some(TileExtra::Lock(lock)) if lock.owner == owner);
        if !same_owner {
            if (item as usize) >= items.records.len() {
                return Err(format!("lock item {item} is outside loaded item database"));
            }
            let tile = &mut self.tiles[index];
            tile.foreground = item;
            // 5.63 1406bc560 places the lock with Tile::Set: locks (action 3) drop flags
            // 0xe000, the effect timer restarts and flag 1 marks the new extra.
            tile.flags = (tile.flags & 0x1fff) | 1;
            tile.effect_timer = Default::default();
            tile.damage = TileDamage::default();
            tile.component = None;
            tile.extra = Some(TileExtra::Lock(LockData {
                modern_tail: (profile == ProtocolVersion::Modern562).then_some([0; 8]),
                flags: 0,
                owner,
                access: Vec::new(),
                guild: None,
            }));
        }
        for tile in &mut self.tiles {
            if tile.parent == parent {
                tile.parent = 0;
                tile.flags &= !2;
            }
        }
        for &i in area {
            self.tiles[i].parent = parent;
            self.tiles[i].flags |= 2;
        }
        if is_world_lock_for_profile(self.tiles[index].foreground, profile) {
            self.world_lock = Some(index);
        } else if self.world_lock == Some(index) {
            self.world_lock = None;
        }
        Ok(())
    }

    fn commit_tile(
        &mut self,
        index: usize,
        mut tile: Tile,
        now: std::time::Duration,
        profile: ProtocolVersion,
    ) {
        tile.received_at = now;
        if let Some(TileExtra::Tree(tree) | TileExtra::Provider(tree)) = &mut tile.extra {
            tree.rebase(now);
        }
        // Windows subtype5 preserves damage when the foreground/background pair is unchanged.
        let old = &self.tiles[index];
        if tile.foreground == old.foreground && tile.background == old.background {
            tile.damage = old.damage;
        }
        // Commit only after complete parsing; malformed replies cannot partially edit permissions.
        let was_world_lock = self.world_lock == Some(index);
        self.tiles[index] = tile;
        if is_world_lock_for_profile(self.tiles[index].foreground, profile)
            && matches!(self.tiles[index].extra, Some(TileExtra::Lock(_)))
        {
            self.world_lock = Some(index);
        } else if was_world_lock {
            self.world_lock = None;
        }
    }
    /// World::GetWorldOwnerID (5.63 140ed7200): the world lock's owner, -1 without one.
    pub fn world_owner_id(&self) -> i32 {
        self.world_lock
            .and_then(|i| match &self.tiles[i].extra {
                Some(TileExtra::Lock(lock)) => Some(lock.owner),
                _ => None,
            })
            .unwrap_or(-1)
    }
    /// WorldTileMap m_firesLit (+0x10): tiles with flag 0x1000. 5.63 WorldTileMap::Serialize
    /// (1406c4020) counts them while loading; computed here from the current flags.
    pub fn fires_lit(&self) -> usize {
        self.tiles.iter().filter(|t| t.flags & 0x1000 != 0).count()
    }
    pub fn refresh_world_lock(&mut self) {
        self.refresh_world_lock_for_profile(ProtocolVersion::Legacy2994);
    }
    pub fn refresh_world_lock_for_profile(&mut self, profile: ProtocolVersion) {
        self.world_lock = self.tiles.iter().rposition(|tile| {
            is_world_lock_for_profile(tile.foreground, profile)
                && matches!(tile.extra, Some(TileExtra::Lock(_)))
        });
    }
    /// Modern map tails are opaque: zero placeholder must not allocate object UIDs silently.
    pub fn object_counter_verified(&self) -> bool {
        self.serialization
            .as_ref()
            .is_none_or(|info| info.object_counter_verified)
    }
    /// Windows1402928b8 resolves own lock, parent lock, then world lock.
    pub fn can_edit(&self, index: usize, user_id: Option<i32>) -> Result<bool, String> {
        self.can_edit_viewer(index, &self.adventure.access.viewer(user_id))
    }
    pub fn can_edit_viewer(&self, index: usize, viewer: &AccessViewer) -> Result<bool, String> {
        let tile = self.tiles.get(index).ok_or("access tile outside world")?;
        let lock_index = if matches!(tile.extra, Some(TileExtra::Lock(_))) {
            Some(index)
        } else if tile.parent != 0 {
            Some(tile.parent as usize)
        } else {
            self.world_lock
        };
        let Some(lock_index) = lock_index else {
            return Ok(true);
        };
        let lock = self
            .tiles
            .get(lock_index)
            .ok_or("parent lock outside world")?;
        let extra = lock.extra.as_ref().ok_or("referenced lock has no extra")?;
        if !matches!(extra, TileExtra::Lock(_)) {
            return Err("referenced tile is not a lock".into());
        }
        Ok(extra.permits_viewer(viewer, lock.flags))
    }
    /// Windows 14028e780 for the collision types that do not depend on direction.
    /// One-way types 2, 5 and 7 are the caller's business.
    ///
    /// Not modelled because the client lacks the state: the Storm Cloud counter (12). It uses
    /// the native result for a player without that state.
    pub fn solid_for(&self, index: usize, collision: u8, user_id: Option<i32>) -> Result<bool, String> {
        self.solid_for_viewer(index, collision, &self.adventure.access.viewer(user_id))
    }
    /// [`World::solid_for`] with the local player's guild and friendship state.
    pub fn solid_for_viewer(&self, index: usize, collision: u8, viewer: &AccessViewer) -> Result<bool, String> {
        let tile = self.tiles.get(index).ok_or("collision tile outside world")?;
        let open = tile.flags & 0x40 != 0;
        let public = tile.flags & 0x80 != 0;
        Ok(match collision {
            0 => false,
            // Type 13 (Friends Entrance): IsAllowedThroughFriendsEntrance (5.63 1406ad990).
            13 => !match &tile.extra {
                Some(extra) => extra.friends_entrance_admits(viewer, tile.flags, self.world_owner_id()),
                None => public,
            },
            3 => !public && !self.can_edit_viewer(index, viewer)?,
            10 => crate::access_zoom::team_entrance_solid(
                crate::access_zoom::entrance_team(tile.foreground, tile.extra.as_ref()),
                self.adventure.access.war_side(viewer.user_id),
                public || self.can_edit_viewer(index, viewer)?,
            ),
            4 => !open,
            6 => !tile.extra.as_ref().is_some_and(|e| e.permits_viewer(viewer, tile.flags)),
            // Tile::IsCollidable (5.43 140ccc830) on TILE_COLLISION_ADVENTURE: item 13014
            // (0x32b6) only blocks while GameLogicComponent::HasDeathRespawnTimeout.
            8 if tile.foreground == 13014 => self.respawn_timeout,
            // The key opens the Locked Adventure Door. The barrier, idol gate and tomb gate turn
            // their open flag around once the player lit the brazier, placed the idol or flipped
            // the gates (5.43 140ccc830).
            8 => match tile.foreground {
                4698 => !self.adventure.has_item(self, 1696),
                4706 => open == self.adventure.brazier,
                4710 => open == self.adventure.idol,
                4744 => open == self.adventure.tomb_gates,
                _ => true,
            },
            9 => open,
            11 => {
                tile.extra.is_none()
                    || crate::access_zoom::guild_entrance_solid(
                        tile.extra.as_ref(),
                        viewer,
                        public || self.can_edit_viewer(index, viewer)?,
                    )
            }
            // TILE_COLLISION_CLOUD (5.43 140cccbb1): solid while TileExtra::isCloudCollidable > 0.
            // 5.43 Serialize case 0x47 (5.63 kind 72, one higher) writes offStateTime,
            // isCloudCollidable, fadingTime. A tile without an extra stays solid. Other extra
            // kinds would read the field's unverified default; they stay solid here.
            12 => match &tile.extra {
                Some(TileExtra::Known { kind: 72, bytes }) if bytes.len() >= 8 => {
                    i32::from_le_bytes(bytes[4..8].try_into().unwrap()) > 0
                }
                _ => true,
            },
            _ => true,
        })
    }
    pub fn parse(bytes: &[u8], items: &ItemDatabase) -> Result<Self, String> {
        Self::parse_for_profile(bytes, items, ProtocolVersion::Legacy2994)
    }
    pub fn parse_for_profile(
        bytes: &[u8],
        items: &ItemDatabase,
        profile: ProtocolVersion,
    ) -> Result<Self, String> {
        if bytes.len() > 16 * 1024 * 1024 {
            return Err("world exceeds 16 MiB limit".into());
        }
        let mut r = Reader { bytes, pos: 0 };
        let version = r.u16()?;
        let supported = match profile {
            ProtocolVersion::Legacy2994 => (1..=11).contains(&version),
            // 5.63 sends 28: the v27 layout plus six trailing bytes.
            ProtocolVersion::Modern562 => version == 27 || version == 28,
        };
        if !supported {
            return Err(format!("unsupported world version {version}"));
        }
        let flags = r.u32()?;
        let name = r.string()?;
        let width = r.u32()?;
        let height = r.u32()?;
        let count = r.u32()? as usize;
        if width == 0
            || height == 0
            || width.checked_mul(height) != Some(count as u32)
            || count >= 0xfe02
            || count > (bytes.len() - r.pos) / 8
        {
            return Err(format!(
                "invalid world dimensions {width}x{height} and tile count {count}"
            ));
        }
        let modern_pre_tiles = if profile == ProtocolVersion::Modern562 {
            Some(<[u8; 5]>::try_from(r.take(5)?).unwrap())
        } else {
            None
        };
        let mut tiles = Vec::with_capacity(count);
        for index in 0..count {
            tiles.push(read_tile(&mut r, items, index, profile)?);
        }
        // RX69: 12 opaque bytes, count/counter, 16 bytes per drop, 16 opaque bytes.
        let table_start = r.pos;
        if modern_pre_tiles.is_some() {
            r.take(12)?;
        }
        let object_count = r.u32()? as usize;
        let last_object_uid = r.u32()?;
        if object_count > 300_000 || object_count > (bytes.len() - r.pos) / 16 {
            return Err(format!("invalid world object count {object_count}"));
        }
        let mut objects = Vec::with_capacity(object_count);
        for _ in 0..object_count {
            let mut item = r.u16()?;
            let x = f32::from_bits(r.u32()?);
            let y = f32::from_bits(r.u32()?);
            if !x.is_finite() || !y.is_finite() {
                return Err("nonfinite world object position".into());
            }
            let (amount, flags, uid) = (r.u8()?, r.u8()?, r.u32()?);
            // 5.63 WorldObject::Serialize 1406b50a0 (5.43 the same): an item outside the
            // catalog becomes 2 (Dirt) and loading continues. Native does not log it; we do.
            if item as usize >= items.records.len() {
                load_note(|| format!("object uid {uid}: unknown item {item} replaced by 2"));
                item = 2;
            }
            objects.push(WorldObject {
                item,
                x,
                y,
                amount,
                flags,
                uid,
                spawned_at: None,
                picked_at: None,
            });
        }
        let serialization = if let Some(pre_tiles) = modern_pre_tiles {
            let mut suffix = [0; 36];
            suffix[..20].copy_from_slice(&bytes[table_start..table_start + 20]);
            suffix[20..].copy_from_slice(r.take(16)?);
            let v28_tail = if version >= 28 {
                Some(<[u8; 6]>::try_from(r.take(6)?).unwrap())
            } else {
                None
            };
            let mut seen = std::collections::HashSet::new();
            if objects
                .iter()
                .any(|o| o.uid == 0 || o.uid > last_object_uid || !seen.insert(o.uid))
            {
                return Err("invalid modern object UID".into());
            }
            Some(ModernWorldSerialization {
                pre_tiles,
                // Second and third u16 pairs of the trailer; callbacks replace them later.
                base_weather: u16::from_le_bytes([suffix[20], suffix[21]]),
                current_weather: u16::from_le_bytes([suffix[24], suffix[25]]),
                suffix,
                v28_tail,
                modifiers: Vec::new(),
                npcs: Default::default(),
                steam: Default::default(),
                object_counter_verified: false,
            })
        } else {
            None
        };
        let environment = if serialization.is_none() && version > 2 {
            Some(WorldEnvironment {
                fields: [r.u16()?, r.u16()?, r.u16()?, r.u16()?],
                value: r.u32()?,
            })
        } else {
            None
        };
        if r.pos != bytes.len() {
            return Err(format!(
                "unexpected {} trailing world bytes",
                bytes.len() - r.pos
            ));
        }
        let mut world = Self {
            version,
            flags,
            name,
            width,
            height,
            tiles,
            world_lock: None,
            objects,
            last_object_uid,
            environment,
            serialization,
            respawn_timeout: false,
            adventure: Default::default(),
            battle_weather: None,
        };
        // 5.63 World::LoadFromMem (after WorldTileMap::Serialize, 140ed7aac; 5.43 140d0bb50):
        // every Containment Field Node (6084, 5.43 Tile::OnTileCreated) loses flag 0x40 and
        // its extra's otherData. Only the kind-67 body places otherData first on the wire.
        for tile in world.tiles.iter_mut().filter(|t| t.foreground == 6084) {
            tile.flags &= !0x40;
            if let Some(TileExtra::Known { kind: 67, bytes }) = &mut tile.extra {
                if let Some(other) = bytes.get_mut(..4) {
                    other.fill(0);
                }
            }
        }
        world.refresh_world_lock_for_profile(profile);
        Ok(world)
    }
}
#[path = "modern_extra.rs"]
mod modern_extra;
#[path = "world_component.rs"]
pub mod component;
#[path = "world_snapshot.rs"]
pub mod snapshot;

/// items.dat flags2 `GUILD_ITEM` (0x200): these tiles carry the guild trailer.
pub(crate) fn is_guild_item(items: &ItemDatabase, id: u16) -> bool {
    items
        .records
        .get(id as usize)
        .and_then(|item| item.extension_v9.as_ref())
        .is_some_and(|words| words[0] & 0x200 != 0)
}

/// Foregrounds whose component the server sends (5.60 `0x145a0bc`; all minimum
/// versions are at most 25, below every modern world). Offering Table and
/// Reception Desk components are saved-copy only and never on the wire.
pub(crate) fn has_component(id: u16) -> bool {
    matches!(id, 3548 | 14662 | 14666 | 15376 | 15546 | 16094)
        || (8624..=8714).contains(&id) && (id - 8624) % 6 == 0
}

/// 5.63 Tile::Set (14069c340), called by Tile::Serialize before the extra is read, as it
/// changes the received flags: an empty foreground clears 0x4/0x40/0x80/0x200, locks (type 3)
/// and doors (type 13, IsMainDoor 1406695e0) keep only 0x1fff, and an item type that owns an
/// extra (jump table 0x69cab8) or a guild item marks flag 1, so the extra is read even when
/// the server left the flag clear. That last case is logged.
fn tile_set_flags(items: &ItemDatabase, foreground: u16, mut flags: u16, index: usize) -> u16 {
    let item = &items.records[foreground as usize];
    if foreground == 0 {
        flags &= !(0x4 | 0x40 | 0x80 | 0x200);
    }
    if matches!(item.action, 3 | 13) {
        flags &= 0x1fff;
    }
    if flags & 1 == 0 && (creates_extra(item.action, foreground) || is_guild_item(items, foreground)) {
        load_note(|| format!("tile {index}: foreground {foreground} owns an extra; flag 1 was clear"));
        flags |= 1;
    }
    flags
}

/// Item types whose Tile::Set creates an extra (5.63 jump table at 0x69cab8/0x69cac4), plus
/// bedrock (type 15) only for IsDataBedrock (1406689c0: 3760, 6546, 14910, 16208).
pub(crate) fn creates_extra(action: u8, foreground: u16) -> bool {
    matches!(
        action,
        2 | 3 | 10 | 13 | 19 | 26 | 33 | 34 | 36 | 38 | 40 | 43 | 46..=57 | 59 | 61..=63
            | 65..=68 | 71..=89 | 91..=93 | 96..=106 | 109 | 111 | 113 | 115..=118
            | 123..=127 | 130 | 131 | 133 | 134 | 137 | 140..=142
    ) || action == 15 && matches!(foreground, 3760 | 6546 | 14910 | 16208)
}

/// ItemInfo::IsDarkened (5.63 1406688d0): visual effect 33 or 41.
pub fn is_darkened(items: &ItemDatabase, id: u16) -> bool {
    items.records.get(id as usize).is_some_and(|item| matches!(item.visual_effect, 33 | 41))
}
impl Tile {
    /// Tile darkness (+0xa4): Tile::Set sets it from the foreground, WorldTileMap::Serialize
    /// (5.63 1406c4020) also from the background while loading.
    pub fn darkened(&self, items: &ItemDatabase) -> bool {
        is_darkened(items, self.foreground) || is_darkened(items, self.background)
    }

    /// The extra as FinalizeGrowth would leave it `now`: whole seconds since the tile was
    /// received are applied once to the wire values. Trees and providers advance through
    /// [`TreeGrowth`] instead and are returned unchanged.
    pub fn extra_at(&self, items: &ItemDatabase, now: std::time::Duration) -> Option<TileExtra> {
        let mut extra = self.extra.clone()?;
        let secs = now.saturating_sub(self.received_at).as_secs().min(u64::from(u32::MAX)) as u32;
        let action = items.records.get(self.foreground as usize).map_or(0, |item| item.action);
        extra.finalize_growth(self.foreground, action, secs);
        Some(extra)
    }

    /// Tile::GetFruitBloomProgressPercent (5.63 140695720, the same as 5.43 140cc6fc0):
    /// growth over SecondsToBloom (ItemInfo +0xd4), or over EffectTimeMS (+0x164, our
    /// `audio_volume`) for 3200 and 3202; 0 without an extra; the Well of Love (10656) uses
    /// otherData / (denominator / 60). At most 1.
    pub fn fruit_bloom_progress(&self, items: &ItemDatabase, now: std::time::Duration) -> f32 {
        let Some(item) = items.records.get(self.foreground as usize) else { return 0. };
        let mut denominator = if matches!(self.foreground, 3200 | 3202) {
            item.audio_volume as i32 as f32
        } else {
            item.grow_time as i32 as f32
        };
        if denominator == 0. {
            denominator = 0.0001;
        }
        let Some(extra) = self.extra_at(items, now) else { return 0. };
        let growth = match &extra {
            TileExtra::Tree(tree) | TileExtra::Provider(tree) => {
                let mut tree = tree.clone();
                tree.advance(now);
                tree.elapsed
            }
            other => other.known_growth(self.foreground).unwrap_or(0),
        };
        let mut progress = growth as f32 / denominator;
        if self.foreground == 10656 {
            progress = extra.provider_other_data(10656).unwrap_or(0) as f32 / (denominator / 60.);
        }
        progress.min(1.)
    }
}

fn read_tile(
    r: &mut Reader<'_>,
    items: &ItemDatabase,
    index: usize,
    profile: ProtocolVersion,
) -> Result<Tile, String> {
    // 5.63 Tile::Serialize 14069bde0 (5.43 the same): an item outside the catalog becomes 0
    // and loading continues; native logs "Illegal item %d in %s".
    let legal = |id: u16, layer: &str| {
        if (id as usize) < items.records.len() {
            id
        } else {
            load_note(|| format!("tile {index}: illegal {layer} item {id} replaced by 0"));
            0
        }
    };
    let foreground = legal(r.u16()?, "foreground");
    let background = legal(r.u16()?, "background");
    let mut parent = r.u16()?;
    let mut flags = r.u16()?;
    if flags & 2 != 0 {
        parent = r.u16()?;
    }
    if profile.modern() {
        flags = tile_set_flags(items, foreground, flags, index);
    }
    #[cfg(test)]
    let extra_start = r.pos;
    // TileExtra::Serialize (5.63 1406adc70) reads kind 0 with no body; Tile::Serialize then
    // deletes the extra and clears flag 1. Any guild or starship trailer is still read.
    let mut drop_extra = false;
    let mut extra = if flags & 1 != 0 {
        let kind = r.u8()?;
        if kind == 0 && profile.modern() {
            drop_extra = true;
            Some(TileExtra::Known { kind: 0, bytes: Vec::new() })
        } else if kind == 1 {
            Some(TileExtra::Door {
                label: r.string()?,
                flags: r.u8()?,
                guild: None,
            })
        } else if kind == 2 {
            Some(TileExtra::Sign {
                label: r.string()?,
                owner: r.u32()? as i32,
                guild: None,
            })
        } else if kind == 11 && profile.modern() {
            // World.cpp HEART_MONITOR: player ID followed by a length-prefixed name.
            Some(TileExtra::HeartMonitor {
                owner: r.u32()?,
                name: r.string()?,
            })
        } else if kind == 3 {
            let lock_flags = r.u8()?;
            let owner = r.u32()? as i32;
            let n = r.u32()? as usize;
            let access = r
                .take(n.checked_mul(4).ok_or("lock list overflow")?)?
                .chunks_exact(4)
                .map(|bytes| i32::from_le_bytes(bytes.try_into().unwrap()))
                .collect();
            let modern_tail = if profile == ProtocolVersion::Modern562 {
                Some(r.take(8)?.try_into().unwrap())
            } else {
                None
            };
            Some(TileExtra::Lock(LockData {
                modern_tail,
                flags: lock_flags,
                owner,
                access,
                guild: None,
            }))
        } else if kind == 9 && foreground != 10656 && foreground != 5318 {
            Some(TileExtra::Provider(TreeGrowth::new(
                r.u32()?, 0, std::time::Duration::ZERO,
            )))
        } else if kind == 4 {
            Some(TileExtra::Tree(TreeGrowth::new(
                r.u32()?,
                r.u8()?,
                std::time::Duration::ZERO,
            )))
        } else {
            let start = r.pos;
            if profile.modern() {
                let action = items.records[foreground as usize].action;
                modern_extra::consume(r, kind, foreground, action, index)?;
            } else {
                match kind {
                    10 | 18 | 26 | 30 => {
                        r.take(5)?;
                    }
                    11 => {
                        r.take(4)?;
                        r.string()?;
                    }
                    15 | 27 | 38 | 39 | 41 | 50 => {
                        r.take(4)?;
                    }
                    16 | 42 | 66 => {
                        r.take(1)?;
                    }
                    19 => {
                        r.take(18)?;
                    }
                    20 | 64 => {
                        r.string()?;
                    }
                    25 => {
                        r.take(1)?;
                        let n = r.u32()? as usize;
                        r.take(n.checked_mul(4).ok_or("extra list overflow")?)?;
                    }
                    _ => {
                        return Err(format!(
                            "unsupported tile extra {kind} at tile {index}; no layout guessed"
                        ));
                    }
                }
            }
            Some(TileExtra::Known {
                kind,
                bytes: r.bytes[start..r.pos].to_vec(),
            })
        }
    } else {
        None
    };
    // ItemInfo+0x74 is v9 word0, distinct from the initial u16 item flags.
    // Windows14029404c shared tail is present even on the network branch; the
    // 5.60 TileExtra_Serialize reads the same trailer on modern worlds.
    if let Some(extra) = &mut extra {
        if is_guild_item(items, foreground) {
            let start = r.pos;
            let guild_flags = if foreground == 5814 {
                match extra {
                    TileExtra::Lock(lock) => lock.flags,
                    _ => 0,
                }
            } else {
                r.u8()?
            };
            let mut fields = [0; 4];
            for field in &mut fields {
                *field = r.u32()?;
            }
            let guild = Some(GuildData {
                flags: guild_flags,
                fields,
            });
            match extra {
                TileExtra::Lock(lock) => {
                    lock.flags = guild_flags;
                    lock.guild = guild;
                }
                TileExtra::Sign { guild: target, .. } | TileExtra::Door { guild: target, .. } => {
                    *target = guild
                }
                TileExtra::Known { bytes, .. } => bytes.extend_from_slice(&r.bytes[start..r.pos]),
                TileExtra::Tree(_) | TileExtra::Provider(_) | TileExtra::HeartMonitor { .. } => {
                    return Err("guild metadata on this extra is not implemented".into());
                }
            }
        }
    }
    // Data Starship Hull: six words, then one more from world version 15.
    if profile.modern() && foreground == 6546 && !is_guild_item(items, foreground) {
        if let Some(TileExtra::Known { bytes, .. }) = &mut extra {
            bytes.extend_from_slice(r.take(28)?);
        } else if extra.is_some() {
            return Err("starship data on this extra is not implemented".into());
        }
    }
    // Version 21+ component, read whether or not the tile has an extra
    // (RX2469 auction block: length-prefixed payload with no extra flag).
    let component = if profile.modern() && has_component(foreground) {
        let len = r.u32()? as usize;
        Some(r.take(len)?.to_vec())
    } else {
        None
    };
    if drop_extra {
        extra = None;
        flags &= !1;
    }
    #[cfg(test)]
    if profile.modern() && !drop_extra {
        assert_eq!(
            modern_reader_tests::encode_tile_tail(foreground, extra.as_ref(), component.as_deref(), items),
            &r.bytes[extra_start..r.pos]
        );
    }
    Ok(Tile {
        foreground,
        background,
        parent,
        flags,
        extra,
        component,
        damage: TileDamage::default(),
        received_at: std::time::Duration::ZERO,
        effect_timer: std::time::Duration::ZERO,
        popped_until: std::time::Duration::ZERO,
    })
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self.pos.checked_add(n).ok_or("world reader overflow")?;
        let out = self
            .bytes
            .get(self.pos..end)
            .ok_or_else(|| format!("truncated world at byte {}: need {n} bytes", self.pos))?;
        self.pos = end;
        Ok(out)
    }
    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, String> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn string(&mut self) -> Result<Vec<u8>, String> {
        let n = self.u16()? as usize;
        Ok(self.take(n)?.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_punch_jammer_is_item_1276_and_the_last_one_counts() {
        let mut w = World::parse(&fixture(), &items()).unwrap();
        w.tiles[10].foreground = 226; // Signal Jammer
        w.tiles[10].flags = 0x40;
        assert!(!punch_jammer_on(&w));
        w.tiles[20].foreground = 1276;
        w.tiles[20].flags = 0x40;
        assert!(punch_jammer_on(&w));
        w.tiles[30].foreground = 1276;
        assert!(!punch_jammer_on(&w), "a later jammer that is off replaces the earlier one");
    }
    #[test]
    fn tree_clock_retains_fractional_seconds_and_loaded_age() {
        use std::time::Duration;
        let mut tree = TreeGrowth::new(40, 7, Duration::from_millis(5000));
        assert!(!tree.advance(Duration::from_millis(5999)));
        assert!(tree.advance(Duration::from_millis(6250)));
        assert_eq!(tree.elapsed, 41);
        assert!(!tree.advance(Duration::from_millis(6999)));
        assert!(tree.advance(Duration::from_millis(7000)));
        assert_eq!(tree.elapsed, 42);
        assert_eq!(tree.fruit_count, 7);
        assert_eq!(tree.fraction(84), 0.5);
        assert_eq!(tree.fraction(40), 1.);
        assert_eq!(TreeGrowth::new(0, 0, Duration::ZERO).fraction(0), 0.);
        tree.rebase(Duration::from_secs(100));
        assert!(!tree.advance(Duration::from_secs(99)));
        assert!(tree.advance(Duration::from_secs(101)));
        assert_eq!(tree.elapsed, 43);
    }
    #[test]
    fn tree_extra_reads_age_and_fruit_without_losing_tile_alignment() {
        let mut b = fixture();
        let offset = 24 + 2000 * 8;
        b[offset..offset + 2].copy_from_slice(&3u16.to_le_bytes());
        b[offset + 6..offset + 8].copy_from_slice(&1u16.to_le_bytes());
        let body = [4, 0x78, 0x56, 0x34, 0x12, 9];
        b.splice(offset + 8..offset + 8, body);
        let w = World::parse(&b, &items()).unwrap();
        let Some(TileExtra::Tree(tree)) = &w.tiles[2000].extra else {
            panic!("missing tree");
        };
        assert_eq!(tree.elapsed, 0x12345678);
        assert_eq!(tree.fruit_count, 9);
        assert_eq!(w.tiles[2450].foreground, 6);
        for end in 1..6 {
            assert!(World::parse(&b[..offset + 8 + end], &items()).is_err());
        }
    }
    fn items() -> ItemDatabase {
        let mut bytes = 1u16.to_le_bytes().to_vec();
        bytes.extend_from_slice(&34u32.to_le_bytes());
        for id in 0..34u32 {
            bytes.extend_from_slice(&id.to_le_bytes());
            bytes.extend_from_slice(&[0; 61]);
        }
        ItemDatabase::parse_network(&bytes).unwrap()
    }
    fn fixture() -> Vec<u8> {
        let mut b = 3u16.to_le_bytes().to_vec();
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend_from_slice(&4u16.to_le_bytes());
        b.extend_from_slice(b"TEST");
        for n in [100u32, 60, 6000] {
            b.extend_from_slice(&n.to_le_bytes());
        }
        for y in 0..60 {
            for x in 0..100 {
                let door = x == 50 && y == 24;
                let fg: u16 = if door {
                    6
                } else if y == 59 || (x == 50 && y == 25) {
                    8
                } else if y >= 25 {
                    2
                } else {
                    0
                };
                let bg: u16 = if y >= 25 { 14 } else { 0 };
                for n in [fg, bg, 0, u16::from(door)] {
                    b.extend_from_slice(&n.to_le_bytes());
                }
                if door {
                    b.push(1);
                    b.extend_from_slice(&4u16.to_le_bytes());
                    b.extend_from_slice(b"EXIT");
                    b.push(0);
                }
            }
        }
        b.extend_from_slice(&[0; 20]);
        b
    }
    #[test]
    fn private_server_map_contract() {
        let w = World::parse(&fixture(), &items()).unwrap();
        assert_eq!((w.width, w.height, w.tiles.len()), (100, 60, 6000));
        assert_eq!(w.name, b"TEST");
        assert!(
            matches!(&w.tiles[2450].extra,Some(TileExtra::Door {label,flags:0,..}) if label==b"EXIT")
        );
        assert_eq!(w.tiles[2550].foreground, 8);
        assert_eq!(w.tiles[2500].background, 14);
        assert!(w.objects.is_empty());
        assert_eq!(w.environment.unwrap().fields, [0; 4]);
    }
    #[test]
    fn malformed_world_is_rejected() {
        let db = items();
        let bytes = fixture();
        let mut bad = bytes.clone();
        bad[12..16].copy_from_slice(&0u32.to_le_bytes());
        assert!(World::parse(&bad, &db).is_err());
        // Door type at 24 + 2450*8; truncate inside its length/string/flags.
        for n in [
            24 + 2450 * 8,
            24 + 2450 * 8 + 1,
            24 + 2450 * 8 + 10,
            bytes.len() - 1,
        ] {
            assert!(World::parse(&bytes[..n], &db).is_err());
        }
        let mut bad = bytes.clone();
        bad[24 + 2450 * 8 + 8] = 255;
        assert!(
            World::parse(&bad, &db)
                .unwrap_err()
                .contains("unsupported tile extra")
        );
        let mut bad = bytes.clone();
        let object_pos = bad.len() - 20;
        bad[object_pos..object_pos + 4].copy_from_slice(&1u32.to_le_bytes());
        assert!(World::parse(&bad, &db).is_err());
        let mut bad = bytes;
        bad.push(0);
        assert!(World::parse(&bad, &db).is_err());
    }
    #[test]
    fn parent_extension_and_objects() {
        let mut b = 3u16.to_le_bytes().to_vec();
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend_from_slice(&[1, 0, b'X']);
        for n in [1u32, 1, 1] {
            b.extend_from_slice(&n.to_le_bytes());
        }
        for n in [2u16, 14, 0, 2, 9] {
            b.extend_from_slice(&n.to_le_bytes());
        }
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(&7u32.to_le_bytes());
        b.extend_from_slice(&2u16.to_le_bytes());
        b.extend_from_slice(&32f32.to_le_bytes());
        b.extend_from_slice(&64f32.to_le_bytes());
        b.extend_from_slice(&[3, 1]);
        b.extend_from_slice(&7u32.to_le_bytes());
        b.extend_from_slice(&[0; 12]);
        let w = World::parse(&b, &items()).unwrap();
        assert_eq!(w.tiles[0].parent, 9);
        assert_eq!(w.objects[0].uid, 7);
        assert_eq!(
            (w.objects[0].x, w.objects[0].y, w.objects[0].amount),
            (32., 64., 3)
        );
    }
}

#[cfg(test)]
#[path = "modern_reader_tests.rs"]
mod modern_reader_tests;

#[cfg(test)]
#[path = "world_data_tests.rs"]
mod world_data_tests;
