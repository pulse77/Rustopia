//! The world's NPCs, and the particles that move along with them.
use super::effects::queue_at;
use super::*;
use crate::{
    npc_effects,
    npcs::{Event, Touch, Victim},
    particle_v2, particles,
};

impl Session {
    /// HandleNPCEvent (5.43 140bb3600, 5.63 140550390).
    pub(super) fn npc_event(&mut self, header: &[u8], extension: &[u8], now: Duration) -> Result<(), String> {
        let event = Event::read(header)?;
        if event.event == 5 {
            self.hit_by_npc(&event);
            return Ok(());
        }
        let proto = self.options.server_proto;
        // CheckServerProtocol: the thanksgiving types (16-18) need protocol 179.
        if event.event == 2 && proto < 179 && matches!(event.npc.kind, 16..=18) {
            return Ok(());
        }
        let (Some(world), Some(items)) = (&mut self.world, &self.items) else { return Ok(()) };
        let Some(info) = &mut world.serialization else { return Ok(()) };
        if event.event == 0 {
            info.npcs.load(extension)?;
        } else {
            for emit in npc_effects::emitters(&event, &info.npcs, self.avatars.local()) {
                self.avatars.v2.add(emit);
            }
            let (width, height, tiles) = (world.width as f32, world.height as f32, &mut world.tiles);
            info.npcs.receive(event, &mut self.avatars.effects.native, |at| {
                let [x, y] = at.map(|v| (v / 32.).floor());
                if x < 0. || y < 0. || x >= width || y >= height {
                    return false;
                }
                let tile = &mut tiles[(y * width + x) as usize];
                let blaster = items.records.get(tile.foreground as usize).is_some_and(|i| i.action == 93);
                if blaster {
                    crate::hazards::set_effect_timer(tile, 1000, now);
                }
                blaster
            });
        }
        // OnSetNpcXMLIndexes 140b0d6a0 hands its string to StringIndexMap::SortIndexFromServer.
        let names = match self.server.last("OnSetNpcXMLIndexes") {
            Some([Variant::String(names), ..]) => names.as_slice(),
            _ => &[],
        };
        if info.npcs.name(names, proto) {
            bump(&mut self.scene_revision);
        }
        Ok(())
    }

    fn hit_by_npc(&mut self, event: &Event) {
        let Some(player) = self.avatars.actors.get_mut(&event.npc.a) else { return };
        if event.npc.kind == 1 {
            self.avatars.effects.native.add(0xcc, player.center_point(), Default::default());
        }
        if npc_effects::receive(&mut player.pose, event.npc.kind, event.npc.id)
            && self.avatars.local_id == Some(event.npc.a)
        {
            player.killed_by_npc();
        }
    }

    /// ClientNPCList::HandlePlayerPunch: the packet to send when an NPC takes the punch.
    pub(super) fn punch_npc(&self, at: [f32; 2]) -> Option<Vec<u8>> {
        let npcs = &self.world.as_ref()?.serialization.as_ref()?.npcs;
        let p = self.avatars.local()?;
        npcs.punch(at, [p.position, p.center_point()], [p.clothing[5], p.clothing[6]], p.extra.punch_type.into())
    }

    pub(super) fn tick_npcs_and_particles(&mut self, dt: f32) {
        if self.world.is_none() || self.items.is_none() {
            return;
        }
        let (touches, emits) = self.tick_npcs(dt);
        self.tick_particles(dt);
        self.tick_v2_particles(dt, emits);
        let Some(player) = self.avatars.local_mut() else { return };
        for touch in touches {
            match touch {
                Touch::Deadly => player.killed_by_npc(),
                Touch::Bump(from) => player.growga_bump(from),
            }
        }
    }

    /// Moves the NPCs. Returns how they touched the player, and the particles they start.
    fn tick_npcs(&mut self, dt: f32) -> (Vec<Touch>, Vec<particle_v2::Emit>) {
        let (Some(world), Some(items)) = (&mut self.world, &self.items) else { return Default::default() };
        let victim = self.avatars.local().map(|p| {
            let tile = crate::hazards::center_tile(world, p.position, p.size)
                .and_then(|i| items.records.get(world.tiles[i].foreground as usize));
            let invisible_mod = (p.extra.is_mod || p.extra.is_super_mod) && p.state[0] & 1 != 0;
            Victim {
                center: p.center_point(),
                position: p.position,
                size: p.size,
                vulnerable: !invisible_mod && !p.dead && tile.is_some_and(|t| t.id != 6),
            }
        });
        let Some(info) = &mut world.serialization else { return Default::default() };
        let touches = info.npcs.tick(dt, victim, &mut self.avatars.effects.native);
        (touches, std::mem::take(&mut info.npcs.1))
    }

