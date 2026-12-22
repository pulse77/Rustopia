// SPDX-License-Identifier: MIT
use super::*;

fn modern_session() -> Session {
    let mut session = Session::new("Probe").unwrap();
    session.profile = ProtocolVersion::Modern562;
    session.state = State::WorldLoaded;
    session
}

const SCREEN: &str = "add_image_button||interface/large/banner.rttex|bannerlayout|||\nadd_countdown|3h|x|enable\nadd_button|claimbutton|Claim|noflags|0|0|\nend_dialog|daily||Close|\n";

fn call(s: &mut Session, name: &str, value: Variant) {
    let slots = [Some(Variant::String(name.as_bytes().to_vec())), Some(value), None, None, None, None, None];
    s.callback_for(-1, slots).unwrap();
}
fn claim(s: &Session) -> usize {
    let records = &s.dialog.as_ref().unwrap().records;
    records.iter().position(|r| matches!(r, crate::dialog::Record::Button { name, .. } if name == "claimbutton")).unwrap()
}

#[test]
fn the_daily_reward_is_claimed_once_by_a_click() {
    let mut s = modern_session();
    call(&mut s, "OnDailyRewardRequest", Variant::String(SCREEN.as_bytes().to_vec()));
    assert!(s.dialog.as_ref().unwrap().daily.as_ref().unwrap().active());
    let revision = s.dialog_revision;
    call(&mut s, "OnDailyRewardRequest", Variant::String(SCREEN.as_bytes().to_vec()));
    assert_eq!(s.dialog_revision, revision, "a second request is ignored while it is open");
    s.outgoing.clear();
    let button = claim(&s);
    assert!(s.is_daily_button(button));
    assert!(s.click_dialog_button(button));
    let sent: Vec<_> = std::iter::from_fn(|| s.take_outgoing()).collect();
    assert_eq!(sent.iter().filter(|p| **p == wire::text_packet(2, "action|claimdailyreward\n")).count(), 1);
    assert!(s.dialog.is_none());
}

#[test]
fn a_greyed_claim_sends_nothing() {
    let mut s = modern_session();
    let text = SCREEN.replace("enable", "disable");
    call(&mut s, "OnDailyRewardRequest", Variant::String(text.into_bytes()));
    s.outgoing.clear();
    let button = claim(&s);
    s.click_dialog_button(button);
    assert!(s.outgoing.is_empty() && s.dialog.is_some());
}

#[test]
fn menus_hide_and_return() {
    use crate::daily_reward::{Part, ScreenMode};
    let mut s = modern_session();
    call(&mut s, "OnHideMenusRequest", Variant::UInt(1));
    assert!(!s.screen_mode.shows(Part::RightButtons));
    call(&mut s, "OnHideMenusRequest", Variant::UInt(0));
    assert_eq!(s.screen_mode, ScreenMode::Normal);
}
