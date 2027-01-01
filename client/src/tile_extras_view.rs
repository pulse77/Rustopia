// SPDX-License-Identifier: MIT
//! Looks of single blocks that `WorldRenderer::DrawTile` (5.63 `14045da90`) handles on its own,
//! and effects blocks leave behind: death trap walls (`14046100e`), deadly blocks that show who
//! they caught (`140460757`), counting clouds (`140467bd0`), the silkworm (`14045d110`), the
//! haunted portrait (`140473920`), guild emblems (`1404734d0`), the doppelganger projector
//! (`14051c620`) and tiles broken with special clothes (`1403bf840`). Names from 5.43.
//! Emitters of the later particle system are not drawn.
use crate::{
    assets::TextureData,
    avatar::{Camera, Player, Players},
    avatar_render::color,
    emotes::Rand,
    items::{ItemDatabase, ItemInfo},
    particles::Add,
    pets::silkworm::{Pose, Worm},
    render::{Canvas, Rect},
    world::{Tile, TileExtra, World},
};
use std::{collections::HashMap, time::Duration};

/// `Tile::IsDeathTrapWall` `140699e70`.
const DEATH_TRAP_WALLS: [u16; 2] = [6154, 8528];
/// `IsDeadlyBlockWithEffectsOnDeath` `1406689f0` lists these two.
const DEMON_CRYSTAL: u16 = 5274;
const NAVAL_MINE: u16 = 6994;
const COUNTING_CLOUD: u16 = 9346;
/// Seen only by players who hold [`ANGELIC_HAND`].
const HIDDEN_BLOCK: u16 = 9358;
const ANGELIC_HAND: u16 = 9356;
const HAUNTED_PORTRAIT: u16 = 10192;
const SILKWORM: u16 = 3316;
const GUILD_LOCK: u16 = 5814;
const PROJECTOR: u16 = 7580;
pub const VAMPIRE_BED: u16 = 14870;

/// VampireBed.xml: the empty bed, and the lid drawn over a sleeper. The overlay's left middle is
/// 16 px below the tile's top, so the lid covers the tile exactly.
const OPEN_COFFIN: [u32; 2] = [23, 30];
pub const COFFIN_LID: (&str, [u32; 2]) = ("game/tiles_page16.rttex", [20, 31]);

const CARDS_SHEET: &str = "game/tiles_gch.rttex";
const DEMON_SHEET: &str = "game/tiles_page9.rttex";
const EYES_SHEET: &str = "game/particles6.rttex";

/// Tile flag: switched on.
const ON: u16 = 0x40;
/// META_PE_SHRAPNEL_BOOM: pieces of the item in `value`.
const SHRAPNEL: i32 = 0x61;
/// A wall shows its new state this long after the switch.
const WALL_DELAY: u32 = 200;
/// Gap between two copies of one avatar, `SetDuplicatedGuyTimer`.
const TWIN_GAP: u32 = 400;
/// Seconds: a full day and the age a silkworm dies at.
const DAY: u32 = 86_400;
const WORM_LIFE: u32 = 20 * DAY;

/// The block that shows the death of another player (`NetAvatar::OnKilled` 14050ee60): the one
/// under the middle, else one around it that the body, 6 px larger on each side, touches.
pub fn tile_of_death(world: &World, player: &Player) -> Option<[i32; 2]> {
    let middle = [0, 1].map(|i| ((player.position[i] + player.size[i] * 0.5) / 32.).floor() as i32);
    let shows = |at: [i32; 2]| {
        crate::interaction::index(world, at)
            .is_ok_and(|i| matches!(world.tiles[i].foreground, DEMON_CRYSTAL | NAVAL_MINE))
    };
    let touches = |at: [i32; 2]| {
        (0..2).all(|i| {
            let edge = at[i] as f32 * 32.;
            player.position[i] - 6. < edge + 32. && edge < player.position[i] + player.size[i] + 6.
        })
    };
    if shows(middle) {
        return Some(middle);
    }
    let around = (-1..2).flat_map(|x| (-1..2).map(move |y| [middle[0] + x, middle[1] + y]));
    around.into_iter().find(|&at| shows(at) && touches(at))
}

