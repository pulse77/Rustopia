// SPDX-License-Identifier: MIT
//! The special punches `weapon_punch` does not cover: punches described by items.dat, and the
//! sounds, poses and plain particles of the later weapons. `AvatarRenderData::OnPunchStart`
//! (5.63 `1403c42d0`, customized punches `1403d6700`, their hand spot `1403d6bc0`) and
//! `UpdatePunch` (`1403e78b0`). ParticleV2 emitters are in `punch_emitters`, except the one an
//! item describes.
use crate::avatar::Player;
use crate::avatar_animation::approach_angle;
use crate::emotes::Rand;
use crate::items::ItemDatabase;
use crate::particle_v2::Emit;
use crate::particles::Add;
use crate::weapon_punch::Shot;
use std::borrow::Cow;

const HAT: usize = 0;
const SHOES: usize = 3;
const FACE: usize = 4;
const HAND: usize = 5;
const BACK: usize = 6;
const HAIR: usize = 7;
const NECK: usize = 8;

const MAGEBLADE: u16 = 12342;
const MEDUSA_CROWN: u16 = 0x2484;
const DATEMASTER_ROSE: u16 = 0x247c;
/// The neck item that fires from the shoulder instead of the hand.
pub const SHOULDER_CANNON: u16 = 0x18e0;
const GUN_FLARE: i32 = 0x10;
const CLAW_SLASH: i32 = 0x6e;
const FIREWORK_SHELL: i32 = 0x25;
const META_LASER: i32 = 0x166;

/// `CustomizedPunchInfo`: the punch an item describes in items.dat.
#[derive(Clone, Debug, Default, PartialEq)]
struct Custom {
    starts: bool,
    particle: i32,
    /// A ParticleV2 emitter, which replaces `particle`.
    emitter: i32,
    /// `OP_P2FACING`: the emitter is told which way the avatar faces.
    facing: bool,
    /// `OP_EXTEND_FROM_EMITTER`: it runs until the punch ends.
    extends: bool,
    /// `fire_rate`: seconds between two emitters, or 0.
    rate: f32,
    pattern: i32,
    audio: String,
    params: Vec<f32>,
    flare: bool,
    /// Which arms turn to the target at the start.
    aims: [bool; 2],
    moves: Moves,
}

/// How a customized punch moves the avatar, kept with the hand action.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Moves {
    updates: bool,
    face: u8,
    spins: bool,
    arms: [Option<f32>; 2],
    /// `RFA_HIDEITEM`: the weapon is thrown.
    hides: bool,
    /// The first arm swings back down.
    drops: bool,
}

impl Custom {
    /// `CustomizedPunchInfo::ParseFromStr` `1406372c0`. Unknown words are ignored, as there.
    fn parse(text: &[u8]) -> Self {
        let mut c = Self::default();
        for word in String::from_utf8_lossy(text).split(';') {
            let (key, value) = word.split_once(':').unwrap_or((word, ""));
            let number = || value.trim().parse::<i32>().unwrap_or(0);
            match key {
                "ONPUNCHSTART" => c.starts = true,
                "op_particle1" => c.particle = number(),
                "op_particle2" => c.emitter = number(),
                "OP_P2FACING" => c.facing = true,
                "OP_EXTEND_FROM_EMITTER" => c.extends = true,
                "fire_rate" => c.rate = value.trim().parse().unwrap_or(0.),
                "op_punch_pattern" => c.pattern = number(),
                "op_audio" => c.audio = value.to_owned(),
                "op_params" => c.params = value.split(',').map(|v| v.trim().parse().unwrap_or(0.)).collect(),
                "OP_WITH_PE_GUN_FLARE" => c.flare = true,
                "OP_ARM1TARGET" => c.aims[0] = true,
                "OP_ARM2TARGET" => c.aims[1] = true,
                "UPDATEPUNCH" => c.moves.updates = true,
                "up_face" => c.moves.face = number() as u8,
                "up_arm1" => c.moves.arms[0] = Some(number() as f32),
                "up_arm2" => c.moves.arms[1] = Some(number() as f32),
                "UP_SPINARM2" => c.moves.spins = true,
                "RFA_HIDEITEM" => c.moves.hides = true,
                _ => {}
            }
        }
        c
    }

