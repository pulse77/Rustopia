//! Layered Windows avatar. See docs/research/avatar-rendering-research/.
use crate::clothing::{
    effects::{self as effects, Sprite},
    mounts, surfing,
};
use crate::{
    assets::TextureData,
    avatar::{Camera, Player},
    emotes::Emote,
    items::ItemDatabase,
    render::{Canvas, Rect, WHITE},
    thrown_items::Coat,
};
use std::collections::HashMap;

/// Sheets 5.63 loads that the 2.994 files lack; a missing one only hides its layer
/// (5.63 strings 1415ef720 and 1415ef7a8..7d8).
pub const OPTIONAL_ASSETS: [&str; 5] = [
    "game/player_body_only.rttex",
    "game/player_arm_pointerup.rttex",
    "game/player_eyes3.rttex",
    "game/player_face2.rttex",
    "game/player_iris1.rttex",
];

pub const BASE_ASSETS: [(&str, [u32; 2]); 10] = [
    ("game/player_puncharm.rttex", [200, 48]),
    ("game/particles.rttex", [288, 32]),
    ("game/player_head.rttex", [128, 64]),
    ("game/player_arm.rttex", [6, 10]),
    ("game/player_arm_thumbsup.rttex", [16, 10]),
    ("game/player_sleeve.rttex", [128, 128]),
    ("game/player_extraleg.rttex", [16, 16]),
    ("game/player_face.rttex", [256, 256]),
    ("game/player_eyes.rttex", [256, 256]),
    ("game/player_eyes2.rttex", [256, 256]),
];

#[derive(Clone, Copy)]
pub struct Layer<'a> {
    pub asset: &'a str,
    pub cell: [u32; 2],
    pub size: [u32; 2],
    pub anchor: [f32; 2],
    /// 0 top left, 1 center, 2 center bottom, 5 center top (Windows alignment enum).
    pub alignment: u8,
    pub scale: [f32; 2],
    pub tint: [u8; 4],
    pub angle: f32,
    pub pivot_offset: [f32; 2],
    /// A finished sprite of an item's own render file; the rest is unused then.
    pub custom: Option<crate::item_renderer::Layer>,
    /// Mirrored or not, whatever way the avatar faces.
    pub mirror: Option<bool>,
    pub additive: bool,
}
impl<'a> From<Sprite<'a>> for Layer<'a> {
    fn from(s: Sprite<'a>) -> Self {
        Self {
            cell: s.cell,
            scale: s.scale,
            angle: s.angle,
            pivot_offset: s.pivot,
            mirror: Some(s.flipped),
            additive: s.additive,
            ..Self::base(s.asset, s.size, s.anchor, s.alignment, s.tint)
        }
    }
}
impl<'a> Layer<'a> {
    pub(crate) fn base(
        asset: &'a str,
        size: [u32; 2],
        anchor: [f32; 2],
        alignment: u8,
        tint: [u8; 4],
    ) -> Self {
        Self {
            asset,
            cell: [0, 0],
            size,
            anchor,
            alignment,
            scale: [1., 1.],
            tint,
            angle: 0.,
            pivot_offset: [0., 0.],
            custom: None,
            mirror: None,
            additive: false,
        }
    }
}

/// Native SetupForRender packs alpha in byte0, red/green/blue in bytes1/2/3.
pub(crate) fn color(value: u32) -> [u8; 4] {
    let b = value.to_le_bytes();
    [b[1], b[2], b[3], b[0]]
}

/// 5.63 ColorCombine `140d0e070` with factor 1: a white second colour keeps the first,
/// otherwise every byte becomes a + b - 255, clamped to 0..255.
fn combine(a: u32, b: u32) -> u32 {
    if b == 0xffff_ffff {
        return a;
    }
    let (a, b) = (a.to_le_bytes(), b.to_le_bytes());
    u32::from_le_bytes(std::array::from_fn(|i| (i32::from(a[i]) + i32::from(b[i]) - 255).clamp(0, 255) as u8))
}

/// 5.63 ColorCombineMix `140d0e170`: every byte a + (b - a)·f, truncated.
fn mix(a: u32, b: u32, f: f32) -> u32 {
    let (a, b) = (a.to_le_bytes(), b.to_le_bytes());
    u32::from_le_bytes(std::array::from_fn(|i| {
        let a = f32::from(a[i]);
        ((f32::from(b[i]) - a) * f + a) as i32 as u8
    }))
}

/// The alpha byte gate (`0xe0 < (byte)tint`) the native puts on every colour override.
fn opaque(tint: u32) -> bool {
    tint & 0xff > 0xe0
}

/// 5.63 OnDamage colour override (5.43 140a2dc60): 0x8080ffff for 400 ms.
const HURT: u32 = 0x8080_ffff;
/// 5.63 CalcColors `1403fd345`: the dying avatar's skin and clothes.
const DEAD: u32 = 0xdcf0_c8ff;
/// Colourised, with bare skin as the second colour.
const COLORIZE_WITH_SKIN: u8 = 27;
/// Visual effects that colour an item with item id+1's seed colours and draw a second,
/// overlay-coloured frame (mask 0xc008500000: 20, 22, 27, 38 PETCOLORED, 39).
fn colorized(effect: u8) -> bool {
    effect < 40 && 0xc0_0850_0000u64 >> effect & 1 != 0
}

/// AvatarRenderer +0x38 (skin) and +0x3c (everything else) after CalcColors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Tints {
    pub skin: u32,
    pub other: u32,
}

/// 5.63 AvatarRenderer::CalcColors `1403fd0c0`, for an ordinary (unforced) pass.
/// Not modelled: render-object tints,
/// the pineapple state and the death-standing alpha fade.
pub(crate) fn tints(player: &Player) -> Tints {
    if let Some(force) = crate::state_looks::forced_colour(player) {
        return Tints { skin: force, other: force };
    }
    let mut skin = if player.pose.emote() == Some(Emote::Furious) { 0x6464_ffff } else { player.skin };
    // Paint (+0x2510 bit 25) replaces the skin until it expires.
    if let Some(paint) = player.paint_tint() {
        skin = paint;
    }
    // 1403fd1c1: a war balloon's colour wins over both.
    if let Some(tint) = player.extra.balloon.tint() {
        skin = tint;
    }
    let mut other = 0xffff_ffff;
    // 1403fd23f: while the override lasts both colours move to it, fully for the first
    // 200 ms and back over the last 200 ms. The clothes take the mixed skin colour too.
    let left = (player.hurt_flash * 1000.) as i32;
    if left > 0 {
        let f = if left >= 200 { 1. } else { left as f32 / 200. };
        skin = mix(skin, HURT, f);
        other = skin;
    }
    // 1403fd296: dying with the ordinary death animation.
    if player.dead
        && player.pose.state == crate::avatar_animation::AnimationState::Dead
        && player.styles.death_pose(player, player.styles.pve).is_none()
        && player.body.airlock().is_none()
    {
        skin = DEAD;
        other = DEAD;
    }
    Tints { skin, other }
}

/// What AvatarRenderData's `m_bodyOverrideType` and `m_renderObjectFlags` change: other body
/// sheets (CheckSkinSurfaces and friends, 5.43 140a6dc10) and hidden parts. RenderPortrait
/// (5.63 `14041b0a0`) is the head alone. The default is an ordinary avatar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Body {
    pub head: &'static str,
    pub arm: &'static str,
    pub leg: &'static str,
    /// Sheet, column and row pair of the bare feet; `None` uses the item 250 sheet.
    pub feet: Option<(&'static str, [u32; 2])>,
    pub flags: u32,
    /// Portrait mode, with the scale it will be drawn at.
    pub portrait: Option<f32>,
}
impl Body {
    /// eRenderObjectFlags.
    pub const NO_FEET: u32 = 1;
    pub const NO_LEGS: u32 = 2;
    pub const NO_FACE: u32 = 8;
    /// Ours: only what keeps its colours on a figure of one flat light colour.
    pub const COLOURED_ONLY: u32 = 1 << 31;
    /// Ours: every sprite in its own colours.
    pub const UNTINTED: u32 = 1 << 30;
    pub(crate) fn hides(&self, flag: u32) -> bool {
        self.flags & flag != 0
    }
}
impl Default for Body {
    fn default() -> Self {
        Self {
            head: "game/player_head.rttex",
            arm: "game/player_arm.rttex",
            leg: "game/player_extraleg.rttex",
            feet: None,
            flags: 0,
            portrait: None,
        }
    }
}

#[cfg(test)]
fn layers<'a>(
    player: &Player,
    db: &'a ItemDatabase,
    offset: [f32; 2],
    shadow: bool,
) -> Vec<Layer<'a>> {
    outfit_layers(player, db, offset, shadow, 0)
}

/// The item whose sheet has the bag of the popcorn emote.
pub(crate) const POPCORN_BAG: u16 = 4256;

/// eAvatarParts, the bits of `ItemInfo::hides_parts`.
mod part {
    pub const HEAD: u8 = 1;
    pub const FACE: u8 = 2;
    pub const BODY: u8 = 4;
    pub const FRONT_ARM: u8 = 8;
    pub const BACK_ARM: u8 = 16;
    pub const LEGS: u8 = 32;
}

/// AvatarRenderer::IsAvatarPartHidden (5.63 `1403fe450`): the parts that any worn item hides.
fn hidden_parts(player: &Player, db: &ItemDatabase) -> u8 {
    let items = player.looks().into_iter().filter(|&id| id != 0);
    items.filter_map(|id| db.records.get(id as usize)).fold(0, |parts, item| parts | item.hides_parts)
}

/// Item `id` if it is worn and has a texture.
fn worn(db: &ItemDatabase, id: u16) -> Option<&crate::items::ItemInfo> {
    db.records.get(id as usize).filter(|item| id != 0 && !item.texture.is_empty())
}

/// 5.43 AvatarRenderer::IsHoldingItemNeedToRenderArmInTheBack 140a6e9a0 (and the 2.994
/// dab exception): instruments that keep the back arm behind the body while dabbing.
fn holds_instrument(hand: u16) -> bool {
    matches!(hand, 1570 | 1710 | 1712 | 6044 | 10526)
}

/// 5.43 RenderFrontArm 140a80e80 / 5.63 `140410f1e`-`140410f87`: facepalm keeps these
/// hand items at their normal size.
fn facepalm_keeps_size(hand: u16) -> bool {
    matches!(hand, 1570 | 1710 | 10526 | 1712 | 2890 | 6308 | 4278 | 4644 | 6044 | 7246 | 7996)
}

#[cfg(test)]
fn outfit_layers<'a>(
    player: &Player,
    db: &'a ItemDatabase,
    offset: [f32; 2],
    shadow: bool,
    ms: u64,
) -> Vec<Layer<'a>> {
    figure_layers(player, db, offset, shadow, ms, &Body::default())
}

/// How far below its place the whole wearer is drawn (negative is up) by what carries them.
fn hover(player: &Player, ms: u64) -> f32 {
    if player.extra.seat.sitting || crate::furniture::sleeping_on_bed(player) || player.state[0] & 1 << 16 != 0 {
        return 0.;
    }
    // 5.63 GetClotingAvatarOffset `1403b9d70`: of those who turned into somebody else only
    // Aurora and the Beastformers hover, and nothing lifts the rest.
    use crate::clothing::transformations::Form;
    match crate::clothing::transformations::form(player) {
        Some(Form::Guest(_)) => {
            let looks = player.looks();
            let hovers = looks[8] == 13220 || matches!(looks[3], 14068 | 14070);
            return if hovers { -5. + 2. * effects::pulse(ms, 1000) } else { 0. };
        }
        Some(Form::Tonfa(_) | Form::Dragon(_)) => return 0.,
        _ => {}
    }
    // Bit 7 is a look of the Bumble shoes that keeps its wearer on the ground.
    let grounded = player.body.may_2019 & 1 << 7 != 0;
    // Krampus Crampons stand a pixel deep.
    let crampons = if player.looks()[3] == 10408 { 1. } else { 0. };
    crampons
        + effects::hover(
            &player.looks(),
            !grounded && (player.wardrobe.any("ShouldHover") || effects::floats(player)),
            ms,
        )
        + crate::clothing::classes::lift(player, ms)
        + crate::clothing::hands::lift(player, ms)
        + crate::clothing::transformations::lift(player, ms)
        + mounts::lift(player)
        + mounts::carriage_lift(player)
        + mounts::claw_lift(player)
}
/// The height of `m_offset`, which hands and shoulders add, without the swaying.
pub(crate) fn body_lift(player: &Player) -> f32 {
    body_lift_at(player, 0)
}
/// `m_offset` at this moment.
pub(crate) fn body_lift_at(player: &Player, ms: u64) -> f32 {
    player.pose.lift + hover(player, ms) - crate::body_effects::fighter_raises(player) + player.wardrobe.offset()
}

