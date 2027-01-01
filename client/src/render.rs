//! Menu composition in original screen coordinates, presented by a Bevy sprite.
use crate::{
    assets::{self, BitmapFont, TextureData},
    save::TitleSettings,
};
use crate::gpu_list::{self, Blend, Colours, DisplayList, Quad};
use std::{collections::HashMap, path::Path};

#[cfg(test)]
#[path = "render_tests.rs"]
mod tests;

#[path = "cove.rs"]
mod cove;

/// Rebuild after changing this. See "Title screen" in client/README.md.
const CUSTOM_SCREEN: bool = true;

pub const WHITE: [u8; 4] = [255, 255, 255, 255];
pub const BLUE: [u8; 4] = [165, 227, 251, 255];
pub const MUTED_BLUE: [u8; 4] = [135, 184, 204, 255];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Title,
    Online,
    Options,
    About,
    Personal,
    Privacy,
    /// 5.63 `AgeSelectScreen` (`AgeSelectionPopup.rml`), from the Play flow.
    AgeSelect,
    WorldSelect,
    World,
}
impl Page {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s {
            "title" => Ok(Self::Title),
            "online" => Ok(Self::Online),
            "options" => Ok(Self::Options),
            "about" => Ok(Self::About),
            "world-select" => Ok(Self::WorldSelect),
            _ => Err(format!("unknown screen {s}")),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    TargetMenu,
    SelectTarget(bool),
    Page(Page),
    Quit,
    Field(usize),
    GrowId,
    /// The Connect button of the Online page.
    Connect,
    Slider(usize),
    Toggle(usize),
    CloseMessage,
    PersonalToggle(usize),
    PrivacyToggle,
    /// Start screen Play (5.63 OnPlay 140b38db0): runs the prelogin flow.
    Play,
    /// Start screen Quit / Escape: the 5.63 ExitPopup confirmation.
    QuitPrompt,
    /// AgeSelectScreen Confirm Age (5.63 140ad5d00).
    AgeConfirm,
    PersonalApply,
    UnlockPersonal,
    Link(&'static str),
    LaunchLink,
    EnterWorld,
    RecentWorld(usize),
    WorldPage(usize),
    LeaveWorld,
    TradeAccept,
    /// The partner's box with this item, 0 for an empty one.
    TradePartnerBox(u16),
    TradeCancel,
    TradePanel,
    TradeCheckPrice,
    RemoveOffer(u16),
    SelectItem(u16),
    /// A power (0 to 2) or the swap (3) of a pet battle.
    BattleSlot(u8),
    WrenchPlayer(i32),
    InventoryPage(i32),
    WorldMenu,
    WorldMenuBack,
    WorldRespawn,
    WorldOptions,
    WorldGrowId,
    ToggleInventory,
    ToggleConsole,
    WorldChat,
    SendChat,
    WorldSocial,
    InventoryTrash,
    InventoryStore,
    GemStore,
    InventoryDrop,
    InventoryInfo,
    /// 5.63 inventory "FAV" button (OnMenuButtonPressed 14076cb90).
    InventoryFavourite,
    DialogInput(usize),
    DialogCheckbox(usize),
    DialogButton(usize),
    StoreTab(usize),
    StoreItem(usize),
    /// A button of `store_records`.
    StoreExtra(usize),
    Auction(crate::auction_view::Click),
    AuctionPage(crate::auction_page::Click),
    Storage(crate::world_lock_storage::Click),
    Guide(crate::guide_popups::Click),
    Dungeon(crate::dungeon_view::Click),
    DungeonStart(crate::dungeon_start::Click),
    /// The profile of a party member.
    PartyMember(i32),
    SecureAccount,
    /// Confirm the purchase popup.
    StoreBuy,
    StoreClosePopup,
    DialogSubmit,
    DialogCancel,
    AuthCancel,
    /// Open the official login page: Google, Apple or Grow ID.
    WebSignIn,
    Logout,
}
#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl Rect {
    pub fn contains(self, x: f32, y: f32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
}
#[derive(Clone, Copy)]
pub struct Hit {
    pub rect: Rect,
    pub action: Action,
}

impl Hit {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        if matches!(self.action, Action::WrenchPlayer(_)) {
            // Windows 140243aec tests distance to the saved screen center.
            let dx = x - (self.rect.x + self.rect.w * 0.5);
            let dy = y - (self.rect.y + self.rect.h * 0.5);
            dx * dx + dy * dy < 20. * 20.
        } else {
            self.rect.contains(x, y)
        }
    }
}

pub struct Cloud {
    pub(crate) depth: f32,
    pub(crate) x: f32,
    pub(crate) y: f32,
    speed: f32,
    pub(crate) mirror: bool,
}
// World cloud coordinates are pre-divided by depth. See Windows 14012a058,
// 14012a208 and 14012a488. The seed is local, not native RNG state.
pub(crate) struct WorldSky {
    clouds: Vec<Cloud>,
    world_name: Vec<u8>,
    seed: u64,
    width: f32,
    height: f32,
    pub detail: f32,
}

impl Default for WorldSky {
    fn default() -> Self {
        Self {
            clouds: Vec::new(),
            world_name: Vec::new(),
            seed: 2994,
            width: 0.,
            height: 0.,
            detail: 1.,
        }
    }
}

impl WorldSky {
    fn generate(seed: &mut u64, width: f32, height: f32) -> Cloud {
        let mut random = || {
            *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            ((*seed >> 32) as u32) as f32 / u32::MAX as f32
        };
        let depth = 0.1 + random() * 0.9;
        Cloud {
            depth,
            mirror: random() < 0.5,
            x: random() * width / depth,
            y: random() * height * 0.5 / depth,
            speed: -0.05 - 0.95 * random(),
        }
    }

    pub(crate) fn clouds(&self) -> &[Cloud] {
        &self.clouds
    }

    pub fn ensure_world(&mut self, name: &[u8], width: u32, height: u32) {
        // Scene revisions include punch damage and its expiry. Keep cloud drift intact.
        if !self.clouds.is_empty()
            && self.world_name == name
            && self.width == width as f32 * 32.
            && self.height == height as f32 * 32.
        {
            return;
        }
        self.world_name.clear();
        self.world_name.extend_from_slice(name);
        self.width = width as f32 * 32.;
        self.height = height as f32 * 32.;
        self.clouds = (0..50)
            .map(|_| Self::generate(&mut self.seed, self.width, self.height))
            .collect();
        self.clouds.sort_by(|a, b| a.depth.total_cmp(&b.depth));
    }

    pub fn advance(&mut self, dt: f32, detail: f32) {
        self.detail = detail;
        let mut reset = false;
        for cloud in &mut self.clouds {
            cloud.x += cloud.speed * dt * 50.;
            if cloud.x < -197. || cloud.x * cloud.depth > self.width * 1.4 {
                *cloud = Self::generate(&mut self.seed, self.width, self.height);
                cloud.x = self.width * 1.2 / cloud.depth;
                reset = true;
            }
        }
        if reset {
            self.clouds.sort_by(|a, b| a.depth.total_cmp(&b.depth));
        }
    }
}

#[cfg(test)]
mod sky_tests {
    use super::*;

    #[test]
    fn scene_refresh_preserves_drifting_clouds_until_world_changes() {
        let mut sky = WorldSky::default();
        sky.ensure_world(b"TEST", 100, 60);
        sky.advance(0.1, 1.);
        let positions = |sky: &WorldSky| sky.clouds.iter().map(|c| (c.x, c.y)).collect::<Vec<_>>();
        let before = positions(&sky);
        sky.ensure_world(b"TEST", 100, 60);
        assert_eq!(positions(&sky), before);
        sky.ensure_world(b"OTHER", 100, 60);
        assert_ne!(positions(&sky), before);
        sky.ensure_world(b"OTHER", 50, 30);
        assert_eq!((sky.width, sky.height), (1600., 960.));
    }

