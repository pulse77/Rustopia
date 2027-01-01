use super::*;
use crate::assets::BitmapFont;

fn texture(side: u32) -> TextureData {
    TextureData {
        key: Default::default(),
        width: side,
        height: side,
        original_width: side,
        original_height: side,
        rgba: vec![255; (side * side * 4) as usize],
    }
}

fn font() -> BitmapFont {
    BitmapFont {
        line_height: 20,
        first_char: 32,
        glyphs: Vec::new(),
        texture: texture(1),
        kerning: HashMap::new(),
        colors: HashMap::new(),
    }
}

fn items() -> ItemDatabase {
    let mut db = crate::hazards::tests::database(5667);
    db.records[7].texture = b"a.rttex".to_vec();
    db.records[7].texture_x = 2;
    db.records[7].texture_y = 1;
    db
}

const NAME: Name = Name { x: 200., y: 100., width: 60., height: 10., scale: 0.5 };
const BADGES: CountryBadges = CountryBadges {
    max_level: false,
    show_guild: false,
    master: false,
    doctor: false,
    donor: false,
    content_creator: false,
    tiktok_creator: false,
    euphoria_title: false,
};

#[test]
fn the_usual_spawn_text_has_no_picture_and_keeps_the_usual_wrench() {
    // The shape a live 5.59 server sends for a player without a title.
    let text = br#"{"PlayerWorldID":3,"WrenchCustomization":{"WrenchForegroundCanRotate":false,"WrenchForegroundID":-1,"WrenchIconID":-1}}"#;
    let (db, empty) = (items(), Textures::new());
    let mut icons = TitleIcons::default();
    icons.set(3, text, 0xe0, Some(&db));
    assert_eq!(icons.titles[&3], Title::default());
    let mut c = Canvas::new(8, 8);
    let art = [&empty, &empty];
    assert_eq!(icons.draw(&mut c, art, &db, &font(), 3, NAME, BADGES, Duration::ZERO), [0.; 2]);
    let rect = Rect { x: 0., y: 0., w: 8., h: 8. };
    assert!(!icons.draw_wrench(&mut c, art, &db, 3, rect, 190, None));
}

