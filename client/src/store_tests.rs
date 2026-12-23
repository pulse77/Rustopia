use super::*;
use crate::render::Canvas;

const PAGE: &str = concat!(
    "set_description_text|Welcome\nenable_tabs|1\n",
    "add_tab_button|main_menu|Home|tabs.rttex||1|0|0|0||||-1|-1|||0|0|CustomParams:|\n",
    "add_tab_button|locks_menu|Locks|tabs.rttex||0|1|0|0||||-1|-1|||0|0|CustomParams:|\n",
    "add_banner|banner.rttex|0|1|\nmystery_record|1|\nadd_button|short|\n",
    "add_button|lock|Lock|sheet.rttex|One.<CR>Lock|4|3|2000|0|||-1|-1|/big.rttex|2|0||1||||||0|0|CustomParams:|\n",
    "add_button|token|Token item|sheet.rttex|x|1|1|-12|0||over.rttex|1|2||-1|-1||1||||||0|0|CustomParams:|\n",
    "add_button|vouch|Voucher item|sheet.rttex|x|1|1|0|0|||-1|-1||-1|-1||1||||||30|0|CustomParams:|\n",
    "add_button|cash|Gem Pile|sheet.rttex|https://example.invalid/store|1|1|0||||-1|-1||-1|-1|`2You Get``|1||||||0|0|CustomParams:|\n",
    "add_button|scrolls|Scrolls|sheet.rttex|https://example.invalid/store|2|1|0||||-1|-1||-1|-1|OPENDIALOG&showscrolls|1||||||0|0|CustomParams:|\n",
    "add_button|gone|Gone|sheet.rttex|x|1|1|50|0|||-1|-1||-1|-1||0|off.rttex|0|0|Sold out|2h|0|0|CustomParams:|\n",
    "add_image_button|pass|pass.rttex|bannerlayout|OPENDIALOG|battlepasspopup||\n",
);

fn products(store: &Store) -> Vec<&Product> {
    store
        .entries
        .iter()
        .filter_map(|e| match e {
            Entry::Product(p) => Some(&**p),
            _ => None,
        })
        .collect()
}

#[test]
fn records_keep_pictures_prices_and_popups() {
    let store = Store::parse(PAGE);
    assert_eq!(store.tabs.len(), 2);
    assert_eq!(store.tabs[0].art.cell, [1, 0]);
    assert_eq!(store.entries.len(), 8, "unknown and short records are skipped");
    let p = products(&store);
    assert_eq!(p[0].art, Art { path: "sheet.rttex".into(), cell: [4, 3] });
    assert_eq!(p[0].popup, Art { path: "big.rttex".into(), cell: [2, 0] });
    assert_eq!(p[0].description, "One.\nLock");
    assert_eq!(p[1].overlay, Art { path: "over.rttex".into(), cell: [1, 2] });
    let prices: Vec<_> = p.iter().map(|p| p.price).collect();
    assert_eq!(
        prices,
        [
            Price::Gems(2000),
            Price::Growtokens(12),
            Price::Vouchers(30),
            Price::Money,
            Price::Money,
            Price::Gems(50)
        ]
    );
    assert!(!p[5].enabled);
    assert_eq!([p[5].disabled_text.as_str(), p[5].disabled_time.as_str()], ["Sold out", "2h"]);
    assert!(store.textures().contains(&"big.rttex"));
}

#[test]
fn a_click_opens_the_popup_a_dialog_or_the_web_page() {
    let mut store = Store::parse(PAGE);
    assert_eq!(store.click(0), Click::None, "a banner");
    assert_eq!(store.click(1), Click::Shown);
    assert_eq!(store.chosen().unwrap().code, "lock");
    store.close_popup();
    assert!(!store.popup_open());
    assert_eq!(store.click(4), Click::Url("https://example.invalid/store".into()));
    assert_eq!(store.click(5), Click::Dialog("showscrolls".into()));
    assert_eq!(store.click(6), Click::None, "a disabled product");
    assert_eq!(store.click(7), Click::Dialog("battlepasspopup".into()));
    assert!(!store.popup_open());
}

#[test]
fn refusals_get_their_own_title() {
    assert_eq!(result_title("You can't afford the Lock!"), "Purchase Unsuccessful.");
    assert_eq!(result_title("You'll need 1 slots free to buy that! ..."), "Purchase Unsuccessful.");
    assert_eq!(result_title("You've purchased Lock"), "Thank you for your purchase!");
    assert_eq!([thousands(999), thousands(1_250_000), thousands(0)], ["999", "1,250,000", "0"]);
}

