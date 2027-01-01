//! Unequipped avatar pose recovery from the Windows 2.994 client.
//!
//! Provenance and remaining special-pose/equipment gaps:
//! docs/research/avatar-rendering-research/animation.md. The native update uses delta
//! milliseconds / 1000; dt here is seconds supplied by the caller. This module
//! introduces no timestep cap. The caller's physics timing policy is separate.

use crate::clothing::surfing::Stance;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AnimationState {
    #[default]
    Idle,
    Walk,
    Air,
    Dead,
    /// Native state 14: afloat in water (1400bec2c).
    Swim,
    Emote(crate::emotes::Emote),
}
impl AnimationState {
    /// The native state byte, R+1294.
    #[cfg(test)]
    pub fn native(self) -> u8 {
        match self {
            Self::Idle => 0,
            Self::Walk => 1,
            Self::Air => 2,
            Self::Dead => 6,
            Self::Swim => 14,
            Self::Emote(emote) => emote as u8,
        }
    }
}

/// What the pose handlers read about the avatar's surroundings.
#[derive(Clone, Copy, Debug)]
pub struct Medium {
    pub wet: bool,
    /// Horizontal speed cap, +135c. Limb cadence is speed relative to this.
    pub limit: f32,
}
impl Default for Medium {
    fn default() -> Self {
        Self { wet: false, limit: 250. }
    }
}

#[derive(Clone, Debug, Default)]
pub struct PlayerAnimation {
    pub state: AnimationState,
    pub medium: Medium,
    /// An open parasol is in the hand.
    pub hand_open: bool,
    /// The avatar slides on ice or was thrown by a bumper.
    pub sliding: bool,
    /// Native render-relative +12b4/+12bc, not sprite-frame counters.
    pub bob: [f32; 2],
    /// Native render-relative +12c4/+12c8, degrees.
    pub angles: [f32; 2],
    /// Native pose selector +12d0: ordinary idle/walk 0, rising 1, falling 2.
    pub body_frame: u8,
    pub(crate) targets: [f32; 2],
    /// +12d1: walking and swimming use zero and one, emotes their own steps.
    pub(crate) phase: u8,
    pub(crate) next_step: bool,
    pub death_time: f32,
    pub interaction: Option<HandAction>,
    /// Emote timer +129c, repeat counter +12d2 and secondary timer or height +12d8.
    pub(crate) timer: f32,
    pub(crate) sub: u8,
    pub(crate) aux: f32,
    /// Head offset +12ac/+12b0 and whole-body offset +1254, in pixels.
    pub head: [f32; 2],
    pub lift: f32,
    /// Eyes are shut while this is at least 1 (+1324).
    pub blink: f32,
    pub mood: crate::emotes::Mood,
    /// The expression a worn item gives for now, over `mood` (`m_emotion` set in its `Update`).
    pub worn_mood: Option<u8>,
    pub queasy: crate::npc_effects::Queasy,
    /// Seconds since the face last made a heart or tear (+12d4), and whose turn it is (+12ec).
    pub(crate) emit: f32,
    pub(crate) emit_side: bool,
    /// Whether the avatar faces left, as input to the update.
    pub left: bool,
    /// Dances turn the avatar around by themselves.
    pub facing: Option<bool>,
    /// Application clock in milliseconds.
    pub clock: u64,
    pub effects: Vec<crate::emotes::EmoteEffect>,
    pub(crate) rand: crate::emotes::Rand,
    /// Fished tile and the side the avatar faces while fishing (5.43 `fishTile`).
    pub(crate) fish_tile: Option<([f32; 2], bool)>,
    /// Colours the server sends in game packet 20; they survive respawning.
    pub appearance: Appearance,
    /// The instrument in the hand, which has a dance of its own.
    pub(crate) instrument: Option<crate::clothing::area_items::Instrument>,
    /// How tall the avatar is drawn; notes come from that height.
    pub(crate) height: f32,
    /// Riding the water, and the mount's own arms and slower feet while swimming.
    pub(crate) surf: crate::clothing::surfing::Stance,
    pub(crate) mount: Option<([f32; 2], f32)>,
    pub(crate) trots: bool,
}

