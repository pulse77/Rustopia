//! Recovered ordinary Windows controller and player state. See docs/research/avatar-implementation.md.
//! Ordinary movement timing remains approximate; access-door endpoints were checked
//! against live Windows state. See docs/research/door-collision-research/README.md.
use crate::{items::ItemDatabase, protocol::ProtocolVersion, world::World};
use std::{collections::BTreeMap, time::Duration};

#[path = "swimming.rs"]
pub(crate) mod swimming;
#[path = "avatar_controls.rs"]
pub mod controls;
#[path = "avatar_rehearsal.rs"]
#[cfg_attr(not(feature = "mod-menu"), allow(dead_code))]
pub mod rehearsal;

#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub jump_pressed: bool,
}
/// A planned stretch of movement. Each input is held for one update of `dt` seconds, whatever
/// the frame rate, so the avatar ends up exactly where the plan says.
#[derive(Clone, Debug, Default)]
pub struct Script {
    pub dt: f32,
    pub inputs: Vec<Input>,
}
/// Where a dungeon, or a copied player, puts an avatar.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DungeonMove {
    /// Upper left corner.
    pub position: [f32; 2],
    pub velocity: [f32; 2],
    pub grounded: bool,
    pub left: bool,
    pub jump: bool,
    pub flags: u32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Movement {
    pub position: [f32; 2],
    pub velocity: [f32; 2],
    pub flags: u32,
    /// Item and tile of the interaction or spring named by `flags`.
    pub item: u32,
    pub tile: [i32; 2],
}
impl Movement {
    pub fn read(b: &[u8]) -> Result<Self, String> {
        if b.len() < 56 {
            return Err("truncated player state".into());
        }
        let f = |o| f32::from_le_bytes(b[o..o + 4].try_into().unwrap());
        let result = Self {
            position: [f(24), f(28)],
            velocity: [f(32), f(36)],
            flags: u32::from_le_bytes(b[12..16].try_into().unwrap()),
            item: u32::from_le_bytes(b[20..24].try_into().unwrap()),
            tile: [44, 48].map(|o| i32::from_le_bytes(b[o..o + 4].try_into().unwrap())),
        };
        if result
            .position
            .iter()
            .chain(&result.velocity)
            .any(|v| !v.is_finite() || v.abs() > 1_000_000.)
        {
            return Err("invalid player state floats".into());
        }
        Ok(result)
    }
}
#[derive(Clone, Debug)]
pub struct Player {
    pub net_id: i32,
    pub user_id: Option<i32>,
    pub name: String,
    pub country: Option<String>,
    /// The `|` flags of the last country string (5.43 NetAvatar::SetCountry 140b8ba90).
    pub badges: CountryBadges,
    pub position: [f32; 2],
    pub size: [f32; 2],
    pub velocity: [f32; 2],
    pub remainder: [f32; 2],
    pub grounded: bool,
    pub facing_left: bool,
    pub local: bool,
    pub invisible: bool,
    pub state: [u32; 2],
    // Subtype 20 is authoritative. Clothing slots are cosmetic inputs here.
    air_jump: bool,
    footing: swimming::Footing,
    trails: crate::clothing::trails::State,
    in_water: bool,
    splash_quiet: f32,
    /// Water surface point and spray direction, taken by the effect owner.
    pub splash: Option<([f32; 2], f32)>,
    movement: Option<MovementParameters>,
    pub clothing: [u16; 9],
    /// Until the first appearance callback the inventory may arrive on its own.
    pub clothing_received: bool,
    pub skin: u32,
    pub pose: crate::avatar_animation::PlayerAnimation,
    pub pet: crate::pets::Pet,
    /// Worn items that have a `GameData/ItemRenderers` file.
    pub wardrobe: crate::clothing::render::Wardrobe,
    pub piano: crate::world_music::Piano,
    /// Whether it is drawn behind the others, and its turn among those of its layer.
    pub layer: Option<(bool, u32)>,
    /// Notes to play at the music volume.
    pub notes: Vec<crate::world_music::Note>,
    /// What wings, jetpacks and other built-in clothes remember.
    pub effects: crate::clothing::effects::Effects,
    /// The particles worn items give off.
    pub gear: crate::clothing::particles::Gear,
    pub states: crate::state_particles::StateParticles,
    /// Emitters of the newer effects system this avatar asks for.
    pub v2: crate::particle_v2::Outbox,
    pub emitters: crate::clothing::emitters::Emitters,
    pub clothing_punches: crate::clothing::punches::State,
    /// What its punches remember for their emitters.
    pub punches: crate::punch_emitters::State,
    /// The emitters of the item in its hand.
    pub hand_emitters: crate::clothing::hand_emitters::State,
    pub body: crate::body_effects::State,
    pub styles: crate::avatar_styles::State,
    /// What swings at the hat.
    pub hanging: crate::hat_details::Hanging,
    pub fall: crate::leap_of_faith::Fall,
    /// Items that change the wearer into something else.
    pub forms: crate::clothing::transformations::State,
    /// What it leaves behind when it dies.
    pub deaths: crate::special_deaths::State,
    /// The flashing of the Superstar Shades.
    pub shades: crate::thrown_items::Shades,
    pub launch: crate::small_details::Launch,
    /// Wings that flash on a double jump.
    pub flashes: crate::clothing::look_changes::State,
    /// Items of nearby players, dances and the avatar's size.
    pub area: crate::clothing::area_items::State,
    /// Settings the server sends for customisable items.
    pub custom: crate::clothing::custom::State,
    /// Wings shown by an airborne jump, until the avatar lands.
    jump_wings: u32,
    /// The local player holds the jump key.
    jump_held: bool,
    pub frozen: bool,
    pub freeze_state: u8,
    pub dead: bool,
    /// AvatarRenderData::deathPosition: the camera target while dead (GetVisualPosition).
    pub death_view: [f32; 2],
    /// eIconState (5.63 avatar +0x18c, Android NetAvatar +0x134): 1 typing, 2 busy in a
    /// menu. Set by game packet 18; DrawPlayerNameLabel (5.63 `140506950`) draws it.
    pub icon_state: i32,
    pub hurt_flash: f32,
    hurt_control: bool,
    /// A bumper drops the held jump until the next press (+1d8 in Windows 2.994).
    jump_dropped: bool,
    /// Game packet 45 bit 0 (5.63 avatar+0x1b1): jumps fire on release, scaled by the charge.
    pub charge_jump: bool,
    /// Game packet 45 bit 2 (5.63 avatar+0x1b8): each landing grants one drop jump.
    pub drop_jump: bool,
    /// The granted drop jump is still unused (+0x1b9, set by the landing pass 1405176f0).
    drop_jump_ready: bool,
    /// The drop jump was spent: gravity x15 until the avatar lands again (+0x1ba).
    drop_jump_falling: bool,
    /// Rayman's Fist charge (5.43 m_doingPunchPowerUp, m_punchPowerTimer, m_punchPowerLevel).
    pub punch_power: PunchPower,
    /// Holding on to a climbing wall: AvatarRenderData::OnWallHang sets render action 0x19,
    /// which GetVisualState reports as 0x200000 while the avatar is on solid ground.
    wall_hang: bool,
    /// 5.63 avatar+0x74 (5.43 `m_raceTimeStart`): set by `OnRaceStart`, cleared by `OnRaceEnd`.
    /// OnRaceStart's time, none outside a race.
    pub race_start: Option<Duration>,
    /// Per-avatar server state from callbacks registered by 5.43 NetAvatar::SetupAvatar
    /// 140b8d8d0 that has no further client effect here yet.
    pub extra: AvatarExtra,
    /// Game packet 45 bit 1 (5.63 avatar+0x1b2, 5.43 `m_HasDoubleTapDashMove`): two taps
    /// of a direction key within 0.5 s dash at 700 px/s for 250 ms.
    pub double_tap_dash: bool,
    dash: DoubleTap,
    /// Down key (5.43 `m_bDownKeyDown`, 5.63 +0x1a8), set by the caller for the local
    /// avatar. A ghost holding it sinks through floors.
    pub down_key: bool,
    /// Game ticks this avatar has run, in whole milliseconds (`GetTick`).
    clock_ms: u64,
    /// Direction keys (left, right) last update, when each went down
    /// (`AntiFarmTimer::OnUse`), and whether the 16 s rule has released it.
    keys_held: [bool; 2],
    key_pressed_at: [u64; 2],
    key_released: [bool; 2],
    /// Seconds jump was held at rest, at most 1 (5.63 avatar+0xc8, ProcessJumpKey 140517ee0).
    jump_charge: f32,
    /// Launch direction while rising from a Slingshot Block (5.63 avatar+0xe3/+0xe4).
    slingshot: Option<f32>,
    /// Share of gravity a Lemon Jelly bounce still cancels (+1c04).
    jelly: f32,
    /// Vertical speed at the end of the previous update, as the renderer last saw it (+1604).
    shown_fall: f32,
    /// Time a Conveyor Belt has carried this avatar since its last whole-pixel push.
    belt_time: f32,
    /// Ghost Block under the local avatar, taken by the session.
    pub ghost_block: Option<[i32; 2]>,
    pub ghost_block_at: Duration,
    /// Background tile the centre was last in, for effects that start on entry.
    pub last_center: Option<usize>,
    /// Tiles that bounced this avatar, taken by `hazards::spring`.
    pub springs: Vec<([i32; 2], u32)>,
    /// Centre of an "ouch" hit, taken by the effect owner.
    pub ouch: Option<[f32; 2]>,
    pub pending_sounds: std::collections::VecDeque<std::borrow::Cow<'static, str>>,
    pub contact_death: Option<[i32; 2]>,
    /// OnTouchedDeadly without a tile: a blast. Its respawn request names no tile.
    pub npc_death: bool,
    /// `m_bBumpedByGrowga`: one bump per update.
    bumped: bool,
    pending_flags: u32,
    /// Settings this controller reads for the local avatar; defaults are native.
    pub controls: controls::Controls,
    /// Air jumps from `controls.air_jumps` left until the next landing.
    bonus_jumps: u8,
    /// Jumps since the last landing (5.63 avatar+0xd0, 5.43 `m_jumpsSinceLastGround`):
    /// every lifting jump counts; a weak jump, an active Gravity Jammer, tile 6748 or
    /// grabbing a climbing wall resets it.
    air_jump_run: u8,
    /// Most jumps between two landings since this avatar spawned (5.63 avatar+0xdc,
    /// `m_maxJumpsSinceLastGround`). The ping reply reports it.
    pub air_jump_record: u8,
    hand_tile: [i32; 2],
    hand_item: u16,
    remote: Option<(Movement, Movement, Duration)>,
    /// When the last movement packet arrived (5.63 receiver +0xc0).
    remote_arrival: Duration,
    /// Whether the avatar overlaps the camera view (5.63 0x140516196).
    pub on_screen: bool,
    next_send: Duration,
    previous_packet: Vec<u8>,
    server_position: Option<[f32; 2]>,
    placements: u32,
    /// Set on a copy that only tries moves out: no looks and no sounds.
    rehearsal: Option<rehearsal::Surroundings>,
    /// Updates to run in the next `step` instead of one with the keys.
    pub script: Option<Script>,
    force_send: bool,
    idle_repeated: bool,
    idle_next: Duration,
    /// 5.63 sender +0x8f: forced by the idle check in ProcessTileWeAreOverLocalOrNot.
    idle_force: bool,
    /// 5.63 sender +8: when the last changed state was sent.
    last_real_send: Duration,
    last_packet_reliable: bool,
}
#[derive(Debug, Clone, Copy)]
struct MovementParameters {
    acceleration: f32,
    speed_limit: f32,
    swim_limit: f32,
    gravity: f32,
}

/// The movement flag each kind of hurt reports.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hurt {
    Fire = 0x40,
    Ouch = 0x10000,
    /// 5.62 only: 2.994 treats Acid as an ordinary block.
    Acid = 0x10000000,
}
pub const STEAM_LAUNCHER: u16 = 3498;
/// Rayman's Fist, the hand item whose punch charges (5.43 OnPunchStart checks 0x1568).
pub const RAYMANS_FIST: u16 = 5480;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PunchPower {
    pub charging: bool,
    /// Milliseconds charged (m_punchPowerTimer).
    pub timer_ms: f32,
    /// 0 to 3 (m_punchPowerLevel).
    pub level: u8,
    /// The tile it will hit. With the punch key it follows the avatar.
    pub target: [i32; 2],
    /// Started with the punch key, not by a click.
    pub button: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PunchStart {
    /// An ordinary punch: send it.
    Plain,
    /// A charge started: send nothing until release.
    Started,
    /// A charge is running: ignore the press.
    Charging,
}

/// Slingshot Block (items.dat v27). Jumping from inside it launches the avatar.
pub const SLINGSHOT_BLOCK: u16 = 16498;
/// Both slingshot multipliers, 5.63 0x141b146c0 and 0x141b146d0.
const SLINGSHOT_SCALE: f32 = 1.5;

/// Fields set by per-avatar callbacks (5.43 addresses).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AvatarExtra {
    /// OnFactionDataChanged: Balloon Warz faction, hits and bounty.
    pub balloon: crate::balloon_warz::Faction,
    /// AvatarRenderData::paintedColor and paintRemovalTick (ms), from OnAvatarBePaintBalled.
    pub painted_color: u32,
    pub paint_removal: u64,
    /// OnDataConfig 140b79f50: m_bIsMod, m_bIsSuperMod.
    pub is_mod: bool,
    pub is_super_mod: bool,
    /// OnWepSfx 140b82b90: weapon, weapon pain and death-scream overrides.
    pub weapon_sfx: [String; 3],
    /// OnChangeDeathAnim 140b79540 / OnChangeRespawnAnim 140b79730 (also App vars
    /// "deathAnim"/"respawnAnim" for the local avatar). The animations are not drawn.
    pub death_anim: u32,
    pub respawn_anim: u32,
    /// UpdateOwnedDeathAnim 140b91640 / UpdateOwnedRespawnAnim 140b91800: the owned
    /// animation bit masks (native App vars "OwnedDeathAnim"/"OwnedRespawnAnim").
    pub owned_anims: [i32; 2],
    /// OnDisguiseChanged 140b7a180: a non-zero item hides the body (render data invisible,
    /// no particles). `disguise.rs` shows the item on the tile the avatar stands in.
    pub disguise: u32,
    pub disguise_tile: Option<usize>,
    pub seat: crate::furniture::Seat,
    pub paws: crate::seat_details::Paws,
    pub grip: crate::state_looks::WallGrip,
    /// OnSetSpikeCheck 140b7e720, cleared by OnKilled.
    pub spike_check: i32,
    /// OnChallengeFlags 140b79480: start and end flag map indices; OnCountdownEnd clears.
    pub challenge_flags: [i32; 2],
    /// OnCountdownStart 140b79c50: seconds and score; OnCountdownEnd 140b79c30 zeroes.
    pub countdown: (f32, i32),
    pub battle: crate::battle::Member,
    /// OnGuildDataChanged: guild, its world, emblem and role.
    pub guild: [u32; 4],
    /// m_activeBattlePet, the pet a Battle Leash shows (game packet 33 event 0).
    pub leash_pet: u16,
    /// m_petBattleID >= 0: this player's pets are fighting.
    pub pet_battle: bool,
    /// OnChangePureBeingMode 140b796e0.
    pub pure_being: u8,
    /// OnHitVFX 140b7a930: the item whose hit particle plays for 3 s (8 s for 10578).
    pub hit_effect_item: i32,
    /// The mark that it left.
    pub hit_mark: crate::hit_marks::HitMark,
    /// SetCharacterState 140b8b6c0: m_knockBackPower (packet pos.y, offset 28) and
    /// m_punchType (header byte 1), read when this avatar punches someone.
    pub knockback_power: f32,
    pub punch_type: u8,
    /// m_buildRangeMod: blocks the server adds to the local player's build range.
    pub build_bonus: f32,
    /// The worn item that has transformed (`OnSetItemTransform` 5.63 140511e50), or 0.
    pub item_transform: u16,
    /// m_audioTimer: OnPaintTile 140b7bcd0 and OnTileBePaintballed 140b7eac0 play
    /// audio/thwoop.wav at most every 150 ms (pose clock, ms).
    pub audio_timer: u64,
    /// `m_TransmutatedLinkPairs`: the item worn and the item it looks like.
    pub links: Vec<(u16, u16)>,
    /// `m_respawnIndex`, and whether the avatar has just respawned there.
    pub respawn_index: Option<usize>,
    pub just_respawned: bool,
    /// How often this avatar came back, for the effects that follow a respawn.
    pub respawns: u32,
    /// Another player died since the last frame: the tiles around may react.
    pub fell: bool,
}

/// The `|` flags of a country string (5.43 NetAvatar::SetCountry 140b8ba90).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountryBadges {
    pub max_level: bool,
    pub show_guild: bool,
    pub master: bool,
    pub doctor: bool,
    pub donor: bool,
    pub content_creator: bool,
    pub tiktok_creator: bool,
    pub euphoria_title: bool,
}

/// `AvatarData::ParseFromIntPairs`: `worn:looks,worn:looks;temporary|...`. A temporary link
/// only counts for an item that has no lasting one.
pub(crate) fn parse_links(text: &str) -> Vec<(u16, u16)> {
    let mut links: Vec<(u16, u16)> = Vec::new();
    for part in text.split(';').take(2) {
        for pair in part.split('|').next().unwrap_or_default().split(',') {
            let Some((worn, looks)) = pair.split_once(':') else { continue };
            let looks = looks.split(':').next().unwrap_or_default();
            if let (Ok(worn), Ok(looks)) = (worn.trim().parse(), looks.trim().parse())
                && links.len() < 256
                && links.iter().all(|l| l.0 != worn)
            {
                links.push((worn, looks));
            }
        }
    }
    links
}

impl Player {
    /// The clothes as drawn, after transmutation (CheckTransmulation 5.43 140b71fd0).
    pub fn looks(&self) -> [u16; 9] {
        self.clothing.map(|id| match self.extra.links.iter().find(|l| id != 0 && l.0 == id) {
            Some(&(_, looks)) => looks,
            None => id,
        })
    }
    /// 5.43 NetAvatar::SetCountry 140b8ba90 (5.63 140521b60): `code|flag|flag...`, then
    /// the part before `_`. A sent "lg" becomes "us"; a name ending in " of Legend``"
    /// shows "lg". The creator, master and donor flags replace the code with their icon
    /// (interface/flags/ccBadge, ttBadge, master_icon, g4g). The flag file must be a
    /// known name: other codes need two letters, as RefreshFlag only loads files.
    pub fn set_country(&mut self, raw: &[u8]) {
        let mut parts = raw.split(|b| *b == b'|');
        let mut code = parts.next().unwrap_or_default();
        let mut badges = CountryBadges::default();
        for flag in parts {
            match flag {
                b"maxLevel" => badges.max_level = true,
                b"showGuild" => badges.show_guild = true,
                b"master" => badges.master = true,
                b"doctor" => badges.doctor = true,
                b"donor" => badges.donor = true,
                b"ccBadge" => badges.content_creator = true,
                b"ttBadge" => badges.tiktok_creator = true,
                b"euphoriaTitle" => badges.euphoria_title = true,
                _ => {}
            }
        }
        code = code.split(|b| *b == b'_').next().unwrap_or_default();
        let mut code = if code == b"lg" { "us".to_owned() } else { String::from_utf8_lossy(code).into_owned() };
        if badges.content_creator {
            code = "ccBadge".into();
        }
        if badges.tiktok_creator {
            code = "ttBadge".into();
        }
        if self.name.len() >= 14 && self.name.ends_with(" of Legend``") {
            code = "lg".into();
        }
        if badges.master {
            code = "master_icon".into();
        }
        if badges.donor {
            code = "g4g".into();
        }
        self.badges = badges;
        let known = matches!(code.as_str(), "ccBadge" | "ttBadge" | "master_icon" | "g4g");
        self.country = (known || code.len() == 2 && code.bytes().all(|c| c.is_ascii_alphabetic()))
            .then(|| code.to_ascii_lowercase());
    }

