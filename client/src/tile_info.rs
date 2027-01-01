// SPDX-License-Identifier: MIT
//! Exact caption texts for the tile the local player stands on, with their colour codes.
//! 5.63 NetAvatar::ProcessTileWeAreDirectlyOver `1405183b0` builds one of these strings and
//! shows it through TextManager::AddTextByTile `14044a1a0`. There is no separate info popup.
use crate::items::{ItemDatabase, ItemInfo};
use std::time::Duration;

pub type Colors = (u32, u32);
/// Fill and edge of the caption box, from the dispatcher.
pub const EGG: Colors = (0xf777ffff, 0xffffffff);
pub const GUZZLER_COLORS: Colors = (0x7e1e84ff, 0xd733e1ff);
/// Pineapple Guzzler: extra kind 79 (action 140), one i32 of m_otherData.
pub const GUZZLER: u16 = 10924;
pub const WELL_OF_LOVE: u16 = 10656;

/// Box colours of a block captioned with its stored name.
/// 5.63 1405183b0 names only these blocks: action 88, 3548, 3528 and kind 21.
pub fn named_colors(id: u16, action: u8, extra: &crate::world::TileExtra) -> Option<Colors> {
    Some(match (id, action) {
        (_, 88) => (0x22364aff, 0x598fc4ff),
        (3548, _) => (0x26221aff, 0x64c8ffff),
        _ if id == 3528 || matches!(extra, crate::world::TileExtra::Known { kind: 21, .. }) => (0x1e1e1eff, 0xc8c8c8ff),
        _ => return None,
    })
}

/// IntToTimeSeconds `140d08590` as the captions call it: every non-zero unit.
pub fn time(seconds: u32) -> String {
    let mut parts = Vec::new();
    for (n, one, many) in [
        (seconds / 86400, "day", "days"),
        (seconds / 3600 % 24, "hour", "hours"),
        (seconds / 60 % 60, "min", "mins"),
        (seconds % 60, "secs", "secs"),
    ] {
        if n != 0 {
            parts.push(format!("{n} {}", if n == 1 { one } else { many }));
        }
    }
    if parts.is_empty() { "None".into() } else { parts.join(", ") }
}

/// ItemInfo::GetBaseName `14065cdf0` families: first ID, last ID, name.
const FAMILIES: &[(u32, u32, &str)] = &[
    (0x246, 0x24f, "Wizard Hat"),
    (0x268, 0x26b, "Cuddly Bunny"),
    (0x272, 0x289, "Tangram"),
    (0x2e6, 0x2ed, "Card Block"),
    (0x322, 0x32d, "Growsaber"),
    (0x4ea, 0x4f7, "Surgical Tool"),
    (0x81a, 0x891, "Superhero Uniform"),
    (0x892, 0x89b, "Super Logo"),
    (0x8f4, 0x8fd, "Fire Superpower Card"),
    (0x904, 0x90d, "Ice Superpower Card"),
    (0x910, 0x919, "Muscle Superpower Card"),
    (0x91c, 0x925, "Lightning Superpower Card"),
    (0xa58, 0xa63, "Fashionable"),
    (0xa64, 0xa6f, "Stylin'"),
    (0xa70, 0xa7b, "High Heels"),
    (0xa7c, 0xa87, "Purse"),
    (0xafe, 0xb11, "Number Block"),
    (0xb12, 0xb25, "Number"),
    (0xd96, 0xda5, "Paint Bucket"),
    (0xdac, 0xdb7, "Crayon"),
    (0x10d4, 0x10df, "Surgical Tool"),
    (0x12b0, 0x12b7, "Statue"),
    (0x1628, 0x1631, "Command - Move"),
    (0x1632, 0x1639, "Command - Basic Shot"),
    (0x163a, 0x1641, "Command - Improved Shot"),
    (0x1642, 0x1649, "Command - Long Shot"),
    (0x168a, 0x1693, "Growmoji"),
    (0x16ac, 0x16b5, "Growmoji"),
    (0x16ca, 0x16dd, "Guild Flag - Tatters"),
    (0x16de, 0x16f1, "Guild Flag - Arrow"),
    (0x16f2, 0x1705, "Guild Flag - Wave"),
    (0x1706, 0x1719, "Guild Flag - Peak"),
    (0x171a, 0x172d, "Guild Flag - Shield"),
    (0x1976, 0x198d, "Star Tool"),
    (0x20c8, 0x20cf, "Mutant Mixers"),
    (0x2e02, 0x2e07, "Gummy Bear Block"),
    (0x3404, 0x3407, "Denim"),
    (0x359c, 0x359d, "Denim"),
    (0x35a0, 0x35a1, "Denim"),
];

/// ItemInfo::GetBaseName: items with flag 0x800 go by their family. `own` keeps an even
/// ID's own name (the oven and the fish mount pass true).
pub fn base_name(item: &ItemInfo, own: bool) -> String {
    if item.flags & 0x800 != 0 && !(own && item.id % 2 == 0) {
        if let Some((_, _, family)) = FAMILIES.iter().find(|f| (f.0..=f.1).contains(&item.id)) {
            return format!("{family}{}", if item.id % 2 == 1 { " Seed" } else { "" });
        }
    }
    String::from_utf8_lossy(&item.name).into_owned()
}

