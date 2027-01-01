// SPDX-License-Identifier: MIT
//! The music a world makes: Sheet Music and Audio Racks, boom boxes, players with instruments
//! and worn items that bring their own song.
//!
//! 5.43 WorldRenderer: `OnUpdate` 140ad4a00 (song clock), `FindMusic`, `AdvanceSong` (5.63
//! 140455fb0), `PickNoteFromY`, `PlaySuperMusic` (5.63 140471f30), `AddHumanMusicSource`
//! 140abec70 and the closest-music part of `OnRender`; `GameLogicComponent::PlaySoundAsMusic`;
//! `WorldAudio::Update` 140ab6430. The note tiles, rows and files were checked in 5.63; the
//! other parts come from 5.43.
use crate::{
    avatar::{Player, Players},
    clothing::custom::EQ_AURA,
    emotes::Emote,
    item_renderer::Tune,
    items::ItemDatabase,
    sound::{self, AudioObject, MusicChange, WorldAudio},
    world::{Tile, TileExtra, World},
};
use std::collections::BTreeMap;

/// Tile rows that sound together.
const STAFF: usize = 14;
const REPEAT_BEGIN: u16 = 0x1220;
const REPEAT_END: u16 = 0x1222;
/// Item types.
pub const NOTE: u8 = 28;
const AUDIO_RACK: u8 = 99;
const BOOM_BOXES: [u8; 2] = [12, 122];
/// Flags of the world lock: its "disable music" and "disable music rendering" boxes.
const SILENT: u8 = 0x10;
const UNSEEN: u8 = 0x20;
/// How long a player's music goes on after they stop.
const HUMAN_MS: u32 = 1500;
const ROYAL_MAESTRO: u16 = 14888;

/// A note to play once, with its share of the music volume.
#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub file: String,
    pub loudness: f32,
}
impl Note {
    /// `PlaySoundAsMusic`: Windows plays notes at half volume, and the bass lower still.
    pub fn volume(&self, music: f32) -> f32 {
        let bass = if self.file.contains("bass_") { 0.7 } else { 1. };
        (self.loudness * music).min(1.) * 0.5 * bass
    }
}

/// `PickNoteFromY`.
pub fn pick_note(row: i32, shift: i32, drum: bool) -> i32 {
    const NOTES: [i32; STAFF] = [24, 22, 20, 18, 17, 15, 13, 12, 10, 8, 6, 5, 3, 1];
    let row = row.rem_euclid(STAFF as i32);
    if drum { row.saturating_add(shift).rem_euclid(7) } else { NOTES[row as usize].saturating_add(shift).clamp(0, 25) }
}

/// The instrument of a note block, and how far it raises the note.
fn block(background: u16) -> Option<(&'static str, i32)> {
    let natural = match background {
        0x19e..=0x1a2 => ("piano", 0x19e),
        0x1a4..=0x1a8 => ("bass", 0x1a4),
        0x1aa => ("drum", 0x1aa),
        0x1060 => ("spooky", 0x1060),
        0x14fa => ("festive", 0x14fa),
        0x121a..=0x121e => ("sax", 0x121a),
        0x165e..=0x1662 => ("flute", 0x165e),
        0x178e..=0x1792 => ("spanish_guitar", 0x178e),
        0x1a98..=0x1a9c => ("violin", 0x1a98),
        0x1c32..=0x1c36 => ("lyre", 0x1c32),
        0x2920..=0x2924 => ("electric_guitar", 0x2920),
        0x2a4c..=0x2a50 => ("mexican_trumpet", 0x2a4c),
        _ => return None,
    };
    // The odd numbers in between are the blocks' seeds.
    Some((natural.0, match background - natural.1 {
        0 => 0,
        2 => 1,
        4 => -1,
        _ => return None,
    }))
}
fn note_file(instrument: &str, row: i32, shift: i32) -> String {
    format!("audio/notes/{instrument}_{}.wav", pick_note(row, shift, instrument == "drum"))
}

