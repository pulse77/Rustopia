//! Grabbing drops from afar: hold G over one to see whether it works, click to do it.
//!
//! The way there and back is planned in the background while the pointer is on the drop, so the
//! click only has to send it.
use super::settings::Flag;
use super::{ModMenu, blink, pathfind};
use crate::network::{Connection, Session};
use crate::world::World;
use std::thread::JoinHandle;

/// Pickups of one grab at most.
const MOST: usize = 16;
/// How far beside a drop the pointer still counts as on it, in world pixels.
const MARGIN: f32 = 4.;

/// What a grab would do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outlook {
    Planning,
    Returns,
    /// There is no way back, so the avatar would stay there.
    Stays,
    NoRoute,
    /// The backpack is full, for example.
    Refused,
}

/// The tile with the drops under the pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hover {
    pub tile: [i32; 2],
    pub outlook: Outlook,
}

/// Everything a planned trip depends on.
#[derive(Clone, Copy, PartialEq)]
struct Wish {
    tile: [i32; 2],
    start: [f32; 2],
    home: [f32; 2],
    avoid_hazards: bool,
    tiles: u64,
}

type Planned = Result<blink::Trip, String>;

#[derive(Default)]
pub struct Grab {
    pub hover: Option<Hover>,
    plan: Option<(Wish, Planned)>,
    running: Option<(Wish, JoinHandle<Planned>)>,
}

/// The tile whose drops the pointer is on, given its position in the world.
fn drop_at(world: &World, point: [f32; 2]) -> Option<[i32; 2]> {
    let on = |at: f32, p: f32| p >= at - MARGIN && p < at + 16. + MARGIN;
    let mut drops = world.objects.iter().filter(|o| o.picked_at.is_none());
    drops.find(|o| on(o.x, point[0]) && on(o.y, point[1])).map(|o| o.tile())
}

fn drops_in(world: &World, tile: [i32; 2]) -> Vec<u32> {
    world.objects.iter().filter(|o| o.tile() == tile).take(MOST).map(|o| o.uid).collect()
}

fn wish(session: &Session, tile: [i32; 2], avoid_hazards: bool) -> Option<Wish> {
    let (world, player) = session.world.as_ref().zip(session.avatars.local())?;
    let mix = |hash: u64, part: u64| (hash ^ part).wrapping_mul(0x100_0000_01b3);
    let tiles = world.tiles.iter().fold(0xcbf2_9ce4_8422_2325, |hash, tile| {
        mix(hash, u64::from(tile.foreground) << 16 | u64::from(tile.flags))
    });
    let home = player.position;
    Some(Wish { tile, start: player.server_position().unwrap_or(home), home, avoid_hazards, tiles })
}

/// Starts planning a trip on another thread.
fn plan(session: &Session, wish: Wish) -> Option<JoinHandle<Planned>> {
    let (world, items, player) = (session.world.clone()?, session.items.clone()?, session.avatars.local()?);
    let (user, size) = (player.user_id, player.size);
    Some(std::thread::spawn(move || {
        let terrain =
            pathfind::Terrain { world: &world, items: &items, user, size, avoid_hazards: wish.avoid_hazards };
        blink::round_trip(&terrain, wish.start, wish.home, wish.tile)
    }))
}

impl Grab {
    /// Looks at the drop under the pointer and keeps a trip to it planned.
    fn look(&mut self, session: &mut Session, point: [f32; 2], avoid_hazards: bool) {
        self.hover = None;
        let Some((tile, drops)) =
            session.world.as_ref().and_then(|world| drop_at(world, point).map(|tile| (tile, drops_in(world, tile))))
        else {
            return;
        };
        let Some(size) = session.avatars.local().map(|player| player.size) else { return };
        let outlook = if !session.could_collect(pathfind::centre(tile, size), &drops) {
            Outlook::Refused
        } else {
            let Some(wish) = wish(session, tile, avoid_hazards) else { return };
            self.keep_planned(session, wish);
            // While the avatar moves, the last plan for the tile still tells the colour.
            match &self.plan {
                Some((known, trip)) if known.tile == tile => match trip {
                    Ok(trip) if trip.back.is_some() => Outlook::Returns,
                    Ok(_) => Outlook::Stays,
                    Err(_) => Outlook::NoRoute,
                },
                _ => Outlook::Planning,
            }
        };
        self.hover = Some(Hover { tile, outlook });
    }

    fn keep_planned(&mut self, session: &Session, wish: Wish) {
        if self.running.as_ref().is_some_and(|(_, thread)| thread.is_finished()) {
            self.finish();
        }
        if self.running.is_none() && self.plan.as_ref().is_none_or(|(known, _)| *known != wish) {
            self.running = plan(session, wish).map(|thread| (wish, thread));
        }
    }

    /// Waits for the plan that is being made.
    fn finish(&mut self) {
        if let Some((wish, thread)) = self.running.take() {
            self.plan = Some((wish, thread.join().unwrap_or_else(|_| Err("Planning failed.".into()))));
        }
    }

    /// The trip for `wish`: the one planned in advance if it still fits.
    fn trip(&mut self, session: &Session, wish: Wish) -> Planned {
        if self.plan.as_ref().is_none_or(|(known, _)| *known != wish) {
            // One made for an older situation is of no use; its thread just ends.
            if self.running.as_ref().is_none_or(|(known, _)| *known != wish) {
                self.running = plan(session, wish).map(|thread| (wish, thread));
            }
            self.finish();
        }
        let plan = self.plan.take().filter(|(known, _)| *known == wish);
        plan.map_or_else(|| Err("You are not in a world yet.".into()), |(_, trip)| trip)
    }
}

