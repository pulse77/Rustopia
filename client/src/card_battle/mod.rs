//! PvP card battles: 5.43 `ClientPvpCardBattle` (the dialog with its turn clock) and
//! `ClientPvpCardBattleVisuals` (what both players and bystanders see), confirmed in 5.63.
//! Packet handler 1405509a0, `Init` 140832a90, `Update` 140833170, health bars 140832e40,
//! dialog 140830de0, clock 140831330.
use crate::{
    avatar::{Camera, Player},
    dialog::{Dialog, Record},
    items::ItemDatabase,
    particle_v2::{Emit, Recipe, System},
    render::{Canvas, Rect},
};
use std::{
    collections::{BTreeMap, VecDeque},
    sync::Arc,
    time::Duration,
};

type Actors = BTreeMap<i32, Player>;

/// The Superpower cards (5.63 140669d00).
pub fn is_card(id: u16) -> bool {
    match id {
        0x8f4..=0x926 => 0x7_ffff_ffff_11ffu64 >> (id - 0x8f4) & 1 != 0,
        0x98e | 0x9d6 | 0xa44 | 0xaa6 | 0xc4c..=0xc52 | 0xf02 | 0x1258 => true,
        _ => false,
    }
}

/// Seconds a queued action waits before the next one of its side is shown.
const PACE: f32 = 0.5;
const MUSIC: &str = "audio/mp3/theme4.mp3";
const GONG: &str = "audio/gong.wav";
/// Bounds for hostile input; the original has none.
const MAX_BATTLES: usize = 64;
const MAX_ACTIONS: usize = 256;

/// The fields of game packet 42 that the handler reads.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Event {
    /// Byte +3.
    pub event: u8,
    /// +4: the side (0 or 1), or a net id for event 99.
    pub a: i32,
    /// +8.
    pub b: i32,
    /// +0x14.
    pub d: i32,
    /// +0x2c.
    pub battle: i32,
    /// +0x30.
    pub c: i32,
}

/// One `ParticleSystem::AddEmitter` (5.63 1409d1650) call. These ids belong to the emitter
/// system, not to the older particle kinds with the same numbers in `particles.rs`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Emitter {
    pub kind: i32,
    pub at: [f32; 2],
    /// The item whose sheet cell the emitter shows (card or battle pet).
    pub item: Option<i32>,
}
impl Emitter {
    pub fn show(&self, system: &mut System, items: &ItemDatabase) {
        let Ok(kind) = u32::try_from(self.kind) else { return };
        let emit = Emit::new(kind, self.at);
        let Some(cell) = self.cell(items) else {
            system.add(emit);
            return;
        };
        let recipe = Recipe { emitter: Box::new(move |vars, _| vars.particles_frames = cell), ..Recipe::new(kind) };
        system.add_recipe(&Arc::new(recipe), emit);
    }
    /// PvpCardCardAction::DoAction (5.63 140832570) sets the cell of the emitter that it added.
    /// An item that does not exist leaves the kind's own cell.
    fn cell(&self, items: &ItemDatabase) -> Option<[i32; 2]> {
        let item = items.records.get(usize::try_from(self.item?).ok()?)?;
        Some([i32::from(item.texture_x), i32::from(item.texture_y)])
    }
}

