//! Clicks on the world's HUD: inventory, trade boxes, chat and the menu's requests.
use super::client::Client;
use crate::inventory::{FIST, WRENCH};

impl Client {
    pub fn select_item(&mut self, id: u16, now: f32) {
        let Some(connection) = &mut self.connection else { return };
        let (session, hud) = (&mut connection.session, &mut self.hud);
        if session.trading() {
            // An item is offered by clicking an empty box of the trade window.
            hud.selection_source = None;
            session.inventory.selected = id;
            hud.selected(id, session.items.as_deref());
            return;
        }
        // Another click on the held fist or wrench in a quick slot swaps the two.
        let again = session.inventory.selected == id && hud.selection_source.is_some_and(|(_, quick)| quick);
        let id = match id {
            FIST if again => WRENCH,
            WRENCH if again => FIST,
            id => id,
        };
        if !session.select_item(id).unwrap_or(false) {
            return;
        }
        if let Some((anchor, quick)) = hud.selection_source.take()
            && !(quick && matches!(id, FIST | WRENCH))
            && let Some(item) = session.item(id)
        {
            hud.show_selection(item, anchor, now);
        }
        hud.selected(id, session.items.as_deref());
    }

    pub fn scroll_inventory(&mut self, rows: i32) {
        let Some(connection) = &self.connection else { return };
        let limit = self.hud.last_inventory_row(&connection.session.inventory);
        self.inventory_page = self.inventory_page.min(limit).saturating_add_signed(rows as isize).min(limit);
        self.hud.inventory_page = self.inventory_page;
    }

    /// Offers the held item, or shows the name of the partner's.
    pub fn press_partner_box(&mut self, id: u16, now: f32) {
        let source = self.hud.selection_source.take();
        if let Some(connection) = &mut self.connection
            && connection.session.trade_partner_box(id)
            && let Some((anchor, _)) = source
            && let Some(item) = connection.session.item(id)
        {
            self.hud.show_selection(item, anchor, now);
        }
    }

    pub fn send_chat(&mut self) {
        let Some(connection) = &mut self.connection else { return };
        match connection.session.send_chat(&self.hud.chat_text) {
            Ok(_) => {
                self.hud.chat_text.clear();
                self.hud.chat_open = false;
            }
            Err(error) => self.message = Some(error),
        }
    }

    /// Sends a chat command. A refusal shows as a hint.
    pub fn send_command(&mut self, command: &str) {
        if let Some(session) = self.session_mut() {
            session.attempt(|session| session.send_chat(command));
        }
    }

    /// Asks the server for something from the HUD or the pause menu.
    pub fn request(&mut self, name: &str) {
        match self.session_mut().map(|session| session.hud_request(name)) {
            Some(Ok(())) => self.selector.log.push(format!("Requested {name}.")),
            Some(Err(error)) => self.message = Some(error),
            None => {}
        }
    }
}