    // Windows 1402468c8, Android 00a9d4a0. Spawning with a back item alone
    // does not grant any abilities. Landing re-arms bit 1 (140242268).
    /// Game packet 45 (5.63 setter 140521750): bit 0 enables charged jumps, bit 1 the
    /// double-tap dash (+0x1b2, read only by ProcessDoubleTapInput 140517520), bit 2 the
    /// drop jump. Clearing bit 2 leaves an already granted drop jump in place, as native does.
    pub fn apply_jump_flags(&mut self, flags: u8) {
        self.charge_jump = flags & 1 != 0;
        if !self.charge_jump {
            self.jump_charge = 0.;
        }
        self.double_tap_dash = flags & 2 != 0;
        self.drop_jump = flags & 4 != 0;
    }

    pub fn apply_character_state(&mut self, state: [u32; 2], values: [f32; 5]) {
        self.state = state;
        self.air_jump = false;
        // 5.63 packet 20 (140521790) zeroes the packet-45 flag bytes (+0x1b0..+0x1bb)
        // and the jump charge (+0xc8): extra mods must be resent after it.
        // That range also holds the drop jump (+0x1b8), its grant (+0x1b9) and its fast fall (+0x1ba).
        self.charge_jump = false;
        self.jump_charge = 0.;
        self.drop_jump = false;
        self.drop_jump_ready = false;
        self.drop_jump_falling = false;
        // The same range holds the dash flag (+0x1b2), the dash in progress (+0x1b3), its
        // tick (+0x1b4) and the tap flag (+0x1bb); the tap timers (+0x1bc..) survive.
        self.double_tap_dash = false;
        self.dash.performing = false;
        self.dash.tick = None;
        self.dash.key_tap = false;
        // 140521790: when gravity turns from positive to negative, an upward velocity
        // (avatar +0xfc, the y half of the +0xec/+0xfc pair) is zeroed.
        let gravity = self.movement.map_or(1000., |m| m.gravity);
        if gravity > 0. && values[4] < 0. && self.velocity[1] < 0. {
            self.velocity[1] = 0.;
        }
        // +0x10 and +0x20 are both kept between 0.01 and 1000
        // (0x141b14770 - 0x141b1477c / 2 = 9143.66 - 8143.66).
        self.movement = Some(MovementParameters {
            acceleration: values[1],
            swim_limit: values[0].clamp(0.01, 1000.),
            speed_limit: values[3].clamp(0.01, 1000.),
            gravity: values[4],
        });
        self.extra.knockback_power = values[2];
    }
    /// 5.43 NetAvatar::OnPunched 140b7d0b0 (5.63 140510c40), run on the local avatar when a
    /// remote punch lands on it. `jammed` is an enabled Punch Jammer. The knockback replaces
    /// the velocity, scaled by 0.75 for a few hand and shirt items and clamped to 12000.
    /// Not modelled: the hat-6300 exception while render action 13 is shown.
    pub fn on_punched(&mut self, from: [f32; 2], power: f32, punch_type: u8, jammed: bool) {
        if !jammed {
            let d = [self.position[0] - from[0], self.position[1] - from[1]];
            let length = (d[0] * d[0] + d[1] * d[1]).sqrt();
            let d = if length > 0. { [d[0] / length, d[1] / length] } else { d };
            let scale = if matches!(self.clothing[5], 3160 | 8498 | 9366) || self.clothing[1] == 7948 {
                0.75
            } else {
                1.
            };
            if punch_type == 177 {
                return;
            }
            self.velocity = d.map(|v| (power * v * scale).clamp(-12000., 12000.));
        }
        self.pending_flags |= 0x1800;
        crate::jammers::got_punched(self, jammed);
    }

