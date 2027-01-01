//! The files here are made up; none comes from the game.
use super::*;
use crate::{item_renderer::Renderer, particle_v2::Order};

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
    let kit = |i| (i == id).then_some(Kit { renderer, high: true, part: slot.min(8), transforms: false });
    let added = wardrobe.dress(looks, kit);
    assert_eq!(added, [slot]);
    // The punches here are this item's own.
    wardrobe.kind = of_slot(slot);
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
    assert!(wardrobe.hit_tile(&player, &db, &Scene::default(), [16.; 2], true));
}

/// Slots an update kept running or stopped, and where the emitters are.
fn effects(wardrobe: &mut Wardrobe) -> (Vec<(u32, [f32; 2])>, Vec<u32>) {
    let out = wardrobe.take_effects();
    let (mut held, mut stopped) = (Vec::new(), Vec::new());
    for order in out.orders() {
        match order {
            Order::Hold(slot, _, emit) => held.push((*slot, emit.at)),
            Order::Stop(slot) => stopped.push(*slot),
            _ => panic!("{order:?}"),
        }
    }
    (held, stopped)
}
const GLITTER: &str = r#"<ParticleSystems><ParticleSystem name="glitter" updateStage="AddClothingParticles"><Emitter><Set name="offset">6,-10</Set></Emitter></ParticleSystem></ParticleSystems>"#;

#[test]
fn a_files_particles_follow_the_wearer_and_stop_with_the_item() {
    let mut wardrobe = wear(HAT, 10, file(GLITTER, ""), &input());
    let (held, stopped) = effects(&mut wardrobe);
    assert_eq!((held[0].1, held.len(), stopped.len()), ([106., 190.], 1, 0));
    let left = Input { owner_left: true, feet: [50., 100.], center: [50., 100.], ..input() };
    wardrobe.advance(left, WHITE, [0.; 2], &[], false);
    let (moved, _) = effects(&mut wardrobe);
    assert_eq!(moved, [(held[0].0, [44., 90.])]);
    // Another item with the same file has a slot of its own.
    assert_ne!(effects(&mut wear(HAT, 11, file(GLITTER, ""), &input())).0[0].0, held[0].0);
    wardrobe.dress([0; 10], |_| None);
    assert_eq!(effects(&mut wardrobe), (vec![], vec![held[0].0]));
}

#[test]
fn hidden_and_dead_wearers_have_no_particles() {
    let hide = r#"<RenderOptions><Default><Set name="HideParticlesOnTransform">true</Set></Default></RenderOptions>"#;
    let dead = Input { action: item_renderer::action("DIE"), ..input() };
    let unseen = Input { invisible: true, ..input() };
    let ghost = Input { zombie: true, ..input() };
    let changed = Input { transformed: true, ..input() };
    let fighter = Input { fighter: true, ..input() };
    let cases = [
        ("", unseen, true),
        ("", ghost, true),
        ("", changed.clone(), false),
        (hide, changed, true),
        (hide, fighter, true),
        ("", dead.clone(), false),
        (hide, dead.clone(), true),
    ];
    for (options, state, hides) in cases {
        let mut wardrobe = wear(HAT, 10, file(&format!("{GLITTER}{options}"), ""), &input());
        let slot = effects(&mut wardrobe).0[0].0;
        wardrobe.advance(state.clone(), WHITE, [0.; 2], &[], false);
        let (held, stopped) = effects(&mut wardrobe);
        assert_eq!((held.is_empty(), stopped), (hides, if hides { vec![slot] } else { vec![] }));
        // It is told once, and starts again with the wearer.
        wardrobe.advance(state, WHITE, [0.; 2], &[], false);
        assert!(effects(&mut wardrobe).1.is_empty());
        wardrobe.advance(input(), WHITE, [0.; 2], &[], false);
        assert_eq!(effects(&mut wardrobe).0.len(), 1);
    }
    let deaths = r#"<RenderOptions><Default><Set name="HideParticlesOnTransform">true</Set><Set name="HasDeathParticles">true</Set></Default></RenderOptions>"#;
    let mut wardrobe = wear(HAT, 10, file(&format!("{GLITTER}{deaths}"), ""), &dead);
    assert_eq!(effects(&mut wardrobe).0.len(), 1);
}

