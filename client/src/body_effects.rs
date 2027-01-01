//! Effects 5.63 draws around or instead of the whole avatar: the Sprite's Robe, dumb rock and
//! present goblin figures, the guardian pineapple, the force shield, orbiting ghosts and
//! pineapples, the star fighter shoes, winged shoes, the thruster boots' standing sparks, the
//! airlock death, and the dance items that make people nearby dance.
//!
//! 5.63: AvatarRenderer `Render` 140401f50, `RenderEnchantedRobe` 14040f4d0, `RenderDumbRock`
//! 14040f120, `RenderPresentGoblin` 14041b760, `RenderForceShield` 140410ab0, `RenderOrbitGhost`
//! 140419ae0, `RenderOrbitPineapple` 140419ee0, `RenderShoeWings` 14041c580; AvatarRenderData
//! star fighter check 1403dfa20, dance items 1403f6260 and the airlock death near 1403e3ee5.
//! Statements marked "5.43" were not checked in the 5.63 code.
use crate::{
    avatar::Player,
    avatar_animation::AnimationState,
    clothing::effects::{Figure, Spawn, Sprite},
    emotes::{Emote, Rand},
    items::{ItemDatabase, ItemInfo},
    particles::Add,
};
use std::{collections::BTreeMap, f32::consts::TAU};

const ROBE: &str = "game/sp_tran.rttex";
const ROCK: &str = "game/io_rcko.rttex";
const GOBLIN: &str = "game/prez.rttex";
const PUNCH_ARM: &str = "game/player_puncharm.rttex";
const PARTICLES: &str = "game/particles.rttex";
const PARTICLES2: &str = "game/particles2.rttex";
const PARTICLES4: &str = "game/particles4.rttex";
/// Sheets no item names.
pub const ASSETS: [&str; 6] = [ROBE, ROCK, GOBLIN, PARTICLES, PARTICLES2, PARTICLES4];

const HAT: usize = 0;
const SHIRT: usize = 1;
const SHOES: usize = 3;
const FACE: usize = 4;
const HAND: usize = 5;
const CHEST: usize = 8;

/// `OnFlagMay2019` bits.
const TRANSFORMED: u32 = 1 << 6;
const DUMB_ROCK: u32 = 1 << 7;
const FESTIVE_PINEAPPLE: u32 = 1 << 8;
/// The holiday during which some pineapples orbit.
const PINEAPPLE_HOLIDAY: u32 = 12;

const GOBLIN_MASK: u16 = 4260;
const GOLDEN_GOBLIN_MASK: u16 = 4288;
const GUARDIAN_PINEAPPLE: usize = 3616;
const THRUSTER_BOOTS: u16 = 6372;
const AIRLOCK: u16 = 6398;
const TRANSFORM_MS: f32 = 800.;

const WHITE: [u8; 4] = [255; 4];

fn sprite(asset: &str, cell: [u32; 2], anchor: [f32; 2], alignment: u8, tint: [u8; 4]) -> Sprite<'_> {
    Sprite {
        asset,
        cell,
        size: [32; 2],
        anchor,
        alignment,
        scale: [1.; 2],
        tint,
        angle: 0.,
        pivot: [0.; 2],
        flipped: false,
        additive: false,
    }
}
/// SinGamePulseByMS 140d0f9c0: a sine of the given period.
fn pulse(ms: u64, period: u64) -> f32 {
    ((ms % period) as f32 / period as f32 * TAU).sin()
}
fn punching(player: &Player) -> bool {
    player.pose.interaction.as_ref().is_some_and(|a| !a.build)
}
fn sheet(item: &ItemInfo) -> Option<&str> {
    std::str::from_utf8(&item.texture).ok().filter(|name| !name.is_empty())
}

/// Which figure replaces the avatar and everything it wears.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whole {
    /// Its first row in the sheet.
    Robe(u32),
    Rock,
    /// Its row in the sheet.
    Goblin(u32),
}

