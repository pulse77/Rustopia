// SPDX-License-Identifier: MIT
//! Avatars on furniture: chairs, beds, the theater seat and the Burrito Bronco, and the outfits
//! that replace the whole figure (robot, pineapple, old sock kangaroo).
//!
//! 5.63: sit timer `1403dac69` (in AvatarRenderData::OnUpdate `1403da160`), IsSomethingToSitOn
//! `140669920`, IsBed `140668650`, IsSleepingOnaBed `1403f9770`, chair position `1403f9700` and
//! `1403b7b80`, RenderSitting `140420710`, GetSitSurf `1403fe170`, RenderSittingInTheater
//! `140422cc0`, RenderSittingInBurritoBroncho `140422220`, RenderInBed `1404178e0`,
//! RenderInRobot `140418fb0`, RenderInPineapple `140418730`, RenderInOldSockKangaroo
//! `140418200`, RenderHorsePants `140417390`.
use crate::{
    avatar::Player,
    avatar_animation::AnimationState,
    avatar_render::{Body, Layer, color, figure_layers, tints},
    emotes::Emote,
    items::ItemDatabase,
    world::World,
};

/// Sheets the poses need besides the ordinary avatar's; a missing one only hides its layer.
pub const ASSETS: [&str; 9] = [
    SIT,
    SIT2,
    HORSE_PANTS,
    SEVERED_HEAD,
    ROBOT_PARTS,
    ROBOT_BACK,
    "game/pbod.rttex",
    "game/pbodrot.rttex",
    KANGAROO,
];
const SIT: &str = "game/player_sit.rttex";
const SIT2: &str = "game/player_sit2.rttex";
const HORSE_PANTS: &str = "game/player_horsepants.rttex";
const SEVERED_HEAD: &str = "game/player_severedhead.rttex";
const ROBOT_PARTS: &str = "game/lb9_parts.rttex";
const ROBOT_BACK: &str = "game/lb9_back.rttex";
const KANGAROO: &str = "game/tf_page2.rttex";

const THEATER: u16 = 0x644;
const BURRITO: u16 = 0x258e;
/// The bed whose blanket comes from its own item sheet.
const SHEET_BED: u16 = 0x2a38;
const OPERATING_TABLE: u16 = 0x3946;
const ROBOT_SHIRT: u16 = 0x6f4;
const KANGAROO_PANTS: u16 = 0x3068;
/// Seconds of standing still before the avatar sits down.
const SIT_DELAY: f32 = 2.;

/// ItemInfo::chairInfo (items.dat v15) of a seat.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chair {
    pub player: [i32; 2],
    pub arm_cell: [i32; 2],
    pub arm_offset: [i32; 2],
    pub arm_sheet: String,
}
impl Chair {
    fn of(db: &ItemDatabase, id: u16) -> Option<Self> {
        let item = db.records.get(id as usize).filter(|i| id != 0 && !i.modern_extensions.is_empty())?;
        let f = item.modern_fields();
        f.is_chair.then(|| Self {
            player: f.chair_offsets[0],
            arm_cell: f.chair_offsets[1],
            arm_offset: f.chair_offsets[2],
            arm_sheet: String::from_utf8_lossy(&f.arm_sprite_path).into_owned(),
        })
    }
}

/// What the furniture under an avatar does to it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seat {
    /// `sitTimer`: it stops at two seconds and only moving clears it.
    pub timer: f32,
    /// `m_bIsSitting`.
    pub sitting: bool,
    /// The tile under the avatar's centre: position, foreground, mirroring and paint.
    pub tile: [i32; 2],
    pub item: u16,
    pub flipped: bool,
    pub paint: Option<[u8; 4]>,
    /// The tile is a bed the avatar can sleep in.
    pub bed: bool,
    pub chair: Option<Chair>,
}

/// 5.63 IsBed `140668650`.
pub fn is_bed(id: u16) -> bool {
    matches!(id, 0x118 | 0x4e8 | 0x1810 | 0x191a | 0x261c | 0x2350 | SHEET_BED | crate::tile_extras_view::VAMPIRE_BED | crate::seat_details::HIDING_HORSE)
}

/// 5.63 IsSomethingToSitOn `140669920`, without the `isChair` items.
fn is_listed_seat(id: u16) -> bool {
    matches!(
        id,
        0x6a | 0xda | 0x28c | 0x5aa | 0x640 | THEATER | 0x814 | 0xd62 | 0x1142 | 0x1160 | 0x1362 | 0x1812 | 0x1814
            | 0x183e | 0x18b4 | 0x1c7e | 0x1e3a | 0x1f32 | 0x1ed0 | 0x2032 | 0x203a | 0x2306 | 0x2322 | 0x2378
            | 0x23a8 | 0x23ec | 0x24d8 | 0x24e0 | BURRITO | 0x280e | 0x2a18 | 0x2a90 | 0x2b30 | 0x2c42 | 0x2c92
            | 0x2cb6 | 0x2cfc | 0x2d08 | 0x2d34 | 0x2f1a | 0x2f1c | 0x2fa6 | 0x3236 | 0x3234
    )
}

/// 5.63 IsSomethingToSitOn `140669920`.
pub fn is_seat(db: &ItemDatabase, id: u16) -> bool {
    is_listed_seat(id) || Chair::of(db, id).is_some()
}

/// Sheets named by items: chair arms and the blanket of bed 0x2a38. Paths start with `game/`.
pub fn item_sheets(db: &ItemDatabase, id: u16) -> Vec<String> {
    let mut sheets = Vec::new();
    if let Some(chair) = Chair::of(db, id).filter(|c| !c.arm_sheet.is_empty()) {
        sheets.push(game_path(&chair.arm_sheet));
    }
    if id == SHEET_BED
        && let Some(sheet) = blanket_sheet(db)
    {
        sheets.push(game_path(sheet));
    }
    sheets
}

fn game_path(name: &str) -> String {
    if name.starts_with("game/") { name.to_owned() } else { format!("game/{name}") }
}