pub(crate) fn figure_layers<'a>(
    player: &Player,
    db: &'a ItemDatabase,
    offset: [f32; 2],
    shadow: bool,
    ms: u64,
    look: &Body,
) -> Vec<Layer<'a>> {
    if crate::body_effects::vanished(player) || crate::special_deaths::hidden(player) {
        return Vec::new();
    }
    let phase = (ms / 200 & 1) as u32;
    let center = (player.position[0] + player.size[0] * 0.5).floor() + offset[0];
    let ground = (player.position[1] + player.size[1]).floor() + offset[1] + player.pose.lift;
    // Items with a render file of their own (`clothing/render.rs`).
    let wardrobe = &player.wardrobe;
    let whole = look.portrait.is_none();
    let hover = if whole { hover(player, ms) } else { 0. };
    // The star fighter shoes carry the avatar, or unfold into a craft that hides it.
    let fighter = whole && crate::body_effects::fighter(player);
    let raised = if whole { crate::body_effects::fighter_raises(player) } else { 0. };
    let bottom = ground + hover - raised + if whole { wardrobe.offset() } else { 0. };
    let fx = &player.effects;
    let classed = |slot: usize| {
        crate::clothing::classes::replaces(player, slot)
            || crate::clothing::hands::worn_replaces(player, slot)
            || crate::clothing::custom::replaces(player, slot)
            || crate::clothing::ancestral::replaces(player, slot)
            || crate::clothing::transformations::replaces(player, slot)
            || matches!((slot, player.looks()[slot]), (3, 10666) | (1, 10810))
    };
    let launcher = crate::clothing::launchers::hold(player, ms).filter(|_| whole);
    let angles = crate::clothing::hands::arm_angles(player, wardrobe.arms(player.pose.angles));
    let mut angles = launcher.map_or(angles, |hold| hold.arms);
    // 5.43 `RenderBackArm`: it holds the tow rope.
    if mounts::tows(player) && player.pose.interaction.is_none() && !player.extra.seat.sitting {
        angles[0] = 270.;
    }
    let held_moves = launcher.map_or([0.; 2], |hold| hold.shift);
    let steps = wardrobe.feet(player.pose.bob);
    // Shoes float along with their wearer (5.43 `RenderShoes`).
    let sole = ground + hover;
    // Two rifles and an anchor shake both arms.
    let shaken = if whole {
        crate::clothing::aimed::shift(player, ms) * if player.facing_left { -1. } else { 1. }
    } else {
        0.
    };
    // Every worn item is asked, and a hidden part takes the clothes on it along.
    let parts = hidden_parts(player, db);
    let hidden = |part: u8| parts & part != 0;
    let covers = |slot: usize| match slot {
        0 | 7 => part::HEAD,
        4 => part::FACE,
        2 | 3 => part::LEGS,
        1 | 6 | 8 => part::BODY,
        _ => 0,
    };
    // A surfer's ordinary shoes and bare feet give way to the board.
    let afloat = whole && surfing::hides_shoes(player);
    let own = |result: &mut Vec<Layer<'a>>, list: &str| {
        let on = match list {
            "RenderHat" | "RenderBackHat" | "RenderHair" | "RenderBackHair" => part::HEAD,
            "RenderFaceItem" => part::FACE,
            "RenderPants" | "RenderShoes" => part::LEGS,
            "RenderShirt" | "RenderBackpack" | "RenderFrontpack" | "RenderChestItem" => part::BODY,
            "RenderHandItem" | "HandUnderFrontArm" | "HandOverFrontArm" => part::FRONT_ARM,
            "RenderBackHandItem" | "HandUnderBackArm" | "HandOverBackArm" => part::BACK_ARM,
            _ => 0,
        };
        if hidden(on) || fighter && list.contains("Hand") || afloat && list == "RenderShoes" {
            return;
        }
        let shown = ["RenderHat", "RenderBackHat", "RenderHair", "RenderBackHair", "RenderFaceItem"];
        if whole || shown.contains(&list) {
            result.extend(wardrobe.layers(list, shadow, [center, sole]).into_iter().map(|layer| Layer {
                custom: Some(layer),
                ..Layer::base("", [0; 2], [0.; 2], 0, WHITE)
            }));
            let tint = if shadow { [0, 0, 0, 255] } else { color(tints(player).other) };
            // RenderPortrait lowers these two by 10 px, as below.
            let worn = player.looks();
            let low = !whole && matches!((list, worn[0], worn[4]), ("RenderHat" | "RenderBackHat", 0x2a34, _) | ("RenderFaceItem", _, 0x2dc8));
            let bottom = bottom + if low { 10. } else { 0. };
            let fig = effects::Figure { center, bottom, tint, shadow, ms };
            result.extend(crate::clothing::classes::layers(list, player, fig, fx).into_iter().map(Layer::from));
            result.extend(crate::clothing::ancestral::layers(list, player, fig).into_iter().map(Layer::from));
            if whole && !effects::hand_away(player, db) {
                let skin = if shadow { [0, 0, 0, 255] } else { color(tints(player).skin) };
                let held = crate::clothing::hands::layers(list, player, fig, fx, angles, skin);
                result.extend(held.into_iter().map(Layer::from));
            }
            if whole {
                result.extend(crate::clothing::hands::worn_layers(list, player, fig).into_iter().map(Layer::from));
                result.extend(crate::clothing::custom::layers(list, player, db, fig, fx).into_iter().map(Layer::from));
                styled(result, list, player, fig);
                let formed = crate::clothing::transformations::layers(list, player, &player.forms, fig);
                result.extend(formed.into_iter().map(Layer::from));
            }
        }
    };
    let emote = player.pose.emote();
    let head = player.pose.head;
    let f = u32::from(player.facing_left) as f32;
    let black = [0, 0, 0, 255];
    let tints = tints(player);
    // Galaxy Skin blackens the whole body but the face.
    let galaxy = !shadow && whole && crate::clothing::look_changes::galaxy_skin(player);
    let face_skin = if shadow { black } else { color(tints.skin) };
    let skin = if galaxy { black } else { face_skin };
    let other = tints.other;
    let tint = if shadow { black } else { color(other) };
    let balloon = player.extra.balloon;
    let hand_id = player.looks()[5];
    let punching = player.pose.interaction.as_ref().is_some_and(|a| !a.build);
    let building = player.pose.interaction.as_ref().is_some_and(|a| a.build);

    let mut result = Vec::with_capacity(16);
    let figure = effects::Figure { center, bottom, tint, shadow, ms };
    if let Some(whole_figure) = effects::rayman(player, db, figure, fx).filter(|_| whole) {
        return vec![whole_figure.into()];
    }
    if whole {
        if let Some(drawn) = crate::body_effects::whole(player, figure) {
            return drawn.into_iter().map(Layer::from).collect();
        }
        if let Some(drawn) = crate::clothing::transformations::whole(player, &player.forms, figure) {
            return drawn.into_iter().map(Layer::from).collect();
        }
        if crate::body_effects::fighter_hides_body(player) {
            let mut drawn = crate::body_effects::fighter_layers(player, db, figure);
            drawn.extend(crate::body_effects::front(player, db, figure));
            return drawn.into_iter().map(Layer::from).collect();
        }
    }
    let look_of = |slot: usize| {
        let item = worn(db, player.looks()[slot])?;
        effects::look(item, ms, fx.back_active())
    };
    let generic = |slot: usize| {
        let id = player.looks()[slot];
        let item = worn(db, id)?;
        let asset = std::str::from_utf8(&item.texture).ok()?;
        // The comet hair's sheet has 64x64 cells.
        let size = crate::tile_visuals::main_frame_size(item).map(|v| v as u32);
        let mut layer = Layer::base(asset, size, [center, bottom], 2, tint);
        layer.cell = [item.texture_x as u32, item.texture_y as u32];
        // Windows 1400eb55c (hair), 1400ebc04 (hat), 1400eaff4 (face),
        // 1400ea728 (chest). The atlas includes transparent padding.
        let effect = item.visual_effect;
        layer.anchor[1] -= match (slot, effect) {
            (7, 12 | 17) => 0.,
            (7, 47 | 48) => 6.,
            (0 | 7, _) | (4 | 8, 23 | 24) => 16.,
            _ => 0.,
        };
        // Face items move with the face, hair and hats half as far.
        let share = match slot {
            4 => 1.,
            0 | 7 => 0.5,
            _ => 0.,
        };
        layer.anchor[0] += head[0] * share;
        layer.anchor[1] += head[1] * share;
        if slot == 3 {
            layer.anchor[0] += crate::clothing::own_pictures::shoes_ahead(player);
        }
        if !shadow {
            let mut colour = other;
            // 5.63 FUN_1403fd040 (pants 14041a290, face item 1404102a0): effect 21 takes
            // the overlay colour of shirt id+1.
            if matches!(slot, 2 | 4) && effect == 21 && opaque(colour) {
                if let Some(seed) = db.records.get(player.looks()[1] as usize + 1).filter(|s| s.id > 1) {
                    colour = combine(seed.seed_overlay_color, colour);
                }
            }
            // SKINTINT (14): 5.63 RenderShirt 14041bfc0 and RenderFaceItem 1404102a0 take
            // the skin colour; RenderPants never tests it.
            if effect == 14 && matches!(slot, 1 | 4) {
                colour = tints.skin;
            }
            // 5.43 RenderHair 140a862c0 (AR:13319): the hair dye combines with the colour.
            let dye = player.pose.appearance.hair_dye;
            if slot == 7 && dye != 0 && opaque(colour) {
                colour = combine(colour, dye);
            }
            colour = crate::clothing::look_changes::rainbow(item, colour, ms);
            // Every worn part ends with the balloon tint (5.63 14041a503, 14041c23d and so on).
            layer.tint = color(balloon.wash(colour));
        }
        // Common two-frame animations use the shared 200 ms clock.
        layer.cell[0] += match (slot, effect) {
            (3, _) if crate::clothing::own_pictures::one_cell(id) => 0,
            (0..=4 | 6..=8, 4 | 7) | (4 | 8, 24) | (7, 16) => phase,
            (6, 22) => phase * 2,
            _ => 0,
        };
        match (slot, id) {
            (0, _) => {
                let (ahead, more) = crate::hat_details::hat(player);
                layer.anchor[0] += if player.facing_left { -ahead } else { ahead };
                layer.cell[0] += more;
            }
            // `14041c1b1`: the winter teddy suit breathes only under its own mask.
            (1, 7386) if player.looks()[0] == 7388 => layer.cell[0] += (ms / 200 % 6) as u32,
            // `1401a28a0`: the Murf Hood is open or closed.
            (7, 12108) => layer.cell = [if player.body.may_2019 & 1 << 22 != 0 { 28 } else { 29 }, 19],
            // `14040e59c`: a broken Heart Necklace.
            (8, 5652) if player.state[1] & 1 << 5 != 0 => layer.cell[0] += 1,
            // `14040e68a`: the Monkey On Your Back blinks with its wearer.
            (8, 2900) if player.pose.blink >= 1. => layer.cell[0] = u32::from(item.texture_x) + 2,
            // `1404105c3`: 2-Face shows its other side to the right.
            (4, 7300) if !player.facing_left => layer.cell[0] = u32::from(item.texture_x) + 1,
            _ => {}
        }
        if let Some(look) = look_of(slot) {
            let rests = slot == 3 && crate::clothing::own_pictures::rests(player);
            layer.cell = if rests { [item.texture_x as u32, item.texture_y as u32] } else { look.cell.unwrap_or(layer.cell) };
            if look.skin {
                layer.tint = face_skin;
            }
        }
        if galaxy && crate::clothing::look_changes::galaxy_blackens(player, slot) {
            layer.tint = black;
        }
        if slot == 7 {
            layer.cell = effects::hair_cell(player, ms, fx).unwrap_or(layer.cell);
            // `14021d29a`: the snakes of the Slithering Serpent Hair bite in a punch.
            if id == 8814 && effects::Motion::of(player).punching {
                layer.cell = effects::second_cell(item, ms).unwrap_or(layer.cell);
            }
        }
        Some(layer)
    };
    let wearable = |slot: usize| {
        // Effect 28 (NO_RENDER) keeps a face item off the screen (5.63 RenderFaceItem
        // 1404103ff), and the fangs and the sabertooth are expressions, not pictures.
        let unseen = slot == 4
            && (matches!(player.looks()[4], 1170 | 1336)
                || whole && crate::clothing::look_changes::face_hidden(player)
                || worn(db, player.looks()[4]).is_some_and(|item| item.visual_effect == 28));
        generic(slot).filter(|_| !wardrobe.replaces(slot) && !classed(slot) && !hidden(covers(slot)) && !unseen)
    };
    // 5.43 RenderHair AR:13380 / RenderShirt: colourised items draw the base frame in item
    // id+1's seed colour and a second frame (+1) in its overlay colour.
    let colorize = |result: &mut Vec<Layer<'a>>, slot: usize, layer: Option<Layer<'a>>| {
        let Some(mut layer) = layer else { return };
        let id = player.looks()[slot] as usize;
        let item = &db.records[id];
        let seed = db.records.get(id + 1);
        if shadow || !colorized(item.visual_effect) || !opaque(other) || seed.is_none() {
            result.push(layer);
            return;
        }
        let seed = seed.unwrap();
        let dye = if slot == 7 { player.pose.appearance.hair_dye } else { 0 };
        let dyed = |c: u32| if dye != 0 { combine(c, dye) } else { c };
        // A balloon hit colours the base frame of hair (5.63 140416333), but not a shirt's:
        // RenderShirt combines the seed colour after the tint. The top frames keep theirs.
        let base = dyed(combine(seed.seed_color, other));
        layer.tint = color(if slot == 7 { balloon.wash(base) } else { base });
        let mut top = Layer { tint: color(dyed(combine(seed.seed_overlay_color, other))), ..layer };
        top.cell[0] += 1;
        result.push(layer);
        result.push(top);
    };
    // An item with the glow and second picture items.dat gives it.
    let put = |result: &mut Vec<Layer<'a>>, slot: usize, layer: Option<Layer<'a>>| {
        let look = look_of(slot).unwrap_or_default();
        if let Some(layer) = layer.filter(|_| look.glows && !shadow) {
            result.extend(glow(&layer, player, ms));
        }
        if matches!(slot, 1 | 7) {
            colorize(result, slot, layer);
        } else {
            result.extend(layer);
        }
        if let (Some(layer), Some(cell)) = (layer, look.over) {
            result.push(over(layer, cell, look, shadow, ms));
        }
        if !shadow
            && let (Some(layer), Some(item)) = (layer, worn(db, player.looks()[slot]))
            && let Some(pulse) = crate::clothing::look_changes::pulse(item, slot, layer.tint, ms)
        {
            result.push(pulsing(layer, pulse));
        }
    };
    // 1400e0e6c and 1400e4a9c use the shirt material as a linear sleeve
    // index. 14027d68c selects which materials have a second colored cell.
    // The balloon tint replaces the back sleeve's colours (5.63 14040936b, 140409560) and
    // combines with the front one's (5.43 RenderArmAndSleeve 140a78530).
    let armless = whole
        && (effects::hides_arms(player, db) || crate::clothing::transformations::hides_arms(player, &player.forms));
    let mut no_arms = if whole { crate::clothing::hands::no_arms(player) } else { [false; 2] };
    no_arms[1] |= whole && crate::clothing::custom::hides_front_arm(player, ms);
    let push_arm = |result: &mut Vec<Layer<'a>>, arm: Layer<'a>, front: bool| {
        if armless || no_arms[usize::from(front)] || hidden(if front { part::FRONT_ARM } else { part::BACK_ARM }) {
            return;
        }
        let anchor = arm.anchor;
        let angle = arm.angle;
        let scale = arm.scale;
        let ordinary = arm.asset == look.arm;
        result.push(arm);
        let id = player.looks()[1] as usize;
        if shadow || !ordinary || id == 0 {
            return;
        }
        let (Some(shirt), Some(seed)) = (db.records.get(id), db.records.get(id + 1)) else {
            return;
        };
        let index = u32::from(shirt.material);
        if index == 1 || index >= 16 {
            return;
        }
        for (cell, value) in [
            (index, seed.seed_color),
            (index + 1, seed.seed_overlay_color),
        ] {
            let value = match balloon.tint() {
                Some(tint) if front => combine(value, tint),
                _ => balloon.wash(value),
            };
            let mut sleeve = Layer::base(
                "game/player_sleeve.rttex",
                [32, 32],
                anchor,
                1,
                if galaxy { black } else { color(value) },
            );
            sleeve.cell = [cell % 4, cell / 4];
            sleeve.angle = angle;
            sleeve.scale = scale;
            sleeve.pivot_offset = [0., 1.];
            result.push(sleeve);
            if !matches!(index, 0 | 2 | 4 | 6 | 10) {
                break;
            }
        }
    };
    if let Some(scale) = look.portrait {
        // RenderPortrait: face items 4260 and 4288 replace the whole head, 6 px up at any scale.
        // What hangs behind the head stays.
        if matches!(player.looks()[4], 0x10a4 | 0x10c0) {
            own(&mut result, "RenderBackHat");
            own(&mut result, "RenderBackHair");
            if let Some(mut mask) = wearable(4) {
                mask.anchor[1] -= 6. / scale;
                result.push(mask);
            }
            return result;
        }
    }
    let shirt = worn(db, player.looks()[1]);
    // TILE_VISUAL_EFFECT_NO_ARMS (8): 5.63 Render `140403413` skips RenderFrontArm.
    let no_arms = look.portrait.is_some() || shirt.is_some_and(|item| item.visual_effect == 8);
    // 5.63 calls RenderAura once, before the whole body (`140402433`), then RenderBehind.
    own(&mut result, "RenderAura");
    if whole {
        result.extend(effects::aura(player, figure).map(Layer::from));
    }
    own(&mut result, "RenderBehind");
    if whole && !classed(8) && !hidden(part::BODY) {
        result.extend(effects::mech(player, db, figure).map(Layer::from));
    }
    match effects::back(player, db, figure, fx).filter(|_| whole && !wardrobe.replaces(6) && !classed(6) && !hidden(part::BODY)) {
        Some(wings) => result.extend(wings.into_iter().map(Layer::from)),
        None => put(&mut result, 6, wearable(6)),
    }
    for list in ["RenderBackpack", "RenderBackHat", "RenderBackHair", "RenderChestBackItem"] {
        own(&mut result, list);
    }
    let mut arm = Layer::base(
        look.arm,
        [6, 10],
        [center + 8. - 16. * f + shaken, bottom - 14.],
        5,
        skin,
    );
    arm.angle = (1. - 2. * f) * angles[0];
    arm.pivot_offset = [0., 1.];
    if let Some(action) = player.pose.stretched() {
        arm.asset = "game/player_puncharm.rttex";
        arm.size = [20, 48];
        arm.cell = [9, 0];
        arm.scale = action.scale;
        // Native special arm passes the absolute angle directly, unlike ordinary limbs.
        arm.angle = angles[0];
    }
    let shirt_overlay = |base: [u8; 4]| match (shadow, shirt.map(|s| s.material), db.records.get(player.looks()[1] as usize + 1)) {
        (false, Some(2), Some(seed)) => color(combine(seed.seed_overlay_color, other)),
        _ => base,
    };
    if let Some(thumb @ (Emote::Yes | Emote::No)) = emote {
        // 1400e4a9c: thumbs up or down, in the color of a long sleeve.
        arm.asset = "game/player_arm_thumbsup.rttex";
        arm.size = [8, 10];
        (arm.cell, arm.pivot_offset) =
            if thumb == Emote::Yes { ([0, 0], [2. * f - 1., 1.]) } else { ([1, 0], [0., 2.]) };
        arm.tint = shirt_overlay(arm.tint);
    }
    if emote == Some(Emote::Sassy) {
        // 5.43 RenderBackArm AR:7053: a pointing finger, 16 px up, pivot (0, 2). Its x wobble
        // samples SinPulse at whole seconds (always 0 or sin π) and is left out.
        arm.asset = "game/player_arm_pointerup.rttex";
        arm.size = [8, 16];
        arm.cell = [0, 0];
        arm.anchor[1] -= 2.;
        arm.pivot_offset = [0., 2.];
        arm.tint = shirt_overlay(arm.tint);
    }
    // Raised shoulders: a shrug lifts both arms, folding draws them in and in front.
    let (raise, inward) = match emote {
        Some(Emote::Shrug) => (head[1] * -4., 0.),
        Some(Emote::Fold) => (head[1], (1. - 2. * f) * 2. * head[1]),
        _ => (0., 0.),
    };
    let moved = wardrobe.moved(false);
    let moved = [moved[0] + held_moves[0], moved[1] + held_moves[1]];
    arm.anchor = [arm.anchor[0] - inward + moved[0], arm.anchor[1] + raise + moved[1]];
    // 5.43 RenderBackArm AR:6708: shaking the head draws the back arm 1.5 times larger.
    if emote == Some(Emote::Smh) {
        arm.scale = [arm.scale[0] * 1.5, arm.scale[1] * 1.5];
    }
    // 5.63 CheckIfRenderBackArmInTheBack `1403fd5e0` (5.43 140a6d8c0): not for smh or a fold,
    // not for a dab unless holding an instrument, and not under a NO_ARMS shirt unless the
    // avatar builds or punches (Rust only models the ordinary punch, which shows it).
    let dab_only = emote == Some(Emote::Dab);
    let behind = look.portrait.is_none()
        && !matches!(emote, Some(Emote::Smh | Emote::Fold))
        && !(dab_only && !holds_instrument(hand_id))
        && (!no_arms || building || punching);
    // 1400efe28: folding and dabbing cross this arm over the chest.
    let folded = emote == Some(Emote::Fold) || dab_only && !holds_instrument(hand_id);
    let mut smh_arm = None;
    let mut front_back_arm = None;
    let item_first = wardrobe.any("RenderBackArmAfterItem");
    if item_first {
        own(&mut result, "RenderBackHandItem");
    }
    if whole && !hidden(part::BACK_ARM) {
        result.extend(effects::off_hand(player, db, figure).map(Layer::from));
    }
    own(&mut result, "HandUnderBackArm");
    if behind {
        push_arm(&mut result, arm, false);
    } else if emote == Some(Emote::Smh) {
        smh_arm = Some(arm);
    } else if folded {
        front_back_arm = Some(arm);
    }
    own(&mut result, "HandOverBackArm");
    if !item_first {
        own(&mut result, "RenderBackHandItem");
    }
    // 1400e60c8 selects the exposed skin by shirt and pants presence.
    let mut body = Layer::base(
        look.head,
        [32, 32],
        [center, bottom],
        2,
        skin,
    );
    body.cell[0] = u32::from(player.looks()[1] != 0) | (u32::from(player.looks()[2] != 0) << 1);
    body.cell[1] = u32::from(whole && mounts::legless(player));
    if look.portrait.is_some() {
        // The severed head is a 32x16 cell whose bottom is 16 px above the baseline.
        body = Layer::base("game/player_severedhead.rttex", [32, 16], [center, bottom - 16.], 2, skin);
        if let Some((sheet, cell)) = crate::small_details::portrait_head(player) {
            body = Layer { cell, ..Layer::base(sheet, [32, 32], [center, bottom - 16.], 2, skin) };
        }
    }
    // The jack o' lantern is the head: its class has NO_HEAD and NO_FACE (0x108).
    let headless = whole && player.looks()[0] == 10166;
    // 5.43 RenderBody AR:8881: without a head or a body, the other half has its own picture.
    match (hidden(part::HEAD) || headless, hidden(part::BODY)) {
        (true, true) => {}
        (true, false) if look.portrait.is_none() => {
            result.push(Layer { asset: "game/player_body_only.rttex", ..body });
        }
        (false, true) if look.portrait.is_none() => {
            let mut head = Layer::base("game/player_severedhead.rttex", [32, 16], [center, bottom - 16.], 2, skin);
            head.cell = [body.cell[0], 0];
            result.push(head);
        }
        _ => result.push(body),
    }
    let legs = look.portrait.is_none() && !look.hides(Body::NO_LEGS) && !hidden(part::LEGS);
    let bare_legs = legs && !wardrobe.hides_legs() && !(whole && mounts::no_legs(player));
    let stretch = if whole { mounts::leg_stretch(player) } else { 0. };
    for (i, bob) in [steps[1], steps[0]]
        .into_iter()
        .enumerate()
    {
        let height = bob + 2. + stretch;
        if height <= 0. || !bare_legs {
            continue;
        }
        let x = if i == 0 {
            center - 8. + 8. * f
        } else {
            center - 8. * f
        };
        let mut leg = Layer::base(
            look.leg,
            [8, 16],
            [x, bottom - 4.],
            0,
            skin,
        );
        leg.cell = [i as u32, 0];
        leg.scale = [1., height];
        result.push(leg);
    }
    let face_item = worn(db, player.looks()[4]);
    // 5.63 Render `140403599`: an UNDERFACE (13) face item is drawn before the face.
    let under_face = face_item.is_some_and(|item| item.visual_effect == 13);
    if under_face {
        put(&mut result, 4, wearable(4));
        own(&mut result, "RenderFaceItem");
    }
    let (mut expression, alternate) = player.pose.face_sheet(player.pose.clock);
    if !alternate && player.pose.shown_mood() == 0 && emote != Some(Emote::Sleep) && player.pose.body_frame != 5 {
        // 1400e6794: these face items bring their own expression.
        expression = match player.looks()[4] {
            1170 => 23,
            1336 => 24,
            2698 => 7,
            _ => expression,
        };
    }
    if let Some(stung) = crate::weapon_feedback::stung_face(player) {
        expression = stung;
    }
    if let Some(sick) = player.pose.sick_face() {
        expression = sick;
    }
    let cell = [expression % 8, expression / 8];
    let mut face_at = [center + head[0], bottom + head[1]];
    if player.pose.face_shakes() {
        // The original rolls -1 to 1 px on both axes for every frame.
        let noise = (player.pose.clock as u32 / 16).wrapping_mul(0x9e37_79b1);
        face_at[0] += (noise >> 24) as f32 / 127.5 - 1.;
        face_at[1] += (noise >> 16 & 0xff) as f32 / 127.5 - 1.;
    }
    if !shadow && !hidden(part::FACE) && !headless {
        // 5.43 RenderFace 140a7f880 (AR:10010-10037): eyes in the eye colour, face lines in
        // the clothing colour, pupils in the pupil colour. Alternate moods use the second set.
        let sheets = if alternate {
            ["game/player_eyes3.rttex", "game/player_face2.rttex", "game/player_iris1.rttex"]
        } else {
            ["game/player_eyes.rttex", "game/player_face.rttex", "game/player_eyes2.rttex"]
        };
        let colours = [
            player.pose.appearance.eye_color(),
            other,
            player.pose.appearance.pupil_color(),
        ];
        // NO_FACE (5.43 AR:10015) skips these three and keeps the skin-coloured lines below. So
        // do state bits 4 and 12, which the server sets (5.63 RenderFace 14040fa93, 14040faad).
        let faceless = look.hides(Body::NO_FACE) || player.state[0] & (1 << 4 | 1 << 12) != 0;
        let eyes = if faceless { 0 } else { 3 };
        for (asset, colour) in sheets.into_iter().zip(colours).take(eyes) {
            let mut face = Layer::base(asset, [32, 32], face_at, 2, color(colour));
            face.cell = cell;
            result.push(face);
            if expression == 30 && !alternate {
                // Pupils circle once every two seconds.
                let (sin, cos) = (-player.pose.timer * std::f32::consts::PI).sin_cos();
                let at = [face_at[0] + 2. * cos * (1. - 2. * f), face_at[1] + 2. * sin];
                let mut pupils = Layer::base(asset, [32, 32], at, 2, color(colour));
                pupils.cell = [7, cell[1]];
                result.push(pupils);
            }
        }
        let mut face = Layer::base(sheets[1], [32, 32], face_at, 2, face_skin);
        face.cell = [cell[0], cell[1] + 4];
        result.push(face);
        if expression == 0 && player.pose.blink >= 1. {
            let mut lids = Layer::base(sheets[1], [32, 32], face_at, 2, face_skin);
            lids.cell = [5, 3];
            result.push(lids);
        }
    }
    // NO_FEET hides worn shoes as well, except the two of ItemIgnoresNoFeetFlag.
    let feet = look.portrait.is_none()
        && !hidden(part::LEGS)
        && (!look.hides(Body::NO_FEET) || matches!(player.looks()[3], 0x23b0 | 0x23b2));
    // Native zero-footwear: texture250 + metadata832. Paired feet share a column;
    // the two rows select right/left bare feet. Adjacent columns are DIFFERENT shoes.
    let push_bare = |result: &mut Vec<Layer<'a>>| {
        let plain = || {
            let asset = std::str::from_utf8(&db.records.get(250)?.texture).ok().filter(|asset| !asset.is_empty())?;
            let cells = db.records.get(832)?;
            Some((asset, [cells.texture_x as u32, cells.texture_y as u32]))
        };
        let Some((asset, [column, pair])) = look.feet.or_else(plain).filter(|_| feet) else { return };
        for i in 0..2 {
            let down = if whole && surfing::board_in_hand(player) { 1. } else { 0. };
            let mut foot = Layer::base(asset, [32, 32], [center, sole + steps[i] + down], 2, skin);
            foot.cell = [column, pair * 2 + 1 - i as u32];
            result.push(foot);
        }
    };
    // `RaptorLegsLogics::RenderPants`, 5.63 `14012a3a0`: Raptor Legs have feet of their own, and
    // shoes show with them only if they are something to ride.
    let clawed = whole && player.looks()[2] == 6294 && !hidden(part::LEGS) && !afloat;
    let trousers = |result: &mut Vec<Layer<'a>>, down: f32| {
        let up = u32::from(clawed && player.clothing_punches.late.claws_up());
        put(result, 2, wearable(2).filter(|_| !wardrobe.hides_pants()).map(|mut layer| {
            layer.anchor[1] += down;
            layer.cell[0] += up;
            layer
        }));
        if clawed && let Some(legs) = wearable(2) {
            let still = mounts::skates(player) && player.looks()[3] != 12888;
            for (i, step) in steps.into_iter().enumerate() {
                let y = sole - mounts::claw_lift(player) + if still { 0. } else { step };
                let mut claw = Layer::base("game/player_feet7.rttex", [32, 32], [center, y], 2, legs.tint);
                claw.cell = [4 + up, 4 + i as u32];
                result.push(claw);
            }
        }
        own(result, "RenderPants");
    };
    let push_shoes = |result: &mut Vec<Layer<'a>>| if !feet || afloat || clawed && !mounts::rides(player) {
    } else if fighter {
        let figure = effects::Figure { bottom: bottom + raised, ..figure };
        result.extend(crate::body_effects::fighter_layers(player, db, figure).into_iter().map(Layer::from));
    } else if whole
        && !hidden(part::LEGS)
        && let Some(parts) =
            mounts::carriage_parts(player, db, effects::Figure { bottom: sole, ..figure }, skin, steps)
    {
        result.extend(parts.into_iter().map(|part| match part {
            mounts::Part::Picture(sprite) => Layer::from(sprite),
            mounts::Part::Rein { from, to, colour } => line(from, to, colour),
        }));
    } else if let Some(mut shoe) = wearable(3) {
        let towed = mounts::towed(player, effects::Figure { bottom: sole, ..figure }).filter(|_| whole);
        // 5.43 RenderFoot AR:15344: the team shoes 1812..=1820 take the team's own pair.
        let team = player.extra.battle.team;
        if (1812..=1820).contains(&player.looks()[3])
            && team != crate::battle::NO_TEAM
            && let Some(item) = db.records.get(1812 + 2 * team as usize)
        {
            shoe.cell = [item.texture_x as u32, item.texture_y as u32];
        }
        let id = player.looks()[3];
        if mounts::open(id) {
            push_bare(result);
        }
        let side = 1. - 2. * f;
        let push = |result: &mut Vec<Layer<'a>>, item: u16, mut sheet: Layer<'a>, halves: [mounts::Half; 2]| {
            let record = &db.records[item as usize];
            // Colourised shoes have a second picture beside the first, like shirts.
            let seed = db
                .records
                .get(item as usize + 1)
                .filter(|_| !shadow && colorized(record.visual_effect) && opaque(other));
            if let Some(seed) = seed {
                sheet.tint = color(combine(seed.seed_color, other));
            }
            for (i, half) in halves.into_iter().enumerate() {
                let wide = if item == crate::clothing::late_emitters::SLED {
                    player.clothing_punches.late.sled_width()
                } else {
                    1.
                };
                let at = [center + side * half.at[0] * wide, sole + half.at[1]];
                let mut foot = Layer::base(sheet.asset, [32, 32], at, 2, sheet.tint);
                foot.scale[0] *= wide;
                foot.cell = [sheet.cell[0] + half.column, sheet.cell[1] * 2 + 1 - i as u32];
                if whole && item == 9648 && player.surfing() {
                    foot.cell = surfing::cells(item)[i];
                }
                if whole && item == id && !player.surfing() {
                    let figure = effects::Figure { bottom: sole + steps[i], ..figure };
                    result.extend(crate::clothing::own_pictures::thruster(player, figure, i == 1).map(Layer::from));
                }
                result.push(foot);
                if let Some(seed) = seed {
                    foot.cell[0] += 1;
                    let own = record.visual_effect == COLORIZE_WITH_SKIN;
                    foot.tint = if own { skin } else { color(combine(seed.seed_overlay_color, other)) };
                    result.push(foot);
                }
                if whole && item == id && !player.surfing() {
                    let figure = effects::Figure { bottom: sole + steps[i], ..figure };
                    result.extend(crate::clothing::own_pictures::roller_light(player, figure, i == 1).map(Layer::from));
                }
            }
        };
        if whole {
            for steed in mounts::steeds(player, steps, ms) {
                let Some(item) = worn(db, steed.item) else { continue };
                let Ok(asset) = std::str::from_utf8(&item.texture) else { continue };
                let tint = match (shadow, steed.dark) {
                    (true, _) => black,
                    (_, true) => [128, 128, 128, 255],
                    _ => WHITE,
                };
                let mut sheet = Layer::base(asset, [32, 32], [0.; 2], 2, tint);
                sheet.cell = [item.texture_x as u32, item.texture_y as u32];
                push(result, steed.item, sheet, steed.halves);
                let at = [center + side * steed.at[0], sole + steed.at[1]];
                let figure = effects::Figure { center: at[0], bottom: at[1], ..figure };
                result.extend(crate::body_effects::shoe_wings(player, db, figure, steed.item, !steed.dark).map(Layer::from));
            }
        }
        let halves = if whole {
            let rate = u64::from(db.records[id as usize].audio_volume);
            mounts::shoes(player, if rate == 0 { 200 } else { rate }, steps, ms)
        } else {
            steps.map(|step| mounts::Half { column: 0, at: [0., step] })
        };
        push(result, id, shoe, halves);
        result.extend(towed.into_iter().flatten().map(Layer::from));
    } else if whole
        && (classed(3) && !crate::clothing::classes::bare_feet(player)
            || wardrobe.replaces(3) && !wardrobe.any("NeedRenderBareFeetWithShoesItem"))
    {
    } else {
        push_bare(result);
    };
    // 5.43 AvatarRenderer::Render 140a71f70 (AR:4303-4390), ordinary path: shoes unless
    // IsForeground (item flag 0x2000, 140c992b0), pants, foreground shoes, shirt, then the
    // chest item. `mounts` has the order for those who ride.
    let in_front = |id: u16| db.records.get(id as usize).is_some_and(|item| id != 0 && item.flags & 0x2000 != 0);
    let shoes_in_front = in_front(player.looks()[3]) || mounts::tows(player) && matches!(player.looks()[2], 6294 | 3464);
    // The cardboard box shows only the shoes, itself, the front arm and what is in front.
    let boxed = whole && crate::clothing::transformations::stealth(player);
    if boxed {
        result.clear();
        push_shoes(&mut result);
        own(&mut result, "RenderShoes");
        result.push(crate::clothing::transformations::stealth_box(player, figure).into());
    }
    let kept = result.len();
    let ride = (whole && legs)
        .then(|| crate::clothing::look_changes::rider_legs(player, db, figure, other, tints.skin))
        .flatten();
    let between = !shoes_in_front || ride.as_ref().is_some_and(|ride| ride.always_between);
    let near = ride.map(|mut ride| {
        if galaxy {
            (ride.far.tint, ride.near.tint) = (black, black);
        }
        result.push(ride.far.into());
        ride.near
    });
    let mounted = if whole && near.is_none() { mounts::steps(player, shoes_in_front) } else { None };
    let mount = |result: &mut Vec<Layer<'a>>, steps: &[mounts::Step]| {
        for &step in steps {
            match step {
                mounts::Step::Shoes => {
                    push_shoes(result);
                    own(result, "RenderShoes");
                }
                mounts::Step::BareFeet => push_bare(result),
                mounts::Step::Trousers(..) if !legs || wardrobe.hides_pants() => {}
                mounts::Step::Trousers(mounts::Trousers::Worn, down) => {
                    trousers(result, down);
                }
                mounts::Step::Trousers(picture, down) => {
                    let colours = [other, tints.skin];
                    result.extend(
                        crate::clothing::look_changes::mounted_legs(player, db, figure, colours, picture, down).map(|legs| {
                            let mut legs = Layer::from(legs);
                            if galaxy {
                                legs.tint = black;
                            }
                            legs
                        }),
                    );
                }
            }
        }
    };
    if let Some([before, _]) = &mounted {
        mount(&mut result, before);
    } else if between {
        push_shoes(&mut result);
        own(&mut result, "RenderShoes");
    }
    if mounted.is_some() {
    } else if let Some(near) = near {
        result.push(near.into());
    } else if legs {
        trousers(&mut result, 0.);
    }
    if mounted.is_none() && !between {
        push_shoes(&mut result);
        own(&mut result, "RenderShoes");
    }
    // The board from the hand is under the feet of somebody who rides it.
    if let Some(board) = surfing::carried_board(player).filter(|_| whole && legs && player.surfing())
        && let Some(asset) = worn(db, board).and_then(|item| std::str::from_utf8(&item.texture).ok())
    {
        for cell in surfing::cells(board) {
            let mut half = Layer::base(asset, [32, 32], [center, sole + 3.], 2, tint);
            half.cell = cell;
            result.push(half);
        }
    }
    put(&mut result, 1, wearable(1));
    own(&mut result, "RenderShirt");
    // Frontpack (5.63 `140414c60`, 5.43 RenderFrontpack 140a84e40): a back item with item
    // flag 0x2000 draws its next frame over the shirt. 0x2380 never does; the swaying
    // 0x7a6 (1958) variant is not reproduced.
    let back = player.looks()[6];
    if !classed(6) && in_front(back) && !matches!(back, 0x2380 | 0x7a6) && !hidden(part::BODY) {
        if let Some(mut front) = generic(6) {
            front.cell[0] = db.records[back as usize].texture_x as u32 + 1;
            result.push(front);
        }
    }
    if whole && !wardrobe.replaces(6) && !classed(6) && !hidden(part::BODY) {
        result.extend(effects::front(player, db, figure).into_iter().map(Layer::from));
    }
    own(&mut result, "RenderFrontpack");
    if let Some([_, after]) = &mounted {
        mount(&mut result, after);
    }
    // 5.63 Render `140403336`/`140403395`: the chest item goes before the face, hair and
    // hat group, or after the hat when it has item flag 0x2000.
    let chest_in_front = in_front(player.looks()[8]);
    if !chest_in_front {
        put(&mut result, 8, wearable(8));
        own(&mut result, "RenderChestItem");
    }
    // 5.63 Render 1340-1390: hair effects 15..17 put the face item above the hair, unless
    // the hair itself has flag 0x2000; a face item with flag 0x2000 goes above the hat.
    let hair_over_face = worn(db, player.looks()[7])
        .is_some_and(|item| matches!(item.visual_effect, 15..=17) && !in_front(player.looks()[7]));
    let face_order = if under_face {
        -1
    } else if in_front(player.looks()[4]) {
        2
    } else {
        i32::from(hair_over_face)
    };
    // RenderPortrait lowers face item 0x2dc8 (not above the hat) and hat 0x2a34 by 10 px.
    let lowered = |slot: usize, id: u16| {
        let mut layer = wearable(slot)?;
        if look.portrait.is_some() && player.looks()[slot] == id {
            layer.anchor[1] += 10.;
        }
        Some(layer)
    };
    if face_order == 0 {
        put(&mut result, 4, lowered(4, 0x2dc8));
        own(&mut result, "RenderFaceItem");
    }
    put(&mut result, 7, wearable(7));
    own(&mut result, "RenderHair");
    if face_order == 1 {
        put(&mut result, 4, lowered(4, 0x2dc8));
        own(&mut result, "RenderFaceItem");
    }
    let hat = lowered(0, 0x2a34);
    let hanging = effects::Figure {
        center,
        bottom,
        tint: if shadow { [0, 0, 0, 255] } else { color(balloon.wash(other)) },
        shadow,
        ms,
    };
    result.extend(hat.and_then(|_| crate::hat_details::behind_hat(player, hanging)).map(Layer::from));
    put(&mut result, 0, hat);
    if let (Some(hat), Some(item)) = (hat, worn(db, player.looks()[0])) {
        result.extend(crate::hat_details::over_hat(player, item, hanging, hat.anchor).into_iter().map(Layer::from));
    }
    own(&mut result, "RenderHat");
    if face_order == 2 {
        put(&mut result, 4, wearable(4));
        own(&mut result, "RenderFaceItem");
    }
    // RenderAccoutrements: the popcorn bag grows in the raised hand.
    if let (Some(size), Some(item)) = (player.pose.popcorn_bag(), worn(db, POPCORN_BAG)) {
        let at = [center + 8. - 16. * f, bottom - 10. * size];
        let asset = std::str::from_utf8(&item.texture).unwrap_or_default();
        let mut bag = Layer::base(asset, [32, 32], at, 1, tint);
        bag.cell = [4, 3];
        bag.scale = [size; 2];
        result.push(bag);
    }
    if chest_in_front {
        put(&mut result, 8, wearable(8));
        own(&mut result, "RenderChestItem");
    }
    if boxed {
        result.truncate(kept);
    }
    if !no_arms && !hidden(part::FRONT_ARM) {
        // 5.63 RenderFrontArm `140410e90`: shaking the head draws the back arm here first.
        if let Some(arm) = smh_arm {
            push_arm(&mut result, arm, false);
        }
        // 5.43 RenderFrontArm AR:10619: the shoulder root, before shrug or fold moves the arm.
        let moved = wardrobe.moved(true);
        let moved = [moved[0] + held_moves[0], moved[1] + held_moves[1]];
        let root = [center - 7. + 14. * f + shaken + moved[0], bottom - 14. + moved[1]];
        let mut arm = Layer::base(
            look.arm,
            [6, 10],
            [root[0] + inward, root[1] + raise],
            5,
            skin,
        );
        arm.angle = (1. - 2. * f) * angles[1];
        arm.pivot_offset = [0., 1.];
        // 5.63 `140410f02`: facepalm ×1.8 (not when sitting, not with an instrument), smh ×1.5.
        // Sitting is not modelled.
        if emote == Some(Emote::Facepalm) && !facepalm_keeps_size(hand_id) {
            arm.scale = [1.8; 2];
        } else if emote == Some(Emote::Smh) {
            arm.scale = [1.5; 2];
        }
        let hand_scale = arm.scale;
        let hand_angle = arm.angle;
        own(&mut result, "HandUnderFrontArm");
        // A launcher is drawn level and before the arm.
        if let Some(hold) = launcher.filter(|_| !fighter && wardrobe.plain_in_hand(false) && !effects::hand_away(player, db)) {
            let root = [root[0] + hold.item[0], root[1] + hold.item[1]];
            let held = HeldItem { root, scale: hand_scale, angle: 0., ms, shadow, tints };
            held_item(&mut result, player, db, held, effects::held(player, db, figure, fx));
        }
        push_arm(&mut result, arm, true);
        own(&mut result, "HandOverFrontArm");
        let held = HeldItem { root, scale: hand_scale, angle: hand_angle, ms, shadow, tints };
        if fighter || launcher.is_some() {
        } else if wardrobe.plain_in_hand(false) {
            if !effects::hand_away(player, db) && !crate::clothing::hands::replaces(player) {
                match crate::thrown_items::ball(player, db, figure, hand_scale) {
                    Some(ball) => result.extend(ball.into_iter().map(Layer::from)),
                    None if crate::punch_effects::thrown_away(player) => {}
                    None => held_item(&mut result, player, db, held, effects::held(player, db, figure, fx)),
                }
            }
        } else {
            own(&mut result, "RenderHandItem");
        }
        carried_flag(&mut result, player, db, held);
    }
    if let Some(arm) = front_back_arm {
        push_arm(&mut result, arm, false);
    }
    if whole && !classed(3) && !player.surfing() {
        let figure = effects::Figure { bottom: sole, ..figure };
        let wings = crate::body_effects::shoe_wings(player, db, figure, player.looks()[3], false);
        result.extend(wings.map(Layer::from));
    }
    own(&mut result, "RenderInFront");
    if whole {
        result.extend(crate::body_effects::front(player, db, figure).into_iter().map(Layer::from));
        result.extend(crate::avatar_styles::hats(player, &player.styles, db, figure).into_iter().map(Layer::from));
        let flagged = crate::clothing::look_changes::flag_looks(player, db, figure, fx, angles, face_skin);
        result.extend(flagged.into_iter().map(Layer::from));
        result.extend(effects::spirit(player, db, figure).map(Layer::from));
    }
    if shadow {
        crate::clothing::shadow::settle(&mut result, color(other)[3]);
    }
    result
}