    /// `CheckPunchPattern`: where the punch leaves the avatar, with the second arm at `arm`.
    fn spot(&self, body: Body, arm: f32) -> [f32; 2] {
        let param = |i: usize| self.params.get(i).copied().filter(|v| *v != 0.);
        if self.pattern == 1 {
            body.at(param(0).unwrap_or(-7.), param(1).unwrap_or(-12.))
        } else {
            body.hand(arm, param(0).unwrap_or(0.) + 6., param(1).unwrap_or(0.) + 4.)
        }
    }
}

/// The clothing slot whose item describes a punch type.
fn custom_slot(kind: u8) -> Option<usize> {
    Some(match kind {
        111 => HAND,
        119 => HAT,
        126 => SHOES,
        127 => HAIR,
        _ => return None,
    })
}
fn custom(kind: u8, player: &Player, items: &ItemDatabase) -> Option<(u16, Custom)> {
    let id = player.clothing[custom_slot(kind)?];
    let text = items.records.get(usize::from(id))?.extension_v11.as_deref()?;
    (id != 0).then(|| (id, Custom::parse(text)))
}

/// Where the avatar stands.
#[derive(Clone, Copy)]
pub struct Body {
    pub middle: f32,
    pub bottom: f32,
    /// -1 facing left, 1 facing right.
    pub dir: f32,
    /// How big the avatar is, and how far below its place the body is drawn (`m_offset`). Only
    /// shoulders and hands use them.
    pub scale: [f32; 2],
    pub lift: f32,
}

impl Body {
    pub fn of(player: &Player) -> Self {
        Self {
            middle: player.position[0] + player.size[0] * 0.5,
            bottom: player.position[1] + player.size[1],
            dir: if player.facing_left { -1. } else { 1. },
            scale: crate::clothing::area_items::scale(player),
            lift: crate::avatar_render::body_lift(player),
        }
    }
    /// The same body where it sits, when it does.
    pub fn on_seat(self, player: &Player) -> Self {
        crate::furniture::chair_position(player).map_or(self, |[middle, bottom]| Self { middle, bottom, ..self })
    }
    /// A point `x` ahead of the middle and `y` below the feet.
    pub fn at(self, x: f32, y: f32) -> [f32; 2] {
        [self.middle + x * self.dir, self.bottom + y]
    }
    /// A point of the body, as `CalulateHandPos` (5.43 140a290e0) finds it.
    fn part(self, x: f32, y: f32) -> [f32; 2] {
        self.at(x * self.scale[0], (self.lift + y) * self.scale[1])
    }
    pub fn shoulder(self) -> [f32; 2] {
        self.part(-7., -14.)
    }
    /// `CalulateHandPosV2`: `ahead` along the arm and `above` it. Arms are stored mirrored.
    pub fn hand(self, arm: f32, ahead: f32, above: f32) -> [f32; 2] {
        let along = self.dir * arm + 90.;
        let [x, y] = step(step([0.; 2], along, ahead), along - 90. * self.dir, above);
        let root = self.part(-7., -12.);
        [root[0] + x * self.scale[0], root[1] + y * self.scale[1]]
    }
    /// The angle of an arm that points from `from` to `target`.
    pub fn arm(self, from: [f32; 2], target: [f32; 2]) -> f32 {
        ((bearing(from, target) - 90.) * self.dir).rem_euclid(360.)
    }
}

