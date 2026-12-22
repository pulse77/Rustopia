use super::*;
use crate::{
    auction::tests::{database, world_with},
    inventory::Stack,
};

/// Two auctions, 5000 free, 7000 in all, 2000 held back, and the next page.
fn reply(next: u8) -> Vec<u8> {
    let mut out = vec![0x95, 0x92];
    for (item, name) in [(2u8, "SHOP"), (4, "TEST")] {
        out.extend([0x94, item, 0xcd, 0x03, 0xe8, 0xce, 0, 0, 0x0f, 0xa0, 0xa0 | name.len() as u8]);
        out.extend(name.as_bytes());
    }
    out.extend([0xd3, 0, 0, 0, 0, 0, 0, 0x13, 0x88, 0xcd, 0x1b, 0x58, 0xd1, 0x07, 0xd0, next]);
    out
}

fn items() -> ItemDatabase {
    let mut items = database();
    for (id, _) in LOCKS {
        items.records[usize::from(id)].max_amount = 200;
    }
    items
}

fn backpack(capacity: u32, stacks: &[(u16, u8)]) -> Inventory {
    let stacks = stacks.iter().map(|&(id, amount)| (id, Stack { amount, flags: 0 })).collect();
    Inventory { capacity, stacks, ..Default::default() }
}

fn send(text: &str) -> Do {
    Do::Send(text.into())
}

fn opened(name: &[u8]) -> WorldLockStorage {
    let mut storage = WorldLockStorage::default();
    assert_eq!(storage.open(name), Some(send("action|worldlock_storage_getpage\npageIndex|-1\n")));
    storage.receive("OnWorldLockStorageResponse", &[Some(Variant::String(reply(0)))]).unwrap();
    storage
}

const PROFILE: &[u8] = b"show_world_lock_storage";

#[test]
fn a_reply_replaces_what_is_shown() {
    let mut storage = opened(PROFILE);
    storage.receive("OnWorldLockStorageResponse", &[Some(Variant::String(reply(0xfe)))]).unwrap();
    let bank = storage.bank.as_ref().unwrap();
    assert_eq!((bank.deposited, bank.blocked, bank.page, bank.list.len()), (5000, 2000, -2, 2));
    let first = Listing { item: 2, locked: 1000, end: 4000, world: "SHOP".into() };
    assert_eq!(bank.list[0], first);
    assert_eq!(bank.request(), None, "no page after the last");
}

#[test]
fn bad_replies_change_nothing() {
    let mut storage = opened(PROFILE);
    let whole = reply(0);
    // Not a list, a text for a number, a number for the auctions, endless nesting, a huge count.
    let bad: [&[u8]; 6] = [&[], &[7], &[0x92, 0x90, 0xa1, b'x'], &[0x91, 1], &[0x91; 40], &[0xdd, 255, 255, 255, 255]];
    for bytes in bad.into_iter().chain((1..whole.len()).map(|end| &whole[..end])) {
        assert!(storage.receive("OnWorldLockStorageResponse", &[Some(Variant::String(bytes.to_vec()))]).is_err());
    }
    assert_eq!(storage.bank.as_ref().unwrap().deposited, 5000);
    assert_eq!(read_reply(&[0x91, 0x90]), Ok(Reply::default()), "missing fields are 0");
    let mut closed = WorldLockStorage::default();
    assert_eq!(closed.receive("OnWorldLockStorageResponse", &[None]), Ok(()));
}

#[test]
fn locks_count_and_split_by_their_worth() {
    let mut items = items();
    let inventory = backpack(20, &[(7188, 2), (1796, 3), (242, 4)]);
    assert_eq!(backpack_locks(&inventory, &items), 20_304);
    items.records[7188].flags |= NOT_COUNTED;
    items.records[242].flags |= NOT_COUNTED;
    assert_eq!(backpack_locks(&inventory, &items), 304);
    assert_eq!(split(20_304), [2, 3, 4]);
    assert_eq!(split(MOST_LOCKS), [200, 200, 200]);
}

#[test]
fn room_counts_new_stacks_and_full_ones() {
    let items = items();
    let inventory = backpack(3, &[(242, 190), (1796, 1)]);
    assert!(can_fit_all(&inventory, &items, &[(242, 10), (7188, 1)]));
    assert!(!can_fit_all(&inventory, &items, &[(242, 11)]));
    assert!(!can_fit_all(&inventory, &items, &[(242, 6), (242, 5)]), "the same item adds up");
    let full = backpack(2, &[(242, 1), (1796, 1)]);
    assert!(can_fit_all(&full, &items, &[]));
    assert!(can_fit_all(&full, &items, &[(112, 5000)]), "gems need no place");
    assert!(!can_fit_all(&full, &items, &[(7188, 0)]), "as in the game, even for none");
}

#[test]
fn adding_sends_the_typed_amount_once() {
    let (items, inventory) = (items(), backpack(20, &[(242, 150)]));
    let owner = Owner { inventory: &inventory, items: &items, world: None, net_id: Some(7) };
    let mut storage = opened(PROFILE);
    assert!(storage.click(Click::Confirm, &owner).is_empty());
    storage.click(Click::Add, &owner);
    assert_eq!(storage.bank.as_ref().unwrap().amount.as_ref().unwrap().text, "150");
    storage.type_text("0", &owner);
    let amount = storage.bank.as_ref().unwrap().amount.clone().unwrap();
    assert_eq!(amount.error(5000, 150), Some("You don't have that many in your inventory!"));
    assert!(storage.click(Click::Confirm, &owner).is_empty());
    storage.erase(&owner);
    storage.erase(&owner);
    let sent = storage.click(Click::Confirm, &owner);
    let page = send("action|worldlock_storage_getpage\npageIndex|0\n");
    assert_eq!(sent, [send("action|worldlock_storage_modify_amount\namount|15\ntype|1\n"), page]);
    assert!(storage.click(Click::Confirm, &owner).is_empty(), "the amount window is gone");
}