/// 5.43 NetAvatar::OnSetCharacterState (Net/NetAvatar.c:18053): packet 20 `x` (+0x2c) is the
/// hair dye, `y` (+0x30) the eye colour and +0x08 the pupil colour, all packed RGBA like the
/// skin. Zero means the default (AvatarRenderData::UpdateFromNetAvatar ARD:22600).
/// 5.63 packet-20 handler 140521954-140521969 copies the same three offsets to avatar
/// +0x19c/+0x1a0/+0x1a4 in this order; the zero defaults are 5.43 only.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Appearance {
    pub hair_dye: u32,
    pub eyes: u32,
    pub pupils: u32,
}
impl Appearance {
    pub fn eye_color(self) -> u32 {
        if self.eyes == 0 { 0xffff_ffff } else { self.eyes }
    }
    pub fn pupil_color(self) -> u32 {
        if self.pupils == 0 { 0xff } else { self.pupils }
    }
}

#[derive(Clone, Debug)]
pub struct HandAction {
    pub build: bool,
    pub target: [f32; 2],
    pub elapsed: f32,
    pub retracting: bool,
    pub scale: [f32; 2],
    pub emit_clock: f32,
    /// Set once the punch has begun, by `weapon_punch::begin`.
    pub begun: bool,
    /// Came while another punch was still on, whose weapon it carries until it begins. The original
    /// does not stop that one: `OnPunchStop` comes 250 ms after the last punch (5.43 140a583a0).
    pub follows: bool,
    /// Set once `clothing::punches` has seen the punch.
    pub announced: bool,
    /// Set once `clothing::weapons` has put the target where the tile's health wants it.
    pub aimed: bool,
    pub weapon: crate::weapon_punch::Weapon,
}

impl PlayerAnimation {
    pub fn update(&mut self, grounded: bool, vx: f32, vy: f32, dt: f32) {
        self.facing = None;
        self.expression(dt);
        self.queasy_update(dt);
        // 1400aada0 clamps these before dispatching the state handler.
        self.bob.iter_mut().for_each(|v| *v = v.clamp(-2.0, 1.0));
        if self.interaction.is_some() {
            self.face_particles(dt);
            return;
        }
        match self.state {
            AnimationState::Idle => self.idle(grounded, vx, vy, dt),
            AnimationState::Walk => self.walk(grounded, vx, vy, dt),
            AnimationState::Air => self.air(grounded, vx, vy, dt),
            AnimationState::Swim => self.swim(grounded, vx, vy, dt),
            AnimationState::Emote(emote) => self.update_emote(emote, grounded, vx, vy, dt),
            AnimationState::Dead => {
                self.body_frame = 5;
                self.death_time += dt;
                self.bob = [0.; 2];
                self.targets = [0.; 2];
                self.angles[0] = (self.angles[0] + 720. * dt).rem_euclid(360.);
                self.angles[1] = (self.angles[1] - 720. * dt).rem_euclid(360.);
            }
        }
        // 1400abbd5 keeps the head offset only in these states (5.43 mask 0xbc131a000 also
        // keeps actions 0x15 smh, 0x20 sassy, 0x21 floss and 0x23 march).
        use crate::emotes::Emote::*;
        if !matches!(
            self.state,
            AnimationState::Emote(Dance | Yes | No | Facepalm | Shrug | Fold | Dab | Smh | Sassy | Floss | March)
        ) {
            self.head = [0.; 2];
        }
        // 1400aada0: standing and walking under water keep the swimming face.
        if self.medium.wet && self.body_frame == 0 {
            self.body_frame = self.wet_face();
        }
        self.face_particles(dt);
    }
    pub fn killed(&mut self) {
        self.interaction = None;
        self.state = AnimationState::Dead;
        self.death_time = 0.;
        self.body_frame = 5;
    }
    pub fn respawned(&mut self) {
        let appearance = self.appearance;
        *self = Self { appearance, ..Self::default() };
    }

