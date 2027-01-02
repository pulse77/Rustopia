// SPDX-License-Identifier: MIT
//! More emitters that single items run: trails, sparks at the hand, and fire for a weapon's own
//! punch.
//!
//! Read in `AddClothingParticles` of each class in the 5.63 runtime dump; the function is named at
//! each item. Places that depend on a hand, a seat or a shoulder use the same helpers as the
//! punches. Not compared with the running game.
use crate::{
    avatar::Player,
    avatar_animation::AnimationState,
    clothing::{
        emitter_callbacks::{alpha, one},
        hands::{FROM_HAND, OWN, item_punch},
        late_emitters::{Held, Seen, slot},
    },
    emotes::Rand,
    particle_v2::{
        Curve, Emit, Field, ParticleSettings, Recipe,
        settings::{ADDITIVE, LEFT_CENTER},
    },
    punch_effects::{Body, bearing, step},
    weapon_punch::full_type,
};

const HAT: usize = 0;
const SHIRT: usize = 1;
const PANTS: usize = 2;
const SHOES: usize = 3;
const HAND: usize = 5;
const FACE: usize = 4;
const BACK: usize = 6;
const HAIR: usize = 7;
const CHEST: usize = 8;
const STEALTH_DEVICE: u16 = 10048;
const RAPTOR_LEGS: u16 = 6294;
/// On this seat nothing glows, and bows shoot from the tile.
const HIDING_SEAT: u16 = 0x644;
/// Punch types of the Cloak of Falling Waters and the Staff of S'mores.
const WATERFALL: u8 = 79;
/// `PUNCH_TYPE_PET_LASER`.
const PET_LASER: u8 = 12;
const SMORES: u8 = 226;
/// `PUNCH_TYPE_CONFETTI_V2`.
const CONFETTI: u8 = 236;
/// Of the Lightning Umbrella.
const LIGHTNING: u8 = 231;
/// `PE_STINK4` of `ParticleSystem::Add`.
const STINK: i32 = 0x186;
/// `PE_CRYSTAL_SWORD` and `PE_PUFF`.
const CRYSTAL: i32 = 0x17e;
const PUFF: i32 = 20;
/// What Jack's hat is the crown of: shirt, trousers and shoes.
const JACK: [(usize, u16); 4] = [(SHOES, 7250), (PANTS, 7252), (SHIRT, 7254), (HAT, 7256)];

/// What these items remember between updates.
#[derive(Clone, Debug, Default)]
pub struct State {
    /// The second jump still lights what is worn on the back, on the chest and in the hand.
    leaps: [bool; 3],
    rising: bool,
    punched: bool,
    /// Seconds without moving or acting.
    idle: f32,
    /// Seconds since a cane's swing ended.
    ended: Option<f32>,
    /// The Astral Aura whose wearer has appeared since it was put on or since a respawn.
    appeared: Option<u16>,
    /// Seconds since then.
    appears: f32,
    /// Seconds until the Golden Silk Scarf sheds again or a pizza steams.
    shed: f32,
    /// `m_punchCount` at the last update.
    punches: i32,
    /// A jump was accepted since the last update.
    jumped: bool,
    /// Seconds since a mystic bow let go of an arrow, `m_HandItemPunchParticleEmitTimer`.
    drawn: f32,
    /// Seconds a fruit sword still swirls.
    swirl: f32,
    /// Seconds since Greg the Octopus spat, `m_BackItemPunchParticleEmitTimer`.
    spat: f32,
    /// Seconds until the parasol crackles again.
    crackle: f32,
    rand: Rand,
}
impl State {
    /// `OnJump`.
    pub fn jump(&mut self) {
        self.jumped = true;
    }
    /// `OnRespawned`.
    pub fn respawned(&mut self) {
        self.appeared = None;
    }
}

/// An emitter that goes on for as long as it is asked for: so many at a time, so often.
fn steady(kind: u32, per: i32, every: f32) -> Recipe {
    let mut recipe = Recipe::new(kind);
    recipe.emitter = Box::new(move |vars, _| {
        (vars.particles_per_emission, vars.emission_interval) = (per, every);
        (vars.inf_particles, vars.inf_life_time) = (true, true);
    });
    recipe
}
/// The same with a random wait.
fn now_and_then(kind: u32, low: f32, high: f32) -> Recipe {
    let mut recipe = Recipe::new(kind);
    recipe.emitter = Box::new(move |vars, _| {
        (vars.inf_particles, vars.inf_life_time) = (true, true);
        (vars.interval_min, vars.interval_max, vars.randomize_interval) = (low, high, true);
    });
    recipe
}

