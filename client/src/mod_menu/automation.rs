//! Auto-harvest, the single-mode farms, the action recorder and tile search. They
//! act only through the session's ordinary calls (`edit_tile`, `activate_tile`, `send_chat`)
//! and route requests. The full farming cycle is in farm_cycle.rs.
use super::settings::FarmMode;
use crate::avatar::Input;
use crate::items::ItemDatabase;
use crate::network::diagnostics::{GameAction, Journal};
pub use crate::inventory::FIST;
use crate::network::{Connection, Session};
use crate::world::{TileExtra, World};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::time::Duration;

/// Attempts on a tile before a farm leaves it alone.
pub const ATTEMPT_LIMIT: u32 = 40;

/// The avatar can reach `tile` with the given reach beyond its collision box.
pub fn in_reach(position: [f32; 2], size: [f32; 2], tile: [i32; 2], reach: f32) -> bool {
    let x = tile[0] as f32 * 32.;
    let y = tile[1] as f32 * 32.;
    !(x + 32. <= position[0] - reach
        || x >= position[0] + size[0] + reach
        || y + 32. <= position[1] - reach
        || y >= position[1] + size[1] + reach)
}

pub fn distance(position: [f32; 2], tile: [i32; 2]) -> f32 {
    (tile[0] as f32 * 32. + 16. - position[0]).hypot(tile[1] as f32 * 32. + 16. - position[1])
}

/// Trees whose growth is complete.
pub fn ready_trees(world: &World, items: &ItemDatabase, now: Duration) -> Vec<[i32; 2]> {
    let w = world.width as usize;
    world
        .tiles
        .iter()
        .enumerate()
        .filter_map(|(i, tile)| {
            let Some(TileExtra::Tree(tree)) = &tile.extra else { return None };
            let mut tree = tree.clone();
            tree.advance(now);
            let grow = items.records.get(tile.foreground as usize)?.grow_time;
            (tree.fraction(grow) >= 1.).then_some([(i % w) as i32, (i / w) as i32])
        })
        .collect()
}

/// What automation asks the menu to do next.
pub enum Request {
    Route([i32; 2]),
}

#[derive(Default)]
pub struct Automation {
    pub status: String,
    pub area: Option<[i32; 4]>,
    pub farm_item: Option<u16>,
    pub cycle: super::farm_cycle::Cycle,
    attempts: std::collections::HashMap<[i32; 2], u32>,
    /// The tile that the route under way leads to.
    heading: Option<[i32; 2]>,
    /// Tiles that no route led to, and until when they are left alone.
    out_of_reach: std::collections::HashMap<[i32; 2], Duration>,
}

/// How long a tile that no route led to is left alone.
const LEFT_ALONE: Duration = Duration::from_secs(60);