    pub fn spawn(bytes: &[u8]) -> Result<Self, String> {
        let field =
            |key| crate::network::wire::field(bytes, key).ok_or("spawn missing required field");
        let integer = |key| -> Result<i32, String> {
            std::str::from_utf8(field(key)?)
                .map_err(|_| "invalid spawn integer")?
                .parse()
                .map_err(|_| "invalid spawn integer".into())
        };
        if field(b"spawn")? != b"avatar" {
            return Err("unsupported spawn kind".into());
        }
        let rect = numbers(field(b"colrect")?, 4)?;
        let size = [rect[2] - rect[0], rect[3] - rect[1]];
        if size.iter().any(|v| *v <= 0. || *v > 256.) {
            return Err("invalid avatar collision dimensions".into());
        }
        let position = crate::network::wire::field(bytes, b"posXY")
            .map(|v| numbers(v, 2))
            .transpose()?
            .unwrap_or(vec![0., 0.]);
        let mut player = Self {
            net_id: integer(b"netID")?,
            user_id: crate::network::wire::field(bytes, b"userID")
                .map(|_| integer(b"userID"))
                .transpose()?,
            name: String::from_utf8_lossy(
                crate::network::wire::field(bytes, b"name").unwrap_or(b""),
            )
            .into_owned(),
            country: None,
            badges: CountryBadges::default(),
            position: [position[0], position[1]],
            size,
            velocity: [0.; 2],
            remainder: [0.; 2],
            grounded: true,
            facing_left: false,
            local: field(b"type")? == b"local",
            invisible: integer(b"invis")? != 0,
            state: [integer(b"mstate")? as u32, integer(b"smstate")? as u32],
            air_jump: false,
            air_jump_run: 0,
            air_jump_record: 0,
            footing: Default::default(),
            trails: Default::default(),
            movement: None,
            clothing: [0; 9],
            clothing_received: false,
            skin: 0xe6e6e6ff,
            pose: crate::avatar_animation::PlayerAnimation::default(),
            frozen: false,
            freeze_state: 0,
            dead: false,
            death_view: [0.; 2],
            icon_state: 0,
            hurt_flash: 0.,
            hurt_control: false,
            jump_dropped: false,
            charge_jump: false,
            drop_jump: false,
            drop_jump_ready: false,
            drop_jump_falling: false,
            punch_power: PunchPower::default(),
            wall_hang: false,
            race_start: None,
            extra: AvatarExtra {
                battle: crate::battle::Member::spawned(|key| {
                    crate::network::wire::field(bytes, key)?;
                    integer(key).ok()
                }),
                ..Default::default()
            },
            double_tap_dash: false,
            dash: DoubleTap::default(),
            down_key: false,
            clock_ms: 0,
            keys_held: [false; 2],
            key_pressed_at: [0; 2],
            key_released: [false; 2],
            jump_charge: 0.,
            slingshot: None,
            jelly: 0.,
            shown_fall: 0.,
            belt_time: 0.,
            ghost_block: None,
            ghost_block_at: Duration::ZERO,
            last_center: None,
            springs: Vec::new(),
            ouch: None,
            pending_sounds: Default::default(),
            in_water: false,
            splash_quiet: 0.,
            splash: None,
            contact_death: None,
            npc_death: false,
            pet: Default::default(),
            wardrobe: Default::default(),
            piano: Default::default(),
            layer: None,
            notes: Vec::new(),
            effects: Default::default(),
            gear: Default::default(),
            states: Default::default(),
            v2: Default::default(),
            emitters: Default::default(),
            clothing_punches: Default::default(),
            punches: Default::default(),
            hand_emitters: Default::default(),
            body: Default::default(),
            styles: Default::default(),
            hanging: Default::default(),
            fall: Default::default(),
            forms: Default::default(),
            deaths: Default::default(),
            shades: Default::default(),
            launch: Default::default(),
            flashes: Default::default(),
            area: Default::default(),
            custom: Default::default(),
            jump_wings: 0,
            jump_held: false,
            bumped: false,
            pending_flags: 0,
            controls: Default::default(),
            bonus_jumps: 0,
            hand_tile: [-1; 2],
            hand_item: 0,
            remote: None,
            remote_arrival: Duration::ZERO,
            on_screen: true,
            next_send: Duration::ZERO,
            previous_packet: Vec::new(),
            server_position: None,
            placements: 0,
            rehearsal: None,
            script: None,
            force_send: true,
            idle_repeated: false,
            idle_next: Duration::ZERO,
            idle_force: false,
            last_real_send: Duration::ZERO,
            last_packet_reliable: true,
        };
        if let Some(code) = crate::network::wire::field(bytes, b"country") {
            player.set_country(code);
        }
        Ok(player)
    }
    pub fn correct(&mut self, position: [f32; 2]) -> Result<(), String> {
        if position
            .iter()
            .any(|v| !v.is_finite() || v.abs() > 1_000_000.)
        {
            return Err("invalid correction position".into());
        }
        self.position = position;
        self.velocity = [0.; 2];
        // Rewrite policy: a correction supersedes our pending presentation sample.
        // Otherwise the next frame would interpolate back to the pre-correction position.
        self.remote = None;
        self.hurt_control = false;
        if !self.dead {
            self.pose.state = crate::avatar_animation::AnimationState::Air;
        }
        self.force_send = true;
        // 5.43 OnSetPos 140b7e130 clears m_bOnIce and m_bOnMud.
        self.footing.slick = false;
        self.footing.sticky = false;
        self.trails.floor = Default::default();
        // Native OnSetPos does not visibly clear fractional remainder or held/pending jump.
        Ok(())
    }
    /// Modern capture position-reset marker; physics and callback scheduling
    /// remain the caller's responsibility. Legacy corrections retain their API.
    pub fn correct_for_profile(
        &mut self,
        position: [f32; 2],
        profile: ProtocolVersion,
    ) -> Result<(), String> {
        self.correct(position)?;
        self.placements = self.placements.wrapping_add(1);
        if self.local && profile == ProtocolVersion::Modern562 {
            self.pending_flags |= 4;
            self.server_position = Some(packet_position(position));
        }
        Ok(())
    }
    pub fn sound(&mut self, name: impl Into<std::borrow::Cow<'static, str>>) {
        if self.pending_sounds.len() < 16 && self.rehearsal.is_none() {
            self.pending_sounds.push_back(name.into());
        }
    }
    /// 5.63 `NetAvatar::OnJump` 0x14050e240 picks a sound for every accepted jump,
    /// local or remote (remote jumps arrive as movement bit 0x80, 0x140522b17).
    pub fn jump_sound(&mut self, items: &ItemDatabase, wet: bool) {
        if self.rehearsal.is_some() {
            return;
        }
        let jumper = crate::sound::Jumper {
            shown: &self.clothing,
            worn: &self.clothing,
            state: self.state[0],
            invisible: self.invisible,
            wet,
            grounded: self.grounded,
        };
        if let Some(file) = crate::sound::jump(jumper, items) {
            self.sound(file);
        }
        self.emitters.jump();
        self.clothing_punches.items.jump();
        let looks = self.looks();
        self.effects.jumped(&looks, self.motion(), self.feet(), self.size);
        if let Some((kind, at, add)) = crate::small_details::jumped(self) {
            self.gear.put(kind, at, add.angle, add.value, add.value2, add.hit);
        }
    }
    fn motion(&self) -> crate::clothing::effects::Motion {
        crate::clothing::effects::Motion { jump_held: self.jump_held, ..crate::clothing::effects::Motion::of(self) }
    }
    fn feet(&self) -> [f32; 2] {
        [self.position[0] + self.size[0] * 0.5, self.position[1] + self.size[1]]
    }
    fn tile_below<'a>(&self, world: &'a World) -> Option<&'a crate::world::Tile> {
        let at = [self.position[0] + self.size[0] * 0.5, self.position[1] + self.size[1] + 1.];
        world.tiles.get(crate::interaction::index(world, at.map(|v| (v / 32.).floor() as i32)).ok()?)
    }
    /// `m_bUnderwater`.
    pub fn underwater(&self) -> bool {
        self.in_water
    }
    /// `m_IsSurfing`: a board carries the avatar on the water.
    pub fn surfing(&self) -> bool {
        self.footing.surfing()
    }
    /// Other clothes were put on.
    pub fn dressed(&mut self) {
        // The wardrobe is that of the last frame: a file's board counts when it stays in the hand.
        self.footing.dressed(&self.clothing, self.wardrobe.surfboard(5, self.clothing[5]));
    }
    /// Windows 14024b4bc / 1400b7ca4. Measured cases: swim-animation/native-splash.json.
    fn over_water(&self, world: &World) -> bool {
        swimming::center_tile(world, self).is_some_and(|t| t.flags & crate::tile_visuals::WATER != 0)
    }
    fn cross_water(&mut self, wet: bool, dt: f32) {
        let file = [3, 5].into_iter().any(|slot| self.wardrobe.surfboard(slot, self.clothing[slot]));
        self.footing.enter_water(wet, self.grounded, &self.clothing, file, dt);
        self.splash_quiet -= dt;
        if std::mem::replace(&mut self.in_water, wet) == wet {
            return;
        }
        let velocity = self.velocity;
        if velocity[0].hypot(velocity[1]) < 100. {
            return;
        }
        // The spray starts on the side of the new tile that was crossed.
        let axis = usize::from(velocity[1].abs() > velocity[0].abs());
        let mut point = [0, 1].map(|i| ((self.position[i] + self.size[i] * 0.5) / 32.).floor() * 32. + 16.);
        point[axis] -= 16. * velocity[axis].signum();
        // Entering sprays back where the avatar came from, leaving sprays onward.
        let forward = velocity[axis] > 0.;
        let angle = axis as f32 * 90. + if forward == wet { 180. } else { 0. };
        self.splash = Some((point, angle));
        if self.splash_quiet <= 0. {
            self.sound("audio/splash.wav");
        }
        self.splash_quiet = 0.2;
    }
    /// `NetAvatar::OnKilled` 14050ee60. Only the look (`AvatarRenderData::OnKilled` 1403c3840)
    /// leaves an avatar alone that is still dying.
    pub fn killed(&mut self) {
        // 5.43 NetAvatar::OnKilled 140b7b460 calls ResetPunch.
        self.reset_punch();
        if self.local {
            self.pending_flags |= 0x904;
            self.force_send = true;
        } else {
            self.extra.fell = true;
        }
        // It also clears the race timer and spike check, and plays the scream only without
        // an OnWepSfx death-scream override.
        self.race_start = None;
        self.extra.spike_check = 0;
        if self.extra.weapon_sfx[2].is_empty() {
            self.sound("audio/male_scream.wav");
        }
        if self.dead {
            return;
        }
        self.dead = true;
        self.death_view = self.foot_point();
        self.hurt_flash = 0.;
        self.pose.killed();
    }
    /// The death action ends after 2.5 s even without a respawn (`CheckUpdateDead`, 5.43
    /// 140a68d10): the avatar stands there again, and a local one stays frozen. A bought
    /// animation the server does not run keeps the action going until the respawn.
    fn end_death(&mut self) {
        use crate::avatar_styles::{Death, death};
        if !self.dead || self.pose.death_time <= 2.5 {
            return;
        }
        let bought = self.extra.death_anim as i32 > 0 && !self.styles.pve;
        if bought && matches!(death(self, false), Some(Death::Frozen | Death::Gone)) {
            return;
        }
        self.dead = false;
        self.pose.state = crate::avatar_animation::AnimationState::Idle;
    }
    /// 5.43 AvatarRenderData::UpdateDead 140a54900 keeps deathPosition on the avatar; under
    /// MAW weather (9) CheckUpdateDead 140a68d10 eases it toward (width / 2, height / 4) in
    /// pixels at 2 * dt per update.
    fn track_death_view(&mut self, world: &World, dt: f32) {
        self.deaths.maw = crate::world_view::active_weather(world) == 9;
        if self.deaths.maw {
            let t = (dt + dt).min(1.);
            let goal = [world.width as f32 * 32. * 0.5, world.height as f32 * 32. * 0.25];
            for i in 0..2 {
                self.death_view[i] = goal[i] * t + (1. - t) * self.death_view[i];
            }
        } else {
            self.death_view = self.foot_point();
        }
    }
    /// `AvatarRenderData::m_pos`: the middle of the lower edge.
    fn foot_point(&self) -> [f32; 2] {
        [self.position[0] + self.size[0] * 0.5, self.position[1] + self.size[1]]
    }
    /// How far Maw weather has carried the body away (`m_offset`, 5.43 AvatarRenderData.c:17184).
    pub fn death_drift(&self) -> Option<[f32; 2]> {
        let feet = self.foot_point();
        let drift = [self.death_view[0] - feet[0], self.death_view[1] - feet[1]];
        (self.dead && self.deaths.maw && self.pose.death_time <= 2.5 && drift.iter().any(|d| d.abs() > 0.01)).then_some(drift)
    }
    /// 5.43 NetAvatar::GetVisualPosition 140b77a80, the camera target (WorldCamera::OnUpdate
    /// 140ab7140): the death position while the death action runs (it ends after 2.5 s),
    /// otherwise the centre.
    pub fn visual_position(&self) -> [f32; 2] {
        if self.dead && self.pose.death_time <= 2.5 {
            self.death_view
        } else {
            self.center()
        }
    }
    /// `m_bDoubleJumpActive`.
    pub fn double_jumps(&self) -> bool {
        self.jump_wings & 0x400_0000 != 0
    }
    /// `m_jumpsSinceLastGround`.
    pub fn jumps(&self) -> u8 {
        self.air_jump_run
    }
    #[cfg(test)]
    pub fn set_jumps(&mut self, jumps: u8) {
        self.air_jump_run = jumps;
    }
    /// 5.43 NetAvatar::CanPlayAudioAgain 140b71620: one 150 ms gate per avatar, shared by
    /// springs (OnTrampoline) and paint sounds; the tick must pass it strictly.
    pub fn can_play_audio_again(&mut self, now_ms: u64) -> bool {
        if self.extra.audio_timer < now_ms {
            self.extra.audio_timer = now_ms + 150;
            true
        } else {
            false
        }
    }
    /// `AddNetworkFlag`: flags of the next movement packet, which goes out at once.
    pub(crate) fn report(&mut self, flags: u32) {
        self.pending_flags |= flags;
        self.force_send = true;
    }
    #[cfg(test)]
    pub(crate) fn take_reported(&mut self) -> u32 {
        std::mem::take(&mut self.pending_flags)
    }
    pub fn respawned(&mut self) {
        self.dead = false;
        self.extra.just_respawned = true;
        self.extra.respawns = self.extra.respawns.wrapping_add(1);
        self.emitters.respawn();
        self.air_jump = false;
        self.pose.respawned();
        self.hurt_flash = 0.;
        self.hurt_control = false;
        if self.local {
            self.pending_flags |= 0x2800;
            self.force_send = true;
        }
    }
    /// OnTouchedDeadly (5.63 1405134f0): freeze 2, OnKilled, and the caller sends
    /// `action|respawn_spike` with this tile. Only the first touch counts until respawn.
    /// 5.43 OnTouchedDeadly 140b7f690 (5.63 1405134f0): only the freeze state gates it, so a
    /// server-killed avatar that is not frozen still asks to respawn. The airlock (6398) death
    /// animation and Tile::DeathByMe statistics are not modelled.
    pub(crate) fn touched_deadly(&mut self, at: [i32; 2]) {
        if self.freeze_state != 0 {
            return;
        }
        self.set_freeze_state(2);
        self.killed();
        self.contact_death = Some(at);
    }
    /// OnTouchedDeadly with no tile, from an NPC.
    pub(crate) fn killed_by_npc(&mut self) {
        if self.freeze_state != 0 {
            return;
        }
        self.set_freeze_state(2);
        self.killed();
        self.npc_death = true;
    }
    /// OnGrowgaBump (5.43 140b7a640, 5.63 14050dd50): hurt, and thrown away from `from` with the
    /// bumper power on top of the current speed.
    pub(crate) fn growga_bump(&mut self, from: [f32; 2]) {
        if !self.local || self.bumped || self.state[0] & 1 != 0 {
            return;
        }
        self.hurt_visual(Hurt::Ouch);
        let center = self.center();
        let away = (center[1] - from[1]).atan2(center[0] - from[0]);
        let power = self.controls.tuning.bumper_speed;
        self.velocity[0] += away.cos() * power;
        self.velocity[1] += away.sin() * power;
        self.grounded = false;
        self.pending_flags |= 0x20000;
        self.footing.slick = true;
        self.jump_dropped = true;
        self.bumped = true;
    }
    pub fn set_freeze_state(&mut self, value: u8) {
        let old = self.freeze_state;
        self.freeze_state = value;
        self.frozen = value != 0;
        if old == 2 && value == 0 {
            self.respawned();
        }
    }
    fn hurt_visual(&mut self, hurt: Hurt) {
        if self.dead {
            return;
        }
        self.hurt_flash = 0.4;
        // OnDamage (5.43 140a2dc60) also starts the ouch pose (action 7).
        self.pose.damaged(hurt == Hurt::Fire);
        if hurt == Hurt::Fire {
            self.sound("audio/burn.wav");
        } else {
            self.sound("audio/ouch.wav");
            self.ouch = Some(self.center());
        }
    }
    pub fn center_point(&self) -> [f32; 2] {
        self.center()
    }
    /// The skin tint while painted: AvatarRenderer::CalcColors 140a6d3a0 uses paintedColor
    /// when state flag 0x2000000 (charFlags2 bit 25) is set, until paintRemovalTick passes.
    pub fn paint_tint(&self) -> Option<u32> {
        (self.state[1] & 0x200_0000 != 0
            && self.extra.painted_color != 0
            && self.pose.clock <= self.extra.paint_removal)
            .then_some(self.extra.painted_color)
    }
    pub(crate) fn center(&self) -> [f32; 2] {
        [0, 1].map(|i| self.position[i] + self.size[i] * 0.5)
    }
    /// Windows 140255f80: every tile the predicted rectangle overlaps reacts in turn,
    /// column by column, until one of them replaces the velocity.
    fn touch_tiles(
        &mut self,
        world: &World,
        items: &ItemDatabase,
        offset: [f32; 2],
        vertical: bool,
    ) -> Result<(), String> {
        if self.state[0] & (1 | 1 << 11) != 0 || self.frozen || self.controls.noclip {
            return Ok(());
        }
        let pos = [self.position[0] + offset[0], self.position[1] + offset[1]];
        let first = pos.map(|v| ((v / 32.).floor() as i32).max(0));
        let end = [0, 1].map(|i| {
            (((pos[i] + self.size[i]) / 32.).ceil() as i32).min([world.width, world.height][i] as i32)
        });
        for x in first[0]..end[0] {
            for y in first[1]..end[1] {
                let tile = &world.tiles[y as usize * world.width as usize + x as usize];
                if (tile.foreground != 0 || tile.flags & crate::tile_visuals::FIRE != 0)
                    && !self.touch_tile(world, items, [x, y], vertical)?
                {
                    return Ok(());
                }
            }
        }
        Ok(())
    }
    /// Windows 140243f2c / 1402442fc, 5.62 140b01f10 / 140b02460 and 5.63 140512ac0 /
    /// 140513010 (OnTileTouchedHorizontally / Vertically, unchanged). Returns false when the
    /// tile ends this axis. See docs/research/hazards-research/knockback-tiles.md.
    fn touch_tile(
        &mut self,
        world: &World,
        items: &ItemDatabase,
        at: [i32; 2],
        vertical: bool,
    ) -> Result<bool, String> {
        let index = at[1] as usize * world.width as usize + at[0] as usize;
        let tile = &world.tiles[index];
        let item = items
            .records
            .get(tile.foreground as usize)
            .ok_or("contact item missing metadata")?;
        let active = tile.flags & 0x40 != 0;
        let trap = item.extension_v9.is_some_and(|words| words[0] & 0x8000 != 0);
        let contact = self.controls.contact;
        let tuning = self.controls.tuning;
        if (item.action == 6 || active && (item.action == 45 || trap))
            && self.state[0] & (1 << 10) == 0
            && contact.lethal
        {
            self.touched_deadly(at);
            return Ok(true);
        }
        let hurt = if item.action == 16 || tile.flags & crate::tile_visuals::FIRE != 0 {
            Some(Hurt::Fire)
        } else if item.action == 136 {
            Some(Hurt::Acid)
        } else if item.action == 25 || active && matches!(item.action, 70 | 126) {
            Some(Hurt::Ouch)
        } else {
            None
        };
        if let Some(hurt) = hurt.filter(|_| self.state[0] & (1 << 9) == 0) {
            match contact.hurt {
                controls::HurtResponse::Apply => {
                    self.knock_back(hurt, vertical);
                    return Ok(false);
                }
                // No knockback: report the hurt once per flash and treat the tile as a block.
                controls::HurtResponse::Absorb => {
                    if self.hurt_flash <= 0. && !self.dead {
                        self.hurt_visual(hurt);
                        self.pending_flags |= hurt as u32;
                        self.force_send = true;
                    }
                }
                controls::HurtResponse::Ignore => {}
            }
        }
        let gravity = self.movement.map_or(1000., |m| m.gravity);
        if item.action == 24 && contact.bumpers {
            let center = self.center();
            let away = (center[1] - (at[1] as f32 * 32. + 16.)).atan2(center[0] - (at[0] as f32 * 32. + 16.));
            let speed = tuning.bumper_speed;
            self.velocity = [away.cos() * speed, away.sin() * speed];
            self.bounced(at, item);
            self.pending_flags |= 0x20000;
            self.footing.slick = true;
            self.jump_dropped = true;
            return Ok(false);
        }
        if vertical {
            let spring = (matches!(item.action, 7 | 108) || active && tile.foreground == STEAM_LAUNCHER)
                && contact.springs;
            if !spring
                || gravity <= 0.
                || self.velocity[1] < 0.
                || self.position[1] + self.size[1] > at[1] as f32 * 32.
            {
                return Ok(true);
            }
            let spring_speed = tuning.spring_speed;
            self.velocity[1] = -spring_speed;
            if item.action == 108 {
                // The bounce grows with the square of the last displayed fall speed.
                self.jelly = (self.shown_fall / 400.).powi(2);
                self.velocity[1] = (self.jelly * 1.5 * -spring_speed).min(-531.25 * spring_speed / 800.);
            }
            self.bounced(at, item);
            return Ok(false);
        }
        // 14028e780 without one-way tiles; those only act in the sweep.
        if collides_ignoring_one_way(world, index, item.collision_type, self.user_id)? {
            self.velocity[0] *= if self.hurt_control {
                -0.01
            } else if self.footing.slick {
                -0.7
            } else {
                0.
            };
            // A climber holds on while falling past a wall, and may jump from there.
            // The Adventure Rope Piton takes the held rope instead of climbing gear (5.63 140512f94).
            let climbing = swimming::center_tile(world, self).is_some_and(|t| match t.foreground {
                4700 => self.local && world.adventure.has_item(world, 1694),
                id => {
                    items.records.get(id as usize).is_some_and(|i| i.action == 145)
                        && swimming::climbs(items, &self.clothing, self.state[1])
                }
            });
            if climbing && !self.grounded && self.velocity[1] >= 0. {
                // 5.43 OnTileTouchedHorizontally 140b7ed10: OnWallHang.
                self.velocity = [0.; 2];
                self.grounded = true;
                self.wall_hang = true;
                crate::state_looks::on_wall_hang(self);
                // 5.63 140512fb3 also clears the jump count (+0xd0).
                self.air_jump_run = 0;
            }
        }
        Ok(true)
    }
    /// 5.62 140b06b40: the tile that carries the avatar acts before the landing is applied.
    fn stand_on(&mut self, world: &World, items: &ItemDatabase, index: usize, dt: f32) -> Result<(), String> {
        let tile = &world.tiles[index];
        let item = items.records.get(tile.foreground as usize);
        let action = item.map_or(0, |i| i.action);
        // 5.63 ProcessFloor 1405176f0: a jump-through platform drops the fraction of y.
        if item.is_some_and(|i| i.collision_type == 2) && self.state[0] & 1 == 0 {
            self.position[1] = self.position[1].floor();
        }
        // 5.63 140517ca3: standing on lava, a pointy tile, acid or fire drops a punch charge,
        // even when the avatar is immune to it.
        if matches!(action, 16 | 25 | 136) || tile.flags & crate::tile_visuals::FIRE != 0 {
            self.reset_punch();
        }
        if action == 135 {
            self.ghost_block = Some([index as i32 % world.width as i32, index as i32 / world.width as i32]);
        }
        if action == 144 && !self.controls.surfaces.ignore_conveyors {
            let push = swimming::belt_step(tile, &mut self.belt_time, dt);
            let side = [push.signum() as f32, 0.];
            for _ in 0..push.abs() {
                // Native pushes without looking. An avatar inside a solid tile cannot move
                // at all, so the belt stops at walls and at the edge of the world here.
                let x = self.position[0] + side[0];
                if x < 0.
                    || x + self.size[0] > world.width as f32 * 32.
                    || blocked(world, items, self.position, self.size, side, CollisionQuery::Sweep(0), self.user_id)?
                {
                    break;
                }
                self.position[0] = x;
            }
        }
        self.footing.land(tile, items, &self.clothing);
        self.trails.floor = crate::clothing::trails::Floor::of(tile, items);
        let surfaces = self.controls.surfaces;
        self.footing.slick &= !surfaces.ignore_slippery;
        self.footing.sticky &= !surfaces.ignore_sticky;
        Ok(())
    }
    /// Windows 1402447dc (side) and 14024465c (above or below).
    fn knock_back(&mut self, hurt: Hurt, vertical: bool) {
        let tuning = self.controls.tuning;
        if vertical {
            self.velocity[1] = if self.movement.is_some_and(|m| m.gravity <= 0.) {
                -50.
            } else if self.velocity[1] < 0. {
                -self.velocity[1]
            } else {
                -tuning.knockback_lift
            };
            self.grounded = false;
            // 5.63 HandleTileDamageVertically 14050b100 clears +0xe0 (on solid).
            self.wall_hang = false;
            if self.velocity[0] == 0. {
                self.velocity[0] = if self.facing_left { -1. } else { 1. };
            }
        } else {
            self.velocity[0] = -self.velocity[0];
        }
        if vertical || !self.hurt_control {
            let side = if self.velocity[0] < 0. { -1. } else { 1. };
            self.velocity[0] = side * self.velocity[0].abs().max(tuning.knockback_speed);
        }
        self.hurt_control |= vertical;
        // 5.43 HandleTileDamageHorizontally/Vertically (140b77c10, 140b77d30) call ResetPunch.
        self.reset_punch();
        self.hurt_visual(hurt);
        self.pending_flags |= hurt as u32;
        self.force_send = true;
    }
    /// Windows 1402504f0: the shared bounce of bumpers and springs.
    fn bounced(&mut self, at: [i32; 2], item: &crate::items::ItemInfo) {
        self.grounded = false;
        self.springs.push((at, item.id));
        if matches!(item.action, 7 | 24 | 108) {
            self.pending_flags |= 0x8000;
            self.hand_item = item.id as u16;
            self.hand_tile = at;
            self.force_send = true;
        }
    }
    pub fn receive(&mut self, packet: Movement, now: Duration) {
        if self.local {
            return;
        } // Ordinary subtype0 does not correct a local actor without a receiver.
        self.effects.set_active(packet.flags);
        self.jump_wings = packet.flags & 0x400_0000;
        if packet.flags & 0x100 != 0 {
            self.killed();
        }
        if packet.flags & 0x2000 != 0 {
            self.respawned();
        } else if packet.flags & 0x100 == 0 && packet.flags & 0x280 != 0 && self.dead {
            // 5.43 OnGotPacketThatWasntDeath: a punch or a jump shows that it lives again.
            self.respawned();
        }
        for hurt in [Hurt::Fire, Hurt::Ouch, Hurt::Acid] {
            if packet.flags & hurt as u32 != 0 {
                self.hurt_visual(hurt);
            }
        }
        // 5.63 SetVisualState 0x140522c4d: another player's pickup.
        if packet.flags & 0x4000 != 0 {
            self.sound("audio/object_collect.wav");
        }
        if packet.flags & 0x8000 != 0 && self.springs.len() < 16 {
            self.springs.push((packet.tile, packet.item));
        }
        // 5.63 OnNetPacket 0x1404f1f90 takes the previous state from GetVisualState
        // 0x14050aea0, which rounds the position to whole pixels.
        let start = Movement {
            position: self.position.map(|v| (v + 0.5).floor()),
            velocity: self.velocity,
            ..packet
        };
        self.remote_arrival = now;
        if packet.flags & (4 | 0x100) != 0 {
            self.position = packet.position;
        }
        self.remote = Some((
            if packet.flags & 4 != 0 { packet } else { start },
            packet,
            now,
        ));
    }
    /// One frame in a dungeon, where `dungeon.rs` moves the avatar in place of [`Player::step`]
    /// (5.63 `OnUpdateDungeon` 140562b30, `SetVisualState` 140522e20): only the looks advance.
    pub(crate) fn step_dungeon(&mut self, moved: DungeonMove, dt: f32, now: Duration) {
        self.hurt_flash = (self.hurt_flash - dt.max(0.)).max(0.);
        self.pose.clock = now.as_millis() as u64;
        self.remote = None;
        self.position = moved.position;
        self.velocity = moved.velocity;
        self.grounded = moved.grounded;
        self.facing_left = moved.left;
        self.jump_held = moved.jump;
        // Bits 18, 19 and 26: hand item, back item and double jump.
        self.effects.set_active(moved.flags);
        self.jump_wings = moved.flags & 0x400_0000;
        self.animate(moved.grounded, dt.max(0.));
    }
    /// Highest running speed and gravity from the server's character state.
    pub(crate) fn pace(&self) -> [f32; 2] {
        self.movement.map_or([250., 1000.], |m| [m.speed_limit, m.gravity])
    }
    pub(crate) fn burned(&mut self) {
        self.hurt_visual(Hurt::Fire);
    }
    pub fn step(
        &mut self,
        input: Input,
        world: &World,
        items: &ItemDatabase,
        dt: f32,
        now: Duration,
    ) -> Result<(), String> {
        if let Some(script) = self.script.take().filter(|_| self.local && !self.dead) {
            for input in script.inputs {
                self.step(input, world, items, script.dt, now)?;
            }
            return Ok(());
        }
        self.hurt_flash = (self.hurt_flash - dt.max(0.)).max(0.);
        self.pose.clock = now.as_millis() as u64;
        if self.dead {
            self.track_death_view(world, dt.max(0.));
        }
        self.bumped = false;
        self.update_punch_power(dt);
        self.trails.shod(self.looks()[3], items);
        let wet;
        if !self.local {
            if let Some((start, end, at)) = self.remote {
                // 5.63 AvatarPacketReceiver::OnUpdate 0x1404f2220 and 0x1404f1c80: lerp
                // the position over 200 ms; past 100 px or t > 1.2 the previous state
                // becomes the packet. Flag 4 already did that in OnNetPacket.
                let alpha = now.saturating_sub(at).as_secs_f32() / 0.2;
                let distance = (end.position[0] - start.position[0])
                    .hypot(end.position[1] - start.position[1]);
                let target = if distance > 100. || alpha > 1.2 || end.flags & 4 != 0 {
                    self.remote = Some((end, end, now));
                    end.position
                } else {
                    [0, 1].map(|axis| {
                        start.position[axis] - (start.position[axis] - end.position[axis]) * alpha
                    })
                };
                // Once the previous state equals the packet, the avatar is placed there.
                if self.remote.is_some_and(|(s, e, _)| s.position == e.position) {
                    self.position = end.position;
                }
                // SetVisualState 0x140522900 takes the packet's velocity only while the
                // packet is less than 1000 ms old.
                if now.saturating_sub(self.remote_arrival) < Duration::from_secs(1) {
                    self.velocity = end.velocity;
                    crate::state_looks::show_remote_hang(self, end.flags);
                }
                // ProcessTileWeAreOverLocalOrNot looks for water before the avatar moves.
                wet = self.over_water(world);
                self.cross_water(wet, dt);
                // 0x140516196: on screen, the avatar follows through the pixel mover
                // (ghosts move freely); off screen it jumps by the offset.
                let offset = [target[0] - self.position[0], target[1] - self.position[1]];
                if self.on_screen && self.state[0] & 1 == 0 {
                    self.remainder = [0.; 2];
                    self.sweep(world, items, offset)?;
                } else {
                    self.position[0] += offset[0];
                    self.position[1] += offset[1];
                }
                self.grounded = end.flags & 0x20 != 0;
                if self.grounded
                    && let Some(tile) = self.tile_below(world)
                {
                    self.trails.floor = crate::clothing::trails::Floor::of(tile, items);
                }
                self.footing.slick = end.flags & 0x20000 != 0;
                // Dances turn the avatar between packets.
                if self.pose.facing.is_none() {
                    self.facing_left = end.flags & 0x10 != 0;
                }
            } else {
                wet = self.over_water(world);
                self.cross_water(wet, dt);
            }
        } else {
            // 5.63 NetAvatar::OnUpdate 140514940 gates on the freeze state (+0x140): state 1
            // stops everything; state 2 (dead, or frozen with gravity) keeps ProcessFloor
            // (14051520c), gravity and drag (NetControllerLocal::OnUpdate 140531c5f) and the
            // move (140515e8a) running, while input, contact and jumps need state 0
            // (140515738, 140531b0a). Being dead is not asked: the server or the deadly tile
            // sets the state.
            let freeze = if self.controls.surfaces.ignore_freeze && !self.dead {
                0
            } else {
                self.freeze_state
            };
            if freeze == 1 {
                let wet = swimming::center_tile(world, self).is_some_and(|t| t.flags & crate::tile_visuals::WATER != 0);
                self.cross_water(wet, dt);
                self.animate(self.grounded && self.velocity[1] >= 0., dt);
                return Ok(());
            }
            let controls = self.controls;
            let tuning = controls.tuning;
            if let Some(speed) = controls.fly.filter(|_| freeze == 0) {
                return self.fly(input, world, items, dt, speed);
            }
            // The caller passes the native frame delta: whole milliseconds from `GameTimer`
            // (5.63 GameTimer::Update 140838460, at most 100 ms). Native runs one physics
            // pass per frame with dt = GetDeltaTick / 1000 (5.63 140514a1c, gravity
            // 140530a27); `step_seconds` above zero is a client tuning that splits it.
            let dt = if dt.is_finite() {
                dt.clamp(0., 0.1)
            } else {
                0.
            };
            let params = self.movement.unwrap_or(MovementParameters {
                acceleration: 1200.,
                speed_limit: 250.,
                swim_limit: 125.,
                gravity: 1000.,
            });
            let params = MovementParameters {
                acceleration: params.acceleration * tuning.acceleration_scale,
                speed_limit: params.speed_limit * tuning.speed_scale,
                swim_limit: params.swim_limit * tuning.swim_speed_scale,
                gravity: params.gravity * tuning.gravity_scale,
            };
            // Only the targeted character-state packet can authorize this path.
            let phase = self.movement.is_some() && self.state[0] & 1 != 0;
            // Noclip passes walls the same way, without the ghost's speed and jump rules.
            let free = phase || controls.noclip;
            // Input, contact, jumps and the dash (5.63 140515738, 140531b0a).
            let active = freeze == 0 && self.state[0] & (1 << 11) == 0;
            let steps = if tuning.step_seconds > 0. {
                (dt / tuning.step_seconds).ceil().max(1.) as usize
            } else {
                1
            };
            let dt = dt / steps as f32;
            self.jump_held = input.jump;
            let known = self.rehearsal;
            let jammed = known.map_or_else(|| crate::jammers::antigravity_on(world), |k| k.antigravity);
            let mars = crate::world_view::active_weather(world) == 7;
            // Face 4260 or feet 9420 keep the avatar running (5.63 1405319f0, 5.43
            // NetControllerLocal.c:190-215).
            let autorun = self.clothing[4] == AUTORUN_FACE || self.clothing[3] == AUTORUN_FEET;
            for step in 0..steps {
                // GetTick: the game clock advances by the frame delta (GameTimer +0x14).
                self.clock_ms += (dt * 1000.).round() as u64;
                let pressed = input.jump_pressed && step == 0;
                self.jump_dropped &= input.jump && !pressed;
                // A direction key held 16 s is released until it is pressed again (5.63
                // 140531b4e, AntiFarmTimer::OnUse stamps the press).
                let raw = [input.left, input.right];
                for side in 0..2 {
                    if raw[side] && !self.keys_held[side] {
                        self.key_pressed_at[side] = self.clock_ms;
                        self.key_released[side] = false;
                    }
                    self.key_released[side] &= raw[side];
                    self.keys_held[side] = raw[side];
                }
                let keys = [0, 1].map(|side| raw[side] && !self.key_released[side]);
                let input = Input {
                    jump: input.jump && !self.jump_dropped,
                    jump_pressed: pressed,
                    left: keys[0],
                    right: keys[1],
                };
                self.shown_fall = self.velocity[1];
                let center = swimming::center_tile(world, self);
                let wet = center.is_some_and(|t| t.flags & crate::tile_visuals::WATER != 0)
                    && !controls.surfaces.ignore_water;
                let reduced = wet || center.is_some_and(|t| t.foreground == 0x1f10);
                let floaty = jammed || center.is_some_and(|t| t.foreground == 0x1a5c);
                let foreground = center.map_or(0, |t| t.foreground);
                crate::clothing::area_items::fall_over(self, foreground, wet);
                self.cross_water(wet, dt);
                // ProcessFloor (5.63 1405176f0, 5.43 140b83960).
                let mut ledge = false;
                let mut skip_floor = false;
                if phase {
                    // A ghost is kept above the bottom of the map; holding down (+0x1a8) skips
                    // the floor (5.63 ProcessFloor 14051772c-1405177b3, 5.43 :13586-13603).
                    let lowest = world.height as f32 * 32. - self.size[1];
                    if self.position[1] > lowest {
                        self.position[1] = lowest;
                    }
                    skip_floor = self.down_key;
                }
                if !skip_floor {
                    if self.velocity[1] < 0. {
                        self.grounded = false;
                    } else {
                        match floor_tile(world, items, self.position, self.size, self.user_id)? {
                            None => {
                                // The coyote frame is granted only here, when the probe misses
                                // (5.43 :13619; 5.43 only, unverified in 5.63).
                                ledge = self.grounded;
                                self.grounded = false;
                            }
                            Some((index, through)) => {
                                let top = (index / world.width as usize) as f32 * 32.;
                                if through && self.size[1].trunc() + self.position[1].trunc() != top {
                                    self.grounded = false;
                                } else {
                                    if through && !phase {
                                        self.position[1] = self.position[1].floor();
                                    }
                                    self.grounded = true;
                                    self.wall_hang = false;
                                    self.stand_on(world, items, index, dt)?;
                                }
                            }
                        }
                    }
                }
                let speed_limit = swimming::speed_limit(
                    if wet && !phase { params.swim_limit } else { params.speed_limit },
                    phase,
                    self.footing.sticky,
                    center,
                );
                if self.grounded {
                    // The landing pass (5.63 140517dc0) ends a launch, not the fall before it.
                    if self.velocity[1] >= 0. {
                        self.slingshot = None;
                    }
                    // 5.63 140517dc7 (5.43 ProcessFloor :13781): landing keeps the most jumps
                    // since a landing (+0xdc) and clears the count (+0xd0).
                    self.air_jump_record = self.air_jump_record.max(self.air_jump_run);
                    self.air_jump_run = 0;
                    self.air_jump = self.state[0] & 2 != 0;
                    // 5.63 1405176f0 grants the drop jump on every landing; the gravity
                    // step 140530170 ends the fast fall once the avatar stands again.
                    self.drop_jump_ready |= self.drop_jump;
                    self.drop_jump_falling = false;
                    self.bonus_jumps = controls.air_jumps;
                    self.hurt_control = false;
                    if self.velocity[1] > 0. {
                        self.velocity[1] = 0.;
                    }
                }
                // 5.63 140530170 returns early on the ground only for positive gravity; zero or
                // negative gravity still runs the water scaling and integration below.
                if !self.grounded || params.gravity <= 0. {
                    // 5.63 140530170: zero or negative gravity skips the release, hurt, jelly,
                    // glide, Mars and antigravity terms and goes straight to the water step.
                    let positive = params.gravity > 0.;
                    // Windows 1402418a4: antigravity replaces, rather than stacks with, Mars.
                    // Both scale the early-release and hurt terms too (parity-2994 traces).
                    let low_gravity = if !positive {
                        1.
                    } else if floaty {
                        tuning.antigravity_scale
                    } else if mars {
                        tuning.mars_scale
                    } else {
                        1.
                    };
                    let vertical_scale = if reduced { tuning.water_scale } else { 1.0 };
                    // 5.63 checks the Leaf Propeller hat (0x352a) without the state bit 16 gate.
                    let gliding = positive && !wet && self.velocity[1] > 0. && input.jump;
                    let glide = if gliding
                        && (self.clothing[0] == swimming::LEAF_PROPELLER
                            || self.state[0] & (1 << 16) == 0
                                && (self.state[1] & (1 << 18) != 0 || swimming::glides(&self.clothing)))
                    {
                        tuning.glide_scale
                    } else {
                        1.
                    };
                    // 5.63 140530170 tells others which glider opened: 0x40000 for the hand
                    // group, 0x80000 for back, hat and the rest (14053040d .. 140530781).
                    let glider = if gliding {
                        swimming::glide_flags(&self.clothing, self.state[0] & (1 << 16) != 0)
                    } else {
                        0
                    };
                    self.pending_flags |= glider;
                    if self.local {
                        self.effects.set_active(glider | self.jump_wings);
                    }
                    let mut gravity = if positive {
                        if self.velocity[1] >= 0. {
                            self.jelly = 0.;
                        }
                        let g = (params.gravity
                            // 5.63 140530170: charged jumps fire on release, so charge mode
                            // (avatar+0x1b1) is exempt from the early-release term.
                            + if self.velocity[1] < 0. && !input.jump && !self.charge_jump {
                                tuning.release_gravity
                            } else if self.hurt_control {
                                tuning.hurt_gravity
                            } else {
                                0.
                            })
                            * (1. - self.jelly)
                            * glide
                            * low_gravity
                            * vertical_scale;
                        self.jelly *= 0.5625;
                        g
                    } else {
                        params.gravity * vertical_scale
                    };
                    let mut fall_limit = tuning.fall_limit * vertical_scale;
                    if wet && self.footing.floating() {
                        (gravity, fall_limit) = (0., 0.);
                    }
                    if wet && swimming::buoyant(&self.clothing) {
                        // Sinking is braked to 40 and pushed up; otherwise drift upwards.
                        gravity = if self.velocity[1] > 0. { -320. } else { -12. };
                        self.velocity[1] = self.velocity[1].min(40.);
                    }
                    // 5.63 140530a2c: a spent drop jump multiplies the final gravity by 15.
                    // The fall limit is unchanged.
                    if self.drop_jump_falling {
                        gravity *= 15.;
                    }
                    self.velocity[1] = (self.velocity[1] + gravity * dt).min(fall_limit);
                    if gravity < 0. {
                        self.velocity[1] = self.velocity[1].max(-fall_limit);
                    }
                }
                let mut acceleration = 0.;
                if active {
                    let reverse = if self.state[1] & (1 << 11) != 0
                        && !controls.surfaces.ignore_reversed_controls
                    {
                        -1.
                    } else {
                        1.
                    };
                    let mut held = keys;
                    if autorun {
                        if held[0] {
                            self.facing_left = true;
                        } else if held[1] {
                            self.facing_left = false;
                        }
                        held[usize::from(!self.facing_left)] = true;
                    }
                    for (side, sign) in [(0, -1.), (1, 1.)] {
                        if !held[side] {
                            continue;
                        }
                        if (self.clock_ms.saturating_sub(self.key_pressed_at[side])) / 1000 > 15 && !autorun {
                            self.key_released[side] = true;
                            continue;
                        }
                        acceleration += sign * params.acceleration * reverse;
                        self.facing_left = sign * reverse < 0.;
                    }
                }
                if self.hurt_control {
                    acceleration *= 0.15;
                }
                if self.footing.slick && self.velocity[1] <= 0. {
                    acceleration *= 0.15;
                }
                // 5.63 140516e23: steering along the launch raises the limit by 1.5.
                let speed_limit = match self.slingshot {
                    Some(direction) if acceleration * direction > 0. => speed_limit * SLINGSHOT_SCALE,
                    _ => speed_limit,
                };
                if acceleration > 0. && self.velocity[0] < speed_limit {
                    self.velocity[0] = (self.velocity[0] + acceleration * dt).min(speed_limit);
                } else if acceleration < 0. && self.velocity[0] > -speed_limit {
                    self.velocity[0] = (self.velocity[0] + acceleration * dt).max(-speed_limit);
                } else {
                    acceleration = 0.;
                }
                if acceleration == 0. && !self.hurt_control && !self.footing.slick {
                    // Windows 140240ecc uses the default 1200 here, not the player's own rate.
                    self.velocity[0] = approach(self.velocity[0], tuning.friction * dt);
                }
                if !controls.surfaces.ignore_conveyors {
                    self.velocity[0] = swimming::conveyor(self.velocity[0], speed_limit, center, items);
                }
                // Gravity Well pull (5.63 140515645 / 140530ea0), skipped over a main door or
                // checkpoint. It adds to the displacement, not to the velocity.
                let mut pull = [0.; 2];
                let over_door = center
                    .and_then(|t| items.records.get(t.foreground as usize))
                    .is_some_and(|i| matches!(i.action, 13 | 27));
                if !over_door && known.is_none_or(|k| k.wells) {
                    let (force, near) = gravity_well_pull(world, items, self.center(), self.velocity[1]);
                    pull = force;
                    if near {
                        if self.velocity[1] > 0. && pull[1] < 0. {
                            pull[1] = -self.velocity[1];
                        }
                        pull[0] = 0.;
                    }
                }
                let pulled = force_nonzero(pull);
                if active {
                    // Contact changes the velocity before the sweep. An ordinary ceiling does not:
                    // it only blocks the position steps, preserving negative vy.
                    let predicted_x = ((self.velocity[0] + pull[0]) * dt).clamp(-32., 32.);
                    let x_steps = (predicted_x + self.remainder[0] + 0.5).floor();
                    let mut dy = (((self.velocity[1] + pull[1]) * dt).clamp(-32., 1.) + self.remainder[1] + 0.5)
                        .floor();
                    if dy == 0. && self.grounded {
                        dy = 1.;
                    }
                    self.touch_tiles(world, items, [x_steps, 0.], false)?;
                    self.touch_tiles(world, items, [0., dy], true)?;
                }
                if self.dead {
                    self.slingshot = None;
                }
                if active {
                    self.process_jump(
                        input, world, items, &params, center, wet, reduced, floaty, jammed, ledge, phase, dt,
                    )?;
                    // 5.63 140515883: double-tap dash, left then right (+0x1c4, +0x1c5).
                    let enabled = self.double_tap_dash;
                    self.dash.process(enabled, 1, keys[0], dt, self.clock_ms);
                    self.dash.process(enabled, 2, keys[1], dt, self.clock_ms);
                    if let Some(tick) = self.dash.tick {
                        // 140515902: 700 px/s along the current motion for 250 ms, then stop.
                        if self.clock_ms.saturating_sub(tick) < DASH_MS {
                            self.velocity[0] = if self.velocity[0] < 0. { -DASH_SPEED } else { DASH_SPEED };
                            crate::hit_marks::dash(self);
                        } else {
                            self.dash = DoubleTap::default();
                            self.velocity[0] = 0.;
                        }
                    }
                }
                let mut delta = [(self.velocity[0] + pull[0]) * dt, (self.velocity[1] + pull[1]) * dt];
                if phase {
                    // 5.63 NetAvatar::OnUpdate 140515e8a (ghost, state bit 0): x moves freely and
                    // is clamped to [-32, width * 32] only; y moves freely while jump or down is
                    // held (down also leaves the floor), and through the collision sweep
                    // otherwise. The pull does not move a ghost.
                    delta = [self.velocity[0] * dt, self.velocity[1] * dt];
                    let x = self.position[0] + delta[0];
                    self.position[0] = x.min(world.width as f32 * 32.).max(-32.);
                    delta[0] = 0.;
                    if self.down_key {
                        self.grounded = false;
                    }
                    if input.jump || self.down_key {
                        self.position[1] += delta[1];
                        delta[1] = 0.;
                    }
                } else if free {
                    // Client noclip (no native counterpart) keeps the map bounds.
                    for axis in 0..if input.jump { 2 } else { 1 } {
                        let limit = [world.width, world.height][axis] as f32 * 32. - self.size[axis];
                        self.position[axis] = (self.position[axis] + delta[axis]).clamp(0., limit.max(0.));
                        delta[axis] = 0.;
                    }
                }
                let hits = self.sweep_hits(world, items, delta)?;
                // 140516016: rising into a tile while a well pulls upwards stops the fall speed.
                if !phase && pulled && hits[1] && self.velocity[1] > 0. && pull[1] < 0. {
                    self.velocity[1] = 0.;
                }
                self.pose.medium = crate::avatar_animation::Medium {
                    wet,
                    limit: if wet { params.swim_limit } else { params.speed_limit },
                };
                self.animate(self.grounded && self.velocity[1] >= 0., dt);
            }
            return Ok(());
        }
        // AvatarRenderData::maxSpeedX starts at 400 and only ProcessAcceleration, which runs for
        // the local avatar alone, changes it (5.43 140b83024). Seen in 5.63 (parity-563/others).
        self.pose.medium = crate::avatar_animation::Medium { wet, limit: 400. };
        self.animate(self.grounded && self.velocity[1] >= 0., dt);
        Ok(())
    }
    /// ProcessJumpKey (5.63 140517ee0) and OnJump (5.63 14050e240) for the local avatar.
    #[allow(clippy::too_many_arguments)]
    fn process_jump(
        &mut self,
        input: Input,
        world: &World,
        items: &ItemDatabase,
        params: &MovementParameters,
        center: Option<&crate::world::Tile>,
        wet: bool,
        reduced: bool,
        floaty: bool,
        jammed: bool,
        mut ledge: bool,
        phase: bool,
        dt: f32,
    ) -> Result<(), String> {
        let controls = self.controls;
        let tuning = controls.tuning;
        ledge &= !self.jump_dropped;
        // ProcessJumpKey consumes a press once. OnJump clears only an
        // airborne charge, so a normal first jump keeps it available.
        let from_support = self.grounded || ledge;
        // A fresh underwater press is independent of floor and double-jump charges.
        // Android ProcessJumpKey / Windows 14024bcd8. Only real water sends bit 20.
        let stroke = (wet || floaty) && (self.velocity[1] > 0. || self.footing.floating());
        // Extra air jumps from the controls, used only when no native jump applies.
        let bonus =
            !from_support && !self.air_jump && !self.drop_jump_ready && !stroke && self.bonus_jumps > 0;
        // 5.63 ProcessJumpKey: holding jump at rest charges for up to a second.
        if self.charge_jump && input.jump && self.velocity[1] == 0. {
            self.jump_charge = (self.jump_charge + dt).min(1.);
        }
        // A charged jump fires on release; otherwise on the press.
        let trigger = if self.charge_jump {
            !input.jump && self.jump_charge > 0.
        } else {
            input.jump_pressed && input.jump
        };
        // OnJump 14050e240 scales every jump velocity by charge Ã— 1.25.
        let charge_scale = if self.charge_jump { self.jump_charge * 1.25 } else { 1. };
        if trigger {
            self.jump_charge = 0.;
        }
        // ProcessJumpKey 140518016 also accepts an unused drop jump (+0x1b9).
        let drop = self.drop_jump_ready;
        if !(trigger && (from_support || self.air_jump || drop || phase || stroke || bonus)) {
            return Ok(());
        }
        // 14024bec9 grants the extra jump before OnJump consumes an airborne one.
        let reset_block = floaty || center.is_some_and(|t| t.foreground == 0x1f10);
        if reset_block {
            self.air_jump = true;
        }
        // 1402451f4: a ghost's press in mid-air reports a jump without lifting it.
        // Moderators are the exception (avatar+221, +222), which the client does not track.
        let lifts = from_support || self.air_jump || drop || stroke || bonus;
        // OnJump plays its sound and starts the jump pose first (5.63 14050e57a). With
        // negative gravity it stops there: no lift, nothing spent (14050e5aa; 5.43 :8148).
        if lifts {
            self.jump_sound(items, wet);
            self.pose.jumped();
        }
        if lifts && params.gravity >= 0. {
            // 140244ee0 spends the charge on every airborne jump, strokes and ledges included.
            if !self.grounded {
                if bonus {
                    if self.bonus_jumps != controls::UNLIMITED_AIR_JUMPS {
                        self.bonus_jumps -= 1;
                    }
                } else {
                    self.air_jump = false;
                    // OnJump 14050e646: any airborne jump spends the drop jump,
                    // and spending it starts the fast fall.
                    self.drop_jump_falling |= self.drop_jump_ready;
                    self.drop_jump_ready = false;
                    // 14050e65d: the airborne jump shows the wings to others.
                    self.jump_wings = swimming::air_jump_flags(&self.clothing, self.state[0]);
                    self.pending_flags |= self.jump_wings;
                    crate::special_deaths::jumped(self, self.jump_wings);
                }
            }
            self.grounded = false;
            self.wall_hang = false;
            let weak = reduced
                || self.footing.sticky
                || swimming::soft_ground(world, items, self)?;
            let slingshot =
                center.filter(|t| !weak && from_support && t.foreground == SLINGSHOT_BLOCK);
            self.velocity[1] = (if weak { -tuning.weak_jump_speed } else { -tuning.jump_speed }) * charge_scale;
            if let Some(tile) = slingshot {
                // OnJump 14050ebd2: 1.5Ã— up, and 1.5Ã— the speed limit sideways,
                // leftwards when the block is mirrored.
                let direction = if tile.flags & 0x20 != 0 { -1. } else { 1. };
                self.velocity[1] *= SLINGSHOT_SCALE;
                self.velocity[0] = params.speed_limit * direction * SLINGSHOT_SCALE;
                self.slingshot = Some(direction);
            }
            // 14050ed5c (5.43 OnJump :8238-8250): every jump counts (+0xd0); a weak jump,
            // an active Gravity Jammer or standing in tile 6748 resets the count.
            if weak || jammed || center.is_some_and(|t| t.foreground == 0x1a5c) {
                self.air_jump_run = 0;
            } else {
                self.air_jump_run = self.air_jump_run.saturating_add(1);
            }
        }
        if wet {
            self.pending_flags |= 0x100000;
        }
        self.pending_flags |= 0x80;
        // Modern jump pulses join the next ordinary snapshot in the
        // recording. The legacy packet wrapper still sends promptly.
        Ok(())
    }
    /// Free flight: no gravity, the velocity comes from `controls.steer` (or the movement
    /// keys) and the avatar stays where it is without one. Walls still block unless noclip.
    fn fly(&mut self, input: Input, world: &World, items: &ItemDatabase, dt: f32, speed: f32) -> Result<(), String> {
        let dt = if dt.is_finite() { dt.clamp(0., 0.1) } else { 0. };
        let velocity = self.controls.steer.unwrap_or_else(|| {
            let x = (input.right as i32 - input.left as i32) as f32;
            let y = -(input.jump as i32 as f32);
            let length = x.hypot(y).max(1.);
            [x / length * speed, y / length * speed]
        });
        self.velocity = velocity;
        self.grounded = false;
        self.air_jump = false;
        self.jelly = 0.;
        self.hurt_control = false;
        if velocity[0] != 0. {
            self.facing_left = velocity[0] < 0.;
        }
        let wet = swimming::center_tile(world, self).is_some_and(|t| t.flags & crate::tile_visuals::WATER != 0);
        self.cross_water(wet, dt);
        let delta = [velocity[0] * dt, velocity[1] * dt];
        if self.controls.noclip {
            for axis in 0..2 {
                let limit = [world.width, world.height][axis] as f32 * 32. - self.size[axis];
                self.position[axis] = (self.position[axis] + delta[axis]).clamp(0., limit.max(0.));
            }
        } else {
            let step = [delta[0].clamp(-32., 32.), delta[1].clamp(-32., 32.)];
            self.touch_tiles(world, items, [step[0].round(), 0.], false)?;
            self.touch_tiles(world, items, [0., step[1].round()], true)?;
            if !self.dead {
                // Contact may have bounced the avatar; flight keeps its own course.
                self.velocity = velocity;
            }
            self.sweep(world, items, delta)?;
        }
        self.pose.medium = crate::avatar_animation::Medium { wet, limit: self.controls.tuning.speed_scale * 250. };
        self.animate(false, dt);
        Ok(())
    }
    fn animate(&mut self, grounded: bool, dt: f32) {
        if self.rehearsal.is_some() {
            return;
        }
        self.pose.left = self.facing_left;
        let [vx, vy] = if self.dead { [0.; 2] } else { self.velocity };
        if grounded {
            self.jump_wings = 0;
            self.effects.set_active(0);
        }
        self.pose.hand_open = self.effects.hand_active();
        self.pose.sliding = self.footing.slick;
        self.pose.surf = crate::clothing::surfing::Stance::of(self);
        self.pose.mount = crate::clothing::surfing::mounted_arms(self, self.pose.bob[0]);
        self.pose.trots = crate::clothing::mounts::is_horse(self.clothing[3]) && self.clothing[3] != 1012;
        let before = (self.pose.body_frame, self.pose.angles);
        let dance = crate::clothing::area_items::before(self, dt);
        crate::hat_details::before_pose(self);
        self.pose.update(grounded, vx, vy, dt);
        crate::clothing::area_items::after(self, &dance, dt);
        crate::state_looks::after_pose(self, dt);
        self.end_death();
        crate::special_deaths::update(self, self.pose.clock, dt);
        crate::hit_marks::update(self, dt);
        crate::hat_details::update(self, dt);
        let mut flashes = self.flashes;
        flashes.update(self, self.jump_wings & 0x400_0000 != 0, dt);
        self.flashes = flashes;
        let mut styles = std::mem::take(&mut self.styles);
        styles.update(self, styles.pve, self.pose.clock, dt);
        if let Some(file) = styles.take_sound() {
            self.sound(file);
        }
        // Only the ordinary death spins the arms and changes the face.
        if let Some(pose) = styles.death_pose(self, styles.pve) {
            self.pose.body_frame = pose.face.unwrap_or(before.0);
            self.pose.angles = pose.arms.unwrap_or(before.1);
        }
        self.styles = styles;
        if crate::clothing::custom::stops_walk(self) {
            self.pose.bob = [0.; 2];
        }
        crate::clothing::transformations::update(self, before.1, dt);
        crate::clothing::surfing::sway(self);
        let looks = self.looks();
        self.effects.update(&looks, self.motion(), self.feet(), self.size, dt);
        let wearer = crate::clothing::particles::Wearer::of(self);
        self.gear.update(&wearer, dt);
        let body = crate::clothing::emitters::Body::of(self, self.jump_wings & 0x400_0000 != 0);
        self.emitters.update(&body, dt, &mut self.v2);
        crate::clothing::punches::update(self);
        let mut gear = std::mem::take(&mut self.gear);
        let (mut trails, mut out) = (self.trails, std::mem::take(&mut self.v2));
        let put = |kind, at, angle| gear.put(kind, at, angle, 1., 1., 0);
        crate::clothing::trails::update(self, &mut trails, dt, &mut out, put);
        (self.trails, self.v2) = (trails, out);
        crate::small_gaps::haze(self, dt, |kind, at, a| gear.put(kind, at, a.angle, a.value, a.value2, a.hit));
        let mut launch = std::mem::take(&mut self.launch);
        let launched =
            launch.update(self, |kind, at, a| gear.put(kind, at, a.angle, a.value, a.value2, a.hit));
        self.launch = launch;
        self.gear = gear;
        if let Some(file) = launched {
            self.sound(file);
        }
        let jetting = self.effects.jetting();
        crate::body_effects::update(self, jetting, self.pose.clock, dt);
        crate::clothing::custom::update(self, self.pose.clock, dt);
        let mut shades = std::mem::take(&mut self.shades);
        shades.set(self.wardrobe.changes().colours);
        if shades.update(self, self.pose.clock, dt) && !self.invisible {
            for emit in crate::clothing::hand_emitters::flash(self, shades.rand()) {
                self.v2.emit(emit);
            }
        }
        self.shades = shades;
        crate::clothing::hand_emitters::update(self, dt);
        crate::thrown_items::carry_egg(self, dt);
        if let Some(left) = self.pose.facing {
            self.facing_left = left;
        }
    }
    fn sweep(
        &mut self,
        world: &World,
        items: &ItemDatabase,
        displacement: [f32; 2],
    ) -> Result<(), String> {
        self.sweep_hits(world, items, displacement).map(|_| ())
    }
    /// NetMoving::CheckMove (5.63 140532000): also reports, per axis, whether a tile
    /// stopped the move (the map edge does not count, 5.43 NetMoving.c:72/151).
    fn sweep_hits(
        &mut self,
        world: &World,
        items: &ItemDatabase,
        displacement: [f32; 2],
    ) -> Result<[bool; 2], String> {
        let mut hits = [false; 2];
        for axis in 0..2 {
            let sum = displacement[axis] + self.remainder[axis];
            let steps = (sum + 0.5).floor();
            self.remainder[axis] = sum - steps;
            let mut offset = [0.; 2];
            offset[axis] = steps.signum();
            for _ in 0..steps.abs() as usize {
                let mut next = self.position;
                next[axis] += offset[axis];
                // 5.63 140532000 bounds the integer candidate `(int)x + step` for x but
                // `(int)(y + step)` for y; the overlap query and position stay floats.
                let candidate = if axis == 0 {
                    self.position[0].trunc() + offset[0]
                } else {
                    next[1].trunc()
                };
                if candidate < 0.
                    || candidate + self.size[axis]
                        > [world.width, world.height][axis] as f32 * 32.
                {
                    break;
                }
                if blocked(
                    world,
                    items,
                    self.position,
                    self.size,
                    offset,
                    CollisionQuery::Sweep(axis),
                    self.user_id,
                )? {
                    hits[axis] = true;
                    break;
                }
                self.position = next;
            }
        }
        Ok(hits)
    }
    /// 5.43 NetAvatar::ResetPunch (140b8b500; 5.63 1405215d0): drops a Rayman's Fist charge.
    pub fn reset_punch(&mut self) {
        self.punch_power = PunchPower::default();
    }
    /// The Rayman's Fist part of 5.43 NetAvatar::OnPunchStart (140b7cb00), run before a fist
    /// request. While a charge runs nothing is sent (HandleTouchAtWorldCoordinates
    /// 140bdcab0 skips RequestTileChange when GetDoingPunchPowerup). With hand item 5480,
    /// no face item 4288 and no state bit 16 a new charge starts: flags 0xa00 and 0x400000,
    /// and the tile is kept for the release. The arm and emitter visuals are not modelled.
    pub fn start_punch(&mut self, tile: [i32; 2]) -> PunchStart {
        if self.punch_power.charging {
            return PunchStart::Charging;
        }
        if self.clothing[5] != RAYMANS_FIST || self.clothing[4] == 4288 || self.state[0] & 0x10000 != 0 {
            return PunchStart::Plain;
        }
        self.punch_power = PunchPower { charging: true, target: tile, ..PunchPower::default() };
        self.begin_hand(tile, false);
        if self.local {
            self.pending_flags |= 0x400000;
        }
        PunchStart::Started
    }
    /// Touch release (5.43 LevelTouchComponent::OnTouchEnd 140bdf230 clears the charge;
    /// AvatarRenderData::UpdatePunchRayman 140a5f550 then calls OnPowerUpPunchEnd 140b7bf70):
    /// flags 0x800800, then a fist request for the kept tile. Returns that tile.
    pub fn release_punch(&mut self) -> Option<[i32; 2]> {
        if !self.punch_power.charging {
            return None;
        }
        let tile = self.punch_power.target;
        self.reset_punch();
        self.hand_tile = tile;
        self.hand_item = 0;
        self.pending_flags |= 0x800800;
        self.force_send = true;
        Some(tile)
    }
    /// 5.43 NetAvatar::OnUpdate 140b807b0: state bit 16 cancels a charge; otherwise the timer
    /// grows by the update's milliseconds and the level rises one step past 500, 1000 and
    /// 1500 ms, each step reporting flags 0x1000800.
    fn update_punch_power(&mut self, dt: f32) {
        if !self.punch_power.charging {
            return;
        }
        if self.state[0] & 0x10000 != 0 {
            self.reset_punch();
            return;
        }
        let power = &mut self.punch_power;
        power.timer_ms += (dt.max(0.) * 1000.).round();
        let t = power.timer_ms as i32;
        let next = if t >= 0x5dd {
            (power.level == 2).then_some(3)
        } else if t >= 0x3e9 {
            (power.level == 1).then_some(2)
        } else if t > 500 {
            (power.level == 0).then_some(1)
        } else {
            None
        };
        if let Some(level) = next {
            power.level = level;
            if self.local {
                self.pending_flags |= 0x1000800;
                self.force_send = true;
            }
        }
    }
    pub fn mark_pickup(&mut self) {
        self.pending_flags |= 0x4000;
        self.force_send = true;
    }
    pub fn begin_hand(&mut self, tile: [i32; 2], build: bool) {
        let target = [tile[0] as f32 * 32. + 16., tile[1] as f32 * 32. + 16.];
        self.facing_left = target[0] < self.position[0] + self.size[0] * 0.5;
        self.pose.interact(target, build);
        self.record_interaction(tile, build, 0);
    }
    /// Windows OnBuild1400b626c returns before entering the hand pose for seeds.
    pub fn begin_build_with_action(
        &mut self,
        tile: [i32; 2],
        item: u16,
        action: u8,
        effects: &mut crate::interaction_effects::InteractionEffects,
    ) {
        if action == 8 {
            effects.emit_consumable(
                item,
                [tile[0] as f32 * 32. + 16., tile[1] as f32 * 32. + 16.],
            );
            if item == 822 {
                self.sound("audio/splash.wav");
            }
            self.record_interaction(tile, true, item);
            return;
        }
        // OnTileCreate (5.63 1403d9cc0) flies a crystal (56) to the tile like a seed.
        self.begin_build(tile, item, matches!(action, 19 | 56), effects);
        if action == 56 {
            effects.halve_flight();
        }
    }

    /// Windows OnBuild1400b626c returns before entering the hand pose for seeds.
    pub fn begin_build(
        &mut self,
        tile: [i32; 2],
        item: u16,
        seed: bool,
        effects: &mut crate::interaction_effects::InteractionEffects,
    ) {
        if seed {
            effects.emit_seed(
                item,
                [
                    self.position[0] + self.size[0] * 0.5 - 20.,
                    self.position[1],
                ],
                [tile[0] as f32 * 32. + 16., tile[1] as f32 * 32. + 28.8],
            );
        } else {
            if let Some(file) = crate::small_details::build_sound(self) {
                self.sound(file);
            }
            self.begin_hand(tile, true);
        }
        self.record_interaction(tile, true, item);
    }
    fn record_interaction(&mut self, tile: [i32; 2], build: bool, item: u16) {
        self.hand_tile = tile;
        self.hand_item = item;
        if self.local {
            self.pending_flags |= if build { 0xc00 } else { 0xa00 };
            self.force_send = true;
        }
    }
    /// Makes the next movement packet due at once. It is an ordinary packet and restarts the timer.
    /// Whether the ordinary gap since the last movement packet has passed.
    pub fn may_send(&self, now: Duration) -> bool {
        now >= self.next_send
    }
    /// Whether the next state goes out before its 200 ms slot, and also while a door is awaited.
    pub fn skips_send_slot(&self) -> bool {
        self.pending_flags & 0x800 != 0 || self.idle_force
    }
    /// While another player's packets stand in for ours: a state that only we can report, such as
    /// a punch or the answer to a correction.
    pub fn state_is_urgent(&self) -> bool {
        self.pending_flags & 0x804 != 0
    }
    /// What another avatar's last packet said, or how it stands if it has not moved yet.
    pub fn last_movement(&self) -> Movement {
        self.remote.map_or_else(
            || Movement {
                position: self.position,
                velocity: [0.; 2],
                flags: if self.facing_left { 0x30 } else { 0x20 },
                item: 0,
                tile: [-1; 2],
            },
            |(_, last, _)| last,
        )
    }
    /// The packet that reports `state` as ours, and whether to send it reliably: like the
    /// ordinary sender, only a repeated state is. The caller moves the avatar.
    pub fn mirror_packet(&mut self, state: &Movement, now: Duration) -> (Vec<u8>, bool) {
        let packet = state_packet(state.flags, 0, state.position, state.velocity, [-1; 2]);
        let repeated = packet == self.previous_packet;
        self.idle_repeated = repeated;
        self.idle_force = false;
        self.last_real_send = now;
        self.next_send = now + Duration::from_millis(self.controls.tuning.send_interval_ms);
        self.server_position = Some(state.position);
        self.previous_packet = packet.clone();
        (packet, repeated)
    }
    pub fn send_now(&mut self) {
        self.next_send = Duration::ZERO;
    }
    /// Builds the movement packet for an instant-flight hop at `position` without moving the local
    /// avatar there. Flag 0x800 makes the state due at once and puts it under the server's separate
    /// ASAP counter. The caller positions the avatar at the route end afterwards.
    pub fn blink_packet(
        &mut self,
        now: Duration,
        position: [f32; 2],
        profile: ProtocolVersion,
    ) -> Option<Vec<u8>> {
        let actual = self.position;
        self.position = position;
        self.velocity = [0.; 2];
        self.pending_flags |= 0x800;
        self.force_send = true;
        let packet = self.packet_for_profile(now, profile);
        self.position = actual;
        packet
    }
    /// Where the server has this avatar: the last position we reported, or the one it put us at
    /// since. `None` before the first of them.
    pub fn server_position(&self) -> Option<[f32; 2]> {
        self.server_position
    }
    /// How often the server has moved this avatar.
    pub fn placements(&self) -> u32 {
        self.placements
    }
    /// 5.63 AvatarPacketSender::OnUpdate (0x1404f2600). A state waits for the next
    /// 200 ms slot unless its flags hold 0x800 (punch, build, death, respawn) or the
    /// idle check forced it. A position reset (flag 4) waits like any other state: the native
    /// client answers OnSetPos 100 to 240 ms later. An unchanged state is sent once more, reliably, and then
    /// not again until it changes or is forced. Only the first state after a position
    /// reset (flag 4) is reliable among changed states.
    fn modern_packet(&mut self, now: Duration) -> Option<Vec<u8>> {
        if !self.local || (!self.skips_send_slot() && now < self.next_send) {
            return None;
        }
        // GetVisualState 0x14050aea0: facing +0x61, ground contact +0xe0 (with 0x200000 while
        // render action 0x19, the wall hang, is set), ice +0xe1.
        let on_solid = self.grounded && self.velocity[1] >= 0.;
        let flags = self.pending_flags
            | if self.facing_left { 0x10 } else { 0 }
            | if on_solid { 0x20 } else { 0 }
            | if on_solid && self.wall_hang { 0x200000 } else { 0 }
            | if self.footing.slick { 0x20000 } else { 0 };
        let position = packet_position(self.position);
        let tile = if flags & 0x8e00 != 0 { self.hand_tile } else { [-1; 2] };
        let b = state_packet(flags, self.hand_item, position, self.velocity, tile);
        // GetVisualState clears the pending flags, tile and item on every call.
        self.pending_flags = 0;
        self.hand_tile = [-1; 2];
        self.hand_item = 0;
        self.force_send = false;
        self.next_send = now + Duration::from_millis(self.controls.tuning.send_interval_ms);
        const ALWAYS_SEND: u32 = 0x40
            | 0x100
            | 0x200
            | 0x400
            | 0x2000
            | 0x4000
            | 0x10000
            | 0x40_0000
            | 0x80_0000
            | 0x1000_0000;
        if b == self.previous_packet && flags & ALWAYS_SEND == 0 && !self.idle_force {
            if self.idle_repeated {
                return None;
            }
            self.idle_repeated = true;
            self.last_packet_reliable = true;
            return Some(b);
        }
        self.idle_force = false;
        self.idle_repeated = false;
        self.last_real_send = now;
        self.last_packet_reliable = flags & 4 != 0;
        self.previous_packet = b.clone();
        self.server_position = Some(position);
        Some(b)
    }
    /// 5.63 ProcessTileWeAreOverLocalOrNot 0x14051c3e0: over a tile whose item below
    /// the centre tile is non-solid (collision 0) or has action 6, 7, 24 or 108, or on a
    /// Steam Launcher 3498 with flag 0x40, the state is resent 2000 ms after the last
    /// changed state.
    pub fn idle_resend_check(&mut self, world: &World, items: &ItemDatabase, now: Duration) {
        if !self.local || self.dead {
            return;
        }
        let center = [
            ((self.position[0] + self.size[0] * 0.5) / 32.).floor() as i64,
            ((self.position[1] + self.size[1] * 0.5) / 32.).floor() as i64,
        ];
        let tile_at = |x: i64, y: i64| {
            (x >= 0 && y >= 0 && x < world.width as i64 && y < world.height as i64)
                .then(|| &world.tiles[(y * world.width as i64 + x) as usize])
        };
        let (Some(here), Some(below)) =
            (tile_at(center[0], center[1]), tile_at(center[0], center[1] + 1))
        else {
            return;
        };
        let Some(item) = items.records.get(below.foreground as usize) else {
            return;
        };
        let qualifies = matches!(item.action, 6 | 7 | 24 | 108)
            || (here.foreground == STEAM_LAUNCHER && here.flags & 0x40 != 0)
            || item.collision_type == 0;
        if qualifies && now.saturating_sub(self.last_real_send) > Duration::from_millis(2000) {
            self.idle_force = true;
        }
    }
    pub fn packet(&mut self, now: Duration) -> Option<Vec<u8>> {
        self.packet_for_profile(now, ProtocolVersion::Legacy2994)
    }
    /// Transport choice associated with the last returned movement packet.
    pub fn last_packet_reliable(&self) -> bool {
        self.last_packet_reliable
    }
    pub fn packet_for_profile(
        &mut self,
        now: Duration,
        profile: ProtocolVersion,
    ) -> Option<Vec<u8>> {
        let modern = profile == ProtocolVersion::Modern562;
        if modern {
            return self.modern_packet(now);
        }
        let immediate = self.force_send || (!modern && self.pending_flags & 0x80 != 0);
        if !self.local || (!immediate && now < self.next_send) {
            return None;
        }
        let mut b = vec![0; 61];
        b[..4].copy_from_slice(&4u32.to_le_bytes());
        // 2.994 capture seq 80: first local state after OnSpawn has bit 4.
        let spawn = !modern && self.previous_packet.is_empty();
        let flags = self.pending_flags
            | if spawn { 4 } else { 0 }
            | if self.facing_left { 0x10 } else { 0 }
            | if self.grounded && self.velocity[1] >= 0. {
                0x20
            } else {
                0
            };
        b[16..20].copy_from_slice(&flags.to_le_bytes());
        // Native avatar+224 -> movement header+14: the item used by OnBuild.
        b[24..28].copy_from_slice(&u32::from(self.hand_item).to_le_bytes());
        for (off, value) in [
            (28, (self.position[0] + 0.5).floor()),
            (32, (self.position[1] + 0.5).floor()),
            (36, self.velocity[0]),
            (40, self.velocity[1]),
        ] {
            b[off..off + 4].copy_from_slice(&value.to_le_bytes());
        }
        let tile = if flags & 0x8e00 != 0 {
            self.hand_tile
        } else {
            [-1; 2]
        };
        b[48..52].copy_from_slice(&tile[0].to_le_bytes());
        b[52..56].copy_from_slice(&tile[1].to_le_bytes());
        let unchanged = b == self.previous_packet;
        if unchanged && self.idle_repeated && (!modern || now < self.idle_next) {
            // Keep checking state on following frames: movement/input can change
            // before the idle resend becomes due.
            return None;
        }
        self.pending_flags = 0;
        self.hand_tile = [-1; 2];
        self.hand_item = 0;
        self.force_send = false;
        self.next_send = now + Duration::from_millis(self.controls.tuning.send_interval_ms);
        // 2.994 seq 86/91 in both October 11 traces: one reliable duplicate after settling.
        // Only the modern profile has a confirmed periodic idle resend here.
        let stationary = self.velocity == [0., 0.] && flags & !0x30 == 0;
        if !modern && unchanged && !stationary {
            return None;
        }
        let reliable_idle = unchanged && stationary && !self.idle_repeated;
        self.last_packet_reliable = flags & 4 != 0 || reliable_idle;
        self.idle_repeated = reliable_idle;
        if modern && reliable_idle {
            self.idle_next = now + Duration::from_millis(1800);
        }
        self.previous_packet = b.clone();
        Some(b)
    }
}

