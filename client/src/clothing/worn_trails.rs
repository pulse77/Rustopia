// SPDX-License-Identifier: MIT
//! More emitters of worn items and of two pets that the tables of `emitters` cannot hold, the light
//! that leaves the Mystical Lantern for what is struck, and the whirlwinds of the Cape of Dunes.
//!
//! Read in the named 5.43 `Update`, `AddClothingParticles`, `OnPunchStart` and `UpdatePunch` of each
//! class. Found again in 5.63: the turbines of the Legendary Destroyer (`1401e4950`), the pictures of
//! the skateboards' sparks (`1401ef2d0`, `1403444a0`), the first sparkles of the Neon Party Cape
//! (`140166825`), the twelve signs of the Zodiac Wings and the round of the whirlwinds
//! (`14031e1d0`). Nothing was compared with the running game.
use crate::{
    avatar::Player,
    avatar_animation::AnimationState,
    clothing::{
        effects::{Figure, Sprite},
        emitter_callbacks::{alpha, one, pair},
        late_emitters::{Held, Seen, slot},
        transformations,
    },
    emotes::{Emote, Rand},
    particle_v2::{Curve, Emit, Field, Recipe},
};
use std::f32::consts::TAU;

const HAT: usize = 0;
const SHIRT: usize = 1;
const PANTS: usize = 2;
const SHOES: usize = 3;
const HAND: usize = 5;
const BACK: usize = 6;
const STEALTH_DEVICE: u16 = 10048;
const GROWFORMER: u16 = 7384;
const LOW_PANTS: u16 = 0xd88;
const HIDING_SEAT: u16 = 0x644;

const SOUL_SCYTHE: u16 = 11006;
const FREEZING_FISTS: u16 = 12880;
const GUARDIAN: u16 = 11548;
const ROYAL_GUARDIAN: u16 = 11552;
const LANTERN: u16 = 12384;
const GUITAR: u16 = 12992;
const SLOPE_BIKE: u16 = 13162;
const NEON_CAPE: u16 = 11300;
const PLASMA_HEART: u16 = 10810;
const CHAINS: u16 = 12172;
const ZODIAC_WINGS: u16 = 10054;
const ALEBRIJE: u16 = 11874;
const AURORA: u16 = 13220;
const DESTROYER: u16 = 11140;
const DUNES: u16 = 12834;
const ROYAL_DUNES: u16 = 12836;
const AVOCADO: u16 = 13426;
const REPLICATOR: u16 = 12850;
const GOLD_BOARD: u16 = 13334;
const BLACK_BOARD: u16 = 14024;
const SLEEPY_BEAR: u16 = 13118;
const PIRATE_SHIP: u16 = 10618;
const AZTEC_CROWN: u16 = 13424;

/// Of `charFlagsMay2019`.
const SHIP: u32 = 1 << 12;
const SMOKING: u32 = 1 << 20;

const P10: &str = "game/particles10.rttex";
const P11: &str = "game/particles11.rttex";
const P12: &str = "game/particles12.rttex";
const LARGE7: &str = "game/particles_large7.rttex";

/// Where the light of the Mystical Lantern is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Light {
    #[default]
    Home,
    Going,
    There,
    Returning,
}
#[derive(Clone, Copy, Debug, Default)]
struct Lantern {
    light: Light,
    /// `transitionT` and `m_punchT`.
    left: f32,
    way: f32,
    /// How far the light was away when the last punch began, and how far it is now.
    start: [f32; 2],
    away: [f32; 2],
    /// The lamp, from the feet.
    lamp: [f32; 2],
    punches: i32,
}
impl Lantern {
    /// `MysticalLampRenderObject::State::Update`, 5.43: 200 ms there and 200 ms back. Returns
    /// whether the lamp flashes.
    fn step(&mut self, target: Option<[f32; 2]>, aim: [f32; 2], feet: [f32; 2], count: i32, dt: f32) -> bool {
        if target.is_some() && count != self.punches {
            (self.punches, self.start, self.way) = (count, self.away, 0.);
        }
        let punching = target.is_some();
        let mut flash = false;
        match self.light {
            Light::Home if punching => (self.light, self.left, flash) = (Light::Going, 0., true),
            Light::Going if !punching => self.light = Light::Returning,
            Light::Going if self.left >= 1. => self.light = Light::There,
            Light::There if !punching => (self.light, self.start) = (Light::Returning, [0.; 2]),
            Light::Returning if punching => {
                (self.light, self.left, self.way, self.start) = (Light::Going, 0., 0., [0.; 2]);
            }
            Light::Returning if self.left <= 0. => (self.light, flash) = (Light::Home, true),
            _ => (),
        }
        let by = dt * 5.;
        match self.light {
            Light::Home => (self.away, self.left) = ([0.; 2], 0.),
            Light::Going => (self.left, self.way) = (self.left + by, self.way + by),
            Light::There => self.way += by,
            Light::Returning => (self.left, self.way) = (self.left - by, self.way - by),
        }
        self.way = self.way.clamp(0., 1.);
        if self.light != Light::Home {
            self.away = [0, 1].map(|i| {
                let goal = aim[i] - feet[i] - self.lamp[i];
                self.start[i] + (goal - self.start[i]) * self.way
            });
        }
        flash
    }
}

