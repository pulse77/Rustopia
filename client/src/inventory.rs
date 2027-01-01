//! Checked inventory state recovered from the Windows 2.994 client.
//! Snapshot: 1401a66b8 -> 140289590; add: 140289cac; remove: 140289e74.
//! 5.63: PlayerItems::AddItem 1406855f0 and RemoveItem 140687f00 (names confirmed by
//! their log strings), with the currency check 140668800.
//! Equipment flags are retained here; applying clothing to an avatar is separate.
use std::collections::BTreeMap;

use crate::{items::ItemDatabase, protocol::ProtocolVersion};

/// The two items that every player has, in no particular amount.
pub const FIST: u16 = 18;
pub const WRENCH: u16 = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stack {
    pub amount: u8,
    pub flags: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inventory {
    pub capacity: u32,
    pub stacks: BTreeMap<u16, Stack>,
    /// Native list order (`PlayerItems+0x40`): sorted after a snapshot or a pickup that
    /// opens a new stack, otherwise new stacks are appended (AddItem 1406855f0).
    pub order: Vec<u16>,
    pub selected: u16,
    pub ready: bool,
    /// Favourite flags (5.63 PlayerItems+0x78 map, entry +0x14).
    pub favourites: std::collections::BTreeSet<u16>,
    /// OnSendFavItemsList's second argument (5.63 GameLogic+0x520). `Some` once the
    /// server has sent the list, which only servers with the feature do.
    pub favourite_limit: Option<u32>,
    /// The player has supported the game: items are recycled, not trashed.
    pub supporter: bool,
    /// `action|itemfavourite` requests in flight (entry +0x15) and when they were sent
    /// (+0x18, app tick). A request older than 1000 ms no longer blocks another.
    pub favourite_pending: BTreeMap<u16, std::time::Duration>,
    /// Quick-slot work owed to the HUD, which holds the four slots (native PlayerItems
    /// +0x50..+0x56). Recorded here because the session replaces or edits this list
    /// without the HUD; `Hud::sync_quick_slots` drains it once per frame.
    pub quick_events: Vec<QuickSlotEvent>,
    /// The session's planter values, for the remote's badge.
    pub planter: [u32; 3],
    /// The item the Magic Magnet follows, for its badge.
    pub tracked: u32,
}

/// Why the quick slots must change (5.63 callers of the PlayerItems quick-slot routines).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickSlotEvent {
    /// Packet 9 snapshot: sort, RemoveAnyIllegalQuickTools 140687d60, then
    /// FillBlankQuickToolSlotsWithStuff 140686200 (calls at 140566fad/140566fc3).
    Snapshot,
    /// A local pickup (packet 14 path 140567320) runs UpdateQuickSlotsWithUsedItem.
    PickedUp(u16),
    /// RemoveItem 140687f00 emptied this stack: clear every slot holding it.
    Removed(u16),
    /// Game packet 40 (5.63 140565ebd, 5.43 ProcessTankUpdatePacket case 0x28): an item
    /// that is not clothing goes into the first empty slot 1..3.
    Offered(u16),
    /// A planter remote from game packet 13 takes quick slot 1.
    First(u16),
}

/// Pending events kept when no HUD drains them (headless probes).
const MAX_QUICK_EVENTS: usize = 256;

impl Default for Inventory {
    fn default() -> Self {
        Self {
            capacity: 0,
            stacks: BTreeMap::new(),
            order: Vec::new(),
            selected: 18,
            ready: false,
            favourites: Default::default(),
            favourite_limit: None,
            supporter: false,
            favourite_pending: BTreeMap::new(),
            quick_events: Vec::new(),
            planter: [0; 3],
            tracked: 0,
        }
    }
}

impl Inventory {
    /// OnSendFavItemsList (5.63 `14055a390` -> `140688550`): clear every favourite flag,
    /// then flag each comma-separated ID the item database knows (`14065a100`).
    pub fn set_favourites(&mut self, list: &str, limit: u32, items: &ItemDatabase) {
        self.favourites.clear();
        for id in list.split(',').filter(|s| !s.is_empty()) {
            // atoi-style parse (`140d0bd20`): a bad entry reads as 0, which is never valid.
            let id = id.trim().parse::<i64>().unwrap_or(0);
            if let Ok(id) = u16::try_from(id) {
                if id != 0 && (id as usize) < items.records.len() {
                    self.favourites.insert(id);
                }
            }
        }
        self.favourite_limit = Some(limit);
    }
    /// OnFavItemUpdated (5.63 `14055a240` -> `140688a90`): flag = (second arg == 1);
    /// the pending request for that item ends.
    pub fn set_favourite(&mut self, id: u16, favourite: bool) {
        if favourite {
            self.favourites.insert(id);
        } else {
            self.favourites.remove(&id);
        }
        self.favourite_pending.remove(&id);
    }
    /// The FAV button (OnMenuButtonPressed `14076cb90` -> `140769110`): the selected item
    /// must be in the bag and known, and no request for it may be under 1000 ms old
    /// (`140686a00`). Returns the action to send, or `None` for `cant_place_tile.wav`.
    pub fn request_favourite(
        &mut self,
        now: std::time::Duration,
        items: &ItemDatabase,
    ) -> Option<String> {
        let id = self.selected;
        if !self.order.contains(&id) || id as usize >= items.records.len() {
            return None;
        }
        if let Some(sent) = self.favourite_pending.get(&id) {
            if now.saturating_sub(*sent) <= std::time::Duration::from_millis(1000) {
                return None;
            }
        }
        self.favourite_pending.insert(id, now);
        Some(format!("action|itemfavourite\n|itemID|{id}\n"))
    }
    /// Read the subtype-9 extension, excluding the 56-byte tank header.
    /// The first byte is opaque: Windows skips it rather than testing a version.
    pub fn read(bytes: &[u8], items: &ItemDatabase) -> Result<Self, String> {
        Self::read_for_profile(bytes, items, ProtocolVersion::Legacy2994)
    }

