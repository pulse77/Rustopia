// SPDX-License-Identifier: MIT
//! The World Lock Bank: what the player keeps there, what running auctions hold back, and the
//! window that adds or withdraws World Locks. 5.63: routes `140b45a5d` and `140b45ae5`, window
//! `140c0ad70`, page request `140c0b680`, reply `140c0b330` (format `140605020`,
//! `140605480`), Back `140c0a510`; amount window: typing `140c04890`, room `140c04de0` ->
//! `140685730`, Add `140c05c80`, Withdraw `140c05de0`. Sizes, texts and colours follow the
//! installed `WorldLockStoragePopup` and `WorldLockStorageDepositWitdraw` files, in dp.
//!
//! These move the player's World Locks, so this is every text the windows send (type 2):
//! - `action|worldlock_storage_getpage`, `pageIndex|n`: when the main window is shown, also
//!   when the amount window over it closes. Not below page -1.
//! - `action|worldlock_storage_modify_amount`, `amount|n`, `type|1` to add, `type|-1` to
//!   withdraw: from the button of the amount window only, and only for an allowed amount.
//! - `action|wrench`, `|netid|n`: from Back, when the window was opened from the own profile.
//!
//! "Go To World" joins like any other world change. The server alone changes the balance; the
//! windows show its last reply.
use crate::{
    auction::{SHEET, time_left},
    auction_page::{Do, Icon, Scene, Scroll, trim},
    inventory::Inventory,
    items::ItemDatabase,
    network::wire::Variant,
    render::{Canvas, Rect, Resources, WHITE},
    world::World,
};
use std::collections::BTreeMap;

/// Blue Gem Lock, Diamond Lock and World Lock with their worth.
const LOCKS: [(u16, i64); 3] = [(7188, 10_000), (1796, 100), (242, 1)];
/// What a backpack holds at most: 200 of each lock.
const MOST_LOCKS: i64 = 2_020_200;
/// The amount field's `maxlength`.
const AMOUNT_LENGTH: usize = 7;
/// Items with this flag do not count as locks in the backpack (WL always do).
const NOT_COUNTED: u16 = 0x400;
/// Rewrite resource policy, not a native limit.
const MOST_AUCTIONS: usize = 5000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Click {
    /// Swallows clicks on a window and the shade behind it.
    Nothing,
    /// The cross of the window on top.
    Close,
    Back,
    Add,
    Withdraw,
    /// The green button of the amount window.
    Confirm,
    Visit(usize),
}

/// What the windows need to know about the player.
#[derive(Clone, Copy)]
pub struct Owner<'a> {
    pub inventory: &'a Inventory,
    pub items: &'a ItemDatabase,
    pub world: Option<&'a World>,
    pub net_id: Option<i32>,
}

// ---- Locks and room ------------------------------------------------------------------------

/// The backpack's locks in World Locks.
pub fn backpack_locks(inventory: &Inventory, items: &ItemDatabase) -> i64 {
    let counted =
        |id: u16| id == 242 || items.records.get(usize::from(id)).is_none_or(|item| item.flags & NOT_COUNTED == 0);
    LOCKS.iter().filter(|lock| counted(lock.0)).map(|&(id, worth)| i64::from(inventory.quantity(id)) * worth).sum()
}

/// How many Blue Gem Locks, Diamond Locks and World Locks the server gives for an amount.
fn split(amount: i64) -> [i64; 3] {
    let blue = (amount / 10_000).min(200);
    let diamond = ((amount - blue * 10_000) / 100).min(200);
    [blue, diamond, amount - blue * 10_000 - diamond * 100]
}

/// `PlayerItems::CanFitAllTheseItems` (5.63 `140685730`). As in the game, an item the player
/// does not own takes a place even when none of it is asked for.
pub fn can_fit_all(inventory: &Inventory, items: &ItemDatabase, wanted: &[(u16, i64)]) -> bool {
    let mut sums: BTreeMap<u16, i64> = BTreeMap::new();
    for &(id, amount) in wanted.iter().filter(|(id, _)| *id != 0 && !crate::inventory::currency(*id)) {
        let sum = sums.entry(id).or_default();
        *sum = sum.saturating_add(amount);
    }
    let mut free = i64::from(inventory.capacity) - inventory.stacks.len() as i64;
    for (id, amount) in sums {
        let owned = i64::from(inventory.quantity(id));
        let most = items.records.get(usize::from(id)).map_or(0, |item| i64::from(item.max_amount));
        if owned.saturating_add(amount) > most {
            return false;
        }
        free -= i64::from(owned == 0);
    }
    free >= 0
}

