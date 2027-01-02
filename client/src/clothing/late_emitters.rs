// SPDX-License-Identifier: MIT
//! Emitters of worn items that need more than a row of `clothing::emitters`: they sit at a hand or
//! at the pet, circle the wearer, or come after a random wait.
//!
//! Read in the named 5.43 `AddClothingParticles` of each class. The same method in 5.63 (+0x180 of
//! the class) has the same places, waits and conditions for 7098, 7142, 7678, 7682, 7748, 8360,
//! 8374, 8954, 9118, 9612, 10170, 10260, 10438, 10454, 10494, 10500, 10652, 10686, 10922, 11316,
//! 11668, 12186, 12630 and 14078. The kinds stand there too, except for 11668, 12186, 12630 and
//! 14078, whose kinds are 5.43 only. The gauntlets and the Sorcerer's Tunic hand over to classes that
//! were not read in 5.63. Nothing here was compared with the running game.
use crate::{
    avatar::Player,
    avatar_animation::AnimationState,
    emotes::Rand,
    items::ItemDatabase,
    particle_v2::{Emit, Recipe},
    punch_effects::{Body, bearing},
    weapon_punch::full_type,
    world::World,
};
use std::{f32::consts::TAU, sync::Arc};

const HAT: usize = 0;
const SHIRT: usize = 1;
const PANTS: usize = 2;
const SHOES: usize = 3;
const FACE: usize = 4;
const HAND: usize = 5;
const BACK: usize = 6;
const CHEST: usize = 8;
const STEALTH_DEVICE: u16 = 10048;
pub const ROYAL_CLAM: u16 = 11308;
pub const SLED: u16 = 9470;
const TUNIC: u16 = 6892;
/// The gauntlets that glow: tiers IV and V and the exquisite one.
const GAUNTLET: u16 = 6878;
const PHOENIX_FEET: u16 = 12186;
const RAPTOR_LEGS: u16 = 6294;
// Numbered particles of `ParticleSystem::Add`.
const SMOKE: i32 = 1;
const PUFF: i32 = 20;
const DRIFT_SPARK: i32 = 31;
const FLAMETHROWER: i32 = 43;
const GHOST: u32 = 1 << 16;

/// What the items remember between updates.
#[derive(Clone, Debug, Default)]
pub struct State {
    clock: f64,
    /// When the next of each kind is due.
    due: [f64; 3],
    /// How long Phoenix Feet do nothing after a respawn.
    cold: f32,
    /// The side-to-side sway of their trail, and its speed.
    sway: Option<[f32; 2]>,
    /// Seconds since the Yin Yang Pendant's last cloud and its last sign.
    pendant: [f32; 2],
    was_grounded: bool,
    /// The last speed.
    before: [f32; 2],
    /// A Dragon Warrior's Shield burns until its wearer lands.
    alight: bool,
    /// The jumps Aqua Wings have splashed for since they last stood.
    splashed: [bool; 2],
    /// Where the wearer of Raptor Legs died, the milliseconds since, and whether it has burnt.
    crater: Option<([f32; 2], f64, bool)>,
    /// Until when the thrusters of Boosted Boots burn.
    thrust: f64,
    /// The claws of Raptor Legs.
    claws: Claws,
    /// When the Growformer's next step sounds.
    step: f64,
    /// The Wacky Rocket Sled.
    sled: Sled,
    /// What `colours` found.
    tint: [f32; 3],
    rand: Rand,
}
/// `AcmeRocketRenderObject`, 5.43 `TryParticle` 1409e8920 and `Update` 1409e8dc0.
#[derive(Clone, Copy, Debug, Default)]
struct Sled {
    /// Milliseconds of the last spark of a ride, None before the first.
    spark: Option<f64>,
    /// `m_secondAcmeSpark`: the next spark is one of a new jump.
    fresh: bool,
    /// When the sled was last squeezed by a jump.
    squeezed: Option<f64>,
}
/// Who stands still in Raptor Legs for five seconds taps the claws for a while
/// (`RaptorLegsLogics::RenderPants`, 5.63 `14012a3a0`).
#[derive(Clone, Debug, Default)]
struct Claws {
    idle: bool,
    since: f64,
    up: bool,
    taps: i32,
}
impl State {
    /// Whether the claws of Raptor Legs are on their second picture.
    pub fn claws_up(&self) -> bool {
        self.claws.up
    }
    /// Whether Boosted Boots 13104 burn: in the air and for five seconds after
    /// (`BoostedBootsRenderObject::Update`, 5.63 `140378630`).
    pub fn thrusts(&self) -> bool {
        self.clock < self.thrust
    }
    fn tap(&mut self, idle: bool, skating: bool) {
        let claws = &mut self.claws;
        if !idle || skating {
            claws.up = false;
        } else if !claws.idle {
            claws.since = self.clock;
        } else if self.clock - claws.since > 5000. {
            let up = self.clock as u64 / 300 % 2 == 1;
            claws.taps += i32::from(up != claws.up);
            claws.up = up;
            let low = self.rand.int(0, 4);
            if !up && self.rand.int(low, 10) < claws.taps {
                (claws.since, claws.taps) = (self.clock, 0);
            }
        }
        claws.idle = idle;
    }
    /// The colour `colours` found.
    pub fn tint(&self) -> [f32; 3] {
        self.tint
    }
    /// Whether `n` is due; the next one comes `wait` and up to `low..high` milliseconds later.
    fn due(&mut self, n: usize, wait: i32, low: i32, high: i32) -> bool {
        if self.clock <= self.due[n] {
            return false;
        }
        self.due[n] = self.clock + f64::from(wait + self.rand.int(low, high));
        true
    }
}

