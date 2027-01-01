//! What a worn weapon does when its owner punches: the sound, the shot and the arm pose.
//! `AvatarRenderData::OnPunchStart` (5.43 140a34ea0, 5.63 1403c42d0) and `UpdatePunch`
//! (5.43 140a58460 family, 5.63 1403e78b0). Types whose only effect is a ParticleV2 emitter
//! get their pose and sound here; the emitters are in `punch_emitters`.
use crate::avatar::Player;
use crate::avatar_animation::approach_angle;
use crate::emotes::Rand;
use crate::items::ItemDatabase;
use crate::particles::{Add, Hold};

/// A particle for the world, at a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub kind: i32,
    pub at: [f32; 2],
    pub add: Add,
}

/// The state of a weapon's punch, kept with the hand action.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Weapon {
    /// The type that chooses the pose, or 0 for the stretched fist.
    pub kind: u8,
    /// The effective punch type, whatever becomes of the arms.
    pub fired: u8,
    /// `ticker`: the time until the next bit of a flame.
    pub ticker: f32,
    pub moves: crate::punch_effects::Moves,
}

pub const MUSIC: u8 = 18;
pub const SONIC_WAVE: u8 = 64;
const SKULL: u8 = 72;
const PET_PUNCH: u8 = 7;
const THROW_BALL: u8 = 53;
const BALLOONS: u8 = 78;
/// How long flames burn, and how long the pose is held.
const BURN: f32 = 0.2;
const HOLD: f32 = 0.25;

/// Types that end in the default case of `OnPunchStart` and stretch the fist.
fn stretches(kind: u8) -> bool {
    matches!(kind, 0 | 24 | 85 | 133 | 162 | 166 | 175 | 182 | 183 | 199 | 207 | 212 | 214 | 215 | 236)
}

/// The punch type after the special hands and `DoPunchFuelCheck` have had their say.
pub fn effective(player: &Player) -> u8 {
    let kind = full_type(player);
    if stretches(kind) { 0 } else { kind }
}
/// The same before the types that stretch the fist become 0.
pub(crate) fn full_type(player: &Player) -> u8 {
    type_with(player, &player.wardrobe)
}
/// `full_type` for a player whose wardrobe is being worked on.
pub fn type_with(player: &Player, wardrobe: &crate::clothing::render::Wardrobe) -> u8 {
    let worn = &player.clothing;
    let kind = crate::clothing::punch_types::change(player, player.extra.punch_type);
    let kind = wardrobe.punch_type(kind, player.extra.seat.sitting);
    let mut kind = crate::lightning_punch::punch_type(player, kind);
    if worn[4] == 0x10c0 && kind != MUSIC {
        kind = THROW_BALL;
    } else if worn[5] == 0x12e8 {
        kind = BALLOONS;
    } else if kind == 0
        && (matches!(worn[5], 0x1d06 | 0x28d6 | 0x2d64 | 0x29e8 | 0x2dc0 | 0x2ff8 | 0x3308 | 0x376c | 0x3b2c)
            || (0x2968..=0x2976).contains(&worn[5]) && worn[5] & 1 == 0)
    {
        kind = PET_PUNCH;
    }
    kind = match (worn[5], worn[6]) {
        (0x6d4, 0x6d2) => 19,
        (0x6d4, 0x7a8) => 28,
        (0x6d4, 0xac6) => 48,
        (0x6d4, 0x2146) => 125,
        (0xcca, 0x6d2 | 0xac6) => 62,
        (0xcca, 0x7a8) => 63,
        (0x1f78, _) => 117,
        _ => kind,
    };
    kind = crate::lightning_punch::late_type(player, kind);
    let ghost = player.state[0] & 0x10000 != 0;
    let plain = player.invisible || ghost;
    if plain && !matches!(kind, MUSIC | SKULL) {
        kind = 0;
    }
    crate::clothing::punch_types::by_gun(worn[5]).filter(|_| !ghost).unwrap_or(kind)
}

fn bearing(from: [f32; 2], to: [f32; 2]) -> f32 {
    (to[1] - from[1]).atan2(to[0] - from[0]).to_degrees().rem_euclid(360.)
}
fn length(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
fn along(at: [f32; 2], angle: f32, by: f32) -> [f32; 2] {
    let (sin, cos) = angle.to_radians().sin_cos();
    [at[0] + cos * by, at[1] + sin * by]
}

/// Where everything is during one frame of a punch.
struct Stance<'a> {
    middle: f32,
    bottom: f32,
    /// -1 facing left, 1 facing right.
    dir: f32,
    scale: [f32; 2],
    lift: f32,
    target: [f32; 2],
    worn: &'a [u16; 9],
    mouth: Option<[f32; 2]>,
    /// The pet item, or 0.
    pet: u16,
    pet_left: bool,
    id: i32,
    rand: &'a mut Rand,
    shots: Vec<Shot>,
}

