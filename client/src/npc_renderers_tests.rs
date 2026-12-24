use super::*;

const RAT: &str = r#"<?xml version="1.0"?>
<ItemRenderer NPCType="Rat">
  <Data>
    <Sprite name="s" fileName="game/npc1.rttex" textureSize="32" frame="1,2"/>
    <Sprite name="bad" fileName="../../secret.rttex" textureSize="32"/>
    <StateMachine name="m">
      <States start="idle"><State name="walk"/><State name="idle"/></States>
    </StateMachine>
    <Animations>
      <SpriteAnimation sprite="s" playOnState="m.walk" animTime="1000" isLoop="true">
        <Frame>3,4</Frame><Frame>5,6</Frame>
      </SpriteAnimation>
    </Animations>
    <Components>
      <CollisionBox><Set name="size">20,30</Set><Set name="CollisionType">"WORLD_TILES"</Set></CollisionBox>
      <MustKillNPC/>
      <Enemy><Set name="destroyTileId">4</Set></Enemy>
    </Components>
  </Data>
  <RenderRules>
    <Render>
      <SpriteRender name="s" offset="4,0"/>
      <SpriteRender name="bad"/>
      <NPCHealthBarRender/>
    </Render>
    <RenderInFront><SpriteRender name="s" onState="m.walk"/></RenderInFront>
  </RenderRules>
</ItemRenderer>"#;

/// A monster that blocks the way and must be killed; `boss` names one.
pub(crate) fn rat(boss: Option<&str>) -> &'static Look {
    let mut look = Look::read(RAT).unwrap().1;
    look.boss = boss.map(str::to_owned);
    Box::leak(Box::new(look))
}

#[test]
fn a_file_becomes_a_look() {
    let (name, look) = Look::read(RAT).unwrap();
    assert_eq!((name.as_str(), look.start, look.size), ("Rat", 1, Some([20., 30.])));
    assert!(look.solid && look.must_kill && !look.attached && look.boss.is_none());
    assert_eq!(look.pieces, Some(4));
    // Its type is a wall's; the file does not say what it meets, so no shot does.
    assert_eq!((look.kind, look.meets), (2, 0));
    // A file outside the game is not a sprite, and no rule draws it.
    assert_eq!(look.sprites.len(), 1);
    assert_eq!(look.rules[0].len(), 2);
}

#[test]
fn clips_follow_the_state() {
    let mut npc = Npc::new(rat(None), [100., 100.], false);
    assert_eq!(npc.show.sprites, [([1, 2], 1.)]);
    npc.advance(600.);
    assert_eq!(npc.show.sprites[0].0, [1, 2]);
    npc.set_state(0);
    npc.advance(600.);
    assert_eq!(npc.show.sprites[0].0, [5, 6]);
    // The same state again does not start over; the clip loops.
    npc.set_state(0);
    npc.advance(500.);
    assert_eq!(npc.show.sprites[0].0, [3, 4]);
    npc.set_state(u8::MAX);
    npc.advance(1.);
    assert_eq!(npc.show.sprites[0].0, [3, 4]);
}

#[test]
fn sprites_and_health_lie_around_the_middle() {
    let mut npc = Npc::new(rat(None), [100., 100.], true);
    npc.health = 0.5;
    assert_eq!(npc.wall(), Some([90., 85., 20., 30.]));
    let layers = npc.layers(false);
    assert_eq!(layers.len(), 3);
    assert_eq!((layers[0].at, layers[0].cell, layers[0].left), ([96., 100.], [1, 2], true));
    assert_eq!((layers[1].at, layers[1].tint), ([90., 85.], [0, 0, 0, 255]));
    assert!((layers[2].scale[0] - layers[1].scale[0] * 0.5).abs() < 1e-5);
    assert!(npc.layers(true).is_empty());
    npc.set_state(0);
    assert_eq!(npc.layers(true).len(), 1);
}

#[test]
fn rejected_files_keep_their_number() {
    let folder = std::env::temp_dir().join(format!("growtopia-rs-looks-{}", std::process::id()));
    std::fs::create_dir_all(folder.join("Inner.xml")).unwrap();
    let deep = format!("<ItemRenderer NPCType=\"Deep\">{}{}</ItemRenderer>", "<a>".repeat(70), "</a>".repeat(70));
    let big = format!("<ItemRenderer NPCType='Big'>{}</ItemRenderer>", " ".repeat(MAX_BYTES as usize));
    let texts = [
        ("1.xml", RAT),
        ("2.xml", "<ItemRenderer NPCType=\"Axe\"><Data>"),
        ("3.xml", deep.as_str()),
        ("4.xml", big.as_str()),
        ("Zed.xml", "junk"),
        ("note.txt", RAT),
    ];
    for (name, text) in texts {
        std::fs::write(folder.join(name), text).unwrap();
    }
    let mut files = BTreeMap::new();
    read_folder(&folder, &mut files);
    let files: Vec<_> = files.into_values().collect();
    let looks = read_all(&files);
    // A folder full of files stops at the limit.
    let dummy = |i: usize| (OsString::from(format!("d{i}")), Source { stem: String::new(), text: String::new() });
    let mut full: BTreeMap<_, _> = (0..MAX_FILES - 1).map(dummy).collect();
    read_folder(&folder, &mut full);
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(looks.keys().collect::<Vec<_>>(), ["Axe", "Big", "Deep", "Rat", "Zed"]);
    assert!(looks["Axe"].sprites.is_empty() && !looks["Rat"].sprites.is_empty());
    assert!(files.iter().all(|f| f.text.len() as u64 <= MAX_BYTES));
    assert_eq!(full.len(), MAX_FILES);
}

#[test]
#[ignore = "reads the installed game"]
fn every_installed_file_can_be_read() {
    let files = folder("GameData/NPCRenderers");
    assert!(!files.is_empty());
    for file in &files {
        assert!(Look::read(&file.text).is_ok(), "{}", file.stem);
    }
}