    pub fn interact(&mut self, target: [f32; 2], build: bool) {
        // Punching and building are states of their own (4 and 5), so they end any emote.
        if self.emote().is_some() {
            self.state = AnimationState::Idle;
        }
        let before = self.interaction.take().filter(|a| !build && !a.build && (a.begun || a.follows));
        self.interaction = Some(HandAction {
            build,
            target,
            elapsed: 0.,
            retracting: false,
            scale: [0.01; 2],
            emit_clock: 0.,
            begun: false,
            follows: before.is_some(),
            announced: false,
            aimed: false,
            weapon: before.map_or_else(Default::default, |a| a.weapon),
        });
    }
    /// The stretched fist of an ordinary punch, or the arm that builds.
    pub fn stretched(&self) -> Option<&HandAction> {
        self.interaction.as_ref().filter(|a| a.build || a.weapon.kind == 0)
    }
    pub(crate) fn end_hand(&mut self) {
        self.interaction = None;
        self.state = AnimationState::Idle;
    }

    /// Windows UpdatePunch1400b9764 / UpdateBuild1400bfb88, ordinary bare hands.
    /// Called after locomotion so actions override arms/expression without stopping physics.
    pub fn update_hand(
        &mut self,
        center: f32,
        bottom: f32,
        left: bool,
        dt: f32,
        jitter: [f32; 4],
    ) -> Vec<[f32; 2]> {
        // `weapon_punch::update` moves the arms that hold a weapon.
        let Some(action) = self.interaction.as_mut().filter(|a| a.build || a.weapon.kind == 0) else {
            return Vec::new();
        };
        let dt = dt.max(0.);
        action.elapsed += dt;
        let facing = if left { -1. } else { 1. };
        let shoulder = [
            center
                + if action.build {
                    -7. * facing
                } else {
                    7. * facing
                },
            bottom - 14.,
        ];
        let target = if action.build {
            [action.target[0] + jitter[0], action.target[1] + jitter[1]]
        } else {
            action.target
        };
        let delta = [target[0] - shoulder[0], target[1] - shoulder[1]];
        let distance = delta[0].hypot(delta[1]);
        // Downward arm atlas rotated clockwise to the shoulder-to-target vector.
        let angle = delta[1].atan2(delta[0]).to_degrees() - 90.;
        // UpdateBuild keeps 0..360. AnimateDefaultPunch keeps -180..180, so that the arm slows
        // down for its last 20 degrees on the way back.
        let angle = if action.build {
            angle.rem_euclid(360.)
        } else if angle < -180. {
            angle + 360.
        } else {
            angle
        };
        self.angles[0] = angle;
        let mut emitted = Vec::new();
        if action.build {
            approach_angle(&mut self.angles[1], 0., dt * 300.);
            self.targets = [jitter[2].clamp(-2., 1.), jitter[3].clamp(-2., 1.)];
            for (bob, target) in self.bob.iter_mut().zip(self.targets) {
                *bob += (target - *bob).clamp(-dt * 100., dt * 100.);
            }
            action.scale = [1., (distance / 48.).max(0.01)];
            self.body_frame = if action.target[1] >= shoulder[1] {
                2
            } else {
                1
            };
            action.emit_clock = (action.emit_clock + dt).min(0.2);
            while action.emit_clock >= 0.05 {
                action.emit_clock -= 0.05;
                emitted.push(target);
            }
            if action.elapsed > 0.5 {
                self.interaction = None;
                self.state = AnimationState::Idle;
            }
        } else {
            self.body_frame = 4;
            approach_angle(&mut self.angles[1], 20., dt * 900.);
            self.targets = [0.; 2];
            for bob in &mut self.bob {
                *bob += (-*bob).clamp(-dt * 100., dt * 100.);
            }
            if !action.retracting {
                let progress = action.elapsed / 0.2;
                action.scale = [
                    (progress * 1.5).max(0.01),
                    (distance / 48. * progress).max(0.01),
                ];
                if action.elapsed >= 0.2 {
                    action.retracting = true;
                }
            } else {
                let ratio = action.scale[1].max(0.01) / action.scale[0].max(0.01);
                action.scale[0] = (action.scale[0] - dt * 100. / ratio).max(0.3);
                action.scale[1] = (action.scale[1] - dt * 100. * ratio).max(10. / 48.);
                approach_angle(&mut self.angles[0], 0., dt * 100.);
                if action.scale[0] <= 0.3 && action.scale[1] <= 10. / 48. {
                    self.interaction = None;
                    self.state = AnimationState::Idle;
                }
            }
        }
        emitted
    }

