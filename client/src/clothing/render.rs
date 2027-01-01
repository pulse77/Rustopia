//! Worn items whose look comes from a `GameData/ItemRenderers` file (5.63
//! `ItemConfigRenderObject`). `item_renderer.rs` reads and plays the files; here one `Play`
//! per worn item is updated from the avatar, and `figure_layers` asks for the results.
//!
//! In 5.43 an item with a file never gets its ordinary sprite: a part is drawn by the file's
//! list or not at all, except for pants, for the front half of a back item and where the list
//! says `preApplyGenericRender` (`RenderHat`, `RenderShirt` and the others in
//! ItemConfigRenderObject). `RenderHandItem` was read in 5.63 (14021f270); the other parts
//! were only matched by name there (docs/evidence/5.43-names).
use crate::{
    avatar::Player,
    avatar_animation::AnimationState,
    clothing::punch_types::of_slot,
    emotes::{Emote, Rand},
    item_particles::{Context, Runner},
    item_renderer::{self, Changes, Copied, Emission, Input, Layer, Output, Pen, Place, Play},
    items::ItemDatabase,
    particle_v2::Outbox,
};

/// The avatar's slots.
pub const HAT: usize = 0;
pub const SHIRT: usize = 1;
pub const PANTS: usize = 2;
pub const SHOES: usize = 3;
pub const FACE: usize = 4;
pub const HAND: usize = 5;
pub const BACK: usize = 6;
pub const HAIR: usize = 7;
pub const CHEST: usize = 8;

/// The lists that draw, in the order of 5.63 `AvatarRenderer::Render` (5.43 140a71f70).
const LISTS: [&str; 19] = [
    "RenderAura",
    "RenderBehind",
    "RenderBackpack",
    "RenderBackHat",
    "RenderBackHair",
    "RenderChestBackItem",
    "RenderBackArm",
    "RenderBackHandItem",
    "RenderFaceItem",
    "RenderShoes",
    "RenderPants",
    "RenderShirt",
    "RenderFrontpack",
    "RenderChestItem",
    "RenderHair",
    "RenderHat",
    "RenderFrontArm",
    "RenderHandItem",
    "RenderInFront",
];
/// The slot whose ordinary sprite a list replaces.
fn slot_of(list: &str) -> Option<usize> {
    Some(match list {
        "RenderHat" => HAT,
        "RenderShirt" => SHIRT,
        "RenderPants" => PANTS,
        "RenderShoes" => SHOES,
        "RenderFaceItem" => FACE,
        "RenderHandItem" => HAND,
        "RenderBackpack" => BACK,
        "RenderHair" => HAIR,
        "RenderChestItem" => CHEST,
        _ => return None,
    })
}

/// Saturation, brightness and contrast that change nothing.
const PLAIN: [f32; 3] = [1., 1., 0.];

/// What the avatar itself does not know.
#[derive(Clone, Copy, Debug, Default)]
pub struct Scene {
    /// Game clock and seconds since the last update.
    pub ms: u64,
    pub dt: f32,
    /// Extra render mods, such as `item_renderer::MANNEQUIN`.
    pub mods: u16,
    pub dark_tile: bool,
    pub jump_key: bool,
    /// Centre of the tile the avatar respawns on.
    pub respawn: [f32; 2],
    pub respawned: bool,
    /// The block, or else the background, on the tile the avatar punches.
    pub aimed: u16,
}

