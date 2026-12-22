//! Draws the Auction Block's setup and bid windows. Sizes and colours follow the installed
//! AuctionBlockSetup, AuctionBlockBid, BasePopup and BaseStyles files, in their own units (dp).
use crate::{
    auction::{AUCTION_BLOCK, Bid, Config, Setup, Texts, Window, time_left},
    dialog_view::wrap,
    items::ItemDatabase,
    render::{Canvas, Rect, Resources, WHITE},
};

/// What a click in the window does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Click {
    /// The cross: send [`Window::close`]'s text and close.
    Close,
    /// Swallows clicks on the window and the shade behind it.
    Nothing,
    PickItem,
    Hours(i32),
    Price,
    Start,
    Bid(i32),
}

/// Text the window shows beside its own state.
pub struct Scene<'a> {
    pub items: &'a ItemDatabase,
    pub config: &'a Config,
    pub texts: &'a Texts,
    /// Unix seconds, for the countdown.
    pub unix: i64,
    /// Seconds, for the caret and the spinner.
    pub time: f32,
    /// The price field has the keyboard.
    pub typing: bool,
}

const WORLD_LOCK: u16 = 242;
const DREAMSICLE: [u8; 4] = [252, 230, 186, 255];
const YELLOW: [u8; 4] = [255, 238, 125, 255];
const RED: [u8; 4] = [255, 39, 29, 255];
const GREEN: [u8; 4] = [73, 252, 0, 255];
const PURPLE: [u8; 4] = [235, 183, 255, 255];
const BORDER: [u8; 4] = [135, 184, 204, 255];
const BUTTON: [u8; 4] = [58, 170, 53, 255];
/// The button's colour after the "disabled" filter: grey, dimmed and see-through.
const BUTTON_OFF: [u8; 4] = [103, 103, 103, 178];
const TICK: [u8; 4] = [165, 227, 251, 255];

const WIDTH: f32 = 700.;
const PAD: f32 = 24.;
const ITEM: f32 = 75.;

/// Pixels per dp (RmlUIController): a 1024th of the width, no more than the monitor's own scale
/// (`device`), and smaller still when the screen would be less than 420 dp high.
pub(crate) fn unit(w: f32, h: f32, device: f32) -> f32 {
    let scale = (w / 1024.).min(device);
    if h < scale * 420. { h / 420. } else { scale }
}

struct Page<'a> {
    c: &'a mut Canvas,
    res: &'a Resources,
    /// Pixels per dp.
    s: f32,
    /// A measuring pass draws nothing.
    dry: bool,
    x: f32,
    w: f32,
    y: f32,
    clicks: Vec<(Rect, Click)>,
    icons: Vec<(u16, Rect)>,
}

impl Page<'_> {
    /// The bitmap font at a size in dp.
    fn font(&self, size: f32) -> f32 {
        size * 1.25 * self.s / f32::from(self.res.big.line_height.max(1))
    }
    /// Text wrapped into `w` from `x`; returns its height.
    fn text(&mut self, text: &str, at: [f32; 2], w: f32, size: f32, colour: [u8; 4]) -> f32 {
        let (scale, line) = (self.font(size), size * 1.3 * self.s);
        let mut y = at[1];
        for paragraph in text.lines() {
            let wrapped = wrap(self.res, paragraph, scale, w);
            for part in wrapped.split('\n') {
                if !self.dry {
                    self.c.text(&self.res.big, part, at[0], y, scale, colour, true);
                }
                y += line;
            }
        }
        y - at[1]
    }
    fn paragraph(&mut self, text: &str, colour: [u8; 4]) {
        self.y += self.text(text, [self.x, self.y], self.w, 20., colour);
    }
    fn centred(&mut self, text: &str, r: Rect, size: f32, colour: [u8; 4]) {
        let scale = self.font(size);
        let x = r.x + (r.w - self.res.big.text_width(text, scale)) * 0.5;
        let y = r.y + (r.h - size * 1.25 * self.s) * 0.5;
        if !self.dry {
            self.c.text(&self.res.big, text, x, y, scale, colour, true);
        }
    }
    fn fill(&mut self, r: Rect, colour: [u8; 4]) {
        if !self.dry {
            self.c.rect(r, colour);
        }
    }
    fn click(&mut self, r: Rect, click: Click) {
        if !self.dry {
            self.clicks.push((r, click));
        }
    }
    fn icon(&mut self, id: i32, r: Rect) {
        if let Some(id) = u16::try_from(id).ok().filter(|&id| id != 0 && !self.dry) {
            self.icons.push((id, r));
        }
    }
    /// The white-edged item square and the item's name below it. Returns the height.
    fn item(&mut self, scene: &Scene, id: i32, at: [f32; 2], w: f32) -> f32 {
        let s = self.s;
        let r = Rect { x: at[0], y: at[1], w: ITEM * s, h: ITEM * s };
        self.fill(r, WHITE);
        let inner = inset(r, 5. * s);
        self.fill(inner, BORDER_SHADE);
        self.icon(id, inner);
        let name = usize::try_from(id).ok().filter(|&id| id != 0).and_then(|id| scene.items.records.get(id));
        let name = name.map(|item| String::from_utf8_lossy(&item.name).into_owned()).unwrap_or_default();
        let top = r.h + 15. * s;
        top + self.text(&name, [at[0], at[1] + top], w, 18., DREAMSICLE).max(18. * 1.3 * s)
    }
}

