//! Clicks in the server's dialogs and guide pages.
use super::client::Client;
use crate::dialog::LinkTarget;
use crate::guide_popups;

impl Client {
    pub fn close_dialog(&mut self, submit: bool) {
        if let Some(session) = self.session_mut() {
            session.close_dialog(submit);
        }
        self.leave_dialog_field();
    }

    /// Escape and the Cancel button. An open purchase popup closes first.
    pub fn cancel_dialog(&mut self) {
        if self.shop().is_some_and(|shop| shop.popup_open()) {
            self.close_store_popup();
        } else {
            self.close_dialog(false);
        }
    }

    fn leave_dialog_field(&mut self) {
        self.dialog_view.focus = None;
        self.dialog_view.selected = false;
    }

    /// Types into a field, or picks a player in the world for it.
    pub fn focus_dialog_input(&mut self, index: usize) {
        let dialog = self.session().and_then(|session| session.dialog.as_ref());
        let picker = dialog.is_some_and(|dialog| dialog.is_player_picker(index));
        self.leave_dialog_field();
        if picker {
            self.dialog_view.picking = Some(index);
        } else {
            self.dialog_view.focus = Some(index);
        }
    }

    pub fn toggle_dialog_checkbox(&mut self, index: usize) {
        let dialog = self.session_mut().and_then(|session| session.dialog.as_mut());
        if let Some(checkbox) = dialog.and_then(|dialog| dialog.checkboxes.get_mut(index)) {
            checkbox.checked = !checkbox.checked;
        }
        self.leave_dialog_field();
    }

    pub fn press_dialog_button(&mut self, index: usize) {
        self.leave_dialog_field();
        let Some(session) = self.session_mut() else { return };
        let link = session.dialog.as_ref().and_then(|dialog| dialog.link_target(index));
        match link.filter(|_| !session.is_daily_button(index)).cloned() {
            Some(link) => self.open_dialog_link(link),
            None => {
                session.click_dialog_button(index);
            }
        }
    }

    fn open_dialog_link(&mut self, link: LinkTarget) {
        let LinkTarget { command, target, confirmation } = link;
        match command.as_str() {
            // 5.63 GenericDialog OnSelect link routes (session::open_dialog_link).
            "OPENWORLD" | "OPENSTORE" | "OPENSURVEY" | "OPENCOMMUNITY" => {
                let opened = self.session_mut().map(|session| session.open_dialog_link(&command, &target));
                if let Some(Err(error)) = opened {
                    self.message = Some(error);
                }
            }
            "URL" if target.starts_with("https://") || target.starts_with("http://") => {
                if !target.chars().any(char::is_control) {
                    let question = if confirmation.is_empty() { "Open this website?" } else { &confirmation };
                    self.ask_website(question, target);
                }
            }
            _ => self.message = Some("This store or community action has not been recovered yet.".into()),
        }
    }

    pub fn press_guide(&mut self, click: guide_popups::Click) {
        let link = self.session_mut().and_then(|session| {
            let todo = session.guide.click(click);
            session.guide_do(todo)
        });
        if let Some(url) = link {
            self.ask_website("Launch your browser to open this website?", url);
        }
    }
}