fn fits(owner: &Owner, amount: i64) -> bool {
    let parts = split(amount);
    let wanted: [(u16, i64); 3] = std::array::from_fn(|i| (LOCKS[i].0, parts[i]));
    can_fit_all(owner.inventory, owner.items, &wanted)
}

// ---- The reply -----------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
struct Listing {
    item: i32,
    locked: i64,
    end: i64,
    world: String,
}

/// The parts of MessagePack a reply can hold.
#[derive(Debug, PartialEq)]
enum Value {
    Int(i64),
    Text(Vec<u8>),
    List(Vec<Value>),
    Other,
}

impl Value {
    fn read(bytes: &mut &[u8], depth: usize) -> Result<Self, String> {
        fn take<'a>(bytes: &mut &'a [u8], count: usize) -> Result<&'a [u8], String> {
            let (head, rest) = bytes.split_at_checked(count).ok_or("reply is cut off")?;
            *bytes = rest;
            Ok(head)
        }
        fn number(bytes: &mut &[u8], count: usize) -> Result<u64, String> {
            Ok(take(bytes, count)?.iter().fold(0, |value, &byte| value << 8 | u64::from(byte)))
        }
        if depth == 0 {
            return Err("reply is nested too deeply".into());
        }
        let kind = take(bytes, 1)?[0];
        let length = |bytes: &mut &[u8], power: u8| number(bytes, 1 << power).map(|n| n as usize);
        let (text, list) = match kind {
            0x00..=0x7f => return Ok(Self::Int(kind.into())),
            0xe0..=0xff => return Ok(Self::Int((kind as i8).into())),
            0xc0 | 0xc2 | 0xc3 => return Ok(Self::Other),
            0xca | 0xcb => {
                take(bytes, 4 << (kind - 0xca))?;
                return Ok(Self::Other);
            }
            0xcc..=0xcf => {
                let value = number(bytes, 1 << (kind - 0xcc))?;
                return i64::try_from(value).map(Self::Int).map_err(|_| "number too large".into());
            }
            0xd0..=0xd3 => {
                let bits = 8 << (kind - 0xd0);
                let value = number(bytes, bits / 8)?;
                // Shifted up and back, the sign spreads.
                return Ok(Self::Int((value << (64 - bits)) as i64 >> (64 - bits)));
            }
            0xa0..=0xbf => (Some(usize::from(kind & 0x1f)), None),
            0xc4..=0xc6 => (Some(length(bytes, kind - 0xc4)?), None),
            0xd9..=0xdb => (Some(length(bytes, kind - 0xd9)?), None),
            0x90..=0x9f => (None, Some(usize::from(kind & 0x0f))),
            0xdc | 0xdd => (None, Some(length(bytes, kind - 0xdc + 1)?)),
            _ => return Err(format!("unexpected type {kind:#x} in reply")),
        };
        if let Some(count) = text {
            return Ok(Self::Text(take(bytes, count)?.to_vec()));
        }
        // Every entry takes a byte at least, so a wrong count ends with the data.
        (0..list.unwrap_or(0)).map(|_| Self::read(bytes, depth - 1)).collect::<Result<_, _>>().map(Self::List)
    }
    fn list(&self) -> Result<&[Value], String> {
        if let Self::List(list) = self { Ok(list) } else { Err("reply without a list".into()) }
    }
    /// A field that is not there reads as 0.
    fn int(list: &[Value], index: usize) -> Result<i64, String> {
        match list.get(index) {
            None => Ok(0),
            Some(Self::Int(value)) => Ok(*value),
            Some(_) => Err(format!("field {index} is not a number")),
        }
    }
}

#[derive(Debug, Default, PartialEq)]
struct Reply {
    list: Vec<Listing>,
    deposited: i64,
    blocked: i64,
    next: i64,
}

