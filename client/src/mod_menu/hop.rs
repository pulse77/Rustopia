//! Door-hopper: hold H over a door or an empty tile and click to appear at that door.
//!
//! Joining the world the avatar is in as `WORLD|ID` moves it to the door with that ID at once.
//! An empty tile gets a new door first, and a door without an ID gets a random one. The door's
//! window is answered in the frame it arrives in, before anything is drawn.
use super::settings::{DoorId, Flag, ModSettings};
use super::{ModMenu, automation};
use crate::avatar::Camera;
use crate::dialog::Dialog;
use crate::interaction;
use crate::network::{Connection, Session, State};
use crate::render::Rect;
use std::hash::{BuildHasher, Hasher};
use std::time::Duration;

/// The doors to place, the first that is in the backpack: Door, then Screen Door.
const DOORS: [u16; 2] = [12, 858];
const WRENCH: u16 = 32;
/// The item type of doors with an ID. Entrances (9), portals (26) and the main door (13) have none.
const DOOR_TYPE: u8 = 2;
/// The longest wait for each answer of the server.
const ANSWER: Duration = Duration::from_secs(3);
/// The live server silently ignores a new ID for a door that changed, or was placed, less than
/// about 2 s ago: 1.6 s was too soon, 2.05 s was not.
const REST: Duration = Duration::from_millis(2100);
/// A saved ID was confirmed within 0.15 s.
const SAVED: Duration = Duration::from_secs(1);
/// How often an ID is sent before giving up.
const TRIES: u32 = 3;
/// No letter or digit that looks like another one.
const LETTERS: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
/// With the longest world name (24) and the bar this just fits a join request.
const ID_LENGTH: usize = 7;

