// SPDX-License-Identifier: MIT
//! Smaller parts of NetAvatar: who sees an invisible player and its name, what using a door
//! does before the server answers, and tiles that react to being walked on.
use crate::avatar::Player;
use crate::items::ItemDatabase;
use crate::particles::{Add, Particles};
use crate::render::{Canvas, Rect, Resources, WHITE};
use crate::world::World;
use std::collections::HashMap;
use std::time::Duration;

/// Played at an avatar by OnSetClothing (5.63 140511090) when `clothes_sound` says so.
pub const CLOTHES_SOUND: &str = "audio/change_clothes.wav";

/// The second number of the vector after the skin colour asks for the sound (14051180f).
pub fn clothes_sound(vector: [f32; 3]) -> bool {
    vector[1] != 0.
}

/// NetAvatar::OnRender (5.63 140510e60) and OnLabelRender (14050f140): an invisible player is
/// seen by itself, by super moderators, and by moderators unless it is a super moderator.
pub fn seen_by(player: &Player, viewer: Option<&Player>) -> bool {
    !player.invisible
        || player.local
        || viewer.is_some_and(|v| v.extra.is_super_mod || v.extra.is_mod && !player.extra.is_super_mod)
}

/// OnLabelRender: no name either while the player's corner is outside the world.
pub fn label_shown(player: &Player, viewer: Option<&Player>, world: &World) -> bool {
    let limits = [world.width, world.height].map(|v| v as f32 * 32.);
    seen_by(player, viewer) && (0..2).all(|i| (0. ..=limits[i]).contains(&player.position[i]))
}

/// OnZoomCamera's arguments when a door is used (5.63 1405165d0).
pub const DOOR_ZOOM: (f32, u32) = (10.5, 1000);
/// The zoom that ends it (game packet 29).
pub const NORMAL_ZOOM: (f32, u32) = (10000., 1000);
const LOCKED_DOOR: u16 = 9358;
const ITS_KEY: u16 = 9356;
const MESSAGE: &str = "Entering world";
const FADE_IN: f32 = 0.5;
const FADE_OUT: f32 = 0.6;

/// OnUseDoor: item 9358 only opens with item 9356 in the hand.
pub fn may_use_door(door: u16, hand: u16) -> bool {
    door != LOCKED_DOOR || hand == ITS_KEY
}

/// From using a door until the server lets the player go.
#[derive(Clone, Debug, Default)]
pub struct DoorUse {
    waiting: bool,
    /// When the message appeared, and when it began to fade.
    message: Option<(Duration, Option<Duration>)>,
}

