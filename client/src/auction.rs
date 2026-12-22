//! The Auction Block's two windows (5.63 DialogController::OnDialogRequestRML 140b4b2f0):
//! setup (context 140b90510, model 140b907c0) and bidding (context 140b8c640, controller
//! 140b8e6e0). This file holds their state, their packets and the block's look in the world;
//! `auction_view` draws the windows. Texts and settings are read from the installed game.
use crate::{
    assets::TextureData,
    inventory::{IllegalItemFilter, is_illegal_item},
    items::{ItemDatabase, ItemInfo},
    render::{Canvas, Rect, WHITE},
    world::{Tile, TileExtra, World},
};
use std::{collections::HashMap, sync::OnceLock, time::Duration};

pub const AUCTION_BLOCK: u16 = 15546;
/// The setup window's price field stops here (`maxlength`).
const PRICE_LENGTH: usize = 7;

// ---- Which window --------------------------------------------------------------------------

/// What an OnDialogRequestRML name asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Setup,
    Bid,
    /// 5.63 opens a window this client does not have.
    Other,
    /// 5.63 sends the name back; see [`unknown_reply`].
    Unknown,
}

/// The whole name must match. The mailbox name is only known by its ending.
pub fn route(name: &[u8]) -> Route {
    match name {
        b"show_auction_block_ui_setup" => Route::Setup,
        b"show_auction_block_ui_bid" => Route::Bid,
        b"show_world_lock_storage"
        | b"show_world_lock_storage_from_panel"
        | b"show_fashion_show_bouncer_popup"
        | b"show_fashion_show_voting_popup"
        | b"show_seed_diary_ui"
        | b"show_wardrobe_main_ui" => Route::Other,
        name if name.ends_with(b"lbox_ui") => Route::Other,
        _ => Route::Unknown,
    }
}

/// The type-2 text sent for a name without a window.
pub fn unknown_reply(name: &[u8]) -> String {
    format!("action|{}\n", String::from_utf8_lossy(name))
}

// ---- The block -----------------------------------------------------------------------------

/// `eAuctionTileState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum State {
    #[default]
    Inactive,
    Active,
    Sold,
}

/// The tile's component.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Block {
    pub item: i32,
    pub hours: i32,
    pub price: i32,
    pub state: State,
    /// Unix seconds.
    pub end: i64,
}

impl Block {
    pub fn read(tile: &Tile) -> Option<Self> {
        if tile.foreground != AUCTION_BLOCK {
            return None;
        }
        // A new block has nothing set yet.
        let value = tile.component_value().and_then(Result::ok);
        let number = |key| value.as_ref().and_then(|v| v.get(key)).and_then(|v| v.as_i64()).unwrap_or(0);
        Some(Self {
            item: number("Item") as i32,
            hours: number("DurationHrs") as i32,
            price: number("StartingPrice") as i32,
            state: match number("State") {
                1 => State::Active,
                2 => State::Sold,
                _ => State::Inactive,
            },
            end: number("EndTime"),
        })
    }
}

/// Both windows act on the world's first Auction Block (WorldTileMap::FindNextTileByItemID
/// 1406c0420 from index 0), not on the wrenched tile.
pub fn find_block(world: &World) -> Option<usize> {
    world.tiles.iter().position(|tile| tile.foreground == AUCTION_BLOCK)
}

fn block_at(world: &World, tile: Option<usize>) -> Option<Block> {
    Block::read(world.tiles.get(tile?)?)
}

/// Tile::PlayerIsActualOwner (14069b440): the lock itself, else the lock the tile belongs to,
/// else the World Lock. A tile that no lock covers belongs to everyone.
pub fn is_actual_owner(world: &World, index: usize, user: Option<i32>) -> bool {
    let owner = |i: usize| match world.tiles.get(i)?.extra.as_ref()? {
        TileExtra::Lock(lock) => Some(lock.owner),
        _ => None,
    };
    let Some(tile) = world.tiles.get(index) else { return false };
    let found = match (owner(index), tile.parent, world.world_lock) {
        (Some(id), ..) => Some(id),
        (None, 0, None) => return true,
        (None, 0, Some(lock)) => owner(lock),
        (None, parent, _) => owner(usize::from(parent)),
    };
    found.is_some() && found == user
}

