// SPDX-License-Identifier: MIT
//! Shots, rays and muzzle flashes of worn items whose class starts one of the numbered emitters
//! when a punch begins (`OnPunchStart`) and moves it along while the punch lasts (`UpdatePunch`).
//!
//! Read in the 5.63 runtime dump and the named 5.43 sources; the class is named at each item, with
//! the 5.63 function where a number was taken from it. The looks of the particles are in the
//! kinds' own table. Nothing was compared with the running game.
use crate::{
    avatar::Player,
    clothing::own_punches::Sent,
    emotes::Rand,
    particle_v2::{Emit, Recipe},
    punch_effects::{Body, bearing, step},
};
use std::sync::Arc;

const ARM_BLADES: u16 = 12300;
const COMIDA_CRUSHER: u16 = 11872;
const CELESTIUS: u16 = 12242;
const GARUDA_AXE: u16 = 12356;
const GREAT_BALL: u16 = 12180;
const HALO: u16 = 12642;
const ROYAL_HALO: u16 = 12644;
const BOILED_SCEPTER: u16 = 11786;
const DIGITAL_BOW: u16 = 11438;
const LIGHTNING_BOOTS: [u16; 2] = [12344, 12346];
const DRAGON_MASKS: [u16; 2] = [11506, 11508];
const NIAN: u16 = 13058;
const OILLIPHEIST: u16 = 13322;
const WAAY_CANNON: u16 = 12402;
const OWNER_CHAINS: [u16; 2] = [13396, 13398];
const DISCO_FEVER: u16 = 12990;
const ICICLE_LANCE: u16 = 12886;
const FREEZE_RAY: u16 = 14082;
const MINOKAWA: u16 = 12640;
const GROWBY: u16 = 11534;
const GROWMLIN: u16 = 12416;
const SNOW_CONE: u16 = 11460;
const CARING_BEAR: u16 = 13118;
const SHAMROCK_STAFF: u16 = 13326;
const PINK_CROCODILE: u16 = 12286;
const GALE: [u16; 2] = [12246, 12248];
const SCIMITAR: u16 = 12230;
const ICE_SCYTHE: u16 = 11464;
const LASER_DRILL: u16 = 12024;
const MANTA_RAY: u16 = 12232;
const GUITAR: u16 = 12992;
const GLASS_SCEPTERS: [u16; 2] = [13114, 13136];
const VENGEANCE: u16 = 12658;

pub(super) const SHIRT: usize = 1;
const PANTS: usize = 2;
pub(super) const SHOES: usize = 3;
pub(super) const STEALTH_DEVICE: u16 = 10048;
/// Shoes that turn the wearer into a robot, and the trousers that keep it low.
pub(super) const GROWFORMER: u16 = 7384;
pub(super) const LOW_PANTS: u16 = 0xd88;
const TALL_PANTS: u16 = 0x1896;
pub(super) const HIDING_SEAT: u16 = 0x644;
/// Of `charFlags2`.
const SWIMS: u32 = 1 << 10;

/// What punches remember here.
#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    /// A punch has begun and the arms have not rested since.
    busy: bool,
    /// Where the Fist of Vengeance opened its portal, and what it struck last.
    portal: Option<[[f32; 2]; 2]>,
}

/// Where things of an avatar are counted from.
#[derive(Clone, Copy)]
pub(super) struct Stand {
    pub body: Body,
    pub feet: [f32; 2],
    pub scale: [f32; 2],
    pub dir: f32,
}
impl Stand {
    pub fn of(player: &Player) -> Self {
        let body = Body::of(player);
        Self { body, feet: [body.middle, body.bottom], scale: body.scale, dir: body.dir }
    }
    /// `CalculateEdgeCasesOffset` 1403fb9e0: how far the body is moved, or the way to its place on a seat.
    pub fn edge(&self, player: &Player) -> [f32; 2] {
        match crate::furniture::chair_position(player) {
            Some(_) if player.extra.seat.item == HIDING_SEAT => {
                let [x, y] = player.extra.seat.tile.map(|v| v as f32 * 32. + 16.);
                [x - self.feet[0], y - 4. - self.feet[1]]
            }
            Some([x, y]) => [x - self.feet[0], y - self.feet[1]],
            None => [0., self.body.lift],
        }
    }
    /// The same of what the avatar rides: its own height is taken off (140104200, 14008ce70).
    pub fn ridden(&self, player: &Player) -> [f32; 2] {
        if player.extra.seat.sitting { self.edge(player) } else { [0.; 2] }
    }
    pub fn sized(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        [x * self.scale[0], y * self.scale[1]]
    }
    pub fn from_feet(&self, by: [f32; 2]) -> [f32; 2] {
        add(self.feet, by)
    }
    /// The feet, or the place where a sitting avatar sits.
    pub fn base(&self, player: &Player) -> [f32; 2] {
        crate::furniture::chair_position(player).unwrap_or(self.feet)
    }
}

