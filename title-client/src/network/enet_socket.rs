//! Growtopia's optional ENet client packet header.
//!
//! The reference client library sets `usingNewPacketForClient` for modern live
//! connections. Its wire header is integrity[3], peerID, sentTime rather than
//! the usual peerID, sentTime. This adapter keeps rusty_enet's state machine
//! private and changes only the datagram boundary for an explicitly enabled
//! client connection. Server packets remain in the standard format, matching
//! the local reference client's `usingNewPacketForServer = 0` client setup.
use rusty_enet::{Compressor, MTU_MAX, PacketReceived, RangeCoder, Socket, SocketOptions};
use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) struct NewPacketSocket {
    socket: UdpSocket,
    encoder: Option<Encoder>,
}

struct Encoder {
    output: Vec<u8>,
    remote: Option<SocketAddr>,
    connect_id: u32,
    random: u64,
    decoder: RangeCoder,
}

impl NewPacketSocket {
    pub(crate) fn new(socket: UdpSocket, mode: super::TransportMode) -> Self {
        Self {
            socket,
            encoder: (mode == super::TransportMode::ModernLive).then(Encoder::new),
        }
    }
}

impl Encoder {
    fn new() -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64
            ^ (std::process::id() as u64).rotate_left(21);
        Self {
            output: Vec::with_capacity(MTU_MAX + 6),
            remote: None,
            connect_id: 0,
            random: seed,
            decoder: RangeCoder::new(),
        }
    }

    fn next_random(&mut self) -> u32 {
        // The values are protocol nonces, not cryptographic secrets. Match the
        // reference's bounded random words without adding a RNG dependency.
        self.random = self
            .random
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.random >> 32) as u32
    }

    fn standard_header_len(buffer: &[u8]) -> Option<usize> {
        if buffer.len() < 2 {
            return None;
        }
        let peer = u16::from_be_bytes([buffer[0], buffer[1]]);
        Some(if peer & 0x8000 != 0 { 4 } else { 2 })
    }

    fn observe_connect(&mut self, address: SocketAddr, payload: &[u8]) {
        // ENetProtocolConnect: four-byte command header followed by fields;
        // connectID is at offset 40 from the command's first byte.
        if payload.len() >= 44 && payload[0] & 0x0f == 2 {
            self.remote = Some(address);
            self.connect_id = u32::from_ne_bytes(payload[40..44].try_into().unwrap());
        }
    }

    fn transform(&mut self, address: SocketAddr, buffer: &[u8]) -> Result<&[u8], io::Error> {
        let Some(header_len) = Self::standard_header_len(buffer) else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "short ENet header",
            ));
        };
        // This adapter is used with rusty_enet's CRC32 enabled. Four checksum
        // bytes follow the ordinary header in the input datagram.
        if buffer.len() < header_len + 4 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "short ENet checksum",
            ));
        }
        let peer = u16::from_be_bytes([buffer[0], buffer[1]]);
        let wire_payload = &buffer[header_len + 4..];
        let mut decoded = [0u8; MTU_MAX];
        let payload = if peer & 0x4000 != 0 {
            let size = self.decoder.decompress(wire_payload, &mut decoded);
            if size == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "invalid ENet compressed payload",
                ));
            }
            &decoded[..size]
        } else {
            wire_payload
        };
        self.observe_connect(address, payload);
        let initial_peer = peer & 0x0fff == 0x0fff;
        let connect_id = if initial_peer {
            0
        } else if self.remote == Some(address) {
            self.connect_id
        } else {
            0
        };
        let port = address.port() as u32;
        let integrity0 = (self.next_random() % (port + 1)) as u16;
        let integrity1 = integrity0 ^ address.port();
        let integrity2 = ((self.next_random() as u16) & 0xf3df) | 0x920d;

        let output = &mut self.output;
        output.clear();
        output.extend_from_slice(&integrity0.to_be_bytes());
        output.extend_from_slice(&integrity1.to_be_bytes());
        output.extend_from_slice(&integrity2.to_be_bytes());
        output.extend_from_slice(&buffer[..2]);
        if header_len == 4 {
            output.extend_from_slice(&buffer[2..4]);
        }
        let checksum_at = output.len();
        output.extend_from_slice(&[0; 4]);
        output.extend_from_slice(wire_payload);

        // rusty_enet::crc32 returns the same byte order used by its internal
        // checksum writer; to_ne_bytes therefore reproduces the wire bytes.
        let initial = connect_id.to_ne_bytes();
        let crc = rusty_enet::crc32(&[&output[..checksum_at], &initial, payload]);
        output[checksum_at..checksum_at + 4].copy_from_slice(&crc.to_ne_bytes());
        Ok(output)
    }
}

impl Socket for NewPacketSocket {
    type Address = SocketAddr;
    type Error = io::Error;

    fn init(&mut self, options: SocketOptions) -> Result<(), Self::Error> {
        self.socket.init(options)
    }

    fn send(&mut self, address: SocketAddr, buffer: &[u8]) -> Result<usize, Self::Error> {
        let bytes = match &mut self.encoder {
            Some(encoder) => encoder.transform(address, buffer)?,
            None => buffer,
        };
        Socket::send(&mut self.socket, address, bytes)
    }

    fn receive(
        &mut self,
        buffer: &mut [u8; MTU_MAX],
    ) -> Result<Option<(SocketAddr, PacketReceived)>, Self::Error> {
        self.socket.receive(buffer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_short_input_and_reuses_storage() {
        let mut encoder = Encoder::new();
        let addr = "127.0.0.1:1234".parse().unwrap();
        assert!(encoder.transform(addr, &[]).is_err());
        let ptr = encoder.output.as_ptr();
        for size in [20, 12, 18] {
            let output = encoder.transform(addr, &vec![0; size]).unwrap();
            assert_eq!(output.len(), size + 6);
            assert_eq!(output.as_ptr(), ptr);
        }
    }
}