/// One update. Returns what is sent out once.
pub(super) fn update(player: &mut Player, seen: &Seen, dt: f32, held: &mut Held) -> Vec<Emit> {
    let mut state = std::mem::take(&mut player.clothing_punches.items);
    let mut sent = Vec::new();
    let resting = player.pose.state == AnimationState::Idle && !seen.punching;
    state.idle = if resting { state.idle + dt } else { 0. };
    let leaps = player.double_jumps();
    let falls = player.velocity[1] > 0.;
    for (n, leap) in state.leaps.iter_mut().enumerate() {
        // The parasol burns until it lands, the others until their wearer falls.
        *leap = (*leap || leaps) && if n == 2 { !player.grounded } else { !falls };
    }
    clothes(player, seen, &mut state, dt, held, &mut sent);
    hand(player, seen, &mut state, dt, held, &mut sent);
    let jumped = std::mem::take(&mut state.jumped);
    crate::clothing::helicopter::update(player, seen, jumped, &mut state.rand, held);
    // The Aurorasauruses raise dust on a raptor's legs, `AurasaurusRenderObject`.
    let looks = player.looks();
    if looks.iter().any(|id| matches!(id, 13824 | 13826))
        && looks[PANTS] == RAPTOR_LEGS
        && player.grounded
        && player.velocity[0] != 0.
    {
        let back = if player.facing_left { 0. } else { 180. };
        player.effects.spawn(PUFF, seen.body.at(0., 0.), back, 0., 0.);
    }
    (state.rising, state.punched) = (player.velocity[1] < 0., seen.punching);
    player.clothing_punches.items = state;
    sent
}

