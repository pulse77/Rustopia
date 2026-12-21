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
    fn summary(&self) -> String {
        let items = if self.slots.is_empty() {
            "nothing".to_string()
        } else {
            self.slots
                .iter()
                .map(|(id, n)| format!("{n} x #{id}"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        format!(
            "{items}{}",
            if self.accepted { " (accepted)" } else { "" }
        )
    }
}

#[derive(Debug, Default)]
pub struct Trade {
    partner: i32,
    name: String,
    mine: Offer,
    theirs: Offer,
}

impl Session {
    pub fn trading(&self) -> bool {
        self.trade.is_some()
    }

    fn trade_notice(&mut self, msg: String) {
        self.interaction_hint = msg.clone();
        self.console.push_back(msg);
        if self.console.len() > CONSOLE_HISTORY_LIMIT {
            self.console.pop_front();
        }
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
            b"OnForceTradeEnd" => {
                self.trade = None;
                if self
                    .dialog
                    .as_ref()
                    .is_some_and(|d| matches!(d.name.as_str(), "trade_item" | "trade_confirm"))
                {
                    self.dialog = None;
                    self.dialog_revision = self.dialog_revision.wrapping_add(1);
                }
            }
            b"OnStartTrade" if self.state == State::WorldLoaded => {
                let partner = id(&slots[2])?;
                let Some(Variant::String(player)) = &slots[1] else {
                    return Err("missing trade partner".into());
                };
                if self.avatars.local_id == Some(partner) {
                    return Err("cannot trade with self".into());
                }
                self.trade = Some(Trade {
                    partner,
                    name: String::from_utf8_lossy(&player[..player.len().min(64)]).into_owned(),
                    ..Default::default()
                });
                self.outgoing.push_back(wire::text_packet(
                    2,
                    &format!("action|trade_started\nnetid|{partner}\n"),
                ));
                self.trade_notice(format!(
                    "Trade with {}. Use /offer <item ID>, /accept or /cancel.",
                    String::from_utf8_lossy(&player[..player.len().min(64)])
                ));
            }
            // 5.63 TradeMenu::UpdateTradeStatus (1407c4cb0; 5.43 140e167b0).
            b"OnTradeStatus" => {
                let Some(trade) = self.trade.as_mut() else {
                    return Ok(true);
                };
                let actor = id(&slots[1])?;
                let status: &[u8] = match &slots[4] {
                    Some(Variant::String(status)) => status,
                    _ => {
                        self.log.event(format_args!("trade status without a status string"));
                        b""
                    }
                };
                if actor != trade.partner && Some(actor) != self.avatars.local_id {
                    // 1407c4dbb: any other net ID writes this text into the partner box.
                    self.trade_notice("Error occured.  Just cancel.".into());
                    return Ok(true);
                }
                let (offer, reset) = Offer::read(status);
                if actor == trade.partner {
                    // 1407c4e20: partner accepted (+0x12e) = accepted; a reset then clears only
                    // the own accept (SetAccept 1407c34e0 writes +0x12c alone).
                    if trade.theirs.slots != offer.slots {
                        self.scene_revision = self.scene_revision.wrapping_add(1);
                    }
                    trade.theirs = offer;
                    if reset {
                        trade.mine.accepted = false;
                    }
                } else {
                    // 1407c4d33: a reset clears both accepts (+0x12e = 0, SetAccept(false));
                    // otherwise own accept = accepted. The own "locked" line is parsed into a
                    // discarded temporary (1407c4d5a), so the lock flag never changes state.
                    let accepted = offer.accepted && !reset;
                    trade.mine = Offer { accepted, ..offer };
                    if reset {
                        trade.theirs.accepted = false;
                    }
                }
                let msg = format!(
                    "You give {}. You get {}.",
                    trade.mine.summary(),
                    trade.theirs.summary()
                );
                self.trade_notice(msg);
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
        if self.trade.is_none() {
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

    pub(super) fn trade_command(&mut self, text: &str) -> Result<bool, String> {
        let mut words = text.split_whitespace();
        let cmd = words.next().unwrap_or("");
        if !matches!(cmd, "/trade" | "/offer" | "/remove" | "/accept" | "/cancel" | "/tradelock" | "/tradeprices") {
            return Ok(false);
        }
        let arg = words.next();
        if words.next().is_some() {
            return Err("Unexpected trade command argument.".into());
        }
        let request = if cmd == "/trade" {
            let target = arg
                .and_then(|x| x.parse::<i32>().ok())
                .ok_or("Use /trade <player net ID>")?;
            if self.trade.is_some()
                || Some(target) == self.avatars.local_id
                || !self.avatars.actors.contains_key(&target)
            {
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
            match (cmd, arg) {
                ("/offer", Some(value)) => {
                    let item = value.parse::<u16>().map_err(|_| "Use /offer <item ID>")?;
                    if matches!(item, 0 | 18 | 32) || self.inventory.quantity(item) == 0 {
                        return Err("Item unavailable to offer.".into());
                    }
                    format!("action|mod_trade\nitemID|{item}\n")
                }
                // 5.63 OnOwnTradeBoxClicked (1407c1fa0): a filled own box sends rem_trade.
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
                    let trade = self.trade.as_ref().unwrap();
                    let mut text =
                        format!("action|trade_accept\nstatus|{}\n", u8::from(!trade.mine.accepted));
                    for (id, count) in trade.theirs.slots.iter().take(4) {
                        text += &format!("item|{id}|{count}\n");
                    }
                    // 1407c2930: SetAccept(this, !accepted) flips the own mark right away.
                    let trade = self.trade.as_mut().unwrap();
                    trade.mine.accepted = !trade.mine.accepted;
                    text
                }
                // 5.63 CancelTrade sends trade_cancel and closes the menu (KillTradeMenu).
                ("/cancel", None) => {
                    self.trade = None;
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
    fn modern_trade_capture_status_reset_and_cancel() {
        let mut s = Session::new("Test").unwrap();
        s.profile = ProtocolVersion::Modern562;
        s.state = State::WorldLoaded;
        s.avatars.local_id = Some(17);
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
        assert_eq!(s.interaction_hint, "Error occured.  Just cancel.");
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
                s.trade.is_some() && s.console.iter().any(|m| m.starts_with("You give"))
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