pub fn bearing(from: [f32; 2], to: [f32; 2]) -> f32 {
    (to[1] - from[1]).atan2(to[0] - from[0]).to_degrees().rem_euclid(360.)
}
fn length(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
pub fn step(at: [f32; 2], angle: f32, by: f32) -> [f32; 2] {
    let (sin, cos) = angle.to_radians().sin_cos();
    [at[0] + cos * by, at[1] + sin * by]
}
pub fn near(rand: &mut Rand, at: [f32; 2], reach: f32) -> [f32; 2] {
    at.map(|v| v + rand.float(-reach, reach))
}
fn shot(kind: i32, at: [f32; 2], angle: f32, value: f32) -> Shot {
    Shot { kind, at, add: Add { angle, value, ..Add::default() } }
}
/// One particle from `at` towards the target.
fn towards(kind: i32, at: [f32; 2], target: [f32; 2]) -> Shot {
    shot(kind, at, bearing(at, target), length(at, target))
}

/// The sound of a punch type: `None` when `weapon_punch` knows it, `Some(None)` for silence.
/// `weapon_sfx` replaces it there.
pub fn sound(
    kind: u8,
    player: &mut Player,
    items: &ItemDatabase,
    rand: &mut Rand,
    now_ms: u64,
) -> Option<Option<Cow<'static, str>>> {
    let worn = player.clothing;
    let own = |id: u16| {
        let file = &items.records.get(usize::from(id))?.extra_file;
        (!file.is_empty()).then(|| String::from_utf8_lossy(file).into_owned())
    };
    // Items with a sound of their own.
    let speaker = match kind {
        137 | 141 | 144 | 208 | 213 | 218 | 222 | 226 | 227 | 229 | 231 | 234 => Some(worn[HAND]),
        crate::clothing::hand_emitters::OWN_CLASS if worn[HAND] == crate::clothing::hand_emitters::MEKLETH => {
            Some(worn[HAND])
        }
        114 if worn[HAND] == 0x1f42 => Some(worn[HAND]),
        139 | 140 | 225 | 232 => Some(worn[SHOES]),
        200 => Some(0x2a86),
        202 => Some(0x2a8a),
        204 => Some(0x2aa2),
        211 => Some(0x2b2c),
        217 | 221 => Some(0x2b4c),
        220 => Some(0x2b6c),
        223 => Some(worn[FACE]),
        224 | 235 => Some(worn[NECK]),
        228 => Some(0x2bf2),
        230 => Some(worn[BACK]),
        // The shards of an artifact (5.43 `PUNCH_TYPE_ANCIENT_SHARDS`).
        145 => Some(player.custom.other),
        _ => None,
    };
    let looks = player.looks();
    let voice =
        crate::clothing::own_punches::voice(kind, &looks).or_else(|| crate::clothing::punches::voice(kind, &looks));
    let puncher = crate::clothing::own_punches::slot(kind).map_or(0, |slot| looks[slot]);
    if player.clothing_punches.weapons.quiet(puncher, now_ms) {
        return Some(None);
    }
    match voice {
        Some(crate::clothing::own_punches::Voice::Item(id)) => return Some(own(id).map(Cow::Owned)),
        Some(crate::clothing::own_punches::Voice::File(file)) => return Some(Some(Cow::Borrowed(file))),
        None => {}
    }
    if let Some(id) = speaker {
        let fallback = matches!(kind, 139 | 140).then_some("audio/galac_mini.wav");
        return Some(own(id).map(Cow::Owned).or(fallback.map(Cow::Borrowed)));
    }
    if custom_slot(kind).is_some() {
        let audio = custom(kind, player, items).filter(|(_, c)| c.starts).map(|(_, c)| c.audio);
        return Some(audio.filter(|a| !a.is_empty()).map(Cow::Owned));
    }
    // These wait for the last sound to end.
    if matches!(kind, 112..=114) && (kind == 113 && player.extra.seat.sitting || !player.can_play_audio_again(now_ms)) {
        return Some(None);
    }
    let name = match kind {
        95 | 186 | 192 => "audio/punch_miss.wav",
        // `IsMagesOrbType2` 1403fe780: the orb changes every one and a half seconds.
        96 if now_ms % 3000 < 1500 => "audio/swoosh.wav",
        96 | 142 | 154 | 156 | 159..=161 | 190 | 196 | 219 => "audio/flame_go.wav",
        108 => ["audio/airy01.wav", "audio/airy02.wav", "audio/airy03.wav"][rand.int(0, 3) as usize],
        109 | 116 => "audio/gunshot.wav",
        112 => "audio/ratatat.wav",
        113 => "audio/ionic_pulse.wav",
        114 => "audio/coin_flip.wav",
        128 => "audio/laser.wav",
        149 => "audio/ch_slash.wav",
        150 => "audio/lightning.wav",
        151 | 167 | 191 => "audio/arrow_thwip.wav",
        163 | 180 if worn[HAND] == 0xc24 => "audio/ch_slash.wav",
        163 | 180 | 181 | 203 | 216 => "audio/slash.wav",
        165 => "audio/lil_hiss.wav",
        169 => "audio/click_8bit.wav",
        170 | 210 | 233 => "audio/mlaunch.wav",
        // Every tenth punch of the bat; the original counts them.
        173 if rand.int(0, 10) == 0 => "audio/cracker_bang.wav",
        173 => "audio/punch_miss.wav",
        178 | 184 | 189 | 193 | 198 | 201 | 205 | 206 => "audio/fireball.wav",
        179 => "audio/squirt.wav",
        185 => "audio/goose_honk_2.wav",
        187 => "audio/bigboom.wav",
        188 => "audio/harp.wav",
        194 => "audio/thwoop.wav",
        195 => "audio/sheep_machine_gun2.wav",
        197 => "audio/slap.wav",
        _ => return None,
    };
    Some(Some(name.into()))
}

