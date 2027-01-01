// SPDX-License-Identifier: MIT
//! Worn items whose pictures depend on what their wearer did before: how long they have stood
//! still, whether a punch has just ended, or which frame their wings had reached. `classes::TABLE`
//! has what these items draw at every moment; this file adds the rest.
//!
//! Cells, places and sizes are from the recording of the 5.63 classes, which could not show how
//! fast they change. The times and the order of the states are from the 5.43 code only and were
//! not checked in 5.63. Celestial Tendrils, the Nest Hat, the fish of 10170, the dragon 6298 and the
//! dragon of the Draconic Soul Aura are from the 5.43 code as well. Left out: the four glow rings of the Steampunk Clock, which 5.43 draws and
//! the 5.63 recording does not have.
use crate::{
    avatar::Player,
    avatar_animation::AnimationState,
    clothing::effects::{Figure, Motion, Sprite},
    emotes::{Emote, Rand},
    punch_effects::Body,
};

const HARVEST_SHAWL: u16 = 10148;
const NEON_WINGS: u16 = 10172;
const EAGLE_CROWN: u16 = 10330;
const STEAMPUNK_CLOCK: u16 = 10714;
const HELPING_HAND: u16 = 10754;
const CHIVO_MASK: u16 = 10804;
const FALL_WINGS: u16 = 11238;
const DEMON: u16 = 11322;
const SHAWL_2: u16 = 11378;
const KITE: u16 = 11792;
const OWL_CROWN: u16 = 11906;
const OWL_CROWN_2: u16 = 11908;
const NEPTUNES_CROWN: u16 = 12188;
const MOON_CLAWS: u16 = 12404;
const TENDRILS: u16 = 14288;
const TENDRILS_2: u16 = 14290;
const NEST_HAT: u16 = 9444;
pub(super) const AQUA_WINGS: u16 = 10170;
pub(super) const HEART_AURA: u16 = 10644;
const SMOKING_DRAGON: u16 = 6298;
const SOUL_AURA: u16 = 10576;
const SHAWL_3: u16 = 12418;
const KOACH: u16 = 13966;
const SCORCHED_WINGS: u16 = 13968;

const PARTICLES3: &str = "game/particles3.rttex";
const PARTICLES4: &str = "game/particles4.rttex";
const PARTICLES2: &str = "game/particles2.rttex";
const PARTICLES5: &str = "game/particles5.rttex";
const PARTICLES6: &str = "game/particles6.rttex";
const LARGE13: &str = "game/particles_large13.rttex";
const PARTICLES7: &str = "game/particles7.rttex";
const PARTICLES9: &str = "game/particles9.rttex";
const COSMETICS1: &str = "game/player_cosmetics1.rttex";
const COSMETICS2: &str = "game/player_cosmetics2.rttex";
const LARGE2: &str = "game/particles_large2.rttex";
const LARGE3: &str = "game/particles_large3.rttex";
const LARGE4: &str = "game/particles_large4.rttex";
const LARGE5: &str = "game/particles_large5.rttex";
const LARGE7: &str = "game/particles_large7.rttex";
const LARGE11: &str = "game/particles_large11.rttex";
const FEET16: &str = "game/player_feet16.rttex";
const GEAR: &str = "game/wn_quaa.rttex";

/// The sheets item `id` needs besides its own; empty for items this file does not draw.
pub fn sheets(id: u16) -> &'static [&'static str] {
    match id {
        HARVEST_SHAWL => &[PARTICLES3, COSMETICS1],
        EAGLE_CROWN => &[PARTICLES3, COSMETICS1],
        STEAMPUNK_CLOCK => &[GEAR, PARTICLES7, LARGE2],
        HELPING_HAND => &[PARTICLES7],
        CHIVO_MASK => &[COSMETICS2, LARGE2],
        FALL_WINGS => &[LARGE3],
        DEMON => &[PARTICLES9],
        SHAWL_2 => &[COSMETICS2, LARGE4],
        KITE | OWL_CROWN | OWL_CROWN_2 => &[COSMETICS2, LARGE5],
        NEPTUNES_CROWN => &[COSMETICS2, LARGE5, PARTICLES4],
        MOON_CLAWS => &[LARGE7],
        SHAWL_3 => &[COSMETICS2, LARGE7],
        KOACH => &[FEET16],
        SCORCHED_WINGS => &[LARGE11],
        TENDRILS | TENDRILS_2 => &[LARGE13],
        NEST_HAT => &[COSMETICS1],
        AQUA_WINGS => &[PARTICLES5],
        HEART_AURA => &[LARGE2],
        SMOKING_DRAGON => &[PARTICLES2],
        SOUL_AURA => &[PARTICLES6],
        _ => &[],
    }
}

/// Four pictures that each grow for three seconds and then start again with another look.
fn growing(ms: u64) -> impl Iterator<Item = (f32, u64)> {
    (0..4).map(move |n| {
        let (time, turn) = ((ms + n * 750) % 3000, (ms + n * 750) / 3000 * 4 + n);
        (0.7 + 1.05 * time as f32 / 3000., turn.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 32)
    })
}

