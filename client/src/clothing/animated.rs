// SPDX-License-Identifier: MIT
//! More worn items that remember something from one frame to the next: glows that come with a punch
//! and fade after it, signs and whirlwinds that circle their wearer, rings that turn, a scarf that
//! unrolls. `classes::TABLE` has what stays the same; `timed` has the earlier items of this kind.
//!
//! The values were read from the draws of the 5.63 classes, run from the memory image through
//! standing, punching, walking, jumping and falling, and from the key frames of their own curves.
//! The order of the states is from the same classes in the named 5.43 code.
use crate::{
    avatar::Player,
    avatar_animation::AnimationState,
    clothing::{
        effects::{Figure, Motion, Sprite},
        timed::{Pen, next_frame},
    },
    punch_effects::Body,
};

const COSMETICS1: &str = "game/player_cosmetics1.rttex";
const COSMETICS2: &str = "game/player_cosmetics2.rttex";
const COSMETICS3: &str = "game/player_cosmetics3.rttex";
const FEET16: &str = "game/player_feet16.rttex";
const BACK2: &str = "game/player_back2.rttex";
const PARTICLES5: &str = "game/particles5.rttex";
const PARTICLES6: &str = "game/particles6.rttex";
const PARTICLES9: &str = "game/particles9.rttex";
const PARTICLES10: &str = "game/particles10.rttex";
const PARTICLES11: &str = "game/particles11.rttex";
const LARGE3: &str = "game/particles_large3.rttex";
const LARGE4: &str = "game/particles_large4.rttex";
const LARGE5: &str = "game/particles_large5.rttex";
const LARGE6: &str = "game/particles_large6.rttex";
const LARGE7: &str = "game/particles_large7.rttex";
const LARGE8: &str = "game/particles_large8.rttex";
const LARGE9: &str = "game/particles_large9.rttex";
const LARGE12: &str = "game/particles_large12.rttex";

const INFESTED_HAIR: u16 = 10212;
const OUROBOROS: u16 = 11232;
const DRAGON_CAPE: u16 = 11290;
const SCARF: u16 = 11302;
const GLOWING_HAT: u16 = 11466;
const BUTTERFLY_WINGS: u16 = 11504;
const STAGE: u16 = 11532;
const GUARDIAN_ARM: u16 = 11760;
const DRONES: u16 = 11882;
const DRONES_2: u16 = 11884;
const HOVER_SHOES: u16 = 12050;
const CYLINDER: u16 = 12224;
const PIRATE_HEAD: u16 = 12228;
const RABBIT: u16 = 12380;
const DRAGON: u16 = 12388;
const LION: u16 = 12390;
const SIGNS: u16 = 12432;
const SIGNS_2: u16 = 12434;
const HALO: u16 = 12642;
const HALO_2: u16 = 12644;
const TORNADO: u16 = 12834;
const TORNADO_2: u16 = 12836;
const SNOWBOARD: u16 = 12878;
const HARVEST_HOOD: u16 = 11242;
const JETPACK: u16 = 13002;
const CHAIN_SCARF: u16 = 13022;
const CHAIN_SCARF_2: u16 = 13024;
const FLAMING_HAT: u16 = 13068;
const MIRROR: u16 = 13324;
const BUTTERFLY_WINGS_2: u16 = 13418;
const SPARK: u16 = 13682;
const SOUND_HELM: u16 = 13716;
const SOUND_HELM_2: u16 = 13718;
const DIAMOND_CROWN: u16 = 13932;
const MANTLE: u16 = 14088;
const FLOATIE_CROWN: u16 = 9736;
const ARTISTS_HAIR: u16 = 11878;
const HOVER_CLOAK: u16 = 6758;
const JELLYFISH: u16 = 13268;
const PETALS: u16 = 13898;
const PETALS_2: u16 = 13900;
const GLORY: u16 = 13106;
const GLORY_2: u16 = 13108;
const PUMPKIN: u16 = 10166;
const ZOMBIE_HORSE: u16 = 10236;
const SURFBOARD: u16 = 9648;
const SURF: &str = "game/io_gosb.rttex";
const WIND_SURFER: u16 = 13604;
const STAR_AURA: u16 = 11352;
const COVERED_CAPES: [u16; 4] = [8576, 8578, 8580, 8582];

/// The sheets item `id` needs besides those of its table rows; empty for items that are not here.
pub fn sheets(id: u16) -> &'static [&'static str] {
    match id {
        INFESTED_HAIR => &[PARTICLES6, COSMETICS1],
        OUROBOROS | DRAGON_CAPE => &[LARGE3],
        SCARF => &[PARTICLES9, COSMETICS2],
        GLOWING_HAT | BUTTERFLY_WINGS | STAGE => &[LARGE4],
        GUARDIAN_ARM | CYLINDER => &[LARGE5],
        DRONES | DRONES_2 | PIRATE_HEAD | SNOWBOARD => &[PARTICLES9],
        HOVER_SHOES => &[FEET16],
        RABBIT | DRAGON | LION => &[LARGE6, COSMETICS2],
        SIGNS | SIGNS_2 => &[PARTICLES10],
        HALO | HALO_2 | TORNADO | TORNADO_2 => &[LARGE7],
        JETPACK | CHAIN_SCARF | CHAIN_SCARF_2 | FLAMING_HAT => &[LARGE8],
        MIRROR | BUTTERFLY_WINGS_2 => &[LARGE9],
        SPARK => &[PARTICLES11],
        SOUND_HELM | SOUND_HELM_2 => &[COSMETICS3],
        DIAMOND_CROWN => &[PARTICLES11, COSMETICS3],
        MANTLE => &[LARGE12],
        FLOATIE_CROWN => &[COSMETICS1],
        HARVEST_HOOD | ARTISTS_HAIR => &[COSMETICS2],
        HOVER_CLOAK => &[BACK2],
        JELLYFISH => &[PARTICLES10],
        PETALS | PETALS_2 => &[PARTICLES11],
        GLORY | GLORY_2 => &[LARGE9],
        PUMPKIN => &[PARTICLES5],
        SURFBOARD => &[SURF],
        ZOMBIE_HORSE => &["game/player_feet14.rttex"],
        WIND_SURFER => &["game/particles_large10.rttex"],
        STAR_AURA => &[LARGE4],
        _ if COVERED_CAPES.contains(&id) => &["game/cp_bcap.rttex"],
        _ => &[],
    }
}

