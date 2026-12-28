use super::*;

fn event(event: u8, kind: u8, id: u8, pos: [f32; 2], dest: [f32; 2], [a, b]: [i32; 2], speed: f32) -> Event {
    Event { event, npc: Fields { kind, id, pos, dest, a, b, speed } }
}
fn list(npcs: &[Event]) -> (NpcList, Particles) {
    let (mut l, mut p) = (NpcList::default(), Particles::default());
    for &e in npcs {
        l.receive(e, &mut p, |_| false);
    }
    (l, p)
}
fn count(p: &Particles, kind: i32) -> usize {
    p.iter().filter(|p| p.kind == kind).count()
}

#[test]
fn header_and_list_rows_decode_the_same_fields() {
    let mut header = vec![0; 56];
    header[..4].copy_from_slice(&[34, 9, 7, 2]);
    let mut row = vec![1u8, 9, 7];
    for v in [10f32, 20., 30., 40.] {
        row.extend(v.to_le_bytes());
    }
    header[0x18..0x28].copy_from_slice(&row[3..]);
    header[0x28..0x2c].copy_from_slice(&64f32.to_le_bytes());
    header[0x2c..0x30].copy_from_slice(&5i32.to_le_bytes());
    header[0x30..0x34].copy_from_slice(&6i32.to_le_bytes());
    row.extend(5i32.to_le_bytes());
    row.extend(6i32.to_le_bytes());
    row.extend(64f32.to_le_bytes());
    let e = Event::read(&header).unwrap();
    assert_eq!(e, event(2, 9, 7, [10., 20.], [30., 40.], [5, 6], 64.));
    let mut l = NpcList::default();
    l.load(&row).unwrap();
    assert_eq!(l.0, [Npc::from(e.npc)]);
    assert!(l.load(&row[..30]).is_err());
    row[3..7].copy_from_slice(&f32::NAN.to_le_bytes());
    assert!(l.load(&row).is_err());
    l.load(&[0]).unwrap();
    assert!(l.0.is_empty());
    assert!(Event::read(&header[..40]).is_err());
}

#[test]
fn a_ghost_walks_to_its_target_faces_it_and_counts_down() {
    let (mut l, mut p) = list(&[event(2, 1, 3, [100., 0.], [0., 0.], [0, 1000], 50.)]);
    l.tick(0.5, None, &mut p);
    assert_eq!((l.0[0].pos, l.0[0].b, l.0[0].facing_left), ([75., 0.], 500, true));
    // A new target replaces the old one without moving the ghost.
    l.receive(event(3, 0, 3, [9., 9.], [75., 10.], [1, 0], 100.), &mut p, |_| false);
    assert_eq!(l.0[0].pos, [75., 0.]);
    l.tick(0.5, None, &mut p);
    assert_eq!(l.0[0].pos, [75., 10.]);
    // A warp does move it.
    l.receive(event(6, 0, 3, [5., 6.], [5., 6.], [0, 0], 0.), &mut p, |_| false);
    assert_eq!(l.0[0].pos, [5., 6.]);
    assert_eq!(l.0[0].ghost_look(false, 0), None);
    assert_eq!(l.0[0].ghost_look(true, 1), Some(([1, 0], [255, 255, 255, 128])));
}

#[test]
fn a_jar_opens_after_two_seconds_sucks_and_breaks_after_five_more() {
    let (mut l, mut p) = list(&[event(2, JAR, 1, [50., 50.], [50., 50.], [0, 0], 0.)]);
    for _ in 0..19 {
        l.tick(0.1, None, &mut p);
    }
    assert_eq!(l.0[0].a, 0);
    for _ in 0..4 {
        l.tick(0.1, None, &mut p);
    }
    assert_eq!(l.0[0].a, 1);
    assert!(count(&p, 0xc1) > 0 && count(&p, 0xc1) == count(&p, 0xc2));
    for _ in 0..60 {
        l.tick(0.1, None, &mut p);
    }
    assert!(l.0.is_empty());
    assert_eq!(p.sounds, [("audio/punch_glass.wav", [50., 50.])]);
}