fn clothes(player: &Player, seen: &Seen, state: &mut State, dt: f32, held: &mut Held, sent: &mut Vec<Emit>) {
    let (looks, body, [sx, sy], dir) = (player.looks(), seen.body, seen.scale, seen.body.dir);
    let [vx, vy] = player.velocity;
    let feet = body.at(0., 0.);
    let middle = [body.middle, player.position[1] + player.size[1] * 0.5];
    let fighter = crate::body_effects::fighter(player);
    let moves = player.velocity != [0.; 2];
    match looks[HAT] {
        // Jack's hat, 140168980. The place jumps about from one update to the next.
        7256 if !fighter => {
            let set = JACK.iter().all(|&(slot, id)| looks[slot] == id);
            let at = if set {
                [feet[0], feet[1].floor()]
            } else {
                [feet[0] + state.rand.float(-10., 10.), feet[1].floor() - 40.]
            };
            let kind = 0x82 + u32::from(set);
            held.push((slot(7256, kind & 1), Emit { target: at, ..Emit::new(kind, at) }, None));
        }
        // Golden Heartthrob Helm, 1401e2200: the rays, which never turn back here.
        9326 => held.push((slot(9326, 0), Emit { angle: 30., ..Emit::new(0x143, body.at(-sx, -30. * sy)) }, None)),
        _ => {}
    }
    // Slithering Slippers, 140083db0. A turn starts the snakes anew.
    if looks[SHOES] == 9420 && player.grounded && player.pose.state != AnimationState::Air {
        let offset = [0., if looks[PANTS] == RAPTOR_LEGS { 1.5 * sy } else { 0. }];
        let angle = if player.facing_left { 180. } else { 10. };
        let emit = Emit { angle, offset, ..Emit::new(0x150, crate::clothing::emitters::slot_place(player)) };
        held.push((slot(9420, player.facing_left.into()), emit, None));
    }
    match looks[SHOES] {
        // MagTron LightCycle, 5.43 `MagTronRenderObject`: blue behind oneself, red behind others.
        6376 if moves && !seen.away => {
            let kind = if player.local { 0x48 } else { 0x49 };
            held.push((slot(6376, 0), Emit::new(kind, crate::clothing::emitters::slot_place(player)), None));
        }
        // Ionic Pulse Cannon Tank, 5.43 `AdditionalNoesShoesRenderObject`: now and then a spark at
        // the muzzle.
        7950 if !seen.away && !player.extra.seat.sitting && looks[SHIRT] != 5088 && state.rand.int(0, 20) == 0 => {
            let [x, y] = crate::clothing::emitters::slot_place(player);
            let at = [x + 10. * dir * sx, y - 2.5 - 11. * sy];
            let along = match seen.target {
                Some(target) => bearing(at, target),
                None if player.facing_left => 180.,
                None => 0.,
            };
            sent.push(Emit::new(0xd3, step(at, along, 13. * sx)));
        }
        _ => {}
    }
    // The dragon masks smoulder between punches, the dragon only at rest, 1401a7480.
    let mask = looks[FACE];
    let dragon = player.body.may_2019 & crate::clothing::transformations::DRAGON_FORM != 0;
    if matches!(mask, 11506 | 11508)
        && !seen.punching
        && looks[SHIRT] != STEALTH_DEVICE
        && player.state[1] & 1 << 10 == 0
        && (if dragon { player.grounded && vx.abs() <= 0.1 } else { !crate::clothing::effects::Motion::of(player).hidden })
    {
        let recipe = dragon.then(|| Recipe {
            emitter: Box::new(|vars, _| vars.particles_per_emission = 1),
            ..Recipe::new(0x41e)
        });
        let offset = crate::clothing::shots::jaws(player);
        held.push((slot(mask, 0), Emit { offset, angle: dir, variant: mask.into(), ..Emit::new(0x41e, feet) }, recipe));
    }
    match looks[BACK] {
        // Cloak of Falling Waters, 5.43 `WaterfallCapeRenderObject`.
        5206 => {
            if !player.grounded && vy > 0. && player.effects.jetting() {
                held.push((slot(5206, 0), Emit { offset: [0., -9.], ..Emit::new(0x22, crate::clothing::emitters::slot_place(player)) }, None));
            }
            if let Some(target) = seen.target.filter(|_| full_type(player) == WATERFALL) {
                let at = [middle[0] + 3. * dir, middle[1]];
                let angle = (target[1] - at[1]).atan2(target[0] - at[0]).to_degrees();
                held.push((slot(5206, 1), Emit { target, angle, scale: sx, ..Emit::new(0x23, crate::clothing::emitters::slot_place(player)) }, None));
            }
        }
        // Greg, The Octopus spits at what is hit, 5.43 `GregTheOctopusRenderObject::Update`.
        9732 if seen.punching && !fighter && player.state[0] & 0x10000 == 0 => {
            if state.spat > 0.25 {
                state.spat = 0.;
                let at = [seen.base[0] - 4. * dir * sx, seen.base[1] - 16. * sy];
                let target = seen.target.unwrap_or(at);
                sent.push(Emit { target, frames: Some([3, 7]), ..Emit::new(0x18f, at) });
            }
            state.spat += dt * super::draws(player) as f32;
        }
        // Cloak of Hoveration, 5.43 `WeirdRenderObject`.
        6758 if moves => {
            let trail = |from: f32, speed: f32| {
                let by = from - speed * 0.3;
                if by.abs() > 36. { 36_f32.copysign(by) } else { by }
            };
            let angle = if player.facing_left { 0. } else { 180. };
            let offset = [trail(0., vx), trail(7., vy)];
            held.push((slot(6758, 0), Emit { angle, offset, ..Emit::new(0x4b, crate::clothing::emitters::slot_place(player)) }, None));
        }
        // Cloud Nine Cape and Golden Sunset Cape, 1402ca6f0.
        id @ (9320 | 9322) if state.leaps[0] => {
            held.push((slot(id, 0), Emit::new(if id == 9320 { 0x13a } else { 0x13d }, feet), None));
        }
        _ => {}
    }
    // Will of the Wild, `MultiStateRenderObject`: one trail for each of its three states.
    if looks[HAIR] == 5712 && !player.dead && !fighter {
        for n in 0..3 {
            if player.state[1] & 1 << (6 + n) != 0 {
                let angle = if player.facing_left { 180. } else { 0. };
                held.push((slot(5712, n), Emit { angle, scale: sx, ..Emit::new(0x3b + n, crate::clothing::emitters::slot_place(player)) }, None));
            }
        }
    }
    // Master Magic is worn in the tenth slot: a circle and sparkles at the feet, 5.43
    // `MasterMagicRenderObject::AddClothingParticles`.
    let magic = player.custom.other;
    if matches!(magic, 12432 | 12434) && !seen.away && !fighter && full_type(player) != 167 {
        let [x, y] = seen.base;
        for (n, kind, low) in [(0, 0x544, 4.), (1, 0x545, 0.)] {
            let emit = Emit { angle: dir, scale: sx, variant: magic.into(), ..Emit::new(kind, [x, y + low]) };
            held.push((slot(magic, n), emit, None));
        }
    }
    let unseen = looks[SHIRT] == STEALTH_DEVICE;
    // Rayman's Hair flies, 5.43 `JumpHairRenderObject`. An undyed head has white blades.
    if looks[HAIR] == 5482 && !player.grounded && vy > 0. && player.effects.jetting() && !fighter {
        let dye = if player.pose.appearance.hair_dye == 0 { u32::MAX } else { player.pose.appearance.hair_dye };
        let tint = [8, 16, 24].map(|n| (dye >> n & 0xff) as f32 / 255.);
        held.push((slot(5482, 0), Emit { tint, offset: [-2., -38.], ..Emit::new(56, crate::clothing::emitters::slot_place(player)) }, None));
    }
    // Two pets with a laser, the Super-Dragon Mask and the Pineapple Superhero.
    if let Some(target) = seen.target.filter(|_| full_type(player) == PET_LASER) {
        let mut ray = |id: u16, x: f32, y: f32| {
            let ([mx, my], side) = (player.pet.mouth(), if player.pet.left { -1. } else { 1. });
            held.push((slot(id, 0), Emit { target, ..Emit::new(0xcb, [mx + x * side, my + y]) }, None));
        };
        match (looks[FACE], looks[HAND]) {
            (7748, _) => ray(7748, 6., -3.),
            (_, 9654) => ray(9654, 3., 2.),
            _ => {}
        }
    }
    // Diamond Dog Sledge, 5.43 `SledgeRenderObject`.
    if looks[SHOES] == 11456 && moves && !seen.away && !unseen {
        let angle = if player.facing_left { 180. } else { 0. };
        held.push((slot(11456, 0), Emit { angle, target: [0.; 2], ..Emit::new(0x417, feet) }, None));
        held.push((slot(11456, 1), Emit { angle: dir, scale: sx, ..Emit::new(0x418, feet) }, None));
    }
    // Eldritch Crossbow, 5.63 1403b2770 to 1403b2a04: a spark each time at its end.
    let seat = &player.extra.seat;
    if looks[HAND] == 10052
        && !unseen
        && !seen.away
        && player.pose.state != AnimationState::Swim
        && !(seat.sitting && seat.item == HIDING_SEAT)
        && !matches!(looks[SHOES], 9136 | 9138 | 7384)
    {
        let front = player.pose.angles[1];
        let along = dir * front + 90.;
        let (sin, cos) = along.to_radians().sin_cos();
        let (x, y) = match sx {
            s if s > 1. => (-6. * cos, 8. * sin - 1.),
            s if s < 1. => (8. * cos, -6. * sin),
            _ => (0., 0.),
        };
        let at = step(step(body.hand(front, 0., 0.), along, 16.), along - 90. * dir, 4.);
        let rand = &mut state.rand;
        sent.push(Emit::new(0x1cb, [at[0] + x + rand.float(-2., 2.), at[1] + y + rand.float(-2., 2.)]));
    }
    match looks[CHEST] {
        // The cursed spirits.
        id @ (9008 | 9010 | 9012 | 9014) if !seen.away && player.pose.state != AnimationState::Swim => {
            let kind = 0x10f + u32::from(id - 9008) / 2;
            held.push((slot(id, 0), Emit { scale: sx, ..Emit::new(kind, crate::clothing::emitters::slot_place(player)) }, None));
        }
        // Harvest Scarf.
        5200 if !fighter => held.push((slot(5200, 0), Emit::new(0x1b, crate::clothing::emitters::slot_place(player)), None)),
        // Silk Scarf and Golden Silk Scarf, 1400833d0; the golden one sheds sparkles (14008ba90).
        id @ (10632 | 10634) => {
            if state.leaps[1] {
                held.push((slot(id, 0), Emit::new(0x281 + u32::from(id == 10634), feet), None));
            }
            state.shed -= dt;
            if id == 10634 && state.shed <= 0. {
                state.shed = 0.3;
                for [x, y] in [[-6., -16.], [-20., 0.], [10., 0.]] {
                    let rand = &mut state.rand;
                    let at = [
                        player.position[0]
                            + rand.float(0., player.size[0])
                            + (x * dir + rand.float(-10., 10.)) * sx,
                        player.position[1] + rand.float(0., player.size[1]) + (y + rand.float(0., 10.)) * sy,
                    ];
                    sent.push(Emit { target: [at[0], at[1] - 60. * sy], ..Emit::new(0x280, at) });
                }
            }
        }
        // Ouroboros Charm, 140168310.
        11232 if charmed(player, seen) => {
            let (every, per) = if moves { (0.1, 3) } else { (0.3, 1) };
            let mut recipe = Recipe::new(0x37b);
            recipe.emitter =
                Box::new(move |vars, _| (vars.interval_max, vars.particles_per_emission) = (every, per));
            let angle = f32::from(u8::from(seen.punching));
            let emit = Emit { angle, scale: sx, ..Emit::new(0x37b, [feet[0], feet[1] - 16. * sy]) };
            held.push((slot(11232, 0), emit, Some(recipe)));
        }
        id @ (12380 | 12388 | 12390) => astral(player, state, id, dt, unseen || fighter, held),
        _ => {}
    }
}