impl Stance<'_> {
    /// The shoulder of the arm that holds the weapon.
    fn shoulder(&self) -> [f32; 2] {
        [self.middle - 7. * self.dir * self.scale[0], self.bottom + (self.lift - 14.) * self.scale[1]]
    }
    fn eyes(&self) -> [f32; 2] {
        [self.middle + 8. * self.dir, self.bottom - 26.]
    }
    /// A pet's mouth, or its owner's middle when there is no pet.
    fn mouth(&self) -> [f32; 2] {
        let [x, y] = self.mouth.unwrap_or([self.middle, self.bottom - 15.]);
        [x, y + 8.]
    }
    fn any(&mut self, reach: f32) -> f32 {
        self.rand.float(-reach, reach)
    }
    fn near(&mut self, at: [f32; 2], reach: f32) -> [f32; 2] {
        [at[0] + self.any(reach), at[1] + self.any(reach)]
    }
    fn put(&mut self, kind: i32, at: [f32; 2], angle: f32, value: f32) {
        self.shots.push(Shot { kind, at, add: Add { angle, value, ..Add::default() } });
    }
    /// One particle from `at` towards the target.
    fn shoot(&mut self, kind: i32, at: [f32; 2]) {
        self.put(kind, at, bearing(at, self.target), length(at, self.target));
    }
    /// The end of a barrel, `ahead` along the shot and `above` it.
    fn muzzle(&self, from: [f32; 2], ahead: f32, above: f32) -> [f32; 2] {
        let angle = bearing(from, self.target);
        along(along(from, angle, ahead), angle - 90. * self.dir, above)
    }
    fn sparks(&mut self, kind: i32) {
        for _ in 0..5 {
            let at = self.near(self.target, 4.);
            let angle = self.rand.float(0., 360.);
            self.put(kind, at, angle, f32::from(kind != 0x35));
        }
    }
    /// The sparkles a golden blade sheds on its way to the target.
    fn trail(&mut self, kind: i32) {
        let from = self.shoulder();
        let (angle, reach) = (bearing(from, self.target), length(from, self.target));
        for _ in 0..10 {
            let r = self.rand.float(reach * 0.25, reach);
            let spread = (90. - r * 0.7).max(10.);
            let at = along(from, angle + self.any(spread), r);
            self.put(kind, at, 0., 1.);
        }
    }
}

/// Starts a punch: picks the pose, plays the sound and fires. Called once per punch, before
/// `PlayerAnimation::update_hand`.
pub fn begin(player: &mut Player, items: &ItemDatabase, rand: &mut Rand, now_ms: u64) -> Vec<Shot> {
    let kind = effective(player);
    let Some(target) = player.pose.interaction.as_ref().filter(|a| !a.build).map(|a| a.target) else {
        return Vec::new();
    };
    let raw = full_type(player);
    let posed = crate::clothing::punch_poses::pose_type(player, raw, kind);
    let own = if crate::clothing::own_punches::tonfa(raw) { raw } else { kind };
    player.punches.reset();
    let worn = player.clothing;
    let spoken = player.wardrobe.punch_sound(raw, items, now_ms);
    let looks = player.looks();
    for slot in spoken.iter().flat_map(|s| &s.0) {
        let custom = &player.extra.weapon_sfx[0];
        let file = items.records.get(usize::from(looks[*slot])).map(|i| String::from_utf8_lossy(&i.extra_file).into_owned());
        if let Some(name) = if custom.is_empty() { file.filter(|f| !f.is_empty()) } else { Some(custom.clone()) } {
            player.sound(name);
        }
    }
    let swing = player.wardrobe.swing_sound();
    let name = match (&spoken, swing) {
        // A file that keeps the ordinary sound has the fist's, or the one a file puts in its place.
        (Some((_, false)), _) => None,
        (Some((_, true)), Some(swing)) => {
            player.sound(swing);
            None
        }
        (Some((_, true)), None) => Some("audio/punch_miss.wav".into()),
        (None, Some(swing)) if kind == 0 => {
            player.sound(swing);
            None
        }
        (None, _) => sound(own, player, items, rand, now_ms),
    };
    if let Some(name) = name {
        // The Harvest Jade Hat's sound (item 11250) waits for the shared audio gate.
        if kind == 228 {
            if let Some(name) = crate::weapon_feedback::weapon_sound(player, name, now_ms) {
                player.sound(name);
            }
        } else {
            let custom = &player.extra.weapon_sfx[0];
            let name = if custom.is_empty() { name } else { custom.clone().into() };
            player.sound(name);
        }
    }
    let attack = match kind {
        7 => 0.25,
        12 | 14 | 25 | 26 | 31 | 52 | 59 | 61 | 67 | 68 | 70 | 93 | 99 | 120 | 121 | 124 | 157 | 168 => 0.1,
        _ => 0.,
    };
    if attack > 0. {
        player.pet.attack(attack, (kind != PET_PUNCH).then_some(target));
    }
    let mut s = stance(player, target, rand);
    let shoulder = s.shoulder();
    if matches!(kind, 10 | 12 | 13 | 14 | 22 | 25 | 26 | 31 | 42 | 59 | 61 | 65 | 67 | 68 | 70 | 75 | 93 | 99 | 120)
        || matches!(kind, 121 | 124 | 138 | 157 | 168)
    {
        s.target = s.near(target, 6.);
    }
    fire(kind, &mut s);
    if worn[6] == 0x11b6 && !player_hidden(kind) {
        let (left, right, y) = (s.middle - 26., s.middle + 26., s.bottom - 14.);
        s.shoot(0x6d, [left, y]);
        s.shoot(0x6d, [right, y]);
    }
    let (aimed, shots, dir) = (s.target, std::mem::take(&mut s.shots), s.dir);
    let hold = mirrored(bearing(shoulder, aimed) - 90., dir);
    let shots = if player.invisible { Vec::new() } else { shots };
    if let Some(action) = &mut player.pose.interaction {
        action.target = aimed;
        action.weapon = Weapon { kind: posed, fired: own, ..Default::default() };
    }
    let arms = &mut player.pose.angles;
    match kind {
        // Both arms draw the bow or hold the wand.
        2 | 4 | 27 => *arms = [hold; 2],
        66 => *arms = [0., hold],
        3 | 5 | 8 | 9 | 34 | 44 | 45 | 51 | 57 | 62 | 63 | 69 | 72 | 78 | 83 | 86 | 89 | 90 | 94 | 97 | 100 | 106..=109
        | 115..=118 | 123 | 132 | 29 | 30 | 43 | 136 | 114 | 134 | 135 => arms[1] = hold,
        54 => *arms = [180., 250.],
        47 | 49 | 131 => *arms = [270., 145.],
        148 => *arms = [270.; 2],
        _ => {}
    }
    if kind == 9 && worn[5] == 0x17aa {
        arms[0] = hold;
    }
    let mut shots = shots;
    if let Some(throw) = crate::thrown_items::throw(kind, player, aimed, rand) {
        if let Some(arm) = throw.arm {
            player.pose.angles[1] = arm;
        }
        if !player.invisible {
            shots.extend(throw.shots);
        }
    }
    shots.extend(crate::punch_effects::begin(player, items, kind, rand));
    crate::punch_emitters::begin(player, items, raw, kind, now_ms, rand);
    shots
}

