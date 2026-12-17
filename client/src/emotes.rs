//! Chat emotes (/dance, /love, ...) recovered from Windows 2.994 and checked against the running
//! client. Provenance, coverage and gaps: docs/research/emotes.md.
//!
//! A body emote is an avatar state with its own update handler. A mood only replaces the face for
//! a few seconds and can run on top of any state.
use crate::avatar_animation::{approach_angle, AnimationState, PlayerAnimation};

/// Values are the native state byte, R+1294.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Emote {
    Wave = 7,
    Dance = 8,
    Sleep = 9,
    Yes = 10,
    No = 11,
    Cheer = 12,
    Shower = 13,
    Facepalm = 15,
    Omg = 16,
    Shrug = 18,
    RollEyes = 21,
    Furious = 22,
    Fold = 24,
    Dab = 25,
}
impl Emote {
    pub const ALL: [(&'static [u8], Self); 14] = [
        (b"/wave", Self::Wave),
        (b"/dance", Self::Dance),
        (b"/sleep", Self::Sleep),
        (b"/yes", Self::Yes),
        (b"/no", Self::No),
        (b"/cheer", Self::Cheer),
        (b"/shower", Self::Shower),
        (b"/fp", Self::Facepalm),
        (b"/omg", Self::Omg),
        (b"/idk", Self::Shrug),
        (b"/rolleyes", Self::RollEyes),
        (b"/furious", Self::Furious),
        (b"/fold", Self::Fold),
        (b"/dab", Self::Dab),
    ];
}

/// Native face override: avatar+1b4 (number) and +1b8 (seconds left). Cell is number + 7.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mood {
    pub kind: u8,
    pub left: f32,
}
impl Mood {
    pub const TALKING: u8 = 6;
    /// OnAction 14024fde8: these set a face and leave the body alone.
    fn from_action(action: &[u8]) -> Option<u8> {
        Some(match action {
            b"/love" => 14,
            b"/lol" => 8,
            b"/troll" => 15,
            b":P" => 3,
            _ => return None,
        })
    }
    /// 1402459fc: the first smiley found anywhere in the spoken text, in this order.
    fn from_speech(text: &[u8]) -> Option<(u8, f32)> {
        const FACES: [(&[&[u8]], u8, f32); 13] = [
            (&[b":)", b"=)", b":-)"], 1, 3.),
            (&[b";)", b";-)"], 13, 1.),
            (&[b">:("], 5, 3.),
            (&[b":D"], 8, 3.),
            (&[b"lol", b"LOL"], 8, 3.),
            (&[b":*"], 14, 3.),
            (&[b":("], 2, 3.),
            (&[b":P", b":p"], 3, 3.),
            (&[b":O.O"], 21, 3.),
            (&[b":O", b":o"], 4, 3.),
            (&[b":~(", b":'(", b":,("], 9, 3.),
            (&[b":|"], 0, 3.),
            (&[b":/", b":,"], 10, 3.),
        ];
        FACES.iter().find(|(words, ..)| words.iter().any(|w| text.windows(w.len()).any(|t| t == *w))).map(|f| (f.1, f.2))
    }
}

/// Something an emote asks the world to do. Points are relative to the avatar's feet center.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EmoteEffect {
    /// ParticleSystem::Add arguments: type, point, angle (parameter 5), scale (parameter 6).
    Particle { kind: i32, point: [f32; 2], angle: f32, scale: f32 },
    Sound(&'static str),
}