/// Draws a page with sheets of one flat colour, so no game files are needed beyond the
/// resources every test shares.
fn page() -> Option<(Resources, Store)> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
    if !root.join("items.dat").is_file() {
        return None;
    }
    let mut res = Resources::load(&root).unwrap();
    let mut sheet = |name: &str, w: u32, h: u32, colour: [u8; 4]| {
        res.textures.insert(
            name.into(),
            crate::assets::TextureData {
                key: Default::default(),
                width: w,
                height: h,
                original_width: w,
                original_height: h,
                rgba: colour.repeat((w * h) as usize),
            },
        );
    };
    sheet("sheet.rttex", 1280, 1280, [200, 10, 10, 255]);
    sheet("tabs.rttex", 456, 644, [10, 200, 10, 255]);
    sheet("banner.rttex", 985, 384, [10, 10, 200, 255]);
    sheet("big.rttex", 2048, 2048, [200, 200, 10, 255]);
    Some((res, Store::parse(PAGE)))
}

#[test]
fn products_fill_three_columns_and_the_popup_buys() {
    let Some((res, mut store)) = page() else { return };
    let mut c = Canvas::new(1024, 768);
    let purse = Purse { gems: 5000, ..Default::default() };
    draw(&mut c, &res, &store, purse, 0., &View::default());
    let hit = |c: &Canvas, wanted: Action| {
        c.hits.iter().find(|h| h.action == wanted).map(|h| h.rect)
    };
    let [a, b, d, next] = [1, 2, 3, 4].map(|i| hit(&c, Action::StoreItem(i)).unwrap());
    assert!(a.y == b.y && b.y == d.y && a.x < b.x && b.x < d.x);
    assert!(next.y > a.y && next.x == a.x);
    assert!((a.w / a.h - 1.6).abs() < 0.01);
    let pixel = |c: &Canvas, x: f32, y: f32| {
        let at = (y as usize * c.width as usize + x as usize) * 4;
        [c.pixels[at], c.pixels[at + 1], c.pixels[at + 2]]
    };
    assert_eq!(pixel(&c, a.x + 20., a.y + 20.), [200, 10, 10], "the product's picture");
    let tab = hit(&c, Action::StoreTab(1)).unwrap();
    assert_eq!(pixel(&c, tab.x + 10., tab.y + 10.), [10, 200, 10]);
    assert!(hit(&c, Action::StoreItem(0)).is_none(), "banners are not buttons");

    store.click(1);
    draw(&mut c, &res, &store, purse, 0., &View::default());
    assert_eq!(c.hits.len(), 2, "only Buy and the cross work under the popup");
    let buy = hit(&c, Action::StoreBuy).unwrap();
    assert!(buy.y + buy.h <= 768.);
    store.selected = None;
    store.result = Some("You can't afford it".into());
    draw(&mut c, &res, &store, purse, 0., &View::default());
    assert!(hit(&c, Action::StoreBuy).is_none());
    assert!(hit(&c, Action::StoreClosePopup).is_some());
}

/// The captured shops at three screen sizes, with the installed client's pictures.
#[test]
#[ignore = "writes screenshots; needs the installed 5.63 client"]
fn captured_shops_for_comparison() {
    let root = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("Growtopia");
    let mut res = Resources::load(&root).unwrap();
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/validation");
    std::fs::create_dir_all(&out).unwrap();
    let purse = Purse { gems: 1_234_567, growtokens: 42, vouchers: 7 };
    for (name, text) in [
        ("home", include_str!("dialog_fixtures/modern-store-465.txt")),
        ("locks", include_str!("dialog_fixtures/modern-store-468.txt")),
    ] {
        let mut store = Store::parse(text);
        store.switched = name == "locks";
        let missing: Vec<_> = store
            .textures()
            .into_iter()
            .filter(|path| {
                res.load_art(path, &root, &root.join("cache"));
                !res.textures.contains_key(*path)
            })
            .collect();
        eprintln!("{name}: missing {missing:?}");
        for (w, h) in [(1024, 768), (1920, 1080), (2436, 1125)] {
            let mut c = Canvas::new(w, h);
            c.fill([88, 208, 230, 255]);
            store.outlined = Some(5);
            draw(&mut c, &res, &store, purse, 0., &View::default());
            c.write_png(&out.join(format!("shop-{name}-{w}.png"))).unwrap();
        }
        let index = store
            .entries
            .iter()
            .position(|e| matches!(e, Entry::Product(p) if p.popup.shown() && p.price != Price::Money))
            .or_else(|| store.entries.iter().position(|e| matches!(e, Entry::Product(p) if p.price != Price::Money)));
        store.click(index.unwrap());
        let mut c = Canvas::new(1024, 768);
        c.fill([88, 208, 230, 255]);
        draw(&mut c, &res, &store, purse, 0., &View::default());
        c.write_png(&out.join(format!("shop-{name}-popup.png"))).unwrap();
    }
}

#[test]
fn tabs_and_page_buttons_ask_for_the_page_without_its_suffix() {
    let page = format!("{PAGE}add_button|weather_menu|Weather|sheet.rttex|x|1|1|0|0|||-1|-1||-1|-1||1||||||0|0|CustomParams:|\n");
    let mut store = Store::parse(&page);
    assert_eq!((store.tab_page(0), store.tab_page(1), store.tab_page(2)), (Some("main"), Some("locks"), None));
    let last = store.entries.len() - 1;
    assert_eq!(store.click(last), Click::Page("weather".into()));
    assert!(!store.popup_open());
}