/// Sheets these blocks need besides their own.
pub fn sheets(world: &World) -> Vec<&'static str> {
    [
        (COUNTING_CLOUD, CARDS_SHEET),
        (DEMON_CRYSTAL, DEMON_SHEET),
        (HAUNTED_PORTRAIT, EYES_SHEET),
        (SILKWORM, crate::pets::silkworm::SHEET),
    ]
    .into_iter()
    .filter(|(id, _)| world.tiles.iter().any(|t| t.foreground == *id))
    .map(|(_, sheet)| sheet)
    .collect()
}

/// Whether the block may leave part of its cell open although its usual frame is solid.
pub fn uncovers(id: u16) -> bool {
    DEATH_TRAP_WALLS.contains(&id)
        || matches!(id, COUNTING_CLOUD | HIDDEN_BLOCK | HAUNTED_PORTRAIT | SILKWORM | VAMPIRE_BED | crate::seat_details::HIDING_HORSE)
}

/// PE_DUPLICATED_GUY (0x10b): a copy of an avatar next to it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Twin {
    net_id: i32,
    at: [f32; 2],
    life: f32,
    scale: f32,
}
impl Twin {
    /// `Particle::Update` `14085972a`: it shrinks in its last tenth of a second.
    fn update(&mut self, dt: f32) -> bool {
        self.life -= dt;
        if self.life <= 0.1 {
            self.scale -= dt * 2.;
        }
        self.life > 0. && self.scale > 0.
    }
}

#[derive(Clone, Copy, Debug)]
struct Wall {
    on: bool,
    /// `m_stateChangedTime`; nothing until the wall switches in front of us.
    changed: Option<u32>,
}

/// What the blocks remember between frames.
#[derive(Default)]
pub struct Extras {
    walls: HashMap<usize, Wall>,
    /// When `Tile::DeathByMe` `140694870` last marked a tile.
    deaths: HashMap<usize, u32>,
    twins: Vec<Twin>,
    /// Until when an avatar gets no new copy.
    timers: HashMap<i32, u32>,
    rand: Rand,
}

/// One foreground tile as DrawTile gets it.
pub struct Place<'a> {
    pub tile: &'a Tile,
    pub item: &'a ItemInfo,
    pub index: usize,
    /// Tile column and row.
    pub cell: [usize; 2],
    pub rect: Rect,
    pub tint: [u8; 4],
    pub flipped: bool,
    pub shadow: bool,
    pub now: Duration,
}
impl Place<'_> {
    fn sprite(&self, c: &mut Canvas, sheet: &TextureData, cell: [u32; 2], tint: [u8; 4]) {
        self.sprite_at(c, sheet, cell, [0., 0.], tint, self.flipped);
    }
    /// A 32 px cell, moved by `by` pixels at zoom 1.
    fn sprite_at(&self, c: &mut Canvas, sheet: &TextureData, cell: [u32; 2], by: [f32; 2], tint: [u8; 4], flip: bool) {
        let src = Rect { x: cell[0] as f32 * 32., y: cell[1] as f32 * 32., w: 32., h: 32. };
        if src.x + 32. > sheet.original_width as f32 || src.y + 32. > sheet.original_height as f32 {
            return;
        }
        let r = &self.rect;
        let scale = r.w / 32.;
        let dst = Rect { x: r.x + by[0] * scale, y: r.y + by[1] * scale, w: r.w, h: r.h };
        c.blit_oriented(sheet, src, dst, tint, false, flip);
    }
}

