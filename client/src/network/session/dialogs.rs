//! The server's dialogs: opening them, and what the player answers.
use super::*;
use crate::{
    auction,
    card_battle::Countdown,
    daily_reward::Click,
    dialog::{self, Dialog},
};

impl Session {
    /// OnDialogRequest and OnCardBattleDialogRequest.
    pub(super) fn open_dialog(&mut self, slots: &Slots, card_battle: bool) -> Result<(), String> {
        self.card_countdown = None;
        self.grow_id_deadline = None;
        let Some(Variant::String(payload)) = &slots[1] else {
            return Err("OnDialogRequest needs a string in slot one".into());
        };
        self.drop_dialog();
        // Item names for label-button and searchable lists come from the catalog.
        let item_name = |id: u16| {
            let item = self.item(id).filter(|item| !item.name.is_empty())?;
            Some(String::from_utf8_lossy(&item.name).into_owned())
        };
        let parse = |text: &[u8]| Dialog::parse_with_items(text, self.profile, &item_name);
        let opened = if card_battle {
            Countdown::open(payload, self.clock, parse)
        } else {
            parse(payload).map(|dialog| (dialog, None))
        };
        match opened {
            Ok((mut dialog, countdown)) => {
                dialog.show_emoticons(&self.emoticons);
                dialog.swear = (!self.is_moderator()).then(|| self.swear.clone());
                self.dialog = Some(dialog);
                self.card_countdown = countdown;
                self.dialog_state(2);
            }
            Err(error) => {
                self.interaction_hint = format!("Dialog not implemented: {error}");
                self.push_console_line(self.interaction_hint.clone());
            }
        }
        Ok(())
    }

    fn drop_dialog(&mut self) {
        self.dialog = None;
        bump(&mut self.dialog_revision);
    }

    /// Sends the player's answer, which ends the dialog.
    fn answer_dialog(&mut self, answer: &str) {
        self.dialog_state(0);
        self.outgoing.text(answer);
        self.drop_dialog();
    }

    pub fn close_dialog(&mut self, submit: bool) {
        if let Some(auction::Window::Setup(setup)) = self.auction.as_mut().filter(|window| window.picking()) {
            setup.picking = false;
            bump(&mut self.dialog_revision);
            return;
        }
        if submit && let Some(dialog) = &self.dialog {
            if !self.login_prompts.may_answer(&dialog.name) {
                return;
            }
            self.login_prompts.answered(&dialog.name);
        }
        // Confirmation-picker popup: Yes! (submit) / No! both submit the dialog.
        if let Some(reply) = self.dialog.as_mut().and_then(|d| d.confirm_response(submit)) {
            self.answer_dialog(&reply);
            return;
        }
        if self.dialog.as_mut().is_some_and(|d| d.back_from_picker()) {
            bump(&mut self.dialog_revision);
            return;
        }
        let Some(dialog) = self.dialog.take() else { return };
        self.log_door_dialog(&dialog, submit);
        let modern = self.profile.modern();
        let answer = match dialog.name.as_str() {
            "seed_diary_tutorial" if modern => {
                if submit {
                    self.outgoing.text("action|complete_seeddiary_tutorial\n");
                }
                return;
            }
            "trade_confirm" if modern => {
                Some("action|dialog_return\ndialog_name|trade_confirm\nbuttonClicked|back\n\n".into())
            }
            _ if dialog.store => return self.close_shop(dialog),
            _ if submit && !dialog.ok.is_empty() => Some(dialog.response()),
            _ => dialog.cancel_response(),
        };
        self.dialog_state(0);
        if let Some(answer) = answer {
            self.outgoing.text(&answer);
        }
    }

    fn close_shop(&mut self, dialog: Dialog) {
        let details = dialog.shop.as_ref().map(|shop| shop.details.clone()).unwrap_or_default();
        if let Some(text) = details.back_packet() {
            // The shop stays open until the server sends the other page.
            self.outgoing.text(&text);
            self.dialog = Some(dialog);
            return;
        }
        self.outgoing.text(&details.close_packet());
        self.dialog_state(0);
    }

    fn log_door_dialog(&mut self, dialog: &Dialog, submit: bool) {
        if !matches!(dialog.name.as_str(), "door_edit" | "portal_edit") {
            return;
        }
        let mut inputs = dialog.inputs.iter();
        let destination = inputs.find(|v| matches!(v.name.as_str(), "door_target" | "destination" | "target"));
        self.log.event(format_args!(
            "door dialog submit={submit} destination_set={} has_separator={}",
            destination.is_some_and(|input| !input.value.is_empty()),
            destination.is_some_and(|input| input.value.contains(':'))
        ));
    }