/// The leaves of the Aztec Crown: `AztecCrownRenderObject::State`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Flight {
    #[default]
    Resting,
    Going,
    Striking,
    Returning,
}
#[derive(Clone, Copy, Debug, Default)]
struct Leaves {
    flight: Flight,
    at: [f32; 2],
    angle: f32,
    speed: f32,
    /// From one target straight to the next.
    astray: bool,
    /// Milliseconds of resting, which the crown's glow follows.
    rest: f64,
}
impl Leaves {
    /// 5.43 `State::Update`: a fifth of a second there and back, and 200 degrees a second at the
    /// target.
    fn step(&mut self, target: Option<[f32; 2]>, aim: [f32; 2], feet: [f32; 2], dt: f32, ms: f64) {
        let before = self.flight;
        self.flight = match before {
            Flight::Resting if target.is_some() => Flight::Going,
            Flight::Going if self.at == aim => Flight::Striking,
            Flight::Striking if target.is_none() => Flight::Returning,
            Flight::Striking if self.at != aim => {
                self.astray = true;
                Flight::Going
            }
            Flight::Returning if target.is_some() => Flight::Going,
            Flight::Returning if self.at == feet => Flight::Resting,
            same => same,
        };
        if matches!(before, Flight::Resting | Flight::Returning) {
            self.astray = false;
        }
        let goal = if self.flight == Flight::Going { aim } else { feet };
        let by = [goal[0] - self.at[0], goal[1] - self.at[1]];
        let far = by[0].hypot(by[1]);
        if before != self.flight && matches!(self.flight, Flight::Going | Flight::Returning) {
            self.speed = if far > 0. { far * 5. } else { 300. };
        }
        self.rest += ms;
        match self.flight {
            Flight::Resting => (self.at, self.angle) = (feet, 0.),
            Flight::Striking => self.angle = (self.angle + 200. * dt).rem_euclid(360.),
            _ if far > 0. => {
                self.at = [0, 1].map(|i| towards(self.at[i], goal[i], (by[i] / far * self.speed * dt).abs()));
            }
            _ => (),
        }
        if self.flight != Flight::Resting {
            self.rest = 0.;
        }
    }
    /// `hatGlowPoints` over five seconds.
    fn glow(&self) -> f32 {
        if self.flight != Flight::Resting {
            return 1.;
        }
        let t = (self.rest % 5000.) as f32 / 5000.;
        ((t - 0.2) / 0.2).min((1. - t) / 0.2).clamp(0., 1.)
    }
}
/// `EmitPunchLeaves`, 5.43: a bow of leaves, 30 long at the target and 4 on the way.
fn leaves(angle: f32, whirls: bool) -> Recipe {
    let mut recipe = Recipe::new(0x65f);
    recipe.emitter = Box::new(|vars, _| {
        (vars.inf_particles, vars.inf_life_time) = (true, true);
        (vars.particles_per_emission, vars.emission_interval) = (6, 0.02);
    });
    recipe.particle = Box::new(move |p, _, rand| {
        p.life_time = 0.25;
        let (sin, cos) = angle.to_radians().sin_cos();
        let long = if whirls { 30. } else { 4. };
        let along = rand.float(0., long);
        let off = along - long * 0.5;
        // Widest in the middle.
        let bell = 1. - (along / long * 2. - 1.).abs();
        let aside = 9. - off * 0.04 * off + bell * rand.float(-10., 10.);
        p.world_pos = [p.world_pos[0] + cos * along - sin * aside, p.world_pos[1] + sin * along + cos * aside];
        p.curves.push(Curve { field: Field::RotationRate, keys: vec![(0., [15.; 4]), (1., [5.; 4])] });
        let turns = [rand.float(0., 360.), rand.float(0., 360.)];
        p.curves.push(Curve { field: Field::Angle, keys: vec![(0., [turns[0]; 4]), (1., [turns[1]; 4])] });
        p.initial_scale = [rand.float(0.3, 0.5); 2];
        alpha(p, &[(0., 1.), (1., 0.)]);
        one(p, P10, 32., [rand.int(18, 22), 21]);
    });
    recipe
}