/// Up in `half` milliseconds and down again, between 0 and 1.
fn triangle(ms: u64, half: u64) -> f32 {
    let t = (ms % (2 * half)) as f32 / half as f32;
    t.min(2. - t)
}
fn frame(ms: u64, step: u64, count: u64) -> u32 {
    (ms / step % count) as u32
}

/// A glow that goes up and down during a punch and fades out after it. A punch that comes during
/// the fade waits until it is over.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Breath {
    level: f32,
    up: bool,
}
impl Breath {
    fn step(&mut self, punching: bool, by: f32) {
        self.level = (self.level + if self.up { by } else { -by }).clamp(0., 1.);
        self.up = punching && if self.up { self.level < 1. } else { self.level <= 0. };
    }
}

/// Frames that run forwards and backwards through one shared counter: 5.43
/// `FallWingsRenderObject::Update` 14097f9f0 and `NocturnalCrownRenderObject::UpdateStates`
/// 14081ef00.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Wings {
    state: Flap,
    frame: usize,
    time: f32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Flap {
    #[default]
    Idle,
    Move,
    Air,
    Punch,
}
impl Wings {
    /// `walk` is the number of frames while walking and how long one takes; in the air and during
    /// a punch there are four, 100 ms each.
    fn step(&mut self, m: Motion, walk: (usize, f32), dt: f32) {
        let before = self.state;
        self.time += dt * 1000. / if before == Flap::Move { walk.1 } else { 100. };
        let walks = m.on_ground && m.velocity[0].abs() > 0.1;
        let falls = !m.on_ground && m.velocity[1] > 0.1;
        let rises = !m.on_ground && m.velocity[1] < 0.;
        let ground = if walks { Flap::Move } else { Flap::Idle };
        let mut back = false;
        if before == Flap::Punch {
            back = !m.punching;
            if back && self.frame < 2 {
                self.state = ground;
            }
        } else if m.punching {
            self.state = Flap::Punch;
        } else if falls || rises {
            self.state = Flap::Air;
            back = falls;
        } else {
            self.state = ground;
        }
        let count = match self.state {
            Flap::Idle => 1,
            Flap::Move => walk.0,
            Flap::Air | Flap::Punch => 4,
        };
        if self.time > 1. {
            self.time = 0.;
            self.frame = if back { self.frame.saturating_sub(1) } else { self.frame + 1 };
            if self.frame >= count && self.state == Flap::Move {
                self.frame = 0;
            }
        }
        self.frame = self.frame.min(count - 1);
    }
}

/// 5.43 `SpriteAnimation::Update` 141022fb0: the next frame comes with the first update that makes
/// the time more than `step`, and what is over is lost.
pub(super) fn next_frame(time: &mut f32, step: f32, dt: f32) -> bool {
    *time += dt * 1000. / step;
    let next = *time > 1.;
    if next {
        *time = 0.;
    }
    next
}

/// Two tentacles that grow while their wearer jumps or punches: `CelestialTendrilsRenderObject`
/// 5.43 `OnInit`, `Update` and `RenderBackpack` 1409d0170.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Tendrils {
    flight: Flight,
    scale: f32,
    frame: u32,
    time: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Flight {
    Ground,
    Jump,
    DoubleJump,
    Fall,
    Punch,
}
impl Default for Tendrils {
    fn default() -> Self {
        Self { flight: Flight::Ground, scale: 0.5, frame: 0, time: 0. }
    }
}
impl Tendrils {
    fn step(&mut self, m: Motion, double_jumps: bool, dt: f32) {
        self.flight = match self.flight {
            _ if m.punching => Flight::Punch,
            _ if m.on_ground => Flight::Ground,
            _ if m.velocity[1] >= 0. => Flight::Fall,
            Flight::Ground => Flight::Jump,
            _ if double_jumps => Flight::DoubleJump,
            same => same,
        };
        let (size, share) = match self.flight {
            Flight::Punch => (1., 0.005),
            Flight::DoubleJump => (1., 0.02),
            Flight::Jump => (1., 0.01),
            _ => (0.5, 0.005_f32),
        };
        self.scale = size + (self.scale - size) * (1. - share).powf(dt * 60.);
        if next_frame(&mut self.time, if self.flight == Flight::Ground { 100. } else { 50. }, dt) {
            self.frame = (self.frame + 1) % 15;
        }
    }
}