/// What the special types add to the start of a punch: their particles, and the arms that are
/// set at once. Called at the end of `weapon_punch::begin`.
pub fn begin(player: &mut Player, items: &ItemDatabase, kind: u8, rand: &mut Rand) -> Vec<Shot> {
    let body = Body::of(player);
    let worn = player.clothing;
    let Some(mut target) = player.pose.interaction.as_ref().map(|a| a.target) else {
        return Vec::new();
    };
    let mut shots = Vec::new();
    let arms = &mut player.pose.angles;
    let hold = body.arm(body.shoulder(), target);
    match kind {
        163 | 180 | 203 => arms[1] = hold,
        177 => *arms = [0., hold],
        164 => *arms = [hold; 2],
        222 => arms[1] = body.arm(body.hand(arms[1], 6., 4.), target),
        231 => arms[1] = if player.grounded { 270. } else { 180. },
        132 => {
            let seat = player.extra.seat.sitting.then_some(player.facing_left);
            let arm = bearing(body.shoulder(), target) - 90.;
            arms[1] = (sniper_arm(arm.rem_euclid(360.), seat) * body.dir).rem_euclid(360.);
        }
        _ => {}
    }
    match kind {
        8 if worn[NECK] == SHOULDER_CANNON => {
            let from = body.at(0., -18.);
            shots.push(towards(0xf8, from, target));
            shots.push(shot(0xf9, from, 0., 1.));
        }
        109 => {
            let aim = bearing(body.shoulder(), target);
            let muzzle = step(step(body.shoulder(), aim, 17.), aim - 90. * body.dir, 2.);
            // Now and then the streamer blaster lets off a firework instead.
            if rand.int(0, 100) < 6 {
                let up = match aim {
                    a if !(90. ..350.).contains(&a) => -45.,
                    a if a < 190. => 225.,
                    a => a,
                };
                shots.push(shot(FIREWORK_SHELL + rand.int(0, 4), muzzle, up, length(muzzle, target)));
            } else if !player.invisible {
                let streamers = Emit { angle: aim, target, single: true, ..Emit::new(0xb7, muzzle) };
                crate::punch_emitters::custom(player, streamers, 0.);
            }
        }
        122 => {
            target = near(rand, target, 6.);
            shots.push(towards(0x122, body.at(6., -24.), target));
        }
        128 => {
            let color = match worn[FACE] {
                0x2270 => Some(0),
                0x2276 => Some(1),
                0x2274 => Some(2),
                0x2272 => Some(3),
                _ => None,
            };
            if let Some(color) = color {
                let from = body.at(6., -24.);
                shots.push(shot(0x13a + color, from, 0., 1.));
                shots.push(towards(0x136 + color, from, target));
            }
        }
        134 => {
            let mut fist = towards(0x149, body.shoulder(), target);
            fist.add.hit = player.net_id;
            shots.push(fist);
        }
        142 => shots.push(towards(0x15a - i32::from(player.facing_left), body.at(0., -16.), target)),
        181 => {
            let at = near(rand, target, 8.);
            shots.push(shot(CLAW_SLASH, at, rand.float(0., 360.), 16.));
        }
        _ => {}
    }
    let mut moves = Moves::default();
    if let Some((id, mut c)) = custom(kind, player, items) {
        // The constructor of the Mageblade's class adds this to what items.dat says.
        if id == MAGEBLADE {
            c.emitter = 0x518;
        }
        moves = c.moves;
        moves.drops = matches!(id, 0x2f46 | 0x3050);
        if kind == 119 && id == MEDUSA_CROWN {
            // One beam from each of three snakes.
            for snake in [[-14., -7.], [-1., -15.], [9., -12.]] {
                shots.push(towards(META_LASER, body.at(6. + snake[0], -24. + snake[1]), target));
            }
        }
        if c.starts && !player.invisible {
            let seat = body.on_seat(player);
            shots.extend(customized(&c, id, seat, target, &mut player.pose.angles, rand));
            let custom_emitter = (c.emitter > 0).then(|| {
                let (feet, spot) = (body.at(0., 0.), c.spot(seat, player.pose.angles[1]));
                let offset = [spot[0] - feet[0], spot[1] - feet[1]];
                let angle = if c.facing { body.dir } else { 0. };
                Emit { offset, angle, target, single: !c.extends, ..Emit::new(c.emitter as u32, feet) }
            });
            if let Some(emit) = custom_emitter {
                crate::punch_emitters::custom(player, emit, c.rate);
            }
        }
    }
    if let Some(action) = &mut player.pose.interaction {
        action.target = target;
        action.weapon.moves = moves;
    }
    if player.invisible { Vec::new() } else { shots }
}