    /// The captured 5.59 subtype9 extension uses a u16 stack count, unlike 2.994.
    /// The modern profile reads it as 5.63 does with `bigBackpack` enabled; warnings are
    /// dropped (the session uses `read_snapshot` and logs them).
    pub fn read_for_profile(
        bytes: &[u8],
        items: &ItemDatabase,
        profile: ProtocolVersion,
    ) -> Result<Self, String> {
        if profile == ProtocolVersion::Modern562 {
            return Self::read_snapshot(bytes, items, true).map(|(inventory, _)| inventory);
        }
        let header = match profile {
            ProtocolVersion::Legacy2994 => 6,
            ProtocolVersion::Modern562 => 7,
        };
        if bytes.len() < header {
            return Err("inventory snapshot header is truncated".into());
        }
        let count = match profile {
            ProtocolVersion::Legacy2994 => bytes[5] as usize,
            ProtocolVersion::Modern562 => u16::from_le_bytes([bytes[5], bytes[6]]) as usize,
        };
        let expected = header + count * 4;
        if bytes.len() != expected {
            return Err(format!(
                "inventory snapshot has {} bytes; expected {expected} for {count} stacks",
                bytes.len()
            ));
        }
        let mut inventory = Self {
            capacity: u32::from_le_bytes(bytes[1..5].try_into().unwrap()),
            ready: true,
            ..Self::default()
        };
        for record in bytes[header..].chunks_exact(4) {
            let signed_id = i16::from_le_bytes([record[0], record[1]]);
            if signed_id < 0 {
                return Err(format!(
                    "inventory snapshot has negative item ID {signed_id}"
                ));
            }
            let id = signed_id as u16;
            Self::max_amount(id, items)?;
            let stack = Stack {
                amount: if matches!(id, 18 | 32) { 1 } else { record[2] },
                flags: record[3],
            };
            if inventory.stacks.insert(id, stack).is_some() {
                return Err(format!("inventory snapshot repeats item ID {id}"));
            }
            inventory.order.push(id);
        }
        // 5.63 packet 9 (0x140566f97) sorts the list after reading it.
        inventory.sort(items);
        inventory.quick_event(QuickSlotEvent::Snapshot);
        Ok(inventory)
    }

    /// Packet 9 as 5.63 reads it: `PlayerItems::Serialize` (140688050, read branch from
    /// 140688257; called at 140566f81, same as 5.43 140cbaaf0). Byte 0 is the list version,
    /// bytes 1..5 the backpack size. The stack count is a u16 only when the acceptance
    /// settings enabled `bigBackpack` (value exactly "1": OnInitialLogonAccepted 140b09287
    /// writes GameLogic+0x4f8) **and** the version byte is non-zero (1406880d1..1406880da);
    /// otherwise it is one byte. Each record is i16 ID, u8 count, u8 flags. Native never
    /// rejects the list: an ID outside the catalog, ID 0 or count 0 is logged "Illegal item
    /// %d in player inventory, skipping"; `IsIllegalItem(id, InventoryAndFloatingOnly)`
    /// (140668ca0) and the Guild Lock 5814 are logged and skipped too. Fist, wrench and
    /// the weapon icon 9638 get count 1. Bytes after the last record are not looked at.
    /// Returns the list (unsorted order is then sorted, as packet 9 does at 140566f97)
    /// and the native log lines. A list shorter than its count is still an error: native
    /// would read past the packet.
    pub fn read_snapshot(
        bytes: &[u8],
        items: &ItemDatabase,
        big_backpack: bool,
    ) -> Result<(Self, Vec<String>), String> {
        let wide = big_backpack && bytes.first().is_some_and(|version| *version != 0);
        let header = if wide { 7 } else { 6 };
        if bytes.len() < header {
            return Err("inventory snapshot header is truncated".into());
        }
        let count = if wide {
            u16::from_le_bytes([bytes[5], bytes[6]]) as usize
        } else {
            bytes[5] as usize
        };
        let records = &bytes[header..];
        if records.len() < count * 4 {
            return Err(format!(
                "inventory snapshot has {} record bytes; expected {} for {count} stacks",
                records.len(),
                count * 4
            ));
        }
        let mut warnings = Vec::new();
        if records.len() > count * 4 {
            warnings.push(format!(
                "inventory snapshot: {} bytes after the last record ignored",
                records.len() - count * 4
            ));
        }
        let mut inventory = Self {
            capacity: u32::from_le_bytes(bytes[1..5].try_into().unwrap()),
            ready: true,
            ..Self::default()
        };
        for record in records[..count * 4].chunks_exact(4) {
            let id = i16::from_le_bytes([record[0], record[1]]);
            let (amount, flags) = (record[2], record[3]);
            // 1406882e8: signed compare against the catalog size, then ID and count.
            if i32::from(id) >= items.records.len() as i32 || id == 0 || amount == 0 {
                warnings.push(format!("Illegal item {id} in player inventory, skipping"));
                continue;
            }
            if is_illegal_item(i32::from(id), IllegalItemFilter::InventoryAndFloatingOnly, items) {
                warnings.push(format!("[Removing Illegal Item] [Glitch] {id} for player"));
                continue;
            }
            if id == 0x16b6 {
                warnings.push("[ILLEGAL_GUILD_LOCK] removing guild lock for player".into());
                continue;
            }
            let id = id as u16;
            let amount = if matches!(id, 18 | 32 | 0x25a6) { 1 } else { amount };
            if flags & 1 != 0 && items.records.get(id as usize).is_none_or(|item| item.action != 20) {
                warnings.push(format!("Tried to equipment item {id}, a non clothes item?"));
            }
            // Native pushes a second list node; its lookups find the first, which is kept.
            if inventory.stacks.contains_key(&id) {
                warnings.push(format!("inventory snapshot repeats item ID {id}; first kept"));
                continue;
            }
            inventory.stacks.insert(id, Stack { amount, flags });
            inventory.order.push(id);
        }
        inventory.sort(items);
        inventory.quick_event(QuickSlotEvent::Snapshot);
        Ok((inventory, warnings))
    }