    fn idle(&mut self, grounded: bool, vx: f32, vy: f32, dt: f32) {
        if !grounded {
            self.state = AnimationState::Air;
            self.air(grounded, vx, vy, dt);
            return;
        }
        if vx != 0.0 {
            self.enter_walk();
            self.walk(grounded, vx, vy, dt);
            return;
        }
        // Native approaches the *old* targets before assigning idle targets.
        self.approach_bob(20.0 * dt);
        self.targets = [0.0; 2];
        self.body_frame = 0;
        let fast = self.angles.iter().any(|v| *v > 20.0 || *v < -20.0);
        let step = if fast { 900.0 } else { 100.0 } * dt;
        for angle in &mut self.angles {
            approach_angle(angle, 0.0, step);
        }
    }

    pub(crate) fn enter_walk(&mut self) {
        // 1400c4fb4 preserves the step flag between separate walking bouts.
        self.state = AnimationState::Walk;
        if self.next_step {
            self.phase = 0;
            self.targets = [-2.0, 0.0];
        } else {
            self.phase = 1;
            self.targets = [0.0, -2.0];
        }
        self.bob = self.targets;
        self.next_step = !self.next_step;
    }

    fn walk(&mut self, grounded: bool, vx: f32, vy: f32, dt: f32) {
        if !grounded {
            self.state = AnimationState::Air;
            self.air(grounded, vx, vy, dt);
            return;
        }
        if vx == 0.0 {
            self.state = AnimationState::Idle;
            self.idle(grounded, vx, vy, dt);
            return;
        }
        if self.sliding {
            self.slide(vx, dt);
            return;
        }
        // +135c follows the speed cap: 250 dry and 125 in water in the live traces.
        self.approach_bob(vx.abs() * dt * 20.0 / self.medium.limit);
        self.body_frame = 0;
        self.alternate();
        for (angle, bob) in self.angles.iter_mut().zip(self.bob) {
            let mut target = (bob + 1.0) * 20.0;
            if target < 0.0 {
                target += 360.0;
            }
            approach_angle(angle, target, dt * 900.0);
        }
    }

    /// UpdateOnIce (5.63 1403e7010): the feet come together and the arms whirl.
    fn slide(&mut self, vx: f32, dt: f32) {
        self.targets = [0.; 2];
        self.approach_bob(dt * 30.);
        self.body_frame = 2;
        let turn = (vx.abs() * 800. / self.medium.limit + 400.) * dt;
        self.angles[0] += turn;
        while self.angles[0] >= 360. {
            self.angles[0] -= 360.;
        }
        self.angles[1] -= turn;
        while self.angles[1] < 0. {
            self.angles[1] += 360.;
        }
    }

    /// 1400bec2c: both arms turn full circles half a turn apart, at a rate set by the
    /// total speed, while the legs kick as in walking.
    fn swim(&mut self, grounded: bool, vx: f32, vy: f32, dt: f32) {
        if grounded {
            self.state = AnimationState::Idle;
            self.idle(grounded, vx, vy, dt);
            return;
        }
        if !self.medium.wet {
            self.state = AnimationState::Air;
            self.air(grounded, vx, vy, dt);
            return;
        }
        self.body_frame = self.wet_face();
        if self.surf != Stance::None {
            self.surf(vx, dt);
            return;
        }
        let kick = dt * 20.0 * vx.hypot(vy) / self.medium.limit * if self.trots { 0.5 } else { 1. };
        self.approach_bob(kick);
        self.alternate();
        if let Some((targets, rate)) = self.mount {
            for (angle, target) in self.angles.iter_mut().zip(targets) {
                approach_angle(angle, target.rem_euclid(360.), dt * rate);
            }
            return;
        }
        let wrap = |v: f32| if v >= 360.0 { v - 360.0 } else { v };
        self.angles[0] = wrap(self.angles[0] + kick * 30.0);
        self.angles[1] = wrap(self.angles[0] + 180.0);
    }

