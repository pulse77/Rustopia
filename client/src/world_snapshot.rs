// SPDX-License-Identifier: MIT
//! World snapshot packets: ENet message types 9 (NET_MESSAGE_WORLD_SNAPSHOT_STATE) and 10
//! (NET_MESSAGE_WORLD_SNAPSHOT_EVENT), body after the 4-byte message type.
//! Layouts: 5.43 NetWorldSnapshotFunctions::DeSerialize (NetWorldStates 140b9e640,
//! NetWorldEvents 140b9e420), handlers ProcessStatePacket 1410c7a50 / ProcessEventPacket
//! 1410c7590. 5.63's message switch (140429120) still dispatches these message types
//! (140abc290, 140abc3f0), but the record layouts below are 5.43 only, unverified in 5.63,
//! and nothing consumes the decoded data yet. Server protocol 0xd9+ (every 5.63 server)
//! selects the 24-byte player state and the static-object block.

fn take<'a>(b: &'a [u8], pos: &mut usize, n: usize) -> Result<&'a [u8], String> {
    let end = pos.checked_add(n).filter(|e| *e <= b.len()).ok_or("truncated world snapshot")?;
    let out = &b[*pos..end];
    *pos = end;
    Ok(out)
}
fn u16_at(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}
fn i16_at(b: &[u8], at: usize) -> i16 {
    u16_at(b, at) as i16
}
fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}

/// NetStateObject (8 bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StateObject {
    pub net_id: u8,
    pub facing_left: bool,
    pub position: [u16; 2],
    pub state_id: u8,
    pub health: u8,
}
impl StateObject {
    fn read(b: &[u8]) -> Self {
        Self { net_id: b[0], facing_left: b[1] != 0, position: [u16_at(b, 2), u16_at(b, 4)], state_id: b[6], health: b[7] }
    }
}

/// NetStatePlayer (24 bytes on protocol 0xd9+).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatePlayer {
    pub net_id: u8,
    pub health: u8,
    pub lives: u8,
    pub tile_hit_cooldown: u8,
    pub input_id: u32,
    pub flags: u32,
    pub map_index: u16,
    pub position: [u16; 2],
    pub velocity: [i16; 2],
    pub jump_duration: u8,
    pub num_jumps: u8,
}

/// NetWorldStates: time, object states, player states.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldStates {
    pub time: u32,
    pub objects: Vec<StateObject>,
    pub players: Vec<StatePlayer>,
}

/// NetEventAddRenderObject (12 bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AddRenderObject {
    pub seed: u8,
    pub type_id: u8,
    pub position: [u16; 2],
    pub target: [u16; 2],
    pub facing_left: bool,
    pub parent_net_id: u8,
}
/// NetEventAddObject (8 bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AddObject {
    pub net_id: u8,
    pub parent_net_id: u8,
    pub type_id: u8,
    pub facing_left: bool,
    pub position: [u16; 2],
}

/// NetWorldEvents: time and the five (six on 0xd9+) counted event lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldEvents {
    pub time: u32,
    pub add_render_objects: Vec<AddRenderObject>,
    pub add_objects: Vec<AddObject>,
    pub delete_objects: Vec<u8>,
    /// NetEventAddSpecialAbility: net ID, type ID, level.
    pub add_special_abilities: Vec<[u8; 3]>,
    /// NetEventMovePlayer (6 bytes): net ID, then position at +2.
    pub move_players: Vec<(u8, [u16; 2])>,
    pub static_object_states: Vec<StateObject>,
}

fn list<T>(b: &[u8], pos: &mut usize, size: usize, read: impl Fn(&[u8]) -> T) -> Result<Vec<T>, String> {
    let n = usize::from(take(b, pos, 1)?[0]);
    Ok(take(b, pos, n * size)?.chunks_exact(size).map(read).collect())
}

