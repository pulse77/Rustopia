//! Sound effect selection checked against the 5.63 Windows runtime dump.
//!
//! Addresses are in Ghidra `Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin`
//! (image base 0x140000000). Research notes: `docs/research/5.63-audit/sound.md`.
//! Everything here only chooses a file and a volume; playback stays in `runtime`.

use std::borrow::Cow;

use crate::items::{ItemDatabase, ItemInfo};

/// Clothing slots, in the order of `Player::clothing` and of the 5.63 arrays at
/// avatar+0x2c4 (shown) and avatar+0x2d6 (worn).
pub const HAT: usize = 0;
pub const SHIRT: usize = 1;
pub const FEET: usize = 3;
pub const HAND: usize = 5;
pub const BACK: usize = 6;

/// A sound tied to a world position (pixels), played through
/// `GameLogicComponent::PlayPositioned` (5.63 0x140563e90).
#[derive(Debug, Clone, PartialEq)]
pub struct PositionedSound {
    pub file: Cow<'static, str>,
    pub at: [f32; 2],
}

/// 5.63 0x140563e90 (Android `GameLogicComponent::PlayPositioned` 00f9d7e0).
///
/// `origin` and `size` describe the viewable world rectangle in world pixels. The
/// distance is measured from its centre, scaled by half the width plus 192
/// horizontally and by the whole height plus 192 vertically, as both builds do.
/// The result is the volume factor before the SFX setting; zero or less is silent.
pub fn positioned_volume(origin: [f32; 2], size: [f32; 2], at: [f32; 2]) -> f32 {
    let half_width = size[0] * 0.5;
    let dx = (half_width + origin[0] - at[0]) / (half_width + 192.);
    let dy = (size[1] * 0.5 + origin[1] - at[1]) / (size[1] + 192.);
    (1. - dx.hypot(dy)).min(1.)
}

/// State `NetAvatar::OnJump` (5.63 0x14050e240) reads to choose its sound.
#[derive(Debug, Clone, Copy)]
pub struct Jumper<'a> {
    /// Shown clothing (avatar+0x2c4). The client keeps one array; the 5.63
    /// per-item display override map (avatar+0x37c0) is not modelled.
    pub shown: &'a [u16; 9],
    /// Worn clothing (avatar+0x2d6).
    pub worn: &'a [u16; 9],
    /// Character state word (avatar+0x190, `Player::state[0]`).
    pub state: u32,
    /// avatar+0x180, written by `OnInvis`.
    pub invisible: bool,
    /// avatar+0x1a9, the in-water flag that also sends movement bit 20.
    pub wet: bool,
    /// avatar+0xe0: standing on support when the jump starts.
    pub grounded: bool,
}

const LEGENDBOT: u16 = 1780;
const RIDING_TURKEY: u16 = 7348;
const TURKEY_HAT: u16 = 9132;
const RIDING_BELL: u16 = 9134;
const CHICKENS: [u16; 4] = [5018, 5022, 5210, 5212];
const THRUSTER_BOOTS: u16 = 6372;
const THRUSTER_HANDS: [u16; 2] = [7696, 10186];
const DRAGON_KNIGHT_WINGS: u16 = 7734;
const MEAN_MACHINES: [u16; 2] = [13258, 13260];

