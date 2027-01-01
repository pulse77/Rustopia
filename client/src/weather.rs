//! Weather backgrounds. Scenes 0..46 follow the 2.994-era `Background_*` classes;
//! see docs/research/weather-render.md for provenance, approximations and gaps.
#[path = "weather_config.rs"]
mod config;
#[path = "weather_draw.rs"]
mod draw;
#[path = "weather_layers.rs"]
mod layers;
#[path = "weather_scenes.rs"]
mod scenes;
#[path = "weather_sim.rs"]
mod sim;

use crate::world::{TileExtra, World};
pub(crate) use draw::Draw;
use scenes::{Op, kind_textures, recipe};
pub(crate) use sim::Sim;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct View {
    pub size: [f32; 2],
    pub origin: [f32; 2],
    pub zoom: f32,
    pub detail: f32,
}

/// Machine settings read from the first matching tile, as `SetupFromTile` does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Settings {
    pub color: [u8; 3],
    pub items: [u16; 2],
    pub gravity: f32,
    pub spin: bool,
    pub invert: bool,
    pub music: bool,
}

fn word(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}
fn machine(world: &World, item: u16, kind: u8) -> Option<&[u8]> {
    let tile = world.tiles.iter().find(|t| t.foreground == item)?;
    match &tile.extra {
        Some(TileExtra::Known { kind: k, bytes }) if *k == kind => Some(bytes),
        _ => None,
    }
}
/// Guild words are serialized as +a8, +ac, +b0, +b4; +ac packs both mascot items.
fn mascots(world: &World) -> Option<[u16; 2]> {
    let Some(TileExtra::Lock(lock)) = &world.tiles.get(world.world_lock?)?.extra else {
        return None;
    };
    let v = lock.guild.as_ref()?.fields[1];
    (v != 0).then_some([v as u16, (v >> 16) as u16])
}

/// Guild weather falls back to the default sky unless the world lock has a mascot.
pub(crate) fn effective(world: &World, active: u16) -> u16 {
    if active == 41 && mascots(world).is_none() { 0 } else { active }
}

/// Extra kind 0x28 is one u32; kind 0x31 is item u32, gravity i32, flags u8
/// (`TileExtra::Serialize`, Android 00942f30).
pub(crate) fn settings(world: &World, id: u16) -> Settings {
    let mut s = Settings {
        color: [255, 128, 64],
        items: [2734, 0],
        gravity: 50.,
        spin: true,
        invert: false,
        music: false,
    };
    let value = |item| machine(world, item, 0x28).and_then(|b| word(b, 0));
    // ClientPetBattle::SetWeather's sheep: SetupSpecific(0xf30, true, true, 20).
    if id == 29 && world.battle_weather == Some(29) {
        s.items = [crate::pet_battle::SHEEP, 0];
        (s.gravity, s.invert) = (20., true);
        return s;
    }
    match id {
        24 => s.color = [255, 0, 255],
        26 | 31 => s.color = [64, 255, 64],
        27 => s.color = [0, 255, 255],
        28 => {
            if let Some(v) = value(3694) {
                s.color = [(v >> 8) as u8, (v >> 16) as u8, (v >> 24) as u8];
            }
        }
        29 | 41 => {
            s.items = if id == 29 { [2, 0] } else { mascots(world).unwrap_or_default() };
            if let Some(b) = machine(world, if id == 29 { 3832 } else { 6280 }, 0x31) {
                if let Some(item) = word(b, 0).filter(|&v| v != 0 && id == 29) {
                    s.items[0] = item as u16;
                }
                if let Some(g) = word(b, 4) {
                    s.gravity = g as i32 as f32;
                }
                let flags = b.get(8).copied().unwrap_or(0);
                s.spin = flags & 1 != 0;
                s.invert = flags & 2 != 0;
            }
        }
        34 => s.items[0] = value(5000).map_or(14, |v| v as u16),
        42 => s.music = value(6854).is_some_and(|v| v != 0),
        _ => {}
    }
    s
}

/// Ambient loop owned by the scene. Native 37/42 name MP3s; the live install has OGGs.
pub(crate) fn ambience(world: &World, active: u16) -> Option<&'static str> {
    match effective(world, active) {
        5 => Some("audio/rain_loop.wav"),
        9 | 12 => Some("audio/wind_loop.wav"),
        37 => Some("audio/ogg/paddys_day_loop.ogg"),
        42 if settings(world, 42).music => Some("audio/ogg/digital_rain.ogg"),
        _ => None,
    }
}
/// These read tile settings, so a repeated callback for the same ID still refreshes.
/// GameLogicComponent::OnSetCurrentWeather (5.43 140bc18f0, 5.63 14055ee10): a repeated
/// weather in mask 0x60430000000 (28, 29, 34, 41, 42) or 82 re-inits and plays terraform.wav.
pub(crate) fn refreshes(id: u16) -> bool {
    matches!(id, 28 | 29 | 34 | 41 | 42 | 82)
}

/// Items a scene draws that may not be placed anywhere in the world.
pub(crate) fn items(world: &World, active: u16) -> Vec<u16> {
    let id = effective(world, active);
    match id {
        34 => vec![settings(world, id).items[0], 14],
        29 => vec![settings(world, id).items[0], 2],
        19 | 41 => settings(world, id).items.into_iter().filter(|&i| i != 0).collect(),
        _ => vec![],
    }
}

/// Every texture a scene can draw. Empty for the ordinary sky and unknown IDs.
pub(crate) fn textures(id: u16) -> Vec<&'static str> {
    let mut names = layers::textures(id).to_vec();
    if names.is_empty() {
        names = config::textures(id);
    }
    for op in recipe(id) {
        match op {
            Op::Sky(t, ..) | Op::Ground(t, ..) | Op::Clouds(_, _, t) => names.push(t),
            Op::Slide(t, ..) | Op::Wide(t) => names.push(t),
            Op::Strip { t, .. } | Op::Pic { t, .. } => names.push(t),
            Op::Kind(k) => names.extend(kind_textures(k)),
            Op::Fill(_) | Op::Front => {}
        }
    }
    names.sort();
    names.dedup();
    names
}

#[cfg(test)]
#[path = "weather_tests.rs"]
mod tests;
