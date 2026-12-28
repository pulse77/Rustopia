//! Copies another player's movement: every movement packet of theirs is sent again as our own
//! in the network poll that received it. Head walk sends it one block higher where that is free.
use super::*;
use crate::avatar::{DungeonMove, Movement, Player, overlaps_solid, packet_position};
use crate::{items::ItemDatabase, world::World};

/// Facing, ground contact, ice and wall hang: what stays true between packets.
const STATE_FLAGS: u32 = 0x10 | 0x20 | 0x2_0000 | 0x20_0000;
/// Also jump, "send at once" and double jump. Punches, builds, pickups, springs, hurts, deaths
/// and respawns are the other player's own and are never repeated.
const COPIED_FLAGS: u32 = STATE_FLAGS | 0x80 | 0x800 | 0x400_0000;
const BLOCK: f32 = 32.;
/// The old server refuses longer steps; see `pathfind::blink_hops`.
const LONGEST_STEP: f32 = 300.;
/// How long to wait after the server has moved us.
const SENT_BACK_WAIT: Duration = Duration::from_secs(1);
/// Being moved again after this long counts as a new problem.
const SENT_BACK_FORGET: Duration = Duration::from_secs(5);
const SENT_BACK_LIMIT: u32 = 3;

pub struct Mirror {
    pub target: i32,
    /// Walk one block above the target where there is room.
    pub head: bool,
    /// We are where the target is, so its packets are copied.
    pub locked: bool,
    /// Why copying cannot go on.
    pub ended: Option<&'static str>,
    placements: Option<u32>,
    sent_back: (u32, Duration),
    wait_until: Duration,
}

impl Mirror {
    #[cfg_attr(not(feature = "mod-menu"), allow(dead_code))]
    pub fn new(target: i32, head: bool) -> Self {
        Self {
            target,
            head,
            locked: false,
            ended: None,
            placements: None,
            sent_back: (0, Duration::ZERO),
            wait_until: Duration::ZERO,
        }
    }

    /// Whether we may move now. Notices when the server has moved us.
    fn ready(&mut self, player: &Player, now: Duration) -> bool {
        let placements = player.placements();
        if self.placements.replace(placements).is_some_and(|before| before != placements) {
            self.locked = false;
            self.wait_until = now + SENT_BACK_WAIT;
            let (count, last) = self.sent_back;
            let count = if now.saturating_sub(last) > SENT_BACK_FORGET { 1 } else { count + 1 };
            self.sent_back = (count, now);
            if count >= SENT_BACK_LIMIT {
                self.ended = Some("The server keeps moving you back; following stopped.");
            }
        }
        if player.dead || player.frozen || player.freeze_state != 0 {
            self.locked = false;
        } else if self.ended.is_none() && now >= self.wait_until {
            return true;
        }
        false
    }
}

/// Whether nothing solid is in the way at `at`. Packets hold rounded positions, so touching a
/// block by a pixel is no collision.
fn free(world: &World, items: &ItemDatabase, player: &Player, at: [f32; 2]) -> bool {
    let size = player.size.map(|v| v - 2.);
    !overlaps_solid(world, items, at.map(|v| v + 1.), size, player.user_id).unwrap_or(true)
}

/// Where we go when the target is at `at`. `None` if we cannot be there.
fn place(
    head: bool,
    at: [f32; 2],
    target_size: [f32; 2],
    player: &Player,
    world: &World,
    items: &ItemDatabase,
) -> Option<[f32; 2]> {
    // The feet line up, also when one of the two is bigger.
    let real = packet_position([
        at[0] + (target_size[0] - player.size[0]) * 0.5,
        at[1] + target_size[1] - player.size[1],
    ]);
    let above = [real[0], real[1] - BLOCK];
    if head && above[1] >= 0. && free(world, items, player, above) {
        return Some(above);
    }
    (player.controls.noclip || free(world, items, player, real)).then_some(real)
}

fn short(from: [f32; 2], to: [f32; 2]) -> bool {
    (to[0] - from[0]).hypot(to[1] - from[1]) <= LONGEST_STEP
}

/// Whether a straight step from `from` to `to` is short enough and leads through no block.
fn reaches(world: &World, items: &ItemDatabase, player: &Player, from: [f32; 2], to: [f32; 2]) -> bool {
    let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
    let steps = (dx.hypot(dy) / 8.).ceil().max(1.);
    short(from, to)
        && (player.controls.noclip
            || (1..=steps as u32).all(|i| {
                let part = i as f32 / steps;
                free(world, items, player, [from[0] + dx * part, from[1] + dy * part])
            }))
}

impl Session {
    /// The target has moved: do the same at once.
    pub(super) fn mirror_movement(&mut self, id: i32, movement: Movement, now: Duration) {
        let Some(mirror) = self.mirror.as_mut().filter(|m| m.target == id && m.locked) else { return };
        let (Some(world), Some(items)) = (&self.world, &self.items) else { return };
        let Some(target) = self.avatars.actors.get(&id).filter(|p| !p.dead) else { return };
        let size = target.size;
        let Some(player) = self.avatars.local_mut() else { return };
        if !mirror.ready(player, now) {
            return;
        }
        let Some(to) = place(mirror.head, movement.position, size, player, world, items) else { return };
        let from = player.server_position().unwrap_or(player.position);
        if !short(from, to) {
            // It went through a door or respawned.
            mirror.locked = false;
            return;
        }
        let copy = Movement { position: to, flags: movement.flags & COPIED_FLAGS, ..movement };
        let (packet, reliable) = player.mirror_packet(&copy, now);
        self.outgoing.push_movement(packet, reliable);
    }

    /// Once per frame: joins the target when it is near, and corrects our place when something
    /// other than its movement changed it, such as a new block above. Returns how our avatar
    /// looks while it copies the target.
    pub(super) fn step_mirror(&mut self, now: Duration) -> Option<DungeonMove> {
        let mirror = self.mirror.as_mut()?;
        let (world, items) = (self.world.as_ref()?, self.items.as_ref()?);
        let Some(target) = self.avatars.actors.get(&mirror.target).filter(|p| !p.local) else {
            mirror.locked = false;
            mirror.ended = Some("That player is gone; following stopped.");
            return None;
        };
        let last = target.last_movement();
        let (shown, size, alive) = (target.position, target.size, !target.dead);
        let (left, grounded, velocity) = (target.facing_left, target.grounded, target.velocity);
        let player = self.avatars.local_mut()?;
        if !mirror.ready(player, now) {
            return None;
        }
        let from = player.server_position().unwrap_or(player.position);
        if alive
            && let Some(to) = place(mirror.head, last.position, size, player, world, items)
            && (to != from || !mirror.locked)
            && player.may_send(now)
        {
            // Once there, a block may be placed right where we are: only the length counts then.
            mirror.locked = if mirror.locked { short(from, to) } else { reaches(world, items, player, from, to) };
            if mirror.locked {
                let copy = Movement { position: to, flags: last.flags & STATE_FLAGS, ..last };
                let (packet, reliable) = player.mirror_packet(&copy, now);
                self.outgoing.push_movement(packet, reliable);
            }
        }
        if !mirror.locked {
            return None;
        }
        player.script = None;
        // Shown like the target: gliding from packet to packet.
        let sent = player.server_position().unwrap_or(player.position);
        let position = place(mirror.head, shown, size, player, world, items).unwrap_or(sent);
        Some(DungeonMove { position, velocity, grounded, left, jump: false, flags: last.flags })
    }
}

#[cfg(test)]
#[path = "mirror_tests.rs"]
mod mirror_tests;