fn read_reply(mut bytes: &[u8]) -> Result<Reply, String> {
    let value = Value::read(&mut bytes, 8)?;
    let fields = value.list()?;
    let mut list = Vec::new();
    for entry in fields.first().map_or(Ok(&[][..]), Value::list)?.iter().take(MOST_AUCTIONS) {
        let entry = entry.list()?;
        let world = match entry.get(3) {
            None => String::new(),
            Some(Value::Text(name)) => String::from_utf8_lossy(name).into_owned(),
            Some(_) => return Err("world name is not a text".into()),
        };
        let item = Value::int(entry, 0)? as i32;
        list.push(Listing { item, locked: Value::int(entry, 1)?, end: Value::int(entry, 2)?, world });
    }
    // Field 2 is a total that the game reads and does not show.
    Value::int(fields, 2)?;
    let (deposited, blocked) = (Value::int(fields, 1)?, Value::int(fields, 3)?);
    Ok(Reply { list, deposited, blocked, next: Value::int(fields, 4)? })
}

// ---- State ---------------------------------------------------------------------------------

/// The window that asks how many.
#[derive(Debug, Clone, Default, PartialEq)]
struct Amount {
    adding: bool,
    text: String,
    value: i64,
    /// The button may be used, as decided at the last key press.
    enabled: bool,
    fits: bool,
    scroll: Scroll,
}

impl Amount {
    fn open(adding: bool, bank: i64, owner: &Owner) -> Self {
        let locks = backpack_locks(owner.inventory, owner.items);
        let value = if adding { locks } else { (MOST_LOCKS - locks).min(bank) };
        let fits = fits(owner, value);
        let enabled = if adding { value <= locks } else { value <= bank && fits };
        Self { adding, text: value.to_string(), value, enabled, fits, scroll: Scroll::default() }
    }

    fn typed(&mut self, bank: i64, owner: &Owner) {
        let digits = self.text.trim_start();
        let end = digits.find(|c: char| !c.is_ascii_digit()).unwrap_or(digits.len());
        // Nothing, a minus or letters read as 0.
        self.value = digits[..end].parse().unwrap_or(0);
        self.fits = fits(owner, self.value);
        let most = if self.adding { backpack_locks(owner.inventory, owner.items) } else { bank };
        self.enabled = self.value > 0 && self.value <= most && (self.adding || self.fits);
    }

    fn ready(&self, bank: i64, locks: i64) -> bool {
        self.enabled && self.value <= if self.adding { locks } else { bank }
    }

    fn error(&self, bank: i64, locks: i64) -> Option<&'static str> {
        const INVALID: &str = "That's not a valid amount!";
        let most = if self.adding { locks } else { bank };
        if self.value > most {
            let text = if self.adding {
                "You don't have that many in your inventory!"
            } else {
                "You don't have that many in your account!"
            };
            return (self.value != 0).then_some(text);
        }
        if !self.adding && !self.fits {
            return Some(
                "You don't have enough space in your backpack to withdraw this! Please free some space and try again.",
            );
        }
        (!self.enabled).then_some(INVALID)
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Bank {
    from_profile: bool,
    /// The page the server named last; below -1 there are no more.
    page: i64,
    deposited: i64,
    blocked: i64,
    list: Vec<Listing>,
    scroll: Scroll,
    amount: Option<Amount>,
}

impl Bank {
    fn request(&self) -> Option<Do> {
        let page = self.page;
        (page >= -1).then(|| Do::Send(format!("action|worldlock_storage_getpage\npageIndex|{page}\n")))
    }
}

#[derive(Debug, Default)]
pub struct WorldLockStorage {
    bank: Option<Bank>,
}

impl WorldLockStorage {
    /// Opens the window for an OnDialogRequestRML name. Returns what to send, or nothing for
    /// any other name. The panel of a running auction uses the second name.
    pub fn open(&mut self, name: &[u8]) -> Option<Do> {
        let from_profile = match name {
            b"show_world_lock_storage" => true,
            b"show_world_lock_storage_from_panel" => false,
            _ => return None,
        };
        let bank = Bank {
            from_profile,
            page: -1,
            deposited: 0,
            blocked: 0,
            list: Vec::new(),
            scroll: Scroll::default(),
            amount: None,
        };
        self.bank.insert(bank).request()
    }

    /// A window covers the game.
    pub fn is_open(&self) -> bool {
        self.bank.is_some()
    }

    /// Without telling the server, as when a world is left.
    pub fn close(&mut self) {
        self.bank = None;
    }

