//! Steam machines: game update 32 and the puffs the client moves by itself.
//! HandleSteamEvent (5.43 `140bb42b0`, 5.63 `140551040`) and SteamManager (5.43 `140cbdfd0`,
//! 5.63 `14068bb50`; Update `14068bde0`). Both were read in full in 5.43 and 5.63 and agree.

use crate::hazards::{remaining_ms, set_effect_timer};
use crate::items::{ItemDatabase, ItemInfo};
use crate::particles::{Add, Particles};
use crate::world::{Tile, TileExtra, World};
use std::time::Duration;

const STOMPER: u16 = 3270;
const VALVE: u16 = 3280;
const ORGAN: u16 = 3282;
const VENT: u16 = 3284;
const DOOR: u16 = 3286;
const COLLECTOR: u16 = 3412;
const SCRAMBLER: u16 = 3414;
const REVOLVER: u16 = 3496;
const LAUNCHER: u16 = 3498;
const ENGINE: u16 = 3558;
const PIPE: u16 = 3592;
const STORAGE: u16 = 3724;
const STORAGE_BROKEN: u16 = 3726;
const FUNNEL: u16 = 3752;
const FUNNEL_UP: u16 = 3754;
const FUNNEL_DOWN: u16 = 3756;
const CROSSOVER: u16 = 3766;
const CRANK: u16 = 3768;
const LAMP: u16 = 3770;
const SPIKES: u16 = 3772;
const SIDE_SLIDER: u16 = 3262;
const UP_SLIDER: u16 = 3264;
const BELLOWS: u16 = 3266;
const RISER_BELLOWS: u16 = 3268;