#[test]
fn a_death_effect_outlives_the_particles_it_replaces() {
    let data = format!(
        r#"{GLITTER}<ParticleSystems><ParticleSystem name="burst" updateStage="OnKilled"/></ParticleSystems>"#
    );
    let mut wardrobe = wear(HAT, 10, file(&data, ""), &input());
    let glitter = effects(&mut wardrobe).0[0].0;
    let dead = Input { action: item_renderer::action("DIE"), zombie: true, ..input() };
    wardrobe.advance(dead.clone(), WHITE, [0.; 2], &[], false);
    let (held, stopped) = effects(&mut wardrobe);
    assert_eq!((held.len(), stopped), (1, vec![glitter]));
    wardrobe.advance(dead, WHITE, [0.; 2], &[], false);
    assert_eq!(effects(&mut wardrobe), (vec![], vec![]));
}

#[test]
fn every_second_punch_can_have_its_own_particles() {
    let data = r#"<ParticleSystems>
        <ParticleSystem name="left" updateStage="OnPunchStart"><Emitter onPunchCount="odd"/></ParticleSystem>
        <ParticleSystem name="right" updateStage="OnPunchStart"><Emitter onPunchCount="even" attachment="targetPos"/></ParticleSystem>
      </ParticleSystems>"#;
    let mut wardrobe = wear(HAND, 10, file(data, ""), &input());
    assert!(effects(&mut wardrobe).0.is_empty());
    let punch = Input { punch: Some([150., 190.]), struck: true, ..input() };
    wardrobe.advance(punch.clone(), WHITE, [0.; 2], &[], false);
    let (first, _) = effects(&mut wardrobe);
    assert_eq!((first.len(), first[0].1), (1, [100., 200.]));
    wardrobe.advance(Input { struck: false, ..punch.clone() }, WHITE, [0.; 2], &[], false);
    assert!(effects(&mut wardrobe).0.is_empty());
    wardrobe.advance(punch, WHITE, [0.; 2], &[], false);
    assert_eq!(effects(&mut wardrobe).0[0].1, [150., 190.]);
}