/// What one list drew.
#[derive(Clone, Debug)]
struct Part {
    slot: usize,
    list: &'static str,
    layers: Vec<Layer>,
    shadow: Vec<Layer>,
    /// How far the list moved its pen.
    moved: [f32; 2],
}
#[derive(Clone, Debug)]
struct Worn {
    slot: usize,
    id: u16,
    /// Face and chest items of two visual effects sit 16 px higher, as without a file.
    raised: bool,
    /// The type its punch has, and whether it only shows while the item is transformed.
    kind: u8,
    transforms: bool,
    /// When its punch last made its sound.
    spoke: u64,
    play: Play,
    runner: Runner,
    /// Its particles are hidden with their wearer.
    hidden: bool,
    /// When it last left a copy of its wearer behind.
    trailed: u64,
}
/// What an item with a file brings along.
struct Kit {
    renderer: &'static item_renderer::Renderer,
    high: bool,
    /// The body part it is made for.
    part: usize,
    transforms: bool,
}
impl Worn {
    /// `input` as this item sees it: only the item the punch belongs to punches.
    fn input(&self, input: &Input, kind: u8, transform: u16, double_jump: bool) -> Input {
        let own = self.kind == kind;
        // `GetAction` alone also lets a file with this option see the punches of others.
        let sees = own
            || self.play.always("IgnorePunchTypeCheck")
                && (kind == 0 || !self.play.always("IgnorePunchTypeCheckForNormalPunchOnly"));
        Input {
            action: self.play.action(input.action, sees, input, double_jump),
            struck: input.struck && own,
            other_punch: !own,
            item_transformed: transform == self.id || input.mods & item_renderer::MANNEQUIN != 0,
            ..input.clone()
        }
    }
}
/// A larger copy behind the wearer: its size, colour, and saturation, brightness and contrast.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Outline {
    pub scale: f32,
    pub colour: [u8; 4],
    pub tone: [f32; 3],
}
/// PE_SPIRIT_WING_GUY (395): a copy of the wearer that stays behind and fades (5.63 `140842795`,
/// `14085c2c4` and `1408543f1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ghost {
    /// Where the wearer's feet were, moved as their shadow is.
    pub feet: [f32; 2],
    colour: [u8; 4],
    /// Seconds left, which is also how bright it is.
    level: f32,
}
impl Ghost {
    pub fn colour(&self) -> [u8; 4] {
        let [r, g, b, _] = self.colour;
        [r, g, b, ((self.level + 0.2) * 255.).min(255.) as u8]
    }
}
/// The files of one avatar's clothes.
#[derive(Clone, Debug, Default)]
pub struct Wardrobe {
    worn: Vec<Worn>,
    parts: Vec<Part>,
    /// Where the avatar stood when the parts were drawn.
    origin: [f32; 2],
    /// Its action, with what a file replaced it by.
    action: u8,
    replaced: Option<u8>,
    changes: Changes,
    /// What the files' particle systems ask of the newer effects system.
    effects: Outbox,
    /// Seed colours that go with the tile hit.
    tile: Option<[[f32; 3]; 2]>,
    /// How far the punch under way was at the last update.
    punch: Option<f32>,
    /// The player's punch type and item transform at the last update.
    kind: u8,
    transform: u16,
    /// What the last damaged tile keeps of a file's stamp.
    pub stamp: Option<&'static item_renderer::TileStamp>,
    double_jump: bool,
    legacy: Vec<(i32, [f32; 2])>,
    /// Music the worn items play now.
    tunes: Vec<&'static item_renderer::Tune>,
    outlines: Vec<Outline>,
    /// The colours the outlines leave their wearer with.
    tone: [f32; 3],
    ghosts: Vec<Ghost>,
    seen: [u16; 10],
    /// The variables text each worn file already has.
    known: std::collections::HashMap<u16, String>,
    dead: bool,
    rand: Rand,
}

/// The avatar's `eAvatarAction`.
pub fn action(player: &Player) -> u8 {
    let by_name = item_renderer::action;
    if player.dead {
        return by_name("DIE");
    }
    if let Some(hand) = &player.pose.interaction {
        return by_name(if hand.build { "BUILD" } else { "PUNCH" });
    }
    if player.extra.seat.sitting {
        return by_name(if player.extra.seat.bed { "SLEEP" } else { "SITTING" });
    }
    match player.pose.state {
        AnimationState::Idle => 0,
        AnimationState::Walk => by_name("WALK"),
        AnimationState::Air if player.pose.body_frame == 1 => by_name("JUMP"),
        AnimationState::Air => by_name("FALL"),
        AnimationState::Dead => by_name("DIE"),
        AnimationState::Swim => by_name("SWIM"),
        AnimationState::Emote(emote) => match emote {
            Emote::Wave => by_name("WAVE"),
            Emote::Dance => by_name("DANCE"),
            Emote::Sleep => by_name("SLEEP"),
            Emote::Yes => by_name("NOD"),
            Emote::No => by_name("SHAKEHEAD"),
            Emote::Cheer => by_name("CHEER"),
            Emote::Shower => by_name("SHOWER"),
            Emote::Facepalm => by_name("FACEPALM"),
            Emote::Omg => by_name("OMG"),
            Emote::Shrug => by_name("SHRUG"),
            Emote::RollEyes => by_name("ROLLEYES"),
            Emote::Furious => by_name("FURIOUS"),
            Emote::Fold => by_name("FOLDARMS"),
            Emote::Dab => by_name("DANCE_DAB"),
            // The others hold their action's number.
            other => other as u8 & 0x7f,
        },
    }
}