    /// 5.43 `UpdateSwim` 140a62190 while `m_IsSurfing`: only the Boots of Deepest Winter step.
    fn surf(&mut self, vx: f32, dt: f32) {
        let walking = self.surf == Stance::Walking;
        self.approach_bob(if walking { vx.abs() * dt * 20. / self.medium.limit } else { 0. });
        self.alternate();
        let (targets, rate) = match self.surf {
            Stance::Walking => (self.bob.map(|bob| ((bob + 1.) * 20.).rem_euclid(360.)), 900.),
            Stance::Seated => ([0.; 2], 900.),
            _ => ([315., 45.], 300.),
        };
        for (angle, target) in self.angles.iter_mut().zip(targets) {
            approach_angle(angle, target, dt * rate);
        }
    }
    /// The face under water, or on it.
    pub(crate) fn wet_face(&self) -> u8 {
        match self.surf {
            Stance::None => SWIM_FACE,
            Stance::Standing => 8,
            Stance::Seated | Stance::Walking => 0,
        }
    }

    fn alternate(&mut self) {
        if self.phase == 0 && self.bob[0] <= self.targets[0] {
            self.phase = 1;
            self.next_step = true;
            self.bob[0] = self.targets[0];
            self.targets = [1.0, -2.0];
        } else if self.phase != 0 && self.bob[1] <= self.targets[1] {
            self.phase = 0;
            self.next_step = false;
            self.bob[1] = self.targets[1];
            self.targets = [-2.0, 1.0];
        }
    }

    fn air(&mut self, grounded: bool, vx: f32, vy: f32, dt: f32) {
        if grounded {
            self.state = AnimationState::Idle;
            self.idle(grounded, vx, vy, dt);
            return;
        }
        if self.medium.wet {
            self.state = AnimationState::Swim;
            self.swim(grounded, vx, vy, dt);
            return;
        }
        // As in idle, the previous targets are approached first (1400bf68c).
        self.approach_bob(dt * 30.0);
        let (target, rate) = if vy >= 0.0 {
            self.body_frame = 2;
            self.targets = [-2.0; 2];
            (crate::clothing::effects::falling_arm(self.hand_open), 200.0)
        } else {
            self.body_frame = 1;
            self.targets = [1.0; 2];
            (200.0, 900.0)
        };
        for angle in &mut self.angles {
            approach_angle(angle, target, dt * rate);
        }
    }

    pub(crate) fn approach_bob(&mut self, step: f32) {
        for (value, target) in self.bob.iter_mut().zip(self.targets) {
            if *value <= target {
                *value = (*value + step).min(target);
            } else {
                *value = (*value - step).max(target);
            }
        }
    }
}

/// Open-mouthed underwater expression, cell (4, 3) of the face sheets.
const SWIM_FACE: u8 = 28;

