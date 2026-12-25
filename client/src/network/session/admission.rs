//! From the server's hello to the world selector: the login text, the acceptance, the item
//! database, the media check and `enter_game`.
use super::*;
use crate::network::{auth, media_job};
use std::borrow::Cow;

/// `ConnectOnLogonAccepted` long form (logonMode > 1). The `invitedWorld` and
/// `crossplaySetting` value sources are not recovered; these are the captured values.
const LONG_ENTER_GAME: &str = "action|enter_game\ninvitedWorld|\ncrossplaySetting|0\n";

impl Session {
    pub(super) fn receive_hello(&mut self, now: Duration) -> Result<(), String> {
        self.admission = Default::default();
        self.admission_timeout_detail = None;
        self.state = State::AwaitAcceptance;
        self.deadline = Some(now + Duration::from_secs(10));
        // Protocol/version/name are recovered. Minimal guest identity is a private-fixture
        // implementation choice: machine/executable hashes and account login remain unported.
        let login = self.login_text()?;
        self.outgoing.text(&login);
        Ok(())
    }

    /// The call named `ACCEPT`.
    pub(super) fn accept_logon(&mut self, slots: &Slots) -> Result<(), String> {
        // Explicit private feature negotiation. PAW feature 10 is not a protocol number.
        self.trade_prices = matches!(&slots[5], Some(Variant::String(settings))
            if settings.split(|&b| b == b'|').any(|field| field == b"trade_price=1"));
        self.server_message = None;
        let Some(Variant::UInt(hash)) = slots[1] else {
            return Err("acceptance item hash must be uint32 in slot one".into());
        };
        let modern = self.profile.modern();
        if modern {
            self.logged_on = true;
            // Slots 5 and 6 (settings string, player-tribute hash).
            self.accept_server_settings(slots);
            // 5.63 `ConnectOnLogonAccepted` (0x140b04aa0): `cmp logonMode,1; jle`
            // selects the item/media check; logonMode > 1 sends the long enter_game
            // at once. `OnInitialLogonAccepted` then sends packet 24.
            // This client needs a parsed item database for maps, so without one it
            // still runs the item check (native always has items.dat on disk).
            if self.logon_mode > 1 && self.items.is_some() {
                self.state = State::AwaitWorldSelect;
                self.outgoing.text(LONG_ENTER_GAME);
                self.send_app_check(slots);
                self.deadline = Some(self.clock + Duration::from_secs(10));
                return Ok(());
            }
            // The item/media branch defers enter_game, so packet 24 leaves first
            // (5.59 capture: TX 24 seq 16, then enter_game seq 17).
            self.send_app_check(slots);
            if self.items.is_some() && self.modern_item_hash == hash && self.modern_media_hash == Some(hash) {
                self.state = State::CheckingMedia;
                self.check_player_tribute();
                return self.media_ready(self.clock);
            }
        }
        if let (Some(Variant::String(host)), Some(Variant::String(prefix))) = (&slots[2], &slots[3]) {
            self.cdn = Some((
                String::from_utf8(host.clone()).map_err(|_| "CDN host is not UTF-8")?,
                String::from_utf8(prefix.clone()).map_err(|_| "CDN prefix is not UTF-8")?,
            ));
        }
        if let Some(bytes) = self.cached_items(hash) {
            self.install_items(bytes.into(), hash, ItemSource::Cached)?;
        } else {
            self.state = State::AwaitItems { hash };
            self.outgoing.text("action|refresh_item_data\n");
            // Transfer deadline is a rewrite policy; measured from the most recent poll/tick.
            self.deadline = Some(self.clock + Duration::from_secs(30));
        }
        if modern {
            self.check_player_tribute();
        }
        Ok(())
    }

    fn cached_items(&mut self, hash: u32) -> Option<Vec<u8>> {
        let kept = self.cache.take().filter(|bytes| items::hash(bytes) == hash);
        kept.or_else(|| media_job::catalog(self.updater.as_ref()?, hash))
    }

    /// Game packet 16: the item database.
    pub(super) fn receive_items(&mut self, update: &Update) -> Result<(), String> {
        let State::AwaitItems { hash } = self.state else {
            return Err("unsolicited item database".into());
        };
        let bytes = item_download::decode(update.extension, update.delay as u32)?;
        let actual = items::hash(&bytes);
        if actual != hash {
            return Err(format!(
                "Item database mismatch ({} bytes, expected {hash:08x}, got {actual:08x})",
                bytes.len()
            ));
        }
        self.install_items(bytes, hash, ItemSource::Downloaded)
    }

    // Both sources have already matched the acceptance hash. Move owned
    // storage back into the cache after parsing instead of copying it.
    fn install_items(&mut self, bytes: Cow<'_, [u8]>, hash: u32, source: ItemSource) -> Result<(), String> {
        let database = ItemDatabase::parse_for_profile(&bytes, self.profile)
            .map_err(|error| format!("invalid item database: {error}"))?;
        let (version, count) = (database.version, database.records.len());
        let info = format!("items validated source={source:?} version={version} count={count} bytes={}", bytes.len());
        self.log.event(format_args!("{info}"));
        auth::diagnostics::update(&info);
        if source == ItemSource::Downloaded
            && let Some(config) = &self.updater
            && media_job::save_catalog(config, hash, &bytes).is_err()
        {
            auth::diagnostics::record("catalog cache write failed");
        }
        self.state = State::ItemsValidated { hash, version, count, source };
        self.items = Some(Arc::new(database));
        self.modern_item_hash = hash;
        if self.profile.modern() {
            self.cache = Some(bytes.into_owned());
        }
        self.deadline = None;
        Ok(())
    }

    pub fn begin_media(&mut self, now: Duration) -> Result<(), String> {
        if !matches!(self.state, State::ItemsValidated { .. }) {
            return Err("media validation requires validated items".into());
        }
        self.state = State::CheckingMedia;
        // A separate worker watchdog handles no-progress stalls.
        self.deadline = Some(now + Duration::from_secs(900));
        Ok(())
    }

    pub fn media_ready(&mut self, now: Duration) -> Result<(), String> {
        if self.state != State::CheckingMedia {
            return Err("media completion arrived outside the media gate".into());
        }
        if self.profile.modern() {
            self.modern_media_hash = Some(self.modern_item_hash);
        }
        self.state = State::AwaitWorldSelect;
        // Packet 24 already went out at acceptance (`OnInitialLogonAccepted`).
        let long = self.profile.modern() && self.logon_mode > 1;
        self.outgoing.text(if long { LONG_ENTER_GAME } else { "action|enter_game\n" });
        self.deadline = Some(now + Duration::from_secs(10));
        Ok(())
    }
}