/// The Microsoft C rand() the native client draws from (1402d3d58), with its range helpers.
#[derive(Clone, Debug)]
pub struct Rand {
    state: u32,
    #[cfg(test)]
    pub recorded: Option<std::collections::VecDeque<i32>>,
}
impl Default for Rand {
    fn default() -> Self {
        static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
        Self {
            state: NEXT.fetch_add(0x9e37_79b9, std::sync::atomic::Ordering::Relaxed),
            #[cfg(test)]
            recorded: None,
        }
    }
}
impl Rand {
    pub fn next(&mut self) -> i32 {
        #[cfg(test)]
        if let Some(values) = &mut self.recorded {
            return values.pop_front().expect("more random numbers used than native");
        }
        self.state = self.state.wrapping_mul(0x343fd).wrapping_add(0x269ec3);
        (self.state >> 16 & 0x7fff) as i32
    }
    /// 14008c478.
    pub fn float(&mut self, low: f32, high: f32) -> f32 {
        self.next() as f32 / 32767. * (high - low) + low
    }
    /// 14008c444 and 14008c41c: the upper bound is exclusive.
    pub fn int(&mut self, low: i32, high: i32) -> i32 {
        low + self.next() % (high - low)
    }
}

/// 140091658: a sine wave of the given period, sampled in whole milliseconds.
fn wave(period: u64, ms: u64) -> f32 {
    ((ms % period) as f32 / period as f32 * std::f32::consts::TAU).sin()
}

impl PlayerAnimation {
    /// OnAction. Returns false for words the native client does not know.
    pub fn act(&mut self, action: &[u8]) -> bool {
        if let Some(kind) = Mood::from_action(action) {
            self.mood = Mood { kind, left: 3. };
            return true;
        }
        let Some((_, emote)) = Emote::ALL.iter().find(|(name, _)| *name == action) else {
            return false;
        };
        if self.state == AnimationState::Dead {
            return true;
        }
        self.interaction = None;
        self.state = AnimationState::Emote(*emote);
        self.phase = 0;
        self.timer = 0.;
        self.targets = match emote {
            Emote::Dance | Emote::Dab | Emote::Cheer | Emote::Shower => [1.; 2],
            Emote::Sleep => [-1.; 2],
            Emote::Furious => [0., -1.],
            _ => [0.; 2],
        };
        match emote {
            Emote::Dance => {
                self.phase = self.rand.int(0, 4) as u8;
                self.sub = 0;
            }
            Emote::Sleep => self.timer = self.rand.float(0., 1.),
            Emote::Shower | Emote::RollEyes => self.sub = 0,
            Emote::Omg | Emote::Shrug | Emote::Fold => self.aux = 0.,
            Emote::Furious => {
                self.sub = 0;
                self.aux = 0.;
                self.effects.push(EmoteEffect::Sound("audio/whistle.wav"));
            }
            _ => {}
        }
        true
    }

    /// Every talk bubble moves the mouth, or shows the smiley it contains.
    pub fn speak(&mut self, text: &[u8]) {
        if let Some((kind, left)) = Mood::from_speech(text) {
            self.mood = Mood { kind, left };
        } else if self.mood.kind == 0 {
            self.mood = Mood { kind: Mood::TALKING, left: 3. };
        }
    }

    /// 1400b5394: jumping ends these emotes. The others end through their own speed check.
    pub fn jumped(&mut self) {
        use Emote::*;
        if matches!(self.state, AnimationState::Emote(Dance | Dab | Wave | Cheer | Shower)) {
            self.state = AnimationState::Idle;
        }
    }

    pub fn emote(&self) -> Option<Emote> {
        match self.state {
            AnimationState::Emote(e) => Some(e),
            _ => None,
        }
    }

    /// Timers that run in every state, before the state handler.
    pub(crate) fn expression(&mut self, dt: f32) {
        if self.mood.kind != 0 || self.mood.left > 0. {
            self.mood.left -= dt;
            if self.mood.left <= 0. {
                self.mood = Mood::default();
            }
        }
        self.blink += dt;
        if self.blink > 1.1 && self.rand.int(0, 2) != 0 {
            self.blink = self.rand.float(-3., 0.6);
        }
        // The body hop uses the pose left by the previous update (+1254).
        self.lift = match self.emote() {
            Some(Emote::Dance | Emote::Dab | Emote::Sleep) => -self.bob[0],
            Some(Emote::Cheer) if (180. ..330.).contains(&self.angles[0]) => -(330. - self.angles[0]) / 25.,
            _ => 0.,
        };
    }