/// The staff row of a written note. Capital letters are the upper octave, and both start at A.
fn staff_row(letter: u8) -> Option<i32> {
    let code = i32::from(letter);
    Some(match letter {
        b'a'..=b'g' if code > 0x62 => 0x70 - code,
        b'a'..=b'g' => 0x69 - code,
        b'A'..=b'B' => 0x42 - code,
        b'C'..=b'G' => 0x49 - code,
        _ => return None,
    })
}
/// A sharp, a flat or a plain note.
fn shift(sign: u8) -> i32 {
    match sign {
        b'#' => 1,
        b'b' => -1,
        _ => 0,
    }
}

/// Volume and text of an Audio Rack (extra type 56).
fn rack<'a>(tile: &'a Tile, db: &ItemDatabase) -> Option<(i32, &'a [u8])> {
    if db.records.get(tile.foreground as usize)?.action != AUDIO_RACK {
        return None;
    }
    let Some(TileExtra::Known { kind: 56, bytes }) = &tile.extra else { return None };
    let length = usize::from(u16::from_le_bytes(bytes.get(..2)?.try_into().ok()?));
    let text = bytes.get(2..2 + length)?;
    let volume = i32::from_le_bytes(bytes.get(2 + length..6 + length)?.try_into().ok()?);
    (volume > 0).then_some((volume, text))
}

/// `PlaySuperMusic`: three characters a note, such as `PC#` or `Bg-`.
fn rack_notes(volume: i32, text: &[u8], out: &mut Vec<Note>) {
    let mut at = 0;
    while at < text.len() {
        if text[at] == b' ' {
            at += 1;
            continue;
        }
        let instrument = match text[at] {
            b'B' => "bass",
            b'D' => "drum",
            b'E' => "electric_guitar",
            b'F' => "flute",
            b'G' => "spanish_guitar",
            b'L' => "lyre",
            b'P' => "piano",
            b'S' => "sax",
            b'T' => "mexican_trumpet",
            b'V' => "violin",
            _ => return,
        };
        let (Some(&letter), Some(&shift)) = (text.get(at + 1), text.get(at + 2)) else { return };
        let Some(row) = staff_row(letter) else { return };
        out.push(Note { file: note_file(instrument, row, self::shift(shift)), loudness: volume as f32 / 100. });
        at += 3;
    }
}

/// Where the song of the note blocks is. Places are map indices in the top row of a band of 14.
#[derive(Debug)]
struct Song {
    start: i32,
    end: i32,
    position: i32,
    before: i32,
    clock: f32,
    search: f32,
    beat: f32,
    repeat_from: [i32; STAFF],
    repeated: [i32; STAFF],
}
impl Default for Song {
    fn default() -> Self {
        Self {
            start: -1,
            end: -1,
            position: -1,
            before: -1,
            clock: 0.,
            search: 0.,
            beat: 0.15,
            repeat_from: [0; STAFF],
            repeated: [0; STAFF],
        }
    }
}
impl Song {
    fn advance(&mut self, dt: f32, world: &World, db: &ItemDatabase, out: &mut Vec<Note>) {
        let lock = lock(world);
        let Some((_, access)) = lock.filter(|(flags, _)| flags & SILENT == 0) else {
            (self.start, self.position) = (-1, -1);
            return;
        };
        self.before = self.position;
        self.clock = (self.clock + dt).min(self.beat * 2.);
        if self.clock < self.beat {
            return;
        }
        self.step(world, db, out);
        self.clock -= self.beat;
        self.search -= self.beat;
        if self.search > 0. {
            return;
        }
        self.search += 3.;
        let (start, end) = find(world, db).unwrap_or((-1, -1));
        self.start = start;
        if start == -1 {
            (self.position, self.before) = (-1, -1);
            self.forget_repeats();
        } else {
            self.end = end;
            if self.position == -1 {
                (self.position, self.before) = (start, start);
            }
        }
        // The lock keeps the beats a minute as a negative player.
        let tempo = access.iter().find(|&&id| id < 0);
        self.beat = tempo.map_or(0.15, |&tempo| -60. / (tempo as f32 * 4.));
    }

    fn forget_repeats(&mut self) {
        (self.repeat_from, self.repeated) = ([0; STAFF], [0; STAFF]);
    }