/// ItemInfo +0x140 of bed 0x2a38.
fn blanket_sheet(db: &ItemDatabase) -> Option<&str> {
    let name = db.records.get(SHEET_BED as usize)?.auxiliary_strings.first()?;
    std::str::from_utf8(name).ok().filter(|name| !name.is_empty())
}

/// OperatingTableIsBed `14069b150`: the table is a bed while its `currentState` is 0.
fn operating_table_is_bed(tile: &crate::world::Tile) -> bool {
    tile.foreground == OPERATING_TABLE && operating_state(tile.component.as_deref()) == 0
}

/// The body is CBOR: find the `currentState` key and read the small integer after it.
fn operating_state(component: Option<&[u8]>) -> u8 {
    const KEY: &[u8] = b"currentState";
    let Some(body) = component else { return 0 };
    let at = body.windows(KEY.len()).position(|w| w == KEY);
    at.and_then(|at| body.get(at + KEY.len())).map_or(0, |&byte| byte)
}

/// Runs once per avatar update, after it moved.
pub fn update(player: &mut Player, world: &World, db: &ItemDatabase, dt: f32) {
    let centre: [i32; 2] =
        std::array::from_fn(|i| ((player.position[i] + player.size[i] * 0.5) / 32.).floor() as i32);
    let tile = crate::interaction::index(world, centre).ok().and_then(|i| world.tiles.get(i));
    let still = player.velocity[0] == 0.
        && (player.velocity[1] == 0. || player.grounded && player.velocity[1] >= 0.);
    // 5.63 compares the worn shirt, before transmutation.
    let robot = player.clothing[1] == ROBOT_SHIRT;
    let seat = &mut player.extra.seat;
    let id = tile.map_or(0, |t| t.foreground);
    if id != seat.item {
        seat.chair = Chair::of(db, id);
    }
    seat.item = id;
    seat.tile = centre;
    let turned = crate::interaction::index(world, centre)
        .is_ok_and(|i| crate::seat_details::turns_round(world, db, i));
    seat.flipped = tile.is_some_and(|t| t.flags & 0x20 != 0) != turned;
    seat.paint = tile.and_then(|t| crate::tile_visuals::paint_color(t.flags));
    seat.bed = tile.is_some_and(|t| is_bed(t.foreground) || operating_table_is_bed(t));
    let sittable = is_listed_seat(id) || seat.chair.is_some();
    if player.dead || !still {
        seat.timer = 0.;
        seat.sitting = false;
    } else if seat.timer < SIT_DELAY && !robot && sittable {
        seat.timer += dt.max(0.);
        seat.sitting = seat.timer >= SIT_DELAY;
    }
    // UpdateFromNetAvatar (5.43 140a55a60): a broken chair ends sitting; the full timer keeps
    // the avatar from sitting down again before it moves.
    if !sittable {
        seat.sitting = false;
    }
}

/// 5.63 IsSleepingOnaBed `1403f9770`.
pub fn sleeping_on_bed(player: &Player) -> bool {
    player.extra.seat.bed && player.pose.emote() == Some(Emote::Sleep)
}

/// The side the drawn avatar faces: furniture turns it, without turning the avatar itself.
pub fn facing_left(player: &Player) -> bool {
    let seat = &player.extra.seat;
    if sleeping_on_bed(player) || seat.sitting && seat.item != 0x2306 {
        seat.flipped
    } else {
        player.facing_left
    }
}

/// Whether a layer from [`layers`] is mirrored; only the theater seat ignores the avatar.
pub(crate) fn flips(player: &Player, layer: &Layer) -> bool {
    let seat_itself = pose(player) == Pose::Theater && layer.alignment == 0;
    !seat_itself && facing_left(player)
}

/// Where a sitting avatar holds things and its pet floats: GetChairPos `1403f9700`.
pub fn chair_position(player: &Player) -> Option<[f32; 2]> {
    let seat = &player.extra.seat;
    let side = if seat.flipped { -1. } else { 1. };
    let at = [seat.tile[0] as f32 * 32. + 26. - if seat.flipped { 8. } else { 0. }, seat.tile[1] as f32 * 32. + 24.];
    let [x, y] = match seat.item {
        0x28c => [-6. * side, 0.],
        0x2b30 => [0., -7.],
        0xda | 0x1160 | 0x1e3a | 0x2306 | 0x23a8 | 0x24d8 | 0x2a18 => [0., 1.],
        0x1142 | 0x1812 | 0x1814 | 0x183e | 0x2cfc => [0., 2.],
        0x23ec => [0., 5.],
        0x18b4 | 0x2fa6 => [0., 6.],
        0x2a90 | 0x2d08 => [0., 8.],
        0x2f1c => [-2.5 * side, 2.],
        _ => player_offset(seat, side),
    };
    seat.sitting.then_some([at[0] + x, at[1] + y])
}

fn player_offset(seat: &Seat, side: f32) -> [f32; 2] {
    seat.chair.as_ref().map_or([0.; 2], |c| [c.player[0] as f32 * side, c.player[1] as f32])
}

/// How far RenderSitting moves the avatar from the usual spot on each seat; `side` is 1 when
/// facing right and -1 when facing left.
fn sit_offset(seat: &Seat, side: f32) -> [f32; 2] {
    match seat.item {
        0x28c => [-6. * side, 0.],
        0x2b30 => [0., -7.],
        0xda | 0x814 | 0x1160 | 0x1e3a | 0x2306 | 0x23a8 | 0x24d8 | 0x24e0 | 0x2a18 => [0., 1.],
        // -4 facing right, +6 facing left.
        0x2f1a | 0x3236 => [1. - 5. * side, 3.],
        0x23ec => [0., 5.],
        0x2fa6 => [0., 6.],
        0x2a90 | 0x2d08 => [-3. * side, 8.],
        0x18b4 => [-4. * side, 6.],
        0x1142 | 0x1812 | 0x1814 | 0x183e | 0x2cfc | 0x1ed0 | 0x1f32 | 0x2032 | 0x203a | 0x2c92 | 0x2cb6 | 0x2d34 => {
            [0., 2.]
        }
        0x640 => [-5. * side, 2.],
        0x2f1c => [-2.5 * side, 2.],
        _ => player_offset(seat, side),
    }
}

