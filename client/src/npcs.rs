//! World NPCs of game packet 34: ghosts, ghost jars, bee swarms, blasts, the pinata, turkeys.
//! 5.63 ClientNPCList::Add 140820370, Die 140820770, GotPacket 140821220 (one NPC 140820fc0),
//! HandlePlayerPunch 140821550, Render 140821910, Update 140822a20, HandleNPCEvent 140550390.
//! Names from 5.43. See docs/research/npcs.md.
use crate::{
    assets::TextureData,
    avatar::Camera,
    particle_v2::Emit,
    particles::{Add, Particles, sprite, toward},
    projectiles::{self, BOSS_SHEET, SHOT_SHEET, TURKEY_BOSS},
    render::Canvas,
};
use std::collections::HashMap;

pub const JAR: u8 = 2;
pub const BEES: u8 = 3;
pub const TENTACLE: u8 = 5;
pub const BLAST: u8 = 8;
pub const PINATA: u8 = 9;
pub const MACHINE: u8 = 10;
pub const BOSS_GHOST: u8 = 11;
pub const TURKEY: u8 = 14;
pub const TRICKSTER: u8 = 15;
pub const MINION: u8 = 18;
/// XmlClientNPC: drawn as a file of `GameData/NPCRenderers` says (`npc_renderers.rs`).
pub const XML: u8 = 21;
/// The file that shows an item, the one in the variable `intval2`.
const HIDDEN_OBJECT: &str = "HiddenObject";
/// Packet 34 names no state for a file's machines, and those marked `ServerOnly` never advance
/// here (ItemRenderData::Update 140a14280), so nothing bound to a state plays or shows.
const NO_STATE: u8 = 254;
/// `ClientNPCList::Add` stops growing the list at this many.
const LIMIT: usize = 106;

const GHOSTS: &str = "game/ghast.rttex";
const BOSS: &str = "game/slobby_page1.rttex";
const MINIONS: &str = "game/tiles_page16.rttex";
pub const ASSETS: [&str; 5] = [GHOSTS, BOSS, MINIONS, BOSS_SHEET, SHOT_SHEET];
const PINATA_ITEM: u16 = 718;
const JAR_ITEM: u16 = 3720;
const MACHINE_ITEM: u16 = 6082;
const TURKEY_ITEM: u16 = 7368;
pub const ITEMS: [u16; 4] = [PINATA_ITEM, JAR_ITEM, MACHINE_ITEM, TURKEY_ITEM];

