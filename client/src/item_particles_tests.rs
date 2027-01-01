//! The files here are made up; none comes from the game.
use super::*;
use crate::particle_v2::Parent;

fn file(emitter: &str, particle: &str) -> Arc<Systems> {
    let xml = format!(
        r#"<ItemRenderer><Data>
             <Sprite name="s" fileName="game/a.rttex" textureSize="16,8" frame="3,1"/>
             <Sprite name="film" fileName="game/a.rttex" textureSize="16"/>
             <Animations><SpriteAnimation sprite="film" animTime="300"><Frame>0,0</Frame><Frame>1,0</Frame><Frame>2,0</Frame></SpriteAnimation></Animations>
             <ParticleSystems>
               <ParticleSystem name="one">{emitter}{particle}</ParticleSystem>
               <ParticleSystem name="two"><Particle UseParentEmitterAngle="true" UseParentVariantId="true" UseParentScale="true"/></ParticleSystem>
             </ParticleSystems>
           </Data></ItemRenderer>"#
    );
    Arc::new(Systems::read(&xml).unwrap())
}
fn particle(particle: &str) -> Arc<Systems> {
    file("", &format!("<Particle>{particle}</Particle>"))
}
fn emitter(emitter: &str) -> Arc<Systems> {
    file(&format!("<Emitter>{emitter}</Emitter>"), "")
}
/// Each owner has variables of its own.
fn owner() -> Context {
    Context { at: [100., 200.], own: [90., 210.], target: [164., 200.], hand: ([107., 190.], 90.), ..Context::default() }
}
fn birth(index: i32, counter: i32) -> Birth {
    Birth { index, counter, emitter: [100., 200.], ..Birth::default() }
}
fn born(systems: &Systems, birth: &Birth, context: &Context) -> Born {
    systems.born(0, birth, context, None, [1.; 3], &mut Rand::seeded(7))
}
fn close(a: [f32; 2], b: [f32; 2]) {
    assert!((a[0] - b[0]).abs() < 0.01 && (a[1] - b[1]).abs() < 0.01, "{a:?} is not {b:?}");
}

#[test]
fn an_emitter_keeps_its_numbers_and_malformed_ones_are_zero() {
    let systems = emitter(
        r#"<Set name="lifeTime">0.5</Set><Set name="particlesPerEmission">3</Set><Set name="infParticles">true</Set>
           <Set name="emissionInterval">soon</Set><Set name="intervalMax"></Set><Set name="nonsense">4</Set>"#,
    );
    let mut out = EmitterVars::default();
    fill(&systems.emitter(0, &owner(), &mut Rand::seeded(1)).vars, &mut out);
    assert_eq!((out.life_time, out.particles_per_emission, out.inf_particles), (0.5, 3, true));
    assert_eq!((out.emission_interval, out.interval_max, out.inf_life_time), (0., 0., false));
}

