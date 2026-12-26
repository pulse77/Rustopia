//! 5.63 Play flow between the start screen and the login page.
//!
//! `StartScreenController` OnPlay (140b38db0) applies [`Save::apply_play`] and
//! pushes `PreloginController` (ctor 140b32b80, built by 140b37fd0). Its
//! `OnShow` (140b333d0) sets state 1; `OnActivate` (140b334c0) switches on
//! `[this+0x3e8]` each time the controller becomes active again:
//!
//! 1. Push `LocationRequestController` (140b32850). Its result callback
//!    (140b339a0) stores the location; a result that needs no age gate sets
//!    `AgeRequested` = 1 (14080e870) and goes to state 4, otherwise state 3.
//!    The failure callback (140b33a20) logs "LocationRequestController failed"
//!    and goes to state 3.
//! 2. `AgeGatePopup` with `[waiting_message2]`. No writer of state 2 was found
//!    in 140b32000..140b3e000, so it is not modelled.
//! 3. When the age is known (`AgeRequested` != 0, 14080dbd0) and the legal
//!    screen was shown (`LegalShown`, 14080dd90), go to state 4; otherwise push
//!    `AgeSelectScreen` (140b326e0 → 140ad51e0, `AgeSelectionPopup.rml`). Its
//!    accept (140ad5d00) needs an age above 0, stores it as the player age and
//!    sets `AgeRequested` = 1, then its callback sets state 4 (140b33b40).
//! 4. Build 140b3ca70 inside `UserConsentController` (1407c6d70 → 140b3d530),
//!    which fetches the Ubisoft permission statuses behind a loading popup
//!    (`[waiting_message3]`, retry on `[age_screen_network_error]`).
//!
//! This client has neither the location service nor the consent service, so
//! state 1 takes the native failure path and state 4 completes at once, leading
//! to this client's login page. It has no legal screen either, so accepting the
//! age also sets `LegalShown`, or the age would be asked for on every Play.
use crate::save::Save;

/// What the title flow shows next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// `AgeSelectionPopup.rml`.
    AgeSelect,
    /// Consent finished: continue to the login page.
    Login,
}

/// `PreloginController` state, `[this+0x3e8]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Prelogin {
    pub state: u8,
}

/// The age slider range of `AgeSelectionPopup.rml` (min 0, max 25, "25+").
pub const MAX_AGE: i32 = 25;

impl Prelogin {
    /// OnPlay: apply the settings and start at state 1 (OnShow 140b333d0).
    pub fn start(save: &mut Save) -> Self {
        save.apply_play();
        Self { state: 1 }
    }
    /// Runs OnActivate until a screen must be shown.
    pub fn advance(&mut self, save: &Save) -> Step {
        loop {
            match self.state {
                1 => {
                    // No location service: the failure callback 140b33a20.
                    eprintln!("LocationRequestController failed");
                    self.state = 3;
                }
                3 => {
                    let age_known = save.integer("AgeRequested", 0) != 0;
                    let legal_shown = save.integer("LegalShown", 0) != 0;
                    if age_known && legal_shown {
                        self.state = 4;
                    } else {
                        return Step::AgeSelect;
                    }
                }
                _ => {
                    // UserConsentController: no consent service here.
                    self.state = 4;
                    return Step::Login;
                }
            }
        }
    }
    /// AgeSelectScreen accept (140ad5d00). Returns false while the age is 0,
    /// when the Confirm button is disabled (`AgeInfoModel.CurrentAge == 0`).
    pub fn accept_age(&mut self, save: &mut Save, age: i32) -> bool {
        if age <= 0 {
            return false;
        }
        save.set("player_age", 9, age.min(MAX_AGE).to_le_bytes().to_vec());
        save.set("AgeRequested", 9, 1i32.to_le_bytes().to_vec());
        save.set("LegalShown", 9, 1i32.to_le_bytes().to_vec());
        self.state = 4;
        true
    }
}

/// English strings of the screens, from `GameData/Localization/Localization.xml`
/// when the installed 5.63 game is present (read in place), with the same
/// English text as a fallback.
pub struct Texts {
    pub age_top: String,
    pub age_select: String,
    pub age_label: String,
    pub age_confirm: String,
}

impl Texts {
    /// Loaded once per process.
    pub fn get() -> &'static Texts {
        static TEXTS: std::sync::OnceLock<Texts> = std::sync::OnceLock::new();
        TEXTS.get_or_init(Texts::load)
    }
    fn load() -> Self {
        let xml = localization_path()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .unwrap_or_default();
        let get = |id: &str, fallback: &str| lookup(&xml, id).unwrap_or_else(|| fallback.to_owned());
        Self {
            age_top: get(
                "[age_screen_top_text]",
                "Please confirm your age below. This is a privacy setting and will not impact gameplay:",
            ),
            age_select: get("[age_screen_select_text]", "Set your age: "),
            age_label: get("[age_screen_age_text]", "Age"),
            age_confirm: get("[age_screen_confirm_button]", "Confirm Age"),
        }
    }
}

fn localization_path() -> Option<std::path::PathBuf> {
    crate::storage::game_files("GameData/Localization/Localization.xml").next()
}

/// `<String id="ID">text</String>` with the common XML entities decoded.
fn lookup(xml: &str, id: &str) -> Option<String> {
    let open = format!("<String id=\"{id}\">");
    let start = xml.find(&open)? + open.len();
    let end = start + xml[start..].find("</String>")?;
    Some(
        xml[start..end]
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&apos;", "'")
            .replace("&amp;", "&"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_play_asks_for_the_age_then_continues_to_login() {
        let mut save = Save::default();
        let mut flow = Prelogin::start(&mut save);
        assert_eq!(save.integer("swearFilter", 0), 1);
        assert_eq!(flow.advance(&save), Step::AgeSelect);
        assert_eq!(flow.state, 3);
        assert!(!flow.accept_age(&mut save, 0));
        assert!(flow.accept_age(&mut save, 30));
        assert_eq!(save.signed("player_age"), Some(MAX_AGE));
        assert_eq!(save.signed("AgeRequested"), Some(1));
        assert_eq!(flow.advance(&save), Step::Login);
        // The next Play goes straight to login.
        assert_eq!(Prelogin::start(&mut save).advance(&save), Step::Login);
    }

    #[test]
    fn known_age_and_shown_legal_skip_the_age_screen() {
        let mut save = Save::default();
        save.set("AgeRequested", 9, 1i32.to_le_bytes().to_vec());
        let mut flow = Prelogin::start(&mut save);
        // LegalShown is still 0: the age screen is shown again.
        assert_eq!(flow.advance(&save), Step::AgeSelect);
        save.set("LegalShown", 9, 1i32.to_le_bytes().to_vec());
        let mut flow = Prelogin::start(&mut save);
        assert_eq!(flow.advance(&save), Step::Login);
        assert_eq!(flow.state, 4);
    }

    #[test]
    fn localization_lookup_decodes_entities() {
        let xml = r#"<String id="[a]">x &amp; y</String><String id="[b]">`4z``</String>"#;
        assert_eq!(lookup(xml, "[a]").as_deref(), Some("x & y"));
        assert_eq!(lookup(xml, "[b]").as_deref(), Some("`4z``"));
        assert_eq!(lookup(xml, "[c]"), None);
    }
}