    #[test]
    fn world_clouds_advance_in_depth_space_and_reenter_sorted() {
        let mut sky = WorldSky::default();
        sky.ensure_world(b"TEST", 100, 60);
        assert_eq!(sky.clouds.len(), 50);
        let first = &mut sky.clouds[0];
        first.x = 8080.1499;
        first.speed = -0.7736839;
        for _ in 0..7 {
            sky.advance(0.017, 1.);
        }
        assert!((sky.clouds[0].x - 8075.546).abs() < 0.01);
        sky.clouds[0].x = -198.;
        sky.advance(0.017, 1.);
        assert!(
            sky.clouds
                .iter()
                .any(|c| (c.x * c.depth - 3840.).abs() < 0.01)
        );
        assert!(
            sky.clouds
                .windows(2)
                .all(|pair| pair[0].depth <= pair[1].depth)
        );
    }
}

pub struct Resources {
    pub textures: HashMap<String, TextureData>,
    pub normal: BitmapFont,
    pub big: BitmapFont,
    clouds: Vec<Cloud>,
}
impl Resources {
    pub fn load(root: &Path) -> Result<Self, String> {
        let mut textures = HashMap::new();
        for name in [
            "interface/large/game_title.rttex",
            "interface/large/generic_menu.rttex",
            "game/sun.rttex",
            "game/hills1.rttex",
            "game/hills2.rttex",
            "game/hills3.rttex",
            "game/cloud.rttex",
            "game/gui_box_upwhite.rttex",
            "game/gui_box_white.rttex",
            "interface/checkbox.rttex",
            "interface/cross.rttex",
            "interface/slider_button.rttex",
            "game/gui_box.rttex",
            "game/tiles_page1.rttex",
            "game/gui_itembox.rttex",
            "game/inv_select.rttex",
            "game/crack.rttex",
            "game/seed.rttex",
            "game/tile_grid_overlay.rttex",
            "game/lock_outline.rttex",
            "game/busy_chatting.rttex",
            "game/busy_brb.rttex",
            "interface/handle_down.rttex",
            "interface/handle_up.rttex",
            "interface/handle_horizontal.rttex",
            "interface/large/menu_button.rttex",
            "interface/large/chat_button.rttex",
            "interface/large/friend_button.rttex",
        ] {
            textures.insert(
                name.to_string(),
                assets::load_texture(root.join(name)).map_err(|e| format!("{name}: {e}"))?,
            );
        }
        // Textures newer clients ship and older installs lack (5.63 `game/gui_fav_border`).
        for name in ["game/gui_fav_border.rttex", crate::net_health::WARNING_ICON, crate::net_health::PEARL_ICON] {
            if let Ok(texture) = assets::load_texture(root.join(name)) {
                textures.insert(name.to_string(), texture);
            }
        }
        if CUSTOM_SCREEN {
            let bundled = std::env::current_exe().ok();
            let asset = |name: &str| {
                bundled
                    .as_deref()
                    .and_then(Path::parent)
                    .map(|dir| dir.join("assets").join(name))
                    .filter(|path| path.is_file())
                    .unwrap_or_else(|| {
                        Path::new(env!("CARGO_MANIFEST_DIR"))
                            .join("../gameFiles/assets")
                            .join(name)
                    })
            };
            // Keep a complete set separate from the world textures. Generated
            // hills are numbered from far to near, opposite the RTTEX files.
            let layers = [
                "hills1.png",
                "hills2.png",
                "hills3.png",
                "sun.png",
                "clouds.png",
            ];
            if layers.iter().all(|name| asset(name).is_file()) {
                for name in layers {
                    let img = image::open(asset(name))
                        .map_err(|e| format!("{name}: {e}"))?
                        .flipv();
                    let (width, height) = (img.width(), img.height());
                    let texture = |rgba| TextureData {
                        key: Default::default(),
                        width,
                        height,
                        original_width: width,
                        original_height: height,
                        rgba,
                    };
                    if name == "clouds.png" {
                        textures.insert(
                            "clouds-mirrored".into(),
                            texture(img.fliph().into_rgba8().into_raw()),
                        );
                    }
                    textures.insert(name.into(), texture(img.into_rgba8().into_raw()));
                }
            }
            // The supplied JPEG uses black for the transparent backdrop.
            let path = asset("rustopia_logo_gemini1.jpeg");
            if path.is_file() {
                let mut logo = image::open(&path).map_err(|e| e.to_string())?.into_rgba8();
                // TextureData stores rows bottom-up like RTTEX.
                image::imageops::flip_vertical_in_place(&mut logo);
                for pixel in logo.pixels_mut() {
                    let brightness = pixel[0].max(pixel[1]).max(pixel[2]);
                    pixel[3] = brightness.saturating_sub(15).saturating_mul(8);
                }
                let (width, height) = logo.dimensions();
                textures.insert(
                    "rustopia_title".into(),
                    TextureData {
                        key: Default::default(),
                        width,
                        height,
                        original_width: width,
                        original_height: height,
                        rgba: logo.into_raw(),
                    },
                );
            }
        }
        // Optional local flags. Spawn records never supply a filesystem path.
        if let Ok(flags) = std::fs::read_dir(root.join("interface/flags")) {
            for entry in flags.flatten() {
                let file = entry.file_name().to_string_lossy().to_ascii_lowercase();
                if let Some(code) = file.strip_suffix(".rttex")
                    && (code.len() == 2 && code.bytes().all(|c| c.is_ascii_alphabetic())
                        || matches!(code, "faction_icons" | "ccbadge" | "ttbadge" | "master_icon" | "g4g" | "game_icons"))
                    && let Ok(texture) = assets::load_texture(entry.path())
                {
                    textures.insert(format!("interface/flags/{file}"), texture);
                }
            }
        }
        let original = &textures["game/cloud.rttex"];
        let mut mirror = original.clone();
        for y in 0..original.height as usize {
            for x in 0..original.original_width as usize {
                let src =
                    (y * original.width as usize + original.original_width as usize - 1 - x) * 4;
                let dst = (y * original.width as usize + x) * 4;
                mirror.rgba[dst..dst + 4].copy_from_slice(&original.rgba[src..src + 4]);
            }
        }
        textures.insert("cloud-mirrored".into(), mirror);
        let mut result = Self {
            textures,
            normal: assets::load_font(root.join("interface/font_century_gothicx2.rtfont"))?,
            big: assets::load_font(root.join("interface/font_century_gothic_bigx2.rtfont"))?,
            clouds: Vec::new(),
        };
        result.seed_clouds(2994);
        Ok(result)
    }
    pub fn seed_clouds(&mut self, mut seed: u64) {
        let mut random = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            ((seed >> 32) as u32) as f32 / u32::MAX as f32
        };
        self.clouds = (0..20)
            .map(|_| Cloud {
                depth: 0.1 + random() * 0.9,
                x: random(),
                y: random() * 0.625,
                speed: -0.05 - random() * 0.95,
                mirror: random() < 0.5,
            })
            .collect();
        self.clouds.sort_by(|a, b| a.depth.total_cmp(&b.depth));
    }
    /// Load a sheet the server names, preferring the updated copy in the cache. A sheet this
    /// install lacks is left out.
    pub(crate) fn load_art(&mut self, name: &str, root: &Path, cache: &Path) {
        if self.textures.contains_key(name) {
            return;
        }
        for base in [cache, root] {
            let file = crate::media::safe_cache_path(base, name).ok().filter(|p| p.is_file());
            if let Some(Ok(texture)) = file.map(assets::load_texture) {
                self.textures.insert(name.to_string(), texture);
                return;
            }
        }
    }
    pub(crate) fn tex(&self, name: &str) -> &TextureData {
        &self.textures[name]
    }
    pub(crate) fn font(&self, height: f32) -> (&BitmapFont, f32) {
        let f = if height > self.normal.line_height as f32 {
            &self.big
        } else {
            &self.normal
        };
        (f, height / f.line_height as f32)
    }
}

pub struct Canvas {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    pub hits: Vec<Hit>,
    pub clip: Option<Rect>,
    /// Textures add their light instead of covering (native blend mode 1), times their alpha twice.
    pub additive: bool,
    /// Textures cover with native blend mode 0. Every picture is loaded with its colours times its
    /// alpha (5.43 `Surface::LoadRTTexture` 14125a700 with `TYPE_GUI`, which `ResourceManager`
    /// always asks for), and modes 0 and 1 multiply by the alpha once more: half-clear parts come
    /// out darker than in the usual mode 2.
    pub darkens: bool,
    samples: Vec<SampleX>,
    /// First screen row `pixels` holds and how many; the whole canvas except while banded.
    top: usize,
    rows: usize,
    /// Reused by `banded`.
    bands: Vec<Canvas>,
    /// While set, primitives are listed for the GPU and `pixels` is left alone.
    pub(crate) list: Option<Box<DisplayList>>,
}
fn premultiplied(tap: [u8; 4]) -> [u8; 4] {
    std::array::from_fn(|k| {
        if k == 3 {
            tap[3]
        } else {
            ((u32::from(tap[k]) * u32::from(tap[3]) + 127) / 255) as u8
        }
    })
}
/// The four taps (top left, top right, bottom left, bottom right) weighted by `fx` and `fy`
/// and rounded half up.
#[cfg(not(target_arch = "x86_64"))]
#[inline]
fn bilinear(taps: [[u8; 4]; 4], fx: f32, fy: f32) -> [u8; 4] {
    std::array::from_fn(|k| {
        let [a, b, c, d] = taps.map(|tap| f32::from(tap[k]));
        ((a * (1. - fx) + b * fx) * (1. - fy) + (c * (1. - fx) + d * fx) * fy).round() as u8
    })
}
/// The same arithmetic on all four channels at once. SSE2 is part of every x86-64.
#[cfg(target_arch = "x86_64")]
#[inline]
fn bilinear(taps: [[u8; 4]; 4], fx: f32, fy: f32) -> [u8; 4] {
    use std::arch::x86_64::*;
    // SAFETY: only SSE2 instructions, and none of them touches memory.
    unsafe {
        let zero = _mm_setzero_si128();
        let [a, b, c, d] = taps.map(|tap| {
            let bytes = _mm_cvtsi32_si128(i32::from_le_bytes(tap));
            _mm_cvtepi32_ps(_mm_unpacklo_epi16(_mm_unpacklo_epi8(bytes, zero), zero))
        });
        let mix = |from, to, at: f32| {
            _mm_add_ps(_mm_mul_ps(from, _mm_set1_ps(1. - at)), _mm_mul_ps(to, _mm_set1_ps(at)))
        };
        let value = mix(mix(a, b, fx), mix(c, d, fx), fy);
        let whole = _mm_cvttps_epi32(value);
        let half = _mm_cmpge_ps(_mm_sub_ps(value, _mm_cvtepi32_ps(whole)), _mm_set1_ps(0.5));
        // The comparison is all ones, that is -1, where the value rounds up.
        let rounded = _mm_sub_epi32(whole, _mm_castps_si128(half));
        let packed = _mm_packus_epi16(_mm_packs_epi32(rounded, zero), zero);
        _mm_cvtsi128_si32(packed).to_le_bytes()
    }
}
/// How many ways drawing is split, counting the thread that asks for it.
fn draw_threads() -> usize {
    static COUNT: std::sync::LazyLock<usize> = std::sync::LazyLock::new(|| {
        std::thread::available_parallelism().map_or(1, |n| n.get().min(16))
    });
    *COUNT
}
struct SampleX {
    lo: usize,
    hi: usize,
    fraction: f32,
}
impl Canvas {
    pub fn new(w: u32, h: u32) -> Self {
        Self {
            width: w,
            height: h,
            pixels: vec![0; w as usize * h as usize * 4],
            hits: Vec::new(),
            clip: None,
            additive: false,
            darkens: false,
            samples: Vec::new(),
            top: 0,
            rows: h as usize,
            bands: Vec::new(),
            list: None,
        }
    }
    /// On a recording canvas, draws `draw` into a layer of its own and lays that onto
    /// `area` through `colours` at `opacity`. Layers do not nest; an inner one draws directly.
    pub(crate) fn layer(&mut self, area: Rect, colours: Colours, opacity: f32, draw: impl FnOnce(&mut Canvas)) {
        let bounds = self.bounds(area);
        let list = self.list.as_mut().expect("layers need a recording canvas");
        let Some([x0, x1, y0, y1]) = bounds.filter(|_| !list.in_layer) else {
            return draw(self);
        };
        list.in_layer = true;
        let first = list.frame.quads.len();
        draw(self);
        let list = self.list.as_mut().expect("still recording");
        list.in_layer = false;
        let paste = list.frame.quads.len();
        if paste == first {
            return;
        }
        list.frame.layers.push([first, paste]);
        list.frame.quads.push(Quad {
            bounds: [x0, y0, x1, y1].map(|v| v as u32),
            dst: colours[0],
            src: colours[1],
            turn: colours[2],
            tint: [255, 255, 255, (opacity.clamp(0., 1.) * 255.).round() as u8],
            mode: gpu_list::PASTE,
            texture: 0,
            blend: Blend::Alpha,
        });
    }
    fn record(&mut self, texture: Option<&TextureData>, mut quad: Quad) {
        let list = self.list.as_mut().expect("recording");
        quad.texture = match texture {
            Some(t) => list.texture(t),
            // Solid quads join whatever run is open.
            None => match list.frame.quads.last() {
                Some(last) if last.mode != gpu_list::PASTE => last.texture,
                _ => {
                    static BLANK: std::sync::LazyLock<TextureData> = std::sync::LazyLock::new(|| TextureData {
                        key: Default::default(),
                        width: 1,
                        height: 1,
                        original_width: 1,
                        original_height: 1,
                        rgba: vec![0; 4],
                    });
                    list.texture(&BLANK)
                }
            },
        };
        list.frame.quads.push(quad);
    }
    fn solid(&mut self, [x0, x1, y0, y1]: [usize; 4], color: [u8; 4], blend: Blend) {
        self.record(None, Quad {
            bounds: [x0, y0, x1, y1].map(|v| v as u32),
            dst: [0.; 4],
            src: [0.; 4],
            turn: [0.; 4],
            tint: color,
            mode: gpu_list::SOLID,
            texture: 0,
            blend,
        });
    }
    /// Run `draw` once per horizontal band of the screen, each on its own thread, so that
    /// every thread rasterizes only its own rows. `draw` must depend only on the canvas
    /// handed to it: it sees the same size, clip and hits, and blends in the same order, so
    /// the pixels are those of a single pass. The hits and the result come from one band.
    pub(crate) fn banded<T: Send>(&mut self, draw: impl Fn(&mut Canvas) -> T + Sync) -> T {
        let threads = draw_threads();
        let height = self.height as usize;
        if self.list.is_some() || threads == 1 || height < threads * 16 || self.width == 0 {
            return draw(self);
        }
        let stride = self.width as usize * 4;
        // One band per thread: each band repeats the pass's tile walk, so more cost more.
        let part = height.div_ceil(threads);
        let count = height.div_ceil(part);
        let mut bands = std::mem::take(&mut self.bands);
        bands.resize_with(count, || Canvas::new(0, 0));
        for (n, band) in bands.iter_mut().enumerate() {
            (band.width, band.height) = (self.width, self.height);
            band.top = n * part;
            band.rows = part.min(height - band.top);
            band.hits.clone_from(&self.hits);
            (band.clip, band.additive, band.darkens) = (self.clip, self.additive, self.darkens);
        }
        let draw = &draw;
        let run = move |band: &mut Canvas, pixels: &mut [u8]| {
            band.pixels.clear();
            band.pixels.extend_from_slice(&pixels[..band.rows * band.width as usize * 4]);
            let drawn = draw(band);
            pixels[..band.pixels.len()].copy_from_slice(&band.pixels);
            drawn
        };
        let result = std::thread::scope(|scope| {
            let mut parts = bands.iter_mut().zip(self.pixels.chunks_mut(part * stride));
            let (top, top_pixels) = parts.next().expect("a canvas has rows");
            for (band, pixels) in parts {
                scope.spawn(move || {
                    run(band, pixels);
                });
            }
            run(top, top_pixels)
        });
        std::mem::swap(&mut self.hits, &mut bands[0].hits);
        (self.clip, self.additive) = (bands[0].clip, bands[0].additive);
        self.bands = bands;
        result
    }
    /// The part of the screen rows `y0..y1` that this canvas holds.
    pub(crate) fn held_rows(&self, y0: usize, y1: usize) -> std::ops::Range<usize> {
        if self.list.is_some() {
            return 0..0;
        }
        y0.max(self.top)..y1.min(self.top + self.rows)
    }
    /// Where screen row `y`, which must be held, starts in `pixels`.
    pub(crate) fn row_start(&self, y: usize) -> usize {
        (y - self.top) * self.width as usize * 4
    }
    /// Shared by the production presenter and window benchmark.
    pub fn copy_pixels_to(&self, target: &mut Option<Vec<u8>>) {
        target.get_or_insert_with(Vec::new).clone_from(&self.pixels);
    }