    /// The face cell 1400e6794 draws: pose, then mood. `ms` is the application clock.
    pub fn face_cell(&self, ms: u64) -> u32 {
        let mood = match self.mood.kind {
            _ if self.emote() == Some(Emote::Sleep) => 0,
            Mood::TALKING if ms % 300 < 100 => 7,
            kind => kind,
        };
        if mood != 0 && !matches!(self.body_frame, 3 | 5) {
            u32::from(mood) + 7
        } else {
            u32::from(self.body_frame)
        }
    }

    fn particle(&mut self, kind: i32, point: [f32; 2], angle: f32, scale: f32) {
        self.effects.push(EmoteEffect::Particle { kind, point, angle, scale });
    }

    /// End of 1400c50c4: hearts while in love, tears while crying.
    pub(crate) fn face_particles(&mut self, dt: f32) {
        self.emit += dt;
        let period = match self.mood.kind {
            14 => 0.1,
            9 => 0.2,
            _ => return,
        };
        self.emit = self.emit.min(period * 2.);
        let x = if self.facing.unwrap_or(self.left) { -3. } else { 3. };
        while self.emit > period {
            self.emit -= period;
            if self.mood.kind == 9 {
                let side = self.rand.int(0, 2) as f32 * 10.;
                self.particle(4, [x - 5. + side, -23.], 0., 0.);
                continue;
            }
            self.particle(6, [x - 5. + if self.emit_side { 10. } else { 0. }, -28.], 0., 0.);
            if !self.emit_side {
                self.particle(7, [x, -8.], 0., 0.);
            }
            self.emit_side = !self.emit_side;
        }
    }

    pub(crate) fn update_emote(&mut self, emote: Emote, vx: f32, vy: f32, dt: f32) {
        let moving = vx.abs() > 10. || vy.abs() > 10.;
        // Wave never checks. Rolling eyes and fury check after their update.
        if moving && !matches!(emote, Emote::Wave | Emote::RollEyes | Emote::Furious) {
            self.enter_walk();
            return;
        }
        match emote {
            Emote::Wave => self.wave(dt),
            Emote::Dance => self.dance(dt),
            Emote::Dab => self.dab(dt),
            Emote::Sleep => self.sleep(dt),
            Emote::Yes | Emote::No => self.nod(emote == Emote::No, dt),
            Emote::Cheer => self.cheer(dt),
            Emote::Shower => self.shower(dt),
            Emote::Facepalm => self.facepalm(dt),
            Emote::Omg => self.omg(dt),
            Emote::Shrug => self.shrug(dt),
            Emote::RollEyes => self.roll_eyes(dt),
            Emote::Furious => self.furious(dt),
            Emote::Fold => self.fold(dt),
        }
        if moving && matches!(emote, Emote::RollEyes | Emote::Furious) {
            self.enter_walk();
        }
    }

    fn turn(&mut self, targets: [f32; 2], steps: [f32; 2]) {
        for i in 0..2 {
            approach_angle(&mut self.angles[i], targets[i], steps[i]);
        }
    }

    fn finish(&mut self) {
        self.state = AnimationState::Idle;
    }

    /// Ends a three second gesture; only these clear the timer.
    fn finish_after(&mut self, seconds: f32) {
        if self.timer >= seconds {
            self.timer = 0.;
            self.finish();
        }
    }

    /// 1400c0fd4.
    fn wave(&mut self, dt: f32) {
        self.timer += dt;
        if self.timer > 2. {
            self.finish();
            return;
        }
        self.body_frame = 8;
        let target = if self.phase == 0 { 225. } else { 135. };
        self.turn([0., target], [dt * 180., dt * 720.]);
        if (target - 1. ..=target + 1.).contains(&self.angles[1]) {
            self.phase ^= 1;
        }
    }

    /// Both legs hop together between 1 and -2, landing on the arm beat.
    fn hop(&mut self, bounce: bool) {
        if bounce && self.bob[0] == self.targets[0] {
            self.targets[0] = if self.targets[0] == -2. { 1. } else { -2. };
        }
        self.bob[1] = self.bob[0];
        self.targets[1] = self.targets[0];
    }

