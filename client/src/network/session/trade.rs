// SPDX-License-Identifier: MIT
//! pid1240 RX1470,1594-1741,1808. The confirmation dialog follows a force-end.
//! No inventory is mutated by offer, acceptance or confirmation callbacks.
use super::*;
#[path = "trade_view.rs"]
mod trade_view;

#[derive(Default, Debug, PartialEq)]
pub struct Offer {
    slots: Vec<(u16, u16)>,
    locked: bool,
    accepted: bool,
}

/// MSVC `atoi` as 5.63 UpdateItemData (1407c4910) reads every trade field (14123971c).
fn atoi(value: &str) -> i32 {
    let value = value.trim_start();
    let (sign, digits) = match value.as_bytes().first() {
        Some(b'-') => (-1i64, &value[1..]),
        Some(b'+') => (1, &value[1..]),
        _ => (1, value),
    };
    let mut n: i64 = 0;
    for b in digits.bytes().take_while(u8::is_ascii_digit) {
        n = (n * 10 + i64::from(b - b'0')).min(i64::from(i32::MAX) + 1);
    }
    (sign * n).clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

/// The trade window has four item boxes (`TradeWindow::m_icons[4]`, window +0x38..+0x50).
const TRADE_BOXES: usize = 4;

impl Offer {
    /// 5.63 `TradeWindow::UpdateItemData` (1407c4910; 5.43 140e163b0). It clears the four
    /// boxes, then per line: `add_slot|id|count` fills the next box with atoi values (lines
    /// past the fourth box are dropped, nothing is validated); `locked|v` and `accepted|v`
    /// are `atoi(v) != 0`; `reset_locks` sets the reset flag on the key alone. Nothing fails.
    fn read(script: &[u8]) -> (Self, bool) {
        let mut offer = Self::default();
        let mut reset = false;
        let text = String::from_utf8_lossy(&script[..script.len().min(8192)]);
        for line in text.lines() {
            let fields: Vec<&str> = line.split('|').collect();
            let value = |i: usize| fields.get(i).map_or(0, |v| atoi(v));
            match fields[0] {
                "add_slot" if offer.slots.len() < TRADE_BOXES => {
                    // An ID outside the catalog range draws an empty box; keep only drawable ones.
                    if let (Ok(id), Ok(count)) = (u16::try_from(value(1)), u16::try_from(value(2))) {
                        if id != 0 {
                            offer.slots.push((id, count));
                        }
                    }
                }
                "locked" => offer.locked = value(1) != 0,
                "accepted" => offer.accepted = value(1) != 0,
                "reset_locks" => reset = true,
                _ => {}
            }
        }
        (offer, reset)
    }
}

/// 5.63 SetAccept (1407c34e0): the accept button is off for 0x7d0 ms after a reset; its label
/// fades out over 0x12c ms and back in over 0x12c ms from 0x708 ms.
const ACCEPT_DELAY: Duration = Duration::from_millis(2000);
const LABEL_FADE_MS: f32 = 300.;
const LABEL_RETURN_MS: f32 = 1800.;
/// PulsateColorEntity (1407c3859): 0xfa ms from white to 0x00c800ff (green) and back.
const PULSE_MS: f32 = 250.;

#[derive(Debug, Default)]
pub struct Trade {
    partner: i32,
    /// The captions of the two windows (`TradeWindow::m_pCaption`).
    my_caption: String,
    their_caption: String,
    mine: Offer,
    theirs: Offer,
    /// When SetAccept last ran, the start of the green pulse.
    accept_set: Duration,
    /// When a reset last took the own accept away.
    accept_reset: Option<Duration>,
}

impl Trade {
    /// 5.63 TradeMenu::SetAccept (1407c34e0). The delay only starts when the own accept
    /// really changed (1407c39a2) and the caller asked for it (1407c39ab).
    fn set_accept(&mut self, accept: bool, delay: bool, now: Duration) {
        let changed = std::mem::replace(&mut self.mine.accepted, accept) != accept;
        self.accept_set = now;
        if changed && delay {
            self.accept_reset = Some(now);
        }
    }
    fn accept_enabled(&self, now: Duration) -> bool {
        self.accept_reset.is_none_or(|at| now >= at + ACCEPT_DELAY)
    }
    /// The colour of the "Accept" label, whose text never changes.
    fn accept_colour(&self, now: Duration) -> [u8; 4] {
        let ms = |at: Duration| now.saturating_sub(at).as_secs_f32() * 1000.;
        let alpha = self.accept_reset.map_or(1., |at| {
            let t = ms(at);
            if t < LABEL_RETURN_MS {
                1. - (t / LABEL_FADE_MS).min(1.)
            } else {
                ((t - LABEL_RETURN_MS) / LABEL_FADE_MS).min(1.)
            }
        });
        let green = if self.mine.accepted {
            let t = (ms(self.accept_set) / PULSE_MS) % 2.;
            let t = if t > 1. { 2. - t } else { t };
            t * t * (3. - 2. * t)
        } else {
            0.
        };
        let mix = |to: f32| (255. + (to - 255.) * green).round() as u8;
        [mix(0.), mix(200.), mix(0.), (255. * alpha).round() as u8]
    }
}

impl Session {
    pub fn trading(&self) -> bool {
        self.trade.is_some()
    }

    /// The open trade, for scripts.
    pub(crate) fn trade_json(&self) -> Option<serde_json::Value> {
        let side = |offer: &Offer| {
            let items: Vec<_> = offer
                .slots
                .iter()
                .map(|(item, amount)| serde_json::json!({ "item": item, "amount": amount }))
                .collect();
            serde_json::json!({ "items": items, "locked": offer.locked, "accepted": offer.accepted })
        };
        self.trade.as_ref().map(|t| {
            serde_json::json!({
                "partner": t.partner, "name": self.avatars.actors.get(&t.partner).map(|p| &p.name), "mine": side(&t.mine), "theirs": side(&t.theirs),
            })
        })
    }

    pub(super) fn trade_callback(
        &mut self,
        name: &[u8],
        slots: &[Option<Variant>; 7],
    ) -> Result<bool, String> {
        let id = |v: &Option<Variant>| match v {
            Some(Variant::UInt(n)) => i32::try_from(*n).map_err(|_| "invalid trader ID"),
            Some(Variant::Int(n)) if *n >= 0 => Ok(*n),
            _ => Err("invalid trader ID"),
        };
        match name {
            // 5.63 14055a2d0 only kills the trade menu; an open dialog stays.
            b"OnForceTradeEnd" => self.close_trade(),
            b"OnStartTrade" if self.state == State::WorldLoaded => {
                let partner = id(&slots[2])?;
                let Some(Variant::String(_)) = &slots[1] else {
                    return Err("missing trade partner".into());
                };
                if self.avatars.local_id == Some(partner) {
                    return Err("cannot trade with self".into());
                }
                // The old menu goes first; a partner who already left opens none.
                self.close_trade();
                let Some(other) = self.avatars.actors.get(&partner) else { return Ok(true) };
                let player = other.name.clone();
                // TradeMenu::Init (1407c0dd0) sets both captions. A second start replaces
                // the open menu.
                self.trade = Some(Trade {
                    partner,
                    my_caption: "`oSelect an item from the inventory.".into(),
                    their_caption: format!("Waiting for {player}"),
                    ..Default::default()
                });
                self.outgoing.push_back(wire::text_packet(
                    2,
                    &format!("action|trade_started\nnetid|{partner}\n"),
                ));
            }
            // 5.63 TradeMenu::UpdateTradeStatus (1407c4cb0; 5.43 140e167b0).
            b"OnTradeStatus" => {
                let Some(trade) = self.trade.as_mut() else {
                    return Ok(true);
                };
                let actor = id(&slots[1])?;
                let now = self.clock;
                let caption = |slot: &Option<Variant>| match slot {
                    Some(Variant::String(text)) if !text.is_empty() => {
                        Some(String::from_utf8_lossy(&text[..text.len().min(512)]).into_owned())
                    }
                    _ => None,
                };
                let status: &[u8] = match &slots[4] {
                    Some(Variant::String(status)) => status,
                    _ => {
                        self.log.event(format_args!("trade status without a status string"));
                        b""
                    }
                };
                if actor != trade.partner && Some(actor) != self.avatars.local_id {
                    // 1407c4dbb: any other net ID writes this text into the partner box.
                    trade.their_caption = "Error occured.  Just cancel.".into();
                    return Ok(true);
                }
                let (offer, reset) = Offer::read(status);
                if actor == trade.partner {
                    // 1407c4e20: a filled third argument is the partner caption.
                    if let Some(text) = caption(&slots[3]) {
                        trade.their_caption = text;
                    }
                    // Partner accepted (+0x12e) = accepted; a reset then clears only
                    // the own accept (SetAccept 1407c34e0 writes +0x12c alone).
                    if trade.theirs.slots != offer.slots {
                        self.scene_revision = self.scene_revision.wrapping_add(1);
                    }
                    trade.theirs = offer;
                    if reset {
                        trade.set_accept(false, true, now);
                    }
                } else {
                    // 1407c4d33: a filled second argument is the own caption.
                    if let Some(text) = caption(&slots[2]) {
                        trade.my_caption = text;
                    }
                    // A reset clears both accepts (+0x12e = 0, SetAccept(false));
                    // otherwise own accept = accepted. The own "locked" line is parsed into a
                    // discarded temporary (1407c4d5a), so the lock flag never changes state.
                    let accepted = offer.accepted && !reset;
                    let before = trade.mine.accepted;
                    trade.mine = Offer { accepted: before, ..offer };
                    trade.set_accept(accepted, reset, now);
                    if reset {
                        trade.theirs.accepted = false;
                    }
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// 5.63 OnTradeMenuButtonPressed (1407c2510) `CheckPrice` button (1407c29be): type-2
    /// `action|trade_check_price\n` (0x14166c2f8), logged "Trade pricing check". Native
    /// sends it only when the server protocol (app +0xdc0, 140445340) is at least the PAW
    /// protocol of feature 10 (1405ebe90(10); 5.43 `feature_tradePriceCheck`); the rewrite
    /// has no PAW release table, so that gate is not applied.
    pub fn trade_check_price(&mut self) -> bool {
        if self.trade.is_none() || self.dialog.is_some() {
            return false;
        }
        self.outgoing
            .push_back(wire::text_packet(2, "action|trade_check_price\n"));
        true
    }

    /// 5.63 `LockTrade` branch (1407c2b44): type-2 `action|trade_lock\nstatus|` (0x14166c340)
    /// + `!locked` (+0x12d) + "\n", logged "Trade lock attempt"; nothing changes locally.
    /// +0x12d is only zeroed at menu creation (1407bf911) and never written afterwards, so
    /// 5.63 always sends `status|1`. No 5.63 trade-menu code creates a `LockTrade` entity
    /// (the string's only reference is this compare), so no button is drawn for it.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn trade_lock(&mut self) -> bool {
        if self.trade.is_none() {
            return false;
        }
        self.outgoing
            .push_back(wire::text_packet(2, "action|trade_lock\nstatus|1\n"));
        true
    }

    /// 5.63 TradeSelectComponent::OnTouchStart (1405a44d0) on a partner box: an empty one only
    /// plays the refusal sound (1405a464c). True means the caller shows the item's name.
    pub fn trade_partner_box(&mut self, item: u16) -> bool {
        if self.trade.is_none() {
            return false;
        }
        if item == 0 {
            let _ = self.queue_sound(b"audio/cant_place_tile.wav", self.clock);
        }
        item != 0
    }

    fn close_trade(&mut self) {
        if let Some(trade) = self.trade.take() {
            self.closing_trade = Some((trade, self.clock));
        }
        self.trade_bobs = Default::default();
    }
    /// The closed trade window still fades.
    pub fn trade_closing(&self) -> bool {
        let closed = self.closing_trade.as_ref();
        closed.is_some_and(|(_, at)| crate::trade_motion::closing_alpha(*at, self.clock).is_some())
    }
    pub(super) fn trade_command(&mut self, text: &str) -> Result<bool, String> {
        let mut words = text.split_whitespace();
        let cmd = words.next().unwrap_or("");
        if !matches!(cmd, "/trade" | "/offer" | "/remove" | "/accept" | "/cancel" | "/tradelock" | "/tradeprices") {
            return Ok(false);
        }
        let arg = words.next();
        // The original has no trade commands: the server looks up `/trade <name>`. Only the net
        // ID of a player in this world is a shortcut of this client.
        let known = |id: &i32| self.avatars.actors.contains_key(id);
        if cmd == "/trade"
            && (words.clone().next().is_some() || arg.and_then(|x| x.parse().ok()).filter(known).is_none())
        {
            return Ok(false);
        }
        if words.next().is_some() {
            return Err("Unexpected trade command argument.".into());
        }
        let request = if cmd == "/trade" {
            let target = arg
                .and_then(|x| x.parse::<i32>().ok())
                .ok_or("Use /trade <player net ID>")?;
            if self.trade.is_some() || Some(target) == self.avatars.local_id {
                return Err("Select another player in this world outside a trade.".into());
            }
            // Shortcut for the captured popup response (TX1465).
            format!(
                "action|dialog_return\ndialog_name|popup\nnetID|{target}|\nnetID|{target}|\nbuttonClicked|trade\n\n"
            )
        } else {
            if self.trade.is_none() {
                return Err("No active trade.".into());
            }
            // 1407c25aa: the menu's buttons do nothing while a dialog is open.
            if matches!(cmd, "/accept" | "/cancel" | "/tradeprices") && self.dialog.is_some() {
                return Ok(true);
            }
            match (cmd, arg) {
                ("/offer", Some(value)) => {
                    let item = value.parse::<u16>().map_err(|_| "Use /offer <item ID>")?;
                    if matches!(item, 0 | 18 | 32) || self.inventory.quantity(item) == 0 {
                        return Err("Item unavailable to offer.".into());
                    }
                    format!("action|mod_trade\nitemID|{item}\n")
                }
                // 5.63 OnOwnTradeBoxClicked (1407c1fa0): an empty own box (item 0) offers the
                // selected inventory item, the only sender of mod_trade; a filled one sends
                // rem_trade. The server refuses untradeable items.
                ("/remove", Some("0")) => {
                    let item = self.inventory.selected;
                    if item == 0 {
                        self.interaction_hint = "Select one of your items first!".into();
                        return Ok(true);
                    }
                    format!("action|mod_trade\nitemID|{item}\n")
                }
                ("/remove", Some(value)) => {
                    let item = value.parse::<u16>().map_err(|_| "Use /remove <item ID>")?;
                    format!("action|rem_trade\nitemID|{item}\n")
                }
                ("/tradelock", None) => {
                    let locked = self.trade.as_ref().unwrap().mine.locked;
                    format!("action|trade_lock\nstatus|{}\n", u8::from(!locked))
                }
                ("/tradeprices", None) if self.trade_prices => "action|trade_check_price\n".into(),
                ("/tradeprices", None) => return Err("Price checks unavailable.".into()),
                ("/accept", None) => {
                    // 5.63 AcceptTrade (OnTradeMenuButtonPressed 1407c2510) toggles the own
                    // accept flag and appends GetRemoteTradeDataAsString (1407c07d0): one
                    // item|id|count line for each filled box of the partner's four.
                    let now = self.clock;
                    let trade = self.trade.as_ref().unwrap();
                    if !trade.accept_enabled(now) {
                        return Ok(true);
                    }
                    let mut text =
                        format!("action|trade_accept\nstatus|{}\n", u8::from(!trade.mine.accepted));
                    for (id, count) in trade.theirs.slots.iter().take(4) {
                        text += &format!("item|{id}|{count}\n");
                    }
                    // 1407c2930: SetAccept(this, !accepted) flips the own mark right away.
                    let trade = self.trade.as_mut().unwrap();
                    trade.set_accept(!trade.mine.accepted, false, now);
                    text
                }
                // 5.63 CancelTrade sends trade_cancel and closes the menu (KillTradeMenu).
                ("/cancel", None) => {
                    self.close_trade();
                    "action|trade_cancel\n".into()
                }
                _ => return Err("Use /offer <item ID>, /remove <item ID>, /accept or /cancel.".into()),
            }
        };
        self.outgoing.push_back(wire::text_packet(2, &request));
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trading_by_name_is_the_servers_job() {
        let mut s = Session::new("Test").unwrap();
        s.profile = ProtocolVersion::Modern562;
        s.state = State::WorldLoaded;
        for text in ["/trade Bob", "/trade", "/trade Bob the Builder", "/trade 77"] {
            assert_eq!(s.send_chat(text), Ok(true), "{text}");
            let sent = wire::text_packet(2, &format!("action|input\n|text|{text}"));
            assert_eq!(s.take_outgoing(), Some(sent), "{text}");
        }
    }

    #[test]
    fn modern_trade_capture_status_reset_and_cancel() {
        let mut s = Session::new("Test").unwrap();
        s.profile = ProtocolVersion::Modern562;
        s.state = State::WorldLoaded;
        s.avatars.local_id = Some(17);
        add_partner(&mut s);
        let string = |v: &str| Some(Variant::String(v.as_bytes().to_vec()));
        s.callback([
            string("OnStartTrade"),
            string("Other"),
            Some(Variant::UInt(126)),
            None,
            None,
            None,
        ])
        .unwrap();
        assert_eq!(
            s.take_outgoing().unwrap(),
            wire::text_packet(2, "action|trade_started\nnetid|126\n")
        );
        let status = |id, body: &str| {
            [
                string("OnTradeStatus"),
                Some(Variant::UInt(id)),
                string(""),
                string("offer"),
                string(body),
                None,
            ]
        };
        assert!(s.send_chat("/tradeprices").is_err());
        s.trade_prices = true;
        s.send_chat("/tradeprices").unwrap();
        assert_eq!(s.take_outgoing().unwrap(), wire::text_packet(2, "action|trade_check_price\n"));
        for (locked, next) in [(0, 1), (1, 0)] {
            s.callback(status(17, &format!("locked|{locked}\n"))).unwrap();
            s.send_chat("/tradelock").unwrap();
            assert_eq!(
                s.take_outgoing().unwrap(),
                wire::text_packet(2, &format!("action|trade_lock\nstatus|{next}\n"))
            );
        }
        s.callback(status(126, "locked|0\naccepted|1\n")).unwrap();
        s.callback(status(
            17,
            "add_slot|2|131\nlocked|0\nreset_locks|1\naccepted|0\n",
        ))
        .unwrap();
        let state = s.trade.as_ref().unwrap();
        assert_eq!(state.mine.slots[0].1, 131);
        assert!(!state.theirs.accepted);
        // 5.63 UpdateItemData never fails: a bad count is atoi 0.
        s.callback(status(17, "add_slot|2|bad")).unwrap();
        assert_eq!(s.trade.as_ref().unwrap().mine.slots, [(2, 0)]);
        s.callback(status(17, "add_slot|2|131\nlocked|0\naccepted|0\n")).unwrap();
        s.send_chat("/accept").unwrap();
        assert_eq!(
            s.take_outgoing().unwrap(),
            wire::text_packet(2, "action|trade_accept\nstatus|1\n")
        );
        // GetRemoteTradeDataAsString (1407c07d0) appends the partner's boxes; the status
        // toggles from the own accept flag.
        s.callback(status(126, "add_slot|7|3\nadd_slot|9|1\nlocked|0\naccepted|0\n"))
            .unwrap();
        s.callback(status(17, "add_slot|2|131\nlocked|0\naccepted|1\n")).unwrap();
        s.send_chat("/accept").unwrap();
        assert_eq!(
            s.take_outgoing().unwrap(),
            wire::text_packet(2, "action|trade_accept\nstatus|0\nitem|7|3\nitem|9|1\n")
        );
        s.send_chat("/remove 2").unwrap();
        assert_eq!(
            s.take_outgoing().unwrap(),
            wire::text_packet(2, "action|rem_trade\nitemID|2\n")
        );
        s.callback([string("OnForceTradeEnd"), None, None, None, None, None])
            .unwrap();
        assert!(s.trade.is_none() && s.send_chat("/accept").is_err());
    }

    /// 5.63 UpdateItemData (1407c4910): atoi flags, key-only reset, four boxes, no failure.
    #[test]
    fn trade_status_parses_like_update_item_data() {
        let (offer, reset) = Offer::read(
            b"add_slot|2|5\nadd_slot|2|1\nadd_slot|0|9\nadd_slot|7|x\nadd_slot|9|1\nadd_slot|11|1\nlocked|7\naccepted| 2\nreset_locks\n",
        );
        assert!(reset && offer.locked && offer.accepted);
        assert_eq!(offer.slots, [(2, 5), (2, 1), (7, 0), (9, 1)]);
        let (offer, reset) = Offer::read(b"accepted|0\nlocked|abc\nreset_locks|0\n");
        assert!(reset && !offer.accepted && !offer.locked);
        assert_eq!(Offer::read(&[0xff, b'\n']).0, Offer::default());
    }

    /// 1407c4cb0: partner status keeps its accept even with reset_locks; a reset clears the
    /// own accept only. A status from a third net ID shows the native error text. Accept
    /// flips the own mark locally (1407c2930), lock always sends status|1, check price
    /// sends its fixed packet.
    #[test]
    fn trade_status_accept_lock_and_price_check_follow_5_63() {
        let mut s = Session::new("Test").unwrap();
        s.profile = ProtocolVersion::Modern562;
        s.state = State::WorldLoaded;
        s.avatars.local_id = Some(17);
        s.trade = Some(Trade { partner: 126, ..Default::default() });
        let string = |v: &str| Some(Variant::String(v.as_bytes().to_vec()));
        let status = |id, body: &str| {
            [string("OnTradeStatus"), Some(Variant::UInt(id)), string(""), string(""), string(body), None]
        };
        s.send_chat("/accept").unwrap();
        assert_eq!(s.take_outgoing().unwrap(), wire::text_packet(2, "action|trade_accept\nstatus|1\n"));
        assert!(s.trade.as_ref().unwrap().mine.accepted);
        s.callback(status(126, "accepted|1\nreset_locks|1\n")).unwrap();
        let t = s.trade.as_ref().unwrap();
        assert!(t.theirs.accepted && !t.mine.accepted);
        s.callback(status(17, "accepted|1\nreset_locks\n")).unwrap();
        let t = s.trade.as_ref().unwrap();
        assert!(!t.theirs.accepted && !t.mine.accepted);
        s.callback(status(99, "accepted|1\n")).unwrap();
        assert_eq!(s.trade.as_ref().unwrap().their_caption, "Error occured.  Just cancel.");
        // A missing status string is tolerated as empty.
        s.callback([string("OnTradeStatus"), Some(Variant::UInt(126)), None, None, None, None]).unwrap();
        assert!(s.trade.as_ref().unwrap().theirs.slots.is_empty());
        assert!(s.trade_lock());
        assert_eq!(s.take_outgoing().unwrap(), wire::text_packet(2, "action|trade_lock\nstatus|1\n"));
        assert!(s.trade_check_price());
        assert_eq!(s.take_outgoing().unwrap(), wire::text_packet(2, "action|trade_check_price\n"));
        s.trade = None;
        assert!(!s.trade_lock() && !s.trade_check_price());
    }

    fn add_partner(s: &mut Session) {
        let mut other = crate::avatar::tests::scene().2;
        (other.net_id, other.local, other.name) = (126, false, "Other".into());
        s.avatars.actors.insert(126, other);
    }

    fn trading_session() -> Session {
        let mut s = Session::new("Test").unwrap();
        s.profile = ProtocolVersion::Modern562;
        s.state = State::WorldLoaded;
        s.avatars.local_id = Some(17);
        add_partner(&mut s);
        s.callback([
            Some(Variant::String(b"OnStartTrade".to_vec())),
            Some(Variant::String(b"Other".to_vec())),
            Some(Variant::UInt(126)),
            None,
            None,
            None,
        ])
        .unwrap();
        s.take_outgoing().unwrap();
        s
    }
    fn send_status(s: &mut Session, id: u32, own: &str, partner: &str, body: &str) {
        let string = |v: &str| Some(Variant::String(v.as_bytes().to_vec()));
        s.callback([
            string("OnTradeStatus"),
            Some(Variant::UInt(id)),
            string(own),
            string(partner),
            string(body),
            None,
        ])
        .unwrap();
    }

    /// 1407c4d33 / 1407c4e20: each side takes its own argument, and an empty one keeps the text.
    #[test]
    fn trade_captions_come_from_the_server() {
        let mut s = trading_session();
        let captions = |s: &Session| {
            let t = s.trade.as_ref().unwrap();
            (t.my_caption.clone(), t.their_caption.clone())
        };
        let start = ("`oSelect an item from the inventory.".to_string(), "Waiting for Other".to_string());
        assert_eq!(captions(&s), start);
        send_status(&mut s, 17, "", "ignored", "accepted|0\n");
        assert_eq!(captions(&s), start);
        send_status(&mut s, 17, "Mine", "ignored", "accepted|0\n");
        send_status(&mut s, 126, "ignored", "`oOther`o's offer.``", "accepted|0\n");
        assert_eq!(captions(&s), ("Mine".into(), "`oOther`o's offer.``".into()));
        assert!(s.console.iter().all(|line| !line.contains("offer")));
    }

    /// SetAccept (1407c34e0): only a reset that takes the own accept away holds the button.
    #[test]
    fn a_changed_deal_holds_the_accept_button_for_two_seconds() {
        let mut s = trading_session();
        let accept = wire::text_packet(2, "action|trade_accept\nstatus|1\n");
        let ms = Duration::from_millis;
        s.clock = ms(1000);
        send_status(&mut s, 126, "", "", "reset_locks|1\n");
        s.send_chat("/accept").unwrap();
        assert_eq!(s.take_outgoing().unwrap(), accept);
        let colour = |s: &Session, at| s.trade.as_ref().unwrap().accept_colour(ms(at));
        assert_eq!(colour(&s, 1000), [255; 4]);
        assert_eq!(colour(&s, 1250), [0, 200, 0, 255]);
        assert_eq!(colour(&s, 1500), [255; 4]);
        s.clock = ms(5000);
        send_status(&mut s, 126, "", "", "reset_locks|1\n");
        assert_eq!(colour(&s, 5000)[3], 255);
        assert_eq!(colour(&s, 5300)[3], 0);
        assert_eq!(colour(&s, 6800)[3], 0);
        assert_eq!(colour(&s, 7100)[3], 255);
        s.clock = ms(6999);
        s.send_chat("/accept").unwrap();
        assert!(s.take_outgoing().is_none() && !s.trade.as_ref().unwrap().mine.accepted);
        s.clock = ms(7000);
        s.send_chat("/accept").unwrap();
        assert_eq!(s.take_outgoing().unwrap(), accept);
    }

    /// OnOwnTradeBoxClicked (1407c1fa0) and OnTouchStart (1405a44d0).
    #[test]
    fn trade_boxes_offer_remove_and_refuse() {
        let mut s = trading_session();
        s.inventory.selected = 2;
        s.send_chat("/remove 0").unwrap();
        assert_eq!(s.take_outgoing().unwrap(), wire::text_packet(2, "action|mod_trade\nitemID|2\n"));
        s.inventory.selected = 0;
        s.send_chat("/remove 0").unwrap();
        assert!(s.take_outgoing().is_none());
        assert_eq!(s.interaction_hint, "Select one of your items first!");
        assert!(s.trade_partner_box(2) && s.sounds.is_empty());
        assert!(!s.trade_partner_box(0));
        assert_eq!(s.sounds.back().unwrap().file, "audio/cant_place_tile.wav");
    }

    /// 5.63 CancelTrade (1407c2510) sends trade_cancel and kills the menu at once.
    #[test]
    fn cancel_button_sends_trade_cancel_and_closes_the_menu() {
        let mut s = Session::new("Test").unwrap();
        s.profile = ProtocolVersion::Modern562;
        s.state = State::WorldLoaded;
        s.trade = Some(Trade::default());
        s.send_chat("/cancel").unwrap();
        assert_eq!(s.take_outgoing().unwrap(), wire::text_packet(2, "action|trade_cancel\n"));
        assert!(s.trade.is_none());
    }

    use crate::network::Connection;

    fn wait_for(c: &mut Connection, label: &str, ready: impl Fn(&Session) -> bool) {
        let end = std::time::Instant::now() + Duration::from_secs(6);
        loop {
            c.poll();
            if ready(&c.session) {
                return;
            }
            assert!(
                std::time::Instant::now() < end
                    && !matches!(c.session.state, State::Failed(_) | State::Disconnected),
                "trade {label}: {:?} {:?}",
                c.session.state,
                c.session.console.back()
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    fn guest(name: &str) -> Connection {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap();
        let items = std::env::var_os("GT_FIXTURE_ITEMS")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| root.join("GrowtopiaServer/GrowtopiaGame/items.dat"));
        let port = std::env::var("GT_FIXTURE_PORT")
            .map(|v| v.parse::<u16>().unwrap())
            .unwrap_or(17236);
        let mut c = Connection::connect_with_options(
            ([127, 0, 0, 1], port).into(),
            name,
            Some(&items),
            None,
            ConnectionOptions {
                profile: ProtocolVersion::Modern562,
                ..Default::default()
            },
        )
        .unwrap();
        wait_for(&mut c, "items", |s| {
            matches!(s.state, State::ItemsValidated { .. })
        });
        let now = c.start.elapsed();
        c.session.begin_media(now).unwrap();
        c.session.media_ready(now).unwrap();
        wait_for(&mut c, "selector", |s| s.state == State::WorldSelectReady);
        c.session.join_world("TEST").unwrap();
        wait_for(&mut c, "spawn", |s| {
            s.inventory.ready && s.avatars.local().is_some()
        });
        c
    }
    fn confirm(c: &mut Connection, button: &str) {
        let d = c.session.dialog.as_ref().unwrap();
        let index = d
            .records
            .iter()
            .position(|r| matches!(r,crate::dialog::Record::Button{name,..} if name==button))
            .unwrap();
        assert!(c.session.click_dialog_button(index));
        c.poll();
    }
    fn said(c: &Connection, text: &str) -> bool {
        c.session.console.iter().any(|line| line.contains(text))
    }
    /// Server-only rules from the historical server: clothing playmods and
    /// world-owner moderation. The first player in TEST owns its world lock.
    #[test]
    #[ignore = "requires dedicated local modern fixture, with media gate bypassed"]
    fn owner_moderation_loopback() {
        let mut a = guest("ModOwner");
        let mut b = guest("ModGuest");
        a.session.send_chat("/give 156 1").unwrap();
        wait_for(&mut a, "wings", |s| s.inventory.quantity(156) == 1);
        if a.session.inventory.selected != 156 {
            assert!(a.session.select_item(156).unwrap());
        }
        assert!(a.session.select_item(156).unwrap());
        wait_for(&mut a, "double jump mod", |s| {
            s.console.iter().any(|l| l.contains("Double Jump") && l.contains("mod added"))
        });
        a.session.send_chat("/ban ModG").unwrap();
        wait_for(&mut a, "ban broadcast", |s| {
            s.console.iter().any(|l| l.contains("world bans"))
        });
        wait_for(&mut b, "banned to selector", |s| s.state == State::WorldSelectReady);
        b.session.join_world("TEST").unwrap();
        wait_for(&mut b, "ban refusal", |s| {
            s.console.iter().any(|l| l.contains("banned from that world"))
        });
        a.session.send_chat("/uba").unwrap();
        wait_for(&mut a, "unban", |s| {
            s.console.iter().any(|l| l.contains("unbanned everybody"))
        });
        wait_for(&mut b, "selector again", |s| s.state == State::WorldSelectReady);
        b.session.join_world("TEST").unwrap();
        wait_for(&mut b, "rejoined", |s| {
            s.inventory.ready && s.avatars.local().is_some() && s.state != State::WorldSelectReady
        });
        a.session.send_chat("/kick ModG").unwrap();
        wait_for(&mut a, "kick broadcast", |s| s.console.iter().any(|l| l.contains("kicks")));
        wait_for(&mut b, "kicked", |s| s.console.iter().any(|l| l.contains("kicks")));
        a.session.send_chat("/kick ModOwner").unwrap();
        wait_for(&mut a, "self kick", |s| {
            s.console.iter().any(|l| l.contains("solid boot"))
        });
        assert!(!said(&b, "Unknown command"));
    }
    /// Side systems from the historical server: honors line, rating refusal,
    /// a forced random world event and mod punishments. The fixture server
    /// runs with --test-server so /makemeasmod101 grants the mod flag.
    #[test]
    #[ignore = "requires dedicated local modern fixture, with media gate bypassed"]
    fn side_systems_loopback() {
        let mut a = guest("SideMod");
        let mut b = guest("SideGuest");
        assert!(said(&b, "Honors:")); // the first visitor of a world sees no rank yet
        a.session.send_chat("/makemeasmod101").unwrap();
        wait_for(&mut a, "smod", |s| {
            s.console.iter().any(|l| l.contains("super mod"))
        });
        a.session.send_chat("/rate 5").unwrap();
        wait_for(&mut a, "rate refusal", |s| {
            s.console.iter().any(|l| l.contains("needs to have a category set"))
        });
        a.session.send_chat("/spawnevent 0").unwrap();
        wait_for(&mut a, "event spawned", |s| {
            s.console.iter().any(|l| l.contains("Spawning random event 0"))
        });
        wait_for(&mut b, "event objects", |s| {
            s.console.iter().any(|l| l.contains("Magical Seeds"))
                && s.world
                    .as_ref()
                    .is_some_and(|w| w.objects.iter().filter(|o| o.item == 121).count() == 4)
        });
        a.session.send_chat("/tape SideG 5 spam").unwrap();
        wait_for(&mut a, "tape applied", |s| {
            s.console.iter().any(|l| l.contains("Mod applied to SideGuest"))
        });
        wait_for(&mut b, "taped", |s| {
            s.console.iter().any(|l| l.contains("duct-taped"))
        });
        b.session.send_chat("hello there").unwrap();
        b.poll();
        wait_for(&mut a, "garbled chat", |s| {
            s.console.iter().any(|l| l.contains("SideGuest``>"))
        });
        assert!(!said(&a, "hello there"));
        a.session.send_chat("/ban SideG 5 bye").unwrap();
        wait_for(&mut a, "ban applied", |s| {
            s.console.iter().filter(|l| l.contains("Mod applied to SideGuest")).count() == 2
        });
        assert!(!said(&a, "Unknown command"));
    }
    /// A curse moves the target straight into HELL (ApplyPlayModToPerson @004fb950,
    /// EnterLocalWorld): the server sends the join without a request. See
    /// docs/research/server-parity/server-world-move.md.
    #[test]
    #[ignore = "requires dedicated local modern fixture, with media gate bypassed"]
    fn curse_moves_player_to_hell() {
        let mut a = guest("CurseMod");
        let mut b = guest("CurseGuest");
        let b_id = b.session.avatars.local_id.unwrap();
        wait_for(&mut a, "other player", |s| s.avatars.actors.contains_key(&b_id));
        a.session.send_chat("/makemeasmod101").unwrap();
        wait_for(&mut a, "smod", |s| s.console.iter().any(|l| l.contains("super mod")));
        a.session.send_chat("/curse CurseG 5 test").unwrap();
        a.poll();
        wait_for(&mut b, "moved into HELL", |s| {
            s.console.iter().any(|l| l.contains("cursed"))
                && s.world.as_ref().is_some_and(|w| w.name == b"HELL")
                && s.avatars.local().is_some()
        });
    }
    /// Packet 34 both ways: the pinata event's NPC, a fist on it, and the server's hit event.
    #[test]
    #[ignore = "requires dedicated local modern fixture, with media gate bypassed"]
    fn a_pinata_arrives_and_takes_a_punch() {
        let mut a = guest("PinataMod");
        a.session.send_chat("/makemeasmod101").unwrap();
        wait_for(&mut a, "smod", |s| s.console.iter().any(|l| l.contains("super mod")));
        // The ghost state bit: the fixture's lava and spikes do nothing on the way.
        a.session.avatars.local_mut().unwrap().state[0] |= 1;
        a.session.send_chat("/spawnevent 9").unwrap();
        let pinata = |s: &Session| s.world.as_ref().unwrap().serialization.as_ref().unwrap().npcs.0.iter().find(|n| n.kind == crate::npcs::PINATA).map(|n| (n.pos, n.dest));
        wait_for(&mut a, "pinata", |s| pinata(s).is_some());
        let confetti = |s: &Session| s.avatars.effects.native.iter().any(|p| p.kind == 0x18);
        assert!(!confetti(&a.session));
        // It flies in from outside the map at 384 px/s, then hovers.
        let mut last = std::time::Instant::now();
        let deadline = last + Duration::from_secs(25);
        while std::time::Instant::now() < deadline {
            a.poll();
            a.move_players(crate::avatar::Input::default(), 0.);
            a.session.tick_npcs_and_particles(last.elapsed().as_secs_f32());
            last = std::time::Instant::now();
            if confetti(&a.session) {
                return;
            }
            std::thread::sleep(Duration::from_millis(16));
            let Some((at, dest)) = pinata(&a.session) else { panic!("the pinata left") };
            if at != dest || !(0. ..3200.).contains(&at[0]) || !(0. ..1920.).contains(&at[1]) {
                continue;
            }
            // The server refuses moves over 700 px, so walk there in hops.
            let player = a.session.avatars.local_mut().unwrap();
            let goal = [at[0] - 10., at[1] - 15.];
            let way = [goal[0] - player.position[0], goal[1] - player.position[1]];
            let left = way[0].hypot(way[1]);
            if left > 1. {
                let part = (400. / left).min(1.);
                let hop = [player.position[0] + way[0] * part, player.position[1] + way[1] * part];
                player.correct_for_profile(hop, crate::protocol::ProtocolVersion::Modern562).unwrap();
                for _ in 0..10 {
                    a.move_players(crate::avatar::Input::default(), 0.);
                    std::thread::sleep(Duration::from_millis(16));
                }
                continue;
            }
            a.session.select_item(18).unwrap();
            a.session.last_tile_touched = None;
            a.session.touch_pressed = true;
            a.session.edit_tile_at(at.map(|v| (v / 32.).floor() as i32), at).unwrap();
        }
        panic!("no hit event from the server");
    }
    /// Game updates 31 and 32 both ways: a cast into bucket water and its reel-in, then a
    /// Steam Stomper whose puff the client carries into the tube under it.
    #[test]
    #[ignore = "requires dedicated local modern fixture, with media gate bypassed"]
    fn steam_and_fishing_messages_arrive() {
        use crate::emotes::Emote;
        const BUCKET: u16 = 822;
        const ROD: u16 = 2912;
        const WORM: u16 = 2914;
        const TUBES: u16 = 3260;
        const STOMPER: u16 = 3270;
        // Frames as the game runs them, so positions, pacing and puffs all advance.
        fn frames(c: &mut Connection, label: &str, ready: impl Fn(&Session) -> bool) {
            let end = std::time::Instant::now() + Duration::from_secs(6);
            loop {
                c.poll();
                c.move_players(crate::avatar::Input::default(), 0.016);
                if ready(&c.session) {
                    return;
                }
                assert!(
                    std::time::Instant::now() < end
                        && !matches!(c.session.state, State::Failed(_) | State::Disconnected),
                    "{label}: {:?} {:?}",
                    c.session.state,
                    c.session.console.back()
                );
                std::thread::sleep(Duration::from_millis(16));
            }
        }
        fn pause(c: &mut Connection) {
            let end = std::time::Instant::now() + Duration::from_millis(400);
            frames(c, "pause", |_| std::time::Instant::now() >= end);
        }
        fn use_on(c: &mut Connection, item: u16, tile: [i32; 2]) {
            pause(c);
            if c.session.inventory.selected != item {
                c.session.select_item(item).unwrap();
            }
            c.session.last_tile_touched = None;
            c.session.touch_pressed = true;
            let point = tile.map(|v| v as f32 * 32. + 16.);
            assert!(c.session.edit_tile_at(tile, point).unwrap(), "item {item} on {tile:?} not sent");
            c.poll();
        }
        fn tile_at(s: &Session, [x, y]: [i32; 2]) -> &crate::world::Tile {
            let world = s.world.as_ref().unwrap();
            &world.tiles[(y * world.width as i32 + x) as usize]
        }

        let mut a = guest("SteamAngler");
        for (id, amount) in [(BUCKET, 1), (ROD, 1), (WORM, 3), (STOMPER, 1), (TUBES, 1)] {
            a.session.send_chat(&format!("/give {id} {amount}")).unwrap();
            frames(&mut a, "item given", |s| s.inventory.quantity(id) == amount);
        }
        let player = a.session.avatars.local().unwrap();
        let feet: [i32; 2] =
            std::array::from_fn(|i| ((player.position[i] + player.size[i] * 0.5) / 32.).floor() as i32);

        // Fishing: wear the rod, pour water beside the feet, cast a worm into it.
        for _ in 0..2 {
            if a.session.avatars.local().unwrap().clothing.contains(&ROD) {
                break;
            }
            a.session.select_item(ROD).unwrap();
            pause(&mut a);
        }
        frames(&mut a, "rod worn", |s| s.avatars.local().unwrap().clothing.contains(&ROD));
        let water = [feet[0] + 1, feet[1]];
        assert_eq!(tile_at(&a.session, water).foreground, 0);
        use_on(&mut a, BUCKET, water);
        frames(&mut a, "water poured", |s| {
            s.inventory.quantity(BUCKET) == 0 && tile_at(s, water).flags & 0x400 != 0
        });
        let fishing = |s: &Session| s.avatars.local().unwrap().pose.emote() == Some(Emote::Fishing);
        assert!(!fishing(&a.session));
        use_on(&mut a, WORM, water);
        frames(&mut a, "cast", fishing);
        frames(&mut a, "bait used", |s| s.inventory.quantity(WORM) == 2);
        pause(&mut a);
        assert!(fishing(&a.session), "the pose ended without a reel-in message");
        // A punch before the bite: the server reels the line in with nothing on it.
        use_on(&mut a, 18, [feet[0], feet[1] + 1]);
        frames(&mut a, "reeled in", |s| {
            s.avatars.local().unwrap().pose.emote() != Some(Emote::Fishing)
        });

        // Steam: a Stomper two tiles left of the feet and up, a tube under it.
        let stomper = [feet[0] - 2, feet[1] - 2];
        let tube = [stomper[0], stomper[1] + 1];
        for (item, tile) in [(TUBES, tube), (STOMPER, stomper)] {
            use_on(&mut a, item, tile);
            frames(&mut a, "placed", |s| tile_at(s, tile).foreground == item);
        }
        let puffs = |s: &Session| {
            s.world.as_ref().unwrap().serialization.as_ref().unwrap().steam.live_puffs()
        };
        assert!(puffs(&a.session).is_empty());
        assert_eq!(tile_at(&a.session, stomper).effect_timer, Duration::ZERO);
        pause(&mut a);
        a.session.outgoing.push_back(crate::interaction::request(7, 0, [0.; 2], stomper));
        // Puffs move every 100 ms, so it can reach the tube in the frame that starts it. The
        // Stomper's timer shows where it started.
        frames(&mut a, "puff", |s| !puffs(s).is_empty());
        assert!([stomper, tube].contains(&puffs(&a.session)[0]));
        assert_ne!(tile_at(&a.session, stomper).effect_timer, Duration::ZERO);
        frames(&mut a, "puff in the tube", |s| puffs(s) == [tube]);
        frames(&mut a, "puff gone", |s| puffs(s).is_empty());

        // Walking away from a cast: the server cancels it, and only its message ends the pose.
        use_on(&mut a, WORM, water);
        frames(&mut a, "second cast", fishing);
        frames(&mut a, "second bait used", |s| s.inventory.quantity(WORM) == 1);
        let start = a.session.avatars.local().unwrap().position[0];
        let end = std::time::Instant::now() + Duration::from_secs(4);
        while a.session.avatars.local().unwrap().position[0] < start + 24. {
            assert!(std::time::Instant::now() < end, "the player did not walk away");
            a.poll();
            a.move_players(crate::avatar::Input { right: true, ..Default::default() }, 0.016);
            std::thread::sleep(Duration::from_millis(16));
        }
        frames(&mut a, "cast cancelled by walking", |s| !fishing(s));
    }
    /// Two players with Battle Leashes: the battle starts for both, takes a power and ends
    /// when one of them respawns. The Pet Trainer cannot be used: the server sends its tile
    /// without the extra data 5.63 always reads.
    /// Balloon Warz on a server that forces the war phase: one player throws a balloon, and both
    /// clients see the target take its colour and drip. The splash is not checked: our server
    /// puts its kind in byte 3 of update 36, while 5.63 (`140567e54`) reads it from +4.
    #[test]
    #[ignore = "requires dedicated local modern fixture, with media gate bypassed"]
    fn a_war_balloon_colours_its_target() {
        const BALLOON: u16 = 4844;
        fn settle(both: &mut [Connection; 2], seconds: f32, right: bool) {
            let end = std::time::Instant::now() + Duration::from_secs_f32(seconds);
            while std::time::Instant::now() < end {
                for (c, right) in both.iter_mut().zip([false, right]) {
                    c.poll();
                    c.move_players(crate::avatar::Input { right, ..Default::default() }, 0.016);
                }
                std::thread::sleep(Duration::from_millis(16));
            }
        }
        let mut both = [guest("Thrower"), guest("Target")];
        both[0].session.send_chat(&format!("/give {BALLOON} 1")).unwrap();
        wait_for(&mut both[0], "balloon", |s| s.inventory.quantity(BALLOON) > 0);
        for i in 0..2 {
            both[i].session.send_chat("/makemeasmod101").unwrap();
            wait_for(&mut both[i], "smod", |s| s.console.iter().any(|l| l.contains("super mod")));
            both[i].session.send_chat("/clearplaymods").unwrap();
            settle(&mut both, 0.5, false);
            both[i].session.send_chat(&format!("/changefaction {}", i + 1)).unwrap();
            wait_for(&mut both[i], "its team", |s| {
                s.avatars.local().is_some_and(|p| p.extra.balloon.side == i as i32 + 1)
            });
            settle(&mut both, 0.5, false);
        }
        settle(&mut both, 0.4, true);
        settle(&mut both, 0.5, false);
        let target = both[1].session.avatars.local_id.unwrap();
        let at = both[1].session.avatars.local().unwrap().center_point();
        let s = &mut both[0].session;
        assert_eq!(s.avatars.actors[&target].extra.balloon.tint(), None);
        s.select_item(BALLOON).unwrap();
        s.last_tile_touched = None;
        s.touch_pressed = true;
        s.edit_tile_at(at.map(|v| (v / 32.).floor() as i32), at).unwrap();
        settle(&mut both, 1., false);
        for c in &mut both {
            let s = &mut c.session;
            let hit = s.avatars.actors[&target].extra.balloon;
            assert_eq!((hit.side, hit.hit), (2, 1), "{:?}", s.console.iter().rev().take(4).collect::<Vec<_>>());
            assert_ne!(hit.wet, 0);
            assert_eq!(crate::avatar_render::tints(&s.avatars.actors[&target]).skin, hit.tint().unwrap());
        }
    }

    #[test]
    #[ignore = "requires dedicated local modern fixture, with media gate bypassed"]
    fn a_pet_battle_between_players_runs() {
        use crate::network::server_calls::MusicEvent;
        const LEASH: u16 = crate::pet_battle::LEASH;
        fn settle(both: &mut [Connection; 2], seconds: f32, right: [bool; 2]) {
            let end = std::time::Instant::now() + Duration::from_secs_f32(seconds);
            while std::time::Instant::now() < end {
                for (c, right) in both.iter_mut().zip(right) {
                    c.poll();
                    c.move_players(crate::avatar::Input { right, ..Default::default() }, 0.016);
                }
                std::thread::sleep(Duration::from_millis(16));
            }
        }
        const STILL: [bool; 2] = [false; 2];
        let mut both = [guest("PetOwner"), guest("PetGuest")];
        for i in 0..2 {
            both[i].session.send_chat(&format!("/give {LEASH} 1")).unwrap();
            wait_for(&mut both[i], "leash", |s| s.inventory.quantity(LEASH) > 0);
            settle(&mut both, 0.5, STILL);
            both[i].session.send_chat("/makemeasmod101").unwrap();
            wait_for(&mut both[i], "smod", |s| s.console.iter().any(|l| l.contains("super mod")));
            both[i].session.send_chat("/randompets").unwrap();
            wait_for(&mut both[i], "pets", |s| s.console.iter().any(|l| l.contains("random battle pets")));
            settle(&mut both, 0.5, STILL);
            // A second selection wears it.
            both[i].session.select_item(LEASH).unwrap();
            both[i].session.select_item(LEASH).unwrap();
            wait_for(&mut both[i], "leash and its pet", |s| {
                s.avatars.local().is_some_and(|p| p.clothing.contains(&LEASH) && p.extra.leash_pet != 0)
            });
            settle(&mut both, 0.3, STILL);
            let player = both[i].session.avatars.local().unwrap();
            assert_eq!(player.pet.item, player.extra.leash_pet);
        }
        // They need 64 to 160 px between them.
        let gap = |both: &[Connection; 2]| {
            let [a, b] = [0, 1].map(|i| both[i].session.avatars.local().unwrap().position[0]);
            b - a
        };
        for _ in 0..40 {
            if gap(&both) >= 70. {
                break;
            }
            settle(&mut both, 0.1, [false, true]);
        }
        settle(&mut both, 0.5, STILL);
        assert!((66. ..158.).contains(&gap(&both)), "{}", gap(&both));
        let ids = [0, 1].map(|i| both[i].session.avatars.local_id.unwrap());
        for i in 0..2 {
            // The challenge button of the other's wrench dialog; /pb refuses moderators. The real
            // reply ends in `netID|N|`, which the server's pet_battles::number does not read.
            let challenge = format!("action|dialog_return\ndialog_name|petwrench\nnetID|{}\n", ids[1 - i]);
            both[i].session.outgoing.push_back(wire::text_packet(2, &challenge));
            settle(&mut both, 0.8, STILL);
        }
        let said = both.each_ref().map(|c| {
            let s = &c.session;
            let text = s.talk_bubbles.iter().map(|b| b.text.clone()).collect::<Vec<_>>();
            (text, s.console.iter().rev().take(4).cloned().collect::<Vec<_>>(), s.avatars.actors.len())
        });
        assert!(both[0].session.avatars.pet_battle().is_some(), "{said:?}");
        for c in &mut both {
            wait_for(c, "battle", |s| s.avatars.pet_battle().is_some());
            assert!(ids.iter().all(|id| c.session.avatars.actors[id].extra.pet_battle));
            assert!(c.session.server.music.iter().any(|event| {
                matches!(event, MusicEvent::Play { file, .. } if file.contains("theme4"))
            }));
        }
        // The server only takes a slot that is ready, so ask for each until one is used.
        let mut used = false;
        for step in 0..30 {
            both[0].session.choose_battle_action(step % 3);
            settle(&mut both, 0.5, STILL);
            used = both.iter().all(|c| {
                let players = &c.session.avatars;
                players.pet_battles.list.iter().any(|b| b.side_of(ids[0]).is_some_and(|side| b.used_power(side)))
            });
            if used {
                break;
            }
        }
        assert!(used, "no power was used");
        both[0].session.outgoing.push_back(wire::text_packet(2, "action|respawn\n"));
        for c in &mut both {
            wait_for(c, "end", |s| s.avatars.pet_battle().is_none());
        }
    }

    /// Game updates 27 and 28 from the server's Game Generator dialog: the World Lock owner
    /// starts a free-for-all and sits out (no Owner Plays), the guest is assigned to it, and
    /// the owner's cancel ends it.
    #[test]
    #[ignore = "requires dedicated local modern fixture, with media gate bypassed"]
    fn a_game_generator_battle_runs() {
        use crate::network::server_calls::MusicEvent;
        const GENERATOR: u16 = 1660;
        fn wrench(c: &mut Connection, tile: [i32; 2]) {
            let end = std::time::Instant::now() + Duration::from_millis(400);
            while std::time::Instant::now() < end {
                c.poll();
                c.move_players(crate::avatar::Input::default(), 0.016);
                std::thread::sleep(Duration::from_millis(16));
            }
            if c.session.inventory.selected != 32 {
                c.session.select_item(32).unwrap();
            }
            c.session.last_tile_touched = None;
            c.session.touch_pressed = true;
            let point = tile.map(|v| v as f32 * 32. + 16.);
            assert!(c.session.edit_tile_at(tile, point).unwrap(), "wrench on {tile:?} not sent");
            c.poll();
        }

        let mut a = guest("BattleOwner");
        let mut b = guest("BattleGuest");
        let b_id = b.session.avatars.local_id.unwrap();
        wait_for(&mut a, "other player", |s| s.avatars.actors.contains_key(&b_id));
        // The server's ordinary placement refuses the generator's action (53), so a super
        // mod puts one beside the owner with /unsafeedit (smod_tools.hpp).
        a.session.send_chat("/makemeasmod101").unwrap();
        wait_for(&mut a, "smod", |s| s.console.iter().any(|l| l.contains("super mod")));
        // Radius 1 reaches no tile of a standing player: their centre is a pixel too low.
        // Plain /edit skips tiles under a world lock.
        a.session.send_chat("/unsafeedit add 2 game generator").unwrap();
        let find = |s: &Session| {
            let world = s.world.as_ref().unwrap();
            let width = world.width as i32;
            let feet = s.avatars.local()?.position.map(|v| v / 32.);
            let tiles = world.tiles.iter().enumerate().filter(|(_, t)| t.foreground == GENERATOR);
            tiles
                .map(|(i, _)| [i as i32 % width, i as i32 / width])
                .min_by_key(|t| {
                    let d = [t[0] as f32 - feet[0], t[1] as f32 - feet[1]];
                    ((d[0] * d[0] + d[1] * d[1]) * 100.) as i32
                })
        };
        wait_for(&mut a, "generator placed", |s| find(s).is_some());
        let tile = find(&a.session).unwrap();

        let team = |s: &Session| s.avatars.local().unwrap().extra.battle.team;
        let themed = |s: &Session| {
            s.server.music.iter().any(|event| {
                matches!(event, MusicEvent::Play { file, .. } if file == "audio/mp3/battle_theme_loop.mp3")
            })
        };
        for c in [&a, &b] {
            assert!(!c.session.avatars.battle.active && team(&c.session) == 0xff && !themed(&c.session));
        }

        wrench(&mut a, tile);
        wait_for(&mut a, "generator dialog", |s| {
            s.dialog.as_ref().is_some_and(|d| d.name == "game_edit")
        });
        confirm(&mut a, "start");
        for c in [&mut a, &mut b] {
            wait_for(c, "battle state", |s| s.avatars.battle.active);
            assert_eq!(c.session.avatars.battle.name, "Classic Deathmatch");
            assert!(themed(&c.session), "no battle music: {:?}", c.session.server.music);
        }
        wait_for(&mut b, "joined", |s| team(s) != 0xff);
        assert!(said(&b, "You joined the game!"), "{:?}", b.session.console);
        wait_for(&mut a, "guest's team", |s| s.avatars.actors[&b_id].extra.battle.team != 0xff);
        assert_eq!(team(&a.session), 0xff, "the lock owner plays without Owner Plays");

        a.session.server.music.clear();
        b.session.server.music.clear();
        wrench(&mut a, tile);
        wait_for(&mut a, "running dialog", |s| {
            s.dialog.as_ref().is_some_and(|d| d.name == "game_inprog")
        });
        confirm(&mut a, "quit");
        for c in [&mut a, &mut b] {
            wait_for(c, "battle end", |s| !s.avatars.battle.active);
            assert_eq!(team(&c.session), 0xff);
            assert!(c.session.server.music.contains(&MusicEvent::Stop), "{:?}", c.session.server.music);
        }
        assert_eq!(a.session.avatars.actors[&b_id].extra.battle.team, 0xff);
    }
    #[test]
    #[ignore = "requires dedicated local modern fixture, with media gate bypassed"]
    fn modern_trade_loopback() {
        let mut a = guest("TradeA");
        let mut b = guest("TradeB");
        let b_id = b.session.avatars.local_id.unwrap();
        wait_for(&mut a, "other player", |s| {
            s.avatars.actors.contains_key(&b_id)
        });
        let a_id = a.session.avatars.local_id.unwrap();
        for expected in [0, 370] {
            if a.session.inventory.selected != 370 {
                assert!(a.session.select_item(370).unwrap());
            }
            assert!(a.session.select_item(370).unwrap());
            wait_for(&mut a, "wear shorts", |s| {
                s.avatars.local().unwrap().clothing[2] == expected
            });
            wait_for(&mut b, "remote shorts", |s| {
                s.avatars.actors[&a_id].clothing[2] == expected
            });
            assert_eq!(
                a.session.inventory.stacks[&370].flags & 1,
                u8::from(expected != 0)
            );
        }
        let shirt = a
            .session
            .items
            .as_ref()
            .unwrap()
            .records
            .iter()
            .position(|i| i.action == 20 && i.clothing_type == 1 && !i.texture.is_empty())
            .unwrap() as u16;
        a.session.send_chat(&format!("/give {shirt} 1")).unwrap();
        wait_for(&mut a, "new shirt", |s| s.inventory.quantity(shirt) == 1);
        if a.session.inventory.selected != shirt {
            assert!(a.session.select_item(shirt).unwrap());
        }
        assert!(a.session.select_item(shirt).unwrap());
        wait_for(&mut a, "wear shirt", |s| {
            s.avatars.local().unwrap().clothing[1..3] == [shirt, 370]
        });
        wait_for(&mut b, "remote shirt", |s| {
            s.avatars.actors[&a_id].clothing[1] == shirt
        });
        a.session.send_chat(&format!("/trash {shirt} 1")).unwrap();
        wait_for(&mut a, "shirt removed", |s| {
            s.avatars.local().unwrap().clothing[1] == 0 && s.inventory.quantity(shirt) == 0
        });
        b.session.set_skin(0x123456ff).unwrap();
        b.session.send_chat("Hello world").unwrap();
        b.poll();
        wait_for(&mut a, "remote skin and chat", |s| {
            s.avatars.actors[&b_id].skin == 0x123456ff
                && s.talk_bubbles.iter().any(|b| b.text == "Hello world")
        });
        b.session.send_chat("/omg").unwrap();
        b.poll();
        wait_for(&mut a, "emote", |s| {
            s.avatars.actors[&b_id].pose.emote() == Some(crate::emotes::Emote::Omg)
        });
        let before = [
            a.session.inventory.quantity(2),
            b.session.inventory.quantity(2),
        ];
        for button in ["back", "accept"] {
            if button == "back" {
                a.session.inventory.select(32);
                assert!(a.session.wrench_player(b_id).unwrap());
                wait_for(&mut a, "remote popup", |s| {
                    s.dialog.as_ref().is_some_and(|d| d.name == "popup")
                });
                confirm(&mut a, "trade");
            } else {
                a.session.send_chat(&format!("/trade {b_id}")).unwrap();
            }
            // OnStartTrade opens the clicker's window, which then sends trade_started.
            wait_for(&mut a, "own trade window", |s| s.trade.is_some());
            a.poll();
            wait_for(&mut b, "request", |s| {
                s.console.iter().any(|m| m.contains("wants to trade"))
            });
            // OnStartTrade reaches only the clicker; the partner gets the TRADE ALERT.
            assert!(!b.session.trading());
            b.session.console.clear();
            b.session
                .send_chat(&format!("/trade {}", a.session.avatars.local_id.unwrap()))
                .unwrap();
            b.poll();
            a.session.console.clear();
            wait_for(&mut b, "invite", |s| s.trade.is_some());
            b.poll();
            // The mutual request opens the trade on the server: both receive OnTradeStatus.
            wait_for(&mut a, "start", |s| {
                s.trade.as_ref().is_some_and(|t| t.their_caption.contains("offer"))
            });
            a.session.send_chat("/offer 2").unwrap();
            wait_for(&mut a, "quantity", |s| {
                s.dialog.as_ref().is_some_and(|d| d.name == "trade_item")
            });
            a.session.dialog.as_mut().unwrap().inputs[0].value = "3".into();
            a.session.close_dialog(true);
            wait_for(&mut a, "own offer", |s| {
                s.trade.as_ref().is_some_and(|t| t.mine.slots == [(2, 3)])
            });
            wait_for(&mut b, "peer offer", |s| {
                s.trade.as_ref().is_some_and(|t| t.theirs.slots == [(2, 3)])
            });
            if button == "back" {
                // The reference rate limit: one add or remove each 500 ms.
                let pace = || std::thread::sleep(Duration::from_millis(550));
                pace();
                a.session.send_chat("/offer 370").unwrap();
                wait_for(&mut a, "single", |s| {
                    s.trade.as_ref().unwrap().mine.slots == [(2, 3), (370, 1)]
                });
                for id in [15, 5] {
                    pace();
                    a.session.send_chat(&format!("/offer {id}")).unwrap();
                    wait_for(&mut a, "stack", |s| s.dialog.is_some());
                    a.session.dialog.as_mut().unwrap().inputs[0].value = "1".into();
                    a.session.close_dialog(true);
                    wait_for(&mut a, "added", |s| {
                        s.trade.as_ref().unwrap().mine.slots.last() == Some(&(id, 1))
                    });
                }
                assert_eq!(
                    a.session.trade.as_ref().unwrap().mine.slots,
                    [(2, 3), (370, 1), (15, 1), (5, 1)]
                );
                for (left, id) in [370, 15, 5, 2].into_iter().enumerate().map(|(n, id)| (3 - n, id)) {
                    pace();
                    // A filled own box sends rem_trade (OnOwnTradeBoxClicked 1407c1fa0).
                    a.session.send_chat(&format!("/remove {id}")).unwrap();
                    wait_for(&mut a, "remove", |s| {
                        s.trade.as_ref().unwrap().mine.slots.len() == left
                    });
                }
            }
            // Accept echoes the partner's rows, so each side must hold the current offer first.
            let offered = a.session.trade.as_ref().unwrap().mine.slots.clone();
            wait_for(&mut b, "current peer offer", |s| {
                s.trade.as_ref().is_some_and(|t| t.theirs.slots == offered)
            });
            // Accepting is refused for two seconds after the deal changes.
            std::thread::sleep(Duration::from_millis(2100));
            a.poll();
            b.poll();
            a.session.send_chat("/accept").unwrap();
            b.session.send_chat("/accept").unwrap();
            a.poll();
            b.poll();
            for client in [&mut a, &mut b] {
                wait_for(client, "confirmation", |s| {
                    s.dialog.as_ref().is_some_and(|d| d.name == "trade_confirm")
                });
            }
            confirm(&mut a, "accept");
            wait_for(&mut a, "waiting", |s| {
                s.talk_bubbles
                    .iter()
                    .any(|b| b.text.contains("waiting for other player to accept"))
            });
            assert_eq!(
                [
                    a.session.inventory.quantity(2),
                    b.session.inventory.quantity(2)
                ],
                before
            );
            confirm(&mut b, button);
            for client in [&mut a, &mut b] {
                wait_for(client, "finish", |s| {
                    s.console.iter().any(|line| {
                        line.contains(if button == "back" {
                            "Trade canceled by"
                        } else {
                            "TradeA traded 3 "
                        })
                    })
                });
            }
            if button == "back" {
                assert_eq!(
                    [
                        a.session.inventory.quantity(2),
                        b.session.inventory.quantity(2)
                    ],
                    before
                );
            }
        }
        wait_for(&mut a, "giver", |s| {
            s.inventory.quantity(2) == before[0] - 3
        });
        wait_for(&mut b, "recipient", |s| {
            s.inventory.quantity(2) == before[1] + 3
        });
        let target = [1536., 768.];
        b.session
            .avatars
            .actors
            .get_mut(&b_id)
            .unwrap()
            .correct_for_profile(target, ProtocolVersion::Modern562)
            .unwrap();
        b.move_players(crate::avatar::Input::default(), 0.);
        let deadline = std::time::Instant::now() + Duration::from_secs(3);
        while a.session.avatars.actors[&b_id].position != target {
            a.poll();
            b.poll();
            a.move_players(crate::avatar::Input::default(), 0.016);
            assert!(
                std::time::Instant::now() < deadline,
                "remote position never synchronized"
            );
            std::thread::sleep(Duration::from_millis(15));
        }
        b.session.leave_world().unwrap();
        b.poll();
        wait_for(&mut a, "remote removed", |s| {
            !s.avatars.actors.contains_key(&b_id)
        });
        assert!(
            a.session
                .talk_bubbles
                .iter()
                .all(|bubble| bubble.actor != b_id)
        );
        a.session.quit();
        a.poll();
    }
}