/// 5.63 `NetAvatar::OnJump` 0x14050e240, the sound half (0x14050e2bf..0x14050ebfe).
pub fn jump(jumper: Jumper, items: &ItemDatabase) -> Option<Cow<'static, str>> {
    let quiet = jumper.state & 0x10000 != 0;
    if jumper.invisible || jumper.state & 1 != 0 {
        return None;
    }
    if jumper.wet {
        return Some("audio/bloop.wav".into());
    }
    let shown = jumper.shown;
    if shown[SHIRT] == LEGENDBOT && !quiet {
        return Some("audio/lb_sfx1.wav".into());
    }
    // Riding Turkey and Turkey Hat play their own item audio when they have one.
    for (slot, id) in [(FEET, RIDING_TURKEY), (HAT, TURKEY_HAT)] {
        if shown[slot] == id
            && let Some(file) = item_audio(items, id)
        {
            return Some(file.into());
        }
    }
    if !quiet {
        if shown[FEET] == RIDING_BELL {
            return Some("audio/bell.wav".into());
        }
        if CHICKENS.contains(&shown[FEET]) {
            return Some("audio/chicken2.wav".into());
        }
    }
    if shown[FEET] == THRUSTER_BOOTS || THRUSTER_HANDS.contains(&shown[HAND]) {
        return Some("audio/startopia_jump_thruster.wav".into());
    }
    // The Legendary Dragon Knight's Wings' own mid-air jump is silent (0x14050ea5c).
    // The native test also reads avatar+0xea, +0x148, +0x181/+0x182, +0x208 and a
    // float pair at +0x1d4; only the ground contact is modelled here.
    if shown[BACK] == DRAGON_KNIGHT_WINGS && !jumper.grounded {
        return None;
    }
    // Mean Machine is read from the worn array, not the shown one (+0x2dc).
    if MEAN_MACHINES.contains(&jumper.worn[FEET]) && !quiet {
        return Some("audio/gunshot.wav".into());
    }
    Some("audio/jump.wav".into())
}

fn item_audio(items: &ItemDatabase, id: u16) -> Option<String> {
    let item = items.records.get(id as usize)?;
    (!item.extra_file.is_empty()).then(|| String::from_utf8_lossy(&item.extra_file).into_owned())
}

/// Material sound family, from the item's `material` byte (5.63 ItemInfo+8).
fn by_material(item: &ItemInfo, glass: &'static str, rock: &'static str, metal: &'static str, wood: &'static str) -> &'static str {
    match item.material {
        1 => glass,
        2 => rock,
        3 => metal,
        _ => wood,
    }
}

/// Packet 8 (tile damage), 5.63 game-packet case at 0x140564932. Called after the
/// damage is applied, so `flags` and `damage` are the tile's new values. The
/// sounds play only when the punching avatar is known.
pub fn tile_hit(item: &ItemInfo, flags: u16, damage: u8) -> Vec<&'static str> {
    let mut sounds = Vec::new();
    // Starship Airlock (6398) while open also bubbles; the hit sound still follows.
    if item.id == 6398 && flags & 0x40 != 0 {
        sounds.push("audio/blorb.wav");
    }
    match item.action {
        // SFX foregrounds and providers stay quiet while their 0x40 state is set.
        11 | 38 if flags & 0x40 != 0 => return sounds,
        // Toggles click until the eighth hit, then sound like their material.
        12 | 23 | 122 if damage < 8 => {
            sounds.push("audio/switch.wav");
            return sounds;
        }
        _ => {}
    }
    sounds.push(by_material(
        item,
        "audio/glass_hit.wav",
        "audio/rock_hit.wav",
        "audio/metal_hit.wav",
        "audio/wood_damage.wav",
    ));
    sounds
}

/// Packet 3 (tile change), 5.63 game-packet case at 0x1405650c7, after the change
/// applied. A fist (`action` 0) breaks: the background is checked first, then the
/// foreground. Anything else places: seeds plant, other items are created.
pub fn tile_change(
    items: &ItemDatabase,
    placed: &ItemInfo,
    before: [u16; 2],
    after: [u16; 2],
) -> Option<&'static str> {
    if placed.action != 0 {
        // 5.63 0x1405529d0 also treats the MAGPLANT 5000 Remote (action 112) as a
        // seed when its stored item is one; that item is not tracked here.
        return Some(if placed.action == 19 {
            "audio/tree_plant.wav"
        } else {
            "audio/tile_created.wav"
        });
    }
    let [foreground, background] = before;
    let broken = if background != after[1] {
        background
    } else if foreground != after[0] {
        foreground
    } else {
        return None;
    };
    let item = items.records.get(broken as usize)?;
    Some(by_material(
        item,
        "audio/punch_glass.wav",
        "audio/rock_destroy.wav",
        "audio/metal_destroy.wav",
        "audio/wood_break.wav",
    ))
}