    /// Takes the server's call by name; without a window the game has nobody listening.
    pub fn receive(&mut self, name: &str, args: &[Option<Variant>]) -> Result<(), String> {
        let Some(bank) = self.bank.as_mut().filter(|_| name == "OnWorldLockStorageResponse") else { return Ok(()) };
        let Some(Some(Variant::String(bytes))) = args.first() else {
            return Err("World Lock Bank reply without data".into());
        };
        let reply = read_reply(bytes).map_err(|error| format!("World Lock Bank: {error}"))?;
        bank.page = reply.next;
        bank.deposited = reply.deposited;
        bank.blocked = reply.blocked;
        bank.list = reply.list;
        Ok(())
    }

    /// Carry out the results in order.
    pub fn click(&mut self, click: Click, owner: &Owner) -> Vec<Do> {
        let Some(bank) = &mut self.bank else { return Vec::new() };
        if let Some(amount) = &bank.amount {
            let mut todo = Vec::new();
            match click {
                Click::Confirm => {
                    let locks = backpack_locks(owner.inventory, owner.items);
                    if !amount.ready(bank.deposited, locks) {
                        return todo;
                    }
                    let kind = if amount.adding { 1 } else { -1 };
                    todo.push(Do::Send(format!(
                        "action|worldlock_storage_modify_amount\namount|{}\ntype|{kind}\n",
                        amount.value
                    )));
                }
                Click::Back | Click::Close => {}
                _ => return todo,
            }
            // The window below is shown again, which asks for its page.
            bank.amount = None;
            todo.extend(bank.request());
            return todo;
        }
        match click {
            Click::Add | Click::Withdraw => {
                bank.amount = Some(Amount::open(click == Click::Add, bank.deposited, owner));
                Vec::new()
            }
            Click::Visit(index) => {
                let to = bank.list.get(index).map(|entry| entry.world.clone());
                let Some(to) = to.filter(|to| can_visit(to, owner.world)) else { return Vec::new() };
                self.bank = None;
                vec![Do::Join(to)]
            }
            Click::Back => {
                let from_profile = bank.from_profile;
                self.bank = None;
                let id = owner.net_id.filter(|_| from_profile);
                id.map(|id| Do::Send(format!("action|wrench\n|netid|{id}\n"))).into_iter().collect()
            }
            Click::Close => {
                self.bank = None;
                Vec::new()
            }
            Click::Nothing | Click::Confirm => Vec::new(),
        }
    }

    pub fn escape(&mut self, owner: &Owner) -> Vec<Do> {
        self.click(Click::Close, owner)
    }

    pub fn type_text(&mut self, text: &str, owner: &Owner) {
        self.edit(owner, |field| {
            for c in text.chars().filter(|c| !c.is_control()) {
                if field.chars().count() < AMOUNT_LENGTH {
                    field.push(c);
                }
            }
        });
    }

    pub fn erase(&mut self, owner: &Owner) {
        self.edit(owner, |field| {
            field.pop();
        });
    }

    fn edit(&mut self, owner: &Owner, change: impl FnOnce(&mut String)) {
        if let Some(bank) = &mut self.bank
            && let Some(amount) = &mut bank.amount
        {
            change(&mut amount.text);
            amount.typed(bank.deposited, owner);
        }
    }