impl DoorUse {
    /// `message` is false for the main door and for portals. The caller also zooms by
    /// `DOOR_ZOOM` and sets freeze state 1.
    pub fn start(&mut self, now: Duration, message: bool) {
        self.waiting = true;
        self.message = message.then_some((now, None));
    }
    /// Freeze state 0 arrived. True when a door was being waited for.
    pub fn end(&mut self, now: Duration) -> bool {
        if let Some((_, gone @ None)) = &mut self.message {
            *gone = Some(now);
        }
        std::mem::take(&mut self.waiting)
    }
    /// AvatarPacketSender sends no movement while this holds (avatar +0x1aa).
    pub fn holds_movement(&self, freeze_state: u8) -> bool {
        self.waiting && freeze_state != 0
    }
    /// The text with its running dots, and its opacity (ShowLoadingMessage 1407822b0,
    /// KillLoadingMessage 14077f8e0).
    pub fn message(&self, now: Duration) -> Option<(String, f32)> {
        let (shown, gone) = self.message?;
        let since = |at: Duration| now.saturating_sub(at).as_secs_f32();
        let ease = |t: f32| {
            let t = t.clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        let gone = gone.map_or(0., |at| since(at) / FADE_OUT);
        if gone >= 1. {
            return None;
        }
        let dots = (now.saturating_sub(shown).as_millis() / 300 % 4) as usize;
        Some((format!("{MESSAGE}{}", &"..."[..dots]), ease(since(shown) / FADE_IN) * (1. - ease(gone))))
    }
    /// A dark box in the middle of the screen, a 24th of its height per line.
    pub fn draw(&self, c: &mut Canvas, res: &Resources, now: Duration) {
        let Some((text, alpha)) = self.message(now) else { return };
        let (width, height) = (c.width as f32, c.height as f32);
        let line = height / 24.;
        let (font, scale) = res.font(line);
        let pad = 20. * width / 1024.;
        // The box is as wide as the text without dots, with 30 more to its right for them.
        let w = font.text_width(MESSAGE, scale) + pad * 3.5;
        let h = line + pad * 2.;
        let [x, y] = [(width - w) * 0.5, (height - h) * 0.5];
        let fade = |a: f32| (a * alpha).round() as u8;
        c.rect(Rect { x, y, w, h }, [0, 0, 0, fade(160.)]);
        c.label(res, &text, x + pad, y + pad, line, [WHITE[0], WHITE[1], WHITE[2], fade(255.)], true);
    }
}

/// Autumn leaves fly up when a player enters this tile (14051bdcf).
const LEAF_TILE: u16 = 5102;
const LEAF: i32 = 0x5b;
/// ItemInfo +0x58: the block turns while it is walked on.
const STEP_SPIN: u8 = 37;
const SPIN_MS: u64 = 720;
const SPIN_BACK: u16 = 0x20;
/// Half of the avatar's speed limit in water (+0x204, 125 by default).
const SPIN_SPEED: f32 = 62.5;

/// The parts of ProcessTileWeAreOverLocalOrNot (5.63 14051bc90) for every avatar that do not
/// need the emitter system, and those that do (`emitters`).
#[derive(Clone, Debug, Default)]
pub struct StepEffects {
    over: HashMap<i32, usize>,
    pub emitters: crate::step_emitters::StepEmitters,
}

/// Bathtub and Royal Gilt Bathtub.
const TUBS: [u16; 2] = [230, 6158];

/// Whoever is in a bathtub showers for the second after its tap was turned, whatever else it did
/// (UpdateFromNetAvatar, 5.63 `1403e57bc`).
pub fn bathe(world: &World, player: &mut Player, now: Duration) {
    let Some(over) = crate::hazards::center_tile(world, player.position, player.size) else { return };
    let tile = &world.tiles[over];
    let runs = TUBS.contains(&tile.foreground) && crate::hazards::remaining_ms(tile, now) > 0;
    if runs && player.pose.emote() != Some(crate::emotes::Emote::Shower) {
        player.pose.act(b"/shower");
    }
}

impl StepEffects {
    /// A new world was loaded.
    pub fn clear(&mut self) {
        self.over.clear();
        self.emitters.clear();
    }
    /// Once per update for each avatar, after it moved.
    pub fn update(
        &mut self,
        world: &mut World,
        items: &ItemDatabase,
        player: &Player,
        now: Duration,
        particles: &mut Particles,
    ) {
        let Some(over) = crate::hazards::center_tile(world, player.position, player.size) else { return };
        let width = world.width as usize;
        let entered = self.over.insert(player.net_id, over) != Some(over);
        if entered && world.tiles[over].foreground == LEAF_TILE {
            let at = [(over % width) as f32 * 32. + 16., (over / width) as f32 * 32. + 32.];
            particles.add(LEAF, at, Add { value: 4., value2: 5., ..Add::default() });
        }
        let Some(below) = world.tiles.get_mut(over + width) else { return };
        let speed = player.velocity[0];
        let spins = items.records.get(below.foreground as usize).is_some_and(|i| i.visual_effect == STEP_SPIN);
        if spins && speed.abs() > SPIN_SPEED {
            if speed < 0. {
                below.flags |= SPIN_BACK;
            } else {
                below.flags &= !SPIN_BACK;
            }
            crate::hazards::set_effect_timer(below, SPIN_MS, now);
        }
        let floor = items.records.get(usize::from(crate::tile_contents::DANCEFLOOR));
        if let Some(floor) = floor.filter(|_| crate::tile_contents::dancefloor(below.foreground))
            && player.grounded
            && crate::hazards::remaining_ms(below, now) == 0
        {
            crate::hazards::set_effect_timer(below, floor.audio_volume.into(), now);
        }
    }
}

#[cfg(test)]
#[path = "avatar_details_tests.rs"]
mod tests;