/// Tile flags: a puff that has nowhere to go, flipped, and switched on.
const KILL: u16 = 4;
const FLIPPED: u16 = 0x20;
const ON: u16 = 0x40;
/// Right, down, left, up.
const STEP: [[i32; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];
const NOTES: [&str; 10] = [
    "piano", "bass", "drum", "sax", "flute", "spanish_guitar", "violin", "lyre", "electric_guitar",
    "mexican_trumpet",
];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Puff {
    at: [i32; 2],
    dir: usize,
    life: u8,
    waiting: u8,
}

#[derive(Clone, Debug)]
pub struct Steam {
    puffs: [Puff; 50],
    updated: Duration,
    /// Tiles whose flags change when their effect timer ends.
    timed: Vec<usize>,
}
impl Default for Steam {
    fn default() -> Self {
        Self { puffs: [Puff::default(); 50], updated: Duration::ZERO, timed: Vec::new() }
    }
}

/// What the steam did this time: sounds with their position (none for the organ's notes).
pub type Sounds = Vec<(String, Option<[f32; 2]>)>;

fn index(world: &World, [x, y]: [i32; 2]) -> Option<usize> {
    (x >= 0 && y >= 0 && x < world.width as i32 && y < world.height as i32)
        .then(|| y as usize * world.width as usize + x as usize)
}
fn center([x, y]: [i32; 2]) -> [f32; 2] {
    [x as f32 * 32. + 16., y as f32 * 32. + 16.]
}
/// The direction a Scrambler or Collector keeps in flags 0x20 and 0x200.
fn turned_to(flags: u16) -> usize {
    usize::from(flags & FLIPPED != 0) * 2 + usize::from(flags & 0x200 != 0)
}
fn turn(tile: &mut Tile, dir: u16) {
    tile.flags = tile.flags & !0x220 | (dir % 2 * 16 + dir / 2 + 2) * 32;
}

/// Tile::AcceptsSteam and the direction limits of the tile a puff would enter.
fn enters(tile: &Tile, items: &ItemDatabase, dir: usize) -> bool {
    let id = tile.foreground;
    let action = items.records.get(id as usize).map_or(0, |i| i.action);
    if !matches!(action, 69..=71) && !matches!(id, DOOR | LAUNCHER | PIPE | STORAGE | SPIKES | LAMP) {
        return false;
    }
    let sideways = dir % 2 == 0;
    match id {
        LAMP | SPIKES => dir == 3,
        CRANK => (tile.flags & ON != 0) == sideways,
        VALVE => match dir {
            0 => tile.flags & FLIPPED != 0,
            2 => tile.flags & FLIPPED == 0,
            _ => true,
        },
        VENT => !sideways,
        STORAGE => dir != 1,
        _ => true,
    }
}

impl Steam {
    /// The tiles of the live puffs.
    #[cfg(test)]
    pub(crate) fn live_puffs(&self) -> Vec<[i32; 2]> {
        self.puffs.iter().filter(|p| p.life != 0).map(|p| p.at).collect()
    }

    /// SteamManager::AddPuff: the first dead puff, or else the one with the least life.
    fn add(&mut self, at: [i32; 2], dir: usize) {
        if let Some(puff) = self.puffs.iter_mut().min_by_key(|p| p.life) {
            *puff = Puff { at, dir, life: 100, waiting: 0 };
        }
    }

    /// HandleSteamEvent. `at` is the tile.
    pub fn receive(
        &mut self,
        event: u8,
        at: [i32; 2],
        world: &mut World,
        items: &ItemDatabase,
        particles: &mut Particles,
        now: Duration,
    ) -> Sounds {
        let mut sounds = Vec::new();
        let Some(i) = index(world, at) else { return sounds };
        let tile = &mut world.tiles[i];
        let id = tile.foreground;
        let Some(item) = items.records.get(id as usize) else { return sounds };
        let here = center(at);
        let own = (String::from_utf8_lossy(&item.extra_file).into_owned(), Some(here));
        let time = item.audio_volume.into();
        let mut burst = |y: f32, angle: f32, value: f32| {
            particles.add(0xa2, [here[0], y], Add { angle, value, ..Add::default() });
        };
        match event {
            0 | 16 | 18 | 19 => {
                set_effect_timer(tile, time, now);
                sounds.push(own);
                self.add(at, match event { 0 => 1, 16 => 3, 18 => 0, _ => 2 });
                if id == ENGINE {
                    burst(here[1] - 16., 270., 0.);
                }
            }
            1 | 2 if id == VALVE => {
                sounds.push(own);
                tile.flags = tile.flags & !FLIPPED | ON | if event == 2 { FLIPPED } else { 0 };
                set_effect_timer(tile, 3000, now);
                self.watch(i);
            }
            3 if id == VENT => {
                set_effect_timer(tile, time, now);
                tile.flags |= ON;
                sounds.push(own);
                burst(here[1], if tile.flags & FLIPPED != 0 { 180. } else { 0. }, 0.);
            }
            4 | 5 if id == DOOR => {
                tile.flags = tile.flags & !ON | if event == 4 { ON } else { 0 };
                burst(here[1], 0., 1.);
                sounds.push(own);
            }
            6..=9 => turn(tile, u16::from(event) - 6),
            10..=13 => {
                turn(tile, u16::from(event) - 10);
                sounds.push(own);
            }
            14 if id == LAUNCHER => {
                tile.flags |= ON;
                set_effect_timer(tile, 1000, now);
            }
            15 if id == LAUNCHER => {
                tile.flags &= !ON;
                sounds.push(own);
                burst(here[1], 90., 0.);
            }
            17 => tile.flags |= KILL,
            20 | 21 if id == STORAGE => {
                set_effect_timer(tile, 1000, now);
                sounds.push(("audio/spell1.wav".into(), Some(here)));
                for _ in 0..10 {
                    let value = particles.rand().float(16., 48.);
                    let angle = particles.rand().float(0., 360.);
                    particles.add(0x9a, here, Add { angle, value, ..Add::default() });
                }
            }
            22 if id == STORAGE => {
                if let Some(broken) = items.records.get(STORAGE_BROKEN as usize) {
                    crate::interaction::set_foreground(world, i, broken);
                }
                sounds.push(("audio/bigboom.wav".into(), Some(here)));
                particles.add(0x61, here, Add { value: STORAGE.into(), ..Add::default() });
            }
            23 if id == LAMP => {
                tile.flags |= ON;
                set_effect_timer(tile, 10_000, now);
                self.watch(i);
            }
            24 | 25 if id == SPIKES => {
                tile.flags = tile.flags & !ON | if event == 24 { ON } else { 0 };
                set_effect_timer(tile, 500, now);
                sounds.push((format!("audio/hiss{}.wav", event - 21), Some(here)));
            }
            _ => {}
        }
        sounds.retain(|(file, _)| !file.is_empty());
        sounds
    }

    fn watch(&mut self, tile: usize) {
        if !self.timed.contains(&tile) {
            self.timed.push(tile);
        }
    }

    /// SteamManager::Update, and the flag changes DrawTile makes when a timer ends. The
    /// original makes those only for tiles on screen.
    pub fn update(
        &mut self,
        world: &mut World,
        items: &ItemDatabase,
        particles: &mut Particles,
        now: Duration,
    ) -> Sounds {
        self.timed.retain(|&i| {
            let Some(tile) = world.tiles.get_mut(i) else { return false };
            if tile.effect_timer != Duration::ZERO && remaining_ms(tile, now) > 0 {
                return true;
            }
            if tile.effect_timer != Duration::ZERO {
                match tile.foreground {
                    VALVE => tile.flags ^= FLIPPED,
                    LAMP => tile.flags &= !ON,
                    _ => {}
                }
            }
            false
        });
        let mut sounds = Vec::new();
        let second = Duration::from_secs(1);
        if now.saturating_sub(self.updated) > second {
            self.updated = now - second;
        }
        while now.saturating_sub(self.updated) > Duration::from_millis(100) {
            self.updated += Duration::from_millis(100);
            for i in 0..self.puffs.len() {
                if self.puffs[i].life != 0 {
                    self.step(i, world, items, particles, now, &mut sounds);
                }
            }
        }
        sounds
    }

    fn step(
        &mut self,
        i: usize,
        world: &mut World,
        items: &ItemDatabase,
        particles: &mut Particles,
        now: Duration,
        sounds: &mut Sounds,
    ) {
        let Puff { at, dir: came, .. } = self.puffs[i];
        let tile = index(world, at);
        let angle = particles.rand().float(0., 360.);
        particles.add(0x14, center(at), Add { angle, ..Add::default() });
        if self.puffs[i].waiting != 0 {
            let here = tile.map(|t| &mut world.tiles[t]);
            match here {
                Some(tile) if tile.flags & KILL != 0 => {
                    tile.flags &= !KILL;
                    (self.puffs[i].waiting, self.puffs[i].life) = (0, 0);
                    return;
                }
                Some(Tile { foreground: VALVE | SCRAMBLER | COLLECTOR, flags, .. }) if *flags & ON != 0 => {
                    self.puffs[i].waiting = 0;
                }
                _ => {
                    self.puffs[i].waiting -= 1;
                    if self.puffs[i].waiting == 0 {
                        self.puffs[i].life = 0;
                    }
                    return;
                }
            }
        }
        let mut open: [bool; 4] = std::array::from_fn(|d| {
            index(world, [at[0] + STEP[d][0], at[1] + STEP[d][1]])
                .is_some_and(|t| enters(&world.tiles[t], items, d))
        });
        let ways = open.iter().filter(|o| **o).count();
        let mut dir = came;
        if let Some(t) = tile {
            let tile = &mut world.tiles[t];
            let (id, on, flipped) = (tile.foreground, tile.flags & ON != 0, tile.flags & FLIPPED != 0);
            let only = |open: &mut [bool; 4], ways: &[usize]| {
                for (d, open) in open.iter_mut().enumerate() {
                    *open &= ways.contains(&d);
                }
            };
            match id {
                ORGAN if remaining_ms(tile, now) == 0 => {
                    if let Some(TileExtra::Known { kind: 30, bytes }) = &tile.extra
                        && let Some((&instrument, note)) = bytes.split_first()
                        && let Some(note) = note.first_chunk()
                    {
                        let mut note = (i32::from_le_bytes(*note) % 26).max(0);
                        if instrument == 3 {
                            note %= 7;
                        }
                        if let Some(name) = usize::from(instrument).checked_sub(1).and_then(|n| NOTES.get(n)) {
                            sounds.push((format!("audio/notes/{name}_{note}.wav"), None));
                        }
                        set_effect_timer(tile, items.records[id as usize].audio_volume.into(), now);
                    }
                }
                DOOR | LAUNCHER | STORAGE => {
                    self.puffs[i].life = 0;
                    return;
                }
                LAMP | SPIKES => self.puffs[i].life = 0,
                CROSSOVER => {
                    dir = if flipped { 3 - dir } else { dir ^ 1 };
                    only(&mut open, &[dir]);
                }
                CRANK => only(&mut open, if on { &[0, 2] } else { &[1, 3] }),
                FUNNEL | FUNNEL_UP | FUNNEL_DOWN => {
                    dir = match id {
                        FUNNEL if !flipped => 0,
                        FUNNEL => 2,
                        FUNNEL_UP => 3,
                        _ => 1,
                    };
                    only(&mut open, &[dir]);
                }
                VALVE | SCRAMBLER if !on => {
                    self.puffs[i].waiting = 30;
                    return;
                }
                VALVE => {
                    open[if flipped { 0 } else { 2 }] = false;
                    if dir % 2 == 1 {
                        dir = if open[0] { 0 } else if open[2] { 2 } else { dir };
                    }
                    tile.flags = (tile.flags & !ON) ^ FLIPPED;
                    tile.effect_timer = Duration::ZERO;
                }
                SCRAMBLER => {
                    dir = turned_to(tile.flags);
                    tile.flags &= !ON;
                }
                COLLECTOR => {
                    self.puffs[i].waiting = 200;
                    let held = |p: &Puff| p.life != 0 && p.at == at && p.waiting != 0;
                    let waiting = self.puffs.iter().filter(|p| held(p)).count();
                    if ways + usize::from(!open[(came + 2) % 4]) > waiting + 1 || !on {
                        return;
                    }
                    let kept = turned_to(tile.flags);
                    tile.flags &= !ON;
                    let mut ways = (0..4).filter(|&d| d != kept && open[d]);
                    for puff in self.puffs.iter_mut().filter(|p| held(p)) {
                        if let Some(d) = ways.next() {
                            *puff = Puff { at: [at[0] + STEP[d][0], at[1] + STEP[d][1]], dir: d, life: puff.life - 1, waiting: 0 };
                        } else {
                            puff.waiting = puff.waiting.min(30);
                        }
                    }
                    return;
                }
                _ => {}
            }
        }
        // Ahead, else to the right, else to the left; never back.
        let puff = &mut self.puffs[i];
        match [dir, (dir + 1) % 4, (dir + 3) % 4].into_iter().find(|&d| open[d]) {
            Some(d) => {
                puff.at = [at[0] + STEP[d][0], at[1] + STEP[d][1]];
                (puff.dir, puff.life) = (d, puff.life.saturating_sub(1));
            }
            None => puff.life = 0,
        }
    }
}

/// Where DrawTile (5.63 `14045da90`, from `14046363d`) puts the frame of a steam machine that
/// moves, as `[x, y, width, height]` in world pixels from the tile's corner. `None` draws the
/// frame as usual; an empty list draws nothing.
///
/// `front` is the pass in front of the players, `flipped` tile flag 0x20 and `age` the seconds
/// since the map arrived, which cool the engine.
pub fn frames(
    tile: &Tile,
    item: &ItemInfo,
    at: [usize; 2],
    front: bool,
    flipped: bool,
    now: Duration,
    age: u32,
) -> Option<Vec<[f32; 4]>> {
    let left = remaining_ms(tile, now) as f32;
    let on = tile.flags & ON != 0;
    let part = match item.audio_volume {
        0 => 0.,
        total => left / total as f32,
    };
    // Both stretch around the middle of the tile's bottom edge.
    let wide = |k: f32| vec![[16. - 16. * k, 0., 32. * k, 32.]];
    let tall = |k: f32| vec![[0., 32. - 32. * k, 32., 32. * k]];
    match tile.foreground {
        // Out in half a second, back in as fast.
        SPIKES if !front => {
            let out = match (on, left > 0.) {
                (true, true) => (500. - left) / 500.,
                (true, false) => 1.,
                (false, _) => left / 500.,
            };
            Some(if out > 0. { tall(out) } else { Vec::new() })
        }
        // The cylinder turns: its width swings eight times in the effect time.
        REVOLVER if !front && left > 0. => {
            let mut turn = part * 8.;
            while turn > 2. {
                turn -= 2.;
            }
            let side = (turn - if turn > 1. { 1.5 } else { 0.5 }).abs();
            Some(wide((side * 2.1).clamp(0.1, 1.)))
        }
        LAUNCHER if !front && (on || left > 0.) => Some(tall(part * 0.5 + 0.5)),
        // Two pistons, which pump against each other from 500 degrees on.
        ENGINE if front => {
            let heat = match &tile.extra {
                Some(TileExtra::Known { kind: 38, bytes }) => {
                    bytes.first_chunk().map_or(0, |b| u32::from_le_bytes(*b)).saturating_sub(age)
                }
                _ => 0,
            };
            let pump = if heat >= 500 {
                let ms = (now.as_millis() as u64 + (at[0] + at[1]) as u64 * 100) % 1000;
                (ms as f32 / 1000. * std::f32::consts::TAU).sin() * 3.
            } else {
                0.
            };
            let side = if flipped { 1. } else { -1. };
            Some(vec![[side * 3., 9. + pump, 32., 32.], [side * 9., 9. - pump, 32., 32.]])
        }
        // These two slide out of their block and back: sideways, and up.
        SIDE_SLIDER | UP_SLIDER if front => {
            let ms = (now.as_millis() as u64 + (at[0] + at[1]) as u64 * 100) % 2000;
            let out = (ms as f32 / 2000. * std::f32::consts::TAU).sin() * 10.;
            let out = if out < 0. { out / 10. } else { out };
            let side = if flipped { -out } else { out };
            Some(vec![if tile.foreground == UP_SLIDER { [0., -out, 32., 32.] } else { [side, 0., 32., 32.] }])
        }
        // `140463346`: bellows shrink and widen around their middle, one sideways and one upwards.
        BELLOWS | RISER_BELLOWS if front => {
            let ms = (now.as_millis() as u64 + (at[0] + at[1]) as u64 * 100) % 2000;
            let sin = (ms as f32 / 2000. * std::f32::consts::TAU).sin() * 0.6;
            let size = 32. * (1. - if sin < 0. { sin * 0.15 } else { sin });
            let from = 16. - size * 0.5;
            Some(vec![if tile.foreground == BELLOWS { [from, 0., size, 32.] } else { [0., from, 32., size] }])
        }
        _ => None,
    }
}

#[cfg(test)]
#[path = "steam_tests.rs"]
mod tests;
