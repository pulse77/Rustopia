//! Checked Windows ItemInfo prefix and modern v12..27 extensions.
//! Provenance: docs/research/items-recovery.md and docs/archive/5.59/modern-items-integration.md.
//! Byte strings and uninterpreted modern suffixes remain bytes.
use std::fmt;

const NAME_KEY: &[u8] = b"PBG892FXX982ABC*";
pub const MAX_DATABASE_BYTES: usize = 64 * 1024 * 1024;
pub const MAX_ITEM_COUNT: usize = 65_536;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemError(pub String);
impl fmt::Display for ItemError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for ItemError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemDatabase {
    pub version: u16,
    pub records: Vec<ItemInfo>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemInfo {
    pub id: u32,
    pub flags: u16,
    pub action: u8,
    pub material: u8,
    pub encoded_name: Vec<u8>,
    pub name: Vec<u8>,
    pub texture: Vec<u8>,
    pub texture_hash: u32,
    pub visual_effect: u8,
    pub cooking_time: u32,
    pub texture_x: u8,
    pub texture_y: u8,
    pub texture_type: u8,
    pub stripey_wallpaper: u8,
    pub collision_type: u8,
    pub break_hits: u8,
    pub reset_time: u32,
    pub clothing_type: u8,
    pub rarity: u16,
    pub max_amount: u8,
    pub extra_file: Vec<u8>,
    pub extra_file_hash: u32,
    /// GameData/ItemRenderers file name (items.dat v16), empty when the item has none.
    pub item_renderer: Vec<u8>,
    pub audio_volume: u32,
    /// Strings at Windows offsets 0x140, 0x160, 0x180, and (v5+) 0x1a0.
    pub auxiliary_strings: Vec<Vec<u8>>,
    pub seed_base: u8,
    pub seed_overlay: u8,
    pub tree_base: u8,
    pub tree_leaves: u8,
    pub seed_color: u32,
    pub seed_overlay_color: u32,
    /// Splice pair m_growInfo.m_seed[0..1]: the v1 prefix pair before v23, the v23 pair after.
    pub ingredients: [u16; 2],
    pub grow_time: u32,
    /// v7+ u32 and byte string; meanings have not been established here.
    pub extension_v7: Option<(u32, Vec<u8>)>,
    /// v8+ strings at Windows offsets 0x328 and 0x308, then an eight-byte field.
    pub extension_v8: Option<(Vec<u8>, Vec<u8>, u64)>,
    pub extension_v9: Option<[u32; 16]>,
    pub extension_v10: Option<[u32; 2]>,
    pub extension_v11: Option<Vec<u8>>,
    /// Modern v12..27 suffix, retained byte-for-byte; semantics are not inferred.
    pub modern_extensions: Vec<u8>,
    /// Modern v24 (5.62 ItemInfo +7cc): 1 makes the wearer slide, 2 prevents sliding.
    pub traction: u8,
    /// Modern v26 (5.62 ItemInfo +7d0): wearing the item allows climbing.
    pub climbing: bool,
    /// Atlas cells the tile steps through every `audio_volume` ms while on, and while off.
    pub on_frames: Vec<[u32; 2]>,
    pub off_frames: Vec<[u32; 2]>,
    /// Modern v19 (5.62 ItemInfo +6f0, +6f4): cells to add for the tile's second look.
    pub second_look: u32,
    /// Modern v20 (5.63 ItemInfo +0x78): `eAvatarParts` bits of the wearer that are not drawn.
    pub hides_parts: u8,
}

/// m_RandomSpriteReplacement (items.dat v19; 5.63 ItemInfo +0x6f0/+0x6f4/+0x6f8).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RandomSpriteReplacement {
    pub should_replace: bool,
    pub pos_mod: i32,
    pub chance: f32,
}