/// The chair arm drawn over the avatar: sheet, cell, and offset from the avatar's spot.
fn chair_arm(item: u16) -> Option<(&'static str, [u32; 2], [f32; 2])> {
    Some(match item {
        0x6a => (SIT, [2, 0], [0., 9.]),
        0x1c7e => (SIT, [0, 3], [0., 9.]),
        0x28c => (SIT, [3, 0], [2., 9.]),
        0x1160 => (SIT, [0, 2], [-5., 8.]),
        0x23ec => (SIT, [3, 3], [-3., 4.]),
        0x640 => (SIT, [0, 1], [2., 7.]),
        0x2378 => (SIT, [2, 3], [-4., 9.]),
        0x814 => (SIT, [1, 1], [-4., 8.]),
        0x1812 => (SIT, [1, 2], [-5., 8.]),
        0x183e => (SIT, [2, 2], [-5., 8.]),
        0x1e3a => (SIT, [1, 3], [-5., 8.]),
        0x2a90 => (SIT2, [0, 1], [-1., 1.]),
        0x2d08 => (SIT2, [2, 1], [-1., 1.]),
        0x2cfc => (SIT2, [1, 1], [-4., 7.]),
        0x24d8 => (SIT2, [0, 0], [-4., 8.]),
        0x2a18 => (SIT2, [3, 0], [-4., 8.]),
        0x24e0 => (SIT2, [1, 0], [-4., 8.]),
        0x2f1c => (SIT2, [3, 1], [-4., 9.]),
        _ => return None,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pose {
    Ordinary,
    Pineapple,
    Kangaroo,
    Robot,
    Bed,
    Chair,
    Theater,
    Burrito,
}

/// The order of AvatarRenderer::Render (5.63 `140401f50`).
fn pose(player: &Player) -> Pose {
    let seat = &player.extra.seat;
    let flags = player.state[0];
    let worn = player.looks();
    if flags >> 21 & 3 == 3 {
        return Pose::Pineapple;
    }
    // Enchanted robes, the rock and the goblin masks draw their own figure (`body_effects.rs`).
    if player.dead
        || crate::body_effects::whole_figure(player).is_some()
        || crate::clothing::transformations::form(player).is_some()
    {
        return Pose::Ordinary;
    }
    let asleep = sleeping_on_bed(player);
    let transformed = flags & 0x10000 != 0;
    if worn[2] == KANGAROO_PANTS && !transformed && !seat.sitting && !asleep
        && !crate::body_effects::fighter(player) {
        Pose::Kangaroo
    } else if worn[1] == ROBOT_SHIRT && !transformed {
        Pose::Robot
    } else if asleep {
        Pose::Bed
    } else if seat.sitting {
        match seat.item {
            THEATER => Pose::Theater,
            BURRITO => Pose::Burrito,
            _ => Pose::Chair,
        }
    } else {
        Pose::Ordinary
    }
}

const BLACK: [u8; 4] = [0, 0, 0, 255];
const WHITE: [u8; 4] = [255; 4];
/// Windows alignment numbers, as in [`Layer`].
const TOP_LEFT: u8 = 0;
const CENTRE: u8 = 1;
const BOTTOM: u8 = 2;

fn sprite(asset: &str, cell: [u32; 2], size: [u32; 2], anchor: [f32; 2], alignment: u8, tint: [u8; 4]) -> Layer<'_> {
    Layer { asset, cell, size, anchor, alignment, scale: [1.; 2], tint, angle: 0., pivot_offset: [0.; 2], custom: None, mirror: None, additive: false }
}

fn is_arm(layer: &Layer) -> bool {
    ["game/player_arm", "game/player_puncharm", "game/player_sleeve"].iter().any(|p| layer.asset.starts_with(p))
}

fn is_face(layer: &Layer) -> bool {
    ["game/player_eyes", "game/player_face", "game/player_iris"].iter().any(|p| layer.asset.starts_with(p))
}

fn is_idle(player: &Player) -> bool {
    player.pose.state == AnimationState::Idle && player.pose.interaction.is_none()
}

/// Everything a special pose shares while it is put together.
struct Figure<'p, 'a> {
    player: &'p Player,
    db: &'a ItemDatabase,
    /// The pass offset, which only the shadow has.
    offset: [f32; 2],
    shadow: bool,
    ms: u64,
    look: &'p Body,
    left: bool,
    /// 1 facing right, -1 facing left.
    side: f32,
}

impl<'a> Figure<'_, 'a> {
    /// The avatar itself with other clothes, its feet at `at`, without legs or shoes.
    fn at(&self, at: [f32; 2], clothing: [u16; 9], angles: Option<[f32; 2]>) -> Vec<Layer<'a>> {
        let mut player = self.player.clone();
        player.position = [-player.size[0] * 0.5, -player.size[1]];
        player.facing_left = self.left;
        player.pose.lift = 0.;
        player.clothing = clothing;
        player.wardrobe = player.wardrobe.only(&clothing);
        if let Some(angles) = angles {
            player.pose.angles = angles;
        }
        if clothing[5] == 0 {
            // The battle flag goes with the hand.
            player.extra.battle.flag = u8::MAX;
        }
        let look = Body { flags: self.look.flags | Body::NO_FEET | Body::NO_LEGS, ..*self.look };
        figure_layers(&player, self.db, at, self.shadow, self.ms, &look)
    }
    fn tint(&self, colour: u32) -> [u8; 4] {
        if self.shadow { BLACK } else { color(colour) }
    }
    fn skin(&self) -> [u8; 4] {
        self.tint(tints(self.player).skin)
    }
    fn plain(&self) -> [u8; 4] {
        if self.shadow { BLACK } else { WHITE }
    }
    /// The colour of trouser legs: the seed colour of the pants (5.43 NetAvatar), or bare skin.
    fn pants(&self) -> [u8; 4] {
        let id = self.player.clothing[2] as usize;
        match self.db.records.get(id + 1) {
            Some(seed) if id != 0 => self.tint(seed.seed_color),
            _ => self.skin(),
        }
    }
    /// The base spot of the avatar, between its feet.
    fn feet(&self) -> [f32; 2] {
        let p = self.player;
        [
            (p.position[0] + p.size[0] * 0.5).floor() + self.offset[0],
            (p.position[1] + p.size[1]).floor() + self.offset[1],
        ]
    }
    /// The corner of the tile the furniture stands on.
    fn corner(&self) -> [f32; 2] {
        let tile = self.player.extra.seat.tile;
        [tile[0] as f32 * 32. + self.offset[0], tile[1] as f32 * 32. + self.offset[1]]
    }
    /// A head without a body: face, face item, hair and hat.
    fn head(&self, at: [f32; 2]) -> Vec<Layer<'a>> {
        let worn = self.player.clothing;
        let mut layers = self.at(at, [worn[0], 0, 0, 0, worn[4], 0, 0, worn[7], 0], None);
        layers.retain(|layer| !is_arm(layer));
        for layer in layers.iter_mut().filter(|layer| layer.asset == self.look.head) {
            *layer = sprite(SEVERED_HEAD, [0, 0], [32, 16], [at[0], at[1] - 16.], BOTTOM, layer.tint);
        }
        layers
    }
    /// The arms alone: the one behind the body, and the one in front with what it holds.
    fn arms(&self, at: [f32; 2]) -> [Vec<Layer<'a>>; 2] {
        let worn = self.player.clothing;
        let mut layers = self.at(at, [0, worn[1], 0, 0, 0, worn[5], 0, 0, 0], None);
        let body = layers.iter().position(|layer| layer.asset == self.look.head).unwrap_or(layers.len());
        let mut front = layers.split_off(body);
        layers.retain(is_arm);
        let arm = front.iter().position(is_arm).unwrap_or(front.len());
        [layers, front.split_off(arm)]
    }
    /// Swaps the body for the sitting one and slides `legs` in above the face.
    fn sit_down(&self, layers: &mut Vec<Layer<'a>>, y: f32, legs: Option<Layer<'a>>) {
        let Some(body) = layers.iter().position(|layer| layer.asset == self.look.head) else { return };
        let role = self.player.styles.role_skin;
        let role = role.and_then(|role| crate::avatar_styles::role_seated(self.player, role));
        (layers[body].asset, layers[body].cell) = role.unwrap_or((SIT, [0, 0]));
        layers[body].anchor[1] = y - 8.;
        let above = layers.iter().rposition(is_face).unwrap_or(body);
        if let Some(legs) = legs.filter(|_| self.look.flags & Body::NO_LEGS == 0) {
            layers.insert(above + 1, legs);
        }
        // RenderFrontArm `140410f02`: a facepalm does not enlarge the arm of a sitting avatar.
        if self.player.pose.emote() == Some(Emote::Facepalm) {
            for layer in layers.iter_mut().filter(|layer| layer.scale == [1.8; 2]) {
                layer.scale = [1.; 2];
            }
        }
    }

    /// RenderSitting `140420710`.
    fn chair(&self) -> Vec<Layer<'a>> {
        let seat = &self.player.extra.seat;
        let corner = self.corner();
        let spot = [corner[0] + if self.left { 12. } else { 20. }, corner[1] + 23.];
        let shift = sit_offset(seat, self.side);
        let at = [spot[0] + shift[0], spot[1] + shift[1]];
        let rests = matches!(seat.item, 0x6a | 0x1c7e) && is_idle(self.player);
        let arms = rests.then_some([270.; 2]).or_else(|| {
            crate::thrown_items::sitting_arm(self.player).map(|front| [self.player.pose.angles[0], front])
        });
        let mut layers = self.at(at, self.player.clothing, arms);
        let legs = sprite(SIT, [1, 0], [32, 32], [at[0], at[1] + 9.], BOTTOM, self.pants());
        self.sit_down(&mut layers, at[1], Some(legs));
        let tint = match seat.paint {
            Some(paint) if !self.shadow => paint,
            _ => self.plain(),
        };
        if let Some((sheet, cell, [x, y])) = chair_arm(seat.item) {
            // The arm of 0x2f1c stays on the chair while the avatar moves.
            let from = if seat.item == 0x2f1c { spot } else { at };
            layers.push(sprite(sheet, cell, [32, 32], [from[0] + x * self.side, from[1] + y], BOTTOM, tint));
        } else if let Some(chair) = &seat.chair
            && let Some(sheet) = arm_sheet(self.db, seat.item)
        {
            let [x, y] = chair.arm_offset.map(|v| v as f32);
            let cell = chair.arm_cell.map(|v| v.max(0) as u32);
            layers.push(sprite(sheet, cell, [32, 32], [at[0] + x * self.side, at[1] + y], BOTTOM, tint));
        }
        layers
    }

    /// RenderSittingInTheater `140422cc0`: a featureless back of the head behind the seat.
    fn theater(&self) -> Vec<Layer<'a>> {
        if self.shadow {
            return Vec::new();
        }
        let corner = self.corner();
        let at = [corner[0] + 16., corner[1] + 28.];
        let mut clothing = self.player.clothing;
        clothing[5] = 0;
        let mut layers = self.at(at, clothing, None);
        layers.retain(|layer| !is_arm(layer) && !is_face(layer));
        self.sit_down(&mut layers, at[1], None);
        if let Some(item) = self.db.records.get(THEATER as usize)
            && let Ok(sheet) = std::str::from_utf8(&item.texture)
        {
            let cell = [item.texture_x as u32, item.texture_y as u32];
            layers.push(sprite(sheet, cell, [32, 32], corner, TOP_LEFT, WHITE));
        }
        layers
    }

    /// RenderSittingInBurritoBroncho `140422220`: the rider sways with the mechanical burrito.
    fn burrito(&self) -> Vec<Layer<'a>> {
        let corner = self.corner();
        let mut at = [corner[0] + if self.left { 12. } else { 20. } - 9. * self.side, corner[1] + 23.];
        if self.player.state[1] >> 10 & 1 != 0 {
            at[0] += if self.left { 0. } else { 5. };
            at[1] -= 2.;
        }
        if self.player.looks()[5] == 0x1876 {
            at[1] += if self.left { 3. } else { 2. };
        }
        let mut angles = None;
        if is_idle(self.player) {
            let step = sway(self.ms);
            at[0] += [0., 0.75, 1.5, 2.][step] * self.side;
            angles = Some([-45., 135. + 15. * step as f32]);
        }
        let mut layers = self.at(at, self.player.clothing, angles);
        let legs = sprite(HORSE_PANTS, [0, 0], [16, 16], at, BOTTOM, self.pants());
        self.sit_down(&mut layers, at[1], Some(legs));
        layers
    }

    /// RenderInBed `1404178e0`: a head on the pillow and the blanket over it.
    fn bed(&self) -> Vec<Layer<'a>> {
        let id = self.player.extra.seat.item;
        let corner = self.corner();
        if let Some((sheet, cell)) = crate::seat_details::lid(id) {
            // The closed lid hides the sleeper.
            return vec![sprite(sheet, cell, [32, 32], corner, TOP_LEFT, self.plain())];
        }
        let mut at =
            [corner[0] + if self.left { 20. } else { 12. }, corner[1] + 28. + self.player.pose.lift];
        match id {
            0x4e8 | 0x1810 | 0x191a | 0x261c | 0x2350 => at[1] += 2.,
            SHEET_BED => at = [at[0] + 5. * self.side, at[1] + 8.],
            _ => {}
        }
        let mut layers = self.head(at);
        if let Some((sheet, cell)) =
            self.player.styles.role_skin.and_then(|role| crate::avatar_styles::role_asleep(self.player, role))
        {
            for layer in layers.iter_mut().filter(|layer| layer.asset == SEVERED_HEAD) {
                *layer = sprite(sheet, cell, [32, 32], layer.anchor, BOTTOM, layer.tint);
            }
        }
        let cell = match id {
            0x118 => [1, 0],
            0x4e8 => [2, 0],
            0x1810 => [3, 0],
            0x191a => [0, 1],
            0x2350 => [1, 1],
            0x261c => [2, 1],
            SHEET_BED => {
                if let Some(sheet) = blanket_sheet(self.db) {
                    let top = [corner[0], corner[1] - 1.];
                    layers.push(sprite(sheet, [12, 9], [32, 32], top, TOP_LEFT, self.plain()));
                }
                return layers;
            }
            OPERATING_TABLE => {
                let (sheet, cell) = crate::surgery::BLANKET;
                let top = [corner[0], corner[1] + crate::surgery::BLANKET_Y];
                layers.push(sprite(sheet, cell, [32, 32], top, TOP_LEFT, self.plain()));
                return layers;
            }
            _ => return layers,
        };
        let top = [corner[0], corner[1] + 10.];
        layers.push(sprite(SEVERED_HEAD, cell, [32, 16], top, TOP_LEFT, self.plain()));
        layers
    }

    /// How far the robot and the pineapple bob.
    fn bob(&self) -> f32 {
        let pose = &self.player.pose;
        let [foot1, foot2] = pose.bob;
        let arm = pose.angles[0];
        match pose.state {
            _ if pose.interaction.as_ref().is_some_and(|a| !a.build) => foot1,
            AnimationState::Emote(Emote::Dance | Emote::Sleep) => foot1 * 2.,
            AnimationState::Air if (180. ..330.).contains(&arm) => -(330. - arm) / 25.,
            _ => foot1.min(foot2).min(0.),
        }
    }

    /// RenderInRobot `140418fb0`.
    fn robot(&self) -> Vec<Layer<'a>> {
        let [x, y] = self.feet();
        let (s, p) = (self.side, self.bob());
        let pose = &self.player.pose;
        let tint = self.tint(tints(self.player).other);
        let arm = |dx: f32, dy: f32, angle: f32| Layer {
            angle: s * angle,
            pivot_offset: [0., -11.],
            ..sprite(ROBOT_PARTS, [1, 0], [32, 32], [x + dx * s, y + dy], CENTRE, tint)
        };
        let part = |cell: [u32; 2], dx: f32, dy: f32| {
            sprite(ROBOT_PARTS, cell, [32, 32], [x + dx * s, y + dy], BOTTOM, tint)
        };
        // Offsets are 21 - 42f and so on in the original, with f = 1 facing left.
        let mut layers = vec![
            arm(21., p - 29., pose.angles[1]),
            part([1, 1], 8., p - pose.bob[0]),
            part([1, 1], -8., p - pose.bob[1]),
            part([0, 1], 20., p - 32. + pose.bob[0] * 0.5),
            sprite(ROBOT_BACK, [0, 0], [47, 41], [x, y + p - 15.], BOTTOM, tint),
        ];
        layers.extend(self.head([x + 11. * s, y + p - 26.]));
        layers.push(arm(-4., p - 29., pose.angles[0]));
        layers.push(part([0, 1], -3., p - 32. + pose.bob[0] * 0.5));
        layers
    }

    /// RenderInPineapple `140418730`.
    fn pineapple(&self) -> Vec<Layer<'a>> {
        let [x, y] = self.feet();
        let p = self.bob();
        let tint = self.tint(tints(self.player).other);
        let head = [x + 2. * self.side, y + p - 1.];
        let [mut layers, _] = self.arms([x, y + p]);
        layers.push(sprite(crate::seat_details::pineapple_sheet(self.player), [0, 0], [32, 32], [x, y + p], BOTTOM, tint));
        layers.extend(self.head(head));
        let [_, front] = self.arms(head);
        layers.extend(front);
        layers
    }

    /// RenderInOldSockKangaroo `140418200`: the wearer's head looks out of the pouch. Frames
    /// and head offsets are those of OldSocksMateRickyRenderObject::Update (5.43 1408187c0,
    /// unverified in 5.63).
    fn kangaroo(&self) -> Vec<Layer<'a>> {
        let [x, y] = self.feet();
        let (column, [dx, dy]) = kangaroo_frame(self.player, self.ms);
        let tint = self.tint(tints(self.player).other);
        let mut layers = vec![sprite(KANGAROO, [column, 9], [64, 64], [x, y], BOTTOM, tint)];
        layers.extend(self.head([x + dx * self.side, y + dy]));
        layers.push(sprite(KANGAROO, [column, 8], [64, 64], [x, y], BOTTOM, self.plain()));
        layers
    }
}

