//! Every file here is made up; none comes from the game.
use super::*;

fn file(data: &str, rules: &str) -> &'static Renderer {
    let xml = format!("<ItemRenderer><Data>{data}</Data><RenderRules>{rules}</RenderRules></ItemRenderer>");
    Box::leak(Box::new(Renderer::read(&xml).unwrap()))
}
const SPRITE: &str = r#"<Sprites><Sprite name="a" fileName="game/a.rttex" textureSize="32,16" frame="1,2"/></Sprites>"#;

fn input() -> Input {
    Input { ms: 1000, dt: 0.01, feet: [100., 200.], center: [100., 200.], shoulder: [93., 186.], ..Input::default() }
}
fn close(a: [f32; 2], b: [f32; 2]) {
    assert!((a[0] - b[0]).abs() < 0.01 && (a[1] - b[1]).abs() < 0.01, "{a:?} is not {b:?}");
}
fn draw(play: &mut Play, input: &Input, at: [f32; 2], angle: f32) -> Output {
    let mut out = Output::default();
    let pen = Pen::new(input, at, angle, false);
    play.play_list("RenderHat", pen, input, &mut Rand::seeded(1), &mut out).unwrap();
    out
}
fn variable(play: &Play, name: &str) -> f32 {
    play.variables[play.find(name).unwrap()].at(0)
}

#[test]
fn a_sprite_is_placed_mirrored_and_scaled() {
    let r = file(
        SPRITE,
        r#"<RenderHat><SpriteRender name="a" offset="3,-4" scale="2,1" alignment="DOWN_CENTER" flip="-1,0" blend="ADDITIVE" typo="x"/></RenderHat>"#,
    );
    let mut play = Play::new(r);
    let layer = draw(&mut play, &input(), [10., 20.], 0.).layers[0];
    assert_eq!((layer.file, layer.size, layer.cell), ("game/a.rttex", [32., 16.], [1, 2]));
    assert_eq!((layer.at, layer.anchor, layer.scale), ([13., 16.], [0.5, 1.], [2., 1.]));
    // -1 does not flip.
    assert!(!layer.left && layer.additive && !layer.darkens);
    let left = Input { owner_left: true, ..input() };
    let layer = draw(&mut play, &left, [10., 20.], 0.).layers[0];
    assert_eq!((layer.at, layer.left), ([7., 16.], true));
}

#[test]
fn matrices_follow_each_other_and_a_group_restores_the_pen() {
    let r = file(
        SPRITE,
        r#"<RenderHat>
             <Group><Translate>10,0,0</Translate><Rotate>90,0,0,1</Rotate><Translate>5,0,0</Translate><SpriteRender name="a"/></Group>
             <SpriteRender name="a"/>
           </RenderHat>"#,
    );
    let mut play = Play::new(r);
    let layers = draw(&mut play, &input(), [0.; 2], 0.).layers;
    close(layers[0].at, [10., 5.]);
    // No blend mode is mode 0.
    assert!(layers[0].darkens && !layers[0].additive);
    assert!((layers[0].angle - 90.).abs() < 0.01);
    assert_eq!((layers[1].at, layers[1].angle), ([0.; 2], 0.));
    // An owner facing left mirrors the movement and the turn.
    let left = Input { owner_left: true, ..input() };
    let layers = draw(&mut play, &left, [0.; 2], 0.).layers;
    close(layers[0].at, [-10., 5.]);
    assert!((layers[0].angle - 270.).abs() < 0.01);
}

#[test]
fn a_forced_value_replaces_the_pen() {
    let r = file(
        SPRITE,
        r#"<RenderHat><Translate forceValue="true">7,8,0</Translate><Rotate forceValue="true">30,0,0,1</Rotate><SpriteRender name="a"/></RenderHat>"#,
    );
    let layer = draw(&mut Play::new(r), &input(), [50.; 2], 5.).layers[0];
    assert_eq!((layer.at, layer.angle), ([7., 8.], 30.));
}

const MACHINE: &str = r#"
  <StateMachines><StateMachine name="M">
    <States start="Off"><State name="On" ExitTime="0.05"/><State name="Pass" IsTemporary="true"/><State name="Off"/></States>
    <Transitions>
      <Transition from="Off" to="Pass"><Condition type="and"><IsAction>PUNCH</IsAction><IsFacingLeft>false</IsFacingLeft></Condition></Transition>
      <Transition from="Pass" to="On"/>
      <Transition from="On" to="Off"><Condition><IsAction>IDLE</IsAction></Condition></Transition>
    </Transitions>
  </StateMachine></StateMachines>"#;

