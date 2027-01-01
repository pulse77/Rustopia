// SPDX-License-Identifier: MIT
use super::*;

const NOW: Duration = Duration::ZERO;

fn close(a: [f32; 2], b: [f32; 2]) {
    assert!(a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.05), "{a:?} is not {b:?}");
}
/// An empty world of 8 by 8 tiles, and somebody whose middle is in the middle of tile (3, 3).
fn scene() -> (World, Player) {
    let (mut world, _, mut p) = crate::avatar::tests::scene();
    for tile in &mut world.tiles {
        (tile.foreground, tile.background, tile.flags) = (0, 0, 0);
    }
    (p.size, p.position, p.facing_left) = ([20., 30.], [102., 97.], false);
    (p.clothing, p.state) = ([0; 9], [0; 2]);
    (world, p)
}
fn sheet(width: u32, height: u32) -> TextureData {
    let rgba = vec![255; (width * height * 4) as usize];
    TextureData { key: Default::default(), width, height, original_width: width, original_height: height, rgba }
}
fn textures() -> HashMap<String, TextureData> {
    HashMap::from([(PARTICLES.to_owned(), sheet(256, 512)), (TILE_OVERLAY.to_owned(), sheet(64, 32))])
}
fn painted(c: &Canvas, x: usize, y: usize) -> bool {
    c.pixels[(y * c.width as usize + x) * 4] != 0
}
const CAMERA: Camera = Camera { origin: [0.; 2], zoom: 1. };

#[test]
fn a_clock_runs_on_from_the_time_of_the_server() {
    let mut clock = ServerClock::default();
    // 18:54:57, from a captured OnSetBux.
    clock.set(68_097., Duration::from_secs(10));
    assert_eq!(clock.seconds(Duration::from_secs(10)), 68_097);
    close(clock.angles(Duration::from_secs(10)), [329.7, 207.475]);
    // Three o'clock at night and in the afternoon look the same.
    clock.set(10_800., NOW);
    close(clock.angles(NOW), [0., 90.]);
    close(clock.angles(Duration::from_secs(43_200)), [0., 90.]);
    // Past midnight.
    clock.set(86_399., NOW);
    assert_eq!(clock.seconds(Duration::from_millis(1999)), 0);
}

#[test]
fn only_the_three_wall_clocks_have_hands() {
    assert_eq!(clock_face(1482), clock_face(2252));
    assert_eq!(clock_face(1484), None);
    close(clock_face(7864).unwrap().0, [16., 13.714]);
    let (mut world, _) = scene();
    let draw = |world: &World| {
        let mut c = Canvas::new(64, 64);
        draw_clocks(&mut c, &textures(), &CAMERA, world, (0..2, 0..2), &ServerClock::default(), NOW);
        c
    };
    assert!(!painted(&draw(&world), 48, 16));
    world.tiles[1].foreground = 1482;
    let c = draw(&world);
    assert!(painted(&c, 48, 16) && !painted(&c, 16, 16) && !painted(&c, 48, 48));
}

fn fisher() -> (World, Player) {
    let (world, mut p) = scene();
    p.clothing[HAND] = 2912;
    p.pose.fishing(Some([4, 4]), 112.);
    (p.pose.angles[1], p.pose.timer) = (0., 1.);
    (world, p)
}

#[test]
fn a_line_needs_a_rod_and_somebody_who_fishes() {
    let (world, mut p) = fisher();
    assert!(fishing_line(&p, &world, NOW).is_some());
    p.clothing[HAND] = 2914;
    assert_eq!(fishing_line(&p, &world, NOW), None);
    p.clothing[HAND] = 10262;
    assert!(fishing_line(&p, &world, NOW).is_some());
    p.pose.fishing(None, 112.);
    assert_eq!(fishing_line(&p, &world, NOW), None);
}

#[test]
fn the_bobber_flies_from_the_hand_and_floats_beside_the_avatar() {
    let (mut world, mut p) = fisher();
    let line = fishing_line(&p, &world, NOW).unwrap();
    // The feet are at (112, 127).
    close(line.hand, [121., 121.]);
    close(line.bobber, [144., 137.]);
    assert_eq!((line.cell, line.angle, line.flipped), ([3, 8], 0., false));
    // A quarter of 5000, 3500, 2000 and 600 ms.
    close([fishing_line(&p, &world, Duration::from_millis(1250)).unwrap().bobber[0], 0.], [151., 0.]);
    close([fishing_line(&p, &world, Duration::from_millis(875)).unwrap().bobber[1], 0.], [140., 0.]);
    close([fishing_line(&p, &world, Duration::from_millis(500)).unwrap().angle, 0.], [10., 0.]);
    assert_eq!(fishing_line(&p, &world, Duration::from_millis(150)).unwrap().cell, [4, 8]);
    p.pose.timer = 0.;
    close(fishing_line(&p, &world, NOW).unwrap().bobber, line.hand);
    p.pose.timer = 0.25;
    close(fishing_line(&p, &world, NOW).unwrap().bobber, [132.5, 129.]);
    // In a dinghy on the water it floats higher; on land the dinghy changes nothing.
    p.pose.timer = 1.;
    p.clothing[SHOES] = FISHING_DINGHY;
    close(fishing_line(&p, &world, NOW).unwrap().bobber, [144., 137.]);
    world.tiles[3 * 8 + 3].flags |= WATER;
    close(fishing_line(&p, &world, NOW).unwrap().bobber, [144., 105.]);
    p.facing_left = true;
    let line = fishing_line(&p, &world, NOW).unwrap();
    close(line.hand, [103., 121.]);
    close(line.bobber, [80., 105.]);
}