    fn dance_step(angle: f32, target: f32, dt: f32) -> f32 {
        let distance = (target - angle).abs();
        dt * if distance > 90. && distance < 180. { 1000. } else { 560. }
    }

    fn next_figure(&mut self) {
        if self.timer >= 1. {
            self.timer -= 1.;
            self.phase = if self.phase >= 3 { 0 } else { self.phase + 1 };
        }
    }

    /// 1400c10f0 without dance equipment.
    fn dance(&mut self, dt: f32) {
        self.timer += dt;
        self.body_frame = 8;
        self.facing = Some(self.phase > 1);
        let target = match (self.phase & 1 == 0, self.sub) {
            (true, 0) => 135.,
            (true, _) => 225.,
            (false, 1) => 315.,
            (false, _) => 45.,
        };
        let step = Self::dance_step(self.angles[0], target, dt);
        self.turn([target, 360. - target], [step; 2]);
        self.approach_bob(dt * 10.);
        if (target - 1. ..=target + 1.).contains(&self.angles[0]) {
            self.sub = 1 - self.sub;
        }
        self.hop(true);
        self.next_figure();
    }

    /// 1400d5f8c without dance equipment.
    fn dab(&mut self, dt: f32) {
        let pose = self.phase & 1 == 1;
        self.timer += dt;
        self.body_frame = if pose { 17 } else { 8 };
        if pose {
            self.facing = Some(self.phase == 3);
        }
        let targets = if pose { [100., 135.] } else { [0.; 2] };
        let step = Self::dance_step(self.angles[0], targets[0], dt);
        self.turn(targets, [step; 2]);
        self.approach_bob(dt * 10.);
        if pose && (99. ..=101.).contains(&self.angles[0]) && self.rand.int(0, 8) == 0 {
            // 1400d64bc: sparks that only three dance items show. Keep the random sequence aligned.
            self.rand.next();
            self.rand.next();
        }
        self.hop(!pose);
        self.next_figure();
    }

    /// 1400c2bf0.
    fn sleep(&mut self, dt: f32) {
        self.body_frame = 18 + self.phase;
        self.timer += dt;
        self.turn([0.; 2], [dt * 100.; 2]);
        self.approach_bob(dt);
        if self.timer >= 1. {
            self.timer -= 1.;
            self.phase ^= 1;
            if self.phase == 1 {
                let side = if self.left { -1. } else { 1. };
                self.particle(5, [8. * side, -23.], f32::from(u8::from(self.left)), 0.);
            }
        }
    }

    /// 1400c2e54 and 1400c3588.
    fn nod(&mut self, no: bool, dt: f32) {
        self.timer += dt;
        self.body_frame = if no { 17 } else { 8 };
        self.turn([if no { 290. } else { 270. }, 0.], [dt * 300., dt * 100.]);
        self.approach_bob(dt);
        let ms = (self.timer * 1000.) as u64;
        self.head = if no { [wave(400, ms), 0.] } else { [0., wave(500, ms)] };
        self.finish_after(3.);
    }

    /// 1400c2628. The next update clamps the crouch target of 4 back to 1.
    fn cheer(&mut self, dt: f32) {
        self.body_frame = 15;
        self.timer += dt;
        let (angle, bob) = if self.phase == 0 { (180., 4.) } else { (330., -1.) };
        self.targets = [bob; 2];
        self.turn([angle; 2], [dt * 860.; 2]);
        self.approach_bob(dt * 20.);
        if self.angles == [angle; 2] {
            self.phase ^= 1;
        }
        if self.timer >= 3. && self.phase == 1 && self.angles.iter().all(|a| *a > 300.) || self.timer >= 4. {
            self.finish();
        }
    }