/// IsAGhost 14063cef0.
pub fn is_ghost(kind: u8) -> bool {
    matches!(kind, 1 | 4 | 6 | 7 | BOSS_GHOST | 12)
}
/// CanSeeGhosts 14065a2e0, by face item.
pub fn sees_ghosts(face: u16) -> bool {
    matches!(face, 3710 | 4552)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Npc {
    pub kind: u8,
    pub id: u8,
    pub pos: [f32; 2],
    pub dest: [f32; 2],
    /// `m_intval1`, `m_intval2`: state and countdown, by type.
    pub a: i32,
    pub b: i32,
    /// `m_floatval`: speed, a blast's angle, or a jar's timer.
    pub speed: f32,
    /// `m_floatval2`: the client's own timer.
    pub timer: f32,
    pub facing_left: bool,
    /// Seconds the turkey boss still flashes after a hit (`projectiles.rs`).
    pub hurt: f32,
    /// A beach enemy's sprites (`projectiles.rs`).
    pub puffs: Vec<projectiles::Puff>,
    /// `NPCType` of the file of an `XML` NPC; `None` until `NpcList::name` looked it up.
    pub file: Option<String>,
}

/// The local avatar as the NPCs see it.
#[derive(Clone, Copy, Debug)]
pub struct Victim {
    pub center: [f32; 2],
    pub position: [f32; 2],
    pub size: [f32; 2],
    /// Not an invisible moderator, not already killed, over a tile that is not the main door.
    pub vulnerable: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Touch {
    /// NetAvatar::OnTouchedDeadly without a tile.
    Deadly,
    /// NetAvatar::OnGrowgaBump away from this point.
    Bump([f32; 2]),
}

/// One decoded packet-34 header.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Event {
    pub event: u8,
    pub npc: Fields,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fields {
    pub kind: u8,
    pub id: u8,
    pub pos: [f32; 2],
    pub dest: [f32; 2],
    pub a: i32,
    pub b: i32,
    pub speed: f32,
}
impl Fields {
    /// Position, destination, two integers and the speed are laid out alike in a list row
    /// and, apart from their offsets, in the header.
    fn read(kind: u8, id: u8, data: &[u8], [speed, a, b]: [usize; 3]) -> Result<Self, String> {
        let word = |i: usize| -> Result<[u8; 4], String> {
            data.get(i..i + 4).and_then(|b| b.try_into().ok()).ok_or_else(|| "truncated NPC".into())
        };
        let float = |i| -> Result<f32, String> {
            let v = f32::from_le_bytes(word(i)?);
            if v.is_finite() && v.abs() < 1e7 { Ok(v) } else { Err("invalid NPC coordinate".into()) }
        };
        Ok(Self {
            kind,
            id,
            pos: [float(0)?, float(4)?],
            dest: [float(8)?, float(12)?],
            speed: float(speed)?,
            a: i32::from_le_bytes(word(a)?),
            b: i32::from_le_bytes(word(b)?),
        })
    }
}
impl Event {
    pub fn read(header: &[u8]) -> Result<Self, String> {
        let [_, kind, id, event, ..] = *header else { return Err("truncated NPC packet".into()) };
        let body = header.get(0x18..).ok_or("truncated NPC packet")?;
        Ok(Self { event, npc: Fields::read(kind, id, body, [16, 20, 24])? })
    }
    /// SendNPCPacket 14056a7c0 event 8: the punched point and the puncher's centre.
    fn punch(id: u8, at: [f32; 2], from: [f32; 2]) -> Vec<u8> {
        let mut b = vec![0; 61];
        b[0] = 4;
        b[4] = 34;
        b[6] = id;
        b[7] = 8;
        for (offset, v) in [(28, at[0]), (32, at[1]), (36, from[0]), (40, from[1])] {
            b[offset..offset + 4].copy_from_slice(&v.to_le_bytes());
        }
        b
    }
}

/// The NPCs, and the newer emitters they started since the session last took them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NpcList(pub Vec<Npc>, pub Vec<Emit>);

impl NpcList {
    pub fn get(&self, id: u8) -> Option<&Npc> {
        self.0.iter().find(|n| n.id == id)
    }

    /// Event 0: `u8` count, then 30-byte rows. Replaces the list.
    pub fn load(&mut self, extension: &[u8]) -> Result<(), String> {
        let (&count, rows) = extension.split_first().ok_or("empty NPC list")?;
        if rows.len() != usize::from(count) * 30 {
            return Err("invalid NPC list size".into());
        }
        self.0 = rows
            .chunks_exact(30)
            .map(|row| {
                let f = Fields::read(row[0], row[1], &row[2..], [24, 16, 20])?;
                Ok(Npc::from(f))
            })
            .collect::<Result<_, String>>()?;
        Ok(())
    }

    /// Every event but the list and the player effects (5). `blaster` starts the effect timer
    /// of the blaster (item action 93) under a point, and is false where there is none.
    pub fn receive(&mut self, event: Event, particles: &mut Particles, blaster: impl FnMut([f32; 2]) -> bool) {
        let f = event.npc;
        match event.event {
            1 => self.remove(f.id),
            2 => self.add(f, particles, blaster),
            4 => {
                // The ghost and the jar both go; `kind` is the jar's ID here.
                self.0.retain(|n| {
                    let ghost = n.id == f.id && is_ghost(n.kind) && n.kind != BOSS_GHOST;
                    let jar = n.id == f.kind && matches!(n.kind, JAR | MACHINE);
                    if (ghost || jar) && n.id == f.kind && f.b != 4 {
                        particles.add(0x2c, n.pos, Add { value: 1., ..Add::default() });
                    }
                    !(ghost || jar)
                });
            }
            7 => {
                if let Some(n) = self.0.iter_mut().find(|n| n.id == f.id) {
                    n.pos = f.pos;
                    die(n, particles, &mut self.1);
                }
                self.remove(f.id);
            }
            _ => {
                for n in self.0.iter_mut().filter(|n| n.id == f.id) {
                    if projectiles::owns(n.kind) {
                        projectiles::receive(n, event, &mut self.1);
                    } else {
                        n.receive(event, particles);
                    }
                }
            }
        }
    }
    /// UpdateRenderOptions 140a03d00: gives new `XML` NPCs the file their first integer names.
    /// `names` is the server's list. True when one of them shows an item.
    pub fn name(&mut self, names: &[u8], proto: u32) -> bool {
        let mut shows = false;
        for n in self.0.iter_mut().filter(|n| n.kind == XML && n.file.is_none()) {
            n.file = Some(file_name(n.a as u8, names, proto));
            shows |= n.item().is_some();
        }
        shows
    }
    /// The items the NPCs show, whose sheets the world itself may not use.
    pub fn items(&self) -> impl Iterator<Item = u16> + '_ {
        self.0.iter().filter_map(Npc::item)
    }
    fn remove(&mut self, id: u8) {
        if let Some(i) = self.0.iter().position(|n| n.id == id) {
            self.0.remove(i);
        }
    }

    fn add(&mut self, f: Fields, particles: &mut Particles, mut blaster: impl FnMut([f32; 2]) -> bool) {
        let mut new = Npc::from(f);
        projectiles::added(&mut new, particles.rand());
        // An NPC with the same ID is replaced, whatever its type.
        if let Some(old) = self.0.iter_mut().find(|n| n.id == f.id) {
            *old = new;
        } else if self.0.len() < LIMIT {
            self.0.push(new);
        } else {
            return;
        }
        match f.kind {
            BEES => {
                for _ in 0..6 {
                    particles.add(0xc5, f.pos, Add { angle: -10., value2: f.id.into(), ..Add::default() });
                }
            }
            BLAST | TRICKSTER if blaster(f.pos) => {
                let center = f.pos.map(|v| (v / 32.).floor() * 32. + 16.);
                particles.sounds.push(("audio/flame_go.wav", center));
            }
            _ => {}
        }
    }

    pub fn tick(&mut self, dt: f32, victim: Option<Victim>, particles: &mut Particles) -> Vec<Touch> {
        let mut touches = Vec::new();
        if !dt.is_finite() || dt <= 0. {
            return touches;
        }
        let Self(npcs, emits) = self;
        npcs.retain_mut(|n| {
            if projectiles::owns(n.kind) {
                projectiles::tick(n, dt, victim, particles.rand(), emits, &mut touches)
            } else {
                n.tick(dt, victim, particles, &mut touches)
            }
        });
        touches
    }

    /// HandlePlayerPunch: the first NPC in reach takes the punch. Returns the packet to send.
    /// `hand` and `back` are the worn items, `player` the avatar's corner and centre.
    pub fn punch(
        &self,
        at: [f32; 2],
        [corner, center]: [[f32; 2]; 2],
        [hand, back]: [u16; 2],
        punch_type: i32,
    ) -> Option<Vec<u8>> {
        self.0.iter().find_map(|n| {
            // The boss has a check of its own, 1409f42f0, with the same reach.
            if !matches!(n.kind, PINATA | TURKEY | TURKEY_BOSS | MINION | XML)
                && !(is_ghost(n.kind) && n.kind != BOSS_GHOST && hand == 6086 && back == 3714)
            {
                return None;
            }
            // PUNCH_TYPE_TURKEY_SUCKER takes anything between the avatar and the point.
            if matches!(n.kind, TURKEY | MINION) && punch_type == 177 {
                let inside = (0..2).all(|i| {
                    let (mut low, mut high) = (corner[i].min(at[i]), corner[i].max(at[i]));
                    if high - low < 32. {
                        low -= 16.;
                        high += 16.;
                    }
                    (low..=high).contains(&n.pos[i])
                });
                return inside.then(|| Event::punch(n.id, n.pos, center));
            }
            let reach = if n.kind == XML { 16. } else { 64. };
            (distance(at, n.pos) < reach).then(|| Event::punch(n.id, at, center))
        })
    }

    pub fn draw(
        &self,
        c: &mut Canvas,
        textures: &HashMap<String, TextureData>,
        camera: &Camera,
        items: &crate::items::ItemDatabase,
        face: u16,
        now: std::time::Duration,
    ) {
        for n in &self.0 {
            if projectiles::owns(n.kind) {
                projectiles::draw(n, c, textures, camera, now.as_millis() as u64);
                continue;
            }
            n.draw(c, textures, camera, items, sees_ghosts(face), now.as_millis() as u64);
        }
    }
}

/// GetNPCTypeStringById 140a1e320. SortIndexFromServer 140b0c310 numbers the names of the
/// server's list, separated by `|`, from 1 and leaves the other numbers alone. Those hold the
/// installed types in byte order from server protocol 214 on (140a1ecd1). Empty for no file.
fn file_name(id: u8, names: &[u8], proto: u32) -> String {
    let Some(at) = usize::from(id).checked_sub(1) else { return String::new() };
    if !names.is_empty()
        && let Some(name) = names.split(|&b| b == b'|').nth(at)
    {
        return String::from_utf8_lossy(name).into_owned();
    }
    let installed = (proto >= 214).then(|| crate::npc_renderers::looks().keys().nth(at));
    installed.flatten().cloned().unwrap_or_default()
}

pub(crate) fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// The effects of ClientNPCList::Die. The ParticleV2 emitters of the small turkeys (0x80, 0x222,
/// 0x223) and the trickster (0xb2, 0xdf) are not here. No file of an `XML` NPC draws anything in
/// `OnDie` (140a03360) or `OnHit` that a packet-34 NPC could show.
fn die(n: &Npc, particles: &mut Particles, emits: &mut Vec<Emit>) {
    match n.kind {
        TURKEY_BOSS => projectiles::die(n, particles, emits),
        BLAST => {
            for _ in 0..4 {
                let angle = particles.rand().float(0., 360.);
                particles.add(0xd4, n.pos, Add { angle, ..Add::default() });
            }
        }
        PINATA => {
            particles.add(0x61, n.pos, Add { value: PINATA_ITEM.into(), ..Add::default() });
        }
        BOSS_GHOST => particles.sounds.push(("audio/boo_death.wav", n.pos)),
        _ => {}
    }
}

impl From<Fields> for Npc {
    fn from(f: Fields) -> Self {
        Self {
            kind: f.kind,
            id: f.id,
            pos: f.pos,
            dest: f.dest,
            a: f.a,
            b: f.b,
            speed: f.speed,
            ..Self::default()
        }
    }
}

impl Npc {
    /// UpdateContext puts the second integer in `intval2`, which `ItemIdRender` draws.
    fn item(&self) -> Option<u16> {
        let shows = self.kind == XML && self.file.as_deref() == Some(HIDDEN_OBJECT);
        u16::try_from(self.b).ok().filter(|&id| shows && id != 0)
    }
    fn receive(&mut self, event: Event, particles: &mut Particles) {
        let f = event.npc;
        match event.event {
            3 | 6 => {
                (self.a, self.b, self.speed, self.timer, self.dest) = (f.a, f.b, f.speed, 0., f.dest);
                if event.event == 6 || self.kind == MINION {
                    self.pos = f.pos;
                } else if self.kind == BOSS_GHOST && self.b == 800 {
                    particles.sounds.push(("audio/boo_evil_laugh.wav", self.pos));
                }
            }
            9 if matches!(self.kind, TURKEY | MINION) => (self.pos, self.dest) = (f.pos, f.dest),
            9 if self.kind == PINATA => {
                for _ in 0..4 {
                    particles.add(0x18, self.pos, Add::default());
                }
            }
            _ => {}
        }
    }

    /// The step toward `dest` at `speed`, ending exactly on it.
    pub(crate) fn step(&self, dt: f32) -> [f32; 2] {
        let gap = [self.dest[0] - self.pos[0], self.dest[1] - self.pos[1]];
        let far = gap[0].hypot(gap[1]);
        if self.speed * dt <= far { gap.map(|v| v / far.max(f32::MIN_POSITIVE) * self.speed * dt) } else { gap }
    }
    pub(crate) fn walk(&mut self, by: [f32; 2]) {
        self.pos = [self.pos[0] + by[0], self.pos[1] + by[1]];
    }

    /// The bump of a tentacle or a turkey minion, at most four times a second.
    fn bump(&mut self, dt: f32, victim: Option<Victim>, touches: &mut Vec<Touch>) {
        if self.timer > 0. {
            self.timer -= dt;
        } else if victim.is_some_and(|v| distance(v.center, self.pos) < 32.) {
            self.timer = 0.25;
            touches.push(Touch::Bump(self.pos));
        }
    }

    /// False once the NPC is gone.
    fn tick(&mut self, dt: f32, victim: Option<Victim>, particles: &mut Particles, touches: &mut Vec<Touch>) -> bool {
        match self.kind {
            JAR | MACHINE => {
                self.speed += dt;
                if self.a == 0 {
                    if self.speed >= 2. {
                        self.speed -= 2.;
                        self.a = 1;
                    }
                } else if self.speed >= 5. {
                    particles.sounds.push(("audio/punch_glass.wav", self.pos));
                    return false;
                } else {
                    self.timer += dt;
                    if self.timer >= 0.1 {
                        self.timer -= 0.1;
                        // The machine's dot and bar are larger than the jar's.
                        for kind in if self.kind == JAR { [0xc1, 0xc2] } else { [0xef, 0xf0] } {
                            particles.add(kind, self.pos, Add::default());
                        }
                    }
                }
            }
            BEES => {
                self.timer = (self.timer + dt).min(1.);
                while self.timer > 0.2 {
                    let angle = particles.rand().float(0., 360.);
                    particles.add(0xc5, self.pos, Add { angle, value2: self.id.into(), ..Add::default() });
                    self.timer -= 0.2;
                }
                if self.dest != self.pos {
                    let by = self.step(dt);
                    self.walk(by);
                    particles.shift(0xc5, self.id.into(), by);
                }
            }
            // The age of its animations; it only moves when a packet says so.
            XML => self.timer += dt,
            TENTACLE if self.dest != self.pos => {
                self.bump(dt, victim, touches);
                self.walk(self.step(dt));
            }
            BLAST | TRICKSTER => {
                self.timer += dt;
                if self.timer >= 0.1 {
                    let wave = if self.kind == BLAST { 0xd4 } else { 0x114 };
                    particles.add(wave, self.pos, Add { angle: self.speed, ..Add::default() });
                    self.timer -= 0.1;
                }
                let (sin, cos) = self.speed.to_radians().sin_cos();
                self.walk([cos, sin].map(|v| v * dt * self.b as f32));
                let hit = |v: Victim| {
                    v.vulnerable
                        && (0..2).all(|i| self.pos[i] >= v.position[i] && self.pos[i] < v.position[i] + v.size[i])
                };
                if victim.is_some_and(hit) {
                    touches.push(Touch::Deadly);
                }
            }
            PINATA | TURKEY | MINION => {
                if self.kind == MINION && self.a == 0 {
                    self.bump(dt, victim, touches);
                }
                let heading = (self.dest[1] - self.pos[1]).atan2(self.dest[0] - self.pos[0]);
                toward(&mut self.pos[0], self.dest[0], heading.cos() * dt * self.speed);
                toward(&mut self.pos[1], self.dest[1], heading.sin() * dt * self.speed);
            }
            kind if is_ghost(kind) && self.dest != self.pos => {
                let arrives = distance(self.pos, self.dest) < self.speed * dt;
                self.walk(self.step(dt));
                if !arrives {
                    self.facing_left = self.dest[0] < self.pos[0];
                }
                if self.b > 0 && (self.a == 0 || kind == BOSS_GHOST) {
                    self.b -= (dt * 1000.) as i32;
                    if kind == BOSS_GHOST && matches!(self.b, 501..=599 | 801..=899) {
                        self.b = 0;
                    }
                }
            }
            _ => {}
        }
        true
    }

    /// Texture, 32 px cell (a boss cell is a quarter of its sheet), tint and mirroring of the
    /// ghosts. `None` while the player cannot see them.
    fn ghost_look(&self, sees: bool, blink: u32) -> Option<([u32; 2], [u8; 4])> {
        if !sees && !matches!(self.kind, 6 | 7) {
            return None;
        }
        let column = if self.a != 0 { 3 } else if self.b > 0 { 2 } else { blink };
        let row = match self.kind {
            6 => 1,
            7 => 2,
            12 => 3,
            _ => 0,
        };
        let tint = match (self.kind, sees) {
            (4, _) => [255, 128, 0, 128],
            (_, false) => [255, 255, 255, 30],
            _ => [255, 255, 255, 128],
        };
        Some(([column, row], tint))
    }

    fn draw(
        &self,
        c: &mut Canvas,
        textures: &HashMap<String, TextureData>,
        camera: &Camera,
        items: &crate::items::ItemDatabase,
        sees: bool,
        ms: u64,
    ) {
        const WHITE: [u8; 4] = [255; 4];
        let blink = (ms / 100 % 2) as u32;
        let item = |id: u16| {
            let item = items.records.get(id as usize)?;
            let texture = textures.get(&format!("game/{}", String::from_utf8_lossy(&item.texture)))?;
            Some((texture, [u32::from(item.texture_x), u32::from(item.texture_y)], item))
        };
        // The turkeys turn around in a charge: at 64 px/s and more they are mirrored.
        let turned = if self.speed >= 64. { self.pos[0] >= self.dest[0] } else { self.dest[0] > self.pos[0] };
        match self.kind {
            JAR | MACHINE => {
                let id = if self.kind == JAR { JAR_ITEM } else { MACHINE_ITEM };
                let Some((t, mut cell, _)) = item(id) else { return };
                let (mut at, mut angle) = (self.pos, 0.);
                if self.a == 0 {
                    // The closed jar shakes harder the longer it waits. RandomRangeFloat draws
                    // are cosmetic, so the clock supplies them.
                    let shake = |salt: u64| {
                        let mut r = (ms / 16).wrapping_mul(0x9e37_79b9).wrapping_add(salt * 0x85eb_ca6b);
                        r ^= r >> 13;
                        ((r % 2001) as f32 / 1000. - 1.) * self.speed
                    };
                    at = [at[0] + shake(1), at[1] + shake(2)];
                    angle = shake(3) * 10.;
                } else {
                    cell[usize::from(self.kind == JAR)] += 1;
                    at[1] += self.timer * 20.;
                }
                sprite(c, t, camera, cell, at, [1.; 2], WHITE, angle, false);
            }
            TENTACLE => {
                let Some(t) = textures.get("game/particles.rttex") else { return };
                let cell = [13 + u32::from(ms % 200 > 100), 10];
                sprite(c, t, camera, cell, self.pos, [1.; 2], WHITE, 0., false);
            }
            PINATA => {
                let Some((t, cell, _)) = item(PINATA_ITEM) else { return };
                let angle = if distance(self.pos, self.dest) <= 10. {
                    ((ms % 2000) as f32 / 2000. * std::f32::consts::TAU).sin() * 10.
                } else if self.pos[0] <= self.dest[0] {
                    (360 - ms % 360) as f32
                } else {
                    (ms % 360) as f32
                };
                let scale = 1.9 - self.a as f32 / 100.;
                sprite(c, t, camera, cell, self.pos, [scale; 2], WHITE, angle, false);
            }
            TURKEY => {
                let Some((t, mut cell, item)) = item(TURKEY_ITEM) else { return };
                // `audio_volume` holds m_effectTimeMS.
                cell[0] += (ms / u64::from(item.audio_volume.max(1)) % 2) as u32;
                sprite(c, t, camera, cell, self.pos, [1.; 2], WHITE, 0., turned);
            }
            MINION => {
                let Some(t) = textures.get(MINIONS) else { return };
                sprite(c, t, camera, [26 + (ms % 2) as u32, 8], self.pos, [1.; 2], WHITE, 0., turned);
            }
            XML => {
                if let Some(id) = self.item() {
                    let Some((t, cell, _)) = item(id) else { return };
                    sprite(c, t, camera, cell, self.pos, [1.; 2], WHITE, 0., false);
                    return;
                }
                let look = self.file.as_deref().and_then(crate::npc_renderers::look);
                let Some(look) = look else { return };
                let mut npc = crate::npc_renderers::Npc::new(look, self.pos, false);
                npc.set_state(NO_STATE);
                npc.advance(self.timer * 1000.);
                // Render 140a03730 runs the list "Render" only, and NPCHealthBarRender draws
                // nothing for an NPC without a health component (5.43 only, 1410b2ae0).
                for layer in npc.layers(false) {
                    if !layer.file.ends_with("gui_event_npchealth_bar.rttex") {
                        layer.draw(c, textures, camera, WHITE);
                    }
                }
            }
            BOSS_GHOST if sees => {
                let Some(t) = textures.get(BOSS) else { return };
                let column = blink + if self.b > 500 { 2 } else { 0 };
                let row = u32::from(matches!(self.b, 1..=500) || self.b > 800);
                let [w, h] = [t.original_width as f32 / 4., t.original_height as f32 / 4.];
                let center = camera.project(self.pos);
                let [dw, dh] = [w * camera.zoom, h * camera.zoom];
                c.blit_rotated(
                    t,
                    crate::render::Rect { x: column as f32 * w, y: row as f32 * h, w, h },
                    crate::render::Rect { x: center[0] - dw * 0.5, y: center[1] - dh * 0.5, w: dw, h: dh },
                    [255, 255, 255, 128],
                    self.facing_left,
                    0.,
                    center,
                );
            }
            kind if is_ghost(kind) && kind != BOSS_GHOST => {
                let Some(t) = textures.get(GHOSTS) else { return };
                let Some((cell, tint)) = self.ghost_look(sees, blink) else { return };
                sprite(c, t, camera, cell, self.pos, [1.; 2], tint, 0., self.facing_left);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
#[path = "npc_tests.rs"]
mod tests;