/// The chair's own arm sheet. `modern_fields` copies the path, so borrow the same bytes from
/// the record itself.
fn arm_sheet(db: &ItemDatabase, id: u16) -> Option<&str> {
    let item = db.records.get(id as usize)?;
    let path = item.modern_fields().arm_sprite_path;
    if path.is_empty() {
        return None;
    }
    let at = item.modern_extensions.windows(path.len()).position(|w| w == path)?;
    std::str::from_utf8(&item.modern_extensions[at..at + path.len()]).ok()
}

/// The burrito's step, 0 to 3 and back, every 100 ms.
fn sway(ms: u64) -> usize {
    [0, 1, 2, 3, 2, 1][(ms / 100 % 6) as usize]
}

/// The kangaroo's column in rows 8 (front) and 9 (back), and where the head goes.
fn kangaroo_frame(player: &Player, ms: u64) -> (u32, [f32; 2]) {
    if player.pose.interaction.as_ref().is_some_and(|a| !a.build) {
        return player.extra.paws.frame();
    }
    if !player.grounded {
        return (if player.velocity[1] > 0. { 13 } else { 12 }, [10., -6.]);
    }
    if player.velocity[0] == 0. {
        let frame = (ms / 200 % 8) as u32;
        return (frame, [10., if frame % 4 == 0 { 5. } else { 6. }]);
    }
    let frame = (ms / 100 % 4) as u32;
    (8 + frame, [10., [5., 4., 5., 7.][frame as usize]])
}