/// What the items remember between updates.
#[derive(Clone, Debug, Default)]
pub struct State {
    worn: [u16; 9],
    /// Milliseconds.
    clock: f64,
    /// Whether the wearer struck at the last update, and at the one before.
    playing: bool,
    played: bool,
    /// Punches seen to begin.
    punches: i32,
    /// The jump in the air whose burst has been sent, and the seconds since it.
    leapt: Option<f32>,
    lantern: Lantern,
    leaves: Leaves,
    /// The last place the wearer struck at, for the light on its way back.
    aim: [f32; 2],
    /// `tornadoesAlpha` and `tornadoesScaleY`.
    whirl: [f32; 2],
    /// The side the avocado curses from, and the seconds since.
    curse: (bool, f32),
    rand: Rand,
}

fn towards(from: f32, to: f32, step: f32) -> f32 {
    if from < to { (from + step).min(to) } else { (from - step).max(to) }
}

/// Runs with the emitters of `late_emitters`; neither sees ghosts or invisible players.
pub(super) fn update(player: &mut Player, seen: &Seen, dt: f32, held: &mut Held) -> Vec<Emit> {
    let mut state = std::mem::take(&mut player.clothing_punches.trails);
    let (looks, count) = (player.looks(), player.clothing_punches.count());
    if state.worn != looks {
        state = State { worn: looks, rand: state.rand, punches: count, ..State::default() };
        state.lantern.punches = count;
    }
    state.clock += f64::from(dt) * 1000.;
    let began = seen.punching && state.punches != count;
    state.played = seen.punching && state.playing;
    state.playing = seen.punching;
    state.punches = count;
    if let Some(target) = seen.target {
        state.aim = target;
    }
    let jumped = !player.grounded && player.jumps() > 1;
    state.leapt = jumped.then(|| state.leapt.map_or(0., |t| t + dt));
    let wearer = Wearer::of(player, seen);
    let mut sent = Vec::new();
    wearer.hat(&mut state, dt, held);
    wearer.hand(&mut state, began, dt, held, &mut sent);
    wearer.body(&mut state, dt, held);
    wearer.shoes(&mut state, held);
    wearer.back(&mut state, held);
    wearer.pets(&mut state, dt, held);
    player.clothing_punches.trails = state;
    sent
}

struct Wearer<'a> {
    player: &'a Player,
    seen: &'a Seen,
    looks: [u16; 9],
    feet: [f32; 2],
    dir: f32,
    /// What `FollowPlayerFunc` starts from.
    follow: Emit,
    /// The Stealth Device, a transformation, a bed, a star fighter or death hides most of them.
    plain: bool,
    form: bool,
}
impl<'a> Wearer<'a> {
    fn of(player: &'a Player, seen: &'a Seen) -> Self {
        let (feet, dir, looks) = (seen.body.at(0., 0.), seen.body.dir, player.looks());
        let form = transformations::form(player).is_some();
        Self {
            player,
            seen,
            looks,
            feet,
            dir,
            follow: Emit { angle: dir, scale: seen.scale[0], ..Emit::new(0, feet) },
            plain: looks[SHIRT] != STEALTH_DEVICE && !form && !seen.away,
            form,
        }
    }
    /// An emitter that follows the wearer, `offset` from the feet before scaling.
    fn at(&self, kind: u32, [x, y]: [f32; 2]) -> Emit {
        let [sx, sy] = self.seen.scale;
        Emit { kind, offset: [x * sx, (y + self.seen.body.lift) * sy], ..self.follow }
    }
    fn moving(&self) -> bool {
        self.player.velocity[0].abs() > 0.1
    }
    /// The robot of the Growformer stands on shorter legs.
    fn crouch(&self) -> f32 {
        let sits = self.player.extra.seat.sitting;
        let robot = self.looks[SHOES] == GROWFORMER && self.looks[PANTS] != LOW_PANTS;
        if robot && !sits && self.looks[SHIRT] != STEALTH_DEVICE { -6. } else { 0. }
    }
    /// The hands, from the feet, with what lifts the wearer.
    fn hands(&self, ahead: f32, above: [f32; 2]) -> [[f32; 2]; 2] {
        let (body, arms) = (self.seen.body.on_seat(self.player), self.player.pose.angles);
        let back = crate::punch_effects::Body { dir: -body.dir, ..body };
        [back.hand(-arms[0], ahead, above[0]), body.hand(arms[1], ahead, above[1])]
            .map(|[x, y]| [x - self.feet[0], y - self.feet[1]])
    }

