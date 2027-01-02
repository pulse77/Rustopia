// SPDX-License-Identifier: MIT
//! Punches of clothes and pets with a class of their own that `clothing::own_punches` does not have: what
//! `OnPunchStart` and `UpdatePunch` of the class send out. What they leave on the tile is in
//! `clothing::item_hits`.
//!
//! Everything here is 5.43 only, unverified in 5.63; each item names the 5.43 function it was
//! read from. The poses of the arms are in `clothing::punch_poses`, and what follows the wearer of
//! four masks and wings in `clothing::mask_punches`. Nothing here was compared with the running game.
use crate::{
    avatar::Player,
    clothing::{
        self,
        mask_punches::{CRIMSON_MASK, EYE_OF_BALOR, NEUROVISION, NEUROVISION_DARK},
        own_punches::Voice,
    },
    emotes::Rand,
    particle_v2::Emit,
    punch_effects::Body,
};

const SHIRT: usize = 1;
const PANTS: usize = 2;
const SHOES: usize = 3;

pub const SPACE_ROVER: u8 = 238;
pub const MATRIX_VISOR: u8 = 239;
pub const SANTAS_SACK: u8 = 240;

/// `ITEM_ID_IOTM_GROW_BUMBLE_BOT`, shoes that lift their wearer, and the trousers and the shirt
/// that do away with it.
const BUMBLE_BOT: u16 = 7384;
const LOW_PANTS: u16 = 3464;
const STEALTH_DEVICE: u16 = 10048;

/// The slot and the item of a punch type, if this file has it.
fn puncher(kind: u8, looks: &[u16; 9]) -> Option<u16> {
    let (slot, items): (usize, &[u16]) = match kind {
        // These classes have type 0, so an ordinary punch is theirs, and no other.
        0 if looks[PANTS] == 12392 => (PANTS, &[12392]),
        0 => (4, &[11768]),
        SPACE_ROVER => (5, &[10996]),
        MATRIX_VISOR => (4, &[11384]),
        SANTAS_SACK => (6, &[11458]),
        241 => (0, &[11814, 12302, 13324]),
        243 => (2, &[11704, 11706]),
        245 => (4, &[11562, EYE_OF_BALOR, NEUROVISION, NEUROVISION_DARK, CRIMSON_MASK]),
        248 => (8, &[11818, 12000, 12240, 12564]),
        _ => return None,
    };
    Some(looks[slot]).filter(|id| items.contains(id))
}

/// `OnPunchStart` of these asks `ToggleEmitter` for theirs: not again before the last one is over.
const TOGGLED: [u16; 11] = [
    11384, 11562, 11704, 11706, 11818, 12000, 12302, 12392, 12564, NEUROVISION, NEUROVISION_DARK,
];

/// The sound the class plays instead of the ordinary punch, where `clothing::own_punches::voice` has none.
pub fn voice(kind: u8, looks: &[u16; 9]) -> Option<Voice> {
    match puncher(kind, looks)? {
        id @ (11458 | CRIMSON_MASK) => Some(Voice::Item(id)),
        10996 | 11562 | NEUROVISION | NEUROVISION_DARK => Some(Voice::File("audio/laser.wav")),
        11768 => Some(Voice::File("audio/click_8bit.wav")),
        _ => None,
    }
}

