use super::*;

fn at(ms: u64) -> Figure {
    Figure {
        center: 100.,
        bottom: 200.,
        tint: [255; 4],
        shadow: false,
        ms,
    }
}
fn draw(step: fn(Figure, &mut Vec<Sprite<'static>>), fig: Figure) -> Vec<Sprite<'static>> {
    let mut out = Vec::new();
    step(fig, &mut out);
    out
}
fn count(all: &[Sprite], sheet: &str) -> usize {
    all.iter().filter(|s| s.asset == sheet).count()
}

#[test]
fn galaxies_are_behind_and_every_star_is_drawn_once() {
    for ms in [100, 2500, 7777, 19_100] {
        let (back, front) = (draw(behind, at(ms)), draw(in_front, at(ms)));
        assert_eq!((count(&back, GALAXIES), count(&back, MIST)), (5, 4), "{ms}");
        assert_eq!(
            (count(&front, GALAXIES), count(&front, MIST)),
            (0, 4),
            "{ms}"
        );
        assert_eq!(count(&back, STARS) + count(&front, STARS), 20, "{ms}");
        assert!(count(&back, STARS) > 0 && count(&front, STARS) > 0, "{ms}");
    }
    assert!(
        draw(
            behind,
            Figure {
                shadow: true,
                ..at(100)
            }
        )
        .is_empty()
    );
}

#[test]
fn stars_do_not_share_one_spot() {
    let mut spots: Vec<_> = draw(in_front, at(400))
        .iter()
        .filter(|s| s.asset == STARS)
        .map(|s| s.anchor.map(|v| v.round() as i32))
        .collect();
    let all = spots.len();
    spots.sort_unstable();
    spots.dedup();
    assert!(spots.len() * 4 >= all * 3);
}

/// The range that the 5.63 class drew when it was run: width, height and angle of the front mist.
#[test]
fn front_mist_has_the_sizes_measured_in_5_63() {
    let mist: Vec<_> = (0..PERIOD)
        .step_by(25)
        .flat_map(|ms| draw(in_front, at(ms)))
        .filter(|s| s.asset == MIST && s.angle > 200.)
        .collect();
    let range = |of: fn(&Sprite) -> f32| {
        mist.iter()
            .map(of)
            .fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v), b.max(v)))
    };
    for ((low, high), [a, b]) in [
        (range(|s| s.scale[0]), [0.361, 0.722]),
        (range(|s| s.scale[1]), [0.478, 0.956]),
        (range(|s| s.angle), [255., 315.]),
    ] {
        assert!(
            (low - a).abs() < b * 0.02 && (high - b).abs() < b * 0.02,
            "{low} {high}"
        );
    }
    assert!(mist.iter().all(|s| s.anchor == [100., 186.]));
}
