//! One frame of the loaded world: what flies, the NPCs, every avatar, and what they touch.
use super::effects::{put_on, queue_at, show_puff};
use super::*;
use crate::{
    access_zoom::LocalAccess,
    avatar::{DungeonMove, Input, Player},
    avatar_details::StepEffects,
    body_effects, clothing, disguise,
    emotes::EmoteEffect,
    furniture,
    hazards::{self, TileSound},
    interaction_effects::InteractionEffects,
    net_health::{self, ReplyClock},
    particle_v2, particles,
    pets::{self, Puff},
    seat_details, weapon_punch,
    world::World,
};

/// A transporter that shows a beam where a player respawns.
const RESPAWN_TRANSPORTER: u16 = 0x18f8;
/// The checkpoint a bought return goes to.
const RESPAWN_TILE: u16 = 410;
/// A main door that counts only if the world has no other.
const SECOND_MAIN_DOOR: u16 = 0x248e;

/// World::GetMapStartPositionWorld (5.63 `140ed6ea0`) without a door name: the first main door.
fn start_position(world: &World, items: &ItemDatabase) -> [f32; 2] {
    let main = |i: &usize| items.records.get(world.tiles[*i].foreground as usize).is_some_and(|item| item.action == 13);
    let other = |i: &usize| world.tiles[*i].foreground != SECOND_MAIN_DOOR;
    let mut doors = (0..world.tiles.len()).filter(main);
    let width = world.width as usize;
    let found = doors.clone().find(other).or_else(|| doors.next_back());
    found.map_or([200.; 2], |i| [(i % width) as f32 * 32., (i / width) as f32 * 32.])
}
const ECTOPLASM_SAMPLE: u32 = 3728;

impl Session {
    /// The arrow to the item the server looks for, or a ping where it is.
    fn point_at_item(&mut self, now: Duration) {
        self.avatars.item_arrow = None;
        let (Some(world), Some(items), Some(player)) = (&self.world, &self.items, self.avatars.local()) else { return };
        let (me, id) = (player.center_point(), player.net_id);
        let view = self.view.unwrap_or([me[0] - 512., me[1] - 384., me[0] + 512., me[1] + 384.]);
        let shown = self.server.item_arrow.update(world, items, me, view, now);
        self.avatars.item_arrow = shown.arrow;
        if let Some(at) = shown.ping {
            let green = crate::particles::Add { value: 2., ..Default::default() };
            self.avatars.effects.native.add(crate::find_arrow::PING, at, green);
        }
        if shown.gone {
            self.push_bubble(id, crate::find_arrow::GONE.into(), [0, 0]);
        }
    }

    pub fn step_players(&mut self, input: Input, dt: f32, now: Duration) -> Result<(), String> {
        if self.state != State::WorldLoaded {
            return Ok(());
        }
        // A planned stretch runs several updates or none in a frame.
        match self.avatars.local().and_then(|player| player.script.clone()) {
            Some(script) => script.inputs.iter().enumerate().for_each(|(i, &input)| {
                self.record(now + Duration::from_secs_f32(script.dt * i as f32), GameAction::Input(input));
            }),
            None => self.record(now, GameAction::Input(input)),
        }
        let Some(world) = &mut self.world else { return Ok(()) };
        crate::dropped_items::expire_pickups(world, now);
        self.avatars.visual_time = now;
        self.avatars.server_clock = self.server.clock;
        self.avatars.selected_tile = self.server.selected_tile.clone();
        let counter_ticks = self.tick_effects(dt, now);
        self.steam(None, now);
        for player in self.avatars.actors.values_mut() {
            player.extra.countdown.0 = (player.extra.countdown.0 - dt).max(0.);
            // UpdateRender: a carried egg is held up with both arms.
            if player.extra.battle.flag == 5 {
                player.pose.angles = [270., 280.];
            }
        }
        self.point_at_item(now);
        self.tick_npcs_and_particles(dt);
        // In a dungeon the server's steps move everyone; see `dungeon_session.rs`.
        let dungeon = self.step_dungeon(input, now);
        if self.world.is_none() || self.items.is_none() {
            return Ok(());
        }
        self.update_access();
        let mirrored = if dungeon.is_none() { self.step_mirror(now) } else { None };
        self.step_avatars(input, dt, now, dungeon.as_ref(), mirrored)?;
        if counter_ticks {
            let _ = self.queue_sound(net_health::COUNTER_SOUND, now);
        }
        let reply = self.avatars.update_pet_battles(dt, now);
        self.pet_battle_reply(reply, now);
        let avatars = &mut self.avatars;
        let reply = avatars.card_battles.update(dt, &avatars.actors, avatars.local_id);
        self.card_battle_reply(reply, now);
        self.spawn_position = self.avatars.local().map(|p| p.position);
        self.pickup_pending.retain(|_, deadline| now < *deadline);
        // Neither tiles nor objects are touched by the ordinary avatar in a dungeon.
        if dungeon.is_none() {
            self.activation_contact();
            self.collect_nearby()?;
        }
        Ok(())
    }