    /// Apply a complete subtype-13 tank header. Removal (byte 2) takes priority
    /// over addition (byte 3), and the item ID is the u32 at offset 20.
    pub fn apply_delta(&mut self, payload: &[u8], items: &ItemDatabase) -> Result<(), String> {
        if payload.len() != 56 {
            return Err(format!(
                "inventory delta has {} bytes; expected 56",
                payload.len()
            ));
        }
        if payload[0] != 13 {
            return Err(format!(
                "inventory delta has subtype {}; expected 13",
                payload[0]
            ));
        }
        let wide_id = u32::from_le_bytes(payload[20..24].try_into().unwrap());
        let id = u16::try_from(wide_id)
            .map_err(|_| format!("inventory delta item ID {wide_id} exceeds u16"))?;
        Self::max_amount(id, items)?;
        if payload[2] != 0 {
            self.remove(id, payload[2])
        } else {
            self.add(id, payload[3], items)
        }
    }

    /// A local appearance callback is a complete replacement, including empty slots.
    pub fn sync_clothing(&mut self, clothing: &[u16; 9], items: &ItemDatabase) {
        for (&id, stack) in &mut self.stacks {
            if id != 0
                && items
                    .records
                    .get(id as usize)
                    .is_some_and(|item| item.action == 20 && item.clothing_type < 9)
            {
                stack.flags = (stack.flags & !1) | u8::from(clothing.contains(&id));
            }
        }
    }

    pub fn select(&mut self, id: u16) -> bool {
        if !self.ready || self.quantity(id) == 0 {
            return false;
        }
        self.selected = id;
        true
    }

    pub fn quantity(&self, id: u16) -> u8 {
        self.stacks.get(&id).map_or(0, |stack| stack.amount)
    }

    fn max_amount(id: u16, items: &ItemDatabase) -> Result<u8, String> {
        items
            .records
            .get(id as usize)
            .filter(|item| item.id == u32::from(id))
            .map(|item| item.max_amount)
            .ok_or_else(|| format!("inventory references unknown item ID {id}"))
    }

    pub fn add(&mut self, id: u16, amount: u8, items: &ItemDatabase) -> Result<(), String> {
        // 5.63 checks the currencies before looking the item up.
        if currency(id) {
            return Ok(());
        }
        let maximum = Self::max_amount(id, items)?;
        // 5.63 1406856a2 refuses a new stack once the list holds 477 ("inventory overload").
        if !self.stacks.contains_key(&id) && self.stacks.len() >= MAX_STACKS {
            return Ok(());
        }
        // 5.63 AddItem inserts the stack before computing the amount, so it stays listed
        // even when the result is zero (an add of 0, or an item whose maximum is 0).
        if !self.stacks.contains_key(&id) {
            // A new node goes to the back of the list.
            self.order.retain(|other| *other != id);
            self.order.push(id);
        }
        let stack = self.stacks.entry(id).or_insert(Stack { amount: 0, flags: 0 });
        stack.amount = if maximum == 0 && amount == 1 {
            1
        } else {
            (u16::from(stack.amount) + u16::from(amount)).min(u16::from(maximum)) as u8
        };
        Ok(())
    }

    pub fn remove(&mut self, id: u16, amount: u8) -> Result<(), String> {
        // Native removal ignores the currencies, which use separate balances.
        if currency(id) || amount == 0 {
            return Ok(());
        }
        if let Some(stack) = self.stacks.get_mut(&id) {
            stack.amount = stack.amount.saturating_sub(amount);
            if stack.amount == 0 {
                self.stacks.remove(&id);
                self.order.retain(|other| *other != id);
                self.quick_event(QuickSlotEvent::Removed(id));
            }
        }
        self.reset_missing_selection();
        Ok(())
    }

    /// Stacks in native list order; stacks inserted without the list follow by ID.
    pub fn listed(&self) -> Vec<u16> {
        let mut ids: Vec<u16> =
            self.order.iter().copied().filter(|id| self.stacks.contains_key(id)).collect();
        ids.extend(self.stacks.keys().copied().filter(|id| !self.order.contains(id)));
        ids
    }

    /// 5.63 list sort (1405739f0, a stable merge sort) with comparator 140685510:
    /// `GetInventorySortPriority`, then the item name byte by byte.
    pub fn sort(&mut self, items: &ItemDatabase) {
        let key = |id: &u16| {
            items.records.get(*id as usize).map(|item| (sort_priority(item), item.name.clone()))
        };
        self.order = self.listed();
        // Native returns "not less" when either item is missing, so those keep their place
        // relative to known items only approximately; unknown IDs are rejected earlier.
        self.order.sort_by(|a, b| key(a).cmp(&key(b)));
    }