    fn hat(&self, state: &mut State, dt: f32, held: &mut Held) {
        if self.looks[HAT] != AZTEC_CROWN {
            return;
        }
        for n in 0..super::draws(self.player) {
            let ms = if n == 0 { f64::from(dt) * 1000. } else { 0. };
            state.leaves.step(self.seen.target, state.aim, self.feet, dt, ms);
        }
        let own = crate::weapon_punch::full_type(self.player) == 241;
        if state.leaves.flight == Flight::Resting || !own || self.seen.away {
            return;
        }
        let whirls = state.leaves.flight == Flight::Striking || state.leaves.astray;
        for (n, turn) in [0., 120., 240.].into_iter().enumerate() {
            let angle = (state.leaves.angle + turn) % 360.;
            let emit = Emit { angle, variant: i32::from(whirls), target: state.aim, ..Emit::new(0x65f, state.leaves.at) };
            held.push((slot(AZTEC_CROWN, n as u32), emit, Some(leaves(angle, whirls))));
        }
    }

    fn hand(&self, state: &mut State, began: bool, dt: f32, held: &mut Held, sent: &mut Vec<Emit>) {
        let ([sx, sy], id) = (self.seen.scale, self.looks[HAND]);
        let seat = &self.player.extra.seat;
        match id {
            // Wisps and sparkles on the move, an aura always.
            SOUL_SCYTHE => {
                let [x, y] = [0., state.rand.float(-4., 4.)];
                if self.moving() {
                    held.push((slot(id, 0), self.at(0x30e, [x, y]), None));
                    let mut recipe = Recipe::new(0x30f);
                    recipe.emitter = Box::new(|vars, _| {
                        (vars.randomize_interval, vars.interval_min, vars.interval_max) = (true, 0.05, 0.1);
                    });
                    held.push((slot(id, 1), self.at(0x30f, [x, y]), Some(recipe)));
                }
                held.push((slot(id, 2), self.at(0x310, [x, y]), None));
            }
            FREEZING_FISTS if !self.form && !self.seen.away => {
                let rides = seat.sitting && seat.item != HIDING_SEAT;
                if self.looks[SHIRT] == STEALTH_DEVICE && !rides {
                    return;
                }
                for (arm, offset) in self.hands(6., [-2., 0.]).into_iter().enumerate() {
                    if arm == 0 && self.looks[SHOES] == GROWFORMER {
                        continue;
                    }
                    for (n, kind, wait) in [(0, 0x5cc, [0.5; 2]), (1, 0x5cd, [0.07, 0.14])] {
                        let mut recipe = Recipe::new(kind);
                        recipe.emitter = Box::new(move |vars, _| {
                            (vars.inf_particles, vars.inf_life_time, vars.randomize_interval) = (true, true, true);
                            [vars.interval_min, vars.interval_max] = wait;
                        });
                        held.push((slot(id, arm as u32 * 2 + n), Emit { kind, offset, ..self.follow }, Some(recipe)));
                    }
                    // What the fist leaves behind on its way.
                    if let Some([tx, ty]) = self.seen.target.filter(|_| arm == 1) {
                        held.push((slot(id, 4), Emit { kind: 0x5d0, offset, target: [tx, ty + 16.], ..self.follow }, None));
                    }
                }
            }
            LANTERN if self.looks[SHIRT] != STEALTH_DEVICE && !self.form => {
                let arm = self.player.pose.angles[1];
                let [_, hand] = self.hands(6., [0., 4.]);
                let (sin, cos) = (self.dir * arm).to_radians().sin_cos();
                let [x, y] = [26. * self.dir * sx, -2.1 * sy];
                let lamp = &mut state.lantern;
                lamp.lamp = [hand[0] + x * cos - y * sin, hand[1] + x * sin + y * cos + self.crouch() * sy + 10.];
                let flash = lamp.step(self.seen.target, state.aim, self.feet, state.punches, dt);
                let at = [0, 1].map(|i| self.feet[i] + lamp.lamp[i]);
                let light = [0, 1].map(|i| at[i] + lamp.away[i]);
                let (moving, home) = (self.moving(), lamp.light == Light::Home);
                let rising = |kind: u32, at: [f32; 2], still: bool, wait: [f32; 2]| {
                    let mut recipe = Recipe::new(kind);
                    recipe.emitter = Box::new(move |vars, _| [vars.interval_min, vars.interval_max] = wait);
                    (Emit { target: [0., if still { -1. } else { -3. }], ..Emit::new(kind, at) }, Some(recipe))
                };
                if home {
                    let (emit, recipe) = rising(0x554, at, !moving, if moving { [0.07, 0.14] } else { [0.14, 0.25] });
                    held.push((slot(id, 0), emit, recipe));
                }
                let still = home && !moving;
                let (emit, recipe) = rising(0x553, light, still, if still { [0.07, 0.14] } else { [0., 0.02] });
                held.push((slot(id, 1), emit, recipe));
                if flash {
                    sent.push(Emit::new(0x555, at));
                }
            }
            GUITAR => {
                let (body, turned) = (self.seen.body.on_seat(self.player), self.dir * 65.);
                let [x, y] = body.hand(self.player.pose.angles[1], 6., 4.);
                // `itemState` is still `PUNCHING` when a quick next punch comes.
                if began && !state.played {
                    let strings = [x + 20. * self.dir * sx, y + (8. + self.crouch()) * sy];
                    sent.push(Emit::new(0x5e2, [self.feet[0], self.feet[1] - 20. * sy]));
                    sent.extend([0x5e3, 0x5e4].map(|kind| Emit { angle: self.dir, ..Emit::new(kind, strings) }));
                }
                if matches!(self.player.pose.emote(), Some(Emote::Dance | Emote::Floss)) {
                    let (sin, cos) = turned.to_radians().sin_cos();
                    let aside = if seat.sitting { [2. * self.dir, -2.] } else { [0.; 2] };
                    let at = [x + 16. * self.dir * cos + aside[0], y + 16. * self.dir * sin + aside[1]];
                    held.push((slot(id, 0), Emit { angle: self.dir, ..Emit::new(0x5e1, at) }, None));
                }
            }
            SLEEPY_BEAR => {
                let pet = &self.player.pet;
                if pet.item != 0 && pet.idle_for() > 7. && !self.seen.punching {
                    let at = [pet.pos[0] - 8. * self.dir * sx, pet.pos[1] - 15. * sy];
                    let aside = state.rand.float(-15., 15.) + 20. * self.dir;
                    let target = [at[0] + aside * sx, at[1] - 45. * sy];
                    held.push((slot(id, 0), Emit { target, angle: self.dir, ..Emit::new(0x603, at) }, None));
                }
            }
            CHAINS => {
                held.push((slot(id, 0), self.at(0x4e7, [0., -10.]), None));
                // The trail behind somebody who walks (5.63 1402d0530).
                if self.player.grounded && self.player.velocity[0] != 0. && self.looks[PANTS] != 0x1896 {
                    let y = state.rand.float(-3., 1.);
                    held.push((slot(id, 1), self.at(0x4e8, [-16. * self.dir, y]), None));
                }
            }
            _ => (),
        }
    }

