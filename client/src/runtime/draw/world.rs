//! The world page: its HUD, everything that moves in it, and the texts on top.
use crate::avatar::{Camera, Players};
use crate::inventory::Inventory;
use crate::items::ItemDatabase;
use crate::render::{Canvas, WHITE};
use crate::runtime::client::Client;
use crate::emoticons::Emoticons;
use crate::swear_filter::SwearFilter;
use crate::world::World;
use crate::world_hud::Hud;
use crate::world_view::{HiddenCaptions, WorldRenderer};
use crate::{auction_page, darkness, dungeon_view, party_ui, server_messages, tile_machines, world_music};

/// Shown where a Fishgotchi gains a level.
const LEVEL_UP_PARTICLE: i32 = 0x2e;

/// One frame of the drawn world.
struct Step<'a> {
    world: &'a World,
    items: &'a ItemDatabase,
    inventory: &'a Inventory,
    swear: &'a SwearFilter,
    emoticons: &'a Emoticons,
    camera: Camera,
    size: [f32; 2],
    dt: f32,
    /// The graphics setting.
    detail: f32,
    hidden: HiddenCaptions,
}

impl Client {
    /// Copies what the HUD shows out of the session.
    pub fn update_hud(&mut self) {
        let messages = self.connection.as_mut().map(|c| &mut c.session.avatars.messages);
        let closes_chat = messages.is_some_and(|m| std::mem::take(&mut m.close_chat));
        let connection = self.connection.as_ref();
        let session = connection.map(|connection| &connection.session);
        let hud = &mut self.hud;
        hud.gems = session.map_or(0, |session| session.gem_counter.shown());
        hud.pearls = session.filter(|session| session.shows_pearls).map(|session| session.pearls);
        hud.slow = connection.is_some_and(|connection| connection.session.replies.icon_visible(connection.clock()));
        hud.level = session.and_then(|session| session.stats.level);
        let emoticons = session.map(|session| &session.emoticons);
        if let Some(emoticons) = emoticons.filter(|all| **all != hud.emoticons) {
            hud.emoticons = emoticons.clone();
        }
        hud.has_grow_id = session.is_some_and(|session| session.has_grow_id);
        hud.authenticated = self.auth_account_mode && self.auth.state.is_authenticated();
        let mode = session.map(|session| session.screen_mode).unwrap_or_default();
        if closes_chat {
            hud.chat_open = false;
        }
        if mode != hud.mode {
            hud.mode = mode;
            if mode.resets_panels() {
                hud.chat_open = false;
                hud.inventory_y = Hud::default().inventory_y;
            }
        }
    }

    pub fn draw_world(
        &mut self,
        canvas: &mut Canvas,
        dt: f32,
        #[cfg(feature = "mod-menu")] mods: &mut crate::mod_menu::ModMenu,
    ) {
        let Some(connection) = &mut self.connection else { return };
        let session = &mut connection.session;
        let (Some(world), Some(items)) = (&session.world, &session.items) else { return };
        #[cfg(feature = "mod-menu")]
        let shown = mods.view_world(world);
        #[cfg(feature = "mod-menu")]
        let world = &*shown;
        let size = [canvas.width as f32, canvas.height as f32];
        let camera = WorldRenderer::camera_with_hud(world, items, &session.avatars, size, &self.hud);
        self.world_renderer.icons = crate::small_details::IconState {
            clock: session.avatars.visual_time,
            skin: session.avatars.local().map_or(0, |player| player.skin),
        };
        let detail = self.settings.graphic_detail;
        let (inventory, swear, emoticons) = (&session.inventory, &session.swear, &session.emoticons);
        let hidden = HiddenCaptions {
            player_text: self.hud.hide_player_text,
            billboards: self.hud.hide_billboards,
        };
        let step = Step { world, items, inventory, swear, emoticons, camera, size, dt, detail, hidden };
        animate(&mut self.world_renderer, &mut session.avatars, &step);

        let (assets, cache) = (&self.media_config.assets, &self.media_config.cache);
        let titles = session.avatars.titles.files();
        let art = [server_messages::ARROW].into_iter().chain(auction_page::ART).chain(dungeon_view::ART);
        for name in art.chain(party_ui::ART).chain(titles.iter().map(String::as_str)) {
            self.resources.load_art(name, assets, cache);
        }
        self.world_renderer.load_effects(&session.avatars.v2, assets, cache);
        self.console.resize(&self.resources, &self.selector.log, [canvas.width, canvas.height]);
        let camera = self.world_renderer.draw_with_hud(
            canvas,
            &self.resources,
            world,
            items,
            &session.avatars,
            &session.inventory,
            &self.hud,
            &self.console.rows,
        );
        #[cfg(feature = "mod-menu")]
        if let (Some((door, at)), Some(items)) = (mods.door_preview(&camera), &connection.session.items) {
            self.world_renderer.draw_faint_item(canvas, items, door, at);
        }
        #[cfg(feature = "mod-menu")]
        mods.draw_world(canvas, &self.resources, connection, camera);
        self.draw_over_world(canvas, camera);
    }

