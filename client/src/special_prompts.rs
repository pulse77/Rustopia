// SPDX-License-Identifier: MIT
//! Specialized branches of ProcessTileWeAreDirectlyOver. See docs/research/special-prompts.md.
use super::{ItemDatabase, Prompt, TileExtra, World};
use std::time::Duration;

type Colors = (u32, u32);
const GREEN: Colors = (0x345f41ff, 0x4ea168ff);
const GRAY: Colors = (0x404040ff, 0x969696ff);
const BLUE: Colors = (0x000064ff, 0x6464ffff);

fn word(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        b.get(at..at.checked_add(4)?)?.try_into().ok()?,
    ))
}
fn string(b: &[u8]) -> Option<(String, &[u8])> {
    let n = u16::from_le_bytes(b.get(..2)?.try_into().ok()?) as usize;
    Some((
        String::from_utf8_lossy(b.get(2..2 + n)?).into_owned(),
        b.get(2 + n..)?,
    ))
}
fn item(db: &ItemDatabase, id: u32) -> Option<&crate::items::ItemInfo> {
    db.records
        .get(id as usize)
        .filter(|i| id != 0 && !i.name.is_empty())
}
fn name(db: &ItemDatabase, id: u32) -> Option<String> {
    Some(String::from_utf8_lossy(&item(db, id)?.name).into_owned())
}
fn duration(s: u32) -> String {
    if s >= 3600 {
        format!("{}h {}m", s / 3600, s / 60 % 60)
    } else if s >= 60 {
        format!("{}m {}s", s / 60, s % 60)
    } else {
        format!("{s}s")
    }
}
fn root_line(world: &World, index: usize, db: &ItemDatabase, user: Option<i32>) -> Option<String> {
    let below = index.checked_add(world.width as usize)?;
    let soil = world.tiles.get(below)?;
    let seed = world.tiles[index].foreground;
    // 00927af0 / 00927b5c / 00927bc8 use a six-ID stride.
    let family = |id: u16, first: u16| id >= first && id <= first + 90 && (id - first) % 6 == 0;
    let id = soil.foreground;
    if id == 8772 && family(seed, 8623) {
        return Some("A root is growing...".into());
    }
    if family(id, 8626) {
        let mut line = name(db, id.into())?;
        if world.can_edit(below, user).unwrap_or(false) {
            line.push_str(" (Punch to harvest root)")
        }
        return Some(line);
    }
    if !family(id, 8624) {
        return None;
    }
    // 0093d688 and 0093d7ec. Bit 6 activates the root and bits 5/9 encode its level.
    let level = match soil.flags & 0x260 {
        0x40 => "Level 1",
        0x240 => "Level 2",
        0x60 => "Level 3",
        0x260 => "Level 4",
        _ => "(Inactive)",
    };
    Some(format!("{} `w{level}``", name(db, id.into())?))
}
fn tree(
    world: &World,
    index: usize,
    db: &ItemDatabase,
    user: Option<i32>,
    elapsed: u32,
) -> Option<String> {
    let seed = world.tiles[index].foreground;
    let remaining = db
        .records
        .get(seed as usize)?
        .grow_time
        .saturating_sub(elapsed);
    let mut title = format!("`9{} Tree``", name(db, seed.checked_sub(1)?.into())?);
    if remaining > 0 {
        title.push_str(&format!("\n{}", super::super::harvest_countdown(remaining)));
    } else if world.can_edit(index, user).unwrap_or(false) {
        title.push_str("\n`w(Punch to harvest)``");
    }
    if let Some(root) = root_line(world, index, db, user) {
        title.push('\n');
        title.push_str(&root);
    }
    Some(title)
}
fn silk(b: &[u8], delta: u32) -> Option<String> {
    let (label, body) = string(b.get(1..)?)?;
    // TileExtra::FinalizeGrowth (0094589c), projected from the immutable snapshot.
    let dead = b[0] & 1 != 0;
    let elapsed = if dead { 0 } else { delta };
    let initial_age = word(body, 0)?;
    let age = initial_age.saturating_add(elapsed);
    let initial_food = word(body, 13)?;
    let initial_water = word(body, 17)?;
    let food = initial_food.saturating_sub(elapsed);
    let water = initial_water.saturating_sub(elapsed);
    let initial_sickness = word(body, 25)?;
    let healthy = if initial_sickness == 0 {
        elapsed.min(initial_food.min(initial_water))
    } else {
        0
    };
    let sick = initial_sickness.saturating_add(elapsed - healthy);
    let productive = if sick == 0 {
        elapsed.saturating_sub(86400u32.saturating_sub(initial_age))
    } else {
        healthy
    };
    let silk = word(body, 4)?.saturating_add(productive);
    let mut line = format!("{label} the Silkworm");
    if dead || age > 1_728_000 || sick > 86400 {
        let cause = match (food, water) {
            _ if age >= 1_728_000 => "old age",
            (0, 0) => "neglect",
            (_, 0) => "thirst",
            (0, _) => "starvation",
            _ => "illness",
        };
        return Some(format!(
            "{line}\nR.I.P.\nDied at {} days of {cause}.",
            age / 86400
        ));
    }
    line.push_str(if sick != 0 {
        "\n`2Feeling ill.``"
    } else if food < 43200 {
        "\n`5Hungry!``"
    } else if water < 43200 {
        "\n`1Thirsty!``"
    } else if food >= 259200 {
        "\n`5Stuffed full!``"
    } else if water > 259199 {
        "\n`1Bloated!``"
    } else {
        ""
    });
    if silk >= 86400 {
        line.push_str("\n`9(Punch to collect silk)``")
    }
    Some(line)
}
fn sewing(b: &[u8], db: &ItemDatabase) -> Option<String> {
    let count = word(b, 0)?;
    if count == 0 {
        return None;
    }
    let mut text = format!("Current project:\n{}", name(db, word(b, 4)?)?);
    if count > 1 {
        let stitch = [
            "straight",
            "locking",
            "triple stretch",
            "zigzag",
            "overcasting",
            "saddle",
            "blind",
        ]
        .get(word(b, 8)? as usize)?;
        if count < 3 {
            return None;
        }
        text.push_str(&format!(
            "\n{stitch} stitched to\n{}",
            name(db, word(b, 12)?)?
        ));
    }
    Some(text)
}
fn doneness(time: i32, progress: i32) -> &'static str {
    if time == 0 {
        return "";
    }
    let pct = i64::from(progress) * 100 / i64::from(time).abs();
    if time < 0 {
        return match pct {
            ..100 => "Perfect ",
            100..120 => "Overcooked ",
            _ => "Burnt ",
        };
    }
    match pct {
        ..20 => "Raw ",
        20..40 => "Cold ",
        40..60 => "Uncooked ",
        60..80 => "Underdone ",
        80..95 => "Cooked ",
        95..105 => "Perfect ",
        105..120 => "Well-Done ",
        120..140 => "Overcooked ",
        _ => "Burnt ",
    }
}
fn oven(b: &[u8], db: &ItemDatabase, delta: u32) -> Option<String> {
    let rate = word(b, 0)?;
    let heat = match rate {
        0 => return None,
        3 => "Low",
        6 => "Medium",
        _ => "High",
    };
    let count = word(b, 4)? as usize;
    if count % 2 != 0 {
        return None;
    }
    let pairs = b.get(8..8usize.checked_add(count.checked_mul(4)?)?)?;
    let mut text = format!("Cooking on {heat}");
    for pair in pairs.chunks_exact(8) {
        let id = word(pair, 0)?;
        if matches!(id, 0x11d8 | 0x11dc | 0x2d6 | 0x11da) {
            continue;
        }
        let Some(record) = item(db, id) else { continue };
        if record.cooking_time == u32::MAX {
            continue;
        }
        let progress = i64::from(word(pair, 4)? as i32)
            + i64::from(rate as i32).saturating_mul(i64::from(delta));
        let state = doneness(
            record.cooking_time as i32,
            progress.clamp(i32::MIN as i64, i32::MAX as i64) as i32,
        );
        text.push_str(&format!(
            "\n{state}{}",
            String::from_utf8_lossy(&record.name)
        ));
    }
    Some(text)
}
// FishMaxSize, Android 00b330fc.
fn fish_limit(id: u32) -> u8 {
    match id {
        3000 => 15,
        0xbd2 => 30,
        0xbd6 | 0xd82 | 0x154a => 50,
        0x15ac | 0x15a6 => 60,
        0xbde => 70,
        0xbd8 => 90,
        0xd7c | 0xd80 => 100,
        0xbda | 0xc96 | 0x15b0 => 120,
        0xc98 | 0xd6a | 0xd6c | 0xd6e | 0xd70 | 0xd7a | 0xdd8 | 0xdde | 0xe24 | 0xea2 | 0xeec
        | 0x13ec => 150,
        0xbdc | 0xee6 | 0x15a2 => 160,
        0xc9a => 180,
        0x15c6 | 0x15cc => 190,
        _ => 200,
    }
}
fn mount(b: &[u8], db: &ItemDatabase) -> Option<String> {
    let (label, body) = string(b)?;
    let fish = item(db, word(body, 0)?)?;
    let size = *body.get(4)?;
    let prefix = if fish.action == 64 {
        let grade = match size.cmp(&fish_limit(fish.id)) {
            std::cmp::Ordering::Equal => "Perfect ",
            std::cmp::Ordering::Greater => "Massive ",
            _ => "",
        };
        format!("{grade}{size}lb. ")
    } else {
        "Real Nice ".into()
    };
    let title = format!("{prefix}{}", String::from_utf8_lossy(&fish.name));
    Some(if label.is_empty() {
        format!("A {title}")
    } else {
        format!("\"{label}\"\nThe {title}")
    })
}

