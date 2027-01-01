use super::*;

const VIEW: View = View { size: [1024., 768.], origin: [1000., 400.], zoom: 1., detail: 1. };
const XML: &str = r#"<ItemRenderer name="A">
  <Data>
    <Sprite name="sky" fileName="sky.rttex"/>
    <Sprite name="drop" fileName="drop.rttex" textureSize="8" frame="1,0"/>
    <Animations>
      <SpriteAnimation name="a" sprite="drop" animTime="200" isLoop="true" autoPlay="true"><Frame>0,0</Frame><Frame>1,0</Frame></SpriteAnimation>
      <SpriteCurveAnimation name="b" sprite="sky" animTime="1000" isLoop="true" autoPlay="true">
        <Curve name="pos.x"><KeyFrame>0, 0</KeyFrame><KeyFrame>1, 1</KeyFrame></Curve>
      </SpriteCurveAnimation>
    </Animations>
    <VariableMap><Set name="Dark">10, 20, 30</Set></VariableMap>
    <ParticleSystems>
      <ParticleSystem name="p" updateStage="RenderBackground">
        <Emitter>
          <Set name="emissionInterval">0.5</Set><Set name="infParticles">true</Set>
          <Set name="infLifeTime">true</Set><Set name="particlesPerEmission">1</Set>
        </Emitter>
        <Particle>
          <Set name="inScreenSpace">true</Set><Set name="sprite">drop</Set><Set name="lifeTime">10</Set>
          <Set name="offset">0.25, 0.5</Set><Set name="initialVelocity">0, -0.1</Set>
        </Particle>
      </ParticleSystem>
    </ParticleSystems>
  </Data>
  <RenderRules>
    <RenderBackground>
      <ContextUpdate type="ScaleScreenHeight"><Set name="sprite">sky</Set><Set name="padding">-2</Set></ContextUpdate>
      <ContextUpdate type="PositionParallax"><Set name="scale">0.5</Set></ContextUpdate>
      <SpriteRender name="sky" offset="0, 1" alignment="DOWN_LEFT" flip="1.1,0"/>
      <ParticleSystemRender name="p"/>
      <ContextUpdate type="SetTint"><Set name="tint">Dark</Set></ContextUpdate>
      <ContextUpdate type="SetFlip"><Set name="flip">1,0</Set></ContextUpdate>
    </RenderBackground>
    <RenderForeground>
      <ContextUpdate type="PositionParallax"><Set name="scale">2</Set><Set name="wrapHorizontal">false</Set><Set name="worldAttachmentType">Left</Set></ContextUpdate>
      <SpriteRender name="sky" offset="0, 1"/>
    </RenderForeground>
  </RenderRules>
</ItemRenderer>"#;

fn sizes(name: &str) -> Option<[f32; 2]> {
    Some(if name == "sky.rttex" { [512., 386.] } else { [16., 8.] })
}
fn config() -> &'static Config {
    Box::leak(Box::new(Config::read(&parse(XML).unwrap()).unwrap()))
}

#[test]
fn rules_scale_and_place_like_the_original() {
    let mut scene = Scene::new(config());
    scene.world = 3200.;
    let mut pens = Vec::new();
    let end = scene.walk(&VIEW, &sizes, |front, rule, pen| {
        if let Rule::Draw(p) = rule {
            pens.push((front, p.flip, *pen));
        }
    });
    let [(_, flip, back), (front, _, near)] = pens[..] else { panic!("{pens:?}") };
    // The scale comes from the height less two, the tile keeps the whole width.
    assert_eq!((flip, back.scale, back.tile), ([false; 2], [2.; 2], [1024., 768.]));
    // Middle of the screen against the middle of the world: 1512 - 1600.
    assert_eq!((back.at, back.wrap, back.tint), ([44., 0.], true, [255; 4]));
    // The front goes on with the scale, turn and tint of the back.
    assert!(front && !near.wrap && near.scale == [2.; 2]);
    assert_eq!((near.at, near.flip, near.tint), ([-2000., 0.], [true, false], [10, 20, 30, 255]));
    // They last into the next frame.
    scene.step(0.02, &VIEW, 3200., &sizes);
    assert_eq!((scene.start.flip, scene.start.tint), (end.flip, end.tint));
}

#[test]
fn animations_and_particles_run() {
    let mut scene = Scene::new(config());
    for _ in 0..26 {
        scene.step(0.02, &VIEW, 3200., &sizes);
    }
    assert!((scene.sprites[0].moved[0] - 0.52).abs() < 1e-3);
    // A frame stays until more than its share has passed.
    assert_eq!(scene.sprites[1].frame, [0, 0]);
    let all: Vec<_> = scene.particles[0].places().collect();
    assert_eq!(all.len(), 2);
    // Their place is a share of the tile.
    assert!((all[0][0] - 0.25).abs() < 1e-6 && all[0][1] < 0.5 && all[0][1] > 0.44, "{all:?}");
}

#[test]
fn numbers_come_from_the_list_of_names() {
    let ids = numbered("type:\n  0: DEFAULT\n  83: SOUTH_POLE_WINTERFEST\n");
    assert_eq!(ids.len(), 2);
    assert_eq!(ids["SOUTH_POLE_WINTERFEST"], 83);
}

#[test]
fn unknown_parts_are_refused() {
    for (from, to) in [("SetTint", "SetOther"), ("SpriteCurveAnimation", "SpriteOther"), ("name=\"sky\" offset", "name=\"no\" offset")] {
        assert!(Config::read(&parse(&XML.replace(from, to)).unwrap()).is_err(), "{to}");
    }
}

#[test]
#[ignore = "requires the supplied game installation"]
fn every_installed_file_is_read() {
    let mut ids: Vec<_> = installed().keys().copied().collect();
    ids.sort();
    assert_eq!(ids, [74, 75, 76, 77, 78, 79, 80, 81, 83, 84, 85, 86, 87, 88]);
}
