//! The files here are made up; none comes from the game.
use super::*;
use crate::item_renderer::Renderer;

fn file(data: &str, rules: &str) -> &'static Renderer {
    let data = format!(r#"<Sprite name="a" fileName="game/a.rttex" textureSize="32"/>{data}"#);
    let xml = format!("<ItemRenderer><Data>{data}</Data><RenderRules>{rules}</RenderRules></ItemRenderer>");
    Box::leak(Box::new(Renderer::read(&xml).unwrap()))
}
const WHITE: [u8; 4] = [255; 4];
/// Item `id` in `slot` has this file, and one update has run.
fn wear(slot: usize, id: u16, renderer: &'static Renderer, input: &Input) -> Wardrobe {
    let mut looks = [0; 10];
    looks[slot] = id;
    let mut wardrobe = Wardrobe::default();
    let added = wardrobe.dress(looks, |i| (i == id).then_some((renderer, true)));
    assert_eq!(added, [slot]);
    wardrobe.advance(input.clone(), WHITE, [2., 1.], &added, false);
    wardrobe
}
fn input() -> Input {
    Input { ms: 1000, dt: 0.01, feet: [100., 200.], center: [100., 200.], shoulder: [93., 186.], ..Input::default() }
}
fn at(wardrobe: &Wardrobe, list: &str) -> [f32; 2] {
    wardrobe.layers(list, false, [100., 200.])[0].at
}
const DRAW: &str = r#"<SpriteRender name="a"/>"#;