/// The modern v12..27 fields, named after the 5.43 ItemInfo::Serialize (140ca4c60) and checked
/// against 5.63 ItemInfo::Serialize 140674440. Decoded on demand from `modern_extensions`, whose
/// blocks are prefix-cumulative, so a shorter (older) suffix simply leaves later fields default.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ModernItemFields {
    /// v12: m_numExtraSlots and m_extraSlots[9].
    pub num_extra_slots: u32,
    pub extra_slots: [u8; 9],
    /// v13 m_lightsourceRange, v14 m_originalVersionItemID.
    pub lightsource_range: i32,
    pub original_version_item_id: i32,
    /// v15 chairInfo: isChair, playerPosOffset, armSpritePos, armSpriteOffset, armSpritePath.
    pub is_chair: bool,
    pub chair_offsets: [[i32; 2]; 3],
    pub arm_sprite_path: Vec<u8>,
    /// v16 configName (ItemRenderers XML), v17 otherPlayerHitParticle, v18 configFileChecksum.
    pub config_name: Vec<u8>,
    pub other_player_hit_particle: i32,
    pub config_file_checksum: u32,
    pub random_sprite: RandomSpriteReplacement,
    /// v20 m_hideAvatarPartsFlag, v21 IsTransform, v22 m_description.
    pub hide_avatar_parts: u8,
    pub is_transform: bool,
    pub description: Vec<u8>,
    /// v23 splice pair m_growInfo.m_seed[0..1].
    pub splice: Option<[u16; 2]>,
    /// v24 mSlipType (+0x7cc).
    pub slip_type: u8,
    /// v25 string (+0x7a8) and u32 (+0x7c8), v27 string (+0x7d8): unnamed in 5.43 (newer fields).
    pub v25_text: Vec<u8>,
    pub v25_value: u32,
    /// v26 byte (+0x7d0): climbing.
    pub climbing: bool,
    pub v27_text: Vec<u8>,
}

impl ItemInfo {
    /// Decode the retained modern suffix into named fields (see ModernItemFields).
    pub fn modern_fields(&self) -> ModernItemFields {
        let mut f = ModernItemFields::default();
        let mut r = Reader { bytes: &self.modern_extensions, pos: 0 };
        let _ = (|| -> Result<(), ItemError> {
            let more = |r: &Reader| r.pos < r.bytes.len();
            if !more(&r) { return Ok(()); }
            f.num_extra_slots = r.u32()?;
            f.extra_slots.copy_from_slice(r.take(9)?);
            if !more(&r) { return Ok(()); }
            f.lightsource_range = r.u32()? as i32;
            if !more(&r) { return Ok(()); }
            f.original_version_item_id = r.u32()? as i32;
            if !more(&r) { return Ok(()); }
            f.is_chair = r.u8()? != 0;
            for pair in &mut f.chair_offsets {
                *pair = [r.u32()? as i32, r.u32()? as i32];
            }
            f.arm_sprite_path = r.string()?;
            if !more(&r) { return Ok(()); }
            f.config_name = r.string()?;
            if !more(&r) { return Ok(()); }
            f.other_player_hit_particle = r.u32()? as i32;
            if !more(&r) { return Ok(()); }
            f.config_file_checksum = r.u32()?;
            if !more(&r) { return Ok(()); }
            f.random_sprite = RandomSpriteReplacement {
                should_replace: r.u8()? != 0,
                pos_mod: r.u32()? as i32,
                chance: f32::from_bits(r.u32()?),
            };
            if !more(&r) { return Ok(()); }
            f.hide_avatar_parts = r.u8()?;
            if !more(&r) { return Ok(()); }
            f.is_transform = r.u8()? != 0;
            if !more(&r) { return Ok(()); }
            f.description = r.string()?;
            if !more(&r) { return Ok(()); }
            f.splice = Some([r.u16()?, r.u16()?]);
            if !more(&r) { return Ok(()); }
            f.slip_type = r.u8()?;
            if !more(&r) { return Ok(()); }
            f.v25_text = r.string()?;
            f.v25_value = r.u32()?;
            if !more(&r) { return Ok(()); }
            f.climbing = r.u8()? != 0;
            if !more(&r) { return Ok(()); }
            f.v27_text = r.string()?;
            Ok(())
        })();
        f
    }
}

/// Windows 5.62 140a65967 and 140a66cf0: "column,row|" cells. Bit 0 of the flags enables the
/// "on" list, bit 5 the "off" list, and bit 1 plays either one back and forth.
fn frame_list(cells: &[u8], reverse: bool) -> Vec<[u32; 2]> {
    let number = |text: &[u8]| {
        text.iter().take_while(|c| c.is_ascii_digit()).fold(0u32, |n, c| n.saturating_mul(10).saturating_add(u32::from(c - b'0')))
    };
    let mut parts: Vec<&[u8]> = cells.split(|&c| c == b'|').collect();
    // Native drops what follows the last separator.
    parts.pop();
    let mut frames: Vec<_> = parts
        .iter()
        .filter_map(|part| part.iter().position(|&c| c == b',').map(|at| [number(&part[..at]), number(&part[at + 1..])]))
        .collect();
    if reverse && frames.len() > 1 {
        frames.extend_from_within(..frames.len() - 1);
        let turn = frames.len().div_ceil(2);
        frames[turn..].reverse();
    }
    frames
}