#[test]
fn the_ghost_machine_sucks_with_its_own_dot_and_bar() {
    let (mut l, mut p) = list(&[event(2, MACHINE, 1, [50., 50.], [50., 50.], [1, 0], 0.)]);
    for _ in 0..4 {
        l.tick(0.1, None, &mut p);
    }
    assert!(count(&p, 0xef) > 0 && count(&p, 0xef) == count(&p, 0xf0));
    assert_eq!(count(&p, 0xc1) + count(&p, 0xc2), 0);
}

#[test]
fn capture_removes_the_ghost_and_its_jar_but_not_the_boss() {
    let at = [8., 8.];
    let (mut l, mut p) = list(&[
        event(2, 1, 1, at, at, [0; 2], 0.),
        event(2, JAR, 2, at, at, [0; 2], 0.),
        event(2, 1, 5, at, at, [0; 2], 0.),
    ]);
    // `kind` carries the jar's ID.
    l.receive(event(4, 2, 1, at, at, [0, 0], 0.), &mut p, |_| false);
    assert_eq!(l.0.iter().map(|n| (n.kind, n.id)).collect::<Vec<_>>(), [(1, 5)]);
    assert_eq!(count(&p, 0xb), 10);
    let (mut l, mut p) = list(&[event(2, BOSS_GHOST, 1, at, at, [0; 2], 0.)]);
    l.receive(event(4, 2, 1, at, at, [0, 0], 0.), &mut p, |_| false);
    assert_eq!(l.0.len(), 1);
}

#[test]
fn adding_a_known_id_replaces_that_npc() {
    let at = [8., 8.];
    let (l, _) = list(&[event(2, 1, 1, at, at, [0; 2], 0.), event(2, PINATA, 1, [9., 9.], at, [0; 2], 0.)]);
    assert_eq!(l.0.iter().map(|n| (n.kind, n.pos)).collect::<Vec<_>>(), [(PINATA, [9., 9.])]);
}

#[test]
fn bees_follow_their_swarm() {
    let (mut l, mut p) = list(&[event(2, BEES, 4, [100., 100.], [200., 100.], [0; 2], 100.)]);
    assert_eq!(count(&p, 0xc5), 6);
    let before: Vec<_> = p.iter().map(|b| b.pos[0]).collect();
    l.tick(0.1, None, &mut p);
    assert_eq!(l.0[0].pos, [110., 100.]);
    for (bee, x) in p.iter().zip(before) {
        assert!((bee.pos[0] - x - 10.).abs() < 0.001 && bee.hit == 4);
    }
}

#[test]
fn blasts_kill_only_a_vulnerable_avatar_they_enter() {
    let victim = Victim { center: [60., 15.], position: [50., 0.], size: [20., 30.], vulnerable: true };
    let (mut l, mut p) = list(&[event(2, BLAST, 1, [0., 15.], [0.; 2], [0, 100], 0.)]);
    assert!(l.tick(0.1, Some(victim), &mut p).is_empty());
    for _ in 0..4 {
        l.tick(0.1, None, &mut p);
    }
    let safe = Victim { vulnerable: false, ..victim };
    assert!(l.clone().tick(0.1, Some(safe), &mut p).is_empty());
    assert_eq!(l.tick(0.1, Some(victim), &mut p), [Touch::Deadly]);
    l.receive(event(7, 0, 1, [1., 2.], [0.; 2], [0; 2], 0.), &mut p, |_| false);
    assert!(l.0.is_empty());
}

#[test]
fn blasters_flash_and_sound_when_they_fire() {
    let (mut l, mut p) = (NpcList::default(), Particles::default());
    let mut asked = Vec::new();
    l.receive(event(2, BLAST, 1, [40., 40.], [0.; 2], [0, 100], 0.), &mut p, |at| {
        asked.push(at);
        true
    });
    assert_eq!((asked, p.sounds), (vec![[40., 40.]], vec![("audio/flame_go.wav", [48., 48.])]));
}

#[test]
fn tentacles_bump_four_times_a_second() {
    let victim = Victim { center: [10., 0.], position: [0.; 2], size: [20.; 2], vulnerable: true };
    let (mut l, mut p) = list(&[event(2, TENTACLE, 1, [0.; 2], [1000., 0.], [0; 2], 1.)]);
    let bumps = (0..20).map(|_| l.tick(0.05, Some(victim), &mut p).len()).sum::<usize>();
    assert!((3..=4).contains(&bumps), "{bumps}");
}