    fn tick_particles(&mut self, dt: f32) {
        let (Some(world), Some(items)) = (&self.world, &self.items) else { return };
        let (actors, local) = (&self.avatars.actors, self.avatars.local_id);
        let solid = |at: [f32; 2]| {
            let [x, y] = at.map(|v| (v / 32.).floor());
            if x < 0. || y < 0. || x >= world.width as f32 || y >= world.height as f32 {
                return true;
            }
            let index = y as usize * world.width as usize + x as usize;
            let kind = world.tiles.get(index).and_then(|t| items.records.get(t.foreground as usize));
            kind.is_none_or(|item| {
                crate::avatar::collides_ignoring_one_way(world, index, item.collision_type, None).unwrap_or(true)
            })
        };
        let native = &mut self.avatars.effects.native;
        native.tick(
            dt,
            &particles::Scene {
                player: &|id| actors.get(&id).map(|p| (p.center_point(), p.facing_left)),
                hold: &|id| actors.get(&id).map(crate::weapon_punch::hold),
                offset: &|id| actors.get(&id).map_or([0.; 2], |p| [0., crate::avatar_render::body_lift(p)]),
                solid: &solid,
                camera: self.view.map_or([1024., 768.], |v| [v[2] - v[0], v[3] - v[1]]),
                speed: &|id| actors.get(&id).map(|p| p.velocity),
                feet: &|id| actors.get(&id).map(|p| p.position[1] + p.size[1]),
                water: &|at| {
                    let [x, y] = at.map(|v| (v / 32.).floor());
                    let inside = x >= 0. && y >= 0. && x < world.width as f32 && y < world.height as f32;
                    let tile = world.tiles.get(y as usize * world.width as usize + x as usize);
                    inside && tile.is_some_and(|t| t.flags & crate::tile_visuals::WATER != 0)
                },
                world: [world.width, world.height].map(|v| v as f32 * 32.),
                local: local.and_then(|id| actors.get(&id)).map(|p| p.position),
            },
        );
        for (file, at) in std::mem::take(&mut native.sounds) {
            queue_at(&mut self.positioned_sounds, file, at);
        }
        let note = |file| crate::world_music::Note { file, loudness: 1. };
        self.notes.extend(std::mem::take(&mut native.music).into_iter().map(note));
        if std::mem::take(&mut native.flash) {
            self.avatars.pet_battles.flash = Some(self.clock);
        }
        for at in crate::small_details::smoke(native.iter(), dt) {
            self.avatars.v2.add(crate::particle_v2::Emit::new(0xff, at));
        }
        for (at, smell) in std::mem::take(&mut native.smells) {
            self.smelled(at, smell);
        }
    }

    /// The first player at this place notices the smell.
    fn smelled(&mut self, at: [f32; 2], smell: particles::Smell) {
        use particles::Smell;
        let reached = self.avatars.actors.values_mut().find(|p| {
            (0..2).all(|i| (p.position[i]..=p.position[i] + p.size[i]).contains(&at[i]))
        });
        let Some(p) = reached else { return };
        // 14050dd10: two items keep their own face.
        let shows = p.looks()[4] != 0xbea && p.looks()[0] != 0x122c;
        match smell {
            Smell::Good if shows => p.pose.mood = crate::emotes::Mood { kind: 1, left: 0.5 },
            Smell::Bad(from) if shows && from != Some(p.net_id) => {
                p.pose.mood = crate::emotes::Mood { kind: 3, left: 0.5 };
            }
            Smell::ReallyGood(from) if from != p.net_id && p.pose.emote() != Some(crate::emotes::Emote::Yes) => {
                p.pose.act(b"yes");
            }
            _ => {}
        }
    }

    fn tick_v2_particles(&mut self, dt: f32, emits: Vec<particle_v2::Emit>) {
        let details = &self.social.details;
        let shown = self.avatars.actors.values().filter(|p| !p.invisible && !p.dead);
        let wearers: Vec<_> = shown
            .map(|p| {
                let tea = details.get(&p.net_id).is_some_and(|d| d.tea_soaked);
                crate::balloon_warz::Wearer::new(p, tea)
            })
            .collect();
        let v2 = &mut self.avatars.v2;
        v2.items = self.items.clone();
        self.avatars.balloon_warz.advance(v2, &wearers);
        for (id, player) in &mut self.avatars.actors {
            v2.collect(*id, &mut player.v2);
        }
        for emit in emits {
            v2.add(emit);
        }
        v2.advance(dt);
        for (kind, at, angle, value) in std::mem::take(&mut v2.older) {
            self.avatars.effects.native.add(kind, at, particles::Add { angle, value, ..Default::default() });
        }
        for (file, at) in std::mem::take(&mut v2.sounds) {
            queue_at(&mut self.positioned_sounds, file, at);
        }
    }
}
