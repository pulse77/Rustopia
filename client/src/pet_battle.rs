//! Pet battles: 5.43 `ClientPetBattle` and the battle half of `PetRenderData`, whose float
//! constants all occur in the matched 5.63 functions. The packet handler is 5.63 140550660,
//! `Init` 14082ac10. Pet powers come from the installed game's `BattlePets.xml`.
//! See docs/research/pet-battles.md for the layout and what is missing.
use crate::{
    avatar::{Camera, Player, Players},
    emotes::Rand,
    items::ItemDatabase,
    particle_v2::Emit,
    particles::toward,
    pets::{Owner, Pet, Puff},
    render::{Action, Canvas, Hit, Rect, Resources},
};
use std::{
    collections::{BTreeMap, HashMap},
    sync::OnceLock,
    time::Duration,
};

/// The item whose pet is chosen by the server (event 0).
pub const LEASH: u16 = 0xde0;
/// The swap button, and the sheet whose cell (14, 2) darkens a slot that cannot be used.
const SWAP_ITEM: u16 = 482;
const GREY_ITEM: u16 = 0x12a;
/// The item the "counting sheep" weather drops.
pub const SHEEP: u16 = 0xf30;
const GROWTOPIAN: u16 = 0x578;
const STATIC_BOLT: u16 = 0x10c6;
const LIMIT: usize = 64;

/// The `ePetStatusType` values this client looks at.
mod status {
    pub const DODGE: u32 = 2;
    pub const BURNING: u32 = 3;
    pub const STUNNED: u32 = 6;
    pub const INFECTED: u32 = 0xb;
    pub const DISCO: u32 = 0xc;
    pub const FROZEN: u32 = 0xd;
    pub const GROW: u32 = 0x10;
    pub const DOOMED: u32 = 0x13;
    pub const RUSH: u32 = 0x16;
    pub const MIRED: u32 = 0x17;
    pub const MIGHT: u32 = 0x19;
    pub const CORROSION: u32 = 0x1b;
    pub const MELTED: u32 = 0x1c;
    pub const ENTHRALLED: u32 = 0x1d;
    pub const TOASTY: u32 = 0x20;
    pub const FAST_COOLDOWN: u32 = 0x28;
    pub const SHEEP: u32 = 0x2d;
    pub const STATIC: u32 = 0x32;
    pub const ETHEREAL: u32 = 0x33;
    pub const EXTEND: u32 = 0x36;
    pub const WEBBED: u32 = 0x39;
}

// ---------------------------------------------------------------- definitions

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Power {
    Attack,
    Passive,
    Special,
    Other,
}
#[derive(Debug)]
pub struct Animation {
    pub file: String,
    /// Idle, attack, hit and dead: milliseconds a frame lasts, and its cells.
    pub clips: [(u32, Vec<[i32; 2]>); 4],
}
#[derive(Debug)]
pub struct Def {
    pub item: u16,
    pub power_name: String,
    /// Earth, fire, air, water.
    pub element: u8,
    pub power: Power,
    pub flags: u32,
    /// `ePetPowerAnim`.
    pub anim: u8,
    pub shot: i32,
    pub hit: i32,
    /// `PowerParticleV2`. `HitParticleV2` is in the file too, but the original never passes it on.
    pub emitter: u32,
    pub sound: String,
    pub hit_sound: String,
    pub animation: Option<Animation>,
    pub cage: Option<CageIcon>,
}
/// The pet's picture in a Battle Pet Cage, drawn over the whole tile.
#[derive(Debug)]
pub struct CageIcon {
    pub file: String,
    pub size: [u32; 2],
    pub frame: [u32; 2],
}
/// Needs a file and a frame size above zero; `frame` is 0,0 without one.
fn cage_icon(body: &str) -> Option<CageIcon> {
    let (head, _) = *elements(body, "CageIcon").first()?;
    let pair = |name: &str| -> Option<[u32; 2]> {
        let (x, y) = attribute(head, name)?.split_once(',')?;
        Some([x.trim().parse().ok()?, y.trim().parse().ok()?])
    };
    let file = attribute(head, "file").filter(|f| !f.is_empty())?.to_owned();
    let size = pair("frameSize").unwrap_or([32; 2]);
    (size[0] > 0 && size[1] > 0).then(|| CageIcon { file, size, frame: pair("frame").unwrap_or_default() })
}

fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let rest = &tag[tag.find(&format!("{name}=\""))? + name.len() + 2..];
    Some(&rest[..rest.find('"')?])
}
/// The text of the first `<name>` element, without its quotes.
fn text(body: &str, name: &str) -> String {
    let start = format!("<{name}>");
    let inner = body.find(&start).and_then(|at| {
        let rest = &body[at + start.len()..];
        Some(rest[..rest.find("</")?].trim())
    });
    let inner = inner.unwrap_or_default();
    let inner = inner.strip_prefix('"').and_then(|v| v.strip_suffix('"')).unwrap_or(inner);
    inner.replace("&apos;", "'").replace("&quot;", "\"").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
}
/// The parts between each `<tag ...` and its closing tag: (attributes, body).
fn elements<'a>(xml: &'a str, tag: &str) -> Vec<(&'a str, &'a str)> {
    let (open, close) = (format!("<{tag} "), format!("</{tag}>"));
    let mut out = Vec::new();
    for part in xml.split(open.as_str()).skip(1) {
        let Some((head, body)) = part.split_once('>') else { continue };
        out.push((head, body.split(close.as_str()).next().unwrap_or_default()));
    }
    out
}
fn animation(body: &str) -> Option<Animation> {
    let (head, body) = *elements(body, "BattleAnimation").first()?;
    let mut clips: [(u32, Vec<[i32; 2]>); 4] = Default::default();
    for (head, body) in elements(body, "Animation") {
        let Some(slot) = ["Idle", "Attack", "GetHit", "Dead"].iter().position(|n| attribute(head, "type") == Some(n))
        else {
            continue;
        };
        clips[slot].0 = attribute(head, "frameInterval").and_then(|v| v.parse().ok()).unwrap_or(0);
        clips[slot].1 = body
            .split("<Frame>")
            .skip(1)
            .filter_map(|frame| {
                let (x, y) = frame.split("</").next()?.split_once(',')?;
                Some([x.trim().parse().ok()?, y.trim().parse().ok()?])
            })
            .collect();
    }
    Some(Animation { file: attribute(head, "file")?.to_owned(), clips })
}
/// Reads `BattlePets.xml`, whose pets carry the names of the `eItemID` constants.
pub fn parse(xml: &str) -> Vec<Def> {
    let ids: HashMap<&str, u16> = include_str!("battle_pet_ids.txt")
        .lines()
        .filter_map(|line| line.split_once(' ').and_then(|(name, id)| Some((name, id.trim().parse().ok()?))))
        .collect();
    let mut plain = String::with_capacity(xml.len());
    for (i, part) in xml.split("<!--").enumerate() {
        plain.push_str(if i == 0 { part } else { part.split_once("-->").map_or("", |(_, rest)| rest) });
    }
    elements(&plain, "Pet")
        .into_iter()
        .filter_map(|(head, body)| {
            let name = attribute(head, "itemID")?;
            let number = |tag: &str| text(body, tag).parse::<i32>().unwrap_or(0);
            let index = |names: &[&str], tag: &str| {
                let value = text(body, tag);
                names.iter().position(|n| *n == value).unwrap_or(0) as u8
            };
            Some(Def {
                item: *ids.get(name.strip_prefix("ITEM_ID_")?)?,
                power_name: text(body, "PowerName"),
                element: index(&["EARTH", "FIRE", "AIR", "WATER"], "Element"),
                power: match text(body, "PowerType").as_str() {
                    "ATTACK" => Power::Attack,
                    "PASSIVE" => Power::Passive,
                    "SPECIAL" => Power::Special,
                    _ => Power::Other,
                },
                flags: number("PowerFlags") as u32,
                anim: index(
                    &[
                        "NONE", "CHARGE", "SHOOT", "SPLAT", "DANCE", "STREAM", "SPECIAL", "PUNCH", "LEAP", "HOP",
                        "HOP_SPLAT", "COMET_DROP", "SHOOT_TEAMMATE",
                    ],
                    "AnimType",
                ),
                shot: number("PowerParticle"),
                hit: number("HitParticle"),
                emitter: number("PowerParticleV2").max(0) as u32,
                sound: text(body, "PowerSound"),
                hit_sound: text(body, "PowerHitSound"),
                animation: animation(body),
                cage: cage_icon(body),
            })
        })
        .collect()
}
/// The installed game's pets, read in place once. Empty without the game.
pub fn defs() -> &'static [Def] {
    static DEFS: OnceLock<Vec<Def>> = OnceLock::new();
    DEFS.get_or_init(|| {
        let Some(path) = crate::storage::game_files("GameData/BattlePets/BattlePets.xml").next() else {
            return Vec::new();
        };
        std::fs::read_to_string(path).map(|xml| parse(&xml)).unwrap_or_default()
    })
}
pub fn def(item: u16) -> Option<&'static Def> {
    defs().iter().find(|d| d.item == item)
}