/// The balloon and the plasma heart, whose style the server sets.
fn styled(result: &mut Vec<Layer<'_>>, list: &str, player: &Player, fig: effects::Figure) {
    use crate::avatar_styles as styles;
    let state = &player.styles;
    match list {
        "RenderBehind" => {
            let (light, ropes) = styles::balloon_behind(player, state, fig);
            result.extend(light.map(Layer::from));
            result.extend(ropes.into_iter().map(|rope| line(rope.from, rope.to, styles::ROPE_COLOUR)));
            result.extend(styles::plasma_behind(player, state, fig).into_iter().map(Layer::from));
        }
        "RenderShoes" => {
            result.extend(styles::balloon(player, state, fig).into_iter().flatten().map(Layer::from));
        }
        "RenderShirt" => {
            result.extend(styles::plasma_shirt(player, state, fig).into_iter().flatten().map(Layer::from));
        }
        "RenderInFront" => {
            result.extend(styles::plasma_front(player, state, fig).into_iter().map(Layer::from));
        }
        _ => {}
    }
}

/// A line of one pixel, as every line of the game is.
fn line<'a>(from: [f32; 2], to: [f32; 2], tint: [u8; 4]) -> Layer<'a> {
    let line = crate::item_renderer::Layer {
        file: "",
        size: [0.; 2],
        cell: [0; 2],
        at: from,
        anchor: [0.; 2],
        pivot: [0.; 2],
        scale: [1.; 2],
        angle: 0.,
        left: false,
        upside: false,
        tint,
        additive: false,
        darkens: false,
        line: Some(to),
        fixed: false,
    };
    Layer { custom: Some(line), ..Layer::base("", [0; 2], [0.; 2], 0, WHITE) }
}