#[test]
fn a_line_is_two_pixels_wide() {
    let mut c = Canvas::new(32, 32);
    draw_line(&mut c, [4., 10.], [20., 10.], WHITE);
    let rows: Vec<_> = (0..32).filter(|&y| painted(&c, 12, y)).collect();
    assert_eq!(rows, [9, 10]);
    assert!(painted(&c, 4, 10) && painted(&c, 19, 10) && !painted(&c, 20, 10));
}

#[test]
fn whoever_sits_or_sleeps_is_drawn_first() {
    let (_, base) = scene();
    let mut actors: BTreeMap<i32, Player> = (1..=4)
        .map(|id| {
            let mut p = base.clone();
            p.net_id = id;
            (id, p)
        })
        .collect();
    let order = |actors: &BTreeMap<i32, Player>| draw_order(actors).iter().map(|p| p.net_id).collect::<Vec<_>>();
    assert_eq!(order(&actors), [1, 2, 3, 4]);
    actors.get_mut(&3).unwrap().extra.seat.sitting = true;
    let sleeper = actors.get_mut(&4).unwrap();
    sleeper.extra.seat.bed = true;
    sleeper.pose.state = crate::avatar_animation::AnimationState::Emote(Emote::Sleep);
    assert_eq!(order(&actors), [3, 4, 1, 2]);
}

#[test]
fn a_charge_aims_ahead_of_the_avatar() {
    let (mut world, p) = scene();
    let mut other = p.clone();
    other.net_id = 2;
    other.position = [134., 97.];
    let mut actors = BTreeMap::from([(1, p)]);
    // The left edge of the box is at 102: 134 and 166 are in the tiles 4 and 5.
    assert_eq!(charge_target(&world, &actors, 1), Some([5, 3]));
    world.tiles[3 * 8 + 4].background = 14;
    assert_eq!(charge_target(&world, &actors, 1), Some([4, 3]));
    world.tiles[3 * 8 + 4].background = 0;
    world.tiles[3 * 8 + 5].foreground = 2;
    assert_eq!(charge_target(&world, &actors, 1), Some([5, 3]));
    // Somebody in front of a block is hit before it.
    actors.insert(2, other);
    assert_eq!(charge_target(&world, &actors, 1), Some([4, 3]));
    let player = actors.get_mut(&1).unwrap();
    player.facing_left = true;
    assert_eq!(charge_target(&world, &actors, 1), Some([1, 3]));
    actors.get_mut(&1).unwrap().position[0] += 32.;
    assert_eq!(charge_target(&world, &actors, 1), Some([2, 3]));
    assert_eq!(charge_target(&world, &actors, 9), None);
}

#[test]
fn a_selected_tile_is_marked_for_half_a_minute() {
    let (world, _) = scene();
    let words = |words: &[i32]| words.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>();
    assert!(SelectedTile::new(1, &[], NOW).forbidden.is_empty());
    assert!(SelectedTile::new(1, &words(&[-1, 5]), NOW).forbidden.is_empty());
    // A count larger than the data takes what is there.
    assert_eq!(SelectedTile::new(1, &words(&[9, 5]), NOW).forbidden, [5]);
    let selected = SelectedTile::new(1, &words(&[2, 8, 999, 9]), NOW);
    assert_eq!(selected.forbidden, [8, 999]);
    let draw = |selected: &SelectedTile, now| {
        let mut c = Canvas::new(64, 64);
        selected.draw(&mut c, &textures(), &CAMERA, &world, now);
        [painted(&c, 16, 16), painted(&c, 48, 16), painted(&c, 16, 48), painted(&c, 48, 48)]
    };
    assert_eq!(draw(&selected, NOW), [false, true, true, false]);
    assert_eq!(draw(&selected, Duration::from_secs(30)), [false; 4]);
    assert_eq!(draw(&SelectedTile { index: -1, ..selected }, NOW), [false; 4]);
}

#[test]
fn the_wrench_of_a_supporter_is_larger_and_swings() {
    let (_, mut p) = scene();
    let icon = Rect { x: 50., y: 20., w: 12., h: 12. };
    assert!(supporter_wrench(&p, icon, 1., 190, NOW).is_none());
    p.state[0] = 1 << 24;
    let (rect, tint, angle) = supporter_wrench(&p, icon, 1., 190, Duration::from_millis(750)).unwrap();
    assert_eq!([rect.x, rect.y, rect.w, rect.h], [48., 17., 18., 18.]);
    assert_eq!(tint, [128, 255, 128, 190]);
    close([angle, 0.], [20., 0.]);
}

#[test]
fn whoever_changes_its_layer_comes_last_there() {
    let (_, p) = scene();
    let mut players = crate::avatar::Players::default();
    for id in 1..=3 {
        let mut player = p.clone();
        player.net_id = id;
        players.actors.insert(id, player);
    }
    let order = |players: &mut crate::avatar::Players| {
        settle_layers(players);
        draw_order(&players.actors).iter().map(|p| p.net_id).collect::<Vec<_>>()
    };
    let sit = |players: &mut crate::avatar::Players, id, on| {
        players.actors.get_mut(&id).unwrap().extra.seat.sitting = on;
    };
    assert_eq!(order(&mut players), [1, 2, 3]);
    sit(&mut players, 2, true);
    assert_eq!(order(&mut players), [2, 1, 3]);
    sit(&mut players, 1, true);
    assert_eq!(order(&mut players), [2, 1, 3]);
    sit(&mut players, 2, false);
    assert_eq!(order(&mut players), [1, 3, 2]);
}