impl Extras {
    /// Once per frame. `deaths` are the tiles where somebody died since the last call.
    /// Returns particles to add.
    pub fn advance(
        &mut self,
        dt: f32,
        ms: u32,
        world: &World,
        players: &Players,
        deaths: &[[i32; 2]],
    ) -> Vec<(i32, [f32; 2], Add)> {
        self.track_walls(world, ms);
        let mut out = Vec::new();
        for &[x, y] in deaths {
            let (Ok(column), Ok(row)) = (usize::try_from(x), usize::try_from(y)) else { continue };
            if column >= world.width as usize {
                continue;
            }
            let index = row * world.width as usize + column;
            match world.tiles.get(index).map(|t| t.foreground) {
                Some(DEMON_CRYSTAL) => {
                    self.deaths.insert(index, ms);
                }
                Some(NAVAL_MINE) => out.push((
                    SHRAPNEL,
                    [x as f32 * 32. + 16., y as f32 * 32. + 16.],
                    Add { value: f32::from(NAVAL_MINE), ..Add::default() },
                )),
                _ => {}
            }
        }
        self.deaths.retain(|index, _| world.tiles.get(*index).is_some_and(|t| t.foreground == DEMON_CRYSTAL));
        if dt.is_finite() && dt > 0. {
            self.twins.retain_mut(|t| t.update(dt));
        }
        self.project(ms, world, players);
        out
    }

    fn track_walls(&mut self, world: &World, ms: u32) {
        let is_wall = |t: &Tile| DEATH_TRAP_WALLS.contains(&t.foreground);
        self.walls.retain(|index, _| world.tiles.get(*index).is_some_and(is_wall));
        for (index, tile) in world.tiles.iter().enumerate().filter(|(_, t)| is_wall(t)) {
            let on = tile.flags & ON != 0;
            let wall = self.walls.entry(index).or_insert(Wall { on, changed: None });
            if wall.on != on {
                *wall = Wall { on, changed: Some(ms) };
            }
        }
    }

    /// `ProcessTileWeAreOverLocalOrNot_CheckDoppelgangerProjector` `14051c620`: any avatar over
    /// the projector gets copies.
    fn project(&mut self, ms: u32, world: &World, players: &Players) {
        self.timers.retain(|id, _| players.actors.contains_key(id));
        for (&net_id, player) in &players.actors {
            let [x, y] = player.center_point().map(|v| (v / 32.).floor());
            if !(0. ..world.width as f32).contains(&x) || !(0. ..world.height as f32).contains(&y) {
                continue;
            }
            let index = y as usize * world.width as usize + x as usize;
            if world.tiles.get(index).is_none_or(|t| t.foreground != PROJECTOR)
                || self.timers.get(&net_id).is_some_and(|until| ms <= *until)
            {
                continue;
            }
            self.timers.insert(net_id, ms.saturating_add(TWIN_GAP));
            // Particle::Init `1408425df`: beside the avatar or above it, never lower.
            let at = [
                player.position[0] + self.rand.float(-32., 32.),
                player.position[1] + self.rand.float(-32., 0.),
            ];
            self.twins.push(Twin { net_id, at, life: 1., scale: 1. });
        }
    }

    /// Changes the frame of a foreground tile where DrawTile overrides it.
    pub fn frame(&self, index: usize, tile: &Tile, item: &ItemInfo, ms: u32, frame: &mut [u32; 2]) {
        match tile.foreground {
            // Both blink every 200 ms, whatever the item's own interval.
            DEMON_CRYSTAL | NAVAL_MINE => {
                *frame = [u32::from(item.texture_x) + (ms / 200 & 1), u32::from(item.texture_y)];
            }
            VAMPIRE_BED => *frame = OPEN_COFFIN,
            id if DEATH_TRAP_WALLS.contains(&id) => {
                let changed = self.walls.get(&index).and_then(|w| w.changed);
                frame[0] += wall_cells(tile.flags & ON != 0, changed.map(|at| ms.wrapping_sub(at)), item.audio_volume);
            }
            _ => {}
        }
    }

    /// Blocks that DrawTile draws in another way altogether. True when the tile is finished.
    pub fn draw_tile(
        &self,
        c: &mut Canvas,
        textures: &HashMap<String, TextureData>,
        camera: &Camera,
        players: &Players,
        place: &Place,
    ) -> bool {
        match place.tile.foreground {
            HIDDEN_BLOCK => players.local().is_none_or(|p| p.clothing[5] != ANGELIC_HAND),
            COUNTING_CLOUD => {
                let Some(sheet) = textures.get(CARDS_SHEET) else { return false };
                let Some(cells) = cards(place.tile, place.now, sheet.original_width / 32) else { return false };
                for cell in cells {
                    place.sprite(c, sheet, cell, place.tint);
                }
                true
            }
            HAUNTED_PORTRAIT if !place.shadow => portrait(c, textures, players, place),
            SILKWORM => silkworm(c, textures, camera, place),
            crate::seat_details::HIDING_HORSE => crate::seat_details::horse_is_shut(players.actors.values(), place.cell),
            _ => false,
        }
    }