    /// A pickup (5.63 packet 14, 0x1405672cd) re-sorts the list when it opens a new stack.
    /// 5.43 PlayerItems::CanFitItem 140cb82a0 (5.63 140685930), the pickup gate in
    /// GameLogicComponent::OnActivateObject: currencies and items 1626 and 5996 always fit;
    /// an existing stack fits while it is below its maximum (never for a pet fish, type 64),
    /// whatever the dropped amount; a new item needs a free backpack slot.
    pub fn can_fit(&self, id: u16, items: &ItemDatabase) -> bool {
        if currency(id) || matches!(id, 1626 | 5996) {
            return true;
        }
        if id != 0 {
            let Some(item) = items.records.get(id as usize) else {
                return false;
            };
            if let Some(stack) = self.stacks.get(&id) {
                return item.action != 64 && stack.amount < item.max_amount;
            }
        }
        self.stacks.len() < self.capacity as usize
    }

    pub fn pick_up(&mut self, id: u16, amount: u8, items: &ItemDatabase) -> Result<(), String> {
        let new = self.quantity(id) == 0;
        self.add(id, amount, items)?;
        if new {
            self.sort(items);
        }
        // 5.63 140567320 (5.43 GameLogicComponent.c:17574): every local pickup.
        self.quick_event(QuickSlotEvent::PickedUp(id));
        Ok(())
    }

    pub(crate) fn offer_quick_slot(&mut self, id: u16) {
        self.quick_event(QuickSlotEvent::Offered(id));
    }
    pub(crate) fn quick_event(&mut self, event: QuickSlotEvent) {
        if self.quick_events.len() >= MAX_QUICK_EVENTS {
            self.quick_events.remove(0);
        }
        self.quick_events.push(event);
    }

    fn reset_missing_selection(&mut self) {
        if self.quantity(self.selected) == 0 {
            self.selected = 18;
        }
    }
}

/// 5.63 `ItemInfo::GetInventorySortPriority` (140660ea0). Lower sorts first.
pub fn sort_priority(item: &crate::items::ItemInfo) -> i32 {
    let id = item.id as i32;
    let a = item.action as i32;
    let bit = |base: i32, len: i32, mask: u64| {
        a >= base && a - base < len && (mask >> ((a - base) & 0x3f)) & 1 != 0
    };
    // GetBaseName (14065cdf0) only renames odd (seed) IDs with item flag 0x800; their
    // base names never start with these words, so the full name decides.
    let named = |prefix: &[u8]| {
        !(id & 1 != 0 && item.flags & 0x800 != 0) && item.name.starts_with(prefix)
    };
    if named(b"Superpower") {
        return match id {
            0x98e => 0x4605,
            0x9d6 | 0xa44 => 0x4606,
            0xaa6 => 0x4607,
            _ => (id - 0x8f4) / 2 + 0x45ec,
        };
    }
    if named(b"Cosmic Power") {
        return (id - 0xc4c) / 2 + 0x4646;
    }
    let mut p = if a == 0x2c { 0x3e9 } else { a * 1000 };
    if a == 0x70 {
        p = 5000;
    } else {
        if bit(0x15, 0x3e, 0x2485000000000001) || a == 0x5a {
            p = 17000;
        }
        if bit(0x1d, 0x3a, 0x300200000000001) {
            p = 17000;
        }
        if a == 0x2d {
            p = 6000;
        } else {
            if a == 0x88 || a == 0x19 || bit(0x46, 0x39, 0x100000000800001) {
                p = 16000;
            }
            if a == 0x18 || a == 0x6c {
                p = 7000;
            }
            if bit(0x1a, 0x3b, 0x400000000020001) || a == 0x8e {
                p = 2000;
            }
            if a == 0x26 {
                p = 11000;
            }
        }
    }
    if id == 0x263 || a == 0x38 {
        return 18999;
    }
    if bit(0x1b, 0x29, 0x1df0e08d331) || bit(0x48, 0x3b, 0x40000206f9a022b) {
        p = 12000;
    }
    if (0x16..0x18).contains(&a) || a == 0x1c {
        p = 18000;
    }
    if a == 0x40 {
        p = 37000;
    } else if a == 0x81 {
        p = 0x1f7e8;
    } else {
        if bit(0x21, 0x38, 0xc400000243c003) {
            p = 10000;
        }
        if a == 0x14 {
            p = 0x23a50;
        }
    }
    p += item.rarity as i32;
    if id == 0x18c0 { 2000 } else { p }
}

/// Most stacks the native list accepts (5.63 AddItem compares its size with 0x1dd).
pub const MAX_STACKS: usize = 477;

/// Items kept as separate balances, never as stacks: Gems and, in 5.63, Pearls Currency.
/// 5.63 140668800 holds the list {112, 12250}; 2.994 140289cac tested Gems alone.
pub fn currency(id: u16) -> bool {
    matches!(id, 112 | 12250)
}

/// The four quick-tool slots (PlayerItems +0x50, `i16` each; 0 = empty).
pub type QuickSlots = [Option<u16>; 4];

/// 5.43 PlayerItems::ToggleFistOrWrench 140cbb410 (5.63 140688a30) outside dungeon worlds:
/// slot 0 goes fist -> wrench, wrench or 9638 -> fist; any other item is left alone (native
/// logs an error). Returns slot 0 for SetActiveItem, which runs either way.
pub fn toggle_fist_or_wrench(quick: &mut QuickSlots) -> Option<u16> {
    match quick[0] {
        Some(18) => quick[0] = Some(32),
        Some(32 | 9638) => quick[0] = Some(18),
        _ => {}
    }
    quick[0].filter(|id| *id != 0)
}