    pub fn fill(&mut self, c: [u8; 4]) {
        if self.list.is_some() {
            let size = [0, self.width as usize, 0, self.height as usize];
            return self.solid(size, c, Blend::Alpha);
        }
        for p in self.pixels.chunks_exact_mut(4) {
            p.copy_from_slice(&c);
        }
    }
    pub(crate) fn pixel(&mut self, x: i32, y: i32, c: [u8; 4]) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        if self.clip.is_some_and(|r| !r.contains(x as f32, y as f32)) {
            return;
        }
        if (y as usize).wrapping_sub(self.top) >= self.rows {
            return;
        }
        if self.list.is_some() {
            let blend = if self.additive { Blend::Additive } else { Blend::Alpha };
            let (x, y) = (x as usize, y as usize);
            return self.solid([x, x + 1, y, y + 1], c, blend);
        }
        let i = self.row_start(y as usize) + x as usize * 4;
        Self::mix(&mut self.pixels[i..i + 4], c, self.additive);
    }
    #[inline]
    fn blend(pixel: &mut [u8], c: [u8; 4]) {
        let a = c[3] as u32;
        if a == 0 {
            return;
        }
        if a == 255 {
            pixel.copy_from_slice(&c);
            return;
        }
        for (channel, value) in c.iter().enumerate().take(3) {
            pixel[channel] =
                ((*value as u32 * a + pixel[channel] as u32 * (255 - a) + 127) / 255) as u8;
        }
        pixel[3] = 255;
    }
    #[inline]
    fn tinted(mut color: [u8; 4], tint: [u8; 4]) -> [u8; 4] {
        if tint != WHITE {
            for i in 0..4 {
                color[i] = ((color[i] as u32 * tint[i] as u32 + 127) / 255) as u8;
            }
        }
        color
    }
    fn bounds(&self, r: Rect) -> Option<[usize; 4]> {
        let mut x0 = r.x.max(0.).floor() as i32;
        let mut x1 = (r.x + r.w).min(self.width as f32).ceil() as i32;
        let mut y0 = r.y.max(0.).floor() as i32;
        let mut y1 = (r.y + r.h).min(self.height as f32).ceil() as i32;
        if let Some(clip) = self.clip {
            if [clip.x, clip.y, clip.w, clip.h].iter().any(|v| v.is_nan()) {
                return None;
            }
            // Clip contains integer pixel positions, unlike destination bounds, which
            // deliberately retain the original floor/ceil coverage for fractional quads.
            x0 = x0.max(clip.x.ceil() as i32);
            x1 = x1.min((clip.x + clip.w).ceil() as i32);
            y0 = y0.max(clip.y.ceil() as i32);
            y1 = y1.min((clip.y + clip.h).ceil() as i32);
        }
        y0 = y0.max(self.top as i32);
        y1 = y1.min((self.top + self.rows) as i32);
        (x0 < x1 && y0 < y1).then_some([x0 as usize, x1 as usize, y0 as usize, y1 as usize])
    }
    pub fn rect(&mut self, r: Rect, c: [u8; 4]) {
        let Some([x0, x1, y0, y1]) = self.bounds(r) else {
            return;
        };
        if self.list.is_some() {
            return self.solid([x0, x1, y0, y1], c, Blend::Alpha);
        }
        for y in y0..y1 {
            let row = self.row_start(y);
            for pixel in self.pixels[row + x0 * 4..row + x1 * 4].chunks_exact_mut(4) {
                Self::blend(pixel, c);
            }
        }
    }
    /// The game's `DrawLine` (5.43 140b488f0): whatever width it is asked for, one smoothed pixel.
    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], c: [u8; 4]) {
        let far = [b[0] - a[0], b[1] - a[1]];
        let along = usize::from(far[1].abs() > far[0].abs());
        let length = far[along].abs();
        if !length.is_finite() || length < 0.5 || length > 4096. {
            return;
        }
        let (from, to) = if far[along] > 0. { (a, b) } else { (b, a) };
        let slope = (to[1 - along] - from[1 - along]) / length;
        let first = from[along].floor();
        for i in 0..(to[along] - first).ceil() as u32 {
            let at = first + i as f32;
            let over = from[1 - along] + (at + 0.5 - from[along]) * slope - 0.5;
            let low = over.floor();
            for (place, share) in [(low, 1. - (over - low)), (low + 1., over - low)] {
                let tint = [c[0], c[1], c[2], (f32::from(c[3]) * share).round() as u8];
                if tint[3] != 0 {
                    let [x, y] = if along == 0 { [at, place] } else { [place, at] };
                    self.rect(Rect { x, y, w: 1., h: 1. }, tint);
                }
            }
        }
    }
    pub fn outline(&mut self, r: Rect, c: [u8; 4], n: f32) {
        self.rect(Rect { h: n, ..r }, c);
        self.rect(
            Rect {
                y: r.y + r.h - n,
                h: n,
                ..r
            },
            c,
        );
        self.rect(Rect { w: n, ..r }, c);
        self.rect(
            Rect {
                x: r.x + r.w - n,
                w: n,
                ..r
            },
            c,
        );
    }
    #[inline]
    fn mix(dst: &mut [u8], c: [u8; 4], additive: bool) {
        if !additive {
            return Self::blend(dst, c);
        }
        for k in 0..3 {
            dst[k] = dst[k].saturating_add((c[k] as u16 * c[3] as u16 / 255) as u8);
        }
    }
    // RTTEX storage has the OpenGL lower-left origin. Crop in logical top-left coordinates.
    pub fn blit(&mut self, t: &TextureData, src: Rect, dst: Rect, tint: [u8; 4], linear: bool) {
        self.blit_oriented(t, src, dst, tint, linear, false);
    }
    pub fn blit_oriented(
        &mut self,
        t: &TextureData,
        src: Rect,
        dst: Rect,
        tint: [u8; 4],
        linear: bool,
        flipped: bool,
    ) {
        self.sample_quad::<false>(t, src, dst, tint, linear, flipped);
    }

    /// HUD draw calls use GL_ONE, GL_ONE_MINUS_SRC_ALPHA and linear filtering.
    /// Premultiply the original straight-alpha RTTEX samples before interpolation.
    pub(crate) fn hud_button(&mut self, t: &TextureData, dst: Rect) {
        let src = Rect {
            x: 0.,
            y: 0.,
            w: t.original_width as f32,
            h: t.original_height as f32,
        };
        self.sample_quad::<true>(t, src, dst, [253, 253, 253, 254], true, false);
    }

    fn sample_quad<const PREMULTIPLY: bool>(
        &mut self,
        t: &TextureData,
        src: Rect,
        dst: Rect,
        tint: [u8; 4],
        linear: bool,
        flipped: bool,
    ) {
        if dst.w <= 0. || dst.h <= 0. || src.w <= 0. || src.h <= 0. {
            return;
        }
        let Some([x0, x1, y0, y1]) = self.bounds(dst) else {
            return;
        };
        let additive = self.additive;
        let twice = !PREMULTIPLY && (additive || self.darkens);
        if self.list.is_some() {
            let kind = if PREMULTIPLY { gpu_list::PREMULTIPLIED } else if linear { gpu_list::LINEAR } else { gpu_list::NEAREST };
            let blend = if PREMULTIPLY { Blend::Premultiplied } else if additive { Blend::Additive } else { Blend::Alpha };
            return self.record(Some(t), Quad {
                bounds: [x0, y0, x1, y1].map(|v| v as u32),
                dst: [dst.x, dst.y, dst.w, dst.h],
                src: [src.x, src.y, src.w, src.h],
                turn: [0.; 4],
                tint,
                mode: kind | if flipped { gpu_list::FLIPPED } else { 0 } | if twice { gpu_list::TWICE } else { 0 },
                texture: 0,
                blend,
            });
        }
        self.samples.clear();
        let x_max = (src.x + src.w - 1.).max(src.x);
        let y_max = (src.y + src.h - 1.).max(src.y);
        for x in x0..x1 {
            let u = (x as f32 + 0.5 - dst.x) / dst.w;
            let sx = (src.x + (if flipped { 1. - u } else { u }) * src.w - 0.5).clamp(src.x, x_max);
            self.samples.push(if linear {
                SampleX {
                    lo: sx.floor() as u32 as usize,
                    hi: sx.ceil() as u32 as usize,
                    fraction: sx.fract(),
                }
            } else {
                SampleX {
                    lo: sx.round() as u32 as usize,
                    hi: 0,
                    fraction: 0.,
                }
            });
        }
        for s in &mut self.samples {
            s.lo = s.lo.min((t.width - 1) as usize) * 4;
            s.hi = s.hi.min((t.width - 1) as usize) * 4;
        }
        let samples = &self.samples;
        let draw_row = |y: usize, pixels: &mut [u8]| {
            let sy = (src.y + ((y as f32 + 0.5 - dst.y) / dst.h) * src.h - 0.5).clamp(src.y, y_max);
            let pixels = &mut pixels[x0 * 4..x1 * 4];
            let row = |sy: u32| ((t.height - 1 - sy.min(t.height - 1)) * t.width) as usize * 4;
            if linear {
                let top = row(sy.floor() as u32);
                let bottom = row(sy.ceil() as u32);
                let fy = sy.fract();
                for (pixel, s) in pixels
                    .chunks_exact_mut(4)
                    .zip(samples)
                {
                    // Flat areas and transparent padding dominate the large sky
                    // textures. Keep the four taps intact for filtered edges.
                    let texel =
                        |base: usize| -> [u8; 4] { t.rgba[base..base + 4].try_into().unwrap() };
                    let taps = [
                        texel(top + s.lo),
                        texel(top + s.hi),
                        texel(bottom + s.lo),
                        texel(bottom + s.hi),
                    ];
                    if !PREMULTIPLY {
                        if taps.iter().all(|t| t[3] == 0) {
                            continue;
                        }
                        if taps[1..].iter().all(|t| *t == taps[0]) {
                            let tap = if twice { premultiplied(taps[0]) } else { taps[0] };
                            Self::mix(pixel, Self::tinted(tap, tint), additive);
                            continue;
                        }
                    }
                    let taps = if PREMULTIPLY || twice { taps.map(premultiplied) } else { taps };
                    let color = bilinear(taps, s.fraction, fy);
                    let color = Self::tinted(color, tint);
                    if PREMULTIPLY {
                        let inverse = 255 - color[3] as u16;
                        for k in 0..3 {
                            let background = (pixel[k] as u16 * inverse + 127) / 255;
                            pixel[k] = color[k].saturating_add(background as u8);
                        }
                        pixel[3] = 255;
                    } else {
                        Self::mix(pixel, color, additive);
                    }
                }
            } else {
                let row = row(sy.round() as u32);
                for (pixel, s) in pixels
                    .chunks_exact_mut(4)
                    .zip(samples)
                {
                    let color: [u8; 4] = t.rgba[row + s.lo..row + s.lo + 4].try_into().unwrap();
                    // Tinting cannot make a clear texel visible.
                    if color[3] == 0 {
                        continue;
                    }
                    let color = if twice { premultiplied(color) } else { color };
                    Self::mix(pixel, Self::tinted(color, tint), additive);
                }
            }
        };
        let stride = self.width as usize * 4;
        let first = self.row_start(y0);
        let rows = &mut self.pixels[first..first + (y1 - y0) * stride];
        // Full-screen skies and fog dominate weather frames. Rows are independent, so
        // large draws share them between threads; the pixels are the same either way.
        let height = y1 - y0;
        let threads = if (x1 - x0) * height < 24_000 || self.rows < self.height as usize {
            1
        } else {
            draw_threads().min(8)
        };
        if threads == 1 {
            for (i, row) in rows.chunks_exact_mut(stride).enumerate() {
                draw_row(y0 + i, row);
            }
            return;
        }
        let part = height.div_ceil(threads);
        std::thread::scope(|scope| {
            for (n, rows) in rows.chunks_mut(part * stride).enumerate() {
                let draw_row = &draw_row;
                scope.spawn(move || {
                    for (i, row) in rows.chunks_exact_mut(stride).enumerate() {
                        draw_row(y0 + n * part + i, row);
                    }
                });
            }
        });
    }
    pub fn texture(&mut self, t: &TextureData, dst: Rect, tint: [u8; 4]) {
        self.blit(
            t,
            Rect {
                x: 0.,
                y: 0.,
                w: t.original_width as f32,
                h: t.original_height as f32,
            },
            dst,
            tint,
            true,
        );
    }
    /// Sprite rotation about a screen-space pivot (native sprite wrapper adds anchor + offset).
    pub fn blit_rotated(
        &mut self,
        t: &TextureData,
        src: Rect,
        dst: Rect,
        tint: [u8; 4],
        flipped: bool,
        degrees: f32,
        pivot: [f32; 2],
    ) {
        if degrees.rem_euclid(360.) == 0. {
            self.blit_oriented(t, src, dst, tint, false, flipped);
            return;
        }
        if dst.w <= 0. || dst.h <= 0. {
            return;
        }
        let (sin, cos) = degrees.to_radians().sin_cos();
        let rotate = |x: f32, y: f32| {
            [
                pivot[0] + cos * (x - pivot[0]) - sin * (y - pivot[1]),
                pivot[1] + sin * (x - pivot[0]) + cos * (y - pivot[1]),
            ]
        };
        let corners = [
            rotate(dst.x, dst.y),
            rotate(dst.x + dst.w, dst.y),
            rotate(dst.x, dst.y + dst.h),
            rotate(dst.x + dst.w, dst.y + dst.h),
        ];
        let x0 = corners
            .iter()
            .map(|p| p[0])
            .fold(f32::INFINITY, f32::min)
            .max(0.)
            .floor() as i32;
        let x1 = corners
            .iter()
            .map(|p| p[0])
            .fold(f32::NEG_INFINITY, f32::max)
            .min(self.width as f32)
            .ceil() as i32;
        let y0 = corners
            .iter()
            .map(|p| p[1])
            .fold(f32::INFINITY, f32::min)
            .max(0.)
            .floor() as i32;
        let y1 = corners
            .iter()
            .map(|p| p[1])
            .fold(f32::NEG_INFINITY, f32::max)
            .min(self.height as f32)
            .ceil() as i32;
        let twice = self.additive || self.darkens;
        if self.list.is_some() {
            // The CPU path clips these pixel by pixel.
            let area = Rect { x: x0 as f32, y: y0 as f32, w: (x1 - x0) as f32, h: (y1 - y0) as f32 };
            let Some([x0, x1, y0, y1]) = self.bounds(area) else {
                return;
            };
            let blend = if self.additive { Blend::Additive } else { Blend::Alpha };
            return self.record(Some(t), Quad {
                bounds: [x0, y0, x1, y1].map(|v| v as u32),
                dst: [dst.x, dst.y, dst.w, dst.h],
                src: [src.x, src.y, src.w, src.h],
                turn: [sin, cos, pivot[0], pivot[1]],
                tint,
                mode: gpu_list::ROTATED
                    | if flipped { gpu_list::FLIPPED } else { 0 }
                    | if twice { gpu_list::TWICE } else { 0 },
                texture: 0,
                blend,
            });
        }
        let held = self.held_rows(y0.max(0) as usize, y1.max(0) as usize);
        for y in held.start as i32..held.end as i32 {
            for x in x0..x1 {
                let dx = x as f32 + 0.5 - pivot[0];
                let dy = y as f32 + 0.5 - pivot[1];
                let u = (pivot[0] + cos * dx + sin * dy - dst.x) / dst.w;
                let v = (pivot[1] - sin * dx + cos * dy - dst.y) / dst.h;
                if !(0. ..1.).contains(&u) || !(0. ..1.).contains(&v) {
                    continue;
                }
                let sx = (src.x + (if flipped { 1. - u } else { u }) * src.w - 0.5)
                    .round()
                    .clamp(src.x, src.x + src.w - 1.) as u32;
                let sy = (src.y + v * src.h - 0.5)
                    .round()
                    .clamp(src.y, src.y + src.h - 1.) as u32;
                if sx >= t.width || sy >= t.height {
                    continue;
                }
                let i = ((t.height - 1 - sy) * t.width + sx) as usize * 4;
                let texel: [u8; 4] = t.rgba[i..i + 4].try_into().unwrap();
                let texel = if twice { premultiplied(texel) } else { texel };
                self.pixel(x, y, Self::tinted(texel, tint));
            }
        }
    }
    pub fn text(
        &mut self,
        font: &BitmapFont,
        text: &str,
        x: f32,
        y: f32,
        scale: f32,
        color: [u8; 4],
        shadow: bool,
    ) {
        self.text_with_shadow(
            font,
            text,
            x,
            y,
            scale,
            color,
            shadow.then_some(([0, 0, 0, 150], [scale, scale])),
        );
    }
    pub(crate) fn text_with_shadow(
        &mut self,
        font: &BitmapFont,
        text: &str,
        x: f32,
        y: f32,
        scale: f32,
        color: [u8; 4],
        shadow: Option<([u8; 4], [f32; 2])>,
    ) {
        let mut px = x;
        let mut py = y;
        let alpha = color[3];
        // 5.63 DrawScaled (14079e000 family; 5.43 140dee2e0): colour states form a
        // stack whose base is the caller's colour; "``" pops one when more than
        // one remains. Every state takes the caller's alpha.
        let mut states = vec![color];
        let mut steps = Vec::new();
        font.walk(text, |step| steps.push(step));
        for step in steps {
            let (c, g, kerning) = match step {
                assets::TextStep::Push(trigger) => {
                    let mut state = font.colors[&trigger];
                    state[3] = alpha;
                    states.push(state);
                    continue;
                }
                assets::TextStep::Pop => {
                    if states.len() > 1 {
                        states.pop();
                    }
                    continue;
                }
                assets::TextStep::Newline => {
                    px = x;
                    py += font.line_height as f32 * scale;
                    continue;
                }
                assets::TextStep::Glyph { c, glyph, kerning } => (c, glyph, kerning),
            };
            px += kerning as f32 * scale;
            // isOrdinaryWChar (5.63 140d0db20: c < 0x100). Other glyphs, the
            // emoticons, are drawn white: colour = alpha + 0xFFFFFF00 (14079e2c2).
            let color = if (c as u32) < 0x100 {
                *states.last().unwrap()
            } else {
                [255, 255, 255, alpha]
            };
            let dst = Rect {
                x: px + g.offset_x as f32 * scale,
                y: py + g.offset_y as f32 * scale,
                w: g.width as f32 * scale,
                h: g.height as f32 * scale,
            };
            let src = Rect {
                x: g.x as f32,
                y: g.y as f32,
                w: g.width as f32,
                h: g.height as f32,
            };
            if let Some((mut shadow, offset)) = shadow {
                shadow[3] = (u16::from(shadow[3]) * u16::from(alpha) / 255) as u8;
                self.blit(
                    &font.texture,
                    src,
                    Rect {
                        x: dst.x + offset[0],
                        y: dst.y + offset[1],
                        ..dst
                    },
                    shadow,
                    true,
                );
            }
            self.blit(&font.texture, src, dst, color, true);
            px += if g.advance == 0 {
                g.width as f32 * scale
            } else {
                g.advance as f32 * scale
            };
        }
    }
    pub fn label(
        &mut self,
        res: &Resources,
        text: &str,
        x: f32,
        y: f32,
        height: f32,
        color: [u8; 4],
        shadow: bool,
    ) {
        let (f, s) = res.font(height);
        self.text(f, text, x, y, s, color, shadow);
    }
    pub(crate) fn button(
        &mut self,
        res: &Resources,
        label: &str,
        x: f32,
        y: f32,
        height: f32,
        pad: f32,
        center: bool,
        color: [u8; 4],
        action: Action,
    ) {
        let (f, s) = res.font(height);
        let w = f.text_width(label, s);
        let left = if center { x - w * 0.5 } else { x };
        let r = Rect {
            x: left - pad,
            y: y - pad * 0.6,
            w: w + 2. * pad,
            h: height + pad * 1.8,
        };
        self.nine_slice(
            res.tex("game/gui_box_upwhite.rttex"),
            r,
            color,
            6. * self.width as f32 / 1024.,
        );
        self.text(f, label, left, y, s, WHITE, true);
        self.hits.push(Hit { rect: r, action });
    }
    pub(crate) fn nine_slice(&mut self, t: &TextureData, dst: Rect, color: [u8; 4], border: f32) {
        let s = 8.;
        let dx = [dst.x, dst.x + border, dst.x + dst.w - border, dst.x + dst.w];
        let dy = [dst.y, dst.y + border, dst.y + dst.h - border, dst.y + dst.h];
        let sx = [0., s, 32. - s, 32.];
        let sy = [0., s, 32. - s, 32.];
        for y in 0..3 {
            for x in 0..3 {
                self.blit(
                    t,
                    Rect {
                        x: sx[x],
                        y: sy[y],
                        w: sx[x + 1] - sx[x],
                        h: sy[y + 1] - sy[y],
                    },
                    Rect {
                        x: dx[x],
                        y: dy[y],
                        w: dx[x + 1] - dx[x],
                        h: dy[y + 1] - dy[y],
                    },
                    color,
                    true,
                );
            }
        }
    }
    pub fn write_png(&self, path: &Path) -> Result<(), String> {
        image::save_buffer(
            path,
            &self.pixels,
            self.width,
            self.height,
            image::ColorType::Rgba8,
        )
        .map_err(|e| e.to_string())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoginMode {
    Legacy,
    Modern,
}
impl LoginMode {
    pub fn from_options(options: &crate::network::ConnectionOptions) -> Self {
        if options.profile.modern() {
            Self::Modern
        } else {
            Self::Legacy
        }
    }
}

/// Authentication display data. The token is intentionally absent.
pub struct AuthView<'a> {
    pub target_open: bool,
    pub account_mode: bool,
    pub username: &'a str,
    pub password: &'a str,
    pub server: Option<&'a str>,
    pub state: &'a crate::network::auth::AuthState,
}

