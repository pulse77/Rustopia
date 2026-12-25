//! The windows beside the dialogs: login rules, guides, World Lock Bank and auctions; and the
//! requests of the game's own menus.
use super::*;
use crate::{
    auction, auction_page, auction_view, card_battle, dialog_choices,
    guide_popups::{self, GuidePopups},
    login_prompts::{self, PlayerPointer},
    world_lock_storage::{Owner, WorldLockStorage},
};

impl Session {
    pub fn dialog_open(&self) -> bool {
        self.dialog.is_some()
            || self.auction.is_some()
            || self.auction_page.open()
            || self.login_prompts.open()
            || self.storage.is_open()
            || self.guide.is_open()
            || self.avatars.dungeon.start.is_open()
    }

    pub(super) fn tick_windows(&mut self, now: Duration) {
        match self.login_prompts.tick() {
            Ok(false) => {}
            Ok(true) => bump(&mut self.scene_revision),
            Err(error) => self.interaction_hint = error,
        }
        let (text, mut changed) = self.auction_page.tick(now, self.items.as_deref());
        if let Some(text) = text {
            self.outgoing.text(&text);
        }
        if let Some(dialog) = &mut self.dialog {
            let wearer = self.avatars.local().zip(self.items.as_deref());
            let worn = || wearer.map_or(Vec::new(), |(p, items)| dialog_choices::worn_groups(&p.looks(), items));
            changed |= self.dialog_choices.update(dialog, worn);
        }
        if let Some(auction::Window::Bid(bid)) = &mut self.auction {
            changed |= bid.tick(now);
        }
        changed |= self.avatars.dungeon.start.tick(now);
        if changed {
            bump(&mut self.scene_revision);
        }
    }

    /// Calls for these windows. Only the call that a login prompt answers with a dialog ends here.
    pub(super) fn window_call(&mut self, name: &[u8], slots: &Slots) -> Result<bool, String> {
        let (called, args) = (String::from_utf8_lossy(name), &slots[1..]);
        match self.login_prompts.receive(name, args, crate::network::fetch_picture) {
            Ok(Some(text)) => {
                self.request_dialog(text)?;
                return Ok(true);
            }
            Ok(None) => {}
            Err(error) => self.interaction_hint = error,
        }
        let user = self.avatars.local().and_then(|p| p.user_id);
        if let Err(error) = self.auction_page.receive(&called, args, self.clock, self.world.as_ref(), user) {
            self.log.event(format_args!("auction call ignored: {error}"));
        }
        if GuidePopups::CALLS.contains(&&*called) {
            match self.guide.receive(&called, args, self.dialog.is_some()) {
                Ok(todo) => _ = self.guide_do(todo),
                Err(error) => self.log.event(format_args!("guide call ignored: {error}")),
            }
        }
        if let Err(error) = self.storage.receive(&called, args) {
            self.log.event(format_args!("bank call ignored: {error}"));
        }
        if called == "OnEmoticonDataChanged"
            && let Some(Variant::String(table)) = &slots[2]
        {
            self.emoticons.set(&String::from_utf8_lossy(table));
        }
        // What a tile's figure says shows its emoticons too (5.43 `SetNPCMessage`).
        let mut spoken = args.to_vec();
        if called.contains("NPCMessage") {
            for slot in spoken.iter_mut().flatten() {
                if let Variant::String(text) = slot {
                    *text = self.emoticons.convert(&String::from_utf8_lossy(text)).into_bytes();
                }
            }
        }
        let touch = cfg!(any(target_os = "ios", target_os = "android"));
        let (now, proto) = (self.avatars.visual_time, self.proto());
        if let Some(line) = self.avatars.messages.receive(&called, &spoken, now, proto, touch) {
            self.push_console_line(line);
        }
        Ok(false)
    }

    /// Opens a dialog as if the server had asked for it.
    fn request_dialog(&mut self, text: Vec<u8>) -> Result<(), String> {
        let name = Variant::String(b"OnDialogRequest".to_vec());
        self.callback_for(-1, [Some(name), Some(Variant::String(text))])
    }

    /// The player's own mouse, for the windows only they may answer.
    pub fn login_pointer(&mut self, pointer: Option<&PlayerPointer>) {
        use login_prompts::{Release, TOO_LATE};
        let Some(pointer) = pointer else { return self.login_prompts.let_go() };
        let connected = !matches!(self.state, State::Failed(_) | State::Disconnected);
        match self.login_prompts.pointer(pointer, connected) {
            Some(Release::Send(text)) => self.outgoing.text(&text),
            Some(Release::TooLate) => self.interaction_hint = TOO_LATE.into(),
            None => {}
        }
    }

    /// After OK in Personal Settings.
    pub fn send_personal_settings(&mut self, save: &crate::save::Save) {
        for text in dialog_choices::personal_settings(save) {
            self.outgoing.text(&text);
        }
    }

    /// Carries out what the guide windows ask for. Returns a website to offer.
    pub fn guide_do(&mut self, todo: Vec<guide_popups::Do>) -> Option<String> {
        use guide_popups::Do;
        let mut link = None;
        for one in todo {
            match one {
                Do::Send(text) => self.outgoing.text(&text),
                Do::Join(name) => self.attempt(|s| s.join_world(&name)),
                Do::Link(url) => link = Some(url),
                Do::Dialog(text) => self.attempt(|s| s.request_dialog(text.into_bytes())),
                Do::Sound(file) => self.attempt(|s| s.queue_sound(file.as_bytes(), s.clock)),
            }
        }
        bump(&mut self.scene_revision);
        link
    }