#[test]
fn a_file_replaces_the_ordinary_sprite_even_without_a_list() {
    let wardrobe = wear(HAT, 10, file("", &format!("<RenderInFront>{DRAW}</RenderInFront>")), &input());
    assert!(wardrobe.replaces(HAT) && !wardrobe.replaces(HAIR));
    assert_eq!(wardrobe.layers("RenderInFront", false, [100., 200.]).len(), 1);
    // Pants keep theirs, and so does a list that says so.
    let pants = wear(PANTS, 10, file("", &format!("<RenderPants>{DRAW}</RenderPants>")), &input());
    assert!(!pants.replaces(PANTS));
    let keeps = format!(r#"<RenderHat preApplyGenericRender="true">{DRAW}</RenderHat>"#);
    assert!(!wear(HAT, 10, file("", &keeps), &input()).replaces(HAT));
}

#[test]
fn parts_follow_the_avatar_and_have_a_black_shadow() {
    let wardrobe = wear(HAT, 10, file("", &format!("<RenderHat>{DRAW}</RenderHat>")), &input());
    let moved = wardrobe.layers("RenderHat", false, [110., 190.])[0];
    assert_eq!((moved.at, moved.tint), ([110., 190.], WHITE));
    assert_eq!(wardrobe.layers("RenderHat", true, [96., 204.])[0].tint, [0, 0, 0, 255]);
    let behind = wear(HAT, 10, file("", &format!("<RenderBehind>{DRAW}</RenderBehind>")), &input());
    assert!(behind.layers("RenderBehind", true, [100., 200.]).is_empty());
    assert_eq!(at(&behind, "RenderBehind"), [100., 176.]);
}

#[test]
fn hats_faces_and_offsets_have_their_own_place() {
    let hat = file("", &format!("<RenderHat>{DRAW}</RenderHat>"));
    assert_eq!(at(&wear(HAT, 10, hat, &input()), "RenderHat"), [100., 200.]);
    assert_eq!(at(&wear(HAT, 0x1f88, hat, &input()), "RenderHat"), [100., 184.]);
    assert_eq!(at(&wear(HAT, 0x1f8c, hat, &input()), "RenderHat"), [100., 200.]);
    // Head movement and the raised effect.
    let face = file("", &format!("<RenderFaceItem>{DRAW}</RenderFaceItem>"));
    assert_eq!(at(&wear(FACE, 10, face, &input()), "RenderFaceItem"), [102., 185.]);
    let options = r#"<RenderOptions><Default><Set name="ClothingOffsetFromShoes">-14</Set><Set name="ShoesHidesBodyLegs">true</Set></Default></RenderOptions>"#;
    let rules = format!(r#"<RenderShoes>{DRAW}</RenderShoes><RenderInFront>{DRAW}</RenderInFront><RenderBehind value="playerCenter">{DRAW}</RenderBehind>"#);
    let shoes = wear(SHOES, 10, file(options, &rules), &input());
    assert_eq!((shoes.offset(), shoes.hides_legs(), shoes.hides_pants()), (-14., true, false));
    assert_eq!(at(&shoes, "RenderShoes"), [100., 186.]);
    assert_eq!(at(&shoes, "RenderInFront"), [100., 186.]);
    assert_eq!(at(&shoes, "RenderBehind"), [100., 200.]);
}

#[test]
fn a_hand_item_lies_along_the_arm_on_both_sides() {
    let hand = file("", &format!("<RenderHandItem>{DRAW}</RenderHandItem>"));
    let [x, y] = at(&wear(HAND, 10, hand, &input()), "RenderHandItem");
    assert!((x - 94.23).abs() < 0.01 && (y - 193.3).abs() < 0.01, "{x} {y}");
    let left = Input { owner_left: true, arms: [0., -90.], ..input() };
    let wardrobe = wear(HAND, 10, hand, &left);
    let layer = wardrobe.layers("RenderHandItem", false, [100., 200.])[0];
    // The arm points 90 degrees the mirrored way: the grip's length is now to the left.
    assert!((layer.at[0] - (107. - 7.3)).abs() < 0.01 && (layer.at[1] - (186. - 1.23)).abs() < 0.01, "{layer:?}");
    assert!((layer.angle - 90.).abs() < 0.01 && layer.left);
    // Mannequins hold the ordinary sprite.
    assert!(wardrobe.plain_in_hand(true) && !wardrobe.plain_in_hand(false));
    assert!(Wardrobe::default().plain_in_hand(false));
}

#[test]
fn world_places_do_not_follow_the_avatar() {
    let rules = format!(r#"<RenderInFront value="useWorldPos"><Translate forceValue="true">5,6,0</Translate>{DRAW}</RenderInFront>"#);
    let wardrobe = wear(HAT, 10, file("", &rules), &input());
    let layer = wardrobe.layers("RenderInFront", false, [500., 500.])[0];
    assert_eq!((layer.at, layer.fixed), ([5., 6.], true));
}

#[test]
fn update_turns_arms_before_the_hand_is_drawn_and_lists_move_arms() {
    let rules = format!(
        r#"<Update><AvatarTransform class="ArmAngle"><Set name="armName">arm2Angle</Set><Set name="armAngle">90</Set></AvatarTransform></Update>
           <RenderHandItem value="0,8">{DRAW}</RenderHandItem><RenderFrontArm><Translate>0,3,0</Translate></RenderFrontArm>"#
    );
    let wardrobe = wear(HAND, 10, file("", &rules), &input());
    assert_eq!(wardrobe.arms([1., 2.]), [1., 90.]);
    let [x, y] = at(&wardrobe, "RenderHandItem");
    assert!((x - 85.).abs() < 0.01 && (y - 186.).abs() < 0.01, "{x} {y}");
    assert_eq!((wardrobe.moved(true), wardrobe.moved(false)), ([0., 3.], [0.; 2]));
}

#[test]
fn taking_an_item_off_ends_its_file() {
    let mut wardrobe = wear(HAT, 10, file("", &format!("<RenderHat>{DRAW}</RenderHat>")), &input());
    assert!(wardrobe.dress([0; 10], |_| None).is_empty());
    assert!(wardrobe.is_empty() && !wardrobe.replaces(HAT));
}

#[test]
fn server_variables_and_tags_reach_the_rules() {
    let data = r#"<VariableMap><Set name="glow">0</Set></VariableMap><RenderOptions><Default><Set name="OnEquipTag">LIT</Set></Default></RenderOptions>"#;
    let rules = format!(
        r#"<RenderHat><StopIf><CompareCustomVariable VariableNameToCompare="glow" operator="NotEqual">1</CompareCustomVariable><ItemHasTag operator="NotEqual">LIT</ItemHasTag></StopIf>{DRAW}</RenderHat>"#
    );
    let mut wardrobe = wear(HAT, 10, file(data, &rules), &input());
    assert!(wardrobe.layers("RenderHat", false, [100., 200.]).is_empty());
    wardrobe.set_variables(11, "float/glow/1");
    wardrobe.set_variables(10, "junk|float/glow/1|");
    wardrobe.advance(input(), WHITE, [0.; 2], &[], false);
    assert_eq!(wardrobe.layers("RenderHat", false, [100., 200.]).len(), 1);
}

#[test]
fn an_action_a_file_sets_lasts_while_it_is_asked_for() {
    let rules = r#"<Update><AvatarTransform class="ActionUpdate"><Set name="action">SIT</Set></AvatarTransform></Update>"#;
    let xml = format!("<ItemRenderer><RenderRules>{rules}</RenderRules></ItemRenderer>");
    assert!(Renderer::read(&xml).is_err());
    let wardrobe = wear(SHOES, 10, file("", &rules.replace("SIT", "SITTING")), &input());
    assert_eq!(wardrobe.replaced, Some(item_renderer::action("SITTING")));
}

#[test]
fn a_player_without_files_changes_nothing() {
    let (_, db, player) = crate::avatar::tests::scene();
    let mut wardrobe = Wardrobe::default();
    wardrobe.update(&player, &db, &Scene { ms: 20, dt: 0.02, ..Scene::default() });
    assert!(wardrobe.is_empty() && wardrobe.offset() == 0. && !wardrobe.hides_pants());
    assert_eq!(wardrobe.arms([3., 4.]), [3., 4.]);
    assert_eq!(wardrobe.punch_sound(), Ok(true));
    assert!(wardrobe.hit_tile(&player, &db, &Scene::default(), [16.; 2], true));
}
