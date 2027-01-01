use super::*;

fn layer(asset: &'static str, cell: [u32; 2], tint: [u8; 4]) -> Layer<'static> {
    Layer { cell, ..Layer::base(asset, [32; 2], [96., 204.], 2, tint) }
}

#[test]
fn a_shadow_leaves_lights_out_and_keeps_some_pictures_in_place_or_in_colour() {
    let dark = [0, 0, 0, 128];
    let mut all = vec![
        // Master Magic's flash at the feet, and the hat beside it.
        layer("game/particles_large6.rttex", [15, 4], dark),
        layer("game/player_hat.rttex", [15, 4], dark),
        // Prismatic Aura.
        layer("game/d_aura.rttex", [2, 1], dark),
        // The light of the Petals of Purity at half strength.
        layer("game/particles11.rttex", [16, 1], [0, 0, 0, 64]),
    ];
    settle(&mut all, 128);
    let seen: Vec<_> = all.iter().map(|l| (l.asset, l.anchor, l.tint)).collect();
    assert_eq!(
        seen,
        [
            ("game/player_hat.rttex", [96., 204.], dark),
            ("game/d_aura.rttex", [100., 200.], dark),
            ("game/particles11.rttex", [100., 200.], [255, 255, 255, 128]),
        ]
    );
}
