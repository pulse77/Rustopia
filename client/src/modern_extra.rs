// SPDX-License-Identifier: MIT
//! Modern wire boundaries. See docs/research/item-coverage.md for evidence and
//! docs/research/gtps-guide-crossref.md for the 5.60 parser layouts used for kinds
//! without a capture. Keep the original body in Known, including fields with
//! unknown semantics.
use super::{Reader, TileExtra};

fn text(r: &mut Reader<'_>) -> Result<(), String> {
    let n = r.u16()? as usize;
    r.take(n)?;
    Ok(())
}
fn list(r: &mut Reader<'_>, stride: usize, _paired: bool) -> Result<(), String> {
    let n = r.u32()? as usize;
    r.take(n.checked_mul(stride).ok_or("tile list overflow")?)?;
    Ok(())
}

/// Will of the Wild and Golem's Gift add two state words to a mannequin or portrait.
fn has_look_state(ids: &[u16]) -> bool {
    ids.iter().any(|id| matches!(id, 5712 | 10044))
}

/// `action` is the foreground's item action type. A few kinds read a sub-object
/// that the client only creates for one action type (5.60 TileExtra_Serialize).
pub(super) fn consume(
    r: &mut Reader<'_>,
    kind: u8,
    fg: u16,
    action: u8,
    index: usize,
) -> Result<(), String> {
    let start = r.pos;
    let tail = match kind {
        // 65 is the fallback type for items with no extra of their own; guild
        // items add the shared guild trailer after it (read by the caller).
        5 | 17 | 22 | 29 | 34 | 45 | 46 | 51 | 52 | 58 | 59 | 65 | 74 | 82 => 0,
        8 | 16 | 66 => 1,
        // Well of Love and Winterfest Calendar - 2017 read a second word.
        9 if fg == 10656 || fg == 5318 => 8,
        9 | 15 | 23 | 27 | 38..=41 | 50 | 57 | 73 | 78 | 79 => 4,
        10 | 18 | 26 | 30 | 60 => 5,
        28 => 6,
        // 81 Friends Entrance: 5.63 TileExtra::Serialize (1406adc70, case 1406b3329)
        // writes two u32 fields (+0xc, +0x7c) and nothing else.
        24 | 53 | 80 | 81 => 8,
        49 => 9,
        72 => 12,
        // 5.63 TileExtra::Init (1406acb90) allocates the +0xd0 record only for action
        // 111; Serialize case 62 reads 4+4+1+1 (+4 on the network path) only then.
        62 => if action == 111 { 14 } else { 0 },
        43 | 69 | 70 => 16,
        19 => 18,
        42 => 21,
        // Case 61 reads only through the +0xc8 record Init makes for action 109.
        61 => if action == 109 { 35 } else { 0 },
        6 | 7 | 12 | 13 => {
            text(r)?;
            text(r)?;
            text(r)?;
            1
        }
        14 => {
            text(r)?;
            r.take(5)?;
            let clothes = r.take(18)?;
            let ids: Vec<u16> = clothes
                .chunks_exact(2)
                .map(|w| u16::from_le_bytes([w[0], w[1]]))
                .collect();
            // The look record (+0xb0) exists only for action 49 (Init 1406acb90).
            if action == 49 && has_look_state(&ids) { 8 } else { 0 }
        }
        20 | 21 | 36 | 47 | 54 | 56 | 64 => {
            text(r)?;
            match kind {
                21 | 47 => 5,
                36 => 12,
                56 => 4,
                _ => 0,
            }
        }
        25 | 55 => {
            r.take(if kind == 25 { 1 } else { 4 })?;
            // 5.63 cases 0x18/0x36 read any u32 count; odd counts are valid.
            list(r, 4, false)?;
            if kind == 55 { 12 } else { 0 }
        }
        31 => {
            r.take(1)?;
            text(r)?;
            // Four words and a byte, then the +0xc0 colour record (four words) that
            // Init (1406acb90) creates only for action 72.
            if action == 72 { 29 } else { 13 }
        }
        32 | 44 | 67 | 77 => {
            r.take(match kind {
                32 => 0,
                44 => 5,
                _ => 4,
            })?;
            list(r, 4, false)?;
            0
        }
        33 => {
            if fg == 3394 {
                text(r)?;
            }
            0
        }
        35 => {
            r.take(4)?;
            text(r)?;
            0
        }
        // 5.63/5.43 case 37: name, count, m_growth, then count words.
        37 => {
            text(r)?;
            let n = r.u32()? as usize;
            r.take(4)?;
            n.checked_mul(4).ok_or("tile list overflow")?
        }
        48 => {
            text(r)?;
            r.take(16)?;
            let face = r.u16()?;
            let hat = r.u16()?;
            let hair = r.u16()?;
            // The look record (+0xb0) exists only for action 88 (Init 1406acb90).
            let look = action == 88;
            if look && has_look_state(&[face, hat, hair]) {
                r.take(8)?;
            }
            r.take(4)?;
            if look && hat == 12958 {
                text(r)?;
            }
            0
        }
        63 => {
            // Each command: item, u8, two words and a length-prefixed string.
            let n = r.u32()? as usize;
            if n > r.bytes.len() {
                return Err("robot command count overflow".into());
            }
            for _ in 0..n {
                r.take(13)?;
                text(r)?;
            }
            8
        }
        68 => {
            r.take(4)?;
            text(r)?;
            text(r)?;
            list(r, 4, false)?;
            0
        }
        71 => {
            r.take(16)?;
            // Storage words exist only for AUTO_ACTION_HARVEST_SUCK foregrounds.
            if action == 125 {
                r.take(10)?;
            }
            8
        }
        75 => {
            r.take(4)?;
            text(r)?;
            0
        }
        76 => {
            // PvE NPC: three forms, only for PVE_NPC foregrounds.
            if action == 133 {
                for _ in 0..3 {
                    r.take(100)?;
                    list(r, 8, false)?;
                }
            }
            0
        }
        _ => {
            return Err(format!(
                "unsupported modern tile extra {kind} at tile {index}; item {fg}, byte {}",
                start - 1
            ));
        }
    };
    r.take(tail)?;
    Ok(())
}