/// Without a row in the table the ordinary picture would be drawn as well.
pub fn replaces(id: u16) -> bool {
    matches!(id, SCARF | HARVEST_HOOD | FLAMING_HAT | HOVER_CLOAK | PETALS | PETALS_2 | GLORY | GLORY_2)
}

/// A straight line between the corners of a curve; `corners` are shares of the period.
fn curve(corners: &[(f32, f32)], ms: f32, period: f32) -> f32 {
    let t = ms.rem_euclid(period) / period;
    if t <= corners[0].0 {
        return corners[0].1;
    }
    for pair in corners.windows(2) {
        let ((a, from), (b, to)) = (pair[0], pair[1]);
        if t < b {
            return from + (to - from) * (t - a) / (b - a);
        }
    }
    corners[corners.len() - 1].1
}
/// The glow most of these have.
const BRIGHT: &[(f32, f32)] = &[(0., 0.), (0.2, 0.), (0.4, 1.), (0.8, 1.), (1., 0.)];

/// Moves `value` to `goal` by at most `by`.
fn toward(value: &mut f32, goal: f32, by: f32) {
    *value += (goal - *value).clamp(-by, by);
}
/// A light that comes by `up` or goes by `down`.
fn fade(light: &mut f32, on: bool, up: f32, down: f32) {
    *light = (*light + if on { up } else { -down }).clamp(0., 1.);
}
/// `TurnAngleToward_Degrees`: the shorter way round.
fn turn(angle: &mut f32, goal: f32, by: f32) {
    let way = (goal - *angle + 180.).rem_euclid(360.) - 180.;
    *angle = (*angle + way.clamp(-by, by)).rem_euclid(360.);
}

/// The signs of two of the zodiac auras: they circle, gather in front of the chest when a punch
/// begins, and then jump between two patterns until it ends.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Sign {
    #[default]
    Circle,
    Gather,
    Spread,
    Rest,
    Settle,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Signs {
    sign: Sign,
    time: f32,
    at: Option<[[f32; 2]; 4]>,
}
/// The middle they circle, where they rest, where they spread to, and how many there are.
type Places = ([f32; 2], [[f32; 2]; 4], [[f32; 2]; 4], usize);
fn places(id: u16) -> Places {
    if id == SIGNS {
        (
            [0., -16.],
            [[-30., 0.], [0., -50.], [30., 0.], [0.; 2]],
            [[20., -25.], [0., 6.], [-20., -25.], [0.; 2]],
            3,
        )
    } else {
        (
            [0., -25.],
            [[30., 0.], [-30., 0.], [30., -50.], [-30., -50.]],
            [[-30., -25.], [0., -55.], [0., 9.], [30., -25.]],
            4,
        )
    }
}
impl Signs {
    /// `UpdateRotation`.
    fn circle(&mut self, id: u16, punching: bool, dt: f32) {
        let (middle, rest, ..) = places(id);
        if self.sign != Sign::Circle || punching {
            return;
        }
        let (sin, cos) = (60. * dt).to_radians().sin_cos();
        for one in self.at.get_or_insert(rest) {
            let [x, y] = [one[0] - middle[0], one[1] - middle[1]];
            *one = [middle[0] + x * cos - y * sin, middle[1] + x * sin + y * cos];
        }
    }
    fn step(&mut self, id: u16, punching: bool, dt: f32) {
        let (_, rest, spread, _) = places(id);
        let go = |this: &mut Self, sign: Sign| (this.sign, this.time) = (sign, 0.);
        match self.sign {
            Sign::Circle if punching => return go(self, Sign::Gather),
            Sign::Circle => return self.circle(id, punching, dt),
            Sign::Gather | Sign::Spread | Sign::Rest if !punching => return go(self, Sign::Settle),
            _ => {}
        }
        let (goal, span, next) = match self.sign {
            Sign::Gather => ([[0., -16.]; 4], 50., Sign::Spread),
            Sign::Spread => (spread, 150., Sign::Rest),
            Sign::Rest => (rest, 150., Sign::Spread),
            _ => (rest, 50., Sign::Circle),
        };
        if self.time >= span {
            return go(self, next);
        }
        self.time += dt * 1000.;
        let share = (self.time / span).min(1.);
        for (one, goal) in self.at.get_or_insert(rest).iter_mut().zip(goal) {
            for axis in 0..2 {
                one[axis] += (goal[axis] - one[axis]) * share;
            }
        }
    }
}

/// `ScarfRenderObject`: it rises while its wearer sets off, grows longer and longer while they
/// walk and comes down again.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Scarf {
    flow: Flow,
    /// How far it has risen, and how long it is.
    rise: f32,
    long: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Flow {
    Hangs,
    Rises,
    Blows,
    Shrinks,
    Sinks,
    Air,
}
impl Scarf {
    fn step(&mut self, m: Motion, dt: f32) {
        let walks = m.velocity[0].abs() > 0.1;
        self.flow = match self.flow {
            _ if !m.on_ground => Flow::Air,
            Flow::Air | Flow::Hangs if !walks => Flow::Hangs,
            Flow::Air | Flow::Hangs => {
                (self.rise, self.long) = (0., 0.5);
                Flow::Rises
            }
            Flow::Rises if !walks => Flow::Sinks,
            Flow::Rises if self.rise >= 1. => Flow::Blows,
            Flow::Blows if !walks => Flow::Shrinks,
            Flow::Shrinks | Flow::Sinks if walks => Flow::Rises,
            Flow::Shrinks if self.long <= 0.5 => Flow::Sinks,
            Flow::Sinks if self.rise <= 0. => Flow::Hangs,
            same => same,
        };
        match self.flow {
            Flow::Rises => self.rise = (self.rise + 2. * dt).min(1.),
            Flow::Blows => self.long = (self.long + dt).min(3.),
            Flow::Shrinks => self.long = (self.long - 10. * dt).max(0.5),
            Flow::Sinks => self.rise = (self.rise - 6. * dt).max(0.),
            Flow::Hangs | Flow::Air => {}
        }
    }
}