/// 5.63 `ItemInfo+4` (item type) for quick-slot rules; `None` for unknown metadata.
fn item_type(items: Option<&ItemDatabase>, id: u16) -> Option<u8> {
    items?.records.get(id as usize).map(|item| item.action)
}

/// 5.63 UpdateQuickSlotsWithUsedItem 140688b10 (5.43 PlayerItems 140cbb4f0). Called on
/// inventory selection and on a local pickup. `in_ftue` is IsInFTUE (1405522f0), which puts
/// the fist in slot 0 for 18/32/9638.
pub fn update_quick_slots_with_used_item(
    slots: &mut QuickSlots,
    id: u16,
    items: Option<&ItemDatabase>,
    in_ftue: bool,
) {
    // Item 0, the currencies (140668800), 980 (Profile) and 9186 (Royal Winter Seal).
    if id == 0 || currency(id) || matches!(id, 980 | 9186) {
        return;
    }
    // Fist, wrench and the weapon icon 9638 share slot 0; tested before the item lookup.
    if matches!(id, 18 | 32 | 9638) {
        slots[0] = Some(if in_ftue { 18 } else { id });
        return;
    }
    let kind = item_type(items, id);
    // Clothes (20), artifacts (107), Beginner Growpedia (6336), components (37),
    // commands (114), root cuttings (129) and pet fish (64) never enter a slot.
    if matches!(kind, Some(20 | 107)) || id == 6336 || matches!(kind, Some(37 | 114 | 129 | 64))
    {
        return;
    }
    if slots.contains(&Some(id)) {
        return;
    }
    // The first of slots 1-3 that is empty (or already this ID) takes it ...
    if let Some(slot) = (1..4).find(|&i| slots[i].is_none() || slots[i] == Some(id)) {
        slots[slot] = Some(id);
        return;
    }
    // ... otherwise the oldest leaves: 1 <- 2 <- 3, and the new item goes to 3.
    slots[1] = slots[2];
    slots[2] = slots[3];
    slots[3] = Some(id);
}

/// 5.63 FillBlankQuickToolSlotsWithStuff 140686200 (5.43 140cb8bb0). Each empty slot takes
/// the next listed item; the list walk resumes where the previous slot stopped. Skips
/// clothes (20), artifacts (107), items already slotted and types 0, 1 and 44. Unknown
/// metadata reads as item 0 (type 0) natively, so it is skipped too.
pub fn fill_blank_quick_slots(slots: &mut QuickSlots, inventory: &Inventory, items: &ItemDatabase) {
    let listed = inventory.listed();
    let mut walk = listed.iter().copied();
    for slot in 0..4 {
        if slots[slot].is_some() {
            continue;
        }
        let found = walk.by_ref().find(|&id| {
            let kind = item_type(Some(items), id).unwrap_or(0);
            id != 0xffff
                && !matches!(kind, 20 | 107)
                && !slots.contains(&Some(id))
                && !matches!(kind, 0 | 1 | 44)
        });
        match found {
            Some(id) => slots[slot] = Some(id),
            None => return,
        }
    }
}

/// `IllegalItemExtraFilter` argument of IsIllegalItem (5.43 enum; packet 9 passes 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IllegalItemFilter {
    #[allow(dead_code)]
    None,
    InventoryAndFloatingOnly,
    #[allow(dead_code)]
    WorldOnly,
}

/// ItemInfo `m_flags2` (5.63 ItemInfo+0x74): the first u32 of the items.dat v9 block
/// (5.43 ItemInfo::Serialize, ItemInfo.c:975 reads m_flags2 before clientdata[0..15]).
fn item_flags2(item: &crate::items::ItemInfo) -> u32 {
    item.extension_v9.map_or(0, |block| block[0])
}

