use super::*;

const IDS: [u16; 21] =
    [49, 50, 53, 54, 55, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73];
const VIEW: View = View { size: [1280., 720.], origin: [800., 400.], zoom: 1., detail: 1. };

fn scene(id: u16) -> Scene {
    Scene::build(id, &VIEW, 3200., &|_| Some([1024., 512.]), 7).unwrap()
}
fn layer<'a>(scene: &'a Scene, name: &str) -> &'a Layer {
    scene.layers.iter().find(|l| l.texture.contains(name)).unwrap()
}

#[test]
fn every_layered_weather_runs_and_needs_all_of_its_art() {
    for id in IDS {
        let mut s = scene(id);
        assert!(s.layers.is_sorted_by_key(|l| std::cmp::Reverse(l.depth)), "{id}");
        for name in s.layers.iter().chain(&s.front).map(|l| l.texture) {
            assert!(textures(id).contains(&name), "{id} {name}");
        }
        for name in textures(id) {
            let used = s.layers.iter().chain(&s.front).any(|l| l.texture == *name);
            assert!(used || *name == GEMS, "{id} {name}");
            let without = |n: &str| (n != *name).then_some([64.; 2]);
            assert!(Scene::build(id, &VIEW, 3200., &without, 1).is_none(), "{id} {name}");
        }
        for frame in 0..4000 {
            let drift = if frame % 200 < 100 { 0.08 } else { -0.08 };
            s.step(0.02, [drift, 0.], &VIEW);
        }
        for l in s.layers.iter().chain(&s.front) {
            assert!(l.at.iter().chain(&l.scale).chain([&l.angle]).all(|v| v.is_finite()), "{id} {l:?}");
        }
        let mut c = Canvas::new(1280, 720);
        s.draw(&mut c, &VIEW, false, &|_| None);
        assert_eq!(c.pixels[..3], s.fill[..3]);
    }
    assert!(Scene::build(48, &VIEW, 3200., &|_| Some([8.; 2]), 1).is_none());
}

/// Every layer moves by the camera's way times the frame's seconds times its own rate.
#[test]
fn a_layer_follows_by_its_rate_and_starts_again_at_the_other_edge() {
    let mut s = scene(59);
    let city = |s: &Scene| layer(s, "houses1").at;
    assert_eq!(city(&s), [0., (720. - 720. * (720. / 1080.)) * 0.5]);
    s.step(0.02, [-4. * 0.02, 0.], &VIEW);
    assert!((city(&s)[0] - -4. * 0.02 * 10. * 1.25).abs() < 1e-4);
    for _ in 0..1279 {
        s.step(0.02, [-4. * 0.02, 0.], &VIEW);
    }
    assert_eq!(city(&s)[0], -1280.);
    s.step(0.02, [-4. * 0.02, 0.], &VIEW);
    assert_eq!(city(&s)[0], 1280.);
}

#[test]
fn the_edges_of_the_world_stand_at_its_sides() {
    let s = scene(68);
    let (left, right) = (layer(&s, "layer2a"), layer(&s, "layer2b"));
    assert_eq!((left.at, left.anchor), ([-2., 25.], DOWN_LEFT));
    assert_eq!((right.at, right.anchor), ([3202., 25.], DOWN_RIGHT));
    assert!(left.mode == Mode::World && left.parallax == [0.; 2]);
}

#[test]
fn birds_leave_together_shrink_and_come_back_in_another_number() {
    let mut s = scene(69);
    let shown = |s: &Scene| s.layers.iter().filter(|l| matches!(l.life, Life::Bird(_)) && l.tint[3] > 0).count();
    let mut seen = 0;
    for frame in 0..1100 {
        s.step(0.02, [0.; 2], &VIEW);
        // Ten seconds until the first flock is chosen, and ten more until it leaves.
        assert!(frame > 990 || shown(&s) == 0, "{frame}");
        seen = seen.max(shown(&s));
    }
    assert!((6..=12).contains(&seen) && s.flock.count == seen, "{seen}");
    for _ in 0..400 {
        s.step(0.02, [0.; 2], &VIEW);
    }
    assert_eq!(shown(&s), 0);
}

#[test]
fn lights_follow_the_ring_below_its_middle() {
    let mut s = scene(70);
    let comet = |s: &Scene| {
        let l = s.layers.iter().find(|l| l.life == Life::Comet { wait: 0. }).unwrap();
        // What is drawn is turned about the pivot.
        let [dx, dy] = turned([-l.pivot[0], -l.pivot[1]], l.angle);
        ([l.at[0] + l.pivot[0] + dx, l.at[1] + l.pivot[1] + dy], l.tint[3])
    };
    let [x, y] = s.layers.iter().find(|l| l.texture == HALO).unwrap().at;
    let k = 1.25;
    s.step(0.001, [0.; 2], &VIEW);
    let (at, alpha) = comet(&s);
    assert!((at[0] - (x - 256. * k)).abs() < 1. && (at[1] - (y + 24. * k)).abs() < 1. && alpha == 0, "{at:?}");
    for _ in 0..1500 {
        s.step(0.02, [0.; 2], &VIEW);
    }
    let (at, alpha) = comet(&s);
    assert!((at[0] - x).abs() < 20. && at[1] > y + 60. * k && alpha == 255, "{at:?}");
    for _ in 0..1499 {
        s.step(0.02, [0.; 2], &VIEW);
    }
    let (at, _) = comet(&s);
    assert!((at[0] - (x + 256. * k)).abs() < 2. && (at[1] - (y + 39. * k)).abs() < 2., "{at:?}");
}

#[test]
fn gems_stay_around_the_view() {
    let mut s = scene(71);
    assert_eq!(s.gems.len(), 100);
    for _ in 0..5000 {
        s.step(0.02, [0.; 2], &VIEW);
    }
    for g in &s.gems {
        assert!((26..30).contains(&g.column));
        assert!(g.at[0] > 700. && g.at[0] < 2200. && g.at[1] > 300. && g.at[1] < 1210., "{g:?}");
    }
}

/// Turning upside down keeps a picture in its place.
#[test]
fn mirrored_pictures_stay_in_their_place() {
    let px = |v: u8| [v, 0, 0, 255];
    // Rows are stored from the bottom: 3 4 below 1 2.
    let t = TextureData {
        key: Default::default(),
        width: 2,
        height: 2,
        original_width: 2,
        original_height: 2,
        rgba: [px(3), px(4), px(1), px(2)].concat(),
    };
    for (flip, want) in [([false, false], [1, 2, 3, 4]), ([true, false], [2, 1, 4, 3]), ([false, true], [3, 4, 1, 2]), ([true, true], [4, 3, 2, 1])] {
        let mut c = Canvas::new(4, 4);
        let all = Rect { x: 0., y: 0., w: 2., h: 2. };
        blit(&mut c, &t, all, Rect { x: 1., y: 1., w: 2., h: 2. }, [255; 4], flip, 0., [0.; 2]);
        let at = |x: usize, y: usize| c.pixels[(y * 4 + x) * 4];
        assert_eq!([at(1, 1), at(2, 1), at(1, 2), at(2, 2)], want, "{flip:?}");
    }
}