pub(super) fn add(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] + b[0], a[1] + b[1]]
}
fn growformed(player: &Player) -> bool {
    player.looks()[SHOES] == GROWFORMER && !player.extra.seat.sitting
}
/// `GetFireSpot` of two guns, `long` ahead of the shoulder (Freeze Ray 1401ed3a0).
pub(super) fn muzzle(player: &Player, target: [f32; 2], long: f32) -> [f32; 2] {
    let stand = Stand::of(player);
    let body = stand.body.on_seat(player);
    let hand = body.hand(player.pose.angles[1], 6., 4.);
    let [x, y] = body.hand(body.arm(hand, target), long, 4.);
    let worn = player.looks();
    let low = worn[SHOES] == GROWFORMER && worn[SHIRT] != STEALTH_DEVICE && worn[PANTS] != LOW_PANTS;
    [x, y - stand.scale[1] * if low { 7. } else { 1. }]
}
/// The Oillipheist's snout from the feet (`GetFireOffsetFlash`).
fn snout(player: &Player, stand: &Stand) -> [f32; 2] {
    let (swims, [ex, ey]) = (player.state[1] & SWIMS != 0, stand.ridden(player));
    let [x, y] = stand.sized(if swims { [22. * stand.dir, -8.] } else { [24. * stand.dir, -12.] });
    if swims && !player.extra.seat.sitting {
        return [x, y];
    }
    let legs = if player.looks()[PANTS] == TALL_PANTS { 3. * stand.scale[1] } else { 0. };
    [x + ex, y + ey + legs]
}
/// The mouth of a dragon mask from the feet, or of the dragon (`UpdateParticles` 1401a7480).
pub(super) fn jaws(player: &Player) -> [f32; 2] {
    let stand = Stand::of(player);
    if player.body.may_2019 & super::transformations::DRAGON_FORM != 0 {
        return stand.sized([23.5 * stand.dir, -18.]);
    }
    let [ex, ey] = stand.edge(player);
    let low = if player.looks()[SHOES] == GROWFORMER { 6. } else { 0. };
    let [x, y] = stand.sized([3. * stand.dir, -15.]);
    [x + ex, y + ey - low]
}
/// Where the guitar is struck (`CalculateGuitarFirePos` 14016a3a0).
fn strings(player: &Player, stand: &Stand) -> [f32; 2] {
    let worn = player.looks();
    let low = growformed(player) && worn[PANTS] != LOW_PANTS && worn[SHIRT] != STEALTH_DEVICE;
    let hand = stand.body.on_seat(player).hand(player.pose.angles[1], 6., 4.);
    let lift = if low { -6. * stand.scale[1].round() } else { 0. };
    add(hand, [20. * stand.dir * stand.scale[0], 8. * stand.scale[1] + lift])
}
/// The ray of the Mine Laser Drill. It leans 15 degrees towards anything that is not level with it.
fn drill(player: &Player, stand: &Stand, target: [f32; 2]) -> [f32; 2] {
    let seat = &player.extra.seat;
    let dir = if seat.sitting && seat.item == HIDING_SEAT {
        if target[0] < stand.feet[0] { -1. } else { 1. }
    } else {
        stand.dir
    };
    let [ex, ey] = stand.edge(player);
    let [x, y] = stand.sized([18. * dir + ex, ey - 9. - if growformed(player) { 6. } else { 0. }]);
    let line = bearing(stand.body.hand(player.pose.angles[1], 6., 4.), target);
    let line = if line > 180. { line - 360. } else { line };
    let lean = if (15. ..165.).contains(&line.abs()) { line.signum() } else { 0. };
    stand.from_feet([x - 2. * dir * lean * stand.scale[0], y + 5. * lean * stand.scale[0]])
}
/// Where the ray of the Mine Laser Drill ends in the air, with no block behind (5.63 140148e5d).
pub fn point(player: &Player, kind: u8) -> Option<Emit> {
    let target = player.pose.interaction.as_ref().filter(|a| !a.build)?.target;
    (super::own_punches::puncher(player, kind) == LASER_DRILL).then(|| Emit { target, ..Emit::new(0x4de, target) })
}
/// The mouth of the Waay Chivo Cannon and where its smoke rises (140055950, 140061bb0).
fn cannon(player: &Player, stand: &Stand) -> [[f32; 2]; 2] {
    let worn = player.looks();
    let root = match crate::furniture::chair_position(player) {
        Some([x, y]) => [x, y + if worn[SHOES] == GROWFORMER { 6. } else { 0. }],
        None => stand.from_feet([0., stand.body.lift * stand.scale[1]]),
    };
    let low = match (worn[PANTS], worn[SHOES]) {
        (_, GROWFORMER) => -6.,
        (TALL_PANTS, _) => -3.,
        _ => 0.,
    };
    [[24., -20.], [-6., -8.]].map(|[x, y]| add(root, stand.sized([x * stand.dir, y + low])))
}
pub(super) fn tile_centre(at: [f32; 2]) -> [f32; 2] {
    at.map(|v| (v / 32.).floor() * 32. + 16.)
}