/// `JellyfishTrioRenderObject::UpdateJellyfishes`: three of them swim after their wearer and come
/// together in front of a punch.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Jellyfish {
    at: [f32; 2],
    sway: f32,
    angle: f32,
}
const JELLY_REST: [[f32; 2]; 3] = [[0., -32.], [-32., 0.], [32., 0.]];
impl Jellyfish {
    fn step(&mut self, n: usize, m: Motion, dt: f32) {
        let dir = if m.left { -1. } else { 1. };
        // The original counts some of this by frames.
        let frames = dt * 60.;
        let (goal, pull) =
            if m.punching { ([24. * dir, -16.], 10.) } else { (JELLY_REST[n], 5.) };
        for (one, goal) in self.at.iter_mut().zip(goal) {
            *one -= (*one - goal) * (pull * dt).min(1.);
        }
        if m.punching {
            turn(&mut self.angle, -dir * [45., 135., 90.][n], 25. * frames);
            return;
        }
        let moves = m.velocity[0] != 0.;
        turn(&mut self.angle, if moves { 15. * dir } else { 0. }, (15. + 5. * n as f32 * dt) * frames);
        if moves {
            self.sway = (self.sway - 0.25 * dir * frames).clamp(-6., 6.);
        } else {
            toward(&mut self.sway, 0., 0.25 * frames);
        }
    }
}

/// `PetalsOfPurityRenderObject::State::UpdateStates`: five petals breathe out and in, close for a
/// punch and turn while their wearer is in the air.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Bloom {
    #[default]
    Opens,
    Closes,
    Punch,
    Turns,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Petals {
    bloom: Bloom,
    /// From closed to open.
    open: f32,
    /// The clock of the glow, which a punch leaves at its brightest.
    glow: f32,
    turned: f32,
}
impl Petals {
    fn step(&mut self, m: Motion, dt: f32) {
        let ms = dt * 1000.;
        self.glow = (self.glow + ms) % 2000.;
        self.bloom = match self.bloom {
            _ if !m.on_ground => Bloom::Turns,
            _ if m.punching => Bloom::Punch,
            Bloom::Punch => {
                self.glow = 1000.;
                Bloom::Opens
            }
            Bloom::Turns => Bloom::Closes,
            same => same,
        };
        match self.bloom {
            Bloom::Turns => {
                self.open = 1.;
                self.turned = (self.turned + 320. * dt) % 360.;
            }
            Bloom::Punch => self.open = (self.open - ms / 100.).max(0.),
            Bloom::Opens => {
                self.open += ms / 1500.;
                if self.open >= 1. {
                    self.bloom = Bloom::Closes;
                }
            }
            Bloom::Closes => {
                self.open -= ms / 1500.;
                if self.open <= 0. {
                    self.bloom = Bloom::Opens;
                }
            }
        }
    }
    /// The petals' places from the middle of the feet, their turns and whether they are the lower
    /// kind, whose picture is another one.
    fn places(&self) -> [([f32; 2], f32, bool); 5] {
        const REST: [([f32; 2], [f32; 2], f32); 5] = [
            ([0., -15.], [0., -24.], 0.),
            ([-19., -4.], [-25., -10.], 315.),
            ([19., -4.], [25., -10.], 45.),
            ([-16., 22.], [-24., 26.], 225.),
            ([16., 22.], [24., 26.], 135.),
        ];
        const AROUND: [[f32; 2]; 5] = [[0., -30.], [-28., -8.], [28., -8.], [-26., 30.], [26., 30.]];
        std::array::from_fn(|n| {
            let (near, far, angle) = REST[n];
            if self.bloom != Bloom::Turns {
                let at = [0, 1].map(|i| near[i] + (far[i] - near[i]) * self.open);
                return ([at[0], at[1] - 26.], angle, n > 2);
            }
            // They turn around a point 8 below their own middle, and point away from it.
            let [x, y] = [AROUND[n][0], AROUND[n][1] - 8.];
            let (sin, cos) = self.turned.to_radians().sin_cos();
            let [x, y] = [x * cos - y * sin, x * sin + y * cos];
            ([x, y + 8. - 26.], x.atan2(-y).to_degrees(), n > 2)
        })
    }
}

/// `WishfulWingsRenderObject::State`: a punch lights the wings up, and they stay lit for five
/// seconds. The change takes 0.8 seconds both ways.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Glory {
    #[default]
    Plain,
    Lights(f32),
    Lit(f32),
    Fades(f32),
}
impl Glory {
    fn step(&mut self, punching: bool, dt: f32) {
        let ms = dt * 1000.;
        *self = match *self {
            Self::Plain if punching => Self::Lights(0.),
            Self::Lights(t) if t + ms >= 800. => Self::Lit(0.),
            Self::Lights(t) => Self::Lights(t + ms),
            Self::Lit(t) if t + ms >= 5000. => Self::Fades(0.),
            Self::Lit(t) => Self::Lit(t + ms),
            Self::Fades(t) if t + ms >= 800. => Self::Plain,
            Self::Fades(t) => Self::Fades(t + ms),
            Self::Plain => Self::Plain,
        };
    }
}

/// What these items remember.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State {
    /// Which items this belongs to, once known: new ones start afresh.
    worn: Option<[u16; 10]>,
    /// Seconds of standing still and idle.
    calm: f32,
    /// Milliseconds since a punch began or ended, and whether it goes on.
    since: f32,
    /// Milliseconds since somebody set off or came to rest, and whether they are on their way.
    under_way: (f32, bool),
    punching: bool,
    air: f32,
    /// Milliseconds since the last landing.
    ground: f32,
    walk: f32,
    second: f32,
    /// The clock of the cape's glow; a punch leaves it at the end of the bright part.
    cape: f32,
    /// Lights from 0 to 1, named after what they belong to.
    hat: f32,
    mirror: f32,
    shoes: f32,
    spark: f32,
    hearts: f32,
    storm: f32,
    tall: f32,
    /// Milliseconds the Artist's Hair has been painting; it goes back after the punch.
    paints: f32,
    angle: f32,
    hearts_angle: f32,
    strings: f32,
    spirit: (f32, u32),
    flames: (f32, u32),
    signs: Signs,
    scarf: Scarf,
    jellies: [Jellyfish; 3],
    petals: Petals,
    glory: Glory,
    /// Milliseconds on the ground without going sideways, and without going sideways at all.
    rest: f32,
    slow: f32,
    /// The fastest the last walk was, with its direction.
    top: f32,
    sail: f32,
    /// How far the blade of the chain scarf is on its way, its turn, and where it goes.
    blade: f32,
    blade_angle: f32,
    target: [f32; 2],
    /// Milliseconds since the star aura lit up, while it is lit.
    star: Option<f32>,
}
impl Default for State {
    fn default() -> Self {
        Self {
            worn: None,
            calm: 0.,
            since: 60_000.,
            under_way: (0., false),
            punching: false,
            air: 0.,
            ground: 60_000.,
            walk: 0.,
            second: 0.,
            cape: 0.,
            hat: 0.,
            mirror: 0.,
            shoes: 0.,
            spark: 0.,
            hearts: 0.,
            storm: 0.,
            tall: 0.,
            paints: 0.,
            angle: 0.,
            hearts_angle: 0.,
            strings: 0.,
            spirit: (0., 0),
            flames: (0., 0),
            signs: Signs::default(),
            scarf: Scarf { flow: Flow::Hangs, rise: 0., long: 0.5 },
            jellies: JELLY_REST.map(|at| Jellyfish { at, sway: 0., angle: 0. }),
            petals: Petals::default(),
            glory: Glory::Plain,
            rest: 0.,
            slow: 0.,
            top: 0.,
            sail: 0.,
            blade: 0.,
            blade_angle: 0.,
            target: [0.; 2],
            star: None,
        }
    }
}