/// The checks of 5.63 `Render`, in its order. The pineapple state comes before all of them.
pub fn whole_figure(player: &Player) -> Option<Whole> {
    let [flags, flags2] = player.state;
    if flags >> 21 & 3 == 3 {
        None
    } else if flags2 >> 22 & 7 != 0 {
        Some(Whole::Robe(match flags2 {
            f if f & 1 << 23 != 0 => 0,
            f if f & 1 << 24 != 0 => 4,
            _ => 2,
        }))
    } else if player.body.may_2019 & DUMB_ROCK != 0 {
        Some(Whole::Rock)
    } else {
        match player.looks()[FACE] {
            GOBLIN_MASK => Some(Whole::Goblin(0)),
            GOLDEN_GOBLIN_MASK => Some(Whole::Goblin(1)),
            _ => None,
        }
    }
}

/// The figure drawn instead of the avatar. With state bit 2 (no body) 5.63 leaves only the
/// face, which is not drawn here: the list is then empty.
pub fn whole(player: &Player, fig: Figure) -> Option<Vec<Sprite<'static>>> {
    let kind = whole_figure(player)?;
    if player.state[0] & 1 << 2 != 0 {
        return Some(Vec::new());
    }
    let frame = (fig.ms / 200) as u32;
    let [vx, vy] = player.velocity;
    let falling = u32::from(vy >= 0.);
    let punching = punching(player);
    let mut tint = fig.tint;
    if player.state[0] & 1 != 0 {
        tint[3] = (u32::from(tint[3]) * 3 / 4) as u8;
    }
    let mut result = Vec::new();
    let (asset, cell) = match kind {
        Whole::Robe(row) => (
            ROBE,
            match (player.grounded, punching) {
                (true, false) => [frame & 7, row],
                (true, true) => [2, row + 1],
                (false, _) => [falling, row + 1],
            },
        ),
        Whole::Rock => {
            if let Some(action) = player.pose.stretched().filter(|a| !a.build) {
                let side = if player.facing_left { -8. } else { 8. };
                result.push(Sprite {
                    size: [20, 48],
                    scale: action.scale,
                    angle: player.pose.angles[0],
                    pivot: [0., 1.],
                    ..sprite(PUNCH_ARM, [9, 0], [fig.center + side, fig.bottom - 14.], 5, tint)
                });
            }
            let column = if punching {
                5
            } else if !player.grounded {
                3 + falling
            } else if vx.abs() >= 5. {
                1 + (frame & 1)
            } else {
                0
            };
            (ROCK, [column, 0])
        }
        Whole::Goblin(row) => {
            let foot = player.pose.bob[0];
            let column = if !player.grounded {
                2 + falling
            } else if vx.abs() < 5. {
                if player.pose.interaction.as_ref().is_some_and(|a| !a.build && a.elapsed < 0.125) { 2 } else { 0 }
            } else if foot > -1.25 && foot <= 0.75 {
                if player.pose.targets[0] < -1. { 2 } else { 3 }
            } else {
                1
            };
            (GOBLIN, [column, row])
        }
    };
    result.push(Sprite { flipped: player.facing_left, ..sprite(asset, cell, [fig.center, fig.bottom], 2, tint) });
    Some(result)
}

/// Drawn last, over the ordinary standing figure only: the guardian pineapple (second state
/// word bit 12), then the force shield (bit 14).
pub fn front<'a>(player: &Player, db: &'a ItemDatabase, fig: Figure) -> Vec<Sprite<'a>> {
    let mut result = Vec::new();
    if fig.shadow || player.invisible {
        return result;
    }
    let side = if player.facing_left { -1. } else { 1. };
    let y = fig.bottom - 13.;
    if player.state[1] & 1 << 12 != 0
        && let Some(item) = db.records.get(GUARDIAN_PINEAPPLE)
        && let Some(asset) = sheet(item)
    {
        let cell = [u32::from(item.texture_x) + 1 + (fig.ms / 200 & 1) as u32, u32::from(item.texture_y)];
        result.push(Sprite {
            scale: [pulse(fig.ms, 1000) * 0.2 + 0.4; 2],
            flipped: player.facing_left,
            ..sprite(asset, cell, [fig.center + 3. * side, y], 1, [255, 255, 255, 0x96])
        });
    }
    if player.state[1] & 1 << 14 != 0 {
        // The native value runs from -257 to -1 and only its low byte is kept.
        let alpha = ((pulse(fig.ms, 1000) * 128.) as i32 - 0x81) as u8;
        result.push(Sprite {
            flipped: player.facing_left,
            ..sprite(PARTICLES2, [12, 1], [fig.center + 20. * side, y], 1, [255, 255, 255, alpha])
        });
    }
    result
}

