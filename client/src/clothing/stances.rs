// SPDX-License-Identifier: MIT
//! How clothes with a class of their own hold the arms and feet of their wearer.
//!
//! The original asks every worn item for its `Update` while it draws the avatar, slot by slot and
//! after the pose has moved, so what an item sets there wins over the pose and over the items
//! before it. The rules are from the named 5.43 classes; every angle and condition was found again
//! in the `Update` of the same class in 5.63 (vtable +0x10), and no other class there sets an arm
//! or a foot. The items that `hands::arm_angles`, `aimed` and `surfing::sway` move are theirs.
use crate::{
    avatar::Player,
    avatar_animation::{AnimationState, approach_angle},
    clothing::{hands, mounts, transformations},
    emotes::{Emote, Mood},
    punch_effects::Body,
};

const SHIRT: usize = 1;
const PANTS: usize = 2;
const SHOES: usize = 3;
const FACE: usize = 4;
const HAND: usize = 5;
const CHEST: usize = 8;
/// Aims at a height in the tile that follows its health, see `weapons::look`.
const FREEZE_RAY: u16 = 14082;
const STEALTH_DEVICE: u16 = 10048;
const MERMAID_TAIL: u16 = 3464;
/// The pants whose wearer The Runaway does not raise either.
const LEGLESS: u16 = 6294;
/// `PUNCH_TYPE_TMNT_STAFF`.
const STAFF: u8 = 214;

/// What the items remember between updates.
#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    /// Seconds since a bow was last aimed.
    aimed: f32,
    /// The Black Tie Baller Cane was swung in the update before.
    caned: bool,
}

/// What the rules ask about the wearer.
struct Wearer {
    punch: bool,
    build: bool,
    air: bool,
    ground: bool,
    /// `m_speed`.
    speed: [f32; 2],
    sitting: bool,
    ghost: bool,
    hooded: bool,
    changed: bool,
    dead: bool,
    /// Nothing takes the legs away: not seated, in bed, in a star fighter, a ghost or unseen.
    rides: bool,
    ms: u64,
}
impl Wearer {
    fn of(player: &Player) -> Self {
        let action = player.pose.interaction.as_ref();
        let looks = player.looks();
        let (sitting, ghost) = (player.extra.seat.sitting, player.state[0] & 1 << 16 != 0);
        let hooded = looks[SHIRT] == STEALTH_DEVICE;
        Self {
            punch: action.is_some_and(|a| !a.build),
            build: action.is_some_and(|a| a.build),
            air: player.pose.state == AnimationState::Air && action.is_none(),
            ground: player.grounded,
            speed: player.velocity,
            sitting,
            ghost,
            hooded,
            changed: transformations::form(player).is_some(),
            dead: player.dead,
            rides: !(sitting
                || ghost
                || hooded
                || crate::furniture::sleeping_on_bed(player)
                || crate::body_effects::fighter(player)),
            ms: player.pose.clock,
        }
    }
    /// The opposite of `ShouldHideClothingParticles`.
    fn shows_particles(&self, player: &Player) -> bool {
        !(self.dead || self.ghost || self.hooded || self.changed)
            && !crate::furniture::sleeping_on_bed(player)
            && !crate::body_effects::fighter(player)
    }
    /// Neither punching nor building.
    fn free(&self) -> bool {
        !self.punch && !self.build
    }
    fn drives(&self) -> bool {
        self.ground && self.speed[0] != 0.
    }
    /// `SinGamePulseByMS`, and the same between 0 and 1.
    fn wave(&self, period: u64) -> f32 {
        ((self.ms % period) as f32 / period as f32 * std::f32::consts::TAU).sin()
    }
    /// A pole that is pushed along: from -70 to -140 degrees and back.
    fn rowing(&self) -> f32 {
        -70. - 70. * (self.wave(450) + 1.) / 2.
    }
}

/// `IsAVehicle`, and the classes whose `IsVehicle` says so.
fn is_vehicle(id: u16) -> bool {
    mounts::is_car(id)
        || mounts::is_horse(id)
        || matches!(id, 3651..=3665 | 4113..=4117 | 8288..=8294)
        || matches!(id, 760 | 1496 | 1740 | 2048 | 2064 | 2574 | 2974 | 3074 | 3230 | 3442 | 3696 | 3788 | 4184
            | 4412 | 4414 | 4536 | 4946 | 4960 | 5208 | 5544 | 5554 | 5558 | 5562 | 5566 | 5576 | 5582 | 6996 | 7118
            | 7144 | 7518 | 7530 | 7654 | 7756 | 7762 | 7994 | 8494 | 8812 | 9056 | 9134 | 9184 | 9426 | 9648 | 10668
            | 10688 | 10890 | 11168)
        || matches!(id, 11356 | 11700 | 12890 | 13684 | 14048)
}