/// One frame.
pub fn update(player: &mut Player, dt: f32) {
    let worn = player.looks();
    let other = player.custom.other;
    if worn.iter().chain([&other]).all(|&id| sheets(id).is_empty()) {
        player.clothing_punches.animated = State::default();
        return;
    }
    let mut mine = [other; 10];
    mine[..worn.len()].copy_from_slice(&worn);
    let mine = mine.map(|id| if sheets(id).is_empty() { 0 } else { id });
    if player.clothing_punches.animated.worn.is_some_and(|old| old != mine) {
        player.clothing_punches.animated = State::default();
    }
    player.clothing_punches.animated.worn = Some(mine);
    let m = Motion::of(player);
    let idle = m.on_ground && m.velocity == [0.; 2] && !m.punching && player.pose.emote().is_none();
    let dances = player.pose.emote().is_some();
    let target = player.pose.interaction.as_ref().filter(|a| !a.build).map(|a| a.target);
    let twice = player.double_jumps() && !m.on_ground;
    let signs = worn.into_iter().chain([other]).find(|id| matches!(id, &SIGNS | &SIGNS_2));
    let draws = super::draws(player);
    let state = &mut player.clothing_punches.animated;
    let calm = state.calm;
    state.calm = if idle { calm + dt } else { 0. };
    // `EnableGlowAura`: with a punch or a second jump, and again while the punch goes on.
    state.star = if m.punching && !state.punching || twice && state.second == 0. {
        Some(0.)
    } else {
        state.star.map(|ms| ms + dt * 1000.).and_then(|ms| if ms < 800. { Some(ms) } else { m.punching.then_some(0.) })
    };
    state.second = if twice { state.second + dt * 1000. } else { 0. };
    state.target = target.unwrap_or(state.target);
    if let Some(id) = signs {
        (1..draws).for_each(|_| state.signs.circle(id, m.punching, dt));
        state.signs.step(id, m.punching, dt);
    }
    if dances {
        turn(&mut state.strings, 90., 300. * dt * draws as f32);
    }
    state.step(m, dt);
    (0..draws).for_each(|_| state.step_drawn(m, dt));
    if calm < 2. && state.calm >= 2. && worn.iter().any(|id| COVERED_CAPES.contains(id)) {
        player.pending_sounds.push_back("audio/wing_flap.wav".into());
    }
}

impl State {
    fn step(&mut self, m: Motion, dt: f32) {
        let ms = dt * 1000.;
        self.since = if self.punching == m.punching { self.since + ms } else { 0. };
        let moves = m.velocity != [0.; 2];
        self.under_way = (if self.under_way.1 == moves { self.under_way.0 + ms } else { 0. }, moves);
        if self.punching && !m.punching {
            self.cape = 2000.;
        }
        self.punching = m.punching;
        self.air = if m.on_ground { 0. } else { self.air + ms };
        self.ground = if m.on_ground { self.ground + ms } else { 0. };
        self.walk = if m.on_ground && m.velocity[0] != 0. { self.walk + ms } else { 0. };
        fade(&mut self.hat, m.punching, dt, dt);
        fade(&mut self.shoes, !m.on_ground || m.velocity[0] != 0., 5. * dt, 5. * dt);
        if m.punching {
            self.hearts = (self.hearts + 5. * dt).min(1.);
            self.hearts_angle = (self.hearts_angle + 250. * dt) % 360.;
        } else {
            (self.hearts, self.hearts_angle) = (0., 0.);
        }
        for (counter, calm_step, count) in [(&mut self.spirit, 100., 16), (&mut self.flames, 100., 56)] {
            if next_frame(&mut counter.0, if m.punching { 50. } else { calm_step }, dt) {
                counter.1 = (counter.1 + 1) % count;
            }
        }
        for (n, one) in self.jellies.iter_mut().enumerate() {
            one.step(n, m, dt);
        }
        self.petals.step(m, dt);
        self.glory.step(m.punching, dt);
        let x = m.velocity[0];
        if x.abs() < 0.1 {
            self.slow += ms;
        } else {
            if self.slow > 0. || self.top * x < 0. || self.top.abs() < x.abs() {
                self.top = x;
            }
            self.slow = 0.;
        }
        toward(&mut self.blade, if m.punching { 1. } else { 0. }, dt * 5.);
    }

    /// What the original counts in `Update` or in a drawing method without asking whether the
    /// frame is a new one: see `super::draws`.
    fn step_drawn(&mut self, m: Motion, dt: f32) {
        let [x, y] = m.velocity;
        self.cape += dt * 1000.;
        let way = if m.punching { 1000. } else { -1000. };
        self.paints = (self.paints + way * dt).clamp(0., 799.);
        self.angle = (self.angle + dt * if m.punching { 180. } else { 60. }) % 360.;
        if m.punching || self.since >= 112. {
            fade(&mut self.mirror, m.punching, 4. * dt, 2. * dt);
        }
        fade(&mut self.spark, m.punching, 1.5 * dt, 1.5 * dt);
        fade(&mut self.storm, m.punching, 2.5 * dt, 2.5 * dt);
        self.tall = (self.tall + dt * if m.punching { 0.625 } else { -2.5 }).clamp(0., 0.8);
        if x != 0. {
            turn(&mut self.strings, if x > 0. { 90. } else { 270. }, x.abs() * dt * 3.);
        }
        if y != 0. {
            turn(&mut self.strings, if y > 0. { 180. } else { 0. }, y.abs() * dt * 6.);
        }
        self.scarf.step(m, dt);
        self.rest = if m.on_ground && x == 0. { self.rest + dt * 1000. } else { 0. };
        let sail = match y {
            _ if m.on_ground && x != 0. => -10.,
            _ if m.on_ground || y == 0. => 0.,
            _ if y < 0. => -15.,
            _ => -20.,
        };
        turn(&mut self.sail, sail, 100. * dt);
        if self.blade > 0. {
            self.blade_angle = (self.blade_angle + 1440. * dt) % 360.;
        }
    }