/// What circles the avatar: a turn takes two seconds, half of it behind the body. Call once
/// with `front` false before everything else of the avatar and once with true after it.
pub fn orbits(player: &Player, fig: Figure, front: bool) -> Vec<Sprite<'static>> {
    let mut result = Vec::new();
    if fig.shadow || player.invisible || player.dead {
        return result;
    }
    let ms = fig.ms;
    let degrees = (ms % 2000) as f32 * 360. / 2000.;
    let passing = (degrees <= 180.) == front;
    let (sin, cos) = degrees.to_radians().sin_cos();
    let scale = [(sin + 1.) * 0.2 + 0.3; 2];
    let frame = (ms / 200 % 3) as u32;

    let always = player.state[0] & 1 << 25 != 0;
    let festive = player.body.may_2019 & FESTIVE_PINEAPPLE != 0;
    let holiday = player.body.holiday == PINEAPPLE_HOLIDAY;
    // GetPos + half the box.
    let center = [fig.center, fig.bottom - player.size[1] * 0.5];
    if always && !front {
        let mut rand = Rand::seeded(ms as u32 ^ player.net_id as u32);
        let scale = [rand.float(1.4, 1.6), rand.float(1.4, 1.6)];
        result.push(Sprite {
            scale,
            additive: true,
            ..sprite(
                PARTICLES,
                [7, 7],
                [center[0].floor(), (center[1] - 9. * scale[1]).floor()],
                1,
                [255, 255, 255, 0x80],
            )
        });
    }
    if passing && (always || holiday && (festive || player.state[0] & 1 << 23 != 0)) {
        let (asset, cell) = if festive && holiday { (PARTICLES4, [15, 0]) } else { (PARTICLES, [9, 7]) };
        let at = [center[0] + cos * 24., center[1] + sin * 6. + pulse(ms, 5300) * 16.];
        result.push(Sprite { scale, angle: (ms % 1300) as f32 * 360. / 1300., ..sprite(asset, cell, at, 1, WHITE) });
    }

    let ghost = match player.looks()[CHEST] {
        9008 => [5 + frame, 7],
        9010 => [frame, 7],
        9012 => [frame, 6],
        9014 => [5 + frame, 6],
        _ => return result,
    };
    if passing {
        let seat = &player.extra.seat;
        let mut at = [fig.center, fig.bottom - 16.];
        if crate::furniture::sleeping_on_bed(player) {
            at[0] += if crate::furniture::facing_left(player) { 4. } else { -4. };
            at[1] -= 8.;
        } else if seat.sitting {
            at[1] -= if seat.item == 0x644 { 4. } else { 8. };
        }
        at[0] += cos * 20.;
        at[1] += sin * 6. + pulse(ms, 5300) * 6.;
        result.push(Sprite {
            scale,
            flipped: degrees < 180.,
            additive: true,
            ..sprite(PARTICLES4, ghost, at, 1, WHITE)
        });
    }
    result
}