fn solar(b: &[u8], delta: u32) -> Option<String> {
    let mode = match b.first()? & 0x18 {
        0 => "Disabled.\n",
        8 => "Only works when splicing\n",
        16 => "Only works when planting\n",
        _ => "",
    };
    let charge = word(b, 1)?.saturating_add(delta).min(86400);
    let detail = if charge == 86400 {
        "Fully charged!".to_owned()
    } else {
        format!("{}% charged", charge * 100 / 86400)
    };
    Some(format!("Solar Collector\n{mode}{detail}"))
}
fn giving(b: &[u8], period: u32, delta: u32, allowed: bool) -> Option<String> {
    if b.first()? & 1 != 0 {
        return None;
    }
    let decoration = *b.get(5)?;
    let left = period.saturating_sub(word(b, 1)?.saturating_add(delta));
    let mut text = "Giving Tree".to_owned();
    if decoration != 0 {
        text.push_str(&format!("\n{decoration}% Decorated"))
    }
    if left > 0 {
        text.push_str(&format!("\n{} to gift!", duration(left)))
    } else if allowed {
        text.push_str("\n(`wPunch to nab a gift!``)")
    }
    Some(text)
}
fn storage(b: &[u8]) -> Option<String> {
    let percent = u64::from(word(b, 0)?) * 5;
    let warning = if percent > 100 {
        "\n`4RISK OF EXPLOSION``"
    } else {
        ""
    };
    Some(format!("Spirit Storage\n{percent}% of Capacity{warning}"))
}