    /// 1400c285c.
    fn shower(&mut self, dt: f32) {
        self.timer += dt;
        self.body_frame = 18 + self.phase;
        self.targets = [1.; 2];
        let target = if self.phase == 0 { 135. } else { 225. };
        self.turn([target, 360. - target], [dt * 420.; 2]);
        self.approach_bob(dt * 20.);
        if self.angles == [target, 360. - target] {
            self.phase ^= 1;
            self.sub += 1;
            let y = self.rand.float(-32., -16.);
            let x = self.rand.float(-8., 8.);
            self.particle(8, [x, y], 0., 0.);
        }
        self.timer = self.timer.min(0.3);
        while self.timer >= 0.05 {
            self.timer -= 0.05;
            let angle = self.rand.float(0., 360.);
            let y = self.rand.float(-24., -8.);
            let x = self.rand.float(-8., 8.);
            self.particle(20, [x, y], angle, 0.);
        }
        if self.sub > 20 {
            self.finish();
        }
    }

    /// 1400c3724.
    fn facepalm(&mut self, dt: f32) {
        self.timer += dt;
        self.body_frame = if self.phase == 0 { 17 } else { 19 };
        self.turn([0., 230.], [dt * 100., dt * 800.]);
        if self.phase == 0 && self.angles[1] == 230. {
            self.phase = 1;
            self.aux = 0.;
            self.particle(11, [0., -22.], 0., 1.);
            self.effects.push(EmoteEffect::Sound("audio/slap.wav"));
        }
        self.approach_bob(dt);
        self.head = [0.; 2];
        if self.phase != 0 {
            self.aux = if self.aux >= 1.5 { 1.5 } else { self.aux + dt };
            self.head = [wave(600, (self.timer * 1000.) as u64) * 0.75, self.aux];
        }
        self.finish_after(3.);
    }

    /// 1400c3a44: the raised arms tremble by a random angle on alternating sides.
    fn omg(&mut self, dt: f32) {
        self.timer += dt;
        self.body_frame = 11;
        let target = if self.phase < 0x80 { f32::from(self.phase) + 180. } else { 180. - f32::from(self.phase - 0x80) };
        self.turn([target, 360. - target], [dt * 900.; 2]);
        self.aux += dt;
        if self.aux > 0.06 {
            self.aux -= 0.06;
            let low = if self.phase < 0x80 { 0x80 } else { 0 };
            self.phase = self.rand.int(low, low + 0x14) as u8;
        }
        self.approach_bob(dt);
        self.finish_after(3.);
    }

    /// Shoulders rise while phase is 0 and sink afterwards.
    fn shoulders(&mut self, dt: f32) {
        self.aux = match (self.phase, self.aux) {
            (0, v) if v >= 1. => 1.,
            (0, v) => v + dt * 3.,
            (_, v) if v <= 0. => 0.,
            (_, v) => v - dt * 3.,
        };
    }

    /// 1400c3084.
    fn shrug(&mut self, dt: f32) {
        self.body_frame = 14;
        self.timer += dt;
        self.shoulders(dt);
        let (targets, rate) = if self.phase == 0 { ([320., 40.], 200.) } else { ([0.; 2], 150.) };
        self.turn(targets, [dt * rate; 2]);
        self.approach_bob(dt);
        self.head = [0., self.aux];
        if self.timer > 1. {
            self.phase = 1;
        }
        if self.timer >= 2. || self.aux == 0. && self.phase == 1 {
            self.timer = 0.;
            self.finish();
        }
    }

    /// 1400c329c.
    fn fold(&mut self, dt: f32) {
        self.body_frame = 17;
        self.timer += dt;
        self.shoulders(dt);
        if self.phase == 0 {
            // Each arm takes the long way round, across the chest.
            let step = dt * 600.;
            let [back, front] = &mut self.angles;
            if *front <= 275. {
                *front = (*front + step).min(275.);
            } else {
                *front += step;
                if *front >= 360. {
                    *front -= 360.;
                }
            }
            if *back >= 100. {
                *back = (*back - step).max(100.);
            } else {
                *back -= step;
                if *back < 0. {
                    *back += 360.;
                }
            }
        } else {
            self.turn([0.; 2], [dt * 150.; 2]);
        }
        self.approach_bob(dt);
        self.head = [if self.phase == 0 { wave(1000, self.clock) * 0.5 } else { 0. }, self.aux];
        if self.timer > 9. {
            self.phase = 1;
        }
        if self.timer >= 10. || self.aux == 0. && self.phase == 1 {
            self.timer = 0.;
            self.finish();
        }
    }

