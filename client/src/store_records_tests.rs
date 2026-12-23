use super::*;
use crate::assets::TextureData;

const SCREEN: [f32; 2] = [1024., 768.];
const PAGE: [f32; 2] = [800., 500.];

/// Reads a page the way the shop does and returns the number of ordinary entries.
fn read(page: &str) -> (Records, usize) {
    let mut records = Records::default();
    let mut entries = 0;
    for line in page.lines() {
        let f: Vec<&str> = line.split('|').collect();
        records.read(&f, entries);
        entries += usize::from(matches!(f[0], "add_button" | "add_image_button" | "add_banner"));
    }
    (records, entries)
}
fn resources() -> Option<Resources> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
    if !root.join("items.dat").is_file() {
        return None;
    }
    let mut res = Resources::load(&root).unwrap();
    // Two frames below each other: red, then green. Stored from the bottom row up.
    let mut rgba = [10, 200, 10, 255].repeat(100 * 20);
    rgba.extend([200, 10, 10, 255].repeat(100 * 20));
    let (width, height) = (100, 40);
    let bar = TextureData { key: Default::default(), width, height, original_width: width, original_height: height, rgba };
    res.textures.insert("bar.rttex".into(), bar);
    Some(res)
}
fn close(a: Rect, [x, y, w, h]: [f32; 4]) -> bool {
    [a.x - x, a.y - y, a.w - w, a.h - h].iter().all(|d| d.abs() < 0.01)
}
/// Where the page's first entry was put.
const ENTRY: Rect = Rect { x: 10., y: 5., w: 400., h: 100. };
const IMAGE: &str = "add_image_button|image_button|banner.rttex|bannerlayout|||\n";

fn placed(res: &Resources, record: &str) -> (Vec<Rect>, [f32; 2]) {
    let (records, entries) = read(&format!("{IMAGE}{record}"));
    let mut layout = records.layout(res, PAGE, SCREEN);
    let (mut x, mut y) = (10., 5.);
    layout.advance(&[], &mut x, &mut y);
    assert!(layout.items.is_empty(), "the record comes after the entry");
    y = 115.;
    layout.advance(&vec![ENTRY; entries], &mut x, &mut y);
    (layout.items.iter().map(|item| item.rect).collect(), [x, y])
}

#[test]
fn parameters_keep_the_first_value() {
    let p = Params::parse("width:0.19;image_size:400,260;width:3;broken;url:a:b;color:1,2,3,400");
    assert_eq!(p.get("width"), Some("0.19"));
    assert_eq!(p.pair("image_size", [0., 0.]), [400., 260.]);
    assert_eq!(p.get("broken"), None);
    assert_eq!(p.get("url"), Some("a"));
    assert_eq!(p.color(), [1, 2, 3, 255]);
    assert_eq!(Params::parse("color:1,2,3").color(), WHITE);
    assert_eq!(p.packed("missing", 0xccb8_87ff), [135, 184, 204, 255]);
    assert_eq!([float("-1.5x"), float("abc"), float("99999999999")], [-1.5, 0., 1e6]);
}

#[test]
fn short_records_are_ignored() {
    let (records, _) = read(
        "add_textured_progress_bar|a|0|0|t|1|2||||0|1\nadd_textured_progress_bar_with_icon|a\n\
         add_custom_button\nadd_label|x\nadd_entity_animation|type:pos2d;\nadd_entity_animation\n\
         something_new|1|2\n",
    );
    assert!(records.list.is_empty());
    let (records, _) = read(&"add_custom_button|x\n".repeat(2000));
    assert_eq!(records.list.len(), MAX_RECORDS);
}

#[test]
fn bars_follow_their_picture() {
    let Some(res) = resources() else { return };
    let bar = |tail: &str| {
        let (rects, cursor) =
            placed(&res, &format!("add_textured_progress_bar|bar.rttex|0|0|1/2|1|2|{tail}\n"));
        assert_eq!(cursor, [10., 115.], "a bar takes no room");
        rects
    };
    // 0.225 and 0.5 of the picture from the cursor, 0.54 of its width, shape of the frame.
    assert!(close(bar("|||0|100|20")[0], [100., 65., 216., 43.2]));
    assert!(close(bar("fixed|300|9|7|100|20|0")[0], [107., 65., 300., 60.]));
    assert!(close(bar("relative|0.5||0.1|100|20|0")[0], [180., 65., 108., 21.6]));
    assert!(close(bar("customSizeAndPos|0.25,0|0.5,-1|9|100|20|0")[0], [210., 15., 100., 20.]));
    assert!(bar("|||0|100|20|0|name|nobody").is_empty(), "no such picture");
    assert!(close(bar("|||0|0|0")[0], [100., 65., 216., 0.]), "a frame without a size");
}