    fn body(&self, state: &mut State, dt: f32, held: &mut Held) {
        let ([sx, sy], id) = (self.seen.scale, self.looks[SHIRT]);
        match id {
            GUARDIAN | ROYAL_GUARDIAN if !self.form && !self.player.dead => {
                let royal = i32::from(id == ROYAL_GUARDIAN);
                let gem = self.at(0, [self.dir, self.crouch() - 12.]).offset;
                if let Some(target) = self.seen.target.filter(|_| crate::weapon_punch::full_type(self.player) == 242) {
                    let middle = target.map(|v| (v / 32.).floor() * 32. + 16.);
                    for (n, kind, [x, y]) in [(0, 0x435, [2, 9]), (1, 0x436, [3, 9]), (2, 0x437, [4, 13]), (3, 0x439, [9, 13])] {
                        let frames = Some([x, y + royal]);
                        held.push((slot(id, n), Emit { kind, frames, offset: gem, target: middle, ..self.follow }, None));
                    }
                    if royal == 1 {
                        held.push((slot(id, 4), Emit { kind: 0x43c, offset: gem, target: middle, ..self.follow }, None));
                    }
                }
                if state.leapt.is_some_and(|since| since < 0.5) {
                    let [x, y] = [self.player.position[0] + self.player.size[0] * 0.5, self.player.position[1] + self.player.size[1] * 0.5];
                    let at = [x - self.dir * sx, y + (self.seen.body.lift - 18. + self.crouch()) * sy];
                    for (n, kind, [x, y]) in [(5, 0x43d, [7, 13]), (6, 0x43e, [8, 13])] {
                        held.push((slot(id, n), Emit { kind, at, frames: Some([x, y + royal]), ..self.follow }, None));
                    }
                }
                if royal == 1 && self.moving() {
                    held.push((slot(id, 7), self.at(0x43a, [0., -12.]), None));
                }
            }
            PLASMA_HEART if !self.form => {
                let style = self.player.styles.plasma_style();
                let heart = if self.player.extra.seat.sitting {
                    let x = if self.player.extra.seat.item == HIDING_SEAT { -12. } else { -6. };
                    [self.seen.base[0] + x, self.seen.base[1] + 3.]
                } else if crate::furniture::sleeping_on_bed(self.player) {
                    [self.feet[0] - if self.player.facing_left { 0. } else { 14. }, self.feet[1] + 8.]
                } else {
                    [self.feet[0], self.feet[1] + (4. + self.seen.body.lift) * sy]
                };
                let shown = |kind: u32, offset: [f32; 2]| {
                    Emit { offset, angle: -self.dir, scale: sx, frames: Some([style, 0]), ..Emit::new(kind, heart) }
                };
                let near = [2. * sy * self.dir, -16. * sy];
                if self.seen.punching {
                    let x = if self.player.facing_left { -2. } else { 0. };
                    held.push((slot(id, 2), shown(0x2ea, [x * sx, -11. * sy]), None));
                    if let Some(target) = self.seen.target {
                        held.push((slot(id, 3), Emit { target, ..shown(0x2e9, [0.; 2]) }, None));
                    }
                } else {
                    let mut recipe = Recipe::new(0x2e3);
                    recipe.emitter = Box::new(|vars, _| {
                        (vars.randomize_interval, vars.interval_min, vars.interval_max) = (true, 0.2, 0.5);
                    });
                    held.push((slot(id, 0), shown(0x2e3, near), Some(recipe)));
                }
                if self.moving() {
                    held.push((slot(id, 1), shown(0x2e8, near), None));
                }
            }
            // One whirlwind for each half of the round (`RenderTornado`).
            DUNES | ROYAL_DUNES => {
                let punching = self.seen.punching && self.player.pose.state != AnimationState::Swim;
                let draws = super::draws(self.player);
                let goals = if punching { [(1., 2.5), (0.8, 0.625)] } else { [(0., 2.5); 2] };
                for (value, (goal, speed)) in state.whirl.iter_mut().zip(goals) {
                    *value = towards(*value, goal, speed * dt * draws as f32);
                }
                if state.whirl[0] > 0. {
                    let variant = i32::from(id == ROYAL_DUNES);
                    for (n, x) in [(0, orbit(state.clock)), (1, -orbit(state.clock))] {
                        let at = [self.seen.base[0] + x, self.seen.base[1]];
                        held.push((slot(id, n), Emit { variant, ..Emit::new(0x597, at) }, None));
                    }
                }
            }
            _ => (),
        }
    }