/// The sheets an item's file needs, for the texture loader.
pub fn sheets(db: &ItemDatabase, id: u16) -> Vec<&'static str> {
    let Some(renderer) = renderer(db, id) else { return Vec::new() };
    let mut files: Vec<_> = renderer.files().collect();
    files.sort_unstable();
    files.dedup();
    files
}
fn renderer(db: &ItemDatabase, id: u16) -> Option<&'static item_renderer::Renderer> {
    let item = db.records.get(usize::from(id)).filter(|i| id != 0 && !i.item_renderer.is_empty())?;
    item_renderer::installed(&item.item_renderer)
}

fn hand_root(feet: [f32; 2], side: f32, front: bool) -> [f32; 2] {
    // The same shoulders as `figure_layers`.
    [feet[0] + if front { -7. * side } else { 8. * side }, feet[1] - 14.]
}
fn turned([x, y]: [f32; 2], degrees: f32) -> [f32; 2] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [cos * x - sin * y, sin * x + cos * y]
}

impl Wardrobe {
    /// Nothing worn has a file: every question below has its ordinary answer.
    pub fn is_empty(&self) -> bool {
        self.worn.is_empty()
    }
    fn dress(&mut self, looks: [u16; 10], find: impl Fn(u16) -> Option<Kit>) -> Vec<usize> {
        if self.seen == looks {
            return Vec::new();
        }
        self.seen = looks;
        for w in self.worn.iter_mut().filter(|w| looks[w.slot] != w.id) {
            w.runner.stop(owner(w.slot, w.id), &mut self.effects);
        }
        self.worn.retain(|w| looks[w.slot] == w.id);
        let mut added = Vec::new();
        for (slot, id) in looks.into_iter().enumerate() {
            if id == 0 || self.worn.iter().any(|w| w.slot == slot) {
                continue;
            }
            if let Some(Kit { renderer, high, part, transforms }) = find(id) {
                let raised = high && matches!(slot, FACE | CHEST);
                // The type goes with the item, also when it is worn as an aura.
                let kind = of_slot(if slot < 9 { slot } else { part });
                self.known.remove(&id);
                let (play, runner) = (Play::new(renderer), Runner::default());
                self.worn.push(Worn { slot, id, raised, kind, transforms, spoke: 0, play, runner, hidden: false, trailed: 0 });
                added.push(slot);
            }
        }
        self.worn.sort_by_key(|w| w.slot);
        added
    }
    fn input(&self, player: &Player, db: &ItemDatabase, scene: &Scene) -> Input {
        let center = (player.position[0] + player.size[0] * 0.5).floor();
        let bottom = (player.position[1] + player.size[1]).floor() + player.pose.lift;
        let feet = [center, bottom];
        let side = if player.facing_left { -1. } else { 1. };
        let looks = player.looks();
        let tints = crate::avatar_render::tints(player);
        let seat = &player.extra.seat;
        let seeds = looks.map(|id| {
            let seed = db.records.get(usize::from(id) + 1);
            seed.map_or([[255; 4]; 2], |s| [s.seed_color, s.seed_overlay_color].map(crate::avatar_render::color))
        });
        Input {
            ms: scene.ms,
            dt: scene.dt,
            feet,
            center: feet,
            shoulder: hand_root(feet, side, true),
            action: self.replaced.unwrap_or_else(|| action(player)),
            punch: player.pose.interaction.as_ref().filter(|a| !a.build).map(|a| a.target),
            hand_open: player.pose.hand_open,
            speed: player.velocity,
            grounded: player.grounded,
            wet: player.pose.medium.wet,
            owner_left: player.facing_left,
            leash: player.extra.leash_pet != 0,
            battling: player.extra.pet_battle,
            surfing: player.surfing(),
            invisible: player.invisible,
            zombie: player.state[0] & 0x10000 != 0,
            fighter: crate::body_effects::fighter(player),
            // `AvatarRenderData::IsTransformed`: a file's or a class's item has changed the avatar.
            transformed: player.extra.item_transform != 0 || player.body.may_2019 & super::item_hits::FORMS != 0,
            sitting: seat.sitting.then_some(seat.item),
            in_bed: seat.sitting && seat.bed,
            dark_tile: scene.dark_tile,
            jump_key: scene.jump_key,
            mods: scene.mods,
            worn: looks,
            seeds,
            skin: crate::avatar_render::color(tints.skin),
            pants_skin: crate::avatar_render::color(tints.other),
            arms: player.pose.angles,
            bob: player.pose.bob,
            respawn: scene.respawn,
            gates: crate::clothing::custom::gates(player),
            ..Input::default()
        }
    }
    /// One frame, after the pose and the hand are up to date.
    pub fn update(&mut self, player: &Player, db: &ItemDatabase, scene: &Scene) {
        // The tenth slot holds an aura.
        let mut looks = [0; 10];
        looks[..9].copy_from_slice(&player.looks());
        looks[9] = player.custom.other;
        let added = self.dress(looks, |id| {
            let item = db.records.get(usize::from(id))?;
            Some(Kit {
                renderer: renderer(db, id)?,
                high: matches!(item.visual_effect, 23 | 24),
                part: usize::from(item.clothing_type),
                transforms: item.modern_fields().is_transform,
            })
        });
        self.transform = player.extra.item_transform;
        self.kind = crate::weapon_punch::type_with(player, self);
        self.double_jump = player.double_jumps();
        if self.worn.is_empty() {
            self.parts.clear();
            self.changes = Changes::default();
            self.replaced = None;
            self.outlines.clear();
            self.ghosts.clear();
            self.tunes.clear();
            self.tone = PLAIN;
            return;
        }
        let elapsed = player.pose.interaction.as_ref().filter(|a| !a.build).map(|a| a.elapsed);
        let before = std::mem::replace(&mut self.punch, elapsed);
        let struck = elapsed.is_some_and(|now| before.is_none_or(|before| now < before));
        self.tile = tile_colours(db, scene.aimed);
        let input = Input { struck, ..self.input(player, db, scene) };
        let tint = crate::avatar_render::color(crate::avatar_render::tints(player).other);
        self.advance(input, tint, player.pose.head, &added, scene.respawned);
    }
    fn advance(&mut self, mut input: Input, tint: [u8; 4], head: [f32; 2], added: &[usize], respawned: bool) {
        self.origin = input.feet;
        self.action = input.action;
        self.parts.clear();
        let died = input.action == item_renderer::action("DIE");
        let killed = died && !std::mem::replace(&mut self.dead, died);
        let tags: Vec<String> = self
            .worn
            .iter()
            .filter_map(|w| w.play.option(input.action, "OnEquipTag"))
            .flat_map(|t| t.split('|'))
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
            .collect();
        let mut worn = std::mem::take(&mut self.worn);
        let mut rand = std::mem::take(&mut self.rand);
        let mut out = Output::default();
        let mut wishes: Vec<Vec<Emission>> = Vec::with_capacity(worn.len());
        let mut around = Output::default();
        self.ghosts.iter_mut().for_each(|g| g.level -= input.dt);
        self.ghosts.retain(|g| g.level > 0.);
        for w in &mut worn {
            w.play.tags.clone_from(&tags);
            let own = w.input(&input, self.kind, self.transform, self.double_jump);
            w.runner.before(&mut w.play, own.struck);
            let step = w.play.step(&own, &mut rand);
            out.emissions = step.emissions;
            out.legacy.extend(step.legacy);
            out.tunes.extend(step.tunes);
            out.changes.merge(step.changes);
            let mut lists = Vec::new();
            if added.contains(&w.slot) {
                lists.extend(["OnItemEquipped", "OnEnteredToWorld"]);
            }
            if killed {
                lists.extend(["OnKilled", "OnDeath"]);
            }
            if respawned {
                lists.push("OnRespawned");
            }
            let seat = input.sitting.is_some();
            let hidden = hides(&w.play, &input)
                || seat && !input.in_bed && input.sitting == Some(1604) && w.play.allows(input.action, "HideParticlesOnTheaterSeat")
                || input.in_bed && w.play.allows(input.action, "HideParticlesOnSleepingInBed");
            let hidden = hidden || input.invisible;
            if !hidden {
                lists.push("AddClothingParticles");
            }
            let before = std::mem::replace(&mut w.hidden, hidden);
            if hidden && !before {
                // The original leaves the list out. What it had started must not stay behind.
                w.runner.stop(owner(w.slot, w.id), &mut self.effects);
            }
            for list in lists {
                w.play.play_list(list, Pen::new(&own, own.center, 0., false), &own, &mut rand, &mut out);
            }
            for one in out.copies.drain(..) {
                if let Copied::Trail { colour, every } = one
                    && input.ms.saturating_sub(w.trailed) > every
                {
                    w.trailed = input.ms;
                    let feet = [input.feet[0] - 4., input.feet[1] + 4.];
                    self.ghosts.push(Ghost { feet, colour, level: f32::from(colour[3]) / 255. });
                }
            }
            w.play.play_list("OnDrawCustomOutline", Pen::new(&own, own.center, 0., false), &own, &mut rand, &mut around);
            wishes.push(std::mem::take(&mut out.emissions));
        }
        // The lists that draw see the arms where `Update` and the punch lists put them.
        for (arm, changed) in input.arms.iter_mut().zip(out.changes.arms) {
            *arm = changed.unwrap_or(*arm);
        }
        let offset = body_offset(&worn, input.action);
        for list in LISTS {
            for (w, wishes) in worn.iter_mut().zip(&mut wishes) {
                if slot_of(list).is_some_and(|slot| slot != w.slot) || input.invisible {
                    continue;
                }
                if !w.play.renderer.has(list) {
                    continue;
                }
                let own = w.input(&input, self.kind, self.transform, self.double_jump);
                let part = part(w, list, &own, offset, tint, head, &mut rand, &mut out);
                self.parts.push(part);
                wishes.append(&mut out.emissions);
            }
        }
        for (w, wishes) in worn.iter_mut().zip(&wishes).filter(|_| !input.invisible) {
            let context = context(w, &input, offset, self.tile);
            w.runner.after(&w.play, wishes, &context, owner(w.slot, w.id), &mut rand, &mut self.effects);
        }
        self.outlines = around.copies.into_iter().filter_map(|one| match one {
            Copied::Outline { scale, colour, tone } => Some(Outline { scale, colour, tone }),
            _ => None,
        }).collect();
        self.tone = [0, 1, 2].map(|i| around.changes.colours[i].unwrap_or(PLAIN[i]));
        self.worn = worn;
        self.rand = rand;
        self.replaced = out.changes.action.flatten();
        self.changes = out.changes;
        self.tunes = out.tunes;
        self.legacy.extend(out.legacy);
    }