#[test]
fn withdrawing_needs_the_balance_and_room() {
    let items = items();
    let inventory = backpack(20, &[]);
    let owner = Owner { inventory: &inventory, items: &items, world: None, net_id: None };
    let mut storage = opened(PROFILE);
    storage.click(Click::Withdraw, &owner);
    let amount = |storage: &WorldLockStorage| storage.bank.as_ref().unwrap().amount.clone().unwrap();
    assert_eq!(amount(&storage).value, 5000);
    storage.type_text("0", &owner);
    assert_eq!(amount(&storage).error(5000, 0), Some("You don't have that many in your account!"));
    for text in ["", "abc", "-5", "0"] {
        for _ in 0..AMOUNT_LENGTH {
            storage.erase(&owner);
        }
        storage.type_text(text, &owner);
        assert_eq!(amount(&storage).error(5000, 0), Some("That's not a valid amount!"), "{text:?}");
        assert!(storage.click(Click::Confirm, &owner).is_empty());
    }
    storage.type_text("12345678", &owner);
    assert_eq!(amount(&storage).text.len(), AMOUNT_LENGTH);

    let full = backpack(2, &[(2, 1), (4, 1)]);
    let owner = Owner { inventory: &full, ..owner };
    storage.escape(&owner);
    storage.click(Click::Withdraw, &owner);
    assert!(amount(&storage).error(5000, 0).unwrap().contains("enough space"));
    assert!(storage.click(Click::Confirm, &owner).is_empty());

    let owner = Owner { inventory: &inventory, ..owner };
    storage.escape(&owner);
    storage.click(Click::Withdraw, &owner);
    let sent = storage.click(Click::Confirm, &owner);
    assert_eq!(sent[0], send("action|worldlock_storage_modify_amount\namount|5000\ntype|-1\n"));
}

#[test]
fn back_returns_to_the_profile_and_the_cross_does_not() {
    let (items, inventory) = (items(), Inventory::default());
    let owner = Owner { inventory: &inventory, items: &items, world: None, net_id: Some(7) };
    assert_eq!(opened(PROFILE).click(Click::Back, &owner), [send("action|wrench\n|netid|7\n")]);
    assert!(opened(PROFILE).click(Click::Close, &owner).is_empty());
    let mut panel = opened(b"show_world_lock_storage_from_panel");
    assert!(panel.click(Click::Back, &owner).is_empty() && !panel.is_open());
    assert_eq!(panel.open(b"show_auction_ui"), None);
    assert!(!panel.is_open());
}

#[test]
fn another_world_can_be_visited() {
    let (items, inventory) = (items(), Inventory::default());
    let (mut world, _) = world_with([0; 5]);
    world.name = b"TEST".to_vec();
    let owner = Owner { inventory: &inventory, items: &items, world: Some(&world), net_id: None };
    let mut storage = opened(PROFILE);
    assert!(storage.click(Click::Visit(1), &owner).is_empty() && storage.is_open());
    assert_eq!(storage.click(Click::Visit(0), &owner), [Do::Join("SHOP".into())]);
    assert!(!storage.is_open());
}

#[test]
fn both_windows_stay_on_the_screen() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
    if !root.is_dir() {
        return;
    }
    let res = Resources::load(&root).unwrap();
    let (items, inventory) = (items(), backpack(20, &[(242, 150)]));
    let owner = Owner { inventory: &inventory, items: &items, world: None, net_id: None };
    for size in [[1024, 768], [1920, 1080], [640, 360]] {
        let mut storage = opened(PROFILE);
        let mut c = Canvas::new(size[0], size[1]);
        let scene = Scene { items: &items, world: None, unix: 100, time: 0., device: 1. };
        for buttons in [&[Click::Close, Click::Add, Click::Withdraw, Click::Back][..], &[Click::Back, Click::Confirm]] {
            let list = storage.draw(&mut c, &res, &scene, 150, &mut |_, _, _| {});
            assert_eq!(list[0].1, Click::Nothing);
            assert!(c.clip.is_none());
            for click in buttons {
                assert!(list.iter().any(|(_, c)| c == click), "{click:?} at {size:?}");
            }
            for (r, click) in &list {
                let inside = r.x >= -1. && r.y >= -1. && r.x + r.w <= size[0] as f32 + 1.;
                assert!(inside && r.y + r.h <= size[1] as f32 + 1., "{click:?} at {size:?}");
            }
            storage.click(Click::Add, &owner);
        }
    }
}

/// Both windows. Needs the supplied game files.
#[test]
#[ignore]
fn picture_of_the_bank() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
    let res = Resources::load(&root).unwrap();
    let (items, inventory) = (items(), backpack(20, &[(242, 150)]));
    let owner = Owner { inventory: &inventory, items: &items, world: None, net_id: None };
    let mut storage = opened(PROFILE);
    let scene = Scene { items: &items, world: None, unix: 100, time: 0., device: 1. };
    for name in ["list", "amount"] {
        let mut c = Canvas::new(1024, 768);
        c.rect(Rect { x: 0., y: 0., w: 1024., h: 768. }, [90, 200, 235, 255]);
        storage.draw(&mut c, &res, &scene, 150, &mut |_, _, _| {});
        c.write_png(std::path::Path::new(&format!("target/lock-bank-{name}.png"))).unwrap();
        storage.click(Click::Add, &owner);
    }
}