impl ItemDatabase {
    /// Parse the recovered Windows v1..11 prefix and modern v12..26 suffix.
    /// Modern gates follow the supplied server's items/modern.hpp decoder (MIT grow-items provenance).
    pub fn parse_network(bytes: &[u8]) -> Result<Self, ItemError> {
        Self::parse_for_profile(bytes, crate::protocol::ProtocolVersion::Legacy2994)
    }

    /// Validate a disk catalog independently of the selected network protocol.
    pub fn parse_offline(bytes: &[u8]) -> Result<Self, ItemError> {
        Self::parse(bytes, 27)
    }

    /// Modern cache27 boundaries are verified across all 16,434 sequential records
    /// and exact EOF. The v27 length-prefixed bytes remain semantically opaque.
    pub fn parse_for_profile(
        bytes: &[u8],
        profile: crate::protocol::ProtocolVersion,
    ) -> Result<Self, ItemError> {
        match profile {
            crate::protocol::ProtocolVersion::Legacy2994 => Self::parse(bytes, 26),
            crate::protocol::ProtocolVersion::Modern562 => Self::parse_offline(bytes),
        }
    }

    fn parse(bytes: &[u8], maximum: u16) -> Result<Self, ItemError> {
        if bytes.len() > MAX_DATABASE_BYTES {
            return Err(ItemError(
                "item database exceeds 64 MiB safety limit".into(),
            ));
        }
        let mut r = Reader { bytes, pos: 0 };
        let version = r.u16()?;
        if !(1..=maximum).contains(&version) {
            return Err(ItemError(format!(
                "unsupported item version {version}; supported range is 1..={maximum}"
            )));
        }
        let count = r.u32()? as usize;
        // 65 bytes is the empty-string minimum network record. Check before allocation.
        if count == 0 || count > MAX_ITEM_COUNT || count > (bytes.len() - r.pos) / 65 {
            return Err(ItemError(format!(
                "invalid item count {count} for {} bytes",
                bytes.len()
            )));
        }
        let mut records = Vec::with_capacity(count);
        for expected in 0..count {
            let start = r.pos;
            let id = r.u32()?;
            if id != expected as u32 {
                return Err(ItemError(format!(
                    "item at byte {start} has ID {id}; expected {expected}"
                )));
            }
            let flags = r.u16()?;
            let action = r.u8()?;
            let material = r.u8()?;
            let encoded_name = r.string()?;
            let name = if version >= 3 {
                encoded_name
                    .iter()
                    .enumerate()
                    .map(|(i, b)| b ^ NAME_KEY[(id as usize + i) % NAME_KEY.len()])
                    .collect()
            } else {
                encoded_name.clone()
            };
            let texture = r.string()?;
            let texture_hash = r.u32()?;
            let visual_effect = r.u8()?;
            let cooking_time = r.u32()?;
            let texture_x = r.u8()?;
            let texture_y = r.u8()?;
            let texture_type = r.u8()?;
            let stripey_wallpaper = r.u8()?;
            let collision_type = r.u8()?;
            let break_hits = r.u8()?;
            let reset_time = r.u32()?;
            let clothing_type = r.u8()?;
            let rarity = r.u16()?;
            let max_amount = r.u8()?;
            let extra_file = r.string()?;
            let extra_file_hash = r.u32()?;
            let audio_volume = r.u32()?;
            let mut auxiliary_strings = Vec::new();
            if version >= 4 {
                for _ in 0..3 {
                    auxiliary_strings.push(r.string()?);
                }
                if version >= 5 {
                    auxiliary_strings.push(r.string()?);
                }
            }
            let seed_base = r.u8()?;
            let seed_overlay = r.u8()?;
            let tree_base = r.u8()?;
            let tree_leaves = r.u8()?;
            let seed_color = r.u32()?;
            let seed_overlay_color = r.u32()?;
            let ingredients = [r.u16()?, r.u16()?];
            let grow_time = r.u32()?;
            let extension_v7 = if version >= 7 {
                Some((r.u32()?, r.string()?))
            } else {
                None
            };
            let extension_v8 = if version >= 8 {
                Some((r.string()?, r.string()?, r.u64()?))
            } else {
                None
            };
            let extension_v9 = if version >= 9 {
                let mut fields = [0; 16];
                for value in &mut fields {
                    *value = r.u32()?;
                }
                Some(fields)
            } else {
                None
            };
            let extension_v10 = if version >= 10 {
                Some([r.u32()?, r.u32()?])
            } else {
                None
            };
            let extension_v11 = if version >= 11 {
                Some(r.string()?)
            } else {
                None
            };
            let modern_start = r.pos;
            if version >= 12 {
                r.take(13)?;
            }
            if version >= 13 {
                r.take(4)?;
            }
            if version >= 14 {
                r.take(4)?;
            }
            if version >= 15 {
                r.take(25)?;
                r.string()?;
            }
            // items.dat v16: the GameData/ItemRenderers XML file (e.g. "AngelicCirclet.xml"),
            // empty when the item has none. Verified on the installed 5.63 v27 catalog.
            let item_renderer = if version >= 16 { r.string()? } else { Vec::new() };
            if version >= 17 {
                r.take(4)?;
            }
            if version >= 18 {
                r.take(4)?;
            }
            let mut second_look = 0;
            if version >= 19 {
                let enabled = r.u8()? != 0;
                let cells = r.u32()?;
                r.take(4)?;
                second_look = if enabled { cells } else { 0 };
            }
            // v20 m_hideAvatarPartsFlag (+0x78) and v21 IsTransform (+0x725) are one byte each
            // (5.63 ItemInfo::Serialize 140674440; 5.43 140ca4c60). A v20 catalog has only the first.
            let hides_parts = if version >= 20 { r.u8()? } else { 0 };
            if version >= 21 {
                r.u8()?;
            }
            if version >= 22 {
                r.string()?;
            }
            // v23 replaces the prefix pair: m_growInfo.m_seed[0..1] (+0xd0/+0xd2), the splice
            // ingredients. 5.43 skips the prefix pair once the catalog is v23 or newer.
            let mut ingredients = ingredients;
            if version >= 23 {
                ingredients = [r.u16()?, r.u16()?];
            }
            let traction = if version >= 24 { r.u8()? } else { 0 };
            if version >= 25 {
                r.string()?;
                r.take(4)?;
            }
            let climbing = version >= 26 && r.u8()? != 0;
            if version >= 27 {
                r.string()?;
            }
            let modern_extensions = bytes[modern_start..r.pos].to_vec();
            let (frame_flags, on) = extension_v7.as_ref().map_or((0, &[][..]), |(flags, on)| (*flags, on.as_slice()));
            let off = extension_v8.as_ref().map_or(&[][..], |(_, off, _)| off.as_slice());
            let frames = |bit: u32, cells| {
                if frame_flags & bit != 0 { frame_list(cells, frame_flags & 2 != 0) } else { Vec::new() }
            };
            let (on_frames, off_frames) = (frames(1, on), frames(0x20, off));
            records.push(ItemInfo {
                id,
                flags,
                action,
                material,
                encoded_name,
                name,
                texture,
                texture_hash,
                visual_effect,
                cooking_time,
                texture_x,
                texture_y,
                texture_type,
                stripey_wallpaper,
                collision_type,
                break_hits,
                reset_time,
                clothing_type,
                rarity,
                max_amount,
                extra_file,
                extra_file_hash,
                item_renderer,
                audio_volume,
                auxiliary_strings,
                seed_base,
                seed_overlay,
                tree_base,
                tree_leaves,
                seed_color,
                seed_overlay_color,
                ingredients,
                grow_time,
                extension_v7,
                extension_v8,
                extension_v9,
                extension_v10,
                extension_v11,
                modern_extensions,
                traction,
                climbing,
                on_frames,
                off_frames,
                second_look,
                hides_parts,
            });
        }
        if r.pos != bytes.len() {
            return Err(ItemError(format!(
                "{} trailing bytes after item records at byte {}",
                bytes.len() - r.pos,
                r.pos
            )));
        }
        Ok(Self { version, records })
    }
}