// ---------------------------------------------------------------- state

/// What a battle asks the rest of the client to do.
#[derive(Debug, Default, PartialEq)]
pub struct Reply {
    pub puffs: Vec<Puff>,
    pub emits: Vec<Emit>,
    pub sounds: Vec<(&'static str, [f32; 2])>,
    /// `Some(None)` stops the music.
    pub music: Option<Option<&'static str>>,
    /// The sky flashes white and may change, and pet sheets are needed.
    pub scene: bool,
}
impl Reply {
    fn puff(&mut self, kind: i32, at: [f32; 2], angle: f32, value: f32) {
        self.puffs.push(Puff { kind, at, angle, value, value2: 0. });
    }
    /// `ParticleSystem::LaunchPetParticle`: aimed kinds learn the way and distance to the target.
    fn launch(&mut self, kind: i32, from: [f32; 2], to: [f32; 2]) {
        const AIMED: [i32; 41] = [
            10, 21, 43, 52, 55, 57, 60, 61, 63, 68, 89, 94, 100, 103, 109, 110, 115, 122, 128, 134, 137, 143, 154,
            155, 156, 163, 174, 175, 182, 184, 186, 187, 188, 190, 237, 241, 242, 260, 290, 299, 333,
        ];
        let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
        let angle = dy.atan2(dx).to_degrees();
        match kind {
            0 => {}
            35 | 233 => self.puff(kind, from, angle, 0.),
            _ if AIMED.contains(&kind) => self.puff(kind, from, angle, dx.hypot(dy)),
            _ => self.puff(kind, from, 0., 0.),
        }
    }
    /// `LaunchPetParticleV2` (5.63 1409d1ec0): the emitter also learns where it is aimed.
    fn launch_emitter(&mut self, kind: u32, from: [f32; 2], to: [f32; 2]) {
        if kind != 0 {
            self.emits.push(Emit { target: to, ..Emit::new(kind, from) });
        }
    }
    fn sound(&mut self, file: &'static str, at: [f32; 2]) {
        if !file.is_empty() {
            self.sounds.push((file, at));
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Status {
    kind: u32,
    stacks: u8,
    ms: i32,
}

/// `m_action` of a fighting pet.
mod act {
    pub const BACK: i32 = 1;
    pub const FRONT: i32 = 2;
    pub const DEAD: i32 = 3;
    pub const CHARGE: i32 = 4;
    pub const SHOOT: i32 = 5;
    pub const STREAM: i32 = 6;
    pub const SPLAT: i32 = 7;
    pub const DANCE: i32 = 8;
    pub const HIT: i32 = 9;
    pub const PUNCH: i32 = 10;
    pub const IDLE: i32 = 11;
    pub const LEAP: i32 = 12;
    pub const HOP: i32 = 13;
    pub const HOP_SPLAT: i32 = 14;
    pub const COMET: i32 = 15;
}

#[derive(Clone, Debug)]
struct Fighter {
    name: String,
    life: i32,
    max: i32,
    /// `m_visLife`, the bar.
    shown: f32,
    powers: [u16; 3],
    cooldowns: [i32; 3],
    element: u8,
    hit_timer: f32,
    pet: Pet,
    action: i32,
    timer: f32,
    full: f32,
    start: [f32; 2],
    end: [f32; 2],
    aim: [f32; 2],
    shot: i32,
    /// `m_projectileV2`. `m_hitProjectileV2` exists too, but every caller leaves it empty.
    emitter: u32,
    hit_shot: i32,
    hit_sound: &'static str,
    punching: bool,
}

/// What `SetActionExtended` takes beside the action.
struct Move {
    action: i32,
    time: f32,
    to: [f32; 2],
    aim: [f32; 2],
    shot: i32,
    emitter: u32,
    sound: &'static str,
    hit_shot: i32,
    hit_sound: &'static str,
}

impl Fighter {
    fn set_action(&mut self, action: i32, time: f32, to: [f32; 2]) {
        self.action = action;
        self.timer = if time <= 0. { 0.01 } else { time };
        self.full = self.timer;
        self.start = self.pet.pos;
        self.end = to;
        if self.pet.flyer() && action != act::DEAD {
            self.end[1] -= if self.pet.class() == 0x1e { 32. } else { 16. };
        }
        self.shot = 0;
        self.emitter = 0;
        self.hit_shot = 0;
        self.hit_sound = "";
        self.pet.rotation = 0.;
    }
    fn perform(&mut self, m: Move, rand: &mut Rand, reply: &mut Reply) {
        self.set_action(m.action, m.time, m.to);
        if self.pet.class() == 0x1e {
            self.end[1] += 16.;
        }
        self.aim = m.aim;
        self.shot = m.shot;
        self.emitter = m.emitter;
        self.hit_shot = m.hit_shot;
        self.hit_sound = m.hit_sound;
        self.punching = false;
        let pos = self.pet.pos;
        reply.sound(m.sound, pos);
        match m.action {
            act::CHARGE | act::SHOOT => {
                self.pet.attack_time = self.timer;
                reply.launch(self.shot, self.pet.mouth(), self.aim);
                reply.launch_emitter(self.emitter, self.pet.mouth(), self.aim);
            }
            act::STREAM | act::LEAP => self.pet.attack_time = self.timer,
            act::SPLAT => {
                for _ in 0..10 {
                    let y = rand.float(pos[1] - 48., pos[1] + 16.);
                    let x = rand.float(pos[0] - 32., pos[0] + 32.);
                    reply.launch(self.shot, [pos[0], pos[1] - 8.], [x, y]);
                    let y = rand.float(pos[1] - 48., pos[1] + 16.);
                    let x = rand.float(pos[0] - 32., pos[0] + 32.);
                    reply.launch_emitter(self.emitter, [pos[0], pos[1] - 8.], [x, y]);
                }
            }
            act::DANCE => self.aim = self.end,
            act::PUNCH => {
                self.pet.attack_time = self.timer;
                self.punching = true;
            }
            // Up to the aim, then back down.
            act::HOP | act::HOP_SPLAT => {
                self.end = self.aim;
                self.aim = self.start;
                if self.pet.flyer() {
                    self.aim[1] += 32.;
                }
            }
            act::COMET => {
                self.pet.attack_time = self.timer;
                let mouth = self.pet.mouth();
                reply.launch(self.shot, [mouth[0], mouth[1] - 384.], self.aim);
                reply.launch_emitter(self.emitter, [mouth[0], mouth[1] - 384.], self.aim);
            }
            _ => {}
        }
    }
    /// `PetRenderData::UpdateInBattle`.
    fn step(&mut self, owner: &Owner, dt: f32, rand: &mut Rand, reply: &mut Reply) {
        self.timer = (self.timer - dt).max(0.);
        if self.action == act::IDLE {
            return;
        }
        if self.full <= 0. {
            self.full = 0.01;
        }
        let t = self.timer / self.full;
        let mut to: [f32; 2] = std::array::from_fn(|i| t * self.start[i] + (1. - t) * self.end[i]);
        let left = owner.left;
        let turn = |angle: f32| if left { angle } else { 360. - angle };
        match self.action {
            act::DEAD => self.pet.rotation = turn((1. - t) * 180.),
            act::HIT => {
                to[0] += if left { dt * 32. } else { dt * -32. };
                to[1] -= dt * 32.;
                self.pet.rotation = turn((self.full - self.timer) * 80.).min(359.99);
            }
            act::LEAP => {
                let height = (t * std::f32::consts::PI).sin() * (self.start[0] - self.end[0]).abs() * 0.75;
                to[1] -= height;
            }
            act::HOP | act::HOP_SPLAT if self.timer < self.full * 0.5 => self.end = self.aim,
            _ => {}
        }
        self.pet.fight(to, owner, dt);
        if self.action == act::STREAM {
            let confetti = self.shot == 68;
            for _ in 0..if confetti { 2 } else { 1 } {
                let mut aim = self.aim;
                if confetti {
                    aim[1] += rand.float(-20., 20.);
                    aim[0] += rand.float(-30., 30.);
                }
                reply.launch(self.shot, self.pet.mouth(), aim);
            }
            if !confetti {
                reply.launch_emitter(self.emitter, self.pet.mouth(), self.aim);
            }
        }
        if self.timer > 0. {
            return;
        }
        let rushed = matches!(self.action, act::CHARGE | act::LEAP);
        if self.action == act::HIT {
            self.pet.rotation = 0.;
            if !self.pet.flyer() {
                self.pet.pos[1] = self.start[1];
            }
        }
        let pos = self.pet.pos;
        if self.hit_shot != 0 {
            if rushed {
                let dy = rand.float(-10., 10.);
                let dx = rand.float(-10., 10.);
                reply.launch(self.hit_shot, pos, [pos[0] + dx, pos[1] + dy]);
            } else {
                reply.launch(self.hit_shot, self.aim, pos);
            }
            self.hit_shot = 0;
        }
        reply.sound(std::mem::take(&mut self.hit_sound), pos);
        if self.action == act::HOP_SPLAT {
            for _ in 0..10 {
                let y = rand.float(pos[1] - 32., pos[1] + 32.);
                let x = rand.float(pos[0] - 32., pos[0] + 32.);
                reply.launch(self.shot, pos, [x, y]);
                let y = rand.float(pos[1] - 32., pos[1] + 32.);
                let x = rand.float(pos[0] - 32., pos[0] + 32.);
                reply.launch_emitter(self.emitter, pos, [x, y]);
            }
        }
        if (act::BACK..=act::DEAD).contains(&self.action) {
            self.pet.pos = self.end;
        }
        if self.action != act::DEAD {
            self.action = act::IDLE;
        }
    }
}

#[derive(Clone, Debug)]
struct Side {
    /// None for a Pet Trainer tile.
    net_id: Option<i32>,
    name: String,
    owner: Owner,
    /// Milliseconds until the pets may swap.
    swap: i32,
    pets: [Fighter; 2],
    statuses: [Status; 10],
    /// The last skill and the milliseconds it stays on screen.
    skill: Option<(String, f32)>,
    queued: Option<u8>,
}
impl Side {
    /// `StacksOfStatus`.
    fn stacks(&self, kind: u32) -> i32 {
        self.statuses.iter().find(|s| s.kind == kind).map_or(0, |s| i32::from(s.stacks))
    }
    fn has(&self, kind: u32) -> bool {
        self.stacks(kind) != 0
    }
    fn dancing(&self) -> bool {
        self.has(status::DODGE) || self.has(status::DISCO)
    }
    /// `GetProperPetPos`.
    fn spot(&self, slot: usize, action: i32, rand: &mut Rand) -> [f32; 2] {
        let pet = &self.pets[slot].pet;
        let [mut dx, mut dy] = match action {
            act::BACK => [if pet.item == 0x6f6 { -48. } else { -16. }, 0.],
            act::DEAD => [-16. - 32. * slot as f32, -16.],
            _ if slot == 0 && self.dancing() => {
                let dx = rand.float(-32., 32.);
                [dx, if pet.flyer() { rand.float(-48., 16.) } else { 0. }]
            }
            _ => [16., 0.],
        };
        if self.owner.left {
            dx = -dx;
        }
        if pet.flyer() && action != act::DEAD {
            dx += rand.float(-4., 4.);
            dy += rand.float(-4., 4.);
        }
        [self.owner.feet[0] + dx, self.owner.feet[1] + dy]
    }
    fn act(&mut self, slot: usize, action: i32, rand: &mut Rand) {
        let to = self.spot(slot, action, rand);
        self.pets[slot].set_action(action, 0.5, to);
    }
    fn hold_powers(&mut self, ms: i32) {
        for c in &mut self.pets[0].cooldowns {
            *c = (*c).max(ms);
        }
    }
    /// `CalcGlobalCooldown`.
    fn global_cooldown(&self) -> i32 {
        if self.statuses.iter().any(|s| s.kind == status::FAST_COOLDOWN) { 1000 } else { 2000 }
    }
    fn add_status(&mut self, kind: u32, stacks: u8, ms: i32) {
        if kind == status::EXTEND {
            for c in self.pets[0].cooldowns.iter_mut().filter(|c| **c > 0) {
                *c = c.saturating_add(ms.saturating_mul(1000));
            }
        }
        let slot = self.statuses.iter().position(|s| s.kind == kind);
        let Some(slot) = slot.or_else(|| self.statuses.iter().position(|s| s.kind == 0)) else { return };
        self.statuses[slot] = Status { kind, stacks, ms };
        if matches!(kind, status::STUNNED | status::DISCO | status::FROZEN | status::ENTHRALLED) {
            self.hold_powers(ms);
            if kind == status::FROZEN {
                self.swap = self.swap.max(ms);
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct Battle {
    pub id: i32,
    weather: u32,
    sides: [Side; 2],
    particle_time: f32,
    every_other: bool,
    clock: f32,
    rand: Rand,
}

/// A little-endian reader over the state payload.
struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let (head, rest) = self.0.split_at_checked(n).ok_or("truncated pet battle state")?;
        self.0 = rest;
        Ok(head)
    }
    fn byte(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }
    fn int(&mut self) -> Result<i32, String> {
        Ok(i32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn string(&mut self) -> Result<String, String> {
        let n = u16::from_le_bytes(self.take(2)?.try_into().unwrap());
        Ok(String::from_utf8_lossy(self.take(usize::from(n))?).into_owned())
    }
}

/// One packet: event, `a` (+4), `b` (+8), battle (+0x2c), `c` (+0x30), `d` (+0x14), `f` (+0x28).
#[derive(Clone, Copy, Debug, Default)]
pub struct Event {
    pub event: u8,
    pub a: i32,
    pub b: i32,
    pub battle: i32,
    pub c: i32,
    pub d: i32,
    pub f: f32,
}

impl Battle {
    /// `ClientPetBattle::Init`. None when one of the players is not here.
    fn start(
        id: i32,
        data: &[u8],
        actors: &BTreeMap<i32, Player>,
        db: &ItemDatabase,
        reply: &mut Reply,
    ) -> Result<Option<Self>, String> {
        let mut r = Reader(data);
        let weather = r.int()? as u32;
        let mut sides = Vec::with_capacity(2);
        for _ in 0..2 {
            let name = r.string()?;
            let net_id = Some(r.int()?).filter(|&id| id != -1);
            let tile = [r.byte()?, r.byte()?];
            let owner = match net_id {
                Some(id) => match actors.get(&id) {
                    Some(player) => Owner::of(player, false),
                    None => return Ok(None),
                },
                None => Owner {
                    feet: [f32::from(tile[0]) * 32. + 16., f32::from(tile[1]) * 32. + 32.],
                    size: [32.; 2],
                    grounded: true,
                    resting: true,
                    ..Owner::default()
                },
            };
            let swap = r.int()?;
            let mut fighter = || -> Result<Fighter, String> {
                let name = r.string()?;
                let (life, max) = (r.int()?, r.int()?);
                let (mut powers, mut cooldowns) = ([0; 3], [0; 3]);
                for i in 0..3 {
                    let id = r.int()?;
                    powers[i] = u16::try_from(id)
                        .ok()
                        .filter(|&id| usize::from(id) < db.records.len())
                        .ok_or("pet battle power outside catalog")?;
                    cooldowns[i] = r.int()?;
                }
                let feet = owner.feet;
                reply.puff(1, [feet[0], feet[1] - 16.], 0., 1.);
                Ok(Fighter {
                    name,
                    life,
                    max,
                    shown: 0.,
                    powers,
                    cooldowns,
                    element: def(powers[0]).map_or(4, |d| d.element),
                    hit_timer: 0.,
                    pet: Pet::fighter(&db.records[usize::from(powers[0])], feet),
                    action: 0,
                    timer: 0.,
                    full: 0.,
                    start: feet,
                    end: feet,
                    aim: feet,
                    shot: 0,
                    emitter: 0,
                    hit_shot: 0,
                    hit_sound: "",
                    punching: false,
                })
            };
            let pets = [fighter()?, fighter()?];
            let mut statuses = [Status::default(); 10];
            for s in &mut statuses {
                *s = Status { kind: r.int()? as u32, stacks: r.byte()?, ms: r.int()? };
            }
            sides.push(Side { net_id, name, owner, swap, pets, statuses, skill: None, queued: None });
        }
        let sides: [Side; 2] = sides.try_into().map_err(|_| "pet battle needs two sides")?;
        let mut battle =
            Self { id, weather, sides, particle_time: 0., every_other: false, clock: 0., rand: Rand::default() };
        battle.face();
        for side in &mut battle.sides {
            side.act(0, act::FRONT, &mut battle.rand);
            side.act(1, act::BACK, &mut battle.rand);
        }
        Ok(Some(battle))
    }
    /// SetParentFacing: the sides look at each other.
    fn face(&mut self) {
        let [x0, x1] = [0, 1].map(|i| self.sides[i].owner.feet[0]);
        self.sides[0].owner.left = x1 <= x0;
        self.sides[1].owner.left = x0 < x1;
    }
    pub fn side_of(&self, net_id: i32) -> Option<usize> {
        self.sides.iter().position(|s| s.net_id == Some(net_id))
    }

    /// Whether a side's last skill is still named on screen.
    #[cfg(test)]
    pub fn used_power(&self, side: usize) -> bool {
        self.sides[side].skill.is_some()
    }

    /// `ear` is where the local player stands: special effects are heard there.
    fn event(&mut self, e: Event, ear: [f32; 2], reply: &mut Reply) {
        let side = usize::try_from(e.a).ok().filter(|&s| s < 2);
        let slot = usize::from(matches!(e.event, 8 | 9 | 13));
        match (e.event, side) {
            (3, Some(side)) => self.swap(side, e.c, e.d, e.f as i32),
            (4 | 13, Some(side)) => {
                if let Some(target) = usize::try_from(e.b).ok().filter(|&s| s < 2) {
                    self.power(side, target, e.c, e.d, e.f as i32, slot, reply);
                }
            }
            (5, Some(side)) => {
                let side = &mut self.sides[side];
                if e.c == 1 {
                    side.add_status(e.b as u32, e.d.clamp(0, 255) as u8, e.f as i32);
                } else {
                    for s in side.statuses.iter_mut().filter(|s| s.kind == e.b as u32) {
                        *s = Status::default();
                    }
                }
            }
            (6 | 8, Some(side)) => self.damage(side, slot, e.c, e.d, e.f as i32, reply),
            (7 | 9, Some(side)) => {
                let pet = &mut self.sides[side].pets[slot];
                if pet.life < 1 {
                    pet.action = act::FRONT;
                }
                pet.life = e.d;
                let [x, y] = pet.pet.pos;
                reply.puff(172, [x, y - 16.], 0x32ff3200 as f32, e.c as f32);
            }
            (11, _) => {
                self.weather = e.c as u32;
                reply.scene = true;
            }
            (12, _) => {
                let Some(side) = usize::try_from(e.b).ok().filter(|&s| s < 2) else { return };
                match e.c {
                    0 => {
                        let [x, y] = self.sides[side].owner.feet;
                        let centre = [x, y - self.sides[side].owner.size[1] * 0.5];
                        reply.puff(196, [x, centre[1] - 192.], 90., 192.);
                        reply.sound("audio/cumbia_horns.wav", ear);
                    }
                    1 => {
                        let at = self.sides[side].pets[0].pet.pos;
                        for _ in 0..6 {
                            let value = self.rand.float(20., 60.);
                            let angle = self.rand.float(0., 360.);
                            reply.puff(174, at, angle, value);
                        }
                        reply.sound("audio/squish.wav", ear);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    /// `DoSwap`.
    fn swap(&mut self, side: usize, item: i32, lockout: i32, cooldown: i32) {
        let side = &mut self.sides[side];
        if i32::from(side.pets[1].powers[0]) != item {
            return;
        }
        side.queued = None;
        side.swap = cooldown;
        side.pets.swap(0, 1);
        side.hold_powers(lockout);
        side.skill = Some(("`3Swap``".into(), 5000.));
        side.act(0, act::FRONT, &mut self.rand);
        side.act(1, act::BACK, &mut self.rand);
    }

    /// `UsePower`. Results of 100 and more also say what the Growtopian did.
    #[allow(clippy::too_many_arguments)]
    fn power(
        &mut self,
        side: usize,
        target: usize,
        item: i32,
        result: i32,
        cooldown: i32,
        slot: usize,
        reply: &mut Reply,
    ) {
        let Some(def) = u16::try_from(item).ok().and_then(def) else { return };
        let (variant, result) = if result > 99 { (result / 100, result % 100) } else { (0, result) };
        let front = slot == 0;
        let me = &mut self.sides[side];
        if front && def.flags & 0x10 == 0 {
            me.skill = Some((def.power_name.clone(), 5000.));
        }
        me.queued = None;
        let global = me.global_cooldown();
        if cooldown >= 1 {
            for i in 0..3 {
                if me.pets[slot].powers[i] == def.item {
                    me.pets[slot].cooldowns[i] = cooldown;
                } else if front {
                    me.pets[0].cooldowns[i] = me.pets[0].cooldowns[i].max(global);
                }
            }
        }
        if front {
            me.swap = me.swap.max(2000);
        }

        let foe = &self.sides[target].pets[slot].pet;
        let mut aim = foe.centre();
        let rush = matches!(def.anim, 1 | 8);
        if rush {
            aim[1] = foe.pos[1];
        }
        let (mut hit_shot, mut hit_sound, mut sound) = (def.hit, def.hit_sound.as_str(), def.sound.as_str());
        let mut shot = def.shot;
        let mut anim = def.anim;
        if matches!(result, 2 | 4) {
            let angle = self.rand.float(0., 360.).to_radians();
            aim = [aim[0] + angle.cos() * 64., aim[1] + angle.sin() * 64.];
        } else if def.power == Power::Attack {
            self.sides[target].pets[0].hit_timer = if rush { 0.25 } else { 0.1 };
        }
        if def.power == Power::Special && def.item == GROWTOPIAN {
            let owner = &self.sides[side].owner;
            let words;
            (words, anim, sound, hit_sound, shot) = match variant {
                0 => ("Punch!", 7, "audio/swoosh.wav", "audio/punch_organic.wav", 0),
                1 => {
                    let dx = if owner.left { -32. } else { 32. };
                    reply.puff(0xb3, [owner.feet[0] + dx, owner.feet[1]], 0., 0.);
                    ("Build!", 3, "audio/tile_created.wav", "", 0)
                }
                _ => ("Grow!", 3, "audio/choir.wav", "", 0x86),
            };
            self.sides[side].skill = Some((words.into(), 5000.));
        }
        match result {
            2 => (hit_sound, hit_shot) = ("audio/sungate.wav", 0),
            3 => (hit_sound, hit_shot) = ("audio/trampoline.wav", 0x86),
            4 => (hit_sound, hit_shot) = ("audio/tip_start.wav", 0),
            5 => (hit_sound, hit_shot) = ("audio/mlaunch.wav", 0x23),
            _ => {}
        }

        let me = &self.sides[side];
        let pos = me.pets[slot].pet.pos;
        let above = [pos[0], pos[1] - 32.];
        let rand = &mut self.rand;
        let mut time = 0.25;
        let (action, to) = match anim {
            1 => (act::CHARGE, aim),
            2 => {
                if def.item == 0xca6 && result == 4 {
                    shot = 0;
                }
                (act::SHOOT, me.spot(slot, act::SHOOT, rand))
            }
            3 => (act::SPLAT, me.spot(slot, act::SPLAT, rand)),
            4 => {
                aim = me.spot(0, act::DANCE, rand);
                (act::DANCE, me.spot(slot, act::DANCE, rand))
            }
            5 => (act::STREAM, me.spot(slot, act::STREAM, rand)),
            6 if def.item == STATIC_BOLT => {
                let bolts = me.stacks(status::STATIC);
                let mut angle = self.clock * 180. % 360.;
                for _ in 0..bolts {
                    let (sin, cos) = angle.to_radians().sin_cos();
                    let dy = rand.float(-10., 10.);
                    let dx = rand.float(-10., 10.);
                    reply.launch(0x34, [pos[0] + cos * 16., pos[1] + sin * 16.], [aim[0] + dx, aim[1] + dy]);
                    angle = (angle + 360. / bolts as f32) % 360.;
                }
                (shot, hit_shot, aim) = (0, 0, above);
                (act::HOP, me.spot(slot, act::FRONT, rand))
            }
            7 => (act::PUNCH, me.spot(slot, act::FRONT, rand)),
            8 => (act::LEAP, aim),
            9 | 10 => {
                aim = above;
                (if anim == 9 { act::HOP } else { act::HOP_SPLAT }, me.spot(slot, act::FRONT, rand))
            }
            11 => {
                time = 0.5;
                (act::COMET, me.spot(slot, act::SHOOT, rand))
            }
            12 => {
                aim = me.pets[1 - slot].pet.centre();
                (act::SHOOT, me.spot(slot, act::SHOOT, rand))
            }
            _ => return,
        };
        let pet = &mut self.sides[side].pets[slot];
        pet.perform(Move { action, time, to, aim, shot, emitter: def.emitter, sound, hit_shot, hit_sound }, rand, reply);
        if anim == 12 {
            pet.pet.attack_time = 0.;
        }
    }

    /// `DoDamage`. Flags: 1 thorns, 2 critical, 4 claws, 8 the toasties' flames.
    fn damage(&mut self, side: usize, slot: usize, amount: i32, life: i32, flags: i32, reply: &mut Reply) {
        let critical = flags & 2 != 0;
        self.sides[side].pets[slot].life = life;
        let pet = &self.sides[side].pets[slot].pet;
        let at = [pet.pos[0], pet.pos[1] - 16.];
        reply.puff(11, at, 0., 1.);
        if amount > 899 {
            reply.sound("audio/loser.wav", self.sides[side].owner.feet);
        }
        let (kind, colour) = if critical { (173, 0x32ffff00) } else { (171, 0x3232ff00) };
        reply.puff(kind, at, colour as f32, amount as f32);
        let foe = &self.sides[1 - side];
        let (from, to) = (foe.pets[0].pet.centre(), pet.centre());
        for (flag, kind) in [(1, 0xaf), (4, 0x6e)] {
            if flags & flag != 0 {
                reply.launch(kind, from, to);
            }
        }
        if flags & 8 != 0 {
            let count = foe.stacks(status::TOASTY);
            let mut angle = self.clock * 180. % 360.;
            for _ in 0..count {
                let (sin, cos) = angle.to_radians().sin_cos();
                reply.launch(0x2b, [foe.owner.feet[0] + sin * 16., foe.owner.feet[1] + cos * 16.], to);
                angle = (angle + 360. / count as f32) % 360.;
            }
        }
    }

    /// `ClientPetBattle::Update`.
    fn update(&mut self, dt: f32, reply: &mut Reply) {
        self.clock += dt;
        self.particle_time += dt;
        let puff = self.particle_time > 0.5;
        if puff {
            self.every_other = !self.every_other;
            self.particle_time -= 0.5;
        }
        let ms = (dt * 1000.) as i32;
        for side in &mut self.sides {
            let rand = &mut self.rand;
            for s in &mut side.statuses {
                s.ms = (s.ms - ms).max(0);
            }
            if let Some((_, left)) = &mut side.skill {
                *left -= dt * 1000.;
            }
            side.skill.take_if(|(_, left)| *left <= 0.);
            let mut speed = dt;
            if side.has(status::RUSH) {
                speed *= 2.;
            }
            if side.has(status::MIRED) {
                speed *= 0.5;
            }
            let wait = (speed * 1000.) as i32;
            side.swap = (side.swap - wait).max(0);
            if side.pets[0].hit_timer > 0. {
                side.pets[0].hit_timer -= dt;
                if side.pets[0].hit_timer <= 0. {
                    side.act(0, act::HIT, rand);
                    (side.pets[0].timer, side.pets[0].full) = (0.25, 0.25);
                }
            }
            let might = if side.has(status::MIGHT) { 0.3 } else { 0. };
            let size = (side.stacks(status::GROW) / 3) as f32 * 0.2 + 1. + might;
            toward(&mut side.pets[0].pet.scale, size, dt);
            toward(&mut side.pets[1].pet.scale, 1., dt);
            side.pets[1].hit_timer = 0.;
            if side.pets[0].action == act::IDLE && side.dancing() {
                side.act(0, act::FRONT, rand);
            }
            for slot in 0..2 {
                let pet = &mut side.pets[slot];
                let step = pet.max as f32 * dt;
                toward(&mut pet.shown, pet.life as f32, step);
                pet.step(&side.owner, dt, rand, reply);
                let (rest, ready) = ([act::FRONT, act::BACK][slot], pet.timer == 0. || pet.action == 0);
                if pet.life == 0 {
                    if pet.action != act::DEAD {
                        pet.hit_timer = 0.;
                        side.act(slot, act::DEAD, rand);
                    }
                } else if pet.life > 0 && ready && pet.action != rest {
                    side.act(slot, rest, rand);
                }
                for c in &mut side.pets[slot].cooldowns {
                    *c = (*c - wait).max(0);
                }
                if puff {
                    side.puffs(slot, self.weather, self.every_other, self.clock, rand, reply);
                }
            }
        }
    }
}

impl Side {
    /// `AddStatusParticles`, every half second. The value a kind gets is the original's.
    #[allow(clippy::too_many_arguments)]
    fn puffs(
        &self,
        slot: usize,
        weather: u32,
        every_other: bool,
        clock: f32,
        rand: &mut Rand,
        reply: &mut Reply,
    ) {
        let pet = &self.pets[slot].pet;
        let [x, y] = [pet.pos[0], pet.pos[1] - 16.];
        if weather == status::SHEEP && self.pets[slot].life > 0 && rand.int(0, 5) != 0 {
            reply.puff(5, [x, y], f32::from(u8::from(pet.left)), 0.);
        }
        if slot != 0 {
            return;
        }
        let around = |rand: &mut Rand, by: f32| {
            let dy = rand.float(-by, by);
            [x + rand.float(-by, by), y + dy]
        };
        let turn = |rand: &mut Rand| rand.float(0., 360.);
        let mouth = pet.mouth()[0];
        let ahead = if self.owner.left { -1. } else { 1. };
        let [ox, oy] = self.owner.feet;
        for s in self.statuses.iter().filter(|s| s.stacks != 0) {
            let (kind, at, angle, value) = match s.kind {
                2 => (18, around(rand, 8.), 0., 0.),
                3 => (2, around(rand, 8.), 0., 1.),
                0x35 => (26, around(rand, 8.), 0., 1.),
                0x23 => {
                    reply.puff(1, around(rand, 8.), 0., 1.);
                    (1, around(rand, 8.), 0., 1.)
                }
                4 => (175, [x, y + 8.], turn(rand), 10.),
                0x15 => (109, [x, y + 8.], turn(rand), 10.),
                5 => (52, around(rand, 8.), turn(rand), 10.),
                6 => (176, [mouth, y - 16.], 0., 0.),
                7 => (177, [mouth + rand.float(-4., 4.), y - 16. + rand.float(-4., 4.)], 0., 0.),
                9 => (178, around(rand, 16.), 0., 0.),
                10 => (163, [x, y - 16.], 90., 32.),
                0xc => (22, around(rand, 16.), rand.int(0, 2) as f32, 0.),
                0x18 => (102, around(rand, 16.), rand.int(0, 2) as f32, 1.),
                0xf => (179, [ox + 32. * ahead, oy], 0., 1.),
                0xe => (180, [ox + 32. * ahead, oy - 8.], 0., 0.),
                0x39 => (230, [ox + 16. * ahead, oy - 16.], 0., 0.),
                0x14 => (79, [ox - 32. * ahead, oy - 10.], 0., 1.),
                0x21 => (190, around(rand, 8.), turn(rand), 1.),
                0x11 => (124, around(rand, 8.), 0., 0.),
                0xd => (59, around(rand, 8.), 0., 0.),
                0x33 => (85, around(rand, 16.), 0., 0.),
                0x16 => (185, [x, y], 0., 0.),
                0x17 => (81, around(rand, 8.), 90., 0.),
                0x1b => (188, around(rand, 8.), 90., 16.),
                0x1c => (187, around(rand, 8.), 90., 16.),
                0x1d => (6, around(rand, 8.), 0., 0.),
                0x1e => (99, around(rand, 16.), turn(rand), 20.),
                0x30 => (199, around(rand, 16.), 0., 0.),
                0x20 | 0x32 => {
                    let mut angle = clock * 180. % 360.;
                    for _ in 0..s.stacks {
                        reply.puff(if s.kind == 0x20 { 189 } else { 211 }, [x, y], angle, 0.);
                        angle = (angle + 360. / f32::from(s.stacks)) % 360.;
                    }
                    continue;
                }
                status::DOOMED if every_other => (181, [x, y], ((s.ms + 500) / 1000) as f32, 0.),
                _ => continue,
            };
            reply.puff(kind, at, angle, value);
        }
    }
}

/// Every battle in the world, and the pet each leash shows.
#[derive(Clone, Debug, Default)]
pub struct PetBattles {
    pub list: Vec<Battle>,
    /// When the sky flashed white.
    pub flash: Option<Duration>,
}
impl Players {
    /// The battle the local player is in, and their side of it.
    pub fn pet_battle(&self) -> Option<(&Battle, usize)> {
        let id = self.local_id?;
        self.pet_battles.list.iter().find_map(|b| Some((b, b.side_of(id)?)))
    }
    /// Game packet 33.
    pub fn pet_battle_event(&mut self, e: Event, data: &[u8], db: &ItemDatabase, now: Duration) -> Result<Reply, String> {
        let mut reply = Reply::default();
        match e.event {
            0 => {
                if let Some(player) = self.actors.get_mut(&e.a) {
                    player.extra.leash_pet = u16::try_from(e.c).unwrap_or(0);
                }
                reply.scene = true;
                return Ok(reply);
            }
            1 => {
                self.end_pet_battle(e.battle, now, &mut reply);
                let Some(battle) = Battle::start(e.battle, data, &self.actors, db, &mut reply)? else {
                    return Ok(Reply::default());
                };
                if self.pet_battles.list.len() >= LIMIT {
                    return Err("too many pet battles".into());
                }
                for id in battle.sides.iter().filter_map(|s| s.net_id) {
                    if let Some(player) = self.actors.get_mut(&id) {
                        player.extra.pet_battle = true;
                    }
                }
                if let Some(player) = self.local().filter(|p| battle.side_of(p.net_id).is_some()) {
                    reply.sound("audio/gong.wav", player.center_point());
                    reply.music = Some(Some("audio/mp3/theme4.mp3"));
                    self.pet_battles.flash = Some(now);
                }
                self.pet_battles.list.push(battle);
                reply.scene = true;
                return Ok(reply);
            }
            2 => {
                self.end_pet_battle(e.battle, now, &mut reply);
                return Ok(reply);
            }
            _ => {}
        }
        let ear = self.local().map_or([0.; 2], |p| p.center_point());
        if let Some(battle) = self.pet_battles.list.iter_mut().find(|b| b.id == e.battle) {
            battle.event(e, ear, &mut reply);
        }
        Ok(reply)
    }
    /// `ClientPetBattle::Cancel`.
    fn end_pet_battle(&mut self, id: i32, now: Duration, reply: &mut Reply) {
        let Some(at) = self.pet_battles.list.iter().position(|b| b.id == id) else { return };
        let battle = self.pet_battles.list.remove(at);
        for id in battle.sides.iter().filter_map(|s| s.net_id) {
            if let Some(player) = self.actors.get_mut(&id) {
                player.extra.pet_battle = false;
            }
            if self.local_id == Some(id) {
                reply.music = Some(None);
                self.pet_battles.flash = Some(now);
            }
        }
        reply.scene = true;
    }
    /// Moves every battle on by one frame.
    pub fn update_pet_battles(&mut self, dt: f32, now: Duration) -> Reply {
        let mut reply = Reply::default();
        // The original keeps pointers to its avatars; here a battle ends with its player.
        let gone = |b: &Battle, actors: &BTreeMap<i32, Player>| {
            b.sides.iter().filter_map(|s| s.net_id).any(|id| !actors.contains_key(&id))
        };
        while let Some(id) = self.pet_battles.list.iter().find(|b| gone(b, &self.actors)).map(|b| b.id) {
            self.end_pet_battle(id, now, &mut reply);
        }
        for battle in &mut self.pet_battles.list {
            for side in &mut battle.sides {
                if let Some(player) = side.net_id.and_then(|id| self.actors.get(&id)) {
                    side.owner = Owner::of(player, false);
                }
            }
            battle.face();
            for side in &battle.sides {
                if let Some(player) = side.net_id.and_then(|id| self.actors.get_mut(&id)) {
                    player.facing_left = side.owner.left;
                }
            }
            battle.update(dt, &mut reply);
        }
        reply
    }
    /// The background a battle puts in place of the world's weather.
    pub fn battle_weather(&self) -> Option<u16> {
        match self.pet_battle()?.0.weather {
            0x29 => Some(24),
            0x2a => Some(25),
            0x2b => Some(26),
            0x2c => Some(27),
            status::SHEEP => Some(29),
            _ => None,
        }
    }
    /// `ToolSelectComponent::OnTouchStart`: chooses a power (0 to 2) or the swap (3).
    /// Returns the battle and the action to send.
    pub fn choose_battle_action(&mut self, slot: u8) -> Option<(i32, i32)> {
        let id = self.local_id?;
        let battle = self.pet_battles.list.iter_mut().find(|b| b.side_of(id).is_some())?;
        let index = battle.side_of(id)?;
        let side = &mut battle.sides[index];
        if slot > 3 || side.queued == Some(slot) || slot == 3 && side.pets[1].life == 0 {
            return None;
        }
        side.queued = Some(slot);
        Some((battle.id, i32::from(slot) + 1))
    }
    /// Items whose sheets the running battles draw.
    pub fn battle_items(&self) -> Vec<u16> {
        let mut items: Vec<u16> = self.actors.values().map(|p| p.extra.leash_pet).filter(|&id| id != 0).collect();
        for battle in &self.pet_battles.list {
            items.extend(battle.sides.iter().flat_map(|s| s.pets.iter().flat_map(|p| p.powers)));
        }
        if !self.pet_battles.list.is_empty() {
            items.extend([SWAP_ITEM, GREY_ITEM, SHEEP]);
        }
        items
    }
}

// ---------------------------------------------------------------- drawing

/// The three times `WorldRenderer::OnRender` draws the battles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pass {
    Shadow,
    Back,
    Front,
}

/// How `RenderAPet` draws a fighter.
pub struct Style {
    pub tint: [u8; 4],
    /// Hurt and beaten pets keep the first frame.
    pub first_frame: bool,
    /// A sheet of its own: name and cell.
    pub cell: Option<(&'static str, [i32; 2])>,
    /// Beaten, just hit, and not in any action yet: how a silkworm shows it.
    pub dead: bool,
    pub sick: bool,
    pub waits: bool,
    /// The boxing arm's target.
    pub punch: Option<[f32; 2]>,
}

pub fn draw(
    c: &mut Canvas,
    textures: &HashMap<String, crate::assets::TextureData>,
    camera: &Camera,
    players: &Players,
    db: &ItemDatabase,
    pass: Pass,
) {
    let ghosts = crate::npcs::sees_ghosts(players.local().map_or(0, |p| p.clothing[4]));
    for battle in &players.pet_battles.list {
        for side in &battle.sides {
            for (slot, f) in side.pets.iter().enumerate() {
                if pass == Pass::Front && slot != 0 || pass == Pass::Back && slot != 1 {
                    continue;
                }
                let frozen = battle.weather == status::SHEEP
                    || slot == 0
                        && !matches!(f.action, act::DEAD | act::HIT)
                        && (side.has(status::FROZEN) || side.has(status::STUNNED));
                let mut pet = f.pet.clone();
                if frozen {
                    pet.tick = 0.;
                }
                let cell = match def(pet.item).and_then(|d| d.animation.as_ref()) {
                    Some(a) => match a.cell(f, players.visual_time) {
                        Some(cell) => Some((a.file.as_str(), cell)),
                        None => continue,
                    },
                    None => None,
                };
                let style = Style {
                    tint: if pass == Pass::Shadow { [0, 0, 0, 128] } else { f.tint(side, slot) },
                    first_frame: matches!(f.action, act::DEAD | act::HIT),
                    cell,
                    dead: f.action == act::DEAD,
                    sick: f.action == act::HIT,
                    waits: f.action == 0,
                    punch: (f.punching && pet.attack_time > 0. && pass != Pass::Shadow).then_some(f.aim),
                };
                if pass == Pass::Shadow {
                    pet.pos = [pet.pos[0] - 4., pet.pos[1] + 4.];
                }
                pet.draw_fighter(c, textures, camera, &side.owner, db, &style, ghosts, players.visual_time);
            }
        }
    }
}
impl Animation {
    fn cell(&self, f: &Fighter, now: Duration) -> Option<[i32; 2]> {
        let attack = f.pet.attack_time;
        let (interval, cells) = &self.clips[match f.action {
            act::DEAD => 3,
            act::HIT => 2,
            _ => usize::from(attack > 0.),
        }];
        if *interval == 0 || cells.is_empty() {
            return None;
        }
        let n = cells.len();
        Some(cells[if attack > 0. {
            n - 1 - (attack / *interval as f32) as usize % n
        } else {
            (now.as_millis() as u64 / u64::from(*interval)) as usize % n
        }])
    }
}
impl Fighter {
    fn tint(&self, side: &Side, slot: usize) -> [u8; 4] {
        let mut tint = match self.action {
            act::DEAD => [50, 50, 50, 255],
            act::HIT => [255, 100, 100, 255],
            _ => [255; 4],
        };
        if slot != 0 || matches!(self.action, act::DEAD | act::HIT) {
            return tint;
        }
        for (kinds, colour) in [
            ([status::BURNING, status::MIGHT], [255, 100, 100, 255]),
            ([status::CORROSION; 2], [255, 103, 193, 255]),
            ([status::MELTED, status::WEBBED], [255, 255, 100, 255]),
            ([status::INFECTED, status::DISCO], [100, 255, 100, 255]),
            ([status::FROZEN; 2], [100, 255, 255, 255]),
        ] {
            if kinds.iter().any(|&k| side.has(k)) {
                tint = colour;
            }
        }
        if side.has(status::ETHEREAL) {
            tint[3] = 0x80;
        }
        tint
    }
}

fn aligned(c: &mut Canvas, res: &Resources, value: &str, at: [f32; 2], height: f32, end: f32, shade: Option<[u8; 4]>) {
    let (font, scale) = res.font(height);
    let x = at[0] - font.text_width(value, scale) * end;
    let shade = shade.map(|colour| (colour, [2.; 2]));
    c.text_with_shadow(font, value, x, at[1], scale, [255; 4], shade);
}
/// PetBattleColorCode at the current protocol.
fn colour_code(element: u8) -> &'static str {
    ["`2", "`8", "`w", "`1"].get(usize::from(element)).copied().unwrap_or("`w")
}

/// The battle's numbers, which the particle system draws as text.
pub fn draw_numbers(c: &mut Canvas, res: &Resources, camera: &Camera, players: &Players) {
    let (w, h) = (c.width as f32, c.height as f32);
    let tablet = w >= 1024. || h >= 1024.;
    for p in players.effects.native.iter().filter(|p| crate::particles::NUMBERS.contains(&p.kind)) {
        let [x, y] = camera.project(p.pos);
        let critical = p.kind == 0xad;
        let countdown = p.kind == 0xb5;
        let (value, lines, large) = match p.kind {
            0xb5 => (format!("{}", p.angle as i32), if tablet { 16. } else { 8. }, true),
            0xac => (format!("+{}", p.value as i32), if tablet { 46. } else { 24. }, false),
            _ => (format!("{}", p.value as i32), if tablet { 46. } else { 24. }, critical),
        };
        let font = if large { &res.big } else { &res.normal };
        let line = f32::from(font.line_height);
        let scale = (h / line / if critical { lines * 0.5 } else { lines }).min(1.);
        let scale = scale * if countdown { p.value2 } else { 2. - (p.life - 1.).abs() };
        if scale <= 0. {
            continue;
        }
        let at = [x - font.text_width(&value, scale) * 0.5, y - line * scale * 0.5];
        let (colour, shade, offset) = if countdown {
            let alpha = p.value.clamp(0., 1.);
            ([255, 0, 255, (alpha * 255.) as u8], [0, 0, 0, (alpha * 128.) as u8], [2.; 2])
        } else {
            let [r, g, b] = [8, 16, 24].map(|shift| (p.frame as u32 >> shift) as u8);
            if critical {
                let mut noise = Rand::seeded(p.life.to_bits());
                let shade = [0; 3].map(|_: u8| noise.int(0, 256) as u8);
                ([r, g, b, 255], [shade[0], shade[1], shade[2], 255], [0; 2].map(|_: u8| noise.float(-2., 2.)))
            } else {
                ([r, g, b, 255], [0, 0, 0, 0x96], [2.; 2])
            }
        };
        c.text_with_shadow(font, &value, at[0] + offset[0], at[1] + offset[1], scale, shade, None);
        c.text_with_shadow(font, &value, at[0], at[1], scale, colour, None);
    }
}

/// `ClientPetBattle::RenderHUD`; `panel` is the top of the inventory in pixels.
pub fn draw_hud(c: &mut Canvas, res: &Resources, camera: &Camera, players: &Players, panel: f32) {
    let Some((battle, _)) = players.pet_battle() else { return };
    let (w, h) = (c.width as f32, c.height as f32);
    let (mx, my) = (|v: f32| (w * v).trunc() / 1024., |v: f32| (h * v).trunc() / 768.);
    let shade = Some([0, 0, 0, 0x96]);
    let line = h / 20.;
    let bottom = panel - mx(3.) - line;
    for (side, x, end) in [(0, mx(5.), 0.), (1, w - mx(10.), 1.)] {
        aligned(c, res, &battle.sides[side].name, [x, bottom], line, end, shade);
    }
    let (width, height) = ((w / 5.).floor(), mx(10.));
    let gap = h / 40. + my(3.);
    let mut top = bottom - height;
    for (slot, grow, line) in [(1, [1., 1.], h / 40.), (0, [1.25, 1.5], h / 30.)] {
        let (width, height) = (width * grow[0], height * grow[1]);
        if slot == 0 {
            top = bottom - (mx(10.) + gap) - height;
        }
        for (index, side) in battle.sides.iter().enumerate() {
            let pet = &side.pets[slot];
            let right = index == 1;
            let x = if right { w - mx(5.) - width } else { mx(5.) };
            c.rect(Rect { x, y: top, w: width, h: height }, [0, 0, 0, 255]);
            let part = if pet.max > 0 { (pet.shown / pet.max as f32).clamp(0., 1.) } else { 0. };
            if part > 0. {
                let bar = Rect { x: x + mx(2.), y: top + mx(2.), w: (width - mx(4.)) * part, h: height - mx(4.) };
                c.rect(bar, [0, 255, 0, 255]);
            }
            // A beaten pet in the back loses its name.
            if slot == 0 || part > 0. {
                let name = format!("{}{}``", colour_code(pet.element), pet.name);
                let edge = if right { w - mx(5.) } else { x };
                aligned(c, res, &name, [edge, top - line], line, if right { 1. } else { 0. }, shade);
                let life = format!("{}/{}", pet.shown as i32, pet.max);
                let (at, end) = if right { (x - 4., 1.) } else { (x + width + 2., 0.) };
                aligned(c, res, &life, [at, top + height + 3. - line * 0.8], line * 0.8, end, shade);
            }
        }
    }
    for side in &battle.sides {
        let Some((words, left)) = &side.skill else { continue };
        let [x, y] = camera.project(side.owner.feet);
        let part = left / 5000.;
        let y = y + mx(3.) + (5000. - left) / 100.;
        aligned(c, res, words, [x, y], h / 30. * part, 0.5, shade);
    }
}

/// `ToolSelectComponent::Render` in a battle: three powers and the swap in the quick slots.
pub fn draw_slots(
    c: &mut Canvas,
    res: &Resources,
    textures: &HashMap<String, crate::assets::TextureData>,
    players: &Players,
    db: &ItemDatabase,
    slots: [Rect; 4],
) {
    let Some((battle, index)) = players.pet_battle() else { return };
    let side = &battle.sides[index];
    for (i, r) in slots.into_iter().enumerate() {
        let seconds = |ms: i32| (ms + 500) / 1000;
        let (item, frame, grey, count) = if i < 3 {
            let item = side.pets[0].powers[i];
            let passive = def(item).is_some_and(|d| d.power == Power::Passive);
            (item, 6 + i32::from(passive), passive, if passive { 0 } else { seconds(side.pets[0].cooldowns[i]) })
        } else {
            let count = seconds(side.swap);
            let grey = side.pets[1].life == 0 || count > 0 || battle.weather == status::SHEEP;
            (SWAP_ITEM, if grey { 7 } else { 3 }, grey, count)
        };
        let cell = Rect { x: (frame % 3) as f32 * 40., y: (frame / 3) as f32 * 40., w: 40., h: 40. };
        c.blit(res.tex("game/gui_itembox.rttex"), cell, r, [255; 4], false);
        // The icon is 32 of the box's 40 px.
        let icon = Rect { x: r.x + r.w * 0.1, y: r.y + r.h * 0.1, w: r.w * 0.8, h: r.h * 0.8 };
        if let Some(item) = db.records.get(usize::from(item)) {
            crate::tile_visuals::draw_icon(c, textures, item, icon);
        }
        if grey {
            let sheet = db.records.get(usize::from(GREY_ITEM));
            let sheet = sheet.and_then(|i| textures.get(&format!("game/{}", String::from_utf8_lossy(&i.texture))));
            if let Some(sheet) = sheet {
                c.blit(sheet, Rect { x: 448., y: 64., w: 32., h: 32. }, icon, [255, 255, 255, 128], false);
            }
        }
        if count > 0 {
            let height = icon.h / 64. * f32::from(res.normal.line_height);
            let at = [icon.x + icon.w, icon.y + icon.h - height];
            aligned(c, res, &count.to_string(), at, height, 1., Some([0, 0, 0, 0x96]));
        }
        if side.queued == Some(i as u8) {
            let edge = Rect { x: r.x - r.w * 0.05, y: r.y - r.h * 0.05, w: r.w * 1.1, h: r.h * 1.1 };
            c.blit(res.tex("game/inv_select.rttex"), Rect { x: 0., y: 0., w: 44., h: 44. }, edge, [255; 4], false);
        }
        c.hits.push(Hit { rect: r, action: Action::BattleSlot(i as u8) });
    }
}

#[cfg(test)]
#[path = "pet_battle_tests.rs"]
mod tests;