    /// The frame of the three drones above 0 while and after a punch.
    fn drone(&self) -> Option<u32> {
        let third = (self.since / 100.) as u32;
        match self.punching {
            true if self.since < 301. => Some((2 + third % 3).min(4)),
            true => Some(4),
            false if self.since < 300. => Some(4 - third % 3),
            false => None,
        }
    }
}

/// `BlinkEffectLogics`: the whole wearer is white for the first 0.3 s of lit wings of glory.
pub fn blinks(player: &Player) -> bool {
    matches!(player.looks()[6], GLORY | GLORY_2)
        && !player.dead
        && player.state[0] & 1 << 16 == 0
        && !matches!(player.pose.emote(), Some(crate::emotes::Emote::Sleep))
        && matches!(player.clothing_punches.animated.glory, Glory::Lit(t) if t <= 300.)
}

/// Changes what the table has for item `id`; `out` holds only those pictures.
pub fn adjust(id: u16, list: &str, player: &Player, m: Motion, ms: u64, out: &mut Vec<Sprite<'static>>) {
    let state = &player.clothing_punches.animated;
    match (id, list) {
        (DRONES | DRONES_2, "RenderAura") => {
            let first = if id == DRONES { 0 } else { 10 };
            let light = curve(
                &[(0., 0.), (1. / 7., 0.), (2. / 7., 1.), (6. / 7., 1.), (1., 0.)],
                ms as f32,
                3500.,
            );
            for one in out {
                if one.cell[0] == first + 1 {
                    one.tint[3] = (f32::from(one.tint[3]) * light) as u8;
                } else {
                    one.cell[0] = first + state.drone().unwrap_or(0);
                }
            }
        }
        (DRAGON_CAPE, "RenderFrontpack") if m.punching => out.clear(),
        // `HeadlessHorsemanRenderObject::RenderHat`: the head lags behind who walks and swings out
        // when they stop. The table has its bobbing, which a walk ends.
        (PUMPKIN, "RenderHat") => {
            let (share, lift) = pumpkin_swing(player, m, ms);
            for one in out {
                one.alignment = 1;
                one.anchor = [one.anchor[0] + 16. * share, one.anchor[1] - 16. + lift];
                one.angle = 30. * share;
            }
        }
        // `AnimateHorseIdle`: after two seconds it shakes its head now and then.
        // Each half follows its foot.
        (ZOMBIE_HORSE, "RenderShoes") => {
            let feet = player.wardrobe.feet(player.pose.bob);
            let column = if state.slow > 2000. {
                let n = ((state.slow - 2000.) / 100.) as usize % 14;
                [2, 3, 4, 5].get(n).copied().unwrap_or(0)
            } else {
                u32::from(m.velocity[0] != 0. && feet[0] < -0.5)
            };
            for (one, foot) in out.iter_mut().zip([feet[1], feet[0]]) {
                one.cell[0] = column;
                one.anchor[1] += foot * 0.5;
            }
        }
        (WIND_SURFER, "RenderBehind") => {
            for one in out {
                one.angle = state.sail * if m.left { -1. } else { 1. };
                one.pivot = [0., -16.];
            }
        }
        // The flames start with two cells of their own.
        // `GoAnywhereSurfboardRenderObject::RenderBehind`: after landing the wave rises first.
        (SURFBOARD, "RenderBehind") if state.ground < 225. => {
            out.iter_mut().for_each(|one| one.cell = [(state.ground / 225.).round() as u32, 0]);
        }
        (STAR_AURA, "RenderAura") => {
            let n = (state.air / 80.) as u32;
            let column = if n < 2 { 10 + n } else { 12 + (n - 2) % 3 };
            out.iter_mut().filter(|one| one.cell[0] >= 10).for_each(|one| one.cell[0] = column);
            // While it is lit it stands still under its white picture.
            if let (Some(ms), Some(star)) = (state.star, out.iter().position(|one| one.cell[0] < 8)) {
                out[star].cell[0] = 0;
                let mut white = out[star].clone();
                white.cell[0] = 8;
                let alpha = f32::from(white.tint[3]) * ((ms / 1000. * std::f32::consts::TAU).sin() * 0.5 + 0.5);
                white.tint[3] = alpha as u8;
                out.insert(star + 1, white);
            }
        }
        // The blade is thrown, and its chain is gone until it is back.
        (CHAIN_SCARF | CHAIN_SCARF_2, "RenderBehind" | "RenderInFront") if state.blade > 0. => out.clear(),
        // `m_idleHatTimer`: it looks around after three seconds of rest.
        (ARTISTS_HAIR, "RenderHair") => {
            out.iter_mut().for_each(|one| one.cell[0] = 4 + (state.paints / 200.) as u32);
        }
        (FLOATIE_CROWN, "RenderHat") if !m.punching && state.calm < 3. => {
            out.iter_mut().for_each(|one| one.cell = [11, 20]);
        }
        // After two seconds of rest the cape closes around its wearer.
        (_, "RenderBackpack") if COVERED_CAPES.contains(&id) && state.calm >= 2. => {
            out.iter_mut().for_each(|one| one.cell[0] = 6);
        }
        (_, "RenderFrontpack") if COVERED_CAPES.contains(&id) && state.calm >= 2. => {
            if let Some(mut one) = out.last().copied() {
                one.cell[0] = if state.calm < 2.2 { 4 } else { 5 };
                out.push(one);
            }
        }
        (INFESTED_HAIR, "RenderHair") if m.velocity != [0.; 2] && state.strings > 0. => {
            out.retain(|one| one.asset == COSMETICS1);
        }
        (SOUND_HELM | SOUND_HELM_2, "RenderAura") if m.punching => {
            let high =
                curve(&[(0., 1.), (0.25, 1.), (0.5, 1.), (0.75, 1.5), (1., 1.)], ms as f32, 400.);
            out.iter_mut().for_each(|one| one.scale[1] = high);
        }
        (SOUND_HELM | SOUND_HELM_2, "RenderAura") if state.second > 0. => {
            let corners = [(0., 1.), (0.1, 1.), (0.2, 2.), (0.8, 2.), (0.9, 1.), (1., 1.)];
            let size = curve(&corners, state.second.min(499.), 500.);
            out.iter_mut().for_each(|one| {
                // They grow around their middle.
                if one.alignment == 2 {
                    (one.alignment, one.anchor[1]) = (1, one.anchor[1] - 32.);
                }
                one.scale = [size; 2];
            });
        }
        _ => {}
    }
}