const BORDER_SHADE: [u8; 4] = [20, 62, 80, 255];

fn inset(r: Rect, by: f32) -> Rect {
    Rect { x: r.x + by, y: r.y + by, w: r.w - by * 2., h: r.h - by * 2. }
}

/// Draws the window in the middle of the canvas and returns what can be clicked, the last entry
/// on top. `draw_icon` paints an item's icon into a square.
pub fn draw(
    c: &mut Canvas,
    res: &Resources,
    window: &Window,
    scene: &Scene,
    device: f32,
    scroll: &mut crate::auction_page::Scroll,
    mut draw_icon: impl FnMut(&mut Canvas, u16, Rect),
) -> Vec<(Rect, Click)> {
    let (w, h) = (c.width as f32, c.height as f32);
    let s = unit(w, h, device);
    let outer = (WIDTH * s).min(w * 0.96);
    let x = (w - outer) * 0.5;
    let mut page = Page {
        c,
        res,
        s,
        dry: true,
        x: x + PAD * s,
        w: outer - PAD * 2. * s,
        y: 0.,
        clicks: Vec::new(),
        icons: Vec::new(),
    };
    body(&mut page, window, scene);
    // The contents decide the height. RmlUi scrolls past 85% of the screen.
    let full = page.y + PAD * s;
    let height = full.min(h * 0.85);
    scroll.fit(full, height);
    let panel = Rect { x, y: ((h - height) * 0.5).max(20. * s), w: outer, h: height };
    page.dry = false;
    page.y = panel.y - scroll.at;
    page.fill(Rect { x: 0., y: 0., w, h }, scroll.shade(scene.time));
    page.click(Rect { x: 0., y: 0., w, h }, Click::Nothing);
    page.fill(inset(panel, 3. * s), [39, 125, 159, 204]);
    if let Some(edge) = res.textures.get("game/gui_box_white.rttex") {
        crate::world_hud::frame(page.c, edge, panel, BORDER, s);
    }
    let view = inset(panel, 5. * s);
    page.c.clip = Some(view);
    body(&mut page, window, scene);
    page.c.clip = None;
    crate::auction_page::trim(&mut page.clicks, 1, view);
    scroll.bar(page.c, view, s);
    let cross = Rect { x: panel.x + panel.w - 30. * s, y: panel.y - 15. * s, w: 45. * s, h: 45. * s };
    if let Some(texture) = res.textures.get("interface/cross.rttex") {
        page.c.texture(texture, cross, WHITE);
    }
    page.click(cross, Click::Close);
    let Page { c, clicks, icons, .. } = page;
    c.clip = Some(view);
    for (id, r) in icons {
        draw_icon(c, id, r);
    }
    c.clip = None;
    clicks
}

fn body(page: &mut Page, window: &Window, scene: &Scene) {
    let s = page.s;
    page.y += 12. * s;
    let icon = Rect { x: page.x, y: page.y, w: 60. * s, h: 60. * s };
    page.icon(AUCTION_BLOCK.into(), icon);
    page.text("Auction Block", [page.x + 78. * s, page.y + 2. * s], page.w, 46., WHITE);
    page.y += 72. * s;
    match window {
        Window::Setup(setup) => setup_body(page, setup, scene),
        Window::Bid(bid) => bid_body(page, bid, scene),
    }
}

