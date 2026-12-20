//! Settings the local movement controller reads in place of fixed numbers.
//!
//! Every `Default` here is the recovered native behaviour: with default controls the
//! controller, its packets and its replays are unchanged (see `defaults_match_native`).
//! The controller does not know who changes these values; tests, replays and the
//! debugging tools all use the same fields.
use serde::{Deserialize, Serialize};

/// Movement constants. The four values the server sends in its character-state block
/// are multipliers; the rest replace the recovered constants outright.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PhysicsTuning {
    pub gravity_scale: f32,
    pub acceleration_scale: f32,
    pub speed_scale: f32,
    pub swim_speed_scale: f32,
    /// Upward speed of an ordinary jump (native 450).
    pub jump_speed: f32,
    /// Upward speed of a jump from water, sticky or soft ground (native 270).
    pub weak_jump_speed: f32,
    /// Extra gravity while rising after jump is released (native 5000).
    pub release_gravity: f32,
    /// Extra gravity while knocked back (native 4250).
    pub hurt_gravity: f32,
    /// Terminal falling speed (native 400).
    pub fall_limit: f32,
    /// Horizontal slow-down without input (native 1200).
    pub friction: f32,
    /// Minimum horizontal speed after a knockback (native 300).
    pub knockback_speed: f32,
    /// Upward speed of a knockback from above or below (native 800).
    pub knockback_lift: f32,
    /// Speed a bumper pushes the avatar away (native 500).
    pub bumper_speed: f32,
    /// Upward speed of a spring (native 800).
    pub spring_speed: f32,
    /// Gravity share on Mars (native 0.75).
    pub mars_scale: f32,
    /// Gravity share in an antigravity world (native 0.375).
    pub antigravity_scale: f32,
    /// Vertical share in water (native 0.3).
    pub water_scale: f32,
    /// Gravity share while gliding (native 0.3).
    pub glide_scale: f32,
    /// Longest physics update before it is split. Native (0) runs one pass per frame with
    /// the whole-millisecond frame delta (5.63 NetAvatar::OnUpdate 140514a1c). The saved
    /// name changed with the default, so older saved 0.019 s values are not kept.
    #[serde(rename = "physics_split_seconds")]
    pub step_seconds: f32,
    /// Shortest gap between ordinary movement packets (native 200 ms).
    pub send_interval_ms: u64,
}

impl Default for PhysicsTuning {
    fn default() -> Self {
        Self {
            gravity_scale: 1.,
            acceleration_scale: 1.,
            speed_scale: 1.,
            swim_speed_scale: 1.,
            jump_speed: 450.,
            weak_jump_speed: 270.,
            release_gravity: 5000.,
            hurt_gravity: 4250.,
            fall_limit: 400.,
            friction: 1200.,
            knockback_speed: 300.,
            knockback_lift: 800.,
            bumper_speed: 500.,
            spring_speed: 800.,
            mars_scale: 0.75,
            antigravity_scale: 0.375,
            water_scale: 0.3,
            glide_scale: 0.3,
            step_seconds: 0.,
            send_interval_ms: 200,
        }
    }
}

/// What a hurting tile (fire, lava, acid, thorns) does on contact.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum HurtResponse {
    /// Native: knockback, hurt flash and the hurt flag in the next movement packet.
    #[default]
    Apply,
    /// No knockback; the hurt flash and flag are still reported, at most once per flash.
    Absorb,
    /// The tile behaves like any other block of its collision type.
    Ignore,
}

/// How tile contact affects the avatar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ContactPolicy {
    /// Deadly tiles kill and report the death. When false they act as ordinary blocks.
    pub lethal: bool,
    pub hurt: HurtResponse,
    /// Bumpers push the avatar away.
    pub bumpers: bool,
    /// Springs, Lemon Jelly and the Steam Launcher bounce the avatar up.
    pub springs: bool,
}

impl Default for ContactPolicy {
    fn default() -> Self {
        Self { lethal: true, hurt: HurtResponse::Apply, bumpers: true, springs: true }
    }
}

