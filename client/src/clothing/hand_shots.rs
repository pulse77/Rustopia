// SPDX-License-Identifier: MIT
//! Muzzles, rays and notes of hand items and two artifacts that go on for as long as the punch
//! lasts, and the salvo of the Rose Rifle.
//!
//! Read in the 5.63 runtime dump and the named 5.43 sources; the class is named at each item. The
//! looks are in the kinds' own table. Nothing was compared with the running game.
//!
//! The vines and fists of the Growing Guardian Gauntlets (0x4ae, 0x4af) are not here: both versions
//! move these emitters along with the punch, but nothing ever starts them.
use super::{
    aimed::wave,
    own_punches::Sent,
    shots::{GROWFORMER, HIDING_SEAT, LOW_PANTS, SHOES, Stand, add},
};
use crate::{
    avatar::Player,
    clothing::transformations,
    particle_v2::Emit,
    punch_effects::{Body, bearing, step},
};

const ROSE_RIFLE: u16 = 10626;
pub(super) const TONFAS: [u16; 5] = [10952, 10954, 10956, 10958, 10960];
const PIG: u16 = 10958;
const SPIDER_SNIPER: u16 = 11312;
const HARP: u16 = 11718;
const PHASERS: u16 = 12014;
const MIGHTY_GAUNTLETS: u16 = 12374;
pub(super) const MASTER_MAGIC: [u16; 2] = [12432, 12434];
const STREET_RABBIT: u16 = 12868;
const DAGGER_OF_TIME: u16 = 13190;
pub(super) const JELLYFISH: u16 = 13268;

/// The only kind whose net id is not one: it says which symbol is thrown.
pub const SYMBOL: u32 = 0x546;
/// `PUNCH_TYPE_CUSTOMIZED_PUNCH_FROM_HAND`.
pub(super) const FROM_HAND: u8 = 111;
const HAND: usize = 5;
const PANTS: usize = 2;

/// On the Growformer's legs the hands hang six pixels lower.
fn low(player: &Player) -> f32 {
    let worn = player.looks();
    let low = worn[SHOES] == GROWFORMER && worn[PANTS] != LOW_PANTS && !player.extra.seat.sitting;
    if low { -6. } else { 0. }
}
fn hidden(player: &Player) -> Option<[f32; 2]> {
    let seat = &player.extra.seat;
    (seat.sitting && seat.item == HIDING_SEAT).then(|| seat.tile.map(|v| v as f32 * 32. + 16.))
}
/// `TransformItemsRenderObject::State::IsTransformed`, and that of the tonfas.
fn transformed(player: &Player) -> bool {
    transformations::form(player).is_some()
}

/// `OnPunchStart`. False for an item that is not here.
pub(super) fn start(player: &Player, item: u16, target: [f32; 2], count: i32, out: &mut Sent) -> bool {
    if !MASTER_MAGIC.contains(&item) {
        return matches!(item, HARP | PHASERS | STREET_RABBIT | MIGHTY_GAUNTLETS | DAGGER_OF_TIME | JELLYFISH)
            || TONFAS.contains(&item);
    }
    // 12432 and 12434: a symbol from the chest, one of three in turn, and a flash at the feet.
    let (stand, variant) = (Stand::of(player), i32::from(item));
    let lift = stand.body.lift;
    let from = stand.from_feet([0., lift - 16.]);
    let symbol = Emit { target, variant, net_id: count.rem_euclid(3), ..Emit::new(SYMBOL, from) };
    let base = if player.extra.seat.sitting { stand.base(player) } else { stand.from_feet([0., lift * stand.scale[1]]) };
    let flash = Emit { target, variant, ..Emit::new(0x547, add(base, [0., 8. * stand.scale[1]])) };
    out.0.extend([(None, symbol), (None, flash)]);
    true
}