impl Automation {
    pub fn reset_farm(&mut self) {
        self.farm_item = None;
        self.attempts.clear();
        self.heading = None;
        self.out_of_reach.clear();
        self.cycle.restart();
    }
    pub fn left_world(&mut self) {
        self.area = None;
        self.reset_farm();
        self.cycle.left_world();
    }
    /// One automation step. Returns a route request when the next job is out of reach.
    pub fn tick(
        &mut self,
        session: &mut Session,
        now: Duration,
        harvest: bool,
        farm: Option<(FarmMode, bool)>,
        routing: bool,
    ) -> Option<Request> {
        let (Some(world), Some(items)) = (session.world.as_ref(), session.items.clone()) else {
            return None;
        };
        let player = session.avatars.local()?;
        let (position, size) = (player.position, player.size);
        if !routing && let Some(tile) = self.heading.take() {
            let reach = session.reach_for(FIST);
            if !in_reach(position, size, tile, reach) {
                self.out_of_reach.insert(tile, now + LEFT_ALONE);
            }
        }
        self.out_of_reach.retain(|_, until| *until > now);
        let mut job: Option<([i32; 2], u16)> = None;
        let mut far: Option<[i32; 2]> = None;
        if harvest {
            let mut trees = ready_trees(world, &items, now);
            trees.sort_by(|a, b| distance(position, *a).total_cmp(&distance(position, *b)));
            let reach = session.reach_for(FIST);
            if let Some(tree) = trees.iter().find(|t| in_reach(position, size, **t, reach)) {
                job = Some((*tree, FIST));
                self.status = format!("Harvesting tree at {},{}", tree[0], tree[1]);
            } else if let Some(tree) = trees.iter().find(|t| !self.out_of_reach.contains_key(*t)) {
                far = Some(*tree);
                self.status = format!("Walking to tree at {},{}", tree[0], tree[1]);
            } else {
                self.status = "No ready trees.".into();
            }
        }
        if job.is_none()
            && far.is_none()
            && let Some((mode, move_to)) = farm
        {
            let Some([ax, ay, bx, by]) = self.area else {
                self.status = "Set the farm area with Alt+drag.".into();
                return None;
            };
            let item = match mode {
                FarmMode::Break => FIST,
                _ => *self.farm_item.get_or_insert(session.inventory.selected),
            };
            if mode != FarmMode::Break && session.inventory.quantity(item) == 0 {
                self.status = format!("Out of {}.", super::overlay::item_name(&items, item));
                return None;
            }
            let w = world.width as i32;
            let mut candidates = Vec::new();
            for y in ay.min(by).max(0)..=ay.max(by).min(world.height as i32 - 1) {
                for x in ax.min(bx).max(0)..=ax.max(bx).min(w - 1) {
                    let tile = &world.tiles[(y * w + x) as usize];
                    let wanted = match mode {
                        FarmMode::Break => {
                            let id = if tile.foreground != 0 { tile.foreground } else { tile.background };
                            id != 0
                                && !matches!(id, 6 | 8)
                                && items.records.get(id as usize).is_some_and(|i| i.action != 3)
                        }
                        FarmMode::Place => tile.foreground == 0,
                        // Runs in farm_cycle.rs.
                        FarmMode::Cycle => false,
                        FarmMode::Plant => {
                            tile.foreground == 0
                                && y + 1 < world.height as i32
                                && items
                                    .records
                                    .get(world.tiles[((y + 1) * w + x) as usize].foreground as usize)
                                    .is_some_and(|i| i.collision_type == 1)
                        }
                    };
                    // Give up on a tile the server keeps refusing.
                    if wanted && self.attempts.get(&[x, y]).copied().unwrap_or(0) < ATTEMPT_LIMIT {
                        candidates.push([x, y]);
                    }
                }
            }
            candidates.sort_by(|a, b| distance(position, *a).total_cmp(&distance(position, *b)));
            let reach = session.reach_for(item);
            if let Some(tile) = candidates.iter().find(|t| in_reach(position, size, **t, reach)) {
                job = Some((*tile, item));
                self.status = format!("Farming {},{} ({} left)", tile[0], tile[1], candidates.len());
            } else if !candidates.is_empty() {
                if move_to {
                    far = candidates.iter().find(|t| !self.out_of_reach.contains_key(*t)).copied();
                }
                self.status = format!("{} tiles out of reach.", candidates.len());
            } else {
                self.status = "Farm area done.".into();
            }
        }
        if let Some((tile, item)) = job {
            session.inventory.selected = item;
            match session.edit_tile(tile) {
                Ok(true) => *self.attempts.entry(tile).or_default() += 1,
                Ok(false) => {}
                Err(e) => {
                    *self.attempts.entry(tile).or_default() += 10;
                    self.status = e;
                }
            }
            return None;
        }
        let far = far.filter(|_| !routing)?;
        self.heading = Some(far);
        Some(Request::Route(far))
    }
}

/// Password Door brute-force: submits the open `password_reply` dialog with the next
/// number in range, then reactivates the same tile for the next try. The server closes the
/// dialog on every reply, right or wrong (`finish_password` in `server/src/dialogs.hpp`), so
/// each guess needs its own activation.
#[derive(Default)]
pub struct PasswordGuesser {
    pub active: bool,
    pub status: String,
    tile: [i32; 2],
    next: u32,
    to: u32,
    cooldown: f32,
}

/// What `PasswordGuesser::tick` should do next, given the currently open dialog's name (if
/// any). Pure decision logic, split out so it can be tested without a live `Connection`.
enum Step {
    Submit(u32),
    Stopped(String),
    Reactivate,
}
fn decide(dialog: Option<&str>, next: u32, to: u32) -> Step {
    match dialog {
        Some(name) if name != "password_reply" => Step::Stopped("Another dialog opened; stopped.".into()),
        Some(_) if next > to => Step::Stopped(format!("Reached {to}; stopped.")),
        Some(_) => Step::Submit(next),
        None => Step::Reactivate,
    }
}