    /// The files of the slots `clothing` still wears, for a pose that draws parts of an avatar.
    pub fn only(&self, clothing: &[u16; 9]) -> Self {
        let mut some = self.clone();
        some.worn.retain(|w| clothing.get(w.slot).is_none_or(|&id| id != 0));
        some.parts.retain(|p| clothing.get(p.slot).is_none_or(|&id| id != 0));
        some
    }

    // Questions of `figure_layers`.

    /// Whether the ordinary sprite of this slot is left out. Its list's layers come instead.
    pub fn replaces(&self, slot: usize) -> bool {
        let Some(w) = self.worn.iter().find(|w| w.slot == slot) else { return false };
        let list = LISTS.into_iter().find(|l| slot_of(l) == Some(slot)).unwrap_or_default();
        slot != PANTS && !w.play.renderer.keeps_generic(list)
    }
    /// A mannequin holds the ordinary sprite unless the file says otherwise.
    pub fn plain_in_hand(&self, mannequin: bool) -> bool {
        let hand = self.worn.iter().find(|w| w.slot == HAND);
        hand.is_none_or(|w| mannequin && w.play.allows(self.action, "DefaultRenderMannequinHandItem"))
            || !self.replaces(HAND)
    }
    /// What a list drew for an avatar whose bottom centre is at `feet`, its shadow's offset
    /// included. The tints are already right; a shadow is black.
    pub fn layers(&self, list: &str, shadow: bool, feet: [f32; 2]) -> Vec<Layer> {
        let by = [feet[0] - self.origin[0], feet[1] - self.origin[1]];
        let parts = self.parts.iter().filter(|p| p.list == list);
        let all = parts.flat_map(|p| if shadow { &p.shadow } else { &p.layers });
        all.map(|l| if l.fixed { *l } else { l.moved(by) }).collect()
    }
    /// How far the files move an arm and what it holds.
    pub fn moved(&self, front: bool) -> [f32; 2] {
        let list = if front { "RenderFrontArm" } else { "RenderBackArm" };
        let parts = self.parts.iter().filter(|p| p.list == list);
        parts.fold([0.; 2], |sum, p| [sum[0] + p.moved[0], sum[1] + p.moved[1]])
    }
    /// The copies behind the avatar, and the colours it has itself after them.
    pub fn outlines(&self) -> (&[Outline], [f32; 3]) {
        (&self.outlines, if self.outlines.is_empty() { PLAIN } else { self.tone })
    }
    /// The copies it left behind.
    pub fn ghosts(&self) -> &[Ghost] {
        &self.ghosts
    }
    /// Without the pictures of the wearer, for such a picture itself.
    pub fn without_portrait(&self) -> Self {
        let mut some = self.clone();
        some.parts.iter_mut().for_each(|p| p.layers.retain(|l| l.file != item_renderer::PORTRAIT));
        some
    }
    /// Back and front arm, degrees as the pose has them.
    pub fn arms(&self, pose: [f32; 2]) -> [f32; 2] {
        [0, 1].map(|i| self.changes.arms[i].unwrap_or(pose[i]))
    }
    /// Right and left foot.
    pub fn feet(&self, pose: [f32; 2]) -> [f32; 2] {
        self.changes.feet.map_or(pose, |f| [f[0], f[1]])
    }
    /// Everything `AvatarTransform` asked for in the last update.
    pub fn changes(&self) -> &Changes {
        &self.changes
    }
    /// How far down everything but the feet and ordinary shoes moves.
    pub fn offset(&self) -> f32 {
        body_offset(&self.worn, self.action)
    }
    /// Whether any worn file turns this option on.
    pub fn any(&self, option: &str) -> bool {
        self.worn.iter().any(|w| w.play.allows(self.action, option))
    }
    /// Whether the file worn in this slot is for something that floats.
    pub fn surfboard(&self, slot: usize, id: u16) -> bool {
        self.worn.iter().any(|w| (w.slot, w.id) == (slot, id) && w.play.allows(self.action, "IsSurfboard"))
    }
    /// The first worn file's text for this option.
    pub fn text(&self, name: &str) -> Option<&'static str> {
        self.worn.iter().find_map(|w| w.play.option(self.action, name))
    }
    /// The punch type after the item it belongs to has had its say (5.43
    /// `ItemConfigRenderObject::changePunchType` 1408c40a0): a sitting player, or one whose item
    /// is not transformed, gets the fist back.
    pub fn punch_type(&self, kind: u8, sitting: bool) -> u8 {
        let Some(w) = self.worn.iter().find(|w| w.kind == kind) else { return kind };
        let rests = if w.transforms { self.transform != w.id } else { sitting };
        if rests && w.play.allows(self.action, "AllowChangePunchType") { 0 } else { kind }
    }
    /// Whether a file moves the arms in a punch of this type instead of the ordinary fist.
    pub fn poses(&self, kind: u8) -> bool {
        self.worn.iter().any(|w| w.kind == kind && !w.play.always("IgnorePunchTypeCheck"))
    }
    /// Whether every worn file leaves this option on.
    pub fn every(&self, option: &str) -> bool {
        self.worn.iter().all(|w| w.play.allows(self.action, option))
    }
    /// The body's legs and pants under shoes that replace them.
    pub fn hides_legs(&self) -> bool {
        self.any("ShoesHidesBodyLegs")
    }
    pub fn hides_pants(&self) -> bool {
        !self.every("IsToRenderPants")
    }
    /// `UserNameOffset`: how much higher the name stands.
    pub fn name_offset(&self) -> f32 {
        self.worn.iter().map(|w| w.play.amount(self.action, "UserNameOffset")).fold(0., f32::max)
    }
    /// The sounds of a punch that begins now (5.43 `ItemConfigRenderObject::OnPunchStart`
    /// 14087c9d0): the slots whose items speak, and whether the ordinary sound stays. `None`
    /// when no file owns this punch.
    pub fn punch_sound(&mut self, kind: u8, db: &ItemDatabase, now_ms: u64) -> Option<(Vec<usize>, bool)> {
        let (mut speakers, mut ordinary) = (Vec::new(), None);
        for w in self.worn.iter_mut().filter(|w| w.kind == kind) {
            ordinary = Some(w.play.always("PlayDefaultPunchAudio"));
            let Some(slot) = w.play.default_text("PunchSoundOverride").and_then(item_renderer::slot) else { continue };
            let item = db.records.get(usize::from(w.id)).filter(|i| !i.extra_file.is_empty());
            if item.is_some_and(|i| now_ms.saturating_sub(w.spoke) > u64::from(i.audio_volume)) {
                w.spoke = now_ms;
                speakers.push(slot);
            }
        }
        Some((speakers, ordinary?))
    }
    /// What replaces the swing of a fist, from any worn file (`GetDefaultPunchSound`).
    pub fn swing_sound(&self) -> Option<&'static str> {
        self.worn.iter().rev().find_map(|w| w.play.default_text("DefaultPunchSound"))
    }

    // Particles and events.

    /// What the files' particle systems ask for since the last call.
    pub fn take_effects(&mut self) -> Outbox {
        std::mem::take(&mut self.effects)
    }
    /// `ParticleSystem` types to add, with their places in the world.
    pub fn take_particles(&mut self) -> Vec<(i32, [f32; 2])> {
        std::mem::take(&mut self.legacy)
    }
    pub fn tunes(&self) -> &[&'static item_renderer::Tune] {
        &self.tunes
    }
    /// The avatar's punch damaged or destroyed the tile with this centre (`OnDamagedTile`,
    /// `OnDestroyedTile`). Call after `update`. Returns whether the ordinary effect stays.
    pub fn hit_tile(&mut self, player: &Player, db: &ItemDatabase, scene: &Scene, tile: [f32; 2], destroyed: bool) -> bool {
        let (list, option) = if destroyed {
            ("OnDestroyedTile", "IgnoreDefaultDestroyedTileEffect")
        } else {
            ("OnDamagedTile", "IgnoreDefaultDamagedTileEffect")
        };
        if self.worn.is_empty() {
            return true;
        }
        let mut input = self.input(player, db, scene);
        input.punch = Some(tile);
        let colours = tile_colours(db, scene.aimed);
        let mut out = Output::default();
        let kind = crate::weapon_punch::type_with(player, self);
        let mut ordinary = true;
        self.stamp = None;
        for w in &mut self.worn {
            // 5.63 1403bd132 and 1403bf953: only the item that punches, or with a bare fist the
            // ones that say so.
            if w.kind != kind && !(kind == 0 && w.play.always("IgnorePunchTypeDamagedTileCheck")) {
                continue;
            }
            let input = w.input(&input, kind, self.transform, self.double_jump);
            // 5.63 1401fbfea.
            if !destroyed && !input.invisible && (!w.transforms || self.transform == w.id) {
                self.stamp = w.play.renderer.stamp.as_ref().or(self.stamp);
            }
            w.runner.before(&mut w.play, false);
            w.play.play_list(list, Pen::new(&input, tile, 0., false), &input, &mut self.rand, &mut out);
            if !input.invisible {
                let context = context(w, &input, 0., colours);
                let wishes = std::mem::take(&mut out.emissions);
                w.runner.after(&w.play, &wishes, &context, owner(w.slot, w.id), &mut self.rand, &mut self.effects);
            }
            if w.play.allows(self.action, option) {
                ordinary = false;
                break;
            }
        }
        self.legacy.extend(out.legacy);
        ordinary
    }
    /// `OnItemVariablesHasChanged`: `type/name/value` for each variable (5.43 14087e570).
    /// Cheap to call every frame: a text a worn file already has does nothing.
    pub fn set_variables(&mut self, id: u16, text: &str) {
        if !self.worn.iter().any(|w| w.id == id) || self.known.get(&id).is_some_and(|known| known == text) {
            return;
        }
        self.known.insert(id, text.to_owned());
        for w in self.worn.iter_mut().filter(|w| w.id == id) {
            for part in text.split('|') {
                let mut fields = part.splitn(3, '/');
                if let (Some(_), Some(name), Some(value)) = (fields.next(), fields.next(), fields.next()) {
                    w.play.set_text(name, value);
                }
            }
        }
    }
}

