//! How much higher a player's name stands because of what they wear: the list in
//! `NetAvatar::OnLabelRender` (5.63 `140507367`-`140507524`) and `GetUserNameOffset` of the worn
//! classes (vtable +0x3e0). Item render files answer for themselves in `render::name_offset`.
use super::{area_items::scale, guests, transformations::form};
use crate::{avatar::Player, body_effects, furniture};

const STEALTH_DEVICE: u16 = 10048;
const HAT: usize = 0;
const SHIRT: usize = 1;
const SHOES: usize = 3;
const FACE: usize = 4;
const HAND: usize = 5;
const BACK: usize = 6;
const HAIR: usize = 7;
const CHEST: usize = 8;

/// Pixels the name goes up.
pub fn offset(player: &Player) -> f32 {
    listed(player) + worn(player)
}

fn listed(player: &Player) -> f32 {
    let on = player.looks();
    let ghost = player.state[0] & 1 << 16 != 0;
    let may = player.body.may_2019;
    if !ghost && (on[HAND] == 12018 && may & 1 << 21 != 0 || on[CHEST] == 13220 && may & 1 << 20 != 0) {
        return 18.;
    }
    if on[SHIRT] == STEALTH_DEVICE {
        return 0.;
    }
    let mut up = 0.;
    if !ghost {
        up += match (on[SHIRT], on[HAND]) {
            (1780, 12018) => 40.,
            (1780, _) => 24.,
            (_, 6262 | 12018) => 16.,
            _ => 0.,
        };
        up += match on[SHOES] {
            11140 => 32.,
            11306 | 11308 => 18.,
            _ => 0.,
        };
        if matches!(on[CHEST], 11750 | 11752) || on[SHIRT] == 12378 || on[HAIR] == 13320 {
            up += 12.;
        }
    }
    if on[CHEST] == 11318 {
        up += 10.;
    }
    if on[HAT] == 11466 {
        up += 16.;
    }
    let set = [(HAND, 5480), (SHIRT, 5484), (SHOES, 5486), (FACE, 5488), (HAIR, 5482)];
    if on[BACK] == 11594 || set.into_iter().all(|(slot, id)| on[slot] == id) {
        up += 16.;
    }
    up
}

fn worn(player: &Player) -> f32 {
    let changed = form(player).is_some();
    let covered = player.looks()[SHIRT] == STEALTH_DEVICE;
    let sits = player.extra.seat.sitting;
    let lies = furniture::sleeping_on_bed(player);
    let tall = scale(player)[1];
    let unseen = body_effects::vanished(player);
    let one = |id: u16| match id {
        11748 if !changed && !covered => 35.,
        13500 if !changed && !covered => 24.,
        13824 | 13826 => 32.,
        11814 if !unseen && !sits && !lies && !covered => 18. * tall,
        14048 if !unseen && !sits && !lies && !changed && !covered => 23. * tall,
        14146 | 14148 if !unseen && !sits && !changed && !covered => 23. * tall,
        // `TransformItemsRenderObject`, 5.63 `1403460e0`: it also goes along with the wearer.
        id if guests::belongs(id) && !unseen => {
            let figure = if guests::guest(player).is_some() { 28. } else { 0. };
            (figure - crate::avatar_render::body_lift(player)) * tall
        }
        _ => 0.,
    };
    player.looks().into_iter().chain([player.custom.other]).map(one).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wearing(items: &[(usize, u16)]) -> Player {
        let mut player = crate::avatar::tests::scene().2;
        player.clothing = [0; 9];
        for &(slot, id) in items {
            player.clothing[slot] = id;
        }
        player
    }

    #[test]
    fn tall_outfits_raise_the_name() {
        for (items, up) in [
            (&[][..], 0.),
            (&[(SHIRT, 1780)], 24.),
            (&[(HAND, 6262)], 16.),
            (&[(SHIRT, 1780), (HAND, 6262)], 24.),
            (&[(SHOES, 11140), (HAT, 11466)], 48.),
            (&[(SHOES, 11308), (CHEST, 11750)], 30.),
            (&[(CHEST, 11318)], 10.),
            (&[(HAND, 5480), (SHIRT, 5484), (SHOES, 5486), (FACE, 5488), (HAIR, 5482)], 16.),
            (&[(HAND, 5480), (SHIRT, 5484), (SHOES, 5486), (FACE, 5488)], 0.),
            (&[(CHEST, 11748)], 35.),
            (&[(SHOES, 13824)], 32.),
            (&[(HAT, 11814)], 18.),
            (&[(SHOES, 14048)], 23.),
        ] {
            assert_eq!(offset(&wearing(items)), up, "{items:?}");
        }
    }

    #[test]
    fn a_stealth_device_or_a_ghost_keeps_it_low() {
        assert_eq!(offset(&wearing(&[(SHIRT, STEALTH_DEVICE), (HAT, 11466), (CHEST, 11748)])), 0.);
        let mut ghost = wearing(&[(SHOES, 11140), (CHEST, 11318)]);
        ghost.state[0] |= 1 << 16;
        assert_eq!(offset(&ghost), 10.);
    }

    #[test]
    fn a_guest_star_is_taller_than_the_wearer() {
        let mut p = wearing(&[(SHIRT, 11554)]);
        assert_eq!(offset(&p), 0.);
        p.body.may_2019 |= 1 << 20;
        assert_eq!(offset(&p), 28.);
    }
}
