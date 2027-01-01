// SPDX-License-Identifier: MIT
//! Tile component bodies (world version 21+): nlohmann::json written as CBOR after a u32
//! length. 5.43 TileExtraDataFactory::CreateData (140c3d5e0) picks the class by item;
//! 5.63 calls its factory from Tile::Set (1405ee2d0). The bytes stay in `Tile::component`;
//! this module decodes them on demand and names the keys each 5.43 class reads.
use super::Tile;

/// A decoded CBOR data item. Tags are dropped, keeping their content.
#[derive(Debug, Clone, PartialEq)]
pub enum Cbor {
    Unsigned(u64),
    Negative(i128),
    Bytes(Vec<u8>),
    Text(String),
    Array(Vec<Cbor>),
    Map(Vec<(Cbor, Cbor)>),
    Bool(bool),
    Null,
    Float(f64),
}

impl Cbor {
    /// Decode exactly one item that fills `bytes`.
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        let mut pos = 0;
        let value = item(bytes, &mut pos, 0)?;
        if pos != bytes.len() {
            return Err(format!("{} trailing component bytes", bytes.len() - pos));
        }
        Ok(value)
    }
    /// Map lookup by text key.
    pub fn get(&self, key: &str) -> Option<&Cbor> {
        let Self::Map(entries) = self else { return None };
        entries.iter().find(|(k, _)| matches!(k, Cbor::Text(t) if t == key)).map(|(_, v)| v)
    }
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Unsigned(v) => i64::try_from(*v).ok(),
            Self::Negative(v) => i64::try_from(*v).ok(),
            Self::Float(v) => Some(*v as i64),
            Self::Bool(v) => Some(i64::from(*v)),
            _ => None,
        }
    }
    pub fn item(&self, index: usize) -> Option<&Cbor> {
        let Self::Array(items) = self else { return None };
        items.get(index)
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Float(v) => Some(*v),
            other => other.as_i64().map(|v| v as f64),
        }
    }
}

const MAX_DEPTH: usize = 32;

fn take<'a>(bytes: &'a [u8], pos: &mut usize, n: usize) -> Result<&'a [u8], String> {
    let end = pos.checked_add(n).filter(|end| *end <= bytes.len()).ok_or("truncated component")?;
    let out = &bytes[*pos..end];
    *pos = end;
    Ok(out)
}

fn argument(bytes: &[u8], pos: &mut usize, info: u8) -> Result<Option<u64>, String> {
    Ok(Some(match info {
        0..=23 => u64::from(info),
        24 => u64::from(take(bytes, pos, 1)?[0]),
        25 => u64::from(u16::from_be_bytes(take(bytes, pos, 2)?.try_into().unwrap())),
        26 => u64::from(u32::from_be_bytes(take(bytes, pos, 4)?.try_into().unwrap())),
        27 => u64::from_be_bytes(take(bytes, pos, 8)?.try_into().unwrap()),
        31 => return Ok(None),
        _ => return Err(format!("reserved CBOR argument {info}")),
    }))
}

fn half(bits: u16) -> f64 {
    let exp = (bits >> 10) & 0x1f;
    let mant = f64::from(bits & 0x3ff);
    let value = match exp {
        0 => mant * 2f64.powi(-24),
        31 => if mant == 0. { f64::INFINITY } else { f64::NAN },
        _ => (mant + 1024.) * 2f64.powi(i32::from(exp) - 25),
    };
    if bits & 0x8000 != 0 { -value } else { value }
}

