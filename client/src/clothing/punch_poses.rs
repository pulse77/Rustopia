// SPDX-License-Identifier: MIT
//! How the arms move during a punch with an item that has a class of its own: `UpdatePunch` of
//! the class, which `AvatarRenderData::UpdatePunch` asks first (5.63 `1403eaf82`). A class
//! without a pose leaves the arms to the stretched fist, and an `ItemRenderers` file leaves
//! them where they are.
//!
//! Every row of [`POSES`] was read in 5.43 and compared with the 5.63 method of the same class,
//! found through its vtable (+0x1b0); the exceptions are marked. Left out: when the
//! Microphone Staff (13188) changes its face. Nothing here was compared with the running game.
use crate::{
    avatar::Player,
    avatar_animation::approach_angle,
    punch_effects::{Body, bearing},
};

/// Where an arm looks at the target from.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Base {
    /// The hand of the second arm.
    Hand,
    /// Ahead of the middle and below the feet, in the size of the avatar.
    At(f32, f32),
    /// The feet, towards a point half a tile below the target.
    Below,
    /// Ahead of the middle of the pet.
    Pet(f32, f32),
}
const FEET: Base = Base::At(0., 0.);
const SHOULDER: Base = Base::At(-7., -14.);
/// `CalculateDefaultHandSpotRoot`.
const ROOT: Base = Base::At(-7., -12.);

/// What one arm does. Speeds are in degrees per second.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Arm {
    Keep,
    Set(f32),
    Turn(f32, f32),
    Spin(f32),
    Aim(Base),
    /// `Aim`, no faster than this.
    Follow(Base, f32),
    /// Along the line from the hand to the target, without the quarter turn of the others.
    Along,
}
use Arm::*;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Pose {
    items: &'static [u16],
    /// `None` leaves the face as it is.
    face: Option<u8>,
    arms: [Arm; 2],
}
const fn pose_of(items: &'static [u16], first: Arm, second: Arm) -> Pose {
    Pose { items, face: Some(4), arms: [first, second] }
}
const fn blank(items: &'static [u16], first: Arm, second: Arm) -> Pose {
    Pose { items, face: None, arms: [first, second] }
}

const SWING: Arm = Spin(1500.);
/// 25 degrees every 20 ms.
const WHEEL: Arm = Spin(1250.);
const LOWER: Arm = Turn(0., 450.);
const DROP: Arm = Turn(0., 1200.);
const REST: Arm = Turn(0., 900.);
const RAISE: Arm = Turn(-250., 1200.);

