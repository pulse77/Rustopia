use super::*;

fn cells(worm: &Worm) -> Vec<[i32; 2]> {
    parts(worm, [100., 84.], Duration::ZERO).1.iter().map(|p| p.cell).collect()
}

#[test]
fn a_worm_has_three_segments_a_head_and_a_trim_each_with_lines() {
    let worm = Worm { speed: 0., ..Worm::pet() };
    let (scale, parts) = parts(&worm, [100., 84.], Duration::ZERO);
    assert_eq!((scale, parts.len()), (0.5, 9));
    assert_eq!(cells(&worm), [[0, 0], [0, 1], [1, 0], [1, 1], [0, 0], [0, 1], [2, 0], [2, 1], [5, 3]]);
    assert_eq!(parts.iter().filter(|p| p.line).count(), 5);
    // The segments stand on the ground, the last one nearest to the head, five apart at full size.
    assert_eq!([0, 2, 4].map(|i| parts[i].at), [[94.5, 100.], [97., 100.], [99.5, 100.]]);
    let left = super::parts(&Worm { left: true, ..worm }, [100., 84.], Duration::ZERO).1;
    assert_eq!(left[0].at, [105.5, 100.]);
}

#[test]
fn the_face_tells_what_ails_it() {
    let still = Worm { speed: 0., ..Worm::pet() };
    let face = |worm: Worm| cells(&worm)[6];
    assert_eq!(face(Worm { sick: true, ..still }), [6, 0]);
    assert_eq!(face(Worm { dead: true, sick: true, ..still }), [2, 2]);
    assert_eq!(face(Worm { pose: Pose::Rise, ..still }), [3, 0]);
    assert_eq!(face(Worm { food: 0, ..still }), [7, 0]);
}