/// The bird of the Nest Hat: a second of moving annoys it, three make it furious and two of rest
/// calm it. 5.43 `NestHatRenderObject::RenderHat`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Nest {
    moved: f32,
    rested: f32,
    mood: u32,
    emote: bool,
}
impl Nest {
    fn step(&mut self, m: Motion, furious: bool, dt: f32) {
        if m.velocity != [0.; 2] {
            self.moved += dt;
            self.rested = 0.;
            if self.moved > 1. {
                self.mood = self.mood.max(if self.moved > 3. { 2 } else { 1 });
            }
        } else if self.mood == 0 {
            self.moved = 0.;
        } else {
            self.moved += dt;
            self.rested += dt;
            if self.rested > 2. {
                (self.mood, self.moved) = (0, 0.);
            }
        }
        // The emote shows the furious frames and changes nothing.
        self.emote = furious;
    }
    fn cell(self, ms: u64) -> [u32; 2] {
        let column = match self.mood {
            _ if self.emote => 30 + frame(ms, 200, 2),
            0 => 28,
            1 => 28 + frame(ms, 200, 2),
            _ => 30 + frame(ms, 200, 2),
        };
        [column, 18]
    }
}

/// The dragon that comes out of the Draconic Soul Aura during a punch (5.43 `PunchBaseAnimation`,
/// `PunchStartAnimation`, `PunchIdleAnimation` and `PunchExitAnimation`), with its milliseconds.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Soul {
    Rest,
    Comes(f32),
    Stays(f32),
    Leaves(f32),
}
impl Soul {
    fn step(&mut self, punching: bool, dt: f32) {
        let ms = dt * 1000.;
        *self = match *self {
            Self::Rest if punching => Self::Comes(0.),
            Self::Rest => Self::Rest,
            Self::Comes(t) if t >= 300. => Self::Stays(0.),
            Self::Comes(t) => Self::Comes(t + ms),
            Self::Stays(_) if !punching => Self::Leaves(0.),
            Self::Stays(t) => Self::Stays(t + ms),
            Self::Leaves(t) if t >= 300. => Self::Rest,
            Self::Leaves(t) => Self::Leaves(t + ms),
        };
    }
    fn cell(self) -> Option<[u32; 2]> {
        let third = |t: f32| (t / 100.) as u32;
        let column = match self {
            Self::Rest => return None,
            Self::Comes(t) => third(t).min(2),
            Self::Stays(t) => 3 + third(t) % 3,
            Self::Leaves(t) => 2 - third(t).min(2),
        };
        Some([column, 13])
    }
}

/// The Scorched Wings burst into flames off the ground and during a punch (5.43
/// `ScorchedWingsRenderObject::Update` 14073bd50): one frame every 75 ms, the same counter for all.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Scorched {
    state: Blaze,
    time: f32,
    frame: usize,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Blaze {
    #[default]
    Ground,
    Jump,
    Fall,
    Punch,
}
impl Scorched {
    fn step(&mut self, m: Motion, dt: f32) {
        let before = self.state;
        self.time += dt * 1000. / 75.;
        if before != Blaze::Punch || m.punching || self.frame <= 1 {
            self.state = match () {
                _ if m.punching => Blaze::Punch,
                _ if m.on_ground => Blaze::Ground,
                _ if m.velocity[1] > 0.1 => Blaze::Fall,
                _ if m.velocity[1] < 0. => Blaze::Jump,
                _ => Blaze::Ground,
            };
        }
        if self.time > 1. {
            self.time = 0.;
            self.frame += 1;
            // While a punch goes on its first frames are not shown again.
            if before == Blaze::Punch && m.punching && self.frame > 6 {
                self.frame -= 4;
            }
        }
        self.frame %= self.cells().1 as usize;
    }
    /// The first cell and how many there are; they are all in row 15 but the folded wing.
    fn cells(&self) -> (u32, u32) {
        match self.state {
            Blaze::Ground => (9, 1),
            Blaze::Jump => (6, 10),
            Blaze::Fall => (9, 4),
            Blaze::Punch => (6, 10),
        }
    }
    fn cell(&self) -> [u32; 2] {
        let row = if self.state == Blaze::Ground { 14 } else { 15 };
        [self.cells().0 + self.frame as u32, row]
    }
}