pub struct View<'a> {
    pub login_mode: LoginMode,
    pub auth: AuthView<'a>,
    pub page: Page,
    pub settings: &'a TitleSettings,
    pub server_address: &'a str,
    pub profile: &'a str,
    pub time: f32,
    pub scroll: f32,
    pub focused: Option<usize>,
    pub selected: bool,
    pub hover: Option<Action>,
    pub message: Option<&'a str>,
    pub pending_link: Option<&'a str>,
    pub toggles: [bool; 4],
    pub selector: &'a crate::world_view::Selector,
}

/// How far a hill strip has moved. 5.43 `DrawHill` 1408e4b50, 5.63 14026fae0:
/// floor((i + 1) * 0.2 * -camX * m_scale). Only backgrounds with `m_scaleOnTheFly` follow the zoom.
/// This one does not: 5.63 had m_scale 1 at zoom 2, read from the running game.
fn hill_shift(camera: f32, depth: f32) -> f32 {
    -(camera * depth).ceil()
}

pub(crate) fn default_background(
    c: &mut Canvas,
    res: &Resources,
    time: f32,
    detail: f32,
    world: Option<(&WorldSky, [f32; 2])>,
) {
    let w = c.width as f32;
    let h = c.height as f32;
    let custom = CUSTOM_SCREEN && world.is_none() && res.textures.contains_key("sun.png");
    if custom {
        cove::sky(c, detail > 0.1);
    } else {
        // 5.43 Background_Default::Render 1408f9090 fills 0xf2d760ff, RGB(96,215,242),
        // in worlds and on the title alike (5.43 only, unverified in 5.63).
        c.fill([96, 215, 242, 255]);
    }
    let sun = res.tex(if custom { "sun.png" } else { "game/sun.rttex" });
    let s = w / 161. / if custom { 10. } else { 6. };
    if detail > 0.1 {
        c.texture(
            sun,
            Rect {
                x: (w * if custom { 0.837 } else { 0.7 }).round(),
                y: (h * 0.1).round(),
                w: (161. * s).round(),
                h: (159. * s).round(),
            },
            WHITE,
        );
    }
    // Original depth bands alternate clouds and three hills, drifting horizontally.
    for band in 0..4 {
        for cloud in world.map_or(&res.clouds, |(sky, _)| &sky.clouds) {
            let (lo, hi) = match band {
                0 => (0., 0.2),
                1 => (0.2, 0.4),
                2 => (0.4, 0.6),
                _ => (0.6, 1.),
            };
            if cloud.depth < lo || cloud.depth >= hi || detail <= 0.4 {
                continue;
            }
            let (cx, cy, cw, ch) = if let Some((_, origin)) = world {
                let x = cloud.x * cloud.depth - origin[0];
                let y = cloud.y * cloud.depth - origin[1];
                let cw = 197. * cloud.depth;
                let ch = 111. * cloud.depth;
                if x + cw <= 0. || y + ch <= 0. || x >= w || y >= h {
                    continue;
                }
                (
                    x.round(),
                    y.round(),
                    (x + cw).round() - x.round(),
                    (y + ch).round() - y.round(),
                )
            } else {
                let cw = 197. * cloud.depth * w / 1024.;
                let ch = 111. * cloud.depth * h / 1024.;
                let cx = (cloud.x * w + time * cloud.speed * 30. * cloud.depth + cw)
                    .rem_euclid(w + cw)
                    - cw;
                (cx, cloud.y * h, cw, ch)
            };
            c.texture(
                res.tex(if custom {
                    if cloud.mirror {
                        "clouds-mirrored"
                    } else {
                        "clouds.png"
                    }
                } else if cloud.mirror {
                    "cloud-mirrored"
                } else {
                    "game/cloud.rttex"
                }),
                Rect {
                    x: cx,
                    y: cy,
                    w: cw,
                    h: ch,
                },
                cloud_tint(cloud.depth, detail),
            );
        }
        if band < 3 && detail > 0.1 {
            let (name, offset, depth) = match band {
                0 => ("game/hills3.rttex", -46., 0.2),
                1 => ("game/hills2.rttex", 60., 0.4),
                _ => ("game/hills1.rttex", 0., 0.6),
            };
            // Layout in 512-wide design units, independent of PNG resolution.
            let (t, offset, height, phase) = if custom {
                let (file, bottom, height, phase) = [
                    ("hills1.png", 22., 210., 0.),
                    ("hills2.png", 39., 224., 0.27),
                    ("hills3.png", 0., 82., 0.),
                ][band];
                (res.tex(file), bottom, height, phase)
            } else {
                let t = res.tex(name);
                (t, offset, t.original_height as f32, 0.)
            };
            // 5.43 Background_Default::DrawHill 1408e4b50: scale = width /
            // (originalWidth - 1) and a step of exactly one screen width, so each
            // 512-pixel hill overlaps the next by one scaled pixel.
            let (scale, tile_w) = if custom {
                (w / 512., w)
            } else {
                let width = t.original_width as f32;
                (w / (width - 1.).max(1.), width * w / (width - 1.).max(1.))
            };
            let top = h + 2. + offset * scale - height * scale;
            // Windows 14012d6dc floors the parallax shift before wrapping.
            let start = match world {
                Some((_, [x, _])) => hill_shift(x, depth).rem_euclid(w),
                None => -(time * 12. * depth + phase * w).rem_euclid(w),
            };
            for ix in 0..2 {
                c.texture(
                    t,
                    Rect {
                        x: start + ix as f32 * w,
                        y: top,
                        w: tile_w,
                        h: height * scale,
                    },
                    WHITE,
                );
            }
        }
    }
}

