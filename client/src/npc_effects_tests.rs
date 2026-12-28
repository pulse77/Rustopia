use super::*;

/// Runs the pose standing still and returns the sounds and particle types it made.
fn run(pose: &mut PlayerAnimation, seconds: f32) -> (Vec<&'static str>, Vec<i32>) {
    let (mut sounds, mut particles) = (Vec::new(), Vec::new());
    for _ in 0..(seconds * 60.).round() as usize {
        pose.clock += 17;
        pose.update(true, 0., 0., 1. / 60.);
        for effect in std::mem::take(&mut pose.effects) {
            match effect {
                EmoteEffect::Sound(name) => sounds.push(name),
                EmoteEffect::Particle { kind, .. } => particles.push(kind),
                EmoteEffect::Splash(_) => {}
            }
        }
    }
    (sounds, particles)
}

#[test]
fn burps_count_down_and_pow_stones_kill_meanwhile() {
    let mut pose = PlayerAnimation::default();
    assert!(!receive(&mut pose, 1, 0), "stones alone do nothing");
    assert!(!receive(&mut pose, 0, 3));
    assert_eq!(pose.effects, [EmoteEffect::Sound("audio/belch1.wav")]);
    assert!(receive(&mut pose, 1, 0) && pose.face_shakes());
    // One belch at the start and one for each step but the last.
    let (sounds, _) = run(&mut pose, 1.);
    assert_eq!(sounds.len(), 3);
    assert!(sounds.iter().all(|s| s.starts_with("audio/belch")));
    assert_eq!(pose.emote(), None);
    assert!(!receive(&mut pose, 1, 0) && !pose.face_shakes());
}

#[test]
fn a_long_burp_lifts_both_arms_and_walking_ends_it() {
    let mut pose = PlayerAnimation::default();
    receive(&mut pose, 9, 100);
    run(&mut pose, 2.);
    assert!((pose.angles[1] - 60.).abs() < 0.1 && (pose.angles[0] - 300.).abs() < 0.1, "{:?}", pose.angles);
    run(&mut pose, 2.5);
    assert!((pose.angles[1] - 120.).abs() <= 5. && (pose.angles[0] - 240.).abs() <= 5.);
    pose.update(true, 60., 0., 1. / 60.);
    assert_eq!(pose.emote(), None);
}

#[test]
fn popcorn_is_thrown_for_five_seconds() {
    let mut pose = PlayerAnimation::default();
    receive(&mut pose, 2, 0);
    assert_eq!(pose.popcorn_bag(), None);
    let (sounds, thrown) = run(&mut pose, 3.);
    assert_eq!((pose.sub, pose.popcorn_bag()), (1, Some(1.)));
    assert!(sounds.len() > 5 && sounds.iter().all(|s| s.starts_with("audio/clatter")));
    assert_eq!(thrown, vec![POPCORN; sounds.len() * 2]);
    run(&mut pose, 3.);
    assert_eq!((pose.emote(), pose.popcorn_bag()), (None, None));
}

#[test]
fn being_sick_sprays_ahead_with_or_without_the_face() {
    let mut pose = PlayerAnimation::default();
    receive(&mut pose, 3, 10);
    assert_eq!(pose.sick_face(), Some(11));
    pose.update(true, 0., 0., 1. / 60.);
    let Some(EmoteEffect::Particle { kind: PUKE, point, angle, .. }) = pose.effects.pop() else { panic!() };
    assert!(point[0] == 8. && !(10. ..350.).contains(&angle));
    let sprayed = run(&mut pose, 1.5).1.len();
    assert!((58..=60).contains(&sprayed), "a tenth of the amount in seconds: {sprayed}");
    assert_eq!(pose.sick_face(), None);

    receive(&mut pose, 4, 2);
    assert_eq!((pose.mood.kind, pose.mood.left, pose.sick_face()), (21, 2., None));
    let (sounds, sprayed) = run(&mut pose, 3.);
    assert_eq!(sounds, ["audio/barf.wav"]);
    assert!((118..=121).contains(&sprayed.len()));
    assert_eq!(pose.mood.kind, 0);
}

#[test]
fn turkeys_and_tricksters_leave_feathers_and_smoke() {
    use crate::npcs::{Fields, Npc, PINATA};
    let fields = |kind, id| Fields { kind, id, pos: [100., 60.], dest: [0.; 2], a: 0, b: 0, speed: 0. };
    let happens = |event, id| Event { event, npc: fields(0, id) };
    let mut npcs = NpcList::default();
    npcs.0 = [(TURKEY, 1), (MINION, 2), (TRICKSTER, 3), (PINATA, 4)]
        .map(|(kind, id)| Npc { kind, id, ..Npc::default() })
        .to_vec();
    let kinds = |event: u8, id: u8, local: Option<&Player>| -> Vec<u32> {
        emitters(&happens(event, id), &npcs, local).iter().map(|e| e.kind).collect()
    };
    for id in [1, 2] {
        assert_eq!(kinds(7, id, None), [0x80]);
        assert_eq!(kinds(9, id, None), [0x80]);
    }
    assert_eq!(kinds(7, 3, None), [0xb2, 0xdf]);
    assert!(kinds(7, 4, None).is_empty() && kinds(9, 3, None).is_empty() && kinds(7, 77, None).is_empty());
    assert_eq!(emitters(&happens(7, 1), &npcs, None), [Emit { angle: 5., ..Emit::new(0x80, [100., 60.]) }]);

    // The sucker swallows a turkey that is close, and hides its steps.
    let mut player = crate::avatar::tests::scene().2;
    player.clothing = [0; 9];
    (player.clothing[5], player.position) = (TURKEY_SUCKER, [80., 50.]);
    assert_eq!(kinds(7, 1, Some(&player)), [0x80, 0x222, 0x223]);
    player.position = [20., 50.];
    assert_eq!(kinds(7, 1, Some(&player)), [0x80]);
    player.extra.punch_type = SUCKER_PUNCH;
    assert!(kinds(9, 1, Some(&player)).is_empty());
}