/// What a click would do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outlook {
    Hop,
    /// Place this door first.
    Place(u16),
    Refused(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hover {
    pub tile: [i32; 2],
    pub outlook: Outlook,
}

#[derive(Clone, Debug, PartialEq)]
enum Stage {
    Place(u16),
    /// The door is sent; the server has not shown it yet.
    Placed(u16),
    /// The server takes no ID yet.
    Rest(Duration),
    Wrench,
    /// The door's window is asked for.
    Window,
    /// The ID is sent. The server confirms it with an update of the tile, last changed at `since`.
    Saving { id: String, since: Duration },
    Join(String),
    Landing(String),
}

struct Run {
    world: Vec<u8>,
    tile: [i32; 2],
    stage: Stage,
    until: Duration,
    /// IDs sent.
    tries: u32,
}

#[derive(Default)]
pub struct Hop {
    pub hover: Option<Hover>,
    run: Option<Run>,
}

/// How a hop ended.
#[derive(Debug, PartialEq)]
enum End {
    At(DoorId),
    /// The server started the avatar somewhere else.
    Elsewhere,
    Failed(String),
}

fn random_id() -> String {
    // Every `RandomState` has other keys.
    let random = || std::collections::hash_map::RandomState::new().build_hasher().finish() as usize;
    (0..ID_LENGTH).map(|_| LETTERS[random() % LETTERS.len()] as char).collect()
}

/// What a click on `tile` would do. None outside the world.
fn outlook(session: &Session, tile: [i32; 2], known: bool) -> Option<Outlook> {
    let (world, items, player) =
        (session.world.as_ref()?, session.items.as_ref()?, session.avatars.local()?);
    let index = interaction::index(world, tile).ok()?;
    let near = |item| automation::in_reach(player.position, player.size, tile, session.reach_for(item));
    let access = world.can_edit(index, player.user_id).unwrap_or(false);
    let foreground = world.tiles[index].foreground;
    Some(if foreground == 0 {
        match DOORS.into_iter().find(|door| session.inventory.quantity(*door) > 0) {
            None => Outlook::Refused("no Door or Screen Door left"),
            Some(door) if !near(door) => Outlook::Refused("too far away"),
            Some(_) if !access => Outlook::Refused("no access here"),
            Some(door) => Outlook::Place(door),
        }
    } else if items.records.get(usize::from(foreground)).is_none_or(|item| item.action != DOOR_TYPE) {
        Outlook::Refused("not a door or an empty tile")
    } else if known || near(WRENCH) && access {
        Outlook::Hop
    } else {
        Outlook::Refused(if access { "too far away" } else { "no access to this door" })
    })
}

/// Clicks `tile` with `item`, whatever is selected. False while the avatar's hands are busy.
fn use_item(session: &mut Session, tile: [i32; 2], item: u16) -> Result<bool, String> {
    if session.inventory.quantity(item) == 0 {
        return Err("The item for that is gone.".into());
    }
    let selected = std::mem::replace(&mut session.inventory.selected, item);
    let sent = session.edit_tile(tile);
    session.inventory.selected = selected;
    sent
}

fn is_window_of(dialog: &Dialog, tile: [i32; 2]) -> bool {
    let at = |key, value: i32| dialog.embedded_value(key).and_then(|v| v.parse().ok()) == Some(value);
    dialog.name == "door_edit" && at("tilex", tile[0]) && at("tiley", tile[1])
}

/// Answers the open window of a door. Returns its ID and whether that had to be set.
fn answer_window(session: &mut Session) -> Result<(String, bool), String> {
    let field = session.dialog.as_mut().and_then(|d| d.inputs.iter_mut().find(|i| i.name == "door_id"));
    // The same field of a Password Door is its password.
    let id = match field.filter(|field| !field.label.to_lowercase().contains("password")) {
        None => Err("This door has no ID."),
        Some(field) if field.value.trim().is_empty() => {
            field.value = random_id();
            Ok((field.value.clone(), true))
        }
        Some(field) => Ok((field.value.trim().to_string(), false)),
    };
    session.close_dialog(matches!(id, Ok((_, true))));
    id.map_err(Into::into)
}

impl Run {
    fn go(&mut self, stage: Stage, now: Duration) {
        let saving = matches!(stage, Stage::Saving { .. });
        self.tries += u32::from(saving);
        (self.stage, self.until) = (stage, now + if saving { SAVED } else { ANSWER });
    }

    /// Does what can be done now. Some once the hop is over.
    fn step(&mut self, session: &mut Session, now: Duration) -> Option<End> {
        // Several stages may pass at once.
        loop {
            match self.advance(session, now) {
                Ok(Some(stage)) => self.go(stage, now),
                Ok(None) => break,
                Err(end) => return Some(end),
            }
        }
        if now < self.until {
            return None;
        }
        Some(match self.stage {
            Stage::Landing(_) => End::Elsewhere,
            Stage::Saving { .. } if self.tries < TRIES => {
                self.go(Stage::Rest(now + REST), now);
                return None;
            }
            _ => End::Failed(
                match self.stage {
                    Stage::Place(_) | Stage::Placed(_) => "The server did not place the door.",
                    Stage::Rest(_) | Stage::Wrench | Stage::Window => "The server did not open the door's window.",
                    Stage::Saving { .. } => "The server did not save the door's ID.",
                    Stage::Join(_) | Stage::Landing(_) => "The server did not answer.",
                }
                .into(),
            ),
        })
    }

    /// The next stage, or None to wait.
    fn advance(&self, session: &mut Session, now: Duration) -> Result<Option<Stage>, End> {
        let failed = |reason: String| End::Failed(reason);
        let tile = self.tile;
        if let Stage::Landing(id) = &self.stage {
            return self.landed(session, id);
        }
        let Some(world) = session.world.as_ref().filter(|world| world.name == self.world) else {
            return Err(failed("You left the world.".into()));
        };
        let index = interaction::index(world, tile).map_err(failed)?;
        let (foreground, changed) = (world.tiles[index].foreground, world.tiles[index].received_at);
        let windowless = session.dialog.is_none();
        Ok(match &self.stage {
            Stage::Place(door) => use_item(session, tile, *door).map_err(failed)?.then_some(Stage::Placed(*door)),
            Stage::Placed(door) if foreground == *door => Some(Stage::Rest(now + REST)),
            Stage::Placed(_) if foreground != 0 => return Err(failed("Something else was built there.".into())),
            Stage::Placed(_) => None,
            Stage::Rest(until) => (now >= *until).then_some(Stage::Wrench),
            Stage::Wrench => use_item(session, tile, WRENCH).map_err(failed)?.then_some(Stage::Window),
            Stage::Window if windowless => None,
            Stage::Window if session.dialog.as_ref().is_some_and(|dialog| is_window_of(dialog, tile)) => {
                let (id, set) = answer_window(session).map_err(failed)?;
                Some(if set { Stage::Saving { id, since: changed } } else { Stage::Join(id) })
            }
            Stage::Window => return Err(failed("Another window opened.".into())),
            Stage::Saving { id, since } => (changed != *since).then(|| Stage::Join(id.clone())),
            Stage::Join(id) => {
                let name = format!("{}|{id}", String::from_utf8_lossy(&self.world));
                session.join_world(&name).map_err(failed)?;
                session.note(format_args!("door hop tile={tile:?} clock={}", now.as_millis()));
                Some(Stage::Landing(id.clone()))
            }
            Stage::Landing(_) => None,
        })
    }

    fn landed(&self, session: &Session, id: &str) -> Result<Option<Stage>, End> {
        if session.state == State::WorldSelectReady {
            return Err(End::Failed("The server sent you to the world menu.".into()));
        }
        let loaded = session.world.as_ref().filter(|_| session.state == State::WorldLoaded);
        let Some((world, player)) = loaded.zip(session.avatars.local()) else { return Ok(None) };
        let at = [0, 1].map(|i| ((player.position[i] + player.size[i] * 0.5) / 32.).floor() as i32);
        let there = world.name == self.world && at == self.tile;
        if there { Err(End::At(DoorId { tile: self.tile, id: id.into() })) } else { Ok(None) }
    }
}

fn known_id<'a>(settings: &'a ModSettings, world: &str, tile: [i32; 2]) -> Option<&'a str> {
    settings.door_ids.get(world)?.iter().find(|door| door.tile == tile).map(|door| door.id.as_str())
}