/// Turns arm `i` at `rate` degrees a second.
fn turn(player: &mut Player, i: usize, to: f32, rate: f32, dt: f32) {
    approach_angle(&mut player.pose.angles[i], to, rate * dt);
}
/// Holds the arms, back arm first. `None` leaves one to the pose.
fn hold(player: &mut Player, back: impl Into<Option<f32>>, front: impl Into<Option<f32>>) {
    for (angle, to) in player.pose.angles.iter_mut().zip([back.into(), front.into()]) {
        if let Some(to) = to {
            *angle = to.rem_euclid(360.);
        }
    }
}
/// The feet stop where they are going, and with `now` they are there already.
fn still(player: &mut Player, now: bool) {
    player.pose.targets = [0.; 2];
    if now {
        player.pose.bob = [0.; 2];
    }
}

/// Once an update for every player, after its pose and its punch have moved.
pub fn update(player: &mut Player, dt: f32) {
    let dt = if dt.is_finite() { dt.max(0.) } else { 0. };
    let who = Wearer::of(player);
    let looks = player.looks();
    player.pose.worn_mood = None;
    for (slot, id) in looks.into_iter().enumerate() {
        match slot {
            _ if id == 0 => {}
            SHOES => shoes(player, id, &who, dt),
            HAND => hand(player, id, &who, dt),
            _ => other(player, id, &who),
        }
    }
    // Chili Con Charme and the Greatest Swordsman's Third Blade always look angry, the Freeze Ray
    // while it fires (`FreezeRayRenderObject::UpdatePunch`).
    let fires = looks[HAND] == FREEZE_RAY && hands::item_punch(player, hands::OWN);
    if looks[CHEST] == 13422 || looks[FACE] == 14010 || fires {
        player.pose.worn_mood = Some(Mood::ANGRY);
    }
    player.clothing_punches.stance.caned = looks[HAND] == 13484 && hands::item_punch(player, hands::OWN);
}

fn shoes(player: &mut Player, id: u16, who: &Wearer, dt: f32) {
    let looks = player.looks();
    let legs = who.rides && looks[PANTS] != MERMAID_TAIL;
    let draws = super::draws(player) as f32;
    match id {
        // Wacky Rocket Sled, from the second jump on.
        9470 if who.air && player.jumps() > 1 => {
            if who.speed[1] <= 0. {
                player.pose.worn_mood = Some(Mood::ECSTATIC);
            } else {
                player.pose.body_frame = 11;
                (0..2).for_each(|i| turn(player, i, 180., 900. * draws, dt));
            }
        }
        // Boosted Boots, while they burn.
        13104 if player.clothing_punches.late.thrusts() && !who.ghost => still(player, false),
        // Candy Cane Cruiser, Radical Stage, Rainbow Cloud Rider and Class D Loader.
        11468 | 11532 | 11722 | 12050 if !who.air && !who.ghost => still(player, true),
        // Mean Machine.
        13258 | 13260 if who.free() && !who.dead && who.rides && who.drives() && who.speed[1] == 0. => {
            (0..2).for_each(|i| turn(player, i, 315., 900., dt));
        }
        // Slopestyle Bike.
        13162 if who.free() && !who.dead && legs => {
            let flips = !who.ground && player.double_jumps();
            hold(player, -90., if flips { -225. } else { 0. });
            if player.pose.state == AnimationState::Walk && who.drives() {
                player.pose.approach_bob(dt * 10.);
            } else {
                still(player, true);
            }
        }
        // The Runaway.
        12042 if !who.ghost && !who.hooded && !crate::furniture::sleeping_on_bed(player) => {
            if matches!(looks[PANTS], LEGLESS | MERMAID_TAIL) {
                player.pose.bob = [0.; 2];
            } else {
                (player.pose.bob, player.pose.targets) = ([3.; 2], [0.; 2]);
            }
        }
        // Scarlet Rider's Bike.
        13644 if who.free() && !who.dead && legs && !who.changed && looks[SHIRT] != 5088 => {
            hold(player, -90., 0.);
            still(player, true);
        }
        // Super Speeder.
        12636 if who.free() && !who.dead && legs => {
            hold(player, -90., 0.);
            still(player, true);
        }
        // Tornado Aura.
        13942 if who.free() && !who.ghost && !who.sitting => hold(player, -45., 45.),
        // Wind Surfer.
        13604 => {
            if who.free() && !who.ghost && !who.sitting && !crate::furniture::sleeping_on_bed(player) {
                let [vx, vy] = who.speed;
                let (back, front) = match who.ground {
                    false if vy < 0. => (-125., 75.),
                    false if vy > 0. => (-135., 115.),
                    _ if vx != 0. && vy == 0. => (-115., 75.),
                    _ => (-90., 0.),
                };
                hold(player, back, front);
            }
            if !who.ghost && !who.hooded {
                still(player, true);
            }
        }
        _ => {}
    }
}