/// Cloud tint. 5.63 `Cloud::Init` 140280915 (5.43 1408f5230) stores the BLUE
/// tint R = 96 + (int)(159d), G = 215 + (int)(40d), B = 242 + (int)(13d), opaque;
/// `Background_Clouds::Render` (5.43 1408f8aa0) replaces it with white at alpha
/// (int)(255d) while the graphic detail is above 0.8. The native replacement
/// persists after the detail drops again until the cloud is re-initialised;
/// this stateless version follows the current detail.
/// `AgeSelectionPopup.rml`: the prompt, "Set your age: " with a 0..25 slider
/// ("25+" at the top), and Confirm Age, disabled while the age is 0. Drawn with
/// the Options slider geometry so `Action::Slider(5)` drags it.
fn age_select(c: &mut Canvas, res: &Resources, v: &View) {
    let w = c.width as f32;
    let h = c.height as f32;
    let x = |n: f32| n * w / 1024.;
    let y = |n: f32| n * h / 768.;
    let texts = crate::prelogin::Texts::get();
    let height = h / 22.;
    wrapped(c, res, &texts.age_top, x(16.), y(120.), x(990.), height, WHITE);
    let age = v.settings.player_age.clamp(0, crate::prelogin::MAX_AGE);
    let shown = if age >= crate::prelogin::MAX_AGE { "25+".to_string() } else { age.to_string() };
    let (f, s) = res.font(height);
    c.text(f, &format!("{}{shown}", texts.age_select), x(16.), y(280.), s, WHITE, false);
    let top = y(330.);
    let span = x(768.);
    let left = x(16.);
    c.text(f, &texts.age_label, left + (span - f.text_width(&texts.age_label, s)) / 2., top, s, WHITE, false);
    let liney = top + height + y(30.);
    c.rect(Rect { x: left, y: liney, w: span, h: y(2.5) }, WHITE);
    let knob = x(43.);
    let val = age as f32 / crate::prelogin::MAX_AGE as f32;
    c.texture(
        res.tex("interface/slider_button.rttex"),
        Rect {
            x: left + knob * 0.25 + (span - knob * 0.5) * val - knob * 0.5,
            y: liney - knob * 0.5,
            w: knob,
            h: knob,
        },
        WHITE,
    );
    c.hits.push(Hit {
        rect: Rect { x: left, y: top, w: span + x(25.), h: height + y(65.) },
        action: Action::Slider(5),
    });
    let enabled = age > 0;
    c.button(
        res,
        &texts.age_confirm,
        w / 2.,
        y(560.),
        h / 13.,
        x(10.),
        true,
        if enabled { BLUE } else { [150, 150, 150, 180] },
        Action::AgeConfirm,
    );
    if !enabled {
        c.hits.retain(|hit| hit.action != Action::AgeConfirm);
    }
}