    fn step(&mut self, world: &World, db: &ItemDatabase, out: &mut Vec<Note>) {
        if [self.start, self.end, self.position].contains(&-1) {
            return;
        }
        let width = world.width as i32;
        let (top, column) = ((self.position / width) as usize, (self.position % width) as usize);
        let mut jump = None;
        for i in 0..STAFF {
            let index = (top + i) * world.width as usize + column;
            let Some(tile) = world.tiles.get(index) else { break };
            if let Some((instrument, shift)) = block(tile.background) {
                out.push(Note { file: note_file(instrument, (top + i) as i32, shift), loudness: 1. });
            }
            if let Some((volume, text)) = rack(tile, db) {
                rack_notes(volume, text, out);
            }
            if tile.background == REPEAT_BEGIN {
                self.repeat_from[i] = self.position;
            } else if tile.background == REPEAT_END && jump.is_none() && self.repeated[i] < index as i32 {
                jump = Some(self.repeat_from[i]);
                self.repeated[i] = index as i32;
            }
        }
        self.position = jump.map_or(self.position, |to| (to - 1).max(self.start - 1)) + 1;
        if jump.is_some() {
            for i in 0..STAFF {
                if self.position < self.repeat_from[i] {
                    (self.repeat_from[i], self.repeated[i]) = (0, 0);
                }
            }
        } else if self.position % width == 0 {
            self.position = (self.position / width + STAFF as i32 - 1) * width;
        }
        if self.end < self.position {
            self.position = self.start;
            self.forget_repeats();
        }
    }
}

/// Flags and access list of the world lock.
fn lock(world: &World) -> Option<(u8, &[i32])> {
    match &world.tiles.get(world.world_lock?)?.extra {
        Some(TileExtra::Lock(lock)) => Some((lock.flags, &lock.access)),
        _ => None,
    }
}

/// `FindMusic`: the first and the last column with a note.
fn find(world: &World, db: &ItemDatabase) -> Option<(i32, i32)> {
    let [width, height] = [world.width as usize, world.height as usize];
    let sounds = |tile: &Tile| {
        block(tile.background).is_some()
            || matches!(tile.background, REPEAT_BEGIN | REPEAT_END)
            || rack(tile, db).is_some()
    };
    let mut columns = (0..height).step_by(STAFF).flat_map(|top| (0..width).map(move |column| (top, column)));
    let has = |&(top, column): &(usize, usize)| {
        (top..height.min(top + STAFF)).any(|row| world.tiles.get(row * width + column).is_some_and(sounds))
    };
    let first = columns.find(has)?;
    let last = columns.filter(has).last().unwrap_or(first);
    Some([first, last].map(|(top, column)| (top * width + column) as i32).into())
}

/// Who plays what, as the worn items say. Later calls of `AddHumanMusicSource` replace earlier
/// ones, so only the last of a player counts.
fn human(player: &Player) -> Option<u16> {
    let looks = player.looks();
    let [hat, _, _, shoes, face, hand, back, ..] = looks;
    let emote = player.pose.emote();
    let dances = matches!(emote, Some(Emote::Dance | Emote::Dab | Emote::Floss | Emote::March));
    let punches = player.pose.interaction.as_ref().filter(|a| !a.build && !a.retracting);
    let mut source = None;
    if !player.invisible {
        let chain = || {
            [(hand, 0xce4), (shoes, 0x1a7c), (back, 0xdb8), (back, 0x1df6), (face, 0x25bc)]
                .into_iter()
                .find_map(|(worn, item)| (worn == item).then_some(item))
        };
        source = match emote {
            Some(Emote::Dance) => match hand {
                0x622 | 0x6ae | 0x6b0 | 0x179c | 0x291e | 0x32c0 | 0x6b2 | 0x1224 | 0x1c4e => None,
                0x2592 | 0x2a40 | 0x2594 | 0x1f3c => Some(hand),
                // The Dubstep Shoes are silent in this dance, and another instrument sings.
                _ => chain().filter(|&item| item != 0x1a7c).or((hand == 0x32be).then_some(0x32be)),
            },
            Some(Emote::Dab) if face == 0x25bc => Some(face),
            Some(Emote::Floss) if instrument(hand) => (hand == 0x1f3c).then_some(hand),
            Some(Emote::Dab | Emote::Floss | Emote::March) => chain(),
            _ => None,
        };
    }
    if face == 0x10a4 {
        source = Some(face);
    }
    if punches.is_some_and(|a| a.weapon.kind == crate::weapon_punch::SONIC_WAVE) {
        source = Some(hand);
    }
    let changed = player.extra.item_transform != 0 || crate::clothing::transformations::pirate_ship(player);
    for (worn, items) in [(hat, SOUNDWAVE_HELMS), (shoes, [SYNTHWAVE_SHOES; 2])] {
        if items.contains(&worn) && dances && !changed {
            source = Some(worn);
        }
    }
    if player.custom.eq_item > 0 && looks.contains(&EQ_AURA) && (player.local || dances) {
        source = u16::try_from(player.custom.eq_item).ok();
    }
    if face == BEAT_BOX && (punches.is_some() || matches!(emote, Some(Emote::Dance | Emote::Floss))) {
        source = Some(face);
    }
    source
}
const SOUNDWAVE_HELMS: [u16; 2] = [13716, 13718];
const SYNTHWAVE_SHOES: u16 = 13940;
const BEAT_BOX: u16 = 11536;
/// Instruments whose own dance takes the place of `/dance2`.
fn instrument(hand: u16) -> bool {
    matches!(hand, 0x622 | 0x6ae | 0x6b0 | 0x179c | 0x291e | 0x32c0 | 0x6b2 | 0x1224 | 0x2592 | 0x1f3c)
}