/// 5.43 `SteampunkClockRenderObject::Update` 14073f3f0.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Clock {
    angle: f32,
    /// Seconds since the gear last moved on.
    tick: f32,
    /// The size of the ring that grows once per jump.
    jump: Option<f32>,
    /// The size the next one starts at: nothing for the very first.
    small: f32,
    jumped: bool,
    /// The size of the one that shrinks again and again during a fall.
    fall: Option<f32>,
    /// A ring was drawn, and its blending stays on the sheet.
    rung: bool,
}
impl Clock {
    fn step(&mut self, speed: f32, dt: f32) {
        self.rung |= self.jump.is_some() || self.fall.is_some();
        if speed < 0. && !self.jumped {
            self.jump = self.jump.or(Some(self.small));
        }
        if speed > 0. {
            self.fall = self.fall.or(Some(1.5));
        }
        self.tick += dt;
        if speed == 0. {
            if self.tick > 1. {
                (self.tick, self.angle) = (0., (self.angle + 10.) % 360.);
            }
            self.jumped = false;
            return;
        }
        self.tick = 0.;
        self.angle = (self.angle + 150. * dt) % 360.;
        self.fall = self.fall.map(|size| size - 0.5 * dt).filter(|&size| size >= 1.);
        if let Some(size) = self.jump {
            self.jumped = true;
            self.jump = Some(size + dt).filter(|&size| size <= 1.5);
            if self.jump.is_none() {
                self.small = 1.;
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Grip {
    #[default]
    Idle,
    Walk,
    /// Left behind where the jump began; the cell it had.
    Fade([u32; 2]),
    Hidden,
    Enter,
    Above,
    Leave,
}
/// The hand that walks behind its wearer and holds them up by the head when they fall: 5.43
/// `HelpingHandRenderObject::Update` 1408af320 and the `Transition` of its states.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Hand {
    grip: Grip,
    /// Milliseconds in this state.
    time: f32,
    at: Option<[f32; 2]>,
    /// Where the wearer was and how fast, for the last twenty updates; `next` is the oldest.
    steps: [([f32; 2], f32); 20],
    next: usize,
    /// Time not yet made into updates.
    rest: f32,
    /// The wearer's vertical speed one frame ago.
    speed: f32,
}
impl Hand {
    fn cell(&self) -> [u32; 2] {
        match self.grip {
            Grip::Idle => [[0, 6], [0, 7], [1, 7], [2, 7]][frame(self.time as u64, 200, 4) as usize],
            Grip::Walk => [3 + frame(self.time as u64, 200, 5), 6],
            Grip::Fade(cell) => cell,
            Grip::Above => [1, 6],
            Grip::Enter | Grip::Leave | Grip::Hidden => [15, 6],
        }
    }

    fn step(&mut self, body: Body, m: Motion, dt: f32) {
        use Grip::*;
        let goal = body.at(-16., 0.);
        let far = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
        // A hundred tiles away it belongs to another world.
        let mut at = self.at.filter(|&at| far(at, goal) < 3200.).unwrap_or_else(|| {
            self.steps = [(goal, 0.); 20];
            goal
        });
        // The original does this once per frame, at 60 frames a second.
        self.rest = (self.rest + dt * 60.).min(20.);
        while self.rest >= 1. {
            self.rest -= 1.;
            self.steps[self.next] = (goal, m.velocity[0]);
            self.next = (self.next + 1) % self.steps.len();
        }
        let (target, speed) = self.steps[self.next];
        if !matches!(self.grip, Fade(_)) {
            for axis in 0..2 {
                at[axis] += (target[axis] - at[axis]).clamp(-350. * dt, 350. * dt);
            }
            if far(at, target) > 64. {
                at = target;
            }
        }
        self.at = Some(at);

        let [_, down] = m.velocity;
        let (walks, falls, jumps) = (speed.abs() > 0.1, down >= 0.1, down.abs() > 0.1);
        let again = !m.on_ground && self.speed >= 0.1 && down < -0.1;
        self.speed = down;
        let next = match self.grip {
            Idle if jumps => Fade(self.cell()),
            Idle if walks => Walk,
            Walk if jumps => Hidden,
            Walk if !walks => Idle,
            Fade(_) if falls => Hidden,
            Fade(_) if self.time >= 500. => Idle,
            Hidden if m.on_ground => Idle,
            Hidden if falls => Enter,
            Enter if again => Leave,
            Enter if self.time >= 200. => Above,
            Above if m.on_ground || again => Leave,
            Leave if self.time >= 500. && m.on_ground => Idle,
            Leave if self.time >= 500. => Hidden,
            same => same,
        };
        self.time = if next == self.grip { self.time + dt * 1000. } else { 0. };
        self.grip = next;
    }
}

/// What these items remember from one frame to the next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State {
    /// On the ground and not moving, and the milliseconds since that changed.
    still: bool,
    since: f32,
    /// Milliseconds since the punch and since the jump began.
    punch: f32,
    air: f32,
    /// How far the demon and the wave have come, 1 when they are all there.
    rise: f32,
    mask: Breath,
    kite: Breath,
    angle: f32,
    moon: f32,
    wings: Wings,
    scorched: Scorched,
    owl: Wings,
    /// Milliseconds into the glow of the owl crowns.
    glow: f32,
    clock: Clock,
    hand: Hand,
    tendrils: Tendrils,
    nest: Nest,
    /// The size of the dragon's smoke. It is not seen until it is above 0.
    smoke: f32,
    puffs: u32,
    soul: Soul,
}
impl Default for State {
    fn default() -> Self {
        let dark = Breath { level: 0., up: false };
        Self {
            still: true,
            since: 60_000.,
            punch: 0.,
            air: 0.,
            rise: 0.,
            mask: dark,
            kite: dark,
            angle: 0.,
            moon: 0.,
            wings: Wings::default(),
            scorched: Scorched::default(),
            owl: Wings::default(),
            glow: 0.,
            clock: Clock { angle: 0., tick: 0., jump: None, small: 0., jumped: false, fall: None, rung: false },
            hand: Hand::default(),
            tendrils: Tendrils::default(),
            nest: Nest::default(),
            smoke: 0.,
            puffs: 0,
            soul: Soul::Rest,
        }
    }
}

/// One frame.
pub fn update(player: &mut Player, dt: f32) {
    let worn = player.looks();
    if worn.iter().all(|&id| sheets(id).is_empty()) {
        player.clothing_punches.timed = State::default();
        return;
    }
    let (m, body) = (Motion::of(player), Body::of(player));
    let (airborne_twice, furious) =
        (player.double_jumps(), player.pose.state == AnimationState::Emote(Emote::Furious));
    let draws = super::draws(player);
    let state = &mut player.clothing_punches.timed;
    state.step(m, body, dt);
    (0..draws).for_each(|_| state.step_drawn(m, dt));
    state.tendrils.step(m, airborne_twice, dt);
    state.nest.step(m, furious, dt);
    state.soul.step(m.punching, dt);
    if state.smoke >= 1. {
        state.puffs += 1;
        state.smoke = Rand::seeded(state.puffs.wrapping_mul(0x9e37_79b9)).float(-6., -3.);
    }
    state.smoke += 0.6 * dt;
}

impl State {
    /// How much of the Werewolf Claws' moon is there.
    pub fn moon(&self) -> f32 {
        self.moon
    }
    fn step(&mut self, m: Motion, body: Body, dt: f32) {
        self.mask.step(m.punching, dt / 1.5);
        let ms = dt * 1000.;
        self.punch = if m.punching { self.punch + ms } else { 0. };
        self.air = if m.on_ground { 0. } else { self.air + ms };
        self.glow = (self.glow + ms) % 2500.;
        self.scorched.step(m, dt);
        self.hand.step(body, m, dt);
    }

    /// What the original counts in `Update` or in a drawing method without asking whether the
    /// frame is a new one: see `super::draws`.
    fn step_drawn(&mut self, m: Motion, dt: f32) {
        let still = m.on_ground && m.velocity[0] == 0.;
        self.since = if still == self.still { self.since + dt * 1000. } else { 0. };
        self.still = still;
        let up = if m.punching { 1. } else { -1. };
        self.rise = (self.rise + up * dt).clamp(0., 1.);
        self.moon = (self.moon + up * dt / 4.).clamp(0., 1.);
        self.kite.step(m.punching, dt / 3.);
        let fast = m.punching || m.velocity[1] != 0.;
        self.angle = (self.angle + dt * if fast { 52. } else { 8. }) % 360.;
        self.wings.step(m, (5, 200.), dt);
        let lit = self.owl.state;
        self.owl.step(m, (1, 100.), dt);
        let bright = |flap| matches!(flap, Flap::Air | Flap::Punch);
        if bright(lit) && !bright(self.owl.state) {
            self.glow = 2000.;
        }
        self.clock.step(m.velocity[1], dt);
    }

    /// The cell of the demon and of the wave.
    fn risen(&self, ms: u64) -> Option<u32> {
        match self.rise {
            0. => None,
            t if t < 1. => Some((t * 3.9) as u32),
            _ => Some(3 + frame(ms, 100, 3)),
        }
    }

    /// How bright the hat and the owl of the two owl crowns are.
    fn owl_light(&self) -> [f32; 2] {
        if matches!(self.owl.state, Flap::Air | Flap::Punch) {
            return [1.; 2];
        }
        let up = match self.glow {
            t if t < 500. => 0.,
            t if t < 1000. => (t - 500.) / 500.,
            t if t < 2000. => 1.,
            t => (2500. - t) / 500.,
        };
        [up, 0.3 + 0.7 * up]
    }
}

pub(super) struct Pen<'a> {
    pub fig: Figure,
    pub left: bool,
    pub out: &'a mut Vec<Sprite<'static>>,
}
impl Pen<'_> {
    /// A picture whose bottom middle is at `at`, measured from the feet of a wearer who faces
    /// right.
    pub fn put(
        &mut self,
        asset: &'static str,
        px: u32,
        cell: [u32; 2],
        at: [f32; 2],
        alpha: f32,
    ) -> Option<&mut Sprite<'static>> {
        let mut tint = self.fig.tint;
        tint[3] = (f32::from(tint[3]) * alpha.clamp(0., 1.)) as u8;
        if tint[3] == 0 {
            return None;
        }
        let side = if self.left { -1. } else { 1. };
        self.out.push(Sprite {
            asset,
            cell,
            size: [px; 2],
            anchor: [self.fig.center + at[0] * side, self.fig.bottom + at[1]],
            alignment: 2,
            scale: [1.; 2],
            tint,
            angle: 0.,
            pivot: [0.; 2],
            flipped: self.left,
            additive: false,
        });
        self.out.last_mut()
    }

    /// `SteampunkClockRenderObject::RenderAura`.
    fn clock(&mut self, clock: &Clock) {
        let ms = self.fig.ms;
        self.round(GEAR, 64, [3, 2], -24., 1., clock.angle, 1.);
        self.round(GEAR, 64, [frame(ms, 1000, 4), 3], -24., 1., 0., 1.);
        self.round(PARTICLES7, 32, [8, 4], -24., 1., clock.angle, 1.);
        self.glows(ms);
        for size in [clock.jump, clock.fall].into_iter().flatten() {
            let before = self.out.len();
            self.round(GEAR, 64, [3, 2], -24., size, clock.angle, size * 40. / 255.);
            self.out[before..].iter_mut().for_each(|one| one.additive = true);
        }
    }
    /// A picture that looks the same on both sides, turned around its middle.
    /// `DrawGlow` 1406fc010: another light at another angle each time.
    fn glows(&mut self, ms: u64) {
        for (size, look) in growing(ms) {
            let (angle, alpha) = ((look / 2 % 360) as f32, ((1. - size / 1.75) * 10.).min(1.));
            self.round(LARGE2, 64, [4 + (look % 2) as u32, 2], -24., size, angle, alpha);
        }
    }
    pub(super) fn round(
        &mut self,
        asset: &'static str,
        px: u32,
        cell: [u32; 2],
        y: f32,
        scale: f32,
        angle: f32,
        alpha: f32,
    ) {
        if let Some(one) = self.put(asset, px, cell, [0., y], alpha) {
            (one.alignment, one.scale, one.angle, one.flipped) = (1, [scale; 2], angle, false);
        }
    }

    /// The transition and the cape of the three shawls.
    fn shawl(&mut self, id: u16, state: &State, calm: bool) {
        let (sheet, row, y, cape, cape_row, step) = match id {
            HARVEST_SHAWL => (PARTICLES3, 2, 16., COSMETICS1, 24, 25.),
            SHAWL_2 => (LARGE4, 7, 16., COSMETICS2, 8, 25.),
            _ => (LARGE7, 0, 0., COSMETICS2, 24, 50.),
        };
        // Seven cells, but the last one is cut short.
        let end = 6. * step;
        if state.since < end {
            let n = (state.since / step) as u32;
            self.put(sheet, 64, [if state.still { 6 - n } else { n }, row], [-16., y], 1.);
        } else if state.still {
            let ms = self.fig.ms;
            let column = match id {
                SHAWL_3 => frame(ms, 200, 4),
                _ if state.since >= 3000. && calm => [0, 1, 2, 3, 2, 1, 0][frame(ms, 200, 7) as usize],
                _ => 0,
            };
            self.put(cape, 32, [column, cape_row], [0.; 2], 1.);
        }
    }

    fn hand(&mut self, hand: &Hand, body: Body) {
        let (cell, t) = (hand.cell(), hand.time / 1000.);
        let [x, y] = hand.at.map_or([0.; 2], |[x, y]| [(x - body.middle) * body.dir, y - body.bottom]);
        let (at, alpha, scale) = match hand.grip {
            Grip::Idle | Grip::Walk => ([x - 32., y], 1., 1.),
            Grip::Fade(_) => ([x - 32., y], 1. - t / 0.5, 1.),
            Grip::Hidden => return,
            Grip::Enter => ([0., -44. + 12. * (t / 0.2).min(1.)], t / 0.2, 1.3),
            Grip::Above => ([0., -32.], 1., 1.3),
            Grip::Leave => ([0., -32. - 12. * (t / 0.5).min(1.)], 1. - t / 0.5, 1.3),
        };
        if let Some(one) = self.put(PARTICLES7, 32, cell, at, alpha) {
            one.scale = [scale; 2];
        }
    }
}