    /// 1400c45d8.
    fn roll_eyes(&mut self, dt: f32) {
        self.body_frame = 30;
        self.turn([-20., 20.], [dt * 60.; 2]);
        self.approach_bob(dt * 10.);
        self.timer += dt;
        if self.timer >= 1. {
            self.finish();
        }
    }

    /// 1400c4748.
    fn furious(&mut self, dt: f32) {
        self.body_frame = 12;
        let target = if self.phase == 0 { 5. } else { -5. };
        if self.angles[1] == target {
            self.phase ^= 1;
        }
        self.turn([-target, target], [dt * 120.; 2]);
        self.approach_bob(dt * 10.);
        // The native head jitter is drawn and then discarded; keep the random sequence aligned.
        self.rand.next();
        self.rand.next();
        self.timer += dt;
        if self.timer >= 2. {
            self.finish();
        }
        self.approach_bob(dt * 35.);
        if self.bob[0] == self.targets[0] {
            let left = self.targets[0] != -2.;
            self.targets = if left { [-2., 1.] } else { [1., -2.] };
            let angle = self.rand.float(0., 360.);
            self.particle(20, [if left { -8. } else { 8. }, 0.], angle, 0.);
        }
        self.aux = (self.aux + dt).min(0.5);
        while self.aux > 0.1 {
            self.aux -= 0.1;
            self.particle(57, [-10., -24.], 180., 20.);
            self.particle(57, [10., -24.], 0., 20.);
        }
    }
}