    pub fn wheel(&mut self, turns: f32) {
        if let Some(bank) = self.bank.as_mut().filter(|bank| bank.amount.is_none()) {
            bank.scroll.wheel(turns, 1.);
        }
    }
}

/// Unlike in the auction search, upper and lower case matter here.
fn can_visit(to: &str, world: Option<&World>) -> bool {
    !to.is_empty() && world.is_some_and(|world| world.name != to.as_bytes())
}

// ---- Drawing -------------------------------------------------------------------------------

const DREAMSICLE: [u8; 4] = [252, 230, 186, 255];
const YELLOW: [u8; 4] = [255, 238, 125, 255];
const GREEN: [u8; 4] = [73, 252, 0, 255];
const PURPLE: [u8; 4] = [235, 183, 255, 255];
const ORANGE: [u8; 4] = [255, 148, 69, 255];
const RED: [u8; 4] = [255, 39, 29, 255];
const BORDER: [u8; 4] = [135, 184, 204, 255];
const PANEL: [u8; 4] = [39, 125, 159, 204];
const BUTTON: [u8; 4] = [58, 170, 53, 255];
const BUTTON_OFF: [u8; 4] = [103, 103, 103, 178];

/// 1234567 as "1,234,567".
fn money(value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut out = String::from(if value < 0 { "-" } else { "" });
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

fn inset(r: Rect, by: f32) -> Rect {
    Rect { x: r.x + by, y: r.y + by, w: r.w - by * 2., h: r.h - by * 2. }
}

struct Ui<'a> {
    c: &'a mut Canvas,
    res: &'a Resources,
    icon: Icon<'a>,
    /// Pixels per dp.
    s: f32,
    clicks: Vec<(Rect, Click)>,
}

impl Ui<'_> {
    fn font(&self, size: f32) -> f32 {
        size * 1.25 * self.s / f32::from(self.res.big.line_height.max(1))
    }
    fn width(&self, text: &str, size: f32) -> f32 {
        self.res.big.text_width(text, self.font(size))
    }
    /// Draws one line, made smaller when it does not fit into `w`. Returns its width.
    fn text(&mut self, text: &str, at: [f32; 2], w: f32, size: f32, colour: [u8; 4]) -> f32 {
        let wide = self.width(text, size);
        let size = if wide > w && wide > 0. { size * w / wide } else { size };
        self.c.text(&self.res.big, text, at[0], at[1], self.font(size), colour, true);
        wide.min(w)
    }
    /// One line of several colours.
    fn line(&mut self, parts: &[(&str, [u8; 4])], at: [f32; 2], w: f32) {
        let wide: f32 = parts.iter().map(|part| self.width(part.0, 20.)).sum();
        let size = if wide > w { 20. * w / wide } else { 20. };
        let mut x = at[0];
        for (text, colour) in parts {
            x += self.text(text, [x, at[1]], f32::INFINITY, size, *colour);
        }
    }
    /// Several lines, broken between words.
    fn paragraph(&mut self, text: &str, at: [f32; 2], w: f32, colour: [u8; 4]) {
        let (mut line, mut y) = (String::new(), at[1]);
        for word in text.split(' ') {
            let longer = if line.is_empty() { word.to_owned() } else { format!("{line} {word}") };
            if !line.is_empty() && self.width(&longer, 20.) > w {
                self.text(&line, [at[0], y], w, 20., colour);
                y += 25. * self.s;
                line = word.to_owned();
            } else {
                line = longer;
            }
        }
        self.text(&line, [at[0], y], w, 20., colour);
    }
    fn centred(&mut self, text: &str, r: Rect, size: f32, colour: [u8; 4]) {
        let w = self.width(text, size).min(r.w);
        let y = r.y + (r.h - size * 1.25 * self.s) * 0.5;
        self.text(text, [r.x + (r.w - w) * 0.5, y], r.w, size, colour);
    }
    fn button(&mut self, text: &str, r: Rect, size: f32, on: bool, click: Click) {
        self.c.rect(r, if on { BUTTON } else { BUTTON_OFF });
        self.centred(text, inset(r, 3. * self.s), size, WHITE);
        if on {
            self.clicks.push((r, click));
        }
    }
    fn item(&mut self, id: i32, r: Rect) {
        if let Some(id) = u16::try_from(id).ok().filter(|&id| id != 0) {
            (self.icon)(self.c, id, r);
        }
    }
    fn frame(&mut self, r: Rect) {
        if let Some(edge) = self.res.textures.get("game/gui_box_white.rttex") {
            crate::world_hud::frame(self.c, edge, r, BORDER, self.s);
        }
    }
    /// The shade, the box, its title and the cross. Returns the space for the contents.
    fn window(&mut self, width: f32, h: f32, title: &str, shade: [u8; 4]) -> Rect {
        let (screen_w, screen_h, s) = (self.c.width as f32, self.c.height as f32, self.s);
        let screen = Rect { x: 0., y: 0., w: screen_w, h: screen_h };
        self.c.rect(screen, shade);
        // Nothing below can be clicked.
        self.clicks.clear();
        self.clicks.push((screen, Click::Nothing));
        let panel = Rect { x: (screen_w - width) * 0.5, y: (screen_h - h) * 0.5, w: width, h };
        self.c.rect(inset(panel, 3. * s), PANEL);
        self.frame(panel);
        let inner = inset(panel, 24. * s);
        if let Some(texture) = self.res.textures.get(SHEET) {
            let icon = Rect { x: inner.x, y: panel.y + 12. * s, w: 60. * s, h: 60. * s };
            self.c.blit(texture, Rect { x: 416., y: 288., w: 32., h: 32. }, icon, WHITE, true);
        }
        self.text(title, [inner.x + 78. * s, panel.y + 14. * s], inner.w - 100. * s, 46., WHITE);
        let y = (panel.y - 15. * s).max(0.);
        let cross = Rect { x: panel.x + width - 30. * s, y, w: 45. * s, h: 45. * s };
        if let Some(texture) = self.res.textures.get("interface/cross.rttex") {
            self.c.texture(texture, cross, WHITE);
        }
        self.clicks.push((cross, Click::Close));
        let top = panel.y + 84. * s;
        Rect { y: top, h: panel.y + h - 20. * s - top, ..inner }
    }
}