fn hand(player: &mut Player, id: u16, who: &Wearer, dt: f32) {
    let looks = player.looks();
    let stands = who.speed == [0.; 2];
    match id {
        // Macho Mustache, 5.63 1401a80d0: the arm that does not punch goes down and back at 900
        // degrees a second. The ordinary punch has just turned it the other way at that speed.
        13420 if !who.ghost
            && player.pose.interaction.as_ref().is_some_and(|a| !a.build)
            && crate::weapon_punch::full_type(player) == 0 =>
        {
            turn(player, 1, -90., 1800., dt);
        }
        // Black Tie Baller Cane: the arm is back at its side as soon as the swing ends.
        13484 if player.clothing_punches.stance.caned && !hands::item_punch(player, hands::OWN) => {
            hold(player, None, -90.);
        }
        // Bow of the Rainbow, its black sister and the Mystic Bow: aimed five times a second,
        // and the back arm draws the string in between.
        10670 | 11380 | 11440 | 11442 => {
            let punch = hands::item_punch(player, hands::FROM_HAND);
            let state = &mut player.clothing_punches.stance;
            if !punch {
                state.aimed = 0.2;
            } else if state.aimed < 0.2 {
                state.aimed += dt;
                turn(player, 0, 0., 450., dt);
            } else if let Some(target) = player.pose.interaction.as_ref().map(|a| a.target) {
                player.clothing_punches.stance.aimed = 0.;
                let body = Body::of(player);
                let front = player.pose.angles[1];
                if matches!(id, 11440 | 11442) {
                    player.pose.angles[1] = body.arm(mystic_arrow(body, front, target), target);
                } else {
                    player.pose.angles = [body.arm(body.hand(front, 16., 0.), target); 2];
                }
            }
        }
        // Comida Crusher and Soft-boiled Scepter.
        11786 | 11872 if !who.punch => hold(player, None, 0.),
        // Crack-a-lackin Kraken: in the hand while in the air, around the wearer otherwise.
        13934 if !who.punch && !who.ghost && (!who.hooded || who.sitting) => {
            if who.ground || crate::body_effects::fighter(player) || super::kraken::returns(player) {
                hold(player, None, -90.);
            }
        }
        // Ferryman of the Underworld.
        11326 if !who.ghost => {
            if stands {
                hold(player, None, -70.);
            } else if who.ground {
                hold(player, None, who.rowing());
            }
            if !who.air {
                still(player, true);
            }
            if hands::item_punch(player, hands::FROM_HAND) {
                hold(player, -90., None);
            } else if hands::shows_back_arm_item(player) {
                hold(player, 0., None);
            }
        }
        // Lil Growpeep's Baaaa Blaster.
        10724 if !who.ghost => {
            let moves = who.ground && who.speed[0].abs() > 0.1;
            let plain = matches!(player.pose.state, AnimationState::Idle | AnimationState::Walk | AnimationState::Air);
            if who.punch {
                hold(player, -90., -110.);
            } else if who.build || plain && !who.dead {
                hold(player, None, if moves { who.rowing() } else { -70. });
            }
        }
        // Mageblade.
        12342 if who.punch => turn(player, 0, 0., 1200. * super::draws(player) as f32, dt),
        // Mine Laser Drill.
        12024 if !who.ghost && !who.hooded => hold(player, (!who.build).then_some(-30.), -30.),
        // Space Pig.
        10958 if !who.ghost && !who.hooded && !who.changed && crate::weapon_punch::full_type(player) == STAFF => {
            hold(player, (!who.build).then_some(-30.), 10.);
        }
        // The neon yo-yos.
        11542 | 12860 if !hands::item_punch(player, hands::OWN) => {
            let dances = matches!(
                player.pose.emote(),
                Some(Emote::Dance | Emote::Floss | Emote::March | Emote::Dance3)
            );
            if !dances && !who.punch {
                turn(player, 1, 270. + who.wave(800) * 10., 900. * super::draws(player) as f32, dt);
            }
        }
        // Super Slapshot Stick.
        11358 if !who.ghost
            && !hands::item_punch(player, hands::FROM_HAND)
            && (!who.hooded || who.sitting) =>
        {
            if is_vehicle(looks[SHOES]) {
                hold(player, None, -30.);
            } else if who.sitting {
                hold(player, None, -25.);
            } else if who.ground {
                hold(player, None, -55.);
            }
        }
        // Rocket Lance.
        14220 | 14222 if !who.punch && !who.ghost && who.drives() => {
            hold(player, 0., -20.);
            player.pose.body_frame = 4;
        }
        // Rose Rifle.
        10626 if who.ground && who.free() && !who.ghost && !who.sitting => hold(player, -30., 5.),
        // Sakura's Revenge: any punch is its own.
        11298 if !who.punch || who.ghost || who.changed => hold(player, None, -90.),
        // Snowglobe Staff and Staff of Gale.
        14092 if !who.ghost => hold(player, if who.ground { -90. } else { -130. }, None),
        12246 | 12248 if !who.ghost => hold(player, if who.speed[1] == 0. { -90. } else { -130. }, None),
        // Soaring Beast.
        13936 if !who.ghost => {
            if !who.hooded {
                let kind = crate::weapon_punch::full_type(player);
                let back = !who.build && (!who.sitting || kind != 0) && (kind == hands::OWN || !who.punch);
                hold(player, back.then_some(-90.), -90.);
            }
            if !who.air && !who.hooded {
                still(player, true);
            }
        }
        // Sparkling Sticks.
        14144 if who.free() && !who.ghost => hold(player, -45., 45.),
        // The stained glass scepters.
        13114 | 13136 | 13970 if who.punch && !who.ghost => hold(player, None, -90.),
        // Staff of Deepest Winter.
        10406 if who.punch && !who.ghost && crate::weapon_punch::full_type(player) != 167 => {
            let draws = super::draws(player) as f32;
            turn(player, 0, 0., 900. * draws, dt);
            turn(player, 1, 270., 1800. * draws, dt);
        }
        // Staff of S'mores.
        11248 if !who.punch => hold(player, None, -45.),
        // Wholly Egg Grenades.
        13368 => hold(player, None, 270.),
        // Axe of Ragnarok.
        14072 if who.free() && !who.ghost => hold(player, -73., None),
        // Action Hero Helicopter.
        13412 | 13414 if !who.ghost => {
            if hands::shows_back_arm_item(player) {
                hold(player, -150., None);
            }
            if !who.air && !who.hooded {
                still(player, true);
            }
        }
        _ => {}
    }
}

