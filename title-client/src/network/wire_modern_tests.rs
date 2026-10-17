// SPDX-License-Identifier: MIT
use super::*;

fn hex(value: &str) -> Vec<u8> {
    value
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

#[test]
fn modern_nonzero_allocation_byte_does_not_corrupt_the_last_text_field() {
    let bytes = b"\x03\0\0\0action|play_sfx\nfile|audio/door_close.wav\x71";
    let Message::Text(text) = decode_for_profile(bytes, ProtocolVersion::Modern559).unwrap() else {
        panic!()
    };
    assert_eq!(
        field(text, b"file"),
        Some(b"audio/door_close.wav".as_slice())
    );
    let Message::Text(legacy) = decode(bytes).unwrap() else {
        panic!()
    };
    assert_eq!(legacy.last(), Some(&0x71));
    assert!(decode_for_profile(&[3, 0, 0, 0], ProtocolVersion::Modern559).is_err());
    assert_eq!(
        decode_for_profile(&[3, 0, 0, 0, 0], ProtocolVersion::Modern559).unwrap(),
        Message::Text(b"")
    );
}

#[test]
fn recorded_bux_callback_preserves_eight_byte_currency_and_following_slots() {
    // Capture sequence31, blob offset13347. Contains no account identifiers.
    let bytes = hex(
        "0400000001000000ffffffff000000000800000000000000000000000000000000000000000000000000000000000000000000000000000033000000050002080000004f6e536574427578010a1800000000000000020901000000030900000000040400008547000000000000000000",
    );
    let Message::Update(update) = decode_for_profile(&bytes, ProtocolVersion::Modern559).unwrap()
    else {
        panic!()
    };
    assert_eq!(update.net_id, -1);
    assert_eq!(update.extension.len(), 51);
    let values = variants_for_profile(update.extension, ProtocolVersion::Modern559).unwrap();
    assert_eq!(values[0], Some(Variant::String(b"OnSetBux".to_vec())));
    assert_eq!(values[1], Some(Variant::UInt64(24)));
    assert_eq!(values[2], Some(Variant::Int(1)));
    assert_eq!(values[3], Some(Variant::Int(0)));
    assert_eq!(values[4], Some(Variant::Vec3([68096., 0., 0.])));
    assert!(variants(update.extension).is_err());
}

#[test]
fn modern_seventh_slot_is_preserved_without_widening_legacy_admission() {
    // Redirects use slot6; a synthetic sparse value avoids retaining login tokens.
    let data = [1, 6, 9, 0x2a, 0, 0, 0];
    assert_eq!(
        variants_for_profile(&data, ProtocolVersion::Modern559).unwrap()[6],
        Some(Variant::Int(42))
    );
    assert!(variants(&data).is_err());
    let duplicate = [2, 6, 9, 0, 0, 0, 0, 6, 9, 0, 0, 0, 0];
    assert!(variants_for_profile(&duplicate, ProtocolVersion::Modern559).is_err());
    assert!(variants_for_profile(&[1, 7, 9, 0, 0, 0, 0], ProtocolVersion::Modern559).is_err());
    assert!(
        variants_for_profile(&[1, 1, 10, 0, 0, 0, 0, 0, 0, 0], ProtocolVersion::Modern559).is_err()
    );
}

#[test]
fn recorded_respawn_callback_separates_dispatch_delay_from_position() {
    // Sequence444, blob offset119517: callback arrives immediately, delay2000ms.
    let bytes = hex(
        "040000000100000003000000000000000800000000000000d00700000000000000000000000000000000000000000000000000000000000019000000020002080000004f6e536574506f7301030000b4440000384400",
    );
    let Message::Update(update) = decode_for_profile(&bytes, ProtocolVersion::Modern559).unwrap()
    else {
        panic!()
    };
    assert_eq!((update.net_id, update.delay), (3, 2000));
    assert_eq!(update.extension.len(), 25);
    let slots = variants_for_profile(update.extension, ProtocolVersion::Modern559).unwrap();
    assert_eq!(slots[0], Some(Variant::String(b"OnSetPos".to_vec())));
    assert_eq!(slots[1], Some(Variant::Vec2([1440., 736.])));
}
