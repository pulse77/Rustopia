// SPDX-License-Identifier: MIT
use super::*;
use crate::particle_v2::EmitterVars;

const AT: [f32; 2] = [1616., 816.];

fn wearing(slot: usize, item: u16, kind: u8) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    p.clothing = [0; 9];
    p.clothing[slot] = item;
    p.extra.punch_type = kind;
    p
}
fn strike(p: &Player, broken: bool) -> Shown {
    let struck = Struck { foreground: 2, at: AT, ..Struck::default() };
    let items = crate::hazards::tests::database(7000);
    shown(p, &items, &struck, broken, &mut Rand::seeded(1))
}
fn kinds(s: &Shown) -> Vec<u32> {
    s.emits.iter().map(|(_, emit)| emit.kind).collect()
}
fn vars(s: &Shown, i: usize) -> EmitterVars {
    let mut vars = EmitterVars { particles_per_emission: 5, ..EmitterVars::default() };
    (s.emits[i].0.emitter)(&mut vars, &mut Rand::seeded(1));
    vars
}
fn particle(s: &Shown, i: usize, birth: Birth) -> ParticleSettings {
    let mut p = ParticleSettings { world_pos: AT, ..ParticleSettings::default() };
    (s.emits[i].0.particle)(&mut p, &birth, &mut Rand::seeded(3));
    p
}

#[test]
fn every_item_stands_in_the_table_once() {
    let mut all: Vec<u16> = TABLE.iter().flat_map(|h| h.items).copied().collect();
    let count = all.len();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), count);
    // Kinds of the newer effects end at 0x71a; 0 is described by its look alone.
    for part in TABLE.iter().flat_map(|h| h.damaged.iter().chain(h.broken)) {
        assert!(part.kind <= 0x71a && (part.kind != 0 || part.look != Look::None), "{part:?}");
    }
}

#[test]
fn an_item_answers_only_to_the_punch_of_its_slot() {
    let mallet = wearing(5, 11716, 237);
    let hit = strike(&mallet, false);
    assert_eq!((kinds(&hit), hit.alone), (vec![0x47d, 0x47e], true));
    assert!(hit.emits.iter().all(|(_, emit)| emit.at == AT));
    let hit = strike(&mallet, true);
    assert_eq!((kinds(&hit), hit.alone), (vec![0x47f], false));
    for (slot, item, kind) in [(5, 11716, 0), (5, 11716, 241), (0, 12302, 237), (4, 11384, 245), (5, 11358, 237)] {
        let hit = strike(&wearing(slot, item, kind), false);
        assert!(hit.emits.is_empty() && !hit.alone, "{item} {kind}");
    }
    assert_eq!(kinds(&strike(&wearing(4, 11384, 239), true)), [0x401, 0x402]);
    assert_eq!(kinds(&strike(&wearing(5, 11358, 111), false)), [0x3e3]);
}

#[test]
fn ghosts_and_empty_tiles_show_nothing() {
    let mut p = wearing(5, 12300, 237);
    assert_eq!(kinds(&strike(&p, false)), [0x52b]);
    p.state[0] |= 0x10000;
    assert!(strike(&p, false).emits.is_empty());
    let p = wearing(5, 11716, 237);
    let items = crate::hazards::tests::database(7000);
    let empty = Struck { at: AT, ..Struck::default() };
    assert!(shown(&p, &items, &empty, true, &mut Rand::seeded(1)).emits.is_empty());
}

#[test]
fn a_disguised_avatar_shows_nothing() {
    let mut p = wearing(5, 12300, 237);
    p.extra.disguise = 2;
    let hit = strike(&p, false);
    assert!(hit.emits.is_empty() && !hit.alone);
}

/// The server names the tile and the clothes; the catalog may lack both.
#[test]
fn items_the_catalog_lacks_are_harmless() {
    let items = crate::hazards::tests::database(7000);
    for item in [11716, 12646, u16::MAX] {
        let mut p = wearing(5, item, 237);
        p.body.may_2019 = u32::MAX;
        for tile in [6999, 7000, u16::MAX] {
            let struck = Struck { at: AT, foreground: tile, background: tile, ..Struck::default() };
            for broken in [false, true] {
                shown(&p, &items, &struck, broken, &mut Rand::seeded(1));
            }
        }
    }
}

/// `tile_hit_effects` and `clothing::hand_emitters` answer for the items without a class of their own.
#[test]
fn no_item_is_shown_twice() {
    let items = crate::hazards::tests::database(7000);
    for hit in TABLE {
        for &id in hit.items {
            for slot in 0..9 {
                let mut p = wearing(slot, id, 237);
                p.extra.punch_type = 111;
                let by = crate::tile_hit_effects::By::of(&p);
                let struck = Struck { at: AT, foreground: 2, ..Struck::default() };
                let rand = &mut Rand::seeded(1);
                let colour = crate::tile_hit_effects::colour_of(&items, &struck);
                assert!(crate::tile_hit_effects::damaged(&by, &struck, 1., rand).bursts.is_empty(), "{id}");
                assert!(crate::tile_hit_effects::destroyed(&by, &struck, colour, 0, rand).bursts.is_empty(), "{id}");
                assert!(
                    crate::clothing::hand_emitters::hit(&p, AT).is_empty()
                        && !crate::clothing::hand_emitters::hits_alone(&p),
                    "{id}"
                );
            }
        }
    }
}