/// ItemInfo::GetTreeName `1406677c0`, from the seed or its block.
pub fn tree_name(db: &ItemDatabase, id: u16) -> Option<String> {
    Some(match id {
        2034 | 2035 => "`6Cosmic Tree``".into(),
        2036 | 2037 => "`6Galactic Tree``".into(),
        4454 | 4455 => "`2Mutated Tree``".into(),
        _ => format!("{} Tree", base_name(db.records.get(usize::from(id & !1))?, false)),
    })
}

/// Tile::GetTreeString `1406991a0`, without the root line.
pub fn tree(db: &ItemDatabase, seed: u16, remaining: u32, can_edit: bool) -> Option<String> {
    let suffix = if remaining > 0 {
        format!("\n`w{} to harvest``", time(remaining))
    } else if can_edit {
        "\n`w(Punch to harvest)``".into()
    } else {
        String::new()
    };
    Some(format!("`9{}{suffix}``", tree_name(db, seed)?))
}

/// Tile::GetRootString `140697640` for a growing root. `level` is the RootsData level
/// (0..=3) when the tile has that component; the tile flags decide otherwise.
pub fn root(item: &ItemInfo, flags: u16, level: Option<u8>) -> String {
    let state = match level {
        Some(n) => format!("Level {}", u32::from(n) + 1),
        None => match flags & 0x260 {
            0x40 => "Level 1",
            0x240 => "Level 2",
            0x60 => "Level 3",
            0x260 => "Level 4",
            _ => "(Inactive)",
        }
        .into(),
    };
    format!("`9{}```w {state}``", base_name(item, false))
}

pub fn mature_root(item: &ItemInfo, can_edit: bool) -> String {
    let hint = if can_edit { "\n`w(Punch to harvest root)``" } else { "" };
    format!("`9{}``{hint}", base_name(item, false))
}

/// Tile::GetProviderString `140696e30`.
pub fn provider(item: &ItemInfo, remaining: u32, can_edit: bool) -> String {
    let suffix = if remaining > 0 {
        format!("\nReady in {}", time(remaining))
    } else if can_edit {
        " (`wPunch to collect``)".into()
    } else {
        String::new()
    };
    format!("`7{}{suffix}``", base_name(item, false))
}

/// The Well of Love branch of GetProviderString: only the world owner sees its progress.
pub fn well_of_love(item: &ItemInfo, collected: i32, is_owner: bool) -> String {
    let goal = item.grow_time as i32 / 60;
    let suffix = if !is_owner {
        String::new()
    } else if collected < goal {
        format!("\n({collected}/{goal})")
    } else {
        "\n(`wPunch to collect``)".into()
    };
    format!("`7{}{suffix}``", base_name(item, false))
}

/// Tile::GetGivingTreeString `140695870`.
pub fn giving_tree(decoration: u8, remaining: u32, can_edit: bool) -> String {
    let mut text = "`7Giving Tree".to_owned();
    if decoration != 0 {
        text.push_str(&format!("\n{decoration}% Decorated"));
    }
    if remaining > 0 {
        text.push_str(&format!("\n{} to gift!", time(remaining)));
    } else if can_edit {
        text.push_str(" (`wPunch to nab a gift!``)");
    }
    text + "``"
}

/// Tile::GetSilkWormString `140698160`: the heading, and the lines of a dead worm.
pub fn silkworm(name: &str) -> String {
    format!("`7{name} the Silkworm``")
}
pub fn dead_silkworm(name: &str, days: u32, cause: &str) -> String {
    format!("{}\n`7R.I.P.``\n`7Died at {days} days of {cause}.``", silkworm(name))
}

/// Tile::GetOvenString `1406966b0` heading. None while the oven is off.
pub fn oven_heading(rate: u32) -> Option<&'static str> {
    Some(match rate {
        0 => return None,
        3 => "`wCooking on Low``",
        6 => "`wCooking on ```9Medium``",
        _ => "`wCooking on ```4High``",
    })
}

/// One food line of the oven, starting with its line break.
pub fn oven_line(food: &ItemInfo, progress: i32) -> String {
    let time = food.cooking_time as i32;
    let percent = i64::from(progress) * 100 / i64::from(time).abs().max(1);
    let state = match (time, percent) {
        (0, _) => "`8 ",
        (..0, ..100) => "`8Perfect ",
        (..0, 100..120) => "`#Overcooked ",
        (..0, _) => "`bBurnt ",
        (_, ..20) => "`3Raw ",
        (_, 20..40) => "`7Cold ",
        (_, 40..60) => "`0Uncooked ",
        (_, 60..80) => "`9Underdone ",
        (_, 80..95) => "`6Cooked ",
        (_, 95..105) => "`8Perfect ",
        (_, 105..120) => "`4Well-Done ",
        (_, 120..140) => "`#Overcooked ",
        _ => "`bBurnt ",
    };
    format!("\n{state}{}``", base_name(food, true))
}