#[test]
fn a_bar_is_filled_by_squeezing_the_next_frame() {
    let Some(res) = resources() else { return };
    for (value, max, filled) in [("1", "2", 100.), ("5", "2", 200.), ("1", "0", 0.)] {
        let (records, _) = read(&format!(
            "{IMAGE}add_textured_progress_bar|bar.rttex|0|0||{value}|{max}|fixed|200|0|0|100|20|0\n"
        ));
        let mut layout = records.layout(&res, PAGE, SCREEN);
        layout.advance(&[ENTRY], &mut 10., &mut 115.);
        let r = layout.items[0].rect;
        let mut c = Canvas::new(1024, 768);
        c.fill([0, 0, 0, 255]);
        let clip = Rect { x: 0., y: 0., w: 1024., h: 768. };
        layout.draw(&mut c, [0., 0.], clip, Action::StoreItem);
        let green = |x: f32| {
            let at = ((r.y + r.h * 0.5) as usize * 1024 + (r.x + x) as usize) * 4;
            c.pixels[at + 1] > c.pixels[at]
        };
        for x in [10., 90., 110., 190.] {
            assert_eq!(green(x), x < filled, "{value}/{max} at {x}");
        }
        assert!(c.hits.is_empty());
    }
}

#[test]
fn custom_buttons_flow_and_wrap() {
    let Some(res) = resources() else { return };
    let button = "add_custom_button|a|image:x.rttex;image_size:400,200;width:0.4;|\n";
    let (rects, cursor) = placed(&res, &button.repeat(2));
    assert!(close(rects[0], [10., 115., 320., 160.]));
    assert!(close(rects[1], [330., 115., 320., 160.]));
    assert_eq!(cursor, [5., 275.], "a third one would not fit");
    let (rects, cursor) = placed(
        &res,
        "add_custom_button|a|image:x;image_size:100,50;display:block;|\n\
         add_custom_button|b|image:x;image_size:100,50;display:inline_free;margin:10,20|\n",
    );
    assert!(close(rects[0], [10., 115., 100., 50.]));
    assert!(close(rects[1], [15., 185., 100., 50.]));
    assert_eq!(cursor, [105., 165.]);
    let (_, cursor) = placed(&res, "add_custom_button|a|image:x|\nreset_placement_x|\n");
    assert_eq!(cursor, [10., 115.]);
}

#[test]
fn custom_buttons_can_sit_on_a_picture() {
    let Some(res) = resources() else { return };
    let at = |params: &str| {
        placed(&res, &format!("add_custom_button|a|image:x;image_size:100,50;{params}|\n")).0[0]
    };
    let on = "anchor:_button_image_button";
    assert!(close(at(&format!("{on};left:0.5;top:0.1")), [210., 15., 100., 50.]));
    assert!(close(at(&format!("{on};left:0;top:0;preset:listitem")), [10., 30., 100., 50.]));
    assert!(close(at(&format!("{on};left:1;top:0;preset:listitem")), [310., 30., 100., 50.]));
    assert!(close(at("left:0.5"), [400., 0., 100., 50.]), "on the page itself");
    assert!(close(at("anchor:nobody;left:0.5"), [10., 115., 100., 50.]));
    assert!(close(at("width:1;max_width:300"), [10., 115., 300., 150.]));
    assert!(close(at("margin_rself:-0.5,1"), [-40., 165., 100., 50.]));
}

#[test]
fn custom_buttons_click() {
    let (records, _) = read(
        "add_custom_button|pets|image:x|\n\
         add_custom_button|a|action:store;url:main/super_stingers|\n\
         add_custom_button|b|action:store;url:main|\n\
         add_custom_button|c|state:disabled|\n\
         add_custom_button|d|action:other|\nadd_label|x|target:a|\n",
    );
    assert_eq!(records.click(0), Click::Dialog("pets".into()));
    let page = "action|storenavigate\nitem|main\nselection|super_stingers\n";
    assert_eq!(records.click(1), Click::Page(page.into()));
    assert_eq!(records.click(2), Click::Page("action|storenavigate\nitem|main\n".into()));
    assert_eq!(records.click(3), Click::Dialog("c".into()), "the page stops it later");
    for index in 4..8 {
        assert_eq!(records.click(index), Click::None, "{index}");
    }
    assert!(Records::dialog_packet("a|b").is_none());
    assert!(Records::dialog_packet("pets").unwrap().contains("buttonClicked|pets\n"));
}