/// The Astral Auras, 140334620: a moon, a ring and sparkles when their wearer appears, and two
/// trails.
fn astral(player: &Player, state: &mut State, id: u16, dt: f32, hidden: bool, held: &mut Held) {
    if hidden || crate::clothing::transformations::form(player).is_some() {
        return;
    }
    let feet = Body::of(player).at(0., 0.);
    if state.appeared != Some(id) {
        (state.appeared, state.appears) = (Some(id), 0.);
    }
    let mut put = |n: u32, kind: u32, up: f32, recipe: Recipe| {
        let angle = if player.facing_left { -1. } else { 1. };
        let emit = Emit { angle, offset: [0., -up], variant: id.into(), ..Emit::new(kind, feet) };
        held.push((slot(id, n), emit, Some(recipe)));
    };
    if state.appears < 1. {
        let age = state.appears;
        state.appears += dt;
        for (n, (kind, up, per, every, life)) in
            [(0x538, 0., 1, 0.35, 0.3), (0x539, 0., 1, 0.4, 0.4), (0x537, 24., 12, 0.4, 1.)].into_iter().enumerate()
        {
            if age >= life {
                continue;
            }
            let mut recipe = Recipe::new(kind);
            recipe.emitter = Box::new(move |vars, _| {
                (vars.particles_per_emission, vars.particles_to_emit, vars.emission_interval) = (per, 1, every);
                (vars.life_time, vars.inf_life_time, vars.inf_particles) = (life, false, true);
                vars.check_particle_num_to_emit = kind == 0x537;
            });
            put(n as u32, kind, up, recipe);
        }
    }
    if player.velocity.iter().any(|v| v.abs() > 0.1) {
        put(3, 0x55a, 14., steady(0x55a, 1, 0.1));
        put(4, 0x55b, 12., steady(0x55b, 1, 0.1));
    }
}