/// Packet 12 (tree state), 5.63 case at 0x140566057. `value` is the packet's +8
/// integer: 1 is a hit on the tree, -1 a harvest by the avatar named in the packet.
pub enum TreeSound {
    Hit,
    Harvest,
}
pub fn tree(value: i32) -> Option<TreeSound> {
    match value {
        1 => Some(TreeSound::Hit),
        -1 => Some(TreeSound::Harvest),
        _ => None,
    }
}

/// Packet 14 spawn (-1) and modify (-3) share one 150 ms gate (5.63 0x141b14b48).
pub const OBJECT_SPAWN_GAP_MS: u64 = 150;

// ---------------------------------------------------------------------------
// Music. The native client has one music channel (`AudioManagerFMOD`, 5.43
// 1411b3970 `Play` with the music flag). Requests reach it as
// MESSAGE_TYPE_PLAY_MUSIC(_FORCE_STREAMING) with a delay in milliseconds.

/// The title theme (5.63 start screen 140b39ac5, 5.43 StartScreenController::OnShow).
pub const THEME: &str = "audio/mp3/theme.mp3";
/// Delay of the title theme request (`MESSAGE_TYPE_PLAY_MUSIC_FORCE_STREAMING`, 200 ms).
pub const THEME_DELAY_MS: u32 = 200;

/// One request for the music channel.
#[derive(Debug, Clone, PartialEq)]
pub enum MusicCommand {
    /// Play `file` (a game path such as `audio/mp3/x.mp3`) after `delay_ms`.
    Play { file: String, delay_ms: u32 },
    Stop,
}

static MUSIC_QUEUE: std::sync::Mutex<std::collections::VecDeque<MusicCommand>> =
    std::sync::Mutex::new(std::collections::VecDeque::new());

fn queue(command: MusicCommand) {
    let mut queue = MUSIC_QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    // A burst of requests keeps only the newest ones.
    if queue.len() >= 16 {
        queue.pop_front();
    }
    queue.push_back(command);
}

/// The server text action `action|play_music` (5.43 `GameLogicComponent::
/// OnTextGameMessage` 140bc38d0): pass its `file|` and `delayMS|` values.
/// The file `stop` clears forced-music mode and stops the music instead.
/// Safe to call from any thread; the runtime applies queued requests each frame.
pub fn play_music(file: &str, delay_ms: u32) {
    if file == "stop" {
        queue(MusicCommand::Stop);
    } else {
        queue(MusicCommand::Play { file: file.to_owned(), delay_ms });
    }
}

static FORCED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// `SetForcedMusicMode`: music the server chose silences the world's own.
pub fn force_music(on: bool) {
    FORCED.store(on, std::sync::atomic::Ordering::Relaxed);
}
pub fn forced_music() -> bool {
    FORCED.load(std::sync::atomic::Ordering::Relaxed)
}

/// Stops the music channel (`AudioManager::StopMusic`, 5.43 1411b4b40).
pub fn stop_music() {
    queue(MusicCommand::Stop);
}

/// Requests queued since the last call, oldest first.
pub fn take_music_commands() -> Vec<MusicCommand> {
    MUSIC_QUEUE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .drain(..)
        .collect()
}

/// `ReplaceMP3` (5.43 141294c00): with `m_bPreferOGG` every "mp3" in the
/// path becomes "ogg", so `audio/mp3/theme.mp3` loads `audio/ogg/theme.ogg`.
pub fn music_path(file: &str) -> String {
    file.replace("mp3", "ogg")
}

/// `AudioManager::IsMainMenuMusic` (5.43 1411b17d0): the playing path
/// contains `/theme.ogg` or `/theme.mp3`.
pub fn is_main_menu_music(path: &str) -> bool {
    path.len() > 9 && (path.contains("/theme.ogg") || path.contains("/theme.mp3"))
}

/// Music channel volume. `AudioManagerFMOD::SetMusicVol` (5.43 1411b4a40)
/// multiplies the title theme by `start_vol`.
pub fn music_volume(path: &str, music_vol: f32, start_vol: f32) -> f32 {
    if is_main_menu_music(path) {
        music_vol * start_vol
    } else {
        music_vol
    }
}