    /// What goes over a finished foreground tile. Not for the shadow pass.
    pub fn draw_over(&self, c: &mut Canvas, textures: &HashMap<String, TextureData>, db: &ItemDatabase, place: &Place) {
        let ms = place.now.as_millis() as u32;
        if place.tile.foreground == DEMON_CRYSTAL
            && let Some(&death) = self.deaths.get(&place.index)
            && ms.wrapping_sub(death) <= place.item.audio_volume
            && let Some(sheet) = textures.get(DEMON_SHEET)
        {
            // `1404609ac`: the demon bobs above the crystal.
            let up = 8. + 6. * crate::world_view::sin_pulse_by_ms(place.now, 2000.);
            place.sprite_at(c, sheet, [2 + (ms / 200 & 1), 5], [0., -up], [255; 4], false);
        }
        emblem(c, textures, db, place);
    }

    /// `ParticleSystem::RenderBackground`: the copies stand behind the tiles, each with its shadow.
    pub fn draw_twins(
        &self,
        c: &mut Canvas,
        textures: &HashMap<String, TextureData>,
        camera: &Camera,
        players: &Players,
        db: &ItemDatabase,
        now: Duration,
    ) {
        for twin in &self.twins {
            let Some(player) = players.actors.get(&twin.net_id) else { continue };
            let feet = [twin.at[0] + 16., twin.at[1] + 32.];
            let mut copy = player.clone();
            copy.position = [feet[0] - player.size[0] * 0.5, feet[1] - player.size[1]];
            crate::avatar_render::draw_pass(c, textures, camera, &copy, db, true, now);
            crate::avatar_render::draw_copy(c, textures, camera, player, db, feet, twin.scale, now);
        }
    }
}

/// Cells added to a death trap wall: it opens its closed look for the item's effect time after a
/// switch, starting 200 ms late, and is hidden while off.
fn wall_cells(on: bool, since: Option<u32>, effect_time: u32) -> u32 {
    let moving = since.is_some_and(|t| t > WALL_DELAY && t <= effect_time.saturating_add(WALL_DELAY));
    if moving || on { 0 } else { 2 }
}

/// `DrawTile_CheckPlayingCardsInFront` `140467bd0`: state 1 shuffles, state 2 shows the card and
/// suit of its number. Extra 75 is the state and the number as text.
fn cards(tile: &Tile, now: Duration, columns: u32) -> Option<Vec<[u32; 2]>> {
    let Some(TileExtra::Known { kind: 75, bytes }) = &tile.extra else { return None };
    let state = word(bytes, 0)?;
    let columns = columns.max(1);
    match state {
        1 => {
            let n = (now.as_millis() / 100 % 10) as u32;
            Some(vec![[n % columns, n / columns]])
        }
        2 => {
            let (text, _) = text(bytes, 4)?;
            let n: u32 = std::str::from_utf8(text).ok().and_then(|t| t.trim().parse().ok()).unwrap_or(0);
            let (card, suit) = (n % 20, n / 20);
            Some(vec![[card % columns, card / columns], [suit % columns, suit / columns + 2]])
        }
        _ => None,
    }
}

/// `RenderHauntedPortrait` `140473920`: it wakes while someone is near and looks at them.
fn portrait(c: &mut Canvas, textures: &HashMap<String, TextureData>, players: &Players, place: &Place) -> bool {
    let path = format!("game/{}", String::from_utf8_lossy(&place.item.texture));
    let Some(sheet) = textures.get(&path) else { return false };
    let centre = place.cell.map(|v| v as f32 * 32. + 16.);
    let seen = near(centre, players.actors.values().map(|p| p.center_point()));
    let cell = [u32::from(place.item.texture_x) + u32::from(seen.is_some()), u32::from(place.item.texture_y)];
    place.sprite(c, sheet, cell, place.tint);
    if let (Some(player), Some(eyes)) = (seen, textures.get(EYES_SHEET)) {
        for by in eye_offsets(centre, player) {
            place.sprite_at(c, eyes, [9, 1], by, [255; 4], false);
        }
    }
    true
}