/// The Mystic Tonfa and its four kin (`PunchImpl`): the kind and the spot (14016e260).
fn tonfa(player: &Player, stand: &Stand, item: u16, target: [f32; 2]) -> Option<(u32, [f32; 2])> {
    let (kind, form) = match item {
        10952 => (1005, [29., -5.]),
        10954 => (1001, [18., -2.]),
        PIG => (806, [27., 0.]),
        10960 => (1004, [28., -8.]),
        // The dog's sword sends out nothing.
        _ => return None,
    };
    let (dir, [sx, sy], half) = (stand.dir, stand.scale, player.size[1] * 0.5);
    if transformed(player) {
        return Some((kind, stand.from_feet([form[0] * dir * sx, (form[1] - half) * sy])));
    }
    let sits = player.extra.seat.sitting;
    let base = if sits { stand.base(player) } else { stand.from_feet([0., (stand.body.lift + low(player)) * sy]) };
    let arm = player.pose.angles[1];
    if item == PIG {
        let base = [base[0], base[1] - 5. * sy];
        let line = bearing(stand.body.hand(arm, 6., 4.), target);
        let lean = if (15. ..165.).contains(&line.abs()) { line.signum() * 15. } else { 0. };
        let (sin, cos) = (dir * lean).to_radians().sin_cos();
        let ahead = (player.size[0] * 0.5 + 4.) * dir * sx;
        return Some((kind, [base[0] + ahead * cos, base[1] + ahead * sin]));
    }
    let down = if dir > 0. && arm < 180. || dir < 0. && sits && arm < -180. { 8. } else { 0. };
    let from = [base[0] - dir * 8. * sx, base[1] - half * sy + down];
    Some((kind, step(from, bearing(from, target), 20. * sy)))
}

/// Dal's Phasers (`UpdatePhasers`): the left and the right one.
fn phasers(player: &Player, stand: &Stand, target: [f32; 2]) -> ([[f32; 2]; 2], f32) {
    let (dir, [sx, sy]) = (stand.dir, stand.scale);
    let hides = hidden(player).is_some();
    let face = if !hides { dir } else if target[0] < stand.feet[0] { -1. } else { 1. };
    let beside = |[x, y]: [f32; 2]| [x + 11. * dir * sx, y];
    if transformed(player) {
        let up = if player.velocity[1] != 0. { 8. * sy } else { 0. };
        let at = stand.from_feet([15. * dir * sx, (-8. - player.size[1] * 0.5) * sy - up]);
        return ([at, beside(at)], face);
    }
    let reach = if hides && face < 0. { 29. } else { 18. };
    let [ex, ey] = stand.edge(player);
    let hand = Body { dir: face, lift: 0., ..stand.body }.hand(-90., 6., 4.);
    let low = if player.looks()[SHOES] == GROWFORMER { -6. * sy } else { 0. };
    let at = add(hand, [ex * sx + reach * face * sy, (ey + low) * sy - 4. * sx]);
    ([at, beside(at)], face)
}

/// `UpdatePunch`: what goes on for as long as the punch lasts, with a number for each.
pub(super) fn lasting(player: &Player, item: u16, target: [f32; 2]) -> Vec<(u32, Emit)> {
    let stand = Stand::of(player);
    let (dir, [sx, sy]) = (stand.dir, stand.scale);
    let count = player.clothing_punches.count();
    let at = |kind: u32, at: [f32; 2]| Emit { target, angle: dir, ..Emit::new(kind, at) };
    match item {
        _ if TONFAS.contains(&item) => {
            tonfa(player, &stand, item, target).map(|(kind, from)| (8, at(kind, from))).into_iter().collect()
        }
        // `GetHandPos`, eight pixels ahead.
        HARP => {
            let body = stand.body.on_seat(player);
            let hand = body.hand(player.pose.angles[1], 6., 4.);
            let from = add(hand, [8. * dir * sx, low(player) * sy]);
            vec![(8, at(0x477, from)), (9, at(0x478, from))]
        }
        PHASERS => {
            let ([one, two], face) = phasers(player, &stand, target);
            [0x4c9, 0x4c8, 0x4c9, 0x4c8]
                .into_iter()
                .zip([one, one, two, two])
                .zip(8..)
                .map(|((kind, from), number)| (number, Emit { angle: face, ..at(kind, from) }))
                .collect()
        }
        STREET_RABBIT => {
            let variant = count & 1;
            if transformed(player) {
                let from = stand.from_feet([24. * dir, -28.]);
                return vec![(8, Emit { variant, ..at(0x5b2, from) })];
            }
            let [ex, ey] = stand.edge(player);
            let low = if player.looks()[SHOES] == GROWFORMER { -6. } else { 0. };
            let body = Body { lift: 0., ..stand.body };
            let front = add(body.hand(player.pose.angles[1], 22., 6.), stand.sized([ex, ey + low]));
            let back = [front[0] + 14. * dir * sx, front[1]];
            vec![(8, Emit { variant, ..at(0x5b2, back) }), (9, Emit { variant, ..at(0x5b2, front) })]
        }
        // `GatotkacaGauntletsRenderObject::OnPunchStart`: one fist after the other.
        MIGHTY_GAUNTLETS => {
            let far = count & 1 == 1;
            let sits = player.extra.seat.sitting;
            let ahead = match (sits, player.facing_left) {
                (false, _) => 4.,
                (true, false) => -4.,
                (true, true) => 8.,
            };
            let far = if !far { 0. } else if sits && !player.facing_left { 18. } else if sits { 16. } else { 14. };
            let base = if sits { stand.base(player) } else { stand.from_feet([0., stand.body.lift]) };
            let offset = [8. * dir, -6.];
            let aim = [target[0] - offset[0] * 0.5, target[1] - offset[1] * 0.5 + 4.];
            vec![
                (8, at(0x534, add(base, [(ahead + far) * dir, -14.]))),
                (9, Emit { offset, target: aim, ..at(0x535, base) }),
            ]
        }
        // The sand runs from the target to the dagger; its other picture is held elsewhere.
        DAGGER_OF_TIME => {
            let drawn = count & 1 == 1;
            let (ahead, above) = if drawn { (3., 16.) } else { (23., 3.) };
            let [ex, ey] = stand.edge(player);
            let low = if player.looks()[SHOES] == GROWFORMER && !player.extra.seat.sitting { -6. } else { 0. };
            let hand = Body { lift: 0., ..stand.body }.hand(player.pose.angles[1], ahead, above);
            let to = add(hand, stand.sized([ex, ey + low]));
            vec![(8, Emit { target: to, ..at(0x60f, target) })]
        }
        // 1401e38c0: where the three meet.
        JELLYFISH => {
            let from = add(stand.from_feet(stand.edge(player)), stand.sized([24. * dir, -16.]));
            (0x625..=0x628).zip(8..).map(|(kind, number)| (number, at(kind, from))).collect()
        }
        _ => Vec::new(),
    }
}

