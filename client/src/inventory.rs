//! Checked inventory state recovered from the Windows 2.994 client.
//! Snapshot: 1401a66b8 -> 140289590; add: 140289cac; remove: 140289e74.
//! 5.63: PlayerItems::AddItem 1406855f0 and RemoveItem 140687f00 (names confirmed by
//! their log strings), with the currency check 140668800.
//! Equipment flags are retained here; applying clothing to an avatar is separate.
use std::collections::BTreeMap;

use crate::{items::ItemDatabase, protocol::ProtocolVersion};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stack {
    pub amount: u8,
    pub flags: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inventory {
    pub capacity: u32,
    pub stacks: BTreeMap<u16, Stack>,
    pub selected: u16,
    pub ready: bool,
}

impl Default for Inventory {
    fn default() -> Self {
        Self {
            capacity: 0,
            stacks: BTreeMap::new(),
            selected: 18,
            ready: false,
        }
    }
}

impl Inventory {
    /// Read the subtype-9 extension, excluding the 56-byte tank header.
    /// The first byte is opaque: Windows skips it rather than testing a version.
    pub fn read(bytes: &[u8], items: &ItemDatabase) -> Result<Self, String> {
        Self::read_for_profile(bytes, items, ProtocolVersion::Legacy2994)
    }

    /// The captured 5.59 subtype9 extension uses a u16 stack count, unlike 2.994.
    pub fn read_for_profile(
        bytes: &[u8],
        items: &ItemDatabase,
        profile: ProtocolVersion,
    ) -> Result<Self, String> {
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
        }
        Ok(inventory)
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
            }
        }
        self.reset_missing_selection();
        Ok(())
    }

    fn reset_missing_selection(&mut self) {
        if self.quantity(self.selected) == 0 {
            self.selected = 18;
        }
    }
}

/// Most stacks the native list accepts (5.63 AddItem compares its size with 0x1dd).
pub const MAX_STACKS: usize = 477;

/// Items kept as separate balances, never as stacks: Gems and, in 5.63, Pearls Currency.
/// 5.63 140668800 holds the list {112, 12250}; 2.994 140289cac tested Gems alone.
pub fn currency(id: u16) -> bool {
    matches!(id, 112 | 12250)
}

#[cfg(test)]
mod tests {
    use super::*;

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
