//! The store: its buttons and the motion of its pages.
use super::client::Client;
use crate::network::Session;
use crate::{store, store_motion, store_records};

impl Client {
    pub fn shop(&self) -> Option<&store::Store> {
        self.session()?.dialog.as_ref()?.shop.as_deref()
    }

    pub fn shop_mut(&mut self) -> Option<&mut store::Store> {
        self.session_mut()?.dialog.as_mut()?.shop.as_deref_mut()
    }

    /// Moves the shop's animations and its gliding page by one frame.
    pub fn advance_shop(&mut self, now: f32, dt: f32, [w, h]: [f32; 2]) -> Option<store_motion::Sound> {
        let new_page = std::mem::take(&mut self.shop_new_page);
        let session = self.connection.as_ref().map(|connection| &connection.session);
        let shop = session.and_then(|s| Some((s.dialog.as_ref()?.shop.as_deref()?, s.purse())));
        let mut moving = false;
        if let Some((shop, _)) = shop.filter(|(shop, _)| !shop.popup_open()) {
            let limit = store::scroll_limit(shop, &self.resources, w, h);
            moving = self.shop_drag.update(&mut self.dialog_view.scroll, limit, dt);
        }
        let scroll = self.dialog_view.scroll;
        let sound = self.shop_motion.update(shop.map(|(shop, purse)| (shop, purse, scroll)), new_page, now);
        moving |= self.shop_motion.moving()
            || shop.is_some_and(|(shop, _)| shop.extra.moving(self.shop_motion.view().page_ms));
        self.dirty |= moving;
        sound
    }

    pub fn close_store_popup(&mut self) {
        if let Some(shop) = self.shop_mut() {
            shop.close_popup();
        }
    }

    pub fn open_store_tab(&mut self, index: usize) {
        if let Some(page) = self.shop().and_then(|shop| shop.tab_page(index)).map(str::to_owned) {
            self.ask_store(|session| session.browse_store(&page));
        }
    }

    pub fn press_store_item(&mut self, index: usize) {
        match self.shop_mut().map(|shop| shop.click(index)) {
            Some(store::Click::Dialog(name)) => self.ask_store(|session| session.store_dialog(&name)),
            Some(store::Click::Page(page)) => self.ask_store(|session| session.browse_store(&page)),
            // Money purchases stay outside the game: offer the page, never pay.
            Some(store::Click::Url(url)) if !url.chars().any(char::is_control) => {
                self.ask_website("Open the store purchase page?", url);
            }
            _ => {}
        }
    }

    /// A button of `store_records`.
    pub fn press_store_extra(&mut self, index: usize) {
        use store_records::{Click, Records};
        match self.shop().map(|shop| shop.extra.click(index)) {
            Some(Click::Page(text)) => self.ask_store(|session| session.store_action(&text)),
            Some(Click::Dialog(name)) => self.ask_store(|session| {
                let Some(text) = Records::dialog_packet(&name) else { return Ok(()) };
                session.store_action(&text)?;
                if let Some(shop) = session.dialog.as_mut().and_then(|dialog| dialog.shop.as_mut()) {
                    shop.details.answered = true;
                }
                Ok(())
            }),
            Some(Click::None) => self.message = None,
            None => {}
        }
    }

    /// OnStoreBuyConfirm: `action|buy` with the product's code.
    pub fn buy_from_store(&mut self) {
        if let Some(code) = self.shop().and_then(|shop| shop.chosen()).map(|product| product.code.clone()) {
            self.ask_store(|session| session.browse_store(&code));
        }
        if let Some(shop) = self.shop_mut() {
            shop.selected = None;
        }
    }

    /// Sends a request from the store. The message shows only if that fails.
    fn ask_store(&mut self, request: impl FnOnce(&mut Session) -> Result<(), String>) {
        if let Some(connection) = &mut self.connection {
            self.message = request(&mut connection.session).err();
        }
    }
}