/// The avatar's layers in whatever pose it is in; ordinary poses come from `figure_layers`.
/// The avatar in whatever pose, with what circles it, and pulled into an airlock.
pub(crate) fn layers<'a>(
    player: &Player,
    db: &'a ItemDatabase,
    offset: [f32; 2],
    shadow: bool,
    ms: u64,
    look: &Body,
) -> Vec<Layer<'a>> {
    let mut result = posed(player, db, offset, shadow, ms, look);
    if look.portrait.is_some() {
        return result;
    }
    let feet = [
        (player.position[0] + player.size[0] * 0.5).floor() + offset[0],
        (player.position[1] + player.size[1]).floor() + offset[1],
    ];
    let circling = crate::clothing::effects::Figure { center: feet[0], bottom: feet[1], tint: WHITE, shadow, ms };
    let behind = crate::body_effects::orbits(player, circling, false);
    result.splice(0..0, behind.into_iter().map(Layer::from));
    result.extend(crate::body_effects::orbits(player, circling, true).into_iter().map(Layer::from));
    if let Some(airlock) = player.body.airlock() {
        for layer in &mut result {
            layer.anchor = airlock.place(layer.anchor, feet);
            layer.scale = [0, 1].map(|i| layer.scale[i] * airlock.scale[i]);
        }
    } else if let Some(staff) = player.deaths.doomstaff() {
        for layer in &mut result {
            layer.anchor = staff.place(layer.anchor, feet);
            layer.scale = [0, 1].map(|i| layer.scale[i] * staff.scale[i]);
        }
    } else {
        let styles = &player.styles;
        let size = crate::clothing::area_items::scale(player);
        if size != [1.; 2] {
            for layer in &mut result {
                layer.anchor = crate::clothing::area_items::place(player, layer.anchor, feet);
                layer.scale = [0, 1].map(|i| layer.scale[i] * size[i]);
                layer.pivot_offset = [0, 1].map(|i| layer.pivot_offset[i] * size[i]);
                layer.custom = layer.custom.map(|own| own.resized(feet, size));
            }
        }
        let scale = styles.scale();
        if scale != 1. {
            for layer in &mut result {
                layer.anchor = styles.place(layer.anchor, feet);
                layer.scale = layer.scale.map(|v| v * scale);
                layer.pivot_offset = layer.pivot_offset.map(|v| v * scale);
                layer.custom = layer.custom.map(|own| own.shrunk(feet, scale));
            }
        }
        if let Some(pose) = styles.death_pose(player, styles.pve) {
            if shadow && !pose.shadow {
                return Vec::new();
            }
            let faded = |tint: [u8; 4]| [tint[0], tint[1], tint[2], (f32::from(tint[3]) * pose.alpha) as u8];
            for layer in &mut result {
                layer.anchor[1] += pose.offset;
                layer.tint = faded(layer.tint);
                if let Some(own) = &mut layer.custom {
                    own.at[1] += pose.offset;
                    own.tint = faded(own.tint);
                }
            }
        }
    }
    result.splice(0..0, crate::special_deaths::behind(player, circling).map(Layer::from));
    result.splice(0..0, crate::clothing::timed::clock_alone(player, circling).into_iter().map(Layer::from));
    // A Pure Being is one flat colour; `draw_pass` turns the black figure white for a light one.
    let flash = crate::clothing::look_changes::flash(player, &player.flashes);
    let being = crate::avatar_styles::pure_being(player);
    let flat = being.or(flash).filter(|_| !shadow);
    // RenderFace (5.63 14040f82f and 14040ff84) switches the flat colour off for a Pure Being.
    let is_face = |layer: &Layer| {
        being.is_some()
            && ["game/player_eyes", "game/player_face.", "game/player_face2.", "game/player_iris"]
                .iter()
                .any(|sheet| layer.asset.starts_with(sheet))
    };
    let shock = crate::clothing::look_changes::shock(player, &player.flashes, circling).map(Layer::from);
    if look.hides(Body::COLOURED_ONLY) {
        result.retain(is_face);
        result.extend(shock);
        return result;
    }
    let light = flat == Some(crate::avatar_styles::Pure::Light);
    if light {
        result.retain(|layer| !is_face(layer));
    }
    if flat.is_some() {
        for layer in result.iter_mut().filter(|layer| !is_face(layer)) {
            layer.tint = [0, 0, 0, layer.tint[3]];
            layer.additive = false;
            if let Some(own) = &mut layer.custom {
                own.tint = [0, 0, 0, own.tint[3]];
                own.additive = false;
            }
        }
    }
    result.extend(shock.filter(|_| !light));
    result
}

