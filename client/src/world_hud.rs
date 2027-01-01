//! In-world HUD recovered assets and screenshot-calibrated layout. See docs/research/world-hud.md.
use crate::{
    assets::TextureData,
    inventory::Inventory,
    items::ItemDatabase,
    render::{Action, Canvas, Hit, Rect, Resources, WHITE},
    store_motion::Drag,
};
use std::collections::HashMap;

#[derive(Clone)]
pub struct Hud {
    pub gems: u64,
    /// The pearls, when the server wants them shown.
    pub pearls: Option<u64>,
    /// The server owes an answer.
    pub slow: bool,
    pub mode: crate::daily_reward::ScreenMode,
    pub level: Option<u32>,
    pub has_grow_id: bool,
    pub offers_security: bool,
    /// The "Disable Billboard" setting.
    pub hide_billboards: bool,
    pub hide_guild: bool,
    /// The "Disable player text on signs and bulletin boards" setting.
    pub hide_player_text: bool,
    /// The "Bubble Opacity" setting, for the captions of blocks.
    pub bubble_opacity: f32,
    pub authenticated: bool,
    pub inventory_open: bool,
    pub console_open: bool,
    pub menu_open: bool,
    pub chat_open: bool,
    pub chat_text: String,
    /// The pictures `chat_text` may hold.
    pub emoticons: crate::emoticons::Emoticons,
    /// The bag's row at the top of the panel. It scrolls by pixels, so this is rarely whole.
    pub bag_row: f32,
    pub bag_drag: Drag,
    /// A row's height in window pixels, as of the last frame.
    pub(crate) row_pixels: f32,
    pub history_offset: usize,
    pub(crate) scroll_drag: Option<(bool, f32)>,
    pub quick: [Option<u16>; 4],
    /// IsInFTUE (5.63 1405522f0), refreshed from the session every frame.
    pub in_ftue: bool,
    pub hides_exit: bool,
    // Positions in the existing 1536x1152 layout coordinate system.
    pub inventory_y: f32,
    pub console_y: f32,
    pub panel_drag: Option<PanelDrag>,
    pub selection_source: Option<([f32; 2], bool)>,
    pub selection_labels: Vec<SelectionLabel>,
    pub selection_clock: f32,
}
#[derive(Clone)]
pub struct SelectionLabel {
    pub text: String,
    /// Icon top-center in the HUD's1536x1152 layout coordinates.
    pub anchor: [f32; 2],
    pub born: f32,
}
impl SelectionLabel {
    pub fn alpha(&self, now: f32) -> f32 {
        let age = (now - self.born).max(0.);
        let smooth = |v: f32| {
            let t = v.clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        if age < 0.3 {
            smooth(age / 0.3)
        } else if age < 2. {
            1.
        } else {
            1. - smooth((age - 2.) / 0.5)
        }
    }
}
#[derive(Clone, Copy)]
pub struct PanelDrag {
    action: Action,
    start: [f32; 2],
    last_y: f32,
    started: f32,
    moved: bool,
}
impl Default for Hud {
    fn default() -> Self {
        Self {
            gems: 0,
            pearls: None,
            slow: false,
            mode: Default::default(),
            level: None,
            has_grow_id: false,
            offers_security: false,
            hide_billboards: false,
            hide_guild: false,
            hide_player_text: false,
            bubble_opacity: 1.,
            authenticated: false,
            inventory_open: true,
            console_open: true,
            menu_open: false,
            chat_open: false,
            chat_text: String::new(),
            emoticons: Default::default(),
            bag_row: 0.,
            bag_drag: Drag::default(),
            row_pixels: 80.,
            history_offset: 0,
            scroll_drag: None,
            quick: [Some(18), None, None, None],
            in_ftue: false,
            hides_exit: false,
            inventory_y: 452.,
            console_y: 226.,
            panel_drag: None,
            selection_source: None,
            selection_labels: Vec::new(),
            selection_clock: 0.,
        }
    }
}
#[derive(Clone, Copy)]
struct ScrollBar {
    track: Rect,
    thumb: Rect,
    limit: f32,
}

impl ScrollBar {
    fn new(track: Rect, rows: f32, visible: f32, first: f32) -> Option<Self> {
        let limit = rows - visible;
        if limit <= 0. || visible <= 0. || track.h < 32. {
            return None;
        }
        let h = (track.h * visible / rows).max(24.);
        let y = track.y + (track.h - h) * first.min(limit) / limit;
        Some(Self { track, thumb: Rect { y, h, ..track }, limit })
    }

    fn draw(self, c: &mut Canvas, v: [f32; 2]) {
        for (r, color) in [(self.track, [8, 36, 55, 190]), (self.thumb, [163, 236, 255, 255])] {
            c.rect(rect(v, [r.x + 4., r.y, r.w - 8., r.h]), color);
        }
    }

    fn position(self, y: f32, grab: f32) -> f32 {
        let fraction = (y - self.track.y - grab) / (self.track.h - self.thumb.h);
        fraction.clamp(0., 1.) * self.limit
    }
}

impl Hud {
    fn history_rows(&self) -> usize {
        let input = if self.chat_open { 56. } else { 0. };
        ((self.console_bottom() - input - 21.).max(0.) / 38.) as usize
    }

    fn history_bar(&self, rows: usize) -> Option<ScrollBar> {
        let visible = self.history_rows();
        let first = rows.saturating_sub(visible).saturating_sub(self.history_offset);
        ScrollBar::new(Rect {
            x: 1371., y: 14., w: 24., h: visible as f32 * 38.,
        }, rows as f32, visible as f32, first as f32)
    }

    fn bag_bar(&self, bag: &Inventory) -> Option<ScrollBar> {
        if !self.inventory_open || self.menu_open {
            return None;
        }
        let rows = bag_rows(bag) as f32;
        let y = self.inventory_y + 210.;
        ScrollBar::new(Rect {
            x: INV_GRID_X + INV_GRID_W - 32., y, w: 26., h: (1142. - y).min(480.),
        }, rows, rows - self.last_bag_row(bag), self.bag_row)
    }

    pub fn history_changed(&mut self, rows: usize, added: usize) {
        if self.history_offset > 0 {
            self.history_offset = (self.history_offset + added).min(rows.saturating_sub(self.history_rows()));
        }
    }

    pub fn scroll_history(&mut self, rows: usize, delta: isize) {
        let limit = rows.saturating_sub(self.history_rows());
        self.history_offset = self.history_offset.min(limit).saturating_add_signed(delta).min(limit);
    }

    pub fn scroll_pointer(&mut self, bag: &Inventory, rows: usize, point: [f32; 2], start: bool) -> bool {
        let [x, y] = point;
        for (history, bar) in [(true, self.history_bar(rows)), (false, self.bag_bar(bag))] {
            let Some(bar) = bar else { continue };
            if start && bar.track.contains(x, y) {
                let grab = if bar.thumb.contains(x, y) { y - bar.thumb.y } else { bar.thumb.h / 2. };
                self.scroll_drag = Some((history, grab));
            }
            if let Some((active, grab)) = self.scroll_drag && active == history {
                let first = bar.position(y, grab);
                if history {
                    self.history_offset = (bar.limit - first).round() as usize;
                } else {
                    self.bag_row = first;
                    self.bag_drag.stop();
                }
                return true;
            }
        }
        false
    }