/// The avatar stored in a mannequin (kind 14) or portrait (kind 48).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Look {
    /// Hat, shirt, pants, shoes, face, hand, back, hair and neck.
    pub clothes: [u16; 9],
    /// m_timer: the hair dye.
    pub dye: u32,
    /// Mannequins do not store one: DrawTile sets it by item.
    pub skin: u32,
    /// m_otherData of a portrait: 0 is empty, otherwise the emotion + 1.
    pub picture: i32,
    /// m_growth of a portrait, used as its character flags; none of them are drawn yet.
    #[cfg_attr(not(test), allow(dead_code))]
    pub growth: u32,
}

impl TileExtra {
    /// 5.63 TileExtra::Serialize 1406adc70, cases 0xd and 0x2f.
    pub(crate) fn look(&self) -> Option<Look> {
        let Self::Known { kind, bytes } = self else {
            return None;
        };
        let start = text_end(bytes, 0)?;
        let id = |at: usize| Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?));
        let mut clothes = [0; 9];
        match kind {
            14 => {
                // Text, flags u8, timer, then the nine clothes.
                for (slot, cloth) in clothes.iter_mut().enumerate() {
                    *cloth = id(start + 5 + 2 * slot)?;
                }
                Some(Look { clothes, dye: word(bytes, start + 1)?, skin: 0xe6e6_e6ff, picture: 0, growth: 0 })
            }
            48 => {
                // Text, otherData, growth, timer, skin, then face, hat and hair.
                clothes[4] = id(start + 16)?;
                clothes[0] = id(start + 18)?;
                clothes[7] = id(start + 20)?;
                Some(Look {
                    clothes,
                    dye: word(bytes, start + 8)?,
                    skin: word(bytes, start + 12)?,
                    picture: word(bytes, start)? as i32,
                    growth: word(bytes, start + 4)?,
                })
            }
            _ => None,
        }
    }
    /// Length and byte order are validated before exposing any embedded item ID.
    pub fn displayed_items(&self) -> [u16; 4] {
        let mut ids = [0; 4];
        let Self::Known { kind, bytes } = self else {
            return ids;
        };
        if *kind == 47 && bytes.len() >= 7 {
            let end = bytes.len() - 1;
            ids[0] = u16::try_from(u32::from_le_bytes(bytes[end - 4..end].try_into().unwrap()))
                .unwrap_or(0);
            return ids;
        }
        if *kind == 69 && bytes.len() == 16 {
            ids[0] =
                u16::try_from(u32::from_le_bytes(bytes[8..12].try_into().unwrap())).unwrap_or(0);
            return ids;
        }
        let count = match kind {
            23 | 24 | 35 | 62 => 1,
            43 => 4,
            _ => 0,
        };
        for (slot, word) in ids.iter_mut().take(count).zip(bytes.chunks_exact(4)) {
            *slot = u16::try_from(u32::from_le_bytes(word.try_into().unwrap())).unwrap_or(0);
        }
        ids
    }
    /// Hat, shirt, pants, shoes, face, hand, back, hair and neck.
    pub fn outfit(&self) -> Option<[u16; 9]> {
        let Self::Known { kind, bytes } = self else {
            return None;
        };
        if *kind != 19 {
            return Some(self.look()?.clothes);
        }
        let mut ids = [0; 9];
        for (id, word) in ids.iter_mut().zip(bytes.get(..18)?.chunks_exact(2)) {
            *id = u16::from_le_bytes(word.try_into().unwrap());
        }
        Some(ids)
    }

    pub fn item_label(&self) -> Option<String> {
        let Self::Known { kind, bytes } = self else {
            return None;
        };
        match kind {
            14 | 36 | 37 | 47 | 48 => {
                let n = usize::from(u16::from_le_bytes(bytes.get(..2)?.try_into().ok()?));
                Some(String::from_utf8_lossy(bytes.get(2..2 + n)?).into_owned())
            }
            62 => {
                let amount = u32::from_le_bytes(bytes.get(4..8)?.try_into().ok()?);
                let limit = u32::from_le_bytes(bytes.get(10..14)?.try_into().ok()?);
                Some(format!("{amount} / {limit}"))
            }
            _ => None,
        }
    }
    pub fn vending_price(&self) -> Option<i32> {
        let Self::Known { kind: 24, bytes } = self else {
            return None;
        };
        Some(i32::from_le_bytes(bytes.get(4..8)?.try_into().ok()?))
    }
}

