//! Pets whose AvatarRenderObject keeps a state of its own: followers with their own trail of
//! steps, balloons on strings, pets with animation states, and pets that come in pairs.
//!
//! Cells, times, offsets and follow settings were recorded by running the 5.63 code of each item
//! (constructor, `Init`, `Update`, `UpdatePet`, `RenderPet`) on made-up avatars; the order of the
//! conditions, the flights and what the twin hat adds come from the 5.43 bodies. The ravens, the
//! owls and the scepter's guards were not run: their rules are 5.43, and the constants of the
//! owls' RenderPet 1401959e0 were compared with 5.63.
use super::{Look, Owner, Pet, Step, distance, objects::Cells, toward};

const KOALA: u16 = 10288;
const CARE_PEAR: u16 = 10778;
const WALKERS: [u16; 3] = [7142, 8360, 8374];
const UFO: u16 = 10686;
const BLIMP: u16 = 10998;
const SUPGON: u16 = 7748;
const EMERGON: u16 = 7754;
const BEAR: u16 = 13118;
const BLOOD_DRAGON: u16 = 11562;
const WOLVES: [u16; 2] = [11704, 11706];
const THIEF_MASK: u16 = 13116;
const PROMETHEUS: u16 = 13686;
const MINOKAWA: u16 = 12640;
const LEGENDARY_OWL: u16 = 11142;
const FIREBALL: u16 = 12180;
const CLOUD: u16 = 12350;
const TURKEY: u16 = 11354;
const MECHS: [u16; 2] = [14240, 14960];
const ENFIELD: u16 = 14266;
const BULLFROG: u16 = 14292;
const DANCER: u16 = 14342;
const RAVENS: u16 = 7648;
const OWLS: u16 = 12304;
const GUARDS: u16 = 6756;
pub(super) const ALL: [u16; 28] = [
    KOALA,
    CARE_PEAR,
    WALKERS[0],
    WALKERS[1],
    WALKERS[2],
    UFO,
    BLIMP,
    SUPGON,
    EMERGON,
    BEAR,
    BLOOD_DRAGON,
    WOLVES[0],
    WOLVES[1],
    THIEF_MASK,
    PROMETHEUS,
    MINOKAWA,
    LEGENDARY_OWL,
    FIREBALL,
    CLOUD,
    TURKEY,
    MECHS[0],
    MECHS[1],
    ENFIELD,
    BULLFROG,
    DANCER,
    RAVENS,
    OWLS,
    GUARDS,
];
/// Shoes that turn their wearer into a robot.
const ROBOT_SHOES: u16 = 7384;
/// PUNCH_TYPE_TMNT_TURTLE_BLIMP and PUNCH_TYPE_AVRO_DEFINED_BACKPACK.
const BLIMP_PUNCH: u8 = 206;
const BACKPACK_PUNCH: u8 = 246;
/// The seat and the shirt that hide the ravens and the owls.
const HIDING_SEAT: u16 = 0x644;
const HIDING_SHIRT: u16 = 0x2740;

const PLAYER_PET: &str = "game/player_pet.rttex";
const PAGE1: &str = "game/tf_page1.rttex";
const PARTICLES9: &str = "game/particles9.rttex";
const LARGE6: &str = "game/particles_large6.rttex";
const LARGE7: &str = "game/particles_large7.rttex";
const LARGE8: &str = "game/particles_large8.rttex";

pub(super) fn knows(item: u16) -> bool {
    ALL.contains(&item)
}
/// The sheet of a pet whose item does not name it.
pub(super) fn sheet(item: u16) -> Option<&'static str> {
    Some(match item {
        BEAR => PLAYER_PET,
        BLOOD_DRAGON | 11704 | 11706 => PAGE1,
        THIEF_MASK => LARGE8,
        PROMETHEUS => PLAYER_PET,
        MINOKAWA => LARGE7,
        LEGENDARY_OWL => "game/ld_lolw.rttex",
        FIREBALL | TURKEY | BLIMP => PARTICLES9,
        CLOUD => LARGE6,
        _ => return None,
    })
}

/// A cell to draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Cell {
    /// `None` is the sheet the item names.
    pub file: Option<&'static str>,
    pub size: f32,
    pub cell: [i32; 2],
    pub at: [f32; 2],
    /// `at` is the centre, not the bottom centre.
    pub centred: bool,
    pub left: bool,
    pub angle: f32,
    pub alpha: f32,
    pub additive: bool,
}
pub(super) enum Drawn {
    Cell(Cell),
    String([f32; 2], [f32; 2]),
    /// The ordinary pet renderer, `frame` cells on.
    Pet(Look),
    /// The owner once more, over what is behind them.
    Owner,
}