#[test]
fn a_guest_answers_only_while_transformed() {
    let mut p = wearing(8, 12646, 248);
    let hit = strike(&p, false);
    assert!(hit.emits.is_empty() && !hit.alone);
    p.body.may_2019 = GUEST;
    let hit = strike(&p, false);
    assert_eq!((kinds(&hit), hit.alone), (vec![0x56d, 0x56e], true));
    assert!(!hit.emits[0].1.sound && hit.emits[1].1.sound);
    let hit = strike(&p, true);
    assert_eq!((kinds(&hit), hit.alone), (vec![0x56c, 0x571], true));
    assert_eq!((hit.older.len(), hit.older[0].kind, hit.older[0].at), (1, SMOKE, AT));
}

#[test]
fn a_transformed_avatar_keeps_the_mallet_quiet_but_alone() {
    let mut p = wearing(5, 11716, 237);
    p.body.may_2019 = 1 << 19;
    let hit = strike(&p, false);
    assert!(hit.emits.is_empty() && hit.alone);
}

#[test]
fn numbers_and_times_of_the_emitters() {
    let hit = strike(&wearing(5, 12172, 237), false);
    let v = vars(&hit, 0);
    assert_eq!((v.life_time, v.particles_per_emission, v.particles_to_emit, v.emission_interval), (0.24, 1, 1, 2.));
    assert_eq!((vars(&hit, 1).life_time, vars(&hit, 1).particles_per_emission), (0.25, 15));
    // Twice what the kind itself sends out.
    assert_eq!(vars(&strike(&wearing(5, 12242, 237), true), 0).particles_per_emission, 10);
    let hit = strike(&wearing(5, 13572, 237), true);
    assert!(vars(&hit, 0).check_particle_num_to_emit && hit.emits[0].1.delay == 0.2);
    for _ in 0..8 {
        let n = vars(&strike(&wearing(5, 13552, 237), false), 0).particles_per_emission;
        assert!((5..8).contains(&n));
    }
}

#[test]
fn variants_and_pictures() {
    assert_eq!(strike(&wearing(3, 12346, 244), false).emits[0].1.variant, 12346);
    assert_eq!(strike(&wearing(2, 11706, 243), false).emits[0].1.variant, 1);
    assert_eq!(strike(&wearing(8, 12644, 248), true).emits[1].1.frames, Some([0, 12]));
    let hit = strike(&wearing(5, 13494, 237), false);
    let p = particle(&hit, 0, Birth::default());
    assert_eq!((p.texture.as_deref(), p.anim_frames.clone(), p.life_time), (Some(P10), vec![[6, 24]], 0.5));
    let speed = p.initial_velocity[0].hypot(p.initial_velocity[1]);
    assert!((79.9..150.1).contains(&speed) && p.gravity_vector == [0., 100.]);
    let hit = strike(&wearing(3, 13826, 244), true);
    let p = particle(&hit, 0, Birth { index: 4, ..Birth::default() });
    assert_eq!(p.anim_frames, [[13, 2]]);
}

#[test]
fn flames_start_outside_the_middle_and_fly_on() {
    let hit = strike(&wearing(5, 13572, 237), false);
    let p = particle(&hit, 0, Birth::default());
    let out = [p.world_pos[0] - AT[0], p.world_pos[1] - AT[1]];
    let reach = out[0].hypot(out[1]);
    assert!((15.9..20.1).contains(&reach));
    // Outwards along the same line.
    assert!((out[0] * p.initial_velocity[1] - out[1] * p.initial_velocity[0]).abs() < 0.1);
    assert!(out[0] * p.initial_velocity[0] + out[1] * p.initial_velocity[1] > 0.);
}

#[test]
fn a_broken_block_leaves_its_own_shrapnel() {
    let hit = strike(&wearing(5, 13412, 237), true);
    assert_eq!((hit.older[0].kind, hit.older[0].add.value, hit.alone), (SHRAPNEL, 2., true));
}

#[test]
fn the_popsicle_cracks_ice_and_the_wand_sparks() {
    let pickaxe = wearing(5, 12176, 237);
    let hit = strike(&pickaxe, false);
    assert_eq!((kinds(&hit), hit.alone), (vec![0x4e6], true));
    assert!(matches!(hit.emits[0].1.frames, Some([9 | 10, 25])));
    let broken = strike(&pickaxe, true);
    assert!(broken.emits.is_empty() && broken.older.len() == 1 && broken.alone);
    let wand = wearing(5, 12412, 237);
    assert_eq!(kinds(&strike(&wand, false)), [0x55f, 0x560]);
    assert_eq!((kinds(&strike(&wand, true)), strike(&wand, true).alone), (vec![0x561], false));
}

#[test]
fn the_minokawa_burns_what_it_hits_while_it_flies() {
    let mut p = wearing(6, 12640, 246);
    assert!(kinds(&strike(&p, false)).is_empty());
    p.pet.item = 12640;
    assert_eq!(kinds(&strike(&p, false)), [0x58f]);
    assert_eq!(kinds(&strike(&p, true)), [0x58f]);
    p.state[0] |= 1 << 16;
    assert!(kinds(&strike(&p, false)).is_empty());
}
