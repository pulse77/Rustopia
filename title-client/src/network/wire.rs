//! Windows 2.994 application envelope and VariantList reader.
//! Provenance: 14028582c, 140099300, 1401a66b8; docs/evidence/server-connection.
pub const MAX_PACKET: usize = 16 * 1024 * 1024; // Rewrite resource limit, not a recovered constant.

fn u32_at(bytes: &[u8], offset: usize) -> Result<u32, String> {
    let value = bytes.get(offset..offset + 4).ok_or("truncated integer")?;
    Ok(u32::from_le_bytes(value.try_into().unwrap()))
}

#[derive(Debug, PartialEq)]
pub enum Message<'a> {
    Hello,
    Text(&'a [u8]),
    Update(Update<'a>),
    Unknown(u32),
}

#[derive(Debug, PartialEq)]
pub struct Update<'a> {
    pub subtype: u8,
    pub net_id: i32,
    pub delay: i32,
    pub extension: &'a [u8],
    pub payload: &'a [u8],
}

pub fn decode(bytes: &[u8]) -> Result<Message<'_>, String> {
    if bytes.len() > MAX_PACKET {
        return Err("application packet exceeds limit".into());
    }
    Ok(match u32_at(bytes, 0)? {
        1 => Message::Hello,
        3 => Message::Text(&bytes[4..]),
        4 => {
            if bytes.len() < 60 {
                return Err("truncated 56-byte update header".into());
            }
            let length = if u32_at(bytes, 16)? & 8 != 0 {
                u32_at(bytes, 56)? as usize
            } else {
                0
            };
            let extension = bytes
                .get(60..60 + length)
                .ok_or("truncated update extension")?;
            Message::Update(Update {
                subtype: bytes[4],
                net_id: u32_at(bytes, 8)? as i32,
                delay: u32_at(bytes, 24)? as i32,
                extension,
                payload: &bytes[4..60],
            })
        }
        other => Message::Unknown(other),
    })
}

pub fn text_packet(kind: u32, text: &str) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(text.len() + 5);
    bytes.extend(kind.to_le_bytes());
    bytes.extend(text.as_bytes());
    // Native sender allocates one unwritten trailer byte. Deterministic sanitization.
    bytes.push(0);
    bytes
}

#[derive(Debug, Clone, PartialEq)]
pub enum Variant {
    Float(f32),
    String(Vec<u8>),
    Vec2([f32; 2]),
    Vec3([f32; 3]),
    UInt(u32),
    Rect([f32; 4]),
    Int(i32),
}

struct Reader<'a> {
    bytes: &'a [u8],
    position: usize,
}
impl<'a> Reader<'a> {
    fn take(&mut self, length: usize) -> Result<&'a [u8], String> {
        let end = self.position.checked_add(length).ok_or("length overflow")?;
        let value = self
            .bytes
            .get(self.position..end)
            .ok_or("truncated variant")?;
        self.position = end;
        Ok(value)
    }
    fn byte(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }
    fn uint(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn float(&mut self) -> Result<f32, String> {
        Ok(f32::from_bits(self.uint()?))
    }
}

pub fn variants(bytes: &[u8]) -> Result<[Option<Variant>; 6], String> {
    // Cap retained callback data independently of future item/world packet payloads.
    if bytes.len() > 64 * 1024 {
        return Err("variant payload exceeds 64 KiB limit".into());
    }
    let mut r = Reader { bytes, position: 0 };
    let count = r.byte()?;
    if count > 6 {
        return Err("variant count exceeds six slots".into());
    }
    let mut slots = std::array::from_fn(|_| None);
    for _ in 0..count {
        let index = r.byte()? as usize;
        if index >= 6 || slots[index].is_some() {
            return Err("invalid or duplicate variant slot".into());
        }
        let value = match r.byte()? {
            1 => Variant::Float(r.float()?),
            2 => {
                let length = r.uint()? as usize;
                Variant::String(r.take(length)?.to_vec())
            }
            3 => Variant::Vec2([r.float()?, r.float()?]),
            4 => Variant::Vec3([r.float()?, r.float()?, r.float()?]),
            5 => Variant::UInt(r.uint()?),
            8 => Variant::Rect([r.float()?, r.float()?, r.float()?, r.float()?]),
            9 => Variant::Int(r.uint()? as i32),
            _ => return Err("unknown variant type".into()),
        };
        slots[index] = Some(value);
    }
    // Native decoder returns consumed length and does not require exact framing.
    Ok(slots)
}

pub fn field<'a>(text: &'a [u8], key: &[u8]) -> Option<&'a [u8]> {
    let text = text.split(|b| *b == 0).next()?;
    text.split(|b| *b == b'\n').find_map(|line| {
        let split = line.iter().position(|b| *b == b'|')?;
        (&line[..split] == key).then_some(&line[split + 1..])
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn framing_matches_windows_minimum_length_rules() {
        for length in 0..4 {
            assert!(decode(&vec![0; length]).is_err());
        }
        let mut b = vec![0; 60];
        b[0] = 4;
        b[56..60].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(matches!(
            decode(&b),
            Ok(Message::Update(Update { extension: [], .. }))
        ));
        b[16] = 8;
        assert!(decode(&b).is_err());
        b[56..60].copy_from_slice(&2u32.to_le_bytes());
        b.extend([11, 12, 99]);
        assert!(matches!(
            decode(&b),
            Ok(Message::Update(Update {
                extension: [11, 12],
                ..
            }))
        ));
        for length in 4..60 {
            assert!(decode(&b[..length]).is_err());
        }
    }
    #[test]
    fn variants_use_slot_indices_and_bound_lengths() {
        assert!(variants(&vec![0; 64 * 1024 + 1]).is_err());
        // Sparse slot 5 is valid even though only one value is serialized.
        assert_eq!(
            variants(&[1, 5, 9, 255, 255, 255, 255]).unwrap()[5],
            Some(Variant::Int(-1))
        );
        for bad in [
            &[7][..],
            &[1, 6, 5],
            &[2, 0, 5, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0],
            &[1, 0, 2, 255, 255, 255, 255],
            &[1, 0, 7],
        ] {
            assert!(variants(bad).is_err());
        }
    }
    #[test]
    fn text_framing_and_fields() {
        assert_eq!(
            text_packet(2, "action|quit\n"),
            b"\x02\0\0\0action|quit\n\0"
        );
        assert_eq!(
            field(b"action|log\nmsg|a|b\n\0garbage", b"msg"),
            Some(&b"a|b"[..])
        );
    }
}