/// `MysticalBowRenderObject::CalculateArrowSpot`: in front of the hand, towards the target.
fn mystic_arrow(body: Body, front: f32, target: [f32; 2]) -> [f32; 2] {
    let hand = body.hand(front, 6., 4.);
    crate::punch_effects::step(hand, crate::punch_effects::bearing(hand, target), 16.)
}

/// Masks, wings, hair and what hangs on the chest.
fn other(player: &mut Player, id: u16, who: &Wearer) {
    match id {
        // Mighty Legend Armor, 5.63 1402330d0: whoever wears the whole set glides.
        12424 if super::effects::floating_set(&player.looks()) => {
            if player.pose.state == AnimationState::Walk {
                player.pose.state = AnimationState::Idle;
            }
        }
        // Banshee's Hair.
        13320 if !who.ghost && !who.changed => still(player, false),
        // Neurovision, Master Magic and the Stars and Stripes Cape.
        11882 | 11884 | 12432 | 12434 | 12848 if !who.air && !who.ghost && !who.hooded => still(player, true),
        // Bloodmoon and Hyperlight Wings.
        13714 | 14004 | 14006 if who.ground && !who.ghost && !who.hooded => still(player, true),
        // Celestial Tendrils.
        14288 | 14290 if who.shows_particles(player) => still(player, true),
        // Spirit Wings.
        13458 | 13460 if !who.ghost && !who.changed => still(player, true),
        // Sgt. Stuffins' Wings.
        12842 if who.punch && !who.ghost => {
            let body = Body::of(player);
            if let Some(target) = player.pose.interaction.as_ref().map(|a| a.target) {
                player.pose.angles[0] = body.arm(body.at(0., 0.), target);
            }
        }
        // Crescent Charm.
        11750 | 11752 if !who.ghost => {
            if charm_holds(who) {
                hold(player, -90., 0.);
            }
            if !who.changed {
                still(player, false);
            }
        }
        _ => {}
    }
}
fn charm_holds(who: &Wearer) -> bool {
    !who.ghost && who.speed[0] != 0. && (who.ground || who.speed[1] >= 0.) && !who.punch
}
/// Whether something worn after the hand item has the last word on both arms.
pub fn over_hand(player: &Player) -> bool {
    matches!(player.looks()[8], 11750 | 11752) && charm_holds(&Wearer::of(player))
}

#[cfg(test)]
#[path = "stances_tests.rs"]
mod tests;