pub(super) fn slot(item: u16, index: u32) -> u32 {
    u32::from(item) * 16 + index
}

/// Royal Clam Cruiser 11308, 5.43 `ClamCruiserRenderObject`: it glows slowly while it stands still
/// (`clothing::hands` draws that) and throws stars behind itself on the move.
fn clam(player: &mut Player, seen: &Seen, state: &mut State, dt: f32, held: &mut Held) {
    if player.looks()[SHOES] != ROYAL_CLAM {
        player.clothing_punches.clam = 0.;
        return;
    }
    let [vx, vy] = player.velocity;
    let speed = vx.hypot(vy);
    let still = speed < 0.1 && !seen.punching;
    let clock = &mut player.clothing_punches.clam;
    *clock = if still { (*clock + f64::from(dt) * 1000.) % 5000. } else { 0. };
    if speed < 0.1 || seen.away || player.extra.seat.sitting || player.looks()[SHIRT] == STEALTH_DEVICE {
        return;
    }
    let dir = seen.body.dir;
    let [x, y] = seen.body.at(0., 0.);
    let at = [x - state.rand.float(8., 32.) * dir, y - state.rand.float(4., 46.)];
    let target = [at[0] - vx / speed, at[1] - vy / speed];
    held.push((slot(ROYAL_CLAM, 0), Emit { angle: dir, target, scale: seen.scale[0], ..Emit::new(0x3b8, at) }, None));
}

/// Wacky Rocket Sled 9470: a bang for each jump and for every second of a ride, a tail of sparks
/// during the ride, and nothing in between.
fn sled(player: &Player, seen: &Seen, state: &mut State, held: &mut Held) {
    const LENGTH: f64 = 200.;
    if player.looks()[SHOES] != SLED {
        state.sled = Sled::default();
        return;
    }
    let (now, mut is) = (state.clock, state.sled);
    is.squeezed = is.squeezed.filter(|since| now - since < LENGTH);
    is.fresh |= player.grounded;
    let jumps = player.pose.state == AnimationState::Air && !seen.punching;
    let again = jumps && player.jumps() > 1;
    let rides = player.grounded && player.velocity[1] == 0. && player.velocity[0] != 0.;
    let feet = crate::clothing::emitters::slot_place(player);
    let mut hold = |n, kind| {
        let angle = if player.facing_left { 1. } else { -1. };
        held.push((slot(SLED, n), Emit { angle, scale: seen.scale[0], ..Emit::new(kind, feet) }, None));
    };
    if !seen.rests && !player.underwater() {
        if jumps && !again {
            if is.fresh {
                is.squeezed = Some(now);
            }
            hold(1, 0x15d);
            is.fresh = false;
        } else if again && !is.fresh {
            hold(2, 0x15d);
            (is.fresh, is.squeezed) = (true, Some(now));
        } else if rides {
            if is.spark.is_none_or(|last| now - last > 1000.) {
                is.spark = Some(now);
                hold(3, 0x15d);
            } else {
                hold(0, 0x15c);
            }
        }
    }
    state.sled = is;
}
impl State {
    /// How wide the sled is drawn: narrower for a moment after a jump.
    pub fn sled_width(&self) -> f32 {
        let since = self.sled.squeezed.map_or(0., |since| (self.clock - since).clamp(0., 200.));
        1. - 0.25 * (since / 400. * std::f64::consts::TAU).sin() as f32
    }
}

/// Cauldron of the Dagda 11724, 5.63 `Update` 140379580 and `AddClothingParticles` 14033a850: it
/// goes round four times as fast while its wearer punches, and sparks rise from it.
fn cauldron(player: &mut Player, seen: &Seen, dt: f32, held: &mut Held) {
    use crate::clothing::orbits;
    if player.looks()[CHEST] != orbits::CAULDRON {
        player.clothing_punches.cauldron = 0.;
        return;
    }
    let clock = &mut player.clothing_punches.cauldron;
    *clock += f64::from(dt) * if seen.punching { 4000. } else { 1000. };
    let ms = *clock as u64;
    if seen.away || player.state[0] & 1 << 16 != 0 {
        return;
    }
    let (at, behind) = orbits::cauldron(ms);
    let at = [seen.base[0] + at[0] * seen.scale[0], seen.base[1] + at[1] * seen.scale[1]];
    held.push((slot(orbits::CAULDRON, 0), Emit { variant: i32::from(behind), ..Emit::new(0x47b, at) }, None));
}