/// What item `id` draws during `list` on top of its table rows.
pub fn draw(id: u16, list: &str, player: &Player, m: Motion, fig: Figure, out: &mut Vec<Sprite<'static>>) {
    if sheets(id).is_empty() {
        return;
    }
    let state = &player.clothing_punches.animated;
    let (ms, time) = (fig.ms, fig.ms as f32);
    let bright = |period: f32| curve(BRIGHT, time, period);
    let mut pen = Pen { fig, left: m.left, out };
    match (id, list) {
        (DRAGON_CAPE, "RenderFrontpack") => {
            let light = if m.punching { 1. } else { curve(BRIGHT, state.cape, 2500.) };
            pen.put(LARGE3, 64, [5, 6], [0.; 2], light);
        }
        (OUROBOROS, "RenderAura") if player.pose.state != AnimationState::Dead => {
            let size = curve(&[(0., 1.), (0.5, 0.8), (1., 1.)], time, 4800.);
            let light = curve(&[(0., 0.7), (0.5, 0.3), (1., 0.7)], time, 4800.);
            pen.round(LARGE3, 64, [0, 2], -20., size, state.angle, if m.punching { 0.8 } else { light });
            if !fig.shadow {
                let start = pen.out.len();
                pen.round(LARGE3, 64, [0, 3], -20., size, state.angle, 1.);
                pen.out[start..].iter_mut().for_each(|one| one.additive = true);
            }
        }
        (SCARF, "RenderChestBackItem" | "RenderChestItem") => {
            let Scarf { flow, rise, long } = state.scarf;
            let step = (ms / 100 % 7) as u32;
            let blown = |pen: &mut Pen, alpha: f32| {
                if let Some(one) = pen.put(PARTICLES9, 32, [step, 1], [-7. - 16. * long, 0.], alpha) {
                    one.scale[0] = long;
                }
            };
            match flow {
                Flow::Hangs => drop(pen.put(PARTICLES9, 32, [step, 0], [-16., 0.], 1.)),
                Flow::Rises | Flow::Sinks => {
                    pen.put(PARTICLES9, 32, [(7 + (rise * 3.9) as u32).min(9), 1], [-16., 0.], 1.);
                    if rise > 0.5 {
                        blown(&mut pen, 2. * (rise - 0.5));
                    }
                }
                Flow::Blows | Flow::Shrinks => blown(&mut pen, 1.),
                Flow::Air => {
                    let row = u32::from(m.velocity[1] <= 0.);
                    pen.put(PARTICLES9, 32, [10, row], [-26., 0.], 1.);
                }
            }
            pen.put(COSMETICS2, 32, [1, 5], [0.; 2], 1.);
        }
        (HOVER_CLOAK, "RenderBackpack") => {
            let by = m.velocity.map(|v| (v * -0.3).clamp(-36., 36.).floor());
            hover_cloak(&mut pen, [(ms / 200 % 4) as u32, 7], by, state.rest);
        }
        (HOVER_CLOAK, "RenderFrontpack") if m.velocity == [0.; 2] => {
            hover_cloak(&mut pen, [4, 7], [0.; 2], state.rest);
        }
        (JELLYFISH, "RenderInFront") if !m.ghost && !crate::furniture::sleeping_on_bed(player) => {
            let left = std::mem::replace(&mut pen.left, false);
            let column = 10 + (ms / if m.punching { 100 } else { 200 } % 8) as u32;
            for Jellyfish { at: [x, y], sway, angle } in state.jellies {
                if let Some(one) = pen.put(PARTICLES10, 32, [column, 17], [x + sway, y], 1.) {
                    (one.scale, one.angle, one.flipped) = ([0.8; 2], angle, left);
                }
            }
        }
        (PETALS | PETALS_2, "RenderAura") if !m.ghost && !m.hidden => {
            let light = match state.petals.bloom {
                Bloom::Punch => 1.,
                _ => 1. - (state.petals.glow / 1000. - 1.).abs(),
            };
            // `PetalsOfPurityRenderObject::RenderAura`: higher on the bumble bot.
            let looks = player.looks();
            let bot = looks[3] == 7384 && looks[2] != 3464 && looks[1] != 10048 && !player.extra.seat.sitting;
            let lift = if bot { -6. } else { 0. };
            for ([x, y], angle, low) in state.petals.places() {
                let y = y + lift;
                let row = u32::from(id == PETALS_2) + if low { 3 } else { 1 };
                for (column, light) in [(15, 1.), (16, light)] {
                    let before = pen.out.len();
                    pen.round(PARTICLES11, 32, [column, row], y, 0.8, angle, light);
                    pen.out[before..].iter_mut().for_each(|one| one.anchor[0] += x);
                }
            }
        }
        (GLORY | GLORY_2, "RenderBackpack") => {
            let row = if id == GLORY { 0 } else { 2 };
            let cell = match state.glory {
                Glory::Lights(t) => [8 + ((t / 100.) as u32).min(7), row + 1],
                Glory::Fades(t) => [15 - ((t / 100.) as u32).min(7), row + 1],
                Glory::Lit(_) if !m.on_ground => [15 - player.effects.wing_frame() as u32, row],
                Glory::Plain if !m.on_ground => [11 - player.effects.wing_frame() as u32, row],
                Glory::Lit(_) => [(ms / 100 % 8) as u32, row + 1],
                Glory::Plain => [(ms / 100 % 8) as u32, row],
            };
            pen.left = false;
            for (x, flipped) in [(-32., false), (32., true)] {
                if let Some(wing) = pen.put(LARGE9, 64, cell, [x, 16.], 1.) {
                    wing.flipped = flipped;
                }
            }
        }
        (GLOWING_HAT, "RenderHat") => drop(pen.put(LARGE4, 64, [14, 8], [0.; 2], state.hat)),
        (STAGE, "RenderShoes") => {
            let light = curve(&[(0., 0.), (0.25, 0.), (0.5, 1.), (0.75, 1.), (1., 0.)], time, 2000.);
            pen.put(LARGE4, 64, [15, 7], [0., 10.], light);
        }
        (BUTTERFLY_WINGS | BUTTERFLY_WINGS_2, "RenderBackpack") if m.on_ground => {
            let (sheet, cell) = if id == BUTTERFLY_WINGS { (LARGE4, [1, 12]) } else { (LARGE9, [7, 13]) };
            let light = curve(&[(0., 1.), (0.25, 1.), (0.5, 0.), (0.75, 0.), (1., 1.)], time, 4000.);
            pen.left = false;
            for (n, light) in [(0, light), (1, 1. - light)] {
                for (x, flipped) in [(-32., false), (32., true)] {
                    if let Some(wing) = pen.put(sheet, 64, [cell[0] + n, cell[1]], [x, 1.], light) {
                        wing.flipped = flipped;
                    }
                }
            }
        }
        (GUARDIAN_ARM, "RenderBehind") => {
            let n = ((state.since / 100.) as u32).min(3);
            pen.put(LARGE5, 64, [8 + if m.punching { n } else { 3 - n }, 4], [0.; 2], 1.);
        }
        (HOVER_SHOES, "RenderShoes") => {
            for (x, row) in [(-16., 0), (16., 1)] {
                pen.put(FEET16, 32, [29, row], [x, 5.], state.shoes);
            }
        }
        (CYLINDER, "RenderInFront") => {
            pen.left = false;
            pen.put(LARGE5, 64, [(2 + state.flames.1) % 7, 13], [0., 16.], 1.);
        }
        (FLAMING_HAT, "RenderHat") => {
            let row = if m.punching { 8 } else { 0 };
            pen.put(LARGE8, 64, [row + state.flames.1 % 8, 12], [0.; 2], 1.);
        }
        (PIRATE_HEAD, "RenderFaceItem") => {
            let light = curve(&[(0., 0.), (0.2, 0.), (0.5, 1.), (0.8, 1.), (1., 0.)], time, 4000.);
            pen.put(PARTICLES9, 32, [19, 24], [0., -16.], light);
        }
        (RABBIT | DRAGON | LION, "RenderChestItem") => {
            let column = [27, 31, 29][zodiac(id)];
            pen.put(COSMETICS2, 32, [column, 22], [0.; 2], bright(5000.));
        }
        (RABBIT | DRAGON | LION, "RenderAura") if visible(player, m) => {
            pen.put(LARGE6, 64, [(ms / 200 % 16) as u32, [11, 15, 13][zodiac(id)]], [0., 7.], 1.);
        }
        (RABBIT | DRAGON | LION, "RenderInFront") if visible(player, m) => {
            pen.left = false;
            pen.put(LARGE6, 64, [state.spirit.1, [10, 14, 12][zodiac(id)]], [0., 8.], 1.);
        }
        (SIGNS | SIGNS_2, "RenderInFront") if !fig.shadow => {
            let (_, rest, _, count) = places(id);
            let row = if id == SIGNS { 2 } else { 0 };
            let left = std::mem::replace(&mut pen.left, false);
            for (n, [x, y]) in state.signs.at.unwrap_or(rest).into_iter().take(count).enumerate() {
                if let Some(one) = pen.put(PARTICLES10, 32, [n as u32, row], [x, y + 16.], 1.) {
                    // They ignore the tint of a ghost, like the original.
                    (one.flipped, one.tint) = (left, [255; 4]);
                }
            }
        }
        (HALO | HALO_2, "RenderAura") if !fig.shadow => halo(&mut pen, id, m),
        (TORNADO | TORNADO_2, "RenderBehind" | "RenderInFront") => {
            let turn = time % 1000. / 1000. * std::f32::consts::TAU;
            let first = if id == TORNADO { 0 } else { 8 };
            for (way, ahead) in [(1., 0), (-1., 2)] {
                if (turn.cos() * way <= 0.) != (list == "RenderInFront") {
                    continue;
                }
                let cell = [first + ((ms / 100 + ahead) & 7) as u32, 10];
                pen.left = false;
                if let Some(one) = pen.put(LARGE7, 64, cell, [20. * turn.sin() * way, 0.], state.storm) {
                    one.scale = [0.8, state.tall];
                }
            }
        }
        // It falls back within 0.3 s of setting off and comes up again at rest.
        (HARVEST_HOOD, "RenderHat") if !m.ghost => {
            let (ms, moves) = state.under_way;
            let n = (ms / 99.).min(2.) as u32;
            pen.put(COSMETICS2, 32, [if moves { 15 + n } else { 17 - n }, 7], [0., -12.], 1.);
        }
        (SNOWBOARD, "RenderInFront") if !fig.shadow && m.on_ground => {
            let shift = (state.walk * 0.02).min(8.) * if m.left { 1. } else { -1. };
            let n = (state.walk / 150.) as u32;
            let left = std::mem::replace(&mut pen.left, false);
            for (x, ahead) in [(-8., 0), (8., 1)] {
                // The snow lies on the ground; the board carries its rider above it.
                let at = [x + shift, -crate::avatar_render::body_lift_at(player, ms)];
                if let Some(one) = pen.put(PARTICLES9, 32, [22 + (n + ahead) % 3, 27], at, 1.) {
                    one.flipped = left;
                }
            }
        }
        // And a jump leaves it behind.
        (SURFBOARD, "RenderBehind") if !m.on_ground && state.air < 225. && !fig.shadow && visible(player, m) => {
            pen.put(SURF, 64, [1 - (state.air / 225.).round() as u32, 0], [0.; 2], 1.);
        }
        (JETPACK, "RenderBackpack") if !m.on_ground => {
            pen.left = false;
            pen.put(LARGE8, 64, [((state.air / 25.) as u32).min(6), 7], [0., 16.], 1.);
        }
        (CHAIN_SCARF | CHAIN_SCARF_2, "RenderInFront") if state.blade > 0. && !fig.shadow => {
            let body = Body::of(player);
            let goal = [state.target[0] - body.middle, state.target[1] - body.bottom];
            pen.left = false;
            let at = [goal[0] * state.blade, -32. + (goal[1] + 32.) * state.blade];
            let row = if id == CHAIN_SCARF { 8 } else { 10 };
            pen.round(LARGE8, 64, [15, row], at[1], 1., state.blade_angle, 1.);
            if let Some(one) = pen.out.last_mut() {
                one.anchor[0] += at[0];
            }
        }
        (MIRROR, "RenderInFront") => {
            pen.round(LARGE9, 64, [14, 4], -19.2, 0.6, 0., state.mirror);
        }
        (SPARK, "RenderBehind" | "RenderInFront") if visible(player, m) => {
            let x = if list == "RenderBehind" { 11. } else { -11. };
            pen.put(PARTICLES11, 32, [9 + (ms / 200 % 6) as u32, 0], [x, 0.], state.spark);
        }
        (SOUND_HELM | SOUND_HELM_2, "RenderHat") => {
            let column = if id == SOUND_HELM { 19 } else { 21 };
            pen.put(COSMETICS3, 32, [column, 4], [0., -16.], bright(2500.));
        }
        (DIAMOND_CROWN, "RenderHat") => {
            pen.put(COSMETICS3, 32, [16, 7], [0., -16.], bright(5000.));
        }
        (DIAMOND_CROWN, "RenderAura") => {
            for n in [0, 7, 1, 6, 2, 5, 3, 4] {
                let angle = state.hearts_angle + 45. * n as f32;
                let (sin, cos) = angle.to_radians().sin_cos();
                let cell = [8 + (ms / 200 % 8) as u32, 5];
                pen.round(PARTICLES11, 32, cell, -19.2 - 37.9 * cos, 0.5, angle + 1.5, state.hearts);
                if let Some(one) = pen.out.last_mut().filter(|_| state.hearts > 0.) {
                    one.anchor[0] += 1. + 37.9 * sin;
                }
            }
        }
        (MANTLE, "RenderChestBackItem" | "RenderChestItem") => {
            let (column, x) = if list == "RenderChestItem" { (9, 1.) } else { (10, 0.) };
            pen.put(LARGE12, 64, [column, 1], [x, 0.], if m.punching { 1. } else { bright(5000.) });
        }
        // The strings that hang from the hair stream behind its wearer.
        (INFESTED_HAIR, "RenderBehind") if m.velocity != [0.; 2] && state.strings > 0. && !fig.shadow => {
            for x in [-14.1, 14.1] {
                pen.left = false;
                if let Some(one) = pen.put(PARTICLES6, 32, [2, 1], [x, -19.], 225. / 255.) {
                    (one.alignment, one.angle) = (5, state.strings);
                }
            }
        }
        _ => {}
    }
}