/// 5.63 IsIllegalItem (140668ca0, identical to 5.43 140c996a0). True for an ID outside
/// the catalog, an item with flags2 bit 19, and the fixed ID list below; with filter
/// InventoryAndFloatingOnly also a second ID list and flags2 bit 20, with WorldOnly
/// flags2 bit 21.
pub fn is_illegal_item(id: i32, filter: IllegalItemFilter, items: &ItemDatabase) -> bool {
    let Some(item) = usize::try_from(id).ok().and_then(|i| items.records.get(i)) else {
        return true;
    };
    let flags2 = item_flags2(item);
    if flags2 & (1 << 19) != 0 {
        return true;
    }
    // `lea eax,[id-base]; cmp eax,span; ja` + `bt mask,eax` ranges, in native order.
    let in_mask = |base: i32, span: u32, mask: u64| {
        let d = id.wrapping_sub(base) as u32;
        d <= span && (mask >> d) & 1 != 0
    };
    let listed = in_mask(0, 0x21, 0x2000802c2)
        || matches!(id, 0x71 | 0x2fdb)
        || in_mask(0xcb, 0x2a, 0x70005000001)
        || (id.wrapping_sub(0x1993) as u32) <= 1
        || id == 0x166b
        || in_mask(0x205a, 5, 0x29)
        || in_mask(0x5b3, 0x32, 0x4000440000005)
        || matches!(id, 0x68b | 0xda7 | 0x1c15)
        || in_mask(0x6f9, 0x14, 0x101001)
        || matches!(id, 0x1569 | 0x1607 | 0x1b2b | 0x8ad | 0x2249)
        || in_mask(0x2576, 0x3b, 0x82ae28800000001)
        || in_mask(0x25cb, 0x34, 0x18054000001115)
        || matches!(id, 0x771 | 0x755 | 0x2453 | 0x1f27 | 0x16b7 | 0x2143 | 0x2497 | 0x591)
        || in_mask(0x24de, 0x3e, 0x4010026e00000001)
        || in_mask(0x2544, 0x1e, 0x40100401)
        || matches!(id, 0x1e66 | 0x1769 | 0x1785 | 0x16b9 | 0x1c1a)
        || in_mask(0x21b1, 0x1a, 0x5145145)
        || in_mask(0x21cf, 0x3e, 0x5145145145145145)
        || (id.wrapping_sub(0x32b6) as u32) <= 1
        || (id.wrapping_sub(0x389a) as u32) <= 3
        || matches!(id, 0x579 | 0x3ab1 | 0x3cf1 | 0x118b | 0xfe9 | 0x1383);
    if listed {
        return true;
    }
    match filter {
        IllegalItemFilter::InventoryAndFloatingOnly => {
            matches!(id, 0x1c0c | 0x1c0e | 0x5e4 | 0x1992 | 0x1770 | 0x1ccc | 0x3a3c | 0x3cf0)
                || in_mask(0x1ac2, 0xe, 0x4005)
                || flags2 & 0x100000 != 0
        }
        IllegalItemFilter::WorldOnly => flags2 & 0x200000 != 0,
        IllegalItemFilter::None => false,
    }
}

/// 5.63 RemoveAnyIllegalQuickTools 140687d60 (5.43 140cba800): clear each slot whose item
/// is no longer listed.
pub fn remove_illegal_quick_slots(slots: &mut QuickSlots, inventory: &Inventory) {
    for slot in slots.iter_mut() {
        if slot.is_some_and(|id| id != 0 && !inventory.stacks.contains_key(&id)) {
            *slot = None;
        }
    }
}