// ---- Look in the world ---------------------------------------------------------------------

pub const SHEET: &str = "game/tiles_page17.rttex";

/// The block's sprite and the item standing in its window (TileRenderers/AuctionBlock.xml).
pub fn look(tile: &Tile) -> Option<([u32; 2], Option<u16>)> {
    if tile.foreground != AUCTION_BLOCK {
        return None;
    }
    let block = Block::read(tile).unwrap_or_default();
    Some(match block.state {
        State::Inactive => ([29, 6], None),
        State::Active => ([28, 6], u16::try_from(block.item).ok().filter(|&id| id != 0)),
        State::Sold => ([30, 6], None),
    })
}

/// Draws the block in place of its plain sprite. Returns false for any other tile and while the
/// sheet is missing.
pub fn draw_tile(
    c: &mut Canvas,
    textures: &HashMap<String, TextureData>,
    db: &ItemDatabase,
    tile: &Tile,
    r: Rect,
    tint: [u8; 4],
) -> bool {
    let Some((cell, item)) = look(tile) else { return false };
    let Some(sheet) = textures.get(SHEET) else { return false };
    let src = Rect { x: cell[0] as f32 * 32., y: cell[1] as f32 * 32., w: 32., h: 32. };
    c.blit(sheet, src, r, tint, false);
    if let Some(item) = item.and_then(|id| db.records.get(usize::from(id))) {
        crate::tile_visuals::draw_icon_tinted(c, textures, item, item_rect(r), WHITE);
    }
    true
}

/// The file scales by 0.45 and then moves by (-2, -15), so the move is scaled too. Measured from
/// the tile's middle, this stands the item on the shelf.
fn item_rect(r: Rect) -> Rect {
    let zoom = r.w / 32.;
    let edge = 32. * 0.45 * zoom;
    let centre = [r.x + (16. - 2. * 0.45) * zoom, r.y + (16. - 15. * 0.45) * zoom];
    Rect { x: centre[0] - edge * 0.5, y: centre[1] - edge * 0.5, w: edge, h: edge }
}

// ---- Installed settings and texts ----------------------------------------------------------

/// Reads a `GameData` file of the installed game; a downloaded one replaces it.
pub(crate) fn installed(file: &str) -> Vec<String> {
    let name = format!("GameData/{file}");
    crate::storage::game_files(&name).filter_map(|path| std::fs::read_to_string(path).ok()).collect()
}

/// `Configs/AuctionSystemConfig.yaml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Seconds between two bids.
    pub delay: i32,
    pub bids: Vec<i32>,
    pub hours: Vec<i32>,
}

impl Config {
    pub fn get() -> &'static Self {
        static CONFIG: OnceLock<Config> = OnceLock::new();
        CONFIG.get_or_init(|| Self::parse(installed("Configs/AuctionSystemConfig.yaml").first().map_or("", String::as_str)))
    }

    /// `key: value` lines, and lists of `- value` lines below their key.
    fn parse(yaml: &str) -> Self {
        let mut config = Self { delay: 0, bids: Vec::new(), hours: Vec::new() };
        let mut key = "";
        for line in yaml.lines().map(|line| line.split('#').next().unwrap_or("").trim()) {
            let bare = |text: &str| atoi(text.trim().trim_matches(['\'', '"']));
            if let Some(value) = line.strip_prefix('-') {
                match key {
                    "possibleBids" => config.bids.push(bare(value)),
                    "possibleDurations" => config.hours.push(bare(value)),
                    _ => {}
                }
            } else if let Some((name, value)) = line.split_once(':') {
                key = name.trim();
                if key == "bidDelayTime" {
                    config.delay = bare(value);
                }
            }
        }
        for (list, usual) in [(&mut config.bids, [1, 5, 10]), (&mut config.hours, [1, 3, 12])] {
            list.retain(|n| *n > 0);
            if list.is_empty() {
                list.extend(usual);
            }
        }
        config
    }
}

