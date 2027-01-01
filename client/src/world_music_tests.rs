// SPDX-License-Identifier: MIT
//! Every world and song here is made up; none comes from the game.
use super::*;
use crate::world::LockData;

const PIANO: u16 = 0x19e;
const SHARP_BASS: u16 = 0x1a6;
const DRUM: u16 = 0x1aa;

/// An empty 20x30 world whose lock has these flags and this access list, and a local player.
struct Stage {
    world: World,
    db: ItemDatabase,
    players: Players,
    music: WorldMusic,
    ms: u32,
    forced: bool,
}
impl Stage {
    fn new(flags: u8, access: &[i32]) -> Self {
        let (mut world, mut db, mut player) = crate::avatar::tests::scene();
        let mut tile = world.tiles[0].clone();
        (tile.foreground, tile.background, tile.flags, tile.extra) = (0, 0, 0, None);
        (world.width, world.height, world.tiles) = (20, 30, vec![tile; 600]);
        let blank = db.records[1].clone();
        db.records.resize(0x2b00, blank);
        db.records.iter_mut().for_each(|item| (item.action, item.extra_file) = (0, Vec::new()));
        let access = access.to_vec();
        world.tiles[599].extra =
            Some(TileExtra::Lock(LockData { modern_tail: None, flags, owner: 7, access, guild: None }));
        world.world_lock = Some(599);
        (player.local, player.position) = (true, [0.; 2]);
        let mut players = Players::default();
        players.local_id = Some(1);
        players.actors.insert(1, player);
        Self { world, db, players, music: WorldMusic::default(), ms: 1000, forced: false }
    }
    fn note(&mut self, column: usize, row: usize, background: u16) {
        self.world.tiles[row * 20 + column].background = background;
    }
    fn item(&mut self, id: u16, action: u8, file: &str) {
        let item = &mut self.db.records[usize::from(id)];
        (item.action, item.extra_file) = (action, file.into());
    }
    fn step(&mut self, dt: f32) -> Vec<String> {
        self.ms += (dt * 1000.) as u32;
        let scene = Scene {
            dt,
            ms: self.ms,
            world: &self.world,
            db: &self.db,
            players: &self.players,
            view: [0..20, 0..20],
            forced: self.forced,
        };
        self.music.advance(&scene);
        let short = |n: Note| n.file.trim_start_matches("audio/notes/").trim_end_matches(".wav").to_owned();
        self.music.take_notes().into_iter().map(short).collect()
    }
    /// The notes of each beat that has some.
    fn song(&mut self, beats: usize) -> Vec<Vec<String>> {
        (0..beats).map(|_| self.step(0.15)).filter(|notes| !notes.is_empty()).collect()
    }
    fn player(&mut self) -> &mut Player {
        self.players.actors.get_mut(&1).unwrap()
    }
}
fn start(file: &str) -> Vec<MusicChange> {
    vec![MusicChange::Start(file.into())]
}

#[test]
fn a_song_plays_column_by_column_and_starts_again() {
    let mut s = Stage::new(0, &[]);
    s.note(3, 0, PIANO);
    s.note(3, 13, SHARP_BASS);
    s.note(4, 8, DRUM);
    // The second band of fourteen rows follows the first.
    s.note(0, 14, PIANO);
    let song = s.song(40);
    assert_eq!(song[..4], [vec!["piano_24", "bass_2"], vec!["drum_1"], vec!["piano_24"], vec!["piano_24", "bass_2"]]);
}

#[test]
fn the_lock_silences_hides_and_times_the_song() {
    let mut s = Stage::new(SILENT, &[]);
    s.note(0, 0, PIANO);
    assert!(s.song(10).is_empty() && s.music.strip(&s.world).is_none());
    let mut s = Stage::new(0, &[3, -50]);
    s.note(0, 0, PIANO);
    s.song(2);
    // 50 beats a minute, four columns each.
    assert!((s.music.song.beat - 0.3).abs() < 1e-6);
    s.world.world_lock = None;
    assert!(s.song(10).is_empty());
    let s = Stage::new(UNSEEN, &[3]);
    assert!(hidden(&s.world) && !hidden(&Stage::new(0, &[]).world));
    assert_eq!([Some(7), Some(3), Some(4), None].map(|user| has_key(&s.world, user)), [true, true, false, false]);
}

#[test]
fn repeat_blocks_play_their_part_twice() {
    let mut s = Stage::new(0, &[]);
    s.note(1, 0, PIANO);
    s.note(2, 1, REPEAT_BEGIN);
    s.note(2, 0, DRUM);
    s.note(3, 0, SHARP_BASS);
    s.note(4, 1, REPEAT_END);
    s.note(5, 2, PIANO);
    let song = s.song(12).concat();
    assert_eq!(song[..7], ["piano_24", "drum_0", "bass_25", "drum_0", "bass_25", "piano_20", "piano_24"]);
}

#[test]
fn an_audio_rack_plays_its_text() {
    let mut out = Vec::new();
    rack_notes(50, b"PC- Da# Bbb", &mut out);
    let files: Vec<&str> = out.iter().map(|n| n.file.as_str()).collect();
    assert_eq!(files, ["audio/notes/piano_13.wav", "audio/notes/drum_2.wav", "audio/notes/bass_11.wav"]);
    assert_eq!(out[0].volume(1.), 0.25);
    assert!((out[2].volume(1.) - 0.175).abs() < 1e-6);
    // An unknown letter ends the text.
    out.clear();
    rack_notes(50, b"PC-XC-PC-", &mut out);
    assert_eq!(out.len(), 1);

    let mut s = Stage::new(0, &[]);
    s.item(500, AUDIO_RACK, "");
    let rack = |volume: i32| {
        let bytes = [&[3, 0][..], b"VA-", &volume.to_le_bytes()].concat();
        Some(TileExtra::Known { kind: 56, bytes })
    };
    (s.world.tiles[2].foreground, s.world.tiles[2].extra) = (500, rack(80));
    assert_eq!(s.song(4)[0], ["violin_22"]);
    s.world.tiles[2].extra = rack(0);
    assert!(find(&s.world, &s.db).is_none());
}

