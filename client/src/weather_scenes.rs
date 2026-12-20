//! Scene tables for `weather.rs`: what each weather ID draws, back to front.
//! IDs 0..46 follow the recovered `Background_*` classes. `modern` is arranged by
//! eye from shipped art because no readable renderer exists for those machines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Stars,
    /// RenderObject clouds standing in the given slot between the hills.
    Cloud(u8),
    Comet,
    SunsetWater,
    Flakes,
    Rain(u8),
    Warp,
    Bats,
    Fences,
    House,
    Rays,
    Twirl,
    Maw,
    Haze(bool),
    Stuff(bool),
    Wolves,
    Party,
    Digits(bool),
    Hearts,
    Balloons,
    Shamrocks(bool),
    Leaves,
    Ash,
    Smoke,
    Aurora,
    Plants,
    JungleFog,
    Ferns,
    Islands,
    Growch(bool),
    Mist(u8),
    Desert(u8),
    Blocks,
    Hole,
    Shards,
    Beams,
    Paws,
    Waves,
    RlmBats,
}
pub(super) enum Op {
    Fill(u32),
    /// Full-width sky: top and height as screen fractions.
    Sky(&'static str, f32, f32, u32),
    /// `Background_*` hill/cloud strips: `span` screens wide, offset in 1/512 widths.
    Strip { t: &'static str, span: f32, off: f32, par: f32, drift: f32, tint: u32, top: bool },
    /// RenderObject `SetupScrollingBackground`: one screen wide, baseline fraction, speed.
    Ground(&'static str, f32, f32, u32),
    /// Sprite at a screen fraction, scaled by width/1024.
    Pic { t: &'static str, at: [f32; 2], k: f32, align: [f32; 2], tint: u32, spin: f32 },
    /// World cloud depth band.
    Clouds(f32, f32, &'static str),
    Kind(Kind),
    /// Approximate modern layer: design width, top fraction, parallax, drift px/s.
    Art { t: &'static str, base: f32, y: f32, par: f32, drift: f32 },
    /// Surgery hills: one screen wide, left edge in design pixels, parallax, repeat
    /// in screens (0: drawn once).
    Slide(&'static str, f32, f32, f32),
    /// Digital-rain sky: twice the screen width, ten design pixels above it.
    Wide(&'static str),
    /// Every second tile of a two-sheet ridge; `bool` selects the odd sheet.
    Alternate(&'static str, f32, f32, f32, bool),
    /// Everything after this is drawn over the world.
    Front,
}
use Kind::*;

const W: u32 = 0xffff_ffff;
const CLOUD: &str = "game/cloud.rttex";
const RED: &str = "game/cloud_red.rttex";
const SUN: &str = "game/sun.rttex";
const MOON: &str = "game/moon.rttex";
const HILLS: [&str; 3] = ["game/hills3.rttex", "game/hills2.rttex", "game/hills1.rttex"];
const SNOW: [&str; 3] = ["game/snowy_hill.rttex", "game/hills2.rttex", "game/hills1.rttex"];
/// moon.rttex and sun.rttex are placed by `width / 161 / n`.
const DISC: f32 = 1024. / 161.;

fn hills(v: &mut Vec<Op>, names: [&'static str; 3], tint: u32, clouds: Option<&'static str>) {
    for (i, (t, off)) in names.into_iter().zip([-46., 60., 0.]).enumerate() {
        let d = i as f32 * 0.2;
        if let Some(c) = clouds {
            v.push(Op::Clouds(d, d + 0.2, c));
        }
        v.push(strip(t, off, d + 0.2, tint));
    }
    if let Some(c) = clouds {
        v.push(Op::Clouds(0.6, 2., c));
    }
}
fn strip(t: &'static str, off: f32, par: f32, tint: u32) -> Op {
    wide(t, 1., off, par, tint)
}
fn wide(t: &'static str, span: f32, off: f32, par: f32, tint: u32) -> Op {
    Op::Strip { t, span, off, par, drift: 0., tint, top: false }
}
/// City cloud cover: pinned 20 design pixels above the screen and always drifting.
fn cover(t: &'static str, par: f32, drift: f32, tint: u32) -> Op {
    Op::Strip { t, span: 1., off: -20., par, drift, tint, top: true }
}
fn pic(t: &'static str, x: f32, y: f32, k: f32, tint: u32) -> Op {
    Op::Pic { t, at: [x, y], k, align: [0., 0.], tint, spin: 0. }
}
fn mid(t: &'static str, x: f32, y: f32, k: f32, tint: u32) -> Op {
    Op::Pic { t, at: [x, y], k, align: [0.5, 0.5], tint, spin: 0. }
}
fn turning(t: &'static str, k: f32, spin: f32) -> Op {
    Op::Pic { t, at: [0.5, 0.3], k, align: [0.5, 0.5], tint: W, spin }
}
fn art(t: &'static str, par: f32) -> Op {
    art_at(t, 1920., 0., par, 0.)
}
fn art_at(t: &'static str, base: f32, y: f32, par: f32, drift: f32) -> Op {
    Op::Art { t, base, y, par, drift }
}
fn sky(t: &'static str) -> Op {
    Op::Sky(t, 0., 1., W)
}

pub(super) fn recipe(id: u16) -> Vec<Op> {
    let mut v = Vec::new();
    match id {
        1 => v.extend([
            sky("game/sunset.rttex"),
            mid(SUN, 0.5, 0.5, DISC / 3., 0x3c3c_ffe6),
            Op::Kind(SunsetWater),
            Op::Clouds(0., 2., RED),
        ]),
        2 | 7 | 16 | 17 => {
            let (fill, back, tint, ground) = match id {
                2 => (0x0122_c8ff, "game/night_back.rttex", W, 0xff),
                16 => (0x0c01_00ff, "game/night_back.rttex", 0x20ff_00ff, 0x0a28_00ff),
                17 => (0x6a01_00ff, "game/night_back.rttex", 0xffff_00ff, 0x2020_00ff),
                _ => (0x0037_c6ff, "game/mars_back.rttex", W, 0xff),
            };
            v.extend([
                Op::Fill(fill),
                Op::Sky(back, -1.5 / 38., 32. / 38., tint),
                Op::Kind(Stars),
            ]);
            match id {
                2 => v.push(pic(MOON, 0.1, 0.1, DISC / 6., W)),
                7 => v.extend([
                    pic(MOON, 0.1, 0.1, DISC / 10., 0xa0c8_ffff),
                    pic(MOON, 0.6, 0.3, DISC / 15., 0x8080_ffc8),
                ]),
                _ => v.push(Op::Kind(Comet)),
            }
            hills(&mut v, HILLS, ground, None);
        }
        3 => v.extend([
            Op::Fill(0xb921_17ff),
            Op::Sky("game/desert_sky.rttex", 0., 32. / 48., W),
            Op::Kind(Desert(0)),
            strip("game/desert_hills2.rttex", -36., 0.2, W),
            Op::Kind(Desert(1)),
            strip("game/desert_hills.rttex", 30., 0.4, W),
            Op::Kind(Desert(2)),
        ]),
        5 => v.extend([
            sky("game/city_sky.rttex"),
            Op::Kind(Rain(0)),
            strip("game/city_skyline.rttex", 0., 0.8, W),
            Op::Kind(Rain(1)),
            cover("game/city_clouds3.rttex", 0.2, 10., W),
            Op::Kind(Rain(2)),
            cover("game/city_clouds2.rttex", 0.4, 20., W),
            Op::Kind(Rain(3)),
            cover("game/city_clouds1.rttex", 0.6, 30., W),
        ]),
        6 => v.extend([
            Op::Fill(0x0c18_10ff),
            Op::Sky("game/sunset.rttex", 0., 32. / 28., W),
            Op::Pic { t: "game/moon2.rttex", at: [1., 0.15], k: 1.6, align: [1., 0.], tint: W, spin: 0. },
            Op::Kind(Fences),
        ]),
        8 => v.extend([
            Op::Fill(0x0c18_10ff),
            Op::Sky("game/evil_sky.rttex", 0., 32. / 28., W),
            pic("game/moon3.rttex", 0., 0.05, 1.6, W),
            cover("game/city_clouds3.rttex", 0.2, 10., 0xc8ff_b4ff),
            cover("game/city_clouds2.rttex", 0.4, 20., 0xc8ff_b4ff),
            Op::Kind(Bats),
            Op::Kind(House),
            Op::Kind(Fences),
            cover("game/city_clouds1.rttex", 0.6, 30., 0xc8ff_b4ff),
        ]),
        9 => v.extend([Op::Fill(0xff), Op::Kind(Twirl), Op::Front, Op::Kind(Maw)]),
        10 => v.push(Op::Fill(0x1414_00ff)),
        11 | 13 => {
            v.push(Op::Fill(0xefce_3dff));
            hills(&mut v, SNOW, W, None);
            v.push(Op::Front);
            if id == 13 {
                v.push(Op::Kind(Growch(true)));
            }
            v.push(Op::Kind(Flakes));
            v.push(Op::Strip { t: "game/snow_clouds1.rttex", span: 1., off: -0.5, par: 0.6, drift: 10., tint: W, top: true });
        }
        12 => {
            v.extend([
                sky("game/city_sky.rttex"),
                strip(SNOW[0], -46., 0.2, W),
                cover("game/city_clouds3.rttex", 0.2, 25., W),
                cover("game/city_clouds2.rttex", 0.4, 50., W),
                strip(SNOW[1], 60., 0.4, W),
                strip(SNOW[2], 0., 0.6, W),
            ]);
            v.extend([
                Op::Front,
                Op::Kind(Growch(false)),
                Op::Kind(Flakes),
                cover("game/city_clouds1.rttex", 0.6, 75., W),
            ]);
        }
        14 => v.extend([sky("game/under_back.rttex"), Op::Kind(Rays)]),
        15 => v.extend([sky("game/warp_back.rttex"), Op::Kind(Warp)]),
        18 => v.push(Op::Kind(Party)),
        19 | 29 => v.push(Op::Kind(Stuff(false))),
        20 => {
            v.push(Op::Fill(0x1a13_12ff));
            hills(&mut v, SNOW, 0x4632_28ff, None);
            v.extend([Op::Front, Op::Kind(Flakes), cover("game/city_clouds2.rttex", 0.6, 20., W)]);
        }
        22 => {
            v.extend([
                Op::Fill(0x0122_c8ff),
                sky("game/new_sky.rttex"),
                Op::Kind(Stars),
                Op::Pic { t: MOON, at: [0.5, -0.0646], k: DISC / 4., align: [0.5, 0.], tint: W, spin: 0. },
            ]);
            hills(&mut v, HILLS, 0xff, None);
            v.push(Op::Kind(Wolves));
        }
        24..=28 | 31 => v.extend([Op::Kind(Haze(false)), Op::Front, Op::Kind(Haze(true))]),
        30 => v.extend([
            Op::Fill(0x443c_0fff),
            Op::Sky("game/sky_pg.rttex", 0., 32. / 40., W),
            Op::Kind(Stars),
            pic(MOON, 0.1, 0.1, DISC / 6., W),
            strip("game/hills3_pg.rttex", -46., 0.2, W),
            strip("game/hills2_pg.rttex", 0., 0.4, W),
            strip("game/hills1_pg.rttex", 0., 0.8, W),
        ]),
        32 => v.extend([
            Op::Fill(0xf2d7_60ff),
            sky("game/jungle_sky.rttex"),
            Op::Kind(Plants),
            Op::Front,
            Op::Kind(JungleFog),
            Op::Kind(Ferns),
        ]),
        33 => v.extend([
            Op::Fill(0xffdf_80ff),
            mid(SUN, 0.75, 0.25, 1., W),
            Op::Kind(Cloud(1)),
            Op::Kind(Balloons),
        ]),
        34 => v.push(Op::Kind(Blocks)),
        35 => v.extend([
            Op::Fill(W),
            Op::Sky("game/autumnsunset.rttex", 0., 0.5, W),
            mid(SUN, 0.75, 0.25, 1., W),
            Op::Kind(Cloud(1)),
            Op::Ground("game/hills2.rttex", 0.9, 10., 0x266b_c5ff),
            Op::Kind(Cloud(2)),
            Op::Ground("game/hills3.rttex", 0.95, 30., 0x3ea2_c8ff),
            Op::Kind(Cloud(3)),
            Op::Ground("game/hills1.rttex", 1., 50., 0x104f_bfff),
            Op::Kind(Cloud(4)),
            Op::Front,
            Op::Kind(Leaves),
            strip("game/autumn_front.rttex", 4., 0., W),
        ]),
        36 => v.extend([
            Op::Fill(0xcc99_ccff),
            sky("game/a_heartbg.rttex"),
            mid(SUN, 0.75, 0.98, 1., W),
            Op::Kind(Cloud(1)),
            Op::Kind(Hearts),
        ]),
        37 => v.extend([
            Op::Sky("game/b_skybg.rttex", -0.4, 1., W),
            mid(SUN, 0.85, 0.15, 1., W),
            Op::Kind(Cloud(1)),
            Op::Ground("game/green_hills3.rttex", 0.75, 10., W),
            Op::Kind(Cloud(2)),
            Op::Ground("game/green_hills2.rttex", 1., 30., W),
            Op::Kind(Cloud(3)),
            Op::Kind(Shamrocks(false)),
            Op::Ground("game/green_hills1.rttex", 1.01, 50., W),
            Op::Kind(Cloud(4)),
            Op::Front,
            Op::Kind(Shamrocks(true)),
        ]),
        38 => v.extend([
            Op::Sky("game/icebg_skybg.rttex", 0., 1.15, W),
            Op::Kind(Aurora),
            Op::Sky("game/icebg_1.rttex", 0.45, 0.55, W),
            Op::Ground("game/icebg_2.rttex", 0.95, 30., W),
            Op::Ground("game/icebg_3.rttex", 1.1, 50., W),
        ]),
        39 => v.extend([
            sky("game/mtn_skybg.rttex"),
            Op::Ground("game/mtn_vulbg1.rttex", 0.9, 20., W),
            Op::Ground("game/mtn_vulbg2.rttex", 0.9, 30., W),
            Op::Ground("game/mtn_vulbg3.rttex", 1.15, 50., W),
            Op::Ground("game/mtn_vulbg4.rttex", 1.1, 70., W),
            Op::Kind(Smoke),
            Op::Front,
            Op::Strip { t: "game/mtn_clouds1.rttex", span: 1., off: 0., par: 0., drift: 0., tint: W, top: true },
            Op::Kind(Ash),
        ]),
        40 => v.extend([
            sky("game/float_skybg.rttex"),
            Op::Ground("game/float_clouds12.rttex", 1.12, 5., W),
            Op::Kind(Islands),
        ]),
        41 => v.extend([Op::Kind(Stuff(false)), Op::Front, Op::Kind(Stuff(true))]),
        42 | 82 => v.extend([
            if id == 42 { Op::Wide("game/drain_skybg.rttex") } else { sky("game/bg_black_digital_rain.rttex") },
            Op::Kind(Digits(false)),
            Op::Kind(Digits(true)),
        ]),
        43 => {
            v.extend([Op::Fill(0xdcdc_dcff), pic("game/sun_monochrome.rttex", 0.7, 0.1, DISC / 6., W)]);
            hills(
                &mut v,
                ["game/hills3_monochrome.rttex", "game/hills2_monochrome.rttex", "game/hills1_monochrome.rttex"],
                W,
                Some("game/cloud_monochrome.rttex"),
            );
        }
        44 => {
            v.extend([Op::Fill(0xf2d7_60ff), sky("game/mtn_sky.rttex")]);
            // Native scales: width / 1104, / 1032 and / 1180.
            for (i, (t, span, off)) in [
                ("game/mtn_3.rttex", 1., 38.),
                ("game/mtn_2.rttex", 0.5, 0.),
                ("game/mtn_1.rttex", 0.5, 0.),
            ]
            .into_iter()
            .enumerate()
            {
                let d = i as f32 * 0.2;
                v.push(Op::Clouds(d, d + 0.2, CLOUD));
                if i == 0 {
                    v.push(Op::Kind(Mist(0)));
                }
                v.push(wide(t, span, off, d + 0.2, W));
                if i > 0 {
                    v.push(Op::Kind(Mist(i as u8)));
                }
            }
            v.push(Op::Clouds(0.6, 2., CLOUD));
        }
        45 => v.extend([
            sky("game/su_skybg.rttex"),
            Op::Pic { t: "game/su_skyline2.rttex", at: [0.501, 0.], k: 0.7314, align: [0.5, 0.], tint: W, spin: 0. },
            Op::Clouds(0., 0.3, CLOUD),
            strip("game/su_skyline1.rttex", 0., 0.1, W),
            Op::Clouds(0.3, 0.6, CLOUD),
            Op::Slide("game/su_hill3.rttex", 276.5, 0.15, 0.),
            Op::Slide("game/su_hill2.rttex", -92.2, 0.25, 0.),
            Op::Slide("game/su_hill1.rttex", 0., 0.1, 0.6),
        ]),
        46 => {
            v.extend([Op::Fill(0xefae_00ff), pic(SUN, 0.7, 0.1, DISC / 6., W)]);
            hills(&mut v, ["game/b_hills3.rttex", "game/b_hills2.rttex", "game/b_hills1.rttex"], W, Some(CLOUD));
        }
        21 => {
            v.extend([Op::Fill(0xf282_24ff), pic(SUN, 0.7, 0.1, DISC / 6., W)]);
            hills(&mut v, HILLS, 0x28ff_00ff, Some(CLOUD));
        }
        _ => modern(id, &mut v),
    }
    v
}

fn modern(id: u16, v: &mut Vec<Op>) {
    match id {
        // 48 is a second Background_Warp (5.43 ForceBackground; Background_Warp::Update
        // 140919340 only drifts the stars for type 15).
        48 => v.extend([sky("game/warp_back.rttex"), Op::Kind(Warp)]),
        // 49..73: the 5.43 Background_* classes name these layers (Init of each class); the
        // placement below is arranged by eye like the other modern scenes, not recovered.
        // 5.43 only, unverified in 5.63.
        49 | 50 => {
            let n = if id == 49 {
                ["game/st_asec_backsky.rttex", "game/st_asec_back.rttex", "game/st_asec_mid2.rttex", "game/st_asec_mid1.rttex", "game/st_asec_front.rttex"]
            } else {
                ["game/st_dsec_backsky.rttex", "game/st_dsec_back.rttex", "game/st_dsec_mid2.rttex", "game/st_dsec_mid1.rttex", "game/st_dsec_front.rttex"]
            };
            v.extend([
                if id == 49 { sky("game/st_asec_bg.rttex") } else { sky("game/mtn_skybg.rttex") },
                art_at(n[0], 1024., 0.2, 0.02, 0.),
                art_at(n[1], 1024., 0.35, 0.05, 0.),
                art_at(n[2], 1024., 0.45, 0.15, 0.),
                art_at(n[3], 1024., 0.55, 0.3, 0.),
                Op::Front,
                art_at(n[4], 1024., 0.8, 0.5, 0.),
            ]);
        }
        // 52 (Background_Dungeon: dun_forst_bg, dun_trees_*, dun_leaves_ftop, dun_roots_fbot,
        // dun_spark*_additive) is left out: its art is not in the installed game folder.
        53 => v.extend([
            sky("game/ld_ctybg.rttex"),
            art_at("game/ld_ctyrer.rttex", 1024., 0.2, 0.05, 0.),
            art_at("game/ld_ctymid2.rttex", 1024., 0.3, 0.1, 0.),
            art_at("game/ld_ctymid.rttex", 1024., 0.4, 0.2, 0.),
            art_at("game/ld_ctyfro.rttex", 1024., 0.6, 0.4, 0.),
        ]),
        54 => v.extend([
            sky("game/bg_bdfc_gradient_sky.rttex"),
            mid("game/bg_bdfc_sun.rttex", 0.5, 0.45, 0.8, W),
            art_at("game/bg_bdfc_mountain3.rttex", 1024., 0.35, 0.05, 0.),
            art_at("game/bg_bdfc_mountain1.rttex", 1024., 0.45, 0.15, 0.),
            art_at("game/bg_bdfc_grid.rttex", 1024., 0.7, 0.3, 0.),
        ]),
        55 => v.extend([
            sky("game/bg_pp_sky.rttex"),
            art_at("game/bg_pp_cloudsmoonstars.rttex", 1365., 0., 0.05, 0.),
            art_at("game/bg_pp_mountains2.rttex", 1365., 0.3, 0.15, 0.),
            art_at("game/bg_pp_cityfront1.rttex", 1365., 0.25, 0.4, 0.),
        ]),
        58 => v.extend([
            sky("game/bg_vd_radsky.rttex"),
            art_at("game/bg_vd_radrow3.rttex", 1365., 0.3, 0.05, 0.),
            art_at("game/bg_vd_radrow2.rttex", 1365., 0.4, 0.15, 0.),
            Op::Alternate("game/bg_vd_radrow1a.rttex", 1365., 0.55, 0.3, false),
            Op::Alternate("game/bg_vd_radrow1b.rttex", 1365., 0.55, 0.3, true),
        ]),
        63 => v.extend([
            sky("game/bg_a1c5_sky.rttex"),
            art_at("game/bg_a1c5_layer4.rttex", 1365., 0., 0.03, 0.),
            art_at("game/bg_a1c5_layer3.rttex", 1365., 0.3, 0.1, 0.),
            Op::Alternate("game/bg_a1c5_layer2_1.rttex", 1365., 0.25, 0.25, false),
            Op::Alternate("game/bg_a1c5_layer2_2.rttex", 1365., 0.25, 0.25, true),
            art_at("game/bg_a1c5_layer1.rttex", 1365., 0.6, 0.5, 0.),
        ]),
        67 => v.extend([
            sky("game/bg_rm_sky.rttex"),
            art_at("game/bg_rm_layer4.rttex", 1365., 0., 0.03, 0.),
            art_at("game/bg_rm_layer3.rttex", 1365., 0.3, 0.1, 0.),
            art_at("game/bg_rm_layer2.rttex", 1365., 0.4, 0.25, 0.),
            art_at("game/bg_rm_layer1.rttex", 1365., 0.6, 0.5, 0.),
        ]),
        68 => v.extend([
            sky("game/bg_vd_stpk_layer7.rttex"),
            art_at("game/bg_vd_stpk_layer6.rttex", 1365., 0., 0.03, 0.),
            art_at("game/bg_vd_stpk_layer5.rttex", 1365., 0.2, 0.06, 0.),
            Op::Alternate("game/bg_vd_stpk_layer4a.rttex", 1365., 0.3, 0.1, false),
            Op::Alternate("game/bg_vd_stpk_layer4b.rttex", 1365., 0.3, 0.1, true),
            art_at("game/bg_vd_stpk_layer3.rttex", 1365., 0.4, 0.2, 0.),
            Op::Alternate("game/bg_vd_stpk_layer2a.rttex", 1365., 0.5, 0.3, false),
            Op::Alternate("game/bg_vd_stpk_layer2b.rttex", 1365., 0.5, 0.3, true),
            art_at("game/bg_vd_stpk_layer1.rttex", 1365., 0.7, 0.5, 0.),
        ]),
        73 => v.extend([
            sky("game/bg_im_sky.rttex"),
            art_at("game/bg_im_cloud01.rttex", 1365., 0.05, 0.02, 4.),
            art_at("game/bg_im_cloud02.rttex", 1365., 0.15, 0.04, 8.),
            art_at("game/bg_im_hill.rttex", 1365., 0.35, 0.08, 0.),
            art_at("game/bg_im_smalltemple.rttex", 1365., 0.4, 0.15, 0.),
            art_at("game/bg_im_foreground3.rttex", 1365., 0.55, 0.3, 0.),
            art_at("game/bg_im_foreground2.rttex", 1365., 0.65, 0.45, 0.),
            Op::Front,
            art_at("game/bg_im_fog.rttex", 1365., 0.6, 0.5, 0.),
            Op::Pic { t: "game/bg_im_cornerleft.rttex", at: [0., 1.], k: 0.5, align: [0., 1.], tint: W, spin: 0. },
            Op::Pic { t: "game/bg_im_cornerright.rttex", at: [1., 1.], k: 0.5, align: [1., 1.], tint: W, spin: 0. },
        ]),
        47 => {
            v.extend([
                Op::Fill(0x6a01_00ff),
                Op::Sky("game/night_back.rttex", 0., 1., W),
                Op::Kind(Stars),
                Op::Kind(Comet),
            ]);
            hills(v, HILLS, 0x2020_00ff, None);
        }
        51 => v.extend([
            Op::Fill(0xf0d5_60ff),
            pic(SUN, 0.7, 0.1, DISC / 6., W),
            Op::Clouds(0., 0.5, CLOUD),
            art_at("game/hills3_growtopia.rttex", 1397., 0.16, 0.1, 0.),
            art_at("game/hills2_growtopia.rttex", 1397., 0.3, 0.2, 0.),
            Op::Clouds(0.5, 2., CLOUD),
            art_at("game/hills1_growtopia.rttex", 1397., 0.68, 0.4, 0.),
        ]),
        59 => v.extend([
            sky("game/bg_pp_sky.rttex"),
            art_at("game/bg_pp_cloudsmoonstars.rttex", 1365., 0., 0.05, 0.),
            art_at("game/bg_pp_mountains2.rttex", 1365., 0.3, 0.15, 0.),
            art_at("game/bg_pp_cityfront1.rttex", 1365., 0.25, 0.4, 0.),
        ]),
        60 => v.extend([
            sky("game/bg_nb_sky.rttex"),
            art_at("game/bg_nb_layer3.rttex", 1600., 0., 0.03, 0.),
            art_at("game/bg_nb_layer2.rttex", 1365., 0.05, 0.08, 4.),
            art_at("game/bg_nb_layer1.rttex", 1600., 0., 0.15, 8.),
        ]),
        61 => v.extend([
            sky("game/bg_stp_sky.rttex"),
            art_at("game/bg_stp_layer4.rttex", 1365., 0., 0.03, 0.),
            art_at("game/bg_stp_layer3.rttex", 1365., 0.3, 0.1, 0.),
            Op::Alternate("game/bg_stp_layer2_1.rttex", 1365., 0.25, 0.25, false),
            Op::Alternate("game/bg_stp_layer2_2.rttex", 1365., 0.25, 0.25, true),
            art_at("game/bg_stp_layer1.rttex", 1365., 0.6, 0.5, 0.),
        ]),
        64 => v.extend([
            sky("game/bg_mg_sky.rttex"),
            art_at("game/bg_mg_layer3.rttex", 1365., 0., 0.03, 0.),
            Op::Alternate("game/bg_mg_layer2_1.rttex", 1365., 0.25, 0.25, false),
            Op::Alternate("game/bg_mg_layer2_2.rttex", 1365., 0.25, 0.25, true),
            art_at("game/bg_mg_layer1.rttex", 1365., 0.75, 0.5, 0.),
        ]),
        62 => v.extend([
            sky("game/bg_dm_sky.rttex"),
            art_at("game/bg_dm_layer4.rttex", 1365., 0., 0.03, 0.),
            art_at("game/bg_dm_layer3.rttex", 1365., 0.3, 0.1, 0.),
            art_at("game/bg_dm_layer2.rttex", 2591., 0.4, 0.25, 0.),
            art_at("game/bg_dm_layer1.rttex", 2591., 0.58, 0.5, 0.),
        ]),
        65 => v.push(Op::Kind(Shards)),
        66 => v.extend([
            sky("game/bg_lnynn_sky.rttex"),
            art_at("game/bg_lnynn_layer3.rttex", 2490., 0.6, 0.05, 4.),
            mid("game/bg_lnynn_cloud1.rttex", 0.2, 0.2, 0.5, W),
            mid("game/bg_lnynn_cloud2.rttex", 0.75, 0.3, 0.5, W),
            Op::Pic { t: "game/bg_lnynn_layer2.rttex", at: [0.5, 1.], k: 0.75, align: [0.5, 1.], tint: W, spin: 0. },
            mid("game/bg_lnynn_cloud3.rttex", 0.85, 0.12, 0.4, W),
            art_at("game/bg_lnynn_layer1.rttex", 2490., 0.78, 0.3, 8.),
        ]),
        69 => v.extend([
            sky("game/bg_rlm_sky.rttex"),
            art_at("game/bg_rlm_layer8.rttex", 1024., -0.2, 0.02, 0.),
            art_at("game/bg_rlm_layer7.rttex", 1024., 0.05, 0.06, 5.),
            art_at("game/bg_rlm_layer6.rttex", 1024., 0.15, 0.1, 8.),
            mid("game/bg_rlm_layer5.rttex", 0.5, 0.45, 0.7, W),
            mid("game/bg_rlm_layer3.rttex", 0.5, 0.42, 0.75, W),
            mid("game/bg_rlm_layer2.rttex", 0.5, 0.62, 0.9, W),
            Op::Kind(RlmBats),
            art_at("game/bg_rlm_layer1.rttex", 1024., 0.35, 0.4, 0.),
        ]),
        70 => v.extend([sky("game/bg_bh_sky.rttex"), Op::Kind(Hole)]),
        71 => {
            v.extend([Op::Fill(0xf0d5_60ff), pic(SUN, 0.7, 0.1, DISC / 6., W)]);
            hills(v, HILLS, W, Some(CLOUD));
            v.push(Op::Kind(Stuff(false)));
        }
        72 => v.extend([
            sky("game/bg_hhvn_sky.rttex"),
            art_at("game/bg_hhvn_layer4.rttex", 1024., 0.25, 0.05, 0.),
            art_at("game/bg_hhvn_layer3.rttex", 1024., 0.4, 0.1, 0.),
            art_at("game/bg_hhvn_car_b.rttex", 1024., 0.2, 0.15, 15.),
            art_at("game/bg_hhvn_layer2.rttex", 1024., 0.42, 0.25, 0.),
            art_at("game/bg_hhvn_car_a.rttex", 1024., 0.1, 0.35, 30.),
            art_at("game/bg_hhvn_layer1.rttex", 1024., 0.75, 0.5, 0.),
        ]),
        76 => v.extend([
            art("game/bg_NWM_bg.rttex", 0.),
            art("game/bg_NWM_shadow.rttex", 0.05),
            art("game/bg_NWM_RaysBack.rttex", 0.05),
            art("game/bg_NWM_castle.rttex", 0.12),
            art("game/bg_NWM_frontRock.rttex", 0.25),
            art("game/bg_NWM_RaysFront.rttex", 0.1),
            art("game/bg_NWM_frontLayer.rttex", 0.4),
        ]),
        77 => v.extend([
            sky("game/bg_PPH_bg.rttex"),
            art("game/bg_PPH_BT.rttex", 0.05),
            art_at("game/bg_PPH_frontRiver01.rttex", 1920., 0.26, 0.12, 0.),
            art("game/bg_PPH_frontLayer02.rttex", 0.3),
            Op::Kind(Paws),
        ]),
        79 => v.extend([
            sky("game/WM-Draconic_Layer8.rttex"),
            art("game/WM-Draconic_Layer7.rttex", 0.),
            turning("game/WM-Draconic_Layer6.rttex", 0.6, 8.),
            turning("game/WM-Draconic_Layer5.rttex", 0.8, -5.),
            art("game/WM-Draconic_Layer4.rttex", 0.1),
            art("game/WM-Draconic_Layer3.rttex", 0.2),
            art("game/WM-Draconic_Layer1.rttex", 0.4),
        ]),
        80 => v.extend([
            sky("game/bg_EC_sky.rttex"),
            art("game/bg_EC_mountain.rttex", 0.05),
            art("game/bg_EC_castle.rttex", 0.1),
            art("game/bg_EC_foreground.rttex", 0.3),
            art("game/bg_EC_cloud.rttex", 0.2),
        ]),
        81 => v.extend([
            sky("game/bg_acwm_laye05.rttex"),
            art_at("game/bg_acwm_laye04.rttex", 1920., 0.25, 0.05, 0.),
            art("game/bg_acwm_laye02.rttex", 0.1),
            art("game/bg_acwm_laye03.rttex", 0.2),
            art("game/bg_acwm_laye01.rttex", 0.4),
        ]),
        83 => v.extend([sky("game/bg_SP_sky.rttex"), art("game/bg_SP_globe.rttex", 0.1)]),
        85 => v.push(Op::Kind(Beams)),
        87 => v.extend([
            sky("game/bg_BN_sky.rttex"),
            art("game/bg_BN_layer3.rttex", 0.05),
            art("game/bg_BN_layer2.rttex", 0.15),
            art("game/bg_BN_layer1.rttex", 0.35),
        ]),
        88 => v.extend([
            sky("game/bg_pc_sky.rttex"),
            art_at("game/bg_pc_city.rttex", 1920., -0.1, 0.1, 0.),
            Op::Kind(Waves),
            art_at("game/bg_pc_island.rttex", 1920., -0.2, 0.3, 0.),
        ]),
        _ => {}
    }
}

pub(super) const SHARDS: [&str; 5] = [
    "game/bg_cir_layer3.rttex",
    "game/bg_cir_layer4.rttex",
    "game/bg_cir_layer5.rttex",
    "game/bg_cir_layer6.rttex",
    "game/bg_cir_layer7.rttex",
];
pub(super) const HEARTS: [&str; 6] = [
    "game/w_heart_01.rttex",
    "game/w_heart_02.rttex",
    "game/w_heart_03.rttex",
    "game/w_heart_04.rttex",
    "game/w_heart_05.rttex",
    "game/w_heart_06.rttex",
];
pub(super) const BALLOONS: [&str; 6] = [
    "game/Balloon_01.rttex",
    "game/Balloon_02.rttex",
    "game/Balloon_03.rttex",
    "game/Balloon_04.rttex",
    "game/Balloon_05.rttex",
    "game/Balloon_06.rttex",
];
pub(super) const SHAMROCKS: [&str; 6] = [
    "game/shamrock_1.rttex",
    "game/shamrock_2.rttex",
    "game/shamrock_3.rttex",
    "game/shamrock_4.rttex",
    "game/shamrock_5.rttex",
    "game/shamrock_6.rttex",
];
pub(super) struct Island {
    pub land: &'static str,
    pub at: [f32; 2],
    /// Texture, x offset in design pixels, y as a fraction of the island height.
    pub clouds: &'static [(&'static str, f32, f32)],
}
pub(super) const ISLANDS: [Island; 4] = [
    Island {
        land: "game/float_land3.rttex",
        at: [0.02, 0.05],
        clouds: &[
            ("game/float_clouds6.rttex", 60., 0.1),
            ("game/float_clouds7.rttex", -20., 0.415),
            ("game/float_clouds8.rttex", -27.5, 0.8),
        ],
    },
    Island {
        land: "game/float_land4.rttex",
        at: [0.075, 0.5],
        clouds: &[
            ("game/float_clouds9.rttex", 0., 0.05),
            ("game/float_clouds10.rttex", 128., 0.5),
            ("game/float_clouds11.rttex", -12.5, 0.875),
        ],
    },
    Island {
        land: "game/float_land1.rttex",
        at: [0.3, 0.02],
        clouds: &[("game/float_clouds1.rttex", -128., 0.65), ("game/float_clouds2.rttex", -64., 0.1)],
    },
    Island {
        land: "game/float_land2.rttex",
        at: [0.67, 0.5],
        clouds: &[
            ("game/float_clouds3.rttex", 240., 0.05),
            ("game/float_clouds4.rttex", 0., 0.25),
            ("game/float_clouds5.rttex", -16., 0.75),
        ],
    },
];

pub(super) fn kind_textures(kind: Kind) -> Vec<&'static str> {
    const STARS: &str = "game/stars.rttex";
    const PARTICLES: &str = "game/particles.rttex";
    match kind {
        Stars | Warp => vec![STARS],
        Cloud(_) => vec![CLOUD, RED],
        Comet => vec![STARS, MOON],
        SunsetWater => vec!["game/sunset_water.rttex"],
        Flakes | Rain(_) | Bats | Maw | Leaves => vec![PARTICLES],
        Ash => vec!["game/particles2.rttex"],
        Fences => vec![
            "game/field_back.rttex",
            "game/field_front.rttex",
            "game/field2_back.rttex",
            "game/field2_front.rttex",
        ],
        House => vec!["game/spook_house.rttex"],
        Rays => vec!["game/water_ray.rttex"],
        Twirl => vec!["game/sky_twirl.rttex"],
        Haze(_) => vec!["game/haze.rttex", "game/city2_skyline.rttex", "game/sunset.rttex"],
        Mist(_) => vec!["game/haze.rttex"],
        JungleFog => vec!["game/haze.rttex"],
        Wolves => vec!["game/sky_wlf.rttex"],
        Balloons => BALLOONS.to_vec(),
        Hearts => HEARTS.to_vec(),
        Shamrocks(_) => SHAMROCKS.to_vec(),
        Smoke => vec!["game/mtn_cloud_01.rttex"],
        Aurora => vec!["game/icebg_aora.rttex"],
        Plants => vec!["game/jungle_zigarat.rttex", "game/jungle_tree.rttex", "game/jungle_tree02.rttex", "game/jungle_hills.rttex", "game/jungle_hills2.rttex"],
        Ferns => vec!["game/jungle_fern.rttex"],
        Islands => ISLANDS
            .iter()
            .flat_map(|i| std::iter::once(i.land).chain(i.clouds.iter().map(|c| c.0)))
            .collect(),
        Growch(_) => vec!["game/groch_b.rttex", "game/groch_l.rttex", "game/groch_a.rttex", "game/groch_h.rttex"],
        Desert(_) => vec![SUN, "game/desert_wobbly.rttex"],
        Hole => vec![
            "game/bg_bh_sta.rttex",
            "game/bg_bh_ring1.rttex",
            "game/bg_bh_ring2-4.rttex",
            "game/bg_bh_ring3.rttex",
            "game/bg_bh_pivot.rttex",
            "game/bg_bh_hal.rttex",
        ],
        Shards => SHARDS
            .into_iter()
            .chain(["game/bg_cir_layer8.rttex", "game/bg_cir_layer1.rttex", "game/bg_cir_layer2.rttex"])
            .collect(),
        Beams => vec![
            "game/bg_cl_sky2.rttex",
            "game/bg_cl_sky1.rttex",
            "game/bg_cl_rays1.rttex",
            "game/bg_cl_rays2.rttex",
            "game/bg_cl_dots1.rttex",
            "game/bg_cl_dots2.rttex",
            "game/bg_cl_lights.rttex",
        ],
        Paws => vec!["game/bg_PPH_particle.rttex"],
        Waves => vec!["game/bg_pc_waves1.rttex", "game/bg_pc_waves2.rttex", "game/bg_pc_waves3.rttex"],
        RlmBats => vec!["game/bg_rlm_layer4.rttex"],
        Stuff(_) | Party | Digits(_) | Blocks => vec![],
    }
}