/// `WeirdRenderObject`: the cloak is left behind by who moves, and flares up when they stop.
fn hover_cloak(pen: &mut Pen, cell: [u32; 2], by: [f32; 2], rest: f32) {
    let flare = if rest > 0. && rest < 1999. && !pen.fig.shadow {
        (rest / 2000. * std::f32::consts::PI).sin()
    } else {
        0.
    };
    let mut glow = |pen: &mut Pen| {
        for n in 0..8 {
            let (sin, cos) = (45. * n as f32).to_radians().sin_cos();
            if let Some(one) = pen.put(BACK2, 32, cell, [0.; 2], flare * 127. / 255.) {
                one.anchor[0] += by[0] + cos - sin;
                one.anchor[1] += by[1] + cos + sin;
                one.scale = [1. + flare * 0.0625; 2];
                (0..3).for_each(|i| one.tint[i] /= 2);
                one.additive = true;
            }
        }
    };
    glow(pen);
    if let Some(one) = pen.put(BACK2, 32, cell, [0.; 2], 1.) {
        one.anchor = [one.anchor[0] + by[0], one.anchor[1] + by[1]];
    }
    glow(pen);
}

fn zodiac(id: u16) -> usize {
    [RABBIT, DRAGON, LION].iter().position(|one| *one == id).unwrap_or(0)
}
/// Some classes draw nothing around the hidden, ghosts and who wears the Stealth Device.
fn pumpkin_swing(player: &Player, m: Motion, ms: u64) -> (f32, f32) {
    let state = &player.clothing_punches.animated;
    let wave = |period: f32, t: f32| (t / period * std::f32::consts::TAU).sin();
    let side = if m.left { 1. } else { -1. };
    let most = player.pace()[0].max(1.);
    if state.slow > 0. {
        let (top, t) = (state.top.abs() / most, state.slow);
        let fades = 1. - t / (top * 800.).max(1.);
        (if fades > 0. { wave(533., t) * fades * -side * top } else { 0. }, 0.)
    } else {
        let slow = 1. - (m.velocity[0].abs() / most).min(1.);
        ((1. - slow * slow) * side, 1. - wave(1000., (ms % 1000) as f32))
    }
}
/// The bottom of the floating head of 10166, from the feet, and its turn.
pub fn pumpkin(player: &Player) -> ([f32; 2], f32) {
    if player.looks()[0] != PUMPKIN {
        return Default::default();
    }
    let ms = player.pose.clock;
    let (m, idle) = (Motion::of(player), player.clothing_punches.animated.slow > 0.);
    let bob = if idle { ((ms % 1000) as f32 / 1000. * std::f32::consts::TAU).sin() - 1. } else { 0. };
    let share = pumpkin_swing(player, m, ms).0;
    ([16. * share, -16. + bob + crate::avatar_render::body_lift_at(player, ms)], 30. * share)
}
fn visible(player: &Player, m: Motion) -> bool {
    !m.hidden && !m.ghost && player.pose.state != AnimationState::Dead && player.looks()[1] != crate::clothing::shots::STEALTH_DEVICE
}