/// The notes of the Musical Wings (5.43 `MusicalWingsRenderObject`): one for every tile the
/// wearer steps onto, and the tune while they dance or have just put the wings on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Piano {
    notes: Vec<u8>,
    volume: i32,
    /// Just put on: the tune plays once.
    fresh: bool,
    at: usize,
    since: f32,
    worn: f32,
    tile: Option<i32>,
}
impl Piano {
    /// `OnPianoWingsUpdate`.
    pub fn set(&mut self, notes: Vec<u8>, volume: f32, fresh: bool) {
        (self.notes, self.volume, self.fresh, self.at) = (notes, volume as i32, fresh, 0);
    }

    /// `PlayNotes`.
    fn play(&mut self, tune: bool, slow: bool, dt: f32) -> Option<Note> {
        if self.worn <= 1. {
            return None;
        }
        let loudness = if self.notes.is_empty() { 50 } else { self.volume } as f32 / 100.;
        if self.at >= self.notes.len() {
            self.fresh &= !tune;
            self.at = 0;
        }
        if self.notes.is_empty() {
            return None;
        }
        if tune && self.since <= if slow { 0.75 } else { 0.5 } {
            self.since += dt;
            return None;
        }
        self.at += self.notes[self.at..].iter().take_while(|&&c| c == b' ').count();
        let row = self.notes.get(self.at).copied().and_then(staff_row);
        self.at += 1;
        let shift = shift(self.notes.get(self.at).copied().unwrap_or(0));
        let row = row?;
        self.at += 1;
        self.since = 0.;
        Some(Note { file: note_file("piano", row, shift), loudness })
    }
}
const MUSICAL_WINGS: u16 = 10182;

/// `MusicalWingsRenderObject::Update`, for every wearer.
fn wings(player: &mut Player, world: &World, quiet: bool, dt: f32) {
    let looks = player.looks();
    if looks[6] != MUSICAL_WINGS {
        return;
    }
    let row_of = |y: f32| (y / 32.).floor() as i32 * world.width as i32;
    let column = ((player.position[0] + player.size[0] / 2.) / 32.).floor() as i32;
    let feet = player.position[1] + player.size[1];
    let (under, over) = (row_of(feet + 4.) + column, row_of(feet - 4.) + column);
    let dances = player.pose.emote() == Some(Emote::Dance);
    let covered = looks[1] == 0x2740 || player.state[0] & 1 << 16 != 0;
    let piano = &mut player.piano;
    piano.worn += dt;
    let tune = piano.fresh || dances;
    if piano.tile.is_none() || covered || player.pose.emote() == Some(Emote::Sleep) {
        piano.tile = Some(under);
    } else if !tune && (piano.tile == Some(under) || !player.grounded) {
        if !player.grounded {
            piano.tile = Some(over);
        }
    } else {
        piano.tile = Some(under);
        if quiet {
            player.notes.extend(piano.play(tune, looks[5] == 0x8e6, dt));
        }
    }
}