    fn shoes(&self, state: &mut State, held: &mut Held) {
        let ([sx, sy], id) = (self.seen.scale, self.looks[SHOES]);
        let grounded = self.player.grounded;
        let sits = self.player.extra.seat.sitting;
        match id {
            SLOPE_BIKE if self.plain && !sits && self.looks[PANTS] != LOW_PANTS => {
                if self.moving() {
                    let down = if grounded { -7. } else { -9. };
                    held.push((slot(id, 0), self.at(0x616, [-20. * self.dir, 7. + down]), None));
                }
                if state.leapt.is_some() {
                    let middle = self.player.position[1] + self.player.size[1] * 0.5;
                    let at = [self.feet[0], middle + 16. * sy];
                    held.push((slot(id, 1), Emit { kind: 0x617, at, ..self.follow }, None));
                }
            }
            DESTROYER if self.plain && !sits => {
                let turbines = [[-6. * self.dir, 20.], [9. * self.dir, 20.]];
                let still = grounded && !self.moving();
                let rising = self.player.velocity[1] < 0.;
                for (n, at) in turbines.into_iter().enumerate() {
                    if still {
                        held.push((slot(id, n as u32), self.at(0x372, at), None));
                    }
                    if rising {
                        held.push((slot(id, n as u32 + 2), self.at(0x370, at), None));
                    }
                }
            }
            GOLD_BOARD | BLACK_BOARD if self.moving() => {
                let emit = Emit { kind: 0x638, offset: [0., 6. * sy], ..self.follow };
                held.push((slot(id, 0), emit, Some(board_sparks(id == BLACK_BOARD, self.dir, [sx, sy]))));
            }
            PIRATE_SHIP if self.player.body.may_2019 & SHIP != 0 => {
                let (moving, bob) = (self.moving(), (state.clock as f32 / 1000. * TAU).sin() * 2.);
                let x = if moving { 14. } else { 20. };
                let [_, y] = self.at(0, [0., -4.]).offset;
                let (wait, tint) = if moving { (0.05, 1.) } else { (0.2, 0.5) };
                let mut recipe = Recipe::new(0x272);
                recipe.emitter = Box::new(move |vars, _| (vars.emission_interval, vars.randomize_interval) = (wait, false));
                let emit = Emit { kind: 0x272, offset: [-x * self.dir * sx, y + bob * sy], tint: [tint; 3], ..self.follow };
                held.push((slot(id, 0), emit, Some(recipe)));
            }
            _ => (),
        }
    }