fn setup_body(page: &mut Page, setup: &Setup, scene: &Scene) {
    let s = page.s;
    page.paragraph(&scene.texts.setup, DREAMSICLE);
    if !setup.enabled {
        page.paragraph(&scene.texts.not_owner, YELLOW);
        return;
    }
    let column = page.x + 225. * s;
    let w = page.x + page.w - column;

    page.y += 20. * s;
    page.text("Set Item", [page.x, page.y], 220. * s, 20., DREAMSICLE);
    page.click(Rect { x: column, y: page.y, w: ITEM * s, h: ITEM * s }, Click::PickItem);
    page.y += page.item(scene, setup.item, [column, page.y], w);
    if setup.refused {
        page.y += page.text(&scene.texts.invalid_item, [column, page.y + 4. * s], w, 20., RED) + 4. * s;
    }

    page.y += 20. * s;
    page.text("Set Duration", [page.x, page.y + 12. * s], 220. * s, 20., DREAMSICLE);
    let mut x = column;
    for &hours in &scene.config.hours {
        let r = Rect { x, y: page.y, w: 70. * s, h: 50. * s };
        if x > column && r.x + r.w > column + w {
            x = column;
            page.y += 65. * s;
        }
        let r = Rect { x, y: page.y, ..r };
        let shade = if setup.hours == hours { TICK } else { [TICK[0], TICK[1], TICK[2], 64] };
        page.fill(r, shade);
        page.centred(&format!("{hours} Hr"), r, 24., WHITE);
        page.click(r, Click::Hours(hours));
        x += r.w + 15. * s;
    }
    page.y += 50. * s;

    page.y += 20. * s;
    page.text("Set Start Price (WL)", [page.x, page.y + 12. * s], 220. * s, 20., DREAMSICLE);
    let field = Rect { x: column, y: page.y, w: (w - 61. * s).min(280. * s), h: 46. * s };
    if !page.dry && let Some(edge) = page.res.textures.get("game/gui_box_white.rttex") {
        crate::world_hud::frame(page.c, edge, field, BORDER, s);
    }
    let at = [field.x + 12. * s, field.y + 8. * s];
    page.text(&setup.price, at, field.w, 24., WHITE);
    if scene.typing && (scene.time * 2.).fract() < 0.5 {
        let after = page.res.big.text_width(&setup.price, page.font(24.));
        page.fill(Rect { x: at[0] + after + s, y: at[1], w: s.max(1.), h: 28. * s }, WHITE);
    }
    page.click(field, Click::Price);
    let lock = Rect { x: field.x + field.w + 15. * s, y: page.y, w: 46. * s, h: 46. * s };
    page.icon(WORLD_LOCK.into(), lock);
    page.y += 46. * s;

    if setup.item <= 0 || setup.price() <= 0 {
        page.y += 8. * s;
        page.paragraph(&scene.texts.incomplete, YELLOW);
    }
    page.y += 20. * s;
    let width = page.res.big.text_width("Start Auction", page.font(30.)) + 30. * s;
    let r = Rect { x: page.x + (page.w - width) * 0.5, y: page.y, w: width, h: 58. * s };
    page.fill(r, if setup.ready() { BUTTON } else { BUTTON_OFF });
    page.centred("Start Auction", r, 30., WHITE);
    if setup.ready() {
        page.click(r, Click::Start);
    }
    page.y += r.h;
}

fn bid_body(page: &mut Page, bid: &Bid, scene: &Scene) {
    let s = page.s;
    page.paragraph(&scene.texts.bid, DREAMSICLE);
    let column = page.x + 155. * s;
    let w = page.x + page.w - column;

    page.y += 20. * s;
    page.text("Item", [page.x, page.y], 150. * s, 20., DREAMSICLE);
    page.y += page.item(scene, bid.item, [column, page.y], w);

    page.y += 20. * s;
    page.text("Current Bid", [page.x, page.y], 150. * s, 20., DREAMSICLE);
    let line = |page: &mut Page, text: &str, colour| {
        page.y += page.text(text, [column, page.y], w, 20., colour);
    };
    if bid.bidder {
        if !bid.high_name.is_empty() {
            line(page, &bid.high_name, GREEN);
        }
        line(page, &format!("{} WL", bid.high_bid), DREAMSICLE);
    } else {
        if bid.owner {
            line(page, &scene.texts.no_bids, DREAMSICLE);
        }
        line(page, &format!("{} WL", bid.starting_price), DREAMSICLE);
    }

    page.y += 20. * s;
    page.text("Place Bid", [page.x, page.y], 150. * s, 20., DREAMSICLE);
    let mut x = column;
    for &amount in &scene.config.bids {
        let label = format!("+{amount}");
        let width = page.res.big.text_width(&label, page.font(30.)).max(30. * s) + 25. * s;
        if x > column && x + width > column + w {
            x = column;
            page.y += 58. * s;
        }
        let r = Rect { x, y: page.y, w: width, h: 43. * s };
        let on = bid.allows(amount);
        page.fill(r, if on { BUTTON } else { BUTTON_OFF });
        if bid.waiting() {
            spinner(page, r, scene.time);
        } else {
            page.centred(&label, r, 30., WHITE);
        }
        if on {
            page.click(r, Click::Bid(amount));
        }
        x += width + 15. * s;
    }
    page.y += 48. * s;
    if bid.owner {
        line(page, &scene.texts.own_auction, YELLOW);
    }
    page.y += 20. * s;
    match time_left(bid.end, scene.unix) {
        // Without an end time the original's timer never starts.
        _ if bid.end == 0 => line(page, "Expires In:", DREAMSICLE),
        None => line(page, "Expired", DREAMSICLE),
        Some(left) => {
            let label = "Expires In: ";
            let after = page.res.big.text_width(label, page.font(20.));
            page.text(label, [column, page.y], w, 20., DREAMSICLE);
            page.y += page.text(&left, [column + after, page.y], w, 20., PURPLE);
        }
    }
}