    pub fn picking_item(&self) -> bool {
        self.dialog.as_ref().is_some_and(|dialog| dialog.picking_item())
            || self.auction.as_ref().is_some_and(|window| window.picking())
    }

    // InventoryComponent::SetChosenItemID routes OnItemClicked to the picker.
    pub fn pick_inventory_item(&mut self, id: u16) -> bool {
        let Some(items) = self.items.as_deref() else { return false };
        let Some(item) = items.records.get(usize::from(id)) else { return false };
        let owned = self.inventory.quantity(id);
        if let Some(auction::Window::Setup(setup)) = &mut self.auction
            && setup.picking
        {
            let linked = self.avatars.local().is_some_and(|p| p.extra.links.iter().any(|link| link.0 == id));
            setup.picked(id, owned.into(), linked, items);
            bump(&mut self.dialog_revision);
            return true;
        }
        if matches!(item.action, 0 | 1) || owned == 0 || !self.picking_item() {
            return false;
        }
        match self.dialog.as_mut().and_then(|dialog| dialog.pick_item(id)) {
            Some(reply) => self.answer_dialog(&reply),
            // A confirmation picker now shows its Yes!/No! popup.
            None => bump(&mut self.dialog_revision),
        }
        true
    }

    /// Rating icon click: local selection only, no revision bump (the view keeps its
    /// scroll position). Returns true when the record was a rating icon.
    pub fn select_dialog_rating(&mut self, record: usize) -> bool {
        self.dialog.as_mut().is_some_and(|dialog| dialog.select_rating(record))
    }

    /// Dialog link routes of the 5.63 GenericDialog OnSelect (`url` variable set by
    /// add_url_button/add_image_button, `urlPrompt` = target): 140744b57 OPENWORLD joins the
    /// world, 140744bd6 OPENSTORE sends storenavigate, 140744dee OPENSURVEY sends
    /// `action|survey`, 140744ea0 OPENCOMMUNITY sends communitytabs; each then kills the dialog
    /// (140746e50). Returns Ok(false) for other commands (URL prompts and the rest).
    pub fn open_dialog_link(&mut self, command: &str, target: &str) -> Result<bool, String> {
        if !matches!(command, "OPENWORLD" | "OPENSTORE" | "OPENCOMMUNITY" | "OPENSURVEY") || self.dialog.is_none() {
            return Ok(false);
        }
        self.dialog_state(0);
        self.drop_dialog();
        if command == "OPENWORLD" {
            // 5.63 140744b77 logs "Opening world %s", then RequestJoinWorld(urlPrompt).
            self.log.event(format_args!("dialog link opening world"));
            self.join_world(target)?;
        } else if let Some(text) = dialog::link_packet(command, target) {
            self.outgoing.text(&text);
        }
        Ok(true)
    }

    /// The buttons of the Daily Reward screen, whose names mean the same in every dialog.
    fn daily_click(&mut self, record: usize) -> Click {
        let Some(dialog) = &mut self.dialog else { return Click::Ordinary };
        let mut daily = dialog.daily.take();
        let click = daily.as_deref_mut().unwrap_or(&mut Default::default()).click(dialog, record);
        dialog.daily = daily;
        click
    }

    /// Whether the Daily Reward screen answers this button, before any link it carries.
    pub fn is_daily_button(&self, record: usize) -> bool {
        self.dialog.as_ref().is_some_and(|dialog| {
            let mut daily = dialog.daily.as_deref().cloned().unwrap_or_default();
            daily.click(dialog, record) != Click::Ordinary
        })
    }

    pub fn click_dialog_button(&mut self, record: usize) -> bool {
        if self.dialog.as_ref().is_some_and(|dialog| !self.login_prompts.may_answer(&dialog.name)) {
            return false;
        }
        match self.daily_click(record) {
            Click::Ordinary => {}
            Click::Nothing => return true,
            Click::Send(text) => {
                self.answer_dialog(text);
                return true;
            }
        }
        if self.select_dialog_rating(record) {
            return true;
        }
        let Some(dialog) = &mut self.dialog else { return false };
        if dialog.open_picker(record) {
            bump(&mut self.dialog_revision);
            return true;
        }
        let Some(answer) = dialog.button_response(record) else { return false };
        // Without a new revision: the chat and the inventory stay as they are.
        self.dialog_state(0);
        self.outgoing.text(&answer);
        self.dialog = None;
        true
    }
}