/// Whether the punch fell back to a plain one because its particles are off.
fn player_hidden(kind: u8) -> bool {
    kind == MUSIC
}

/// Arm angles are drawn mirrored on an avatar facing left.
fn mirrored(angle: f32, dir: f32) -> f32 {
    (angle * dir).rem_euclid(360.)
}

fn stance<'a>(player: &'a Player, target: [f32; 2], rand: &'a mut Rand) -> Stance<'a> {
    Stance {
        middle: player.position[0] + player.size[0] * 0.5,
        bottom: player.position[1] + player.size[1],
        dir: if player.facing_left { -1. } else { 1. },
        scale: crate::clothing::area_items::scale(player),
        lift: crate::avatar_render::body_lift(player),
        target,
        worn: &player.clothing,
        mouth: (player.pet.item != 0).then(|| player.pet.mouth()),
        pet: player.pet.item,
        pet_left: player.pet.left,
        id: player.net_id,
        rand,
        shots: Vec::new(),
    }
}

/// The punch sound, before `weapon_sfx` replaces it.
fn sound(
    kind: u8,
    player: &mut Player,
    items: &ItemDatabase,
    rand: &mut Rand,
    now_ms: u64,
) -> Option<std::borrow::Cow<'static, str>> {
    if let Some(name) = crate::punch_effects::sound(kind, player, items, rand, now_ms) {
        return name;
    }
    let worn = player.clothing;
    let own = |id: u16| {
        let file = &items.records.get(usize::from(id))?.extra_file;
        (!file.is_empty()).then(|| String::from_utf8_lossy(file).into_owned().into())
    };
    let hand = worn[5];
    if let Some(name) = crate::thrown_items::sound(kind) {
        return Some(name.into());
    }
    let name = match kind {
        0 | 7 => match hand {
            0xe0a if rand.int(0, 2) == 0 => return own(hand),
            0xe0a => "audio/clatter2.wav",
            0x1f04 if player.can_play_audio_again(now_ms) => "audio/fireball.wav",
            0x1f04 => return None,
            0x1d06 if player.can_play_audio_again(now_ms) => "audio/owooooo.wav",
            0x1d06 => return None,
            _ => "audio/punch_miss.wav",
        },
        1 | 10 | 22 | 40 | 75 => "audio/laser.wav",
        2 | 66 => "audio/heart.wav",
        72 | 20 | 98 => "audio/mlaunch.wav",
        78 | 115 | 118 | 4 | 44 | 54 | 55 | 99 | 134 => "audio/arrow_thwip.wav",
        107 => "audio/machinegun.wav",
        89 | 90 | 97 | 106 | 108 | 123 | 132 => return own(hand),
        86 | 94 => return None,
        3 if matches!(hand, 0x18d6 | 0x1a94) => return own(hand),
        3 | 34 | 45 | 51 | 9 | 62 | 63 | 117 => "audio/gunshot.wav",
        5 => "audio/shotgun.wav",
        8 if matches!(hand, 0x18ce | 0x25e2 | 0x18ee) => return own(hand),
        8 => "audio/laser.wav",
        69 => "audio/forcefield.wav",
        61 => "audio/swoosh.wav",
        70 => "audio/slash.wav",
        121 => "audio/jelly_squelch.wav",
        12 | 14 | 25 | 31 if hand == 0x25f2 => "audio/slash.wav",
        12 | 14 | 25 | 31 => "audio/laser.wav",
        13 | 27 | 46 | 47 | 58 | 135 | 138 => "audio/obelisk.wav",
        65 => "audio/lil_hiss.wav",
        6 | 11 | 16 | 19 | 23 | 26 | 28 | 32 | 33 | 38 | 39 | 42 | 48 | 56 | 74 | 77 | 84 | 92 | 125 | 143 => {
            "audio/flame_go.wav"
        }
        21 => "audio/droar.wav",
        59 => "audio/squish_undo.wav",
        67 | 68 | 93 | 120 | 124 | 157 | 168 => "audio/pop.wav",
        17 => "audio/squirt.wav",
        57 | 79 | 102 => "audio/spray.wav",
        36 | 49 | 50 | 131 | 148 => "audio/blorb.wav",
        52 => "audio/metal_hit.wav",
        104 => return own(0x1da2),
        29 | 30 | 43 | 136 if hand == 0xc24 => "audio/ch_slash.wav",
        29 | 30 | 43 | 136 => "audio/slash.wav",
        15 | 35 | 37 | 53 | 60 | 71 | 76 | 81 | 101 | 103 | 105 | 110 | 130 | 146 | 153 => match hand {
            0x104a => "audio/ch_slash.wav",
            0x178a => {
                player.sound("audio/cracker_bang.wav");
                "audio/swoosh.wav"
            }
            0x22ee => "audio/slash.wav",
            _ => "audio/arrow_thwip.wav",
        },
        // Hats and shoes that speak when pointing.
        41 => match (worn[3], worn[0], worn[6]) {
            (0x18c2, ..) if !player.can_play_audio_again(now_ms) => return None,
            (0x18c2, ..) if rand.int(0, 2) == 0 => "audio/notes/spooky_22.wav",
            (0x18c2, ..) => "audio/notes/spooky_20.wav",
            (_, 0xe98, _) if rand.int(0, 2) == 0 => "audio/hiss3.wav",
            (_, 0xe98, _) => "audio/peep.wav",
            (id @ (0x1bea | 0x1f28), ..) | (_, id @ 0x27f8, _) | (_, _, id @ 0x28c6) => return own(id),
            _ => return None,
        },
        _ => return None,
    };
    Some(name.into())
}