fn item(bytes: &[u8], pos: &mut usize, depth: usize) -> Result<Cbor, String> {
    if depth > MAX_DEPTH {
        return Err("component nesting too deep".into());
    }
    let head = take(bytes, pos, 1)?[0];
    let (major, info) = (head >> 5, head & 0x1f);
    if major == 7 {
        return Ok(match info {
            20 => Cbor::Bool(false),
            21 => Cbor::Bool(true),
            22 | 23 => Cbor::Null,
            25 => Cbor::Float(half(u16::from_be_bytes(take(bytes, pos, 2)?.try_into().unwrap()))),
            26 => Cbor::Float(f64::from(f32::from_be_bytes(take(bytes, pos, 4)?.try_into().unwrap()))),
            27 => Cbor::Float(f64::from_be_bytes(take(bytes, pos, 8)?.try_into().unwrap())),
            _ => return Err(format!("unsupported CBOR simple value {info}")),
        });
    }
    let arg = argument(bytes, pos, info)?;
    let limit = |n: u64| -> Result<usize, String> {
        usize::try_from(n).ok().filter(|n| *n <= bytes.len()).ok_or_else(|| "component length overflow".to_string())
    };
    Ok(match (major, arg) {
        (0, Some(v)) => Cbor::Unsigned(v),
        (1, Some(v)) => Cbor::Negative(-1 - i128::from(v)),
        (2 | 3, Some(n)) => {
            let data = take(bytes, pos, limit(n)?)?.to_vec();
            if major == 2 {
                Cbor::Bytes(data)
            } else {
                Cbor::Text(String::from_utf8(data).map_err(|_| "component text is not UTF-8")?)
            }
        }
        (2 | 3, None) => {
            let mut data = Vec::new();
            while bytes.get(*pos) != Some(&0xff) {
                match item(bytes, pos, depth + 1)? {
                    Cbor::Bytes(chunk) if major == 2 => data.extend(chunk),
                    Cbor::Text(chunk) if major == 3 => data.extend(chunk.into_bytes()),
                    _ => return Err("bad indefinite string chunk".into()),
                }
            }
            *pos += 1;
            if major == 2 {
                Cbor::Bytes(data)
            } else {
                Cbor::Text(String::from_utf8(data).map_err(|_| "component text is not UTF-8")?)
            }
        }
        (4, n) => {
            let mut out = Vec::new();
            match n {
                Some(n) => {
                    for _ in 0..limit(n)? {
                        out.push(item(bytes, pos, depth + 1)?);
                    }
                }
                None => {
                    while bytes.get(*pos) != Some(&0xff) {
                        out.push(item(bytes, pos, depth + 1)?);
                    }
                    *pos += 1;
                }
            }
            Cbor::Array(out)
        }
        (5, n) => {
            let mut out = Vec::new();
            match n {
                Some(n) => {
                    for _ in 0..limit(n)? {
                        out.push((item(bytes, pos, depth + 1)?, item(bytes, pos, depth + 1)?));
                    }
                }
                None => {
                    while bytes.get(*pos) != Some(&0xff) {
                        out.push((item(bytes, pos, depth + 1)?, item(bytes, pos, depth + 1)?));
                    }
                    *pos += 1;
                }
            }
            Cbor::Map(out)
        }
        (6, Some(_)) => item(bytes, pos, depth + 1)?,
        _ => return Err(format!("unsupported CBOR item {head:#04x}")),
    })
}

/// The 5.43 component class for a foreground, with the keys its Deserialize reads.
/// Roots (8624..=8714 step 6) and 16094 are 5.63 additions over the 5.43 factory and
/// have no recovered key list here.
pub fn component_keys(fg: u16) -> &'static [&'static str] {
    match fg {
        // BattleCageData::Deserialize 140c20820: "pet" (three entries), "damage".
        3548 => &["pet", "damage"],
        // OperatingTableData::Deserialize 140c23220.
        14662 => &["isInSurgery", "currentState", "nextSwitchAt"],
        // AutoSurgeonStationData::Deserialize 140c1f3e0.
        14666 => &["outOfOrder", "wlCount", "selectedIllness", "stockedItems", "lastUpdateTime", "wlCost", "disabled"],
        // PartyProjectorData::Deserialize 140c238d0.
        15376 => &["MovementSpeed", "SpinningSpeed", "SelectedPatternID"],
        // AuctionBlockData::Deserialize 140c1b830.
        15546 => &["Item", "DurationHrs", "StartingPrice", "State", "EndTime"],
        // RootsData::Deserialize 140c28540 (IsGreyRoot, RootLevel 0..=3).
        8624..=8714 => &["IsGreyRoot", "RootLevel"],
        _ => &[],
    }
}

impl Tile {
    /// The decoded component, or the decode error. None when the tile has no component.
    pub fn component_value(&self) -> Option<Result<Cbor, String>> {
        self.component.as_deref().map(Cbor::decode)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_definite_and_indefinite_cbor() {
        // {"Item": 242, "State": 1, "StartingPrice": -5, "pet": [1, 2.5, true], "x": null}
        let mut b = vec![0xa5];
        b.extend([0x64, b'I', b't', b'e', b'm', 0x18, 242]);
        b.extend([0x65, b'S', b't', b'a', b't', b'e', 0x01]);
        b.extend([0x6d]);
        b.extend(b"StartingPrice");
        b.push(0x24);
        b.extend([0x63, b'p', b'e', b't', 0x9f, 0x01, 0xf9, 0x41, 0x00, 0xf5, 0xff]);
        b.extend([0x61, b'x', 0xf6]);
        let v = Cbor::decode(&b).unwrap();
        assert_eq!(v.get("Item").and_then(Cbor::as_i64), Some(242));
        assert_eq!(v.get("StartingPrice").and_then(Cbor::as_i64), Some(-5));
        assert_eq!(v.get("pet"), Some(&Cbor::Array(vec![Cbor::Unsigned(1), Cbor::Float(2.5), Cbor::Bool(true)])));
        assert_eq!(v.get("x"), Some(&Cbor::Null));
        assert_eq!(component_keys(15546)[0], "Item");
    }

    #[test]
    fn rejects_truncation_trailing_bytes_and_depth() {
        assert!(Cbor::decode(&[0x62, b'a']).is_err());
        assert!(Cbor::decode(&[0x01, 0x01]).is_err());
        assert!(Cbor::decode(&[0x9b, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]).is_err());
        assert!(Cbor::decode(&vec![0x81; 64]).is_err());
        assert!(Cbor::decode(&[0x9f, 0x01]).is_err());
    }
}
