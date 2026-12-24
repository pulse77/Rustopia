//! The three party members at the left edge (`OnPartyUIUpdate` 5.63 `14055bb50`,
//! `UpdatePartyUI` `140786940`). Unlike the PvE rooms they were made for, they have no protocol
//! check, so the server may show them in any world. The layout of a member (`140dd7de0`) and
//! what a press sends were read in 5.43 only, unverified in 5.63.
use crate::{
    network::wire::Variant,
    render::{Action, Canvas, Hit, Rect, Resources},
};
use std::time::Duration;

const BUTTON: &str = "interface/large/guild_button.rttex";
pub const ART: [&str; 1] = [BUTTON];
const FADE: Duration = Duration::from_millis(300);
const MAX_NAME: usize = 64;

#[derive(Clone, Debug, Default, PartialEq)]
struct Slot {
    id: i32,
    name: String,
    /// When it was taken away; it fades from then on.
    gone: Option<Duration>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Party([Option<Slot>; 3]);

impl Party {
    /// Three IDs, then three names. A negative ID empties its place, and so does a call without
    /// the IDs.
    pub fn receive(&mut self, args: &[Option<Variant>], now: Duration) {
        for (i, slot) in self.0.iter_mut().enumerate() {
            let id = match args.get(i) {
                Some(Some(Variant::Int(id))) => *id,
                Some(Some(Variant::UInt(id))) => i32::try_from(*id).unwrap_or(-1),
                _ => -1,
            };
            if id < 0 {
                if let Some(slot) = slot.as_mut().filter(|s| s.gone.is_none()) {
                    slot.gone = Some(now);
                }
                continue;
            }
            let name = match args.get(i + 3) {
                Some(Some(Variant::String(name))) => String::from_utf8_lossy(name).chars().take(MAX_NAME).collect(),
                _ => String::new(),
            };
            *slot = Some(Slot { id, name, gone: None });
        }
    }
    /// The request a pressed member sends.
    pub fn profile(id: i32) -> String {
        format!("action|pveprofile\n|growid|{id}\n")
    }
    pub fn draw(&self, c: &mut Canvas, res: &Resources, now: Duration) {
        for (i, slot) in self.0.iter().enumerate() {
            let Some(slot) = slot else { continue };
            let left = slot.gone.map_or(1., |at| 1. - now.saturating_sub(at).as_secs_f32() / FADE.as_secs_f32());
            if left <= 0. {
                continue;
            }
            let fade = |[r, g, b]: [u8; 3]| [r, g, b, (255. * left) as u8];
            let place = member([c.width as f32, c.height as f32], i);
            if let Some(texture) = res.textures.get(BUTTON) {
                c.texture(texture, place.button, fade([255; 3]));
            }
            let (font, scale) = res.font(c.height as f32 / 40.);
            let [x, y] = place.name;
            let wide = font.text_width(&slot.name, scale);
            let high = f32::from(font.line_height) * scale;
            c.text(font, &slot.name, x - wide * 0.5, y - high * 0.5, scale, fade([255; 3]), false);
            // No caller of the original ever fills the bar (5.43).
            c.rect(place.health, fade([12, 46, 68]));
            if slot.gone.is_none() {
                c.hits.push(Hit { rect: place.button, action: Action::PartyMember(slot.id) });
            }
        }
    }
}

struct Place {
    button: Rect,
    /// Middle of the name.
    name: [f32; 2],
    health: Rect,
}
fn member([w, h]: [f32; 2], slot: usize) -> Place {
    let size = h * 0.05;
    let (x, y) = (w * 0.025, h * (0.1 + [0.05, 0.15, 0.35][slot]));
    Place {
        button: Rect { x, y, w: size, h: size },
        name: [x + size * 0.5, y + size * 1.45],
        health: Rect { x, y: y + size * 1.05, w: size, h: size * 0.15 },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(ids: [i32; 3], names: [&str; 3]) -> Vec<Option<Variant>> {
        let ids = ids.map(|id| Some(Variant::Int(id)));
        let names = names.map(|n| Some(Variant::String(n.as_bytes().to_vec())));
        ids.into_iter().chain(names).collect()
    }
    #[test]
    fn a_call_fills_and_empties_the_places() {
        let mut party = Party::default();
        party.receive(&call([7, -1, 9], ["Ann", "", "Bo"]), Duration::ZERO);
        assert_eq!(party.0.each_ref().map(|s| s.as_ref().map(|s| (s.id, s.name.as_str()))), [
            Some((7, "Ann")),
            None,
            Some((9, "Bo"))
        ]);
        let later = Duration::from_secs(5);
        party.receive(&call([-1, 8, 9], ["", "Cy", "Bo"]), later);
        assert_eq!(party.0[0].as_ref().unwrap().gone, Some(later));
        assert_eq!(party.0[1].as_ref().unwrap().id, 8);
        // Emptying it again does not start the fade anew.
        party.receive(&[], later * 2);
        assert_eq!(party.0[0].as_ref().unwrap().gone, Some(later));
        assert_eq!(party.0[1].as_ref().unwrap().gone, Some(later * 2));
    }
    #[test]
    fn wrong_types_and_long_names_do_no_harm() {
        let mut party = Party::default();
        let text = Some(Variant::String(vec![b'x'; 5000]));
        party.receive(&[text.clone(), Some(Variant::Int(3)), None, None, text], Duration::ZERO);
        assert!(party.0[0].is_none() && party.0[2].is_none());
        assert_eq!(party.0[1].as_ref().unwrap().name.len(), MAX_NAME);
    }
    #[test]
    fn members_stand_at_the_left_edge() {
        let place = member([1000., 800.], 2);
        assert_eq!((place.button.x, place.button.y, place.button.w), (25., 360., 40.));
        assert_eq!(place.name, [45., 418.]);
        assert_eq!((place.health.y, place.health.h), (402., 6.));
        assert_eq!(Party::profile(7), "action|pveprofile\n|growid|7\n");
    }
}