    pub fn stop_scroll(&mut self) {
        self.scroll_drag = None;
    }
}

impl Hud {
    pub fn advance_selection(&mut self, now: f32) {
        self.selection_clock = now;
        self.selection_labels.retain(|label| now - label.born < 2.5);
    }
    pub fn show_selection(&mut self, item: &crate::items::ItemInfo, anchor: [f32; 2], now: f32) {
        let name = selection_base_name(item);
        let text = if item.rarity < 999 {
            format!("{name} (Rarity: `${}``)", item.rarity)
        } else {
            name
        };
        self.selection_labels.push(SelectionLabel {
            text,
            anchor,
            born: now,
        });
    }
    pub fn toggle_panel(&mut self, action: Action) {
        match action {
            Action::ToggleInventory => {
                self.inventory_open = !self.inventory_open;
                if self.inventory_open {
                    if self.inventory_y > 1082. {
                        self.inventory_y = 452.;
                    }
                    self.console_y = self.console_y.min((self.inventory_y - 76.).max(0.));
                }
            }
            Action::ToggleConsole => {
                self.console_open = !self.console_open;
                if self.console_open {
                    if self.console_y == 0. {
                        self.console_y = 226.;
                    }
                    if self.inventory_open {
                        self.inventory_y = self.inventory_y.max(self.console_y + 76.);
                    }
                }
            }
            _ => {}
        }
    }
    /// The furthest the bag scrolls, in rows: its content less what the panel shows, like the
    /// original's scroll bounds.
    pub fn last_bag_row(&self, inventory: &Inventory) -> f32 {
        let rows = bag_rows(inventory) as f32;
        let visible = (1152. - self.inventory_y - BAG_TOP) / BAG_ROW;
        (rows - visible).clamp(0., (rows - 1.).max(0.))
    }
    /// Where the bag's rows show, in layout units.
    fn bag_window(&self) -> Rect {
        let y = self.inventory_y + 196.;
        Rect { x: INV_GRID_X + 10., y, w: INV_GRID_W - 20., h: (1142. - y).max(0.) }
    }
    pub fn over_bag(&self, [x, y]: [f32; 2]) -> bool {
        self.inventory_open && !self.menu_open && self.bag_window().contains(x, y)
    }
    /// Glides the bag by whole rows; positive is down.
    pub fn glide_bag(&mut self, rows: i32) {
        self.bag_drag.glide(-rows as f32 * self.row_pixels);
    }
    /// One frame of the bag's scrolling. True when it moved.
    pub fn advance_bag(&mut self, inventory: &Inventory, seconds: f32, window_height: f32) -> bool {
        self.row_pixels = (BAG_ROW * window_height / 1152.).max(1.);
        let limit = self.last_bag_row(inventory) * self.row_pixels;
        let mut pixels = self.bag_row * self.row_pixels;
        let moved = self.bag_drag.update(&mut pixels, limit, seconds);
        self.bag_row = pixels / self.row_pixels;
        moved
    }
    /// The four quick slots in pixels.
    pub fn quick_rects(&self, view: [f32; 2]) -> [Rect; 4] {
        let top = if self.inventory_open { 503. + self.inventory_y - 452. } else { 1017. };
        std::array::from_fn(|i| rect(view, [528. + 120. * i as f32, top, 120., 120.]))
    }
    pub fn inventory_top(&self) -> f32 {
        if self.inventory_open && !self.menu_open {
            self.inventory_y
        } else {
            1120.
        }
    }
    pub fn console_bottom(&self) -> f32 {
        if (self.console_open || self.chat_open) && !self.menu_open {
            self.console_y.max(if self.chat_open { 112. } else { 0. })
        } else {
            0.
        }
    }
    pub fn begin_panel_drag(&mut self, action: Action, point: [f32; 2], now: f32) {
        self.panel_drag = Some(PanelDrag {
            action,
            start: point,
            last_y: point[1],
            started: now,
            moved: false,
        });
    }
    pub fn move_panel_drag(&mut self, point: [f32; 2]) {
        let Some(mut drag) = self.panel_drag else {
            return;
        };
        // Four layout pixels suppress accidental resizing and a toggle after drag.
        drag.moved |= (point[0] - drag.start[0]).hypot(point[1] - drag.start[1]) > 4.;
        if drag.moved {
            let delta = point[1] - drag.last_y;
            match drag.action {
                Action::ToggleInventory => {
                    self.inventory_y = (self.inventory_top() + delta).clamp(452., 1120.);
                    self.inventory_open = true;
                    let limit = (self.inventory_y - 76.).max(0.);
                    self.console_y = self.console_y.min(limit);
                }
                Action::ToggleConsole => {
                    self.console_y = (self.console_bottom() + delta)
                        .clamp(if self.chat_open { 112. } else { 0. }, 1152. * 0.6);
                    self.console_open = true;
                    if self.inventory_open {
                        self.inventory_y = self.inventory_y.max(self.console_y + 76.).min(1120.);
                    }
                }
                _ => {}
            }
        }
        // Capture continues outside the handle; clamps do not accumulate overshoot.
        drag.last_y = point[1];
        self.panel_drag = Some(drag);
    }
    pub fn end_panel_drag(&mut self, now: f32) {
        let Some(drag) = self.panel_drag.take() else {
            return;
        };
        if !drag.moved && now - drag.started < 0.150 {
            self.toggle_panel(drag.action);
        } else if drag.moved && drag.action == Action::ToggleInventory {
            if self.inventory_y < 490. {
                self.inventory_y = 452.;
            }
            if self.inventory_y > 1082. {
                self.inventory_y = 1120.;
                self.inventory_open = false;
            }
        } else if drag.moved && drag.action == Action::ToggleConsole && self.console_y == 0. {
            self.console_open = false;
        }
    }
    /// Inventory selection (5.63 140577855/140577c81) runs UpdateQuickSlotsWithUsedItem
    /// 140688b10; see `inventory::update_quick_slots_with_used_item`.
    pub fn selected(&mut self, id: u16, items: Option<&crate::items::ItemDatabase>) {
        // IsInFTUE (1405522f0) puts the fist in slot 0 for 18/32/9638.
        crate::inventory::update_quick_slots_with_used_item(&mut self.quick, id, items, self.in_ftue);
    }
    /// Apply the quick-slot work the inventory recorded since the last frame, in order.
    pub fn sync_quick_slots(
        &mut self,
        inventory: &mut crate::inventory::Inventory,
        items: Option<&crate::items::ItemDatabase>,
    ) {
        use crate::inventory::QuickSlotEvent;
        for event in std::mem::take(&mut inventory.quick_events) {
            match event {
                QuickSlotEvent::Removed(id) => {
                    crate::inventory::clear_quick_slots(&mut self.quick, id)
                }
                QuickSlotEvent::PickedUp(id) => self.selected(id, items),
                QuickSlotEvent::First(id) => self.quick[1] = Some(id),
                QuickSlotEvent::Offered(id) => {
                    // GetItemByIDVerySafe: an unknown ID reads as item 0, which is not clothing.
                    let clothes = items
                        .and_then(|db| db.records.get(id as usize))
                        .is_some_and(|item| item.action == 20);
                    if !clothes {
                        if let Some(slot) = self.quick[1..].iter_mut().find(|s| s.is_none_or(|v| v == 0)) {
                            *slot = Some(id);
                        }
                    }
                }
                QuickSlotEvent::Snapshot => {
                    crate::inventory::remove_illegal_quick_slots(&mut self.quick, inventory);
                    if let Some(items) = items {
                        crate::inventory::fill_blank_quick_slots(&mut self.quick, inventory, items);
                    }
                }
            }
        }
    }
}
/// Windows ItemInfo::GetBaseName140272220(item,true) (5.63: 14065cdf0); flags are reader+72.
fn selection_base_name(item: &crate::items::ItemInfo) -> String {
    if item.id & 1 == 0 || item.flags & 0x800 == 0 {
        return String::from_utf8_lossy(&item.name).into_owned();
    }
    let families = [
        (0x246, 10, "Wizard Hat"),
        (0x268, 4, "Cuddly Bunny"),
        (0x272, 24, "Tangram"),
        (0x2e6, 8, "Card Block"),
        (0x322, 12, "Growsaber"),
        (0x4ea, 14, "Surgical Tool"),
        (0x10d4, 12, "Surgical Tool"),
        (0x81a, 120, "Superhero Uniform"),
        (0x892, 10, "Super Logo"),
        (0x8f4, 10, "Fire Superpower Card"),
        (0x904, 10, "Ice Superpower Card"),
        (0x910, 10, "Muscle Superpower Card"),
        (0x91c, 10, "Lightning Superpower Card"),
        (0xa58, 12, "Fashionable"),
        (0xa64, 12, "Stylin'"),
        (0xa7c, 12, "Purse"),
        (0xa70, 12, "High Heels"),
        (0xafe, 20, "Number Block"),
        (0xb12, 20, "Number"),
        (0xdac, 12, "Crayon"),
        (0xd96, 16, "Paint Bucket"),
        (0x12b0, 8, "Statue"),
        (0x1628, 10, "Command - Move"),
        (0x1632, 8, "Command - Basic Shot"),
        (0x163a, 8, "Command - Improved Shot"),
        (0x1642, 8, "Command - Long Shot"),
        (0x168a, 10, "Growmoji"),
        (0x16ac, 10, "Growmoji"),
        (0x16ca, 20, "Guild Flag - Tatters"),
        (0x16de, 20, "Guild Flag - Arrow"),
        (0x16f2, 20, "Guild Flag - Wave"),
        (0x1706, 20, "Guild Flag - Peak"),
        (0x171a, 20, "Guild Flag - Shield"),
        (0x1976, 24, "Star Tool"),
        // 5.63 ItemInfo::GetBaseName 14065cdf0 renames this family and adds the last two.
        (0x20c8, 8, "Mutant Mixers"),
        (0x2e02, 6, "Gummy Bear Block"),
        (0x3404, 4, "Denim"),
    ];
    families
        .iter()
        .find(|(first, count, _)| item.id.wrapping_sub(*first) < *count)
        .map_or_else(|| "WHAT!?!".into(), |(_, _, name)| format!("{name} Seed"))
}
// 5.63 InventoryMenuCreate (scroll size 14076b680, layout from 14076975d) at the 1024x768
// reference screen, in this HUD's 1536x1152 space (x1.5). Values read from the 5.63 dump's
// InventoryMenuInfo globals (0x141c17c00, same layout as 5.43 types.h): scale 2, tool 64 px,
// padding 16, scroll width 0.83*1024 - 55 (iPadMapY(55) tab column) = 794.9 ->
// GetGUIItemsPerRow (794.9-16)/80 = 9 columns -> scroll 736, inventorySize.x 756;
// menuRectPos.x 841, menuRectSize 116 x 356.4 (300 without FAV), menu buttons
// 1.25*64 x 0.6*64 = 80 x 38.4 with 18 px spacing. The tab column left of the grid
// (InventoryMenu_Tab) is not drawn. Vertical layout (inventorySize.y 476.8, totalHeight
// 576.8) still follows the 2.994 measurements.
const INV_COLUMNS: usize = 9;
/// The first row's distance from the panel's top, and the distance between rows.
const BAG_TOP: f32 = 210.;
const BAG_ROW: f32 = 120.;
fn bag_rows(bag: &Inventory) -> usize {
    (bag.capacity as usize).max(bag.stacks.len()).div_ceil(INV_COLUMNS)
}
const INV_GRID_X: f32 = 841. * 1.5 - INV_GRID_W;
const INV_GRID_W: f32 = 756. * 1.5;
const INV_MENU_X: f32 = 841. * 1.5;
const INV_MENU_W: f32 = 116. * 1.5;
const INV_MENU_PAD: f32 = 18. * 1.5;
const INV_MENU_STEP: f32 = (18. + 38.4) * 1.5;
const INV_MENU_BUTTON: [f32; 2] = [80. * 1.5, 38.4 * 1.5];

pub fn rect(v: [f32; 2], r: [f32; 4]) -> Rect {
    Rect {
        x: r[0] * v[0] / 1536.,
        y: r[1] * v[1] / 1152.,
        w: r[2] * v[0] / 1536.,
        h: r[3] * v[1] / 1152.,
    }
}
pub fn edges(v: [f32; 2], hud: &Hud) -> [f32; 2] {
    [
        if hud.inventory_open && !hud.menu_open {
            // The live camera saw 801 on a 768px viewport with the bar lowered.
            v[1] * (hud.inventory_y + 186.) / 1152.
        } else {
            v[1]
        },
        if (hud.console_open || hud.chat_open) && !hud.menu_open {
            v[1] * hud.console_bottom() / 1152.
        } else {
            v[1] * 40. / 1152.
        },
    ]
}
pub fn blocks_point(v: [f32; 2], hud: &Hud, p: [f32; 2]) -> bool {
    if hud.chat_open
        || hud.menu_open
        || p.iter().any(|x| !x.is_finite())
        || p[0] < 0.
        || p[1] < 0.
        || p[0] >= v[0]
        || p[1] >= v[1]
    {
        return true;
    }
    let mut boxes = vec![[1410., 12., 126., 450.]];
    if hud.console_open {
        boxes.extend([
            [0., 0., 1400., hud.console_y],
            [700., hud.console_y, 140., 40.],
        ]);
    } else {
        boxes.push([700., 0., 140., 40.]);
    }
    if hud.inventory_open {
        boxes.extend([
            [513., hud.inventory_y, 510., 180.],
            [
                // From the 5.63 tab column (iPadMapY(55) left of the grid) to the menu.
                INV_GRID_X - 55. * 1.5,
                hud.inventory_y + 186.,
                INV_MENU_X + INV_MENU_W - (INV_GRID_X - 55. * 1.5),
                (1152. - hud.inventory_y - 186.).max(0.),
            ],
        ]);
    } else {
        boxes.push([513., 952., 510., 200.]);
    }
    boxes.into_iter().any(|r| rect(v, r).contains(p[0], p[1]))
}
fn hit(c: &mut Canvas, r: Rect, a: Action) {
    c.hits.push(Hit { rect: r, action: a });
}
fn image(c: &mut Canvas, res: &Resources, name: &str, r: Rect) {
    c.texture(res.tex(name), r, WHITE);
}
pub(crate) fn frame(c: &mut Canvas, t: &TextureData, r: Rect, color: [u8; 4], scale: f32) {
    // Original32px artwork: safe center ends before the border at22, not24.
    let src = [0., 8., 21., 32.];
    let x = [r.x, r.x + 8. * scale, r.x + r.w - 11. * scale, r.x + r.w];
    let y = [r.y, r.y + 8. * scale, r.y + r.h - 11. * scale, r.y + r.h];
    for row in 0..3 {
        for col in 0..3 {
            c.blit(
                t,
                Rect {
                    x: src[col],
                    y: src[row],
                    w: src[col + 1] - src[col],
                    h: src[row + 1] - src[row],
                },
                Rect {
                    x: x[col],
                    y: y[row],
                    w: x[col + 1] - x[col],
                    h: y[row + 1] - y[row],
                },
                color,
                true,
            );
        }
    }
}
fn panel(c: &mut Canvas, res: &Resources, r: Rect, fill: [u8; 4], scale: f32) {
    c.rect(r, fill);
    frame(c, res.tex("game/gui_box.rttex"), r, WHITE, scale);
}
// Eight independently sampled 10px border pieces, followed by an inset fill.
// See the native glDrawArrays captures in evidence/hud-sampling.
fn hud_panel(c: &mut Canvas, res: &Resources, r: Rect, quick: bool) {
    let (texture, tint) = if quick {
        ("game/gui_box.rttex", [253, 253, 253, 254])
    } else {
        ("game/gui_box_white.rttex", [134, 183, 202, 254])
    };
    nine_box(c, res, r, texture, tint, [39, 125, 158, 159]);
}
/// `DrawFilledBitmapRect` (5.63 1404d1660) with a fill inside the border's shadow.
pub(crate) fn nine_box(c: &mut Canvas, res: &Resources, r: Rect, texture: &str, tint: [u8; 4], fill: [u8; 4]) {
    let x = r.x.round();
    let y = r.y.round();
    let w = (r.x + r.w).round() - x;
    let h = (r.y + r.h).round() - y;
    let edge = 10_f32.min(w * 0.5).min(h * 0.5);
    if edge <= 0. {
        return;
    }
    let xs = [x, x + edge, x + w - edge, x + w];
    let ys = [y, y + edge, y + h - edge, y + h];
    for row in 0..3 {
        for col in 0..3 {
            if row == 1 && col == 1 {
                continue;
            }
            c.blit(
                res.tex(texture),
                Rect {
                    x: col as f32 * 10.,
                    y: row as f32 * 10.,
                    w: 10.,
                    h: 10.,
                },
                Rect {
                    x: xs[col],
                    y: ys[row],
                    w: xs[col + 1] - xs[col],
                    h: ys[row + 1] - ys[row],
                },
                tint,
                true,
            );
        }
    }
    if w > 15. && h > 16. {
        c.rect(
            Rect {
                x: x + 7.,
                y: y + 8.,
                w: w - 15.,
                h: h - 16.,
            },
            fill,
        );
    }
}
fn centered(
    c: &mut Canvas,
    res: &Resources,
    text: &str,
    r: Rect,
    height: f32,
    color: [u8; 4],
    shadow: bool,
) {
    let f = if height > res.normal.line_height as f32 {
        &res.big
    } else {
        &res.normal
    };
    let mut chars = text.chars();
    let mut plain = String::new();
    while let Some(ch) = chars.next() {
        if ch == '`' {
            chars.next();
        } else {
            plain.push(ch);
        }
    }
    let width = f.text_width(&plain, height / f.line_height as f32);
    c.label(
        res,
        text,
        r.x + (r.w - width) * 0.5,
        r.y,
        height,
        color,
        shadow,
    );
}
fn slot(
    c: &mut Canvas,
    res: &Resources,
    db: &ItemDatabase,
    inventory: &Inventory,
    textures: &HashMap<String, TextureData>,
    id: Option<u16>,
    r: Rect,
    quick: bool,
) {
    let occupied = id.filter(|id| inventory.quantity(*id) > 0);
    let equipped = occupied
        .and_then(|id| inventory.stacks.get(&id))
        .is_some_and(|stack| stack.flags & 1 != 0);
    let src = if equipped {
        [0., 80.]
    } else if occupied
        .and_then(|id| db.records.get(id as usize))
        .is_some_and(|i| i.action == 19)
    {
        [0., 40.]
    } else if occupied.is_some() || quick {
        [0., 0.]
    } else {
        [40., 80.]
    };
    c.blit(
        res.tex("game/gui_itembox.rttex"),
        Rect {
            x: src[0],
            y: src[1],
            w: 40.,
            h: 40.,
        },
        r,
        WHITE,
        false,
    );
    if let Some(id) = occupied {
        if let Some(item) = db.records.get(id as usize) {
            crate::tile_visuals::draw_icon(
                c,
                textures,
                item,
                Rect {
                    x: r.x + r.w * 0.1,
                    y: r.y + r.h * 0.1,
                    w: r.w * 0.8,
                    h: r.h * 0.8,
                },
            );
            let icon = Rect { x: r.x + r.w * 0.1, y: r.y + r.h * 0.1, w: r.w * 0.8, h: r.h * 0.8 };
            let badge = crate::magplant::badge(item, inventory.planter, db, icon)
                .or_else(|| crate::finders::badge(id, inventory.tracked, db, icon));
            if let Some((stored, at)) = badge {
                crate::tile_visuals::draw_icon(c, textures, &db.records[usize::from(stored)], at);
            }
        }
        if inventory.selected == id {
            c.blit(
                res.tex("game/inv_select.rttex"),
                Rect {
                    x: 0.,
                    y: 0.,
                    w: 44.,
                    h: 44.,
                },
                Rect {
                    x: r.x - r.w * 0.05,
                    y: r.y - r.h * 0.05,
                    w: r.w * 1.1,
                    h: r.h * 1.1,
                },
                WHITE,
                false,
            );
        }
        if inventory.favourites.contains(&id) {
            // 5.63 slot draw near `140576fbb` uses game/gui_fav_border.rttex; drawn over
            // the whole slot here (its exact rectangle is not yet recovered).
            if let Some(border) = res.textures.get("game/gui_fav_border.rttex") {
                c.texture(border, r, WHITE);
            }
        }
        if equipped {
            // Windows 2.994 FUN_140234710 offsets the padded tick by 4px from the icon.
            c.blit(
                res.tex("game/tiles_page1.rttex"),
                Rect { x: 640., y: 32., w: 32., h: 32. },
                Rect {
                    x: r.x + r.w * 0.2,
                    y: r.y + r.h * 0.2,
                    w: r.w * 0.8,
                    h: r.h * 0.8,
                },
                WHITE,
                false,
            );
        }
        if inventory.quantity(id) > 1 {
            c.label(
                res,
                &inventory.quantity(id).to_string(),
                r.x + r.w * 0.68,
                r.y + r.h * 0.65,
                r.h * 0.25,
                WHITE,
                true,
            );
        }
        hit(c, r, Action::SelectItem(id));
    }
}
/// The gems, the level and the way to the shop.
fn draw_purse(c: &mut Canvas, res: &Resources, hud: &Hud, v: [f32; 2]) {
    let [sx, sy] = [v[0] / 1536., v[1] / 1152.];
    let balance = crate::store::thousands(hud.gems);
    let (font, scale) = res.font(56. * sy);
    let right = 1460. * sx;
    let scale = scale.min((right - 16. * sx) / font.text_width(&balance, 1.).max(1.));
    let left = right - font.text_width(&balance, scale);
    c.text(font, &balance, left, 446. * sy - font.line_height as f32 * scale * 0.5,
        scale, WHITE, true);
    if let Some(level) = hud.level {
        let label = format!("Lv. {level}");
        let (font, scale) = res.font(32. * sy);
        c.text(font, &label, 1521. * sx - font.text_width(&label, scale),
            485. * sy, scale, WHITE, true);
    }
    // Original red currency gem, inspected at atlas column24,row1 (item112's
    // database icon is the yellow variant and differs from this HUD icon).
    c.blit(
        res.tex("game/tiles_page1.rttex"),
        Rect {
            x: 768.,
            y: 32.,
            w: 32.,
            h: 32.,
        },
        rect(v, [1470., 420., 51., 52.5]),
        WHITE,
        false,
    );
    if let Some(icon) = res.textures.get(crate::net_health::WARNING_ICON).filter(|_| hud.slow) {
        crate::net_health::draw_icon(c, icon, rect(v, [1470., 420., 51., 52.5]));
    }
    // In the layout of 5.63 the pearls stand in a row of their own below the gems.
    if let Some(pearls) = hud.pearls {
        let text = crate::store::thousands(pearls);
        let (font, scale) = res.font(44. * sy);
        let (at, middle) = (right - font.text_width(&text, scale), 548. * sy);
        c.text(font, &text, at, middle - font.line_height as f32 * scale * 0.5, scale, WHITE, true);
        if let Some(icon) = res.textures.get(crate::net_health::PEARL_ICON) {
            c.texture(icon, rect(v, [1474., 526., 44., 44.]), WHITE);
        }
    }
    let store_left = left.min(1410. * sx);
    hit(c, Rect {
        x: store_left,
        y: 412. * sy,
        w: 1528. * sx - store_left,
        h: 74. * sy,
    }, Action::GemStore);
}

pub fn draw(
    c: &mut Canvas,
    res: &Resources,
    inventory: &Inventory,
    db: &ItemDatabase,
    hud: &Hud,
    world_name: &str,
    console: &[String],
    textures: &HashMap<String, TextureData>,
) {
    let v = [c.width as f32, c.height as f32];
    let sx = v[0] / 1536.;
    let sy = v[1] / 1152.;
    if (hud.console_open || hud.chat_open) && !hud.menu_open {
        let bottom = hud.console_bottom();
        let log_height = bottom - if hud.chat_open { 56. } else { 0. };
        let r = rect(v, [0., 0., 1401., log_height]);
        hud_panel(c, res, r, false);
        c.clip = Some(rect(v, [14., 15., 1360., (log_height - 21.).max(0.)]));
        for (i, line) in console
            .iter()
            .rev()
            .skip(hud.history_offset.min(console.len().saturating_sub(hud.history_rows())))
            .take(hud.history_rows())
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .enumerate()
        {
            c.label(
                res,
                line,
                16. * sx,
                (18. + 38. * i as f32) * sy,
                36. * sy,
                [252, 230, 186, 255],
                false,
            );
        }
        c.clip = None;
        if let Some(bar) = hud.history_bar(console.len()) {
            bar.draw(c, v);
        }
        if hud.chat_open {
            let input_y = bottom - 56.;
            let r = rect(v, [0., input_y, 1400., 56.]);
            panel(c, res, r, [24, 105, 134, 64], sx);
            let field = rect(v, [14., input_y + 8., 1372., 40.]);
            c.clip = Some(field);
            let typed = hud.emoticons.typed(&hud.chat_text);
            let text = if hud.chat_text.is_empty() {
                "Type a message or /help"
            } else {
                &typed
            };
            let height = 32. * sy;
            let (font, scale) = res.font(height);
            let width = font.text_width(text, scale);
            let caret = (2. * sx).max(1.);
            // Scroll the run as a whole so inline colors and kerning survive clipping.
            let origin = field.x + (field.w - caret - width).min(0.);
            c.label(res, text, origin, field.y, height, WHITE, false);
            if !hud.chat_text.is_empty() {
                c.rect(
                    Rect {
                        x: origin + width,
                        y: field.y,
                        w: caret,
                        h: height,
                    },
                    [252, 230, 186, 255],
                );
            }
            c.clip = None;
            hit(c, field, Action::WorldChat);
        }
        image(
            c,
            res,
            "interface/handle_horizontal.rttex",
            rect(v, [700., hud.console_bottom(), 140., 40.]),
        );
        hit(
            c,
            rect(v, [700., hud.console_bottom(), 140., 40.]),
            Action::ToggleConsole,
        );
    } else {
        image(
            c,
            res,
            "interface/handle_horizontal.rttex",
            rect(v, [700., 0., 140., 40.]),
        );
        hit(c, rect(v, [700., 0., 140., 40.]), Action::ToggleConsole);
    }
    for (name, r, a) in [
        (
            "interface/large/menu_button.rttex",
            [1416., 15., 105., 103.5],
            Action::WorldMenu,
        ),
        (
            "interface/large/chat_button.rttex",
            [1408.5, 148.5, 120., 93.],
            Action::WorldChat,
        ),
        (
            "interface/large/friend_button.rttex",
            [1408.5, 271.5, 120., 118.5],
            Action::WorldSocial,
        ),
    ]
    .into_iter()
    .filter(|_| hud.mode.shows(crate::daily_reward::Part::RightButtons))
    {
        c.hud_button(res.tex(name), rect(v, r));
        hit(c, rect(v, r), a);
    }
    if hud.mode.shows(crate::daily_reward::Part::RightButtons) {
        draw_purse(c, res, hud, v);
    }
    if hud.inventory_open && !hud.menu_open {
        let inv_rect = |mut r: [f32; 4]| {
            r[1] += hud.inventory_y - 452.;
            if r[0] == INV_GRID_X && r[2] == INV_GRID_W {
                r[3] = (1152. - r[1]).max(0.);
            }
            rect(v, r)
        };
        let lowered = hud.inventory_y + 186. >= 1152.;
        let handle = inv_rect([681., if lowered { 455. } else { 452. }, 176., 38.]);
        if hud.mode.shows(crate::daily_reward::Part::InventoryHandle) {
            image(
                c,
                res,
                if lowered {
                    "interface/handle_up.rttex"
                } else {
                    "interface/handle_down.rttex"
                },
                handle,
            );
            hit(c, handle, Action::ToggleInventory);
        }
        hud_panel(c, res, inv_rect([513., 488., 510., 150.]), true);
        for (i, id) in hud.quick.iter().enumerate() {
            slot(
                c,
                res,
                db,
                inventory,
                textures,
                *id,
                inv_rect([528. + 120. * i as f32, 503., 120., 120.]),
                true,
            );
        }
        let r = inv_rect([INV_GRID_X, 638., INV_GRID_W, 514.]);
        panel(c, res, r, [36, 99, 116, 192], sx);
        // Screenshot's subtle diagonal panel shading; layout is independent of map art.
        c.clip = Some(Rect {
            x: r.x + 10. * sx,
            y: r.y + 10. * sy,
            w: r.w - 20. * sx,
            h: r.h - 20. * sy,
        });
        for row in 0..r.h as i32 {
            for stripe in -12..30 {
                c.rect(
                    Rect {
                        x: r.x + stripe as f32 * 48. * sx - row as f32,
                        y: r.y + row as f32,
                        w: 20. * sx,
                        h: 1.,
                    },
                    [100, 160, 180, 8],
                );
            }
        }
        c.clip = None;
        let ids = [18, 32]
            .into_iter()
            .filter(|id| inventory.quantity(*id) > 0)
            .chain(
                inventory
                    .listed()
                    .into_iter()
                    .filter(|id| *id != 18 && *id != 32 && inventory.quantity(*id) > 0),
            )
            .collect::<Vec<_>>();
        let capacity = (inventory.capacity as usize).max(ids.len()).min(65536);
        let last_row = hud.last_bag_row(inventory);
        let first = hud.bag_row.min(last_row);
        // Rows slide under the panel's edges, and only what shows of a slot can be touched.
        let window = rect(v, { let w = hud.bag_window(); [w.x, w.y, w.w, w.h] });
        c.clip = Some(window);
        let hits = c.hits.len();
        for i in first as usize * INV_COLUMNS..capacity {
            let top = 662. + BAG_ROW * ((i / INV_COLUMNS) as f32 - first);
            if top + hud.inventory_y - 452. >= 1152. {
                break;
            }
            let id = ids.get(i).copied();
            slot(
                c,
                res,
                db,
                inventory,
                textures,
                id,
                inv_rect([
                    INV_GRID_X + 14. + 120. * (i % INV_COLUMNS) as f32,
                    top,
                    120.,
                    120.,
                ]),
                false,
            );
        }
        c.clip = None;
        for hit in &mut c.hits[hits..] {
            let (top, bottom) = (hit.rect.y.max(window.y), (hit.rect.y + hit.rect.h).min(window.y + window.h));
            (hit.rect.y, hit.rect.h) = (top, bottom - top);
        }
        let mut n = 0;
        c.hits.retain(|hit| {
            n += 1;
            n <= hits || hit.rect.h > 0.
        });
        panel(
            c,
            res,
            inv_rect([
                INV_MENU_X,
                638.,
                INV_MENU_W,
                if inventory.favourite_limit.is_some() { 534.6 } else { 450. },
            ]),
            [36, 99, 116, 192],
            sx,
        );
        // 5.63 140770560 labels the TEXT_FAV button: FAV (disabled) without a known
        // selected item, otherwise UNFAV for a favourite and FAV for the rest. The button
        // only exists here once the server sent OnSendFavItemsList. Its position in this
        // panel is ours; the 5.63 inventory geometry has not been recovered.
        let fav_label = if inventory.favourites.contains(&inventory.selected) {
            "UNFAV"
        } else {
            "FAV"
        };
        let mut buttons = vec![
            (if inventory.supporter { "RECYCLE" } else { "TRASH" }, Action::InventoryTrash),
            ("STORE", Action::InventoryStore),
            ("DROP", Action::InventoryDrop),
            ("INFO", Action::InventoryInfo),
        ];
        if inventory.favourite_limit.is_some() {
            buttons.push((fav_label, Action::InventoryFavourite));
        }
        for (i, (label, a)) in buttons.into_iter().enumerate()
        {
            let r = inv_rect([
                INV_MENU_X + INV_MENU_PAD,
                638. + INV_MENU_PAD + INV_MENU_STEP * i as f32,
                INV_MENU_BUTTON[0],
                INV_MENU_BUTTON[1],
            ]);
            c.nine_slice(
                res.tex("game/gui_box_upwhite.rttex"),
                r,
                [135, 184, 204, 255],
                8. * sx,
            );
            centered(
                c,
                res,
                label,
                Rect {
                    y: r.y + 12. * sy,
                    ..r
                },
                32. * sy,
                WHITE,
                false,
            );
            hit(c, r, a);
        }
        if let Some(bar) = hud.bag_bar(inventory) {
            bar.draw(c, v);
        }
        if !lowered && first > 0.01 {
            let r = inv_rect([528., 457., 90., 28.]);
            centered(c, res, "Prev", r, 24. * sy, WHITE, false);
            hit(c, r, Action::InventoryPage(-1));
        }
        if !lowered && first + 0.01 < last_row {
            let r = inv_rect([885., 457., 120., 28.]);
            centered(c, res, "Next", r, 24. * sy, WHITE, false);
            hit(c, r, Action::InventoryPage(1));
        }
    } else {
        if !hud.menu_open {
            let handle = rect(v, [732., 952., 72., 50.]);
            image(c, res, "interface/handle_up.rttex", handle);
            hit(c, handle, Action::ToggleInventory);
            hud_panel(c, res, rect(v, [513., 1002., 510., 150.]), true);
            for (i, id) in hud.quick.iter().enumerate() {
                slot(
                    c,
                    res,
                    db,
                    inventory,
                    textures,
                    *id,
                    rect(v, [528. + 120. * i as f32, 1017., 120., 120.]),
                    true,
                );
            }
        }
    }
    if hud.menu_open {
        c.rect(
            Rect {
                x: 0.,
                y: 0.,
                w: v[0],
                h: v[1],
            },
            [0, 0, 0, 150],
        );
        c.hits.clear();
        let p = rect(v, [235., 104., 1088., 694.]);
        c.rect(p, [30, 98, 124, 160]);
        frame(
            c,
            res.tex("game/gui_box_white.rttex"),
            p,
            [135, 184, 204, 255],
            sx,
        );
        let mut rows = vec![
            ("Exit World", Action::LeaveWorld),
            ("Respawn", Action::WorldRespawn),
            ("Options", Action::WorldOptions),
            if hud.has_grow_id {
                ("Store", Action::InventoryStore)
            } else {
                ("Get GrowID (`5It's free!``)", Action::WorldGrowId)
            },
        ];
        if hud.hides_exit {
            rows.remove(0);
        }
        if hud.offers_security {
            rows.push((crate::guide_popups::SECURE_LABEL, Action::SecureAccount));
        }
        if hud.authenticated {
            rows.push(("Logout", Action::Logout));
        }
        rows.push(("Back", Action::WorldMenuBack));
        let row_count = rows.len();
        let spacing = if row_count > 6 { 88. } else if row_count > 5 { 100. } else { 123. };
        let row_height = if row_count > 6 { 80. } else if row_count > 5 { 90. } else { 105. };
        for (i, (label, a)) in rows.into_iter().enumerate() {
            let r = rect(v, [260., 130. + spacing * i as f32, 1018., row_height]);
            if matches!(a, Action::WorldGrowId) {
                let height = 108. * sy;
                let scale = height / res.big.line_height as f32;
                let parts = [
                    ("Get GrowID (", WHITE),
                    ("It's free!", [239, 93, 213, 255]),
                    (")", WHITE),
                ];
                let width = parts
                    .iter()
                    .map(|(t, _)| res.big.text_width(t, scale))
                    .sum::<f32>();
                let mut x = r.x + (r.w - width) * 0.5;
                for (text, color) in parts {
                    c.label(res, text, x, r.y, height, color, true);
                    x += res.big.text_width(text, scale);
                }
            } else {
                centered(
                    c,
                    res,
                    label,
                    r,
                    if row_count > 5 { 96. } else { 108. } * sy,
                    WHITE,
                    true,
                );
            }
            hit(c, r, a);
        }
        let r = rect(v, [550., 1054., 434., 76.]);
        c.nine_slice(
            res.tex("game/gui_box_upwhite.rttex"),
            r,
            [135, 184, 204, 255],
            8. * sx,
        );
        centered(
            c,
            res,
            &format!("Current World: {world_name}"),
            Rect {
                y: r.y + 9. * sy,
                ..r
            },
            54. * sy,
            [0, 0, 0, 255],
            false,
        );
    }
    draw_selection_labels(c, res, hud);
}

fn draw_selection_labels(c: &mut Canvas, res: &Resources, hud: &Hud) {
    let height = c.height as f32 / 24.;
    let font = if height > res.normal.line_height as f32 {
        &res.big
    } else {
        &res.normal
    };
    let scale = height / font.line_height as f32;
    let padding = (c.width as f32 * 10.) as i32 as f32 / 1024.;
    for label in &hud.selection_labels {
        let alpha = label.alpha(hud.selection_clock);
        if alpha <= 0. {
            continue;
        }
        let width = font.text_width(&label.text, scale);
        let text_height = font.text_height(&label.text, scale);
        let anchor = [
            label.anchor[0] * c.width as f32 / 1536.,
            label.anchor[1] * c.height as f32 / 1152.,
        ];
        let x = (anchor[0] - width * 0.5)
            .max(0.)
            .min((c.width as f32 - width).max(0.));
        let y = anchor[1] - text_height - (c.height as f32 * 30.) as i32 as f32 / 768.;
        c.rect(
            Rect {
                x: x - padding,
                y: y - padding,
                w: width + padding * 2.,
                h: text_height + padding * 2.,
            },
            [0, 0, 0, (180. * alpha) as u8],
        );
        c.text_with_shadow(
            font,
            &label.text,
            x,
            y,
            scale,
            [255, 255, 255, (255. * alpha) as u8],
            Some(([0, 0, 0, 180], [2., 2.])),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scroll_tracks_clamp_and_history_stays_anchored() {
        let mut hud = Hud::default();
        let mut bag = Inventory::default();
        assert!(hud.history_bar(5).is_none());
        hud.history_changed(24, 1);
        assert_eq!(hud.history_offset, 0);
        assert!(hud.scroll_pointer(&bag, 24, [1380., 15.], true));
        assert_eq!(hud.history_offset, 19);
        assert!(hud.scroll_pointer(&bag, 24, [0., 400.], false));
        assert_eq!(hud.history_offset, 0);
        hud.stop_scroll();
        hud.scroll_history(24, 4);
        hud.history_changed(25, 1);
        assert_eq!(hud.history_offset, 5);
        // A message of three rows keeps the view where it was too.
        hud.history_changed(28, 3);
        assert_eq!(hud.history_offset, 8);
        hud.scroll_history(25, -3);
        bag.capacity = 100;
        // The bag track sits 32 left of the 5.63 grid edge; 100 slots in 9 columns.
        assert!(hud.scroll_pointer(&bag, 25, [1240., 1140.], true));
        assert!((hud.bag_row - (12. - 490. / 120.)).abs() < 1e-3);
        assert!(hud.scroll_pointer(&bag, 25, [0., 0.], false));
        assert_eq!(hud.bag_row, 0.);
        hud.stop_scroll();
        assert!(!hud.scroll_pointer(&bag, 25, [1240., 900.], false));
    }

    #[test]
    fn closed_console_retains_resize_when_inventory_opens() {
        let mut hud = Hud::default();
        hud.console_y = 310.;
        hud.toggle_panel(Action::ToggleConsole);
        hud.toggle_panel(Action::ToggleInventory);
        hud.toggle_panel(Action::ToggleInventory);
        hud.toggle_panel(Action::ToggleConsole);
        assert_eq!(hud.console_bottom(), 310.);
    }

    #[test]
    fn long_balance_and_chat_stay_visible_and_paging_clears_slots() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
        let res = Resources::load(&root).unwrap();
        let (_, db, _) = crate::avatar::tests::scene();
        let mut bag = Inventory::default();
        bag.capacity = 80;
        let mut hud = Hud::default();
        hud.chat_open = true;
        hud.chat_text = "W".repeat(120);
        hud.gems = u64::MAX;
        for (w, h) in [(1536, 1152), (1280, 720), (480, 800)] {
            let mut c = Canvas::new(w, h);
            draw(&mut c, &res, &bag, &db, &hud, "", &[], &HashMap::new());
            let hit = |action| c.hits.iter().find(|h| h.action == action).unwrap().rect;
            let store = hit(Action::GemStore);
            assert!(store.x > 0. && store.x < w as f32 * 0.9);
            let next = hit(Action::InventoryPage(1));
            assert!(next.y + next.h < h as f32 * 662. / 1152.);
            let field = hit(Action::WorldChat);
            let x = (field.x + field.w).ceil() as usize - 1;
            let y = field.y.ceil() as usize + 2;
            let offset = (y * w as usize + x) * 4;
            assert_eq!(&c.pixels[offset..offset + 3], &[252, 230, 186]);
        }
    }

    /// Catalog whose item types (`action`) match the 5.63 quick-slot exclusions.
    fn quick_db() -> crate::items::ItemDatabase {
        let mut db = crate::hazards::tests::database(10000);
        for (id, kind) in [
            (2, 17), (4, 17), (6, 17), (8, 17), (10, 17), (18, 0), (32, 1), (40, 20),
            (42, 107), (44, 37), (46, 114), (48, 129), (50, 64), (52, 44), (6336, 17),
            (980, 17), (9186, 17),
        ] {
            db.records[id].action = kind;
        }
        db
    }
    fn stocked(ids: &[u16]) -> crate::inventory::Inventory {
        let mut inventory = crate::inventory::Inventory { ready: true, ..Default::default() };
        for &id in ids {
            inventory.stacks.insert(id, crate::inventory::Stack { amount: 1, flags: 0 });
            inventory.order.push(id);
        }
        inventory
    }

    #[test]
    fn tools_share_the_first_slot() {
        let db = quick_db();
        let mut hud = Hud::default();
        for id in [2, 4, 6, 32, 18, 32] {
            hud.selected(id, Some(&db));
        }
        assert_eq!(hud.quick, [Some(32), Some(2), Some(4), Some(6)]);
        // 5.63 140688b10: the weapon icon 9638 also takes slot 0.
        hud.selected(9638, Some(&db));
        assert_eq!(hud.quick[0], Some(9638));
    }
    #[test]
    fn quick_slots_skip_excluded_items() {
        let db = quick_db();
        let mut hud = Hud::default();
        hud.quick = [Some(18), None, None, None];
        for id in [0, 112, 12250, 980, 9186, 40, 42, 6336, 44, 46, 48, 50] {
            hud.selected(id, Some(&db));
        }
        assert_eq!(hud.quick, [Some(18), None, None, None]);
    }
    #[test]
    fn quick_slots_fill_1_to_3_then_shift_oldest_out() {
        let db = quick_db();
        let mut hud = Hud::default();
        hud.quick = [None, None, None, None];
        for id in [2, 4, 6] {
            hud.selected(id, Some(&db));
        }
        // Slot 0 belongs to the tools; a non-tool never takes it.
        assert_eq!(hud.quick, [None, Some(2), Some(4), Some(6)]);
        // Already slotted: nothing moves.
        hud.selected(4, Some(&db));
        assert_eq!(hud.quick, [None, Some(2), Some(4), Some(6)]);
        // Full: 1 <- 2 <- 3 and the new item goes to 3.
        hud.selected(8, Some(&db));
        assert_eq!(hud.quick, [None, Some(4), Some(6), Some(8)]);
        // A gap in 1-3 is filled first.
        hud.quick[2] = None;
        hud.selected(10, Some(&db));
        assert_eq!(hud.quick, [None, Some(4), Some(10), Some(8)]);
    }
    #[test]
    fn used_up_stack_leaves_every_quick_slot() {
        let db = quick_db();
        let mut inventory = stocked(&[18, 2, 4]);
        let mut hud = Hud::default();
        hud.quick = [Some(18), Some(2), Some(4), None];
        inventory.remove(2, 1).unwrap();
        hud.sync_quick_slots(&mut inventory, Some(&db));
        assert_eq!(hud.quick, [Some(18), None, Some(4), None]);
        assert!(inventory.quick_events.is_empty());
        // A partial removal leaves the slot alone.
        inventory.stacks.get_mut(&4).unwrap().amount = 3;
        inventory.remove(4, 1).unwrap();
        hud.sync_quick_slots(&mut inventory, Some(&db));
        assert_eq!(hud.quick, [Some(18), None, Some(4), None]);
    }
    #[test]
    fn pickup_updates_quick_slots() {
        let db = quick_db();
        let mut inventory = stocked(&[18]);
        let mut hud = Hud::default();
        inventory.pick_up(6, 1, &db).unwrap();
        inventory.pick_up(40, 1, &db).unwrap(); // clothes stay out
        hud.sync_quick_slots(&mut inventory, Some(&db));
        assert_eq!(hud.quick, [Some(18), Some(6), None, None]);
    }
    #[test]
    fn packet_40_offers_an_item_to_the_first_empty_slot_except_clothes() {
        // 5.63 ProcessTankUpdatePacket case 40 (140565ebd).
        let db = quick_db();
        let mut inventory = stocked(&[18]);
        let mut hud = Hud::default();
        hud.quick = [Some(18), Some(2), None, None];
        inventory.offer_quick_slot(40); // clothes
        inventory.offer_quick_slot(6);
        inventory.offer_quick_slot(10);
        inventory.offer_quick_slot(4); // no empty slot left
        hud.sync_quick_slots(&mut inventory, Some(&db));
        assert_eq!(hud.quick, [Some(18), Some(2), Some(6), Some(10)]);
    }
    #[test]
    fn snapshot_drops_missing_items_then_refills_blanks() {
        let db = quick_db();
        let mut hud = Hud::default();
        hud.quick = [Some(18), Some(4), Some(8), Some(2)];
        // Snapshot without 4 and 8. List order: 18 (type 0), 32 (type 1), 40 clothes,
        // 42 artifact, 52 (type 44), 2 already slotted, then 6 and 10.
        let mut inventory = stocked(&[18, 32, 40, 42, 52, 2, 6, 10]);
        inventory.quick_events.push(crate::inventory::QuickSlotEvent::Snapshot);
        hud.sync_quick_slots(&mut inventory, Some(&db));
        assert_eq!(hud.quick, [Some(18), Some(6), Some(10), Some(2)]);
        // An empty slot 0 is not refilled by the tools (types 0 and 1 are skipped).
        hud.quick = [None, None, None, None];
        let mut inventory = stocked(&[18, 32, 2]);
        inventory.quick_events.push(crate::inventory::QuickSlotEvent::Snapshot);
        hud.sync_quick_slots(&mut inventory, Some(&db));
        assert_eq!(hud.quick, [Some(2), None, None, None]);
    }
    #[test]
    fn selected_item_label_has_native_rarity_and_fade_schedule() {
        let (_, db, _) = crate::avatar::tests::scene();
        let mut item = db.records[0].clone();
        item.name = b"Bedrock".to_vec();
        item.rarity = 1;
        let mut hud = Hud::default();
        hud.show_selection(&item, [900., 503.], 10.);
        assert_eq!(hud.selection_labels[0].text, "Bedrock (Rarity: `$1``)");
        let label = &hud.selection_labels[0];
        assert_eq!(label.alpha(10.), 0.);
        assert!((label.alpha(10.15) - 0.5).abs() < 0.0001);
        assert_eq!(label.alpha(10.3), 1.);
        assert_eq!(label.alpha(12.), 1.);
        assert!((label.alpha(12.25) - 0.5).abs() < 0.0001);
        item.rarity = 999;
        hud.show_selection(&item, [400., 662.], 12.);
        assert_eq!(hud.selection_labels[1].text, "Bedrock");
        hud.advance_selection(12.5);
        assert_eq!(hud.selection_labels.len(), 1);
        hud.advance_selection(14.5);
        assert!(hud.selection_labels.is_empty());
    }
    #[test]
    fn selection_base_name_uses_verified_seed_family_flag_and_retains_specific_block_name() {
        let (_, db, _) = crate::avatar::tests::scene();
        let mut item = db.records[0].clone();
        item.name = b"Specific Hat Seed".to_vec();
        item.id = 0x247;
        assert_eq!(selection_base_name(&item), "Specific Hat Seed");
        item.flags = 0x800;
        assert_eq!(selection_base_name(&item), "Wizard Hat Seed");
        item.id = 0x246;
        assert_eq!(selection_base_name(&item), "Specific Hat Seed");
        item.id = 0x16df;
        assert_eq!(selection_base_name(&item), "Guild Flag - Arrow Seed");
        item.id = 0x171b;
        assert_eq!(selection_base_name(&item), "Guild Flag - Shield Seed");
        item.id = 0x20c9;
        assert_eq!(selection_base_name(&item), "Mutant Mixers Seed");
        item.id = 0x2e07;
        assert_eq!(selection_base_name(&item), "Gummy Bear Block Seed");
        item.id = 0x3407;
        assert_eq!(selection_base_name(&item), "Denim Seed");
        item.id = 0x3409;
        assert_eq!(selection_base_name(&item), "WHAT!?!");
        item.id = 1;
        assert_eq!(selection_base_name(&item), "WHAT!?!");
    }
    #[test]
    fn original_fonts_render_rarity_and_background_fading_together() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
        if !root.join("items.dat").is_file() {
            return;
        }
        let res = Resources::load(&root).unwrap();
        let db =
            ItemDatabase::parse_network(&std::fs::read(root.join("items.dat")).unwrap()).unwrap();
        let mut hud = Hud::default();
        hud.show_selection(&db.records[8], [940., 503.], 0.);
        let mut images = Vec::new();
        for age in [0., 0.15, 0.3, 2.25, 2.5] {
            hud.advance_selection(age);
            let mut image = Canvas::new(1536, 1152);
            image.fill([96, 215, 242, 255]);
            draw_selection_labels(&mut image, &res, &hud);
            images.push(image);
        }
        assert_eq!(images[0].pixels, images[4].pixels);
        assert_ne!(images[0].pixels, images[1].pixels);
        assert_ne!(images[1].pixels, images[2].pixels);
        assert_eq!(images[1].pixels, images[3].pixels);
        std::fs::create_dir_all("target").unwrap();
        images[2]
            .write_png(std::path::Path::new("target/item-selection-popup.png"))
            .unwrap();
    }
    #[test]
    fn panel_click_drag_release_and_overlap() {
        let mut h = Hud::default();
        h.begin_panel_drag(Action::ToggleInventory, [768., 470.], 0.);
        assert!(h.inventory_open); // Press captures, release toggles.
        h.end_panel_drag(0.1);
        assert!(!h.inventory_open);
        h.begin_panel_drag(Action::ToggleInventory, [768., 1130.], 1.);
        h.move_panel_drag([768., 810.]);
        h.end_panel_drag(1.1);
        assert!(h.inventory_open); // Fast drag must not toggle on release.
        assert_eq!(h.inventory_y, 800.);
        assert_eq!(edges([1536., 1152.], &h), [986., 226.]);
        assert!(!blocks_point([1536., 1152.], &h, [100., 900.]));
        assert!(blocks_point([1536., 1152.], &h, [100., 1000.]));

        h.begin_panel_drag(Action::ToggleConsole, [770., 240.], 2.);
        h.move_panel_drag([100., 1240.]); // Pointer can leave the original handle.
        assert_eq!(h.console_y, 1152. * 0.6);
        h.move_panel_drag([100., 1230.]); // Reversal at clamp responds immediately.
        assert_eq!(h.console_y, 1152. * 0.6 - 10.);
        h.end_panel_drag(2.5);
        assert!(h.console_open);
        h.begin_panel_drag(Action::ToggleInventory, [768., 810.], 3.);
        h.move_panel_drag([768., -500.]);
        h.end_panel_drag(3.5);
        assert_eq!(h.inventory_y, 452.);
        assert_eq!(h.console_y, 376.);
        assert!(h.inventory_open);

        h.begin_panel_drag(Action::ToggleInventory, [768., 470.], 4.);
        h.move_panel_drag([768., 2000.]);
        h.end_panel_drag(4.5);
        assert!(!h.inventory_open);
        h.toggle_panel(Action::ToggleInventory);
        assert_eq!(h.inventory_y, 452.);
        assert!(h.inventory_open);
        h.begin_panel_drag(Action::ToggleConsole, [770., 390.], 5.);
        h.move_panel_drag([770., -1000.]);
        h.end_panel_drag(5.5);
        assert!(!h.console_open);
        h.toggle_panel(Action::ToggleConsole);
        assert_eq!(h.console_y, 226.);
    }
    #[test]
    fn long_stationary_press_does_not_toggle_panels() {
        let mut h = Hud::default();
        for action in [Action::ToggleInventory, Action::ToggleConsole] {
            h.begin_panel_drag(action, [768., 470.], 0.);
            h.move_panel_drag([770., 471.]);
            h.end_panel_drag(0.2);
        }
        assert!(h.inventory_open && h.console_open);
    }
    #[test]
    fn scrolling_reaches_last_row_at_different_panel_heights() {
        let mut hud = Hud::default();
        let mut bag = Inventory::default();
        // 9 columns (5.63 GetGUIItemsPerRow at 1024x768): 101 slots are 12 rows.
        bag.capacity = 101;
        // The last row ends 10 above the bottom.
        assert_eq!(hud.last_bag_row(&bag), 12. - 490. / 120.);
        hud.inventory_y = 800.;
        assert_eq!(hud.last_bag_row(&bag), 12. - 142. / 120.);
        hud.inventory_y = 1120.;
        assert_eq!(hud.last_bag_row(&bag), 11.);
        bag.capacity = 9;
        assert_eq!(hud.last_bag_row(&bag), 0.);
    }
    #[test]
    fn available_original_hud_art_and_modal_hit_capture() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
        if !root.join("items.dat").is_file() {
            return;
        }
        let db =
            ItemDatabase::parse_network(&std::fs::read(root.join("items.dat")).unwrap()).unwrap();
        let res = Resources::load(&root).unwrap();
        let (mut world, _, mut p) = crate::avatar::tests::scene();
        world.width = 100;
        world.height = 60;
        world.tiles = vec![
            crate::world::Tile {
                component: None,
                foreground: 0,
                background: 0,
                parent: 0,
                flags: 0,
                extra: None,
                damage: Default::default(),
                received_at: std::time::Duration::ZERO,
                effect_timer: std::time::Duration::ZERO,
                popped_until: std::time::Duration::ZERO,
            };
            6000
        ];
        for t in &mut world.tiles[2500..] {
            t.foreground = 2;
            t.background = 14;
        }
        world.tiles[2450].foreground = 6;
        world.tiles[2550].foreground = 8;
        p.position = [1600., 770.];
        p.name = "SolidSmile".into();
        let mut players = crate::avatar::Players::default();
        players.zoom = 3.;
        players.local_id = Some(1);
        players.actors.insert(1, p);
        let mut inventory = Inventory::default();
        inventory.ready = true;
        inventory.capacity = 16;
        for id in [18, 32] {
            inventory.stacks.insert(
                id,
                crate::inventory::Stack {
                    amount: 1,
                    flags: 0,
                },
            );
        }
        let mut renderer = crate::world_view::WorldRenderer::default();
        renderer.load(&world, &db, &root, &root).unwrap();
        renderer
            .load_inventory(&inventory, &db, &root, &root)
            .unwrap();
        let output =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("validation/hud-reference");
        std::fs::create_dir_all(&output).unwrap();
        let console = vec![
            "Located server, connecting...".into(),
            "Logging on [SolidSmile]...".into(),
        ];
        let mut hud = Hud::default();
        let history: Vec<_> = (1..=24)
            .map(|i| format!("Message {i:02}   |   Inventory test session"))
            .collect();
        let mut bag = inventory.clone();
        bag.capacity = 100;
        let mut preview = Canvas::new(1536, 1152);
        renderer.draw_with_hud(
            &mut preview, &res, &world, &db, &players, &bag, &hud, &history,
        );
        preview.write_png(&output.join("scroll-latest.png")).unwrap();
        let mut older = hud.clone();
        older.scroll_history(history.len(), 10);
        older.bag_row = 3.4;
        renderer.draw_with_hud(
            &mut preview, &res, &world, &db, &players, &bag, &older, &history,
        );
        preview.write_png(&output.join("scroll-older.png")).unwrap();
        let mut c = Canvas::new(1536, 1152);
        renderer.draw_with_hud(
            &mut c, &res, &world, &db, &players, &inventory, &hud, &console,
        );
        assert!(c.hits.iter().any(|h| h.action == Action::WorldMenu));
        assert!(c.hits.iter().any(|h| h.action == Action::WorldSocial));
        assert!(
            c.hits
                .iter()
                .any(|h| h.action == Action::GemStore && h.rect.contains(1495., 445.))
        );
        assert!(c.hits.iter().any(|h| h.action == Action::SelectItem(32)));
        c.write_png(&output.join("inventory.png")).unwrap();
        hud.chat_open = true;
        hud.chat_text = "hello world".into();
        c.hits.clear();
        renderer.draw_with_hud(
            &mut c, &res, &world, &db, &players, &inventory, &hud, &console,
        );
        assert!(!c.hits.iter().any(|h| h.action == Action::SendChat));
        assert!(
            c.hits
                .iter()
                .any(|h| h.action == Action::WorldChat && h.rect.y == 178. && h.rect.w == 1372.)
        );
        assert!(
            c.hits
                .iter()
                .any(|h| h.action == Action::ToggleConsole && h.rect.y == 226.)
        );
        assert!(blocks_point([1536., 1152.], &hud, [400., 700.]));
        c.write_png(&output.join("chat.png")).unwrap();
        for bottom in [0., 300., 650.] {
            hud.console_y = bottom;
            c.hits.clear();
            renderer.draw_with_hud(
                &mut c, &res, &world, &db, &players, &inventory, &hud, &console,
            );
            let actual_bottom = hud.console_bottom();
            assert!(
                c.hits
                    .iter()
                    .any(|h| h.action == Action::WorldChat && h.rect.y == actual_bottom - 48.)
            );
            assert!(
                c.hits
                    .iter()
                    .any(|h| h.action == Action::ToggleConsole && h.rect.y == actual_bottom)
            );
            assert_eq!(edges([1536., 1152.], &hud)[1], actual_bottom);
        }
        hud.console_y = 226.;
        hud.chat_open = false;
        hud.inventory_y = 800.;
        hud.console_y = 300.;
        c.hits.clear();
        renderer.draw_with_hud(
            &mut c, &res, &world, &db, &players, &inventory, &hud, &console,
        );
        assert!(
            c.hits
                .iter()
                .any(|h| h.action == Action::ToggleInventory && h.rect.y == 800.)
        );
        assert!(
            c.hits
                .iter()
                .any(|h| h.action == Action::ToggleConsole && h.rect.y == 300.)
        );
        assert!(
            c.hits
                .iter()
                .any(|h| h.action == Action::SelectItem(32) && h.rect.y == 1010.)
        );
        let screen = [400., 700.];
        let camera = crate::world_view::WorldRenderer::camera_with_hud(
            &world,
            &db,
            &players,
            [1536., 1152.],
            &hud,
        );
        let expected = [
            ((camera.origin[0] + screen[0] / camera.zoom) / 32.).floor() as i32,
            ((camera.origin[1] + screen[1] / camera.zoom) / 32.).floor() as i32,
        ];
        assert_eq!(
            crate::world_view::WorldRenderer::target_with_hud(
                &world,
                &db,
                &players,
                [1536., 1152.],
                screen,
                &hud
            ),
            Some(expected)
        );
        c.write_png(&output.join("dragged-panels.png")).unwrap();
        hud = Hud::default();
        hud.menu_open = true;
        c.hits.clear();
        renderer.draw_with_hud(
            &mut c, &res, &world, &db, &players, &inventory, &hud, &console,
        );
        assert!(
            !c.hits
                .iter()
                .any(|h| matches!(h.action, Action::SelectItem(_)))
        );
        for action in [
            Action::LeaveWorld,
            Action::WorldRespawn,
            Action::WorldOptions,
            Action::WorldGrowId,
            Action::WorldMenuBack,
        ] {
            assert!(c.hits.iter().any(|h| h.action == action));
        }
        c.write_png(&output.join("menu.png")).unwrap();
    }
    #[test]
    fn hud_blocks_panels_and_modal_but_preserves_world_gap() {
        let mut h = Hud::default();
        let v = [1536., 1152.];
        assert!(blocks_point(v, &h, [100., 750.]));
        assert!(blocks_point(v, &h, [1450., 80.]));
        assert!(!blocks_point(v, &h, [400., 350.]));
        h.inventory_open = false;
        assert!(!blocks_point(v, &h, [100., 750.]));
        h.menu_open = true;
        assert!(blocks_point(v, &h, [400., 350.]));
        assert_eq!(edges(v, &h), [1152., 40.]);
    }

    #[test]
    fn inventory_geometry_matches_the_5_63_formulas_at_1024x768() {
        // 5.63 14076b680 + GetGUIItemsPerRow: scale 2 at 1024x768 (tool 64, padding 16).
        let (tool, pad) = (64f32, 16f32);
        let scroll = 1024. * 0.83 - 55.;
        let columns = ((scroll - pad) / (tool + pad)) as usize;
        assert_eq!(columns, INV_COLUMNS);
        let width = (tool + pad) * columns as f32 + pad + 20.;
        assert_eq!(width * 1.5, INV_GRID_W);
        assert_eq!(INV_GRID_X + INV_GRID_W, INV_MENU_X);
        // Dump globals: menuRectSize 116 x 356.4, menuButtonSize 80 x 38.4.
        assert_eq!(INV_MENU_W, 174.);
        assert!((INV_MENU_PAD * 2. + INV_MENU_BUTTON[1] + 5. * INV_MENU_STEP - 356.4 * 1.5).abs() < 0.01);
        // 50 slots in 9 columns are 6 rows; four and the bottom margin show at the default height.
        let bag = Inventory { capacity: 50, ..Default::default() };
        assert_eq!(Hud::default().last_bag_row(&bag), 6. - 490. / 120.);
    }
}
