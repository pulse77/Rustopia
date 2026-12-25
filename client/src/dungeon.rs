//! The dungeons of 5.63: a world whose terraform type is 25, run by the server in fixed steps.
//! It sends snapshots (net message 9) and events (10); the client answers with one input (11) for
//! each step it simulates and with its own shots (10).
//!
//! This is not the older PvE feature behind server protocol 999999, which never runs; see
//! `pve.rs` and `docs/research/dungeons-and-finders.md`. 5.63 addresses: snapshot `140535960`,
//! events `140535410`, their queue `140abb0b0`, interpolation `140abe180`, reconciliation
//! `140abd7b0`, input `140527650` and `140abd270`, shots `140535e80` and `140abd1a0`, the step
//! loop `140562b30`.
use crate::{
    dungeon_physics::{Body, Keys, Scene, Touch},
    dungeon_view::Kind,
    npc_renderers::Npc,
    world::World,
};
use std::{
    collections::{BTreeMap, VecDeque},
    time::Duration,
};

/// `m_terraformType` of a dungeon (5.63 world +0x220, read from the map at `140ed76a0`).
pub const TERRAFORM: u16 = 0x19;
/// Below this server protocol the ordinary movement stays in charge (`140562b30`, `140abd270`).
pub const PROTOCOL: u32 = 0xd9;
/// Milliseconds the client plays behind the server's snapshots (`140abe9b0`).
const DELAY: u32 = 250;
/// One simulation step, and the most time one frame may catch up on (`140562b30`).
const STEP: u32 = 33;
const CATCH_UP: u32 = 132;
const MAX_STATES: usize = 100;
const MAX_CHANGES: usize = 200;
/// `NetStateInterpolator` holds twelve snapshots.
const MAX_SNAPSHOTS: usize = 12;
/// Rewrite limits. The original keeps both lists without one.
const MAX_EVENTS: usize = 128;
const MAX_INPUTS: usize = 256;
const MAX_NAMES: usize = 255;
const MAX_LEVEL: u8 = 100;

/// `IsDungeonWorld(0)`.
pub fn is_dungeon(world: &World) -> bool {
    world.serialization.as_ref().is_some_and(|info| info.terraform() == TERRAFORM)
}
/// `IsDungeonWorld(0xd9)`: the server simulates the players.
pub fn is_live(world: &World, server_proto: u32) -> bool {
    server_proto >= PROTOCOL && is_dungeon(world)
}

// ---------------------------------------------------------------- wire

struct Reader<'a>(&'a [u8]);
impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N], String> {
        let (head, rest) = self.0.split_first_chunk::<N>().ok_or("a dungeon packet is cut short")?;
        self.0 = rest;
        Ok(*head)
    }
    fn time(&mut self) -> Result<u32, String> {
        self.take().map(u32::from_le_bytes)
    }
    /// A count byte and that many records.
    fn list<const N: usize, T>(&mut self, max: usize, read: impl Fn(&[u8; N]) -> T) -> Result<Vec<T>, String> {
        let count = usize::from(self.take::<1>()?[0]);
        if count > max {
            return Err(format!("{count} dungeon records where {max} fit"));
        }
        (0..count).map(|_| self.take::<N>().map(|b| read(&b))).collect()
    }
}
fn pair(b: &[u8], at: usize) -> [u16; 2] {
    [at, at + 2].map(|i| u16::from_le_bytes([b[i], b[i + 1]]))
}
fn word(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

/// `NetStateObject`, 8 bytes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObjectState {
    pub net_id: u8,
    pub left: bool,
    pub at: [u16; 2],
    pub state: u8,
    pub health: u8,
}
impl ObjectState {
    fn read(b: &[u8; 8]) -> Self {
        Self { net_id: b[0], left: b[1] != 0, at: pair(b, 2), state: b[6], health: b[7] }
    }
}