/// Whether the ring and the charm show: not with the espionage device, in bed, on the hiding
/// seat or as something else.
fn charmed(player: &Player, seen: &Seen) -> bool {
    !seen.covered
        && player.looks()[SHIRT] != STEALTH_DEVICE
        && player.extra.seat.item != HIDING_SEAT
        && crate::clothing::transformations::form(player).is_none()
}

fn hand(player: &mut Player, seen: &Seen, state: &mut State, dt: f32, held: &mut Held, sent: &mut Vec<Emit>) {
    let (looks, body, [sx, sy], dir) = (player.looks(), seen.body, seen.scale, seen.body.dir);
    let (id, [vx, vy], ground) = (looks[HAND], player.velocity, player.grounded);
    let unseen = looks[SHIRT] == STEALTH_DEVICE;
    let (feet, base) = (body.at(0., 0.), seen.base);
    let front = player.pose.angles[1];
    let (sits, hides, tile) = {
        let seat = &player.extra.seat;
        (seat.sitting, seat.item == HIDING_SEAT, seat.tile)
    };
    let moves = player.velocity != [0.; 2];
    let begins = seen.punching && std::mem::replace(&mut state.punches, player.clothing_punches.count()) != player.clothing_punches.count();
    let along = dir * front + 90.;
    // A little below the middle of what the wearer hits.
    let low = |by: f32| seen.target.map(|[x, y]| [x, y + by]);
    let follow = |kind: u32, at: [f32; 2], x: f32, y: f32| Emit {
        angle: dir,
        scale: sx,
        offset: [x * dir * sx, y * sy],
        ..Emit::new(kind, at)
    };
    let mut put = |n: u32, emit: Emit, recipe: Option<Recipe>| held.push((slot(id, n), emit, recipe));
    match id {
        // Lembuswana Trident: mist while its wearer stands, 5.43 `MistParticleCallback`.
        13638 if !seen.punching && !moves && !seen.away && !unseen => {
            let [ex, ey] = crate::clothing::shots::Stand::of(player).edge(player);
            let mut recipe = steady(0x68a, 1, 1.5);
            recipe.particle = Box::new(|p, _, rand| {
                (p.life_time, p.blending_mode) = (3., ADDITIVE);
                one(p, "game/particles_large10.rttex", 64., [rand.int(5, 6), 10]);
                alpha(p, &[(0., 1.), (1., 0.)]);
                crate::clothing::emitter_callbacks::scale(p, &[(0., 0.5), (1., 1.)]);
            });
            let offset = [(18. * dir + ex) * sx, (ey - 6.) * sy];
            put(0, Emit { angle: dir, scale: sx, offset, ..Emit::new(0x68a, feet) }, Some(recipe));
        }
        // Falling Shamrock.
        9424 if player.effects.hand_active() && vy >= 0. => put(0, Emit::new(0x14f, crate::clothing::emitters::slot_place(player)), None),
        // Darkest Skull Parasol.
        10186 if !ground && !player.dead && player.pose.state != AnimationState::Swim => {
            let hand = step(body.hand(front, 6., 4.), along, 8.);
            let at = [hand[0], hand[1] - 15. * sy];
            if state.leaps[2] {
                put(0, Emit::new(0x200, at), None);
            }
            if player.effects.hand_active() && vy > 0. {
                put(1, Emit::new(0x202, at), None);
                state.crackle -= dt;
                if state.crackle <= 0. {
                    state.crackle = 0.15;
                    player.sound("audio/burn.wav");
                }
            }
        }
        // Candy Cane Scythe.
        10498 if !unseen && !crate::furniture::sleeping_on_bed(player) => {
            let angle = f32::from(u8::from(player.facing_left));
            let [low, high] = if moves { [0.05, 0.2] } else { [0.3, 0.5] };
            put(0, Emit { angle, ..Emit::new(0x259, crate::clothing::emitters::slot_place(player)) }, Some(now_and_then(0x259, low, high)));
        }
        // Giant Pineapple Pizza Paddle, 5.43 only: a pizza that is not all eaten steams once its
        // wearer has stood for half a second.
        10888 if state.idle >= 0.5 && player.styles.paddle != crate::avatar_styles::PADDLE_CELLS - 1 => {
            state.shed -= dt;
            if state.shed <= 0. {
                state.shed = 0.1;
                let [x, y] = body.hand(front, 13., -10.);
                let x = x + state.rand.float(-4., 4.);
                player.effects.spawn(STINK, [x, y], 0., 0., 0.);
            }
        }
        // Crystal Sword, 5.43 `RenderFrontArm`: four times as often while anything is going on.
        9716 if !seen.covered => {
            state.shed -= dt;
            if state.shed <= 0. {
                state.shed = if player.pose.state != AnimationState::Idle || seen.punching { 0.05 } else { 0.2 };
                let [x, y] = body.at(0., body.lift * sy);
                let by = [state.rand.int(-10, 20) as f32, state.rand.int(-20, 0) as f32];
                player.effects.spawn(CRYSTAL, [x + by[0], y + by[1]], 0., 1., 0.);
            }
        }
        // Zodiac Ring, 14004d950.
        11158 if charmed(player, seen) => {
            let root = body.on_seat(player).shoulder();
            let at = step(root, along, 7.);
            put(0, Emit::new(0x35d, at), None);
            put(1, Emit { angle: 1., ..Emit::new(0x35f, at) }, None);
        }
        // Staff of S'mores, 1400869d0: fire at its tip and a marshmallow for the target.
        11248 if full_type(player) == SMORES => {
            if let Some(target) = low(16.) {
                let (sin, cos) = (dir * front).to_radians().sin_cos();
                let offset = [(12. * cos - 8. * dir) * sx, (12. * sin - 16.) * sy];
                let fire = Emit { offset, ..follow(0x381, base, 0., 0.) };
                let mut recipe = Recipe::new(0x381);
                recipe.emitter =
                    Box::new(|vars, _| (vars.particles_to_emit, vars.check_particle_num_to_emit) = (6, true));
                put(0, fire, Some(recipe));
                put(1, Emit { target, ..follow(0x383, base, -8., -16.) }, None);
            }
        }
        // Healing Beam, 140202530, 1401ea3c0: the beam for as long as the punch lasts.
        13410 => {
            if let Some(target) = low(16.).filter(|_| item_punch(player, OWN)) {
                let at = body.on_seat(player).hand(front, 6., 4.);
                let mut recipe = now_and_then(0x659, 0.1, 0.15);
                recipe.particle = Box::new(move |p, birth, rand| beam(p, birth.emitter, target, rand));
                put(0, Emit { target, ..Emit::new(0x659, at) }, Some(recipe));
            }
        }
        // Lightning Umbrella, 14015fd20.
        11292 => umbrella(player, seen, state, &mut put),
        // Sakura's Revenge, 140100fe0: petals around, behind and under the wearer.
        11298 => {
            if seen.punching {
                put(2, follow(0x3a7, base, 0., 0.), None);
            } else if moves {
                put(1, follow(0x3a6, feet, 0., 0.), None);
            } else {
                put(0, follow(0x3a5, base, 0., 0.), None);
            }
        }
        // Ferryman of the Underworld, 1402d14c0.
        11326 => {
            put(0, follow(0x3ca, [base[0], feet[1]], 0., 0.), None);
            if moves {
                put(1, follow(0x3cb, feet, 0., 0.), None);
            } else if state.idle > 5. {
                put(2, follow(0x3cc, base, 0., 0.), None);
            }
        }
        // Super Slapshot Stick, 1400ffaf0: dust under the puck and a flash where it is struck.
        11358 => {
            if item_punch(player, FROM_HAND) {
                let (at, x) = if sits { (body.on_seat(player).hand(front, 6., 4.), 0.) } else { (feet, 16.) };
                put(1, follow(0x3e0, at, x, 0.), None);
            } else if ground && vx != 0. {
                put(0, Emit { offset: [-5. * dir, 2.], ..follow(0x3e1, feet, 0., 0.) }, None);
            }
        }
        // Black Bow of the Rainbow, 140337960: four arrows a second.
        11380 if item_punch(player, FROM_HAND) => {
            let Some(target) = seen.target else { return };
            let at = if sits && hides {
                tile.map(|v| v as f32 * 32. + 16.)
            } else {
                step(body.on_seat(player).shoulder(), along, 16.)
            };
            put(0, Emit { target, angle: dir, scale: sx, ..Emit::new(0x3e5, at) }, Some(steady(0x3e5, 1, 0.25)));
        }
        // Turkey Float: a stream of confetti from the mouth, 5.43 `TurkeyFloatRenderObject`.
        11354 if item_punch(player, CONFETTI) => {
            let Some(aim) = seen.target else { return };
            let root = body.on_seat(player).hand(front, 0., 0.);
            let [x, y] = step([0.; 2], bearing(root, aim), if sy >= 1. { 16. } else { 10. });
            let target = [aim[0] + state.rand.float(-8., 8.), aim[1] + state.rand.float(-8., 8.)];
            put(0, Emit { target, ..Emit::new(0x3e4, [root[0] + x / sx, root[1] + y * sy]) }, None);
        }
        // Mystic Bow and its golden sister, 140164bb0.
        11440 | 11442 => {
            let variant = i32::from(id);
            if id == 11442 {
                put(0, Emit { offset: [0., -8.], ..follow(0x3f7, base, 0., 0.) }, None);
            }
            if let Some(target) = seen.target.filter(|_| item_punch(player, FROM_HAND)) {
                let hand = body.on_seat(player).hand(front, 6., 4.);
                let at = step(hand, bearing(hand, target), 16.);
                put(1, Emit { variant, offset: [0., -8.], ..follow(0x3fb, base, 0., 0.) }, None);
                put(2, Emit { variant, scale: sx, ..Emit::new(0x3fa, at) }, None);
                // `AddArrowParticle` runs while drawing: it asks for an arrow every quarter of a
                // second of that, and gets one when the last emitter is through.
                for _ in 0..super::draws(player) {
                    if state.drawn < 0.25 - 1e-4 {
                        state.drawn += dt;
                    } else {
                        state.drawn = 0.;
                        sent.push(Emit { target, variant, angle: dir, waits: true, ..Emit::new(0x3f3, at) });
                    }
                }
            } else {
                state.drawn = 0.25;
            }
            if vx.abs() >= 0.1 {
                put(3, Emit { variant, ..follow(0x3f5, feet, 0., 0.) }, None);
                put(4, Emit { variant, ..follow(0x3f6, feet, 0., 0.) }, None);
            }
        }
        // Mr. Grownopoly's Suitcase, 1401641b0.
        11710 => {
            if let Some(target) = low(16.).filter(|_| item_punch(player, OWN)) {
                // `OnPunchStart` throws one; the next punch none while that emitter still runs.
                put(0, Emit { target, runs_on: !begins, ..follow(0x470, base, -8., -16.) }, None);
            }
            if moves {
                put(1, follow(0x46f, base, -8., -4.), None);
            }
        }
        // Black Tie Baller Cane, 140337b10: a ring and sparkles after the swing.
        13484 => {
            let swings = item_punch(player, OWN);
            state.ended = match state.ended {
                _ if swings => Some(0.),
                Some(since) if since + dt <= 0.2 => Some(since + dt),
                _ => None,
            };
            if !swings && state.ended.is_some() && !seen.away && (!unseen || sits) {
                put(0, follow(0x678, base, 0., 0.), None);
                put(1, follow(0x677, base, 0., -16.), None);
            }
        }
        // Microphone Madness: notes from the mouth, 5.43 `MicrophoneStaffMadnessRenderObject`.
        13188 => {
            if let Some(target) = seen.target.filter(|_| item_punch(player, OWN)) {
                let low = if looks[SHOES] == 7384 && looks[PANTS] != 0xd88 { 6. } else { 0. };
                let [x, y] = if sits { base } else { body.at(0., body.lift) };
                let face = if sits { [0.; 2] } else { player.pose.head.map(|v| v * 0.5) };
                let at = [x + face[0] + 6. * dir * sx, y + face[1] - low - 18. * sy];
                put(0, Emit { target, ..Emit::new(0x62e, at) }, None);
            }
        }
        // Soul Harvester's Scythe: shreds where it flies, 5.43 `EmitProjectileTrailParticle`.
        13828 => {
            if let Some(at) = crate::clothing::aimed::scythe(player) {
                let mut recipe = steady(0x6a2, 3, 0.1);
                recipe.particle = Box::new(move |p, _, rand| {
                    p.life_time = 0.75;
                    p.initial_velocity = [0., rand.float(-2., 2.) * -rand.float(20., 30.)];
                    alpha(p, &[(0., 1.), (1., 0.)]);
                    crate::clothing::emitter_callbacks::scale(p, &[(0., 0.5), (1., 1.)]);
                    let turn = [(0., rand.float(-90., 90.)), (1., rand.float(-90., 90.))];
                    p.curves.push(Curve { field: Field::Angle, keys: turn.map(|(t, v)| (t, [v, 0., 0., 0.])).to_vec() });
                    p.world_pos[1] += rand.int(-16, 16) as f32 * sy;
                    one(p, "game/particles9.rttex", 32., [rand.int(11, 13), 20]);
                });
                put(0, Emit { scale: sx, ..Emit::new(0x6a2, at) }, Some(recipe));
            }
        }
        // The Bussin' Swords swirl through a punch, 5.43 `DefaultBussinSwordRenderObject::EmitSwirl`.
        // Nothing switches it off: after the punch the emitter has its tenth of a second left.
        13486 | 13488 | 13490 | 13492 | 13494 if !seen.away => {
            state.swirl = if item_punch(player, OWN) { 0.1 } else { state.swirl - dt };
            if state.swirl <= 0. {
                return;
            }
            let mut recipe = steady(0x670, 1, 0.35);
            let row = 2 + crate::clothing::own_punches::fruit_row(id);
            let left = dir < 0.;
            recipe.particle = Box::new(move |p, _, _| {
                (p.life_time, p.initial_scale, p.flip_x) = (0.35, [1.5; 2], left);
                p.anim_frame_interval = 0.05;
                let frames = (0..7).map(|n| [n, row]);
                crate::clothing::emitters::paint(p, "game/particles_large10.rttex", 64., frames);
            });
            put(0, Emit::new(0x670, [feet[0] + 12. * dir * sx, feet[1] - 16. * sy]), Some(recipe));
        }
        // Sparkling Sticks, 140085ba0 and 14007cd80.
        14144 if vx.hypot(vy) > 0.1 && !seen.away && !unseen => put(0, Emit::new(0, feet), Some(sparks([sx, sy]))),
        _ => {}
    }
}