impl PasswordGuesser {
    pub fn start(&mut self, tile: [i32; 2], from: u32, to: u32) {
        self.active = true;
        self.tile = tile;
        self.next = from;
        self.to = to;
        self.cooldown = 0.;
        self.status = format!("Trying {from}..{to} at {},{}.", tile[0], tile[1]);
    }
    pub fn stop(&mut self) {
        self.active = false;
    }
    /// One step towards the range: fills and submits an open `password_reply` dialog, or
    /// reactivates the door tile to reopen it after a wrong guess. Stops on exhaustion, an
    /// unrelated dialog, or a session error (the door too far away, for one). `rate` is the
    /// minimum seconds between steps; 0 runs as fast as the client ticks (the frame rate caps
    /// the actual packet rate).
    pub fn tick(&mut self, connection: &mut Connection, dt: f32, rate: f32) {
        if !self.active {
            return;
        }
        self.cooldown -= dt;
        if self.cooldown > 0. {
            return;
        }
        let session = &mut connection.session;
        match decide(session.dialog.as_ref().map(|d| d.name.as_str()), self.next, self.to) {
            Step::Stopped(status) => {
                self.status = status;
                self.active = false;
            }
            Step::Submit(guess) => {
                if let Some(input) =
                    session.dialog.as_mut().and_then(|d| d.inputs.iter_mut().find(|i| i.name == "password"))
                {
                    input.value = guess.to_string();
                }
                session.close_dialog(true);
                self.status = format!("Trying {guess}.");
                self.next += 1;
                self.cooldown = rate;
            }
            Step::Reactivate => match session.activate_tile(self.tile) {
                Ok(_) => self.cooldown = rate,
                Err(e) => {
                    self.status = e;
                    self.active = false;
                }
            },
        }
    }
}

/// Recorded actions with seconds from the start of the recording.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Recording {
    pub actions: Vec<(f32, GameAction)>,
}