// None delegates to the generic formatter. Some(None) suppresses a recognized
// branch, e.g. an idle oven or an empty mount.
pub(super) fn caption(
    world: &World,
    index: usize,
    db: &ItemDatabase,
    user: Option<i32>,
    now: Duration,
) -> Option<Option<Prompt>> {
    let tile = world.tiles.get(index)?;
    let id = tile.foreground;
    let weather = super::super::active_weather(world);
    let delta = now
        .saturating_sub(tile.received_at)
        .as_secs()
        .min(u32::MAX as u64) as u32;
    let show = |text: Option<String>, colors: Colors| {
        Some(
            text.filter(|t| !t.is_empty())
                .map(|text| Prompt { text, colors }),
        )
    };
    if let Some(TileExtra::Tree(clock)) = &tile.extra {
        return show(tree(world, index, db, user, clock.elapsed), GREEN);
    }
    if id == 4858 && weather != 33 && !matches!(tile.extra, Some(TileExtra::Provider(_))) {
        return show(Some("This only works during `2Balloon Warz``".into()), BLUE);
    }
    let TileExtra::Known { kind, bytes: b } = tile.extra.as_ref()? else {
        return None;
    };
    let record = db.records.get(id as usize)?;
    match (id, *kind) {
        (_, 26) => show(solar(b, delta), GREEN),
        (3200, 28) if matches!(weather, 12 | 13) => Some(None),
        (3200, 28) => show(
            giving(
                b,
                record.audio_volume,
                delta,
                world.can_edit(index, user).unwrap_or(false),
            ),
            GREEN,
        ),
        (3316, 31) => show(silk(b, delta), GRAY),
        (3354, 32) => show(sewing(b, db), GRAY),
        (3194, 27) | (3558, 38) => show(
            word(b, 0).map(|heat| {
                format!(
                    "{}\n{} degrees",
                    String::from_utf8_lossy(&record.name),
                    heat.saturating_sub(delta)
                )
            }),
            BLUE,
        ),
        (3724, 40..=41) => show(storage(b), (0xe2b78a80, 0xc3ff78ff)),
        (_, 47) if record.action == 87 => show(mount(b, db), (0xa4711cff, 0xc6ff33ff)),
        (_, 55) if record.action == 98 => show(oven(b, db, delta), (0x252581ff, 0x2828ffff)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::ProtocolVersion;
    use crate::world::{LockData, TreeGrowth};

    fn fixture() -> (World, ItemDatabase) {
        let (world, mut db, _) = crate::avatar::tests::scene();
        db.records.resize(9000, db.records[1].clone());
        for (id, record) in db.records.iter_mut().enumerate() {
            record.id = id as u32;
            record.name = format!("Item {id}").into_bytes();
        }
        db.records[3200].audio_volume = 14400;
        db.records[4498].action = 98;
        db.records[3810].action = 87;
        db.records[3000].action = 64;
        db.records[3316].action = 72; // Silkworm: 5.63 Init gives action 72 the colour record.
        db.records[1].cooking_time = 100;
        (world, db)
    }
    fn words(data: &[u32]) -> Vec<u8> {
        data.iter().flat_map(|v| v.to_le_bytes()).collect()
    }
    fn replace(w: &mut World, db: &ItemDatabase, id: u16, kind: u8, body: &[u8]) {
        let mut bytes = id.to_le_bytes().to_vec();
        bytes.extend([0, 0, 0, 0, 1, 0, kind]);
        bytes.extend(body);
        w.replace_tile_for_profile(
            0,
            &bytes,
            db,
            Duration::from_secs(10),
            ProtocolVersion::Modern562,
        )
        .unwrap();
    }
    fn prompt(w: &World, db: &ItemDatabase, seconds: u64) -> String {
        super::super::underfoot(w, 0, db, Some(42), Duration::from_secs(seconds), 0)
            .map(|p| p.text)
            .unwrap_or_default()
    }

    #[test]
    fn special_machine_wire_records_and_replacements() {
        let (mut w, db) = fixture();
        for (id, kind, body, expected) in [
            (3194, 27, words(&[350]), "350 degrees"),
            (3558, 38, words(&[120]), "120 degrees"),
            (3724, 41, words(&[20]), "100% of Capacity"),
            (3724, 41, words(&[21]), "RISK OF EXPLOSION"),
            (3354, 32, words(&[3, 1, 3, 2]), "zigzag stitched to\nItem 2"),
            (
                3810,
                47,
                vec![3, 0, 65, 66, 67, 184, 11, 0, 0, 15],
                "Perfect 15lb. Item 3000",
            ),
            (
                4498,
                55,
                words(&[6, 2, 1, 100, 0, 0, 0]),
                "Medium\nPerfect Item 1",
            ),
            // 5.63 0x140696156 thresholds.
            (610, 15, words(&[999]), "Bunny Egg\n99% of maximum size"),
            (610, 15, words(&[1000]), "Massive Bunny Egg!\n100% of maximum size"),
            (610, 15, words(&[1999]), "Massive Bunny Egg!\n199% of maximum size"),
            (610, 15, words(&[2000]), "Bunny Egg\nBiggest egg in the world!"),
        ] {
            replace(&mut w, &db, id, kind, &body);
            assert!(
                prompt(&w, &db, 10).contains(expected),
                "{id}: {}",
                prompt(&w, &db, 10)
            );
            if kind == 55 {
                assert!(prompt(&w, &db, 17).contains("Burnt Item 1"));
            }
        }
        replace(&mut w, &db, 3558, 38, &words(&[10]));
        assert!(prompt(&w, &db, 12).contains("8 degrees"));
        assert!(prompt(&w, &db, 30).contains("0 degrees"));
        replace(&mut w, &db, 4498, 55, &words(&[0, 0, 0, 0, 0]));
        assert!(prompt(&w, &db, 10).is_empty());
        replace(&mut w, &db, 3354, 32, &words(&[0]));
        assert!(prompt(&w, &db, 10).is_empty());
    }

    #[test]
    fn timed_machines_rebase_and_keep_raw_state() {
        let (mut w, db) = fixture();
        let mut solar = vec![16];
        solar.extend(words(&[43199]));
        replace(&mut w, &db, 3078, 26, &solar);
        assert!(prompt(&w, &db, 10).contains("planting"));
        assert!(prompt(&w, &db, 11).contains("50% charged"));
        assert!(prompt(&w, &db, 50000).contains("Fully charged"));
        let mut tree = vec![0];
        tree.extend(words(&[14399]));
        tree.push(80);
        replace(&mut w, &db, 3200, 28, &tree);
        assert!(prompt(&w, &db, 10).contains("80% Decorated\n1s to gift"));
        assert!(prompt(&w, &db, 11).contains("nab a gift"));
        tree[0] = 1;
        replace(&mut w, &db, 3200, 28, &tree);
        assert!(prompt(&w, &db, 11).is_empty());
    }

    #[test]
    fn silkworm_priority_and_death() {
        let (mut w, db) = fixture();
        let mut b = vec![0, 3, 0, 66, 111, 98];
        b.extend(words(&[86400, 86400, 0]));
        b.push(0);
        b.extend(words(&[0, 0, 0, 0]));
        replace(&mut w, &db, 3316, 31, &b);
        let text = prompt(&w, &db, 10);
        assert!(
            text.contains("Bob the Silkworm")
                && text.contains("Hungry")
                && text.contains("collect silk")
        );
        b[0] = 1;
        replace(&mut w, &db, 3316, 31, &b);
        assert!(prompt(&w, &db, 10).contains("neglect"));
    }

    #[test]
    fn roots_append_to_tree_and_permissions_gate_actions() {
        let (mut w, db) = fixture();
        w.tiles[0].foreground = 8623;
        w.tiles[0].extra = Some(TileExtra::Tree(TreeGrowth::new(500, 1, Duration::ZERO)));
        let below = w.width as usize;
        w.tiles[below].foreground = 8772;
        assert!(prompt(&w, &db, 10).contains("A root is growing"));
        w.tiles[below].foreground = 8624;
        for (flag, label) in [
            (0, "Inactive"),
            (64, "Level 1"),
            (0x240, "Level 2"),
            (0x60, "Level 3"),
            (0x260, "Level 4"),
        ] {
            w.tiles[below].flags = flag;
            assert!(prompt(&w, &db, 10).contains(label));
        }
        w.tiles[below].foreground = 8626;
        assert!(prompt(&w, &db, 10).contains("harvest root"));
        w.world_lock = Some(1);
        w.tiles[1].extra = Some(TileExtra::Lock(LockData {
            flags: 0,
            owner: 43,
            access: vec![],
            modern_tail: None,
            guild: None,
        }));
        assert!(!prompt(&w, &db, 10).contains("Punch"));
        w.tiles[0].extra = Some(TileExtra::Door {
            label: vec![],
            flags: 8,
            guild: None,
        });
        assert!(prompt(&w, &db, 10).contains("<Locked>"));
        w.tiles[0].extra = Some(TileExtra::Provider(TreeGrowth::new(500, 0, Duration::ZERO)));
        assert!(!prompt(&w, &db, 10).contains("Punch"));
        w.tiles[0].extra = None;
        w.tiles[0].foreground = 4858;
        assert!(prompt(&w, &db, 10).contains("Balloon Warz"));
    }

    #[test]
    fn short_or_untrusted_payloads_do_not_invent_captions() {
        let (_, db) = fixture();
        assert!(mount(&[255, 255], &db).is_none());
        assert!(sewing(&words(&[3, 1, 9, 2]), &db).is_none());
        assert!(oven(&words(&[3, u32::MAX - 1]), &db, 0).is_none());
        assert!(silk(&[0, 0, 0], 0).is_none());
        assert_eq!(doneness(-100, 99), "Perfect ");
        assert_eq!(doneness(100, 140), "Burnt ");
    }

    #[test]
    fn zombie_sign_and_blank_signs_follow_5_63() {
        // 5.63 140519b76..140519bd7.
        let (mut w, db) = fixture();
        let sign = |label: &[u8]| {
            let mut body = (label.len() as u16).to_le_bytes().to_vec();
            body.extend(label);
            body.extend(7u32.to_le_bytes());
            body
        };
        replace(&mut w, &db, 0x1176, 2, &sign(b"brains"));
        assert_eq!(prompt(&w, &db, 10), "Only zombies can read this mess of slimy handprints!");
        let zombie = super::super::underfoot(&w, 0, &db, Some(42), Duration::from_secs(10), 0x10000);
        assert_eq!(zombie.map(|p| p.text).as_deref(), Some("brains"));
        replace(&mut w, &db, 20, 2, &sign(b"hello"));
        assert_eq!(prompt(&w, &db, 10), "hello");
        replace(&mut w, &db, 20, 2, &sign(b" "));
        assert_eq!(prompt(&w, &db, 10), "");
    }
}
