use super::*;

fn wearing(slot: usize, id: u16) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    p.clothing = [0; 9];
    p.clothing[slot] = id;
    (p.grounded, p.facing_left, p.velocity) = (true, false, [0.; 2]);
    p.pose.interaction = None;
    p
}
const FIG: Figure = Figure { center: 100., bottom: 200., tint: [255; 4], shadow: false, ms: 0 };
const SKIN_COLOUR: [u8; 4] = [200, 150, 100, 255];

fn held(list: &str, p: &Player, front: f32) -> Vec<Sprite<'static>> {
    layers(list, p, FIG, &Effects::default(), [0., front], SKIN_COLOUR)
}
fn near(a: [f32; 2], b: [f32; 2]) -> bool {
    (a[0] - b[0]).abs() < 0.01 && (a[1] - b[1]).abs() < 0.01
}

#[test]
fn the_tables_are_sorted_and_point_at_real_entries() {
    for (table, lists) in [(TABLE, BEHIND..=IN_FRONT), (WORN, BEHIND..=CHEST)] {
        assert!(table.windows(2).all(|pair| pair[0].0 <= pair[1].0));
        for row in table {
            assert!(lists.contains(&row.1) && row.2 != 0 && row.2 < 128 && !row.3.is_empty(), "{}", row.0);
            for piece in row.3 {
                assert!((piece.sheet as usize) < SHEETS.len() && !piece.cells.is_empty(), "{}", row.0);
                assert!(matches!(piece.alignment, 1 | 2 | 5), "{}", row.0);
                assert!(piece.moves.iter().all(|m| m.0 < 8 && (m.1 as usize) < CURVES.len()), "{}", row.0);
            }
        }
    }
    for (period, corners) in CURVES {
        assert!(corners.windows(2).all(|pair| pair[0].0 < pair[1].0));
        assert_eq!((corners[0].0, corners[corners.len() - 1].0), (0, *period));
    }
}

#[test]
fn a_long_item_turns_with_the_arm_and_mirrors() {
    let mut p = wearing(5, 9116);
    // Hanging down the picture is 8 px under the shoulder; at 90 degrees it is 8 px behind it.
    let down = held("HandOverFrontArm", &p, 0.);
    assert_eq!((down.len(), down[0].size, down[0].angle), (1, [64, 32], 0.));
    assert!(near(down[0].anchor, [93., 194.]));
    let raised = held("HandOverFrontArm", &p, 90.);
    assert!(near(raised[0].anchor, [85., 186.]) && raised[0].angle == 90.);
    p.facing_left = true;
    let left = held("HandOverFrontArm", &p, 90.);
    assert!(near(left[0].anchor, [115., 186.]) && left[0].angle == -90.);
    assert_ne!(left[0].flipped, raised[0].flipped);
}

#[test]
fn some_items_have_a_part_under_the_arm() {
    let p = wearing(5, 6878);
    assert_eq!(held("HandUnderBackArm", &p, 0.).len(), 1);
    assert_eq!(held("HandOverFrontArm", &p, 0.).len(), 1);
    assert!(held("HandUnderFrontArm", &p, 0.).is_empty() && held("RenderHat", &p, 0.).is_empty());
}

#[test]
fn a_few_items_hold_the_arms_themselves() {
    assert_eq!(arm_angles(&wearing(5, 9606), [10., 20.]), [10., 35.]);
    assert_eq!(arm_angles(&wearing(5, 12402), [10., 20.]), [20., 0.]);
    assert_eq!(arm_angles(&wearing(5, 13486), [10., 20.]), [205., 20.]);
    assert_eq!(arm_angles(&wearing(5, 13694), [10., 20.]), [10., -90.]);
    assert_eq!(arm_angles(&wearing(5, 9116), [10., 20.]), [10., 20.]);
    let mut umbrella = wearing(5, 11292);
    assert_eq!(arm_angles(&umbrella, [0., 200.]), [0., 200.]);
    umbrella.grounded = false;
    assert_eq!(arm_angles(&umbrella, [0., 200.]), [0., 180.]);
    assert_eq!(no_arms(&wearing(5, 11762)), [true; 2]);
    assert_eq!(no_arms(&wearing(5, 14158)), [false, true]);
    assert_eq!(no_arms(&wearing(5, 9116)), [false; 2]);
}