/// The glow items.dat puts behind some items.
fn glow<'a>(layer: &Layer<'a>, player: &Player, ms: u64) -> impl Iterator<Item = Layer<'a>> {
    let sprite = Sprite {
        asset: layer.asset,
        cell: layer.cell,
        size: layer.size,
        anchor: layer.anchor,
        alignment: layer.alignment,
        scale: layer.scale,
        tint: layer.tint,
        angle: layer.angle,
        pivot: layer.pivot_offset,
        flipped: player.facing_left,
        additive: layer.additive,
    };
    effects::glow(sprite, ms).into_iter().map(Layer::from)
}

/// The second picture of an item, over its first.
fn over(layer: Layer<'_>, cell: [u32; 2], look: effects::Look, shadow: bool, ms: u64) -> Layer<'_> {
    let mut tint = layer.tint;
    if look.over_rainbow && !shadow {
        tint = crate::tile_visuals::rainbow_color(0, 0, std::time::Duration::from_millis(ms));
    }
    Layer { cell, tint, ..layer }
}

/// What RenderFrontArm hands to the generic held-item draw.
#[derive(Clone, Copy)]
struct HeldItem {
    root: [f32; 2],
    scale: [f32; 2],
    angle: f32,
    ms: u64,
    shadow: bool,
    tints: Tints,
}

/// A battle flag or egg in the hand, the end of RenderFrontArm (5.63 `140414720`).
fn carried_flag<'a>(result: &mut Vec<Layer<'a>>, player: &Player, db: &'a ItemDatabase, held: HeldItem) {
    let flag = player.extra.battle.flag;
    let [pole, nest] = crate::battle::CARRIED_SHEETS;
    let sheet = if flag == 5 { nest } else { pole };
    let Some(item) = db.records.get(sheet as usize).filter(|_| flag < 6) else { return };
    let Ok(asset) = std::str::from_utf8(&item.texture) else { return };
    let mut layer = Layer::base(asset, [32, 32], held.root, 5, WHITE);
    layer.cell = [3, 1];
    layer.angle = held.angle;
    layer.pivot_offset = [0., 1.];
    layer.scale = held.scale;
    if flag == 5 {
        let Some(egg) = db.records.get(5996) else { return };
        let side = if player.facing_left { -1. } else { 1. };
        layer.cell = [egg.texture_x as u32, egg.texture_y as u32];
        layer.scale = held.scale.map(|v| v * 0.5);
        layer.anchor = [held.root[0] + 18. * side, held.root[1] - 10.];
        layer.angle += 90. * side;
    } else {
        layer.tint = crate::battle::team_color(flag);
    }
    if held.shadow {
        layer.tint = [0, 0, 0, 255];
    }
    result.push(layer);
}