/// The colour of a seed, as the emitters take it.
fn seed(items: &ItemDatabase, id: u16) -> Option<[f32; 3]> {
    let [_, r, g, b] = items.records.get(usize::from(id))?.seed_color.to_le_bytes();
    Some([r, g, b].map(|v| f32::from(v) / 255.))
}
/// The colours that depend on more than the wearer: the Sorcerer's Tunic takes that of the seed of
/// the block underfoot (`SorcererTunicRenderObject::GetTunicColor`, 5.43 1407057a0), a Gauntlet of
/// Elements that of its own.
pub fn colours(player: &mut Player, world: &World, items: &ItemDatabase) {
    crate::clothing::weapons::look(player, world, items);
    let trousers = player.looks()[PANTS];
    let dye = if trousers == 0 { None } else { seed(items, trousers + 1) };
    player.clothing_punches.rides.trousers = dye.unwrap_or([1.; 3]);
    let looks = player.looks();
    let tint = if looks[SHIRT] == TUNIC {
        let below = [player.position[0] + player.size[0] * 0.5, player.position[1] + player.size[1] + 1.];
        let index = crate::interaction::index(world, below.map(|v| (v / 32.).floor() as i32)).ok();
        let tile = index.filter(|_| player.grounded && player.state[0] & GHOST == 0).map(|i| &world.tiles[i]);
        let id = tile.map(|t| if t.foreground != 0 { t.foreground } else { t.background });
        id.and_then(|id| seed(items, id + 1)).or_else(|| seed(items, TUNIC + 1))
    } else if looks[HAND] == GAUNTLET {
        seed(items, looks[HAND] + 1)
    } else {
        return;
    };
    player.clothing_punches.late.tint = tint.unwrap_or([1.; 3]);
}
/// `OnRespawned`.
pub fn respawned(player: &mut Player) {
    player.clothing_punches.late.cold = 1.;
    player.clothing_punches.items.respawned();
}

/// One update of everything worn. An emitter that is not asked for again stops.
pub fn update(player: &mut Player, dt: f32) {
    if !dt.is_finite() || dt <= 0. || player.invisible || player.state[0] & GHOST != 0 {
        return;
    }
    let mut state = std::mem::take(&mut player.clothing_punches.late);
    state.clock += f64::from(dt) * 1000.;
    let (net_id, facing_left) = (player.net_id, player.facing_left);
    let own = |emit: Emit| Emit { net_id, facing_left, ..emit };
    let (mut held, mut sent) = (Vec::new(), Vec::new());
    let seen = Seen::of(player);
    if player.looks()[SHOES] != 13104 {
        state.thrust = 0.;
    } else if !player.grounded {
        state.thrust = state.clock + 5000.;
    }
    crate::clothing::weapons::hold(player, dt, &mut held);
    hand(player, &seen, &mut state, &mut held, &mut sent);
    moved(player, &seen, &mut state, dt, &mut held, &mut sent);
    rest(player, &seen, &mut state, &mut held, &mut sent);
    for (n, emit) in crate::clothing::shields::update(player, dt) {
        held.push((slot(player.looks()[HAND], n), emit, None));
    }
    sent.extend(crate::clothing::item_emitters::update(player, &seen, dt, &mut held));
    crate::clothing::soulbinder::update(player, &seen, dt, &mut held);
    crate::clothing::baton::update(player, &seen, dt, &mut held);
    crate::clothing::axe::hold(player, &seen, &mut held);
    crate::clothing::doom_staff::update(player, &seen, dt, &mut held);
    cauldron(player, &seen, dt, &mut held);
    clam(player, &seen, &mut state, dt, &mut held);
    sled(player, &seen, &mut state, &mut held);
    // `CloudyHorseRenderObject::AddClothingParticles`, 5.43 14093b430: a cloud at both ends.
    if player.looks()[SHOES] == 7100
        && !seen.punching
        && matches!(player.pose.state, AnimationState::Walk | AnimationState::Air)
    {
        let emit = Emit { angle: player.size[0] * 0.5, ..Emit::new(0x73, crate::clothing::emitters::slot_place(player)) };
        held.push((slot(7100, 0), emit, None));
    }
    crate::clothing::ghosts::update(player, &seen, dt, &mut held);
    sent.extend(crate::clothing::rides::update(player, &seen, dt, &mut held));
    sent.extend(crate::clothing::worn_trails::update(player, &seen, dt, &mut held));
    pendant(player, &seen, &mut state, dt);
    for (slot, emit, recipe) in held {
        match recipe {
            Some(recipe) => player.v2.hold_recipe(slot, &Arc::new(recipe), own(emit)),
            None => player.v2.hold(slot, own(emit)),
        }
    }
    for emit in sent {
        player.v2.emit(own(emit));
    }
    player.clothing_punches.late = state;
}