/// Tells the files of one avatar apart: the same item can be worn in a slot and as an aura.
fn owner(slot: usize, id: u16) -> u16 {
    if slot == 9 { id | 1 << 15 } else { id }
}
/// Base and overlay seed colour of the item after `id`, which is its seed.
fn tile_colours(db: &ItemDatabase, id: u16) -> Option<[[f32; 3]; 2]> {
    let seed = db.records.get(usize::from(id) + 1).filter(|_| id != 0)?;
    Some([seed.seed_color, seed.seed_overlay_color].map(|c| {
        let [r, g, b, _] = crate::avatar_render::color(c);
        [r, g, b].map(|v| f32::from(v) / 255.)
    }))
}
/// 5.43 `ItemConfigRenderObject::AddClothingParticles` 14085d020 with
/// `AvatarRenderData::ShouldHideClothingParticles` 140a50230.
fn hides(play: &Play, input: &Input) -> bool {
    const STEALTH_SHIRT: u16 = 0x2740;
    let dead = input.action == item_renderer::action("DIE");
    let changed = input.zombie || input.fighter || input.transformed;
    let hide = dead || input.in_bed || changed || input.worn[SHIRT] == STEALTH_SHIRT;
    hide && !(dead && play.allows(input.action, "HasDeathParticles"))
        && (input.zombie || play.allows(input.action, "HideParticlesOnTransform"))
}
/// What every particle system of a worn file sees this frame.
fn context(w: &Worn, input: &Input, offset: f32, tile: Option<[[f32; 3]; 2]>) -> Context {
    let body = [input.feet[0], input.feet[1] + offset];
    Context {
        own: input.feet,
        hand: grip(body, input, w.play.renderer.place("RenderHandItem"), true),
        hand_active: input.hand_open,
        speed: input.speed,
        tile,
        ms: input.ms,
        ..Context::default()
    }
}
/// Where a hand holds something and the arm's angle: the grip lies along the arm (5.63
/// `RenderHandItem` 14021f270).
fn grip(body: [f32; 2], input: &Input, place: Place, front: bool) -> ([f32; 2], f32) {
    let side = if input.owner_left { -1. } else { 1. };
    let arm = side * input.arms[usize::from(front)];
    let root = hand_root(body, side, front);
    let grip = match place {
        Place::Offset(grip) => grip,
        _ if front => [1.23, 7.3],
        _ => [-4., 5.],
    };
    let along = turned([side * grip[0], grip[1]], arm);
    ([root[0] + along[0], root[1] + along[1]], arm)
}
/// `ClothingOffsetFromShoes` of the shoes and `AdditionalClothingOffset` of the others.
fn body_offset(worn: &[Worn], action: u8) -> f32 {
    let name = |slot| if slot == SHOES { "ClothingOffsetFromShoes" } else { "AdditionalClothingOffset" };
    worn.iter().map(|w| w.play.amount(action, name(w.slot))).sum()
}

