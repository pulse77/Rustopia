// MIT licensed. v27 boundary evidence: docs/archive/5.59/modern559-native-cache.
use super::*;
use crate::protocol::ProtocolVersion;
fn synthetic_v27() -> Vec<u8> {
    let old = super::tests::fixture(26);
    let record_len = (old.len() - 6) / 2;
    let mut bytes = 27u16.to_le_bytes().to_vec();
    bytes.extend_from_slice(&2u32.to_le_bytes());
    bytes.extend_from_slice(&old[6..6 + record_len]);
    bytes.extend_from_slice(&[0, 0]);
    bytes.extend_from_slice(&old[6 + record_len..]);
    bytes.extend_from_slice(&[3, 0, b'6', 0xff, 0]);
    bytes
}
#[test]
fn modern559_catalog27_variable_byte_string_retained_and_profile_bounded() {
    let bytes = synthetic_v27();
    let db = ItemDatabase::parse_for_profile(&bytes, ProtocolVersion::Modern562).unwrap();
    assert_eq!(ItemDatabase::parse_offline(&bytes).unwrap(), db);
    assert_eq!(db.version, 27);
    assert_eq!(db.records.len(), 2);
    assert!(db.records[0].modern_extensions.ends_with(&[26, 0, 0]));
    assert!(
        db.records[1]
            .modern_extensions
            .ends_with(&[26, 3, 0, b'6', 0xff, 0])
    );
    assert!(ItemDatabase::parse_network(&bytes).is_err());
    let mut unknown = bytes.clone();
    unknown[..2].copy_from_slice(&28u16.to_le_bytes());
    assert!(ItemDatabase::parse_offline(&unknown).is_err());
    assert!(ItemDatabase::parse_for_profile(&unknown, ProtocolVersion::Modern562).is_err());
    for end in 0..bytes.len() {
        assert!(
            ItemDatabase::parse_for_profile(&bytes[..end], ProtocolVersion::Modern562).is_err(),
            "truncation {end}"
        );
    }
    let mut tail = bytes.clone();
    tail.push(0);
    assert!(ItemDatabase::parse_for_profile(&tail, ProtocolVersion::Modern562).is_err());
    let mut wrong = bytes;
    let n = wrong.len();
    wrong[n - 5..n - 3].copy_from_slice(&u16::MAX.to_le_bytes());
    assert!(ItemDatabase::parse_for_profile(&wrong, ProtocolVersion::Modern562).is_err());
}
#[test]
#[ignore = "requires original local native cache; never copy cache into published tests"]
fn modern559_catalog27_full_native_cache() {
    let local = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap());
    // Prefer the pinned catalog embedded in the historical replay when
    // the installed native cache has moved to a newer revision.
    let replay = local.join("GrowtopiaRewrite/analysis/5.59-packets/replay-20261014T225447848Z-pid24316.bin");
    let bytes = if replay.exists() {
        let bytes = std::fs::read(replay).unwrap();
        assert_eq!(&bytes[..8], b"GT559RP1");
        let len = u32::from_le_bytes(bytes[20..24].try_into().unwrap()) as usize;
        bytes[120..120 + len].to_vec()
    } else {
        std::fs::read(local.join("Growtopia/cache/items.dat")).unwrap()
    };
    assert_eq!(bytes.len(), 5_748_732);
    assert_eq!(hash(&bytes), 966_734_738);
    let db = ItemDatabase::parse_for_profile(&bytes, ProtocolVersion::Modern562).unwrap();
    assert_eq!((db.version, db.records.len()), (27, 16434));
    assert_eq!(db.records[9640].name, b"My First World Lock");
    assert!(db.records[16258].modern_extensions.ends_with(&[1, 0, b'6']));
    assert!(db.records[16433].modern_extensions.ends_with(&[1, 0, b'6']));
}