#[test]
fn punches_reach_pinatas_and_need_the_neutron_gear_for_ghosts() {
    let at = [100., 100.];
    let avatar = [[80., 90.], [90., 105.]];
    let (l, _) = list(&[event(2, PINATA, 7, at, at, [0; 2], 0.)]);
    let packet = l.punch([120., 100.], avatar, [0, 0], 0).unwrap();
    assert_eq!((packet[0], &packet[4..8]), (4, &[34, 0, 7, 8][..]));
    let float = |o: usize| f32::from_le_bytes(packet[o..o + 4].try_into().unwrap());
    assert_eq!([28, 32, 36, 40].map(float), [120., 100., 90., 105.]);
    assert!(l.punch([164., 100.], avatar, [0, 0], 0).is_none());
    let (l, _) = list(&[event(2, 1, 7, at, at, [0; 2], 0.)]);
    assert!(l.punch(at, avatar, [0, 0], 0).is_none());
    assert!(l.punch(at, avatar, [6086, 3714], 0).is_some());
    let (l, _) = list(&[event(2, BOSS_GHOST, 7, at, at, [0; 2], 0.)]);
    assert!(l.punch(at, avatar, [6086, 3714], 0).is_none());
    // The turkey sucker reaches everything between the avatar and the point.
    let (l, _) = list(&[event(2, TURKEY, 7, at, at, [0; 2], 0.)]);
    let packet = l.punch([400., 100.], avatar, [0, 0], 177).unwrap();
    assert_eq!(f32::from_le_bytes(packet[28..32].try_into().unwrap()), 100.);
}

#[test]
fn a_hit_pinata_drops_confetti_and_a_dead_one_bursts() {
    let at = [100., 100.];
    let (mut l, mut p) = list(&[event(2, PINATA, 7, at, at, [0; 2], 0.)]);
    l.receive(event(9, 0, 7, at, at, [0; 2], 0.), &mut p, |_| false);
    assert_eq!(count(&p, 0x18), 4);
    l.receive(event(7, 0, 7, at, at, [0; 2], 0.), &mut p, |_| false);
    assert_eq!((count(&p, 0x60), l.0.len()), (8, 0));
    assert_eq!(p.sounds, [("audio/bigboom.wav", at)]);
}

#[test]
fn xml_npcs_take_the_file_the_server_numbered() {
    let names = b"Chest|HiddenObject|Portal";
    assert_eq!([1, 2, 3].map(|id| file_name(id, names, 0)), ["Chest", "HiddenObject", "Portal"]);
    // 0 is no type, and before protocol 214 only the server's list counts.
    assert_eq!([0, 4].map(|id| file_name(id, names, 213)), ["", ""]);
    assert_eq!(file_name(1, b"", 213), "");
    let at = [100., 100.];
    // Only the low byte of the first integer is the number.
    let (mut l, mut p) = list(&[
        event(2, XML, 1, at, at, [0x102, 98], 0.),
        event(2, XML, 2, at, at, [1, 98], 0.),
        event(2, XML, 3, at, at, [2, -1], 0.),
        event(2, PINATA, 4, at, at, [2, 98], 0.),
    ]);
    assert_eq!(l.items().count(), 0);
    assert!(l.name(names, 0));
    assert_eq!(l.items().collect::<Vec<_>>(), [98]);
    // A named NPC keeps its file; adding it again looks the number up again.
    assert!(!l.name(b"Portal|Portal", 0));
    assert_eq!(l.get(1).unwrap().file.as_deref(), Some("HiddenObject"));
    l.receive(event(2, XML, 1, at, at, [3, 98], 0.), &mut p, |_| false);
    assert!(!l.name(names, 0));
    assert_eq!(l.get(1).unwrap().file.as_deref(), Some("Portal"));
    // It stays where the packet put it and is hit from half a block away.
    assert!(l.tick(0.5, None, &mut p).is_empty());
    assert_eq!((l.get(1).unwrap().pos, l.get(1).unwrap().timer), (at, 0.5));
    l.0.retain(|n| n.kind == XML);
    assert!(l.punch([115., 100.], [at, at], [0, 0], 0).is_some());
    assert!(l.punch([117., 100.], [at, at], [0, 0], 0).is_none());
}