#[allow(clippy::too_many_arguments)]
fn part(
    w: &mut Worn,
    list: &'static str,
    input: &Input,
    offset: f32,
    tint: [u8; 4],
    head: [f32; 2],
    rand: &mut Rand,
    out: &mut Output,
) -> Part {
    let side = if input.owner_left { -1. } else { 1. };
    let place = w.play.renderer.place(list);
    let body = [input.feet[0], input.feet[1] + offset];
    let hand = matches!(list, "RenderHandItem" | "RenderBackHandItem");
    let front = list == "RenderHandItem";
    let mut start = match list {
        // Render hands these the avatar's height less 24 (5.63 140402a0f). Shoes start at the
        // raised height as well; only ordinary shoes stay on the ground (5.43 RenderShoes).
        "RenderBehind" => [body[0], body[1] - 24.],
        // `RenderHat` lifts hats 8070, 8072 and 8074.
        "RenderHat" if w.id.wrapping_sub(0x1f86) & !6 == 0 && w.id != 0x1f8c => [body[0], body[1] - 16.],
        "RenderFaceItem" => [body[0] + head[0], body[1] + head[1]],
        _ => body,
    };
    if w.raised && matches!(list, "RenderFaceItem" | "RenderChestItem") {
        start[1] -= 16.;
    }
    let mut angle = 0.;
    if hand {
        (start, angle) = grip(body, input, place, front);
    }
    let world = place == Place::World;
    match place {
        Place::Center | Place::Ground => start = input.center,
        Place::Shoulder => start = [body[0] + 8. * side, body[1] - 14.],
        Place::World => (start, angle) = ([0.; 2], 0.),
        Place::Offset([x, y]) if !hand => start = [start[0] + x, start[1] + y],
        Place::Offset(_) | Place::Part => {}
    }
    if front {
        w.play.hold(start);
    }
    let mut pen = Pen::new(input, start, angle, world);
    // The shadow is a rehearsal: only its sprites count. `RenderBehind` has none.
    let mut shadow = Output::default();
    if list != "RenderBehind" {
        let mut dark = input.clone();
        dark.mods |= item_renderer::PLAYER_SHADOW;
        pen.tint = [0, 0, 0, 255];
        w.play.clone().play_list(list, pen, &dark, &mut rand.clone(), &mut shadow);
    }
    pen.tint = tint;
    let drawn = out.layers.len();
    let end = w.play.play_list(list, pen, input, rand, out).unwrap_or(pen);
    Part {
        slot: w.slot,
        list,
        layers: out.layers.split_off(drawn),
        shadow: shadow.layers,
        moved: if world { [0.; 2] } else { [end.at[0] - body[0], end.at[1] - body[1]] },
    }
}

#[cfg(test)]
#[path = "render_tests.rs"]
mod tests;
