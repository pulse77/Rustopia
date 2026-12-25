//! What each button, key and command does.
use super::client::Client;
use crate::render::{self, Action, Page};
use crate::{guide_popups, network::State};

impl Client {
    /// Carries out one action.
    pub fn action(&mut self, action: Action, now: f32) {
        self.dirty = true;
        match action {
            Action::Quit => {
                self.quit_server();
                self.quitting = true;
            }
            Action::LaunchLink => self.confirm(now),

            // Menus
            Action::Page(Page::Title) if self.world_options => self.return_to_world(),
            Action::Page(page) => self.navigate(page, now),
            Action::Field(field) => {
                self.focused = Some(field);
                self.selected = false;
            }
            Action::Toggle(index) => {
                if let Some(toggle) = self.toggles.get_mut(index) {
                    *toggle = !*toggle;
                }
            }
            // Dragged; see `input`.
            Action::Slider(_) => {}
            Action::Play => self.press_play(now),
            Action::AgeConfirm => self.confirm_age(now),
            Action::PersonalToggle(index) => {
                if let Some(flag) = self.secondary.parental_flags.get_mut(index) {
                    *flag = !*flag;
                }
            }
            Action::PrivacyToggle => self.secondary.privacy = !self.secondary.privacy,
            Action::UnlockPersonal => self.unlock_personal(),
            Action::PersonalApply => self.apply_personal(now),
            Action::Link(url) => self.ask_website("Launch your browser to open this website?", url.into()),
            // 5.63 on-quit / Escape: ExitPopup (140b393ed).
            Action::QuitPrompt => self.ask(render::QUIT_MESSAGE.into(), render::CONFIRM_QUIT.into()),
            // 5.63 on-logout asks first (LogoutPopup, 140b39f7d).
            Action::Logout => self.ask(render::LOGOUT_MESSAGE.into(), render::CONFIRM_LOGOUT.into()),
            Action::CloseMessage => self.close_message(now),

            // Server and account
            Action::TargetMenu => {
                self.focused = None;
                self.target_open = !self.target_open;
            }
            Action::SelectTarget(live) => self.select_target(live),
            Action::GrowId => self.toggle_account(),
            Action::Connect => self.press_connect(),
            Action::WebSignIn => self.press_web_sign_in(),
            Action::AuthCancel => self.cancel_sign_in(now),

            // Choosing a world
            Action::EnterWorld => self.enter_world(),
            Action::WorldPage(page) => self.selector.page = page,
            Action::RecentWorld(index) => self.press_world_button(index, now),

            // Dialogs
            Action::DialogCancel => self.cancel_dialog(),
            Action::DialogSubmit => self.close_dialog(true),
            Action::DialogInput(index) => self.focus_dialog_input(index),
            Action::DialogButton(index) => self.press_dialog_button(index),
            Action::DialogCheckbox(index) => self.toggle_dialog_checkbox(index),

            // Store
            Action::StoreClosePopup => self.close_store_popup(),
            Action::StoreTab(index) => self.open_store_tab(index),
            Action::StoreItem(index) => self.press_store_item(index),
            Action::StoreExtra(index) => self.press_store_extra(index),
            Action::StoreBuy => self.buy_from_store(),

            // Other windows over the world
            // The auction window handles its own clicks.
            Action::Auction(_) => {}
            Action::AuctionPage(click) => {
                if let Some(session) = self.session_mut() {
                    session.auction_page_click(click);
                }
            }
            Action::Storage(click) => {
                if let Some(session) = self.session_mut() {
                    session.storage_event(|storage, owner| storage.click(click, owner));
                }
            }
            Action::Guide(click) => self.press_guide(click),
            Action::SecureAccount => {
                if let Some(session) = self.session_mut() {
                    session.guide_do(vec![guide_popups::Do::Send(guide_popups::SECURE_ACCOUNT.into())]);
                }
                self.hud.menu_open = false;
            }
            Action::Dungeon(click) => {
                if let Some(session) = self.session_mut() {
                    session.dungeon_click(click);
                }
            }
            Action::DungeonStart(click) => {
                if let Some(session) = self.session_mut() {
                    session.dungeon_start_event(|window| window.click(click));
                }
            }
            Action::PartyMember(id) => {
                if let Some(session) = self.session_mut() {
                    session.party_click(id);
                }
            }
            Action::BattleSlot(slot) => {
                if let Some(session) = self.session_mut() {
                    session.choose_battle_action(slot);
                }
            }

            // Trading
            Action::TradePanel => {}
            Action::TradePartnerBox(item) => self.press_partner_box(item, now),
            Action::TradeCheckPrice => {
                if let Some(session) = self.session_mut() {
                    session.trade_check_price();
                }
            }
            Action::RemoveOffer(item) => self.send_command(&format!("/remove {item}")),
            Action::TradeAccept => self.send_command("/accept"),
            Action::TradeCancel => self.send_command("/cancel"),

            // The world's HUD
            Action::SelectItem(item) => self.select_item(item, now),
            Action::InventoryPage(rows) => self.scroll_inventory(rows),
            Action::ToggleInventory | Action::ToggleConsole => self.hud.toggle_panel(action),
            Action::WrenchPlayer(id) => {
                if let Some(session) = self.session_mut() {
                    session.attempt(|session| session.wrench_player(id));
                }
            }
            Action::WorldChat => {
                self.hud.chat_open = true;
                self.hud.console_open = true;
                self.focused = None;
            }
            Action::SendChat => self.send_chat(),
            Action::WorldMenu => {
                self.hud.menu_open = true;
                self.focused = None;
            }
            Action::WorldMenuBack => self.hud.menu_open = false,
            Action::WorldOptions => {
                self.world_options = true;
                self.page = Page::Options;
                self.scroll = 0.;
            }
            Action::LeaveWorld => {
                if let Some(Err(error)) = self.session_mut().map(|session| session.leave_world()) {
                    self.message = Some(error);
                }
            }
            Action::WorldRespawn => {
                self.request("respawn");
                self.hud.menu_open = false;
            }
            Action::WorldGrowId => {
                self.request("growid");
                self.hud.menu_open = false;
            }
            Action::WorldSocial => self.request("friends"),
            Action::GemStore => self.request("gem_store"),
            Action::InventoryStore => self.request("store"),
            Action::InventoryDrop => self.request("drop"),
            Action::InventoryTrash => self.request("trash"),
            Action::InventoryFavourite => self.request("favourite"),
            Action::InventoryInfo => self.request("info"),
        }
    }

