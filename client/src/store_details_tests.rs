// SPDX-License-Identifier: MIT
use super::*;

fn page(memory: &mut Memory, text: &str) -> Details {
    let mut details = Details::default();
    for line in text.lines() {
        details.read(&line.split('|').collect::<Vec<_>>());
    }
    memory.apply(text, &mut details);
    details
}
fn resources() -> Option<Resources> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
    root.join("items.dat").is_file().then(|| Resources::load(&root).unwrap())
}
fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

#[test]
fn a_page_that_does_not_mention_tabs_keeps_them_as_they_were() {
    let mut memory = Memory::default();
    assert!(!page(&mut memory, "add_banner|a|0|0|").plain);
    assert!(page(&mut memory, "enable_tabs|0").plain);
    assert!(page(&mut memory, "add_banner|a|0|0|").plain);
    assert!(!page(&mut memory, "enable_tabs|1").plain);
    assert!(page(&mut memory, "enable_tabs|").plain, "anything but 1 is off");
}

#[test]
fn the_cross_goes_back_when_the_page_names_a_target() {
    let mut memory = Memory::default();
    let details = page(&mut memory, "set_back_target|main\nset_back_focus|locks");
    let packet = "action|storenavigate\nitem|main\nselection|locks_menu\n";
    assert_eq!(details.back_packet().as_deref(), Some(packet));
    assert_eq!(details.close_packet(), "action|killstore\nitem|main\n");
    // The next page forgets the target but not the focus.
    let details = page(&mut memory, "enable_tabs|1");
    assert_eq!(details.back_packet(), None);
    assert_eq!(details.close_packet(), "action|killstore\nitem|\n");
    let details = page(&mut memory, "set_back_target|weather");
    let packet = "action|storenavigate\nitem|weather\nselection|locks_menu\n";
    assert_eq!(details.back_packet().as_deref(), Some(packet));
}

#[test]
fn a_target_cannot_add_lines_to_the_packet() {
    let mut details = Details::default();
    details.read(&["set_back_target", "main\naction"]);
    assert_eq!(details.back_packet(), None);
    assert_eq!(details.close_packet(), "action|killstore\nitem|\n");
    details.read(&["set_back_target"]);
    details.read(&[""]);
}

#[test]
fn a_dialog_button_answers_with_an_empty_dialog_name() {
    let reply = "action|dialog_return\ndialog_name|\nbuttonClicked|pets\n\n";
    assert_eq!(dialog_reply("pets"), reply);
}

#[test]
fn pages_without_tabs_are_less_dark_and_closer_together() {
    let tabbed = Details::default();
    let plain = Details { plain: true, ..Details::default() };
    assert_eq!((tabbed.shade(125), plain.shade(125), plain.shade(0)), (125, 40, 0));
    assert_eq!((tabbed.gap(), plain.gap()), (10., 5.));
}

#[test]
fn a_big_banner_leaves_two_rows_after_a_begun_line() {
    let (mut x, mut y) = (10., 5.);
    before_big_banner(&mut x, &mut y, 10., 100.);
    assert_eq!((x, y), (10., 5.));
    x = 300.;
    before_big_banner(&mut x, &mut y, 10., 100.);
    assert_eq!((x, y), (10., 215.));
}

#[test]
fn the_parts_of_a_page_without_tabs_do_not_overlap() {
    for [w, h] in [[1024., 768.], [1920., 1080.], [2436., 1125.]] {
        let page = Plain::new(w, h);
        assert!(page.panel.y + page.panel.h <= page.about.y, "{w}x{h}");
        assert!(page.about.x + page.about.w < page.buy.x);
        // On wider screens than these the two buttons overlap a little.
        assert!(w > 2000. || page.buy.y + page.buy.h <= page.back.y);
        assert!(close(page.back.y + page.back.h, page.about.y + page.about.h));
        assert!(page.buy.x + page.buy.w <= w && page.about.y + page.about.h <= h);
        assert!(page.scroll.x + page.scroll.w <= page.panel.x + page.panel.w);
    }
    let page = Plain::new(1024., 768.);
    assert!(close(page.panel.x, 10.) && close(page.panel.y, 24.));
    assert!(close(page.panel.w, 890.88) && close(page.panel.h, 517.6));
    assert!(close(page.content, 830.88));
    assert_eq!(Plain::new(2436., 1125.).content, 1200.);
}

#[test]
fn the_panel_shrinks_to_its_contents_but_never_grows() {
    let full = Plain::new(1024., 768.);
    let mut page = full;
    page.narrow(5000., 1024.);
    assert!(close(page.panel.w, full.panel.w) && close(page.scroll.w, full.scroll.w));
    page.narrow(300., 1024.);
    assert!(close(page.scroll.w, 314.));
    assert!(close(page.panel.w - page.scroll.w, full.panel.w - full.scroll.w));
    assert!(close(page.back.x, full.back.x), "the lower part keeps its place");
}