#[test]
fn the_nearest_boom_box_silences_the_song() {
    let mut s = Stage::new(0, &[]);
    s.note(0, 0, PIANO);
    s.item(600, 12, "audio/mp3/far.mp3");
    s.item(602, 122, "audio/mp3/near.mp3");
    s.world.tiles[5].foreground = 602;
    (s.world.tiles[9].foreground, s.world.tiles[9].flags) = (600, 0x40);
    s.step(0.01);
    assert_eq!(s.music.take_changes(), start("audio/mp3/far.mp3"));
    s.world.tiles[5].flags = 0x40;
    s.step(0.01);
    assert_eq!(s.music.take_changes(), start("audio/mp3/near.mp3"));
    assert!(s.song(20).is_empty() && s.music.take_changes().is_empty());
    // Silenced boxes do not count, nor do any while the server chose the music.
    s.world.tiles[5].flags = 0x240;
    s.step(0.01);
    assert_eq!(s.music.take_changes(), start("audio/mp3/far.mp3"));
    s.forced = true;
    s.step(0.01);
    assert_eq!(s.music.take_changes(), [MusicChange::Stop]);
    assert!(s.song(20).is_empty());
}

#[test]
fn an_instrument_plays_on_and_fades_after_the_dance() {
    let mut s = Stage::new(0, &[]);
    s.item(0x2592, 20, "audio/mp3/bongo.mp3");
    s.player().clothing[5] = 0x2592;
    s.step(0.1);
    assert!(s.music.take_changes().is_empty());
    s.player().pose.act(b"/dance");
    s.step(0.1);
    assert_eq!(s.music.take_changes(), start("audio/mp3/bongo.mp3"));
    assert_eq!(s.music.volume(), 1.);
    s.player().pose.state = crate::avatar_animation::AnimationState::Idle;
    s.step(1.);
    assert!((s.music.volume() - 0.5).abs() < 0.01, "{}", s.music.volume());
    s.step(0.6);
    s.step(0.1);
    assert_eq!(s.music.take_changes(), [MusicChange::Stop]);
    // No one hears an invisible dancer.
    s.player().invisible = true;
    s.player().pose.act(b"/dance");
    s.step(0.1);
    assert!(s.music.take_changes().is_empty());
}

#[test]
fn items_sing_in_their_own_dances() {
    let mut s = Stage::new(0, &[]);
    let mut sings = |slot: usize, id: u16, dance: &[u8]| {
        let player = s.player();
        player.clothing = [0; 9];
        player.clothing[slot] = id;
        player.pose.state = crate::avatar_animation::AnimationState::Idle;
        player.pose.act(dance);
        human(player)
    };
    // The Dubstep Shoes are silent in the ordinary dance only.
    assert_eq!([&b"/dance"[..], b"/dab", b"/dance2", b"/march"].map(|d| sings(3, 0x1a7c, d)), [
        None,
        Some(0x1a7c),
        Some(0x1a7c),
        Some(0x1a7c)
    ]);
    assert_eq!([sings(5, 0x1f3c, b"/dance2"), sings(5, 0x2592, b"/dance2")], [Some(0x1f3c), None]);
    assert_eq!([sings(4, 0x10a4, b"/yes"), sings(4, 0x25bc, b"/yes")], [Some(0x10a4), None]);
    assert_eq!([sings(0, 13718, b"/march"), sings(3, 13940, b"/yes")], [Some(13718), None]);
}

#[test]
fn a_note_block_lights_up_while_the_song_passes() {
    let mut s = Stage::new(0, &[]);
    s.note(0, 0, PIANO);
    s.note(6, 0, PIANO);
    assert!(!s.music.lights(&s.world, 0, 0));
    for _ in 0..3 {
        s.step(0.15);
    }
    let at = s.music.strip(&s.world).unwrap()[0] as usize;
    assert!(at > 0 && at < 6);
    assert!(s.music.lights(&s.world, at, 0) && s.music.lights(&s.world, at, 13));
    assert!(!s.music.lights(&s.world, at, 14) && !s.music.lights(&s.world, at + 1, 0));
}

#[test]
fn piano_wings_play_a_note_for_every_tile_and_the_tune_in_a_dance() {
    let mut s = Stage::new(0, &[]);
    let player = s.player();
    player.clothing[6] = MUSICAL_WINGS;
    player.grounded = true;
    player.piano.set(b"C- D#".to_vec(), 40., false);
    let step = |s: &mut Stage, x: f32, dt: f32| {
        s.player().position[0] = x;
        s.music.wings(&mut s.players, &s.world, false, dt);
        std::mem::take(&mut s.player().notes)
    };
    assert!(step(&mut s, 0., 2.).is_empty() && step(&mut s, 0., 0.1).is_empty());
    let note = step(&mut s, 40., 0.1);
    assert_eq!((note[0].file.as_str(), note[0].loudness), ("audio/notes/piano_13.wav", 0.4));
    assert!(step(&mut s, 40., 0.1).is_empty());
    assert_eq!(step(&mut s, 80., 0.1)[0].file, "audio/notes/piano_16.wav");
    s.player().pose.act(b"/dance");
    let tune: Vec<Note> = (0..24).flat_map(|_| step(&mut s, 80., 0.1)).collect();
    // A gap of more than half a second takes seven of these steps.
    assert_eq!(tune.len(), 3);
}