#[rustfmt::skip]
const POSES: &[Pose] = &[
    // Swung.
    pose_of(&[12020], DROP, Aim(Base::At(-7., -22.))),
    pose_of(&[11710, 11786, 11872, 12018, 12230, 12344, 12346, 12880, 12992, 14050, 16308], LOWER, SWING),
    pose_of(&[11542, 11630, 11716, 12176, 12860, 13484], DROP, SWING),
    pose_of(&[12886, 12990, 13366, 13396, 13398, 14046, 14220, 14222], Keep, SWING),
    pose_of(&[13638], Set(0.), SWING),
    pose_of(&[12404], Aim(FEET), SWING),
    pose_of(&[13606, 14026], Keep, Spin(1200.)),
    pose_of(&[13572], Spin(-1200.), Spin(1200.)),
    pose_of(&[13368], Spin(1600.), Keep),
    pose_of(&[13486, 13488, 13490, 13492, 13494], SWING, Keep),
    blank(&[12016], Set(0.), WHEEL),
    blank(&[12872, 12874], WHEEL, Keep),
    // Raised or lowered.
    pose_of(&[12022], DROP, RAISE),
    // Street Dog, 5.63 1400d49d0.
    pose_of(&[12866], Keep, RAISE),
    // Dal's Phasers and Street Rabbit, 5.63 1400d6a20.
    blank(&[12014], Set(-90.), Set(-90.)),
    pose_of(&[12868], Aim(Base::Hand), Aim(Base::Hand)),
    blank(&[12242, 12356], DROP, RAISE),
    pose_of(&[13710], LOWER, RAISE),
    // The first arm turns by 250 a frame and no faster than 1200 a second.
    pose_of(&[11458, 12300, 13688], Spin(1200.), RAISE),
    pose_of(&[13828], RAISE, LOWER),
    blank(&[12384, 12628], DROP, Turn(-45., 900.)),
    pose_of(&[13326], REST, Turn(330., 1800.)),
    pose_of(&[11464], Keep, Set(-90.)),
    pose_of(&[12184], DROP, Set(-90.)),
    pose_of(&[11384], Keep, Set(-165.)),
    blank(&[11548, 11552], Set(50.), Set(50.)),
    Pose { face: Some(0x1c), ..pose_of(&[14154], Set(0.), Keep) },
    Pose { face: Some(2), ..pose_of(&[13188], LOWER, Turn(-35., 900.)) },
    pose_of(&[13552, 13554], Set(-45.), Set(-45.)),
    pose_of(&[13118], Set(0.), Set(0.)),
    // Scepter of Shadows, 5.63 14008c490.
    pose_of(&[12862], Turn(0., 900.), Turn(270., 1800.)),
    pose_of(&[11438], LOWER, Keep),
    pose_of(&[12172], DROP, Keep),
    blank(&[11720], Turn(-45., 450.), Turn(45., 450.)),
    // 15 degrees a frame, taken as 60 frames a second. A target below 0 is never quite reached.
    Pose { face: Some(0x1c), ..pose_of(&[11674], Turn(-120., 900.), Turn(-90., 900.)) },
    // The first arm points at the target.
    pose_of(&[13330, 14240, 14266, 14960], Aim(Base::Hand), Keep),
    pose_of(&[11460, 11534, 12286, 12416, 13022, 13024, 13116], Aim(FEET), Keep),
    pose_of(&[12000], Aim(FEET), Set(20.)),
    pose_of(&[11704, 11706], Aim(FEET), REST),
    pose_of(&[13424, 13964], Aim(Base::Below), Keep),
    pose_of(&[12564], Aim(Base::At(6., -14.)), Keep),
    pose_of(&[14028], Aim(Base::Hand), Set(0.)),
    pose_of(&[11876], Follow(FEET, 800.), Keep),
    pose_of(&[11814], Follow(Base::Hand, 600.), Turn(0., 600.)),
    // The second arm does.
    pose_of(&[13058, 13322, 13642, 13936, 14082], Keep, Aim(Base::Hand)),
    blank(&[14292], Keep, Aim(Base::Hand)),
    Pose { face: Some(0xc), ..pose_of(&[13412, 13414], Keep, Aim(Base::Hand)) },
    pose_of(&[12658, 12846, 13578], DROP, Aim(Base::Hand)),
    pose_of(&[13332], LOWER, Aim(Base::Hand)),
    pose_of(&[14158], Set(0.), Aim(Base::Hand)),
    blank(&[13934], REST, Aim(FEET)),
    pose_of(&[13410], DROP, Aim(Base::Below)),
    pose_of(&[13190], Keep, Aim(Base::At(0., -16.))),
    pose_of(&[11354, 12410], Keep, Aim(ROOT)),
    // From the cloud's balloon; the middle of the pet stands in for it.
    pose_of(&[12350], Keep, Aim(Base::Pet(0., 0.))),
    blank(&[11562], REST, Aim(Base::Pet(20., -2.))),
    pose_of(&[10996], REST, Aim(SHOULDER)),
    pose_of(&[13712, 13962], Keep, Along),
    // Both do.
    pose_of(&[11762], Aim(SHOULDER), Aim(SHOULDER)),
    pose_of(&[12420], Aim(FEET), Aim(FEET)),
    // Only the face changes.
    pose_of(&[
        11506, 11508, 11594, 11818, 11882, 11884, 11994, 12024, 12232, 12240, 12246, 12248, 12302, 12374, 12432, 12434,
        12640, 12642, 12644, 12850, 12870, 12958, 13114, 13136, 13498, 13824, 13826, 13970, 14072, 14092,
    ], Keep, Keep),
    blank(&[11622, 11768, 12180, 13630, 13632], Keep, Keep),
];

/// Classes that move the arms by a clock or by where the arms already are.
const HARP: u16 = 11718;
const WAND: u16 = 12412;
const DRUM: u16 = 13060;
const OSSORY: u16 = 13324;
const BEAT_BOX: u16 = 11536;
const ASTRAL: u16 = 14146;
const ROYAL_ASTRAL: u16 = 14148;