/// What a file does while punches of other items go on.
fn punches(wardrobe: &mut Wardrobe, kind: u8, state: Input) -> (usize, usize) {
    wardrobe.kind = kind;
    wardrobe.advance(state, WHITE, [0.; 2], &[], false);
    (effects(wardrobe).0.len(), wardrobe.layers("RenderHat", false, [100., 200.]).len())
}
fn punch() -> Input {
    Input { action: item_renderer::action("PUNCH"), punch: Some([150., 190.]), struck: true, ..input() }
}
const LASER: &str = r#"<ParticleSystems><ParticleSystem name="laser" updateStage="OnPunchStart"/></ParticleSystems>"#;
const GLOW: &str = r#"<RenderHat><StopIf><IsAction operator="NotEqual">PUNCH</IsAction></StopIf><SpriteRender name="a"/></RenderHat>"#;
fn options(text: &str) -> String {
    let set = |n: &str| format!(r#"<Set name="{n}">true</Set>"#);
    let all: String = text.split_whitespace().map(set).collect();
    format!("{LASER}<RenderOptions><Default>{all}</Default></RenderOptions>")
}

#[test]
fn only_the_item_the_punch_belongs_to_punches() {
    let hat = file(LASER, GLOW);
    // Its own, a katana's (43), another hand item's and a bare fist's.
    for (kind, shown) in [(241, (1, 1)), (43, (0, 0)), (237, (0, 0)), (0, (0, 0))] {
        assert_eq!(punches(&mut wear(HAT, 10, hat, &input()), kind, punch()), shown, "{kind}");
    }
}

#[test]
fn a_file_can_look_as_punching_in_the_punches_of_others() {
    // It moves along, but what its punch starts still needs its type.
    let along = file(&options("IgnorePunchTypeCheck"), GLOW);
    for (kind, shown) in [(241, (1, 1)), (43, (0, 1)), (0, (0, 1))] {
        assert_eq!(punches(&mut wear(HAT, 10, along, &input()), kind, punch()), shown, "{kind}");
    }
    let fists = file(&options("IgnorePunchTypeCheck IgnorePunchTypeCheckForNormalPunchOnly"), GLOW);
    for (kind, shown) in [(43, (0, 0)), (0, (0, 1))] {
        assert_eq!(punches(&mut wear(HAT, 10, fists, &input()), kind, punch()), shown, "{kind}");
    }
}

#[test]
fn a_file_knows_only_some_actions() {
    let see = |data: &str, name: &str, state: Input| {
        let play = Play::new(file(data, ""));
        play.action(item_renderer::action(name), false, &state, false)
    };
    let all = options("IncludeAllActions");
    let named = item_renderer::action;
    for (name, few, many) in [
        ("WALK", "WALK", "WALK"),
        ("SWIM", "SWIM", "SWIM"),
        ("PUNCH", "IDLE", "IDLE"),
        ("BUILD", "IDLE", "BUILD"),
        ("DIE", "IDLE", "DIE"),
        ("CHEER", "IDLE", "CHEER"),
    ] {
        assert_eq!((see("", name, input()), see(&all, name, input())), (named(few), named(many)), "{name}");
    }
    let sits = Input { sitting: Some(0), ..input() };
    assert_eq!((see("", "IDLE", sits.clone()), see(&all, "IDLE", sits)), (named("IDLE"), named("SITTING")));
    let falls = Input { speed: [0., 40.], ..input() };
    assert_eq!(see("", "JUMP", falls), named("FALL"));
    assert_eq!(Play::new(file("", "")).action(0, false, &input(), true), named("JUMPDOUBLE"));
}

#[test]
fn a_seat_and_an_item_at_rest_give_the_fist_back() {
    let mut wardrobe = wear(SHOES, 10, file(&options("AllowChangePunchType"), ""), &input());
    assert_eq!((wardrobe.punch_type(244, false), wardrobe.punch_type(244, true)), (244, 0));
    // Another item's punch stays.
    assert_eq!(wardrobe.punch_type(43, true), 43);
    wardrobe.worn[0].transforms = true;
    assert_eq!(wardrobe.punch_type(244, false), 0);
    wardrobe.transform = 10;
    assert_eq!(wardrobe.punch_type(244, true), 244);
}

#[test]
fn a_hit_tile_answers_only_to_the_item_that_punched() {
    let (_, db, mut player) = crate::avatar::tests::scene();
    let hit = |list: &str, extra: &str| {
        let data = format!(r#"{}<ParticleSystems><ParticleSystem name="boom" updateStage="{list}"/></ParticleSystems>"#, options(extra));
        file(&data, "")
    };
    let mut shown = |kind: u8, extra: &str| {
        player.extra.punch_type = kind;
        let mut wardrobe = wear(HAT, 10, hit("OnDamagedTile", extra), &input());
        let ordinary = wardrobe.hit_tile(&player, &db, &Scene::default(), [16.; 2], false);
        (effects(&mut wardrobe).0.len(), ordinary)
    };
    assert_eq!(shown(241, "IgnoreDefaultDamagedTileEffect"), (1, false));
    assert_eq!(shown(43, "IgnoreDefaultDamagedTileEffect"), (0, true));
    assert_eq!(shown(0, ""), (0, true));
    assert_eq!(shown(0, "IgnorePunchTypeDamagedTileCheck"), (1, true));
    assert_eq!(shown(43, "IgnorePunchTypeDamagedTileCheck"), (0, true));
}

#[test]
fn an_outline_grows_in_its_colours_and_leaves_a_tone() {
    let change = |tone: &str| format!(r#"<AvatarTransform class="RenderData"><Set name="contrast">{tone}</Set></AvatarTransform>"#);
    let rules = format!(
        r#"<OnDrawCustomOutline>{}<AvatarOutline duration="1000" startScale="1,1" endScale="1.1,1.1"><Colours>
        <Colour>1,2,3,255</Colour><Colour>4,5,6,255</Colour></Colours></AvatarOutline>{}</OnDrawCustomOutline>"#,
        change("0.15"),
        change("0.1")
    );
    let (input, renderer) = (Input { ms: 1500, ..input() }, file("", &rules));
    let wardrobe = wear(BACK, 10, renderer, &input);
    let (outlines, after) = wardrobe.outlines();
    assert_eq!(outlines.len(), 1);
    assert!((outlines[0].scale - 1.05).abs() < 1e-4);
    assert_eq!((outlines[0].colour, outlines[0].tone), ([4, 5, 6, 255], [1., 1., 0.15]));
    assert_eq!(after, [1., 1., 0.1]);
    let reset = wear(BACK, 10, file("", &rules.replace("0.1<", "reset<")), &input);
    assert_eq!(reset.outlines().1, PLAIN);
    assert!(Wardrobe::default().outlines() == (&[][..], PLAIN));
}

#[test]
fn an_outline_without_colours_takes_the_seed_of_a_slot() {
    let rules = r#"<OnDrawCustomOutline><ContextUpdate type="SetTintFromSlot"><Set name="slot">SHIRT</Set>
        <Set name="seedFG">false</Set></ContextUpdate><AvatarOutline duration="1000" contextColor="true"><Colours/>
        </AvatarOutline></OnDrawCustomOutline>"#;
    let mut input = input();
    input.worn[SHIRT] = 2;
    input.seeds[SHIRT][0] = [9, 8, 7, 255];
    assert_eq!(wear(FACE, 10, file("", rules), &input).outlines().0[0].colour, [9, 8, 7, 255]);
}

#[test]
fn a_trail_leaves_fading_copies_where_the_wearer_was() {
    let rules = r#"<AddClothingParticles><AvatarSilhouetteRender color="20,180,255,204" emissionInterval="0.25"/></AddClothingParticles>"#;
    let mut wardrobe = wear(CHEST, 10, file("", rules), &input());
    assert_eq!(wardrobe.ghosts().len(), 1);
    assert_eq!((wardrobe.ghosts()[0].feet, wardrobe.ghosts()[0].colour()), ([96., 204.], [20, 180, 255, 255]));
    let mut most = 0;
    for step in 1..=20 {
        let input = Input { ms: 1000 + step * 100, dt: 0.1, feet: [100. + step as f32, 200.], ..input() };
        wardrobe.advance(input, WHITE, [0.; 2], &[], false);
        most = most.max(wardrobe.ghosts().len());
    }
    // One every 300 ms here, for 0.8 seconds each.
    assert_eq!(most, 3);
    assert!(wardrobe.ghosts()[0].colour()[3] < 200);
}

#[test]
fn a_picture_of_the_wearer_is_a_sprite_of_its_own() {
    let data = r#"<Sprite name="me" textureSize="128,128" frame="0,0"/>"#;
    let rules = r#"<RenderBehind><PlayerSpriteRender name="me" hiddenParts="SHOES|PANTS"/><SpriteRender name="me" drawShadow="false"/></RenderBehind>"#;
    let wardrobe = wear(BACK, 10, file(data, rules), &input());
    assert_eq!(wardrobe.layers("RenderBehind", false, [100., 200.])[0].file, item_renderer::PORTRAIT);
    assert!(wardrobe.without_portrait().layers("RenderBehind", false, [100., 200.]).is_empty());
}