/// What leaves the weapon at the start of a punch.
fn fire(kind: u8, s: &mut Stance) {
    let hand = s.worn[5];
    let shoulder = s.shoulder();
    match kind {
        1 => {
            let eyes = s.eyes();
            s.shoot(if s.worn[4] == 0x20a2 { 0x12a } else { 0xa }, eyes);
            s.put(0xb, eyes, 0., 1.);
        }
        2 => s.shoot(if hand == 0x5b8 { 0x3c } else { 0xc }, shoulder),
        66 => {
            let [x, y] = s.target;
            s.put(0xa6, [shoulder[0], shoulder[1] - 8.], x, y);
        }
        34 => {
            let angle = if s.dir > 0. { 0. } else { 180. };
            s.put(0xf1, [s.middle + 9. * s.dir, s.bottom - 8.], angle, length(shoulder, s.target));
        }
        3 | 45 | 51 | 72 | 97 | 106 | 107 | 116 | 132 => {
            let mut muzzle = s.muzzle(shoulder, 16., 4.);
            let special = matches!(kind, 3 | 97 | 106 | 107 | 116 | 132);
            if special && hand == 0x22f6 && s.worn[6] != 0x1a62 {
                // The end of a longer barrel, 5.63 1403ce663 to 1403d0482.
                let arm = bearing(shoulder, s.target);
                let root = [s.middle - 7. * s.dir, s.bottom - 12.];
                muzzle = along(along(root, arm, 44.), arm - 90. * s.dir, 5.);
            }
            // Some items fire an emitter instead.
            if !special || !crate::punch_emitters::replaces_bullet(kind, s.worn) {
                let shot = match kind {
                    45 => 0x89,
                    51 => 0x8f,
                    72 => 0xd9,
                    _ if hand == 0x18d6 => 0xfa,
                    _ => 0xf,
                };
                s.shoot(shot, muzzle);
            }
            if !matches!(hand, 0x18d6 | 0x1a94)
                && s.worn[6] != 0x1a62
                && !matches!(kind, 106 | 107)
                && !matches!((kind, hand), (97, 0x1cee | 0x24ea))
            {
                let angle = bearing(muzzle, s.target);
                s.put(0x10, muzzle, angle, 0.);
            }
        }
        4 => {
            if crate::punch_emitters::replaces_arrow(hand) {
                return;
            }
            let at = hand_spot(s, bearing(shoulder, s.target) - 90.);
            s.shoot(if hand == 0x1028 { 0xc9 } else { 0x15 }, at);
        }
        5 => {
            let muzzle = s.muzzle(shoulder, 18., 2.);
            let (angle, reach) = (bearing(muzzle, s.target), length(muzzle, s.target));
            for _ in 0..5 {
                let at = s.near(muzzle, 4.);
                let (turn, more) = (s.any(15.), s.any(10.));
                s.put(0x1e, at, angle + turn, reach + more);
            }
            s.put(0x10, muzzle, angle, 0.);
        }
        8 | 69 if kind == 69 || s.worn[8] != crate::punch_effects::SHOULDER_CANNON => {
            let muzzle = s.muzzle(shoulder, 16., 4.);
            if kind == 69 {
                let (angle, value) = (bearing(muzzle, s.target), length(muzzle, s.target));
                s.shots.push(Shot { kind: 0xc0, at: muzzle, add: Add { angle, value, value2: 0., hit: s.id } });
                s.put(0xb, muzzle, 0., 1.);
                return;
            }
            let (beam, flash) = match hand {
                0x18ce => (0xfb, 0xfc),
                0x25e2 => (0x17c, 0x17d),
                _ => (0xa, 0xb),
            };
            s.shoot(beam, muzzle);
            s.put(flash, muzzle, 0., 1.);
            if hand == 0x25e2 {
                let angle = if s.rand.int(0, 2) == 0 { 0. } else { 45. };
                s.put(0x17b, muzzle, angle, 1.);
            }
        }
        9 | 62 | 63 | 117 => {
            let from = if hand == 0x1f78 { [shoulder[0] - s.dir, shoulder[1] - 2.] } else { shoulder };
            let muzzle = s.muzzle(from, 18., 2.);
            let (angle, reach) = (bearing(muzzle, s.target), length(muzzle, s.target));
            let shirt = match (kind, s.worn[6]) {
                (62, _) => Some(0xa0),
                (63, _) => Some(0xa1),
                (117, _) if s.worn[0] == 0x9ce => Some(0x170),
                (117, 0x6d2) => Some(0x115),
                (117, 0x7a8) => Some(0x116),
                (117, _) => Some(0x117),
                _ => None,
            };
            if let Some(shirt) = shirt {
                s.put(shirt, muzzle, angle, reach);
                return;
            }
            let twin = hand == 0x17aa;
            s.put(0x1e, muzzle, angle, if twin { reach - 12. } else { reach });
            s.put(0x10, muzzle, angle, 0.);
            if twin {
                let second = s.muzzle([s.middle + 9. * s.dir, s.bottom - 14.], 18., 2.);
                let (angle, reach) = (bearing(second, s.target), length(second, s.target));
                s.put(0x1e, second, angle, reach - 12.);
                s.put(0x10, second, angle, 0.);
            }
        }
        10 | 22 => {
            let from = if kind == 10 { s.eyes() } else { [s.middle, s.bottom - 26.] };
            s.shoot(0x34, from);
            s.sparks(0x35);
        }
        75 => {
            let from = [s.middle + 16. * s.dir, s.bottom - 44.];
            match s.worn[0] {
                0x128c => {
                    s.shoot(0x7a, from);
                    s.shoot(0x7a, from);
                }
                0x128e => s.shoot(0x34, from),
                _ => s.put(0xe5, [s.target[0], (s.target[1] / 32.).ceil() * 32.], 0., 0.),
            }
            s.sparks(0x35);
        }
        12 | 14 | 25 | 31 | 61 | 70 => {
            let mut from = s.mouth();
            if hand == 0x2af4 {
                from = [from[0] + if s.pet_left { 12. } else { -12. }, from[1] - 12.];
            }
            let shot = match kind {
                14 => 0x3f,
                25 => 0x67,
                61 => 0x9f,
                70 if hand == 0x109c => 0x6d,
                70 => 0x6e,
                12 if hand == 0x10c6 => {
                    s.shoot(0x34, from);
                    return s.sparks(0x35);
                }
                12 => {
                    s.put(0xb, from, 0., 1.);
                    0xa
                }
                // The cosmic pet's stars come from `burn`.
                _ => return,
            };
            s.shoot(shot, from);
        }
        13 | 42 => {
            let from = [s.middle, s.bottom - 26.];
            s.shoot(if kind == 13 { 0x3d } else { 0x81 }, from);
            s.sparks(if kind == 13 { 0x3e } else { 0x1f });
        }
        65 => {
            let from = [s.middle, s.bottom - 26.];
            let [x, y] = s.target;
            s.put(0xa4, from, x, y);
            let flash = s.near(from, 3.);
            s.put(0xa5, flash, 0., 0.);
        }
        138 => {
            let [x, y] = s.target;
            let mouth = s.mouth();
            s.put(0x153, [mouth[0], mouth[1] - 8.], x, y);
            s.sparks(0x3e);
        }
        15 | 71 | 46 | 105 | 37 | 81 | 60 | 35 | 146 => {
            let shot = match kind {
                15 => 0x40,
                71 => 0xd1,
                46 => 0x8a,
                105 => 0x10a,
                37 => 0x7b,
                81 => 0xf1,
                60 => match hand {
                    0x23ea => 0x158,
                    0x119a => 0xda,
                    0x2606 => return,
                    _ => 0x9e,
                },
                146 if hand == 0x247e => 0x16a,
                146 => return,
                _ => 0x79,
            };
            s.shoot(shot, shoulder);
        }
        THROW_BALL => {
            let (kind, hit) = match hand {
                0xb48 => (0x90, 0),
                0x101e => (0xc8, 0),
                0x104a => (0xcb, 0),
                0x10b6 => (0xcf, s.id),
                _ => (0x93, 0),
            };
            let (angle, value) = (bearing(shoulder, s.target), length(shoulder, s.target));
            s.shots.push(Shot { kind, at: shoulder, add: Add { angle, value, value2: 0., hit } });
        }
        76 => {
            let (angle, value) = (bearing(shoulder, s.target), length(shoulder, s.target));
            s.shots.push(Shot { kind: 0xe2, at: shoulder, add: Add { angle, value, value2: 0., hit: s.id } });
            if hand == 0x178a {
                s.trail(0x1f);
            }
        }
        153 => s.trail(0x17f),
        // Hand 0x2594 adds an emitter to it.
        MUSIC => s.put(0x4d, s.target, 0., 0.),
        20 | 98 => {
            let [x, y] = s.target;
            let first = [s.middle - 8. * s.dir, s.bottom - 30.];
            for at in [[first[0] - 18. * s.dir, first[1]], [first[0] + 8. * s.dir, first[1]]] {
                s.put(0x54, at, x, y);
                s.put(0x55, at, 0., 1.);
            }
        }
        26 | 59 | 67 | 68 | 93 | 120 | 124 => {
            let mut from = s.mouth();
            let shot = match kind {
                26 => 0x68,
                59 if hand == 0xc5e => 0x9b,
                59 => 0x9c,
                67 => 0xaa,
                68 => 0xbe,
                93 => 0x104,
                120 => 0x122,
                _ => 0x12b,
            };
            if matches!(kind, 67 | 93) {
                from[1] -= 8.;
            }
            // The dragon shoes breathe an emitter's fireball.
            if kind != 26 || s.worn[3] != 0x23e8 {
                s.shoot(shot, from);
            }
        }
        27 => s.shoot(0x69, shoulder),
        29 | 30 | 43 | 136 => {
            let at = s.muzzle(shoulder, 16., 4.);
            if kind == 136 {
                let at = s.near(s.target, 1.);
                let angle = s.rand.float(0., 360.);
                return s.put(0x14d, at, angle, 16.);
            }
            if hand == 0x18a8 {
                return s.shoot(0xf6, at);
            }
            let slash = match kind {
                30 => 0x6e,
                43 => 0x83,
                _ => 0x6d,
            };
            s.shoot(slash, at);
            if matches!(hand, 0xc5a | 0xe04) {
                let (turn, near) = (s.any(45.), s.near(at, 10.));
                let (angle, reach) = (bearing(at, s.target), length(at, s.target));
                s.put(slash, near, angle + turn, reach);
            }
            if kind == 43 {
                s.trail(0x1f);
            }
        }
        44 => {
            s.shoot(0x85, shoulder);
            s.shoot(0x86, shoulder);
        }
        54 => s.shoot(0x91, shoulder),
        55 => s.shoot(0x92, shoulder),
        58 => s.shoot(0x9a, shoulder),
        _ => {}
    }
}