#[test]
fn a_punch_looks_different_for_some_punch_types() {
    let punching = |id, kind| {
        let mut p = wearing(5, id);
        p.pose.interact([200., 100.], false);
        p.pose.interaction.as_mut().unwrap().weapon.kind = kind;
        p
    };
    let cells = |p: &Player, list| held(list, p, 40.).iter().map(|s| s.cell).collect::<Vec<_>>();
    // The mummy's hand glows only with its own type; any other shows the plain fist.
    let [plain, other, own] = [0, 43, 237].map(|kind| cells(&punching(12410, kind), "HandOverFrontArm"));
    assert_ne!(own, plain);
    assert_eq!(other, plain);
    // The back gauntlet is away only for the bare type.
    let [plain, other] = [0, 43].map(|kind| cells(&punching(6874, kind), "HandUnderBackArm"));
    assert!(plain.is_empty() && other.len() == 1);
    // A blade that its own slash replaces.
    let sword = punching(13486, 237);
    assert!(cells(&sword, "HandOverFrontArm").is_empty() && cells(&sword, "HandUnderBackArm").len() == 1);
    let mut ghost = punching(12410, 237);
    ghost.state[0] |= 0x10000;
    assert_eq!(cells(&ghost, "HandOverFrontArm"), cells(&punching(12410, 0), "HandOverFrontArm"));
    assert_eq!(arm_angles(&punching(14072, 0), [1., 2.]), [-73., 2.]);
    assert_eq!(arm_angles(&punching(14072, 237), [1., 2.]), [1., 2.]);
    // Items without a look of their own do not care.
    assert_eq!(cells(&punching(9116, 237), "HandOverFrontArm"), cells(&punching(9116, 0), "HandOverFrontArm"));
}

#[test]
fn only_table_items_replace_the_ordinary_picture() {
    assert!(replaces(&wearing(5, 9116)));
    // Its class draws just the ordinary picture.
    assert!(!replaces(&wearing(5, 7142)) && !replaces(&wearing(5, 0)));
    // The same item in another slot is not held.
    assert!(!replaces(&wearing(6, 9116)));
    assert_eq!(sheets(9116), ["game/player_longhanditem2.rttex"]);
    assert!(sheets(2).is_empty());
}

#[test]
fn the_scarf_has_a_back_and_two_ends_that_take_turns() {
    let p = wearing(8, 5200);
    assert_eq!(worn_layers("RenderBehind", &p, FIG)[0].cell, [0, 0]);
    let ends = |ms| {
        let drawn = worn_layers("RenderChestItem", &p, Figure { ms, ..FIG });
        assert_eq!((drawn.len(), drawn[0].flipped, drawn[1].flipped), (2, false, true));
        [drawn[0].cell[0], drawn[1].cell[0]]
    };
    assert_eq!([ends(0), ends(160)], [[1, 2], [2, 1]]);
    assert!(worn_replaces(&p, 8) && !worn_replaces(&p, 6));
}

#[test]
fn the_robes_tassels_trail_behind() {
    let mut p = wearing(1, 5088);
    let angle = |p: &Player| worn_layers("RenderShirt", p, FIG)[0].angle;
    assert_eq!(worn_layers("RenderShirt", &p, FIG).len(), 6);
    assert_eq!(angle(&p), 0.);
    p.velocity = [100., 0.];
    assert_eq!(angle(&p), 45.);
    (p.facing_left, p.velocity) = (true, [-100., 0.]);
    assert_eq!(angle(&p), -45.);
    (p.facing_left, p.grounded, p.velocity) = (false, false, [0., 100.]);
    assert_eq!(angle(&p), -45.);
    // The robe itself is still the ordinary picture.
    assert!(!worn_replaces(&p, 1));
}

#[test]
fn the_golems_stones_do_not_turn_with_the_wearer() {
    let mut p = wearing(3, 10044);
    let places = |p: &Player| worn_layers("RenderBehind", p, FIG).iter().map(|s| s.anchor).collect::<Vec<_>>();
    let right = places(&p);
    assert_eq!(right.len(), 5);
    p.facing_left = true;
    assert_eq!(places(&p), right);
}

#[test]
fn vehicles_lift_the_wearer() {
    assert_eq!(lift(&wearing(3, 11306), 0), -14.);
    assert_eq!(lift(&wearing(3, 14068), 0), -17.);
    assert_eq!(lift(&wearing(5, 11006), 0), -5.);
    assert_eq!(lift(&wearing(5, 9116), 0), 0.);
    assert!((lift(&wearing(3, 9134), 250) + 4.).abs() < 0.01);
}
