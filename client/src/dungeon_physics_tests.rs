use super::*;

fn ready() -> (World, ItemDatabase) {
    let (world, items, _) = crate::avatar::tests::scene();
    (world, items)
}
fn scene<'a>(world: &'a World, items: &'a ItemDatabase) -> Scene<'a> {
    Scene {
        world,
        items,
        user_id: None,
        size: [20., 30.],
        pace: [250., 1000.],
        clothes: [0; 9],
        ghost: false,
        slow_fall: false,
    }
}
/// The body on the floor of the test world after some steps, and what it touched.
fn run(scene: &Scene, keys: Keys, walls: &[[f32; 4]], steps: usize) -> (Body, Vec<Touch>) {
    let (mut body, mut touched) = (Body::new([42., 113.], false), Vec::new());
    for _ in 0..steps {
        body.step(keys, scene, walls, &mut touched);
    }
    (body, touched)
}
const RIGHT: Keys = Keys { left: false, right: true, jump: false, down: false };

#[test]
fn keys_have_the_bits_of_the_input_message() {
    // 140535be0.
    assert_eq!(RIGHT.bits(), 2);
    assert_eq!(Keys { left: true, jump: true, ..Keys::default() }.bits(), 5);
    assert_eq!(Keys { down: true, ..Keys::default() }.bits(), 8);
}

#[test]
fn a_standing_avatar_stays_on_the_floor() {
    let (world, items) = ready();
    let (body, touched) = run(&scene(&world, &items), Keys::default(), &[], 10);
    assert_eq!(body.at, [42., 113.]);
    assert!(body.grounded && touched.is_empty());
}

#[test]
fn walking_keeps_to_the_speed_limit_and_the_world() {
    let (world, items) = ready();
    let (body, _) = run(&scene(&world, &items), RIGHT, &[], 60);
    assert!(body.at[0] > 100. && body.at[0] <= 246., "{:?}", body.at);
    assert_eq!(body.at[1], 113.);
    assert!(body.velocity[0] <= 250. && !body.left);
}

#[test]
fn a_solid_npc_blocks_the_way() {
    let (world, items) = ready();
    let (body, _) = run(&scene(&world, &items), RIGHT, &[[60., 90., 30., 40.]], 60);
    assert_eq!(body.at[0], 50.);
}

#[test]
fn a_held_jump_starts_once() {
    let (world, items) = ready();
    let (body, touched) = run(&scene(&world, &items), Keys { jump: true, ..Keys::default() }, &[], 4);
    assert_eq!(touched, [Touch::Jump]);
    assert!(body.at[1] < 110. && !body.grounded, "{body:?}");
}

#[test]
fn fire_throws_the_avatar_up() {
    let (mut world, items) = ready();
    world.tiles[33].flags = crate::tile_visuals::FIRE;
    let (body, touched) = run(&scene(&world, &items), Keys::default(), &[], 3);
    assert_eq!(touched, [Touch::Hurt]);
    assert!(body.velocity[1] < 0. && body.at[1] < 113., "{body:?}");
}

#[test]
fn a_checkpoint_counts_once() {
    let (mut world, mut items) = ready();
    let mut record = items.records[0].clone();
    (record.id, record.action) = (2, 27);
    items.records.push(record);
    world.tiles[25].foreground = 2;
    let (_, touched) = run(&scene(&world, &items), Keys::default(), &[], 5);
    assert_eq!(touched, [Touch::Checkpoint(25)]);
}

#[test]
fn a_deadly_tile_stops_the_input_for_a_while() {
    let (world, mut items) = ready();
    items.records[1].action = 6;
    let (mut body, touched) = run(&scene(&world, &items), Keys::default(), &[], 2);
    assert!(touched.is_empty());
    let resting = (0..200).take_while(|_| body.rest()).count();
    assert!((30..=31).contains(&resting), "{resting}");
}

#[test]
fn the_server_state_replaces_the_body() {
    let mut body = Body::new([0.; 2], false);
    body.restore(&PlayerState {
        at: [70, 80],
        velocity: [-5, 6],
        flags: 0x2_0030,
        jump: 255,
        jumps: 2,
        cooldown: 51,
        ..PlayerState::default()
    });
    assert_eq!((body.at, body.velocity), ([70., 80.], [-5., 6.]));
    assert!(body.left && body.grounded && body.on_ice);
    assert_eq!((body.up, body.jumps), (1., 2));
    assert!((body.cooldown - 0.2).abs() < 1e-6);
}