/// `GetHandSpot` with the arm at `arm` degrees.
fn hand_spot(s: &Stance, arm: f32) -> [f32; 2] {
    let shoulder = [s.middle - 7. * s.dir, s.bottom - 12.];
    along(along(shoulder, arm + 90., 6.), arm + 90. - 90. * s.dir, 4.)
}

/// The arm of `player`, for whips and yo-yos.
pub fn hold(player: &Player) -> Hold {
    let (middle, bottom) = (player.position[0] + player.size[0] * 0.5, player.position[1] + player.size[1]);
    let dir = if player.facing_left { -1. } else { 1. };
    let shoulder = [middle - 7. * dir, bottom - 12.];
    let arm = dir * player.pose.angles[1] + 90.;
    Hold {
        spot: along(along(shoulder, arm, 6.), arm - 90. * dir, 4.),
        string: along(shoulder, arm, 8.),
        item: player.clothing[5],
    }
}

/// Moves the arms for one frame and lets flames, water and pets go on burning. Returns the
/// particles and whether the punch goes on.
pub fn update(player: &mut Player, rand: &mut Rand, dt: f32) -> Vec<Shot> {
    crate::punch_emitters::update(player, rand, dt);
    crate::clothing::mask_punches::leap(player, dt);
    let Some(action) = player.pose.interaction.as_ref().filter(|a| !a.build && a.weapon.kind != 0) else {
        return crate::lightning_punch::plain_shots(player, rand, dt);
    };
    let (weapon, target, elapsed) = (action.weapon, action.target, action.elapsed);
    let mut s = stance(player, target, rand);
    let mut ticker = weapon.ticker;
    let mut silent = true;
    if elapsed < BURN && ticker <= 0. {
        ticker += match crate::lightning_punch::burn(weapon.kind, player, target, elapsed, s.rand) {
            Some((shots, wait)) => {
                s.shots.extend(shots);
                wait
            }
            None => burn(weapon.kind, &mut s).unwrap_or(0.),
        };
        silent = weapon.kind != 73;
    }
    let aim = mirrored(bearing(s.shoulder(), target) - 90., s.dir);
    let extra = crate::lightning_punch::shoulder_shots(weapon.kind, player, target, elapsed, dt, s.rand);
    s.shots.extend(extra);
    let (shots, worn, looks) = (std::mem::take(&mut s.shots), player.clothing, player.looks());
    if !silent {
        player.sound("audio/gunshot.wav");
    }
    let attack = match weapon.kind {
        6 | 11 | 16 | 21 | 23 | 31 | 32 | 38 | 84 | 92 | 143 | 206 | 229 => 0.1,
        170 => 0.25,
        _ => 0.,
    };
    if attack > 0. && elapsed < BURN {
        player.pet.attack(attack, Some(target));
    }
    let posed = crate::clothing::punch_poses::pose(player, dt) || crate::punch_effects::pose(player, rand, dt);
    let pose = &mut player.pose;
    if !crate::lightning_punch::missile_feet(weapon.kind, elapsed, &mut pose.bob, &mut pose.targets, dt) {
        for bob in &mut pose.bob {
            *bob += (-*bob).clamp(-dt * 100., dt * 100.);
        }
        pose.targets = [0.; 2];
    }
    if !posed {
        pose.body_frame = face(weapon.kind, worn[5]);
        if !crate::lightning_punch::arms(&mut pose.angles, weapon.kind, &looks, dt) {
            arms(&mut pose.angles, weapon.kind, &worn, elapsed, aim, dt);
        }
    }
    let long = match weapon.kind {
        55 | 82 => 0.55,
        152 => 0.2,
        _ => HOLD,
    };
    if let Some(action) = &mut pose.interaction {
        action.weapon.ticker = ticker - dt;
        action.elapsed += dt;
        if action.elapsed > long {
            pose.end_hand();
        }
    }
    if player.invisible { Vec::new() } else { shots }
}