/// Ground and world effects the controller may skip. All false is native.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SurfaceOverrides {
    pub ignore_water: bool,
    pub ignore_slippery: bool,
    pub ignore_sticky: bool,
    pub ignore_conveyors: bool,
    pub ignore_reversed_controls: bool,
    /// Keep moving while the server's freeze state is set. The server still sees a frozen avatar.
    pub ignore_freeze: bool,
}

/// Extra air jumps that mean "no limit".
pub const UNLIMITED_AIR_JUMPS: u8 = u8::MAX;

/// Everything the local controller reads besides input, world and items.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Controls {
    pub tuning: PhysicsTuning,
    pub contact: ContactPolicy,
    pub surfaces: SurfaceOverrides,
    /// Free flight at this speed in pixels per second: no gravity, the avatar stays put
    /// without input and moves in all four directions.
    pub fly: Option<f32>,
    /// While flying, this velocity replaces the keys (used to steer along a route).
    #[serde(skip)]
    pub steer: Option<[f32; 2]>,
    /// Walls and tile contact are skipped. Floors still carry the avatar unless jump is held
    /// or it is flying, like the server-granted ghost state.
    pub noclip: bool,
    /// Air jumps granted on every landing besides the native double jump.
    pub air_jumps: u8,
}

impl Default for Controls {
    fn default() -> Self {
        Self {
            tuning: PhysicsTuning::default(),
            contact: ContactPolicy::default(),
            surfaces: SurfaceOverrides::default(),
            fly: None,
            steer: None,
            noclip: false,
            air_jumps: 0,
        }
    }
}