impl WorldLockStorage {
    /// The open windows, over everything else. Returns what can be clicked, the last on top.
    /// `locks` is [`backpack_locks`].
    pub fn draw(
        &mut self,
        c: &mut Canvas,
        res: &Resources,
        scene: &Scene,
        locks: i64,
        icon: Icon,
    ) -> Vec<(Rect, Click)> {
        let Some(bank) = &mut self.bank else { return Vec::new() };
        let s = crate::auction_view::unit(c.width as f32, c.height as f32, scene.device);
        let mut ui = Ui { c, res, icon, s, clicks: Vec::new() };
        bank.draw(&mut ui, scene);
        let deposited = bank.deposited;
        if let Some(amount) = &mut bank.amount {
            amount.draw(&mut ui, scene, deposited, locks);
        }
        ui.clicks
    }
}

impl Bank {
    fn draw(&mut self, ui: &mut Ui, scene: &Scene) {
        let s = ui.s;
        let (w, h) = (ui.c.width as f32, ui.c.height as f32);
        let shade = self.scroll.shade(scene.time);
        let body =
            ui.window((850. * s).min(w * 0.96), (h * 0.8).max((560. * s).min(h * 0.96)), "World Lock Bank", shade);
        let wl = |amount: i64| format!("{} WL", money(amount));
        let total = wl(self.deposited.saturating_add(self.blocked));
        ui.line(
            &[("You have  ", DREAMSICLE), (&*total, GREEN), (" in your bank.", DREAMSICLE)],
            [body.x, body.y],
            body.w,
        );
        let y = body.y + 26. * s;
        ui.line(&[("Available Balance:  ", DREAMSICLE), (&*wl(self.deposited), GREEN)], [body.x, y], body.w);
        let y = y + 46. * s;
        let add = Rect { x: body.x, y, w: 90. * s, h: 36. * s };
        ui.button("Add", add, 24., true, Click::Add);
        let withdraw = Rect { x: add.x + add.w + 24. * s, w: 140. * s, ..add };
        ui.button("Withdraw", withdraw, 24., true, Click::Withdraw);
        let y = y + 56. * s;
        ui.line(&[("Blocked Amount:  ", DREAMSICLE), (&*wl(self.blocked), ORANGE)], [body.x, y], body.w);

        let top = y + 36. * s;
        let back =
            Rect { x: body.x + (body.w - 100. * s) * 0.5, y: body.y + body.h - 38. * s, w: 100. * s, h: 40. * s };
        let view = Rect { x: body.x, y: top, w: body.w, h: (back.y - 10. * s - top).max(0.) };
        let pitch = 82. * s;
        self.scroll.fit(self.list.len() as f32 * pitch, view.h);
        let from = ui.clicks.len();
        let outer = ui.c.clip.replace(view);
        for (index, entry) in self.list.iter().enumerate() {
            let y = view.y + index as f32 * pitch - self.scroll.at;
            if y + pitch < view.y || y > view.y + view.h {
                continue;
            }
            let r = Rect { x: view.x, y, w: view.w - 16. * s, h: 76. * s };
            ui.c.rect(r, [80, 157, 188, 175]);
            let square = Rect { x: r.x + 10. * s, y: y + 9. * s, w: 58. * s, h: 58. * s };
            ui.c.rect(square, [124, 187, 212, 255]);
            ui.c.rect(inset(square, 4. * s), [20, 62, 80, 255]);
            ui.item(entry.item, inset(square, 9. * s));
            let x = r.x + 80. * s;
            let right = r.x + r.w - 200. * s;
            let item = usize::try_from(entry.item).ok().and_then(|id| scene.items.records.get(id));
            let name = item.map(|item| String::from_utf8_lossy(&item.name).into_owned()).unwrap_or_default();
            ui.text(&name, [x, y + 10. * s], right - x - 10. * s, 22., WHITE);
            ui.text(&wl(entry.locked), [x, y + 42. * s], right - x - 10. * s, 20., YELLOW);
            let there = can_visit(&entry.world, scene.world);
            let label = if there { "Go To World" } else { "Current World" };
            let go = Rect { x: right, y: y + 8. * s, w: 190. * s, h: 34. * s };
            ui.button(label, go, 20., there, Click::Visit(index));
            let at = [right, y + 48. * s];
            if let Some(left) = time_left(entry.end, scene.unix) {
                let after = ui.text("Expires In: ", at, go.w, 16., DREAMSICLE);
                ui.text(&left, [at[0] + after, at[1]], go.w - after, 16., PURPLE);
            } else {
                ui.text("Expired!", at, go.w, 16., DREAMSICLE);
            }
        }
        if self.list.is_empty() {
            ui.centred("No auctions to display.", Rect { h: 40. * s, ..view }, 20., DREAMSICLE);
        }
        ui.c.clip = outer;
        trim(&mut ui.clicks, from, view);
        self.scroll.bar(ui.c, view, s);
        ui.button("Back", back, 24., true, Click::Back);
    }
}