/// Options scroll range; two sliders were added above the checkboxes (2 × 96).
pub const OPTIONS_SCROLL: f32 = 662.;

pub(crate) fn cloud_tint(depth: f32, detail: f32) -> [u8; 4] {
    if detail > 0.8 {
        [255, 255, 255, (depth * 255.) as u8]
    } else {
        [
            (96 + (depth * 159.) as i32).min(255) as u8,
            (215 + (depth * 40.) as i32).min(255) as u8,
            (242 + (depth * 13.) as i32).min(255) as u8,
            255,
        ]
    }
}

pub fn compose(
    c: &mut Canvas,
    res: &Resources,
    v: &View,
    secondary: &crate::secondary::SecondaryState,
) {
    // The world renderer owns the entire canvas, including the sky. Its caller
    // draws the message overlay after gameplay, so no menu/overlay pass is needed here.
    if v.page == Page::World {
        return;
    }
    let w = c.width as f32;
    let h = c.height as f32;
    let xs = w / 1024.;
    let ys = h / 768.;
    let x = |n: f32| n * xs;
    let y = |n: f32| n * ys;
    if v.page == Page::Title {
        default_background(c, res, v.time, v.settings.graphic_detail, None);
        let original = res.tex("interface/large/game_title.rttex");
        let (logo, lw, lh, top) = if CUSTOM_SCREEN {
            let (logo, offset) = match res.textures.get("rustopia_title") {
                Some(logo) => (logo, h * 0.035),
                None => (original, 0.),
            };
            (
                logo,
                logo.original_width as f32,
                logo.original_height as f32,
                y(20.) + offset,
            )
        } else {
            (original, 717., 302., y(20.))
        };
        let scale = (w * 0.7 / lw).min(h * 0.4 / lh);
        let bob = if v.time >= 1.7 {
            y(3.) * (std::f32::consts::PI * (v.time - 1.7)).sin()
        } else {
            0.
        };
        let slide = if v.time < 0.5 {
            -(lh * scale + top)
        } else if v.time < 1.5 {
            -(lh * scale + top) * (1. - ((v.time - 0.5).clamp(0., 1.)).powi(3))
        } else {
            0.
        };
        c.texture(
            logo,
            Rect {
                x: (w - lw * scale) / 2.,
                y: top + bob + slide,
                w: lw * scale,
                h: lh * scale,
            },
            WHITE,
        );
        let font_height = h / 11.;
        for (i, (name, action)) in [
            ("Play Online", Action::Play),
            ("Options", Action::Page(Page::Options)),
            ("About", Action::Page(Page::About)),
            ("Quit", Action::QuitPrompt),
        ]
        .into_iter()
        .enumerate()
        {
            let delay = 0.1 + i as f32 * 0.3;
            let progress = ((v.time - delay) / 0.5).clamp(0., 1.);
            let bx = w / 2. - w * (1. - progress).powi(2);
            if CUSTOM_SCREEN {
                cove::button(c, res, i, name, action, bx, v.hover == Some(action));
                continue;
            }
            let color = if v.hover == Some(action) {
                [185, 240, 255, 255]
            } else {
                BLUE
            };
            c.button(
                res,
                name,
                bx,
                y(420.) + i as f32 * (font_height + y(15.)),
                font_height,
                x(5.),
                true,
                color,
                action,
            );
        }
        let (f, s) = res.font(if CUSTOM_SCREEN { h / 29. } else { h / 20. });
        // 5.63 GetVersionString (140396ba0) returns "V" + the game version.
        let version = format!("V{}", crate::protocol::modern_version());
        let text = if CUSTOM_SCREEN { "1.0" } else { version.as_str() };
        c.text(
            f,
            text,
            w - w * 5. / 480. - f.text_width(text, s),
            h - y(6.) - h / 20.,
            s,
            if CUSTOM_SCREEN { [255, 238, 191, 255] } else { WHITE },
            CUSTOM_SCREEN,
        );
    } else {
        c.texture(
            res.tex("interface/large/generic_menu.rttex"),
            Rect { x: 0., y: 0., w, h },
            WHITE,
        );
        match v.page {
            Page::WorldSelect => crate::world_view::selector(c, res, v),
            Page::World => {}
            Page::Online => {
                let height = h / 18.;
                let (f, s) = res.font(height);
                let labelx = x(45.);
                let top = y(90.);
                let show_name = v.login_mode == LoginMode::Legacy || !v.auth.account_mode;
                if show_name {
                    c.text(f, "Name: ", labelx, top + 2., s, WHITE, false);
                    let field = Rect {
                        x: labelx + f.text_width("Name: ", s),
                        y: top,
                        w: x(280.),
                        h: height + y(5.),
                    };
                    draw_field(c, res, v, 0, field, &v.settings.name, height, true);
                }
                let live = v.auth.server.is_none();
                let server_y = if show_name { top + y(88.) } else { top + y(8.) };
                if !live {
                    c.text(f, "Server (IP:port):", labelx, server_y, s, WHITE, false);
                    let field = Rect {
                        x: labelx, y: server_y + y(55.), w: x(420.), h: height + y(5.),
                    };
                    draw_field(c, res, v, 6, field, v.server_address, height, true);
                }
                if v.login_mode == LoginMode::Legacy {
                    let check = Rect {
                        x: x(512.),
                        y: top,
                        w: x(72.),
                        h: y(72.),
                    };
                    checkbox(c, res, check, v.settings.use_grow_id, true);
                    c.hits.push(Hit {
                        rect: Rect {
                            w: x(430.),
                            ..check
                        },
                        action: Action::GrowId,
                    });
                    c.text(
                        f,
                        "I have a `$GrowID``",
                        x(600.),
                        top + height * 0.13,
                        s,
                        WHITE,
                        false,
                    );
                    let active = v.settings.use_grow_id;
                    let muted = if active { WHITE } else { [255, 255, 255, 90] };
                    let gy = top + y(88.);
                    c.text(f, "GrowID: ", x(512.), gy + 2., s, muted, false);
                    let growrect = Rect {
                        x: x(512.) + f.text_width("GrowID: ", s),
                        y: gy,
                        w: x(280.),
                        h: height + y(5.),
                    };
                    draw_field(c, res, v, 1, growrect, &v.settings.grow_id, height, active);
                    let py = gy + y(80.);
                    c.text(f, "Password: ", x(512.), py + 2., s, muted, false);
                    let passrect = Rect {
                        x: x(512.) + f.text_width("Password: ", s),
                        y: py,
                        w: x(280.),
                        h: height + y(5.),
                    };
                    let pass = "*".repeat(v.settings.password.chars().count());
                    draw_field(c, res, v, 2, passrect, &pass, height, active);
                    let explanation = "Enter your name, then click `wConnect`` to go online.\n\nAn optional `$GrowID`` lets you play on multiple devices without losing your stuff.  To get one, `$Connect`` without one, then choose the `$Get GrowID`` option from the pause menu.  It's free!";
                    wrapped(
                        c,
                        res,
                        explanation,
                        labelx,
                        py + y(90.),
                        x(978.),
                        height,
                        WHITE,
                    );
                } else {
                    // 5.62: the identity provider is a separate boundary. The
                    // native client hosts its login page in WebView2; this
                    // controlled milestone presents the same account/guest
                    // choice natively and never sends the password to the game
                    // server.
                    let check = Rect {
                        x: x(512.),
                        y: top,
                        w: x(72.),
                        h: y(72.),
                    };
                    if !live {
                        checkbox(c, res, check, v.auth.account_mode, true);
                        c.hits.push(Hit {
                            rect: Rect {
                                w: x(420.),
                                ..check
                            },
                            action: Action::GrowId,
                        });
                    }
                    c.text(
                        f,
                        if v.auth.account_mode {
                            "Sign in with `$Grow ID``"
                        } else {
                            "Play as guest"
                        },
                        if live { x(512.) } else { x(600.) },
                        top + height * 0.13,
                        s,
                        WHITE,
                        false,
                    );
                    let authenticated = v.auth.state.is_authenticated();
                    let busy = v.auth.state.is_busy();
                    let active = v.auth.account_mode && !authenticated && !busy;
                    let muted = if active { WHITE } else { [255, 255, 255, 90] };
                    let mut bottom = top + y(70.);
                    if v.auth.account_mode {
                        let gy = bottom;
                        c.text(f, "Grow ID: ", x(512.), gy + 2., s, muted, false);
                        let growrect = Rect {
                            x: x(512.) + f.text_width("Grow ID: ", s),
                            y: gy,
                            w: x(300.),
                            h: height + y(5.),
                        };
                        draw_field(c, res, v, 1, growrect, v.auth.username, height, active);
                        let py = gy + y(72.);
                        c.text(f, "Password: ", x(512.), py + 2., s, muted, false);
                        let passrect = Rect {
                            x: x(512.) + f.text_width("Password: ", s),
                            y: py,
                            w: x(300.),
                            h: height + y(5.),
                        };
                        let pass = "*".repeat(v.auth.password.chars().count());
                        draw_field(c, res, v, 2, passrect, &pass, height, active);
                        let ay = py + y(72.);
                        if let Some(server) = v.auth.server {
                            c.text(f, "Local test provider:", x(512.), ay + 2., s, muted, false);
                            let authrect = Rect {
                                x: x(512.),
                                y: ay + y(42.),
                                w: x(400.),
                                h: height + y(5.),
                            };
                            draw_field(c, res, v, 7, authrect, server, height, active);
                        } else {
                            c.text(f, "login.growtopiagame.com", x(512.), ay, s, WHITE, false);
                        }
                        bottom = ay + y(104.);
                        if authenticated {
                            if let Some(account) = v.auth.state.account() {
                                c.text(
                                    f,
                                    &format!("Signed in as `5{}``", account.name),
                                    x(512.),
                                    bottom,
                                    s,
                                    WHITE,
                                    false,
                                );
                            }
                            c.button(
                                res,
                                "Log out",
                                x(512.),
                                bottom + y(48.),
                                h / 12.,
                                y(20.),
                                false,
                                MUTED_BLUE,
                                Action::Logout,
                            );
                            bottom += y(120.);
                        } else if busy {
                            c.button(
                                res,
                                "Cancel",
                                x(512.),
                                bottom + y(48.),
                                h / 12.,
                                y(20.),
                                false,
                                MUTED_BLUE,
                                Action::AuthCancel,
                            );
                            bottom += y(120.);
                        } else if live && cfg!(any(windows, target_os = "linux")) {
                            c.button(
                                res,
                                "Google / Apple",
                                x(512.),
                                bottom + y(48.),
                                h / 12.,
                                y(20.),
                                false,
                                MUTED_BLUE,
                                Action::WebSignIn,
                            );
                            bottom += y(120.);
                        }
                    } else {
                        bottom += y(20.);
                    }
                    if v.message.is_none() && let Some(status) = v.auth.state.status_line() {
                        if live && !busy && !authenticated {
                            // The sign-in button occupies the right column.
                            wrapped(c, res, &status, labelx, y(430.), x(425.), height, WHITE);
                        } else {
                            wrapped(c, res, &status, x(512.), bottom, x(420.), height, WHITE);
                            bottom += y(70.);
                        }
                    }
                    let explanation = if live {
                        "Connect signs you in over HTTPS and looks up the game server. Google / Apple opens the official login page. Live access is experimental."
                    } else if v.auth.account_mode {
                        "Private test accounts only. Do not enter a real Grow ID password here."
                    } else {
                        "Guest mode does not authenticate an account. Enter a guest name, server address and click Connect."
                    };
                    let (explanation_y, explanation_w) = if live {
                        (top + y(10.), x(425.))
                    } else if v.auth.account_mode {
                        (server_y + y(150.), x(430.))
                    } else {
                        (server_y + y(120.), x(930.))
                    };
                    wrapped(
                        c,
                        res,
                        explanation,
                        labelx,
                        explanation_y,
                        explanation_w,
                        height,
                        WHITE,
                    );
                    let _ = bottom;
                }
                c.button(
                    res,
                    "Back",
                    x(100.),
                    y(630.),
                    h / 9.,
                    y(20.),
                    false,
                    MUTED_BLUE,
                    Action::Page(Page::Title),
                );
                c.button(
                    res,
                    "Connect",
                    x(600.),
                    y(630.),
                    h / 9.,
                    y(20.),
                    false,
                    MUTED_BLUE,
                    Action::Connect,
                );
                // Draw last so menu rows cover underlying fields and win hit testing.
                let enabled = !v.auth.state.is_busy() && !v.auth.state.is_authenticated();
                let header = Rect { x: labelx, y: y(18.), w: x(420.), h: y(58.) };
                let (font, scale) = res.font(y(34.));
                let color = if enabled { WHITE } else { [190, 210, 220, 200] };
                c.rect(header, [15, 57, 78, 255]);
                c.outline(header, color, 2.);
                c.text(font, if live { "Server: Live" } else { "Server: Custom" },
                    labelx + x(14.), y(28.), scale, color, false);
                for row in 0..7 {
                    let n = row as f32;
                    c.rect(Rect { x: labelx + x(379. + n * 2.), y: y(40. + n * 2.),
                        w: x(28. - n * 4.), h: y(2.5) }, color);
                }
                if enabled {
                    c.hits.push(Hit { rect: header, action: Action::TargetMenu });
                    if v.auth.target_open {
                        for (index, value, label) in [(0., true, "Live"), (1., false, "Custom")] {
                            let row = Rect { y: y(76. + index * 58.), ..header };
                            let action = Action::SelectTarget(value);
                            let bg = if v.hover == Some(action) { [44, 143, 179, 255] }
                                else { [22, 77, 103, 255] };
                            c.rect(row, bg);
                            c.outline(row, [147, 202, 226, 255], 1.);
                            c.text(font, label, labelx + x(14.), row.y + y(10.), scale,
                                if live == value { [255, 232, 147, 255] } else { WHITE }, false);
                            c.hits.push(Hit { rect: row, action });
                        }
                    }
                }
            }
            Page::Options => {
                let scroll = v.scroll * ys;
                c.clip = Some(Rect {
                    x: 0.,
                    y: 0.,
                    w,
                    h: h - y(108.),
                });
                c.label(
                    res,
                    "Options",
                    x(16.),
                    y(24.) - scroll,
                    80. * ys,
                    WHITE,
                    false,
                );
                c.text(
                    &res.normal,
                    &format!("UbiServices Profile ID: {}", v.profile),
                    x(16.),
                    y(108.) - scroll,
                    ys,
                    WHITE,
                    false,
                );
                for (label, yy, page) in [
                    ("Personal Settings", 154., Page::Personal),
                    ("Privacy Settings", 272., Page::Privacy),
                ] {
                    c.button(
                        res,
                        label,
                        x(16.),
                        y(yy) - scroll,
                        h / 11.,
                        x(5.),
                        false,
                        BLUE,
                        Action::Page(page),
                    );
                }
                // 5.63 Options order: SFX volume, Music volume, Start Music
                // (`StartVolSlider`, start_vol), Bubble Opacity
                // (`SpeechBubbleOpacitySlider`, speech_bubble_opacity), Graphic Detail.
                for (i, label, yy, val) in [
                    (0, "SFX volume", 382., v.settings.sfx_volume),
                    (1, "Music volume", 478., v.settings.music_volume),
                    (3, "Start Music", 574., v.settings.start_volume),
                    (4, "Bubble Opacity", 670., v.settings.bubble_opacity),
                    (2, "Graphic Detail", 819., v.settings.graphic_detail),
                ] {
                    let top = y(yy) - scroll;
                    let height = res.normal.line_height as f32 * ys;
                    let span = x(768.);
                    let left = x(16.);
                    let (f, s) = (&res.normal, ys);
                    c.text(f, "Min", left, top, s, WHITE, false);
                    c.text(
                        f,
                        label,
                        left + (span - f.text_width(label, s)) / 2.,
                        top,
                        s,
                        WHITE,
                        false,
                    );
                    c.text(
                        f,
                        "Max",
                        left + span - f.text_width("Max", s),
                        top,
                        s,
                        WHITE,
                        false,
                    );
                    let liney = top + height + y(30.);
                    c.rect(
                        Rect {
                            x: left,
                            y: liney,
                            w: span,
                            h: y(2.5),
                        },
                        WHITE,
                    );
                    let knob = x(43.);
                    c.texture(
                        res.tex("interface/slider_button.rttex"),
                        Rect {
                            x: left + knob * 0.25 + (span - knob * 0.5) * val - knob * 0.5,
                            y: liney - knob * 0.5,
                            w: knob,
                            h: knob,
                        },
                        WHITE,
                    );
                    c.hits.push(Hit {
                        rect: Rect {
                            x: left,
                            y: top,
                            w: span + x(25.),
                            h: height + y(65.),
                        },
                        action: Action::Slider(i),
                    });
                }
                for (i, (text, yy)) in [
                    ("Enable touch controls", 972.),
                    (
                        "Allow <ENTER> to default to yes in menus (dangerous!)",
                        1042.,
                    ),
                    ("Remember Zoom Through Doors", 1112.),
                    // 5.63 `check_use_spacebar_for_punch`.
                    ("Use spacebar for punch", 1182.),
                ]
                .into_iter()
                .enumerate()
                {
                    let r = Rect {
                        x: x(16.),
                        y: y(yy) - scroll,
                        w: x(46.),
                        h: x(46.),
                    };
                    checkbox(c, res, r, v.toggles[i], true);
                    c.label(res, text, x(78.), y(yy) - scroll, h / 26., WHITE, false);
                    c.hits.push(Hit {
                        rect: Rect { w: x(950.), ..r },
                        action: Action::Toggle(i),
                    });
                }
                for hit in &mut c.hits {
                    let top = hit.rect.y.max(0.);
                    let bottom = (hit.rect.y + hit.rect.h).min(h - y(108.));
                    hit.rect.y = top;
                    hit.rect.h = (bottom - top).max(0.);
                }
                c.clip = None;
                c.rect(
                    Rect {
                        x: w - x(18.),
                        y: y(24.) + v.scroll / OPTIONS_SCROLL * (h - y(260.)),
                        w: x(10.),
                        h: y(190.),
                    },
                    [100, 174, 196, 130],
                );
                c.button(
                    res,
                    "Back",
                    x(16.),
                    h - y(96.),
                    h / 13.,
                    y(20.),
                    false,
                    MUTED_BLUE,
                    Action::Page(Page::Title),
                );
            }
            Page::About | Page::Personal | Page::Privacy => {
                crate::secondary::compose(c, res, v, secondary)
            }
            Page::AgeSelect => age_select(c, res, v),
            _ => {}
        }
    }
    message_overlay(c, res, v);
}
/// Pending confirmations shown through the message box ("Cancel" + confirm).
pub const CONFIRM_QUIT: &str = "confirm:quit";
pub const CONFIRM_LOGOUT: &str = "confirm:logout";
/// 5.63 `StartScreenController` on-quit popup text (140b393ed, 140b39524).
pub const QUIT_MESSAGE: &str = "`wQuit Game``\n\nAre you sure you want to exit Growtopia?";
/// 5.63 on-logout popup text (140b39f7d "Warning", 140b3a0c0).
pub const LOGOUT_MESSAGE: &str = "`wWarning``\n\nAre you sure you want to logout from current account?";