    /// The server's camera lock, every frame.
    pub fn follow_guide_camera(&mut self) {
        self.avatars.locked_focus = self.guide.camera.focus();
        if let Some(zoom) = self.guide.camera.zoom(self.best_zoom()) {
            self.avatars.zoom = zoom;
        }
    }

    pub fn offers_security(&self) -> bool {
        self.guide.offers_security(self.has_grow_id, self.proto())
    }

    /// Something the player did in the World Lock Bank.
    pub fn storage_event(&mut self, event: impl FnOnce(&mut WorldLockStorage, &Owner) -> Vec<auction_page::Do>) {
        let Some(items) = self.items.as_deref() else { return self.storage.close() };
        let owner = Owner {
            inventory: &self.inventory,
            items,
            world: self.world.as_ref(),
            net_id: self.avatars.local().map(|p| p.net_id),
        };
        let todo = event(&mut self.storage, &owner);
        self.storage_do(todo);
    }

    pub(super) fn storage_do(&mut self, todo: impl IntoIterator<Item = auction_page::Do>) {
        for one in todo {
            self.page_do(one);
        }
        bump(&mut self.scene_revision);
    }

    fn page_do(&mut self, one: auction_page::Do) {
        match one {
            auction_page::Do::Send(text) => self.outgoing.text(&text),
            auction_page::Do::Join(name) => self.attempt(|s| s.join_world(&name)),
        }
    }

    /// A click in the auction search or on the auction buttons.
    pub fn auction_page_click(&mut self, click: auction_page::Click) {
        if let Some(one) = self.auction_page.click(click, self.clock, self.world.as_ref()) {
            self.page_do(one);
        }
        bump(&mut self.dialog_revision);
    }

    /// A click in the auction block's window. The price field's keyboard belongs to the caller.
    pub fn auction_click(&mut self, click: auction_view::Click) {
        use {auction::Window, auction_view::Click};
        let Some(window) = &mut self.auction else { return };
        let mut close = false;
        let text = match (click, window) {
            (Click::Close, window) => {
                close = true;
                window.close(self.world.as_ref())
            }
            (Click::Start, Window::Setup(setup)) => {
                let text = self.world.as_ref().and_then(|world| setup.start(world));
                close = text.is_some();
                text
            }
            (Click::Hours(hours), Window::Setup(setup)) if setup.enabled => {
                setup.hours = hours;
                None
            }
            (Click::PickItem, Window::Setup(setup)) if setup.enabled => {
                setup.picking = true;
                None
            }
            (Click::Bid(amount), Window::Bid(bid)) => bid.place(amount, self.clock),
            _ => None,
        };
        if let Some(text) = text {
            self.outgoing.text(&text);
        }
        if close {
            self.auction = None;
        }
        bump(&mut self.dialog_revision);
    }

    /// Windows pause14021df00 and inventory1401ff7ac request callbacks.
    pub fn hud_request(&mut self, action: &str) -> Result<(), String> {
        if self.state != State::WorldLoaded {
            return Err("No world is loaded.".into());
        }
        let modern = self.profile.modern();
        let text = match action {
            "respawn" if self.avatars.local().is_none() => return Ok(()),
            "respawn" => "action|respawn\n",
            "friends" if modern => "action|friends\ndelay|0\n",
            "friends" => "action|friends\n",
            "store" => "action|store\nlocation|bottommenu\n",
            "featured_gems" if modern => "action|storenavigate\nitem|main\nselection|gems_bundle06\n",
            "gem_store" => "action|store\nlocation|gem\n",
            "growid" => return self.request_grow_id(),
            "favourite" => return self.request_favourite(),
            "drop" | "trash" | "info" => return self.request_for_item(action),
            _ => return Err("Unknown world action".into()),
        };
        self.outgoing.text(text);
        Ok(())
    }

    fn request_favourite(&mut self) -> Result<(), String> {
        let Some(items) = self.items.as_deref() else { return Ok(()) };
        match self.inventory.request_favourite(self.clock, items) {
            Some(text) => self.outgoing.text(&text),
            // 140769110 plays this when the request is refused.
            None => self.queue_sound(b"audio/cant_place_tile.wav", self.clock)?,
        }
        Ok(())
    }

    fn request_for_item(&mut self, action: &str) -> Result<(), String> {
        let id = self.inventory.selected;
        let count = self.inventory.quantity(id);
        if count == 0 {
            return Err("Select an item first.".into());
        }
        if action == "info" {
            self.outgoing.text(&format!("action|info\n|itemID|{id}\n|count|{count}\n"));
            return Ok(());
        }
        if matches!(id, FIST | WRENCH) {
            return Err("This tool cannot be dropped or trashed.".into());
        }
        // 14076db97: a card in play stays in the hand.
        let fighting = self.avatars.local_id.is_some_and(|id| self.avatars.card_battles.contains(id));
        if action == "drop" && fighting && card_battle::is_card(id) {
            return self.queue_sound(b"audio/cant_place_tile.wav", self.clock);
        }
        self.outgoing.text(&format!("action|{action}\n|itemID|{id}\n"));
        Ok(())
    }
}