/// Twelve ticks around the button's middle, one second a turn.
fn spinner(page: &mut Page, r: Rect, time: f32) {
    let radius = r.h * 0.3;
    let dot = (3. * page.s).max(1.);
    let lead = (time.fract() * 12.) as i32;
    for i in 0..12 {
        let (sin, cos) = (i as f32 / 12. * std::f32::consts::TAU).sin_cos();
        let age = (lead - i).rem_euclid(12);
        let at = [r.x + r.w * 0.5 + sin * radius, r.y + r.h * 0.5 - cos * radius];
        let alpha = 255 - age as u8 * 19;
        page.fill(
            Rect { x: at[0] - dot * 0.5, y: at[1] - dot * 0.5, w: dot, h: dot },
            [255, 255, 255, alpha],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auction::tests::{database, world_with};

    fn resources() -> Option<Resources> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
        root.is_dir().then(|| Resources::load(&root).unwrap())
    }

    fn clicks(res: &Resources, window: &Window, size: [u32; 2]) -> Vec<(Rect, Click)> {
        let mut c = Canvas::new(size[0], size[1]);
        let (items, config, texts) = (database(), Config::get(), Texts::get());
        let scene = Scene { items: &items, config, texts, unix: 100, time: 0., typing: true };
        let list = draw(&mut c, res, window, &scene, 1., &mut Default::default(), |_, _, _| {});
        assert!(c.pixels.iter().any(|p| *p != 0));
        for (r, click) in &list {
            assert!(r.x >= -1. && r.x + r.w <= size[0] as f32 + 1., "{click:?} at {size:?}");
        }
        list
    }

    #[test]
    fn the_scale_follows_the_width_and_keeps_420_units_of_height() {
        assert_eq!(unit(1024., 768., 1.), 1.);
        assert_eq!(unit(1920., 1080., 1.), 1.);
        assert_eq!(unit(1920., 1080., 1.5), 1.5);
        assert_eq!(unit(512., 768., 1.), 0.5);
        assert_eq!(unit(1024., 210., 1.), 0.5);
    }

    #[test]
    fn the_owner_sees_the_controls_and_can_start_only_when_all_is_set() {
        let Some(res) = resources() else { return };
        for size in [[1024, 768], [1920, 1080], [500, 900]] {
            let (world, user) = world_with([0, 0, 0, 0, 0]);
            let mut setup = Setup::open(&world, user);
            let has = |list: &[(Rect, Click)], click| list.iter().any(|(_, c)| *c == click);
            let list = clicks(&res, &Window::Setup(setup.clone()), size);
            assert!(has(&list, Click::PickItem) && has(&list, Click::Price) && has(&list, Click::Close));
            assert!(!has(&list, Click::Start));
            assert_eq!(list[0].1, Click::Nothing);
            setup.item = 2;
            setup.price = "5".into();
            assert!(has(&clicks(&res, &Window::Setup(setup), size), Click::Start));

            let guest = clicks(&res, &Window::Setup(Setup::open(&world, Some(-5))), size);
            assert_eq!(guest.len(), 2, "only the shade and the cross");
        }
    }

    #[test]
    fn bid_buttons_can_be_clicked_only_while_a_bid_is_possible() {
        let Some(res) = resources() else { return };
        let (world, _) = world_with([2, 1, 5, 1, 4000]);
        let mut bid = Bid::open(&world, Some(-5), 2);
        let count = |bid: &Bid| {
            let list = clicks(&res, &Window::Bid(bid.clone()), [1024, 768]);
            list.iter().filter(|(_, c)| matches!(c, Click::Bid(_))).count()
        };
        assert_eq!(count(&bid), 0);
        bid.active = true;
        bid.available = 1000;
        assert_eq!(count(&bid), Config::get().bids.len());
        bid.place(Config::get().bids[0], std::time::Duration::ZERO).unwrap();
        assert_eq!(count(&bid), 0);
    }
}
