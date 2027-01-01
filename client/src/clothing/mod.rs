//! Worn items: how they look, move, glow, sound and punch.
//!
//! An item is drawn by the installed game's own file for it (`render`), by a class of its own
//! (`classes`, `hands`), or as a plain sheet by `avatar_render`. The rest adds to that picture.

/// Hand items whose punch follows the target.
pub mod aimed;
/// Items that act on the players nearby.
pub mod area_items;
/// The tenth clothing value.
pub mod ancestral;
pub mod axe;
pub mod baton;
pub mod classes;
/// Items whose look the server sets.
pub mod custom;
/// Behaviour by item: flapping wings, parasols, jetpacks.
pub mod effects;
pub mod emitter_callbacks;
/// Emitters that item classes start in their own code.
pub mod emitters;
pub mod galaxy_aura;
pub mod hand_emitters;
pub mod hands;
/// What a punch leaves on the tile it hits.
pub mod item_hits;
/// Trails, sparks and fire of single items.
pub mod item_emitters;
/// Emitters at the hand, at the pet or after a wait.
pub mod late_emitters;
pub mod kraken;
pub mod launchers;
/// Looks that change by themselves.
pub mod look_changes;
/// Emitters that last as long as the punch.
pub mod mask_punches;
pub mod mitt;
pub mod mounts;
pub mod name_height;
/// Things that circle the wearer.
pub mod orbits;
/// Pictures that come and go, and wings with a wandering colour.
pub mod own_pictures;
/// The start of a punch with an item that has a class of its own.
pub mod own_punches;
pub mod particles;
/// Arm poses by item class.
pub mod punch_poses;
/// Clothes that change the type of a punch.
pub mod punch_types;
pub mod punches;
pub mod render;
pub mod rides;
pub mod worn_trails;
/// How items with a class of their own hold the wearer's arms and feet.
pub mod soulbinder;
pub mod stances;
/// Riding the water on a board.
pub mod surfing;
/// Items whose pictures depend on what their wearer did before.
pub mod shadow;
pub mod timed;
pub mod animated;
/// Effects of held weapons with a class of their own.
pub mod doom_staff;
pub mod drawn_shots;
pub mod hand_shots;
pub mod shots;
pub mod weapons;
/// Shields that are thrown and come back.
pub mod shields;
/// What skates, jet skis, star fighters and mud throw up.
pub mod trails;
/// Items that turn the wearer into another figure, or carry the wearer.
pub mod ghosts;
pub mod guests;
mod helicopter;
pub mod transformations;

/// How often the original draws a wearer in one frame: once for the shadow and once in colour. Each
/// drawing calls `Update` of all its clothes (5.43 `AvatarRenderer::Render` 140a71f70), so whatever
/// is counted there without asking whether the frame is new runs twice as fast as the clock.
/// The Pure Being pants and the shirt 14414 have no shadow.
pub(crate) fn draws(player: &crate::avatar::Player) -> usize {
    let worn = player.looks();
    if worn[2] == 10914 || worn[1] == 14414 { 1 } else { 2 }
}
