// SPDX-License-Identifier: MIT
//! Blocks whose effects are described by the installed game's `GameData/TileRenderers` XML files:
//! which particle system of a file runs for a tile, and where. `item_particles` reads the files
//! and turns a system into a recipe.
//!
//! Evidence. The files are 5.63's own. How a tile runs them is 5.43 only, unverified in 5.63:
//! `TileRenderObject::Render` 14100f9c0 (at the middle of the tile, `tileColour` is the colour that
//! it is drawn in), `OnTileTriggered` 14100f5d0, `PartyProjectorData` 140c238d0 and
//! `ParticleBounceWithinBounds` 140feb8f0. The state machines of the files are written out here.
use crate::{
    avatar::Player,
    emotes::Rand,
    item_particles::{Context, Systems},
    item_renderer::Value,
    particle_v2::{settings::Motion, Emit, Recipe, System},
    tile_machines::{visible, Input},
    world::{component::Cbor, Tile, World},
};
use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

const PROJECTOR: u16 = 15376;
const PEARL_MANNEQUIN: u16 = 15498;
const SNOW_MACHINE: u16 = 15622;
const CHIMNEY: u16 = 15624;
const DIAMOND_MANNEQUIN: u16 = 15820;
const POTPOURRI_PILE: u16 = 15952;
const DISPENSER: u16 = 15954;
const ROCKET_BLOCK: u16 = 16066;

/// Tile flags: switched on, and facing left.
const ON: u16 = 0x40;
const FLIPPED: u16 = 0x20;
/// `System` keys: -1 to -3 are other tiles, NPCs and stamps.
const KEYS: i32 = -4;
/// The sheets that these files name.
pub const ASSETS: [&str; 4] = [
    "game/particles.rttex",
    "game/particles11.rttex",
    "game/particles12.rttex",
    "game/particles_large15.rttex",
];

/// What the owner of a Party Projector chose.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pattern {
    speed: f32,
    spin: f32,
    picture: f32,
}

/// One particle system of one tile.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Want {
    index: usize,
    file: &'static str,
    system: &'static str,
    centre: [f32; 2],
    left: bool,
    tint: [f32; 3],
    pattern: Option<Pattern>,
}

/// What one frame needs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wanted {
    held: Vec<Want>,
    once: Vec<Want>,
}

#[derive(Default)]
pub struct TileFiles {
    /// The files read so far; `None` for one that is missing or broken.
    files: HashMap<&'static str, Option<Arc<Systems>>>,
    /// What runs, by tile, with the variables of its file.
    running: HashMap<usize, (Want, Arc<Context>)>,
    /// Projectors that were seen: their one particle goes on when they leave the screen.
    projectors: Vec<usize>,
    /// The tile each avatar is in.
    over: HashMap<i32, usize>,
    rand: Rand,
}

fn number(component: &Cbor, key: &str) -> Option<f32> {
    component.get(key)?.as_f64().map(|v| v as f32).filter(|v| v.is_finite())
}
fn pattern(tile: &Tile) -> Option<Pattern> {
    let component = tile.component_value()?.ok()?;
    Some(Pattern {
        speed: number(&component, "MovementSpeed")?,
        spin: number(&component, "SpinningSpeed")?,
        picture: number(&component, "SelectedPatternID")?,
    })
}

/// The file and system that `index` runs now.
fn system_of(world: &World, index: usize) -> Option<(&'static str, &'static str)> {
    let tile = world.tiles.get(index)?;
    let left = tile.flags & FLIPPED != 0;
    let on = tile.flags & ON != 0;
    Some(match tile.foreground {
        // `PeralShinyMannequin.xml` is the file's real name.
        PEARL_MANNEQUIN => ("PeralShinyMannequin", "ps_SparklesTrail"),
        DIAMOND_MANNEQUIN => ("DiamondMannequin", "ps_SparklesTrail"),
        SNOW_MACHINE if on => ("SnowMachine", if left { "snow_particle_left" } else { "snow_particle_right" }),
        DISPENSER if on => ("PotpourriDispenser", if left { "particle_left" } else { "particle_right" }),
        ROCKET_BLOCK if on => ("RocketBlock", if left { "particle_left" } else { "particle_right" }),
        // Only the top one smokes.
        CHIMNEY => {
            let above = index.checked_sub(world.width as usize).and_then(|i| world.tiles.get(i));
            if above.is_some_and(|t| t.foreground == CHIMNEY) {
                return None;
            }
            ("StoneChimney", "ps_smoke")
        }
        PROJECTOR => ("PartyProjector", "ps_pattern"),
        _ => return None,
    })
}
fn want(world: &World, index: usize, (file, system): (&'static str, &'static str)) -> Option<Want> {
    let tile = world.tiles.get(index)?;
    let width = world.width as usize;
    let tint = crate::tile_visuals::paint_color(tile.flags);
    let pattern = if tile.foreground == PROJECTOR { Some(pattern(tile)?) } else { None };
    Some(Want {
        index,
        file,
        system,
        centre: [index % width, index / width].map(|v| v as f32 * 32. + 16.),
        left: tile.flags & FLIPPED != 0,
        tint: tint.map_or([1.; 3], |[r, g, b, _]| [r, g, b].map(|c| f32::from(c) / 255.)),
        pattern,
    })
}