/// `NetStatePlayer`, 24 bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlayerState {
    pub net_id: u8,
    pub health: u8,
    pub lives: u8,
    /// A 255th of a second each.
    pub cooldown: u8,
    /// The last input the server applied.
    pub input: u32,
    pub flags: u32,
    pub map_index: u16,
    /// Middle of the body.
    pub at: [u16; 2],
    pub velocity: [i16; 2],
    pub jump: u8,
    pub jumps: u8,
}
impl PlayerState {
    fn read(b: &[u8; 24]) -> Self {
        Self {
            net_id: b[0],
            health: b[1],
            lives: b[2],
            cooldown: b[3],
            input: word(b, 4),
            flags: word(b, 8),
            map_index: u16::from_le_bytes([b[12], b[13]]),
            at: pair(b, 14),
            velocity: pair(b, 18).map(|v| v as i16),
            jump: b[22],
            jumps: b[23],
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapshot {
    pub time: u32,
    pub objects: Vec<ObjectState>,
    pub players: Vec<PlayerState>,
}
impl Snapshot {
    pub fn read(body: &[u8]) -> Result<Self, String> {
        let mut r = Reader(body);
        Ok(Self {
            time: r.time()?,
            objects: r.list(MAX_STATES, ObjectState::read)?,
            players: r.list(MAX_STATES, PlayerState::read)?,
        })
    }
}

/// `NetEventAddRenderObject`, 12 bytes: a shot or another short effect.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub seed: u8,
    /// Number in the list of effect names, from 1.
    pub kind: u8,
    pub from: [u16; 2],
    pub to: [u16; 2],
    pub left: bool,
    pub parent: u8,
}
impl Shot {
    fn read(b: &[u8; 12]) -> Self {
        Self { seed: b[0], kind: b[1], from: pair(b, 2), to: pair(b, 6), left: b[10] != 0, parent: b[11] }
    }
    fn write(&self, out: &mut Vec<u8>) {
        out.extend([self.seed, self.kind]);
        out.extend(self.from.iter().chain(&self.to).flat_map(|v| v.to_le_bytes()));
        out.extend([u8::from(self.left), self.parent]);
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NewObject {
    pub net_id: u8,
    pub parent: u8,
    /// Number in the list of NPC names, from 1.
    pub kind: u8,
    pub left: bool,
    pub at: [u16; 2],
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NewAbility {
    pub net_id: u8,
    pub kind: u8,
    pub level: u8,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Events {
    pub time: u32,
    pub shots: Vec<Shot>,
    pub added: Vec<NewObject>,
    pub deleted: Vec<u8>,
    pub abilities: Vec<NewAbility>,
    pub moved: Vec<(u8, [u16; 2])>,
    /// Things that never move; their state is sent only when it changes.
    pub fixed: Vec<ObjectState>,
}
impl Events {
    pub fn read(body: &[u8]) -> Result<Self, String> {
        let mut r = Reader(body);
        Ok(Self {
            time: r.time()?,
            shots: r.list(MAX_STATES, Shot::read)?,
            added: r.list(MAX_CHANGES, |b: &[u8; 8]| NewObject {
                net_id: b[0],
                parent: b[1],
                kind: b[2],
                left: b[3] != 0,
                at: pair(b, 4),
            })?,
            deleted: r.list(MAX_CHANGES, |b: &[u8; 1]| b[0])?,
            abilities: r.list(MAX_STATES, |b: &[u8; 3]| NewAbility { net_id: b[0], kind: b[1], level: b[2] })?,
            moved: r.list(MAX_STATES, |b: &[u8; 6]| (b[0], pair(b, 2)))?,
            fixed: r.list(MAX_STATES, ObjectState::read)?,
        })
    }
}

/// Net message 11, sent unreliably once for each step. A bump (`BumpAngle`, `BumpPower`) comes
/// only from the avatar's own collision code, which nothing in a dungeon reaches, so it is zero.
fn input_packet(id: u32, keys: Keys) -> Vec<u8> {
    let mut b = 11u32.to_le_bytes().to_vec();
    b.extend(id.to_le_bytes());
    b.extend([keys.bits(), 0, 0, 0]);
    b
}
/// Net message 10 from the client: the time and the shots only.
fn shots_packet(time: u32, shots: &[Shot]) -> Vec<u8> {
    let shots = &shots[..shots.len().min(MAX_STATES)];
    let mut b = 10u32.to_le_bytes().to_vec();
    b.extend(time.to_le_bytes());
    b.push(shots.len() as u8);
    shots.iter().for_each(|s| s.write(&mut b));
    b
}

/// The names behind the numbers of NPCs, effects and abilities. `SortIndexFromServer`
/// (`140b0c310`) splits them at `|` and counts from 1.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Names([Vec<String>; 3]);
pub const NPCS: usize = 0;
pub const EFFECTS: usize = 1;
pub const ABILITIES: usize = 2;
impl Names {
    pub fn set(&mut self, list: usize, text: &[u8]) {
        let text = String::from_utf8_lossy(&text[..text.len().min(64 * 1024)]);
        let short = |name: &str| name.chars().take(64).collect();
        let mut names: Vec<String> = text.split('|').take(MAX_NAMES).map(short).collect();
        // The original writes over its map and does not clear it.
        let old = std::mem::take(&mut self.0[list]);
        names.extend(old.into_iter().skip(names.len()));
        self.0[list] = names;
    }
    /// The server's names, then the installed ones (sorted) for the numbers it did not name.
    fn list(&self, list: usize) -> impl Iterator<Item = &str> {
        let sent = &self.0[list];
        sent.iter().chain(crate::dungeon_view::installed_names(list).iter().skip(sent.len())).map(String::as_str)
    }
    pub fn name(&self, list: usize, number: u8) -> Option<&str> {
        self.list(list).nth(usize::from(number).checked_sub(1)?)
    }
    pub fn number(&self, list: usize, name: &str) -> Option<u8> {
        let at = self.list(list).position(|n| n == name)?;
        u8::try_from(at + 1).ok()
    }
}

// ---------------------------------------------------------------- snapshots

/// `NetStateInterpolator`: the snapshots before and after the moment being shown.
#[derive(Debug, Default)]
struct Timeline {
    waiting: VecDeque<Snapshot>,
    before: Snapshot,
    after: Snapshot,
}
impl Timeline {
    /// False for one older than the newest. The parts of one large snapshot share its time.
    fn add(&mut self, mut new: Snapshot) -> bool {
        if let Some(last) = self.waiting.back_mut() {
            if new.time < last.time {
                return false;
            }
            if new.time == last.time {
                last.objects.append(&mut new.objects);
                last.objects.truncate(MAX_STATES);
                last.players.append(&mut new.players);
                last.players.truncate(MAX_STATES);
                return true;
            }
        }
        if self.waiting.len() >= MAX_SNAPSHOTS {
            self.waiting.pop_front();
        }
        self.waiting.push_back(new);
        true
    }
    /// `140abe180`: what the world looks like at `now`, and whether a snapshot was passed.
    fn at(&mut self, now: u32) -> Option<(Snapshot, bool)> {
        let mut passed = false;
        let mut next = None;
        while let Some(front) = self.waiting.front() {
            next = Some(front.clone());
            if now <= front.time {
                break;
            }
            self.before = self.waiting.pop_front()?;
            passed = true;
        }
        if self.after.time < now
            && let Some(next) = next
        {
            self.after = next;
        }
        let (a, b) = (&self.before, &self.after);
        if a.time >= b.time {
            return None;
        }
        let share = (now.saturating_sub(a.time) as f32 / (b.time - a.time) as f32).clamp(0., 1.);
        let mix = |a: [u16; 2], b: [u16; 2]| {
            [0, 1].map(|i| ((f32::from(b[i]) - f32::from(a[i])) * share + f32::from(a[i])) as u16)
        };
        // Only places and speeds slide. Everything else is the earlier snapshot's.
        let mut shown = a.clone();
        for o in &mut shown.objects {
            if let Some(next) = b.objects.iter().find(|n| n.net_id == o.net_id) {
                o.at = mix(o.at, next.at);
            }
        }
        for p in &mut shown.players {
            if let Some(next) = b.players.iter().find(|n| n.net_id == p.net_id) {
                p.at = mix(p.at, next.at);
                p.velocity = [0, 1].map(|i| {
                    let [from, to] = [p.velocity[i], next.velocity[i]].map(f32::from);
                    ((to - from) * share + from) as i16
                });
            }
        }
        Some((shown, passed))
    }
}

// ---------------------------------------------------------------- state

/// A line of the players panel (`140b77560`).
#[derive(Clone, Debug, PartialEq)]
pub struct Member {
    pub net_id: u8,
    pub name: String,
    pub local: bool,
    pub health: u8,
    pub lives: u8,
}

/// What one frame asks of the rest of the client.
#[derive(Debug, Default)]
pub struct Frame {
    /// Packets with their reliability.
    pub packets: Vec<(Vec<u8>, bool)>,
    /// Other players: their state, and whether its one-time flags are new.
    pub remotes: Vec<(PlayerState, bool)>,
    /// Players the server put elsewhere.
    pub moved: Vec<(u8, [f32; 2])>,
    /// What the local avatar touched.
    pub touched: Vec<Touch>,
    /// Whether the simulation advanced.
    pub stepped: bool,
    /// NPCs that died: where, and the block whose pieces fly.
    pub deaths: Vec<([f32; 2], u16)>,
    /// Time since the frame before.
    pub seconds: f32,
}

/// The local avatar as a frame finds it.
#[derive(Clone, Copy, Debug)]
pub struct Local<'a> {
    pub net_id: i32,
    pub position: [f32; 2],
    pub keys: Keys,
    /// Frozen avatars send nothing (`140527650`, avatar +0x140 == 1).
    pub frozen: bool,
    pub facing_left: bool,
    pub scene: Scene<'a>,
}

type Abilities = BTreeMap<String, crate::dungeon_view::Ability>;

#[derive(Debug, Default)]
pub struct Dungeon {
    pub names: Names,
    pub souls: i32,
    /// `OnSetDungeonWorldInfo` (`140b0d6c0`): how many bosses share the health shown.
    pub bosses: i32,
    pub npcs: BTreeMap<u8, Npc>,
    pub members: Vec<Member>,
    /// The other players are listed as well.
    pub expanded: bool,
    timeline: Timeline,
    events: VecDeque<Events>,
    /// The server's time and the moment it was that.
    clock: Option<(u32, Duration)>,
    local: Option<Body>,
    /// Where the last step left the avatar; anything else means that it was moved.
    placed: [f32; 2],
    inputs: VecDeque<(u32, Keys, [f32; 2])>,
    next_input: u32,
    left_over: u32,
    /// The frame before this one.
    last: Option<Duration>,
    abilities: Vec<(String, u8)>,
    /// When each firing ability may fire again, by its name.
    reloads: BTreeMap<String, Duration>,
    next_punch: Duration,
    /// Own shots the server has not heard of.
    shots: Vec<Shot>,
    /// Everyone's shots as they are seen.
    pub flights: crate::dungeon_shots::Shots,
    /// The window that starts a dungeon. A new world closes it.
    pub start: crate::dungeon_start::DungeonStart,
}

impl Dungeon {
    /// What stays when a new world replaces this one: the server may send it before the map.
    pub fn carry(&mut self) -> Self {
        Self { names: std::mem::take(&mut self.names), souls: self.souls, bosses: self.bosses, ..Self::default() }
    }
    fn server_time(&self, now: Duration) -> Option<u32> {
        let (time, at) = self.clock?;
        Some(time.wrapping_add(u32::try_from(now.saturating_sub(at).as_millis()).unwrap_or(u32::MAX)))
    }
    pub fn receive_events(&mut self, events: Events) {
        if self.events.len() >= MAX_EVENTS {
            self.events.pop_front();
        }
        self.events.push_back(events);
    }
    /// `140abe9b0`. `name` finds the avatar with a net id; only those are listed.
    pub fn receive_snapshot(
        &mut self,
        new: Snapshot,
        now: Duration,
        local: Option<(i32, Scene)>,
        name: impl Fn(i32) -> Option<String>,
    ) {
        let (time, players) = (new.time, new.players.clone());
        if !self.timeline.add(new) {
            return;
        }
        self.clock = Some((time.saturating_sub(DELAY), now));
        let own = |p: &PlayerState| local.as_ref().is_some_and(|l| l.0 == i32::from(p.net_id));
        self.members = players
            .iter()
            .filter_map(|p| {
                let name = name(p.net_id.into())?;
                Some(Member { net_id: p.net_id, name, local: own(p), health: p.health, lives: p.lives })
            })
            .collect();
        if let (Some(state), Some((_, scene))) = (players.iter().copied().find(own), local) {
            self.reconcile(state, scene);
        }
    }
    /// `140abd7b0`: the server's result for an input we predicted. Two pixels are forgiven; more
    /// starts from the server's place and repeats the inputs it has not seen.
    fn reconcile(&mut self, state: PlayerState, scene: Scene) {
        let Some(at) = self.inputs.iter().position(|i| i.0 == state.input) else { return };
        let Some(body) = &mut self.local else { return };
        self.inputs.drain(..at);
        let place = state.at.map(f32::from);
        let predicted = self.inputs[0].2;
        if (predicted[0] - place[0]).hypot(predicted[1] - place[1]) < 2. {
            return;
        }
        body.restore(&state);
        self.inputs[0].2 = place;
        let walls: Vec<_> = self.npcs.values().filter_map(Npc::wall).collect();
        for (_, keys, after) in self.inputs.iter_mut().skip(1) {
            body.step(*keys, &scene, &walls, &mut Vec::new());
            *after = body.at;
        }
        // `placed` stays: the avatar has not moved by itself, the next step places it.
    }

    /// One frame. `None` for the avatar while it is not in the world yet.
    pub fn update(&mut self, now: Duration, local: Option<Local>) -> Frame {
        let mut frame = Frame::default();
        let Some(time) = self.server_time(now) else { return frame };
        while self.events.front().is_some_and(|e| e.time <= time) {
            if let Some(events) = self.events.pop_front() {
                self.apply(events, local.as_ref().map(|l| l.net_id), &mut frame);
            }
        }
        if let Some((shown, passed)) = self.timeline.at(time) {
            for state in &shown.objects {
                self.set_state(state);
            }
            let own = local.as_ref().map(|l| l.net_id);
            let others = shown.players.into_iter().filter(|p| Some(i32::from(p.net_id)) != own);
            frame.remotes = others.map(|p| (p, passed)).collect();
        }
        let ms = now.as_millis().saturating_sub(self.last.unwrap_or(now).as_millis()).min(1000) as u32;
        self.last = Some(now);
        frame.seconds = ms as f32 / 1000.;
        for npc in self.npcs.values_mut() {
            npc.advance(ms as f32);
        }
        self.follow_parents();
        self.left_over = (self.left_over + ms).min(CATCH_UP);
        if let Some(local) = &local {
            self.step_local(local, &mut frame);
        } else {
            self.left_over %= STEP;
        }
        if !self.shots.is_empty() {
            // The server reads our shots on its own clock, which is ahead of what is shown.
            frame.packets.push((shots_packet(time.wrapping_add(DELAY), &self.shots), true));
            self.shots.clear();
        }
        frame
    }
    fn step_local(&mut self, local: &Local, frame: &mut Frame) {
        let half = local.scene.size.map(|v| v * 0.5);
        let middle = [local.position[0] + half[0], local.position[1] + half[1]];
        let body = self.local.get_or_insert_with(|| Body::new(middle, local.facing_left));
        if self.placed != local.position {
            body.at = middle;
        }
        let walls: Vec<_> = self.npcs.values().filter_map(Npc::wall).collect();
        while self.left_over >= STEP {
            self.left_over -= STEP;
            // `140527650`: a stunned or frozen avatar gives no input, and nothing is simulated.
            if body.rest() || local.frozen {
                continue;
            }
            let mut keys = local.keys;
            if !keys.left && !keys.right && body.left != local.facing_left {
                // Turned by a punch: one key press turns the simulated body as well.
                if local.facing_left { keys.left = true } else { keys.right = true }
            }
            let id = self.next_input;
            self.next_input = self.next_input.wrapping_add(1);
            body.step(keys, &local.scene, &walls, &mut frame.touched);
            frame.stepped = true;
            if self.inputs.len() >= MAX_INPUTS {
                self.inputs.pop_front();
            }
            self.inputs.push_back((id, keys, body.at));
            frame.packets.push((input_packet(id, keys), false));
        }
        self.placed = [body.at[0] - half[0], body.at[1] - half[1]];
    }
    /// The simulated avatar: its upper left corner and the body itself.
    pub fn body(&self) -> Option<([f32; 2], &Body)> {
        self.local.as_ref().map(|body| (self.placed, body))
    }

    /// `140abb0b0`, in its order.
    fn apply(&mut self, events: Events, local: Option<i32>, frame: &mut Frame) {
        for id in events.deleted {
            if let Some(npc) = self.npcs.remove(&id)
                && let Some(block) = npc.look.pieces
            {
                frame.deaths.push((npc.at, block));
            }
        }
        for new in events.added {
            // An unknown name (a newer server) draws nothing.
            let look = self.names.name(NPCS, new.kind).and_then(crate::npc_renderers::look);
            let Some(look) = look else { continue };
            let mut npc = Npc::new(look, new.at.map(f32::from), new.left);
            npc.parent = new.parent;
            self.npcs.insert(new.net_id, npc);
        }
        let names = &self.names;
        let find = |kind| names.name(EFFECTS, kind).and_then(crate::dungeon_shots::effect);
        self.flights.receive(&events.shots, local, find);
        for new in events.abilities.iter().filter(|a| local == Some(a.net_id.into())) {
            if let Some(name) = self.names.name(ABILITIES, new.kind).map(str::to_owned) {
                self.learn(crate::dungeon_view::abilities(), &name, new.level.clamp(1, MAX_LEVEL));
            }
        }
        for (id, at) in events.moved {
            let at = at.map(f32::from);
            match &mut self.local {
                Some(body) if local == Some(id.into()) => body.at = at,
                _ => frame.moved.push((id, at)),
            }
        }
        for state in &events.fixed {
            self.set_state(state);
        }
    }
    /// `XMLNPC::SetState` (`140a010c0`).
    fn set_state(&mut self, state: &ObjectState) {
        let Some(npc) = self.npcs.get_mut(&state.net_id) else { return };
        if npc.parent == u8::MAX || !npc.look.attached {
            npc.at = state.at.map(f32::from);
            npc.left = state.left;
        }
        npc.health = f32::from(state.health) / 255.;
        npc.set_state(state.state);
    }
    /// What hangs on another NPC moves with it.
    fn follow_parents(&mut self) {
        let places: BTreeMap<u8, _> = self.npcs.iter().map(|(id, n)| (*id, (n.at, n.left))).collect();
        for npc in self.npcs.values_mut().filter(|n| n.look.attached && n.parent != u8::MAX) {
            if let Some(&(at, left)) = places.get(&npc.parent) {
                (npc.at, npc.left) = (at, left);
            }
        }
    }

    // ------------------------------------------------------------ punch

    /// `SpecialAbilitySystem::AddSpecialAbility` (5.43 `140c0e640`, unverified in 5.63): a new
    /// ability pushes out the one in its slot.
    fn learn(&mut self, kinds: &Abilities, name: &str, level: u8) {
        if let Some(known) = self.abilities.iter_mut().find(|a| a.0 == name) {
            known.1 = level;
            return;
        }
        let Some(new) = kinds.get(name) else { return };
        if let Some(slot) = &new.slot {
            self.abilities.retain(|(old, _)| kinds.get(old).is_none_or(|k| k.slot.as_ref() != Some(slot)));
        }
        if !new.temporary {
            self.abilities.push((name.to_owned(), level));
        }
    }
    /// NPCs that must die before the way on opens (`MustKillNPC`).
    pub fn left_to_kill(&self) -> usize {
        self.npcs.values().filter(|n| n.look.must_kill).count()
    }
    /// `UsedDungeonPunch` (5.43 `140b91f10`, unverified in 5.63) needs such an NPC and a life.
    pub fn can_punch(&self) -> bool {
        self.left_to_kill() > 0 && self.members.iter().find(|m| m.local).is_none_or(|m| m.lives > 0)
    }
    /// Fires what the local avatar owns from `middle` at `target`; at most every 200 ms.
    pub fn punch(&mut self, local: i32, middle: [f32; 2], target: [f32; 2], seed: u8, now: Duration) {
        self.fire(crate::dungeon_view::abilities(), local, [middle, target], seed, now);
    }
    fn fire(&mut self, kinds: &Abilities, local: i32, way: [[f32; 2]; 2], seed: u8, now: Duration) {
        if now < self.next_punch {
            return;
        }
        let [middle, target] = way;
        self.next_punch = now + Duration::from_millis(200);
        let left = target[0] < middle[0];
        // CalculateDefaultHandSpotRoot (5.43 `140a28ef0`) at 16 px ahead and 16 below.
        let hand = [middle[0] + if left { -9. } else { 9. }, middle[1] + 2.];
        for (name, level) in &self.abilities {
            let Some(ability) = kinds.get(name) else { continue };
            let parts = ability.parts.iter().map(|p| (p, 1));
            for (name, level) in parts.chain([(name, *level)]) {
                let Some(Kind::Fire { reload, effects }) = kinds.get(name).map(|a| &a.kind) else { continue };
                if self.reloads.get(name).is_some_and(|&at| now < at) || effects.is_empty() {
                    continue;
                }
                self.reloads.insert(name.clone(), now + *reload);
                let effect = &effects[usize::from(level.saturating_sub(1)) % effects.len()];
                let Some(kind) = self.names.number(EFFECTS, effect) else { continue };
                if self.shots.len() < MAX_STATES {
                    let [from, to] = [hand, target].map(|p| p.map(|v| v.max(0.) as u16));
                    // The original leaves the direction byte at 0; the effect turns by its target.
                    let shot = Shot { seed, kind, from, to, left: false, parent: local as u8 };
                    self.shots.push(shot);
                    if let Some(effect) = crate::dungeon_shots::effect(effect) {
                        self.flights.start(effect, &shot);
                    }
                }
            }
        }
    }

    // ------------------------------------------------------------ text

    /// The line over the timer. A boss shows its health (5.43 `140b57140`, unverified in 5.63),
    /// other rooms how many monsters are left (`140562b30`).
    pub fn text(&self) -> String {
        let bosses = || self.npcs.values().filter_map(|n| Some((n.look.boss.as_deref()?, n.health)));
        if let Some((name, _)) = bosses().next_back() {
            let health: f32 = bosses().map(|b| b.1).sum();
            let percent = (health / self.bosses.max(1) as f32 * 100.).ceil();
            let colour = match percent {
                p if p < 20. => '4',
                p if p < 50. => '8',
                _ => '2',
            };
            return format!("{name}: `{colour}{}%``", percent as i32);
        }
        match self.left_to_kill() {
            0 => String::new(),
            1 => "1 Monster Remaining".into(),
            n => format!("{n} Monsters Remaining"),
        }
    }
}

#[cfg(test)]
#[path = "dungeon_tests.rs"]
mod tests;