/// `OnPunchStart`. False for an item that is not here. `count` is `m_punchCount` with this punch.
pub(super) fn start(
    player: &mut Player,
    item: u16,
    target: [f32; 2],
    count: i32,
    rand: &mut Rand,
    out: &mut Sent,
) -> bool {
    let first = !std::mem::replace(&mut player.clothing_punches.shots.busy, true);
    let stand = Stand::of(player);
    let (feet, dir, [sx, sy]) = (stand.feet, stand.dir, stand.scale);
    let edge = stand.edge(player);
    let aimed = |kind: u32, at: [f32; 2]| Emit { target, angle: dir, scale: sx, ..Emit::new(kind, at) };
    let from_edge = |up: f32| stand.from_feet(stand.sized([edge[0], edge[1] - up]));
    let pet = player.pet.pos;
    let mut send = |emit: Emit| out.0.push((None, emit));
    match item {
        ARM_BLADES => send(Emit { scale: 1., ..aimed(0x51a, from_edge(0.)) }),
        // Both: sixteen pixels ahead of the chest.
        CELESTIUS | GARUDA_AXE => {
            let from = from_edge(16.);
            let line = bearing(from, target);
            let at = step(from, line, 16. * sx);
            let (kind, angle) = if item == CELESTIUS { (0x4f8, line) } else { (0x529, dir) };
            send(Emit { angle, scale: 1., ..aimed(kind, at) });
        }
        COMIDA_CRUSHER => {
            let by = [rand.float(-3., 3.) + dir * rand.float(-6., 18.), rand.float(-6., 6.) + rand.float(-8., 8.)];
            let at = add(from_edge(16.), stand.sized(by));
            let target = [target[0], target[1] + rand.float(-8., 8.)];
            send(Emit { target, angle: bearing(at, target), scale: 1., ..aimed(0x4bd, at) });
        }
        // 1402345b2: from where the ball follows, not from the pet's own place.
        GREAT_BALL if player.pet.item == GREAT_BALL => send(Emit { angle: 0., ..aimed(0x4eb, player.pet.follower_at()) }),
        HALO | ROYAL_HALO => {
            let offset = stand.sized([edge[0], edge[1] - 36.]);
            let frames = Some([1, if item == HALO { 8 } else { 11 }]);
            send(Emit { offset, frames, ..aimed(0x567, feet) });
        }
        BOILED_SCEPTER => {
            let offset = [0., stand.body.lift];
            send(Emit { offset, scale: 1., ..aimed(0x48e, [feet[0], feet[1] - 16.]) });
            send(Emit { offset, angle: -dir, scale: 1., ..aimed(0x48d, feet) });
        }
        DIGITAL_BOW => {
            let body = stand.body.on_seat(player);
            let arm = body.arm(body.shoulder(), target);
            let at = match &player.extra.seat {
                seat if seat.sitting && seat.item == HIDING_SEAT => seat.tile.map(|v| v as f32 * 32. + 16.),
                _ => step(body.shoulder(), dir * arm + 90., 16.),
            };
            send(aimed(0x3ef, at));
        }
        _ if LIGHTNING_BOOTS.contains(&item) => {
            let offset = [-8. * dir * sx, -16. * sy];
            let target = [target[0], target[1] + 16. * sy];
            send(Emit { target, offset, variant: item.into(), ..aimed(0x51f, stand.base(player)) });
        }
        OILLIPHEIST => {
            let at = stand.from_feet(add(snout(player, &stand), [6. * dir * sx, 0.]));
            send(Emit { angle: bearing(at, target), scale: 1., ..aimed(0x630, at) });
        }
        // 5.43 1406b8a20: one cloud of six. The offset counts twice until `UpdatePunch` sets the
        // place, and stays twice in it after. The flash where it hits nothing (0x54f) needs the
        // tile and is missing.
        WAAY_CANNON => {
            let [_, smoke] = cannon(player, &stand);
            let offset = [smoke[0] - feet[0] - 6. * dir * sx, smoke[1] - feet[1] - 8. * sy];
            let recipe = Recipe {
                emitter: Box::new(|vars, _| {
                    (vars.particles_per_emission, vars.particles_to_emit, vars.life_time) = (6, 1, 0.35);
                    (vars.inf_particles, vars.check_particle_num_to_emit) = (true, true);
                }),
                ..Recipe::new(0x54e)
            };
            let angle = if dir < 0. { 1. } else { 0. };
            let emit = Emit { offset, rides: true, angle, scale: 1., ..aimed(0x54e, feet) };
            out.0.push((Some(Arc::new(recipe)), emit));
        }
        _ if OWNER_CHAINS.contains(&item) => {
            send(Emit { variant: item.into(), ..aimed(0x650, from_edge(8.)) });
        }
        DISCO_FEVER => {
            let hand = stand.body.on_seat(player).hand(player.pose.angles[1], 6., 4.);
            send(Emit { scale: 1., ..aimed(0x5de, hand) });
        }
        // Eight pixels ahead of the chest and up to eight beside the line.
        ICICLE_LANCE => {
            let [x, y] = stand.base(player);
            let line = bearing([feet[0], feet[1] - 16. * sy], target);
            let from = [x, y + (stand.body.lift - 16.) * sy];
            let at = step(step(from, line, 8. * sx.hypot(sy)), line - 90., rand.float(-8., 8.));
            send(aimed(0x5d8, at));
        }
        SNOW_CONE if player.pet.item == item => send(aimed(0x406, pet)),
        // `projectileOriginOffset` 141a5c0d0.
        SHAMROCK_STAFF if player.pet.item == item => send(aimed(0x642, [pet[0], pet[1] - 7.])),
        PINK_CROCODILE if player.pet.item == item => send(aimed(0x517, pet)),
        CARING_BEAR => {
            let at = stand.from_feet(add(stand.sized(edge), [-13. * dir * sx, -9. * sy]));
            send(Emit { toggle: count & 1 == 0, ..aimed(0x602, at) });
        }
        _ if GALE.contains(&item) => {
            // Only the first punch in a row stirs the wind.
            if first {
                let seat = &player.extra.seat;
                let by = match (seat.sitting, seat.item) {
                    (true, HIDING_SEAT) => [-12., -8.],
                    (true, _) => [-4., -12.],
                    _ => [0., -12.],
                };
                let at = add(add(stand.base(player), [0., stand.body.lift]), stand.sized(by));
                send(aimed(0x508, at));
                send(aimed(0x507, at));
            }
        }
        SCIMITAR => send(Emit { toggle: count & 1 == 0, scale: 1., ..aimed(0x509, from_edge(16.)) }),
        ICE_SCYTHE => {
            let worn = player.looks();
            let low = match (worn[PANTS], worn[SHOES]) {
                (pants, GROWFORMER) if pants != LOW_PANTS => -6.,
                (TALL_PANTS, _) => -3. * sy,
                _ => 0.,
            };
            let at = stand.from_feet(add(edge, [4. * dir * sx, (low - 32. * sx) * sy]));
            send(aimed(0x40a, at));
            send(aimed(0x40b, at));
        }
        _ if GLASS_SCEPTERS.contains(&item) => {
            let sits = player.extra.seat.sitting;
            let root = add(stand.base(player), [0., stand.body.lift]);
            // The picture of the beam takes turns; the original goes by the clock.
            let frames = Some([23 + (count & 1), 11]);
            let lines = stand.sized(if sits { [-6., -29.] } else { [-2. * dir, -28.] });
            send(Emit { frames, scale: 1., ..aimed(0x5fd, add(root, lines)) });
            // `m_bEmitFirstPunch`.
            if first {
                send(Emit { scale: 1., ..aimed(0x5ff, add(root, [0., -28. * sy])) });
            }
        }
        VENGEANCE => {
            let opened = player.clothing_punches.shots.portal.map_or(target, |[at, _]| at);
            player.clothing_punches.shots.portal = Some([opened, target]);
        }
        _ => return held_only(item),
    }
    true
}