/// The expression of each punch.
fn face(kind: u8, hand: u16) -> u8 {
    match kind {
        2 | 57 | 66 | 71 | 89 | 97 | 103 | 109 | 130 | 134 | 146 => 8,
        THROW_BALL if hand == 0x10b6 => 8,
        3 | 5 | 9 | 34 | 45 | 51 | 72 | 86 | 90 | 94 | 106 | 107 | 115 | 116 | 118 => 0xc,
        62 | 63 | 117 => 0xf,
        123 | 132 => 0x11,
        108 => 0x16,
        83 => 0x1c,
        7 => 0xd,
        64 => 0x11,
        128 => 3,
        _ => 4,
    }
}

fn arms(arm: &mut [f32; 2], kind: u8, worn: &[u16; 9], elapsed: f32, aim: f32, dt: f32) {
    let hand = worn[5];
    match kind {
        1 | 10 | 39 | 40 | 79 | 87 | 128 => {
            approach_angle(&mut arm[0], 0., dt * 900.);
            approach_angle(&mut arm[1], 200., dt * 1800.);
        }
        7 => {
            approach_angle(&mut arm[0], 0., dt * 900.);
            approach_angle(&mut arm[1], 235., dt * 900.);
        }
        52 => {
            approach_angle(&mut arm[0], 30., dt * 900.);
            approach_angle(&mut arm[1], 30., dt * 900.);
        }
        20 | 98 => {
            let (to, speed) = if elapsed < BURN { (30., 600.) } else { (0., 200.) };
            approach_angle(&mut arm[0], to, dt * speed);
            approach_angle(&mut arm[1], to, dt * speed);
        }
        // Staffs are raised.
        13 | 22 | 36 | 42 | 50 | 56 | 65 | 85 | 102 | 138 | 154..=156 | 159..=161 | 165 | 182 | 196 | 219 => {
            let raised = match hand {
                0x253c | 0x254e | 0x2550 | 0x2722 | 0x26e2 | 0x29e2 | 0x2b70 => 270.,
                0x254a => 295.,
                _ => 250.,
            };
            approach_angle(&mut arm[0], 0., dt * 900.);
            approach_angle(&mut arm[1], raised, dt * 1800.);
        }
        // The slot of `OnPunchStart` holds.
        2 | 4 | 27 | 66 => approach_angle(&mut arm[0], 0., dt * 450.),
        134 | 135 => {}
        44 => {
            arm[1] = (arm[1] - dt * 180.).rem_euclid(360.);
            approach_angle(&mut arm[0], 0., dt * 450.);
        }
        54 => {
            arm[0] = (arm[0] + dt * 1080.).rem_euclid(360.);
            approach_angle(&mut arm[1], 0., dt * 450.);
        }
        55 => {
            approach_angle(&mut arm[0], 260., dt * 450.);
            approach_angle(&mut arm[1], 260., dt * 450.);
        }
        82 => {
            let to = if elapsed < BURN { 180. } else { 330. };
            approach_angle(&mut arm[0], to, dt * 860.);
            approach_angle(&mut arm[1], to, dt * 860.);
        }
        // Swung weapons go round.
        15 | 29 | 30 | 35 | 37 | 43 | 46 | 53 | 60 | 71 | 76 | 81 | 101 | 103..=105 | 110 | 130 | 136 | 137 | 146
        | 153 | 163 | 180 | 191 | 203 | 216 | 218 | 226 => {
            if matches!(hand, 0xc5a | 0xe04) {
                arm[0] = (arm[0] - dt * 1500.).rem_euclid(360.);
            } else {
                arm[1] = (arm[1] + dt * 1500.).rem_euclid(360.);
                approach_angle(&mut arm[0], 0., dt * 450.);
            }
        }
        19 | 28 | 33 | 48 | 57 | 73 | 74 | 77 | 125 => {
            if elapsed < BURN {
                arm[1] = aim;
            } else {
                approach_angle(&mut arm[1], 0., dt * 200.);
            }
            if kind == 77 {
                arm[0] = arm[1];
            } else {
                approach_angle(&mut arm[0], 0., dt * 900.);
            }
        }
        // Guns are held as they were aimed.
        3 | 5 | 8 | 9 | 17 | 34 | 45 | 51 | 62 | 63 | 69 | 72 | 78 | 83 | 86 | 89 | 90 | 94 | 97 | 100 | 106..=109
        | 114..=118 | 123 | 132 => {
            if hand == 0x22f6 {
                arm[0] = (arm[1] - 15.).rem_euclid(360.);
            } else if !matches!(hand, 0x17aa | 0x1cee | 0x20f0..=0x20f6 | 0x22ce | 0x24ea) {
                approach_angle(&mut arm[0], 0., dt * 450.);
            }
        }
        // Pets and everything else point at the target.
        _ => {
            approach_angle(&mut arm[0], 0., dt * 900.);
            arm[1] = aim;
        }
    }
}