fn posed<'a>(
    player: &Player,
    db: &'a ItemDatabase,
    offset: [f32; 2],
    shadow: bool,
    ms: u64,
    look: &Body,
) -> Vec<Layer<'a>> {
    let pose = pose(player);
    if pose == Pose::Ordinary || look.portrait.is_some() {
        let mut result = figure_layers(player, db, offset, shadow, ms, look);
        if look.portrait.is_none()
            && let Some(sheet) =
                player.styles.role_skin.and_then(|role| crate::avatar_styles::role_body(player, role, look.head))
        {
            for layer in result.iter_mut().filter(|layer| layer.asset == look.head) {
                layer.asset = sheet;
            }
        }
        if !shadow && look.portrait.is_none() && !result.is_empty() {
            result.extend(crate::jammers::aura(player, db, ms));
        }
        return result;
    }
    let left = facing_left(player);
    let side = if left { -1. } else { 1. };
    let figure = Figure { player, db, offset, shadow, ms, look, left, side };
    match pose {
        Pose::Ordinary => Vec::new(),
        Pose::Pineapple => figure.pineapple(),
        Pose::Kangaroo => figure.kangaroo(),
        Pose::Robot => figure.robot(),
        Pose::Bed => figure.bed(),
        Pose::Chair => figure.chair(),
        Pose::Theater => figure.theater(),
        Pose::Burrito => figure.burrito(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The avatar stands at the centre of tile (1, 3), which holds `item`.
    fn scene(item: u16) -> (World, ItemDatabase, Player) {
        let (mut world, mut db, mut player) = crate::avatar::tests::scene();
        let template = db.records[1].clone();
        db.records.resize(0x3100, template);
        for (id, record) in db.records.iter_mut().enumerate().skip(2) {
            record.id = id as u32;
            record.texture = format!("item{id}.rttex").into_bytes();
            record.seed_color = id as u32;
        }
        player.position = [38., 98.];
        player.velocity = [0.; 2];
        player.grounded = true;
        world.tiles[3 * 8 + 1].foreground = item;
        (world, db, player)
    }

    fn drawn<'a>(player: &Player, db: &'a ItemDatabase) -> Vec<Layer<'a>> {
        layers(player, db, [0.; 2], false, 0, &Body::default())
    }

    fn find<'a, 'b>(layers: &'b [Layer<'a>], asset: &str) -> &'b Layer<'a> {
        layers.iter().find(|l| l.asset == asset).unwrap_or_else(|| panic!("no {asset}"))
    }

    fn settle(player: &mut Player, world: &World, db: &ItemDatabase) {
        for _ in 0..5 {
            update(player, world, db, 0.5);
        }
    }

    #[test]
    fn an_avatar_sits_after_two_still_seconds_and_stands_up_when_it_moves() {
        let (mut world, db, mut player) = scene(0x6a);
        update(&mut player, &world, &db, 1.9);
        assert!(!player.extra.seat.sitting);
        update(&mut player, &world, &db, 0.2);
        assert!(player.extra.seat.sitting);
        player.velocity[0] = 10.;
        update(&mut player, &world, &db, 0.1);
        assert_eq!((player.extra.seat.sitting, player.extra.seat.timer), (false, 0.));
        // Breaking the chair ends it, and another chair needs a step first.
        player.velocity[0] = 0.;
        settle(&mut player, &world, &db);
        world.tiles[25].foreground = 0;
        update(&mut player, &world, &db, 0.1);
        assert!(!player.extra.seat.sitting);
        world.tiles[25].foreground = 0x6a;
        settle(&mut player, &world, &db);
        assert!(!player.extra.seat.sitting);
    }

    #[test]
    fn the_robot_and_plain_blocks_never_sit() {
        let (world, db, mut player) = scene(0x6a);
        player.clothing[1] = ROBOT_SHIRT;
        settle(&mut player, &world, &db);
        assert!(!player.extra.seat.sitting);
        let (world, db, mut player) = scene(2);
        settle(&mut player, &world, &db);
        assert_eq!(player.extra.seat.timer, 0.);
        assert!(!is_seat(&db, 2) && is_seat(&db, THEATER));
    }

    #[test]
    fn a_chair_turns_the_drawn_avatar_but_not_the_player() {
        let (mut world, db, mut player) = scene(0x28c);
        world.tiles[25].flags = 0x20;
        player.facing_left = false;
        settle(&mut player, &world, &db);
        assert!(facing_left(&player) && !player.facing_left);
        // Tile (1, 3) is at 32, 96: 26 - 8 + 6 and 24.
        assert_eq!(chair_position(&player), Some([56., 120.]));
        world.tiles[25].flags = 0;
        update(&mut player, &world, &db, 0.);
        assert_eq!(chair_position(&player), Some([52., 120.]));
        // Item 0x2306 lets the avatar face either way.
        player.extra.seat.item = 0x2306;
        player.facing_left = true;
        assert!(facing_left(&player));
    }

    #[test]
    fn a_sitting_avatar_uses_the_sit_sheet_and_the_chair_arm() {
        let (mut world, db, mut player) = scene(0x28c);
        player.clothing[1] = 10;
        player.clothing[2] = 20;
        player.clothing[3] = 30;
        settle(&mut player, &world, &db);
        let figure = drawn(&player, &db);
        // Tile corner 32, 96, then 20 - 6 and 23.
        let sit: Vec<_> = figure.iter().filter(|l| l.asset == SIT).map(|l| (l.cell, l.anchor)).collect();
        assert_eq!(sit, [([0, 0], [46., 111.]), ([1, 0], [46., 128.]), ([3, 0], [48., 128.])]);
        assert_eq!(find(&figure, "item10.rttex").anchor, [46., 119.]);
        // Pants become the colour of the legs, and shoes are hidden.
        assert_eq!(figure.iter().find(|l| l.asset == SIT && l.cell == [1, 0]).unwrap().tint, color(21));
        assert!(!figure.iter().any(|l| matches!(l.asset, "item20.rttex" | "item30.rttex" | "game/player_head.rttex")));
        // Paint colours the arm of the chair.
        world.tiles[25].flags = 0x2000;
        update(&mut player, &world, &db, 0.);
        assert_eq!(drawn(&player, &db).last().unwrap().tint, [0xff, 0x3c, 0x3c, 0xff]);
    }

    #[test]
    fn arms_rest_on_an_armchair_until_they_are_used() {
        let (world, db, mut player) = scene(0x6a);
        player.facing_left = false;
        settle(&mut player, &world, &db);
        player.pose.state = AnimationState::Idle;
        assert_eq!(find(&drawn(&player, &db), "game/player_arm.rttex").angle, 270.);
        player.pose.state = AnimationState::Emote(Emote::Facepalm);
        player.pose.angles = [10.; 2];
        let figure = drawn(&player, &db);
        assert!(figure.iter().filter(|l| l.asset == "game/player_arm.rttex").all(|l| l.angle == 10. && l.scale == [1.; 2]));
    }

    #[test]
    fn a_theater_seat_hides_the_face_and_covers_the_avatar() {
        let (mut world, db, mut player) = scene(THEATER);
        world.tiles[25].flags = 0x20;
        settle(&mut player, &world, &db);
        let figure = drawn(&player, &db);
        assert!(!figure.iter().any(|l| is_arm(l) || is_face(l)));
        assert_eq!(find(&figure, SIT).anchor, [48., 116.]);
        let seat = figure.last().unwrap();
        assert_eq!((seat.asset, seat.anchor), ("item1604.rttex", [32., 96.]));
        assert!(!flips(&player, seat) && flips(&player, &figure[0]));
        assert!(layers(&player, &db, [0.; 2], true, 0, &Body::default()).is_empty());
    }

    #[test]
    fn the_burrito_sways_its_rider() {
        assert_eq!([0, 100, 200, 300, 400, 500, 600].map(sway), [0, 1, 2, 3, 2, 1, 0]);
        let (world, db, mut player) = scene(BURRITO);
        settle(&mut player, &world, &db);
        player.pose.state = AnimationState::Idle;
        let figure = layers(&player, &db, [0.; 2], false, 300, &Body::default());
        // 32 + 20 - 9 + 2.
        assert_eq!(find(&figure, HORSE_PANTS).anchor, [45., 119.]);
    }

    #[test]
    fn a_sleeper_in_bed_is_a_head_under_a_blanket() {
        let (world, db, mut player) = scene(0x4e8);
        player.clothing[1] = 10;
        player.clothing[7] = 14;
        update(&mut player, &world, &db, 0.1);
        assert!(!sleeping_on_bed(&player));
        assert_eq!(pose(&player), Pose::Ordinary);
        player.pose.state = AnimationState::Emote(Emote::Sleep);
        player.pose.lift = 1.;
        let figure = drawn(&player, &db);
        assert!(!figure.iter().any(|l| is_arm(l) || l.asset == "item10.rttex"));
        find(&figure, "item14.rttex");
        let heads: Vec<_> = figure.iter().filter(|l| l.asset == SEVERED_HEAD).map(|l| (l.cell, l.anchor)).collect();
        // 96 + 28 + 1 + 2 - 16, then the blanket at 96 + 10.
        assert_eq!(heads, [([0, 0], [44., 111.]), ([2, 0], [32., 106.])]);
    }

    #[test]
    fn an_operating_table_is_a_bed_outside_surgery() {
        let (mut world, db, mut player) = scene(OPERATING_TABLE);
        let mut body = vec![0xa1, 0x6c];
        body.extend(b"currentState");
        body.push(0);
        world.tiles[25].component = Some(body.clone());
        update(&mut player, &world, &db, 0.);
        assert!(player.extra.seat.bed);
        *body.last_mut().unwrap() = 1;
        world.tiles[25].component = Some(body);
        update(&mut player, &world, &db, 0.);
        assert!(!player.extra.seat.bed);
    }

    #[test]
    fn whole_body_outfits_replace_the_figure() {
        let (_, db, mut player) = scene(0);
        player.facing_left = false;
        player.clothing[1] = ROBOT_SHIRT;
        let figure = drawn(&player, &db);
        assert_eq!(figure.iter().filter(|l| l.asset == ROBOT_PARTS).count(), 6);
        assert!(!figure.iter().any(|l| l.asset == "game/player_head.rttex" || is_arm(l)));
        // The feet are at 48, 128.
        assert_eq!(find(&figure, SEVERED_HEAD).anchor, [59., 86.]);
        // A transformed avatar ignores the suit, the pineapple beats it.
        player.state[0] = 0x10000;
        assert_eq!(pose(&player), Pose::Ordinary);
        player.state[0] = 3 << 21;
        let figure = drawn(&player, &db);
        assert_eq!(find(&figure, "game/pbod.rttex").anchor, [48., 128.]);
        assert_eq!(find(&figure, SEVERED_HEAD).anchor, [50., 111.]);
    }

    #[test]
    fn the_kangaroo_carries_a_head_and_hops() {
        let (_, db, mut player) = scene(0);
        player.facing_left = false;
        player.clothing[2] = KANGAROO_PANTS;
        let figure = drawn(&player, &db);
        assert_eq!((figure[0].asset, figure[0].cell, figure[0].size), (KANGAROO, [0, 9], [64, 64]));
        assert_eq!(figure.last().unwrap().cell, [0, 8]);
        assert_eq!(find(&figure, SEVERED_HEAD).anchor, [58., 117.]);
        player.grounded = false;
        player.velocity[1] = 5.;
        assert_eq!(kangaroo_frame(&player, 0), (13, [10., -6.]));
        // Sitting shows the ordinary sitting figure.
        player.extra.seat = Seat { sitting: true, item: 0x6a, ..Seat::default() };
        assert_eq!(pose(&player), Pose::Chair);
    }
}
