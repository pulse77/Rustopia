use super::*;

fn overlap(a: &Slot, b: &Slot) -> bool {
    a.page == b.page && (0..2).all(|i| a.at[i] < b.at[i] + b.size[i] && b.at[i] < a.at[i] + a.size[i])
}

/// Textures come and go in random sizes; those held never share a pixel or leave their page.
#[test]
fn held_textures_never_overlap() {
    let mut seed = 5u32;
    let mut next = |below: u32| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 8) % below
    };
    let mut packer = Packer::default();
    let mut held: Vec<Slot> = Vec::new();
    for _ in 0..3000 {
        if held.len() > 40 && next(2) == 0 {
            let gone = held.swap_remove(next(held.len() as u32) as usize);
            packer.free.push(gone);
            continue;
        }
        let size = [1 + next(700), 1 + next(700)];
        let Some(slot) = packer.place(size) else { continue };
        assert!((0..2).all(|i| slot.size[i] >= size[i] && slot.at[i] + slot.size[i] <= PAGE));
        assert!(slot.page < PAGES);
        assert!(!held.iter().any(|other| overlap(&slot, other)), "{slot:?}");
        held.push(slot);
    }
}

#[test]
fn a_texture_that_is_replaced_again_and_again_takes_no_new_space() {
    let mut packer = Packer::default();
    packer.place([512, 512]).unwrap();
    let first = packer.place([300, 100]).unwrap();
    let mut slot = first;
    for _ in 0..1000 {
        packer.free.push(slot);
        slot = packer.place([300, 100]).unwrap();
    }
    assert_eq!((slot, packer.pages.len()), (first, 1));
}

#[test]
fn what_does_not_fit_is_left_to_a_binding_of_its_own() {
    let mut packer = Packer::default();
    assert_eq!(packer.place([PAGE + 1, 8]), None);
    for page in 0..PAGES {
        assert_eq!(packer.place([PAGE; 2]).unwrap().page, page);
    }
    assert_eq!(packer.place([PAGE; 2]), None);
}