/// `GetFirstPlayerInRange` `14054dd00` with 5 tiles: half a tile more, between centres.
fn near(centre: [f32; 2], mut players: impl Iterator<Item = [f32; 2]>) -> Option<[f32; 2]> {
    players.find(|p| (p[0] - centre[0]).hypot(p[1] - centre[1]) <= 5.5 * 32.)
}

/// Where the two pupils go from the tile's centre.
fn eye_offsets(centre: [f32; 2], player: [f32; 2]) -> [[f32; 2]; 2] {
    let to = [player[0] - centre[0], player[1] - centre[1]];
    let far = to[0].hypot(to[1]);
    let look = if far > 0. { to.map(|v| v / far * 2.5) } else { [0.; 2] };
    [-4., 4.].map(|side| [2. + side + look[0], -5. + look[1]])
}

/// `DrawSilkwormTile` `14045d110`.
fn silkworm(c: &mut Canvas, textures: &HashMap<String, TextureData>, camera: &Camera, place: &Place) -> bool {
    let Some((worm, body, ready)) = worm(place.tile, place.cell, place.now) else { return false };
    let Some(sheet) = textures.get(crate::pets::silkworm::SHEET) else { return false };
    let mut at = place.cell.map(|v| v as f32 * 32. + 16.);
    let mut draw = |at, forced| crate::pets::silkworm::draw(c, sheet, camera, &worm, at, body, forced, place.now);
    if place.shadow {
        at = [at[0] - 4., at[1] + 4.];
        draw(at, Some(place.tint));
        return true;
    }
    if ready {
        // A trembling glow behind a worm with silk (`14045c4fb`).
        let mut rand = Rand::seeded(place.now.as_millis() as u32 ^ place.index as u32);
        let glow = [at[0] + rand.float(-2., 2.), at[1] + rand.float(-2., 2.)];
        draw(glow, Some(color(0x00ff_ff80)));
    }
    draw(at, None);
    true
}

/// The worm in extra 31, its colour and whether it has silk. Ages and meals run on like
/// `TileExtra::FinalizeGrowth` does.
fn worm(tile: &Tile, [column, row]: [usize; 2], now: Duration) -> Option<(Worm, [u8; 4], bool)> {
    let Some(TileExtra::Known { kind: 31, bytes }) = &tile.extra else { return None };
    let flags = *bytes.first()?;
    let (_, at) = text(bytes, 1)?;
    let get = |offset| word(bytes, at + offset);
    let pose = match *bytes.get(at + 12)? {
        1 => Pose::Rise,
        2 => Pose::Dance,
        3 => Pose::Fall,
        _ => Pose::Crawl,
    };
    let passed = if flags & 1 != 0 { 0 } else { now.saturating_sub(tile.received_at).as_secs() as u32 };
    let age = get(0)?.saturating_add(passed);
    let (food, water, ill) = (get(13)?, get(17)?, get(25)?);
    let hungry = passed.saturating_sub(food.min(water));
    let ill = if ill == 0 { hungry } else { ill.saturating_add(passed) };
    let dead = flags & 1 != 0 || ill > DAY || age > WORM_LIFE;
    // It turns round every ten seconds; a dead one keeps its side.
    let turn = (now.as_millis() as u32).wrapping_add(column as u32 * 1000 + row as u32 * 1500) % 20_000;
    let worm = Worm {
        age,
        food: food.saturating_sub(passed),
        water: water.saturating_sub(passed),
        sick: ill != 0,
        dead,
        left: if dead { flags & 0x20 != 0 } else { turn < 10_000 },
        pose,
        scale: 1.,
        speed: worm_speed(age, ill != 0, pose == Pose::Rise),
        trim: false,
    };
    Some((worm, color(get(21)?), flags & 3 == 2))
}