/// FollowPlayerBehaviour (5.63 140440370): a trail of its own.
struct Trail {
    offset: [f32; 2],
    speed: [f32; 2],
    far: f32,
    steps: usize,
    /// How much of the oldest step, against the newest, it heads for.
    ease: [f32; 2],
    /// From its centre down to the place its other parts take for the pet's feet.
    feet: f32,
}
fn trail(item: u16) -> Option<Trail> {
    let slow = Trail { offset: [-36., -32.], speed: [350., 340.], far: 320., steps: 20, ease: [1.; 2], feet: 32. };
    Some(match item {
        BLOOD_DRAGON | 11704 | 11706 => slow,
        THIEF_MASK | PROMETHEUS => {
            Trail { offset: [-28., -56.], speed: [350., 300.], far: 250., feet: 16., ..slow }
        }
        MINOKAWA => Trail { offset: [-36., -72.], speed: [350., 40.], far: 250., steps: 12, ease: [1., 0.], ..slow },
        // `State`, 5.63 1401baaf1.
        LEGENDARY_OWL => {
            let ease = [1., 0.];
            Trail { offset: [-36., -72.], speed: [350., 40.], far: 250., steps: 12, ease, feet: 16. }
        }
        FIREBALL => Trail { offset: [35., -7.], speed: [450., 360.], steps: 10, ease: [0.15, 0.3], ..slow },
        _ => return None,
    })
}