#[cfg(test)]
impl PlayerAnimation {
    /// Poses the avatar from a file written by docs/evidence/emote-animation/frames.py.
    pub fn load_native(&mut self, v: &serde_json::Value) -> Vec<crate::interaction_effects::EmoteParticle> {
        let f = |key: &str| v[key].as_f64().unwrap() as f32;
        if let Some((_, emote)) = Emote::ALL.iter().find(|e| e.1 as u8 == f("state") as u8) {
            self.state = AnimationState::Emote(*emote);
        }
        self.head = [f("fx"), f("fy")];
        (self.lift, self.blink, self.timer, self.phase) = (f("oy"), f("blink"), f("timer"), f("phase") as u8);
        self.mood.kind = f("mood") as u8;
        self.clock = v["tick"].as_u64().unwrap();
        let particles: Vec<Vec<f32>> = serde_json::from_value(v["particles"].clone()).unwrap();
        particles.iter().map(|p| crate::interaction_effects::EmoteParticle {
            kind: p[0] as i32,
            position: [p[1], p[2]],
            velocity: [0.; 2],
            rotation: p[3],
            values: [p[4], p[5]],
            life: p[6],
        }).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interaction_effects::EmoteParticle;

    fn near(actual: f32, expected: f32) -> bool {
        let gap = (actual - expected).abs();
        gap.min((gap - 360.).abs()) < 0.01
    }

    #[test]
    fn native_emote_replay() {
        // Every update restarts from the recorded native state, so errors cannot hide.
        let data: serde_json::Value =
            serde_json::from_str(include_str!("../../docs/evidence/emote-animation/native.json")).unwrap();
        let names: Vec<_> = data["columns"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
        let floats = |v: &serde_json::Value| -> Vec<f32> { v.as_array().unwrap().iter().map(|v| v.as_f64().unwrap() as f32).collect() };
        let draws = |v: &serde_json::Value| -> std::collections::VecDeque<i32> { v.as_array().unwrap().iter().map(|v| v.as_i64().unwrap() as i32).collect() };
        let at = |v: &[f32], key: &str| v[names.iter().position(|k| *k == key).unwrap()];
        let load = |v: &[f32], pose: &mut PlayerAnimation| {
            pose.state = match at(v, "state") as u8 {
                0 => AnimationState::Idle,
                1 => AnimationState::Walk,
                2 => AnimationState::Air,
                s => AnimationState::Emote(Emote::ALL.iter().find(|e| e.1 as u8 == s).unwrap().1),
            };
            pose.bob = [at(v, "a"), at(v, "b")];
            pose.targets = [at(v, "ta"), at(v, "tb")];
            pose.angles = [at(v, "ra"), at(v, "rb")];
            pose.body_frame = at(v, "face") as u8;
            pose.phase = at(v, "phase") as u8;
            pose.sub = at(v, "sub") as u8;
            pose.next_step = at(v, "step") != 0.;
            pose.timer = at(v, "timer");
            pose.aux = at(v, "aux");
            pose.blink = at(v, "blink");
            (pose.emit, pose.emit_side) = (at(v, "emit"), at(v, "side") != 0.);
            pose.left = at(v, "left") != 0.;
        };
        let check = |v: &[f32], pose: &PlayerAnimation, what: &str| {
            let left = pose.facing.unwrap_or(pose.left);
            assert_eq!(
                (pose.state.native(), pose.body_frame, pose.phase, pose.sub, pose.next_step, left),
                (at(v, "state") as u8, at(v, "face") as u8, at(v, "phase") as u8, at(v, "sub") as u8, at(v, "step") != 0., at(v, "left") != 0.),
                "{what}"
            );
            let numbers = [
                ("timer", pose.timer), ("aux", pose.aux), ("a", pose.bob[0]), ("b", pose.bob[1]), ("ta", pose.targets[0]),
                ("tb", pose.targets[1]), ("ra", pose.angles[0]), ("rb", pose.angles[1]), ("fx", pose.head[0]),
                ("fy", pose.head[1]), ("oy", pose.lift), ("blink", pose.blink),
                ("emit", pose.emit), ("side", pose.emit_side.into()),
            ];
            for (key, actual) in numbers {
                assert!(near(actual, at(v, key)), "{what} {key}: {actual} expected {}", at(v, key));
            }
        };
        let (mut updates, mut particles, mut seen) = (0, 0, std::collections::BTreeMap::<u8, usize>::new());
        for (name, rows) in data["traces"].as_object().unwrap() {
            let mut last: Option<Vec<f32>> = None;
            for (n, row) in rows.as_array().unwrap().iter().enumerate() {
                let now = floats(&row[0]);
                let what = format!("{name} {n}");
                let Some(mut old) = last.replace(now.clone()) else { continue };
                if let Some(action) = row.get(4) {
                    let mut pose = PlayerAnimation::default();
                    load(&old, &mut pose);
                    let started = floats(&row[5]);
                    pose.rand.recorded = Some(draws(&row[6]));
                    match action.as_str().unwrap().split_once("say ") {
                        Some((_, text)) => pose.speak(text.as_bytes()),
                        None if action == "jump" => pose.jumped(),
                        None => _ = pose.act(action.as_str().unwrap().as_bytes()),
                    }
                    // The rest only change during an update.
                    pose.head = [at(&started, "fx"), at(&started, "fy")];
                    pose.lift = at(&started, "oy");
                    pose.left = at(&started, "left") != 0.;
                    check(&started, &pose, &format!("{what} {action}"));
                    assert!(pose.rand.recorded.unwrap().is_empty(), "{what}");
                    old = started;
                }
                let mut pose = PlayerAnimation::default();
                load(&old, &mut pose);
                // Input can turn the avatar between updates; a dance sets its own side.
                if !matches!(at(&now, "state") as u8, 8 | 25) {
                    pose.left = at(&now, "left") != 0.;
                }
                pose.clock = row[1].as_u64().unwrap();
                // How long a face lasts is checked by native_moods_match.
                pose.mood = Mood { kind: at(&now, "mood") as u8, left: 1. };
                // The particle initializer draws from the same sequence, after the emote's own draws.
                let added = row[3].as_array().unwrap();
                let own = |kind| match kind { 4 => 1, 8 => 2, 20 if at(&old, "state") == 22. => 1, 20 => 3, _ => 0 };
                let inner = |kind| match kind { 4 | 6 => 0, 5 => 5, 7 => 3, 57 => 4, _ => 1 };
                let mut all = draws(&row[2]);
                let tail: usize = added.iter().map(|p| floats(p)[0] as i32).map(|k| own(k) + inner(k)).sum();
                let mut mine: std::collections::VecDeque<i32> = all.drain(..all.len() - tail).collect();
                let mut expected = Vec::new();
                for p in added {
                    let p = floats(p);
                    mine.extend(all.drain(..own(p[0] as i32)));
                    expected.push((p.clone(), all.drain(..inner(p[0] as i32)).collect::<std::collections::VecDeque<_>>()));
                }
                pose.rand.recorded = Some(mine);
                pose.update(at(&now, "grounded") != 0., at(&now, "vx"), at(&now, "vy"), at(&now, "pdt"));
                assert!(pose.rand.recorded.as_ref().unwrap().is_empty(), "{what}: unused random numbers");
                check(&now, &pose, &what);
                let made: Vec<_> = pose.effects.iter().filter(|e| matches!(e, EmoteEffect::Particle { .. })).collect();
                assert_eq!(made.len(), expected.len(), "{what}");
                for (effect, (native, random)) in made.into_iter().zip(expected) {
                    let EmoteEffect::Particle { kind, point, angle, scale } = *effect else { unreachable!() };
                    let mut rand = Rand { recorded: Some(random), ..Default::default() };
                    let p = EmoteParticle::new(kind, [at(&now, "x") + point[0], at(&now, "y") + point[1]], angle, scale, &mut rand).unwrap();
                    let ours = [p.kind as f32, p.position[0], p.position[1], p.velocity[0], p.velocity[1], p.rotation, p.values[0], p.values[1], p.life];
                    for (i, (a, b)) in ours.into_iter().zip(native).enumerate() {
                        // The slap and the tear leave +24 unset.
                        assert!((a - b).abs() < 0.01 || matches!(kind, 4 | 11) && i == 7, "{what} particle {kind} field {i}: {a} expected {b}");
                    }
                    particles += 1;
                }
                *seen.entry(pose.state.native()).or_default() += 1;
                updates += 1;
            }
        }
        println!("{updates} native updates, {particles} particles, states {seen:?}");
        for (_, emote) in Emote::ALL {
            assert!(seen[&(emote as u8)] > 50, "{emote:?}");
        }
    }

    #[test]
    fn native_moods_match() {
        let rows: Vec<(String, String, u8, f32, f32)> =
            serde_json::from_str(include_str!("../../docs/evidence/emote-animation/native-moods.json")).unwrap();
        assert_eq!(rows.len(), 30);
        for (text, how, kind, start, _) in rows {
            let mut pose = PlayerAnimation::default();
            if how == "OnAction" {
                assert!(pose.act(text.as_bytes()));
            } else {
                pose.speak(text.as_bytes());
            }
            // Face emotes were first sampled a few updates after the packet arrived.
            assert_eq!(pose.mood.kind, kind, "{text}");
            assert!((pose.mood.left - start).abs() < 0.08, "{text}: {} expected {start}", pose.mood.left);
            assert_eq!(pose.state, AnimationState::Idle);
            for _ in 0..200 {
                pose.update(true, 0., 0., 0.017);
            }
            assert_eq!(pose.mood.kind, 0);
        }
        // The mouth of a talking avatar opens for 100 of every 300 ms.
        let mut pose = PlayerAnimation::default();
        pose.speak(b"hello");
        assert_eq!([0, 99, 100, 299, 300].map(|ms| pose.face_cell(ms)), [14, 14, 13, 13, 14]);
        pose.act(b"/sleep");
        pose.update(true, 0., 0., 0.017);
        assert_eq!(pose.face_cell(0), 18);
        assert!(!pose.act(b"/wibble"));
    }
}