    /// What flies and fades in the world. Returns whether the gem counter ticks.
    fn tick_effects(&mut self, dt: f32, now: Duration) -> bool {
        let gems_in_flight =
            |effects: &InteractionEffects| effects.seed_flights().filter(|f| f.item == net_health::GEMS).count();
        let actors = &self.avatars.actors;
        let center = |id: i32| actors.get(&id).map(|p| p.center_point());
        let effects = &mut self.avatars.effects;
        let before = gems_in_flight(effects);
        effects.aim_flights(center);
        effects.tick(dt);
        if gems_in_flight(effects) < before {
            self.gem_counter.wake();
        }
        effects.trails.tick(dt);
        effects.sparks.tick(dt, center);
        effects.bits.tick(dt, self.view.map_or(1024., |v| v[2] - v[0]));
        effects.stamps.tick(&mut self.avatars.v2, dt);
        if let (Some(world), Some(items)) = (&self.world, &self.items) {
            effects.burning.update(world, items, now.as_millis() as u64, &mut self.avatars.v2);
        }
        for child in effects.bits.take_children() {
            effects.native.add(child.kind, child.at, child.add);
        }
        for (file, at) in effects.bits.take_sounds() {
            queue_at(&mut self.positioned_sounds, file, at);
        }
        self.gem_counter.update(now, dt, self.gems).sound
    }

    /// Who the local player is to the locks of this world.
    fn update_access(&mut self) {
        let (Some(world), Some(player)) = (&mut self.world, self.avatars.local()) else { return };
        let detail = self.social.details.get(&player.net_id);
        world.adventure.access = LocalAccess::new(
            player.user_id,
            detail.map_or([0; 4], |d| d.guild),
            detail.is_some_and(|d| d.owner_friend),
            &player.extra.balloon,
        );
    }

    fn step_avatars(
        &mut self,
        input: Input,
        dt: f32,
        now: Duration,
        dungeon: Option<&BTreeMap<i32, DungeonMove>>,
        mirrored: Option<DungeonMove>,
    ) -> Result<(), String> {
        let (Some(world), Some(items)) = (&mut self.world, &self.items) else { return Ok(()) };
        let avatars = &mut self.avatars;
        // Avatars step once per frame with the native whole-millisecond delta.
        let tick = avatars.game_timer.update(dt);
        let mut step = Step {
            input,
            now,
            dt,
            tick,
            in_dungeon: dungeon.is_some(),
            mirrored,
            view: self.view,
            local_id: avatars.local_id,
            profile: self.profile,
            proto: self.options.server_proto,
            items,
            social: &self.social,
            doors: &self.doors,
            world: &mut *world,
            effects: &mut avatars.effects,
            v2: &mut avatars.v2,
            step_effects: &mut self.step_effects,
            tile_sounds: &mut self.tile_sounds,
            outgoing: &mut self.outgoing,
            replies: &mut self.replies,
            scene_revision: &mut self.scene_revision,
            stepped: &mut avatars.stepped,
        };
        let holiday = self.server.settings.as_ref().and_then(|s| s.number("active_holiday"));
        for player in avatars.actors.values_mut() {
            player.body.holiday = holiday.unwrap_or(0) as u32;
            let moved = dungeon.and_then(|moves| moves.get(&player.net_id));
            step.avatar(player, moved)?;
        }
        body_effects::update_dances(&mut avatars.actors, items, tick);
        clothing::area_items::update(&mut avatars.actors, items, tick);
        avatars.update_passages(world, items, now);
        Ok(())
    }
}