/// 14008bba4: native degree approach, preserving its raw-distance step rule.
/// A conventional shortest-arc lerp would differ for large steps across zero.
pub(crate) fn approach_angle(value: &mut f32, target: f32, limit: f32) {
    let distance = (target - *value).abs();
    let step = distance.min(limit);
    if distance >= 180.0 {
        if *value <= target {
            *value -= step;
            if *value < 0.0 {
                *value += 360.0;
            }
        } else {
            *value += step;
            while *value >= 360.0 {
                *value -= 360.0;
            }
        }
    } else if target <= *value {
        *value -= step;
    } else {
        *value += step;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_walk_jump_replay() {
        let mut pose = PlayerAnimation::default();
        let trace =
            include_str!("../../docs/evidence/avatar-rendering-research/live-dec12/walk-jump.tsv");
        for (i, line) in trace.lines().enumerate() {
            let v: Vec<f32> = line
                .split_whitespace()
                .map(|x| x.parse().unwrap())
                .collect();
            pose.update(v[1] != 0., v[2], v[3], v[0]);
            assert_eq!(pose.state.native(), v[4] as u8, "state at {i}");
            assert_eq!(pose.body_frame, v[5] as u8, "body at {i}");
            for (actual, expected) in pose.bob.into_iter().chain(pose.angles).zip(&v[6..]) {
                assert!(
                    (actual - expected).abs() < 0.001,
                    "sample {i}: {actual} expected {expected}"
                );
            }
        }
    }

    #[test]
    fn hand_extends_to_target_retracts_and_build_expires_without_stopping_walk() {
        let mut pose = PlayerAnimation::default();
        pose.interact([55., 18.], false);
        pose.update_hand(0., 32., false, 0.1, [0.; 4]);
        // 5.63 keeps a punch between -180 and 180 (docs/evidence/parity-563/others).
        assert_eq!(pose.angles[0], -90.);
        assert_eq!(pose.interaction.as_ref().unwrap().scale, [0.75, 0.5]);
        pose.update_hand(0., 32., false, 0.1, [0.; 4]);
        assert_eq!(pose.interaction.as_ref().unwrap().scale, [1.5, 1.]);
        pose.update_hand(0., 32., false, 0.02, [0.; 4]);
        assert!(pose.interaction.is_none());
        pose.update(true, -250., 0., 0.05);
        pose.interact([-55., 18.], true);
        pose.update(true, -250., 0., 0.05);
        let puffs = pose.update_hand(0., 32., true, 0.05, [5., -5., -1., 1.]);
        assert_eq!(pose.state, AnimationState::Walk);
        assert_eq!(puffs, vec![[-50., 13.]]);
        assert_eq!(pose.bob, [-1., 1.]);
        assert_eq!(pose.angles[1], 350.); // Native degree approach advances the prior walk angle by 15.
        assert!(pose.interaction.as_ref().unwrap().scale[1] > 1.);
        pose.update_hand(0., 32., true, 0.5, [0.; 4]);
        assert!(pose.interaction.is_none());
        pose.interact([55., 18.], false);
        pose.killed();
        assert!(pose.interaction.is_none());
    }

    #[test]
    fn native_swim_replay() {
        // Every update restarts from the recorded native state, so errors cannot hide.
        let data: serde_json::Value =
            serde_json::from_str(include_str!("../../docs/evidence/swim-animation/native.json")).unwrap();
        let names: Vec<_> = data["columns"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
        let (mut updates, mut swims, mut chained) = (0, 0, 0);
        for (name, trace) in data["traces"].as_object().unwrap() {
            // The start state omits the five input columns.
            let mut last: Option<Vec<f32>> = None;
            for (n, row) in trace["rows"].as_array().unwrap().iter().enumerate() {
                let v: Vec<f32> = row.as_array().unwrap().iter().map(|v| v.as_f64().unwrap() as f32).collect();
                let at = |v: &[f32], key: &str| v[names.iter().position(|k| *k == key).unwrap()];
                let get = |key| at(&v, key);
                if let Some(old) = last.replace(v.clone()) {
                    let old = |key| at(&old, key);
                    let mut pose = PlayerAnimation {
                        state: match old("state") as u8 {
                            0 => AnimationState::Idle,
                            1 => AnimationState::Walk,
                            2 => AnimationState::Air,
                            14 => AnimationState::Swim,
                            s => panic!("{name} {n}: state {s}"),
                        },
                        medium: Medium { wet: get("wet") != 0., limit: get("cadence") },
                        bob: [old("a"), old("b")],
                        targets: [old("ta"), old("tb")],
                        angles: [old("ra"), old("rb")],
                        body_frame: old("face") as u8,
                        phase: old("phase") as u8,
                        next_step: old("step") != 0.,
                        ..Default::default()
                    };
                    pose.update(get("grounded") != 0., get("vx"), get("vy"), get("pdt"));
                    let state = pose.state.native();
                    assert_eq!((state, pose.body_frame), (get("state") as u8, get("face") as u8), "{name} {n}");
                    assert_eq!(pose.phase, get("phase") as u8, "{name} {n}");
                    for (actual, key) in pose.bob.into_iter().chain(pose.targets).chain(pose.angles).zip(["a", "b", "ta", "tb", "ra", "rb"]) {
                        let gap = (actual - get(key)).abs();
                        assert!(gap.min((gap - 360.).abs()) < 0.01, "{name} {n} {key}: {actual} expected {}", get(key));
                    }
                    swims += usize::from(state == 14);
                    chained += 1;
                }
                updates += 1;
            }
        }
        assert_eq!((updates, chained), (1440, 1432));
        assert!(swims > 900, "{swims}");
        println!("{chained} native updates, {swims} swimming");
    }

    #[test]
    fn jump_apex_landing_settle_preserves_pose_transitions() {
        let mut pose = PlayerAnimation::default();
        pose.update(false, 0.0, -450.0, 1.0 / 60.0);
        assert_eq!(pose.state, AnimationState::Air);
        assert_eq!(pose.body_frame, 1);
        // First airborne frame retains the prior idle bob targets.
        assert_eq!(pose.bob, [0.0; 2]);
        for _ in 0..15 {
            pose.update(false, 0.0, -100.0, 1.0 / 60.0);
        }
        assert_eq!(pose.bob, [1.0; 2]);
        assert_eq!(pose.angles, [200.0; 2]);
        pose.update(false, 0.0, 0.0, 1.0 / 60.0);
        assert_eq!(pose.body_frame, 2);
        assert_eq!(pose.bob, [1.0; 2]);
        for _ in 0..45 {
            pose.update(false, 0.0, 200.0, 1.0 / 60.0);
        }
        assert_eq!(pose.bob, [-2.0; 2]);
        assert_eq!(pose.angles, [330.0; 2]);
        for _ in 0..30 {
            pose.update(true, 0.0, 0.0, 1.0 / 60.0);
        }
        assert_eq!(pose.state, AnimationState::Idle);
        assert_eq!(pose.body_frame, 0);
        assert_eq!(pose.bob, [0.0; 2]);
        assert_eq!(pose.angles, [0.0; 2]);
    }

    #[test]
    fn walking_uses_opposed_limbs_and_speed_in_both_directions() {
        let mut fast = PlayerAnimation::default();
        let mut slow = PlayerAnimation::default();
        let mut left = PlayerAnimation::default();
        let mut fast_turns = 0;
        let mut slow_turns = 0;
        let mut greatest_separation = 0.0_f32;
        for _ in 0..120 {
            let old_fast = fast.phase;
            let old_slow = slow.phase;
            fast.update(true, 250.0, 0.0, 1.0 / 60.0);
            slow.update(true, 100.0, 0.0, 1.0 / 60.0);
            left.update(true, -250.0, 0.0, 1.0 / 60.0);
            fast_turns += usize::from(old_fast != fast.phase);
            slow_turns += usize::from(old_slow != slow.phase);
            greatest_separation = greatest_separation.max((fast.bob[0] - fast.bob[1]).abs());
            assert_eq!(fast.bob, left.bob);
            assert_eq!(fast.angles, left.angles);
        }
        assert!(greatest_separation >= 2.0, "walk must alternate limbs");
        assert!(fast_turns > slow_turns * 2, "cadence must follow speed");
        // Landing while moving transitions through idle into walking immediately.
        fast.update(false, 250.0, 100.0, 1.0 / 60.0);
        fast.update(true, 250.0, 0.0, 1.0 / 60.0);
        assert_eq!(fast.state, AnimationState::Walk);
        assert_eq!(fast.body_frame, 0);
    }
}
