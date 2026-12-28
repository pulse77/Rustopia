//! Packets waiting to be sent.
use super::*;

pub struct OutboundPacket {
    pub bytes: Vec<u8>,
    pub reliable: bool,
}

#[derive(Default)]
pub(super) struct OutgoingQueue(pub(super) VecDeque<OutboundPacket>);

impl OutgoingQueue {
    pub(super) fn push_back(&mut self, bytes: Vec<u8>) {
        self.push_movement(bytes, true);
    }

    pub(super) fn push_movement(&mut self, bytes: Vec<u8>, reliable: bool) {
        self.0.push_back(OutboundPacket { bytes, reliable });
    }

    /// Generic text (packet type 2): what the player does in the game.
    pub(super) fn text(&mut self, text: &str) {
        self.push_back(wire::text_packet(2, text));
    }

    /// A game message (packet type 3): choosing and leaving worlds, and quitting.
    pub(super) fn game_message(&mut self, text: &str) {
        self.push_back(wire::text_packet(3, text));
    }

    pub(super) fn pop_front(&mut self) -> Option<Vec<u8>> {
        self.0.pop_front().map(|p| p.bytes)
    }

    pub(super) fn clear(&mut self) {
        self.0.clear();
    }

    #[cfg(test)]
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
        self.0.len()
    }
}

/// A tile change request (packet 3) by `player`. Its flag 0x10 is where the avatar faces now
/// (+0x61 in 5.63 RequestTileChange 140568fa0), not where the tile is: a punch turns the avatar
/// before its request, building after it.
pub(super) fn tile_request(player: &crate::avatar::Player, item: u16, tile: [i32; 2]) -> Vec<u8> {
    let mut packet = interaction::request(3, item.into(), player.position, tile);
    if player.facing_left {
        packet[16] |= 0x10;
    }
    packet
}

impl Session {
    /// Queues an application packet as is.
    pub fn queue_raw(&mut self, bytes: Vec<u8>, reliable: bool) {
        self.outgoing.push_movement(bytes, reliable);
    }

    pub fn take_outgoing(&mut self) -> Option<Vec<u8>> {
        self.outgoing.pop_front()
    }

    pub fn take_outgoing_packet(&mut self) -> Option<OutboundPacket> {
        self.outgoing.0.pop_front()
    }
}