/// The music channel state the runtime keeps between frames.
#[derive(Debug, Default)]
pub struct MusicChannel {
    /// Path of the looping music, after `music_path`.
    pub current: Option<String>,
    /// A delayed request: (path, due time in seconds).
    pending: Option<(String, f64)>,
}

/// What the runtime must do to its audio entity this frame.
#[derive(Debug, Clone, PartialEq)]
pub enum MusicChange {
    Start(String),
    Stop,
}

impl MusicChannel {
    /// Applies one request at time `now` (seconds).
    pub fn request(&mut self, command: MusicCommand, now: f64) -> Option<MusicChange> {
        match command {
            MusicCommand::Stop => {
                self.pending = None;
                self.current.take().map(|_| MusicChange::Stop)
            }
            MusicCommand::Play { file, delay_ms } => {
                let path = music_path(&file);
                self.pending = Some((path, now + delay_ms as f64 / 1000.));
                self.update(now)
            }
        }
    }
    /// Starts a due request. 5.43 `AudioManagerFMOD::Play`: the same file that
    /// is already looping is not restarted.
    pub fn update(&mut self, now: f64) -> Option<MusicChange> {
        let due = self.pending.as_ref().is_some_and(|(_, at)| *at <= now);
        if !due {
            return None;
        }
        let (path, _) = self.pending.take()?;
        if self.current.as_deref() == Some(path.as_str()) {
            return None;
        }
        self.current = Some(path.clone());
        Some(MusicChange::Start(path))
    }
}

// ---------------------------------------------------------------------------
// World positional music (5.43 `WorldAudio.c`, 140ab5e50..140ab6710). Avatar
// music sources (`MusicSourceRenderAction`, 5.43 1410b2xxx) add objects; the
// closest object whose range contains the listener plays on the music channel.

#[derive(Debug, Clone, PartialEq)]
pub struct AudioObject {
    pub position: [f32; 2],
    pub file: String,
    pub looping: bool,
    pub fade_out_ms: i32,
    pub range: i32,
    /// Tick in milliseconds when a non-looping object ends (`EndTime`).
    pub end_ms: u32,
}

#[derive(Debug, Default)]
pub struct WorldAudio {
    objects: std::collections::BTreeMap<u32, AudioObject>,
    counter: u32,
    last_played: u32,
}