/// What such a class remembers from one frame to the next.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Swing {
    time: f32,
    step: u8,
    turned: bool,
}

/// The item whose class owns a punch of this type, or 0.
fn item(player: &Player, kind: u8) -> u16 {
    let looks = player.looks();
    match kind {
        236 if looks.contains(&11354) => 11354,
        238 => looks[5],
        239 => looks[4],
        240 => looks[6],
        _ => crate::clothing::own_punches::puncher(player, kind),
    }
}
fn by_class(kind: u8) -> bool {
    matches!(kind, 236 | 238..=240) || crate::clothing::own_punches::slot(kind).is_some()
}
fn find(player: &Player, item: u16) -> Option<Pose> {
    let formed = |bit: u32| player.body.may_2019 & 1 << bit != 0;
    let refuses = match item {
        12018 => formed(21),
        12640 => player.pet.item != item,
        13964 | 13424 => crate::body_effects::fighter(player),
        _ => false,
    };
    // These two still answer once their wearer is transformed, but move nothing.
    let rests = matches!(item, 12016) && formed(21) || matches!(item, 12872 | 12874) && formed(26);
    let pose = POSES.iter().find(|p| p.items.contains(&item)).filter(|_| !refuses)?;
    Some(if rests { Pose { arms: [Keep; 2], ..*pose } } else { *pose })
}
fn clocked(item: u16) -> bool {
    matches!(item, HARP | WAND | DRUM | OSSORY | BEAT_BOX | ASTRAL | ROYAL_ASTRAL)
}

/// The type `UpdatePunch` sees, or 0 where the fist stretches. `raw` is the type of the punch and
/// `kind` the same, or 0 when `OnPunchStart` has no case for it.
pub fn pose_type(player: &Player, raw: u8, kind: u8) -> u8 {
    // `UpdatePunch` has a pose for these that `OnPunchStart` starts like a plain punch.
    let kind = if matches!(raw, 85 | 133 | 162 | 166 | 175 | 182 | 183 | 199 | 236) { raw } else { kind };
    let kind = crate::clothing::punch_types::pose(player, kind);
    let item = item(player, kind);
    let file = player.wardrobe.poses(kind);
    if !by_class(kind) || clocked(item) || find(player, item).is_some() || file && kind != 236 { kind } else { 0 }
}

/// Moves the arms for one frame. False for types without a class.
pub fn pose(player: &mut Player, dt: f32) -> bool {
    let Some(action) = player.pose.interaction.as_ref().filter(|a| !a.build && by_class(a.weapon.kind)) else {
        return false;
    };
    let target = action.target;
    let item = item(player, action.weapon.kind);
    if clocked(item) {
        clock(player, item, target, dt);
        return true;
    }
    // What is left has a file, which moves the arms while it is drawn.
    let Some(pose) = find(player, item) else { return true };
    let goals = pose.arms.map(|arm| match arm {
        Aim(from) | Follow(from, _) => aim(player, from, target),
        Along => {
            let line = bearing(spot(player, Base::Hand), target);
            if player.facing_left { (180. - line).rem_euclid(360.) } else { line }
        }
        _ => 0.,
    });
    for ((arm, does), goal) in player.pose.angles.iter_mut().zip(pose.arms).zip(goals) {
        match does {
            Keep => {}
            Set(to) => *arm = to.rem_euclid(360.),
            Turn(to, speed) => approach_angle(arm, to, dt * speed),
            Spin(speed) => *arm = (*arm + dt * speed).rem_euclid(360.),
            Aim(_) | Along => *arm = goal,
            Follow(_, speed) => approach_angle(arm, goal, dt * speed),
        }
    }
    if let Some(face) = pose.face {
        player.pose.body_frame = face;
    }
    true
}

fn spot(player: &Player, from: Base) -> [f32; 2] {
    let body = Body::of(player);
    let [sx, sy] = crate::clothing::area_items::scale(player);
    match from {
        Base::Hand => body.hand(player.pose.angles[1], 6., 4.),
        Base::At(x, y) => body.at(x * sx, y * sy),
        Base::Below => body.at(0., 0.),
        Base::Pet(ahead, below) => {
            let pet = &player.pet;
            [pet.pos[0] + if pet.left { -ahead } else { ahead }, pet.pos[1] - 16. + below]
        }
    }
}
fn aim(player: &Player, from: Base, [x, y]: [f32; 2]) -> f32 {
    let below = if from == Base::Below { 16. } else { 0. };
    Body::of(player).arm(spot(player, from), [x, y + below])
}