/// Windows HashString/FUN_14008c084 over the exact encoded database bytes.
pub fn hash(bytes: &[u8]) -> u32 {
    bytes.iter().fold(0x5555_5555u32, |value, byte| {
        value.rotate_left(5).wrapping_add(u32::from(*byte))
    })
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}
impl Reader<'_> {
    fn take(&mut self, size: usize) -> Result<&[u8], ItemError> {
        let end = self
            .pos
            .checked_add(size)
            .filter(|end| *end <= self.bytes.len())
            .ok_or_else(|| {
                ItemError(format!(
                    "truncated item database at byte {} (need {size} bytes)",
                    self.pos
                ))
            })?;
        let value = &self.bytes[self.pos..end];
        self.pos = end;
        Ok(value)
    }
    fn u8(&mut self) -> Result<u8, ItemError> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, ItemError> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn u32(&mut self) -> Result<u32, ItemError> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn u64(&mut self) -> Result<u64, ItemError> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn string(&mut self) -> Result<Vec<u8>, ItemError> {
        let size = self.u16()? as usize;
        Ok(self.take(size)?.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn string(out: &mut Vec<u8>, value: &[u8]) {
        out.extend_from_slice(&(value.len() as u16).to_le_bytes());
        out.extend_from_slice(value);
    }
    pub(super) fn fixture(version: u16) -> Vec<u8> {
        let mut out = version.to_le_bytes().to_vec();
        out.extend_from_slice(&2u32.to_le_bytes());
        for id in 0u32..2 {
            out.extend_from_slice(&id.to_le_bytes());
            out.extend_from_slice(&[0x34, 0x12, 2, 3]);
            let name = [b'A', 0, 0xff, b'Z'];
            let encoded: Vec<u8> = name
                .iter()
                .enumerate()
                .map(|(i, b)| {
                    if version >= 3 {
                        b ^ NAME_KEY[(id as usize + i) % NAME_KEY.len()]
                    } else {
                        *b
                    }
                })
                .collect();
            string(&mut out, &encoded);
            string(&mut out, b"tiles.rttex");
            out.extend_from_slice(&[0; 23]);
            string(&mut out, b"");
            out.extend_from_slice(&[0; 8]);
            if version >= 4 {
                for _ in 0..3 {
                    string(&mut out, b"aux");
                }
            }
            if version >= 5 {
                string(&mut out, b"fourth");
            }
            out.extend_from_slice(&[1, 2, 3, 4]);
            out.extend_from_slice(&0x12345678u32.to_le_bytes());
            out.extend_from_slice(&0x89abcdefu32.to_le_bytes());
            out.extend_from_slice(&[5, 0, 6, 0]);
            out.extend_from_slice(&600u32.to_le_bytes());
            if version >= 7 {
                out.extend_from_slice(&7u32.to_le_bytes());
                string(&mut out, b"v7");
            }
            if version >= 8 {
                string(&mut out, b"v8-first");
                string(&mut out, b"v8-second");
                out.extend_from_slice(&8u64.to_le_bytes());
            }
            if version >= 9 {
                for i in 0..16u32 {
                    out.extend_from_slice(&i.to_le_bytes());
                }
            }
            if version >= 10 {
                out.extend_from_slice(&[10, 0, 0, 0, 11, 0, 0, 0]);
            }
            if version >= 11 {
                string(&mut out, b"v11");
            }
            for (gate, n) in [(12, 13), (13, 4), (14, 4), (15, 25)] {
                if version >= gate {
                    out.extend(vec![gate as u8; n]);
                }
            }
            if version >= 15 {
                string(&mut out, b"v15");
            }
            if version >= 16 {
                string(&mut out, b"v16");
            }
            for (gate, n) in [(17, 4), (18, 4), (19, 9), (20, 1), (21, 1)] {
                if version >= gate {
                    out.extend(vec![gate as u8; n]);
                }
            }
            if version >= 22 {
                string(&mut out, b"v22");
            }
            if version >= 23 {
                out.extend([23; 4]);
            }
            if version >= 24 {
                out.push(24);
            }
            if version >= 25 {
                string(&mut out, b"v25");
                out.extend([25; 4]);
            }
            if version >= 26 {
                out.push(26);
            }
        }
        out
    }
    #[test]
    fn all_recovered_network_version_gates_and_byte_names() {
        for version in 1..=11 {
            let parsed = ItemDatabase::parse_network(&fixture(version)).unwrap();
            assert_eq!(parsed.version, version);
            let item = &parsed.records[1];
            assert_eq!(item.id, 1);
            assert_eq!(item.flags, 0x1234);
            assert_eq!(item.name, [b'A', 0, 0xff, b'Z']);
            assert_eq!(item.seed_color, 0x12345678);
            assert_eq!(item.ingredients, [5, 6]);
            assert_eq!(item.grow_time, 600);
            assert_eq!(item.extension_v7.is_some(), version >= 7);
            assert_eq!(item.extension_v8.is_some(), version >= 8);
            assert_eq!(item.extension_v9.is_some(), version >= 9);
            assert_eq!(item.extension_v10.is_some(), version >= 10);
            assert_eq!(item.extension_v11.is_some(), version >= 11);
            if version >= 8 {
                assert_eq!(item.extension_v8.as_ref().unwrap().0, b"v8-first");
            }
        }
    }
    #[test]
    fn frame_lists_follow_the_native_split_and_play_back_and_forth() {
        assert_eq!(frame_list(b"8,14|9,14|", false), [[8, 14], [9, 14]]);
        // What follows the last separator is dropped; atoi stops at the first other character.
        assert_eq!(frame_list(b"8,9)|9,9|10", false), [[8, 9], [9, 9]]);
        assert_eq!(frame_list(b"1,0|2,0|3,0|", true), [[1, 0], [2, 0], [3, 0], [2, 0], [1, 0]]);
        assert!(frame_list(b"", true).is_empty());
    }
    #[test]
    fn rejects_every_truncated_prefix_trailing_bytes_and_invalid_ids() {
        for version in [3, 6, 11] {
            let bytes = fixture(version);
            for end in 0..bytes.len() {
                assert!(
                    ItemDatabase::parse_network(&bytes[..end]).is_err(),
                    "accepted v{version} truncation {end}"
                );
            }
            let mut tail = bytes.clone();
            tail.push(0);
            assert!(ItemDatabase::parse_network(&tail).is_err());
            let mut wrong = bytes;
            wrong[6] = 1;
            assert!(ItemDatabase::parse_network(&wrong).is_err());
        }
    }
    #[test]
    fn rejects_unsupported_versions_and_allocation_counts() {
        for version in [0, 27, u16::MAX] {
            assert!(ItemDatabase::parse_network(&fixture(version)).is_err());
        }
        let mut bytes = fixture(3);
        bytes[2..6].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(ItemDatabase::parse_network(&bytes).is_err());
        bytes[2..6].copy_from_slice(&0u32.to_le_bytes());
        assert!(ItemDatabase::parse_network(&bytes).is_err());
    }
    #[test]
    fn native_hash_vectors() {
        assert_eq!(hash(b""), 0x55555555);
        assert_eq!(hash(&[0]), 0xaaaaaaaa);
        assert_eq!(hash(&[0xff]), 0xaaaaaba9);
        assert_eq!(hash(b"abc"), 0xaaac3b4d);
    }
    #[test]
    fn modern_suffix_boundaries_and_supplied_catalog() {
        for version in 12..=26 {
            let bytes = fixture(version);
            let db = ItemDatabase::parse_network(&bytes).unwrap();
            assert_eq!(db.records[1].name, [b'A', 0, 0xff, b'Z']);
            assert!(!db.records[1].modern_extensions.is_empty());
            for end in bytes.len() - 8..bytes.len() {
                assert!(ItemDatabase::parse_network(&bytes[..end]).is_err());
            }
        }
        let path = std::path::Path::new("../gameFiles/Growtopia v2-994/items.dat");
        if path.exists() {
            let db = ItemDatabase::parse_network(&std::fs::read(path).unwrap()).unwrap();
            assert_eq!(db.version, 26);
            assert_eq!(db.records.len(), 16434);
            assert_eq!(db.records[2].name, b"Dirt");
            assert_eq!(db.records[250].texture, b"player_feet.rttex");
        }
    }
}

#[cfg(test)]
mod modern_field_tests {
    use super::*;

    #[test]
    fn v19_to_v26_fields_are_named_and_v20_reads_one_byte() {
        for version in 12..=26u16 {
            let db = ItemDatabase::parse_network(&tests::fixture(version)).unwrap();
            let item = &db.records[1];
            let f = item.modern_fields();
            assert_eq!(f.num_extra_slots, 0x0c0c_0c0c);
            assert_eq!(f.config_name.is_empty(), version < 16);
            assert_eq!(f.random_sprite.should_replace, version >= 19, "v{version}");
            if version >= 19 {
                assert_eq!(f.random_sprite.pos_mod, 0x1313_1313);
                assert_eq!(item.second_look, 0x1313_1313);
            }
            assert_eq!(f.hide_avatar_parts, if version >= 20 { 20 } else { 0 });
            assert_eq!(f.is_transform, version >= 21);
            assert_eq!(f.description, if version >= 22 { &b"v22"[..] } else { &b""[..] });
            // v23 supplies the splice pair; older catalogs keep the prefix pair.
            let expected = if version >= 23 { [0x1717, 0x1717] } else { [5, 6] };
            assert_eq!(item.ingredients, expected, "v{version}");
            assert_eq!(f.splice, (version >= 23).then_some([0x1717, 0x1717]));
            assert_eq!(f.slip_type, if version >= 24 { 24 } else { 0 });
            assert_eq!(f.slip_type, item.traction);
            assert_eq!(f.v25_text, if version >= 25 { &b"v25"[..] } else { &b""[..] });
            assert_eq!(f.climbing, item.climbing);
        }
    }

    /// The installed 5.63 catalog (%LOCALAPPDATA%\Growtopia\cache\items.dat) is the metadata
    /// authority. Read in place; skipped when absent. Every record's named fields must line up
    /// with the fields the parser already extracts.
    #[test]
    fn installed_catalog_named_fields_line_up() {
        let Some(root) = std::env::var_os("LOCALAPPDATA") else { return };
        let path = std::path::Path::new(&root).join("Growtopia/cache/items.dat");
        let Ok(bytes) = std::fs::read(&path) else { return };
        let db = ItemDatabase::parse_offline(&bytes).unwrap();
        assert!(db.version >= 23, "installed catalog v{}", db.version);
        let (mut replace, mut transform, mut hide) = (0, 0, 0);
        for item in &db.records {
            let f = item.modern_fields();
            assert_eq!(f.config_name, item.item_renderer, "item {}", item.id);
            assert_eq!(f.splice, Some(item.ingredients), "item {}", item.id);
            assert_eq!(f.slip_type, item.traction, "item {}", item.id);
            assert_eq!(f.climbing, item.climbing, "item {}", item.id);
            let shown = if f.random_sprite.should_replace { f.random_sprite.pos_mod as u32 } else { 0 };
            assert_eq!(shown, item.second_look, "item {}", item.id);
            replace += usize::from(f.random_sprite.should_replace);
            transform += usize::from(f.is_transform);
            assert_eq!(f.hide_avatar_parts, item.hides_parts, "item {}", item.id);
            hide += usize::from(f.hide_avatar_parts != 0);
        }
        println!(
            "v{} {} items: {replace} random sprite, {transform} IsTransform, {hide} hide-avatar-parts",
            db.version,
            db.records.len()
        );
    }
}

#[cfg(test)]
#[path = "modern559_item_tests.rs"]
mod modern559_item_tests;

#[cfg(test)]
mod item_renderer_tests {
    /// The installed 5.63 catalog names its ItemRenderers XML in the v16 string.
    #[test]
    #[ignore]
    fn installed_catalog_names_item_renderers() {
        let Some(root) = std::env::var_os("LOCALAPPDATA") else { return };
        let root = std::path::Path::new(&root).join("Growtopia");
        let Ok(bytes) = std::fs::read(root.join("cache/items.dat")) else { return };
        let db = super::ItemDatabase::parse_offline(&bytes).unwrap();
        let named: Vec<_> = db.records.iter().filter(|r| !r.item_renderer.is_empty()).collect();
        assert!(named.iter().any(|r| r.item_renderer == b"AngelicCirclet.xml"));
        let missing = named
            .iter()
            .filter(|r| {
                !root
                    .join("GameData/ItemRenderers")
                    .join(String::from_utf8_lossy(&r.item_renderer).as_ref())
                    .is_file()
            })
            .count();
        println!("{} items name a renderer, {missing} files missing", named.len());
    }
}
