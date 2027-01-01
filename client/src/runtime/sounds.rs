//! Sound effects, the weather's loop and the music channel.
use super::client::Client;
use crate::network::server_calls::MusicEvent;
use crate::render::Page;
use crate::sound::{self, MusicChange, MusicChannel, MusicCommand, PositionedSound};
use bevy::{audio::Volume, ecs::system::SystemParam, prelude::*};

/// Plays sound effects at the player's volume, or nothing with `--no-audio`.
#[derive(SystemParam)]
pub(super) struct Sounds<'w, 's> {
    commands: Commands<'w, 's>,
    assets: Res<'w, AssetServer>,
}

impl Client {
    /// Notes of the world, its players and its machines.
    fn take_notes(&mut self) -> Vec<crate::world_music::Note> {
        let mut notes = self.world_renderer.music.take_notes();
        if let Some(session) = self.session_mut() {
            notes.append(&mut session.notes);
            session.avatars.actors.values_mut().for_each(|player| notes.append(&mut player.notes));
        }
        notes
    }
}

impl Sounds<'_, '_> {
    /// Plays a file once. `loudness` is its share of the player's volume.
    pub fn play(&mut self, client: &Client, file: impl Into<String>, loudness: f32) {
        self.start(client, file.into(), client.settings.sfx_volume * loudness);
    }

    fn start(&mut self, client: &Client, file: String, volume: f32) {
        if client.no_audio || volume <= 0. {
            return;
        }
        let volume = Volume::Linear(volume);
        self.commands.spawn((
            AudioPlayer::new(self.assets.load(file)),
            PlaybackSettings { volume, ..PlaybackSettings::DESPAWN },
        ));
    }

    /// Plays what tiles and avatars in the world queued since the last frame.
    pub fn play_world(&mut self, client: &mut Client, size: [f32; 2]) {
        let Some(session) = client.session_mut() else { return };
        let tiles = session.take_tile_sounds();
        let mut positioned = session.take_positioned_sounds();
        for player in session.avatars.actors.values_mut() {
            let at = player.position;
            positioned.extend(player.pending_sounds.drain(..).map(|file| PositionedSound { file, at }));
        }
        let Some(camera) = client.camera(size) else { return };
        // Timer-driven tile state changes play the item's own audio. The native
        // draw pass only reaches tiles inside the viewport, so gate on the same
        // camera projection the renderer uses.
        for sound in tiles {
            let [x, y] = camera.project(sound.at.map(|corner| corner + 16.));
            if (0. ..=size[0]).contains(&x) && (0. ..=size[1]).contains(&y) {
                self.play(client, sound.file, 1.);
            }
        }
        for note in client.take_notes() {
            self.start(client, note.file.clone(), note.volume(client.settings.music_volume));
        }
        // Avatar sounds (5.63 NetAvatar::PlayPositioned 0x140516a70) and packet sounds
        // fade with distance from the view centre (0x140563e90).
        let view = size.map(|side| side / camera.zoom.max(0.01));
        for sound in positioned {
            let loudness = sound::positioned_volume(camera.origin, view, sound.at);
            if loudness > 0. {
                self.play(client, sound.file, loudness);
            }
        }
    }
}

/// Rain, wind and the optional machine music follow the weather shown in the world.
pub(super) fn weather_ambience(
    mut commands: Commands,
    server: Res<AssetServer>,
    client: Res<Client>,
    mut playing: Local<Option<(&'static str, Entity)>>,
    mut sinks: Query<&mut AudioSink>,
) {
    let world = client.session().and_then(|session| session.world.as_ref());
    let wanted = world
        .filter(|_| !client.no_audio && client.page == Page::World)
        .and_then(|world| crate::weather::ambience(world, crate::world_view::active_weather(world)));
    let volume = Volume::Linear(client.settings.sfx_volume);
    if playing.map(|(file, _)| file) != wanted {
        if let Some((_, entity)) = playing.take() {
            commands.entity(entity).despawn();
        }
        *playing = wanted.map(|file| {
            let sound = AudioPlayer::new(server.load(file));
            let settings = PlaybackSettings { volume, ..PlaybackSettings::LOOP };
            (file, commands.spawn((sound, settings)).id())
        });
    } else if let Some(mut sink) = playing.and_then(|(_, entity)| sinks.get_mut(entity).ok()) {
        sink.set_volume(volume);
    }
}

#[derive(Component)]
pub(super) struct Music;

/// The single music channel (5.43 `AudioManagerFMOD` music flag). Requests come
/// from `sound::play_music` / `sound::stop_music` (server `action|play_music`)
/// and from the title flow below.
pub(super) fn music_channel(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut client: ResMut<Client>,
    server: Res<AssetServer>,
    mut channel: Local<MusicChannel>,
    mut last_page: Local<Option<Page>>,
    mut playing: Local<Option<Entity>>,
    mut sinks: Query<&mut AudioSink, With<Music>>,
) {
    let now = time.elapsed_secs_f64();
    let mut changes = Vec::new();
    if *last_page != Some(client.page) {
        let previous = last_page.replace(client.page);
        if client.page == Page::World {
            // Entering a world ends the title theme; world music comes from the server.
            if channel.current.as_deref().is_some_and(sound::is_main_menu_music) {
                changes.extend(channel.request(MusicCommand::Stop, now));
            }
        } else if client.page == Page::Title || previous == Some(Page::World) {
            // StartScreenController::OnShow (5.63 140b39ac5) and, after a world,
            // OnlineGameController::OnDeactivate (5.43) request the theme, 200 ms late.
            let theme = MusicCommand::Play { file: sound::THEME.into(), delay_ms: sound::THEME_DELAY_MS };
            changes.extend(channel.request(theme, now));
        }
    }
    // Server `action|play_music`, queued by the session when due (server_calls.rs).
    if let Some(connection) = &mut client.connection {
        let clock = connection.clock();
        while let Some(event) = connection.session.server.take_music(clock) {
            match event {
                MusicEvent::Play { file, .. } => {
                    sound::force_music(true);
                    sound::play_music(&file, 0);
                }
                MusicEvent::Stop => {
                    sound::force_music(false);
                    sound::stop_music();
                }
            }
        }
    }
    for command in sound::take_music_commands() {
        changes.extend(channel.request(command, now));
    }
    changes.extend(channel.update(now));
    let volume = |path: &str| {
        let world = if client.page == Page::World { client.world_renderer.music.volume() } else { 1. };
        Volume::Linear(world * sound::music_volume(path, client.settings.music_volume, client.settings.start_volume))
    };
    for change in changes {
        if let Some(entity) = playing.take() {
            commands.entity(entity).despawn();
        }
        if let MusicChange::Start(path) = change
            && !client.no_audio
        {
            let settings = PlaybackSettings { volume: volume(&path), ..PlaybackSettings::LOOP };
            *playing = Some(commands.spawn((AudioPlayer::new(server.load(path)), settings, Music)).id());
        }
    }
    if let Some(path) = channel.current.as_deref()
        && let Some(mut sink) = playing.and_then(|entity| sinks.get_mut(entity).ok())
    {
        sink.set_volume(volume(path));
    }
}