/// Type 9 body.
pub fn decode_states(b: &[u8]) -> Result<WorldStates, String> {
    let mut pos = 0;
    let time = u32_at(take(b, &mut pos, 4)?, 0);
    let objects = list(b, &mut pos, 8, StateObject::read)?;
    let players = list(b, &mut pos, 24, |p| StatePlayer {
        net_id: p[0],
        health: p[1],
        lives: p[2],
        tile_hit_cooldown: p[3],
        input_id: u32_at(p, 4),
        flags: u32_at(p, 8),
        map_index: u16_at(p, 12),
        position: [u16_at(p, 14), u16_at(p, 16)],
        velocity: [i16_at(p, 18), i16_at(p, 20)],
        jump_duration: p[22],
        num_jumps: p[23],
    })?;
    Ok(WorldStates { time, objects, players })
}

/// Type 10 body. Native does not check the length; trailing bytes are ignored as there.
pub fn decode_events(b: &[u8]) -> Result<WorldEvents, String> {
    let mut pos = 0;
    let time = u32_at(take(b, &mut pos, 4)?, 0);
    let add_render_objects = list(b, &mut pos, 12, |e| AddRenderObject {
        seed: e[0],
        type_id: e[1],
        position: [u16_at(e, 2), u16_at(e, 4)],
        target: [u16_at(e, 6), u16_at(e, 8)],
        facing_left: e[10] != 0,
        parent_net_id: e[11],
    })?;
    let add_objects = list(b, &mut pos, 8, |e| AddObject {
        net_id: e[0],
        parent_net_id: e[1],
        type_id: e[2],
        facing_left: e[3] != 0,
        position: [u16_at(e, 4), u16_at(e, 6)],
    })?;
    let delete_objects = list(b, &mut pos, 1, |e| e[0])?;
    let add_special_abilities = list(b, &mut pos, 3, |e| [e[0], e[1], e[2]])?;
    let move_players = list(b, &mut pos, 6, |e| (e[0], [u16_at(e, 2), u16_at(e, 4)]))?;
    let static_object_states = list(b, &mut pos, 8, StateObject::read)?;
    Ok(WorldEvents {
        time,
        add_render_objects,
        add_objects,
        delete_objects,
        add_special_abilities,
        move_players,
        static_object_states,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_and_event_layouts() {
        let mut b = 7u32.to_le_bytes().to_vec();
        b.extend([1, 5, 1, 0x10, 0, 0x20, 0, 3, 99]);
        b.push(1);
        b.extend([2, 100, 3, 0, 9, 0, 0, 0, 1, 0, 0, 0, 4, 0, 32, 0, 64, 0, 0xff, 0xff, 2, 0, 6, 1]);
        let s = decode_states(&b).unwrap();
        assert_eq!(s.time, 7);
        assert_eq!(s.objects[0], StateObject { net_id: 5, facing_left: true, position: [16, 32], state_id: 3, health: 99 });
        assert_eq!(s.players[0].input_id, 9);
        assert_eq!(s.players[0].position, [32, 64]);
        assert_eq!(s.players[0].velocity, [-1, 2]);
        assert_eq!((s.players[0].jump_duration, s.players[0].num_jumps), (6, 1));
        assert!(decode_states(&b[..b.len() - 1]).is_err());

        let mut e = 9u32.to_le_bytes().to_vec();
        e.extend([1, 4, 2, 1, 0, 2, 0, 3, 0, 4, 0, 1, 8]);
        e.extend([0, 2, 7, 8]);
        e.extend([1, 2, 3, 4]);
        e.extend([1, 5, 0, 10, 0, 20, 0]);
        e.extend([0]);
        let v = decode_events(&e).unwrap();
        assert_eq!(v.add_render_objects[0].target, [3, 4]);
        assert_eq!(v.add_render_objects[0].parent_net_id, 8);
        assert_eq!(v.delete_objects, [7, 8]);
        assert_eq!(v.add_special_abilities, [[2, 3, 4]]);
        assert_eq!(v.move_players, [(5, [10, 20])]);
        assert!(v.static_object_states.is_empty());
        assert!(decode_events(&e[..e.len() - 1]).is_err());
    }
}