#[test]
fn json_names_its_own_slot_and_an_empty_text_removes_the_title() {
    let mut icons = TitleIcons::default();
    icons.set(1, br#"{"PlayerWorldID":9,"TitleTexture":"game/t.rttex","TitleTextureCoordinates":"3,2"}"#, 0xce, None);
    let picture = Picture::File { name: "game/t.rttex".into(), cell: [3, 2] };
    assert_eq!(icons.titles[&9].picture, Some(picture));
    assert_eq!(icons.files(), ["game/t.rttex"]);
    for bad in [&b"{"[..], b"{}", br#"{"PlayerWorldID":256}"#, b"game/t.rttex|1|1"] {
        icons.set(9, bad, 0xce, None);
        assert_eq!(icons.titles.len(), 1);
    }
    icons.set(9, b"", 0xce, None);
    assert!(icons.titles.is_empty());
    icons.set(256, b"game/t.rttex|1|2", 0xcd, None);
    assert!(icons.titles.is_empty());
    icons.set(4, b"t.rttex|1|2", 0xcd, None);
    let picture = Picture::File { name: "game/t.rttex".into(), cell: [1, 2] };
    assert_eq!(icons.titles[&4].picture, Some(picture));
}

#[test]
fn an_items_picture_is_drawn_on_the_sides_the_server_asks_for() {
    let db = items();
    let art = Textures::from([("game/a.rttex".to_owned(), texture(128))]);
    let picture = find([&art, &art], &db, &Picture::Item(7)).unwrap().1;
    assert_eq!([picture.x, picture.y, picture.w], [64., 32., 32.]);
    for (side, count, moved) in [(0, 2, 25.), (1, 1, 5.), (2, 1, 18.)] {
        let mut icons = TitleIcons::default();
        let text = format!(r#"{{"PlayerWorldID":5,"TitleIconID":7,"RenderType":{side},"RenderScale":1.0}}"#);
        icons.set(5, text.as_bytes(), 0xe0, Some(&db));
        let mut c = Canvas::new(400, 200);
        // Without the emoticon the measure is twice the name's height: 20.
        let shift = icons.draw(&mut c, [&art, &art], &db, &font(), 5, NAME, BADGES, Duration::ZERO);
        assert!((shift[0] - moved).abs() < 0.01);
        assert!(c.pixels.iter().any(|p| *p != 0));
        let list = places(&icons.titles[&5], NAME, 20., 1.);
        assert_eq!(list.len(), count);
        for (rect, mirrored) in list {
            assert_eq!(rect.x, if mirrored { 265. } else { 182. });
            assert!((rect.w - 20.8).abs() < 0.01 && (rect.y + rect.h * 0.5 - 105.).abs() < 0.01);
        }
    }
}

#[test]
fn a_legendary_title_colours_the_name_and_stops_the_swelling() {
    let db = items();
    let mut icons = TitleIcons::default();
    icons.set(5, br#"{"PlayerWorldID":5,"TitleIconID":7,"IsLegendary":true}"#, 0xe0, Some(&db));
    assert_eq!(icons.name_colour(5, Duration::ZERO), Some([128, 128, 128, 255]));
    assert_eq!(icons.name_colour(5, Duration::from_millis(5000)).unwrap()[0], 255);
    assert_eq!(icons.name_colour(6, Duration::ZERO), None);
    let quarter = Duration::from_millis(2000);
    let donor = CountryBadges { donor: true, ..BADGES };
    assert_eq!(pulse(&icons.titles[&5], donor, quarter), 1.);
    assert!((pulse(&Title::default(), donor, quarter) - 1.075).abs() < 0.001);
    let top = CountryBadges { max_level: true, ..BADGES };
    assert!((pulse(&Title::default(), top, quarter) - 1.175).abs() < 0.001);
}

#[test]
fn a_custom_wrench_replaces_the_marker() {
    let db = items();
    let art = Textures::from([("game/a.rttex".to_owned(), texture(128))]);
    let mut icons = TitleIcons::default();
    icons.set(5, br#"{"PlayerWorldID":5,"WrenchCustomization":{"WrenchIconID":7}}"#, 0xe0, Some(&db));
    let mut c = Canvas::new(8, 8);
    let rect = Rect { x: 0., y: 0., w: 8., h: 8. };
    assert!(icons.draw_wrench(&mut c, [&art, &art], &db, 5, rect, 190, None));
    assert!(c.pixels.iter().any(|p| *p != 0));
}

#[test]
fn a_super_supporters_custom_wrench_takes_the_colour_of_its_seed() {
    let mut db = items();
    while db.records.len() < 9 {
        db.records.push(db.records[7].clone());
    }
    db.records[8].seed_color = 0x0000ffff;
    let art = Textures::from([("game/a.rttex".to_owned(), texture(128))]);
    let mut icons = TitleIcons::default();
    icons.set(5, br#"{"PlayerWorldID":5,"WrenchCustomization":{"WrenchIconID":7}}"#, 0xe0, Some(&db));
    let rect = Rect { x: 0., y: 0., w: 8., h: 8. };
    let mut c = Canvas::new(8, 8);
    c.pixels.fill(0);
    assert!(icons.draw_wrench(&mut c, [&art, &art], &db, 5, rect, 255, Some((rect, [128, 255, 128, 255], 0.))));
    assert!(c.pixels.chunks(4).any(|p| p[0] != 0));
    assert!(c.pixels.chunks(4).all(|p| p[1] == 0 && p[2] == 0));
}

#[test]
fn a_title_with_its_own_texture_ignores_the_item() {
    let db = items();
    let mut icons = TitleIcons::default();
    icons.set(5, br#"{"PlayerWorldID":5,"TitleTexture":"t.rttex","TitleIconID":7,"IsLegendary":true}"#, 0xe0, Some(&db));
    assert!(matches!(icons.titles[&5].picture, Some(Picture::File { .. })) && !icons.titles[&5].legendary);
    icons.set(5, br#"{"PlayerWorldID":5,"TitleIconID":7,"BlendMode":"BLENDING_ADDITIVE"}"#, 0xe0, Some(&db));
    assert!(icons.titles[&5].additive);
}