/// `HealBeamRenderObject::EmitProjectile`, 5.43: one picture stretched from the hand to just past
/// the target.
fn beam(p: &mut ParticleSettings, from: [f32; 2], target: [f32; 2], rand: &mut Rand) {
    let [x, y] = [0, 1].map(|i| target[i] + rand.float(-10., 10.) - from[i]);
    let length = (x.hypot(y) + 32.) / 32. * 0.5;
    (p.life_time, p.vel_relative_to_emitter) = (0.5, true);
    p.initial_angle = y.atan2(x).to_degrees();
    p.initial_scale = [length, 1.];
    let keys = [(0., [length, 1.]), (0.5, [length * 2., 2.]), (1., [length * 2., 2.])];
    p.curves.push(Curve { field: Field::Scale, keys: keys.map(|(t, [x, y])| (t, [x, y, 0., 0.])).to_vec() });
    alpha(p, &[(0., 1.), (0.5, 1.), (1., 0.)]);
    (p.render_alignment, p.blending_mode, p.flip_y) = (LEFT_CENTER, ADDITIVE, x > 0.);
    one(p, "game/particles10.rttex", 32., [2, 21]);
}

fn sparks([sx, sy]: [f32; 2]) -> Recipe {
    let mut recipe = Recipe::new(0);
    recipe.emitter = Box::new(|vars, rand| {
        (vars.particles_per_emission, vars.emission_interval) = (rand.int(5, 10), 0.05);
        (vars.inf_particles, vars.inf_life_time) = (true, true);
    });
    recipe.particle = Box::new(move |p, _, rand| {
        let speed = rand.float(5., 15.);
        let side = if rand.int(0, 2) == 0 { -16. } else { 16. };
        p.life_time = 1.;
        p.initial_velocity = [rand.float(-1., 1.) * speed, rand.float(-1., 1.) * speed];
        p.initial_angle = rand.float(-45., 0.);
        p.initial_scale = [1.5; 2];
        p.world_pos[0] += (side + rand.float(-2., 2.)) * sx;
        p.world_pos[1] += (rand.float(-2., 2.) - 16.) * sy;
        alpha(p, &[(0., 1.), (0.3, 1.), (0.9, 0.)]);
        // They start to sink after a while; the original lets that grow over the first half.
        (p.gravity_vector, p.use_gravity) = ([0., speed * 0.25], true);
        one(p, "game/particles11.rttex", 32., [rand.int(5, 8), 10]);
    });
    recipe
}