/// 5.63 RemoveItem 140687f00 (140687fcf..140687ffd): an emptied stack leaves every slot.
pub fn clear_quick_slots(slots: &mut QuickSlots, id: u16) {
    for slot in slots.iter_mut() {
        if *slot == Some(id) {
            *slot = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pickup_fits_while_the_stack_is_below_its_maximum_whatever_the_drop() {
        // 5.43 PlayerItems::CanFitItem 140cb82a0.
        let mut db = items();
        let mut inventory = Inventory { capacity: 1, ..Default::default() };
        assert!(inventory.can_fit(2, &db));
        inventory.add(2, 199, &db).unwrap();
        // 199 + any drop still fits: the server gives what it can.
        assert!(inventory.can_fit(2, &db));
        inventory.add(2, 1, &db).unwrap();
        assert!(!inventory.can_fit(2, &db));
        // A new item needs a free slot; gems and items 1626/5996 always fit.
        assert!(!inventory.can_fit(4, &db));
        assert!(inventory.can_fit(112, &db) && inventory.can_fit(1626, &db));
        db.records[2].action = 64;
        inventory.stacks.get_mut(&2).unwrap().amount = 1;
        assert!(!inventory.can_fit(2, &db));
    }

    #[test]
    fn tab_swaps_quick_slot_zero_between_fist_and_wrench() {
        // 5.43 PlayerItems::ToggleFistOrWrench 140cbb410.
        let mut quick = [Some(18), Some(2), None, None];
        assert_eq!(toggle_fist_or_wrench(&mut quick), Some(32));
        assert_eq!(toggle_fist_or_wrench(&mut quick), Some(18));
        quick[0] = Some(9638);
        assert_eq!(toggle_fist_or_wrench(&mut quick), Some(18));
        quick[0] = Some(2);
        assert_eq!(toggle_fist_or_wrench(&mut quick), Some(2));
        assert_eq!(quick, [Some(2), Some(2), None, None]);
    }

    fn items() -> ItemDatabase {
        let mut bytes = 1u16.to_le_bytes().to_vec();
        bytes.extend_from_slice(&113u32.to_le_bytes());
        for id in 0..113u32 {
            let mut record = [0; 65];
            record[..4].copy_from_slice(&id.to_le_bytes());
            record[34] = if id == 10 { 0 } else { 200 };
            bytes.extend_from_slice(&record);
        }
        ItemDatabase::parse_network(&bytes).unwrap()
    }

    fn snapshot(entries: &[(i16, u8, u8)]) -> Vec<u8> {
        let mut bytes = vec![99];
        bytes.extend_from_slice(&20u32.to_le_bytes());
        bytes.push(entries.len() as u8);
        for &(id, amount, flags) in entries {
            bytes.extend_from_slice(&id.to_le_bytes());
            bytes.extend_from_slice(&[amount, flags]);
        }
        bytes
    }

    fn delta(id: u32, remove: u8, add: u8) -> [u8; 56] {
        let mut bytes = [0; 56];
        bytes[0] = 13;
        bytes[2] = remove;
        bytes[3] = add;
        bytes[20..24].copy_from_slice(&id.to_le_bytes());
        bytes
    }

    #[test]
    fn snapshot_preserves_flags_and_native_amount_rules() {
        let inventory = Inventory::read(
            &snapshot(&[(18, 0, 0), (32, 200, 0), (2, 255, 1)]),
            &items(),
        )
        .unwrap();
        assert!(inventory.ready);
        assert_eq!(inventory.capacity, 20);
        assert_eq!(inventory.selected, 18);
        assert_eq!(inventory.quantity(18), 1);
        assert_eq!(inventory.quantity(32), 1);
        assert_eq!(
            inventory.stacks[&2],
            Stack {
                amount: 255,
                flags: 1
            }
        );
    }

    #[test]
    fn snapshot_rejects_truncation_duplicate_negative_unknown_and_tail() {
        let database = items();
        let valid = snapshot(&[(2, 1, 0), (18, 1, 0)]);
        for end in 0..valid.len() {
            assert!(Inventory::read(&valid[..end], &database).is_err());
        }
        let mut tail = valid;
        tail.push(0);
        assert!(Inventory::read(&tail, &database).is_err());
        for entries in [
            vec![(2, 1, 0), (2, 2, 1)],
            vec![(-1, 1, 0)],
            vec![(113, 1, 0)],
        ] {
            assert!(Inventory::read(&snapshot(&entries), &database).is_err());
        }
    }

    fn native_snapshot(version: u8, wide: bool, entries: &[(i16, u8, u8)]) -> Vec<u8> {
        let mut bytes = vec![version];
        bytes.extend_from_slice(&16u32.to_le_bytes());
        if wide {
            bytes.extend_from_slice(&(entries.len() as u16).to_le_bytes());
        } else {
            bytes.push(entries.len() as u8);
        }
        for &(id, amount, flags) in entries {
            bytes.extend_from_slice(&id.to_le_bytes());
            bytes.extend_from_slice(&[amount, flags]);
        }
        bytes
    }

    #[test]
    fn snapshot_count_width_follows_big_backpack_and_the_version_byte() {
        // 5.63 140688050: a u16 count only with bigBackpack and a non-zero version byte.
        let database = items();
        let entries = [(2, 5, 0), (18, 1, 0)];
        let (wide, _) =
            Inventory::read_snapshot(&native_snapshot(1, true, &entries), &database, true).unwrap();
        assert_eq!(wide.listed().len(), 2);
        for (version, big) in [(1, false), (0, true), (0, false)] {
            let (narrow, warnings) = Inventory::read_snapshot(
                &native_snapshot(version, false, &entries),
                &database,
                big,
            )
            .unwrap();
            assert_eq!(narrow.quantity(2), 5);
            assert!(warnings.is_empty());
        }
    }

    #[test]
    fn snapshot_skips_illegal_entries_like_5_63_instead_of_failing() {
        let database = items();
        let bytes = native_snapshot(
            1,
            true,
            &[
                (2, 3, 0),
                (0, 1, 0),     // ID 0
                (4, 0, 0),     // count 0
                (500, 1, 0),   // outside the catalog
                (-1, 1, 0),    // negative: IsIllegalItem
                (6, 1, 0),     // fixed illegal list (bit 6 of 0x2000802c2)
                (2, 9, 1),     // repeat: first kept
                (32, 200, 0),  // wrench count forced to 1
                (12, 1, 1),    // equipped flag on a non-clothes item: kept, logged
            ],
        );
        let mut tail = bytes.clone();
        tail.extend_from_slice(&[1, 2, 3]);
        let (inventory, warnings) = Inventory::read_snapshot(&tail, &database, true).unwrap();
        assert_eq!(inventory.quantity(2), 3);
        assert_eq!(inventory.stacks[&2].flags, 0);
        assert_eq!(inventory.quantity(32), 1);
        assert_eq!(inventory.quantity(12), 1);
        assert!(!inventory.stacks.contains_key(&6));
        assert_eq!(inventory.stacks.len(), 3);
        assert!(warnings.iter().any(|w| w == "Illegal item 0 in player inventory, skipping"));
        assert!(warnings.iter().any(|w| w == "Illegal item 500 in player inventory, skipping"));
        assert!(warnings.iter().any(|w| w == "[Removing Illegal Item] [Glitch] -1 for player"));
        assert!(warnings.iter().any(|w| w.contains("non clothes item")));
        assert!(warnings.iter().any(|w| w.contains("after the last record")));
        // A list shorter than its count is still refused.
        assert!(Inventory::read_snapshot(&bytes[..bytes.len() - 1], &database, true).is_err());
    }

    #[test]
    fn is_illegal_item_matches_the_5_63_lists_and_flags2_bits() {
        let mut database = items();
        let none = IllegalItemFilter::None;
        let inv = IllegalItemFilter::InventoryAndFloatingOnly;
        assert!(is_illegal_item(-1, none, &database));
        assert!(is_illegal_item(113, none, &database));
        assert!(is_illegal_item(1, none, &database));
        assert!(!is_illegal_item(2, inv, &database));
        assert!(!is_illegal_item(18, none, &database));
        // flags2 bit 19 always, bit 20 with the inventory filter, bit 21 with WorldOnly.
        database.records[2].extension_v9 = Some([1 << 20, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert!(is_illegal_item(2, inv, &database));
        assert!(!is_illegal_item(2, IllegalItemFilter::WorldOnly, &database));
        database.records[2].extension_v9.as_mut().unwrap()[0] = 1 << 19;
        assert!(is_illegal_item(2, none, &database));
    }

    #[test]
    fn delta_clamps_prioritizes_removal_preserves_flags_and_erases_empty() {
        let database = items();
        let mut inventory =
            Inventory::read(&snapshot(&[(2, 190, 1), (18, 1, 0)]), &database).unwrap();
        assert!(inventory.select(2));
        inventory.apply_delta(&delta(2, 0, 255), &database).unwrap();
        assert_eq!(
            inventory.stacks[&2],
            Stack {
                amount: 200,
                flags: 1
            }
        );
        inventory
            .apply_delta(&delta(2, 10, 255), &database)
            .unwrap();
        assert_eq!(inventory.quantity(2), 190);
        inventory.apply_delta(&delta(2, 255, 0), &database).unwrap();
        assert!(!inventory.stacks.contains_key(&2));
        assert_eq!(inventory.selected, 18);
        assert!(!inventory.select(2));
        inventory.remove(18, 1).unwrap();
        assert_eq!(inventory.quantity(18), 0);
    }

    #[test]
    fn delta_errors_leave_state_unchanged_and_zero_max_single_add_is_supported() {
        let database = items();
        let mut inventory = Inventory::read(&snapshot(&[(18, 1, 0)]), &database).unwrap();
        let original = inventory.clone();
        let mut wrong_type = delta(2, 0, 1);
        wrong_type[0] = 9;
        for invalid in [
            delta(113, 0, 1).to_vec(),
            delta(65536, 1, 0).to_vec(),
            delta(2, 0, 1)[..55].to_vec(),
            wrong_type.to_vec(),
        ] {
            assert!(inventory.apply_delta(&invalid, &database).is_err());
            assert_eq!(inventory, original);
        }
        inventory.add(10, 1, &database).unwrap();
        assert_eq!(inventory.quantity(10), 1);
        inventory.add(112, 10, &database).unwrap();
        assert_eq!(inventory.quantity(112), 0);
        inventory.remove(112, 255).unwrap();
    }

    #[test]
    fn the_list_follows_the_5_63_sort_and_append_rules() {
        let mut database = items();
        for (id, action, rarity, name) in [
            (2u16, 17u8, 1u16, &b"Dirt"[..]),
            (4, 17, 1, b"Apple"),
            (6, 13, 999, b"Main Door"),
            (8, 20, 999, b"Hat"),
            (12, 19, 1, b"Dirt Seed"),
        ] {
            let item = &mut database.records[id as usize];
            (item.action, item.rarity, item.name, item.max_amount) = (action, rarity, name.to_vec(), 200);
        }
        // Blocks (action 17) sort as 17000 + rarity, by name on a tie; seeds (19) at
        // 19000 + rarity; doors (13) at 13000 + rarity; clothing (20) at 146000 + rarity.
        assert_eq!(sort_priority(&database.records[2]), 17001);
        assert_eq!(sort_priority(&database.records[12]), 19001);
        assert_eq!(sort_priority(&database.records[6]), 13999);
        assert_eq!(sort_priority(&database.records[8]), 146999);
        let mut inventory = Inventory::default();
        for id in [8, 12, 2, 6, 4] {
            inventory.add(id, 1, &database).unwrap();
        }
        // Packet 13 appends.
        assert_eq!(inventory.listed(), [8, 12, 2, 6, 4]);
        inventory.sort(&database);
        assert_eq!(inventory.listed(), [6, 4, 2, 12, 8]);
        // A pickup of a new item re-sorts; of an existing one it does not.
        inventory.remove(4, 1).unwrap();
        inventory.add(4, 1, &database).unwrap();
        assert_eq!(inventory.listed(), [6, 2, 12, 8, 4]);
        inventory.pick_up(4, 1, &database).unwrap();
        assert_eq!(inventory.listed(), [6, 2, 12, 8, 4]);
        inventory.remove(4, 2).unwrap();
        inventory.pick_up(4, 1, &database).unwrap();
        assert_eq!(inventory.listed(), [6, 4, 2, 12, 8]);
    }

    #[test]
    fn add_lists_the_stack_even_when_its_amount_stays_zero() {
        // 5.63 AddItem 1406855f0 inserts the stack first; item 10 has a maximum of 0.
        let database = items();
        let mut inventory = Inventory::read(&snapshot(&[(18, 1, 0)]), &database).unwrap();
        inventory.add(10, 2, &database).unwrap();
        assert_eq!(inventory.stacks.get(&10).map(|s| s.amount), Some(0));
        inventory.add(10, 1, &database).unwrap();
        assert_eq!(inventory.quantity(10), 1, "a single item fits a zero maximum");
        inventory.add(20, 0, &database).unwrap();
        assert_eq!(inventory.stacks.get(&20).map(|s| s.amount), Some(0));
    }

    #[test]
    fn pearls_are_a_currency_and_the_list_stops_at_477_stacks() {
        // 5.63 140668800 skips Pearls Currency (12250) before the catalog lookup, so the
        // small test catalog without it is enough.
        let database = items();
        let mut inventory = Inventory::read(&snapshot(&[(18, 1, 0)]), &database).unwrap();
        inventory.add(12250, 5, &database).unwrap();
        inventory.remove(12250, 5).unwrap();
        assert_eq!(inventory.quantity(12250), 0);
        assert!(!inventory.stacks.contains_key(&12250));
        // AddItem refuses a new stack at 477 but still tops up an existing one.
        for id in 1..MAX_STACKS as u16 {
            inventory.stacks.insert(1000 + id, Stack { amount: 1, flags: 0 });
        }
        inventory.add(2, 1, &database).unwrap();
        assert_eq!(inventory.quantity(2), 0);
        assert_eq!(inventory.stacks.len(), MAX_STACKS);
        inventory.stacks.remove(&1001);
        inventory.add(2, 1, &database).unwrap();
        assert_eq!(inventory.quantity(2), 1);
        inventory.add(2, 1, &database).unwrap();
        assert_eq!(inventory.quantity(2), 2);
    }
}