/// The note the Mexican Trumpet plays where it punches.
pub fn trumpet(player: &mut Player, target: [f32; 2]) {
    if player.looks()[5] == 0x2594 {
        let away = ((target[0] - player.position[0] - player.size[0] / 2.) / 32.) as i32;
        let file = note_file("mexican_trumpet", (target[1] / 32.) as i32, away - i32::from(player.facing_left));
        player.notes.push(Note { file, loudness: 1. });
    }
}

/// What `WorldMusic::advance` looks at.
pub struct Scene<'a> {
    pub dt: f32,
    pub ms: u32,
    pub world: &'a World,
    pub db: &'a ItemDatabase,
    pub players: &'a Players,
    /// Columns and rows on screen.
    pub view: [std::ops::Range<usize>; 2],
    /// The server chose the music (`play_music`).
    pub forced: bool,
}

#[derive(Debug, Default)]
pub struct WorldMusic {
    song: Song,
    /// File and volume of the nearest music.
    nearest: Option<(String, f32)>,
    /// Item, place and end of what a player plays.
    human: Option<(u16, [f32; 2], u32)>,
    audio: WorldAudio,
    /// Handles in `audio`, by player and rule.
    tunes: BTreeMap<(i32, usize), u32>,
    /// Volume of `audio`, as a share of the music volume.
    audible: Option<f32>,
    notes: Vec<Note>,
    changes: Vec<MusicChange>,
}
impl WorldMusic {
    /// `PlaySuperMusic`, notes and wings all keep quiet while other music plays.
    pub fn quiet(&self, forced: bool) -> bool {
        self.nearest.is_none() && !forced
    }
    /// Notes that players make themselves. Call before `advance`.
    pub fn wings(&self, players: &mut Players, world: &World, forced: bool, dt: f32) {
        let quiet = self.quiet(forced);
        players.actors.values_mut().for_each(|player| wings(player, world, quiet, dt));
    }
    pub fn advance(&mut self, scene: &Scene) {
        let quiet = self.quiet(scene.forced);
        let mut notes = Vec::new();
        self.song.advance(scene.dt, scene.world, scene.db, &mut notes);
        if quiet {
            self.notes.extend(notes);
        }
        self.worn_tunes(scene);
        for player in scene.players.actors.values() {
            if let Some(item) = human(player) {
                let feet = [player.position[0] + player.size[0] / 2., player.position[1] + player.size[1]];
                self.human = Some((item, feet, scene.ms.wrapping_add(HUMAN_MS)));
            }
        }
        let nearest = self.find_nearest(scene);
        let file = |music: &Option<(String, f32)>| music.as_ref().map(|(file, _)| file.clone());
        let (was, is) = (file(&self.nearest), file(&nearest));
        if was != is {
            self.changes.push(is.map_or(MusicChange::Stop, MusicChange::Start));
        }
        self.nearest = nearest;
    }

    /// Boom boxes on screen and the player who made music last. The server's music silences all.
    fn find_nearest(&mut self, scene: &Scene) -> Option<(String, f32)> {
        let local = scene.players.local()?.position;
        let distance = |at: [f32; 2]| (local[0] - at[0]).hypot(local[1] - at[1]);
        let text = |file: &[u8]| String::from_utf8_lossy(file).into_owned();
        let (mut best, mut least) = (None, 2e8);
        let [columns, rows] = scene.view.clone();
        for (row, column) in rows.flat_map(|row| columns.clone().map(move |column| (row, column))) {
            let Some(tile) = scene.world.tiles.get(row * scene.world.width as usize + column) else { continue };
            let Some(item) = scene.db.records.get(tile.foreground as usize) else { continue };
            // On, and not silenced.
            if !BOOM_BOXES.contains(&item.action) || tile.flags & 0x240 != 0x40 || item.extra_file.is_empty() {
                continue;
            }
            let away = distance([column as f32 * 32., row as f32 * 32.]);
            if away < least {
                (best, least) = (Some((text(&item.extra_file), 1.)), away);
            }
        }
        if let Some((item, at, end)) = self.human.filter(|_| !scene.forced) {
            let left = end.wrapping_sub(scene.ms) as i32;
            let mut volume = 1.;
            if distance(at) < least
                && let Some(item) = scene.db.records.get(usize::from(item))
            {
                volume = (left as f32 / 1000.).clamp(0., 1.);
                best = (!item.extra_file.is_empty()).then(|| (text(&item.extra_file), volume));
            }
            if left < 0 || volume <= 0. {
                self.human = None;
            }
        }
        best.filter(|_| !scene.forced)
    }