impl Amount {
    fn draw(&mut self, ui: &mut Ui, scene: &Scene, bank: i64, locks: i64) {
        let s = ui.s;
        let title = if self.adding { "Add World Locks" } else { "Withdraw World Locks" };
        let shade = self.scroll.shade(scene.time);
        let body = ui.window((700. * s).min(ui.c.width as f32 * 0.75), 400. * s, title, shade);
        let (have, place, verb) = if self.adding {
            (locks, " in your backpack.", " would you like to add?")
        } else {
            (bank, " in your World Lock Bank.", " would you like to withdraw?")
        };
        let have = format!("You have {} ", money(have));
        ui.line(&[(&*have, DREAMSICLE), ("World Locks", PURPLE), (place, DREAMSICLE)], [body.x, body.y], body.w);
        let y = body.y + 26. * s;
        ui.line(&[("How many ", WHITE), ("World Locks", PURPLE), (verb, WHITE)], [body.x, y], body.w);

        let y = y + 44. * s;
        ui.text("Amount:", [body.x, y + 8. * s], 110. * s, 20., DREAMSICLE);
        let field = Rect { x: body.x + 120. * s, y, w: body.w - 120. * s, h: 40. * s };
        ui.c.rect(field, [66, 126, 151, 255]);
        ui.frame(field);
        let at = [field.x + 12. * s, field.y + 7. * s];
        let wide = ui.text(&self.text, at, field.w - 28. * s, 20., WHITE);
        if (scene.time * 2.).fract() < 0.5 {
            ui.c.rect(Rect { x: at[0] + wide + s, y: at[1], w: s.max(1.), h: 25. * s }, WHITE);
        }

        let y = y + 50. * s;
        let pitch = (110. * s).min(field.w / 3.);
        for (i, count) in split(self.value).into_iter().enumerate() {
            let x = field.x + i as f32 * pitch;
            ui.item(LOCKS[i].0.into(), Rect { x, y, w: 34. * s, h: 34. * s });
            ui.text(&format!("x{count}"), [x + 36. * s, y + 4. * s], pitch - 38. * s, 20., WHITE);
        }
        if let Some(error) = self.error(bank, locks) {
            ui.paragraph(error, [body.x, y + 44. * s], body.w, RED);
        }

        let y = body.y + body.h - 40. * s;
        let (label, w) = if self.adding { ("Add", 90. * s) } else { ("Withdraw", 140. * s) };
        let x = body.x + (body.w - 124. * s - w) * 0.5;
        ui.button("Back", Rect { x, y, w: 100. * s, h: 40. * s }, 24., true, Click::Back);
        let confirm = Rect { x: x + 124. * s, y, w, h: 40. * s };
        ui.button(label, confirm, 24., self.ready(bank, locks), Click::Confirm);
    }
}

#[cfg(test)]
#[path = "world_lock_storage_tests.rs"]
mod tests;