/// `YingYangPendantRenderObject::Update`, 5.63 140060fe0 and 14004e5e0.
fn pendant(player: &mut Player, seen: &Seen, state: &mut State, dt: f32) {
    if player.looks()[CHEST] != 10132 || player.looks()[SHIRT] == STEALTH_DEVICE || seen.away {
        return;
    }
    let (moving, [sx, sy]) = (player.velocity != [0.; 2], seen.scale);
    let back = if player.facing_left { sx } else { -sx };
    let waits = if moving { [0.2, 0.3] } else { [0.8, 1.2] };
    for (n, kind) in (0..super::draws(player)).flat_map(|_| [(0, 0x1e1), (1, 0x1e0)]) {
        if state.pendant[n] < waits[n] {
            state.pendant[n] += dt;
            continue;
        }
        state.pendant[n] = 0.;
        let y = seen.base[1] + state.rand.float(-3., 3.) * sy;
        let x = seen.base[0] - state.rand.float(0., 10.) * back;
        let mut recipe = Recipe::new(kind);
        if moving {
            recipe.emitter = Box::new(|vars, _| vars.life_time *= 0.5);
        }
        let (net_id, facing_left) = (player.net_id, player.facing_left);
        let target = [x + state.rand.float(8., 12.) * back, y];
        let emit = Emit { target, scale: sx, net_id, facing_left, ..Emit::new(kind, [x, y]) };
        player.v2.emit_recipe(&Arc::new(recipe), emit);
    }
}
/// `RaptorLegsLogics::AddClothingParticles`, 5.43 14076d030: a meteor falls on who dies in them,
/// and it burns where it lands. In a walk they raise dust.
fn raptor(player: &mut Player, body: Body, state: &mut State, sent: &mut Vec<Emit>) {
    let feet = body.at(0., 0.);
    let skating = crate::clothing::mounts::skates(player) && player.looks()[SHOES] != 12888;
    state.tap(player.pose.state == AnimationState::Idle, skating);
    if player.dead {
        let (place, since, burnt) = state.crater.unwrap_or_else(|| {
            let fall = 200. * std::f32::consts::FRAC_1_SQRT_2;
            let meteor = Emit::new(0x45, [feet[0] - fall * body.dir, feet[1] - fall]);
            sent.push(Emit { target: feet, angle: -45. * body.dir, ..meteor });
            (feet, state.clock, false)
        });
        let lands = !burnt && state.clock - since > 350.;
        if lands {
            for _ in 0..16 {
                let by = [state.rand.float(-32., 0.), state.rand.float(-32., 0.)];
                let angle = state.rand.float(0., 359.);
                player.effects.spawn(FLAMETHROWER, [place[0] + by[0], place[1] + by[1]], angle, 20., 0.);
            }
            player.effects.spawn(SMOKE, place, 0., 1., 0.);
        }
        state.crater = Some((place, since, burnt || lands));
        return;
    }
    state.crater = None;
    let looks = player.looks();
    let high = crate::clothing::effects::hover(&looks, false, 0) < 0.;
    let trails = !high || matches!(looks[SHOES], 13644 | 12636 | 13684 | 13162);
    if player.pose.state == AnimationState::Walk && player.grounded && trails {
        player.effects.spawn(PUFF, feet, if player.facing_left { 0. } else { 180. }, 0., 0.);
    }
}