#[test]
fn broken_files_are_refused_and_files_without_systems_are_empty() {
    let system = |inside: &str| {
        let xml = format!(
            r#"<T><Data><ParticleSystems><ParticleSystem name="a"><Particle>{inside}</Particle></ParticleSystem></ParticleSystems></Data></T>"#
        );
        Systems::read(&xml).map(|_| ())
    };
    assert!(system(r#"<Random name="lifeTime" min="1" max="x"/>"#).is_ok());
    for wrong in [
        r#"<Random name="lifeTime" min="1"/>"#,
        r#"<RandomRadial name="initialVelocity" radiusRange="1,2"/>"#,
        r#"<Curve name="initialAlpha"><KeyFrame>1</KeyFrame></Curve>"#,
        r#"<Curve name="initialAlpha"/>"#,
        r#"<Select name="lifeTime" input="weather"><Item>1</Item></Select>"#,
    ] {
        assert!(system(wrong).is_err(), "{wrong}");
    }
    assert!(Systems::read("<T><Data/></T>").unwrap().list.is_empty());
    assert!(Systems::read("<T/>").unwrap().list.is_empty());
    assert!(Systems::read("<T>").is_err());
}

#[test]
fn an_emitter_follows_its_owner_and_the_side_it_faces() {
    let at = |attributes: &str, vars: &str, context: &Context| {
        let systems = file(&format!("<Emitter {attributes}>{vars}</Emitter>"), "");
        systems.emitter(0, context, &mut Rand::seeded(1)).at
    };
    let offset = r#"<Set name="offset">10,-4</Set>"#;
    let left = Context { left: true, ..owner() };
    assert_eq!(at("", offset, &owner()), [110., 196.]);
    assert_eq!(at("", offset, &left), [90., 196.]);
    assert_eq!(at("", offset, &Context { at: [300., 50.], ..left.clone() }), [290., 46.]);
    let fixed = format!(r#"{offset}<Set name="offsetFacing">false</Set>"#);
    assert_eq!(at("", &fixed, &left), [110., 196.]);
    let own = format!(r#"{offset}<Set name="useCharacterPos">true</Set>"#);
    assert_eq!(at("", &own, &owner()), [100., 206.]);
    // At the target the side does not matter, nor for the second kind the size.
    let small = Context { scale: [0.5; 2], ..left.clone() };
    assert_eq!(at(r#"attachment="targetPos""#, offset, &small), [169., 198.]);
    assert_eq!(at(r#"attachment="targetPos2""#, offset, &small), [174., 196.]);
    // The hand's offset turns with the arm.
    close(at(r#"attachment="handspotRoot""#, offset, &owner()), [111., 200.]);
    close(at(r#"attachment="handspotRoot""#, offset, &left), [111., 180.]);
}

#[test]
fn an_orbit_moves_the_emitter_and_sizes_its_particles() {
    let systems = emitter(
        r#"<OrbitOffset><Set name="hasOrbit">true</Set><Set name="hAmplitude">20</Set><Set name="hOrbitPeriod">4000</Set>
           <Set name="vAmplitude">10</Set><Set name="vOrbitPeriod">4000</Set><Set name="vTimeOffset">1000</Set>
           <Set name="minScale">0.5</Set><Set name="maxScale">1</Set></OrbitOffset>"#,
    );
    let at = |ms| systems.emitter(0, &Context { ms, ..owner() }, &mut Rand::seeded(1));
    let side = at(5000);
    close(side.at, [120., 200.]);
    let (z, near) = side.orbit.unwrap();
    assert!(z.abs() < 0.01 && (near - 0.75).abs() < 0.01);
    // A quarter later it is nearest, half a round after that behind the owner.
    assert!((at(6000).orbit.unwrap().1 - 1.).abs() < 0.01);
    let back = at(8000).orbit;
    let born = systems.born(0, &birth(0, 0), &owner(), back, [1.; 3], &mut Rand::seeded(1));
    assert!(born.vars.on("isBackgroundParticle"));
    close(born.vars.pair("initialScale"), [0.5, 0.5]);
}

#[test]
fn punches_and_the_hand_decide_whether_an_emitter_runs() {
    let active = |attributes: &str, vars: &str, punches, hand_active| {
        let systems = file(&format!("<Emitter {attributes}>{vars}</Emitter>"), "");
        systems.emitter(0, &Context { punches, hand_active, ..owner() }, &mut Rand::seeded(1)).active
    };
    let off = r#"<Set name="enable">false</Set>"#;
    assert!(active("", "", 0, false) && !active("", off, 0, true));
    let needs = r#"needsHandItemActive="true""#;
    assert!(active(needs, "", 0, true) && !active(needs, "", 0, false));
    // This attribute replaces the others.
    assert!(active(r#"onPunchCount="odd""#, off, 1, false) && !active(r#"onPunchCount="odd""#, "", 2, false));
    assert!(active(r#"onPunchCount="even""#, "", 2, false) && !active(r#"onPunchCount="even""#, "", 3, false));
}

#[test]
fn random_values_stay_in_range_and_one_number_serves_both_sides() {
    let systems = particle(
        r#"<Random name="initialScale" min="0.5" max="0.8"/><Random name="offset" min="-4,10" max="4,20"/>
           <Random name="variantId" min="1" max="3"/><Random name="flipX" min="false" max="true"/>
           <RandomRadial name="initialVelocity" angleRange="90,90" radiusRange="70,80"/>"#,
    );
    let mut rand = Rand::seeded(3);
    let (mut variants, mut flips) = ([false; 4], [false; 2]);
    for i in 0..200 {
        let v = systems.born(0, &birth(0, i), &owner(), None, [1.; 3], &mut rand).vars;
        let [w, h] = v.pair("initialScale");
        assert!(w == h && (0.5..=0.8).contains(&w));
        let [x, y] = v.pair("offset");
        assert!((-4. ..=4.).contains(&x) && (10. ..=20.).contains(&y));
        close(v.pair("worldPos"), [100. + x, 200. + y]);
        let [x, y] = v.pair("initialVelocity");
        assert!(x.abs() < 0.01 && (69.9..=80.1).contains(&y));
        variants[v.get("variantId") as usize] = true;
        flips[usize::from(v.on("flipX"))] = true;
    }
    assert_eq!((variants, flips), ([false, true, true, false], [true; 2]));
}

#[test]
fn a_selection_follows_its_input() {
    let select = |input: &str| {
        particle(&format!(
            r#"<Select name="initialAngle" input="{input}"><InputConfig><Set name="timeMS">50</Set></InputConfig><Item>1</Item><Item>2</Item><Item>3</Item></Select>"#
        ))
    };
    let context = Context { punches: 4, ms: 120, ..owner() };
    let angle = |systems: &Systems, b: &Birth| born(systems, b, &context).vars.get("initialAngle");
    assert_eq!(angle(&select("punchCount"), &birth(0, 0)), 2.);
    assert_eq!(angle(&select("particleIndex"), &birth(2, 0)), 3.);
    assert_eq!(angle(&select("particleCounter"), &birth(0, 5)), 3.);
    assert_eq!(angle(&select("intervalMS"), &birth(0, 0)), 3.);
    // The variant is drawn or copied before anything is selected by it.
    let sprites = particle(
        r#"<Select name="sprite" input="variantId"><Item>"s"</Item><Item>"film"</Item></Select><Random name="variantId" min="1" max="2"/>"#,
    );
    assert_eq!(born(&sprites, &birth(0, 0), &context).cells.len(), 3);
    // A named colour is a variable from 0 to 255.
    let colour = particle(r#"<Select name="initalRGB" input="punchCount"><Item>"glow"</Item></Select>"#);
    assert_eq!(colour.customs(), ["glow"]);
    context.custom.lock().unwrap().insert("glow".into(), Value::of(&[255., 0., 51.]));
    assert_eq!(born(&colour, &birth(0, 0), &context).vars.rgb("initalRGB"), [1., 0., 0.2]);
}

#[test]
fn increments_and_variables_are_applied() {
    let systems = particle(
        r#"<Set name="initialScale">1,2</Set><Increment name="initialScale" source="particleIndex" multiplier="0.5,0.25"/>
           <Set name="lifeTime" source="span"/><SetVar name="told" source="initialScale"/>"#,
    );
    assert_eq!(systems.customs(), ["span", "told"]);
    let context = owner();
    // Without the variable the value stays.
    assert_eq!(born(&systems, &birth(0, 0), &context).vars.get("lifeTime"), 1.);
    context.custom.lock().unwrap().insert("span".into(), Value::of(&[4.]));
    let v = born(&systems, &birth(2, 0), &context).vars;
    assert_eq!((v.get("lifeTime"), v.pair("initialScale")), (4., [2., 2.5]));
    assert_eq!(context.custom.lock().unwrap()["told"], Value::of(&[2., 2.5]));
}

#[test]
fn a_projectile_reaches_the_target_in_its_lifetime() {
    let fly = |extra: &str| {
        particle(&format!(
            r#"<Set name="lifeTime">0.5</Set><Set name="targetPosOffset">0,30</Set><Set name="finalAlpha">0.5</Set><VectorTo name="initialVelocity" source="targetPos" duration="lifeTime" {extra}/>"#
        ))
    };
    let context = owner();
    let velocity = |systems: &Systems, context: &Context| born(systems, &birth(0, 0), context).vars.pair("initialVelocity");
    close(velocity(&fly(r#"x="1""#), &context), [128., 0.]);
    close(velocity(&fly(""), &context), [128., 0.]);
    close(velocity(&fly(r#"x="1" offset="targetPosOffset""#), &context), [128., 60.]);
    close(velocity(&fly(r#"x="finalAlpha" upSpeed="-20""#), &context), [64., -20.]);
    // The angle opens upwards whichever way it goes.
    close(velocity(&fly(r#"x="1" angle="90""#), &context), [0., -128.]);
    let behind = Context { target: [36., 200.], ..owner() };
    close(velocity(&fly(r#"x="1" angle="90""#), &behind), [0., -128.]);
    let tells = fly(r#"x="1" angleOutVar="aim""#);
    velocity(&tells, &behind);
    assert!((behind.custom.lock().unwrap()["aim"].at(0).abs() - 180.).abs() < 0.01);
}

#[test]
fn the_attributes_of_a_particle_come_last() {
    let with = |attributes: &str, inside: &str| file("", &format!("<Particle {attributes}>{inside}</Particle>"));
    let film = r#"<Set name="sprite">"film"</Set>"#;
    let context = Context { punches: 4, ..owner() };
    let frames = |attributes: &str, b: &Birth| {
        let born = born(&with(attributes, film), b, &context);
        (born.cells, born.interval)
    };
    assert_eq!(frames("", &birth(0, 0)), (vec![[0, 0], [1, 0], [2, 0]], 0.1));
    assert_eq!(frames(r#"particleIndexSpriteFrame="true""#, &birth(0, 5)).0, [[2, 0]]);
    assert_eq!(frames(r#"alternateSpriteFrameWithPunch="true""#, &birth(0, 0)).0, [[1, 0]]);
    assert_eq!(frames(r#"randomSpriteFrame="true""#, &birth(0, 0)).0.len(), 1);
    assert_eq!(born(&with("", r#"<Set name="sprite">s</Set>"#), &birth(0, 0), &context).cells, [[3, 1]]);
    assert!(born(&with("", ""), &birth(0, 0), &context).cells.is_empty());

    let speed = r#"<Set name="initialVelocity">32,8</Set><Set name="initialAngle">20</Set>"#;
    let facing = with(r#"usePlayerFacing="true""#, speed);
    let right = born(&facing, &birth(0, 0), &context).vars;
    let left = born(&facing, &birth(0, 0), &Context { left: true, ..owner() }).vars;
    assert_eq!((right.pair("initialVelocity"), right.get("initialAngle"), right.on("flipX")), ([32., 8.], 20., false));
    assert_eq!((left.pair("initialVelocity"), left.get("initialAngle"), left.on("flipX")), ([-32., 8.], -20., true));

    let life = with(r#"autoLifeTimeToTarget="true""#, r#"<Set name="initialVelocity">32,0</Set>"#);
    assert_eq!(born(&life, &birth(0, 0), &context).vars.get("lifeTime"), 2.);
    let still = with(r#"autoLifeTimeToTarget="true""#, "");
    assert_eq!(born(&still, &birth(0, 0), &context).vars.get("lifeTime"), 0.);

    let moving = Context { speed: [0., 50.], ..owner() };
    let by_speed = with(r#"velocityRelativeToPlayerSpeed="true" angleRelativeToPlayerSpeed="true""#, speed);
    let by_speed = born(&by_speed, &birth(0, 0), &moving).vars;
    close(by_speed.pair("initialVelocity"), [0., 8.]);
    assert!((by_speed.get("initialAngle") - 90.).abs() < 0.01);
}

#[test]
fn particles_bound_to_the_emitter_keep_their_offset_apart() {
    let offset = r#"<Set name="offset">5,6</Set>"#;
    let free = born(&particle(offset), &birth(0, 0), &owner()).vars;
    assert_eq!(free.pair("worldPos"), [105., 206.]);
    let bound = particle(&format!(r#"{offset}<Set name="relativeToEmitter">true</Set>"#));
    let vars = born(&bound, &birth(0, 0), &owner()).vars;
    assert_eq!((vars.pair("worldPos"), vars.pair("offset")), ([100., 200.], [5., 6.]));
    assert!(bound.tied(0) && !particle(offset).tied(0));
}

#[test]
fn a_secondary_particle_takes_after_its_parent() {
    let systems = particle("");
    let parent = Parent { angle: 45., variant: 2, scale: [0.5, 0.25] };
    let child = Birth { parent: Some(parent), ..birth(0, 0) };
    let vars = systems.born(1, &child, &owner(), None, [1.; 3], &mut Rand::seeded(1)).vars;
    assert_eq!((vars.get("initialAngle"), vars.get("variantId"), vars.pair("initialScale")), (45., 2., [0.5, 0.25]));
    // The first system does not ask for it.
    assert_eq!(born(&systems, &child, &owner()).vars.get("initialAngle"), 0.);
}

#[test]
fn tints_of_the_owner_the_emitter_and_the_tile_mix() {
    let systems = particle(r#"<Set name="initalRGB">1,0.5,1</Set>"#);
    let context = Context { tint: [0.5, 1., 1.], ..owner() };
    let born = systems.born(0, &birth(0, 0), &context, None, [1., 1., 0.25], &mut Rand::seeded(1));
    assert_eq!(born.vars.rgb("initalRGB"), [0.5, 0.5, 0.25]);
    let hit = Context { tile: Some([[0.1, 0.2, 0.3], [0.4, 0.5, 0.6]]), ..owner() };
    let tile = |which: &str| {
        let systems = particle(&format!(r#"<Set name="TintTargetTileColorVariable">{which}</Set>"#));
        systems.born(0, &birth(0, 0), &hit, None, [1.; 3], &mut Rand::seeded(1)).vars.rgb("initalRGB")
    };
    assert_eq!((tile("base"), tile("overlay")), ([0.1, 0.2, 0.3], [0.4, 0.5, 0.6]));
    let emitter = emitter(r#"<Set name="useTargetTileColorForTint">true</Set>"#);
    assert_eq!(emitter.emitter(0, &hit, &mut Rand::seeded(1)).tint, [0.1, 0.2, 0.3]);
    assert_eq!(emitter.emitter(0, &owner(), &mut Rand::seeded(1)).tint, [1.; 3]);
}

#[test]
fn a_new_particle_reaches_the_effects_system_whole() {
    let systems = particle(
        r#"<Set name="sprite">film</Set><Set name="blendingMode">ADDITIVE</Set><Set name="renderAlignment">DOWN_CENTER</Set>
           <Set name="lifeTime">2</Set><Set name="inSpecificOrder">true</Set><Set name="relativeToEmitter">true</Set><Set name="offset">3,4</Set>
           <Curve name="initialScale"><KeyFrame>0,1</KeyFrame><KeyFrame>1,0.5,0.25</KeyFrame></Curve>"#,
    );
    let (context, mut rand) = (Arc::new(owner()), Rand::seeded(1));
    let emitter = systems.emitter(0, &context, &mut rand);
    for behind in [false, true] {
        let recipe = systems.recipe(0, &emitter, behind, &context, &mut rand);
        let mut out = ParticleSettings::default();
        (recipe.particle)(&mut out, &birth(0, 0), &mut rand);
        assert_eq!((out.texture.as_deref(), out.cell, out.anim_frames.len()), (Some("game/a.rttex"), [16.; 2], 3));
        assert_eq!((out.blending_mode, out.render_alignment, out.life_time), (1, 2, 2.));
        assert_eq!((out.vel_relative_to_emitter, out.parent_offset), (true, [3., 4.]));
        assert_eq!((out.is_background_particle, out.in_specific_order), (behind, false));
        // One number is both the width and the height.
        assert_eq!((out.curves[0].field, out.curves[0].keys[0].1[1]), (Driven::Scale, 1.));
        assert_eq!(out.curves[0].keys[1].1[..2], [0.5, 0.25]);
    }
}

#[test]
fn systems_that_name_each_other_do_not_go_on_for_ever() {
    let xml = r#"<T><Data><ParticleSystems>
        <ParticleSystem name="a" secondary="b"/>
        <ParticleSystem name="b"><Particle><OnFinish><ParticleSystemName>a</ParticleSystemName><ParticleSystemName>gone</ParticleSystemName></OnFinish></Particle></ParticleSystem>
      </ParticleSystems></Data></T>"#;
    let systems = Arc::new(Systems::read(xml).unwrap());
    let (context, mut rand) = (Arc::new(owner()), Rand::seeded(1));
    let emitter = systems.emitter(0, &context, &mut rand);
    let recipe = systems.recipe(0, &emitter, false, &context, &mut rand);
    let second = recipe.secondary.as_ref().unwrap();
    assert_eq!((second.on_finish.len(), recipe.on_finish.len()), (1, 0));
}

/// Every installed file, without its content being repeated anywhere.
#[test]
#[ignore = "reads the installed game"]
fn the_installed_files_are_understood() {
    let mut count = 0;
    for known in ["GameData/ItemRenderers/CarrotBoomerang.xml", "GameData/TileRenderers/DiamondMannequin.xml"] {
        let Some(known) = crate::storage::game_files(known).next() else { continue };
        for file in std::fs::read_dir(known.parent().unwrap()).unwrap().flatten() {
            if file.path().extension().is_none_or(|e| e != "xml") {
                continue;
            }
            let xml = std::fs::read_to_string(file.path()).unwrap();
            match Systems::read(&xml) {
                Ok(systems) => count += systems.list.len(),
                Err(error) => panic!("{:?}: {error}", file.file_name()),
            }
        }
    }
    assert!(count > 900, "{count} systems");
}

#[test]
fn a_shot_flies_towards_its_target() {
    let systems = particle(
        r#"<Set name="initialVelocity">30,40</Set><Set name="lifeTime">3</Set><Set name="useTargetDir">true</Set>"#,
    );
    let context = Context { aim: [0., -1.], ..owner() };
    close(born(&systems, &birth(0, 0), &context).vars.pair("initialVelocity"), [0., -150.]);
}

#[test]
fn a_shadow_particle_shows_its_owner_where_it_was_born() {
    use crate::particle_v2::{Emit, Layer, Outbox, System};
    let systems = file(
        r#"<Emitter><Set name="infLifeTime">true</Set><Set name="infParticles">true</Set><Set name="particlesPerEmission">1</Set>
           <Set name="emissionInterval">0.05</Set><Set name="useCharacterPos">true</Set></Emitter>"#,
        r#"<Particle><Set name="useAvatarShadow">true</Set><Set name="lifeTime">0.5</Set><Set name="isBackgroundParticle">true</Set></Particle>"#,
    );
    let context = Arc::new(owner());
    let emitter = systems.emitter(0, &context, &mut Rand::seeded(1));
    let recipe = systems.recipe(0, &emitter, false, &context, &mut Rand::seeded(1));
    let mut outbox = Outbox::default();
    outbox.hold_recipe(0, &recipe, Emit::new(0, emitter.at));
    let mut system = System::seeded(3);
    system.collect(7, &mut outbox);
    for _ in 0..8 {
        system.advance(0.01);
    }
    let (id, at, colour) = system.avatars(Layer::Under).next().unwrap();
    assert_eq!((id, at, colour), (7, owner().own, [255; 4]));
    assert_eq!(system.avatars(Layer::Front).count(), 0);
}