/// Three rings, the inner one first to move and the outer one last.
fn halo(pen: &mut Pen, id: u16, m: Motion) {
    let time = pen.fig.ms as f32;
    let column = if id == HALO { 0 } else { 6 - (pen.fig.ms / 100 % 6) as u32 };
    let moves = m.velocity != [0.; 2];
    let trail = m.velocity.map(|v| if v == 0. { 0. } else { -v.signum() });
    for (row, far) in [(3, 5.), (2, 2.5), (1, 0.)] {
        // Inner, middle, outer: 0, 1, 2.
        let n = (row - 1) as f32;
        let (mut angle, mut size) = (0., 1.);
        if m.punching {
            let at = n * 0.2;
            size = curve(&[(at, 1.), (at + 0.2, 0.5), (at + 0.4, 1.5), (at + 0.6, 1.)], time, 350.);
        } else if moves {
            let at = n * 0.125;
            angle = curve(&[(at, 0.), (at + 0.25, 360.), (0.75 - at, 360.), (1. - at, 0.)], time, 4000.);
        } else {
            let at = n * 0.05;
            angle = curve(&[(at, 0.), (at + 0.1, 360.), (0.6 - at, 360.), (0.7 - at, 0.)], time, 10_000.);
        }
        pen.round(LARGE7, 64, [column, row], -36., size, angle, 1.);
        if let Some(one) = pen.out.last_mut() {
            one.additive = true;
            if moves {
                one.anchor[0] += far * trail[0];
                one.anchor[1] += far * trail[1];
            }
        }
    }
}

#[cfg(test)]
#[path = "animated_tests.rs"]
mod tests;
