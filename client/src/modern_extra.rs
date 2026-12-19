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
        37 => {
            text(r)?;
            list(r, 4, false)?;
            4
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

impl TileExtra {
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
        let start = match kind {
            14 => 7 + usize::from(u16::from_le_bytes(bytes.get(..2)?.try_into().ok()?)),
            19 => 0,
            _ => return None,
        };
        let mut ids = [0; 9];
        for (id, word) in ids
            .iter_mut()
            .zip(bytes.get(start..start + 18)?.chunks_exact(2))
        {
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