/// The worn pictures that the original draws in blend mode 0 (`Canvas::darkens`): the Neon Wings
/// (5.43 `NeonWingsRenderObject::RenderWings` 14080cb60), the smoke of two shawls
/// (`HarvestShawlRenderObject::Init`), and the clock once its first ring has come and gone.
pub fn darkens(player: &Player, asset: &str, size: u32, cell: [u32; 2]) -> bool {
    match asset.strip_prefix("game/") {
        Some("wn_none.rttex") => player.looks()[6] == NEON_WINGS && cell[1] < 2,
        Some("particles3.rttex") => {
            size == 64 && (cell[1] == 2 || player.looks()[6] == NEON_WINGS && cell[1] == 4)
        }
        Some("particles_large4.rttex") => size == 64 && cell[1] == 7,
        Some("wn_quaa.rttex") => player.looks()[5] == STEAMPUNK_CLOCK && player.clothing_punches.timed.clock.rung,
        _ => false,
    }
}

/// The clock keeps its size and its colours whatever becomes of its wearer.
pub fn clock_stays(player: &Player) -> bool {
    let sizes = crate::clothing::area_items::scale(player);
    player.looks()[5] == STEAMPUNK_CLOCK && (player.dead || player.styles.scale() != 1. || sizes != [1.; 2])
}
/// The clock of somebody who died, grows back or has another size, for behind everything else.
pub fn clock_alone(player: &Player, fig: Figure) -> Vec<Sprite<'static>> {
    let mut out = Vec::new();
    let ghost = player.state[0] & 1 << 16 != 0;
    let unseen = ghost || player.looks()[1] == crate::clothing::shots::STEALTH_DEVICE || crate::furniture::sleeping_on_bed(player);
    if !fig.shadow && !unseen && clock_stays(player) {
        Pen { fig: Figure { tint: [255; 4], ..fig }, left: false, out: &mut out }.clock(&player.clothing_punches.timed.clock);
    }
    out
}