/// Items that only have something burning for as long as the punch lasts.
fn held_only(item: u16) -> bool {
    DRAGON_MASKS.contains(&item)
        || matches!(item, NIAN | FREEZE_RAY | MINOKAWA | GROWBY | GROWMLIN | LASER_DRILL | MANTA_RAY | GUITAR)
}

/// `UpdatePunch`: what burns while item `item` strikes, each with a number of its own. An emitter
/// that is not asked for again stops, as `OnPunchStop` makes it.
pub(super) fn lasting(player: &Player, item: u16, target: [f32; 2]) -> Vec<(u32, Emit)> {
    let stand = Stand::of(player);
    let (feet, dir, [sx, sy]) = (stand.feet, stand.dir, stand.scale);
    let at = |kind: u32, at: [f32; 2]| Emit { target, angle: dir, ..Emit::new(kind, at) };
    let pet = player.pet.pos;
    // Of a pet that turns to what its owner strikes.
    let turned = if target[0] < pet[0] { -1. } else { 1. };
    match item {
        _ if DRAGON_MASKS.contains(&item) => {
            vec![(8, Emit { offset: jaws(player), variant: item.into(), ..at(0x41f, feet) })]
        }
        NIAN => {
            let [ex, ey] = if player.state[1] & SWIMS != 0 { [0.; 2] } else { stand.ridden(player) };
            vec![(8, Emit { offset: [18. * dir * sx + ex, -12. * sy + ey], ..at(0x5f2, feet) })]
        }
        OILLIPHEIST => vec![(8, Emit { offset: snout(player, &stand), ..at(0x62f, feet) })],
        WAAY_CANNON => {
            let angle = if dir < 0. { 1. } else { 0. };
            vec![(8, Emit { angle, ..at(0x54c, cannon(player, &stand)[0]) })]
        }
        FREEZE_RAY => vec![(8, Emit { frames: Some([1, 12]), ..at(0x433, muzzle(player, target, 12.)) })],
        // 1401aa230: only the bird that flies beside its owner shoots.
        MINOKAWA if player.pet.item == item && matches!(player.custom.minokawa, 1 | 2) => {
            let ([x, y], left) = (player.pet.follower_at(), player.pet.follower_left());
            let from = [x + if left { -4. } else { 4. }, y - 8.];
            vec![(8, at(0x58d, from)), (9, at(0x58e, from))]
        }
        GROWBY if player.pet.item == item => {
            let from = [pet[0], pet[1] - 8. * sy];
            vec![(8, at(0x428, from)), (9, at(0x429, from))]
        }
        GROWMLIN if player.pet.item == item => {
            let from = [pet[0] + 16. * turned, pet[1] - 10.];
            vec![(8, at(0x428, from)), (9, at(0x429, from))]
        }
        _ if GALE.contains(&item) => {
            let from = stand.from_feet([24. * dir * sx, stand.body.lift - 34. * sx]);
            vec![(8, Emit { target: tile_centre(target), ..at(0x505, from) })]
        }
        LASER_DRILL => vec![(8, at(0x4dd, drill(player, &stand, target)))],
        // `firespotOffset` 141a5c3b0.
        MANTA_RAY if player.pet.item == item => {
            let from = [pet[0] + 3. * turned, pet[1] - 22.];
            vec![(8, at(0x500, from)), (9, at(0x4ff, from)), (10, at(0x501, from))]
        }
        GUITAR => vec![(8, at(0x5e5, strings(player, &stand)))],
        // 140313350: the gate stays where the first blow fell and the bats fly out of it.
        VENGEANCE => {
            let [gate, _] = player.clothing_punches.shots.portal.unwrap_or([target; 2]);
            let gate = |kind: u32| Emit { target: gate, offset: GATE, ..at(kind, gate) };
            vec![(8, gate(0x584)), (9, gate(0x585)), (10, Emit { offset: [0.; 2], ..gate(0x583) })]
        }
        _ => Vec::new(),
    }
}
/// `portalOffset` 141a5c7a8.
const GATE: [f32; 2] = [0., -32.];

/// `OnPunchStop`: on every frame in which nobody strikes.
pub(super) fn rest(player: &mut Player) {
    let state = std::mem::take(&mut player.clothing_punches.shots);
    if let Some([_, last]) = state.portal.filter(|_| !player.dead && !player.invisible) {
        let emit = Emit { offset: GATE, variant: 1, ..Emit::new(0x584, last) };
        let emit = super::punches::finish(player, emit);
        player.v2.emit(emit);
    }
}

#[cfg(test)]
#[path = "shots_tests.rs"]
mod tests;
