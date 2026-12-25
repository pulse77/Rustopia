//! The windows that cover the world.
use crate::render::{Action, Canvas, Hit, Rect, WHITE};
use crate::runtime::client::Client;
use crate::store::{self, Store};
use crate::{
    auction, auction_page, auction_view, daily_reward::Part, dialog_view, login_prompts, network::Session,
    store_details, world_lock_storage,
};
use std::time::{SystemTime, UNIX_EPOCH};

impl Client {
    /// The auction page or its buttons, the guide and the World Lock storage.
    pub fn draw_popups(&mut self, canvas: &mut Canvas, now: f32) {
        let Some(connection) = &mut self.connection else { return };
        let session = &mut connection.session;
        let Some(items) = &session.items else { return };
        let world = session.world.as_ref();
        let scene = auction_page::Scene { items, world, unix: unix_time(), time: now, device: 1. };
        let mut icon = |c: &mut Canvas, id, rect| self.world_renderer.draw_item(c, items, id, rect);
        let hud = &self.hud;
        let page = &mut session.auction_page;
        if page.open() {
            canvas.hits.clear();
            let clicks = page.draw_window(canvas, &self.resources, &scene, &mut icon);
            add_hits(canvas, clicks, Action::AuctionPage);
        } else if world.is_some() && !hud.menu_open && !hud.chat_open && hud.mode.shows(Part::EventButtons) {
            let clicks = page.draw_buttons(canvas, &self.resources, &scene, &mut icon);
            add_hits(canvas, clicks, Action::AuctionPage);
        }
        // The question about a website replaces the window until it is answered.
        if session.guide.is_open() && self.message.is_none() {
            for name in session.guide.art() {
                self.resources.load_art(&name, &self.media_config.assets, &self.media_config.cache);
            }
            canvas.hits.clear();
            let clicks = session.guide.draw(canvas, &self.resources, now);
            add_hits(canvas, clicks, Action::Guide);
        }
        if session.storage.is_open() {
            let locks = world_lock_storage::backpack_locks(&session.inventory, items);
            canvas.hits.clear();
            let clicks = session.storage.draw(canvas, &self.resources, &scene, locks, &mut icon);
            add_hits(canvas, clicks, Action::Storage);
        }
        let dungeon = &mut session.avatars.dungeon.start;
        if dungeon.is_open() {
            for name in dungeon.art() {
                self.resources.load_art(&name, &self.media_config.assets, &self.media_config.cache);
            }
            canvas.hits.clear();
            let clicks = dungeon.draw(canvas, &self.resources, &scene, &mut icon);
            add_hits(canvas, clicks, Action::DungeonStart);
        }
    }

    /// The server's dialog, its store or its auction. A closed store still fades out.
    pub fn draw_dialog(&mut self, canvas: &mut Canvas, now: f32) {
        let Some(session) = self.session() else { return };
        let resources = &self.resources;
        if session.picking_item() {
            let text = "Select an item from your inventory  -  Esc to go back";
            canvas.label(resources, text, 16., 92., 20., WHITE, true);
        } else if session.auction.is_some() && session.items.is_some() {
            self.draw_auction(canvas, now);
        } else if let Some(dialog) = &session.dialog {
            if let Some(shop) = &dialog.shop {
                self.draw_store(canvas, session, shop);
                return;
            }
            dialog_view::draw(canvas, resources, dialog, &self.dialog_view, now, |canvas, id, rect| {
                if let Some(items) = &session.items {
                    self.world_renderer.draw_item(canvas, items, id, rect);
                }
            });
        } else if let Some((ghost, view)) = self.shop_motion.closing() {
            without_hits(canvas, |canvas| {
                store::draw(canvas, resources, &ghost.store, ghost.purse, ghost.scroll, &view);
            });
        }
    }

    fn draw_auction(&mut self, canvas: &mut Canvas, now: f32) {
        let Some(connection) = &mut self.connection else { return };
        let session = &mut connection.session;
        let (Some(window), Some(items)) = (&session.auction, &session.items) else { return };
        let scene = auction_view::Scene {
            items,
            config: auction::Config::get(),
            texts: auction::Texts::get(),
            unix: unix_time(),
            time: now,
            typing: self.auction_typing,
        };
        let icon = |c: &mut Canvas, id, rect| self.world_renderer.draw_item(c, items, id, rect);
        canvas.hits.clear();
        let scroll = &mut session.auction_scroll;
        let clicks = auction_view::draw(canvas, &self.resources, window, &scene, 1., scroll, icon);
        add_hits(canvas, clicks, Action::Auction);
    }

    fn draw_store(&self, canvas: &mut Canvas, session: &Session, shop: &Store) {
        let resources = &self.resources;
        let view = self.shop_motion.view();
        let icons = store::draw(canvas, resources, shop, session.purse(), self.dialog_view.scroll, &view);
        if let Some(items) = &session.items {
            for icon in icons.iter().filter(|_| !shop.popup_open()) {
                canvas.clip = Some(icon.clip);
                let kind = items.records.get(usize::from(icon.id)).map(|item| item.action);
                let rect = icon
                    .border
                    .map_or(icon.rect, |border| store_details::draw_box(canvas, resources, border, kind, icon.rect));
                self.world_renderer.draw_item(canvas, items, icon.id, rect);
            }
            canvas.clip = None;
        }
        if let Some((ghost, popup)) = self.shop_motion.popup_closing() {
            without_hits(canvas, |canvas| {
                store::draw_popup(canvas, resources, &ghost.store, ghost.purse, popup);
            });
        }
    }

    pub fn draw_login_prompts(&mut self, canvas: &mut Canvas, now: f32) {
        let Some(connection) = &mut self.connection else { return };
        let prompts = &mut connection.session.login_prompts;
        if !prompts.open() {
            return;
        }
        for name in login_prompts::ART {
            self.resources.load_art(name, &self.media_config.assets, &self.media_config.cache);
        }
        canvas.hits.clear();
        prompts.draw(canvas, &self.resources, now);
    }
}

/// Makes the spots of a window clickable.
fn add_hits<Click>(canvas: &mut Canvas, clicks: Vec<(Rect, Click)>, action: fn(Click) -> Action) {
    canvas.hits.extend(clicks.into_iter().map(|(rect, click)| Hit { rect, action: action(click) }));
}

/// Draws something that fades out: it can no longer be clicked.
fn without_hits(canvas: &mut Canvas, draw: impl FnOnce(&mut Canvas)) {
    let hits = std::mem::take(&mut canvas.hits);
    draw(canvas);
    canvas.hits = hits;
}

/// Seconds since 1970, for the auctions' countdowns.
fn unix_time() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_secs() as i64)
}