impl TileFiles {
    pub fn advance(&mut self, input: &Input, players: &BTreeMap<i32, Player>) -> Wanted {
        let world = input.world;
        let width = world.width as usize;
        let mut out = Wanted::default();
        let is_projector = |i: usize| world.tiles.get(i).is_some_and(|t| t.foreground == PROJECTOR);
        self.projectors.retain(|i| is_projector(*i));
        let [columns, rows] = visible(input);
        for row in rows {
            for column in columns.clone() {
                let index = row * width + column;
                let Some(name) = system_of(world, index) else { continue };
                if is_projector(index) {
                    if !self.projectors.contains(&index) {
                        self.projectors.push(index);
                    }
                } else if !input.darkness.hides(index) {
                    out.held.extend(want(world, index, name));
                }
            }
        }
        for &index in &self.projectors {
            out.held.extend(system_of(world, index).and_then(|name| want(world, index, name)));
        }
        self.over.retain(|id, _| players.contains_key(id));
        for (id, player) in players {
            let Some(over) = crate::hazards::center_tile(world, player.position, player.size) else { continue };
            let entered = self.over.insert(*id, over) != Some(over);
            if entered && world.tiles[over].foreground == POTPOURRI_PILE {
                out.once.extend(want(world, over, ("PotpourriPile", "ps_petals")));
            }
        }
        out
    }

    /// Hands a frame's systems to the particle system.
    pub fn show(&mut self, system: &mut System, wanted: Wanted) {
        for want in wanted.once {
            if let Some((recipe, at)) = self.recipe(&want, &context(&want)) {
                system.add_recipe(&recipe, Emit::new(0, at));
            }
        }
        let key = |index: usize| (KEYS, index as u32);
        let kept: HashMap<usize, Want> = wanted.held.iter().map(|w| (w.index, *w)).collect();
        self.running.retain(|index, (old, _)| {
            let same = kept.get(index) == Some(&*old);
            if !same && old.pattern.is_some() {
                system.remove(key(*index));
            } else if !same {
                system.stop(key(*index));
            }
            same
        });
        for want in wanted.held {
            let variables = self.running.entry(want.index).or_insert_with(|| (want, context(&want))).1.clone();
            // Anew on every frame, so that an emitter that starts again draws a new timing.
            if let Some((recipe, at)) = self.recipe(&want, &variables) {
                system.hold_recipe(key(want.index), &recipe, Emit::new(0, at));
            }
        }
    }

    fn file(&mut self, name: &'static str) -> Option<Arc<Systems>> {
        let read = || {
            let path = crate::storage::game_files(&format!("GameData/TileRenderers/{name}.xml")).next()?;
            Systems::read(&std::fs::read_to_string(path).ok()?).ok().map(Arc::new)
        };
        self.files.entry(name).or_insert_with(read).clone()
    }

    /// The recipe of a system and the place of its emitter.
    fn recipe(&mut self, want: &Want, context: &Arc<Context>) -> Option<(Arc<Recipe>, [f32; 2])> {
        let systems = self.file(want.file)?;
        let index = systems.find(want.system)?;
        let emitter = systems.emitter(index, context, &mut self.rand);
        let behind = want.pattern.is_some();
        let recipe = systems.recipe(index, &emitter, behind, context, &mut self.rand);
        let recipe = if behind { bouncing(recipe, want) } else { recipe };
        emitter.active.then_some((recipe, emitter.at))
    }
}

/// Where a tile's system is, and the variables that the game sets for its file.
fn context(want: &Want) -> Arc<Context> {
    let context = Context { at: want.centre, own: want.centre, left: want.left, ..Context::default() };
    let mut values = vec![("tileColour", Value::of(&want.tint))];
    if let Some(p) = want.pattern {
        values.push(("ProjectorMoveSpeed", Value::of(&[p.speed; 2])));
        values.push(("ProjectorSpinningSpeed", Value::of(&[p.spin])));
        values.push(("ProjectorSelectedPatternID", Value::of(&[p.picture])));
    }
    let values = values.into_iter().map(|(name, value)| (name.to_owned(), value));
    context.custom.lock().unwrap_or_else(|e| e.into_inner()).extend(values);
    Arc::new(context)
}

/// The `<Animation>` of the Party Projector's file: its picture flies about in ten by five tiles
/// beside the block.
fn bounds(want: &Want) -> Motion {
    let side = if want.left { -1. } else { 1. };
    let [x, y] = want.centre;
    let (near, far) = (x + 64. * side, x + (64. + 320.) * side);
    Motion::Bounce { at: [x + 96. * side, y - 64.], bounds: [near.min(far), y - 160. - 16., near.max(far), y - 16.] }
}
fn bouncing(recipe: Arc<Recipe>, want: &Want) -> Arc<Recipe> {
    let motion = bounds(want);
    let timing = recipe.clone();
    Arc::new(Recipe {
        emitter: Box::new(move |vars, rand| (timing.emitter)(vars, rand)),
        particle: Box::new(move |settings, birth, rand| {
            (recipe.particle)(settings, birth, rand);
            settings.is_background_particle = true;
            settings.animations = vec![motion];
        }),
        runs_on: true,
        ..Recipe::new(0)
    })
}

#[cfg(test)]
#[path = "tile_files_tests.rs"]
mod tests;
