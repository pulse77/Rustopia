//! Unequipped dry avatar pose recovery from the Windows 2.994 client.
//!
//! Provenance and remaining special-pose/equipment gaps:
//! docs/avatar-rendering-research/animation.md. The native update uses delta
//! milliseconds / 1000; dt here is seconds supplied by the caller. This module
//! introduces no timestep cap. The caller's physics timing policy is separate.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AnimationState {
    #[default]
    Idle,
    Walk,
    Air,
    Dead,
}

#[derive(Clone, Debug, Default)]
pub struct PlayerAnimation {
    pub state: AnimationState,
    /// Native render-relative +12b4/+12bc, not sprite-frame counters.
    pub bob: [f32; 2],
    /// Native render-relative +12c4/+12c8, degrees.
    pub angles: [f32; 2],
    /// Native pose selector +12d0: ordinary idle/walk 0, rising 1, falling 2.
    pub body_frame: u8,
    targets: [f32; 2],
    descending_second: bool,
    next_step: bool,
    pub death_time: f32,
}

impl PlayerAnimation {
    pub fn update(&mut self, grounded: bool, vx: f32, vy: f32, dt: f32) {
        // 1400aada0 clamps these before dispatching the state handler.
        self.bob.iter_mut().for_each(|v| *v = v.clamp(-2.0, 1.0));
        match self.state {
            AnimationState::Idle => self.idle(grounded, vx, vy, dt),
            AnimationState::Walk => self.walk(grounded, vx, vy, dt),
            AnimationState::Air => self.air(grounded, vx, vy, dt),
            AnimationState::Dead => {
                self.body_frame = 5;
                self.death_time += dt;
                self.bob = [0.; 2];
                self.targets = [0.; 2];
                self.angles[0] = (self.angles[0] + 720. * dt).rem_euclid(360.);
                self.angles[1] = (self.angles[1] - 720. * dt).rem_euclid(360.);
            }
        }
    }
    pub fn killed(&mut self) {
        self.state = AnimationState::Dead;
        self.death_time = 0.;
        self.body_frame = 5;
    }
    pub fn respawned(&mut self) {
        *self = Self::default();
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

    fn enter_walk(&mut self) {
        // 1400c4fb4 preserves the step flag between separate walking bouts.
        self.state = AnimationState::Walk;
        if self.next_step {
            self.descending_second = false;
            self.targets = [-2.0, 0.0];
        } else {
            self.descending_second = true;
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
        self.approach_bob(vx.abs() * dt * 20.0 / 400.0);
        self.body_frame = 0;
        if !self.descending_second && self.bob[0] <= self.targets[0] {
            self.descending_second = true;
            self.next_step = true;
            self.bob[0] = self.targets[0];
            self.targets = [1.0, -2.0];
        } else if self.descending_second && self.bob[1] <= self.targets[1] {
            self.descending_second = false;
            self.next_step = false;
            self.bob[1] = self.targets[1];
            self.targets = [-2.0, 1.0];
        }
        for (angle, bob) in self.angles.iter_mut().zip(self.bob) {
            let mut target = (bob + 1.0) * 20.0;
            if target < 0.0 {
                target += 360.0;
            }
            approach_angle(angle, target, dt * 900.0);
        }
    }

    fn air(&mut self, grounded: bool, vx: f32, vy: f32, dt: f32) {
        if grounded {
            self.state = AnimationState::Idle;
            self.idle(grounded, vx, vy, dt);
            return;
        }
        // As in idle, the previous targets are approached first (1400bf68c).
        self.approach_bob(dt * 30.0);
        let (target, rate) = if vy >= 0.0 {
            self.body_frame = 2;
            self.targets = [-2.0; 2];
            (330.0, 200.0)
        } else {
            self.body_frame = 1;
            self.targets = [1.0; 2];
            (200.0, 900.0)
        };
        for angle in &mut self.angles {
            approach_angle(angle, target, dt * rate);
        }
    }

    fn approach_bob(&mut self, step: f32) {
        for (value, target) in self.bob.iter_mut().zip(self.targets) {
            if *value <= target {
                *value = (*value + step).min(target);
            } else {
                *value = (*value - step).max(target);
            }
        }
    }
}

/// 14008bba4: native degree approach, preserving its raw-distance step rule.
/// A conventional shortest-arc lerp would differ for large steps across zero.
fn approach_angle(value: &mut f32, target: f32, limit: f32) {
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
            let old_fast = fast.descending_second;
            let old_slow = slow.descending_second;
            fast.update(true, 250.0, 0.0, 1.0 / 60.0);
            slow.update(true, 100.0, 0.0, 1.0 / 60.0);
            left.update(true, -250.0, 0.0, 1.0 / 60.0);
            fast_turns += usize::from(old_fast != fast.descending_second);
            slow_turns += usize::from(old_slow != slow.descending_second);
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
