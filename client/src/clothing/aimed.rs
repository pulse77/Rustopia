// SPDX-License-Identifier: MIT
//! Hand items whose punch follows the target: chains, beams, two rifles, an anchor on a rope and
//! a scythe that flies there and back. The Ultra Sportsball Bat, which floats after its wearer, is
//! here too.
//!
//! Every place, size and angle was compared with what the 5.63 classes draw when their machine
//! code runs on a made-up player with a target (`aimed_tests.rs` keeps part of that recording).
//! How the anchor and the scythe go from one state to the next is from the 5.43 code only, and so
//! are the Microphone Staff's 100 ms and the rifles' arms. Nothing was compared with the running
//! game. Left out: how these look while sitting or in bed, and larger or smaller wearers.
//!
//! Points are measured from the middle of the feet of a wearer who faces right; `Canvas`
//! mirrors them.
use crate::{
    avatar::Player,
    avatar_animation::AnimationState,
    clothing::{
        effects::{Figure, Motion, Sprite},
        hands, own_pictures,
    },
    punch_effects::{Body, bearing, step},
};
use std::f32::consts::TAU;

const BAT: u16 = 10250;
const ROSE_RIFLE: u16 = 10626;
const SPIDER_SNIPER: u16 = 11312;
const HARP: u16 = 11718;
const GAUNTLETS: u16 = 11762;
const CHAINS: u16 = 12172;
/// Scepter of Shadows and Mallet of Sucelles, which also glow in the hand.
const SCEPTER: u16 = 12862;
const MALLET: u16 = 11716;
const MICROPHONE: u16 = 13188;
const ANCHOR: u16 = 13552;
const ROYAL_ANCHOR: u16 = 13554;
const SCYTHE: u16 = 13828;

const LONG2: &str = "game/player_longhanditem2.rttex";
const LONG3: &str = "game/player_longhanditem3.rttex";
const PARTICLES6: &str = "game/particles6.rttex";
const PARTICLES9: &str = "game/particles9.rttex";
const PARTICLES10: &str = "game/particles10.rttex";
const LARGE7: &str = "game/particles_large7.rttex";
const LARGE10: &str = "game/particles_large10.rttex";

/// Where the front arm begins, as `CalulateHandPosV2` has it for these items.
const HAND: [f32; 2] = [-7., -12.];
/// Where the anchor's rope begins.
const WINCH: [f32; 2] = [13.5, -8.4];

pub fn sheets(id: u16) -> &'static [&'static str] {
    match id {
        ROSE_RIFLE | SPIDER_SNIPER => &[LONG2],
        HARP | GAUNTLETS | CHAINS => &[PARTICLES9],
        MICROPHONE => &[PARTICLES10],
        SCEPTER => &[PARTICLES10, LARGE7],
        ANCHOR | ROYAL_ANCHOR => &[PARTICLES10, LONG3],
        SCYTHE => &[LARGE10],
        BAT => &[PARTICLES6],
        _ => &[],
    }
}