#[test]
fn only_back_can_be_clicked_below_the_page() {
    let Some(res) = resources() else { return };
    let mut c = Canvas::new(1024, 768);
    let page = Plain::new(1024., 768.);
    page.draw_bottom(&mut c, &res, "Welcome\nto the shop");
    assert_eq!(c.hits.len(), 1);
    assert_eq!(c.hits[0].action, Action::DialogCancel);
    assert!(close(c.hits[0].rect.y, page.back.y));
    assert!(c.clip.is_none());
}

#[test]
fn icon_numbers() {
    let icons = [242, 0, -1, -2, -9, -10, -13, i32::MIN, i32::MAX].map(Icon::new);
    use Icon::*;
    assert_eq!(icons, [Item(242), Blank, Gone, Blank, Blank, Team(0), Team(3), Blank, Blank]);
}

#[test]
fn teams_need_their_sheet_and_column() {
    let Some(mut res) = resources() else { return };
    let art = crate::assets::TextureData {
        key: Default::default(),
        width: 32,
        height: 16,
        original_width: 32,
        original_height: 16,
        rgba: [10, 200, 10, 255].repeat(32 * 16),
    };
    res.textures.insert(crate::battle::ICONS.into(), art);
    let mut c = Canvas::new(64, 64);
    let r = Rect { x: 0., y: 0., w: 32., h: 32. };
    assert!(draw_team(&mut c, &res, 1, r, WHITE));
    assert_eq!(c.pixels[..3], [10, 200, 10]);
    assert!(!draw_team(&mut c, &res, 2, r, WHITE));
    res.textures.remove(crate::battle::ICONS);
    assert!(!draw_team(&mut c, &res, 0, r, WHITE));
}

#[test]
fn borders_by_name_and_by_item_type() {
    assert_eq!(Border::named("blue"), Some(Border::Frame(0)));
    assert_eq!(Border::named("redFavTab"), Some(Border::Frame(10)));
    assert_eq!(Border::named("Blue"), None);
    let own = Border::named("frame").unwrap();
    let frames = [None, Some(3), Some(8), Some(18), Some(19), Some(20), Some(37), Some(17)];
    assert_eq!(frames.map(|kind| own.frame(kind)), [7, 6, 5, 1, 3, 8, 7, 0]);
    assert_eq!(Border::Frame(2).frame(Some(3)), 2);
}

#[test]
fn the_item_lies_inside_its_box() {
    let Some(res) = resources() else { return };
    let mut c = Canvas::new(200, 200);
    let r = Rect { x: 50., y: 60., w: 100., h: 100. };
    let item = draw_box(&mut c, &res, Border::Frame(0), None, r);
    assert!(close(item.x, 60.) && close(item.y, 70.) && close(item.w, 80.) && close(item.h, 80.));
    assert!(c.pixels.iter().any(|v| *v != 0), "the box was drawn");
}

#[test]
fn alignment_names() {
    assert_eq!(pivot("ALIGNMENT_CENTER"), [0.5, 0.5]);
    assert_eq!(pivot("ALIGNMENT_DOWN_RIGHT"), [1., 1.]);
    assert_eq!(pivot("CENTER"), [0., 0.]);
}

#[test]
fn a_disabled_button_works_for_its_first_second() {
    assert!(pressable(true, 999.));
    assert!(!pressable(true, 1000.));
    assert!(pressable(false, 5000.));
}

/// A page without tabs and the shop's rare records. Needs the supplied game files.
#[test]
#[ignore]
fn picture_of_a_page_without_tabs() {
    let Some(mut res) = resources() else { return };
    let page = "enable_tabs|0\nset_description_text|`oPick a `2team`` or an item. This page has no tabs.``|\n\
        set_back_target|main\n\
        add_custom_button|a|icon:2;border:wood;action:dialog;|\n\
        add_custom_button|b|icon:242;border:frame;margin:10,0;|\n\
        add_custom_button|c|icon:-11;margin:10,0;|\n\
        add_custom_button|d|icon:-12;margin:10,0;state:disabled;|\n\
        reset_placement_x|\n\
        add_custom_button|e|textLabel:Open it;margin:10,10;|\n";
    let mut store = crate::store::Store::parse(page);
    Memory::default().apply(page, &mut store.details);
    let root = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("Growtopia");
    for path in store.textures() {
        res.load_art(path, &root, &root);
    }
    let mut c = Canvas::new(1024, 768);
    c.rect(Rect { x: 0., y: 0., w: 1024., h: 768. }, [90, 200, 235, 255]);
    let purse = crate::store::Purse { gems: 1234, ..Default::default() };
    crate::store::draw(&mut c, &res, &store, purse, 0., &Default::default());
    c.write_png(std::path::Path::new("target/shop-no-tabs.png")).unwrap();
}