impl WorldAudio {
    /// `WorldAudio::Add` 140ab5e50: handles count from 1; `EndTime` = now + fade-out.
    pub fn add(&mut self, mut object: AudioObject, now_ms: u32) -> u32 {
        self.counter = self.counter.wrapping_add(1);
        object.end_ms = now_ms.wrapping_add(object.fade_out_ms as u32);
        self.objects.insert(self.counter, object);
        self.counter
    }
    /// `WorldAudio::Remove` 140ab62c0.
    pub fn remove(&mut self, handle: u32) -> bool {
        self.objects.remove(&handle).is_some()
    }
    pub fn get_mut(&mut self, handle: u32) -> Option<&mut AudioObject> {
        self.objects.get_mut(&handle)
    }
    /// `GetRangeVolume` 140ab6130: 1 - clamp(distance / range).
    pub fn range_volume(object: &AudioObject, listener: [f32; 2]) -> f32 {
        let distance = (listener[0] - object.position[0]).hypot(listener[1] - object.position[1]);
        1. - (distance / object.range as f32).clamp(0., 1.)
    }
    /// `GetDurationVolume` 140ab60c0: a non-looping object fades out over its last second.
    pub fn duration_volume(object: &AudioObject, now_ms: u32) -> f32 {
        if !object.looping {
            let left = object.end_ms.wrapping_sub(now_ms) as i32;
            if left < 1000 {
                return (left as f32 / 1000.).clamp(0., 1.);
            }
        }
        1.
    }
    /// `WorldAudio::Update` 140ab6430 and `UpdateVolume` 140ab6710. Returns the
    /// music change (if any) and the music volume factor (range × duration ×
    /// `music_vol`) for the playing object.
    pub fn update(&mut self, listener: [f32; 2], now_ms: u32, music_vol: f32) -> (Option<MusicChange>, Option<f32>) {
        let mut best = 0;
        let mut nearest = f32::MAX;
        for (&handle, object) in &self.objects {
            let distance = (listener[0] - object.position[0]).hypot(listener[1] - object.position[1]);
            if distance < nearest && distance < object.range as f32 {
                nearest = distance;
                best = handle;
            }
        }
        if best == 0 {
            let change = (self.last_played != 0).then_some(MusicChange::Stop);
            self.last_played = 0;
            return (change, None);
        }
        let mut change = None;
        if self.last_played != best {
            change = Some(MusicChange::Start(music_path(&self.objects[&best].file)));
            self.last_played = best;
        }
        let object = &self.objects[&best];
        let volume = Self::range_volume(object, listener) * Self::duration_volume(object, now_ms) * music_vol;
        (change, Some(volume))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hazards::tests::database;

    /// Bevy panics on a file it cannot decode, so every original sound must decode.
    /// Set GT_ASSETS to the game folder and run with `--release -- --ignored`.
    #[test]
    #[ignore = "needs the original game's sound files"]
    fn every_original_sound_decodes() {
        use bevy::audio::{AudioSource, Decodable};
        let root = std::path::PathBuf::from(std::env::var_os("GT_ASSETS").expect("set GT_ASSETS"));
        let mut folders = vec![root.join("audio")];
        let (mut checked, mut bad) = (0, Vec::new());
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    folders.push(path);
                } else if path.extension().is_some_and(|e| e == "wav" || e == "ogg") {
                    checked += 1;
                    let source = AudioSource { bytes: std::fs::read(&path).unwrap().into() };
                    let samples = std::panic::catch_unwind(|| source.decoder().count());
                    if !matches!(samples, Ok(1..)) {
                        bad.push(path);
                    }
                }
            }
        }
        assert!(checked > 0 && bad.is_empty(), "{checked} checked, cannot decode {bad:?}");
        println!("{checked} sounds decode");
    }

    fn jumper<'a>(shown: &'a [u16; 9]) -> Jumper<'a> {
        Jumper { shown, worn: shown, state: 0, invisible: false, wet: false, grounded: true }
    }

    #[test]
    fn music_requests_map_to_ogg_delay_and_do_not_restart() {
        assert_eq!(music_path(THEME), "audio/ogg/theme.ogg");
        assert!(is_main_menu_music("audio/ogg/theme.ogg"));
        assert!(is_main_menu_music("audio/mp3/theme.mp3"));
        assert!(!is_main_menu_music("audio/ogg/about_theme.ogg"));
        assert!(!is_main_menu_music("theme.ogg"));
        assert_eq!(music_volume("audio/ogg/theme.ogg", 0.8, 0.5), 0.4);
        assert_eq!(music_volume("audio/ogg/battle_theme_loop.ogg", 0.8, 0.5), 0.8);
        let mut channel = MusicChannel::default();
        let play = |file: &str| MusicCommand::Play { file: file.into(), delay_ms: THEME_DELAY_MS };
        assert_eq!(channel.request(play(THEME), 10.), None);
        assert_eq!(channel.update(10.1), None);
        assert_eq!(channel.update(10.2), Some(MusicChange::Start("audio/ogg/theme.ogg".into())));
        // The same looping file is not restarted.
        assert_eq!(channel.request(MusicCommand::Play { file: THEME.into(), delay_ms: 0 }, 11.), None);
        assert_eq!(channel.request(MusicCommand::Stop, 12.), Some(MusicChange::Stop));
        assert_eq!(channel.request(MusicCommand::Stop, 12.), None);
        // A stop cancels a delayed request.
        channel.request(play(THEME), 13.);
        channel.request(MusicCommand::Stop, 13.1);
        assert_eq!(channel.update(14.), None);
    }

    #[test]
    fn play_music_api_queues_requests_and_stop() {
        // Other tests may share the queue; look only for our own entries.
        play_music("audio/mp3/unique_test_song.mp3", 500);
        play_music("stop", 0);
        let commands = take_music_commands();
        let at = commands
            .iter()
            .position(|c| matches!(c, MusicCommand::Play { file, delay_ms: 500 } if file == "audio/mp3/unique_test_song.mp3"))
            .expect("queued play");
        assert!(commands[at + 1..].contains(&MusicCommand::Stop));
    }

    #[test]
    fn world_audio_plays_the_closest_object_in_range() {
        let mut audio = WorldAudio::default();
        let object = |x: f32, range: i32, looping: bool| AudioObject {
            position: [x, 0.],
            file: "audio/mp3/boombox.mp3".into(),
            looping,
            fade_out_ms: 5000,
            range,
            end_ms: 0,
        };
        let far = audio.add(object(500., 1000, true), 0);
        let near = audio.add(object(100., 200, false), 0);
        assert_eq!((far, near), (1, 2));
        let (change, volume) = audio.update([0., 0.], 1000, 1.);
        assert_eq!(change, Some(MusicChange::Start("audio/ogg/boombox.ogg".into())));
        assert!((volume.unwrap() - 0.5).abs() < 1e-6);
        // Fading out during the last second of a non-looping object.
        let (change, volume) = audio.update([0., 0.], 4500, 1.);
        assert_eq!(change, None);
        assert!((volume.unwrap() - 0.25).abs() < 1e-6);
        // Out of the near range: the farther object takes over.
        let (change, volume) = audio.update([350., 0.], 1000, 0.5);
        assert!(change.is_some());
        assert!((volume.unwrap() - 0.425).abs() < 1e-6);
        assert!(audio.remove(far));
        assert!(audio.remove(near));
        assert_eq!(audio.update([0., 0.], 0, 1.), (Some(MusicChange::Stop), None));
        assert_eq!(audio.update([0., 0.], 0, 1.), (None, None));
    }

    #[test]
    fn positioned_volume_matches_native_formula() {
        // 800x600 view at the origin: the centre is full volume.
        assert_eq!(positioned_volume([0., 0.], [800., 600.], [400., 300.]), 1.);
        // Horizontal scale is half the width plus 192.
        let v = positioned_volume([0., 0.], [800., 600.], [400. + 296., 300.]);
        assert!((v - 0.5).abs() < 1e-6, "{v}");
        // Vertical scale is the whole height plus 192.
        let v = positioned_volume([0., 0.], [800., 600.], [400., 300. + 396.]);
        assert!((v - 0.5).abs() < 1e-6, "{v}");
        assert!(positioned_volume([0., 0.], [800., 600.], [400. + 592., 300.]) <= 0.);
    }

    #[test]
    fn jump_sound_follows_on_jump_branches() {
        let mut items = database(16000);
        items.records[RIDING_TURKEY as usize].extra_file = b"audio/gobble.wav".to_vec();
        let plain = [0u16; 9];
        assert_eq!(jump(jumper(&plain), &items).as_deref(), Some("audio/jump.wav"));
        assert_eq!(jump(Jumper { wet: true, ..jumper(&plain) }, &items).as_deref(), Some("audio/bloop.wav"));
        assert_eq!(jump(Jumper { invisible: true, ..jumper(&plain) }, &items), None);
        assert_eq!(jump(Jumper { state: 1, wet: true, ..jumper(&plain) }, &items), None);

        let mut c = plain;
        c[SHIRT] = LEGENDBOT;
        assert_eq!(jump(jumper(&c), &items).as_deref(), Some("audio/lb_sfx1.wav"));
        assert_eq!(jump(Jumper { state: 0x10000, ..jumper(&c) }, &items).as_deref(), Some("audio/jump.wav"));

        let mut c = plain;
        c[FEET] = RIDING_TURKEY;
        assert_eq!(jump(jumper(&c), &items).as_deref(), Some("audio/gobble.wav"));
        // The Turkey Hat has no audio in this catalogue, so it falls through.
        let mut c = plain;
        c[HAT] = TURKEY_HAT;
        assert_eq!(jump(jumper(&c), &items).as_deref(), Some("audio/jump.wav"));

        let mut c = plain;
        c[FEET] = RIDING_BELL;
        assert_eq!(jump(jumper(&c), &items).as_deref(), Some("audio/bell.wav"));
        assert_eq!(jump(Jumper { state: 0x10000, ..jumper(&c) }, &items).as_deref(), Some("audio/jump.wav"));
        c[FEET] = 5210;
        assert_eq!(jump(jumper(&c), &items).as_deref(), Some("audio/chicken2.wav"));
        c[FEET] = THRUSTER_BOOTS;
        assert_eq!(jump(jumper(&c), &items).as_deref(), Some("audio/startopia_jump_thruster.wav"));
        let mut c = plain;
        c[HAND] = 10186;
        assert_eq!(jump(jumper(&c), &items).as_deref(), Some("audio/startopia_jump_thruster.wav"));

        let mut c = plain;
        c[BACK] = DRAGON_KNIGHT_WINGS;
        assert_eq!(jump(jumper(&c), &items).as_deref(), Some("audio/jump.wav"));
        assert_eq!(jump(Jumper { grounded: false, ..jumper(&c) }, &items), None);

        let mut worn = plain;
        worn[FEET] = 13260;
        let j = Jumper { worn: &worn, ..jumper(&plain) };
        assert_eq!(jump(j, &items).as_deref(), Some("audio/gunshot.wav"));
        assert_eq!(jump(Jumper { state: 0x10000, ..j }, &items).as_deref(), Some("audio/jump.wav"));
    }

    #[test]
    fn tile_hit_sounds_follow_material_and_toggles() {
        let mut items = database(7000);
        let mut item = |id: usize, action: u8, material: u8| {
            items.records[id].action = action;
            items.records[id].material = material;
            items.records[id].clone()
        };
        assert_eq!(tile_hit(&item(2, 17, 0), 0, 1), ["audio/wood_damage.wav"]);
        assert_eq!(tile_hit(&item(56, 18, 1), 0, 1), ["audio/glass_hit.wav"]);
        assert_eq!(tile_hit(&item(10, 17, 2), 0, 1), ["audio/rock_hit.wav"]);
        assert_eq!(tile_hit(&item(186, 17, 3), 0, 1), ["audio/metal_hit.wav"]);
        let toggle = item(226, 12, 3);
        assert_eq!(tile_hit(&toggle, 0x40, 7), ["audio/switch.wav"]);
        assert_eq!(tile_hit(&toggle, 0, 8), ["audio/metal_hit.wav"]);
        let provider = item(866, 38, 0);
        assert!(tile_hit(&provider, 0x40, 1).is_empty());
        assert_eq!(tile_hit(&provider, 0, 1), ["audio/wood_damage.wav"]);
        let airlock = item(6398, 45, 3);
        assert_eq!(tile_hit(&airlock, 0x40, 1), ["audio/blorb.wav", "audio/metal_hit.wav"]);
        assert_eq!(tile_hit(&airlock, 0, 1), ["audio/metal_hit.wav"]);
    }

    #[test]
    fn tile_change_sounds_break_background_first() {
        let mut items = database(6000);
        items.records[2].material = 0;
        items.records[10].material = 2;
        items.records[56].material = 1;
        items.records[3].action = 19;
        items.records[2].action = 17;
        let fist = items.records[18].clone();
        assert_eq!(fist.action, 0);
        assert_eq!(tile_change(&items, &fist, [10, 56], [0, 56]), Some("audio/rock_destroy.wav"));
        assert_eq!(tile_change(&items, &fist, [0, 56], [0, 0]), Some("audio/punch_glass.wav"));
        assert_eq!(tile_change(&items, &fist, [2, 56], [2, 56]), None);
        assert_eq!(tile_change(&items, &items.records[2].clone(), [0, 0], [2, 0]), Some("audio/tile_created.wav"));
        assert_eq!(tile_change(&items, &items.records[3].clone(), [0, 0], [3, 0]), Some("audio/tree_plant.wav"));
    }
}