#[cfg(test)]
#[path = "native_replay.rs"]
mod native_replay;
#[cfg(test)]
#[path = "parity_563_replay.rs"]
pub(crate) mod parity_563_replay;
#[cfg(test)]
#[path = "knockback_replay.rs"]
mod knockback_replay;
#[cfg(test)]
#[path = "avatar_modern_tests.rs"]
mod modern_protocol_tests;
#[cfg(test)]
#[path = "avatar_movement_563_tests.rs"]
mod movement_563_tests;

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    #[test]
    fn consumable_build_returns_without_hand_pose_for_local_and_remote() {
        for local in [true, false] {
            let (_, _, mut player) = scene();
            player.local = local;
            let mut effects = crate::interaction_effects::InteractionEffects::default();
            player.begin_build_with_action([2, 3], 228, 8, &mut effects);
            assert!(player.pose.interaction.is_none());
            assert_eq!(player.hand_item, 228);
            assert_eq!(player.hand_tile, [2, 3]);
            assert_eq!(player.pending_flags & 0xc00, if local { 0xc00 } else { 0 });
            assert!(player.pending_sounds.is_empty());
            player.begin_build_with_action([2, 3], 822, 8, &mut effects);
            assert!(player.pose.interaction.is_none());
            assert_eq!(player.pending_sounds.pop_front().as_deref(), Some("audio/splash.wav"));
            assert!(effects.seed_flights().next().is_none());
        }
    }
    #[test]
    fn lava_bounces_reports_burn_and_does_not_invent_local_health() {
        let (world, mut items, mut player) = scene();
        items.records[1].action = 16;
        player.velocity = [0., 10.];
        player.touch_tiles(&world, &items, [0., 1.], true).unwrap();
        assert_eq!(player.velocity, [300., -800.]);
        assert!(!player.grounded);
        assert!(player.hurt_control);
        assert_eq!(player.hurt_flash, 0.4);
        assert_eq!(player.pending_sounds.pop_front().as_deref(), Some("audio/burn.wav"));
        assert!(player.ouch.is_none());
        let packet = player.packet(Duration::ZERO).unwrap();
        assert_eq!(Movement::read(&packet[4..]).unwrap().flags & 0x10010040, 0x40);
        for _ in 0..10 {
            player.touch_tiles(&world, &items, [0., 1.], true).unwrap();
        }
        assert!(!player.dead);
        assert_eq!(player.freeze_state, 0);
        player.state[0] |= 1 << 9;
        player.velocity = [12., 34.];
        player.touch_tiles(&world, &items, [0., 1.], true).unwrap();
        assert_eq!(player.velocity, [12., 34.]);
    }
    #[test]
    fn horizontal_lava_contact_reflects_but_does_not_add_vertical_impulse() {
        let (mut world, mut items, mut player) = scene();
        items.records[1].action = 16;
        world.tiles[26].foreground = 1;
        player.position = [44., 98.];
        player.velocity = [40., 10.];
        player.touch_tiles(&world, &items, [0., 0.], false).unwrap();
        assert_eq!(player.velocity, [40., 10.]);
        player.touch_tiles(&world, &items, [1., 0.], false).unwrap();
        assert_eq!(player.velocity, [-300., 10.]);
        assert!(!player.hurt_control);
    }
    /// Walks right from one tile away and returns the avatar after it touched `item`.
    fn walk_into(action: u8, flags: u16, trap: bool, state: u32) -> Player {
        let (mut world, mut items, mut player) = scene();
        let mut item = items.records[1].clone();
        (item.id, item.action) = (2, action);
        item.extension_v9 = Some(std::array::from_fn(|i| if i == 0 && trap { 0x8000 } else { 0 }));
        items.records.push(item);
        (world.tiles[3 * 8 + 3].foreground, world.tiles[3 * 8 + 3].flags) = (2, flags);
        player.state[0] = state;
        for i in 0..60 {
            let input = Input { right: true, ..Default::default() };
            player.step(input, &world, &items, 0.017, Duration::from_millis(i * 17)).unwrap();
            if player.pending_flags != 0 || player.velocity[0] < 0. {
                break;
            }
        }
        player
    }
    #[test]
    fn acid_hurts_and_reports_its_own_flag() {
        let mut p = walk_into(136, 0, false, 0);
        assert_eq!(p.velocity[0], -300.);
        assert_eq!(p.pending_sounds.pop_front().as_deref(), Some("audio/ouch.wav"));
        assert!(p.ouch.is_some() && p.hurt_flash > 0. && !p.dead);
        let packet = p.packet_for_profile(Duration::from_secs(2), ProtocolVersion::Modern562).unwrap();
        assert_eq!(Movement::read(&packet[4..]).unwrap().flags & 0x10010040, 0x10000000);
        // Standing on it throws the avatar up as well.
        let (world, mut items, mut p) = scene();
        items.records[1].action = 136;
        p.step(Input::default(), &world, &items, 0.017, Duration::ZERO).unwrap();
        assert_eq!(p.velocity, [300., -800.]);
        assert!(p.hurt_control);
        // Immunity bit 9 leaves an ordinary wall.
        let p = walk_into(136, 0, false, 1 << 9);
        assert_eq!((p.velocity[0], p.pending_flags), (0., 0));
    }
    #[test]
    fn contact_family_follows_action_and_toggle() {
        // (action, tile flags, property bit 15) -> movement flag, or None for death.
        for (action, flags, trap, want) in [
            (16, 0, false, Some(0x40)),
            (25, 0, false, Some(0x10000)),
            (17, crate::tile_visuals::FIRE, false, Some(0x40)),
            (70, 0x40, false, Some(0x10000)),
            (70, 0, false, Some(0)),
            (126, 0x40, false, Some(0x10000)),
            (126, 0, false, Some(0)),
            (24, 0, false, Some(0x28000)),
            (7, 0, false, Some(0)),
            (6, 0, false, None),
            (45, 0x40, false, None),
            (45, 0, false, Some(0)),
            (17, 0x40, true, None),
            (17, 0, true, Some(0)),
        ] {
            let p = walk_into(action, flags, trap, 0);
            assert_eq!(p.dead, want.is_none(), "action {action} flags {flags:x}");
            if let Some(want) = want {
                assert_eq!(p.pending_flags & 0x10038040, want, "action {action} flags {flags:x}");
            }
        }
        assert!(!walk_into(6, 0, false, 1 << 10).dead);
    }
    #[test]
    fn bounces_name_their_tile_and_play_for_everyone() {
        let mut p = walk_into(24, 0, false, 0);
        assert!(p.footing.slick && !p.grounded && p.velocity[0] < -400.);
        let packet = p.packet(Duration::from_secs(2)).unwrap();
        let sent = Movement::read(&packet[4..]).unwrap();
        assert_eq!((sent.flags & 0x28000, sent.item, sent.tile), (0x28000, 2, [3, 3]));

        let (_, _, mut remote) = scene();
        remote.local = false;
        remote.receive(Movement { flags: sent.flags | 0x10010000, ..sent }, Duration::ZERO);
        assert_eq!(remote.springs, [([3, 3], 2)]);
        assert_eq!(remote.pending_sounds, ["audio/ouch.wav"; 2]);
        assert!(remote.ouch.is_some());
    }
    #[test]
    fn lethal_contact_waits_for_server_freeze_transition_after_position_correction() {
        let (world, mut items, mut player) = scene();
        items.records[1].action = 6;
        player.touch_tiles(&world, &items, [0., 1.], true).unwrap();
        assert!(player.dead && player.frozen);
        assert_eq!(player.freeze_state, 2);
        assert_eq!(player.contact_death.take(), Some([1, 4]));
        let position = player.position;
        // Frames are at most 100 ms (GameTimer); the corpse keeps its physics (freeze
        // state 2) but ignores input.
        for frame in 1..=20 {
            player
                .step(
                    Input {
                        right: true,
                        ..Default::default()
                    },
                    &world,
                    &items,
                    0.1,
                    Duration::from_millis(frame * 100),
                )
                .unwrap();
        }
        assert_eq!(player.position, position);
        assert!(player.dead);
        assert!(player.pose.death_time > 1.);
        player.correct([64., 64.]).unwrap();
        assert!(player.dead && player.frozen);
        player.set_freeze_state(0);
        assert!(!player.dead && !player.frozen);
        assert_eq!(player.pose.body_frame, 0);
        let packet = player.packet(Duration::from_secs(2)).unwrap();
        assert_ne!(
            u32::from_le_bytes(packet[16..20].try_into().unwrap()) & 0x2000,
            0
        );
    }
    pub(crate) fn scene() -> (World, ItemDatabase, Player) {
        let mut b = 1u16.to_le_bytes().to_vec();
        b.extend(2u32.to_le_bytes());
        for id in 0..2u32 {
            b.extend(id.to_le_bytes());
            b.extend([0; 61]);
        }
        let mut items = ItemDatabase::parse_network(&b).unwrap();
        items.records[1].collision_type = 1;
        let mut tiles = vec![
            crate::world::Tile {
                component: None,
                foreground: 0,
                background: 0,
                parent: 0,
                flags: 0,
                extra: None,
                damage: Default::default(),
                received_at: std::time::Duration::ZERO,
                effect_timer: std::time::Duration::ZERO,
                popped_until: std::time::Duration::ZERO,
            };
            64
        ];
        for tile in &mut tiles[32..40] {
            tile.foreground = 1;
        }
        let world = World {
           respawn_timeout: false,
           adventure: Default::default(),
           battle_weather: None,
            version: 3,
            flags: 0,
            name: b"TEST".to_vec(),
            width: 8,
            height: 8,
            tiles,
            world_lock: None,
            objects: vec![],
            last_object_uid: 0,
            environment: None,
            serialization: None,
        };
        let player=Player::spawn(b"spawn|avatar\nnetID|1\nname|Probe\ntype|local\ninvis|0\nmstate|0\nsmstate|0\nposXY|32|98\ncolrect|0|0|20|30\n").unwrap();
        (world, items, player)
    }
    #[test]
    fn a_death_runs_out_after_two_and_a_half_seconds_but_the_freeze_stays() {
        let (world, items, mut p) = scene();
        p.touched_deadly([0, 0]);
        let run = |p: &mut Player, seconds: f32| {
            let right = Input { right: true, ..Default::default() };
            for _ in 0..(seconds * 20.) as u32 {
                p.step(right, &world, &items, 0.05, Duration::ZERO).unwrap();
            }
        };
        run(&mut p, 2.);
        assert!(p.dead && p.styles.scale() < 0.02);
        let x = p.position[0];
        run(&mut p, 2.);
        assert!(!p.dead && p.styles.scale() == 1.);
        assert_eq!((p.position[0], p.freeze_state), (x, 2));
        // The respawn still plays from the start.
        p.set_freeze_state(0);
        run(&mut p, 0.05);
        assert!(p.styles.scale() < 0.2);
        // A bought death keeps the action until then.
        p.extra.death_anim = 1;
        p.touched_deadly([0, 0]);
        run(&mut p, 4.);
        assert!(p.dead);
    }
    #[test]
    fn a_dead_player_keeps_following_its_packets() {
        let (world, items, mut p) = scene();
        p.local = false;
        p.killed();
        assert!(p.extra.fell);
        let to = Movement { position: [p.position[0] + 20., p.position[1]], ..Default::default() };
        p.receive(to, Duration::ZERO);
        p.step(Input::default(), &world, &items, 0.05, Duration::from_millis(300)).unwrap();
        assert!(p.dead);
        assert_eq!(p.position[0], to.position[0]);
    }
    #[test]
    fn the_camera_keeps_the_death_position_and_maw_weather_draws_it_to_the_middle() {
        // 5.43 GetVisualPosition 140b77a80, UpdateDead 140a54900, CheckUpdateDead 140a68d10.
        let (mut world, items, mut p) = scene();
        let alive = p.visual_position();
        p.killed();
        // The camera and the name go down to the feet.
        let start = [alive[0], alive[1] + p.size[1] * 0.5];
        assert_eq!(p.visual_position(), start);
        assert_eq!(p.death_drift(), None);
        p.step(Input::default(), &world, &items, 0.1, Duration::ZERO).unwrap();
        assert_eq!(p.visual_position(), start, "ordinary deaths stay on the avatar");
        world.environment = Some(crate::world::WorldEnvironment { fields: [9, 0, 0, 0], value: 0 });
        p.step(Input::default(), &world, &items, 0.1, Duration::ZERO).unwrap();
        let goal = [128., 64.];
        let expected = [goal[0] * 0.2 + 0.8 * start[0], goal[1] * 0.2 + 0.8 * start[1]];
        let got = p.visual_position();
        assert!((got[0] - expected[0]).abs() < 1e-3 && (got[1] - expected[1]).abs() < 1e-3, "{got:?}");
        assert!(p.death_drift().is_some(), "the body goes there too");
        // After the 2.5 s death action the camera returns to the avatar.
        for _ in 0..30 {
            p.step(Input::default(), &world, &items, 0.1, Duration::ZERO).unwrap();
        }
        assert_eq!(p.visual_position(), alive);
        p.respawned();
        assert_eq!(p.visual_position(), alive);
    }
    /// Stands the probe on a Conveyor Belt (action 144) row and returns its x after `frames`.
    fn ride(flags: u16, dt: f32, frames: usize, wall: bool) -> f32 {
        let (mut world, mut items, mut p) = scene();
        items.records[1].action = 144;
        for tile in &mut world.tiles[32..40] {
            tile.flags = flags;
        }
        if wall {
            world.tiles[30].foreground = 1;
        }
        p.position = [96., 98.];
        for _ in 0..frames {
            p.step(Input::default(), &world, &items, dt, Duration::ZERO).unwrap();
        }
        p.position[0]
    }

    #[test]
    fn conveyor_belts_push_whole_pixels_with_the_mirror_flag_and_stop_at_walls() {
        // About one pixel per 17 ms update, whatever the refresh rate.
        assert_eq!(ride(0, 0.017, 60, false), 96. + 60. * 2.);
        assert_eq!(ride(0, 0.0085, 120, false), ride(0, 0.017, 60, false));
        assert_eq!(ride(0x20, 0.017, 30, false), 96. - 30. * 2.);
        // A wall at x 192 holds a 20 px avatar at 172.
        assert_eq!(ride(0, 0.017, 200, true), 172.);
    }

    #[test]
    fn standing_on_a_ghost_block_names_it_for_the_server() {
        let (world, mut items, mut p) = scene();
        items.records[1].action = 135;
        p.step(Input::default(), &world, &items, 0.017, Duration::ZERO).unwrap();
        assert_eq!(p.ghost_block, Some([1, 4]));
        let request = crate::interaction::request(46, 3728, [0.; 2], [1, 4]);
        assert_eq!((request[4], &request[24..28], &request[48..56]), (46, &3728u32.to_le_bytes()[..], &[1, 0, 0, 0, 4, 0, 0, 0][..]));
    }

    #[test]
    fn standing_on_a_platform_drops_the_y_fraction_and_lava_ends_a_punch_charge() {
        let (world, mut items, mut p) = scene();
        p.step(Input::default(), &world, &items, 0.017, Duration::ZERO).unwrap();
        assert!(p.grounded);
        let floor = p.position[1];
        items.records[1].collision_type = 2;
        p.position[1] += 0.25;
        p.step(Input::default(), &world, &items, 0.017, Duration::ZERO).unwrap();
        assert_eq!((p.grounded, p.position[1]), (true, floor));
        // Hurt immunity (bit 9) keeps the avatar standing on lava.
        items.records[1].collision_type = 1;
        items.records[1].action = 16;
        p.state[0] = 1 << 9;
        p.punch_power.charging = true;
        p.step(Input::default(), &world, &items, 0.017, Duration::ZERO).unwrap();
        assert!(p.grounded && !p.punch_power.charging);
    }

    #[test]
    fn climbing_gear_and_its_power() {
        let (_, mut items, _) = scene();
        let mut worn = [0; 9];
        assert!(!swimming::climbs(&items, &worn, 0));
        for (slot, id) in [(5, 3588), (5, 8042), (3, 3590), (3, 5440), (3, 7094), (3, 8018), (3, 9034)] {
            worn = [0; 9];
            worn[slot] = id;
            assert!(swimming::climbs(&items, &worn, 0), "{id}");
        }
        worn = [0; 9];
        worn[7] = 5712;
        assert!(!swimming::climbs(&items, &worn, 0) && swimming::climbs(&items, &worn, 0x100));
        // Newer gear says so in the catalog.
        worn = [1, 0, 0, 0, 0, 0, 0, 0, 0];
        items.records[1].climbing = true;
        assert!(swimming::climbs(&items, &worn, 0));
    }

    #[test]
    fn wall_hang_reports_0x200000_until_the_avatar_jumps_or_lands() {
        // 5.43 OnTileTouchedHorizontally 140b7ed10 (OnWallHang) and 5.63 GetVisualState 14050aea0.
        let (mut world, mut items, mut p) = scene();
        let mut vine = items.records[0].clone();
        (vine.id, vine.action) = (2, 145);
        items.records.push(vine);
        for row in 0..4 {
            world.tiles[row * 8 + 4].foreground = 1;
            world.tiles[row * 8 + 3].foreground = 2;
        }
        p.clothing[5] = 3588;
        p.position = [100., 10.];
        p.grounded = false;
        let right = Input { right: true, ..Default::default() };
        let mut hung = false;
        for i in 0..40 {
            p.step(right, &world, &items, 0.017, Duration::from_millis(i * 17)).unwrap();
            if p.wall_hang {
                hung = true;
                break;
            }
        }
        assert!(hung && p.velocity == [0.; 2]);
        let flags = |p: &mut Player| {
            p.next_send = Duration::ZERO;
            p.idle_force = true;
            let b = p.packet_for_profile(Duration::from_secs(10), ProtocolVersion::Modern562).unwrap();
            u32::from_le_bytes(b[16..20].try_into().unwrap())
        };
        assert_eq!(flags(&mut p) & 0x200020, 0x200020);
        // A jump lets go of the wall.
        p.step(Input { jump: true, jump_pressed: true, ..right }, &world, &items, 0.017, Duration::from_secs(1)).unwrap();
        assert!(!p.wall_hang);
        assert_eq!(flags(&mut p) & 0x200000, 0);
    }

    #[test]
    fn one_air_jump_per_landing_requires_a_new_press_and_server_flag() {
        let (mut world, items, mut p) = scene();
        world.tiles.rotate_right(16);
        p.position[1] += 64.;
        let params = [125., 1200., 200., 310., 700.];
        let tick = |p: &mut Player, pressed| {
            p.step(Input { jump: true, jump_pressed: pressed, ..Default::default() },
                &world, &items, 0.017, Duration::ZERO).unwrap();
        };
        p.clothing[6] = 370;
        let mut ordinary = p.clone();
        tick(&mut ordinary, true);
        tick(&mut ordinary, true);
        assert!(ordinary.velocity[1] > -450.);
        p.apply_character_state([0x01000002, 0], params);
        tick(&mut p, true);
        assert!(p.air_jump);
        tick(&mut p, false);
        assert!((p.velocity[1] + 438.1).abs() < 0.01);
        p.pending_flags = 0;
        tick(&mut p, true);
        assert_eq!(p.velocity[1], -450.);
        assert_eq!(p.pending_flags & 0x80, 0x80);
        assert!(!p.air_jump);
        tick(&mut p, true);
        assert!(p.velocity[1] > -450.);
        for _ in 0..140 { tick(&mut p, false); }
        assert!(p.grounded && p.air_jump);
        // 5.63 OnJump 14050ed5c counts every jump, the granted double jump included.
        assert_eq!(p.air_jump_record, 2);
        tick(&mut p, true);
        p.apply_character_state([0, 0], params);
        tick(&mut p, true);
        assert!(p.velocity[1] > -450.);
    }

    #[test]
    fn server_state_controls_phase_and_reversed_input() {
        let (mut world, items, mut p) = scene();
        world.tiles[3 * 8 + 3].foreground = 1;
        let params = [125., 1200., 200., 310., 1000.];
        p.apply_character_state([1, 1 << 11], params);
        let mut peak = 0f32;
        for _ in 0..23 {
            p.step(Input { left: true, ..Default::default() }, &world, &items,
                0.017, Duration::ZERO).unwrap();
            peak = peak.max(p.velocity[0]);
        }
        assert!(p.position[0] > 96.);
        // Cap equality enters the drag branch on the next step.
        assert_eq!(peak, 330.);
    }

    #[test]
    fn character_state_clamps_speed_and_stops_rising_when_gravity_flips() {
        let (_, _, mut p) = scene();
        p.apply_character_state([0, 0], [125., 1200., 200., 5000., 1000.]);
        assert_eq!(p.movement.unwrap().speed_limit, 1000.);
        p.velocity[1] = -300.;
        p.apply_character_state([0, 0], [125., 1200., 200., 310., -100.]);
        assert_eq!(p.velocity[1], 0.);
        // Already negative: nothing changes.
        p.velocity[1] = -300.;
        p.apply_character_state([0, 0], [125., 1200., 200., 310., -100.]);
        assert_eq!(p.velocity[1], -300.);
    }

    #[test]
    fn the_left_edge_uses_the_truncated_position_plus_the_step() {
        // At x = 0.5 a step left gives (int)0.5 - 1 = -1, which 5.63 140532000 refuses.
        let (world, items, mut p) = scene();
        p.position[0] = 0.5;
        p.remainder = [0.; 2];
        p.sweep(&world, &items, [-1., 0.]).unwrap();
        assert_eq!(p.position[0], 0.5);
        p.position[0] = 1.5;
        p.sweep(&world, &items, [-1., 0.]).unwrap();
        assert_eq!(p.position[0], 0.5);
    }

    #[test]
    fn ghosts_pass_the_map_edges_like_5_63() {
        // 5.63 140515e8a: x stops at -32 and width * 32, y is unbounded while jump is held.
        let (world, items, mut p) = scene();
        p.apply_character_state([1, 0], [125., 1200., 200., 310., 1000.]);
        for _ in 0..200 {
            p.step(Input { left: true, jump: true, ..Default::default() }, &world, &items,
                0.017, Duration::ZERO).unwrap();
        }
        assert_eq!(p.position[0], -32.);
        // Gravity still applies; ProcessFloor (5.63 14051774f) puts the ghost back at
        // height * 32 - h every update, so one frame's fall is all it gets below that.
        let lowest = world.height as f32 * 32. - p.size[1];
        assert!(p.position[1] > lowest && p.position[1] <= lowest + 400. * 0.017 + 1e-3, "{}", p.position[1]);
        for _ in 0..400 {
            p.step(Input { right: true, jump: true, ..Default::default() }, &world, &items,
                0.017, Duration::ZERO).unwrap();
        }
        assert_eq!(p.position[0], world.width as f32 * 32.);
    }

    #[test]
    fn native_test_walk_and_jump_samples_at_17_ms() {
        let (world, items, mut p) = scene();
        for frame in 1..=15 {
            p.step(
                Input {
                    right: true,
                    ..Default::default()
                },
                &world,
                &items,
                0.017,
                Duration::from_millis(frame * 17),
            )
            .unwrap();
            if frame == 3 {
                assert!((p.velocity[0] - 61.2).abs() < 0.001);
            }
        }
        assert_eq!(p.velocity[0], 250.);
        // Lower the floor two rows so the jump clears the test map ceiling.
        let (mut world, _, mut p) = scene();
        world.tiles.rotate_right(16);
        p.position[1] += 64.;
        let start_y = p.position[1];
        for frame in 1..=27 {
            p.step(
                Input {
                    jump: true,
                    jump_pressed: frame == 1,
                    ..Default::default()
                },
                &world,
                &items,
                0.017,
                Duration::from_millis(frame * 17),
            )
            .unwrap();
            if matches!(frame, 3 | 15 | 27) {
                assert!((p.velocity[1] - (-450. + (frame - 1) as f32 * 17.)).abs() < 0.001);
            }
        }
        assert_eq!(p.position[1], start_y - 105.);
    }

    #[test]
    fn walk_cap_drag_and_wall_sweep_do_not_tunnel() {
        let (mut world, items, mut p) = scene();
        world.tiles[3 * 8 + 4].foreground = 1;
        for i in 0..100 {
            p.step(
                Input {
                    right: true,
                    ..Default::default()
                },
                &world,
                &items,
                1. / 60.,
                Duration::from_millis(i * 17),
            )
            .unwrap();
        }
        assert_eq!(p.position[0], 108.);
        assert!(p.grounded);
        assert_eq!(p.velocity[0], 0.);
        p.position[0] = 32.;
        p.velocity[0] = 250.;
        p.step(
            Input {
                right: true,
                ..Default::default()
            },
            &world,
            &items,
            1. / 60.,
            Duration::ZERO,
        )
        .unwrap();
        assert!((p.velocity[0] - 230.).abs() < 0.001); // Preserve recovered exact-cap drag branch.
        for _ in 0..20 {
            p.step(Input::default(), &world, &items, 1. / 60., Duration::ZERO)
                .unwrap();
        }
        assert_eq!(p.velocity[0], 0.);
    }
    #[test]
    fn wall_approach_and_release_are_stable_at_slow_render_rates() {
        for dt in [1. / 120., 1. / 60., 1. / 30., 0.1] {
            for left in [false, true] {
                for fraction in [0., 0.25, 0.75] {
                    let (mut world, items, mut p) = scene();
                    world.tiles[3 * 8 + 4].foreground = 1;
                    p.position[0] = if left {
                        174. + fraction
                    } else {
                        98. + fraction
                    };
                    p.velocity[0] = if left { -250. } else { 250. };
                    let input = Input {
                        left,
                        right: !left,
                        ..Default::default()
                    };
                    for _ in 0..(5. / dt) as usize {
                        p.step(input, &world, &items, dt, Duration::ZERO).unwrap();
                        assert!(p.grounded);
                        assert_eq!(p.position[1], 98.);
                        assert!(p.position[0] >= 160. || p.position[0] + p.size[0] <= 128.);
                        assert!(p.remainder.iter().all(|v| *v >= -0.5 && *v < 0.5));
                    }
                    let gap = if left {
                        p.position[0] - 160.
                    } else {
                        128. - p.position[0] - p.size[0]
                    };
                    // One pass per frame (5.63 140514a1c): the contact test uses the whole
                    // frame's predicted step, so a slow frame can stop short of the wall by up
                    // to one frame of acceleration from rest.
                    assert!((0. ..1. + 1200. * dt * dt).contains(&gap), "dt={dt}, left={left}, gap={gap}");
                    let contact = p.position;
                    for _ in 0..(2. / dt) as usize {
                        p.step(input, &world, &items, dt, Duration::ZERO).unwrap();
                        assert_eq!(p.position, contact, "wall contact must not jitter");
                    }
                    for _ in 0..(0.5 / dt) as usize {
                        p.step(
                            Input {
                                left: !left,
                                right: left,
                                ..Default::default()
                            },
                            &world,
                            &items,
                            dt,
                            Duration::ZERO,
                        )
                        .unwrap();
                    }
                    assert!(if left {
                        p.position[0] > contact[0] + 20.
                    } else {
                        p.position[0] < contact[0] - 20.
                    });
                }
            }
        }
    }
    #[test]
    fn jump_along_wall_keeps_vertical_motion_and_consumes_press_once() {
        let (mut world, items, mut p) = scene();
        for y in 0..4 {
            world.tiles[y * 8 + 4].foreground = 1;
        }
        p.position[0] = 108.;
        p.step(
            Input {
                right: true,
                jump: true,
                jump_pressed: true,
                ..Default::default()
            },
            &world,
            &items,
            0.1,
            Duration::ZERO,
        )
        .unwrap();
        assert_eq!(p.position[0], 108.);
        assert!(p.position[1] < 70.);
        // One pass per frame: the jump comes after gravity, so the frame ends at -450.
        assert_eq!(p.velocity[1], -450.);
        for _ in 0..30 {
            p.step(
                Input {
                    right: true,
                    jump: true,
                    ..Default::default()
                },
                &world,
                &items,
                0.1,
                Duration::ZERO,
            )
            .unwrap();
            assert_eq!(p.position[0], 108.);
        }
        assert_eq!(p.position[1], 98.);
        assert!(p.grounded);
    }
    #[test]
    fn directional_wall_uses_sweep_without_predictive_stop() {
        let (mut world, mut items, mut p) = scene();
        // The shared item changes to type5, so clear the fixture floor.
        for tile in &mut world.tiles {
            tile.foreground = 0;
        }
        items.records[1].collision_type = 5;
        world.tiles[3 * 8 + 4].foreground = 1;
        world.tiles[3 * 8 + 4].flags = 1 << 5;
        p.position[0] = 106.;
        p.velocity[0] = 200.;
        p.step(
            Input {
                right: true,
                ..Default::default()
            },
            &world,
            &items,
            1. / 60.,
            Duration::ZERO,
        )
        .unwrap();
        assert_eq!(p.position[0], 108.);
        assert!(p.velocity[0] > 200.);
        assert!(
            !blocked(
                &world,
                &items,
                [130., 98.],
                p.size,
                [0., 1.],
                CollisionQuery::Support,
                p.user_id
            )
            .unwrap()
        );
        p.position = [160., 98.];
        p.sweep(&world, &items, [-60., 0.]).unwrap();
        assert_eq!(p.position[0], 100.);
    }
    #[test]
    fn held_jump_release_shortening_and_floor_landing() {
        let (world, items, mut held) = scene();
        let mut tapped = held.clone();
        for p in [&mut held, &mut tapped] {
            p.step(
                Input {
                    jump: true,
                    jump_pressed: true,
                    ..Default::default()
                },
                &world,
                &items,
                1. / 60.,
                Duration::ZERO,
            )
            .unwrap();
            assert_eq!(p.velocity[1], -450.);
        }
        let mut min_held = held.position[1];
        let mut min_tapped = tapped.position[1];
        for i in 1..100 {
            held.step(
                Input {
                    jump: true,
                    ..Default::default()
                },
                &world,
                &items,
                1. / 60.,
                Duration::from_millis(i * 17),
            )
            .unwrap();
            tapped
                .step(
                    Input::default(),
                    &world,
                    &items,
                    1. / 60.,
                    Duration::from_millis(i * 17),
                )
                .unwrap();
            min_held = min_held.min(held.position[1]);
            min_tapped = min_tapped.min(tapped.position[1]);
        }
        assert!(min_held < min_tapped - 30.);
        assert_eq!(held.position[1], 98.);
        assert_eq!(tapped.position[1], 98.);
        assert!(held.grounded && tapped.grounded);
    }
    #[test]
    fn ceiling_blocks_upward_motion_without_erasing_momentum() {
        let (mut world, items, mut player) = scene();
        // One solid block above the initial spawn, with an open right edge.
        world.tiles[2 * 8 + 1].foreground = 1;
        player
            .step(
                Input {
                    jump: true,
                    jump_pressed: true,
                    ..Default::default()
                },
                &world,
                &items,
                1. / 60.,
                Duration::ZERO,
            )
            .unwrap();
        assert_eq!(player.position[1], 96.);
        assert_eq!(player.velocity[1], -450.);

        // The roof holds position while ordinary gravity reduces upward speed.
        for tick in 1..3 {
            player
                .step(
                    Input {
                        jump: true,
                        ..Default::default()
                    },
                    &world,
                    &items,
                    1. / 60.,
                    Duration::from_millis(tick * 17),
                )
                .unwrap();
            assert_eq!(player.position[1], 96.);
            assert!(player.velocity[1] < 0.);
        }

        // CheckMove processes X before Y, so stepping beyond the roof edge
        // should expose the still-negative velocity and resume ascent.
        let mut rose_past_edge = false;
        for tick in 3..30 {
            player
                .step(
                    Input {
                        right: true,
                        jump: true,
                        ..Default::default()
                    },
                    &world,
                    &items,
                    1. / 60.,
                    Duration::from_millis(tick * 17),
                )
                .unwrap();
            if player.position[0] >= 64. && player.position[1] < 96. {
                assert!(player.velocity[1] < 0.);
                rose_past_edge = true;
                break;
            }
        }
        assert!(
            rose_past_edge,
            "expected remaining upward motion past the ceiling edge"
        );
    }
    #[test]
    fn on_screen_remotes_follow_through_the_pixel_mover() {
        // 5.63 0x140516196: walls stop an on-screen remote; off screen it jumps there.
        let (mut world, items, mut p) = scene();
        world.tiles[3 * 8 + 3].foreground = 1;
        p.local = false;
        let packet = Movement {
            position: [90., 98.],
            velocity: [250., 0.],
            flags: 0x20,
            ..Default::default()
        };
        let run = |mut remote: Player, on_screen: bool| {
            remote.position = [60.4, 98.];
            remote.velocity = [0.; 2];
            remote.on_screen = on_screen;
            remote.receive(packet, Duration::ZERO);
            remote
                .step(Input::default(), &world, &items, 0.017, Duration::from_millis(200))
                .unwrap();
            remote
        };
        let blocked = run(p.clone(), true);
        // Whole-pixel steps from x = 60.4 stop 0.6 px short of the wall at 96.
        assert!((blocked.position[0] + blocked.size[0] - 95.4).abs() < 1e-3);
        // The packet velocity applies while the packet is under a second old.
        assert_eq!(blocked.velocity, [250., 0.]);
        let free = run(p, false);
        assert_eq!(free.position, [90., 98.]);
    }

    #[test]
    fn spawn_correction_remote_and_packet_contract() {
        let (world, items, mut p) = scene();
        p.remainder = [0.3, -0.2];
        p.correct([50., 98.]).unwrap();
        assert_eq!(p.remainder, [0.3, -0.2]);
        p.step(
            Input {
                jump: true,
                jump_pressed: true,
                ..Default::default()
            },
            &world,
            &items,
            1. / 60.,
            Duration::ZERO,
        )
        .unwrap();
        let bytes = p.packet(Duration::ZERO).unwrap();
        assert_eq!(bytes.len(), 61);
        assert_eq!(bytes[60], 0);
        let state = Movement::read(&bytes[4..]).unwrap();
        assert_eq!(state.velocity[1], -450.);
        assert_eq!(state.flags & 0xa0, 0x80);
        assert!(p.packet(Duration::from_millis(10)).is_none());
        let mut remote = p.clone();
        remote.local = false;
        remote.position = [32., 98.];
        remote.velocity = [0.; 2];
        remote.receive(
            Movement {
                position: [52., 98.],
                velocity: [20., 0.],
                flags: 0x20,
                ..Default::default()
            },
            Duration::ZERO,
        );
        remote
            .step(
                Input::default(),
                &world,
                &items,
                1. / 60.,
                Duration::from_millis(100),
            )
            .unwrap();
        assert_eq!(remote.position, [42., 98.]);
        assert!(remote.packet(Duration::from_secs(1)).is_none());
        assert!(Player::spawn(b"spawn|avatar\nnetID|1\n").is_err());
    }
    #[test]
    fn one_way_platform_and_camera_small_world_clamp() {
        let (world, mut items, mut p) = scene();
        items.records[1].collision_type = 2;
        p.step(Input::default(), &world, &items, 1. / 60., Duration::ZERO)
            .unwrap();
        assert!(p.grounded);
        p.position[1] = 132.;
        assert!(
            !blocked(
                &world,
                &items,
                p.position,
                p.size,
                [0., -1.],
                CollisionQuery::Sweep(1),
                p.user_id
            )
            .unwrap()
        );
        let c = Camera::follow(&world, [10., 10.], [1024., 768.], 1., [768., 0.]);
        assert_eq!(c.origin, [256. - 1024., 256. - 768.]);
        assert_eq!(c.project(c.origin), [0., 0.]);
    }
}
fn numbers(b: &[u8], count: usize) -> Result<Vec<f32>, String> {
    let v = std::str::from_utf8(b)
        .map_err(|_| "invalid spawn floats")?
        .split('|')
        .map(|x| {
            x.parse::<f32>()
                .map_err(|_| "invalid spawn float".to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    if v.len() != count || v.iter().any(|x| !x.is_finite() || x.abs() > 1_000_000.) {
        return Err("invalid spawn float count/value".into());
    }
    Ok(v)
}
/// The tile an avatar stands in: its centre column and the row of its feet.
pub fn feet_tile(position: [f32; 2], size: [f32; 2]) -> [i32; 2] {
    [
        ((position[0] + size[0] * 0.5) / 32.).floor() as i32,
        ((position[1] + size[1] - 1.) / 32.).floor() as i32,
    ]
}
/// How a tile's contact treats an avatar, by the rules of `Player::touch_tile`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Danger {
    None,
    /// Spikes, active death traps: the avatar dies.
    Lethal,
    /// Fire, lava, acid, thorns: knockback.
    Hurt,
    /// Springs, bumpers and launchers.
    Bounce,
}

/// Classifies the foreground of tile `index` the way contact does.
pub fn tile_danger(world: &World, items: &ItemDatabase, index: usize) -> Danger {
    let Some(tile) = world.tiles.get(index) else { return Danger::None };
    let Some(item) = items.records.get(tile.foreground as usize) else { return Danger::None };
    let active = tile.flags & 0x40 != 0;
    let trap = item.extension_v9.is_some_and(|words| words[0] & 0x8000 != 0);
    if tile.foreground != 0 && (item.action == 6 || active && (item.action == 45 || trap)) {
        Danger::Lethal
    } else if tile.flags & crate::tile_visuals::FIRE != 0
        || tile.foreground != 0
            && (matches!(item.action, 16 | 136 | 25) || active && matches!(item.action, 70 | 126))
    {
        Danger::Hurt
    } else if tile.foreground != 0
        && (matches!(item.action, 7 | 24 | 108) || active && tile.foreground == STEAM_LAUNCHER)
    {
        Danger::Bounce
    } else {
        Danger::None
    }
}

/// A 5.63 movement packet.
fn state_packet(flags: u32, item: u16, position: [f32; 2], velocity: [f32; 2], tile: [i32; 2]) -> Vec<u8> {
    let mut b = vec![0; 61];
    b[..4].copy_from_slice(&4u32.to_le_bytes());
    b[16..20].copy_from_slice(&flags.to_le_bytes());
    b[24..28].copy_from_slice(&u32::from(item).to_le_bytes());
    for (at, value) in [(28, position[0]), (32, position[1]), (36, velocity[0]), (40, velocity[1])] {
        b[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }
    b[48..52].copy_from_slice(&tile[0].to_le_bytes());
    b[52..56].copy_from_slice(&tile[1].to_le_bytes());
    b
}

/// A position as a 5.63 movement packet carries it: whole pixels, halves rounded up.
pub fn packet_position(position: [f32; 2]) -> [f32; 2] {
    position.map(|v| (v + 0.5).floor())
}

/// Whether an avatar rectangle at `pos` overlaps a tile that blocks it.
pub fn overlaps_solid(
    world: &World,
    items: &ItemDatabase,
    pos: [f32; 2],
    size: [f32; 2],
    user_id: Option<i32>,
) -> Result<bool, String> {
    blocked(world, items, pos, size, [0., 0.], CollisionQuery::Support, user_id)
}

/// The floor probe of ProcessFloor: `WorldTileMap::Collide` (5.43 140d1be40, called with
/// the avatar rectangle one pixel lower and jump-down tiles excluded). Columns are scanned
/// before rows and the first collidable tile that overlaps wins, even a jump-through tile
/// whose one-pixel top the avatar is not standing on. Returns the tile and whether it is a
/// jump-through tile (the caller checks its alignment). The scan order is 5.43 only,
/// unverified in 5.63 (the 5.63 ProcessFloor 1405176f0 calls the same probe).
pub(crate) fn floor_tile(
    world: &World,
    items: &ItemDatabase,
    pos: [f32; 2],
    size: [f32; 2],
    user_id: Option<i32>,
) -> Result<Option<(usize, bool)>, String> {
    let (x, y) = (pos[0], pos[1] + 1.);
    let columns = (x * 0.03125) as i32..=((x + size[0] + 31.) * 0.03125) as i32;
    let rows = (y * 0.03125) as i32..=((y + size[1] + 31.) * 0.03125) as i32;
    for tx in columns {
        for ty in rows.clone() {
            if tx < 0 || ty < 0 || tx >= world.width as i32 || ty >= world.height as i32 {
                continue;
            }
            let index = ty as usize * world.width as usize + tx as usize;
            let tile = &world.tiles[index];
            let item = items
                .records
                .get(tile.foreground as usize)
                .ok_or_else(|| format!("missing collision metadata for item {}", tile.foreground))?;
            // Tile::IsCollidable(.., false): one-way tiles never; jump-down tiles are
            // excluded by Collide's last argument.
            let collidable = match item.collision_type {
                5 | 7 => false,
                2 => true,
                kind => world.solid_for(index, kind, user_id)?,
            };
            if !collidable {
                continue;
            }
            let (left, top) = (tx as f32 * 32., ty as f32 * 32.);
            let bottom = top + if item.collision_type == 2 { 1. } else { 32. };
            if left < x + size[0] && x < left + 32. && top < y + size[1] && y < bottom {
                return Ok(Some((index, item.collision_type == 2)));
            }
        }
    }
    Ok(None)
}

/// Gravity Well: the pulling machine (item 6772) with its tile flag 0x40 set
/// (`WorldRenderer::CheckAndUpdatePullingMachineTile`, 5.63 140468093).
pub const GRAVITY_WELL: u16 = 6772;

/// `NetAvatar::ContributePullingForceToSpeed` (5.63 140530ea0, 5.43 140b99c20): the pull of
/// the nearest active Gravity Well whose `m_TileRange` square (items.dat v10, at least one
/// tile) holds the avatar centre, and whether the centre is within 16 px of it. Wells are
/// visited in map order; a later one wins only when strictly nearer.
fn gravity_well_pull(world: &World, items: &ItemDatabase, center: [f32; 2], vy: f32) -> ([f32; 2], bool) {
    let mut best: Option<[f32; 2]> = None;
    let mut nearest = 1e8_f32;
    let mut near = false;
    for (index, tile) in world.tiles.iter().enumerate() {
        if tile.foreground != GRAVITY_WELL || tile.flags & 0x40 == 0 {
            continue;
        }
        let Some(item) = items.records.get(tile.foreground as usize) else { continue };
        let range = item.extension_v10.map_or(0, |v| v[0]).max(1) as f32 * 32.;
        let width = world.width.max(1) as usize;
        let well = [(index % width) as f32 * 32. + 16., (index / width) as f32 * 32. + 16.];
        let d = [well[0] - center[0], well[1] - center[1]];
        if d[0].abs() < range && d[1].abs() < range {
            let length = d[0].hypot(d[1]);
            if length < nearest {
                near = d[0].abs() < 16. && d[1].abs() < 16.;
                best = Some(d);
                nearest = length;
            }
        }
    }
    let Some(d) = best else { return ([0.; 2], false) };
    // CL_Vec2::normalize leaves a zero vector alone.
    let length = d[0].hypot(d[1]);
    let unit = if length != 0. { [d[0] / length, d[1] / length] } else { [0.; 2] };
    let mut pull = [unit[0] * 60., unit[1] * 60.];
    // Sideways ×3 while falling (0x14152ab24).
    if vy > 0. {
        pull[0] *= 3.;
    }
    // No upward pull from the side or from further than 16 px across.
    if pull[1] < 0. && (d[1].abs() < d[0].abs() || d[0].abs() > 16.) {
        pull[1] = 0.;
    }
    // Upward ×7 when mostly vertical (0x14152ab40).
    if pull[0].abs() < pull[1].abs() && pull[1] < 0. {
        pull[1] *= 7.;
    }
    (pull, near)
}

fn force_nonzero(pull: [f32; 2]) -> bool {
    pull[0] != 0. || pull[1] != 0.
}

/// Double-tap dash speed and length (5.63 0x1415f15c0 = 700, 140515902 `cmp eax, 0xfa`).
const DASH_SPEED: f32 = 700.;
const DASH_MS: u64 = 250;
/// Clothing that keeps the avatar running: face 4260, feet 9420 (5.63 140531a40).
pub const AUTORUN_FACE: u16 = 4260;
pub const AUTORUN_FEET: u16 = 9420;

/// `NetAvatar::ProcessDoubleTapInput` state (5.63 140517520 over avatar +0x1b3..+0x1c8;
/// 5.43 140b83790 names it). Keys: 1 left, 2 right.
#[derive(Clone, Copy, Debug, Default)]
struct DoubleTap {
    /// m_TapDownTimer (+0x1bc): seconds the key has been held.
    tap_down: f32,
    /// m_TimerSinceTap (+0x1c0): seconds since a short tap was released.
    since_tap: f32,
    /// lastKeyPressed (+0x1c8).
    last_key: u8,
    /// m_IsKeyTap (+0x1bb): the last release ended a press shorter than 0.5 s.
    key_tap: bool,
    /// m_IsPerformingDoubleTapDash (+0x1b3).
    performing: bool,
    /// doubleTapTick (+0x1b4): game tick the dash started.
    tick: Option<u64>,
}

impl DoubleTap {
    /// A tap was made that the next one can turn into a dash, or a dash is on.
    fn busy(&self) -> bool {
        self.key_tap || self.tick.is_some()
    }
    fn process(&mut self, enabled: bool, key: u8, down: bool, dt: f32, clock: u64) {
        if !enabled {
            *self = Self::default();
            return;
        }
        if down {
            if self.last_key == key {
                self.tap_down += dt;
            } else {
                *self = Self::default();
            }
            if self.last_key == 0 {
                self.last_key = key;
            }
        } else {
            if self.last_key != key {
                return;
            }
            // 1405176b4: `0.5 > timer`, then the timer restarts. A later frame with the key
            // still up therefore counts as a tap too, as in native.
            self.key_tap = 0.5 > self.tap_down;
            self.tap_down = 0.;
        }
        if !self.key_tap {
            return;
        }
        if !down {
            self.since_tap += dt;
        }
        let was = self.performing;
        let now = if self.since_tap >= 0.5 {
            *self = Self::default();
            false
        } else {
            down
        };
        self.performing = now;
        if now && !was {
            self.tick = Some(clock);
        }
    }
}

/// `GameTimer::Update` (5.63 140838460, 5.43 14125fa90): the frame delta in whole
/// milliseconds, at most 100, averaged over the last eight frames and truncated. A
/// remainder of 1-4 ms is carried into the next frame.
#[derive(Clone, Debug, Default)]
pub struct GameTimer {
    elapsed_ms: f64,
    last_ms: u64,
    history: std::collections::VecDeque<f32>,
}

impl GameTimer {
    /// Advances by `seconds` of real time and returns the game delta in seconds.
    pub fn update(&mut self, seconds: f32) -> f32 {
        if seconds.is_finite() && seconds > 0. {
            self.elapsed_ms += f64::from(seconds) * 1000.;
        }
        // The epsilon keeps f32 frame times such as 0.019 s from losing a millisecond.
        let time = (self.elapsed_ms + 1e-3).floor() as u64;
        let raw = time.saturating_sub(self.last_ms).min(100) as i64;
        self.history.push_back(raw as f32);
        if self.history.len() > 8 {
            self.history.pop_front();
        }
        let delta = (self.history.iter().sum::<f32>() / self.history.len() as f32) as i64;
        let carry = raw - delta;
        self.last_ms = if (1..=4).contains(&carry) { time - carry as u64 } else { time };
        delta as f32 / 1000.
    }
}

fn approach(value: f32, step: f32) -> f32 {
    value.signum() * (value.abs() - step).max(0.)
}
#[derive(Clone, Copy)]
pub(crate) enum CollisionQuery {
    Support,
    Sweep(usize),
}
/// `Tile::IsCollidable(tile, netID, world, true)` (5.43 140ccc830, 5.63 140699970): with the
/// last argument set, the jump-through, jump-down and one-way types (2, 5, 7) never collide.
/// Shared by tile contact and the stuck-in-block death in `hazards.rs`.
pub(crate) fn collides_ignoring_one_way(
    world: &World,
    index: usize,
    collision_type: u8,
    user_id: Option<i32>,
) -> Result<bool, String> {
    Ok(!matches!(collision_type, 2 | 5 | 7) && world.solid_for(index, collision_type, user_id)?)
}
pub(crate) fn blocked(
    world: &World,
    items: &ItemDatabase,
    pos: [f32; 2],
    size: [f32; 2],
    offset: [f32; 2],
    query: CollisionQuery,
    user_id: Option<i32>,
) -> Result<bool, String> {
    Ok(contact(world, items, pos, size, offset, query, user_id)?.is_some())
}

/// The first colliding tile, in map order.
fn contact(
    world: &World,
    items: &ItemDatabase,
    pos: [f32; 2],
    size: [f32; 2],
    offset: [f32; 2],
    query: CollisionQuery,
    user_id: Option<i32>,
) -> Result<Option<usize>, String> {
    let p = [pos[0] + offset[0], pos[1] + offset[1]];
    let x0 = (p[0] / 32.).floor() as i32;
    let y0 = (p[1] / 32.).floor() as i32;
    let x1 = ((p[0] + size[0]) / 32.).ceil() as i32;
    let y1 = ((p[1] + size[1]) / 32.).ceil() as i32;
    for y in y0.max(0)..y1.min(world.height as i32) {
        for x in x0.max(0)..x1.min(world.width as i32) {
            let tile = &world.tiles[y as usize * world.width as usize + x as usize];
            let item = items.records.get(tile.foreground as usize).ok_or_else(|| {
                format!("missing collision metadata for item {}", tile.foreground)
            })?;
            let top = y as f32 * 32.;
            if p[0] + size[0] <= x as f32 * 32.
                || p[0] >= x as f32 * 32. + 32.
                || p[1] + size[1] <= top
                || p[1] >= top + 32.
            {
                continue;
            }
            let hit = match item.collision_type {
                2 => {
                    matches!(query, CollisionQuery::Support | CollisionQuery::Sweep(1))
                        && offset[1] > 0.
                        && if matches!(query, CollisionQuery::Support) {
                            pos[1].trunc() + size[1].trunc() == top
                        } else {
                            p[1].trunc() + size[1].trunc() == top + 1.
                        }
                }
                7 => matches!(query, CollisionQuery::Sweep(1)) && offset[1] < 0.,
                // 14028e780 rejects type5 for support/contact. Only the sweep
                // candidate query admits it, for the matching X direction.
                5 => {
                    matches!(query, CollisionQuery::Sweep(0))
                        && (offset[0] > 0.) == (tile.flags & (1 << 5) != 0)
                }
                kind => {
                    world.solid_for(y as usize * world.width as usize + x as usize, kind, user_id)?
                }
            };
            if hit {
                return Ok(Some(y as usize * world.width as usize + x as usize));
            }
        }
    }
    Ok(None)
}

pub struct Players {
    /// `ShowWOTDCoin` / `HideWOTDCoin`: the WOTD Coin is there for this player.
    pub wotd_coin: bool,
    /// Frame delta the avatars step with (5.63 GameTimer::Update).
    pub game_timer: GameTimer,
    /// The delta of the local avatar's last [`Player::step`], for `parity_script.rs`.
    pub stepped: Option<f32>,
    // Tile index -> (foreground, exclusive expiry). Kept separate from server flags.
    passage_frames: BTreeMap<usize, (u16, Duration)>,
    pub visual_time: Duration,
    pub server_clock: crate::world_details::ServerClock,
    /// The last turn given in a layer.
    pub layers: u32,
    pub selected_tile: Option<crate::world_details::SelectedTile>,
    /// Where the arrow to a looked for item points from, and its angle.
    pub item_arrow: Option<([f32; 2], f32)>,
    /// Timers, arrows and NPC lines the server asked for.
    pub messages: crate::server_messages::ServerMessages,
    pub titles: crate::title_icons::TitleIcons,
    pub effects: crate::interaction_effects::InteractionEffects,
    pub battle: crate::battle::Battle,
    pub pet_battles: crate::pet_battle::PetBattles,
    pub balloon_warz: crate::balloon_warz::BalloonWarz,
    pub v2: crate::particle_v2::System,
    pub card_battles: crate::card_battle::CardBattles,
    pub dungeon: crate::dungeon::Dungeon,
    pub party: crate::party_ui::Party,
    pub actors: BTreeMap<i32, Player>,
    pub local_id: Option<i32>,
    pub zoom: f32,
    /// When set, the camera centres here instead of on the local avatar.
    pub camera_focus: Option<[f32; 2]>,
    /// Where the server holds the camera (OnFTUECameraLock).
    pub locked_focus: Option<[f32; 2]>,
}
impl Default for Players {
    fn default() -> Self {
        Self {
            wotd_coin: false,
            game_timer: GameTimer::default(),
            stepped: None,
            actors: BTreeMap::new(),
            passage_frames: BTreeMap::new(),
            visual_time: Duration::ZERO,
            server_clock: Default::default(),
            layers: 0,
            selected_tile: None,
            item_arrow: None,
            messages: Default::default(),
            titles: Default::default(),
            effects: Default::default(),
            battle: Default::default(),
            pet_battles: Default::default(),
            balloon_warz: Default::default(),
            v2: Default::default(),
            card_battles: Default::default(),
            dungeon: Default::default(),
            party: Default::default(),
            local_id: None,
            zoom: 2.,
            camera_focus: None,
            locked_focus: None,
        }
    }
}
impl Players {
    pub fn clear_passages(&mut self) { self.passage_frames.clear(); }

    pub fn update_passages(&mut self, world: &World, db: &ItemDatabase, now: Duration) {
        self.passage_frames.retain(|&i, entry| {
            entry.1 > now && world.tiles.get(i).is_some_and(|t| t.foreground == entry.0)
        });
        for p in self.actors.values().filter(|p| p.local || !p.invisible) {
            let start = p.position.map(|v| (v / 32.).floor() as i32);
            let end: [i32; 2] = std::array::from_fn(|axis| {
                ((p.position[axis] + p.size[axis]) / 32.).ceil() as i32
            });
            for y in start[1].max(0)..end[1].min(world.height as i32) {
                for x in start[0].max(0)..end[0].min(world.width as i32) {
                    let i = y as usize * world.width as usize + x as usize;
                    let id = world.tiles[i].foreground;
                    if matches!(db.records[id as usize].collision_type, 3 | 6 | 11) {
                        // Windows 1402be205 refreshes the timer on every contact.
                        self.passage_frames.insert(i, (id, now + Duration::from_millis(200)));
                    }
                }
            }
        }
    }

    /// Cells that a tile's picture moves by for what the local player can see: the Fossilized Spirit
    /// Block needs glasses for ghosts, the WOTD Coin a call of the server (5.63 `14046434f`,
    /// `140464b87` and `1404643a0`).
    pub fn seen_cells(&self, id: u16) -> [u32; 2] {
        match id {
            10220 if self.local().is_some_and(|p| !crate::npcs::sees_ghosts(p.clothing[4])) => [2, 0],
            12440 if !self.wotd_coin => [0, 1],
            _ => [0, 0],
        }
    }

    pub fn passage_open(&self, index: usize, id: u16) -> bool {
        self.passage_frames.get(&index).is_some_and(|&(fg, until)| {
            fg == id && self.visual_time < until
        })
    }

    pub fn spawn(&mut self, bytes: &[u8]) -> Result<i32, String> {
        let p = Player::spawn(bytes)?;
        if self.actors.len() >= 256 && !self.actors.contains_key(&p.net_id) {
            return Err("too many avatars".into());
        }
        if self.local_id == Some(p.net_id) {
            self.local_id = None;
        }
        if p.local {
            if let Some(id) = self.local_id {
                self.actors.remove(&id);
            }
            self.local_id = Some(p.net_id);
        }
        let id = p.net_id;
        self.actors.insert(id, p);
        Ok(id)
    }
    pub fn local(&self) -> Option<&Player> {
        self.local_id.and_then(|id| self.actors.get(&id))
    }
    pub fn local_mut(&mut self) -> Option<&mut Player> {
        self.local_id.and_then(|id| self.actors.get_mut(&id))
    }
    pub fn remove(&mut self, id: i32) {
        self.actors.remove(&id);
        self.v2.leave(id);
        if self.local_id == Some(id) {
            self.local_id = None;
        }
    }
    pub fn zoom_by(&mut self, delta: f32) {
        // Original minimum: 1x (2x above 1600px). Allow zoom-out to the projection floor.
        self.zoom = (self.zoom + self.zoom * delta).clamp(Camera::MIN_ZOOM, 8.8);
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub origin: [f32; 2],
    pub zoom: f32,
}
impl Camera {
    const MIN_ZOOM: f32 = 0.01;
    pub fn follow(
        world: &World,
        center: [f32; 2],
        viewport: [f32; 2],
        zoom: f32,
        ui_edges: [f32; 2],
    ) -> Self {
        let zoom = zoom.max(Self::MIN_ZOOM);
        let span = [viewport[0] / zoom, viewport[1] / zoom];
        let mut origin = [
            center[0] - span[0] * 0.5,
            center[1]
                - (span[1] * 0.5
                    - (viewport[1] * 0.5 - ((ui_edges[0] + ui_edges[1]) * 0.5 - 32.)) / zoom),
        ];
        for i in 0..2 {
            if origin[i] < 0. {
                origin[i] = 0.;
            }
            let max = [world.width, world.height][i] as f32 * 32. - span[i];
            if origin[i] > max {
                origin[i] = max;
            }
        }
        Self { origin, zoom }
    }
    pub fn project(self, p: [f32; 2]) -> [f32; 2] {
        [
            ((p[0] - self.origin[0]) * self.zoom) as i32 as f32,
            ((p[1] - self.origin[1]) * self.zoom) as i32 as f32,
        ]
    }

    /// Where a point of the window lies in the world.
    pub fn unproject(self, p: [f32; 2]) -> [f32; 2] {
        [p[0] / self.zoom + self.origin[0], p[1] / self.zoom + self.origin[1]]
    }
}

/// 5.43 ParticleEmitter::GetPaintballColor 140e9d9d0 (opaque): the eight paintball colours;
/// item 0xda4 gives its colour only to particles, so 0 here; other items log and give 0.
pub fn paintball_color(item: u32) -> u32 {
    match item {
        0xd96 => 0x171befff,
        0xd98 => 0x27e8ffff,
        0xd9a => 0x1ead42ff,
        0xd9c => 0x8bab1eff,
        0xd9e => 0xff782dff,
        0xda0 => 0xff4ba9ff,
        0xda2 => 0x272727ff,
        _ => 0,
    }
}