impl ModMenu {
    /// Follows the pointer, at `point` in the world, while the grab key is held.
    pub(super) fn look_for_drops(&mut self, session: &mut Session, point: Option<[f32; 2]>) {
        let avoid_hazards = !self.on(Flag::GodMode);
        match point {
            Some(point) => self.grab.look(session, point, avoid_hazards),
            None => self.grab.hover = None,
        }
    }

    pub(super) fn grab_clicked(&mut self, connection: &mut Connection, tile: [i32; 2]) {
        if let Err(reason) = self.grab(connection, tile) {
            self.say(reason);
        }
    }

    /// Flies to the drops in a tile, picks them up and flies back to the same position, all sent
    /// at once. Without a way back the avatar stays there. Returns how many pickups were sent
    /// and whether the avatar came back.
    pub(super) fn grab(&mut self, connection: &mut Connection, tile: [i32; 2]) -> Result<(usize, bool), String> {
        self.cancel_route();
        let avoid_hazards = !self.on(Flag::GodMode);
        let (now, profile) = (connection.clock(), connection.session.profile);
        let session = &mut connection.session;
        let drops = session.world.as_ref().map(|world| drops_in(world, tile)).ok_or("You are not in a world yet.")?;
        if drops.is_empty() {
            return Err("Nothing is dropped in that tile.".into());
        }
        let size = session.avatars.local().ok_or("You are not in a world yet.")?.size;
        // The quick check comes first: planning takes much longer.
        let drops = session.collectable_from(pathfind::centre(tile, size), &drops)?;
        if drops.is_empty() {
            return Err("You cannot pick that up now.".into());
        }
        let wish = wish(session, tile, avoid_hazards).ok_or("You are not in a world yet.")?;
        let trip = self.grab.trip(session, wish)?;
        let landing = *trip.there.last().ok_or("No route to that tile.")?;

        let player = session.avatars.local_mut().ok_or("no local avatar")?;
        let there = Self::hop_packets(player, now, &trip.there, profile);
        player.correct(landing)?;
        session.collect_after(there, &drops)?;
        let player = session.avatars.local_mut().ok_or("no local avatar")?;
        let mut back = Vec::new();
        if let Some(hops) = &trip.back {
            back = Self::hop_packets(player, now, hops, profile);
            player.correct(wish.home)?;
        }
        Self::log_hops(connection, wish.start, size, &trip.there);
        connection.session.note(format_args!("grab tile={tile:?} pickups={}", drops.len()));
        Self::log_hops(connection, landing, size, trip.back.as_deref().unwrap_or_default());
        connection.send_raw_many(back, false);
        let returned = trip.back.is_some();
        self.say(if returned { "Grabbed and came back." } else { "Grabbed; there is no way back." });
        Ok((drops.len(), returned))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::network::State;
    use crate::world::WorldObject;
    use std::sync::Arc;

    /// A session with one drop of item 0 in `tile`, in a world without blocks but `walls`.
    fn session(tile: [i32; 2], walls: &[[i32; 2]]) -> Session {
        let (mut world, mut items, player) = crate::avatar::tests::scene();
        items.records[1].collision_type = 1;
        for tile in &mut world.tiles {
            tile.foreground = 0;
        }
        for [x, y] in walls {
            world.tiles[(y * world.width as i32 + x) as usize].foreground = 1;
        }
        let [x, y] = tile.map(|v| v as f32 * 32. + 8.);
        world.objects =
            vec![WorldObject { item: 0, x, y, amount: 1, flags: 0, uid: 7, spawned_at: None, picked_at: None }];
        let mut session = Session::new("Probe").unwrap();
        session.state = State::WorldLoaded;
        session.items = Some(Arc::new(items));
        session.world = Some(world);
        session.avatars.local_id = Some(1);
        session.avatars.actors.insert(1, player);
        session.inventory.ready = true;
        session.inventory.capacity = 16;
        session
    }

    fn settled(grab: &mut Grab, session: &mut Session, point: [f32; 2]) -> Outlook {
        grab.look(session, point, true);
        grab.finish();
        grab.look(session, point, true);
        grab.hover.unwrap().outlook
    }

    #[test]
    fn the_outlook_follows_the_drop_under_the_pointer() {
        let tile = [6, 2];
        let on_it = [6. * 32. + 16., 2. * 32. + 16.];
        let mut s = session(tile, &[]);
        let mut grab = Grab::default();
        grab.look(&mut s, [on_it[0] - 40., on_it[1]], true);
        assert_eq!(grab.hover, None);
        grab.look(&mut s, on_it, true);
        assert_eq!(grab.hover, Some(Hover { tile, outlook: Outlook::Planning }));
        assert_eq!(settled(&mut grab, &mut s, on_it), Outlook::Returns);

        // A look sends nothing and the planned trip is used as it is.
        assert!(s.take_outgoing_packet().is_none());
        let wish = wish(&s, tile, true).unwrap();
        assert!(grab.running.is_none());
        assert_eq!(grab.trip(&s, wish).unwrap().back.unwrap().last(), Some(&wish.home));

        s.inventory.capacity = 0;
        assert_eq!(settled(&mut grab, &mut s, on_it), Outlook::Refused);
    }

    #[test]
    fn a_walled_in_drop_has_no_route_until_the_world_changes() {
        let tile = [6, 2];
        let on_it = [6. * 32. + 16., 2. * 32. + 16.];
        let walls = [[5, 2], [7, 2], [6, 1], [6, 3]];
        let mut s = session(tile, &walls);
        let mut grab = Grab::default();
        assert_eq!(settled(&mut grab, &mut s, on_it), Outlook::NoRoute);
        for tile in &mut s.world.as_mut().unwrap().tiles {
            tile.foreground = 0;
        }
        assert_eq!(settled(&mut grab, &mut s, on_it), Outlook::Returns);
    }
}