    /// Texts on tiles, speech bubbles, the door's message, the trade and the hint line.
    fn draw_over_world(&self, canvas: &mut Canvas, camera: Camera) {
        let Some(session) = self.session() else { return };
        let (resources, opacity) = (&self.resources, self.settings.bubble_opacity);
        // Tile texts join the front of the list, so bubbles draw over them.
        for ([x, y], bubble) in session.visible_tile_texts() {
            let anchor = camera.project([x as f32 * 32. + 16., y as f32 * 32.]);
            canvas.talk_bubble(resources, anchor, &bubble, opacity);
        }
        for (actor, bubble) in session.visible_bubbles() {
            if let Some(player) = session.avatars.actors.get(&actor) {
                let anchor = camera.project([player.position[0] + player.size[0] / 2., player.position[1]]);
                canvas.talk_bubble(resources, anchor, &bubble, opacity);
            }
        }
        session.draw_door_message(canvas, resources);
        if (session.trading() || session.trade_closing()) && !self.hud.menu_open {
            session.draw_trade(canvas, resources, &self.hud, &self.world_renderer);
        }
        let banner = session.trading() && session.trade_banner().is_some();
        if !session.interaction_hint.is_empty() && !banner {
            canvas.label(resources, &session.interaction_hint, 16., 62., 16., WHITE, true);
        }
    }
}

/// Moves everything that the renderer animates by itself, and starts the effects it asks for.
fn animate(renderer: &mut WorldRenderer, players: &mut Players, step: &Step) {
    let &Step { world, items, inventory, swear, emoticons, camera, size, dt, detail, hidden } = step;
    crate::world_details::settle_layers(players);
    renderer.weather.day = players.server_clock.seconds(players.visual_time);
    renderer.advance_sky(dt, detail, world, &camera, size);
    renderer.fish.advance(dt, world, items);
    let forced = crate::sound::forced_music();
    renderer.music.wings(players, world, forced, dt);
    renderer.advance_captions(world, items, players, (swear, emoticons), hidden);
    renderer.darkness.advance(&darkness::Input {
        dt,
        detail,
        ms: players.visual_time.as_millis() as u64,
        world,
        db: items,
        player: players.local(),
        inventory,
        camera,
        size,
    });
    for player in players.actors.values_mut() {
        for at in std::mem::take(&mut player.deaths.fires) {
            renderer.darkness.flash(world, at);
        }
    }
    let ms = players.visual_time.as_millis() as u32;
    let input = tile_machines::Input { dt, ms, world, db: items, darkness: &renderer.darkness, camera, size };
    let view = tile_machines::visible(&input);
    let scene = world_music::Scene { dt, ms, world, db: items, players, view, forced };
    renderer.music.advance(&scene);
    renderer.music.take_changes().into_iter().for_each(world_music::play);
    let scents = renderer.machines.advance(&input);
    let started = renderer.emitters.advance(&input, &players.actors);
    renderer.emitters.show(&mut players.v2, started, ms);
    let wanted = renderer.tile_files.advance(&input, &players.actors);
    renderer.tile_files.show(&mut players.v2, wanted);
    for at in scents {
        players.effects.native.add(tile_machines::INCENSE_PARTICLE, at, Default::default());
    }
    let deaths = std::mem::take(&mut players.effects.deadly_tiles);
    for (kind, at, add) in renderer.extras.advance(dt, ms, world, players, &deaths) {
        players.effects.native.add(kind, at, add);
    }
    for at in renderer.fish.take_level_ups() {
        players.effects.native.add(LEVEL_UP_PARTICLE, at, Default::default());
    }
}