fn word(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}
fn put(bytes: &mut [u8], at: usize, value: u32) {
    if let Some(slot) = bytes.get_mut(at..at + 4) {
        slot.copy_from_slice(&value.to_le_bytes());
    }
}
fn text_end(bytes: &[u8], at: usize) -> Option<usize> {
    Some(at + 2 + usize::from(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?)))
}

impl TileExtra {
    /// Wire offset of m_growth (+0x74) in a Known body (5.63 TileExtra::Serialize 1406adc70).
    /// Trees and providers keep theirs in [`super::TreeGrowth`].
    pub(super) fn growth_offset(kind: u8, fg: u16, bytes: &[u8]) -> Option<usize> {
        match kind {
            9 if fg == 10656 || fg == 5318 => Some(0),
            27 | 38 | 39 | 50 | 57 => Some(0),
            26 | 28 => Some(1),
            21 => text_end(bytes, 0),
            31 => text_end(bytes, 1),
            37 => text_end(bytes, 0).map(|at| at + 4),
            55 => Some(8 + 4 * word(bytes, 4)? as usize),
            _ => None,
        }
    }

    /// m_growth of a Known body, when that kind carries one on the wire.
    pub fn known_growth(&self, fg: u16) -> Option<u32> {
        let Self::Known { kind, bytes } = self else { return None };
        word(bytes, Self::growth_offset(*kind, fg, bytes)?)
    }

    /// m_otherData of the Well of Love / Winterfest Calendar provider (second word).
    pub fn provider_other_data(&self, fg: u16) -> Option<i32> {
        match self {
            Self::Known { kind: 9, bytes } if fg == 10656 || fg == 5318 => word(bytes, 4).map(|w| w as i32),
            _ => None,
        }
    }