/// What a player's punches remember between updates.
#[derive(Clone, Debug, Default)]
pub struct State {
    /// `m_punchCount`.
    pub(crate) count: i32,
    pub(crate) rows: i32,
    /// `cardId` of the Rabbit Top Hat.
    card: i32,
    /// Old Mate Ricky punches with one hand and then with the other.
    right: bool,
    /// Where the wearer stood when the punch began.
    origin: [f32; 2],
    rand: Rand,
    /// What some classes remember of their arms.
    pub swing: crate::clothing::punch_poses::Swing,
    /// The anchor and the scythe that leave the hand.
    pub aimed: clothing::aimed::State,
    pub kraken: clothing::kraken::State,
    pub staff: clothing::doom_staff::State,
    /// What the items of `clothing::timed` remember.
    pub timed: clothing::timed::State,
    /// What the items of `clothing::animated` remember.
    pub animated: clothing::animated::State,
    /// What the items of `clothing::own_pictures` remember.
    pub pictures: clothing::own_pictures::State,
    /// What the items of `clothing::stances` remember.
    pub stance: clothing::stances::State,
    /// What the items of `clothing::late_emitters` remember.
    pub late: clothing::late_emitters::State,
    /// What the items of `clothing::weapons` remember.
    pub weapons: clothing::weapons::State,
    pub shots: clothing::shots::State,
    /// The punch that began last.
    last: Option<Last>,
    /// `m_harnessHorseOffsetY`, and how much further up the towed jet ski rides on a block.
    pub harness: f32,
    pub ski: f32,
    /// What the items of `clothing::rides` remember.
    pub rides: clothing::rides::State,
    /// What the items of `clothing::worn_trails` remember.
    pub trails: clothing::worn_trails::State,
    /// Where the ghosts of the Dark King's Crown are.
    pub ghosts: clothing::ghosts::State,
    /// When the Rose Rifle last fired.
    pub rose: Option<u64>,
    pub shield: clothing::shields::State,
    pub soulbinder: clothing::soulbinder::State,
    pub axe: clothing::axe::State,
    /// Milliseconds the Royal Clam Cruiser has stood still.
    pub clam: f64,
    /// The round of the Cauldron of the Dagda, in its own milliseconds.
    pub cauldron: f64,
    /// The Band Leader's Baton.
    pub baton: clothing::baton::State,
    /// What the items of `clothing::item_emitters` remember.
    pub items: clothing::item_emitters::State,
    /// The leap of a Mystic Wolf.
    pub wolf: clothing::mask_punches::Wolf,
}

impl State {
    /// How many punches the player has begun.
    pub fn count(&self) -> i32 {
        self.count
    }
}

/// `OnPunchStop` comes this long after the last punch (5.43 140a583a0).
const PUNCH_MS: u64 = 250;
#[derive(Clone, Copy, Debug)]
struct Last {
    kind: u8,
    target: [f32; 2],
    since: u64,
}

/// One frame of a player. A held emitter that is not asked for again stops, as `OnPunchStop`
/// and `SwitchOffClothingParticles` make it.
pub fn update(player: &mut Player) {
    let clock = player.pose.clock;
    let (mut begins, mut last) = (false, player.clothing_punches.last);
    let fresh = last.is_none();
    match &mut player.pose.interaction {
        Some(action) if action.build => last = None,
        Some(action) if action.begun => {
            // `kind` is 0 where the fist stretches.
            let kind = if action.weapon.fired != 0 { action.weapon.fired } else { action.weapon.kind };
            // Not by its time: one punch can follow another before that has moved on.
            begins = !std::mem::replace(&mut action.announced, true);
            let since = last.filter(|_| !begins).map_or(clock, |last| last.since);
            last = Some(Last { kind, target: action.target, since });
        }
        // The fist is back before `OnPunchStop` comes, and another punch may not have begun yet.
        _ => last = last.filter(|last| clock.saturating_sub(last.since) <= PUNCH_MS),
    }
    player.clothing_punches.last = last;
    let Some(Last { kind, target, .. }) = last else { return clothing::shots::rest(player) };
    if begins {
        let state = &mut player.clothing_punches;
        state.count = state.count.wrapping_add(1) & i32::MAX;
        state.rows = state.rows.wrapping_add(i32::from(fresh));
    }
    if player.invisible || player.dead || player.extra.disguise != 0 {
        return;
    }
    if let Some((slot, recipe, emit)) = clothing::mask_punches::wings(player, target) {
        let emit = finish(player, emit);
        player.v2.hold_recipe(slot, recipe, emit);
    }
    let worn = clothing::own_punches::puncher(player, kind);
    // `JellyfishTrioRenderObject::AddClothingParticles` starts its own again when they are over.
    let runs_on = !begins && worn != clothing::hand_shots::JELLYFISH;
    let burning = clothing::shots::lasting(player, worn, target);
    for (number, emit) in burning.into_iter().chain(clothing::hand_shots::lasting(player, worn, target)) {
        let emit = Emit { runs_on, ..finish(player, emit) };
        player.v2.hold(u32::from(worn) * 16 + number, emit);
    }
    let drawn = clothing::drawn_shots::lasting(player, worn, target);
    for (number, recipe, emit) in drawn.into_iter().chain(clothing::own_punches::lasting(player, worn, target)) {
        // One that asks for it itself comes only with the first punch in a row.
        let emit = Emit { runs_on: runs_on || emit.runs_on && !fresh, ..finish(player, emit) };
        player.v2.hold_recipe(u32::from(worn) * 16 + number, recipe, emit);
    }
    if kind == clothing::hand_shots::FROM_HAND {
        let (held, once) = clothing::hand_shots::from_hand(player, target);
        let item = u32::from(player.looks()[5]);
        for (number, emit) in held {
            let emit = finish(player, emit);
            player.v2.hold(item * 16 + number, emit);
        }
        for emit in once {
            let emit = finish(player, emit);
            player.v2.emit(emit);
        }
    }
    let Some(item) = puncher(kind, &player.looks()) else { return };
    if begins {
        let mut state = std::mem::take(&mut player.clothing_punches);
        let body = Body::of(player);
        state.origin = [body.middle, body.bottom];
        for emit in start(player, item, target, &mut state) {
            if emit.runs_on && !fresh {
                continue;
            }
            let emit = Emit { runs_on: false, waits: TOGGLED.contains(&item), ..finish(player, emit) };
            player.v2.emit(emit);
        }
        player.clothing_punches = state;
    }
    if let Some(emit) = lasting(player, item, target) {
        let emit = finish(player, emit);
        player.v2.hold(u32::from(item) * 16, emit);
    }
    for (number, emit) in clothing::mask_punches::held(player, item, target) {
        let emit = Emit { runs_on: emit.runs_on && !fresh, ..finish(player, emit) };
        player.v2.hold(u32::from(item) * 16 + number, emit);
    }
}