/// One frame of one avatar, with the parts of the session that it reads and changes.
struct Step<'a> {
    input: Input,
    now: Duration,
    /// The length of the frame in seconds, and as the avatars count it.
    dt: f32,
    tick: f32,
    in_dungeon: bool,
    /// Where our avatar goes while it copies another player.
    mirrored: Option<DungeonMove>,
    view: Option<[f32; 4]>,
    local_id: Option<i32>,
    profile: ProtocolVersion,
    proto: u32,
    items: &'a ItemDatabase,
    social: &'a social::Social,
    doors: &'a doors::DoorState,
    world: &'a mut World,
    effects: &'a mut InteractionEffects,
    v2: &'a mut particle_v2::System,
    step_effects: &'a mut StepEffects,
    tile_sounds: &'a mut VecDeque<TileSound>,
    outgoing: &'a mut outgoing::OutgoingQueue,
    replies: &'a mut ReplyClock,
    scene_revision: &'a mut u64,
    stepped: &'a mut Option<f32>,
}

impl Step<'_> {
    fn avatar(&mut self, player: &mut Player, moved: Option<&DungeonMove>) -> Result<(), String> {
        self.aim_return(player);
        self.walk(player, moved)?;
        self.sit_and_hide(player);
        if self.profile.modern() && !self.in_dungeon {
            if player.local {
                crate::leap_of_faith::update(player, self.world);
            }
            player.idle_resend_check(self.world, self.items, self.now);
        }
        self.splash(player);
        self.bounce(player);
        self.ask_ghost_block(player);
        // An item can resize the avatar further down; its hand still moves from here.
        let feet = [player.position[0] + player.size[0] * 0.5, player.position[1] + player.size[1]];
        self.show_emote(player, feet);
        let respawned = std::mem::take(&mut player.extra.just_respawned);
        if respawned {
            clothing::late_emitters::respawned(player);
            self.show_respawn(player);
        }
        clothing::weapons::see(player, self.world);
        self.punch(player);
        self.move_hand(player, feet);
        clothing::stances::update(player, self.dt);
        clothing::late_emitters::colours(player, self.world, self.items);
        clothing::late_emitters::update(player, self.dt);
        self.dress(player, respawned);
        self.show_clothes_effects(player);
        self.move_pet(player);
        self.touch_tiles(player);
        self.report_deaths(player);
        self.send_movement(player);
        Ok(())
    }

    /// Where a death sends its effects: the middle of the respawn tile if it is a checkpoint,
    /// else of the world's start.
    fn aim_return(&self, player: &mut Player) {
        if !player.dead && !player.extra.just_respawned {
            return;
        }
        let world = &*self.world;
        let start = start_position(world, self.items).map(|v| v + 16.);
        let tile = player.extra.respawn_index.filter(|&i| i < world.tiles.len());
        let width = world.width as usize;
        let middle = |i: usize| [(i % width) as f32 * 32. + 16., (i / width) as f32 * 32. + 16.];
        let checkpoint = tile.filter(|&i| {
            self.items.records.get(world.tiles[i].foreground as usize).is_some_and(|item| item.action == 27)
        });
        player.deaths.goal = checkpoint.map_or(start, middle);
        let bought = tile.filter(|&i| world.tiles[i].foreground == RESPAWN_TILE);
        player.deaths.return_at = Some(bought.map_or(start, middle));
    }

    fn walk(&mut self, player: &mut Player, moved: Option<&DungeonMove>) -> Result<(), String> {
        // 5.63 0x140516196 tests the avatar rectangle against the camera view.
        player.on_screen = self.view.is_none_or(|v| {
            v[2] > player.position[0]
                && player.position[0] + player.size[0] > v[0]
                && v[3] > player.position[1]
                && player.position[1] + player.size[1] > v[1]
        });
        if let Some(moved) = moved.or(self.mirrored.as_ref().filter(|_| player.local)) {
            player.step_dungeon(*moved, self.tick, self.now);
            return Ok(());
        }
        let input = if player.local { self.input } else { Input::default() };
        player.step(input, self.world, self.items, self.tick, self.now)?;
        if player.local {
            *self.stepped = Some(self.tick);
        }
        Ok(())
    }

    fn sit_and_hide(&mut self, player: &mut Player) {
        furniture::update(player, self.world, self.items, self.tick);
        seat_details::ride(player, self.world);
        let before = player.extra.disguise_tile;
        disguise::update(player, self.world);
        if player.extra.disguise_tile != before {
            bump(self.scene_revision);
        }
    }

    fn splash(&mut self, player: &mut Player) {
        let (splash, ouch) = (player.splash.take(), player.ouch.take());
        if player.invisible {
            return;
        }
        if let Some((at, angle)) = splash {
            self.effects.emit_splash(at, angle);
        }
        if let Some(at) = ouch {
            self.effects.emit_ouch(at);
        }
    }

    fn bounce(&mut self, player: &mut Player) {
        for spring in std::mem::take(&mut player.springs) {
            if hazards::spring(self.world, self.items, player, spring, self.now, self.tile_sounds, self.effects) {
                self.outgoing.push_back(interaction::request(7, 0, [0.; 2], spring.0));
            }
        }
    }

    /// 5.62 140b57120 asks on every update while the avatar stands there. The server
    /// decides whether the Ectoplasm Sample opens the block.
    fn ask_ghost_block(&mut self, player: &mut Player) {
        let Some(tile) = player.ghost_block.take().filter(|_| player.ghost_block_at <= self.now) else { return };
        player.ghost_block_at = next_ghost_request(player.ghost_block_at, self.now);
        // 5.63 140517a8e: OnFlagMay2019 bit 9 stops the request.
        if self.local_id.is_none_or(|id| self.flags_may_2019(id) & (1 << 9) == 0) {
            self.outgoing.push_back(interaction::request(46, ECTOPLASM_SAMPLE, [0.; 2], tile));
        }
    }

    fn flags_may_2019(&self, net_id: i32) -> u32 {
        self.social.details.get(&net_id).map_or(0, |d| d.flags_may_2019)
    }

    /// The particles and sounds of the avatar's pose.
    fn show_emote(&mut self, player: &mut Player, feet: [f32; 2]) {
        for effect in std::mem::take(&mut player.pose.effects) {
            match effect {
                EmoteEffect::Sound(name) => player.sound(name),
                EmoteEffect::Splash(at) => self.effects.emit_splash(at, 270.),
                EmoteEffect::Particle { .. } if player.invisible => {}
                EmoteEffect::Particle { kind, point: [x, y], angle, scale } => {
                    let at = [feet[0] + x, feet[1] + y];
                    let steam = crate::state_particles::hat_steam(player, at, angle).filter(|_| kind == 57);
                    if let Some((kind, at, add)) = steam {
                        self.effects.native.add(kind, at, add);
                    }
                    if matches!(kind, 0xce | 0xdb | 0x16 | 0x17 | 0xa3 | 0x172 | 0x173) {
                        let add = particles::Add { angle, value: scale, ..Default::default() };
                        self.effects.native.add(kind, at, add);
                    } else {
                        self.effects.emit_emote(kind, at, angle, scale);
                    }
                }
            }
        }
    }

    /// CheckAddTransporterSpawnEffect 140b71680.
    fn show_respawn(&mut self, player: &Player) {
        let Some(index) = player.extra.respawn_index else { return };
        if self.world.tiles.get(index).is_some_and(|t| t.foreground == RESPAWN_TRANSPORTER) {
            let width = self.world.width as usize;
            let at = [(index % width) as f32 * 32. + 16., (index / width) as f32 * 32. + 32.];
            self.effects.native.add(0xfe, at, Default::default());
        }
    }

    fn punch(&mut self, player: &mut Player) {
        let rand = &mut self.effects.native.rand;
        let now_ms = self.now.as_millis() as u64;
        let mut shots = Vec::new();
        let action = player.pose.interaction.as_mut().filter(|a| !a.build);
        let starts = action.is_some_and(|a| !std::mem::replace(&mut a.begun, true));
        if starts {
            shots = weapon_punch::begin(player, self.items, rand, now_ms);
            clothing::area_items::punched(player);
            seat_details::punched(player, now_ms);
        }
        clothing::area_items::resize(player, self.world, self.tick);
        shots.extend(weapon_punch::update(player, rand, self.dt));
        clothing::timed::update(player, self.dt);
        clothing::animated::update(player, self.dt);
        clothing::mounts::pull(player, self.world, self.items, self.dt);
        clothing::own_pictures::update(player, self.world, self.dt, now_ms);
        let hurt = |at: [f32; 2]| {
            let tile = &self.world.tiles[interaction::index(self.world, tile_at(at)).ok()?];
            (tile.foreground != 0 || tile.background != 0).then_some(tile.damage.amount != 0)
        };
        if starts && !player.invisible {
            let kind = player.pose.interaction.as_ref().map_or(0, |a| a.weapon.kind);
            let spark = clothing::shots::point(player, kind).filter(|e| hurt(e.target).is_none());
            if let Some(emit) = spark {
                player.v2.emit(emit);
            }
        }
        clothing::aimed::update(player, starts, self.dt, hurt);
        clothing::kraken::update(player, starts, self.dt, |at| hurt(at).is_some());
        clothing::axe::update(player, starts, self.dt, hurt);
        for weapon_punch::Shot { kind, at, add } in shots {
            let puff = Puff { kind, at, angle: add.angle, value: add.value, value2: add.value2 };
            show_puff(self.effects, puff, add.hit);
        }
    }

    /// The hand of an avatar that builds, or punches without a weapon.
    fn move_hand(&mut self, player: &mut Player, [center, bottom]: [f32; 2]) {
        let [x, y] = self.effects.jitter();
        let [bob_x, bob_y] = self.effects.jitter().map(|v| (v + 16.) * 3. / 32. - 2.);
        for at in player.pose.update_hand(center, bottom, player.facing_left, self.dt, [x, y, bob_x, bob_y]) {
            self.effects.emit_build(at);
        }
    }

    /// The clothes that have a file of their own.
    fn dress(&mut self, player: &mut Player, respawned: bool) {
        let width = self.world.width as usize;
        let respawn = player.extra.respawn_index.map_or([0; 2], |i| [i % width, i / width]);
        let aimed = player.pose.interaction.as_ref().and_then(|action| {
            let tile = &self.world.tiles[interaction::index(self.world, tile_at(action.target)).ok()?];
            Some(if tile.foreground != 0 { tile.foreground } else { tile.background })
        });
        let scene = clothing::render::Scene {
            ms: self.now.as_millis() as u64,
            dt: self.tick,
            jump_key: player.local && self.input.jump,
            respawn: respawn.map(|v| v as f32 * 32. + 16.),
            respawned,
            aimed: aimed.unwrap_or_default(),
            dark_tile: crate::avatar::swimming::center_tile(self.world, player).is_some_and(|tile| tile.darkened(self.items)),
            ..Default::default()
        };
        let mut wardrobe = std::mem::take(&mut player.wardrobe);
        wardrobe.update(player, self.items, &scene);
        if let Some(detail) = self.social.details.get(&player.net_id) {
            for (id, text) in &detail.item_variables {
                wardrobe.set_variables(*id as u16, text);
            }
        }
        put_on(player, wardrobe, &mut self.effects.native);
    }

    /// What the other clothes, the body and a death leave in the world.
    fn show_clothes_effects(&mut self, player: &mut Player) {
        let clothes = player.effects.take().into_iter().chain(player.gear.take());
        for spawn in clothes.chain(player.body.take()).chain(player.deaths.take()) {
            if spawn.kind == 0x10c && !self.effects.trails.has(0x10c) {
                player.sound("audio/burn.wav");
            }
            if !self.effects.sparks.spawn(spawn) {
                self.effects.trails.spawn(spawn, &mut self.effects.native);
            }
        }
        let mut states = std::mem::take(&mut player.states);
        for (kind, at, add) in states.update(player, self.world, self.now, self.tick) {
            self.effects.native.add(kind, at, add);
        }
        player.states = states;
    }

    fn move_pet(&mut self, player: &mut Player) {
        let flags = self.flags_may_2019(player.net_id);
        player.body.may_2019 = flags;
        player.styles.pve = self.proto > 999_999;
        let no_fist_pet = flags & (1 << 4) != 0;
        let owner = pets::Owner::of(player, no_fist_pet);
        for puff in player.pet.update(&owner, self.items, self.tick) {
            // A shadow pet's trail follows its owner's pet.
            let hit = if puff.kind == 0x7f { player.net_id } else { 0 };
            show_puff(self.effects, puff, hit);
        }
        if let Some(detail) = self.social.details.get(&player.net_id) {
            for (id, text) in &detail.item_variables {
                player.pet.set_variables(*id as u16, text);
            }
        }
        player.v2.append(player.pet.take_effects());
    }

    fn touch_tiles(&mut self, player: &mut Player) {
        if !self.in_dungeon {
            hazards::process_center_tile(self.world, self.items, player, self.now, self.tile_sounds);
        }
        crate::avatar_details::bathe(self.world, player, self.now);
        self.step_effects.update(self.world, self.items, player, self.now, &mut self.effects.native);
        for emit in self.step_effects.emitters.update(self.world, player) {
            self.v2.add(emit);
        }
    }

    fn report_deaths(&mut self, player: &mut Player) {
        if let Some(tile) = player.contact_death.take() {
            if let Ok(index) = interaction::index(self.world, tile) {
                body_effects::touched_deadly(player, tile, self.world.tiles[index].foreground);
            }
            self.effects.deadly_tiles.push(tile);
            self.world.adventure.died();
            self.replies.sent(self.now);
            let [x, y] = tile;
            self.outgoing.text(&format!("action|respawn_spike\ntileX|{x}\ntileY|{y}\n"));
        }
        if std::mem::take(&mut player.extra.fell) {
            self.effects.deadly_tiles.extend(crate::tile_extras_view::tile_of_death(self.world, player));
        }
        if std::mem::take(&mut player.npc_death) {
            self.world.adventure.died();
            self.replies.sent(self.now);
            self.outgoing.text("action|respawn_spike\n");
        }
    }

    fn send_movement(&mut self, player: &mut Player) {
        // A dungeon sends inputs in place of movement packets.
        if self.in_dungeon {
            return;
        }
        // 5.63 AvatarPacketSender::OnUpdate 0x1404f2600: only 0x800 and the idle resend pass.
        if player.local && self.doors.using.holds_movement(player.freeze_state) && !player.skips_send_slot() {
            return;
        }
        // The other player's packets stand in for ours, except for what only we did.
        if self.mirrored.is_some() && player.local {
            if !player.state_is_urgent() {
                return;
            }
            player.send_now();
        }
        if let Some(packet) = player.packet_for_profile(self.now, self.profile) {
            self.outgoing.push_movement(packet, player.last_packet_reliable());
        }
    }
}

/// 5.63 ProcessFloor 0x1405176f0 asks on every update, and the game runs about 60 a second. A
/// faster display is held to that rate, but a frame that comes a little early keeps its request.
fn next_ghost_request(due: Duration, now: Duration) -> Duration {
    let gap = Duration::from_millis(16);
    due.max(now.saturating_sub(gap)) + gap
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ghost_block_requests_survive_uneven_frames_but_not_a_fast_display() {
        let asked = |frames: &[u64]| {
            let (mut now, mut due, mut count) = (Duration::from_secs(1), Duration::ZERO, 0);
            for micros in frames.iter().cycle().take(600) {
                now += Duration::from_micros(*micros);
                if due <= now {
                    due = next_ghost_request(due, now);
                    count += 1;
                }
            }
            count
        };
        assert_eq!(asked(&[17_400, 15_900, 16_700]), 600);
        // 144 Hz for 4.17 s.
        assert!((255..=265).contains(&asked(&[6_944])));
    }
}