    fn back(&self, state: &mut State, held: &mut Held) {
        let ([_, sy], id) = (self.seen.scale, self.looks[BACK]);
        match id {
            NEON_CAPE if self.moving() && !self.seen.rests => {
                // The application clock picks the colour again on every update.
                let first = [0, 5, 10][state.rand.int(0, 3) as usize];
                let down = self.seen.body.lift + if self.looks[SHIRT] == STEALTH_DEVICE { 12. } else { 4. };
                let mut recipe = Recipe::new(0x3a9);
                recipe.emitter = Box::new(|vars, _| (vars.inf_particles, vars.inf_life_time) = (true, true));
                let emit = Emit {
                    offset: [0., down * sy],
                    angle: self.dir,
                    frames: Some([first, 2]),
                    ..Emit::new(0x3a9, self.seen.base)
                };
                held.push((slot(id, 0), emit, Some(recipe)));
            }
            // Today's sign, for the jump in the air.
            ZODIAC_WINGS if state.leapt.is_some() && !self.player.dead => {
                let sign = crate::punch_emitters::zodiac_today();
                // Four signs in the first row, from its second cell on, and eight in the next.
                let cell = if sign < 4 { [sign + 1, 0] } else { [sign - 4, 1] };
                held.push((slot(id, 0), Emit { frames: Some(cell), ..self.at(0x1dc, [0.; 2]) }, None));
            }
            _ => (),
        }
    }

    fn pets(&self, state: &mut State, dt: f32, held: &mut Held) {
        let pet = &self.player.pet;
        let at = |down: f32| [pet.pos[0], pet.pos[1] + down];
        match pet.item {
            ALEBRIJE => held.push((slot(ALEBRIJE, 0), Emit::new(0x4ba, at(-8.)), None)),
            AURORA => held.push((slot(AURORA, 0), Emit::new(0x623, at(-12.)), None)),
            // Steam over the meal it throws.
            REPLICATOR if self.seen.punching => {
                let emit = Emit { angle: self.dir, offset: [0., -48.], ..Emit::new(0x5a9, pet.pos) };
                held.push((slot(REPLICATOR, 0), emit, None));
            }
            // It curses, now to one side and then to the other.
            AVOCADO => {
                state.curse.1 += dt;
                if self.seen.punching {
                    if state.curse.1 >= 1. {
                        state.curse = (!state.curse.0, 0.);
                    }
                    let (x, angle) = if state.curse.0 { (-16., 145.) } else { (16., 45.) };
                    let n = u32::from(state.curse.0);
                    let emit = Emit { angle, offset: [x, -26.], ..Emit::new(0x669, pet.pos) };
                    held.push((slot(AVOCADO, n), emit, Some(curse(state.curse.0))));
                } else {
                    state.curse.1 = 1.;
                }
            }
            _ => (),
        }
        if self.looks.contains(&AURORA) && self.player.body.may_2019 & SMOKING != 0 {
            let goes = self.player.velocity[0] != 0. || !self.player.grounded;
            if goes && !self.player.dead {
                held.push((slot(AURORA, 1), self.at(0x61c, [4. * self.dir, -34.]), None));
            }
        }
    }
}

/// `PetAvocadoAdvocateRenderObject::UpdateProfanityParticle`.
fn curse(flipped: bool) -> Recipe {
    let mut recipe = Recipe::new(0x669);
    recipe.particle = Box::new(move |p, _, _| {
        p.life_time = 0.7;
        (p.flip_x, p.flip_y) = (flipped, flipped);
        one(p, P10, 32., [16, 21]);
        alpha(p, &[(0., 0.2), (0.5, 1.)]);
        pair(p, Field::Velocity, &[(0., [0.; 2]), (1., [0., -20.])]);
    });
    recipe
}