/// What every emitter of an avatar carries.
pub(crate) fn finish(player: &Player, emit: Emit) -> Emit {
    let scale = crate::clothing::area_items::scale(player)[0];
    Emit { net_id: player.net_id, facing_left: player.facing_left, scale, ..emit }
}

/// `MatrixVisorRenderObject::GetFireSpotOffset`, from the feet. `GetClotingAvatarOffset`, which
/// a few other clothes set, is not in it.
fn visor(player: &Player) -> [f32; 2] {
    let [sx, sy] = crate::clothing::area_items::scale(player);
    let worn = player.looks();
    let y = match (worn[PANTS], worn[SHOES]) {
        (pants, BUMBLE_BOT) if pants != LOW_PANTS => -33.,
        (6294, _) if !player.extra.seat.sitting => -27. - 3. * sy,
        _ => -27.,
    };
    [Body::of(player).dir * 4. * sx, y * sy]
}
/// The Pineapple Warrior Charm's spirit, 5.43 1407ae490. It swells by a twentieth, which is
/// left out.
fn spirit(player: &Player) -> [f32; 2] {
    let [sx, sy] = crate::clothing::area_items::scale(player);
    let seat = if player.extra.seat.sitting { [-4., 4.] } else { [0.; 2] };
    [Body::of(player).dir * 16. * sx * 1.25 + seat[0], -40. * sy + seat[1]]
}
/// The middle of the tile a point is on (`Tile::GetCenterInWorldCoordinates`).
fn tile(at: [f32; 2]) -> [f32; 2] {
    at.map(|v| (v / 32.).floor() * 32. + 16.)
}