/// What a battle asks the rest of the client to do.
#[derive(Debug, Default, PartialEq)]
pub struct Reply {
    pub emitters: Vec<Emitter>,
    pub sounds: Vec<(&'static str, [f32; 2])>,
    /// `Some(None)` stops the music.
    pub music: Option<Option<&'static str>>,
    /// Net id and the battle pet item it now shows.
    pub battle_pet: Option<(i32, i32)>,
    /// A health bar appeared, changed or went away.
    pub redraw: bool,
}
impl Reply {
    fn emit(&mut self, kind: i32, at: [f32; 2]) {
        self.emitters.push(Emitter { kind, at, item: None });
    }
    /// The item's picture, then the activated or fizzled effect over it.
    fn show_item(&mut self, item: i32, activated: bool, at: [f32; 2]) {
        self.emitters.push(Emitter { kind: 0x169, at, item: Some(item) });
        self.emit(if activated { 0x161 } else { 0x170 }, at);
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Action {
    Element(i32),
    Damage { life: i32 },
    Card { item: i32, activated: bool },
    Heal { life: i32 },
    Buff { good: bool, duration: i32 },
}

#[derive(Debug, Default)]
struct Side {
    net_id: i32,
    life: i32,
    max: i32,
    /// `isOn`: the health bar is drawn.
    on: bool,
    /// Last known centre, used once the avatar is gone.
    at: [f32; 2],
    queue: VecDeque<Action>,
}
impl Side {
    fn push(&mut self, action: Action) {
        if self.queue.len() < MAX_ACTIONS {
            self.queue.push_back(action);
        }
    }
    fn run(&mut self, action: Action, reply: &mut Reply) {
        match action {
            Action::Element(element) => {
                let kind = match element {
                    0 => 0x16d,
                    1 => 0x16a,
                    2 => 0x16c,
                    3 => 0x16e,
                    4 => 0x16b,
                    _ => return,
                };
                reply.emit(kind, self.at);
            }
            Action::Damage { life } => {
                reply.emit(0x168, self.at);
                self.life = life;
                reply.redraw = true;
            }
            Action::Card { item, activated } => {
                reply.show_item(item, activated, [self.at[0], self.at[1] - 80.]);
            }
            Action::Heal { life } => {
                reply.emit(0x163, self.at);
                reply.emit(0x162, self.at);
                self.life = life.min(self.max);
                reply.redraw = true;
            }
            Action::Buff { good, duration } => {
                if duration > 0 {
                    reply.emit(if good { 0x164 } else { 0x165 }, self.at);
                }
            }
        }
    }
}

#[derive(Debug, Default)]
struct Battle {
    id: i32,
    sides: [Side; 2],
    /// The server ended the battle; it goes away once every action was shown.
    finishing: bool,
    elapsed: f32,
}
impl Battle {
    fn has(&self, net_id: i32) -> bool {
        self.sides.iter().any(|side| side.net_id == net_id)
    }
}

/// The running battles in the world.
#[derive(Debug, Default)]
pub struct CardBattles {
    list: Vec<Battle>,
}
impl CardBattles {
    /// Whether this avatar is in a card battle (avatar +0x36e8 >= 0).
    pub fn contains(&self, net_id: i32) -> bool {
        self.list.iter().any(|battle| battle.has(net_id))
    }

    /// 5.63 1405509a0. Unknown sides, battles and players are ignored.
    pub fn event(
        &mut self,
        e: Event,
        data: &[u8],
        actors: &Actors,
        local: Option<i32>,
    ) -> Result<Reply, String> {
        let mut reply = Reply::default();
        match e.event {
            0 if !data.is_empty() => self.start(e.battle, data, actors, local, &mut reply)?,
            1..=6 => {
                let Some(battle) = self.list.iter_mut().find(|battle| battle.id == e.battle) else {
                    return Ok(reply);
                };
                if e.event == 5 {
                    battle.finishing = true;
                    return Ok(reply);
                }
                let Some(side) = usize::try_from(e.a).ok().and_then(|i| battle.sides.get_mut(i))
                else {
                    return Ok(reply);
                };
                match e.event {
                    1 => {
                        side.push(Action::Element(e.b));
                        if e.d > 0 {
                            side.push(Action::Damage { life: e.c });
                        }
                    }
                    2 => side.push(Action::Card { item: e.c, activated: e.d > 0 }),
                    3 => side.push(Action::Heal { life: e.c }),
                    4 => {
                        for record in data.chunks_exact(12).take(usize::try_from(e.c).unwrap_or(0)) {
                            let int = |at: usize| i32::from_le_bytes(record[at..at + 4].try_into().unwrap());
                            if int(0) > 0 {
                                side.push(Action::Buff { good: int(4) != 0, duration: int(8) });
                            }
                        }
                    }
                    _ => {
                        side.on = false;
                        reply.redraw = true;
                    }
                }
            }
            // The active battle pet of a player changes.
            99 => {
                if let Some(player) = actors.get(&e.a) {
                    let [x, y] = player.center_point();
                    reply.battle_pet = Some((e.a, e.c));
                    reply.show_item(e.c, e.d > 0, [x, y - 48.]);
                }
            }
            _ => {}
        }
        Ok(reply)
    }

    fn start(
        &mut self,
        id: i32,
        data: &[u8],
        actors: &Actors,
        local: Option<i32>,
        reply: &mut Reply,
    ) -> Result<(), String> {
        let sides = read_sides(data)?;
        let index = self.list.iter().position(|battle| battle.id == id);
        // Without both avatars there is no battle.
        if sides.iter().any(|(net_id, ..)| !actors.contains_key(net_id)) {
            if let Some(index) = index {
                self.list.remove(index);
                reply.redraw = true;
            }
            return Ok(());
        }
        let index = match index {
            Some(index) => index,
            None if self.list.len() >= MAX_BATTLES => return Err("too many card battles".into()),
            None => {
                self.list.push(Battle { id, ..Battle::default() });
                self.list.len() - 1
            }
        };
        let battle = &mut self.list[index];
        battle.finishing = false;
        battle.elapsed = 0.;
        for (side, (net_id, life, max)) in battle.sides.iter_mut().zip(sides) {
            // Actions still queued by a restarted battle stay.
            let queue = std::mem::take(&mut side.queue);
            *side = Side { net_id, life, max, on: true, at: actors[&net_id].center_point(), queue };
        }
        reply.redraw = true;
        if let Some(player) = local.filter(|id| battle.has(*id)).and_then(|id| actors.get(&id)) {
            reply.sounds.push((GONG, player.center_point()));
            reply.music = Some(Some(MUSIC));
        }
        Ok(())
    }

    /// 5.63 140833170, once per frame with the frame time in seconds.
    pub fn update(&mut self, dt: f32, actors: &Actors, local: Option<i32>) -> Reply {
        let mut reply = Reply::default();
        self.list.retain_mut(|battle| {
            for side in &mut battle.sides {
                if let Some(player) = actors.get(&side.net_id) {
                    side.at = player.center_point();
                }
            }
            if battle.finishing && battle.sides.iter().all(|side| side.queue.is_empty()) {
                if local.is_some_and(|id| battle.has(id)) {
                    reply.music = Some(None);
                }
                reply.redraw = true;
                return false;
            }
            battle.elapsed += dt;
            if battle.elapsed > PACE {
                // Two rounds, so an element and its damage appear together.
                for _ in 0..2 {
                    for side in &mut battle.sides {
                        let Some(action) = side.queue.pop_front() else { continue };
                        // Actions of an avatar that left are dropped.
                        if actors.contains_key(&side.net_id) {
                            side.run(action, &mut reply);
                            battle.elapsed = 0.;
                        }
                    }
                }
            }
            true
        });
        reply
    }

    /// 5.63 140832e40, called by the original after an avatar of the battle was drawn.
    pub fn draw_health_bars(&self, c: &mut Canvas, camera: &Camera, actors: &Actors) {
        for battle in &self.list {
            if !battle.sides.iter().any(|side| actors.contains_key(&side.net_id)) {
                continue;
            }
            for side in battle.sides.iter().filter(|side| side.on) {
                let at = actors.get(&side.net_id).map_or(side.at, Player::center_point);
                let bar = bar(c.width as f32, camera.zoom, camera.project(at));
                let part = if side.max > 0 { side.life as f32 / side.max as f32 } else { 0. };
                c.rect(bar, [0, 0, 0, 255]);
                if part > 0. {
                    c.rect(Rect { w: bar.w * part, ..bar }, [0, 255, 0, 255]);
                    c.outline(bar, [255; 4], 1.);
                }
            }
        }
    }
}

/// The bar over an avatar whose centre is at `at` on a screen `width` pixels wide.
fn bar(width: f32, zoom: f32, at: [f32; 2]) -> Rect {
    let w = (width / 10.).floor();
    let h = (width * 10.).trunc() / 1024.;
    Rect { x: at[0] - w * 0.5, y: at[1] - (h * 0.5 + 66.) * zoom * 0.9, w, h }
}

/// Net id, life and full life of both sides: a name, then 14 bytes of which two are skipped.
fn read_sides(mut data: &[u8]) -> Result<[(i32, i32, i32); 2], String> {
    let mut take = |n: usize| -> Result<&[u8], String> {
        let (head, rest) = data.split_at_checked(n).ok_or("truncated card battle")?;
        data = rest;
        Ok(head)
    };
    let mut sides = [(0, 0, 0); 2];
    for side in &mut sides {
        let name = take(2)?;
        let length = u16::from_le_bytes([name[0], name[1]]);
        take(length.into())?;
        let fields = take(14)?;
        let int = |at: usize| i32::from_le_bytes(fields[at..at + 4].try_into().unwrap());
        *side = (int(0), int(6), int(10));
    }
    Ok(sides)
}

// ---------------------------------------------------------------- dialog

/// Milliseconds a player has for a turn.
const TURN: i64 = 20_000;
/// Stands in for the clock text while its record is looked up.
const MARK: &str = "@card battle clock@";

/// The turn clock of the card battle dialog. When it runs out, the client itself presses the
/// "do nothing" button, which answers the dialog like a tap would.
#[derive(Debug, Clone, PartialEq)]
pub struct Countdown {
    start: Duration,
    clock: usize,
    button: usize,
    done: bool,
}
/// What one frame of the clock asks for.
#[derive(Debug, Default, PartialEq)]
pub struct Tick {
    /// The clock text changed.
    pub redraw: bool,
    /// Press this dialog record.
    pub press: Option<usize>,
}
impl Countdown {
    /// Builds the dialog of `OnCardBattleDialogRequest` with `parse`, and its clock when the
    /// dialog asks for a turn: its first `embed_data` is `action|0`, and it has both a clock
    /// and a button named `passturn...`.
    pub fn open(
        payload: &[u8],
        now: Duration,
        parse: impl Fn(&[u8]) -> Result<Dialog, String>,
    ) -> Result<(Dialog, Option<Self>), String> {
        let mut dialog = parse(payload)?;
        let countdown = Self::find(payload, &dialog, now, parse);
        if let Some(countdown) = &countdown {
            countdown.write(now, &mut dialog);
        }
        Ok((dialog, countdown))
    }
    fn find(
        payload: &[u8],
        dialog: &Dialog,
        now: Duration,
        parse: impl Fn(&[u8]) -> Result<Dialog, String>,
    ) -> Option<Self> {
        if !asks_for_turn(payload) {
            return None;
        }
        let button = dialog.records.iter().position(
            |record| matches!(record, Record::Button { name, .. } if name.starts_with("passturn")),
        )?;
        // The dialog keeps no name for the clock, so parse a copy with a recognisable text.
        let marked = parse(&mark_clock(payload)?).ok()?;
        let clock = marked.records.iter().position(
            |record| matches!(record, Record::SmallText { text, .. } if text.contains(MARK)),
        )?;
        Some(Self { start: now, clock, button, done: false })
    }

    /// 5.63 140831330, once per frame while the dialog is open.
    pub fn update(&mut self, now: Duration, dialog: &mut Dialog) -> Tick {
        if self.done {
            return Tick::default();
        }
        let redraw = self.write(now, dialog);
        self.done = self.elapsed(now) >= TURN;
        Tick { redraw, press: self.done.then_some(self.button) }
    }
    fn elapsed(&self, now: Duration) -> i64 {
        now.saturating_sub(self.start).as_millis() as i64
    }
    fn write(&self, now: Duration, dialog: &mut Dialog) -> bool {
        let value = (TURN / 1000 - self.elapsed(now) / 1000).to_string();
        match dialog.records.get_mut(self.clock) {
            Some(Record::SmallText { text, .. }) if *text != value => {
                *text = value;
                true
            }
            _ => false,
        }
    }
}

fn fields(line: &[u8]) -> Vec<&[u8]> {
    line.split(|b| *b == b'|').collect()
}

/// The first embedded line is `action|<n>` with `atoi(n) == 0`.
fn asks_for_turn(payload: &[u8]) -> bool {
    let Some(line) = payload.split(|b| *b == b'\n').map(fields).find(|f| f[0] == b"embed_data")
    else {
        return false;
    };
    let number = line.get(2).copied().unwrap_or_default().trim_ascii_start();
    let digits = number.strip_prefix(b"-").or(number.strip_prefix(b"+")).unwrap_or(number);
    line.get(1) == Some(&b"action".as_slice())
        && digits.iter().take_while(|b| b.is_ascii_digit()).all(|b| *b == b'0')
}

/// The payload with the text of its first clock replaced by `MARK`.
fn mark_clock(payload: &[u8]) -> Option<Vec<u8>> {
    let mut lines: Vec<Vec<u8>> = payload.split(|b| *b == b'\n').map(<[u8]>::to_vec).collect();
    let line = lines.iter_mut().find(|line| line.starts_with(b"add_clock|"))?;
    let mut parts = fields(line);
    *parts.get_mut(1)? = MARK.as_bytes();
    let marked = parts.join(&b'|');
    *line = marked;
    Some(lines.join(&b'\n'))
}

#[cfg(test)]
mod tests;
