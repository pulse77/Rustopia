use super::*;

fn table() -> Emoticons {
    let mut all = Emoticons::default();
    all.set("(wl)|\u{101}|0&(tongue)|\u{108}|1&(a),(b)|\u{102}|0");
    all
}

#[test]
fn codes_stay_text_until_the_server_sends_the_table() {
    assert_eq!(Emoticons::default().convert("selling (wl)"), "selling (wl)");
    assert_eq!(table().convert("selling (wl)"), "selling \u{101}");
}

#[test]
fn every_known_code_is_replaced_and_others_stay() {
    let all = table();
    assert_eq!(all.convert("(wl)(wl) `2(tongue)`` (WL) (what)"), "\u{101}\u{101} `2\u{108}`` (WL) (what)");
    assert_eq!(all.convert("(a)(b)"), "\u{102}\u{102}");
}

#[test]
fn an_input_field_shows_the_pictures_its_player_may_use() {
    assert_eq!(table().typed("(wl) (tongue)"), "(wl) \u{108}");
}

#[test]
fn broken_entries_are_skipped_and_a_new_table_replaces_the_old() {
    let mut all = table();
    all.set("&(x)&(y)||1&|\u{103}|1&(ok)|\u{104}|1&(z)|\u{105}");
    assert_eq!(all.convert("(x)(y)(ok)(z)(wl)"), "(x)(y)\u{104}(z)(wl)");
}

#[test]
fn the_games_fonts_have_the_pictures() {
    let Some(root) = std::env::var_os("LOCALAPPDATA").map(|p| std::path::PathBuf::from(p).join("Growtopia")) else {
        return;
    };
    let path = root.join("interface/font_century_gothic.rtfont");
    if !path.exists() {
        return;
    }
    let font = crate::assets::load_font(path).unwrap();
    // Live codes (smile), (wl), (tongue) and (pizza).
    for c in ['\u{100}', '\u{101}', '\u{108}', '\u{129}'] {
        let glyph = font.glyphs.get(c as usize - usize::from(font.first_char));
        assert!(glyph.is_some_and(|g| g.width > 0), "{c:?}");
    }
}
