use super::*;

fn font() -> BitmapFont {
    let mut colors = std::collections::HashMap::new();
    colors.insert('w', [255; 4]);
    colors.insert('7', [150, 150, 150, 255]);
    BitmapFont {
        line_height: 20,
        first_char: 32,
        glyphs: vec![
            assets::Glyph { x: 0, y: 0, width: 10, height: 20, offset_x: 0, offset_y: 0, advance: 10 };
            95
        ],
        texture: TextureData { key: Default::default(), width: 1, height: 1, original_width: 1, original_height: 1, rgba: vec![255; 4] },
        kerning: Default::default(),
        colors,
    }
}
fn bubble(items: &[&str], chat: bool) -> Bubble {
    Bubble { items: items.iter().map(|s| s.to_string()).collect(), chat, style: 0, alpha: 1. }
}

#[test]
fn every_second_message_is_grey() {
    let rows = bubble_rows(&font(), &bubble(&["one", "two", "three"], false), 1., 400.);
    assert_eq!(rows, ["`wone``", "`7two``", "`wthree``"]);
}

#[test]
fn chat_keeps_four_rows() {
    let f = font();
    // The oldest message goes while there is more than one.
    let rows = bubble_rows(&f, &bubble(&["aaaa bbbb", "cc", "dddd eeee ffff"], true), 1., 40.);
    assert_eq!(rows, ["`wcc``", "`7dddd", "`7eeee", "`7ffff``"]);
    // One long message ends in dots.
    let rows = bubble_rows(&f, &bubble(&["aaaa bbbb cccc dddd eeee"], true), 1., 40.);
    assert_eq!(rows, ["`waaaa", "`wbbbb", "`wcccc", "`wd..."]);
    // Other texts, such as signs, keep all their rows.
    assert_eq!(bubble_rows(&f, &bubble(&["aaaa bbbb cccc dddd eeee"], false), 1., 40.).len(), 5);
}

#[test]
fn the_box_is_centred_and_stays_on_the_screen() {
    let screen = [1024., 768.];
    let b = bubble_box([500., 400.], [100., 20.], screen, 0);
    assert_eq!(b, [449., 320., 551., 342.]);
    assert_eq!(bubble_box([20., 400.], [100., 20.], screen, 0)[0], 0.);
    assert_eq!(bubble_box([1010., 400.], [100., 20.], screen, 0)[2], 1024.);
    // Never by more than its own height.
    assert_eq!(bubble_box([500., 70.], [100., 20.], screen, 0)[1], 0.);
    assert_eq!(bubble_box([500., 30.], [100., 20.], screen, 0)[1], -28.);
    // Somebody far to the left takes the bubble along, unless it is important.
    assert!(bubble_box([-400., 400.], [100., 20.], screen, 0)[2] < 0.);
    assert_eq!(bubble_box([-400., 400.], [100., 20.], screen, 1)[0], 0.);
}

#[test]
fn small_screens_use_smaller_text() {
    assert_eq!(bubble_scale(&font(), [1024., 768.]), 1.);
    assert!((bubble_scale(&font(), [400., 206.]) - 0.5).abs() < 0.001);
}

#[test]
#[ignore = "requires supplied game files"]
fn picture_of_talk_bubbles() {
    let res = Resources::load(Path::new("../gameFiles/Growtopia v2-994")).unwrap();
    let mut canvas = Canvas::new(1024, 768);
    canvas.rect(Rect { x: 0., y: 0., w: 1024., h: 768. }, [96, 192, 224, 255]);
    let long = "This is a long message that somebody typed into the chat to see how the bubble wraps it";
    canvas.talk_bubble(&res, [250., 250.], &bubble(&["Hello bubble!"], true), 1.);
    canvas.talk_bubble(&res, [250., 420.], &bubble(&[long], true), 1.);
    canvas.talk_bubble(&res, [250., 640.], &bubble(&[&[long; 4].join(" ")], true), 1.);
    canvas.talk_bubble(&res, [760., 250.], &bubble(&["hi", "a longer second line", "ok"], true), 1.);
    canvas.talk_bubble(&res, [760., 420.], &bubble(&["half see-through box"], true), 0.4);
    canvas.talk_bubble(&res, [1015., 640.], &Bubble { style: 2, ..bubble(&["at the edge"], false) }, 1.);
    canvas.write_png(Path::new("target/talk-bubble.png")).unwrap();
}