/// The held item, 5.43 RenderFrontArm 140a80e80 (AR:11262-11760) / 5.63 `140410d40`.
/// Not reproduced: render objects (ItemRenderers XML), punch types other than the ordinary
/// punch (the hide list), surfboards, katana 0xa20, Mage's Orb 0x1ce0, spears, sniper and
/// the item-specific stretch arms, and the random frames of 0x5cc and 0x237a.
fn pulsing<'a>(layer: Layer<'a>, pulse: crate::clothing::look_changes::Pulse) -> Layer<'a> {
    let mut top = layer;
    top.cell[0] += pulse.step;
    top.tint = pulse.tint;
    top
}

fn held_item<'a>(
    result: &mut Vec<Layer<'a>>,
    player: &Player,
    db: &'a ItemDatabase,
    held: HeldItem,
    opened: Option<effects::Held>,
) {
    let mut id = player.looks()[5];
    // 5.63 `140410ece`: hand item 3300 (0xce4) is never drawn in the hand.
    if id == 0xce4 {
        id = 0;
    }
    let board = surfing::carried_board(player).is_some();
    if board && player.surfing() {
        return;
    }
    let Some(item) = worn(db, id) else { return };
    let Ok(asset) = std::str::from_utf8(&item.texture) else { return };
    let f = u32::from(player.facing_left) as f32;
    let action = player.pose.interaction.as_ref();
    let punching = action.is_some_and(|a| !a.build);
    let mut layer = Layer::base(asset, [32, 32], held.root, 5, WHITE);
    layer.angle = held.angle;
    layer.pivot_offset = [0., 1.];
    layer.scale = held.scale;
    // LONG_HAND_ITEM64x32 (flags2 0x10000, 5.63 `14041264d`): 64×32 cells, centred 8 px
    // down the arm (CalculateRenderFrontArmHandSpotForLongHandItem 1403b7ff0).
    if item.extension_v9.is_some_and(|v| v[0] & 0x10000 != 0) {
        layer.size = [64, 32];
        layer.alignment = 1;
        let a = (held.angle + 90.).rem_euclid(360.).to_radians();
        layer.anchor = [
            held.root[0] + a.cos() * held.scale[0] * 8.,
            held.root[1] + a.sin() * held.scale[1] * 8.,
        ];
    }
    if let Some((anchor, angle)) = crate::hat_details::instrument(player, held.root, held.root[1] + 14., held.angle) {
        (layer.anchor, layer.angle, layer.pivot_offset) = (anchor, angle, [0.; 2]);
        layer.cell = [item.texture_x.into(), item.texture_y.into()];
        layer.tint = if held.shadow { [0, 0, 0, 255] } else { color(player.extra.balloon.wash(held.tints.other)) };
        result.push(layer);
        return;
    }
    // 5.63 `1404126a4`-`1404126ef`: PETANIM (7) every 200 ms, ANIM (4) every effect time.
    let mut frame = match item.visual_effect {
        7 => (held.ms / 200 & 1) as u32,
        4 => {
            let period = if item.audio_volume == 0 { 200 } else { u64::from(item.audio_volume) };
            (held.ms / period & 1) as u32
        }
        _ => 0,
    };
    // 5.43 AR:11336: two hammers jump up during a punch and lie flat.
    if punching && matches!(id, 0xac4 | 0xaf2) {
        layer.anchor = [held.root[0] + 8. * f - 4., held.root[1] - 12.];
        layer.angle = 0.;
    }
    // 5.43 AR:11575-11633: item frames that follow the punch.
    match id {
        0x1be6 | 0x20a8 if item.visual_effect == 7 => frame = 0,
        0x1bb0 if punching => {
            let period = u64::from(item.audio_volume.max(1));
            frame = (held.ms / period & 1) as u32;
        }
        0x23ea if !punching => frame += 1,
        // `1404133a7`: a Geiger Counter in the hand of somebody irradiated.
        0x89c if player.state[0] & 1 << 19 != 0 => frame = 2,
        0x12aa | 0x22f2 => frame = u32::from(punching),
        0x237a if !punching => frame = 0,
        0x24b4 | 0x285e | crate::clothing::launchers::SOUL if punching => frame = 1,
        // The fist is off the Multi-Mitt.
        crate::clothing::mitt::MITT if punching => frame += 1,
        _ => {}
    }
    layer.cell = [item.texture_x as u32 + frame, item.texture_y as u32];
    layer.cell = crate::avatar_styles::paddle_cell(player, &player.styles).unwrap_or(layer.cell);
    if let Some((sheet, cell)) = crate::clothing::ancestral::whip(player) {
        (layer.asset, layer.cell) = (sheet, cell);
    }
    let look = effects::look(item, held.ms, player.effects.back_active()).unwrap_or_default();
    layer.cell = look.cell.unwrap_or(layer.cell);
    // `14021e4fc`: the Spring-Loaded Fists reach out.
    if id == 8960 && punching && action.is_some_and(|a| a.weapon.kind == 134) {
        layer.cell = effects::second_cell(item, held.ms).unwrap_or(layer.cell);
    }
    if let Some(open) = opened {
        layer.cell = open.cell;
        if let Some(at) = open.upright {
            layer.anchor = at;
            layer.alignment = 1;
            layer.angle = 0.;
        }
    }
    if look.glows && !held.shadow {
        result.extend(glow(&layer, player, held.ms));
    }
    let tint = if held.shadow { [0, 0, 0, 255] } else { color(player.extra.balloon.wash(held.tints.other)) };
    if let Some(stones) = crate::lightning_punch::stones(player, item, held.root, tint, held.ms) {
        result.extend(stones.into_iter().map(Layer::from));
        return;
    }
    let orb = |tint| crate::clothing::look_changes::mages_orb(player, item, held.root, player.pose.angles[1], tint, held.ms);
    if held.shadow {
        layer.tint = [0, 0, 0, 255];
        result.push(orb(layer.tint).map_or(layer, Layer::from));
        return;
    }
    // 5.63 `140410fda`: the balloon tint; `140410fef`: item 0x2464 takes the skin colour.
    let other = if id == 0x2464 || look.skin { held.tints.skin } else { player.extra.balloon.wash(held.tints.other) };
    let seed = db.records.get(id as usize + 1).filter(|_| colorized(item.visual_effect) && opaque(other));
    layer.tint = color(seed.map_or(other, |seed| combine(seed.seed_color, other)));
    if let Some(orb) = orb(layer.tint) {
        result.push(orb.into());
        return;
    }
    result.push(Layer { ..layer });
    if let Some(shown) = crate::clothing::aimed::glow(player, held.ms).filter(|_| layer.tint[3] > 0xe0) {
        let mut top = layer;
        top.cell[0] += 1;
        // The mallet's second picture is below the first.
        if id == 11716 {
            top.cell = [layer.cell[0], layer.cell[1] + 1];
        }
        top.tint[3] = (shown * 255.) as u8;
        result.push(top);
    }
    if let Some(pulse) = crate::clothing::look_changes::pulse(item, 5, layer.tint, held.ms) {
        result.push(pulsing(layer, pulse));
    }
    if let Some(cell) = look.over {
        result.push(over(layer, cell, look, false, held.ms));
    }
    if let Some(seed) = seed {
        let mut top = layer;
        top.cell[0] += 1;
        top.tint = color(if item.visual_effect == 38 { other } else { combine(seed.seed_overlay_color, other) });
        result.push(top);
    }
}