/// The sparks of the gold and the black skateboard.
fn board_sparks(black: bool, dir: f32, [sx, sy]: [f32; 2]) -> Recipe {
    let mut recipe = Recipe::new(0x638);
    recipe.emitter = Box::new(|vars, rand| {
        (vars.inf_particles, vars.inf_life_time) = (true, true);
        vars.particles_per_emission = rand.int(1, 3);
        (vars.randomize_interval, vars.interval_min, vars.interval_max) = (true, 0.05, 0.15);
    });
    recipe.particle = Box::new(move |p, _, rand| {
        let speed = rand.float(40., 50.);
        p.life_time = 1.5;
        p.initial_velocity = [-speed * dir, speed * rand.float(-0.5, 0.5)];
        p.initial_angle = rand.float(-45., 0.);
        p.world_pos = [p.world_pos[0] - 6. * dir * sx, p.world_pos[1] + rand.float(-16., -14.) * sy];
        alpha(p, &[(0., 0.3), (0.3, 1.), (0.8, 0.)]);
        // Its weight grows to `speed` over the first half of its life and stays; a curve of the
        // velocity says the same.
        let [x, y] = p.initial_velocity;
        let fall = |share: f32| [x, y + speed * share];
        pair(p, Field::Velocity, &[(0., fall(0.)), (0.25, fall(0.094)), (0.5, fall(0.375)), (1., fall(1.125))]);
        let (sheet, first) = if black { (P11, [16, 6]) } else { (P10, [11, 8]) };
        one(p, sheet, 32., first);
        p.anim_frames = (first[0]..first[0] + 3).map(|x| [x, first[1]]).collect();
        (p.anim_frame_interval, p.is_background_particle) = (0.1, true);
    });
    recipe
}

/// `OrbitAnimation(20, 1000, …)`: how far aside the first whirlwind is.
fn orbit(clock: f64) -> f32 {
    ((clock % 1000.) as f32 / 1000. * TAU).sin() * 20.
}

/// The sheets item `id` needs.
pub fn sheets(id: u16) -> &'static [&'static str] {
    match id {
        DUNES | ROYAL_DUNES => &[LARGE7],
        _ => &[],
    }
}

/// The whirlwinds of the Cape of Dunes: one goes round before the wearer while the other is behind.
/// And the light of the lantern on its way.
pub(super) fn draw(id: u16, behind: bool, player: &Player, fig: Figure, out: &mut Vec<Sprite<'static>>) {
    let state = &player.clothing_punches.trails;
    if fig.shadow || player.looks() != state.worn {
        return;
    }
    if matches!(id, DUNES | ROYAL_DUNES) && state.whirl[0] > 0. {
        let depth = -((state.clock % 1000.) as f32 / 1000. * TAU).cos();
        let second = behind == (depth >= 0.);
        let x = orbit(state.clock) * if second { -1. } else { 1. };
        let frame = (state.clock as u64 / 100 + if second { 2 } else { 0 }) & 7;
        let cell = [frame as u32 + if id == ROYAL_DUNES { 8 } else { 0 }, 10];
        let mut tint = fig.tint;
        tint[3] = (state.whirl[0] * 255.) as u8;
        let mut whirl = Sprite::new(LARGE7, cell, [fig.center + x, fig.bottom], 2, tint);
        (whirl.size, whirl.scale) = ([64; 2], [0.8, state.whirl[1]]);
        out.push(whirl);
    }
}

/// How bright the second picture of the Aztec Crown is: it comes and goes while the leaves rest.
pub(super) fn crown_glow(id: u16, player: &Player, sprites: &mut [Sprite<'_>], fig: Figure) {
    let state = &player.clothing_punches.trails;
    if id != AZTEC_CROWN || fig.shadow || player.looks() != state.worn {
        return;
    }
    for glow in sprites.iter_mut().filter(|s| s.cell == [30, 1]) {
        glow.tint[3] = (state.leaves.glow() * 255.) as u8;
    }
}

/// The light of the Mystical Lantern goes to what its owner strikes.
pub(super) fn light(player: &Player, out: &mut Vec<Sprite<'static>>, fig: Figure) {
    let lantern = &player.clothing_punches.trails.lantern;
    if player.looks()[HAND] != LANTERN || fig.shadow || lantern.light == Light::Home {
        return;
    }
    let [x, y] = [0, 1].map(|i| lantern.lamp[i] + lantern.away[i]);
    let cell = [19 + (player.clothing_punches.trails.clock as u32 / 100 & 3), 19];
    let mut light = Sprite::new(P12, cell, [fig.center + x, fig.bottom + y], 1, [255; 4]);
    light.additive = true;
    out.push(light);
}

#[cfg(test)]
#[path = "worn_trails_tests.rs"]
mod tests;