pub fn message_overlay(c: &mut Canvas, res: &Resources, v: &View) {
    let w = c.width as f32;
    let h = c.height as f32;
    let x = |n: f32| n * w / 1024.;
    let y = |n: f32| n * h / 768.;
    if let Some(message) = v.message {
        c.clip = None;
        c.rect(Rect { x: 0., y: 0., w, h }, [0, 0, 0, 140]);
        let boxrect = Rect {
            x: w * 0.15,
            y: h * 0.30,
            w: w * 0.7,
            h: h * 0.36,
        };
        c.nine_slice(
            res.tex("game/gui_box_white.rttex"),
            boxrect,
            [20, 66, 85, 255],
            x(10.),
        );
        wrapped(
            c,
            res,
            message,
            boxrect.x + x(20.),
            boxrect.y + y(20.),
            boxrect.w - x(40.),
            h / 24.,
            WHITE,
        );
        c.button(
            res,
            if v.pending_link.is_some() {
                "Cancel"
            } else {
                "OK"
            },
            if v.pending_link.is_some() {
                w * 0.35
            } else {
                w / 2.
            },
            h * 0.55,
            h / 14.,
            x(10.),
            true,
            BLUE,
            Action::CloseMessage,
        );
        if v.pending_link.is_some() {
            c.button(
                res,
                match v.pending_link {
                    // 5.63 ExitPopup (140b393ed) and LogoutPopup (140b39f7d).
                    Some(CONFIRM_QUIT) => "Quit",
                    Some(CONFIRM_LOGOUT) => "Logout",
                    _ => "Launch",
                },
                w * 0.65,
                h * 0.55,
                h / 14.,
                x(10.),
                true,
                BLUE,
                Action::LaunchLink,
            );
        }
        c.hits
            .retain(|hit| matches!(hit.action, Action::CloseMessage | Action::LaunchLink));
    }
}