/// What the start of the punch sends out once.
fn start(player: &Player, item: u16, target: [f32; 2], state: &mut State) -> Vec<Emit> {
    let (body, [sx, sy]) = (Body::of(player), crate::clothing::area_items::scale(player));
    let (worn, sitting) = (player.looks(), player.extra.seat.sitting);
    let feet = [body.middle, body.bottom];
    let at = |x: f32, y: f32| body.at(x * sx, y * sy);
    let aimed = |kind: u32, at: [f32; 2]| Emit { target, ..Emit::new(kind, at) };
    match item {
        // 1407f1580.
        11384 => {
            let [x, y] = visor(player);
            let muzzle = Emit { offset: [x, y], rides: true, ..Emit::new(0x3ff, feet) };
            vec![muzzle, aimed(0x400, [feet[0] + x, feet[1] + y])]
        }
        // 140715e40. The sack hangs behind someone looking left only by this offset.
        11458 => {
            let aside = if player.facing_left { 18. * sx } else { 0. };
            let up = state.rand.float(-12., -7.) - if sitting { 10. } else { 0. };
            vec![Emit {
                angle: f32::from(player.facing_left),
                frames: Some([state.count % 3 + 6, 7]),
                ..aimed(0x407, [feet[0] + aside, feet[1] + up * sy])
            }]
        }
        // 1409c97a0.
        11562 if player.pet.item != 0 => {
            let (pet, offset) = blood_dragon(player);
            vec![Emit { offset, ..Emit::new(0x43f, pet) }, Emit { offset, ..aimed(0x440, pet) }]
        }
        // MysticWolfRenderObject::State::ActivatePunchParticles 1407d29a0. The leap of the wolf
        // is in `clothing::mask_punches`.
        11704 | 11706 if player.pet.item != 0 => {
            let pet = player.pet.pos;
            vec![Emit {
                offset: [0., 16.],
                angle: f32::from(target[0] < pet[0]),
                variant: i32::from(item == 11706),
                // Not again while the wolf is still at it, `OnPunchStart`.
                runs_on: true,
                ..Emit::new(0x484, [pet[0], pet[1] - 32.])
            }]
        }
        // Three pictures in turn.
        CRIMSON_MASK if player.pet.item != 0 => {
            let angle = ((state.count - 1).rem_euclid(3)) as f32;
            vec![Emit { angle, ..aimed(0x609, clothing::mask_punches::thief(player)) }]
        }
        // 14095b8e0.
        11768 => vec![aimed(0x497, at(0., -28.))],
        // 14078a4b0: the four suits in turn.
        11814 => {
            let variant = state.card;
            state.card = (state.card + 1) % 4;
            vec![Emit { variant, ..aimed(0x492, at(0., -40.)) }]
        }
        // 14078b200 and State::UpdateState 1407af3b0: spring, summer, autumn, winter.
        11818 => {
            let season = Some(player.custom.scarf[1]).filter(|s| *s < 4).unwrap_or(0);
            vec![Emit { variant: 0x12 + season as i32, ..aimed(0x49a + 5 * season, feet) }]
        }
        // 140789c70.
        12000 => vec![Emit { offset: spirit(player), angle: body.dir, ..aimed(0x4d5, feet) }],
        // 1407f06d0: the glare and the lightning.
        12302 => {
            let emit = Emit { offset: [0., -42. * sy], angle: body.dir, ..aimed(0x525, feet) };
            vec![emit, Emit { kind: 0x524, ..emit }]
        }
        // 1407f3530.
        12392 if !sitting => {
            state.right = !state.right;
            let [x, y] = if state.right { [2., -22.] } else { [20., -32.] };
            let mut all = vec![aimed(0x54a, at(12., -24.))];
            if worn[SHIRT] != STEALTH_DEVICE {
                all.push(Emit { angle: body.dir, ..Emit::new(0x549, at(x, y)) });
            }
            all
        }
        // 14087a0b0.
        12564 => {
            let lifted = worn[SHOES] == BUMBLE_BOT
                && worn[PANTS] != LOW_PANTS
                && worn[SHIRT] != STEALTH_DEVICE
                && !sitting;
            let frames = Some([state.count % 4 + 21, 17]);
            let from = at(6., if lifted { -20. } else { -14. });
            vec![Emit { target: tile(target), frames, ..Emit::new(0x550, from) }]
        }
        // 1406b9170: from the other shoulder, 14 pixels ahead of the usual one.
        13324 => {
            let [x, y] = body.hand(player.pose.angles[0], 6., 4.);
            vec![Emit { single: true, ..aimed(0x636, [x + 14. * body.dir, y]) }]
        }
        _ => Vec::new(),
    }
}

/// The pet's middle, and its mouth from there: 20 ahead and 2 up.
fn blood_dragon(player: &Player) -> ([f32; 2], [f32; 2]) {
    let [x, y] = player.pet.pos;
    ([x, y - 32.], [if player.pet.left { -20. } else { 20. }, -2.])
}

/// The emitter that runs for as long as the punch does.
fn lasting(player: &Player, item: u16, target: [f32; 2]) -> Option<Emit> {
    let body = Body::of(player);
    let feet = [body.middle, body.bottom];
    Some(match item {
        // TinyTechnodrome 1407047d0 and 140735520: the pet's laser, set again on every frame.
        10996 if player.pet.item != 0 => {
            let pet = &player.pet;
            let ([x, y], still) = (pet.mouth(), pet.vel == [0.; 2]);
            // `GetPunchPosition` puts it behind the mouth, except for a resting pet that looks
            // away from its owner.
            let back = if pet.left && !(still && pet.pos[0] < body.middle) { 12. } else { -12. };
            Emit { target, ..Emit::new(0x3fe, [x + back + pet.vel[0], y - 12. + pet.vel[1]]) }
        }
        12000 => Emit { offset: spirit(player), angle: body.dir, ..Emit::new(0x4d8, feet) },
        // OceanAura 1407f3290: it stays where the punch began.
        12240 => {
            let [x, y] = player.clothing_punches.origin;
            Emit { target: tile(target), ..Emit::new(0x513, [x, y - 16.]) }
        }
        _ => return None,
    })
}

#[cfg(test)]
#[path = "punches_tests.rs"]
mod tests;