#[test]
fn only_the_visible_part_of_a_button_is_clicked() {
    let Some(res) = resources() else { return };
    let (records, _) = read(
        "add_custom_button|a|image:x;image_size:100,50|\n\
         add_custom_button|b|image:x;image_size:100,50;state:disabled|\n\
         add_custom_button|c|icon:242|\n",
    );
    assert_eq!(records.item_ids(), [242]);
    let mut layout = records.layout(&res, PAGE, SCREEN);
    layout.advance(&[], &mut 10., &mut 5.);
    let mut c = Canvas::new(1024, 768);
    let clip = Rect { x: 100., y: 100., w: 800., h: 500. };
    layout.animate(&mut [], 1000.);
    let icons = layout.draw(&mut c, [100., 75.], clip, Action::StoreItem);
    assert_eq!(icons.iter().map(|i| i.id).collect::<Vec<_>>(), [242]);
    assert_eq!(c.hits.len(), 2);
    assert_eq!(c.hits[0].action, Action::StoreItem(0));
    assert!(close(c.hits[0].rect, [110., 100., 100., 30.]));
}

#[test]
fn labels_need_a_target() {
    let Some(res) = resources() else { return };
    let label = |params: &str| placed(&res, &format!("add_label|Hello|{params}|\n")).0;
    assert!(label("left:0.5").is_empty());
    assert!(label("target:nobody").is_empty());
    let corner = label("target:_button_image_button;left:0.5;top:0.5")[0];
    assert!(corner.x == 210. && corner.y == 55. && corner.w > 0.);
    assert!((corner.h - 768. / 27.).abs() < 0.01, "small is 27 lines to a screen");
    let middle = label(
        "target:_button_image_button;left:0.5;top:0.5;size:large;alignment:ALIGNMENT_CENTER",
    )[0];
    assert!((middle.x + middle.w * 0.5 - 210.).abs() < 0.01);
    assert!((middle.h - 768. / 13.).abs() < 0.01);
}

#[test]
fn animations_move_and_come_back() {
    let animation = |params: &str| Animation::new(&Params::parse(params)).unwrap();
    let once = animation("target:a;add:100,0;startDelay:500");
    let x = |a: &Animation, ms: f32| a.value([10., 20.], ms)[0].round();
    assert_eq!([0., 500., 1000., 1499., 1501.].map(|ms| x(&once, ms)), [10., 10., 60., 110., 10.]);
    let bounce = animation("target:a;multiply:3,1;finishType:ON_FINISH_BOUNCE;duration:200");
    assert_eq!([50., 150., 250., 350., 450.].map(|ms| x(&bounce, ms)), [15., 25., 25., 15., 15.]);
    let repeat = animation("target:a;add:20,0;finishType:ON_FINISH_REPEAT;duration:200");
    assert_eq!([100., 300.].map(|ms| x(&repeat, ms)), [20., 20.]);
    assert_eq!(x(&animation("target:a;add:20,0;duration:0"), 50.), 10.);
}

#[test]
fn animations_reach_entries_and_buttons() {
    let Some(res) = resources() else { return };
    let (records, _) = read(
        "add_button|lock|Lock|sheet.rttex||0|0|50|\n\
         add_custom_button|a|image:x;image_size:100,50|\n\
         add_entity_animation|target:lock;add:500,0|\n\
         add_entity_animation|target:lock;type:scale2d;multiply:2,2|\n\
         add_entity_animation|target:a;type:size2d;add:0,50|\n\
         add_entity_animation|target:nobody|\n",
    );
    let mut layout = records.layout(&res, PAGE, SCREEN);
    let mut entries = [Rect { x: 10., y: 5., w: 128., h: 80. }];
    layout.advance(&entries, &mut 148., &mut 5.);
    layout.animate(&mut entries, 500.);
    assert!(close(entries[0], [10., 5., 192., 120.]), "the later record replaced the first");
    assert!(close(layout.items[0].rect, [148., 5., 100., 75.]));
    assert!(records.moving(900.) && !records.moving(1200.));
}