pub(crate) fn draw_field(
    c: &mut Canvas,
    res: &Resources,
    v: &View,
    index: usize,
    r: Rect,
    text: &str,
    height: f32,
    active: bool,
) {
    let color = if active {
        [255, 255, 255, 190]
    } else {
        [255, 255, 255, 80]
    };
    c.outline(r, color, (c.width as f32 / 1024.).max(1.));
    let old = c.clip;
    c.clip = Some(Rect {
        x: r.x + 2.,
        y: r.y + 1.,
        w: r.w - 4.,
        h: r.h - 2.,
    });
    let (f, s) = res.font(height);
    let width = f.text_width(text, s);
    let focused = v.focused == Some(index) && active;
    let left = r.x + 2.
        - if focused {
            (width - r.w + height / 4.).max(0.)
        } else {
            0.
        };
    if focused && v.selected {
        c.rect(
            Rect {
                x: left,
                y: r.y + 2.,
                w: width,
                h: height,
            },
            [45, 123, 175, 200],
        );
    }
    c.text(
        f,
        text,
        left,
        r.y + 2.,
        s,
        if active { WHITE } else { [255, 255, 255, 90] },
        false,
    );
    if focused && (v.time * 2.).fract() < 0.5 {
        c.rect(
            Rect {
                x: left + width + 1.,
                y: r.y + height * 0.15,
                w: 1.5,
                h: height * 0.8,
            },
            WHITE,
        );
    }
    c.clip = old;
    if active {
        c.hits.push(Hit {
            rect: r,
            action: Action::Field(index),
        });
    }
}
pub(crate) fn checkbox(c: &mut Canvas, res: &Resources, r: Rect, checked: bool, active: bool) {
    c.blit(
        res.tex("interface/checkbox.rttex"),
        Rect {
            x: if checked { 32. } else { 0. },
            y: 0.,
            w: 32.,
            h: 32.,
        },
        r,
        if active { WHITE } else { [255, 255, 255, 90] },
        true,
    );
}
fn plain_width(f: &BitmapFont, text: &str, s: f32) -> f32 {
    let mut plain = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '`' {
            chars.next();
        } else {
            plain.push(c);
        }
    }
    f.text_width(&plain, s)
}
pub(crate) fn wrapped(
    c: &mut Canvas,
    res: &Resources,
    text: &str,
    x: f32,
    y: f32,
    max: f32,
    height: f32,
    color: [u8; 4],
) {
    let (f, s) = res.font(height);
    let mut line = String::new();
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        for word in paragraph.split(' ') {
            let test = if line.is_empty() {
                word.to_string()
            } else {
                format!("{line} {word}")
            };
            if !line.is_empty() && plain_width(f, &test, s) > max {
                lines.push(std::mem::take(&mut line));
                line = word.to_string();
            } else {
                line = test;
            }
        }
        lines.push(std::mem::take(&mut line));
    }
    let mut carry = String::new();
    for (i, line) in lines.iter().enumerate() {
        let rendered = format!("{carry}{line}");
        c.text(f, &rendered, x, y + i as f32 * height, s, color, false);
        let mut it = line.chars();
        while let Some(ch) = it.next() {
            if ch == '`' {
                if let Some(code) = it.next() {
                    carry = if code == '`' {
                        String::new()
                    } else {
                        format!("`{code}")
                    };
                }
            }
        }
    }
}

#[path = "talk_bubble.rs"]
mod talk_bubble;

#[cfg(test)]
mod parallel_tests {
    use super::*;

    /// A patterned sprite with clear, half-clear and solid texels.
    fn sprite() -> TextureData {
        let (width, height) = (16, 16);
        let rgba = (0..width * height)
            .flat_map(|i| [(i * 7) as u8, (i * 13) as u8, (i * 29) as u8, [0, 90, 255, 255][i % 4]])
            .collect();
        TextureData {
            key: Default::default(),
            width: width as u32,
            height: height as u32,
            original_width: width as u32,
            original_height: height as u32,
            rgba,
        }
    }

    /// Pictures are loaded with their colours times their alpha, and blend modes 0 and 1 multiply by
    /// it once more; seen with the glow of Master Magic (12432) in the running game.
    #[test]
    fn additive_and_darkening_pictures_count_their_alpha_twice() {
        let mut t = sprite();
        t.rgba.chunks_exact_mut(4).for_each(|p| p.copy_from_slice(&[200, 200, 200, 128]));
        let whole = Rect { x: 0., y: 0., w: 16., h: 16. };
        let drawn = |additive: bool, darkens: bool, angle: f32| {
            let mut c = Canvas::new(16, 16);
            c.fill([40, 40, 40, 255]);
            (c.additive, c.darkens) = (additive, darkens);
            c.blit_rotated(&t, whole, whole, WHITE, false, angle, [8., 8.]);
            c.pixels[(8 * 16 + 8) * 4]
        };
        for angle in [0., 90.] {
            assert_eq!([(false, false), (false, true), (true, false)].map(|(a, d)| drawn(a, d, angle)), [120, 70, 90]);
        }
    }
    #[test]
    fn banded_drawing_matches_a_single_pass() {
        let t = sprite();
        let whole = Rect { x: 0., y: 0., w: 16., h: 16. };
        // Every primitive, placed across the whole height so it crosses band edges.
        let draw = |c: &mut Canvas| {
            c.fill([20, 30, 40, 255]);
            c.blit(&t, whole, Rect { x: -3.5, y: 2.25, w: 150., h: 251. }, WHITE, true);
            c.blit(&t, whole, Rect { x: 40., y: 5., w: 64., h: 230. }, [0, 0, 0, 128], false);
            c.hud_button(&t, Rect { x: 10., y: 100., w: 90., h: 120. });
            c.rect(Rect { x: 5., y: 1., w: 30., h: 254. }, [200, 10, 10, 100]);
            c.blit_rotated(&t, whole, Rect { x: 30., y: 40., w: 90., h: 180. }, WHITE, false, 33., [75., 130.]);
            for y in -2..260 {
                c.pixel(100, y, [1, 2, 3, 200]);
            }
            c.additive = true;
            c.blit(&t, whole, Rect { x: 20., y: 0., w: 80., h: 256. }, WHITE, false);
            c.additive = false;
            c.hits.push(Hit { rect: whole, action: Action::WorldMenu });
        };
        let mut single = Canvas::new(128, 256);
        draw(&mut single);
        let mut banded = Canvas::new(128, 256);
        // Twice, so that the second pass reuses the bands.
        for _ in 0..2 {
            banded.hits.clear();
            banded.banded(&draw);
            assert_eq!(banded.pixels, single.pixels);
            assert_eq!(banded.hits.len(), 1);
            assert!(!banded.additive);
        }
    }

    /// Camera places of the running 5.63 game at zoom 2, where its background's scale was 1.
    #[test]
    fn the_hills_of_the_default_sky_do_not_follow_the_zoom() {
        for (camera, far, middle, near) in [(1514., -303., -606., -909.), (554., -111., -222., -333.)] {
            assert_eq!([0.2, 0.4, 0.6].map(|depth| super::hill_shift(camera, depth)), [far, middle, near]);
        }
    }
    #[test]
    fn filtering_matches_the_per_channel_formula() {
        let mut seed = 1u32;
        let mut next = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            seed >> 16
        };
        for i in 0..50_000 {
            let taps: [[u8; 4]; 4] =
                std::array::from_fn(|_| std::array::from_fn(|_| [0, 1, 254, 255, next() as u8][next() as usize % 5]));
            // Halves are where rounding can differ.
            let mut fraction = || if i % 2 == 0 { [0., 0.25, 0.5, 0.75][next() as usize % 4] } else { next() as f32 / 65536. };
            let (fx, fy) = (fraction(), fraction());
            let expected: [u8; 4] = std::array::from_fn(|k| {
                let [a, b, c, d] = taps.map(|tap| f32::from(tap[k]));
                ((a * (1. - fx) + b * fx) * (1. - fy) + (c * (1. - fx) + d * fx) * fy).round() as u8
            });
            assert_eq!(bilinear(taps, fx, fy), expected, "{taps:?} {fx} {fy}");
        }
    }
}

#[cfg(test)]
pub(crate) fn cove_sky(c: &mut Canvas) {
    cove::sky(c, true);
}
