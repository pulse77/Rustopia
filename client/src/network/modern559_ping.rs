// SPDX-License-Identifier: MIT
//! Capture-derived modern type22 -> type21 response.
//!
//! Source: docs/archive/5.59/5.59-packets/20261014T225447848Z-pid24316/wire-format.md,
//! original retained sequences43/44,101/102,470/471,517/518,841/842.
//! All five word12 replies equal HashString(decimal ASCII challenge). Mapping
//! uptime/physics/dialog state is inferred from those captures, not a recovered
//! complete native routine. Caller supplies its own clock epoch and the latest
//! raw player parameter values rather than hardcoding equipment physics.

pub fn reply(
    challenge: i32,
    uptime_ms: u32,
    physics: Option<[f32; 2]>,
    dialog_open: bool,
) -> Vec<u8> {
    let mut bytes = vec![0; 61];
    bytes[..4].copy_from_slice(&4u32.to_le_bytes());
    bytes[4] = 21;
    bytes[6] = u8::from(dialog_open);
    let hash = crate::items::hash(challenge.to_string().as_bytes());
    bytes[12..16].copy_from_slice(&hash.to_le_bytes());
    bytes[24..28].copy_from_slice(&uptime_ms.to_le_bytes());
    bytes[28..32].copy_from_slice(&64f32.to_le_bytes());
    bytes[32..36].copy_from_slice(&64f32.to_le_bytes());
    let physics = physics.unwrap_or([0., 0.]);
    bytes[36..40].copy_from_slice(&physics[0].to_le_bytes());
    bytes[40..44].copy_from_slice(&physics[1].to_le_bytes());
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
        // Challenge, native clock sample, actor physics, dialog state, all61B.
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
        for (challenge, clock, physics, dialog, expected) in cases {
            assert_eq!(
                reply(challenge, clock, physics, dialog),
                hex(expected),
                "challenge {challenge}: capture response differs"
            );
        }
    }
}