/// The two star fighter shoes are worn and nothing else has taken over the figure.
pub fn fighter(player: &Player) -> bool {
    let looks = player.looks();
    matches!(looks[SHOES], 9136 | 9138)
        && player.state[0] >> 21 & 3 < 2
        && player.state[0] & 1 << 16 == 0
        && !player.extra.seat.sitting
        && !matches!(looks[FACE], GOBLIN_MASK | GOLDEN_GOBLIN_MASK)
        && looks[SHIRT] != 10048
}
/// The star fighter has unfolded: body, shirt, trousers, face, hair, hat and back are not drawn.
pub fn fighter_hides_body(player: &Player) -> bool {
    fighter(player) && player.body.fighter.on
}
/// How far up the other parts move while the star fighter is folded.
pub fn fighter_raises(player: &Player) -> f32 {
    if fighter(player) && !player.body.fighter.on && player.pose.emote() != Some(Emote::Sleep) { 3. } else { 0. }
}
/// The star fighter, in place of the shoes: its front half, then its back half.
pub fn fighter_layers<'a>(player: &Player, db: &'a ItemDatabase, fig: Figure) -> Vec<Sprite<'a>> {
    if !fighter(player) {
        return Vec::new();
    }
    let Some(item) = db.records.get(player.looks()[SHOES] as usize) else { return Vec::new() };
    let Some(asset) = sheet(item) else { return Vec::new() };
    let state = player.body.fighter;
    let (column, down) = match state.left {
        left if left > 0. => {
            let quarter = (((TRANSFORM_MS - left) / TRANSFORM_MS * 4.) as u32).min(3);
            (if state.on { quarter } else { 3 - quarter }, 2)
        }
        _ => {
            let still = player.grounded && player.velocity == [0.; 2] && player.pose.interaction.is_none();
            (if state.on { 2 } else { 0 } + u32::from(still && fig.ms / 500 & 1 == 1), 0)
        }
    };
    [(1, player.pose.bob[0]), (0, player.pose.bob[1])]
        .into_iter()
        .map(|(half, bob)| {
            let cell = [u32::from(item.texture_x) + column, u32::from(item.texture_y) * 2 + half + down];
            // The front half is a cell ahead of the back one.
            let ahead = if (half == 1) == player.facing_left { -16. } else { 16. };
            Sprite {
                flipped: player.facing_left,
                ..sprite(asset, cell, [fig.center + ahead, fig.bottom + bob - 2.], 2, fig.tint)
            }
        })
        .collect()
}

/// The flapping wings of a mount, `fig.bottom` being its rider's feet. Birds with visual effect 31
/// have them, and 8812. They are drawn over the rider's arms; those of the animals that draw a
/// carriage come right after each animal, the `second` one a step ahead.
pub fn shoe_wings<'a>(player: &Player, db: &'a ItemDatabase, fig: Figure, id: u16, second: bool) -> Option<Sprite<'a>> {
    let item = db.records.get(id as usize).filter(|_| id != 0)?;
    let ghost = player.state[0] & 1 << 16 != 0;
    if item.visual_effect != 31 && id != 8812 || player.invisible || fighter(player) || ghost && id != 0xc02 {
        return None;
    }
    // Raptor Legs leave room for only these.
    if player.looks()[2] == 3464 && !matches!(player.looks()[SHOES], 5582 | 7144 | 7762 | 9056) {
        return None;
    }
    let other = u64::from(second);
    let (mut column, down) = match id {
        3696 | 4184 | 9184 | 4412 | 9056 | 4414 | 4536 | 5582 | 7144 | 8812 => {
            match fig.ms / if id == 5582 { 300 } else { 100 } + other & 3 {
                0 => (0, 0),
                2 => (0, 1),
                _ => (1, 0),
            }
        }
        // `OnKillShoesRenderObject`: its wings begin a column further on.
        7762 => match fig.ms / 200 + other & 3 {
            0 => (1, 0),
            2 => (1, 1),
            _ => (2, 0),
        },
        _ => (0, (fig.ms / 70 & 1 ^ other) as u32),
    };
    if id == 9056 {
        column += 1;
    }
    let side = if player.facing_left { -1. } else { 1. };
    let (dx, dy) = match id {
        5582 => (-side, 4.),
        7144 => (3. * side, 4.),
        _ => (0., 3.),
    };
    Some(Sprite {
        flipped: player.facing_left,
        ..sprite(
            sheet(item)?,
            [u32::from(item.texture_x) + 1 + column, u32::from(item.texture_y) * 2 + down],
            [fig.center + dx, fig.bottom + dy],
            2,
            fig.tint,
        )
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Fighter {
    on: bool,
    /// Milliseconds of the change still to play.
    left: f32,
}

/// `DanceMasterDataHelper`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Dance {
    affected: f32,
    been: bool,
    music: bool,
}

/// An avatar pulled into an airlock (tile 6398): it spirals towards the tile and shrinks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Airlock {
    /// The tile's corner in world pixels.
    tile: [f32; 2],
    pub offset: [f32; 2],
    /// The drawn scale, about the feet.
    pub scale: [f32; 2],
    wanted: f32,
    time: f32,
}
impl Airlock {
    fn new(tile: [i32; 2]) -> Self {
        Self { tile: tile.map(|v| v as f32 * 32.), offset: [0.; 2], scale: [1.; 2], wanted: 1., time: 0. }
    }
    /// The native code moves a fixed distance per frame; here a frame is a 60th of a second.
    fn update(&mut self, feet: [f32; 2], height: f32, ms: u64, dt: f32) {
        self.time += dt;
        let frames = dt * 60.;
        let at = [feet[0] + self.offset[0], feet[1] + self.offset[1]];
        let mut target = [self.tile[0] + 16., self.tile[1] + 32. - height * 0.5 * (1. - self.scale[1])];
        if (target[0] - at[0]).hypot(target[1] - at[1]) < 10. {
            let (sin, cos) = ((ms % 360) as f32).to_radians().sin_cos();
            target = [target[0] + cos * 10., target[1] + sin * 10.];
        }
        for axis in 0..2 {
            let away = target[axis] - at[axis];
            if away.abs() >= 2. {
                self.offset[axis] += 0.8 * frames * away.signum();
            }
        }
        let wanted = self.wanted * if self.time < 0.3 { 0.99f32 } else { 0.98 }.powf(frames);
        // The native test is on the length of the scale vector, whose halves are equal.
        if wanted * std::f32::consts::SQRT_2 > 0.1 {
            self.wanted = wanted;
        }
        for scale in &mut self.scale {
            *scale += (self.wanted - *scale).clamp(-2. * dt, 2. * dt);
        }
    }
    /// Where a layer anchored at `anchor` goes, for an avatar whose feet are drawn at `feet`.
    pub fn place(&self, anchor: [f32; 2], feet: [f32; 2]) -> [f32; 2] {
        [0, 1].map(|i| feet[i] + (anchor[i] - feet[i]) * self.scale[i] + self.offset[i])
    }
}

