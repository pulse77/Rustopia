// SPDX-License-Identifier: MIT
//! Modern type22 -> type21 ping reply.
//!
//! Field meanings follow the decompiled 5.60 Android handler described in
//! references/gtps-guide (packets/16-ping-request): see
//! docs/research/gtps-guide-crossref.md. The five retained 5.62 captures
//! (docs/archive/5.59/5.59-packets/20261014T225447848Z-pid24316/wire-format.md)
//! agree: word12 is HashString(decimal ASCII challenge) and the remaining fields
//! carried default reach, zero state bits and the physics block.
//!
//! Windows 5.63 packet case 0x140567613 confirms the layout (offsets from byte 4):
//! +0 type 21, +2 avatar +0xdc (most air jumps, kept as max(+0xdc, +0xd0) on
//! landing at 0x140517ded), +3 avatar +0x290 when positive, +4 avatar +0x190,
//! +8 HashString of the decimal challenge (+0x14), +0x14 a clock from
//! 14081d340, +0x18/+0x1c punch and build reach, +0x20 gravity, +0x24 the
//! clamped speed limit. The avatar fields stay zero without a local player.

/// What the local client reports in a ping reply.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PingState {
    /// Fist reach in pixels: (server punch modifier + 2) * 32.
    pub punch_reach: f32,
    /// Reach for every other item in pixels: (server build modifier + 2) * 32.
    pub build_reach: f32,
    /// Present while the local avatar is in a world.
    pub avatar: Option<PingAvatar>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PingAvatar {
    /// itemID of the last type20 character state for the local avatar.
    pub state_bits: u32,
    /// Most mid-air jumps between landings this world visit (avatar+0xcc).
    pub max_air_jumps: u8,
    /// Last failed self-check code, 1-28; this client never sets one.
    pub integrity_code: u8,
    /// speedY then speedX of the last type20 character state.
    pub physics: Option<[f32; 2]>,
}

impl PingState {
    pub fn default_reach() -> Self {
        Self { punch_reach: 64., build_reach: 64., avatar: None }
    }
}

pub fn reply(challenge: i32, uptime_ms: u32, state: PingState) -> Vec<u8> {
    let mut bytes = vec![0; 61];
    bytes[..4].copy_from_slice(&4u32.to_le_bytes());
    bytes[4] = 21;
    let hash = crate::items::hash(challenge.to_string().as_bytes());
    bytes[12..16].copy_from_slice(&hash.to_le_bytes());
    bytes[24..28].copy_from_slice(&uptime_ms.to_le_bytes());
    bytes[28..32].copy_from_slice(&state.punch_reach.to_le_bytes());
    bytes[32..36].copy_from_slice(&state.build_reach.to_le_bytes());
    if let Some(avatar) = state.avatar {
        bytes[6] = avatar.max_air_jumps;
        if avatar.integrity_code > 0 {
            bytes[7] = avatar.integrity_code;
        }
        bytes[8..12].copy_from_slice(&avatar.state_bits.to_le_bytes());
        let physics = avatar.physics.unwrap_or([0., 0.]);
        bytes[36..40].copy_from_slice(&physics[0].to_le_bytes());
        bytes[40..44].copy_from_slice(&physics[1].to_le_bytes());
    }
    // Offset60 is an allocation byte; sanitize deterministically to zero.
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(bytes: &str) -> Vec<u8> {
        bytes
            .as_bytes()
            .chunks_exact(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect()
    }

    #[test]
    fn all_five_captured_reply_headers_match_including_context_fields() {
        // Challenge, native clock sample, actor physics, air-jump record, all 61 bytes.
        // The one capture with byte 6 = 1 was earlier read as an open dialog.
        // These payloads contain no authentication/account values.
        let cases = [
            (
                1167,
                14116,
                None,
                false,
                "0400000015000000000000004ca06e55000000000000000024370000000080420000804200000000000000000000000000000000000000000000000000",
            ),
            (
                893,
                14887,
                Some([1000., 250.]),
                false,
                "040000001500000000000000fd91abaa0000000000000000273a0000000080420000804200007a4400007a430000000000000000000000000000000000",
            ),
            (
                992,
                133995,
                Some([1000., 250.]),
                true,
                "040000001500010000000000fc95abaa00000000000000006b0b0200000080420000804200007a4400007a430000000000000000000000000000000000",
            ),
            (
                1394,
                144235,
                None,
                false,
                "040000001500000000000000a9a86e5500000000000000006b330200000080420000804200000000000000000000000000000000000000000000000000",
            ),
            (
                1170,
                165168,
                None,
                false,
                "04000000150000000000000065a06e55000000000000000030850200000080420000804200000000000000000000000000000000000000000000000000",
            ),
        ];
        for (challenge, clock, physics, jumps, expected) in cases {
            let state = PingState {
                avatar: Some(PingAvatar {
                    max_air_jumps: u8::from(jumps),
                    physics,
                    ..Default::default()
                }),
                ..PingState::default_reach()
            };
            assert_eq!(
                reply(challenge, clock, state),
                hex(expected),
                "challenge {challenge}: capture response differs"
            );
        }
    }
}

#[cfg(test)]
mod field_tests {
    use super::*;

    #[test]
    fn reach_state_bits_jumps_and_integrity_land_in_native_fields() {
        let state = PingState {
            punch_reach: 96.,
            build_reach: 160.,
            avatar: Some(PingAvatar {
                state_bits: 0x0102_0304,
                max_air_jumps: 3,
                integrity_code: 7,
                physics: Some([250., 1000.]),
            }),
        };
        let bytes = reply(5, 9, state);
        assert_eq!((bytes[6], bytes[7]), (3, 7));
        assert_eq!(&bytes[8..12], &0x0102_0304u32.to_le_bytes());
        assert_eq!(&bytes[28..32], &96f32.to_le_bytes());
        assert_eq!(&bytes[32..36], &160f32.to_le_bytes());
        // Without an avatar only type, hash, clock and reach are set.
        let bare = reply(5, 9, PingState { avatar: None, ..state });
        assert_eq!(bare[6..12], [0; 6]);
        assert_eq!(bare[36..44], [0; 8]);
        assert_eq!(bare[28..36], bytes[28..36]);
    }
}
