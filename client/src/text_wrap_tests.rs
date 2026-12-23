use super::*;
use crate::assets::{Glyph, TextureData};

/// Every printable character is 10 wide.
pub(crate) fn font() -> BitmapFont {
    BitmapFont {
        line_height: 20,
        first_char: 32,
        glyphs: vec![Glyph { x: 0, y: 0, width: 10, height: 20, offset_x: 0, offset_y: 0, advance: 10 }; 95],
        texture: TextureData { key: Default::default(), width: 1, height: 1, original_width: 1, original_height: 1, rgba: vec![255; 4] },
        kerning: Default::default(),
        colors: [('w', [255; 4]), ('7', [150, 150, 150, 255])].into_iter().collect(),
    }
}

#[test]
fn rows_break_at_the_last_space_and_drop_it() {
    let f = font();
    assert_eq!(rows(&f, "hello big world", 1., 100.), ["hello big", "world"]);
    assert_eq!(rows(&f, "short", 1., 100.), ["short"]);
    assert_eq!(rows(&f, "a\nb\n", 1., 100.), ["a", "b"]);
    assert_eq!(rows(&f, "", 1., 100.), [""]);
    // The scale counts.
    assert_eq!(rows(&f, "hello big world", 0.5, 100.).len(), 1);
}

#[test]
fn a_word_wider_than_the_row_is_cut() {
    let f = font();
    assert_eq!(rows(&f, "abcdefghijkl", 1., 50.), ["abcde", "fghij", "kl"]);
    // Narrower than one letter still ends.
    assert_eq!(rows(&f, "abc", 1., 5.), ["a", "b", "c"]);
    assert_eq!(rows(&f, "`wab", 1., 5.), ["`wa", "`wb"]);
}

#[test]
fn colours_have_no_width_and_go_on_in_the_next_row() {
    let f = font();
    assert_eq!(rows(&f, "`whello `7big world`` end``", 1., 100.), ["`whello `7big", "`w`7world`` end``"]);
    // Cutting a long word keeps a colour code whole.
    assert_eq!(rows(&f, "abcde`wfgh``", 1., 50.), ["abcde", "`wfgh``"]);
}

#[test]
#[ignore = "requires supplied game files"]
fn picture_of_wrapped_console() {
    let root = std::path::Path::new("../gameFiles/Growtopia v2-994");
    let res = Resources::load(root).unwrap();
    let log: Vec<String> = [
        "Where would you like to go? (`w12`` online)",
        "`6<`wTester`6>`` `$This is a very long chat message that used to run out of the right side of the window and get cut off, but now it goes on in the next row like it does in the original game.``",
        "Short one after it.",
    ]
    .map(String::from)
    .into();
    let mut console = ConsoleRows::default();
    for size in [[1024, 768], [1920, 1080]] {
        console.resize(&res, &log, size);
        assert!(console.rows.len() > 3);
        let (font, scale) = res.font(36. * size[1] as f32 / 1152.);
        for row in &console.rows {
            assert!(font.text_width(row, scale) <= 1352. * size[0] as f32 / 1536., "{row}");
        }
    }
    assert_eq!(console.added(&res, &log), 1);
}