/// What starts with a jump, a landing or a turn.
fn moved(player: &mut Player, seen: &Seen, state: &mut State, dt: f32, held: &mut Held, sent: &mut Vec<Emit>) {
    let (looks, body, [sx, sy]) = (player.looks(), seen.body, seen.scale);
    let [vx, vy] = player.velocity;
    let feet = body.at(0., 0.);
    let draws = super::draws(player);
    let drawn = dt * draws as f32;
    state.cold = (state.cold - drawn).max(0.);
    // `PhoenixFeetRenderObject`, 5.43 140768690 and its `Update` 1407a7dc0.
    if looks[SHOES] == PHOENIX_FEET {
        let [x, speed] = state.sway.unwrap_or([12., -20.]);
        let next = x + speed * drawn;
        let mut sway = if next.abs() > 12. { [next.clamp(-12., 12.), -speed] } else { [next, speed] };
        if state.cold <= 0. {
            if !player.grounded {
                if state.was_grounded {
                    sway[0] = 12.;
                }
                held.push((slot(PHOENIX_FEET, 0), Emit::new(0x50c, feet), None));
                held.push((slot(PHOENIX_FEET, 1), Emit { target: [sway[0], 0.], ..Emit::new(0x50b, feet) }, None));
            } else if !state.was_grounded {
                sent.extend([0x50d, 0x50e, 0x50f].map(|kind| Emit::new(kind, feet)));
            }
        }
        state.sway = Some(sway);
    }
    // `KanjiScarfRenderObject`, 5.43 14085dbc0: a sign for setting off or turning, and one for a jump.
    if looks[CHEST] == 12630 && !player.dead {
        let sign = |x| Emit { offset: [0., -32. * sy], frames: Some([x, 0]), ..Emit::new(0x562, seen.base) };
        if vx != 0. && (state.before[0] == 0. || state.before[0] * vx < 0.) {
            sent.push(sign(7));
        }
        if vy < 0. && state.before[1] >= 0. {
            sent.push(sign(8));
        }
    }
    // `FlyingPairsRenderObject`, 5.43 `AddClothingParticles`: a jump in the air sets the shield
    // alight until the wearer lands.
    if matches!(looks[BACK], 7676 | 7678 | 7680 | 7682) && !player.dead && !player.grounded {
        if !state.alight && player.jumps() > 1 {
            state.alight = true;
            player.sound("audio/flame_go.wav");
        }
        if state.alight {
            let emit = Emit { angle: 0., scale: sx, ..Emit::new(0xc9, crate::clothing::emitters::slot_place(player)) };
            held.push((slot(looks[BACK], 0), emit, None));
        }
    } else {
        state.alight = false;
    }
    // `AquaWingRenderObject::AddClothingParticles`, 5.43 1409a7e30: both wings splash for the jump
    // and once more for the jump in the air.
    if looks[BACK] == 10170 && !player.grounded && vy != 0. {
        let n = usize::from(player.jumps() > 1);
        if !player.dead && !state.splashed[n] {
            state.splashed[n] = true;
            for x in [20., -20.] {
                let target = [feet[0] + x * sx, feet[1] - 30. * sy];
                sent.push(Emit { target, ..Emit::new(0x1f1, [0.; 2]) });
            }
        }
    } else {
        state.splashed = [false; 2];
    }
    if looks[PANTS] == RAPTOR_LEGS {
        raptor(player, body, state, sent);
    } else {
        state.crater = None;
    }
    // `TransmogrifiedRenderObjectBot::Update`: the steps of the Growformer.
    if looks[SHOES] == 7384 && player.state[1] & 1 << 19 != 0 && vx != 0. && state.clock > state.step {
        state.step = state.clock + 500.;
        player.sound("audio/lb_sfx2.wav");
    }
    // `SquirrelKingLogics::RenderBackpack`, 5.43 14071c270: sent while the tail is drawn, so once
    // for its shadow and once for itself. Twice as many as from an update, as counted in 5.63.
    let idle = player.pose.state == AnimationState::Idle && !seen.punching;
    for shadow in [[-4., 4.], [0., 0.]] {
        if looks[BACK] != 6754 || idle || state.rand.int(0, 2) == 0 {
            continue;
        }
        let x = shadow[0] + if player.facing_left { 27. } else { -24. };
        let reach = [state.rand.float(10., 13.), state.rand.float(13., 22.)];
        let (sin, cos) = state.rand.float(0., TAU).sin_cos();
        let at = [feet[0] + x + cos * reach[0], feet[1] + shadow[1] - 21. + sin * reach[1]];
        player.effects.spawn(DRIFT_SPARK, at, 0., 1., 0.);
    }
    (state.was_grounded, state.before) = (player.grounded, player.velocity);
}

pub(super) type Held = Vec<(u32, Emit, Option<Recipe>)>;

pub(super) struct Seen {
    pub body: Body,
    pub scale: [f32; 2],
    pub punching: bool,
    pub target: Option<[f32; 2]>,
    /// Dead, in bed or in a star fighter.
    pub away: bool,
    /// In bed or in a star fighter: many classes go on for the dead.
    pub covered: bool,
    /// Dead or asleep: `(action - 10 & 0xfb) == 0`.
    pub rests: bool,
    /// The seat's place, for what follows the wearer there.
    pub base: [f32; 2],
}
impl Seen {
    pub fn of(player: &Player) -> Self {
        let body = Body::of(player);
        let target = player.pose.interaction.as_ref().filter(|a| !a.build).map(|a| a.target);
        let covered = crate::furniture::sleeping_on_bed(player) || crate::body_effects::fighter(player);
        Self {
            body,
            // `m_scaleAdjust`, which also shrinks and grows around a death.
            scale: crate::clothing::area_items::scale(player).map(|v| v * player.styles.scale()),
            punching: target.is_some(),
            target,
            away: player.dead || covered,
            covered,
            rests: player.dead || player.pose.emote() == Some(crate::emotes::Emote::Sleep),
            base: crate::furniture::chair_position(player).unwrap_or_else(|| body.at(0., 0.)),
        }
    }
}