#[test]
fn states_pass_through_temporary_ones_and_wait_for_their_exit_time() {
    let r = file(
        &format!("{SPRITE}{MACHINE}"),
        r#"<RenderHat><SpriteRender name="a" onState="M.On"/></RenderHat>"#,
    );
    let mut play = Play::new(r);
    let mut rand = Rand::seeded(1);
    assert_eq!(play.states[0].0, 2);
    play.step(&input(), &mut rand);
    assert!(draw(&mut play, &input(), [0.; 2], 0.).layers.is_empty());
    let punch = Input { action: action("PUNCH"), ..input() };
    play.step(&Input { owner_left: true, ..punch.clone() }, &mut rand);
    assert_eq!(play.states[0].0, 2);
    play.step(&punch, &mut rand);
    assert_eq!(play.states[0].0, 0);
    assert_eq!(draw(&mut play, &input(), [0.; 2], 0.).layers.len(), 1);
    // 50 ms must pass before it may leave.
    for _ in 0..4 {
        play.step(&input(), &mut rand);
        assert_eq!(play.states[0].0, 0);
    }
    for _ in 0..2 {
        play.step(&input(), &mut rand);
    }
    assert_eq!(play.states[0].0, 2);
}

#[test]
fn a_state_starts_its_animation_and_finishing_can_be_asked() {
    let data = format!(
        r#"{SPRITE}{MACHINE}<Animations><SpriteAnimation name="open" sprite="a" animTime="40" playOnState="M.On"><Frame>4,0</Frame><Frame>5,0</Frame></SpriteAnimation></Animations>"#
    );
    let r = file(
        &data,
        r#"<RenderHat><StopIf><IsAnimationFinished>open</IsAnimationFinished></StopIf><SpriteRender name="a"/></RenderHat>"#,
    );
    let mut play = Play::new(r);
    let mut rand = Rand::seeded(1);
    let punch = Input { action: action("PUNCH"), ..input() };
    play.step(&punch, &mut rand);
    assert_eq!(draw(&mut play, &punch, [0.; 2], 0.).layers[0].cell, [4, 0]);
    for _ in 0..3 {
        play.step(&punch, &mut rand);
    }
    assert_eq!(draw(&mut play, &punch, [0.; 2], 0.).layers[0].cell, [5, 0]);
    for _ in 0..3 {
        play.step(&punch, &mut rand);
    }
    assert!(draw(&mut play, &punch, [0.; 2], 0.).layers.is_empty());
}