/// Tile::GetFishMountString `140694ef0`. `limit` is the species' maximum size.
pub fn fish_mount(label: &str, fish: &ItemInfo, size: u8, limit: u8) -> String {
    let start = if label.is_empty() { "A ".into() } else { format!("\"{label}\"\nThe ") };
    let name = base_name(fish, true);
    if fish.action != 64 {
        return format!("{start}`9Real Nice`` {name}");
    }
    let grade = match size.cmp(&limit) {
        std::cmp::Ordering::Equal => "`9Perfect ",
        std::cmp::Ordering::Greater => "`9Massive ",
        std::cmp::Ordering::Less => "",
    };
    format!("{start}{grade}{size}lb.`` {name}")
}

/// Tile::GetSolarCollectorString `140698700`; charge in seconds, full at 86400.
pub fn solar(flags: u8, charge: u32) -> String {
    let mode = match flags & 0x18 {
        0 => "`4Disabled.``\n",
        8 => "`1Only works when splicing``\n",
        16 => "`1Only works when planting``\n",
        _ => "",
    };
    let state = if charge >= 86400 {
        "Fully charged!".into()
    } else {
        format!("{}% charged", charge * 100 / 86400)
    };
    format!("`2Solar Collector\n{mode}{state}``")
}

/// Tile::GetSpiritStorageString `140698be0`.
pub fn spirit_storage(percent: u64) -> String {
    if percent > 100 {
        format!("`2Spirit Storage``\n`4{percent}% of Capacity``\n`4RISK OF EXPLOSION``")
    } else {
        format!("`2Spirit Storage``\n{percent}% of Capacity")
    }
}

/// Forge `140695510` and Steam Engine `140698f30`.
pub fn heat(id: u16, degrees: u32) -> String {
    let name = if id == 3194 { "Forge" } else { "Steam Engine" };
    format!("`4{name}``\n{degrees} degrees``")
}

/// Tile::GetMagicEggString `140696080`.
pub fn egg(size: u32) -> String {
    let percent = size.wrapping_mul(100) / 1000;
    let text = match size {
        2000.. => "Bunny Egg\nBiggest egg in the world!".into(),
        1000.. => format!("Massive Bunny Egg!\n{percent}% of maximum size"),
        _ => format!("Bunny Egg\n{percent}% of maximum size"),
    };
    format!("`7{text}``")
}

/// The Pineapple Guzzler branch at `1405195da`: each feeding adds a quarter.
pub fn guzzler(item: &ItemInfo, fed: i32) -> String {
    let chance = fed as f32 * 0.25;
    let color = match chance {
        c if c > 0.74 => "`4",
        c if c > 0.49 => "`8",
        c if c > 0.24 => "`9",
        _ => "`o",
    };
    let percent = (chance * 100.) as i32;
    format!("`9{}``\n{color}{percent}% Chance to Explode``", base_name(item, false))
}

const FADE_IN: Duration = Duration::from_millis(300);
/// TextItem::GetTiming (TIMING_FAST) and the fade-out are both this long, so a caption
/// starts to fade as soon as the player leaves the tile.
const LIFE: Duration = Duration::from_millis(1000);

/// Captions on screen: the tile underfoot plus those still fading out. The alpha is
/// GetFadeAlphaFromTime `140d0ed20` with the 300/1000 ms arguments at `14044b598`; keeping
/// a caption alive by calling again is read in 5.43 only.
#[derive(Debug)]
pub struct Fading<T> {
    items: Vec<(usize, T, Duration, Duration)>,
}

impl<T> Default for Fading<T> {
    fn default() -> Self {
        Self { items: Vec::new() }
    }
}

impl<T> Fading<T> {
    /// Once per presented frame, with the caption underfoot if there is one.
    pub fn advance(&mut self, now: Duration, underfoot: Option<(usize, T)>) {
        self.items.retain(|(_, _, born, seen)| *born <= now && now < *seen + LIFE);
        let Some((tile, caption)) = underfoot else { return };
        match self.items.iter_mut().find(|i| i.0 == tile) {
            Some(item) => (item.1, item.3) = (caption, now),
            None => self.items.push((tile, caption, now, now)),
        }
    }
    pub fn clear(&mut self) {
        self.items.clear();
    }
    /// When the caption of `tile` came up; now, when it has not.
    pub fn born(&self, tile: usize, now: Duration) -> Duration {
        self.items.iter().find(|i| i.0 == tile).map_or(now, |i| i.2)
    }
    /// Tile index, caption and alpha; under a tenth nothing is drawn.
    pub fn visible(&self, now: Duration) -> impl Iterator<Item = (usize, &T, f32)> {
        self.items.iter().filter_map(move |(tile, caption, born, seen)| {
            let left = now.saturating_sub(*seen);
            let alpha = if left.is_zero() {
                (now.saturating_sub(*born).as_secs_f32() / FADE_IN.as_secs_f32()).min(1.)
            } else {
                1. - (left.as_secs_f32() / LIFE.as_secs_f32()).min(1.)
            };
            (alpha >= 0.1).then_some((*tile, caption, alpha))
        })
    }
}

#[cfg(test)]
#[path = "tile_info_tests.rs"]
mod tests;