fn hand(player: &Player, seen: &Seen, state: &mut State, held: &mut Held, sent: &mut Vec<Emit>) {
    let (looks, body, [sx, sy], dir) = (player.looks(), seen.body, seen.scale, seen.body.dir);
    let (id, moves) = (looks[HAND], player.velocity != [0.; 2]);
    let unseen = looks[SHIRT] == STEALTH_DEVICE;
    let middle = body.at(0., 0.);
    let arms = player.pose.angles;
    let pet = (player.pet.item != 0).then_some(&player.pet);
    match id {
        // `MisteriousWeaponRenderObject` 5.43 1407d7170: a mist, which trails off the blade in a walk.
        7098 if player.pose.state != AnimationState::Air || player.pose.interaction.is_some() => {
            let idle = player.pose.state == AnimationState::Idle && player.pose.interaction.is_none();
            let at = if idle { middle } else { [middle[0] + if dir > 0. { 16. } else { -32. }, middle[1]] };
            let kind = 0x71 + u32::from(!idle);
            held.push((slot(id, 0), Emit { angle: f32::from(idle), ..Emit::new(kind, at) }, None));
        }
        // `WalkingPetRenderObject`: dust behind a pet on the ground, not beside a cloud.
        7142 | 8360 if !matches!(looks[SHOES], 8288 | 8290 | 8292 | 8294) => {
            if let Some(pet) = pet.filter(|pet| pet.on_ground()) {
                held.push((slot(id, 0), Emit::new(0x7b, pet.pos), None));
            }
        }
        // `ScimRenderObject`: the arc of a cut, and a glint now and then.
        9116 | 9118 | 9120 | 9122 => {
            if let Some(target) = seen.target {
                let angle = bearing(body.at(0., -16. * sy), target);
                let kind = 0x116 + u32::from(id - 9116) / 2;
                held.push((slot(id, 0), Emit { angle, ..Emit::new(kind, crate::clothing::emitters::slot_place(player)) }, None));
            } else if player.pose.state == AnimationState::Idle {
                for _ in 0..super::draws(player) {
                    if state.rand.int(0, 50) == 0 {
                        let at = body.hand(arms[1], 6., 14.);
                        sent.push(Emit { angle: arms[1], ..Emit::new(0x11d, at) });
                    }
                }
            }
        }
        // `DiamondDogRenderObject`.
        10454 => held.extend(pet.map(|pet| (slot(id, 0), Emit::new(600, pet.centre()), None))),
        // `LoveChargedHandsRenderObject`: hearts and sparkles around both hands.
        10652 if !seen.covered && !seen.rests && (!unseen || player.extra.seat.sitting) => {
            let seat = crate::furniture::chair_position(player);
            let root = seat.unwrap_or(middle);
            let hands = [(8., -14., arms[0]), (-7., -12., arms[1])].map(|(x, y, arm)| {
                let (sin, cos) = (dir * arm + 90.).to_radians().sin_cos();
                [root[0] + x * sx * dir + cos * 6., root[1] + y * sy + sin * 6.]
            });
            let back = crate::clothing::hands::shows_back_arm_item(player);
            for (n, (kind, offset)) in [(628, 3.), (629, 3.)].into_iter().enumerate() {
                for (arm, at) in hands.into_iter().enumerate() {
                    if arm == 1 || back {
                        let emit = Emit { angle: dir, target: at, offset: [0., offset], ..Emit::new(kind, at) };
                        held.push((slot(id, (n * 2 + arm) as u32), emit, None));
                    }
                }
            }
        }
        // `PegasusLanceRenderObject`: feathers from a point that circles the wearer.
        10922 if seen.punching && !unseen => {
            let turn = (state.clock % 473.) as f32 / 473. * std::f32::consts::TAU;
            let offset = [turn.cos() * 32. * dir, turn.sin() * 32. - 16. * sy];
            let emit = Emit { angle: -dir, offset, ..Emit::new(765, seen.base) };
            let mut recipe = Recipe::new(765);
            recipe.emitter = Box::new(|vars, rand| {
                vars.emission_interval = rand.float(0.02, 0.075);
                vars.particles_per_emission = rand.int(1, 3);
            });
            held.push((slot(id, 0), emit, Some(recipe)));
        }
        // `SkullOfBurningHorrorsRenderObject`: flames behind the skull and sparkles on it.
        11316 if !seen.covered && !seen.rests && !unseen && player.extra.seat.item != 0x644 => {
            let spot = |ahead: f32| {
                let (sin, cos) = (360. - arms[1].abs()).to_radians().sin_cos();
                [(cos * ahead * dir + sin * 8. - 8.) * sx, (cos * 8. - 16. - sin * ahead) * sy]
            };
            let base = Emit { angle: dir, ..Emit::new(0x3c3, middle) };
            let velocity = player.velocity;
            let recipe = || {
                let mut recipe = Recipe::new(0x3c3);
                recipe.emitter = Box::new(move |vars, _| vars.speed_ref = velocity);
                recipe
            };
            if moves {
                let offset = spot(if seen.punching { 21. } else { -21. });
                held.push((slot(id, 0), Emit { offset, ..base }, Some(recipe())));
            }
            let offset = spot(if player.facing_left { 3. } else { 15. });
            held.push((slot(id, 1), Emit { offset, ..base }, Some(recipe())));
        }
        // `WalkmanRenderObject`.
        10494 if moves && !unseen && !crate::furniture::sleeping_on_bed(player) => {
            let offset = [-24. * dir * sx, -4. * sy];
            held.push((slot(id, 0), Emit { angle: 0., offset, ..Emit::new(0x203, crate::clothing::emitters::slot_place(player)) }, None));
        }
        // `HeartBalloonRenderObject`.
        11668 if moves && !unseen => {
            let by = [state.rand.float(-8., 8.), state.rand.float(-24., 0.)];
            let at = [middle[0] + by[0], middle[1] + by[1]];
            held.push((slot(id, 0), Emit { angle: dir, ..Emit::new(0x468, at) }, None));
        }
        // `GauntletElementsRenderObject`: a glow at the shoulder of the front arm.
        // Tiers IV and V leave it out (5.63 `140488810`).
        GAUNTLET => {
            let emit = Emit { tint: state.tint, angle: 0., ..Emit::new(0x60, body.at(-7. * sx, -14. * sy)) };
            held.push((slot(id, 0), emit, None));
        }
        _ => {}
    }
}