/// One puff of whatever a weapon sprays, and the time until the next. `None` for weapons
/// that only fire once.
fn burn(kind: u8, s: &mut Stance) -> Option<f32> {
    let shoulder = s.shoulder();
    let hand = s.worn[5];
    match kind {
        19 | 28 | 33 | 48 | 74 | 77 | 125 => {
            // Hellfire horns breathe from the head instead.
            let horns = s.worn[0];
            if kind == 19 && matches!(horns, 0x1f46 | 0x1f48 | 0x1f4a | 0x1f4c) {
                let from = [s.middle, s.bottom - 32.];
                let (angle, value) = (bearing(from, s.target), length(from, s.target));
                let add = Add { angle, value, value2: f32::from(horns), hit: 0 };
                s.shots.push(Shot { kind: 0x113, at: from, add });
                return Some(0.02);
            }
            let (ahead, above) = match kind {
                33 => (2., 10.),
                77 => (6., 0.),
                _ => (16., 4.),
            };
            let from = if kind == 77 { [shoulder[0], shoulder[1] - 5.] } else { shoulder };
            let at = s.muzzle(from, ahead, above);
            let flame = match kind {
                28 => 0x37,
                33 => 0x39,
                48 => 0x8e,
                74 => 0x44,
                125 => 0x12d,
                _ => 0x2b,
            };
            s.shoot(flame, at);
            if kind == 77 {
                let other = s.muzzle([s.middle + 8. * s.dir, s.bottom - 19.], 6., 0.);
                s.shoot(flame, other);
            }
            if kind == 33 && s.rand.int(0, 3) == 0 {
                let angle = s.rand.float(0., 360.);
                s.put(0x78, at, angle, 0.);
            }
            Some(0.02)
        }
        73 => {
            let at = s.muzzle(shoulder, 16., 4.);
            let (turn, more) = (s.any(5.), s.any(5.));
            let angle = bearing(at, s.target) + turn;
            s.put(0x1e, at, angle, length(at, s.target) + more);
            s.put(0x10, at, angle, 0.);
            Some(0.06)
        }
        57 => {
            let at = s.muzzle(shoulder, 16., -8.);
            let (angle, reach) = (bearing(at, s.target), length(at, s.target));
            s.put(0x47, at, angle, reach);
            s.put(0x47, at, angle, reach * 0.75);
            Some(0.02)
        }
        17 => {
            let angle = bearing(shoulder, s.target);
            let mut at = along(hand_spot(s, angle - 90.), angle, 8.);
            if hand == 0x1d50 {
                at = along(at, bearing(at, s.target), 12.);
            }
            s.shoot(0x47, at);
            Some(0.02)
        }
        39 => {
            let flame = match (s.worn[4], s.worn[7]) {
                (0x2860, _) => 0x182,
                (0x3014, _) => 0xed,
                (_, 0x1070) => 0x5e,
                _ => 0x2b,
            };
            let [x, y] = s.eyes();
            let aim = s.near(s.target, 6.);
            for from in [[x + s.dir, y], [x - 8. * s.dir, y]] {
                s.put(flame, from, bearing(from, aim), length(from, aim));
            }
            Some(0.02)
        }
        40 => {
            let from = [s.middle + s.rand.float(-16., 16.), s.bottom - s.rand.float(0., 32.)];
            let aim = s.near(s.target, 6.);
            s.put(0x34, from, bearing(from, aim), length(from, aim));
            let at = s.near(s.target, 4.);
            let angle = s.rand.float(0., 360.);
            s.put(0x35, at, angle, 0.);
            Some(0.02)
        }
        // The original takes time off the ticker here, so these burn on every frame.
        36 | 50 | 56 => {
            let from = if kind == 36 {
                [s.middle + s.any(24.), s.bottom + s.rand.float(-40., 8.)]
            } else {
                s.near([s.middle - 10. * s.dir, s.bottom - 24.], 5.)
            };
            s.shoot(match kind { 36 => 0x7a, 50 => 0x39, _ => 0x37 }, from);
            Some(-0.06)
        }
        64 => {
            s.shoot(0xa3, [s.middle + 8. * s.dir, s.bottom - 20.]);
            Some(0.06)
        }
        84 => {
            s.shoot(0xf3, [s.middle + 20. * s.dir, s.bottom - 12.]);
            Some(0.02)
        }
        6 | 11 | 16 | 21 | 23 | 31 | 32 | 38 | 92 | 143 | 206 | 229 => {
            pet_flame(kind, s);
            Some(0.02)
        }
        12 | 14 | 25 | 26 | 41 | 52 | 58 | 59 | 61 | 67 | 68 | 70 | 75 | 91 | 93 | 95 | 99 | 142 | 145 | 172 | 208 => {
            if crate::punch_effects::claws(s.worn, s.rand) {
                let at = s.near(s.target, 8.);
                let angle = s.rand.float(0., 360.);
                s.put(0x6e, at, angle, 16.);
            }
            Some(0.02)
        }
        _ => None,
    }
}