    /// Shows a question. `answer` is what the player agrees to: a website or a
    /// `render::CONFIRM_…` value.
    pub fn ask(&mut self, question: String, answer: String) {
        self.message = Some(question);
        self.pending_link = Some(answer);
    }

    pub fn ask_website(&mut self, question: &str, url: String) {
        self.ask(format!("{question}\n\n{url}"), url);
    }

    /// The player agreed to the question on screen.
    fn confirm(&mut self, now: f32) {
        let Some(answer) = self.pending_link.take() else { return };
        match answer.as_str() {
            render::CONFIRM_QUIT => {
                self.message = None;
                self.action(Action::Quit, now);
            }
            render::CONFIRM_LOGOUT => {
                self.message = None;
                self.logout(now);
            }
            url => self.message = crate::links::launch(url).err(),
        }
    }

    /// Closes the message. Outside a world it is about the connection, which ends with it.
    fn close_message(&mut self, now: f32) {
        self.message = None;
        self.pending_link = None;
        let playing =
            |session: &crate::network::Session| session.state == State::WorldLoaded || session.dialog.is_some();
        if self.session().is_some_and(playing) {
            return;
        }
        self.cancel_auth();
        self.connection = None;
        self.discovery_job = None;
        if matches!(self.page, Page::World | Page::WorldSelect) {
            self.navigate(Page::Online, now);
        }
    }

    fn unlock_personal(&mut self) {
        if self.secondary.personal_password == self.secondary.saved_password {
            self.secondary.unlocked = true;
        } else {
            self.message = Some("Incorrect Personal Settings password.".into());
        }
    }

    fn apply_personal(&mut self, now: f32) {
        match self.secondary.apply(&mut self.source) {
            Ok(saved) => {
                let online = self.connection.as_mut().filter(|connection| connection.session.state.admitted());
                if let Some(connection) = online {
                    connection.session.send_personal_settings(&self.source);
                }
                self.navigate(Page::Options, now);
                self.message = Some(saved.into());
            }
            Err(error) => self.message = Some(error.into()),
        }
    }
}