/// The arm of the Astral Crest, which reads the angle upside down for who faces left.
fn crest_arm(player: &Player, arm: f32, [x, y]: [f32; 2]) -> f32 {
    let body = Body::of(player);
    let [sx, sy] = body.scale;
    let hand = body.hand(body.dir * arm, 6., 4.);
    let ahead = 24.1 * sy - if sy > 1.01 { 1.4 * sy } else { 0. };
    let below = 5.2 * sx + if sy < 0.99 { 4. * sx } else { 0. } - body.lift * sy;
    let [dx, dy] = [x - hand[0] - ahead * body.dir, (y - hand[1] - below) * body.dir];
    let angle = dy.atan2(dx).to_degrees() - 90. * body.dir;
    match angle {
        a if !player.facing_left => a.clamp(-175., -26.),
        a if a > 0. && a < 45. => -15.,
        a if a > 0. && a < 220. => a.clamp(190., 220.),
        a if a < 0. && a > -20. => -75.,
        a => a,
    }
}

fn clock(player: &mut Player, item: u16, target: [f32; 2], dt: f32) {
    let mut swing = player.clothing_punches.swing;
    let mut arms = player.pose.angles;
    let mut face = Some(4);
    swing.time += dt;
    match item {
        // The hands pluck in turn: the first one for a single frame every 0.2 s.
        HARP => {
            let tile = |at: [f32; 2]| at.map(|v| (v / 32.).floor());
            let own = tile(Body::of(player).at(0., -16.)) == tile(target);
            let to = if own { 270. } else { aim(player, Base::Hand, target) };
            if swing.time <= 0.2 {
                approach_angle(&mut arms[0], 0., dt * 450.);
                arms[1] = to;
            } else {
                swing.time = 0.;
                arms[0] = to;
            }
        }
        WAND => {
            if swing.time > 0.12 {
                (swing.time, swing.turned) = (0., !swing.turned);
            }
            approach_angle(&mut arms[0], if swing.turned { 270. } else { 180. }, dt * 1200.);
        }
        // `s_stickPunchAngles`, a new one every 100 ms.
        DRUM => {
            swing.time %= 0.3;
            arms = [[225., 270., 345.][((swing.time / 0.1) as usize).min(2)]; 2];
        }
        OSSORY => {
            face = None;
            match arms[0] {
                a if (a - 315.).abs() < 0.01 => swing.turned = true,
                a if (a - 225.).abs() < 0.01 => swing.turned = false,
                _ => {}
            }
            approach_angle(&mut arms[0], if swing.turned { 225. } else { 315. }, dt * 900.);
        }
        // 14037d660: the back arm points, but not at every angle. `CanRenderEffects` is not met by
        // a ghost or somebody transformed.
        ASTRAL | ROYAL_ASTRAL => {
            let m = crate::clothing::effects::Motion::of(player);
            if !m.hidden && !m.ghost {
                arms[0] = crest_arm(player, arms[0], target).rem_euclid(360.);
            }
        }
        // `UpdateArmsOnPunch`, 5.43 only, unverified in 5.63: another pair of angles every second.
        _ => {
            if swing.time >= 1. {
                (swing.time, swing.step) = (0., (swing.step + 1) % 4);
            }
            let to = match (swing.step % 2, swing.turned) {
                (0, false) => 135.,
                (0, true) => 225.,
                (_, false) => 45.,
                (_, true) => 315.,
            };
            let apart = (to - arms[0]).abs();
            let speed = if apart > 90. && apart < 180. { 1000. } else { 560. };
            for (arm, to) in arms.iter_mut().zip([to, 360. - to]) {
                approach_angle(arm, to, dt * speed);
            }
            if (to - arms[0]).abs() <= 1. {
                swing.turned = !swing.turned;
            }
        }
    }
    player.pose.angles = arms;
    if let Some(face) = face {
        player.pose.body_frame = face;
    }
    player.clothing_punches.swing = swing;
}

#[cfg(test)]
#[path = "punch_poses_tests.rs"]
mod tests;