impl Controls {
    #[cfg(test)]
    pub fn is_native(&self) -> bool {
        *self == Self::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::avatar::{Input, Player};
    use crate::items::ItemDatabase;
    use crate::world::World;
    use std::time::Duration;

    /// The probe stands on row 4 of an 8x8 world whose floor is item 1.
    fn scene(floor_action: u8) -> (World, ItemDatabase, Player) {
        let (world, mut items, player) = crate::avatar::tests::scene();
        items.records[1].action = floor_action;
        (world, items, player)
    }

    fn step(p: &mut Player, input: Input, world: &World, items: &ItemDatabase, dt: f32) {
        p.step(input, world, items, dt, Duration::ZERO).unwrap();
    }

    #[test]
    fn defaults_are_the_recovered_constants() {
        let t = PhysicsTuning::default();
        assert_eq!(
            [t.jump_speed, t.weak_jump_speed, t.release_gravity, t.hurt_gravity, t.fall_limit, t.friction],
            [450., 270., 5000., 4250., 400., 1200.]
        );
        assert_eq!([t.knockback_speed, t.knockback_lift, t.bumper_speed, t.spring_speed], [300., 800., 500., 800.]);
        assert_eq!([t.mars_scale, t.antigravity_scale, t.water_scale, t.glide_scale, t.step_seconds], [0.75, 0.375, 0.3, 0.3, 0.]);
        assert_eq!(t.send_interval_ms, 200);
        assert!(Controls::default().is_native());
        let c: Controls = serde_json::from_str("{}").unwrap();
        assert!(c.is_native(), "missing saved fields fall back to native values");
    }

    #[test]
    fn lethal_contact_kills_unless_disabled() {
        let (world, items, mut native) = scene(6);
        let mut god = native.clone();
        god.controls.contact.lethal = false;
        step(&mut native, Input::default(), &world, &items, 0.017);
        step(&mut god, Input::default(), &world, &items, 0.017);
        assert!(native.dead && native.contact_death.is_some());
        assert!(!god.dead && god.contact_death.is_none());
        assert!(god.grounded, "a disabled spike still carries the avatar like a block");
    }

    #[test]
    fn hurt_contact_knockback_absorb_and_ignore() {
        let (world, items, base) = scene(16);
        let mut apply = base.clone();
        step(&mut apply, Input::default(), &world, &items, 0.017);
        assert!(apply.velocity[1] < -500., "native lava throws the avatar up");
        for response in [HurtResponse::Absorb, HurtResponse::Ignore] {
            let mut p = base.clone();
            p.controls.contact.hurt = response;
            step(&mut p, Input::default(), &world, &items, 0.017);
            assert!(p.velocity[1] >= 0. && p.grounded, "{response:?} keeps the avatar standing");
            assert_eq!(p.hurt_flash > 0., response == HurtResponse::Absorb);
            assert_eq!(p.pending_flags & 0x40 != 0, response == HurtResponse::Absorb);
        }
    }

    #[test]
    fn flight_hovers_and_follows_steering() {
        let (world, items, mut p) = scene(0);
        p.position = [100., 40.];
        p.controls.fly = Some(300.);
        step(&mut p, Input::default(), &world, &items, 0.1);
        assert_eq!(p.position, [100., 40.], "no input means hovering in place");
        p.controls.steer = Some([0., 100.]);
        step(&mut p, Input::default(), &world, &items, 0.1);
        assert!((p.position[1] - 50.).abs() < 1.01);
        p.controls.steer = None;
        step(&mut p, Input { right: true, ..Default::default() }, &world, &items, 0.1);
        assert!((p.position[0] - 130.).abs() < 1.01);
        // Flying into the floor stops at it.
        p.controls.steer = Some([0., 3000.]);
        for _ in 0..10 {
            step(&mut p, Input::default(), &world, &items, 0.05);
        }
        assert_eq!(p.position[1] + p.size[1], 128.);
        // With noclip it passes through.
        p.controls.noclip = true;
        step(&mut p, Input::default(), &world, &items, 0.05);
        assert!(p.position[1] + p.size[1] > 128.);
    }

    #[test]
    fn noclip_walks_through_walls() {
        let (mut world, items, base) = scene(0);
        // A wall right of the probe on row 3.
        world.tiles[3 * 8 + 3].foreground = 1;
        let walk = |mut p: Player| {
            for _ in 0..40 {
                step(&mut p, Input { right: true, ..Default::default() }, &world, &items, 0.017);
            }
            p.position[0]
        };
        assert!(walk(base.clone()) + 20. <= 96.);
        let mut ghost = base.clone();
        ghost.controls.noclip = true;
        assert!(walk(ghost) > 96.);
    }

    #[test]
    fn extra_air_jumps_are_counted_per_landing() {
        let (world, items, mut p) = scene(0);
        p.controls.air_jumps = 2;
        let press = Input { jump: true, jump_pressed: true, ..Default::default() };
        let hold = Input { jump: true, ..Default::default() };
        step(&mut p, press, &world, &items, 0.017);
        assert_eq!(p.velocity[1], -450.);
        let mut jumps = 0;
        for _ in 0..4 {
            for _ in 0..5 {
                step(&mut p, hold, &world, &items, 0.017);
            }
            step(&mut p, Input::default(), &world, &items, 0.017);
            step(&mut p, press, &world, &items, 0.017);
            if p.velocity[1] == -450. {
                jumps += 1;
            }
        }
        assert_eq!(jumps, 2);
        // Every jump since the last landing, the ground jump included (5.63 OnJump
        // 14050ed5c), becomes the ping's record once the avatar lands (140517dc7).
        assert_eq!((p.air_jump_run, p.air_jump_record), (3, 0));
        for _ in 0..200 {
            step(&mut p, Input::default(), &world, &items, 0.017);
        }
        assert!(p.grounded);
        assert_eq!(p.air_jump_record, 3);
    }

    #[test]
    fn raymans_fist_charges_three_levels_and_hurt_or_death_drops_it() {
        // 5.43 OnPunchStart 140b7cb00, OnUpdate 140b807b0, ResetPunch 140b8b500.
        let (world, items, base) = scene(0);
        let mut p = base.clone();
        assert_eq!(p.start_punch([2, 1]), crate::avatar::PunchStart::Plain);
        p.clothing[5] = crate::avatar::RAYMANS_FIST;
        assert_eq!(p.start_punch([2, 1]), crate::avatar::PunchStart::Started);
        assert_eq!(p.pending_flags & 0x400a00, 0x400a00);
        assert_eq!(p.start_punch([3, 1]), crate::avatar::PunchStart::Charging);
        let mut levels = vec![];
        for _ in 0..100 {
            p.pending_flags = 0;
            step(&mut p, Input::default(), &world, &items, 0.017);
            if p.pending_flags & 0x1000800 == 0x1000800 {
                levels.push((p.punch_power.level, p.punch_power.timer_ms as i32));
            }
        }
        // One step past 500, 1000 and 1500 ms (17 ms updates: 510, 1003, 1503).
        assert_eq!(levels, [(1, 510), (2, 1003), (3, 1513)]);
        assert_eq!(p.release_punch(), Some([2, 1]));
        assert_eq!(p.pending_flags & 0x800800, 0x800800);
        assert_eq!(p.punch_power, crate::avatar::PunchPower::default());
        assert_eq!(p.release_punch(), None);
        // State bit 16 and death cancel a charge without a release punch.
        p.start_punch([2, 1]);
        p.state[0] |= 0x10000;
        step(&mut p, Input::default(), &world, &items, 0.017);
        assert!(!p.punch_power.charging);
        p.state[0] = 0;
        p.start_punch([2, 1]);
        p.killed();
        assert_eq!(p.release_punch(), None);
    }

    #[test]
    fn double_tap_dashes_at_700_for_250_ms_then_stops() {
        // 5.43 ProcessDoubleTapInput 140b83790 and OnUpdate 140b807b0 (5.63 OnDash 14050d460).
        let (world, items, base) = scene(0);
        let right = Input { right: true, ..Default::default() };
        let run = |p: &mut Player, input: Input, t: &mut u64| {
            *t += 17;
            p.step(input, &world, &items, 0.017, Duration::from_millis(*t)).unwrap();
        };
        let tap_tap = |flags: u8, gap: usize| {
            let mut p = base.clone();
            p.apply_jump_flags(flags);
            let mut t = 0;
            run(&mut p, Input::default(), &mut t);
            for _ in 0..3 {
                run(&mut p, right, &mut t);
            }
            for _ in 0..gap {
                run(&mut p, Input::default(), &mut t);
            }
            run(&mut p, right, &mut t);
            (p, t)
        };
        // Bit 1 off: the second tap only accelerates.
        let (p, _) = tap_tap(0, 5);
        assert!(p.velocity[0] < 250., "{}", p.velocity[0]);
        // Bit 1 on: the second press within 0.5 s dashes right at 700, keeping vy.
        let (mut p, mut t) = tap_tap(2, 5);
        assert_eq!(p.velocity[0], 700.);
        for _ in 0..13 {
            run(&mut p, right, &mut t);
            assert_eq!(p.velocity[0], 700.);
        }
        // From 250 ms on, the dash ends with vx = 0 even while the key is held.
        run(&mut p, right, &mut t);
        run(&mut p, right, &mut t);
        assert!(p.velocity[0] < 700. && p.velocity[0] >= 0., "{}", p.velocity[0]);
        // A gap of 0.5 s or more is two single taps.
        let (p, _) = tap_tap(2, 30);
        assert!(p.velocity[0] < 250., "{}", p.velocity[0]);
        // Packet 20 clears the dash flag.
        let mut p = base.clone();
        p.apply_jump_flags(2);
        p.apply_character_state([0, 0], [150., 1200., 0., 250., 1000.]);
        assert!(!p.dash_move);
    }

    #[test]
    fn charged_jump_waits_for_release_and_scales_with_the_charge() {
        let (world, items, base) = scene(0);
        let press = Input { jump: true, jump_pressed: true, ..Default::default() };
        let hold = Input { jump: true, ..Default::default() };
        let charge = |frames: usize| {
            let mut p = base.clone();
            p.apply_jump_flags(1);
            step(&mut p, press, &world, &items, 0.017);
            for _ in 1..frames {
                step(&mut p, hold, &world, &items, 0.017);
            }
            assert_eq!(p.velocity[1], 0., "holding only charges");
            step(&mut p, Input::default(), &world, &items, 0.017);
            p.velocity[1]
        };
        // 30 held updates at rest charge 0.51 s; OnJump scales by charge × 1.25.
        assert!((charge(30) + 450. * 0.51 * 1.25).abs() < 0.05, "{}", charge(30));
        // The charge stops at one second.
        assert_eq!(charge(120), -450. * 1.25);
        // Released, a charged jump keeps rising: native skips the early-release gravity.
        let mut p = base.clone();
        p.apply_jump_flags(1);
        step(&mut p, press, &world, &items, 0.017);
        for _ in 1..120 {
            step(&mut p, hold, &world, &items, 0.017);
        }
        step(&mut p, Input::default(), &world, &items, 0.017);
        assert_eq!(p.velocity[1], -450. * 1.25);
        for _ in 0..5 {
            step(&mut p, Input::default(), &world, &items, 0.017);
        }
        // Gravity alone (1000) leaves −477.5 after 85 ms; with the release term (6000) it
        // would already be falling.
        assert!((p.velocity[1] + 562.5 - 1000. * 0.085).abs() < 0.5, "{}", p.velocity[1]);
        // Bit 0 clear restores the ordinary press jump.
        let mut p = base.clone();
        p.apply_jump_flags(1);
        p.apply_jump_flags(0);
        step(&mut p, press, &world, &items, 0.017);
        assert_eq!(p.velocity[1], -450.);
    }

    #[test]
    fn negative_gravity_lifts_off_the_ground_without_the_release_term() {
        // 5.63 140530170: only positive gravity returns early on the ground, and zero or
        // negative gravity skips the release, hurt, jelly, glide and low-gravity terms.
        let (world, items, mut p) = scene(0);
        step(&mut p, Input::default(), &world, &items, 0.017);
        assert!(p.grounded);
        p.apply_character_state([0, 0], [150., 1200., 0., 250., -100.]);
        step(&mut p, Input::default(), &world, &items, 0.017);
        assert!((p.velocity[1] - -100. * 0.017).abs() < 1e-4, "{}", p.velocity[1]);
        // Rising with jump released adds no early-release gravity here.
        p.velocity[1] = -200.;
        p.grounded = false;
        step(&mut p, Input::default(), &world, &items, 0.017);
        assert!((p.velocity[1] - (-200. - 100. * 0.017)).abs() < 1e-3, "{}", p.velocity[1]);
    }

    #[test]
    fn drop_jump_grants_one_air_jump_then_falls_fifteen_times_faster() {
        // 5.63 packet 45 bit 2: landing sets +0x1b9 (1405176f0), an airborne jump spends it
        // and sets +0x1ba (OnJump 14050e646), and gravity is x15 until landing (140530a2c).
        let (world, items, base) = scene(0);
        let press = Input { jump: true, jump_pressed: true, ..Default::default() };
        let hold = Input { jump: true, ..Default::default() };
        let second_jump = |flags: u8| {
            let mut p = base.clone();
            p.apply_jump_flags(flags);
            step(&mut p, Input::default(), &world, &items, 0.017);
            step(&mut p, press, &world, &items, 0.017);
            assert_eq!(p.velocity[1], -450., "a ground jump does not spend it");
            for _ in 0..3 {
                step(&mut p, hold, &world, &items, 0.017);
            }
            assert!(!p.grounded);
            step(&mut p, press, &world, &items, 0.017);
            let lift = p.velocity[1];
            step(&mut p, hold, &world, &items, 0.017);
            (lift, p.velocity[1], p)
        };
        // Without the flag a mid-air press does not lift.
        let (lift, _, _) = second_jump(0);
        assert!(lift > -450., "{lift}");
        let (lift, next, mut p) = second_jump(4);
        assert_eq!(lift, -450.);
        assert!((next - (-450. + 1000. * 15. * 0.017)).abs() < 0.01, "{next}");
        // Only one per landing.
        step(&mut p, press, &world, &items, 0.017);
        assert!(p.velocity[1] > -450.);
        // The fall limit is unchanged, and landing ends the fast fall and re-grants the jump.
        for _ in 0..200 {
            step(&mut p, Input::default(), &world, &items, 0.017);
            assert!(p.velocity[1] <= 400.);
        }
        assert!(p.grounded);
        step(&mut p, press, &world, &items, 0.017);
        step(&mut p, hold, &world, &items, 0.017);
        assert!((p.velocity[1] - (-450. + 1000. * 0.017)).abs() < 0.01, "{}", p.velocity[1]);
    }

    #[test]
    fn slingshot_block_launches_up_and_along_its_facing() {
        let (mut world, _, base) = scene(0);
        // The catalogue must reach the block's ID; every record but the floor is passable.
        let count = crate::avatar::SLINGSHOT_BLOCK as u32 + 1;
        let mut bytes = 1u16.to_le_bytes().to_vec();
        bytes.extend(count.to_le_bytes());
        for id in 0..count {
            bytes.extend(id.to_le_bytes());
            bytes.extend([0; 61]);
        }
        let mut items = ItemDatabase::parse_network(&bytes).unwrap();
        items.records[1].collision_type = 1;
        let center = [0, 1].map(|a| ((base.position[a] + base.size[a] / 2.) / 32.).floor() as usize);
        let index = center[1] * world.width as usize + center[0];
        world.tiles[index].foreground = crate::avatar::SLINGSHOT_BLOCK;
        let press = Input { jump: true, jump_pressed: true, ..Default::default() };
        let mut p = base.clone();
        step(&mut p, press, &world, &items, 0.017);
        assert_eq!(p.velocity, [250. * 1.5, -450. * 1.5]);
        // While rising, steering along the launch holds the 1.5× limit (375) instead of
        // the normal 250; friction and acceleration alternate around it, as in native.
        let mut steered = p.clone();
        for _ in 0..10 {
            step(&mut steered, Input { jump: true, right: true, ..Default::default() }, &world, &items, 0.017);
            assert!(steered.velocity[0] > 350. && steered.velocity[0] <= 375., "{:?}", steered.velocity);
        }
        // Once falling the launch ends and the normal limit returns.
        for _ in 0..60 {
            step(&mut steered, Input { right: true, ..Default::default() }, &world, &items, 0.017);
        }
        assert!(steered.velocity[0] <= 250., "{:?}", steered.velocity);
        // A mirrored block launches left.
        world.tiles[index].flags |= 0x20;
        let mut p = base.clone();
        step(&mut p, press, &world, &items, 0.017);
        assert_eq!(p.velocity[0], -375.);
    }

    #[test]
    fn tuned_jump_and_send_interval() {
        let (world, items, mut p) = scene(0);
        p.controls.tuning.jump_speed = 900.;
        p.controls.tuning.send_interval_ms = 50;
        step(&mut p, Input { jump: true, jump_pressed: true, ..Default::default() }, &world, &items, 0.017);
        assert_eq!(p.velocity[1], -900.);
        assert!(p.packet_for_profile(Duration::ZERO, crate::protocol::ProtocolVersion::Legacy2994).is_some());
        assert_eq!(p.next_send, Duration::from_millis(50));
    }
}

#[test]
fn set_country_reads_badges_and_the_legend_suffix() {
    let (_, _, mut p) = crate::avatar::tests::scene();
    p.set_country(b"de|maxLevel|doctor");
    assert_eq!(p.country.as_deref(), Some("de"));
    assert!(p.badges.max_level && p.badges.doctor && !p.badges.donor);
    p.set_country(b"fr_2|donor");
    assert_eq!(p.country.as_deref(), Some("g4g"));
    p.set_country(b"lg");
    assert_eq!(p.country.as_deref(), Some("us"), "a sent lg is not trusted");
    assert_eq!(p.badges, crate::avatar::CountryBadges::default());
    p.name = "Someone of Legend``".into();
    p.set_country(b"jp|ccBadge");
    assert_eq!(p.country.as_deref(), Some("lg"), "the legend suffix wins over the creator badge");
    p.set_country(b"jp|master");
    assert_eq!(p.country.as_deref(), Some("master_icon"));
}
