use super::super::{OWN_RENDERER, Step};
use super::*;
use crate::items::ItemDatabase;

fn file(update: &str, options: &str) -> File {
    let draw = r#"<Translate>4,0,0</Translate><SpriteRender name="s" alignment="DOWN_CENTER"/>"#;
    drawing(draw, update, options)
}
fn drawing(draw: &str, update: &str, options: &str) -> File {
    let xml = format!(
        r#"<ItemRenderer><Data><Sprite name="s" fileName="game/a.rttex" textureSize="32" frame="1,2"/>
        <VariableMap><Set name="PetFlyWalk.IsFlying">false</Set></VariableMap>
        <RenderOptions><Default><Set name="NeedRenderPet">true</Set>{options}</Default></RenderOptions></Data>
        <RenderRules><UpdatePet>{update}</UpdatePet><RenderPet>{draw}</RenderPet></RenderRules></ItemRenderer>"#
    );
    let renderer: &'static Renderer = Box::leak(Box::new(Renderer::read(&xml).unwrap()));
    assert!(renderer.draws_pet());
    File { play: Play::new(renderer), runner: Runner::default(), punch: None, known: String::new() }
}
fn scene() -> (Pet, Owner) {
    let owner = Owner { feet: [1000., 500.], size: [20., 30.], grounded: true, resting: true, ..Owner::default() };
    let mut pet = Pet { item: 15336, class: 0x26, pos: [900., 500.], valid: true, ..Pet::default() };
    pet.steps[0] = Step { pos: [984., 500.], grounded: true, ..Step::default() };
    (pet, owner)
}

const RUN: &str = r#"<ContextUpdate type="SetPetWalkRunJump"><Set name="PetWalkRunJump.minSpeed">500</Set>
    <Set name="PetWalkRunJump.distSpeedMult">10</Set></ContextUpdate>"#;
const SIT: &str = r#"<ContextUpdate type="SetPetFlySit"><Set name="PetFlySit.speed">100</Set>
    <Set name="PetFlySit.offset">-12,-14</Set><Set name="PetFlySit.flyTime">2</Set></ContextUpdate>"#;
const FLY: &str = r#"<ContextUpdate type="SetPetFlyWalk"><Set name="PetFlyWalk.LandingSpeed">100</Set>
    <Set name="PetFlyWalk.WalkSpeed">400</Set><Set name="PetFlyWalk.FlySpeed">3000</Set>
    <Set name="PetFlyWalk.WarpDistance">800</Set><Set name="PetFlyWalk.FlightDuration">2</Set>
    <Set name="PetFlyWalk.LandingTimeStart">0.2</Set><Set name="PetFlyWalk.FlightTimeStart">1.9</Set>
    <Set name="PetFlyWalk.FlyingOffset">35,0</Set><Set name="PetFlyWalk.WalkOffset">35,0</Set></ContextUpdate>"#;

#[test]
fn a_running_pet_is_faster_the_further_it_is() {
    let (mut file, (mut pet, owner)) = (file(RUN, ""), scene());
    file.travel(&mut pet, &owner, 0.01);
    // 84 px away: ten times that a second.
    assert!((pet.pos[0] - 908.4).abs() < 0.01 && (pet.vel[0] - 840.).abs() < 0.01);
    for _ in 0..100 {
        file.travel(&mut pet, &owner, 0.01);
    }
    assert_eq!((pet.pos, pet.vel), ([984., 500.], [0.; 2]));
}

#[test]
fn a_pet_that_flies_and_sits_lands_beside_an_idle_owner() {
    let (mut file, (mut pet, mut owner)) = (file(SIT, ""), scene());
    for _ in 0..600 {
        file.travel(&mut pet, &owner, 0.01);
    }
    assert_eq!((pet.pos, pet.vel), ([988., 486.], [0.; 2]));
    owner.scene.action = 1;
    file.travel(&mut pet, &owner, 0.01);
    assert_eq!(file.play.flight, 0.01);
}

#[test]
fn a_pet_that_flies_and_walks_takes_off_when_its_owner_falls() {
    let (mut file, (mut pet, mut owner)) = (file(FLY, ""), scene());
    for _ in 0..100 {
        file.travel(&mut pet, &owner, 0.01);
    }
    assert_eq!(pet.pos, [1019., 500.]);
    owner.speed[1] = 100.;
    file.travel(&mut pet, &owner, 0.01);
    assert_eq!(file.play.flight, 2.);
    owner.speed[1] = 0.;
    for _ in 0..100 {
        file.travel(&mut pet, &owner, 0.01);
    }
    assert!(pet.pos[1] < 490., "{:?}", pet.pos);
    for _ in 0..200 {
        file.travel(&mut pet, &owner, 0.01);
    }
    assert_eq!(pet.pos, [1019., 500.]);
}

#[test]
fn a_file_mirrors_its_movements_by_the_owner_or_the_pet() {
    let (mut pet, mut owner) = scene();
    owner.scene.owner_left = true;
    let at = |file: &File, pet: &Pet| {
        let layer = file.play.layers(&file.input(pet, &owner), pet.pos, 0.).0[0];
        (layer.at[0], layer.left)
    };
    let plain = file(RUN, "");
    assert_eq!(at(&plain, &pet), (896., false));
    let own = file(RUN, r#"<Set name="PetUpdatesFacing">true</Set>"#);
    assert_eq!(at(&own, &pet), (904., false));
    pet.steps[0].left = true;
    assert_eq!(at(&own, &pet), (896., true));
}

#[test]
fn a_copy_of_the_owner_stands_beside_the_pet() {
    let rules = r#"<ContextUpdate type="SetTint"><Set name="tint">0,0,0,128</Set>
        <Set name="forceTint">true</Set></ContextUpdate><RenderClone offset="-32,0"/>"#;
    let (pet, owner) = scene();
    let file = drawing(rules, "", "");
    let mut input = file.input(&pet, &owner);
    let copies = |input: &Input| file.play.layers(input, [500., 300.], 0.).1;
    input.pet_left = false;
    assert_eq!(copies(&input), [Copied::Beside { feet: [468., 300.], colour: [0, 0, 0, 128] }]);
    input.pet_left = true;
    assert_eq!(copies(&input), [Copied::Beside { feet: [532., 300.], colour: [0, 0, 0, 128] }]);
}

#[test]
fn every_installed_pet_file_is_read_and_draws() {
    let Some(root) = std::env::var_os("LOCALAPPDATA").map(|v| std::path::PathBuf::from(v).join("Growtopia")) else {
        return;
    };
    let Ok(items) = std::fs::read(root.join("cache/items.dat")) else { return };
    let db = ItemDatabase::parse_offline(&items).unwrap();
    for item in db.records.iter().filter(|i| is_pet(i) && !i.item_renderer.is_empty()) {
        let name = String::from_utf8_lossy(&item.item_renderer);
        if crate::storage::game_files(&format!("GameData/ItemRenderers/{name}")).next().is_none() {
            continue;
        }
        let read = item_renderer::installed(&item.item_renderer);
        let read = read.unwrap_or_else(|| panic!("{} {name} is not read", item.id));
        assert!(!OWN_RENDERER.contains(&(item.id as u16)));
        assert!(!read.missing.contains(&"parts of the wearer's picture"));
        let Some(mut file) = File::of(item) else { continue };
        let (mut pet, owner) = scene();
        for _ in 0..200 {
            file.travel(&mut pet, &owner, 0.017);
            file.step(&mut pet, &owner, 0.017, &mut Vec::new());
        }
        assert!(pet.pos.iter().all(|v| v.is_finite()), "{name}");
    }
}