/// `SinGamePulseByMS`.
pub(super) fn wave(period: u64, ms: u64) -> f32 {
    ((ms % period) as f32 / period as f32 * TAU).sin()
}
/// The same between 0 and 1.
fn pulse(period: u64, ms: u64) -> f32 {
    (wave(period, ms) + 1.) / 2.
}
fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn between(a: [f32; 2], b: [f32; 2], t: f32) -> [f32; 2] {
    [mix(a[0], b[0], t), mix(a[1], b[1], t)]
}
fn length(from: [f32; 2], to: [f32; 2]) -> f32 {
    (to[0] - from[0]).hypot(to[1] - from[1])
}
fn turned([x, y]: [f32; 2], angle: f32) -> [f32; 2] {
    let (sin, cos) = angle.to_radians().sin_cos();
    [x * cos - y * sin, x * sin + y * cos]
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Anchor {
    #[default]
    Held,
    /// Standing still; after three seconds the anchor circles the wearer.
    Waiting(f32),
    Circling,
    Thrown,
    Returning,
    /// In a block that was hit, until that is whole or gone or seven seconds have passed.
    Stuck,
}
impl Anchor {
    fn out(self) -> bool {
        matches!(self, Self::Thrown | Self::Returning | Self::Stuck)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Flight {
    #[default]
    Home,
    Going,
    Returning,
}

/// `ScepterOfShadowsRenderObject::State` and `Update`, 5.63 `1400cd2f0`.
#[derive(Clone, Copy, Debug, Default)]
struct Scepter {
    punching: bool,
    /// How far the three seconds of its glow are, 0 to 1.
    glow: f32,
    /// Milliseconds the beam still shows.
    beam: f32,
    /// The picture of the flare, the part of it that is over, and its turn.
    flare: (u32, f32, f32),
}
impl Scepter {
    fn step(&mut self, punching: bool, clock: u64, dt: f32, draws: usize) {
        // Any angle does; the original takes a random one.
        let turn = (clock.wrapping_mul(7919) % 360) as f32;
        if self.punching && !punching {
            (self.glow, self.flare) = (0.8, (0, 0., turn));
        }
        self.punching = punching;
        if !punching {
            self.beam = (self.beam - dt * 1000. * draws as f32).max(0.);
            self.glow += dt / 3.;
            if self.glow >= 1. {
                self.glow = 0.;
            }
            return;
        }
        self.beam = 500.;
        self.flare.1 += dt * 20.;
        if self.flare.1 > 1. {
            (self.flare.0, self.flare.1) = (self.flare.0 + 1, 0.);
            if self.flare.0 > 5 {
                self.flare = (0, 0., turn);
            }
        }
    }
}
/// How strongly the second picture of a held scepter or mallet shows over the first
/// (5.63 `1400b4680`, `14018f480`).
pub fn glow(player: &Player, ms: u64) -> Option<f32> {
    let state = &player.clothing_punches.aimed.scepter;
    match player.looks()[5] {
        SCEPTER if state.punching => Some(1.),
        SCEPTER => Some(own_pictures::curve(own_pictures::EMBERS, state.glow)),
        MALLET if player.state[0] & 0x10000 == 0 => {
            Some(own_pictures::curve(own_pictures::SHINE, (ms % 2500) as f32 / 1000.))
        }
        _ => None,
    }
}
/// The mallet flies off in its own punch.
pub fn mallet_away(player: &Player) -> bool {
    player.looks()[5] == MALLET && hands::item_punch(player, hands::OWN)
}

/// What the anchor and the scythe remember from one frame to the next.
#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    anchor: Anchor,
    /// The last punch hit a block.
    block: bool,
    /// Seconds until a stuck anchor lets go.
    hold: f32,
    flight: Flight,
    /// How far the thing is on its way: 0 at the wearer, 1 at the target.
    way: f32,
    /// Where the last punch went.
    aim: [f32; 2],
    /// The target of the scythe's flight (`currentPunchTarget`).
    flown: [f32; 2],
    angle: f32,
    /// The anchor's angle and side when it was last thrown.
    lean: f32,
    left: bool,
    scepter: Scepter,
    /// Where the bat floats.
    bat: Option<[f32; 2]>,
}
impl State {
    pub fn bat(&self) -> Option<[f32; 2]> {
        self.bat
    }
}

/// One frame. `starts` is set when a punch begins, and `hurt` tells of the tile at a point
/// whether it is damaged, or nothing where there is no block.
pub fn update(player: &mut Player, starts: bool, dt: f32, hurt: impl Fn([f32; 2]) -> Option<bool>) {
    let id = player.looks()[5];
    let mut state = player.clothing_punches.aimed;
    if id == BAT {
        let bat = (1..super::draws(player)).fold(float(player, state.bat, dt), |at, _| float(player, Some(at), dt));
        player.clothing_punches.aimed = State { bat: Some(bat), ..State::default() };
        return;
    }
    if id == SCEPTER {
        let own = hands::item_punch(player, hands::OWN);
        state.scepter.step(own, player.pose.clock, dt, super::draws(player));
        if let Some(action) = player.pose.interaction.as_ref().filter(|_| own) {
            state.aim = action.target;
        }
        player.clothing_punches.aimed = State { aim: state.aim, scepter: state.scepter, ..State::default() };
        return;
    }
    if !matches!(id, ANCHOR | ROYAL_ANCHOR | SCYTHE) {
        player.clothing_punches.aimed = State::default();
        return;
    }
    let own = hands::own_punch(player);
    let target = player.pose.interaction.as_ref().filter(|a| !a.build).map(|a| a.target);
    if let Some(target) = target {
        state.aim = target;
    }
    // `ITEM_ID` 4288 covers the wearer.
    if player.state[0] & 0x10000 != 0 || player.looks()[4] == 4288 {
        state.flight = Flight::Home;
        if state.anchor == Anchor::Circling {
            state.anchor = Anchor::Held;
        }
    } else if id == SCYTHE {
        state.fly(starts && target.is_some(), own, dt);
    } else {
        if starts && target.is_some() {
            state.block = hurt(state.aim).is_some();
            if state.block {
                state.hold = 7.;
            }
        }
        let still = target.is_none()
            && hands::stands(Motion::of(player))
            && player.pose.emote().is_none()
            && !player.extra.seat.sitting;
        state.haul(own, still, player.pose.clock, dt, hurt);
        if state.anchor.out() && state.anchor != Anchor::Stuck {
            let to = relative(player, state.aim);
            (state.lean, state.left) = (bearing(WINCH, to), player.facing_left);
        }
    }
    player.clothing_punches.aimed = state;
}

/// Where the bat wants to be, from the feet: behind the wearer's shoulder.
const PERCH: [f32; 2] = [-30., -30.];

/// 5.43 `UltraSportsBatRenderObject::Update` 140741320 (5.43 only). It starts at the feet and slows
/// down over the last two tiles. Seven tiles behind it goes as fast as its wearer may run.
fn float(player: &Player, bat: Option<[f32; 2]>, dt: f32) -> [f32; 2] {
    let body = Body::of(player);
    let feet = body.at(0., 0.);
    // A hundred tiles away it belongs to another world.
    let Some(at) = bat.filter(|&at| !player.dead && length(feet, at) < 3200.) else { return feet };
    let top = if length(at, feet) < 224. { 90. } else { player.pose.medium.limit };
    let goal = body.at(PERCH[0], PERCH[1]);
    let far = length(at, goal);
    step(at, bearing(at, goal), (top * (far / 64.).min(1.) * dt).min(far))
}

impl State {
    /// 5.43 `AnchorRenderObject::State::UpdateState` 1409f3870.
    fn haul(&mut self, punching: bool, still: bool, clock: u64, dt: f32, hurt: impl Fn([f32; 2]) -> Option<bool>) {
        use Anchor::*;
        let rest = if still { Waiting(0.) } else { Held };
        self.anchor = match self.anchor {
            _ if punching => Thrown,
            Thrown | Returning if !self.block => Returning,
            Thrown => Stuck,
            Stuck => Stuck,
            Circling if still => Circling,
            Waiting(time) if still && time + dt > 3. => Circling,
            Waiting(time) if still => Waiting(time + dt),
            _ => rest,
        };
        self.hold -= dt;
        if self.anchor == Stuck && (self.hold < 0. || hurt(self.aim) != Some(true)) {
            (self.anchor, self.way, self.block) = (Returning, 1., false);
        }
        match self.anchor {
            Thrown if self.block => self.way = (self.way + dt / 0.1).min(1.),
            Thrown => self.way = pulse(500, clock),
            Returning => {
                self.way -= dt / 0.1;
                if self.way <= 0. {
                    (self.way, self.anchor) = (0., Held);
                }
            }
            Stuck => {}
            _ => self.way = 0.,
        }
    }

    /// 5.43 `SoulHarvestScytheRenderObject::State::UpdateState` 140744fa0 and `OnPunchStart`
    /// 140714c10. It flies past the target by a fifth, and goes on until a flight ends after the
    /// punch.
    fn fly(&mut self, starts: bool, punching: bool, dt: f32) {
        if starts && length(self.flown, self.aim) > 32. && self.way > 0.4 {
            (self.way, self.flight, self.flown) = (0., Flight::Going, self.aim);
        }
        if punching && self.flight == Flight::Home {
            self.flight = Flight::Going;
        }
        match self.flight {
            Flight::Home => return,
            Flight::Going => {
                self.way += dt / 0.25;
                if self.way >= 1.2 {
                    self.flight = Flight::Returning;
                }
            }
            Flight::Returning => {
                self.way -= dt / 0.25;
                if self.way <= 0. {
                    self.flight = if punching { Flight::Going } else { Flight::Home };
                    self.way = self.way.max(0.);
                }
            }
        }
        let turn = if self.flight == Flight::Going { -1000. } else { 1000. };
        self.angle = (self.angle + turn * dt) % 360.;
    }
}

/// A point of the world, seen from the wearer's feet.
pub(super) fn relative(player: &Player, [x, y]: [f32; 2]) -> [f32; 2] {
    let body = Body::of(player);
    [(x - body.middle) * body.dir, y - body.bottom]
}

/// Where the scythe flies.
fn flying(player: &Player, state: &State) -> [f32; 2] {
    let hand = [-4., -24.];
    let to = relative(player, state.aim);
    let angle = bearing(hand, to);
    between(step(hand, angle, 8.), step(to, angle, -16.), state.way)
}
/// The same in the world, while it is away.
pub(super) fn scythe(player: &Player) -> Option<[f32; 2]> {
    let state = &player.clothing_punches.aimed;
    let away = player.looks()[5] == SCYTHE && state.flight != Flight::Home;
    away.then(|| flying(player, state)).map(|[x, y]| Body::of(player).at(x, y))
}

/// Whether the hand does not hold its item because that is somewhere else.
pub fn away(player: &Player) -> bool {
    let state = &player.clothing_punches.aimed;
    match player.looks()[5] {
        ANCHOR | ROYAL_ANCHOR => state.anchor.out() || state.anchor == Anchor::Circling,
        SCYTHE => state.flight != Flight::Home,
        _ => false,
    }
}

/// -1 where the target is more than a tile above the chest, 1 where it is below.
fn height(target: [f32; 2]) -> f32 {
    let down = target[1] + 16.;
    if down.abs() < 32. { 0. } else { down.signum() }
}

/// The arms, back arm first, where the item holds them for its own punch.
pub fn arms(player: &Player, [back, front]: [f32; 2]) -> [f32; 2] {
    let worn = player.looks();
    let id = worn[5];
    let state = &player.clothing_punches.aimed;
    let ghost = player.state[0] & 1 << 16 != 0;
    let plain = matches!(player.pose.state, AnimationState::Idle | AnimationState::Walk | AnimationState::Air);
    match id {
        ANCHOR | ROYAL_ANCHOR if state.anchor.out() => return [315.; 2],
        ANCHOR | ROYAL_ANCHOR if state.anchor == Anchor::Circling => return [0., front],
        // The scythe lies over the shoulder, also while building (5.63 1400cf670).
        SCYTHE if player.pose.interaction.as_ref().is_none_or(|a| a.build) && !player.dead && !ghost && worn[1] != 5088 => {
            return [200., front];
        }
        // Held level, 5.43 14073e010.
        SPIDER_SNIPER if player.pose.interaction.is_none() && player.grounded && plain && !ghost => return [330., 10.],
        _ => {}
    }
    let Some(target) = aim(player) else { return [back, front] };
    match id {
        ROSE_RIFLE => [250. + 20. * height(target), 270.],
        SPIDER_SNIPER => [270.; 2],
        CHAINS => [back, (bearing([0., -8.], target) - 90.).rem_euclid(360.)],
        _ => [back, front],
    }
}
/// The target of the item's own punch.
fn aim(player: &Player) -> Option<[f32; 2]> {
    let action = player.pose.interaction.as_ref()?;
    hands::own_punch(player).then(|| relative(player, action.target))
}

/// How far ahead both arms are moved.
pub fn shift(player: &Player, ms: u64) -> f32 {
    let dir = if player.facing_left { -1. } else { 1. };
    let state = &player.clothing_punches.aimed;
    match player.looks()[5] {
        ROSE_RIFLE | SPIDER_SNIPER if hands::own_punch(player) => 2. * wave(200, ms) * dir - 1.,
        ANCHOR | ROYAL_ANCHOR if state.anchor.out() && state.anchor != Anchor::Stuck && state.block => wave(200, ms),
        _ => 0.,
    }
}

struct Canvas {
    fig: Figure,
    left: bool,
    out: Vec<Sprite<'static>>,
}
impl Canvas {
    fn put(&mut self, sheet: &'static str, size: [u32; 2], cell: [u32; 2], at: [f32; 2], angle: f32, scale: [f32; 2]) {
        let side = if self.left { -1. } else { 1. };
        self.out.push(Sprite {
            asset: sheet,
            cell,
            size,
            anchor: [self.fig.center + at[0] * side, self.fig.bottom + at[1]],
            alignment: 1,
            scale,
            tint: self.fig.tint,
            angle: angle * side,
            pivot: [0.; 2],
            flipped: self.left,
            additive: false,
        });
    }
    /// The last picture is not mirrored with the wearer, only laid along the mirrored line.
    fn unmirrored(&mut self) {
        if self.left {
            let last = self.out.last_mut().unwrap();
            last.flipped = false;
            last.angle += 180.;
        }
    }
    /// A picture that starts at `at` and runs along `angle`.
    fn along(&mut self, sheet: &'static str, size: [u32; 2], cell: [u32; 2], at: [f32; 2], angle: f32, scale: [f32; 2]) {
        self.put(sheet, size, cell, step(at, angle, size[0] as f32 * scale[0] / 2.), angle, scale);
    }
    /// One that ends there.
    fn until(&mut self, sheet: &'static str, size: [u32; 2], cell: [u32; 2], at: [f32; 2], angle: f32, scale: [f32; 2]) {
        self.put(sheet, size, cell, step(at, angle, size[0] as f32 * scale[0] / -2.), angle, scale);
    }

    /// A chain of a changing length, and where the fist at its end begins. `back` is the other
    /// hand, which takes turns with the first.
    fn chain(&mut self, cell: [u32; 2], target: [f32; 2], ms: u64, period: u64, back: bool) -> [f32; 2] {
        let at = if back { 16. } else { 0. };
        let out = if back { pulse(period, ms) } else { 1. - pulse(period, ms) };
        let angle = bearing(HAND, target);
        let links = mix(0.5, length(HAND, target) / 32. - 0.3, out);
        self.along(PARTICLES9, [32; 2], cell, [HAND[0] + at, HAND[1] - 2.], angle, [links, 1.]);
        self.unmirrored();
        let [x, y] = between(step(HAND, angle, 8.), step(target, angle, -16.), out);
        [x + at, y - 2.]
    }

    fn anchor(&mut self, royal: bool, state: &State, to: [f32; 2], lean: f32, mirrored: bool) {
        let (row, column, reach) = if royal { (29, 5, 45.) } else { (28, 3, 41.) };
        let stuck = state.anchor == Anchor::Stuck;
        let along = bearing(WINCH, to);
        let at = if stuck { to } else { between(step(WINCH, along, 41.6), to, state.way) };
        let end = step(to, lean, -reach);
        let rope = length(WINCH, end) / 32. * if stuck { 1. } else { state.way };
        self.along(PARTICLES10, [32; 2], [1, row], WINCH, bearing(WINCH, end), [rope, 1.]);
        self.unmirrored();
        self.until(LONG3, [64, 32], [column, 11], at, lean, [1.; 2]);
        if mirrored {
            // Thrown before the wearer turned around.
            let last = self.out.last_mut().unwrap();
            last.flipped = !last.flipped;
            last.angle += 180.;
        }
    }
}

/// What the item draws during `list` on top of the table in `clothing::hands`, which names the
/// steps. `arms` are the angles from `hands::arm_angles`.
pub fn layers(list: &str, player: &Player, fig: Figure, arms: [f32; 2]) -> Vec<Sprite<'static>> {
    let id = player.looks()[5];
    if sheets(id).is_empty() {
        return Vec::new();
    }
    let state = &player.clothing_punches.aimed;
    let mut c = Canvas { fig, left: player.facing_left, out: Vec::new() };
    let ms = fig.ms;
    match (id, list) {
        (BAT, _) => {
            if list == "RenderInFront" {
                let bob = 3. * wave(2000, ms);
                let [x, y] = state.bat.map_or(PERCH, |bat| relative(player, bat));
                let punching = player.pose.interaction.as_ref().is_some_and(|a| !a.build);
                // Drawn angles; `put` mirrors them.
                let angle = if punching {
                    pulse(200, ms) * if c.left { -360. } else { 360. }
                } else {
                    -18. * wave(3500, ms)
                };
                let bob = if state.bat.is_some() { bob } else { 0. };
                c.put(PARTICLES6, [32; 2], [13, 1], [x, y + bob], angle, [1.; 2]);
            }
            return c.out;
        }
        // `ScepterOfShadowsRenderObject::LaserAnim`, 5.63 `1400a0220`.
        (SCEPTER, _) => {
            if list == "RenderInFront" && !fig.shadow && player.state[0] & 0x10000 == 0 {
                let [x, y] = step([-7., -14.], arms[1] + 90., 8.);
                let (head, to) = ([x - 2., y - 22.], relative(player, state.aim));
                if state.scepter.beam > 0. {
                    c.fig.tint = [255, 255, 255, (state.scepter.beam / 500. * 255.) as u8];
                    let cell = [28 + (ms / 100 & 1) as u32, 4];
                    c.along(PARTICLES10, [32; 2], cell, head, bearing(head, to), [length(head, to) / 32., 1.]);
                    c.unmirrored();
                }
                if state.scepter.punching {
                    c.fig.tint = [255; 4];
                    let (frame, _, turn) = state.scepter.flare;
                    c.put(LARGE7, [64; 2], [frame, 6], head, 0., [1.; 2]);
                    c.out.last_mut().unwrap().angle = turn;
                }
            }
            return c.out;
        }
        (ANCHOR | ROYAL_ANCHOR, _) => {
            let royal = id == ROYAL_ANCHOR;
            match list {
                "HandUnderFrontArm" if state.anchor.out() => {
                    let row = if royal { 29 } else { 28 };
                    c.put(PARTICLES10, [32; 2], [1, row], [5. + shift(player, ms), -8.], 0., [0.6, 1.]);
                    c.out[0].flipped = false;
                }
                "HandOverFrontArm" if state.anchor.out() => {
                    let stuck = state.anchor == Anchor::Stuck;
                    let over = stuck && state.left != player.facing_left;
                    let lean = if over { 180. - state.lean } else { state.lean };
                    c.anchor(royal, state, relative(player, state.aim), lean, over);
                }
                "RenderBehind" | "RenderInFront" if state.anchor == Anchor::Circling => {
                    // `OrbitAnimation(20, 935, 0, 8, 465, 0, 1, 1)`; a turn a second.
                    let front = wave(935, (ms % 935 + 935 * 3 / 4) % 935) >= 0.;
                    if front == (list == "RenderInFront") {
                        let at = [-20. * wave(935, ms), -16. - 8. * wave(465, ms)];
                        let column = if royal { 5 } else { 3 };
                        c.left = false;
                        c.put(LONG3, [64, 32], [column, 11], at, (ms % 1000) as f32 * 0.36, [1.; 2]);
                    }
                }
                _ => {}
            }
            return c.out;
        }
        (SCYTHE, _) => {
            if list == "RenderBehind" && state.flight != Flight::Home {
                let at = flying(player, state);
                c.put(LARGE10, [64; 2], [15, 3], at, 0., [1.; 2]);
                let last = c.out.last_mut().unwrap();
                (last.flipped, last.angle) = (true, state.angle + 180.);
            }
            return c.out;
        }
        _ => {}
    }
    let Some(target) = aim(player) else { return c.out };
    match (id, list) {
        (ROSE_RIFLE, "HandUnderFrontArm") => {
            let up = height(target);
            let [x, y] = if up < 0. { [5.39, -20.12] } else if up > 0. { [6.61, -19.12] } else { [4., -20.] };
            c.put(LONG2, [64, 32], [7, 13], [x + shift(player, ms), y], 10. * up, [1.; 2]);
        }
        (SPIDER_SNIPER, "HandUnderFrontArm") => {
            let to = (bearing([-1., -16.], target) + 180.) % 360. - 180.;
            let lean = if (15. ..165.).contains(&to.abs()) { 15. * to.signum() } else { 0. };
            let [x, y] = turned([0., 8.], lean);
            c.put(LONG2, [64, 32], [7, 14], [9. + shift(player, ms) + x, y - 28.], lean, [1.; 2]);
        }
        (CHAINS, "HandUnderFrontArm") => {
            let at = c.chain([6, 24], target, ms, 500, false);
            c.along(PARTICLES9, [32; 2], [7, 24], at, bearing(HAND, target), [1.; 2]);
        }
        (GAUNTLETS, "HandOverBackArm" | "HandOverFrontArm") => {
            let back = list == "HandOverBackArm";
            let (arm, x, fist, shoulder) = if back { (arms[0], 9., 24, 22) } else { (arms[1], -7., 23, 21) };
            // The top of this picture is fixed four pixels from where it turns.
            let pad = |c: &mut Canvas| {
                let [off_x, off_y] = turned([0., 12.], arm);
                c.put(PARTICLES9, [32; 2], [shoulder, 13], [x + off_x, -16. + off_y], arm, [1.; 2]);
            };
            if back {
                pad(&mut c);
            }
            let at = c.chain([25, 13], target, ms, 400, back);
            c.along(PARTICLES9, [32; 2], [fist, 13], at, arm + 90., [1.; 2]);
            if !back {
                pad(&mut c);
            }
        }
        (HARP, "RenderInFront") => {
            let angle = arms[1] - 90.;
            let [x, y] = turned([-12., -2.], angle);
            let hand = step(step(HAND, arms[1] + 90., 6.), arms[1], 4.);
            let long = (length([0.; 2], target) - 4.) / 32.;
            c.until(PARTICLES9, [32; 2], [16, 11], [hand[0] + x, hand[1] + y], angle, [long, 0.75]);
        }
        (MICROPHONE, "RenderInFront") => {
            let long = (length([0.; 2], target) - 4.) / 32.;
            let angle = bearing([-7., -14.], target) + 180.;
            let cell = [4 + (ms / 100 % 8) as u32, 18];
            c.until(PARTICLES10, [32; 2], cell, [6., -18.], angle, [long, 0.75]);
            // Mirrored as it is, so that it reads the same way on both sides.
            let last = c.out.last_mut().unwrap();
            last.flipped = !last.flipped;
        }
        _ => {}
    }
    c.out
}

#[cfg(test)]
#[path = "aimed_tests.rs"]
mod tests;
