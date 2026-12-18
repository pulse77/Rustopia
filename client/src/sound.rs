//! Sound effect selection checked against the 5.63 Windows runtime dump.
//!
//! Addresses are in Ghidra `Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin`
//! (image base 0x140000000). Research notes: `docs/research/5.63-audit/sound.md`.
//! Everything here only chooses a file and a volume; playback stays in `runtime.rs`.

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hazards::tests::database;

    fn jumper<'a>(shown: &'a [u16; 9]) -> Jumper<'a> {
        Jumper { shown, worn: shown, state: 0, invisible: false, wet: false, grounded: true }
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