/// What item `id` draws during `list`, after what `classes::TABLE` has for it. `RenderAura` is a
/// step of its own here.
pub fn draw(id: u16, list: &str, player: &Player, m: Motion, fig: Figure, out: &mut Vec<Sprite<'static>>) {
    if sheets(id).is_empty() {
        return;
    }
    let state = &player.clothing_punches.timed;
    let ms = fig.ms;
    let mut pen = Pen { fig, left: m.left, out };
    match (id, list) {
        (HARVEST_SHAWL | SHAWL_2 | SHAWL_3, "RenderBackpack") => {
            pen.shawl(id, state, !m.punching && player.pose.emote().is_none());
        }
        (HARVEST_SHAWL | SHAWL_2, "RenderFrontpack") => {
            let (sheet, row) = if id == SHAWL_2 { (COSMETICS2, 8) } else { (COSMETICS1, 24) };
            let t = (state.since / 500.).min(1.);
            pen.put(sheet, 32, [4, row], [0.; 2], if state.still { t } else { 0. });
        }
        (SHAWL_3, "RenderFrontpack") if state.still && state.since >= 300. => {
            pen.put(COSMETICS2, 32, [4, 24], [0.; 2], 1.);
        }
        (EAGLE_CROWN, "RenderHat") => {
            if m.punching {
                pen.put(PARTICLES3, 32, [7, 2 + frame(state.punch as u64, 100, 2)], [0., -32.], 1.);
            } else if !m.on_ground {
                pen.put(PARTICLES3, 32, [4 + frame(state.air as u64, 100, 4), 7], [0., -26.], 1.);
            }
            pen.put(COSMETICS1, 32, [4, 29], [0., -16.], 1.);
        }
        (STEAMPUNK_CLOCK, "RenderAura") if !fig.shadow && !clock_stays(player) => pen.clock(&state.clock),
        (HEART_AURA, "RenderAura") if !fig.shadow && !m.ghost => {
            pen.glows(ms);
            // Four hearts grow in the same time, `DrawAura` 140861bb0.
            for (size, look) in growing(ms) {
                pen.round(LARGE2, 64, [2 + (look >> 8) as u32 % 2, 2], -24., size, 0., 1. - size / 1.75);
            }
        }
        (HELPING_HAND, "RenderBackpack") => pen.hand(&state.hand, Body::of(player)),
        (CHIVO_MASK, "RenderHat") => {
            pen.put(LARGE2, 64, [4, 6], [0.; 2], state.mask.level);
            pen.put(COSMETICS2, 32, [16, 0], [0., -12.], 1.);
            pen.put(COSMETICS2, 32, [17, 0], [0., -12.], triangle(ms, 2000));
        }
        (FALL_WINGS, "RenderBackpack") => {
            let n = state.wings.frame;
            let cell = match state.wings.state {
                Flap::Idle => [1, 4],
                Flap::Move => [1 + n as u32, 4],
                Flap::Air => [[1, 3], [5, 3], [6, 3], [7, 3]][n],
                Flap::Punch => [1 + n as u32, 3],
            };
            pen.left = false;
            for (x, flipped) in [(-32., false), (32., true)] {
                if let Some(wing) = pen.put(LARGE3, 64, cell, [x, 16.], 1.) {
                    wing.flipped = flipped;
                }
            }
        }
        (SCORCHED_WINGS, "RenderBackpack") => {
            pen.left = false;
            for (x, flipped) in [(-32., false), (32., true)] {
                if let Some(wing) = pen.put(LARGE11, 64, state.scorched.cell(), [x, 0.], 1.) {
                    wing.flipped = flipped;
                }
            }
        }
        (DEMON, "RenderChestBackItem" | "RenderChestItem") => {
            if let Some(n) = state.risen(ms) {
                pen.put(PARTICLES9, 32, [n, 3], [0., -32.], 1.);
            }
        }
        (SOUL_AURA, "RenderChestBackItem" | "RenderChestItem") => {
            if let Some(cell) = state.soul.cell() {
                pen.put(PARTICLES6, 32, cell, [8., -32.], 1.);
            }
        }
        (NEST_HAT, "RenderHat") => {
            pen.put(COSMETICS1, 32, state.nest.cell(ms), [0., -16.], 1.);
        }
        (TENDRILS | TENDRILS_2, "RenderBackpack") if player.pose.state != AnimationState::Dead => {
            let Tendrils { scale, frame, .. } = state.tendrils;
            for side in [1., -1.] {
                let cell = [frame, u32::from(id == TENDRILS_2)];
                if let Some(one) = pen.put(LARGE13, 64, cell, [32. * scale * side, -12.], 1.) {
                    (one.alignment, one.scale) = (1, [scale; 2]);
                    one.flipped ^= side < 0.;
                }
            }
        }
        // Two fish that change sides: three seconds of swimming and two of rest. They do not turn
        // with their wearer.
        (AQUA_WINGS, "RenderBackpack") => {
            let t = ms % 5000;
            let back = ms / 5000 % 2 == 1;
            let way = (36. * t.min(3000) as f32 / 3000.).trunc();
            let x = if back { way - 18. } else { 18. - way };
            // At rest they already look where they will go next.
            let left = back != (t >= 3000);
            let size = if t < 3000 { 1. + wave(t, 600) * 0.01 } else { 1. };
            for (column, x, flipped) in [(10, x, !left), (12, -x, left)] {
                if let Some(one) = pen.put(PARTICLES5, 32, [column + frame(ms, 150, 2), 15], [0., -20.], 1.) {
                    one.anchor[0] = fig.center + x;
                    (one.alignment, one.scale, one.flipped) = (1, [size; 2], flipped);
                }
            }
        }
        (SMOKING_DRAGON, "RenderInFront") if state.smoke > 0. => {
            let size = state.smoke;
            let at = [20. - 16. * size, 16. * size - 6.];
            if let Some(one) = pen.put(PARTICLES2, 32, [6, 1], at, (1. - size) * 0.8) {
                (one.alignment, one.scale, one.additive) = (1, [size; 2], true);
            }
        }
        (KITE, "RenderAura") => {
            if !fig.shadow {
                pen.round(LARGE5, 64, [11, 3], -24., 1.15, 0., state.kite.level * 250. / 255.);
            }
            pen.round(
                LARGE5,
                64,
                [10, 3],
                -24.,
                1.,
                state.angle,
                if m.punching { 205. } else { 128. } / 255.,
            );
        }
        (OWL_CROWN | OWL_CROWN_2, "RenderHat") => {
            let column = if id == OWL_CROWN { 8 } else { 10 };
            pen.put(COSMETICS2, 32, [column, 16], [0., -16.], state.owl_light()[0]);
        }
        (OWL_CROWN | OWL_CROWN_2, "RenderAura") if !fig.shadow => {
            let (size, y) = if id == OWL_CROWN { (0.56, -62.) } else { (0.7, -52.) };
            let size = size * (1. + 0.05 * wave(ms, 4000));
            let column = match state.owl.state {
                Flap::Idle | Flap::Move => 0,
                Flap::Air | Flap::Punch => 1 + state.owl.frame as u32,
            };
            pen.left = false;
            for (x, flipped) in [(-32., false), (32., true)] {
                let owl = pen.put(LARGE5, 64, [column, 10], [x * size, y * size], state.owl_light()[1]);
                if let Some(owl) = owl {
                    (owl.alignment, owl.scale, owl.flipped) = (1, [size; 2], flipped);
                }
            }
        }
        (NEPTUNES_CROWN, "RenderBehind") => {
            if let Some(n) = state.risen(ms) {
                pen.put(LARGE5, 64, [n, 14], [0.; 2], 1.);
            }
        }
        (NEPTUNES_CROWN, "RenderHat") => {
            pen.put(COSMETICS2, 32, [if m.punching { 19 } else { 18 }, 16], [0., -16.], 1.);
            if !m.punching {
                pen.put(COSMETICS2, 32, [19, 16], [0., -16.], triangle(ms, 1250));
            }
        }
        (NEPTUNES_CROWN, "RenderInFront") if state.rise > 0. => {
            if let Some(wave) = pen.put(PARTICLES4, 32, [8 + frame(ms, 100, 4), 15], [-2., -24.], 1.) {
                (wave.alignment, wave.scale) = (1, [1.5; 2]);
            }
        }
        (MOON_CLAWS, "RenderBehind") if !fig.shadow => {
            pen.left = false;
            pen.put(LARGE7, 64, [12, 0], [32., -32.], state.moon);
        }
        (KOACH, "RenderShoes") => {
            let moves = m.velocity != [0.; 2];
            let (first, step) = if moves { (2, 100) } else { (0, 400) };
            let column = first + frame(ms, step, 2);
            pen.put(FEET16, 32, [column, 14], [5., 6.], 1.);
            pen.put(FEET16, 32, [column, 15], [37., 6.], 1.);
        }
        _ => {}
    }
}

/// `SinPulseByMS`.
fn wave(ms: u64, period: u64) -> f32 {
    ((ms % period) as f32 / period as f32 * std::f32::consts::TAU).sin()
}

#[cfg(test)]
#[path = "timed_tests.rs"]
mod tests;