impl ModMenu {
    /// Follows the pointer, at `point` in the world, while the hop key is held.
    pub(super) fn look_for_doors(&mut self, session: &Session, point: Option<[f32; 2]>) {
        self.hop.hover = point.and_then(|point| {
            let tile = point.map(|v| (v / 32.).floor() as i32);
            let known = known_id(&self.settings, &self.world_key(), tile).is_some();
            Some(Hover { tile, outlook: outlook(session, tile, known)? })
        });
    }

    /// Starts a hop to the door in `tile`, or to a new one there. `hop_step` does the rest.
    pub(super) fn hop(&mut self, connection: &mut Connection, tile: [i32; 2]) -> Result<(), String> {
        if self.hop.run.is_some() {
            return Err("Already hopping.".into());
        }
        let (session, now) = (&connection.session, connection.clock());
        let world = session.world.as_ref().ok_or("You are not in a world yet.")?.name.clone();
        let known = known_id(&self.settings, &String::from_utf8_lossy(&world), tile).map(str::to_string);
        // A door in reach is asked again: its ID may have changed.
        let stage = match (outlook(session, tile, false), known) {
            (Some(Outlook::Place(door)), _) => Stage::Place(door),
            (Some(Outlook::Hop), _) => Stage::Wrench,
            (Some(_), Some(id)) if outlook(session, tile, true) == Some(Outlook::Hop) => Stage::Join(id),
            (Some(Outlook::Refused(reason)), _) => return Err(format!("Cannot hop: {reason}.")),
            (None, _) => return Err("That tile is outside the world.".into()),
        };
        self.cancel_route();
        self.hop.run = Some(Run { world, tile, stage, until: now + ANSWER, tries: 0 });
        if matches!(self.hop.run, Some(Run { stage: Stage::Place(_), .. })) {
            self.say("Placing a door; its ID takes about 2 seconds.");
        }
        Ok(())
    }

    pub(super) fn hop_clicked(&mut self, connection: &mut Connection, tile: [i32; 2]) {
        if let Err(reason) = self.hop(connection, tile) {
            self.say(reason);
        }
    }

    pub(super) fn hop_step(&mut self, connection: &mut Connection) {
        let now = connection.clock();
        let Some(run) = &mut self.hop.run else { return };
        let Some(end) = run.step(&mut connection.session, now) else { return };
        let (world, [x, y]) = (String::from_utf8_lossy(&run.world).into_owned(), run.tile);
        self.hop.run = None;
        let doors = self.settings.door_ids.entry(world.clone()).or_default();
        let text = match end {
            End::At(door) => {
                doors.retain(|known| known.tile != door.tile);
                doors.push(door);
                format!("Hopped to the door at {x},{y}.")
            }
            End::Elsewhere => {
                doors.retain(|known| known.tile != [x, y]);
                format!("The server did not take you to the door at {x},{y}.")
            }
            End::Failed(reason) => reason,
        };
        if doors.is_empty() {
            self.settings.door_ids.remove(&world);
        }
        self.save();
        self.say(text);
    }

    /// The door that a click would place, and where on the screen.
    pub fn door_preview(&self, camera: &Camera) -> Option<(u16, Rect)> {
        let Hover { tile, outlook: Outlook::Place(door) } = self.hop.hover? else { return None };
        Some((door, super::overlay::tile_rect(camera, tile[0], tile[1])))
    }

    pub(super) fn hopping_on(&self) -> bool {
        self.on(Flag::DoorHopper)
    }
}

#[cfg(test)]
#[path = "hop_tests.rs"]
mod tests;