#[cfg(test)]
pub fn draw(
    c: &mut Canvas,
    textures: &HashMap<String, TextureData>,
    camera: &Camera,
    player: &Player,
    db: &ItemDatabase,
) {
    // Native14023dc70 silhouette offset(-4,+4), followed by the ordinary OnRender pass.
    for shadow in [true, false] {
        draw_pass(
            c,
            textures,
            camera,
            player,
            db,
            shadow,
            std::time::Duration::ZERO,
        );
    }
}

pub fn draw_pass(
    c: &mut Canvas,
    textures: &HashMap<String, TextureData>,
    camera: &Camera,
    player: &Player,
    db: &ItemDatabase,
    shadow: bool,
    time: std::time::Duration,
) {
    if let Some(drift) = player.death_drift() {
        let mut there = player.clone();
        there.position = [0, 1].map(|i| there.position[i] + drift[i]);
        return draw_pass(c, textures, camera, &there, db, shadow, time);
    }
    let flat = crate::avatar_styles::pure_being(player).or(crate::clothing::look_changes::flash(player, &player.flashes));
    let light = !shadow && flat == Some(crate::avatar_styles::Pure::Light);
    let ms = time.as_millis() as u64;
    if !shadow {
        crate::thrown_items::draw_echoes(c, camera, player, ms, |c, camera, scale, coat| {
            draw_coat(c, textures, camera, player, db, coat, time, scale);
        });
    }
    if !shadow && !light {
        crate::thrown_items::draw_flashing(c, camera, player, crate::thrown_items::own_tone(player), |c| {
            draw_layers(c, textures, camera, player, db, false, time, 1., &Body::default());
        });
        return crate::thrown_items::draw_ring(c, textures, camera, player, ms);
    }
    // A few outfits are drawn in full colour even then, see `classes::SHINES_IN_SHADOW`.
    let silhouette = |layer: &Layer<'_>| !shadow || layer.custom.is_some() || layer.tint[..3] == [0; 3];
    // Native frames show one even tone where limbs overlap: the silhouette is blended
    // once, at half opacity. Draw it solid on white, then darken the saved background.
    let center = camera.project([player.position[0] + player.size[0] * 0.5, player.position[1] + player.size[1] * 0.5]);
    let reach = if light { 128. } else { 64. } * camera.zoom;
    let (w, h) = (c.width as f32, c.height as f32);
    let [x0, x1] = [center[0] - reach, center[0] + reach].map(|v| v.clamp(0., w) as usize);
    let [y0, y1] = [center[1] - reach, center[1] + reach].map(|v| v.clamp(0., h) as usize);
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    if c.list.is_some() {
        let area = Rect { x: x0 as f32, y: y0 as f32, w: (x1 - x0) as f32, h: (y1 - y0) as f32 };
        let (tone, opacity) = if light { (1., 1.) } else { (0., 128. / 255.) };
        c.layer(area, crate::gpu_list::flat([tone; 3]), opacity, |c| {
            draw_some(c, textures, camera, player, db, shadow, time, 1., &Body::default(), &silhouette);
        });
    }
    let rows: Vec<_> = c.held_rows(y0, y1).map(|y| c.row_start(y) + x0 * 4..c.row_start(y) + x1 * 4).collect();
    let saved: Vec<u8> = rows.iter().flat_map(|row| c.pixels[row.clone()].iter().copied()).collect();
    for row in &rows {
        c.pixels[row.clone()].fill(255);
    }
    if c.list.is_none() {
        draw_some(c, textures, camera, player, db, shadow, time, 1., &Body::default(), &silhouette);
    }
    for (row, old) in rows.into_iter().zip(saved.chunks_exact((x1 - x0) * 4)) {
        for (pixel, old) in c.pixels[row].chunks_exact_mut(4).zip(old.chunks_exact(4)) {
            let bare = u32::from(pixel[0]);
            let keep = 255 * 255 - 128 * (255 - bare);
            for i in 0..3 {
                pixel[i] = if light {
                    ((u32::from(old[i]) * bare + 255 * (255 - bare)) / 255) as u8
                } else {
                    (u32::from(old[i]) * keep / (255 * 255)) as u8
                };
            }
            pixel[3] = old[3];
        }
    }
    if shadow {
        draw_some(c, textures, camera, player, db, true, time, 1., &Body::default(), &|layer| !silhouette(layer));
    }
    if light {
        let body = Body { flags: Body::COLOURED_ONLY, ..Body::default() };
        draw_layers(c, textures, camera, player, db, false, time, 1., &body);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_coat(
    c: &mut Canvas,
    textures: &HashMap<String, TextureData>,
    camera: &Camera,
    player: &Player,
    db: &ItemDatabase,
    coat: Coat,
    time: std::time::Duration,
    scale: f32,
) {
    let flags = if coat == Coat::Bare { Body::UNTINTED } else { 0 };
    draw_layers(c, textures, camera, player, db, coat == Coat::Black, time, scale, &Body { flags, ..Body::default() });
}
/// The avatar with its feet somewhere else and every sprite times a colour.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_tinted(
    c: &mut Canvas,
    textures: &HashMap<String, TextureData>,
    camera: &Camera,
    player: &Player,
    db: &ItemDatabase,
    feet: [f32; 2],
    colour: [u8; 4],
    time: std::time::Duration,
) {
    let mut copy = player.clone();
    copy.position = [feet[0] - player.size[0] * 0.5, feet[1] - player.size[1]];
    crate::thrown_items::draw_tinted(c, camera, &copy, colour, |c, camera, scale, coat| {
        draw_coat(c, textures, camera, &copy, db, coat, time, scale);
    });
}
/// `PlayerSpriteRender` and the sprite that shows its picture.
fn draw_portrait(
    c: &mut Canvas,
    textures: &HashMap<String, TextureData>,
    camera: &Camera,
    player: &Player,
    db: &ItemDatabase,
    picture: crate::item_renderer::Layer,
    time: std::time::Duration,
) {
    let mut copy = player.clone();
    copy.wardrobe = copy.wardrobe.without_portrait();
    copy.facing_left = picture.left;
    let feet = picture.at;
    copy.position = [feet[0] - player.size[0] * 0.5, feet[1] - player.size[1]];
    for slot in [2, 3] {
        copy.clothing[slot] = 0;
    }
    let body = Body { flags: Body::NO_FEET | Body::NO_LEGS, ..Body::default() };
    let scale = (picture.scale[0] + picture.scale[1]) * 0.5;
    crate::thrown_items::draw_faded(c, camera, &copy, f32::from(picture.tint[3]) / 255., |c| {
        draw_layers(c, textures, camera, &copy, db, false, time, scale, &body);
    });
}

/// RenderAPet's pets that are the owner again: at another place and size (`m_scaleAdjust`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_copy(
    c: &mut Canvas,
    textures: &HashMap<String, TextureData>,
    camera: &Camera,
    player: &Player,
    db: &ItemDatabase,
    feet: [f32; 2],
    scale: f32,
    time: std::time::Duration,
) {
    let mut copy = player.clone();
    copy.position = [feet[0] - player.size[0] * 0.5, feet[1] - player.size[1]];
    draw_layers(c, textures, camera, &copy, db, false, time, scale, &Body::default());
}