    /// `MusicSource` in the files of worn items.
    fn worn_tunes(&mut self, scene: &Scene) {
        let mut seen = BTreeMap::new();
        for (&id, player) in &scene.players.actors {
            for &tune in player.wardrobe.tunes() {
                seen.insert((id, std::ptr::from_ref::<Tune>(tune) as usize), (player, tune));
            }
        }
        let audio = &mut self.audio;
        self.tunes.retain(|key, handle| seen.contains_key(key) || !audio.remove(*handle));
        for (key, (player, tune)) in seen {
            let position = [player.position[0] + player.size[0] / 2., player.position[1] + player.size[1]];
            if let Some(object) = self.tunes.get(&key).and_then(|&handle| audio.get_mut(handle)) {
                object.position = position;
                continue;
            }
            // `GetMusicSourceItemForID`: the Royal Maestro plays the song of the chosen block.
            let chosen = (tune.item == ROYAL_MAESTRO).then_some(player.custom.maestro).filter(|&item| item > 0);
            let song = |id: usize| scene.db.records.get(id).map(|i| &i.extra_file).filter(|file| !file.is_empty());
            let named = chosen.and_then(|id| song(id as usize)).or_else(|| song(usize::from(tune.item)));
            let file = if tune.file.is_empty() {
                named.map_or_else(String::new, |file| String::from_utf8_lossy(file).into_owned())
            } else {
                tune.file.clone()
            };
            let object = AudioObject {
                position,
                file,
                looping: tune.looping,
                fade_out_ms: tune.fade_ms,
                range: tune.range,
                end_ms: 0,
            };
            self.tunes.insert(key, audio.add(object, scene.ms));
        }
        let Some(ear) = scene.players.local().map(Player::center_point) else { return };
        let (change, volume) = audio.update(ear, scene.ms, 1.);
        self.audible = volume;
        self.changes.extend(change);
    }

    /// Notes to play now.
    pub fn take_notes(&mut self) -> Vec<Note> {
        std::mem::take(&mut self.notes)
    }
    /// Music to start or stop, in order.
    pub fn take_changes(&mut self) -> Vec<MusicChange> {
        std::mem::take(&mut self.changes)
    }
    /// The share of the music volume that the music of this world plays with.
    pub fn volume(&self) -> f32 {
        self.nearest.as_ref().map(|(_, volume)| *volume).or(self.audible).unwrap_or(1.)
    }

    /// `MusicNoteIsOn`: the song is passing this note block, which then shows its next frame.
    pub fn lights(&self, world: &World, column: usize, row: usize) -> bool {
        let (width, band, column) = (world.width as i32, (row / STAFF) as i32, column as i32);
        let Song { start, position, before, .. } = self.song;
        start != -1
            && (before / width / STAFF as i32..=position / width / STAFF as i32).contains(&band)
            && (before % width..=position % width).contains(&column)
    }
    /// The tile at the top of the column that sounds, for the strip of light over it.
    pub fn strip(&self, world: &World) -> Option<[u32; 2]> {
        let position = u32::try_from(self.song.position).ok()?;
        Some([position % world.width, position / world.width])
    }
}

/// `MusicBlockRenderingIsEnabled`: the owner can hide the note blocks from visitors.
pub fn hidden(world: &World) -> bool {
    lock(world).is_some_and(|(flags, _)| flags & UNSEEN != 0)
}
/// `m_ownershipStatus`: the local player owns the world or has its key.
pub fn has_key(world: &World, user: Option<i32>) -> bool {
    let lock = world.world_lock.and_then(|index| world.tiles.get(index)?.extra.as_ref());
    lock.is_some_and(|lock| lock.permits_viewer(&world.adventure.access.viewer(user), 0))
}

/// Plays a change on the music channel.
pub fn play(change: MusicChange) {
    match change {
        MusicChange::Start(file) => sound::play_music(&file, 0),
        MusicChange::Stop => sound::stop_music(),
    }
}

#[cfg(test)]
#[path = "world_music_tests.rs"]
mod tests;
