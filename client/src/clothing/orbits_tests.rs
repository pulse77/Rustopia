use super::*;

fn still() -> Motion {
    Motion { on_ground: true, ..Motion::default() }
}
fn fig(ms: u64) -> Figure {
    Figure { center: 0., bottom: 0., tint: [255; 4], shadow: false, ms }
}
fn orbs(id: u16, ms: u64) -> [Vec<Sprite<'static>>; 2] {
    [true, false].map(|behind| {
        let mut out = Vec::new();
        draw(id, behind, still(), fig(ms), &mut out);
        out.retain(|s| s.asset != AURA_GLOW);
        out
    })
}

/// Draws of the 5.63 classes at a clock of 20 s and later.
#[test]
fn places_match_the_recording() {
    for (id, ms, at, size, behind) in [
        (9712, 20_600, [9., -25.], 0.967, false),
        (9712, 21_200, [17., -27.], 0.625, true),
        (9712, 22_250, [-19., -11.], 0.783, false),
        (11724, 20_000, [-17.32, -16.], 0.8, false),
        (11724, 24_050, [-1.05, -16.94], 0.5, true),
    ] {
        let found = orbs(id, ms)[usize::from(!behind)].iter().any(|s| {
            (s.anchor[0] - at[0]).abs() < 1.01 && (s.anchor[1] - at[1]).abs() < 1.01 && (s.scale[0] - size).abs() < 0.01
        });
        assert!(found, "{id} at {ms}: {:?}", orbs(id, ms));
    }
}

#[test]
fn every_orb_is_drawn_once_and_goes_around() {
    for (id, count) in [(9712, 2), (10496, 1), (10886, 3), (11714, 2), (11724, 1), (13632, 4)] {
        let mut sides = [0; 2];
        for ms in (0..12_000).step_by(100) {
            let both = orbs(id, ms);
            assert_eq!(both[0].len() + both[1].len(), count, "{id} at {ms}");
            (0..2).for_each(|i| sides[i] += both[i].len());
        }
        assert!(sides[0] > 0 && sides[1] > 0, "{id}");
        assert!(sheets(id).count() > 0);
    }
}

#[test]
fn the_book_changes_side_and_nothing_has_a_shadow() {
    let mut out = Vec::new();
    draw(13632, false, Motion { left: true, ..still() }, fig(0), &mut out);
    assert_eq!(out.last().unwrap().anchor, [-16., -10.]);
    out.clear();
    draw(9712, true, still(), Figure { shadow: true, ..fig(0) }, &mut out);
    assert!(out.is_empty());
    draw(9712, true, still(), fig(0), &mut out);
    assert_eq!(out.iter().filter(|s| s.asset == AURA_GLOW).count(), 3);
}