/// The shadow of a player, solid black, at another place and size.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_black(
    c: &mut Canvas,
    textures: &HashMap<String, TextureData>,
    camera: &Camera,
    player: &Player,
    db: &ItemDatabase,
    feet: [f32; 2],
    scale: f32,
    time: std::time::Duration,
) {
    let mut copy = player.clone();
    // A shadow lies 4 px left and down at any size, but `draw_layers` shrinks that too.
    let shift = 4. * (1. - scale);
    copy.position = [feet[0] - player.size[0] * 0.5 - shift, feet[1] - player.size[1] + shift];
    draw_layers(c, textures, camera, &copy, db, true, time, scale, &Body::default());
}

/// A mannequin or portrait standing at its own position, with a replaced body.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_figure(
    c: &mut Canvas,
    textures: &HashMap<String, TextureData>,
    camera: &Camera,
    figure: &Player,
    db: &ItemDatabase,
    scale: f32,
    body: &Body,
    time: std::time::Duration,
) {
    draw_layers(c, textures, camera, figure, db, false, time, scale, body);
}

/// `scale` shrinks the whole avatar toward its feet.
#[allow(clippy::too_many_arguments)]
fn draw_layers(
    c: &mut Canvas,
    textures: &HashMap<String, TextureData>,
    camera: &Camera,
    player: &Player,
    db: &ItemDatabase,
    shadow: bool,
    time: std::time::Duration,
    scale: f32,
    body: &Body,
) {
    draw_some(c, textures, camera, player, db, shadow, time, scale, body, &|_| true);
}
#[allow(clippy::too_many_arguments)]
fn draw_some(
    c: &mut Canvas,
    textures: &HashMap<String, TextureData>,
    camera: &Camera,
    player: &Player,
    db: &ItemDatabase,
    shadow: bool,
    time: std::time::Duration,
    scale: f32,
    body: &Body,
    wanted: &dyn Fn(&Layer<'_>) -> bool,
) {
    let feet = [player.position[0] + player.size[0] * 0.5, player.position[1] + player.size[1]];
    let offset = if shadow { [-4., 4.] } else { [0., 0.] };
    for layer in crate::furniture::layers(player, db, offset, shadow, time.as_millis() as u64, body) {
        let mut layer = layer;
        if !wanted(&layer) {
            continue;
        }
        let untinted = body.hides(Body::UNTINTED);
        if untinted {
            layer.tint[..3].fill(255);
        }
        if let Some(mut own) = layer.custom {
            if own.file == crate::item_renderer::PORTRAIT {
                if body == &Body::default() && scale == 1. {
                    draw_portrait(c, textures, camera, player, db, own, time);
                }
                continue;
            }
            if untinted {
                own.tint[..3].fill(255);
            }
            own.shrunk(feet, scale).draw(c, textures, camera, WHITE);
            continue;
        }
        if scale != 1. {
            layer.anchor = std::array::from_fn(|i| feet[i] + (layer.anchor[i] - feet[i]) * scale);
            layer.scale = layer.scale.map(|v| v * scale);
            layer.pivot_offset = layer.pivot_offset.map(|v| v * scale);
        }
        let name = if layer.asset.starts_with("game/") {
            layer.asset.to_owned()
        } else {
            format!("game/{}", layer.asset)
        };
        let Some(texture) = textures.get(&name) else {
            continue;
        };
        let src = Rect {
            x: (layer.cell[0] * layer.size[0]) as f32,
            y: (layer.cell[1] * layer.size[1]) as f32,
            w: layer.size[0] as f32,
            h: layer.size[1] as f32,
        };
        if src.x + src.w > texture.original_width as f32
            || src.y + src.h > texture.original_height as f32
        {
            continue;
        }
        let anchor = camera.project(layer.anchor);
        let w = src.w * layer.scale[0] * camera.zoom;
        let h = src.h * layer.scale[1] * camera.zoom;
        let mut dst = match layer.alignment {
            1 => Rect {
                x: anchor[0] - w * 0.5,
                y: anchor[1] - h * 0.5,
                w,
                h,
            },
            2 => Rect {
                x: anchor[0] - w * 0.5,
                y: anchor[1] - h,
                w,
                h,
            },
            5 => Rect {
                x: anchor[0] - w * 0.5,
                y: anchor[1],
                w,
                h,
            },
            _ => Rect {
                x: anchor[0],
                y: anchor[1],
                w,
                h,
            },
        };
        // Measured base body and face quads span 51 pixels at zoom 1.61051.
        // Anchor the integral sprite height at the feet before sampling.
        if layer.alignment == 2 && layer.angle == 0. {
            dst.w = w.floor().max(1.);
            dst.h = h.floor().max(1.);
            dst.x = (anchor[0] - dst.w * 0.5).round();
            dst.y = anchor[1] - dst.h;
        }
        let pivot = [
            anchor[0] + layer.pivot_offset[0] * camera.zoom,
            anchor[1] + layer.pivot_offset[1] * camera.zoom,
        ];
        let before = (c.additive, c.darkens);
        c.additive |= layer.additive;
        c.darkens = crate::clothing::timed::darkens(player, layer.asset, layer.size[0], layer.cell);
        c.blit_rotated(
            texture,
            src,
            dst,
            layer.tint,
            layer.mirror.unwrap_or_else(|| crate::furniture::flips(player, &layer)),
            layer.angle,
            pivot,
        );
        (c.additive, c.darkens) = before;
    }
}

#[cfg(test)]
#[path = "avatar_render_tests.rs"]
mod modern_tests;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn forms_and_looks_change_the_height() {
        let (_, _, mut player) = crate::avatar::tests::scene();
        player.clothing = [0; 9];
        player.clothing[3] = 10408;
        assert_eq!(hover(&player, 0), 1.);
        player.clothing[3] = 14068;
        assert_eq!(hover(&player, 250), -17.);
        player.body.may_2019 = 1 << 28;
        assert_eq!(hover(&player, 0), -5.);
        // Others who changed stand on the ground whatever they wear.
        player.clothing = [0; 9];
        player.clothing[3] = 10990;
        player.clothing[5] = 10952;
        player.body.may_2019 = 0;
        assert_eq!(hover(&player, 0), -7.);
        player.body.may_2019 = 1 << 10 | 1 << 11;
        let changed = crate::clothing::transformations::form(&player).is_some();
        assert_eq!(hover(&player, 0), if changed { 0. } else { -7. });
    }

    #[test]
    fn a_balloon_hit_tints_the_skin_and_everything_worn_but_not_the_face() {
        let (_, mut db, mut player) = crate::avatar::tests::scene();
        let template = db.records[1].clone();
        db.records.resize(0x30, template);
        for (id, record) in db.records.iter_mut().enumerate() {
            record.id = id as u32;
            record.texture = format!("item{id}.rttex").into_bytes();
        }
        // Hat, colourised shirt, pants, shoes, face, hand, back, colourised hair, chest.
        player.clothing = [2, 4, 6, 8, 10, 12, 14, 16, 18];
        for id in [4, 16] {
            db.records[id].visual_effect = 22;
            db.records[id + 1].seed_color = 0x1020_30ff;
            db.records[id + 1].seed_overlay_color = 0x4050_60ff;
        }
        player.skin = 0x8295_c3ff;
        let plain = layers(&player, &db, [0.; 2], false);
        player.extra.balloon.hit = 1;
        assert_eq!(tints(&player), Tints { skin: 0x3232_ffff, other: u32::MAX });
        let red = [255, 50, 50, 255];
        let list = layers(&player, &db, [0.; 2], false);
        assert_eq!(list.len(), plain.len());
        for name in ["game/player_head.rttex", "game/player_arm.rttex", "game/player_extraleg.rttex"]
            .into_iter()
            .map(String::from)
            .chain([2, 6, 8, 10, 12, 14, 18].map(|id| format!("item{id}.rttex")))
        {
            let mut found = list.iter().filter(|l| l.asset == name).peekable();
            assert!(found.peek().is_some(), "{name}");
            assert!(found.all(|l| l.tint == red), "{name}");
        }
        let of = |asset: &str| list.iter().filter(|l| l.asset == asset).map(|l| l.tint).collect::<Vec<_>>();
        assert_eq!(of("item4.rttex"), [color(0x1020_30ff), color(0x4050_60ff)]);
        assert_eq!(of("item16.rttex"), [red, color(0x4050_60ff)]);
        assert_eq!(of("game/player_eyes.rttex"), [WHITE]);
        // The hurt colour still covers the skin; the shadow stays black.
        player.hurt_flash = 0.4;
        assert_eq!(tints(&player).skin, HURT);
        assert!(layers(&player, &db, [0.; 2], true).iter().all(|l| l.tint == [0, 0, 0, 255]));
    }

    #[test]
    fn modern_starter_shorts_change_rendered_pixels() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../GrowtopiaServer/GrowtopiaGame");
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
        if !root.join("items.dat").is_file() || !base.is_dir() {
            return;
        }
        let db =
            ItemDatabase::parse_offline(&std::fs::read(root.join("items.dat")).unwrap()).unwrap();
        let (_, _, mut player) = crate::avatar::tests::scene();
        player.position = [16., 14.];
        let mut textures = HashMap::new();
        for (name, _) in BASE_ASSETS {
            textures.insert(
                name.to_owned(),
                crate::assets::load_texture(base.join(name)).unwrap(),
            );
        }
        for id in [250, 370] {
            let name = format!(
                "game/{}",
                std::str::from_utf8(&db.records[id].texture).unwrap()
            );
            textures.insert(
                name.clone(),
                crate::assets::load_texture(root.join(name)).unwrap(),
            );
        }
        let mut canvas = Canvas::new(480, 240);
        let mut camera = Camera {
            origin: [0., 0.],
            zoom: 4.,
        };
        draw(&mut canvas, &textures, &camera, &player, &db);
        player.clothing[2] = 370;
        camera.origin[0] -= 60.;
        draw(&mut canvas, &textures, &camera, &player, &db);
        assert!(
            canvas
                .pixels
                .chunks_exact(480 * 4)
                .any(|row| row[..240 * 4] != row[240 * 4..])
        );
        canvas
            .write_png(std::path::Path::new("target/shorts-comparison.png"))
            .unwrap();
    }
    #[test]
    fn modern_outfit_uses_head_shoulder_and_back_anchors() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../GrowtopiaServer/GrowtopiaGame");
        if !root.join("items.dat").is_file() {
            return;
        }
        let db =
            ItemDatabase::parse_offline(&std::fs::read(root.join("items.dat")).unwrap()).unwrap();
        let root = std::env::var_os("LOCALAPPDATA")
            .map(|v| std::path::PathBuf::from(v).join("Growtopia"))
            .filter(|v| v.join("game/player_eyes.rttex").is_file())
            .unwrap_or_else(|| root.join("../../gameFiles/Growtopia v2-994"));
        let (_, _, mut player) = crate::avatar::tests::scene();
        let mut textures = HashMap::new();
        for (name, _) in BASE_ASSETS {
            textures.insert(
                name.to_owned(),
                crate::assets::load_texture(root.join(name)).unwrap(),
            );
        }
        for id in [122, 98, 1206, 1470, 250, 370, 44, 362, 38, 40, 34] {
            let name = format!(
                "game/{}",
                std::str::from_utf8(&db.records[id].texture).unwrap()
            );
            textures.insert(
                name.clone(),
                crate::assets::load_texture(root.join(name)).unwrap(),
            );
        }
        let mut canvas = Canvas::new(768, 192);
        player.skin = 0x8295c3ff;
        let camera = Camera {
            origin: [0.; 2],
            zoom: 4.,
        };
        for i in 0..4 {
            player.position = [14. + 48. * i as f32, 6.];
            player.facing_left = i % 2 == 1;
            player.clothing = if i < 2 {
                [122, 0, 0, 0, 0, 98, 1206, 0, 1470]
            } else {
                [0, 38, 370, 40, 34, 0, 362, 44, 0]
            };
            for shadow in [true, false] {
                let list = outfit_layers(&player, &db, [0.; 2], shadow, 200);
                let body = list
                    .iter()
                    .find(|l| l.asset.ends_with("player_head.rttex"))
                    .unwrap();
                assert_eq!(body.cell[0], if i < 2 { 0 } else { 3 });
                assert_eq!(list[0].cell, if i < 2 { [6, 2] } else { [1, 1] });
                let hair = list
                    .iter()
                    .find(|l| l.asset.starts_with("player_hair"))
                    .unwrap();
                assert_eq!(hair.anchor[1], body.anchor[1] - 16.);
                let sleeves = list
                    .iter()
                    .filter(|l| l.asset.ends_with("player_sleeve.rttex"))
                    .count();
                assert_eq!(sleeves, if i >= 2 && !shadow { 4 } else { 0 });
                if i < 2 {
                    let held = list.last().unwrap();
                    assert_eq!(held.anchor, list[list.len() - 2].anchor);
                    assert_eq!(held.alignment, 5);
                }
                draw_pass(
                    &mut canvas,
                    &textures,
                    &camera,
                    &player,
                    &db,
                    shadow,
                    std::time::Duration::from_millis(200 * (i % 2)),
                );
            }
        }
        canvas
            .write_png(std::path::Path::new("target/outfits.png"))
            .unwrap();
    }

    fn clothing_scene() -> (ItemDatabase, Player) {
        let (_, mut db, mut player) = crate::avatar::tests::scene();
        db.records.resize(5, db.records[1].clone());
        for (id, name) in [(1, "shirt"), (2, "pants"), (3, "shoes"), (4, "face")] {
            db.records[id].id = id as u32;
            db.records[id].texture = format!("{name}.rttex").into_bytes();
        }
        player.clothing[1] = 1;
        player.clothing[2] = 2;
        player.clothing[3] = 3;
        player.clothing[4] = 4;
        (db, player)
    }
    fn clothing_order(db: &ItemDatabase, player: &Player) -> Vec<String> {
        let mut order: Vec<String> = Vec::new();
        for layer in layers(player, db, [0., 0.], false) {
            if matches!(layer.asset, "shirt.rttex" | "pants.rttex" | "shoes.rttex")
                && order.last().map(String::as_str) != Some(layer.asset)
            {
                order.push(layer.asset.into());
            }
        }
        order
    }
    /// 5.43 AvatarRenderer::Render 140a71f70 (AR:4303-4390): shoes, pants, shirt; shoes with
    /// item flag 0x2000 (IsForeground) move above the pants but stay under the shirt.
    #[test]
    fn clothing_layers_follow_543_order() {
        let (mut db, player) = clothing_scene();
        assert_eq!(clothing_order(&db, &player), ["shoes.rttex", "pants.rttex", "shirt.rttex"]);
        db.records[3].flags |= 0x2000;
        assert_eq!(clothing_order(&db, &player), ["pants.rttex", "shoes.rttex", "shirt.rttex"]);
        // Both feet are still drawn.
        let feet = layers(&player, &db, [0., 0.], false)
            .iter()
            .filter(|l| l.asset == "shoes.rttex")
            .count();
        assert_eq!(feet, 2);
    }
    /// SKINTINT (14) colours the shirt (RenderShirt AR:16006) and the face item
    /// (RenderFaceItem AR:10391), never the pants.
    #[test]
    fn skin_tint_effect_colours_shirt_and_face_item_like_543() {
        let (mut db, mut player) = clothing_scene();
        player.skin = 0x8295c3ff;
        let skin = color(player.skin);
        for id in 1..=4 {
            db.records[id].visual_effect = 14;
        }
        let list = layers(&player, &db, [0., 0.], false);
        let tint = |asset: &str| list.iter().find(|l| l.asset == asset).unwrap().tint;
        assert_eq!(tint("shirt.rttex"), skin);
        assert_eq!(tint("face.rttex"), skin);
        assert_eq!(tint("pants.rttex"), WHITE);
        assert_eq!(tint("shoes.rttex"), WHITE);
        // Without the effect the shirt keeps the plain clothing colour.
        db.records[1].visual_effect = 0;
        let list = layers(&player, &db, [0., 0.], false);
        assert_eq!(list.iter().find(|l| l.asset == "shirt.rttex").unwrap().tint, WHITE);
    }
    #[test]
    fn equipped_pants_add_a_layer_in_both_passes() {
        let (_, mut db, mut player) = crate::avatar::tests::scene();
        db.records[1].texture = b"pants.rttex".to_vec();
        player.clothing[2] = 1;
        for shadow in [true, false] {
            assert!(
                layers(&player, &db, [0., 0.], shadow)
                    .iter()
                    .any(|l| l.asset == "pants.rttex")
            );
        }
    }
    #[test]
    fn limbs_remain_separate_and_head_cell_does_not_animate_clothing() {
        let (_, db, mut player) = crate::avatar::tests::scene();
        player.pose.update(true, 250., 0., 1. / 60.);
        let first = layers(&player, &db, [0., 0.], false);
        assert_eq!(first.first().unwrap().asset, "game/player_arm.rttex");
        assert_eq!(first.last().unwrap().asset, "game/player_arm.rttex");
        let head = first
            .iter()
            .find(|l| l.asset.ends_with("player_head.rttex"))
            .unwrap();
        assert_eq!(head.cell, [0, 0]);
        assert_eq!(head.tint, first[0].tint);
        assert!(
            first
                .iter()
                .any(|l| l.asset.ends_with("player_extraleg.rttex"))
        );
        player.pose.update(false, 0., -450., 1. / 60.);
        let jump = layers(&player, &db, [0., 0.], false);
        assert_eq!(
            jump.iter()
                .find(|l| l.asset.ends_with("player_head.rttex"))
                .unwrap()
                .cell,
            [0, 0]
        );
        assert_eq!(
            jump.iter()
                .find(|l| l.asset.ends_with("player_eyes.rttex"))
                .unwrap()
                .cell,
            [1, 0]
        );
        assert!(
            !layers(&player, &db, [-4., 4.], true)
                .iter()
                .any(|l| l.asset.ends_with("player_eyes.rttex"))
        );
    }

    #[test]
    fn clockwise_sprite_rotation_preserves_flip_and_pivot() {
        let texture = TextureData {
            key: Default::default(),
            width: 2,
            height: 1,
            original_width: 2,
            original_height: 1,
            rgba: vec![255, 0, 0, 255, 0, 0, 255, 255],
        };
        let mut canvas = Canvas::new(4, 4);
        let src = Rect {
            x: 0.,
            y: 0.,
            w: 2.,
            h: 1.,
        };
        let dst = Rect {
            x: 1.,
            y: 1.,
            w: 2.,
            h: 1.,
        };
        canvas.blit_rotated(&texture, src, dst, WHITE, false, 90., [1., 1.]);
        assert_eq!(&canvas.pixels[16..20], &[255, 0, 0, 255]);
        assert_eq!(&canvas.pixels[32..36], &[0, 0, 255, 255]);
        canvas.fill([0; 4]);
        canvas.blit_rotated(&texture, src, dst, WHITE, true, 90., [1., 1.]);
        assert_eq!(&canvas.pixels[16..20], &[0, 0, 255, 255]);
    }

    #[test]
    fn available_original_atlases_render_pose_sheet() {
        let root = std::path::Path::new("../gameFiles/Growtopia v2-994");
        let items = std::path::Path::new("../gameFiles/Growtopia v2-994/items.dat");
        if !root.exists() || !items.exists() {
            return;
        }
        let db = ItemDatabase::parse_network(&std::fs::read(items).unwrap()).unwrap();
        let mut textures = HashMap::new();
        for (name, _) in BASE_ASSETS {
            textures.insert(
                name.to_owned(),
                crate::assets::load_texture(root.join(name)).unwrap(),
            );
        }
        let foot_path = format!(
            "game/{}",
            std::str::from_utf8(&db.records[250].texture).unwrap()
        );
        textures.insert(
            foot_path.clone(),
            crate::assets::load_texture(root.join(foot_path)).unwrap(),
        );
        let (_, _, plain) = crate::avatar::tests::scene();
        let feet: Vec<_> = layers(&plain, &db, [0., 0.], false)
            .into_iter()
            .filter(|l| l.asset == std::str::from_utf8(&db.records[250].texture).unwrap())
            .collect();
        assert_eq!(feet.len(), 2);
        assert_eq!(feet[0].cell, [0, 1]);
        assert_eq!(feet[1].cell, [0, 0]);
        let (_, _, base) = crate::avatar::tests::scene();
        let mut canvas = Canvas::new(1920, 240);
        canvas.fill([92, 213, 235, 255]);
        canvas.rect(
            Rect {
                x: 0.,
                y: 210.,
                w: 1920.,
                h: 30.,
            },
            [120, 88, 45, 255],
        );
        let camera = Camera {
            origin: [0., 0.],
            zoom: 3.,
        };
        // Idle right/left, walk right/left, rising, falling, burn, death, hidden, revived.
        for i in 0..10 {
            let mut player = base.clone();
            player.position = [16. + i as f32 * 64., 40.];
            player.facing_left = i == 1 || i == 3;
            let (grounded, vx, vy) = match i {
                2 | 3 => (true, 250., 0.),
                4 => (false, 0., -100.),
                5 => (false, 0., 200.),
                _ => (true, 0., 0.),
            };
            for _ in 0..12 {
                player.pose.update(grounded, vx, vy, 1. / 60.);
            }
            if i == 6 {
                player.hurt_flash = 0.4;
            }
            if i == 7 || i == 8 || i == 9 {
                player.killed();
                player
                    .pose
                    .update(false, 0., 0., if i == 8 { 1.1 } else { 0.125 });
            }
            if i == 8 {
                let mut styles = player.styles.clone();
                styles.update(&player, false, 0, 1.1);
                player.styles = styles;
                assert!(layers(&player, &db, [0.; 2], false).is_empty());
            }
            if i == 9 {
                player.respawned();
                assert!(!layers(&player, &db, [0.; 2], false).is_empty());
            }
            draw(&mut canvas, &textures, &camera, &player, &db);
        }
        std::fs::create_dir_all("validation/avatar-atlas").unwrap();
        canvas
            .write_png(std::path::Path::new(
                "validation/avatar-atlas/reconstructed-poses.png",
            ))
            .unwrap();
        // Rendering with supplied resources must produce visible pixels below the head region.
        assert_ne!(
            &canvas.pixels[(203 * 1920 + 74) * 4..(203 * 1920 + 74) * 4 + 3],
            &[92, 213, 235]
        );
    }

    #[test]
    fn original_hand_assets_render_both_directions_and_target_heights() {
        let root = std::path::Path::new("../gameFiles/Growtopia v2-994");
        if !root.exists() {
            return;
        }
        let db =
            ItemDatabase::parse_network(&std::fs::read(root.join("items.dat")).unwrap()).unwrap();
        let mut textures = HashMap::new();
        for (name, _) in BASE_ASSETS {
            textures.insert(
                name.to_owned(),
                crate::assets::load_texture(root.join(name)).unwrap(),
            );
        }
        let feet = format!(
            "game/{}",
            std::str::from_utf8(&db.records[250].texture).unwrap()
        );
        textures.insert(
            feet.clone(),
            crate::assets::load_texture(root.join(feet)).unwrap(),
        );
        let (_, _, base) = crate::avatar::tests::scene();
        let mut canvas = Canvas::new(1440, 480);
        canvas.fill([96, 215, 242, 255]);
        let camera = Camera {
            origin: [0.; 2],
            zoom: 3.,
        };
        for i in 0..8 {
            let mut player = base.clone();
            player.position = [36. + (i % 4) as f32 * 110., 45. + (i / 4) as f32 * 80.];
            let center = player.position[0] + player.size[0] * 0.5;
            let bottom = player.position[1] + player.size[1];
            player.facing_left = i % 2 == 1;
            let target = [
                center + if player.facing_left { -48. } else { 48. },
                bottom - if i % 4 < 2 { 14. } else { 55. },
            ];
            player.pose.interact(target, i >= 4);
            player
                .pose
                .update_hand(center, bottom, player.facing_left, 0.15, [0.; 4]);
            let layer = layers(&player, &db, [0.; 2], false)
                .into_iter()
                .find(|l| l.asset.ends_with("player_puncharm.rttex"))
                .unwrap();
            assert_eq!(layer.cell, [9, 0]);
            assert!(layer.scale.iter().all(|v| v.is_finite() && *v > 0.));
            draw(&mut canvas, &textures, &camera, &player, &db);
            let mut effects = crate::interaction_effects::InteractionEffects::default();
            if i >= 4 {
                effects.emit_build(target);
            } else {
                effects.emit_punch(target);
            }
            effects.draw(&mut canvas, &textures, &camera);
        }
        std::fs::create_dir_all("validation/avatar-atlas").unwrap();
        canvas
            .write_png(std::path::Path::new(
                "validation/avatar-atlas/reconstructed-hands.png",
            ))
            .unwrap();
    }
}