/// A flash at the tip for a punch or a jump, sparkles at rest, and a bolt for its own punch.
fn umbrella(player: &Player, seen: &Seen, state: &State, put: &mut impl FnMut(u32, Emit, Option<Recipe>)) {
    let (body, [_, sy], dir) = (seen.body, seen.scale, seen.body.dir);
    let vy = player.velocity[1];
    let (rises, leaps) = (vy < 0., player.double_jumps());
    let arm: f32 = if player.grounded { -90. } else { 180. };
    let hand = body.hand(arm, 6., 4.);
    let (sin, cos) = (arm.abs() - 90.).to_radians().sin_cos();
    let tip = [hand[0] + cos * dir * 30. * sy, hand[1] - sin * 30. * sy];
    let sets_off = seen.punching && !state.punched || rises && !state.rising || leaps;
    // Both are only ever turned on, and run until they are over.
    put(0, Emit { angle: dir, runs_on: !sets_off, ..Emit::new(0x39b, tip) }, None);
    put(2, Emit { angle: dir, runs_on: !leaps, ..Emit::new(0x3ae, tip) }, None);
    if let Some(target) = seen.target.filter(|_| full_type(player) == LIGHTNING) {
        let body = body.on_seat(player);
        let body = Body { bottom: body.bottom - 4., ..body };
        let along = dir * player.pose.angles[1] + 90.;
        let end = step(body.hand(player.pose.angles[1], 6., 4.), along, 42. * sy);
        let at = step(end, along - 90. * dir, 3.);
        put(1, Emit { angle: dir, ..Emit::new(0x39c, at) }, Some(steady(0x39c, 15, 0.3)));
        put(3, Emit { target, angle: dir, ..Emit::new(0x39a, at) }, None);
    } else if !sets_off && player.pose.state != AnimationState::Swim {
        // In the air those that burn already go on, and none begin.
        let middle = [body.middle, player.position[1] + player.size[1] * 0.5];
        let runs_on = vy != 0.;
        put(1, Emit { angle: dir, runs_on, ..Emit::new(0x39c, middle) }, Some(steady(0x39c, 5, 1.)));
    }
}

#[cfg(test)]
#[path = "item_emitters_tests.rs"]
mod tests;