/// The windows' longer texts, from `Localization/Localization.xml`. The fallbacks are our own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Texts {
    pub setup: String,
    pub incomplete: String,
    pub invalid_item: String,
    pub not_owner: String,
    pub bid: String,
    pub own_auction: String,
    pub no_bids: String,
}

impl Texts {
    pub fn get() -> &'static Self {
        static TEXTS: OnceLock<Texts> = OnceLock::new();
        TEXTS.get_or_init(|| Self::parse(&installed("Localization/Localization.xml")))
    }

    fn parse(files: &[String]) -> Self {
        let get = |key: &str, fallback: &str| {
            files
                .iter()
                .find_map(|xml| localized(xml, &format!("[AUC_BLOCK_{key}]")))
                .unwrap_or_else(|| fallback.to_owned())
        };
        Self {
            setup: get("SETUP_DESCRIPTION", "Choose an item, a duration and a starting price."),
            incomplete: get("SETUP_INCOMPLETE", "Set an item and a price before you start."),
            invalid_item: get("SETUP_INVALID_ITEM", "That item can't be auctioned."),
            not_owner: get("NON_OWNER_SETUP", "Only the owner can set up this block."),
            bid: get("BID_DESCRIPTION", "The highest bid wins when the time is up."),
            own_auction: get("BID_OWNER", "You can't bid on your own auction."),
            no_bids: get("BID_NONE", "No bids yet."),
        }
    }
}

