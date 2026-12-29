//! Saved mod menu settings: toggles, sliders, key bindings and waypoints.
use crate::avatar::controls::PhysicsTuning;
use crate::network::diagnostics::{InteractionTuning, LinkConditions};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Flag {
    Fly,
    Noclip,
    InfiniteJumps,
    IgnoreWater,
    IgnoreSlippery,
    IgnoreSticky,
    IgnoreConveyors,
    IgnoreReversed,
    IgnoreFreeze,
    IgnorePortals,
    Freecam,
    GodMode,
    AntiKnockback,
    ReportHurt,
    AntiBumpers,
    AntiSprings,
    Inspector,
    CollisionView,
    HazardView,
    PlayerInfo,
    ItemInfo,
    EditRights,
    Grid,
    HideForeground,
    HideBackground,
    HideWeather,
    Minimap,
    PathView,
    InstantPathfinder,
    GrabDrops,
    DoorHopper,
    DesyncView,
    AutoHarvest,
    AutoFarm,
    FarmMove,
    CaptureTraffic,
    HideMovement,
    RecordLoop,
}

impl Flag {
    pub const ALL: &'static [Flag] = &[
        Flag::Fly,
        Flag::Noclip,
        Flag::InfiniteJumps,
        Flag::IgnoreWater,
        Flag::IgnoreSlippery,
        Flag::IgnoreSticky,
        Flag::IgnoreConveyors,
        Flag::IgnoreReversed,
        Flag::IgnoreFreeze,
        Flag::IgnorePortals,
        Flag::Freecam,
        Flag::GodMode,
        Flag::AntiKnockback,
        Flag::ReportHurt,
        Flag::AntiBumpers,
        Flag::AntiSprings,
        Flag::Inspector,
        Flag::CollisionView,
        Flag::HazardView,
        Flag::PlayerInfo,
        Flag::ItemInfo,
        Flag::EditRights,
        Flag::Grid,
        Flag::HideForeground,
        Flag::HideBackground,
        Flag::HideWeather,
        Flag::Minimap,
        Flag::PathView,
        Flag::InstantPathfinder,
        Flag::GrabDrops,
        Flag::DoorHopper,
        Flag::DesyncView,
        Flag::AutoHarvest,
        Flag::AutoFarm,
        Flag::FarmMove,
        Flag::CaptureTraffic,
        Flag::HideMovement,
        Flag::RecordLoop,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Flag::Fly => "Fly (arrows / WASD, S or Down to descend)",
            Flag::Noclip => "Noclip (through walls; hold jump for floors)",
            Flag::InfiniteJumps => "Infinite air jumps",
            Flag::IgnoreWater => "Ignore water",
            Flag::IgnoreSlippery => "Ignore slippery ground",
            Flag::IgnoreSticky => "Ignore sticky ground",
            Flag::IgnoreConveyors => "Ignore conveyor belts",
            Flag::IgnoreReversed => "Ignore reversed controls",
            Flag::IgnoreFreeze => "Ignore freeze (local only)",
            Flag::IgnorePortals => "Ignore portals (click one to use it)",
            Flag::Freecam => "Freecam (arrows move the camera)",
            Flag::GodMode => "God mode (no self-reported deaths)",
            Flag::AntiKnockback => "Anti-knockback",
            Flag::ReportHurt => "Still report hurt to the server",
            Flag::AntiBumpers => "Anti-bounce: bumpers",
            Flag::AntiSprings => "Anti-bounce: springs and launchers",
            Flag::Inspector => "Tile inspector (hover)",
            Flag::CollisionView => "Collision view",
            Flag::HazardView => "Hazard view",
            Flag::PlayerInfo => "Player info",
            Flag::ItemInfo => "Dropped item info",
            Flag::EditRights => "Edit permission view",
            Flag::Grid => "Tile grid",
            Flag::HideForeground => "Hide foreground",
            Flag::HideBackground => "Hide background",
            Flag::HideWeather => "Hide weather",
            Flag::Minimap => "Minimap",
            Flag::PathView => "Show route",
            Flag::InstantPathfinder => "Instant pathfinder",
            Flag::GrabDrops => "Grab drops from afar (hold G and click one)",
            Flag::DoorHopper => "Door-hopper (hold H and click a door or empty tile)",
            Flag::DesyncView => "Desync view",
            Flag::AutoHarvest => "Auto-harvest ready trees",
            Flag::AutoFarm => "Auto-farm the area",
            Flag::FarmMove => "Move to reach farm tiles (full cycle always moves)",
            Flag::CaptureTraffic => "Capture packets",
            Flag::HideMovement => "Hide movement packets",
            Flag::RecordLoop => "Loop playback",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Bind {
    Menu,
    Flag(Flag),
    Pause,
    StepOnce,
    Record,
    Play,
    CancelRoute,
}

impl Bind {
    pub fn label(self) -> String {
        match self {
            Bind::Menu => "Open menu".into(),
            Bind::Flag(flag) => flag.label().split(" (").next().unwrap_or_default().into(),
            Bind::Pause => "Pause / resume".into(),
            Bind::StepOnce => "Step one update".into(),
            Bind::Record => "Record / stop".into(),
            Bind::Play => "Play / stop".into(),
            Bind::CancelRoute => "Cancel route".into(),
        }
    }
    pub const ALL: [Bind; 13] = [
        Bind::Menu,
        Bind::Flag(Flag::Fly),
        Bind::Flag(Flag::Noclip),
        Bind::Flag(Flag::GodMode),
        Bind::Flag(Flag::AntiKnockback),
        Bind::Flag(Flag::Freecam),
        Bind::Flag(Flag::InfiniteJumps),
        Bind::Flag(Flag::Inspector),
        Bind::Pause,
        Bind::StepOnce,
        Bind::Record,
        Bind::Play,
        Bind::CancelRoute,
    ];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PathMode {
    /// Positional route through the air.
    #[default]
    Fly,
    /// Real walking and jumping, checked by simulating the controller.
    Walk,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum FarmMode {
    #[default]
    Break,
    Place,
    Plant,
    /// Harvest, collect, place, break and replant by itself (farm_cycle.rs).
    Cycle,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Waypoint {
    pub name: String,
    pub position: [f32; 2],
}

/// A door whose ID is known.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DoorId {
    pub tile: [i32; 2],
    pub id: String,
}

/// A slider.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Knob {
    FlySpeed,
    AirJumps,
    PathStep,
    FreecamSpeed,
    TimeScale,
    Gravity,
    Acceleration,
    Speed,
    SwimSpeed,
    Jump,
    WeakJump,
    ReleaseGravity,
    HurtGravity,
    FallLimit,
    Friction,
    KnockbackSpeed,
    KnockbackLift,
    Bumper,
    Spring,
    Mars,
    Antigravity,
    Water,
    Glide,
    StepSeconds,
    SendInterval,
    PunchRange,
    BuildRange,
    PickupMargin,
    Latency,
    Jitter,
    Loss,
    GuessRate,
    KeepSeeds,
}

pub struct KnobSpec {
    pub label: &'static str,
    pub min: f32,
    pub max: f32,
    pub decimals: usize,
}

impl Knob {
    pub const PHYSICS: [Knob; 23] = [
        Knob::Gravity,
        Knob::Acceleration,
        Knob::Speed,
        Knob::SwimSpeed,
        Knob::Jump,
        Knob::WeakJump,
        Knob::ReleaseGravity,
        Knob::HurtGravity,
        Knob::FallLimit,
        Knob::Friction,
        Knob::KnockbackSpeed,
        Knob::KnockbackLift,
        Knob::Bumper,
        Knob::Spring,
        Knob::Mars,
        Knob::Antigravity,
        Knob::Water,
        Knob::Glide,
        Knob::StepSeconds,
        Knob::SendInterval,
        Knob::PunchRange,
        Knob::BuildRange,
        Knob::PickupMargin,
    ];
    /// Every slider that is not in `PHYSICS`.
    pub const GENERAL: &'static [Knob] = &[
        Knob::FlySpeed,
        Knob::AirJumps,
        Knob::PathStep,
        Knob::FreecamSpeed,
        Knob::TimeScale,
        Knob::Latency,
        Knob::Jitter,
        Knob::Loss,
        Knob::GuessRate,
        Knob::KeepSeeds,
    ];
    pub fn spec(self) -> KnobSpec {
        let (label, min, max, decimals) = match self {
            Knob::FlySpeed => ("Fly speed", 50., 3000., 0),
            Knob::AirJumps => ("Extra air jumps", 0., 10., 0),
            Knob::PathStep => ("Fly route: ms per block", 50., 1000., 0),
            Knob::FreecamSpeed => ("Freecam speed", 100., 5000., 0),
            Knob::TimeScale => ("Simulation speed", 0.05, 4., 2),
            Knob::Gravity => ("Gravity x", 0., 4., 2),
            Knob::Acceleration => ("Acceleration x", 0.1, 6., 2),
            Knob::Speed => ("Walk speed x", 0.1, 6., 2),
            Knob::SwimSpeed => ("Swim speed x", 0.1, 6., 2),
            Knob::Jump => ("Jump strength", 0., 2000., 0),
            Knob::WeakJump => ("Weak jump strength", 0., 2000., 0),
            Knob::ReleaseGravity => ("Early-release gravity", 0., 10000., 0),
            Knob::HurtGravity => ("Hurt gravity", 0., 10000., 0),
            Knob::FallLimit => ("Fall speed limit", 50., 2000., 0),
            Knob::Friction => ("Ground friction", 0., 5000., 0),
            Knob::KnockbackSpeed => ("Knockback speed", 0., 2000., 0),
            Knob::KnockbackLift => ("Knockback lift", 0., 2000., 0),
            Knob::Bumper => ("Bumper speed", 0., 2000., 0),
            Knob::Spring => ("Spring speed", 0., 3000., 0),
            Knob::Mars => ("Mars gravity share", 0., 2., 3),
            Knob::Antigravity => ("Antigravity share", 0., 2., 3),
            Knob::Water => ("Water vertical share", 0., 2., 2),
            Knob::Glide => ("Glide gravity share", 0., 2., 2),
            Knob::StepSeconds => ("Physics step (s)", 0., 0.1, 3),
            Knob::SendInterval => ("Movement packet gap (ms)", 16., 1000., 0),
            Knob::PunchRange => ("Punch range (blocks)", 0., 32., 0),
            Knob::BuildRange => ("Build range (blocks)", 0., 32., 0),
            Knob::PickupMargin => ("Pickup radius (px)", 0., 512., 0),
            Knob::Latency => ("Added latency (ms)", 0., 2000., 0),
            Knob::Jitter => ("Jitter (ms)", 0., 1000., 0),
            Knob::Loss => ("Movement packet loss (%)", 0., 100., 0),
            Knob::GuessRate => ("Password guess delay (s, 0 = max packet rate)", 0., 2., 2),
            Knob::KeepSeeds => ("Seeds to keep back", 0., 200., 0),
        };
        KnobSpec { label, min, max, decimals }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ModSettings {
    pub flags: BTreeSet<Flag>,
    pub tuning: PhysicsTuning,
    pub interaction: InteractionTuning,
    pub link: LinkConditions,
    pub fly_speed: f32,
    pub air_jumps: f32,
    pub path_step_ms: f32,
    pub path_mode: PathMode,
    pub freecam_speed: f32,
    pub time_scale: f32,
    pub farm_mode: FarmMode,
    /// Full cycle: the block to farm, with its seed. `None` takes the item selected at the start.
    pub farm_crop: Option<u16>,
    /// Full cycle: seeds planted only when nothing is left growing.
    pub keep_seeds: f32,
    pub binds: Vec<(Bind, String)>,
    pub waypoints: BTreeMap<String, Vec<Waypoint>>,
    /// Doors hopped to, by world.
    pub door_ids: BTreeMap<String, Vec<DoorId>>,
    pub panel: [f32; 2],
    /// Wanted panel size. A smaller window shows less without changing it.
    pub panel_size: [f32; 2],
    /// Only the title bar is shown.
    pub panel_collapsed: bool,
    pub trace_path: String,
    /// Password Door guesser: seconds between steps, 0 for max packet rate.
    pub guess_rate: f32,
    /// Lua scripts started with the client, by file name.
    pub lua_autorun: BTreeSet<String>,
}

impl Default for ModSettings {
    fn default() -> Self {
        Self {
            flags: [Flag::PathView, Flag::ReportHurt, Flag::HideMovement, Flag::DesyncView]
                .into_iter()
                .collect(),
            tuning: PhysicsTuning::default(),
            interaction: InteractionTuning::default(),
            link: LinkConditions::default(),
            fly_speed: 400.,
            air_jumps: 0.,
            path_step_ms: 200.,
            path_mode: PathMode::Fly,
            freecam_speed: 900.,
            time_scale: 1.,
            farm_mode: FarmMode::Break,
            farm_crop: None,
            keep_seeds: 0.,
            binds: vec![
                (Bind::Menu, "F1".into()),
                (Bind::Flag(Flag::Fly), "F2".into()),
                (Bind::Flag(Flag::Noclip), "F3".into()),
                (Bind::Flag(Flag::GodMode), "F4".into()),
                (Bind::Flag(Flag::Freecam), "F9".into()),
                (Bind::Pause, "F10".into()),
                (Bind::StepOnce, "F11".into()),
            ],
            waypoints: BTreeMap::new(),
            door_ids: BTreeMap::new(),
            panel: [24., 96.],
            panel_size: [480., 720.],
            panel_collapsed: false,
            trace_path: "docs/evidence/parity-2994/native-trajectories.json".into(),
            guess_rate: 0.3,
            lua_autorun: BTreeSet::new(),
        }
    }
}

impl ModSettings {
    pub fn on(&self, flag: Flag) -> bool {
        self.flags.contains(&flag)
    }
    pub fn set(&mut self, flag: Flag, on: bool) {
        if on {
            self.flags.insert(flag);
        } else {
            self.flags.remove(&flag);
        }
    }
    pub fn bind(&self, bind: Bind) -> Option<&str> {
        self.binds.iter().find(|(b, _)| *b == bind).map(|(_, key)| key.as_str())
    }
    pub fn set_bind(&mut self, bind: Bind, key: Option<String>) {
        self.binds.retain(|(b, k)| *b != bind && Some(k) != key.as_ref());
        if let Some(key) = key {
            self.binds.push((bind, key));
        }
    }
    pub fn knob(&mut self, knob: Knob) -> f32 {
        match knob {
            Knob::SendInterval => self.tuning.send_interval_ms as f32,
            Knob::Latency => self.link.latency_ms as f32,
            Knob::Jitter => self.link.jitter_ms as f32,
            _ => *self.knob_mut(knob),
        }
    }
    /// The value a knob has with every setting at its default.
    pub fn default_knob(knob: Knob) -> f32 {
        Self::default().knob(knob)
    }
    pub fn set_knob(&mut self, knob: Knob, value: f32) {
        let spec = knob.spec();
        let step = 10f32.powi(spec.decimals as i32);
        let value = (value.clamp(spec.min, spec.max) * step).round() / step;
        if knob == Knob::SendInterval {
            self.tuning.send_interval_ms = value as u64;
        } else if knob == Knob::Latency {
            self.link.latency_ms = value as u32;
        } else if knob == Knob::Jitter {
            self.link.jitter_ms = value as u32;
        } else {
            *self.knob_mut(knob) = value;
        }
    }
    fn knob_mut(&mut self, knob: Knob) -> &mut f32 {
        let t = &mut self.tuning;
        match knob {
            Knob::FlySpeed => &mut self.fly_speed,
            Knob::AirJumps => &mut self.air_jumps,
            Knob::PathStep => &mut self.path_step_ms,
            Knob::FreecamSpeed => &mut self.freecam_speed,
            Knob::TimeScale => &mut self.time_scale,
            Knob::Gravity => &mut t.gravity_scale,
            Knob::Acceleration => &mut t.acceleration_scale,
            Knob::Speed => &mut t.speed_scale,
            Knob::SwimSpeed => &mut t.swim_speed_scale,
            Knob::Jump => &mut t.jump_speed,
            Knob::WeakJump => &mut t.weak_jump_speed,
            Knob::ReleaseGravity => &mut t.release_gravity,
            Knob::HurtGravity => &mut t.hurt_gravity,
            Knob::FallLimit => &mut t.fall_limit,
            Knob::Friction => &mut t.friction,
            Knob::KnockbackSpeed => &mut t.knockback_speed,
            Knob::KnockbackLift => &mut t.knockback_lift,
            Knob::Bumper => &mut t.bumper_speed,
            Knob::Spring => &mut t.spring_speed,
            Knob::Mars => &mut t.mars_scale,
            Knob::Antigravity => &mut t.antigravity_scale,
            Knob::Water => &mut t.water_scale,
            Knob::Glide => &mut t.glide_scale,
            Knob::StepSeconds => &mut t.step_seconds,
            Knob::PunchRange => &mut self.interaction.punch_range,
            Knob::BuildRange => &mut self.interaction.build_range,
            Knob::PickupMargin => &mut self.interaction.pickup_margin,
            Knob::Loss => &mut self.link.loss_percent,
            Knob::GuessRate => &mut self.guess_rate,
            Knob::KeepSeeds => &mut self.keep_seeds,
            Knob::SendInterval | Knob::Latency | Knob::Jitter => unreachable!(),
        }
    }
}