/// What the effects of this file remember for one avatar.
#[derive(Clone, Debug, Default)]
pub struct State {
    /// The `OnFlagMay2019` word.
    pub may_2019: u32,
    /// `GameLogic::m_activeHoliday` (5.63 +0x3bc), from the login setting `active_holiday`.
    pub holiday: u32,
    fighter: Fighter,
    dance: Dance,
    airlock: Option<Airlock>,
    /// Seconds to the next chance for a spark under the thruster boots.
    sparks: f32,
    rand: Rand,
    spawns: Vec<Spawn>,
}
impl State {
    pub fn airlock(&self) -> Option<&Airlock> {
        self.airlock.as_ref()
    }
    /// Particles to add since the last call.
    pub fn take(&mut self) -> Vec<Spawn> {
        std::mem::take(&mut self.spawns)
    }
}

/// The avatar has shrunk away. An airlock keeps it until it has swallowed it.
pub fn vanished(player: &Player) -> bool {
    player.styles.vanished() && player.body.airlock().is_none()
}

/// The local avatar touched a deadly tile with this foreground.
pub fn touched_deadly(player: &mut Player, tile: [i32; 2], foreground: u16) {
    if foreground == AIRLOCK && player.dead {
        player.body.airlock = Some(Airlock::new(tile));
    }
}

/// One step of an avatar. `jetting` is whether its boots fire in the air. `now_ms` is the game
/// clock, as for `Player::can_play_audio_again`.
pub fn update(player: &mut Player, jetting: bool, now_ms: u64, dt: f32) {
    if !dt.is_finite() || dt <= 0. {
        return;
    }
    let feet = [player.position[0] + player.size[0] * 0.5, player.position[1] + player.size[1]];
    let height = player.size[1];
    if !player.dead || player.pose.death_time > 2.5 {
        player.body.airlock = None;
    }
    if let Some(airlock) = &mut player.body.airlock {
        airlock.update(feet, height, now_ms, dt);
    }

    let on = player.body.may_2019 & TRANSFORMED != 0;
    let worn = fighter(player);
    let state = &mut player.body.fighter;
    state.left = (state.left - dt * 1000.).max(0.);
    if on != state.on {
        state.on = on;
        if worn {
            state.left = TRANSFORM_MS;
            player.sound("audio/transform.wav");
        }
    }

    if player.looks()[SHOES] == THRUSTER_BOOTS {
        thruster_boots(player, feet, jetting, now_ms, dt);
    }
}