/// `UpdatePunchPetFlame`: what each pet breathes, recoloured by other clothes.
fn pet_flame(kind: u8, s: &mut Stance) {
    let [x, y] = s.mouth();
    let mut from = [x, y - 8.];
    let worn = *s.worn;
    let hand = worn[5];
    if kind == 31 && (0x2b46..=0x2b4a).contains(&hand) {
        from = [from[0] + if s.pet_left { 6. } else { -6. }, from[1] + 6.];
    }
    if kind == 31 {
        // Stars all along the way.
        for _ in 0..2 {
            let t = s.rand.float(0., 1.);
            let way = std::array::from_fn(|i| from[i] + (s.target[i] - from[i]) * t);
            let at = s.near(way, 3.);
            let bit = match hand {
                0x2b46 => 0x189,
                0x2b48 => 0x187,
                0x2b4a => 0x188,
                _ if worn[8] == 0x1036 => 0xca,
                _ => 0x70,
            };
            let angle = bearing(from, s.target);
            s.put(bit, at, angle, (1. - t) * 60.);
        }
        return;
    }
    if kind == 21 {
        for _ in 0..3 {
            let at = s.near(from, 4.);
            s.shoot(0x59, at);
        }
        return;
    }
    if worn[8] == 0x10f4 {
        // Bubbles instead of any flame.
        let r = s.rand.float(0., length(from, s.target));
        return s.put(8, along(from, bearing(from, s.target), r), 0., 0.);
    }
    let own = match (kind, hand) {
        (32, 0x22d0) => 0x143,
        (32, _) => 0x73,
        (38, _) => 0x80,
        (11, _) => 0x39,
        (16, _) => 0x44,
        (143, _) => 0x15b,
        (_, 0xe60) => [0x37, 0x5e, 0x2b][s.rand.int(0, 3) as usize],
        (_, 0x7ce | 0x1e4a) => 0x37,
        _ if worn[7] == 0x4cc || worn[8] == 0xd66 => 0x37,
        // These two breathe only what the clothes make of it.
        (206 | 229, _) => 0,
        (23, _) => 0x5e,
        (92, _) => 0x103,
        _ if s.pet == 0x1e46 => 0xed,
        _ if matches!(s.pet, 0x1e50 | 0x237e) => [0x5e, 0xed][s.rand.int(0, 2) as usize],
        _ => 0x2b,
    };
    // Some masks recolour everything.
    let flame = match worn[4] {
        0x138c => 0x5e,
        0x1390 => 0xed,
        0x138e => 0x37,
        _ => own,
    };
    if flame != 0 {
        s.shoot(flame, from);
    }
}

#[cfg(test)]
#[path = "weapon_punch_tests.rs"]
mod tests;