#[test]
fn without_machines_actions_choose_the_animation() {
    let data = format!(
        r#"{SPRITE}<Animations>
             <SpriteAnimation name="walk" sprite="a" animTime="100" isLoop="true" playOnAction="WALK|JUMP"><Frame>7,0</Frame></SpriteAnimation>
             <SpriteAnimation name="idle" sprite="a" animTime="100" isLoop="true" playOnAction="IDLE"><Frame>8,0</Frame></SpriteAnimation>
           </Animations>"#
    );
    let mut play = Play::new(file(&data, r#"<RenderHat><SpriteRender name="a"/></RenderHat>"#));
    let mut rand = Rand::seeded(1);
    for (name, cell) in [("WALK", 7), ("IDLE", 8), ("JUMP", 7)] {
        let input = Input { action: action(name), ..input() };
        play.step(&input, &mut rand);
        assert_eq!(draw(&mut play, &input, [0.; 2], 0.).layers[0].cell, [cell, 0], "{name}");
    }
}

#[test]
fn curves_pulses_and_sequences_change_sprites_and_variables() {
    let data = format!(
        r#"{SPRITE}<VariableMap><Set name="v">0.0</Set><Set name="near">0.0</Set></VariableMap><Animations>
             <SpriteCurveAnimation name="c" sprite="a" animTime="100" autoPlay="true"><Curve name="alpha"><KeyFrame>0,0</KeyFrame><KeyFrame>1,1</KeyFrame></Curve></SpriteCurveAnimation>
             <CurveAnimationFloat name="f" animTime="100" autoPlay="true"><Curve name="v"><KeyFrame>0,10</KeyFrame><KeyFrame>1,20</KeyFrame></Curve></CurveAnimationFloat>
             <InterpolationFloatAnimation name="i" variableName="near" targetValue="8" animTime="20" autoPlay="true"/>
             <SequenceAnimation name="s" autoPlay="true"><DelayAnimation delayTime="60"/><VisibilityAnimation sprite="a" visibility="false"/></SequenceAnimation>
           </Animations>"#
    );
    let mut play = Play::new(file(&data, r#"<RenderHat><SpriteRender name="a"/></RenderHat>"#));
    let mut rand = Rand::seeded(1);
    for _ in 0..5 {
        play.step(&input(), &mut rand);
    }
    assert!((variable(&play, "v") - 15.).abs() < 0.01);
    assert_eq!(variable(&play, "near"), 8.);
    let alpha = draw(&mut play, &input(), [0.; 2], 0.).layers[0].tint[3];
    assert!((126..=128).contains(&alpha), "{alpha}");
    for _ in 0..4 {
        play.step(&input(), &mut rand);
    }
    assert!(draw(&mut play, &input(), [0.; 2], 0.).layers.is_empty());
}

#[test]
fn update_calculates_and_a_missing_variable_ends_the_list() {
    let data = r#"<VariableMap><Set name="n">1</Set><Set name="p">1,2,3</Set><Set name="DeltaTime">0.0</Set></VariableMap>"#;
    let add = |left: &str, kind: &str, right: &str| {
        format!(r#"<ArithmethicOperation LeftHandVariableName="{left}" OperationType="{kind}" RightHandVariableName="{right}"/>"#)
    };
    let rules = format!(
        "<Update>{}{}{}{}{}</Update>",
        add("n", "Add", "2"),
        add("p", "Multiply", "2"),
        add("p.y", "Set", "n"),
        add("unknown", "Set", "1"),
        add("n", "Set", "50"),
    );
    let mut play = Play::new(file(data, &rules));
    play.step(&input(), &mut Rand::seeded(1));
    assert_eq!(play.variables[0].at(0), 3.);
    assert_eq!(play.variables[1].v[..3], [2., 3., 6.]);
    assert_eq!(play.variables[2].at(0), 0.01);
}

#[test]
fn conditions_see_the_owner() {
    let check = |condition: &str, input: &Input, tags: &[&str]| {
        let mut play = Play::new(file(SPRITE, &format!(r#"<RenderHat><StopIf type="and">{condition}</StopIf><SpriteRender name="a"/></RenderHat>"#)));
        play.tags = tags.iter().map(|t| t.to_string()).collect();
        draw(&mut play, input, [0.; 2], 0.).layers.is_empty()
    };
    let chair = Input { sitting: Some(1604), mods: MANNEQUIN, flags: 4, speed: [-30., 0.], ..input() };
    for (condition, yes) in [
        ("<IsSitting>true</IsSitting>", true),
        (r#"<IsSitting ItemID="ITEM_ID_THEATER_SEAT">true</IsSitting>"#, true),
        ("<IsRenderMod>RENDER_MOD_MANNEQUIN</IsRenderMod>", true),
        (r#"<IsRenderMod operator="NotEqual">RENDER_MOD_PORTRAIT</IsRenderMod>"#, true),
        ("<IsRenderObjectFlag>RENDER_OBJECT_FLAG_HOVER</IsRenderObjectFlag>", true),
        (r#"<IsVariableFloat name="speed.x" abs="true" operator="Greater">20</IsVariableFloat>"#, true),
        (r#"<IsVariableFloat name="speed.x" operator="Greater">20</IsVariableFloat>"#, false),
        ("<IsDancing>true</IsDancing>", false),
        ("<ItemHasTag>GLOWS</ItemHasTag>", true),
        (r#"<IsWearing slot="HAND" operator="NotEqual">ITEM_ID_HAUNTED</IsWearing>"#, true),
    ] {
        assert_eq!(check(condition, &chair, &["GLOWS"]), yes, "{condition}");
    }
}

#[test]
fn options_follow_the_action_then_the_state() {
    let data = format!(
        r#"{MACHINE}<RenderOptions>
             <Default><Set name="ShouldHover">true></Set><Set name="ClothingOffsetFromShoes">-14</Set></Default>
             <Override overrideOnAction="WALK"><Set name="ShouldHover">false</Set></Override>
             <Override overrideOnState="M.Off"><Set name="ClothingOffsetFromShoes">-3</Set></Override>
           </RenderOptions><VariableMap><Set name="ClothingOffsetFromShoes">1</Set></VariableMap>"#
    )
    .replace("true></Set>", "true&gt;</Set>");
    let play = Play::new(file(&data, ""));
    let (idle, walk) = (action("IDLE"), action("WALK"));
    assert!(play.allows(idle, "ShouldHover") && !play.allows(walk, "ShouldHover"));
    assert!(play.allows(idle, "IsToRenderPants") && !play.allows(idle, "IsVehicle"));
    assert_eq!(play.amount(idle, "ClothingOffsetFromShoes"), -2.);
    assert_eq!(play.amount(walk, "ClothingOffsetFromShoes"), -13.);
}

#[test]
fn a_punch_runs_its_lists_and_moves_the_arm() {
    let r = file(
        r#"<ParticleSystems><ParticleSystem name="sparks"/></ParticleSystems>"#,
        r#"<OnPunchStart><ParticleSystemLegacy type="5"/></OnPunchStart>
           <OnPunchUpdate><AvatarTransform class="ArmAngle"><Set name="armName">arm2Angle</Set><Set name="pointTowardsPunchTarget">true</Set></AvatarTransform><ParticleSystemUpdate name="sparks"/></OnPunchUpdate>
           <OnPunchStop><ParticleSystemLegacy type="6"/></OnPunchStop>"#,
    );
    assert!(r.missing.is_empty());
    let mut play = Play::new(r);
    let mut rand = Rand::seeded(1);
    let idle = play.step(&input(), &mut rand);
    assert_eq!(idle, Output::default());
    // The hand hangs down at 0 degrees; the target lies straight ahead.
    let punch = Input { punch: Some([193., 186.]), ..input() };
    let first = play.step(&punch, &mut rand);
    assert_eq!((first.legacy.len(), first.emissions.len()), (1, 1));
    assert!((first.changes.arms[1].unwrap() + 90.).abs() < 0.01);
    assert_eq!(first.changes.arms[0], None);
    assert!(play.step(&punch, &mut rand).legacy.is_empty());
    // Another punch before the first is over starts again.
    assert_eq!(play.step(&Input { struck: true, ..punch.clone() }, &mut rand).legacy.len(), 1);
    assert_eq!(play.step(&input(), &mut rand).legacy, [(6, [100., 200.])]);
}

#[test]
fn a_shadow_keeps_its_colour_and_leaves_out_marked_sprites() {
    let r = file(
        SPRITE,
        r#"<RenderHat><SpriteRender name="a" tintOverride="SKIN"/><SpriteRender name="a" drawShadow="false"/></RenderHat>"#,
    );
    let owner = Input { skin: [9, 8, 7, 255], ..input() };
    let mut play = Play::new(r);
    let layers = draw(&mut play, &owner, [0.; 2], 0.).layers;
    assert_eq!((layers.len(), layers[0].tint), (2, [9, 8, 7, 255]));
    let layers = draw(&mut play, &Input { mods: PLAYER_SHADOW, ..owner }, [0.; 2], 0.).layers;
    assert_eq!((layers.len(), layers[0].tint), (1, [255; 4]));
}

#[test]
fn what_the_reader_cannot_model_is_refused() {
    for (data, rules) in [
        ("", "<RenderHat><Juggle/></RenderHat>"),
        ("", "<RenderHat><StopIf><IsHungry>true</IsHungry></StopIf></RenderHat>"),
        ("<Animations><Wobble/></Animations>", ""),
        ("", "<RenderHat><Rotate>unknown</Rotate></RenderHat>"),
        (r#"<Sprite name="a" fileName="../a.rttex" textureSize="32"/>"#, ""),
    ] {
        let xml = format!("<ItemRenderer><Data>{data}</Data><RenderRules>{rules}</RenderRules></ItemRenderer>");
        assert!(Renderer::read(&xml).is_err(), "{data}{rules}");
    }
    for xml in ["", "<a>", "<a></b>", "<a b=c/>", "<ItemRenderer/><ItemRenderer/>"] {
        assert!(Renderer::read(xml).is_err(), "{xml}");
    }
}

#[test]
fn upside_down_is_a_mirror_and_half_a_turn() {
    let layer = Layer {
        darkens: false,
        file: "a",
        size: [10., 20.],
        cell: [0; 2],
        at: [50., 50.],
        anchor: [0., 0.],
        pivot: [0.; 2],
        scale: [1.; 2],
        angle: 0.,
        left: false,
        upside: true,
        tint: [255; 4],
        additive: false,
        line: None,
        fixed: false,
    };
    let (_, dst, angle, left, pivot) = layer.placed(&Camera { origin: [0.; 2], zoom: 1. });
    assert_eq!((dst.x, dst.y, angle, left, pivot), (40., 30., 180., true, [50., 50.]));
}

/// Reads the installed game's own files in place. Run with `--ignored --nocapture`.
#[test]
#[ignore = "needs an installed game"]
fn installed_files_are_read() {
    let base = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("Growtopia");
    let mut files = std::collections::BTreeMap::new();
    for dir in ["GameData/ItemRenderers", "cache/GameData/ItemRenderers"] {
        for entry in std::fs::read_dir(base.join(dir)).into_iter().flatten().flatten() {
            files.insert(entry.file_name(), entry.path());
        }
    }
    let (mut read, mut partial) = (0, 0);
    let mut refused = Vec::new();
    for (name, path) in &files {
        match Renderer::load(path) {
            Ok(r) => {
                read += 1;
                partial += usize::from(!r.missing.is_empty());
                if !r.missing.is_empty() {
                    println!("{}: {:?}", name.to_string_lossy(), r.missing);
                }
            }
            Err(error) => refused.push(format!("{}: {error}", name.to_string_lossy())),
        }
    }
    println!("{read} of {} read, {partial} with parts not drawn; refused: {refused:#?}", files.len());
    assert!(refused.len() * 20 <= files.len());
}

const SYSTEMS: &str = r#"
  <VariableMap><Set name="turn">5</Set></VariableMap>
  <ParticleSystems>
    <ParticleSystem name="smoke" updateStage="AddClothingParticles" updateState="M.On" renderStage="RenderBackpack"/>
    <ParticleSystem name="trail"><Particle><SetVar name="turn" source="initialAngle"/></Particle></ParticleSystem>
  </ParticleSystems>"#;

#[test]
fn particle_systems_run_rest_and_stop_with_the_states() {
    let r = file(
        &format!("{MACHINE}{SYSTEMS}"),
        r#"<RenderHat><ParticleSystemUpdate name="trail" onState="M.On"/><ParticleSystemOff name="trail" onState="M.Off"/><ParticleSystemUpdate name="nobody"/></RenderHat>
           <RenderInFront><ParticleSystemRender name="trail"/></RenderInFront>"#,
    );
    let mut play = Play::new(r);
    let wishes = |out: &Output| out.emissions.iter().map(|e| (e.system, e.wish)).collect::<Vec<_>>();
    // The machine starts in `Off`; a name the file does not have is ignored.
    let off = draw(&mut play, &input(), [10., 20.], 0.);
    assert_eq!(wishes(&off), [(1, Wish::Rest), (1, Wish::Off)]);
    play.step(&Input { punch: Some([150., 190.]), action: action("PUNCH"), ..input() }, &mut Rand::seeded(1));
    let left = Input { owner_left: true, action: action("PUNCH"), punch: Some([50., 190.]), ..input() };
    let on = draw(&mut play, &left, [10., 20.], 30.);
    assert_eq!(wishes(&on), [(1, Wish::Run)]);
    let e = &on.emissions[0];
    assert_eq!((e.at, e.angle, e.left, e.target), ([10., 20.], 30., true, [50., 190.]));
    // A shadow is only a rehearsal.
    assert!(draw(&mut play, &Input { mods: PLAYER_SHADOW, ..left }, [0.; 2], 0.).emissions.is_empty());
    // `updateStage` needs no list and no rule, and `renderStage` or the drawing list has the layer.
    let mut out = Output::default();
    let pen = Pen::new(&input(), [0.; 2], 0., false);
    assert!(play.play_list("AddClothingParticles", pen, &input(), &mut Rand::seeded(1), &mut out).is_some());
    assert_eq!(wishes(&out), [(0, Wish::Run)]);
    assert!(r.behind(0) && !r.behind(1));
}

#[test]
fn particles_and_rules_share_variables() {
    let mut play = Play::new(file(SYSTEMS, ""));
    let shared = Shared::default();
    play.take_shared(&shared);
    assert_eq!(variable(&play, "turn"), 5.);
    play.give_shared(&shared);
    assert_eq!(shared.lock().unwrap()["turn"].at(0), 5.);
    shared.lock().unwrap().insert("turn".into(), Value::of(&[9.]));
    play.take_shared(&shared);
    assert_eq!(variable(&play, "turn"), 9.);
}

#[test]
fn music_names_a_file_or_an_item_and_plays_while_its_rule_holds() {
    let r = file(
        "",
        r#"<RenderHat>
             <MusicSource><Set name="MusicFile">audio/mp3/made_up.mp3</Set></MusicSource>
             <MusicSource><Set name="ItemID">ITEM_ID_MUSICAL_MAESTRO</Set><Set name="FadeOutTimeMs">300</Set></MusicSource>
           </RenderHat>"#,
    );
    assert!(r.missing.is_empty());
    let out = draw(&mut Play::new(r), &input(), [0.; 2], 0.);
    let tune = |file: &str, item, fade_ms| Tune { file: file.into(), item, fade_ms, range: 250, looping: true };
    assert_eq!(out.tunes, [&tune("audio/mp3/made_up.mp3", 0, 1500), &tune("", 14886, 300)]);
}