/// `OnPunchStart_CustomizedPunch` 1403d6700.
fn customized(c: &Custom, id: u16, body: Body, target: [f32; 2], arms: &mut [f32; 2], rand: &mut Rand) -> Vec<Shot> {
    let mut from = c.spot(body, arms[1]);
    if c.aims != [false; 2] {
        let aim = body.arm(from, target);
        for (arm, aims) in arms.iter_mut().zip(c.aims) {
            if aims {
                *arm = aim;
            }
        }
        from = c.spot(body, arms[1]);
    }
    let (mut angle, reach) = (bearing(from, target), length(from, target));
    let mut shots = Vec::new();
    if c.emitter == 0 && c.particle != 0 && id != MEDUSA_CROWN {
        if id == DATEMASTER_ROSE {
            from = body.hand(arms[1], 0., 0.);
            angle = bearing(from, target);
            from[0] += angle.to_radians().cos().abs() * c.params.get(1).copied().unwrap_or(0.) * body.dir;
        }
        let mut thrown = shot(c.particle, from, angle, reach);
        // The original counts its shots; only odd and even look different.
        thrown.add.value2 = rand.int(0, 2) as f32;
        shots.push(thrown);
    }
    if c.flare {
        shots.push(shot(GUN_FLARE, from, angle, reach));
    }
    shots
}