/// What such a pet remembers.
#[derive(Clone, Debug, Default)]
pub(super) struct Own {
    /// Where the follower is, or the second pet of a pair.
    at: [f32; 2],
    placed: bool,
    steps: Vec<Step>,
    warm: usize,
    forced: f32,
    forced_left: bool,
    pub(super) state: State,
    /// Seconds in this state.
    since: f32,
    /// Seconds of flight left.
    flight: f32,
    sway: Sway,
    angle: f32,
    climbing: bool,
    /// Seconds the koala still rides on its owner.
    ride: f32,
    /// Where the bear was when the punch began.
    from: Option<[f32; 2]>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum State {
    #[default]
    Rest,
    Walk,
    Jump,
    Fall,
    Dance,
    Punch,
    TakeOff,
    Fly,
    Land,
    FlyPunch,
}
/// The swing of a balloon to either side.
#[derive(Clone, Copy, Debug, Default)]
struct Sway {
    offset: f32,
    target: f32,
    state: u8,
}
impl Sway {
    /// BalloonStateMachine(8, 8, 12, 72, 15).
    fn cloud(&mut self, owner: &Owner, dt: f32) {
        const IDLE: f32 = 8.;
        const WALK: f32 = 12.;
        if self.target == 0. {
            self.target = -IDLE;
        }
        let speed = owner.speed[0];
        let down = self.target < 0.;
        match self.state {
            0 if speed != 0. => self.state = 1,
            1 if speed == 0. => {
                self.state = 2;
                self.target = if down { IDLE } else { -IDLE };
            }
            2 if if down { self.offset <= -IDLE } else { self.offset >= IDLE } => self.state = 0,
            _ => {}
        }
        let rate: f32 = match self.state {
            0 => {
                if self.offset.abs() >= IDLE {
                    self.target = -self.target;
                }
                self.offset = self.offset.clamp(-IDLE, IDLE);
                8.
            }
            1 => {
                self.target = if speed < 0. { -WALK } else { WALK };
                self.offset = self.offset.clamp(-WALK, WALK);
                72.
            }
            _ => 72. / 1.25,
        };
        self.offset += rate.copysign(self.target) * dt;
    }
    /// TurkeyFloatRenderObject::UpdateAirBalloon, by the speed of the pet.
    fn turkey(&mut self, speed: f32, dt: f32) {
        let mut rate = 0.5;
        if speed == 0. {
            if self.offset <= -12. {
                self.target = 12.;
                self.state = match self.state {
                    1 => 2,
                    3 => 0,
                    state => state,
                };
            } else if self.offset >= 12. {
                self.target = -12.;
                self.state = match self.state {
                    1 => 3,
                    2 => 0,
                    state => state,
                };
            } else if self.target == 0. {
                self.target = 12.;
            }
        } else {
            self.target = if speed < 0. { -16. } else { 16. };
            if self.offset * speed.signum() >= 16. {
                self.offset = self.target;
            }
            self.state = 1;
            rate = 3.;
        }
        if self.state > 1 {
            rate = 2.5;
        }
        self.offset += self.target * 2. * dt * rate;
    }
}

/// Seconds to cells: how the pets with a state machine are animated.
fn cells(item: u16, state: State) -> Cells {
    use State::*;
    match (item, state) {
        (ENFIELD, Punch) => Cells(15, &[0, 1, 2, 3, 4, 5, 6, 7], 100),
        (ENFIELD, Fly) => Cells(14, &[8, 9, 10, 11, 12, 13, 14, 15], 100),
        (ENFIELD, _) => Cells(14, &[0, 1, 2, 3, 4, 5, 6, 7], 100),
        (BULLFROG, Punch) => Cells(1, &[3, 4, 5, 6], 100),
        (BULLFROG, Jump) => Cells(0, &[8], 100),
        (BULLFROG, Fall) => Cells(1, &[0, 1], 100),
        (BULLFROG, Walk) => Cells(0, &[4, 5, 6, 7], 100),
        (BULLFROG, _) => Cells(0, &[0, 1, 2, 3], 200),
        (DANCER, Punch) => Cells(23, &[23, 24], 100),
        (DANCER, Dance) => Cells(23, &[13, 14, 15, 16, 17, 18, 19, 20, 21, 22], 100),
        (DANCER, Jump) => Cells(23, &[11], 100),
        (DANCER, Fall) => Cells(23, &[12], 100),
        (DANCER, Walk) => Cells(23, &[8, 9, 10], 100),
        (DANCER, _) => Cells(23, &[0, 1, 2, 3, 4, 5, 6, 7], 100),
        (_, Walk) => Cells(0, &[3, 4, 5], 200),
        (_, TakeOff) => Cells(0, &[6], 200),
        (_, Fly) => Cells(1, &[1, 2, 3], 200),
        (_, Land) => Cells(0, &[7], 200),
        (_, Punch) => Cells(0, &[100, 0], 100),
        (_, FlyPunch) => Cells(1, &[4, 1], 100),
        _ => Cells(0, &[0, 1, 2], 200),
    }
}
/// The mech's next state. Once it punches while walking it goes on until it stands still.
fn mech(state: State, punching: bool, walking: bool, flight: f32) -> State {
    use State::*;
    let (flying, rising, landing) = (flight > 0., flight > 1.9, flight > 0. && flight <= 0.2);
    match state {
        Punch if flying => FlyPunch,
        Punch if !punching && !walking => Rest,
        Punch => Punch,
        TakeOff if !rising => Fly,
        TakeOff => TakeOff,
        Fly | FlyPunch if !flying => Rest,
        FlyPunch if punching => FlyPunch,
        FlyPunch => Fly,
        Fly if landing => Land,
        Fly if punching => FlyPunch,
        Fly => Fly,
        Land if flying => Land,
        _ if flying => TakeOff,
        _ if punching => Punch,
        _ if walking => Walk,
        _ => Rest,
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// How bright the blimp's lights are: a curve through (0.5, 0), (1, 1), (2, 1) and (2.5, 0).
fn lights(clock: f32) -> f32 {
    match clock % 2.5 {
        t if t < 0.5 => 0.,
        t if t < 1. => (t - 0.5) * 2.,
        t if t < 2. => 1.,
        t => (2.5 - t) * 2.,
    }
}

impl Pet {
    /// Where the storm cloud over its owner floats, and the twin hat's second one.
    pub(crate) fn clouds(&self, feet: [f32; 2], dir: f32) -> impl Iterator<Item = [f32; 2]> {
        let at = [feet[0] - self.own.sway.offset, feet[1] - 48.];
        std::iter::once(at).chain(self.twin.map(|_| [at[0] - 34. * dir, at[1]]))
    }
    /// Where the follower of a Minokawa or a fire ball is, and whether it looks left.
    pub(crate) fn follower_at(&self) -> [f32; 2] {
        self.own.at
    }
    pub(crate) fn follower_left(&self) -> bool {
        self.own.steps.first().is_some_and(|step| step.left)
    }
    /// Where the mech fires from.
    pub(crate) fn muzzle(&self, dir: f32) -> [f32; 2] {
        [self.pos[0] - 2. * dir, self.pos[1] - if self.own.flight > 0. { 12. } else { 19.5 }]
    }
    /// The Enfield is off the ground.
    pub(crate) fn soars(&self) -> bool {
        self.item == ENFIELD && (self.own.flight > 0. || (self.pos[1] - self.steps[0].pos[1]).abs() > 1.)
    }
    /// `Update`, `UpdatePet` and `UpdateAirBalloon` of the render objects above.
    pub(super) fn advance_own(&mut self, owner: &Owner, dt: f32) {
        if !knows(self.item) {
            return;
        }
        let before = self.pos;
        let mut own = std::mem::take(&mut self.own);
        own.since += dt;
        let punching = owner.punch.is_some();
        if let Some(trail) = trail(self.item) {
            own.follow(&trail, owner, dt);
            // The Minokawa and the ball leave the pet itself where it is.
            if !matches!(self.item, MINOKAWA | FIREBALL) {
                self.pos = [own.at[0], own.at[1] + trail.feet];
            }
        }
        match self.item {
            BLOOD_DRAGON | 11704 | 11706 => {
                let begins = punching && own.state != State::Punch;
                let fights = self.item != BLOOD_DRAGON && owner.wolf.fights();
                if begins && self.item == BLOOD_DRAGON || fights {
                    own.forced = 0.2;
                    own.forced_left = if owner.speed[0] == 0. { owner.left } else { owner.speed[0] < 0. };
                }
                own.state = if punching { State::Punch } else { State::Rest };
                self.left = own.steps[0].left;
            }
            THIEF_MASK | PROMETHEUS => self.left = own.steps[0].left,
            LEGENDARY_OWL => (self.left, self.vel) = (own.steps[0].left, own.steps[0].speed),
            FIREBALL => {
                let [vx, vy] = own.steps[0].speed;
                if vx.hypot(vy) > 0.01 && !punching {
                    own.angle = (own.angle + owner.dir() * 180. * dt) % 360.;
                }
            }
            CLOUD => own.sway.cloud(owner, dt),
            BEAR => {
                own.from = if punching { own.from.or(Some(self.steps[0].pos)) } else { None };
            }
            KOALA | CARE_PEAR => self.climb(&mut own, owner, dt),
            14240 | 14960 => self.fly_mech(&mut own, owner, dt),
            ENFIELD => {
                let state = if punching {
                    State::Punch
                } else if own.flight > 0. || (self.pos[1] - self.steps[0].pos[1]).abs() > 1. {
                    State::Fly
                } else {
                    State::Rest
                };
                if own.flight <= 0. {
                    self.near(dt * 100.);
                } else {
                    own.flight -= dt;
                    self.fly(owner, dt);
                }
                if owner.speed[0].hypot(owner.speed[1]) > 0.1 || punching {
                    own.flight = 2.;
                }
                own.turn(state);
            }
            BULLFROG | DANCER => {
                let step = self.steps[0];
                let [dx, dy] = [step.pos[0] - self.pos[0], step.pos[1] - self.pos[1]];
                let frog = self.item == BULLFROG;
                let rising = if frog { step.speed[1] < 0. } else { dy < -0.1 };
                let falling = if frog { owner.feet[1] > self.pos[1] || step.speed[1] > 0. } else { dy > 0.1 };
                own.turn(if punching {
                    State::Punch
                } else if owner.dance && !frog {
                    State::Dance
                } else if rising {
                    State::Jump
                } else if falling {
                    State::Fall
                } else if dx.abs() > if frog { 1. } else { 0.1 } {
                    State::Walk
                } else {
                    State::Rest
                });
                self.walk(dt, 70.);
            }
            RAVENS | OWLS => {
                let pulse = (self.clock % 3. / 3. * std::f32::consts::TAU).sin() * 30.;
                let mut goal = [self.pos[0] - pulse, self.pos[1] + pulse];
                if self.perched(owner) {
                    let hand = if self.item == RAVENS { [15., -10.] } else { [12., -15.] };
                    let bare = if owner.clothing[0] == 0 { 2. } else { 0. };
                    goal = [owner.feet[0] + hand[0] * owner.dir(), owner.feet[1] + hand[1] + bare];
                    self.left = owner.left;
                }
                own.glide(goal, dt);
                if punching {
                    self.attack_time = 0.1;
                }
            }
            GUARDS => {
                let x = if owner.resting && !owner.asleep || punching { owner.feet[0] } else { self.pos[0] };
                own.glide([x + 34. * owner.dir(), self.pos[1]], dt);
            }
            _ => {}
        }
        if self.item == TURKEY {
            own.sway.turkey((self.pos[0] - before[0]) / dt.max(0.001), dt);
        }
        self.own = own;
    }
    /// The ravens and the owls come to their owner after two seconds of rest.
    fn perched(&self, owner: &Owner) -> bool {
        owner.resting && self.idle_time >= 2.
    }
    fn near(&mut self, by: f32) {
        for axis in 0..2 {
            toward(&mut self.pos[axis], self.steps[0].pos[axis], by);
        }
    }
    /// PetMechRobotRenderObject::UpdatePet (5.43 1407ad040).
    fn fly_mech(&mut self, own: &mut Own, owner: &Owner, dt: f32) {
        let walking = own.flight <= 0. && self.steps[0].speed[0].abs() > 0.1;
        if own.flight <= 0. {
            self.near(dt * 350.);
        } else {
            own.flight -= dt;
            if own.flight <= 0.2 {
                self.near(dt * 100.);
            } else {
                let heel = owner.heel();
                let goal = [heel[0], heel[1] - 40.];
                let far = distance(goal, self.pos);
                if far > 800. {
                    self.pos = goal;
                }
                let (speed, by) = if far <= 16. { ([0.; 2], 5.) } else {
                    ([0, 1].map(|i| (goal[i] - self.pos[i]) * 2.), 400.)
                };
                for axis in 0..2 {
                    toward(&mut self.vel[axis], speed[axis], by * dt);
                    self.vel[axis] += self.rand.float(-10., 10.);
                    self.pos[axis] += self.vel[axis] * dt;
                }
            }
        }
        own.turn(mech(own.state, owner.punch.is_some(), walking, own.flight));
        if owner.speed[1] > 0.1 {
            own.flight = 2.;
        }
    }
    /// What the koala does, in the order that RenderPet (5.63 1402248d0) decides.
    fn koala(&self, owner: &Owner) -> Cells {
        let step = self.steps[0];
        let [vx, vy] = step.speed;
        if owner.punch.is_some() {
            Cells(0, &[8], 1000)
        } else if step.grounded && vx != 0. {
            Cells(0, &[0, 1, 2], 200)
        } else if step.grounded && self.idle_time < 2. {
            Cells(0, &[0], 1000)
        } else if vy < 0. {
            Cells(0, &[3], 1000)
        } else if vy > 0. {
            Cells(0, &[4], 1000)
        } else if self.idle_time >= 7. {
            Cells(0, &[6, 7], 1000)
        } else if self.idle_time >= 2. {
            Cells(0, &[5], 1000)
        } else {
            Cells(0, &[0], 1000)
        }
    }
    /// ManageKoalaDescend (5.63 1401fa7b0): it holds on for ten seconds once its owner moves on.
    fn climb(&mut self, own: &mut Own, owner: &Owner, dt: f32) {
        let climbing = matches!(self.koala(owner).1, [5] | [6, 7]);
        if owner.punch.is_some() {
            own.ride = 0.;
        } else if own.climbing && !climbing {
            own.ride = 10.;
        } else {
            own.ride -= dt;
        }
        own.climbing = climbing;
        if climbing && (owner.on_bed || owner.chair.is_some()) {
            self.pos = owner.feet;
        }
    }

    /// Everything to draw, back to front.
    pub(super) fn own_parts(&self, owner: &Owner, ms: u64) -> Vec<Drawn> {
        let own = &self.own;
        let punching = owner.punch.is_some();
        let dir = owner.dir();
        let bounced = |at: [f32; 2]| [at[0], at[1] + self.bounce];
        let cell = |cell, at, left| Cell {
            file: sheet(self.item),
            size: 32.,
            cell,
            at,
            centred: false,
            left,
            angle: 0.,
            alpha: 1.,
            additive: false,
        };
        // Like an ordinary pet, for it and its second.
        let plain = |xy: [i32; 2], left: bool| {
            let pets = std::iter::once(self.pos).chain(self.twin);
            pets.map(|at| Cell { file: None, angle: self.rotation, ..cell(xy, bounced(at), left) }).collect::<Vec<_>>()
        };
        let all = |cells: Vec<Cell>| cells.into_iter().map(Drawn::Cell).collect::<Vec<_>>();
        let step = self.steps[0];
        match self.item {
            KOALA | CARE_PEAR => {
                let cells = self.koala(owner);
                let [vx, _] = step.speed;
                let seated = own.climbing && (owner.on_bed || owner.chair.is_some());
                if seated || own.ride > 0. {
                    let cells = if seated { cells } else { Cells(0, &[5], 1000) };
                    let up = if robot(owner) { 18. } else { 8. };
                    let at = [owner.feet[0] - 7. * dir, owner.feet[1] - up];
                    return all(vec![Cell { file: None, ..cell(cells.at(ms), at, owner.left) }]);
                }
                let stands = cells.1 == [0];
                let y = if stands && owner.speed[1] == 0. && step.grounded { owner.feet[1] } else { self.pos[1] };
                let left = if punching || vx == 0. { owner.left } else { vx < 0. };
                let down = if own.climbing { 4. } else { 0. };
                let pets = std::iter::once([self.pos[0], y]).chain(self.twin);
                all(pets.map(|[x, y]| Cell { file: None, ..cell(cells.at(ms), [x, y + down], left) }).collect())
            }
            7142 | 8360 | 8374 => {
                let x = if self.attack_time > 0. {
                    5
                } else if owner.building {
                    0
                } else if !step.grounded {
                    3 + i32::from(step.speed[1] >= 0.)
                } else if step.speed[0].abs() < 0.1 {
                    0
                } else {
                    (self.tick / 0.1) as i32 % 3
                };
                all(plain([x, 0], self.face_step()))
            }
            UFO => all(plain(Cells(0, &[0, 1, 2, 3], 100).at(ms), self.left)),
            BLIMP => {
                let alpha = lights(self.clock);
                let pets = plain([0, 0], self.left);
                let flash = owner.punch.is_some_and(|(_, t)| t < 0.1 && owner.punch_type == BLIMP_PUNCH);
                let mouth = self.mouth();
                let at = [mouth[0] + if self.left { -14. } else { 14. }, mouth[1]];
                let flash = flash.then(|| Cell { centred: true, angle: self.rotation, ..cell([23, 5], at, self.left) });
                let pets = pets.into_iter().flat_map(|p| [p, Cell { cell: [1, 0], alpha, ..p }]);
                all(flash.into_iter().chain(pets).collect())
            }
            SUPGON | EMERGON => {
                let cells = if punching { Cells(0, &[3], 200) } else { Cells(0, &[0, 1, 2], 200) };
                let pets = std::iter::once(self.pos).chain(self.twin);
                all(pets.map(|at| Cell { file: None, ..cell(cells.at(ms), at, self.left) }).collect())
            }
            BEAR => {
                let [vx, vy] = step.speed;
                let idle = self.idle_time;
                let lap = [owner.feet[0] - 9. * dir, owner.feet[1] - 2.];
                let (cells, at, left) = if let (Some((_, elapsed)), Some(from)) = (owner.punch, own.from) {
                    let time = distance(from, owner.feet) * 0.003;
                    let t = if time > 0. { (elapsed / time).min(1.) } else { 1. };
                    let at = [0, 1].map(|i| from[i] + (owner.feet[i] - from[i]) * t);
                    (Cells(15, &[8], 200), [at[0] - 9. * dir, at[1] - 2.], owner.left)
                } else if vy != 0. {
                    (Cells(15, if vy < 0. { &[3] } else { &[4] }, 200), step.pos, step.left)
                } else if vx != 0. {
                    (Cells(15, &[1, 2], 200), step.pos, step.left)
                } else if idle > 2. {
                    let lift = if owner.clothing[3] == ROBOT_SHOES { 6. } else { 0. };
                    let cells = if idle > 7. { Cells(15, &[6, 7], 400) } else { Cells(15, &[5], 200) };
                    (cells, [lap[0], lap[1] - lift], owner.left)
                } else {
                    (Cells(15, &[0], 200), step.pos, step.left)
                };
                all(vec![cell(cells.at(ms), at, left)])
            }
            BLOOD_DRAGON | 11704 | 11706 | THIEF_MASK | PROMETHEUS | MINOKAWA | LEGENDARY_OWL => {
                all(self.follower(owner, ms))
            }
            FIREBALL => {
                let mut ball = Cell { centred: true, angle: own.angle, ..cell([3, 26], own.at, false) };
                if let Some((target, elapsed)) = owner.punch {
                    let t = elapsed * 8.;
                    let out = if t > 1. { 2. - t } else { t }.clamp(0., 1.);
                    let way = [target[0] - own.at[0], target[1] - own.at[1]];
                    ball.at = [own.at[0] + way[0] * out, own.at[1] + way[1] * out];
                    ball.angle = way[1].atan2(way[0]).to_degrees() - if t > 1. { 180. } else { 0. };
                    ball.cell[0] = if t > 1. { 3 } else { 5 };
                }
                all(vec![ball])
            }
            CLOUD => {
                let cells = if punching {
                    Cells(8, &[6, 7, 8, 9, 10, 11], 100)
                } else {
                    Cells(8, &[0, 1, 2, 3, 4, 5], 100)
                };
                let clouds = self.clouds(owner.feet, dir);
                all(clouds.map(|at| Cell { size: 64., ..cell(cells.at(ms), at, self.left) }).collect())
            }
            TURKEY => {
                // OnFlagMay2019 bit 12: the owner is the turkey.
                if owner.is_pet {
                    return Vec::new();
                }
                let mut out = Vec::new();
                for at in std::iter::once(self.pos).chain(self.twin) {
                    let balloon = [at[0] - own.sway.offset, at[1] - 40.];
                    for (from, to) in [(-4., -8.), (0., 0.), (4., 8.)] {
                        out.push(Drawn::String([at[0] + from, at[1]], [balloon[0] + to, balloon[1] - 4.]));
                    }
                    out.push(Drawn::Cell(cell([28, 4], balloon, self.left)));
                }
                let look = self.look(owner, ms, false);
                out.extend(std::iter::once(look.at).chain(self.twin).map(|at| Drawn::Pet(Look { at, ..look })));
                out
            }
            14240 | 14960 | ENFIELD | BULLFROG | DANCER => {
                let cells = cells(self.item, own.state).at((own.since * 1000.) as u64);
                let (back, second) = match self.item {
                    ENFIELD => (4., Some(36.)),
                    BULLFROG => (4., Some(25.)),
                    DANCER => (0., None),
                    _ => (18., Some(36.)),
                };
                let y = self.pos[1] + if self.item == ENFIELD { 21. } else { 0. };
                let second = second.filter(|_| self.twin.is_some()).map(|by| back + by);
                let pets = std::iter::once(back).chain(second);
                let pets = pets.map(|by| [self.pos[0] - by * dir, y]);
                all(pets.map(|at| Cell { file: None, ..cell(cells, at, owner.left) }).collect())
            }
            RAVENS | OWLS => self.pair(owner, ms),
            GUARDS => {
                let mut look = self.look(owner, ms, false);
                if punching {
                    look.frame = 5 + (ms / 160 & 1) as i32;
                }
                let first = [self.pos[0] - 10. * dir, self.pos[1]];
                let behind = Drawn::Pet(Look { at: own.at, ..look });
                let twin = self.twin.map(|at| Drawn::Pet(Look { at, ..look }));
                [behind, Drawn::Owner, Drawn::Pet(Look { at: first, ..look })].into_iter().chain(twin).collect()
            }
            _ => Vec::new(),
        }
    }
    /// The pets with a trail of their own.
    fn follower(&self, owner: &Owner, ms: u64) -> Vec<Cell> {
        let own = &self.own;
        let Some(step) = own.steps.first() else { return Vec::new() };
        let punching = owner.punch.is_some();
        let [vx, vy] = step.speed;
        let size = if self.item == PROMETHEUS { 32. } else { 64. };
        let base = Cell {
            file: sheet(self.item),
            size,
            cell: [0; 2],
            at: own.at,
            centred: true,
            left: step.left,
            angle: 0.,
            alpha: 1.,
            additive: false,
        };
        let side = if step.left { -1. } else { 1. };
        let moves = vx.abs() > 0.1;
        match self.item {
            THIEF_MASK | PROMETHEUS | MINOKAWA => {
                let cells = match (self.item, punching, moves) {
                    (THIEF_MASK, true, _) => Cells(13, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12], 100),
                    (THIEF_MASK, _, true) => Cells(14, &[11, 12, 13, 14], 100),
                    (THIEF_MASK, ..) => Cells(14, &[6, 7, 8, 9, 10], 200),
                    (PROMETHEUS, true, _) => Cells(22, &[16, 17, 18, 19, 20, 21, 22], 200),
                    (PROMETHEUS, _, true) => Cells(22, &[8, 9, 10, 11, 12, 13, 14, 15], 200),
                    (PROMETHEUS, ..) => Cells(22, &[0, 1, 2, 3, 4, 5, 6, 7], 200),
                    (_, true, _) if owner.punch_type == BACKPACK_PUNCH => {
                        Cells(6, &[7, 8, 9, 10, 11, 12, 13, 14], 100)
                    }
                    (_, _, true) => Cells(7, &[7, 8, 9, 10], 100),
                    _ => Cells(5, &[7, 8, 9, 10, 11, 12, 13, 14], 200),
                };
                // `OnMinokawaWings`: 1 and 2 show the bird.
                if self.item == MINOKAWA && !matches!(owner.minokawa, 1 | 2) {
                    return Vec::new();
                }
                let first = Cell { cell: cells.at(ms), ..base };
                let by = if self.item == MINOKAWA { 32. } else { -48. };
                let second = self.twin.map(|_| Cell { at: [own.at[0] + by * side, own.at[1]], ..first });
                std::iter::once(first).chain(second).collect()
            }
            // `LegendaryOwlRenderObject::GetCurrentAnimation`, 5.43 1408665b0.
            LEGENDARY_OWL => {
                let row = if punching { 3 } else { 1 + i32::from(moves) };
                let first = Cell { cell: Cells(row, &[0, 1, 2, 3], 100).at(ms), ..base };
                let second = self.twin.map(|_| Cell { at: [own.at[0] + 32. * side, own.at[1]], ..first });
                std::iter::once(first).chain(second).collect()
            }
            BLOOD_DRAGON => {
                let cells = if punching {
                    Cells(9, &[2, 3, 4], 100)
                } else if vy != 0. {
                    Cells(9, if vy < 0. { &[0] } else { &[1] }, 200)
                } else if vx.abs() > 0.01 {
                    Cells(8, &[8, 9, 10, 11, 12, 13, 14, 15], 100)
                } else {
                    Cells(8, &[0, 1, 2, 3, 4, 5, 6, 7], 200)
                };
                let first = Cell { cell: cells.at(ms), ..base };
                let second = self.twin.map(|at| Cell { at, centred: false, ..first });
                std::iter::once(first).chain(second).collect()
            }
            _ => {
                let wolf = owner.wolf;
                let row = if self.item == WOLVES[1] { -2 } else { 0 };
                let mut offset = wolf.offset;
                let cells = if wolf.fights() {
                    offset[1] += 16.;
                    Cells(14, &[6, 7, 8, 9], 100).at(ms)
                } else if wolf.way > 0. {
                    [((wolf.way * 6.) as i32).min(5), 14]
                } else if vy != 0. {
                    [if vy < 0. { 14 } else { 15 }, 13]
                } else if vx.abs() > 0.01 {
                    Cells(13, &[6, 7, 8, 9, 10, 11, 12, 13], 100).at(ms)
                } else {
                    Cells(13, &[0, 1, 2, 3, 4, 5], 200).at(ms)
                };
                let at = [own.at[0] + offset[0], own.at[1] + offset[1]];
                let first = Cell { cell: [cells[0], cells[1] + row], at, ..base };
                let glow = wolf.fights().then(|| Cell {
                    cell: [10, 14 + row],
                    at: [at[0] + 4. * side, at[1]],
                    angle: (ms / 2 % 360) as f32 * side,
                    additive: true,
                    ..base
                });
                let second = self.twin.map(|t| {
                    Cell { at: [t[0] + offset[0], t[1] + offset[1]], centred: false, ..first }
                });
                std::iter::once(first).chain(glow).chain(second).collect()
            }
        }
    }
    /// Flying2PetsLogics and OwlsOfAthenaPetsLogics: the ordinary renderer twice.
    fn pair(&self, owner: &Owner, ms: u64) -> Vec<Drawn> {
        if owner.on_bed || owner.seat == HIDING_SEAT || owner.clothing[1] == HIDING_SHIRT {
            return Vec::new();
        }
        let ravens = self.item == RAVENS;
        let mut first = self.pos;
        let mut second = self.own.at;
        let perched = self.perched(owner);
        if perched {
            if let Some([x, y]) = owner.chair {
                // By screen side, not by facing.
                let [a, b, up] = match (ravens, owner.left) {
                    (true, false) => [-20., 7., 12.],
                    (true, true) => [7., -20., 12.],
                    (false, false) => [-14., 6., 14.],
                    (false, true) => [2., -18., 14.],
                };
                (first, second) = ([x + a, y - up], [x + b, y - up]);
            }
            if !ravens && owner.clothing[3] == ROBOT_SHOES {
                (first[1], second[1]) = (first[1] - 6., second[1] - 6.);
            } else if !ravens && owner.asleep {
                (first[1], second[1]) = (first[1] - 3., second[1] - 1.);
            }
        }
        let mut pets = vec![(second, 1), (first, 0)];
        if self.twin.is_some() {
            let by = if self.left { 5. } else { -5. };
            let over = |p: [f32; 2]| [0, 1].map(|i| 2. * self.pos[i] - p[i]);
            let twins = if perched {
                [[second[0] + by, second[1]], [first[0] + by, first[1]]]
            } else {
                [over(second), over(owner.heel())]
            };
            pets.extend([(twins[0], 1), (twins[1], 0)]);
        }
        let look = self.look(owner, ms, false);
        // `m_RenderFrameOffset`.
        let base = if ravens { 0 } else { 48 };
        pets.into_iter().map(|(at, n)| Drawn::Pet(Look { at, frame: look.frame + base + 8 * n, ..look })).collect()
    }
}
fn robot(owner: &Owner) -> bool {
    owner.clothing[3] == ROBOT_SHOES
}

impl Own {
    fn turn(&mut self, state: State) {
        if self.state != state {
            (self.state, self.since) = (state, 0.);
        }
    }
    /// The second pet of a pair slides to its place.
    fn glide(&mut self, goal: [f32; 2], dt: f32) {
        if !self.placed {
            (self.placed, self.at) = (true, goal);
        }
        let way = goal[0] - self.at[0];
        self.at = [if way.abs() < 0.5 { goal[0] } else { self.at[0] + way * 7.6 * dt }, goal[1]];
    }
    fn follow(&mut self, trail: &Trail, owner: &Owner, dt: f32) {
        self.forced = (self.forced - dt).max(0.);
        let left = if self.forced > 0. { self.forced_left } else { owner.left };
        let side = if left { -1. } else { 1. };
        let pos = [owner.feet[0] + side * (trail.offset[0] - 16.), owner.feet[1] + trail.offset[1]];
        let now = Step { pos, speed: owner.speed, grounded: owner.grounded, left };
        self.warm += 1;
        if self.warm < trail.steps || self.steps.len() != trail.steps {
            self.steps = vec![Step { speed: [0.; 2], grounded: true, left: false, ..now }; trail.steps];
            self.at = pos;
            return;
        }
        self.steps.rotate_left(1);
        self.steps[trail.steps - 1] = now;
        let oldest = self.steps[0].pos;
        for axis in 0..2 {
            let goal = lerp(pos[axis], oldest[axis], trail.ease[axis]);
            toward(&mut self.at[axis], goal, dt * trail.speed[axis]);
        }
        if distance(self.at, oldest) > trail.far {
            self.at = oldest;
        }
    }
}

#[cfg(test)]
#[path = "pet_own_tests.rs"]
mod tests;