    /// TileExtra::FinalizeGrowth (5.63 1406abf10, the same as 5.43 140cded90) applied to the
    /// wire body for `secs` whole seconds. Skipped kinds {14,15,18,24,36,43,45,48,52,63};
    /// kinds 27/38/50 count down; Fishgotchi (61, action 109) eats; Tamagotchi (31, action 72)
    /// eats, drinks, sickens and ages; kind 55 pays its list; all others count up.
    pub fn finalize_growth(&mut self, fg: u16, action: u8, secs: u32) {
        let Self::Known { kind, bytes } = self else { return };
        let kind = *kind;
        if kind < 64 && (0x8011_2810_0104_c000u64 >> kind) & 1 != 0 {
            return;
        }
        if kind == 61 && action == 109 && bytes.len() >= 35 {
            // Fishgotchi: sick u8@4, dead u8@5, food@14, starving@18, rate@26, death@30, max u8@34.
            if bytes[5] != 0 || bytes[34] != 0 {
                return;
            }
            let (food, rate) = (word(bytes, 14).unwrap(), word(bytes, 26).unwrap());
            let need = rate.wrapping_mul(secs);
            if food < need {
                let starving = word(bytes, 18).unwrap().wrapping_add((need - food) / rate);
                put(bytes, 18, starving);
                put(bytes, 14, 0);
                if word(bytes, 30).unwrap() < starving {
                    bytes[5] = 1;
                }
            } else {
                put(bytes, 14, food - need);
            }
            return;
        }
        let Some(g) = Self::growth_offset(kind, fg, bytes) else { return };
        let Some(growth) = word(bytes, g) else { return };
        if kind == 31 && action == 72 && bytes.len() >= g + 29 {
            // flags@0; growth, otherData, ownerID (a countdown here), fruit u8, then the
            // Tamagotchi record: food, water, colour, sickTime.
            let (other, owner, fruit, food, water, sick) = (g + 4, g + 8, g + 12, g + 13, g + 17, g + 25);
            let old_flags = bytes[0];
            let mut deficit = 0;
            let f = word(bytes, food).unwrap();
            put(bytes, food, if secs < f { f - secs } else { deficit = secs - f; 0 });
            let w = word(bytes, water).unwrap();
            if secs < w {
                put(bytes, water, w - secs);
            } else {
                deficit = deficit.max(secs - w);
                put(bytes, water, 0);
            }
            let sick_time = word(bytes, sick).unwrap();
            if sick_time == 0 {
                if deficit != 0 {
                    put(bytes, sick, deficit);
                    if deficit < secs {
                        let o = word(bytes, other).unwrap().wrapping_add(secs - deficit);
                        put(bytes, other, o);
                    }
                }
            } else {
                put(bytes, sick, sick_time.wrapping_add(secs));
            }
            if word(bytes, sick).unwrap() > 86_400 {
                bytes[0] |= 1;
            }
            let left = (word(bytes, owner).unwrap() as i32).wrapping_sub(secs as i32);
            put(bytes, owner, left as u32);
            if left < 1 {
                bytes[fruit] = 0;
                put(bytes, owner, 0);
            }
            if bytes[0] & 1 != 0 && old_flags & 1 != 0 {
                bytes[fruit] = 0;
                return;
            }
            let grown = growth.wrapping_add(secs);
            put(bytes, g, grown);
            if grown > 0x1a_5e00 {
                bytes[0] |= 1;
            }
            if word(bytes, sick).unwrap() == 0 && grown >= 86_400 {
                let add = if growth < 86_400 { grown - 86_400 } else { secs };
                let o = (word(bytes, other).unwrap() as i32).wrapping_add(add as i32);
                put(bytes, other, o.min(86_400) as u32);
            }
            return;
        }
        if matches!(kind, 27 | 38 | 50) {
            put(bytes, g, growth.saturating_sub(secs));
            return;
        }
        let grown = growth.wrapping_add(secs);
        put(bytes, g, grown);
        if kind == 55 && grown != 0 {
            let other = word(bytes, 0).unwrap_or(0) as i32;
            if other > 0 {
                let n = word(bytes, 4).unwrap_or(0) as usize & !1;
                for i in (1..n).step_by(2) {
                    let at = 8 + 4 * i;
                    if let Some(v) = word(bytes, at) {
                        put(bytes, at, (v as i32).wrapping_add(other.wrapping_mul(grown as i32)) as u32);
                    }
                }
                put(bytes, g, 0);
            }
        }
    }
}