impl Recording {
    pub fn duration(&self) -> f32 {
        self.actions.last().map_or(0., |a| a.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Idle,
    Recording(Duration),
    Playing(Duration),
}

pub struct Recorder {
    state: State,
    pub recording: Recording,
    next: usize,
    input: Input,
    edits: VecDeque<([i32; 2], u16, Duration)>,
    pub status: String,
}

impl Default for Recorder {
    fn default() -> Self {
        Self {
            state: State::Idle,
            recording: Recording::default(),
            next: 0,
            input: Input::default(),
            edits: VecDeque::new(),
            status: String::new(),
        }
    }
}

impl Recorder {
    pub fn recording(&self) -> bool {
        matches!(self.state, State::Recording(_))
    }
    pub fn playing(&self) -> bool {
        matches!(self.state, State::Playing(_))
    }
    pub fn toggle_record(&mut self, connection: &mut Connection) {
        let now = connection.clock();
        match self.state {
            State::Recording(start) => {
                let journal = connection.session.journal.take().unwrap_or_default();
                self.recording.actions = journal
                    .entries
                    .into_iter()
                    .map(|(at, action)| (at.saturating_sub(start).as_secs_f32(), action))
                    .collect();
                self.state = State::Idle;
                self.status = format!(
                    "Recorded {} actions over {:.1}s.",
                    self.recording.actions.len(),
                    self.recording.duration()
                );
            }
            _ => {
                connection.session.journal = Some(Journal::default());
                self.state = State::Recording(now);
                self.status = "Recording...".into();
            }
        }
    }
    pub fn toggle_play(&mut self, connection: &mut Connection) {
        if self.playing() {
            self.stop();
            return;
        }
        if self.recording() {
            self.toggle_record(connection);
        }
        if self.recording.actions.is_empty() {
            self.status = "Nothing recorded.".into();
            return;
        }
        self.state = State::Playing(connection.clock());
        self.next = 0;
        self.input = Input::default();
        self.edits.clear();
        self.status = "Playing...".into();
    }
    pub fn stop(&mut self) {
        if self.playing() {
            self.state = State::Idle;
            self.status = "Playback stopped.".into();
        }
    }
    /// Advances playback. Returns the recorded movement input while playing.
    pub fn tick(&mut self, connection: &mut Connection, looping: bool) -> Option<Input> {
        let State::Playing(start) = self.state else { return None };
        let now = connection.clock();
        let elapsed = now.saturating_sub(start).as_secs_f32();
        let mut pressed = false;
        while let Some((at, action)) = self.recording.actions.get(self.next) {
            if *at > elapsed {
                break;
            }
            self.next += 1;
            let session = &mut connection.session;
            let result = match action.clone() {
                GameAction::Input(input) => {
                    pressed |= input.jump_pressed;
                    self.input = input;
                    Ok(true)
                }
                GameAction::Edit { tile, item } => {
                    self.edits.push_back((tile, item, now + Duration::from_millis(250)));
                    Ok(true)
                }
                GameAction::Activate { tile } => session.activate_tile(tile),
                GameAction::ActivateNearby => session.activate_nearby(),
                GameAction::Chat(text) => session.send_chat(&text),
            };
            if let Err(e) = result {
                self.status = e;
            }
        }
        // Edits wait for the session's own reload gate, briefly.
        while let Some(&(tile, item, deadline)) = self.edits.front() {
            let session = &mut connection.session;
            if session.inventory.quantity(item) > 0 || item == FIST {
                session.inventory.selected = item;
            }
            match session.edit_tile(tile) {
                Ok(true) => {
                    self.edits.pop_front();
                }
                Ok(false) if now < deadline => break,
                Ok(false) => {
                    self.edits.pop_front();
                }
                Err(e) => {
                    self.status = e;
                    self.edits.pop_front();
                }
            }
        }
        if self.next >= self.recording.actions.len() && self.edits.is_empty() {
            if looping {
                self.state = State::Playing(now);
                self.next = 0;
            } else {
                self.state = State::Idle;
                self.status = "Playback finished.".into();
            }
        }
        // A press is a single update, even when several recorded changes fall in one frame.
        Some(Input { jump_pressed: pressed, ..self.input })
    }
    pub fn progress(&self, now: Duration) -> Option<(f32, f32)> {
        match self.state {
            State::Recording(start) => Some((now.saturating_sub(start).as_secs_f32(), 0.)),
            State::Playing(start) => Some((now.saturating_sub(start).as_secs_f32(), self.recording.duration())),
            State::Idle => None,
        }
    }
}

/// Tiles holding an item matching `query`: an item ID, or part of an item name.
pub fn search(world: &World, items: &ItemDatabase, query: &str) -> Result<Vec<[i32; 2]>, String> {
    let query = query.trim();
    if query.is_empty() {
        return Err("Type an item name or ID.".into());
    }
    let wanted: Vec<bool> = if let Ok(id) = query.parse::<u16>() {
        (0..items.records.len()).map(|i| i == id as usize).collect()
    } else {
        let lower = query.to_lowercase();
        items
            .records
            .iter()
            .map(|i| String::from_utf8_lossy(&i.name).to_lowercase().contains(&lower))
            .collect()
    };
    let hit = |id: u16| id != 0 && wanted.get(id as usize).copied().unwrap_or(false);
    let w = world.width as usize;
    Ok(world
        .tiles
        .iter()
        .enumerate()
        .filter(|(_, t)| hit(t.foreground) || hit(t.background))
        .take(2000)
        .map(|(i, _)| [(i % w) as i32, (i / w) as i32])
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tree_that_no_route_leads_to_is_left_alone_for_a_while() {
        let (mut world, mut items, mut player) = crate::avatar::tests::scene();
        items.records[1].grow_time = 10;
        let mut tree = crate::world::TreeGrowth::default();
        tree.elapsed = 10;
        let trees = [[5, 3], [7, 3]];
        for [x, y] in trees {
            let tile = &mut world.tiles[y * 8 + x];
            (tile.foreground, tile.extra) = (1, Some(TileExtra::Tree(tree.clone())));
        }
        (player.position, player.net_id, player.local) = ([6., 98.], 1, true);
        let mut session = Session::new("Farmer").unwrap();
        (session.world, session.items) = (Some(world), Some(std::sync::Arc::new(items)));
        session.avatars.local_id = Some(1);
        session.avatars.actors.insert(1, player);
        let mut auto = Automation::default();
        let mut tick = |seconds, routing| {
            let Request::Route(tile) = auto.tick(&mut session, Duration::from_secs(seconds), true, None, routing)?;
            Some(tile)
        };
        assert_eq!(tick(1, false), Some([5, 3]));
        assert_eq!(tick(2, true), None);
        // That route ended without getting there, and so does the next one.
        assert_eq!(tick(3, false), Some([7, 3]));
        assert_eq!(tick(4, false), None);
        assert_eq!(tick(70, false), Some([5, 3]));
    }

    #[test]
    fn reach_matches_the_session_rule() {
        // Avatar spans x 64..84; with reach 64 tiles starting before x 148 are reachable.
        assert!(in_reach([64., 64.], [20., 30.], [4, 2], 64.));
        assert!(!in_reach([64., 64.], [20., 30.], [5, 2], 64.));
        assert!(in_reach([64., 64.], [20., 30.], [5, 2], 96.));
    }

    #[test]
    fn password_guesser_decides_submit_stop_or_reactivate() {
        assert!(matches!(decide(Some("password_reply"), 5, 200), Step::Submit(5)));
        assert!(matches!(decide(Some("password_reply"), 201, 200), Step::Stopped(_)));
        assert!(matches!(decide(Some("door_edit"), 5, 200), Step::Stopped(_)));
        assert!(matches!(decide(None, 5, 200), Step::Reactivate));
    }

    #[test]
    fn search_by_id_and_name() {
        let (mut world, mut items, _) = crate::avatar::tests::scene();
        items.records[1].name = b"Dirt".to_vec();
        world.tiles[3].background = 1;
        let by_id = search(&world, &items, "1").unwrap();
        assert_eq!(by_id.len(), 9);
        assert_eq!(search(&world, &items, "dir").unwrap(), by_id);
        assert!(search(&world, &items, "lava").unwrap().is_empty());
        assert!(search(&world, &items, " ").is_err());
    }
}