/// Two rifles whose punch is described in items.dat (`AddClothingParticles`): what to
/// hold, and what to send out once.
pub(super) fn from_hand(player: &mut Player, target: [f32; 2]) -> (Vec<(u32, Emit)>, Vec<Emit>) {
    let none = (Vec::new(), Vec::new());
    if player.state[0] & 0x10000 != 0 || transformed(player) {
        return none;
    }
    let stand = Stand::of(player);
    let (dir, [sx, sy]) = (stand.dir, stand.scale);
    let at = |kind: u32, at: [f32; 2]| Emit { target, angle: dir, ..Emit::new(kind, at) };
    match player.looks()[HAND] {
        // Every quarter of a second (1401007e0).
        ROSE_RIFLE => {
            let clock = player.pose.clock;
            let state = &mut player.clothing_punches.rose;
            if state.is_some_and(|last| clock.saturating_sub(last) < 250) {
                return none;
            }
            *state = Some(clock);
            let shake = (wave(200, clock) * 2. - dir) * sx;
            let body = Body { lift: stand.body.lift + low(player), ..stand.body.on_seat(player) };
            let [x, y] = body.hand(-90., 0., 0.);
            let up = target[1] - (stand.feet[1] - 16.);
            let lean = if up.abs() >= 32. { up.signum() * 5. * sy } else { 0. };
            let from = [x + (43. + shake) * dir * sx, y - 7. * sy + lean];
            let from = hidden(player).unwrap_or(from);
            (Vec::new(), [0x27c, 0x27d, 0x27e, 0x27f].map(|kind| at(kind, from)).into())
        }
        SPIDER_SNIPER => {
            let from = sniper(player, &stand, target);
            (vec![(8, at(0x3b9, from)), (9, at(0x3ba, from))], Vec::new())
        }
        _ => none,
    }
}
const BARREL: [f32; 2] = [8., -4.];
/// `SpiderSniperRenderObject::UpdatePunchFireSpot`. Both arms point ahead; the barrel leans 15
/// degrees towards anything that is not level with it. `baseItemOffset` is 141a5c120.
fn sniper(player: &Player, stand: &Stand, target: [f32; 2]) -> [f32; 2] {
    let (dir, [sx, sy]) = (stand.dir, stand.scale);
    let line = bearing(stand.body.hand(-90., 6., 4.), target);
    let lean = if (15. ..165.).contains(&line.abs()) { line.signum() * 15. } else { 0. };
    let (sin, cos) = lean.to_radians().sin_cos();
    let base = if player.extra.seat.sitting {
        stand.base(player)
    } else {
        stand.from_feet([0., (stand.body.lift + low(player)) * sy])
    };
    let item = [(BARREL[0] + 8.) * dir * sx, (BARREL[1] - 10.) * sy];
    let shake = (wave(200, player.pose.clock) * 2. - dir) * sx;
    [base[0] + item[0] + shake + cos * dir * 25. * sx, base[1] + item[1] + sin * 30. * sx - 5. * sy]
}

#[cfg(test)]
#[path = "hand_shots_tests.rs"]
mod tests;