/// The speed DrawSilkworm picks when it gets -1 (`14045c629`): old and ill worms are slow.
fn worm_speed(age: u32, sick: bool, rising: bool) -> f32 {
    let mut speed = 1.5 - age as f32 / WORM_LIFE as f32 * 1.25;
    if sick {
        speed *= 0.25;
    }
    if rising {
        speed *= 1.5;
    }
    speed.clamp(0., 1.5)
}

/// `RenderGuildEmblem` `1404734d0`: level marks on the Guild Lock, and the guild's two items.
fn emblem(c: &mut Canvas, textures: &HashMap<String, TextureData>, db: &ItemDatabase, place: &Place) {
    let Some([_, emblem, level, shown]) = guild(place.tile, db) else { return };
    let clear = place.tint[3] > 0xe0;
    if place.tile.foreground == GUILD_LOCK {
        let path = format!("game/{}", String::from_utf8_lossy(&place.item.texture));
        if let Some(sheet) = textures.get(&path) {
            let [frame, star] = level_cells(level);
            place.sprite(c, sheet, [frame, 0], place.tint);
            if clear {
                place.sprite(c, sheet, [star, 0], place.tint);
            }
        }
    }
    if emblem == 0 || shown == 0 || !clear {
        return;
    }
    let scale = place.rect.w / 32.;
    let centre = [place.rect.x + 16. * scale, place.rect.y + 18. * scale];
    for (id, k) in emblem_items(emblem) {
        let Some(item) = db.records.get(id as usize) else { continue };
        let size = 32. * scale * k;
        let r = Rect { x: centre[0] - size * 0.5, y: centre[1] - size * 0.5, w: size, h: size };
        crate::tile_visuals::draw_icon(c, textures, item, r);
    }
}

/// Columns of the Guild Lock's frame and of the mark for its level.
fn level_cells(level: u32) -> [u32; 2] {
    let frame = match level {
        0..=5 => 4,
        6..=10 => 5,
        _ => 6,
    };
    [frame, if level % 5 == 0 { 11 } else { level % 5 + 6 }]
}

/// The emblem's items and their sizes, back to front. The high half is the back one.
fn emblem_items(emblem: u32) -> Vec<(u32, f32)> {
    match [emblem >> 16, emblem & 0xffff] {
        [0, only] => vec![(only, 0.45)],
        [back, front] => vec![(back, 0.45), (front, 0.45 * 0.6)],
    }
}

/// guildID, guildEmblem, guildLevel and displayGuildEmblem of a guild block.
fn guild(tile: &Tile, db: &ItemDatabase) -> Option<[u32; 4]> {
    if !crate::world::is_guild_item(db, tile.foreground) {
        return None;
    }
    match tile.extra.as_ref()? {
        TileExtra::Lock(lock) => lock.guild.as_ref().map(|g| g.fields),
        TileExtra::Door { guild, .. } | TileExtra::Sign { guild, .. } => guild.as_ref().map(|g| g.fields),
        // The reader leaves a flag byte and the four words at the end.
        TileExtra::Known { bytes, .. } => {
            let at = bytes.len().checked_sub(16)?;
            Some([word(bytes, at)?, word(bytes, at + 4)?, word(bytes, at + 8)?, word(bytes, at + 12)?])
        }
        _ => None,
    }
}

/// `AvatarRenderData::OnDestroyedTile` `1403bf840`, the parts this client can show: what a tile
/// broken by a player who holds `hand` adds, and the sound at that player.
pub fn broken(hand: u16) -> (Option<(i32, Add)>, Option<&'static str>) {
    match hand {
        // Candy Cane Scythe: pieces of item 1358.
        10498 => (Some((SHRAPNEL, Add { value: 1358., ..Add::default() })), None),
        // Mjolnir.
        7650 => (None, Some("audio/thunderclap.wav")),
        _ => (None, None),
    }
}

fn word(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at.checked_add(4)?)?.try_into().ok()?))
}

/// A length-prefixed string and where the bytes after it start.
fn text(bytes: &[u8], at: usize) -> Option<(&[u8], usize)> {
    let n = u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?) as usize;
    let end = at + 2 + n;
    Some((bytes.get(at + 2..end)?, end))
}

#[cfg(test)]
#[path = "tile_extras_view_tests.rs"]
mod tests;