/// `OnPunchStart_CheckSniperArm2Angle` 1403d6590: a sniper rifle stays nearly level. `seat` is
/// whether a sitting avatar faces left.
fn sniper_arm(arm: f32, seat: Option<bool>) -> f32 {
    let upper = arm >= 180.;
    match seat {
        Some(true) if upper => match arm {
            a if a < 260. => 100.,
            a if a > 280. => 80.,
            a => a - 180.,
        },
        Some(false) if !upper => match arm {
            a if a < 80. => 260.,
            a if a > 100. => 280.,
            a => a + 180.,
        },
        _ if upper => arm.clamp(260., 280.),
        _ => arm.clamp(80., 100.),
    }
}

/// Whether this tick of a pointing punch scratches the target: `UpdatePunchPetLaser` 1403ee300.
pub fn claws(worn: &[u16; 9], rand: &mut Rand) -> bool {
    (matches!(worn[HAT], 0xe98 | 0x27f8)
        || matches!(worn[SHOES], 0x18c2 | 0x1bea | 0x1f28)
        || worn[HAND] == 0x2af2
        || worn[BACK] == 0x28c6)
        && rand.int(0, 3) != 0
}

/// Whether the hand item is away, thrown by its own punch.
pub fn hides_hand(player: &Player) -> bool {
    player.pose.interaction.as_ref().is_some_and(|a| !a.build && a.weapon.moves.hides)
}

/// `140412501`-`1404125f1`: the item in the hand is away while the punch throws it, and six
/// items are never in the hand of the infected.
pub fn thrown_away(player: &Player) -> bool {
    let hand = player.looks()[HAND];
    if player.state[0] & 1 << 16 != 0 && matches!(hand, 14144 | 10714 | 11118 | 12246 | 12248 | 14092) {
        return true;
    }
    let punch = player.pose.interaction.as_ref().filter(|a| !a.build);
    punch.is_some_and(|a| match a.weapon.kind {
        15 | 35 | 37 | 55 | 82 | 191 => true,
        53 => hand != 2906,
        60 => !matches!(hand, 3214 | 9194),
        105 => hand == 7650,
        146 => hand == 9342,
        _ => false,
    })
}

fn spin(arm: &mut f32, dt: f32) {
    *arm = (*arm + dt * 1500.).rem_euclid(360.);
}

