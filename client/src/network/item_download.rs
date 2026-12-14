use crate::items::MAX_DATABASE_BYTES;
use flate2::{Decompress, FlushDecompress, Status};
use std::borrow::Cow;

// Type 16 uses the update's callback-delay slot for the inflated byte count.
// Private fixtures also send plain, version-prefixed catalogs.
pub(super) fn decode(data: &[u8], size: u32) -> Result<Cow<'_, [u8]>, String> {
    let compressed = data.len() >= 2
        && data[0] & 15 == 8
        && data[0] >> 4 <= 7
        && u16::from_be_bytes([data[0], data[1]]) % 31 == 0;
    if !compressed {
        return Ok(Cow::Borrowed(data));
    }
    let size = size as usize;
    if !(1..=MAX_DATABASE_BYTES).contains(&size) {
        return Err(format!("Invalid inflated item database length {size}"));
    }
    // One extra byte lets the decoder consume the checksum at an exact fit.
    let mut bytes = vec![0; size + 1];
    let mut stream = Decompress::new(true);
    let status = stream
        .decompress(data, &mut bytes, FlushDecompress::Finish)
        .map_err(|_| "Invalid zlib item database")?;
    if status != Status::StreamEnd
        || stream.total_out() != size as u64
        || stream.total_in() != data.len() as u64
    {
        return Err(format!(
            "Incomplete or inconsistent item database (read {}/{}, decoded {}/{size})",
            stream.total_in(),
            data.len(),
            stream.total_out()
        ));
    }
    bytes.truncate(size);
    Ok(Cow::Owned(bytes))
}

#[cfg(test)]
mod tests {
    use super::super::{ItemSource, ProtocolVersion, Session, State, items};
    use super::*;
    use std::io::Write;

    fn encode(data: &[u8]) -> Vec<u8> {
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
        z.write_all(data).unwrap();
        z.finish().unwrap()
    }

    #[test]
    fn rejects_bad_streams_and_sizes() {
        let mut z = encode(&[0; 71]);
        for size in [0, 70, 72, u32::MAX] {
            assert!(decode(&z, size).is_err());
        }
        assert!(decode(&z[..z.len() - 1], 71).is_err());
        z.push(1);
        assert!(decode(&z, 71).is_err());
    }

    fn round_trip(data: &[u8]) {
        let z = encode(data);
        let mut packet = vec![0; 60];
        packet[0] = 4;
        packet[4] = 16;
        packet[16] = 8;
        packet[24..28].copy_from_slice(&(data.len() as u32).to_le_bytes());
        packet[56..60].copy_from_slice(&(z.len() as u32).to_le_bytes());
        packet.extend(z);
        let mut s = Session::with_cache("Probe", None).unwrap();
        s.profile = ProtocolVersion::Modern562;
        let hash = items::hash(data);
        s.state = State::AwaitItems { hash: hash ^ 1 };
        assert!(s.receive(&packet, std::time::Duration::ZERO).is_err());
        assert!(s.items.is_none() && s.cache.is_none());
        s.state = State::AwaitItems { hash };
        s.receive(&packet, std::time::Duration::ZERO).unwrap();
        assert!(matches!(
            s.state,
            State::ItemsValidated {
                source: ItemSource::Downloaded,
                ..
            }
        ));
        assert_eq!(s.cache.as_deref(), Some(data));
    }

    #[test]
    fn hashes_decoded_catalog_before_installing() {
        let mut data = vec![3, 0, 1, 0, 0, 0];
        data.resize(71, 0);
        round_trip(&data);
    }

    #[test]
    #[ignore = "requires local modern catalog"]
    fn installed_catalog_round_trip() {
        let data = std::fs::read(std::env::var_os("GT_ITEM_TEST_FILE").unwrap()).unwrap();
        round_trip(&data);
    }
}