/// `<String id="KEY">text</String>`.
pub(crate) fn localized(xml: &str, key: &str) -> Option<String> {
    let start = xml.find(&format!("id=\"{key}\""))?;
    let text = xml[start..].split_once('>')?.1.split_once("</String>")?.0;
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('&') {
        out.push_str(before);
        let decoded = after.split_once(';').and_then(|(name, tail)| {
            let c = match name {
                "lt" => '<',
                "gt" => '>',
                "amp" => '&',
                "quot" => '"',
                "apos" => '\'',
                _ => {
                    let code = name.strip_prefix('#')?;
                    let code = match code.strip_prefix('x') {
                        Some(hex) => u32::from_str_radix(hex, 16),
                        None => code.parse(),
                    };
                    char::from_u32(code.ok()?)?
                }
            };
            Some((c, tail))
        });
        match decoded {
            Some((c, tail)) => {
                out.push(c);
                rest = tail;
            }
            None => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    Some(out)
}

/// C `atoi`, kept inside an i32.
fn atoi(text: &str) -> i32 {
    let text = text.trim_start();
    let (negative, digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    let value = digits
        .bytes()
        .take_while(u8::is_ascii_digit)
        .fold(0i32, |n, d| n.saturating_mul(10).saturating_add(i32::from(d - b'0')));
    if negative { -value } else { value }
}

// ---- Items that cannot be auctioned --------------------------------------------------------

const SEED: u8 = 19;

/// IsItemNormalUserCanOwn (140669370).
fn can_own(id: i32, item: &ItemInfo) -> bool {
    !matches!(id, 0 | 1 | 6..=9 | 0x12 | 0x13 | 0x20 | 0x21 | 0x70 | 0x71 | 0xeb0 | 0xeb1
        | 0x1992..=0x1996 | 0x25a6 | 0x25a7 | 0x2fda | 0x2fdb | 0x3a3c..=0x3a3e)
        && item.flags & (1 << 8 | 1 << 10) == 0
}

/// `tradeScanExclusionIds`.
const NEVER_SCANNED: [i32; 62] = [
    0x6fa, 0x262, 0x1166, 0xf2, 0x1c14, 0x704, 0x25a8, 0x6fc, 0x70, 0x15e, 0x18b, 0x18c, 0x18d,
    0x23c, 0x2ce, 0x2cf, 0x3d4, 0x3f2, 0x6fe, 0xf3e, 0x776, 0x777, 0x778, 0x779, 0x2396, 0x2397,
    0x2398, 0x2399, 0x24dc, 0x24dd, 0x176c, 0x176d, 0x590, 0x591, 0x16b8, 0x16b9, 0x1f86, 0x1f87,
    0x1f88, 0x1f89, 0x1f8a, 0x1f8b, 0x24c4, 0x24c5, 0x2136, 0x2137, 0x2138, 0x2139, 0x240c, 0x240d,
    0x35f6, 0x35f7, 0x3598, 0x3599, 0x2fda, 0x2fdb, 0x2fdc, 0x2fdd, 0x2fde, 0x2fdf, 0x2fe4, 0x2fe5,
];

/// ItemInfoManager::GetBaseItem (14065c950): the first member of an item's family.
fn base_item(id: i32, item: &ItemInfo) -> i32 {
    /// First member, how many ids follow it, and the family it counts as.
    const FAMILIES: [(i32, i32, i32); 37] = [
        (0x246, 10, 0x246), (0x268, 4, 0x268), (0x272, 24, 0x272), (0x2e6, 8, 0x2e6),
        (0x322, 12, 0x322), (0x4ea, 14, 0x4ea), (0x10d4, 12, 0x4ea), (0x81a, 120, 0x81a),
        (0x892, 10, 0x892), (0x8f4, 10, 0x8f4), (0x904, 10, 0x904), (0x910, 10, 0x910),
        (0x91c, 10, 0x91c), (0xa58, 12, 0xa58), (0xa64, 12, 0xa64), (0xa7c, 12, 0xa7c),
        (0xa70, 12, 0xa70), (0xafe, 20, 0xafe), (0xb12, 20, 0xb12), (0xdac, 12, 0xdac),
        (0xd96, 16, 0xd96), (0x12b0, 8, 0x12b0), (0x1628, 10, 0x1628), (0x1632, 8, 0x1632),
        (0x163a, 8, 0x163a), (0x1642, 8, 0x1642), (0x168a, 10, 0x168a), (0x16ac, 10, 0x16ac),
        (0x16ca, 20, 0x16ca), (0x16de, 20, 0x16de), (0x16f2, 20, 0x16f2), (0x1706, 20, 0x1706),
        (0x171a, 20, 0x171a), (0x1976, 24, 0x1976), (0x20c8, 8, 0x20c8), (0x2e02, 6, 0x2e02),
        (0x359c, 2, 0x359c),
    ];
    if item.flags & 0x800 == 0 {
        return id;
    }
    if (0x35a0..0x35a2).contains(&id) {
        return 0x359c + (id & 1);
    }
    FAMILIES
        .iter()
        .find(|(first, count, _)| (*first..first + count).contains(&id))
        .map_or(id, |(.., base)| base + (id & 1))
}

/// IsItemInvalidForTradeScan (140669120). An odd id is a seed and is judged by the item it grows.
fn invalid_for_trade_scan(id: i32, db: &ItemDatabase) -> bool {
    let record = |id: i32| usize::try_from(id).ok().and_then(|i| db.records.get(i));
    let Some(mut item) = record(id) else { return true };
    if id & 1 != 0 {
        let Some(grown) = record(id - 1) else { return true };
        if grown.flags & 0x800 != 0 && base_item(id, item) != id
            || grown.action == 20 && grown.ingredients.contains(&0)
            || grown.flags & 1 << 9 != 0
        {
            return true;
        }
        if grown.flags & 1 << 2 != 0 {
            return !matches!(id, 0x263 | 0x7f3 | 0x7f5 | 0x1167 | 0x6fb | 0x6fd | 0x3405 | 0x3407);
        }
        item = grown;
    }
    // BEDROCK, LOCK_BOT, GEMS and VALHOWLA.
    NEVER_SCANNED.contains(&id)
        || item.flags & (1 << 15 | 1 << 8 | 1 << 10) != 0
        || matches!(item.action, 0xf | 0x50 | 4 | 0x5e)
}

/// Why the setup window refuses an item: `linked` items look like another one, and `owned` is
/// how many the player has. Fist, wrench and the like fail the first rule.
pub fn can_auction(id: u16, owned: u32, linked: bool, db: &ItemDatabase) -> bool {
    let Some(item) = db.records.get(usize::from(id)) else { return false };
    let id = i32::from(id);
    // IsItemInvalidForAuction (1406690a0): pet fish and three kinds of lock.
    let barred = item.action == 0x40 || matches!(id, 0xca | 0xcc | 0xce);
    can_own(id, item)
        && !is_illegal_item(id, IllegalItemFilter::None, db)
        && !invalid_for_trade_scan(id, db)
        && !barred
        && !(linked && owned == 1)
}

// ---- Setup ---------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Setup {
    tile: Option<usize>,
    pub item: i32,
    pub hours: i32,
    /// As typed.
    pub price: String,
    state: State,
    /// Only the owner may change anything.
    pub enabled: bool,
    pub refused: bool,
    /// The inventory is open to choose the item.
    pub picking: bool,
}

impl Setup {
    pub fn open(world: &World, user: Option<i32>) -> Self {
        let tile = find_block(world);
        let block = block_at(world, tile).unwrap_or_default();
        Self {
            tile,
            item: block.item,
            hours: if block.hours == 0 { 1 } else { block.hours },
            price: block.price.to_string(),
            state: block.state,
            enabled: tile.is_some_and(|i| is_actual_owner(world, i, user)),
            refused: false,
            picking: false,
        }
    }

    pub fn price(&self) -> i32 {
        atoi(&self.price)
    }

    pub fn ready(&self) -> bool {
        self.enabled && self.item > 0 && self.price() > 0
    }

    /// The item chosen in the inventory. A refused one leaves the last choice in place.
    pub fn picked(&mut self, id: u16, owned: u32, linked: bool, db: &ItemDatabase) {
        self.picking = false;
        self.refused = !can_auction(id, owned, linked, db);
        if !self.refused {
            self.item = i32::from(id);
        }
    }

    pub fn type_price(&mut self, c: char) {
        if self.enabled && !c.is_control() && self.price.chars().count() < PRICE_LENGTH {
            self.price.push(c);
        }
    }

    pub fn erase_price(&mut self) {
        if self.enabled {
            self.price.pop();
        }
    }

    /// Start Auction. The window closes; [`Self::closing`] must not run as well.
    pub fn start(&mut self, world: &World) -> Option<String> {
        if !self.ready() {
            return None;
        }
        self.state = State::Active;
        self.closing(world)
    }

    /// SendDataToServer, near 140b92fbc: closing the window saves it, if anything differs from
    /// the tile as it is now.
    pub fn closing(&self, world: &World) -> Option<String> {
        let mut now = block_at(world, self.tile)?;
        if now.hours == 0 {
            now.hours = 1;
        }
        let price = self.price();
        if (now.item, now.price, now.hours, now.state) == (self.item, price, self.hours, self.state) {
            return None;
        }
        Some(format!(
            "action|set_auction_tile\nitem|{}|price|{price}|duration|{}|state|{}",
            self.item, self.hours, self.state as i32
        ))
    }
}

// ---- Bidding -------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bid {
    tile: Option<usize>,
    pub item: i32,
    pub starting_price: i32,
    pub end: i64,
    pub owner: bool,
    pub active: bool,
    /// Somebody has bid above the starting price.
    pub bidder: bool,
    pub high_name: String,
    pub high_bid: i32,
    /// The player's own locks: in the inventory, and already in this auction.
    pub available: i64,
    pub placed: i64,
    delay: i32,
    /// When the buttons work again.
    waiting: Option<Duration>,
}

impl Bid {
    pub fn open(world: &World, user: Option<i32>, delay: i32) -> Self {
        let tile = find_block(world);
        let block = block_at(world, tile).unwrap_or_default();
        Self {
            tile,
            item: block.item,
            starting_price: block.price,
            end: block.end,
            owner: tile.is_some_and(|i| is_actual_owner(world, i, user)),
            active: false,
            bidder: false,
            high_name: "No Bidder".into(),
            high_bid: 0,
            available: 0,
            placed: 0,
            delay,
            waiting: None,
        }
    }

    /// OnActiveAuctionUpdate (140b8f800, UpdateAuctionData 140b8e1d0): a JSON object.
    pub fn update(&mut self, text: &[u8], world: Option<&World>) -> Result<(), String> {
        let json: serde_json::Value =
            serde_json::from_slice(text).map_err(|error| format!("auction update: {error}"))?;
        self.active = json["Active"].as_bool().unwrap_or(false);
        if !self.active {
            return Ok(());
        }
        let number = |key: &str| {
            json[key].as_i64().or_else(|| json[key].as_f64().map(|v| v as i64)).unwrap_or(0)
        };
        self.high_name = json["HighestBidUserName"].as_str().unwrap_or("").to_owned();
        self.high_bid = number("HighestBidWlCount") as i32;
        self.available = number("AvailableLocks");
        self.placed = number("AlreadyPlaced");
        if self.delay == 0 {
            self.delay = number("BidDelay") as i32;
        }
        self.end = number("BidEndTime");
        let block = world.and_then(|world| block_at(world, self.tile));
        self.bidder = block.is_some_and(|block| block.price < self.high_bid);
        Ok(())
    }

    /// A bid was just sent, and its button shows a spinner.
    pub fn waiting(&self) -> bool {
        self.waiting.is_some()
    }

    /// What `+amount` needs: enough locks to beat the highest bid by that much.
    pub fn allows(&self, amount: i32) -> bool {
        !self.waiting()
            && self.active
            && !self.owner
            && i64::from(amount) <= self.placed + self.available - i64::from(self.high_bid)
    }

    /// SendBid (140b8f4a0). The buttons rest for the delay and half a second.
    pub fn place(&mut self, amount: i32, now: Duration) -> Option<String> {
        if !self.allows(amount) {
            return None;
        }
        let rest = i64::from(self.delay) * 1000 + 500;
        self.waiting = Some(now + Duration::from_millis(rest.max(0) as u64));
        Some(format!("action|auction_place_bid\nbidAmount|{amount}\n"))
    }

    /// Returns true when the buttons came back.
    pub fn tick(&mut self, now: Duration) -> bool {
        let over = self.waiting.is_some_and(|until| now >= until);
        if over {
            self.waiting = None;
        }
        over
    }
}

/// The time left, or None once it has run out (StringUtils::SecondsToTimerText 1404b5f60):
/// two units at most, and seconds only in the last minute.
pub fn time_left(end: i64, now: i64) -> Option<String> {
    let left = end.saturating_sub(now);
    if left <= 0 {
        return None;
    }
    let (days, hours) = (left / 86400, left / 3600 % 24);
    let (minutes, seconds) = (left / 60 % 60, left % 60);
    let mut parts = Vec::new();
    if days > 0 {
        parts.push(format!("{days}d"));
    }
    if hours > 0 {
        parts.push(format!("{hours}h"));
    }
    if minutes > 0 && (days == 0 || hours == 0) {
        parts.push(format!("{minutes}m"));
    }
    if seconds > 0 && hours == 0 && minutes == 0 {
        parts.push(format!("{seconds}s"));
    }
    Some(parts.join(" "))
}

// ---- The open window -----------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Window {
    Setup(Setup),
    Bid(Bid),
}

impl Window {
    /// The window a name opens. The second OnDialogRequestRML argument is not used by either.
    pub fn open(name: &[u8], world: &World, user: Option<i32>) -> Option<Self> {
        match route(name) {
            Route::Setup => Some(Self::Setup(Setup::open(world, user))),
            Route::Bid => Some(Self::Bid(Bid::open(world, user, Config::get().delay))),
            _ => None,
        }
    }

    pub fn picking(&self) -> bool {
        matches!(self, Self::Setup(setup) if setup.picking)
    }

    /// The text to send, if any, when the cross or Escape closes the window.
    pub fn close(&self, world: Option<&World>) -> Option<String> {
        match self {
            Self::Setup(setup) => setup.closing(world?),
            Self::Bid(_) => None,
        }
    }
}

#[cfg(test)]
#[path = "auction_tests.rs"]
pub(crate) mod tests;