/// Moves the arms and face of the special types for one frame. False when `weapon_punch` knows
/// the type.
pub fn pose(player: &mut Player, rand: &mut Rand, dt: f32) -> bool {
    let body = Body::of(player);
    let worn = player.clothing;
    let Some(action) = player.pose.interaction.as_mut().filter(|a| !a.build) else {
        return false;
    };
    let kind = action.weapon.kind;
    let moves = action.weapon.moves;
    if kind == 169 {
        action.target = near(rand, action.target, 6.);
    }
    let target = action.target;
    let arm = &mut player.pose.angles;
    let mut turn = |first: Option<(f32, f32)>, second: Option<(f32, f32)>| {
        for (arm, to) in arm.iter_mut().zip([first, second]) {
            if let Some((to, speed)) = to {
                approach_angle(arm, to, dt * speed);
            }
        }
    };
    let feet = {
        let side = if target[0] < body.middle { -1. } else { 1. };
        let aim = bearing([body.middle, body.bottom], target) - 90.;
        (aim * side).rem_euclid(360.)
    };
    let mut face = 4;
    match kind {
        111 | 119 | 126 | 127 => {
            face = 0;
            if moves.updates {
                face = moves.face;
                if moves.spins {
                    spin(&mut player.pose.angles[1], dt);
                }
                // Hats and hair only spin the arm.
                if matches!(kind, 111 | 126) {
                    for (arm, to) in player.pose.angles.iter_mut().zip(moves.arms) {
                        if let Some(to) = to {
                            approach_angle(arm, to, dt * 450.);
                        }
                    }
                    if moves.drops {
                        approach_angle(&mut player.pose.angles[0], 0., dt * 1200.);
                    }
                }
            }
        }
        96 => {
            turn(None, Some((20., 900.)));
            player.pose.angles[0] = body.arm(body.at(7., -14.), target);
        }
        112 if worn[FACE] != 0 => turn(Some((-60., 450.)), Some((60., 450.))),
        113 if worn[SHOES] != 0 => {
            let aim = body.arm(body.hand(player.pose.angles[1], 6., 4.), target);
            approach_angle(&mut player.pose.angles[0], 0., dt * 450.);
            approach_angle(&mut player.pose.angles[1], aim, dt * 900.);
        }
        120 | 124 | 157 | 158 | 168 | 170 | 171 | 185 | 187 | 189 => turn(Some((240., 450.)), Some((0., 450.))),
        122 => player.pose.angles = [0.; 2],
        129 => turn(Some((-30., 800.)), Some((5., 800.))),
        141 => {
            for arm in &mut player.pose.angles {
                let to = match *arm {
                    a if a < 270. => 270.,
                    a if a > 270. => 180.,
                    _ => 200.,
                };
                approach_angle(arm, to, dt * 900.);
            }
        }
        152 => turn(None, Some((-244., 860.))),
        // A lightning ball in one hand, a dragon or a spirit beside the wearer, and a pizza.
        133 | 199 => {
            turn(Some((0., 450.)), None);
            spin(&mut player.pose.angles[1], dt);
        }
        162 => {
            turn(None, Some((20., 900.)));
            // Not mirrored for a wearer who faces left.
            player.pose.angles[0] = (bearing(body.at(0., -14.), target) - 90.).rem_euclid(360.);
        }
        164 | 194 => {
            turn(Some((0., 450.)), None);
            if kind == 194 {
                player.pose.angles[1] = body.arm(body.shoulder(), target);
            }
        }
        167 | 174 | 200 => spin(&mut player.pose.angles[1], dt),
        169 => {
            turn(Some((0., 900.)), None);
            player.pose.angles[1] = body.arm(body.shoulder(), target);
        }
        166 | 173 | 175 | 183 => turn(Some((270., 860.)), Some((0., 450.))),
        176 | 210 => turn(Some((0., 450.)), Some((0., 450.))),
        179 => turn(Some((0., 900.)), Some((200., 1800.))),
        188 => turn(Some((200., 900.)), Some((200., 900.))),
        190 => turn(Some((0., 450.)), Some((270., 860.))),
        192 | 233 => {
            let aim = body.arm(body.hand(player.pose.angles[1], 6., 4.), target);
            approach_angle(&mut player.pose.angles[0], aim, dt * if kind == 192 { 1250. } else { 600. });
            if kind == 233 {
                approach_angle(&mut player.pose.angles[1], 0., dt * 600.);
            }
        }
        193 | 197 | 201 | 204 | 223 => turn(Some((0., 450.)), Some((feet, 450.))),
        235 => turn(Some((feet, 450.)), Some((0., 450.))),
        209 => spin(&mut player.pose.angles[0], dt),
        211 => {
            turn(None, Some((-250., 1200.)));
            player.pose.angles[0] = (player.pose.angles[0] + dt * 1200.).rem_euclid(360.);
        }
        213 | 217 | 228 => turn(None, Some((-250., 1200.))),
        220 | 230 => {
            player.pose.angles[0] = body.arm(body.hand(player.pose.angles[1], 6., 4.), target);
        }
        221 => turn(None, Some((-90., 860.))),
        222 => player.pose.angles[1] = body.arm(body.hand(player.pose.angles[1], 6., 4.), target),
        224 => {
            let aim = body.arm(body.hand(player.pose.angles[1], 6., 4.), target);
            approach_angle(&mut player.pose.angles[0], aim, dt * 900.);
        }
        186 => face = 0x1d,
        195 => face = 0x11,
        // The face stays as well.
        149 | 202 => return true,
        177 | 178 | 181 | 184 | 198 | 205 | 225 | 227 | 231 | 232 | 234 => {}
        _ => return false,
    }
    player.pose.body_frame = face;
    true
}

#[cfg(test)]
#[path = "punch_effects_tests.rs"]
mod tests;