fn rest(player: &Player, seen: &Seen, state: &mut State, held: &mut Held, sent: &mut Vec<Emit>) {
    let (looks, body, [sx, sy], dir) = (player.looks(), seen.body, seen.scale, seen.body.dir);
    let unseen = looks[SHIRT] == STEALTH_DEVICE;
    let [vx, vy] = player.velocity;
    let pet = (player.pet.item != 0).then_some(&player.pet);
    let middle = body.at(0., 0.);
    if let (7748, Some(pet), Some(target), 7) = (looks[FACE], pet, seen.target, full_type(player)) {
        // `SupgonRenderObject`: the laser of the dragon's mouth.
        let [x, y] = pet.mouth();
        let at = [x + if pet.left { -6. } else { 6. }, y - 3.];
        held.push((slot(7748, 0), Emit { target, ..Emit::new(0xcb, at) }, None));
    }
    // `PersonalStormCloudRenderObject` 5.63 1400f7d60: rain down to the wearer's feet.
    if let (12350, Some(pet), false, false) = (looks[HAND], pet, unseen, player.dead) {
        for (n, at) in pet.clouds(middle, dir).enumerate() {
            for (layer, (kind, every)) in [(0x52f, 0.14), (0x52e, 0.333)].into_iter().enumerate() {
                let mut recipe = Recipe::new(kind);
                recipe.emitter = Box::new(move |vars, _| {
                    (vars.particles_per_emission, vars.emission_interval) = (1, every);
                    (vars.inf_particles, vars.inf_life_time) = (true, true);
                });
                let emit = Emit { target: [at[0], middle[1]], behind: layer == 0, ..Emit::new(kind, at) };
                held.push((slot(12350, (n * 2 + layer) as u32), emit, Some(recipe)));
            }
        }
    }
    // `TheEnfieldRenderObject` 5.63 140088e20, 14007d170: a trail while it flies.
    if let Some(pet) = pet.filter(|pet| pet.soars()) {
        let mut recipe = Recipe::new(0x715);
        recipe.emitter = Box::new(|vars, _| {
            (vars.particles_to_emit, vars.particles_per_emission, vars.emission_interval) = (1, 1, 0.04);
            (vars.inf_particles, vars.inf_life_time) = (true, true);
        });
        recipe.particle = crate::clothing::emitter_callbacks::enfield_trail();
        let at = [pet.pos[0] - 4. * dir, pet.pos[1] - 8.];
        held.push((slot(14266, 0), Emit::new(0x715, at), Some(recipe)));
    }
    // `MenInBlackGlassesRenderObject`: the invisible dog's speed once it has rested for two seconds.
    if let (10686, Some(pet), true) = (looks[FACE], pet, player.velocity == [0.; 2]) {
        if pet.idle_for() >= 2. && crate::clothing::transformations::form(player).is_none() {
            for (n, kind) in [0x2a5, 0x2a7, 0x2a6].into_iter().enumerate() {
                held.push((slot(10686, n as u32), Emit::new(kind, pet.pos), None));
            }
        }
    }
    // `SorcererTunicOfMysteryLogics::AddClothingParticles`: 5.43 1406f1e00.
    if looks[SHIRT] == TUNIC {
        for (n, kind) in [0x56, 0x57].into_iter().enumerate() {
            if kind == 0x56 || seen.punching {
                // The first is set up anew on every update, which makes it emit on every update.
                let recipe = (kind == 0x56).then(|| {
                    let mut recipe = Recipe::new(kind);
                    recipe.emitter = Box::new(|vars, _| vars.emission_interval = 0.);
                    recipe
                });
                held.push((slot(TUNIC, n as u32), Emit { tint: state.tint, angle: 0., ..Emit::new(kind, middle) }, recipe));
            }
        }
    }
    match looks[CHEST] {
        // `FloatingHBookRenderObject`: under the book that hovers beside the wearer.
        8954 if !seen.covered && !matches!(looks[FACE], 4260 | 4288) => {
            let pulse = |period: f64| ((state.clock % period / period) * std::f64::consts::TAU).sin() as f32;
            let at = [
                seen.base[0] - (-20. * dir + 2. * pulse(2800.)) * sx,
                seen.base[1] - (pulse(2000.) * 4. + 17.) * sy,
            ];
            held.push((slot(8954, 0), Emit::new(0x10d, at), None));
        }
        8374 if !matches!(looks[SHOES], 8288 | 8290 | 8292 | 8294) => {
            if let Some(pet) = pet.filter(|pet| pet.on_ground()) {
                held.push((slot(8374, 0), Emit::new(0x7b, pet.pos), None));
            }
        }
        // `AllYouCanEatBibRenderObject`: crumbs while the wearer punches.
        10260 if seen.punching && !seen.away && !unseen && state.due(0, 0, 200, 600) => {
            sent.push(Emit { offset: [0., -14.], rides: true, ..Emit::new(0x21b, middle) });
        }
        _ => {}
    }
    let ground = player.grounded;
    match looks[BACK] {
        // `FallWingsRenderObject` 5.63 1402d1020, values 140316430: leaves for its own punch only.
        11238 if player.extra.punch_type == 230 && !crate::body_effects::fighter(player) => {
            if let Some([x, y]) = seen.target {
                let drift = state.rand.float(-9., 9.);
                let (side, ahead) = if player.facing_left { (-1., -16.) } else { (1., 16.) };
                let above = if unseen { 16. } else { 24. };
                let emit = Emit {
                    offset: [0., -above * sy],
                    target: [x + ahead + drift, y + 16. + drift],
                    angle: side,
                    scale: sx,
                    ..Emit::new(0x393, seen.base)
                };
                held.push((slot(11238, 0), emit, None));
            }
        }
        // `AquaWingRenderObject`: drops from both wings in a walk.
        10170 if vx != 0. && vy == 0. && ground && !player.dead => {
            for (n, side) in [-22., 22.].into_iter().enumerate() {
                if state.due(n, 350, -200, 200) {
                    sent.push(Emit::new(0x1f2, [middle[0] + side, middle[1] - 16.]));
                }
            }
        }
        // `SnowAuraRenderObject`: flakes and sparks from above, and wisps in a walk.
        10500 if !seen.away && (!unseen || player.extra.seat.sitting) => {
            let walks = vx != 0. && vy == 0.;
            if walks || vx == 0. && vy == 0. {
                let (x, turn, low, high) = if walks { (20. * dir, -dir, -100, 50) } else { (0., 0., -50, 100) };
                let at = [middle[0] + x * sx, middle[1] - 48. * sy];
                for (n, kind) in [0x25c, 0x25d].into_iter().enumerate() {
                    if state.due(n, 300, low, high) {
                        sent.push(Emit { angle: turn, ..Emit::new(kind, at) });
                    }
                }
                if walks && state.due(2, 450, -200, 200) {
                    sent.push(Emit { angle: turn, ..Emit::new(0x247, middle) });
                }
            }
        }
        _ => {}
    }
    // `MexicanPointyBootsRenderObject`, 5.43 `AddClothingParticles`: beans hop beside the wearer.
    if looks[SHOES] == 9612 && ground && vx == 0. {
        let angle = if player.facing_left { 180. } else { 10. };
        held.push((slot(9612, 0), Emit { angle, ..Emit::new(0x15b, crate::clothing::emitters::slot_place(player)) }, None));
    }
    // `SnowLeopardShawlRenderObject`: 0x24f trails the wearer, at most 30 pixels.
    if looks[BACK] == 10438 && player.velocity != [0.; 2] && !player.dead {
        let offset = [(vx * -8.).clamp(-30., 30.), 0.];
        let angle = f32::from(u8::from(player.facing_left));
        held.push((slot(10438, 0), Emit { offset, angle, ..Emit::new(0x24f, crate::clothing::emitters::slot_place(player)) }, None));
    }
    // `CrownOfSmoresRenderObject`: the marshmallows burn in a punch.
    if looks[HAT] == 14078 && seen.punching && !seen.away && full_type(player) != 167 {
        // `FireParticleCallback`: the flames move along.
        let mut recipe = Recipe::new(900);
        recipe.particle = Box::new(|p, _, rand| {
            p.parent_offset = [rand.float(-8., 8.), 0.];
            p.vel_relative_to_emitter = true;
        });
        held.push((slot(14078, 0), Emit::new(900, body.at(0., -40. * sy)), Some(recipe)));
    }
}

#[cfg(test)]
#[path = "late_emitters_tests.rs"]
mod tests;