/// The jets themselves are in `clothing/effects.rs`; this is their hiss, and the sparks under
/// boots that stand on the ground.
fn thruster_boots(player: &mut Player, feet: [f32; 2], jetting: bool, now_ms: u64, dt: f32) {
    if player.dead || player.invisible || player.state[0] & 1 << 16 != 0 {
        return;
    }
    if jetting && !player.pose.medium.wet && player.can_play_audio_again(now_ms) {
        player.sound("audio/startopia_jump_thruster_hover.wav");
    }
    let body = &mut player.body;
    body.sparks += dt;
    // 5.43 uses the slow clothing timer, taken to be 0.3 s as for the Ring of Winds.
    if body.sparks < 0.3 {
        return;
    }
    body.sparks %= 0.3;
    if !player.grounded || jetting || player.extra.seat.sitting || crate::furniture::sleeping_on_bed(player) {
        return;
    }
    let second = if player.facing_left { -22. } else { -24. };
    let body = &mut player.body;
    for apart in [0., second] {
        if body.rand.int(0, 3) == 0 {
            let jitter = if apart == 0. { body.rand.int(-10, 11) as f32 } else { 0. };
            let angle = body.rand.float(200., 340.);
            body.spawns.push(Spawn {
                kind: 0x35,
                at: [feet[0] + 11. + apart + jitter, feet[1] - 6.],
                add: Add { angle, value: 0., value2: 0., hit: player.net_id },
            });
        }
    }
}

/// Items whose dancing wearer makes others dance: body part and item.
const DANCE_ITEMS: [(usize, u16); 6] =
    [(HAT, 6300), (SHOES, 10492), (SHOES, 10878), (SHOES, 11904), (SHOES, 11382), (HAND, 12990)];
const DANCE_MASTER: u16 = 6300;

/// Someone who dances with a dance item: who, where, how far it reaches, and whether the item
/// is the Dance Master hat.
struct Dancer {
    id: i32,
    at: [f32; 2],
    range: f32,
    master: bool,
}

/// `CheckTurnOnDanceMaster`, for every avatar of the world once per update.
///
/// Whoever stands still for three seconds within an item's reach dances until they or the
/// dancer stop. The local avatar also hears the hat's music within 320 px.
pub fn update_dances(actors: &mut BTreeMap<i32, Player>, db: &ItemDatabase, dt: f32) {
    let mut dancers = Vec::new();
    for (&id, player) in actors.iter().filter(|(_, p)| p.pose.emote() == Some(Emote::Dance)) {
        let looks = player.looks();
        for (slot, item) in DANCE_ITEMS.into_iter().filter(|&(slot, item)| looks[slot] == item) {
            let tiles = db.records.get(item as usize).and_then(|i| i.extension_v10).map_or(0, |v| v[0]);
            dancers.push(Dancer { id, at: player.center_point(), range: tiles as f32 * 32., master: slot == HAT });
        }
    }
    for (&id, player) in actors.iter_mut() {
        let at = player.center_point();
        let distance = |d: &Dancer| (d.at[0] - at[0]).hypot(d.at[1] - at[1]);
        let near = dancers.iter().any(|d| d.id != id && distance(d) < d.range);
        if player.local {
            let music = dancers.iter().any(|d| d.master && (d.id == id || distance(d) < 320.));
            if music != player.body.dance.music {
                player.body.dance.music = music;
                crate::sound::force_music(music);
                let hat = db.records.get(DANCE_MASTER as usize).map(|i| String::from_utf8_lossy(&i.extra_file));
                match hat.filter(|_| music) {
                    Some(file) if !file.is_empty() => crate::sound::play_music(&file, 0),
                    _ => crate::sound::stop_music(),
                }
            }
        }
        let dancing = player.pose.emote() == Some(Emote::Dance);
        let idle = player.pose.state == AnimationState::Idle && player.pose.interaction.is_none();
        let affected = player.body.dance.affected > 0.;
        let still = player.velocity == [0.; 2] && player.grounded && !player.dead && !player.extra.seat.sitting;
        let dance = &mut player.body.dance;
        dance.been &= near;
        if near && still && (idle || affected) {
            dance.affected += dt;
            if idle && dance.affected > 3. && !dance.been {
                dance.been = true;
                player.pose.act(b"/dance");
            }
        } else if affected {
            dance.affected = 0.;
            if dancing {
                player.pose.state = AnimationState::Idle;
            }
        }
    }
}

#[cfg(test)]
#[path = "body_effects_tests.rs"]
mod tests;
