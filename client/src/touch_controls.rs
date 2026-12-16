//! On-screen arrows, jump and punch buttons, as laid out by the original client.
//! See docs/research/touch-controls.md for the recovered functions and measurements.
use crate::{
    render::{Canvas, Rect, Resources},
    world_hud::Hud,
};

pub const LEFT: usize = 0;
pub const RIGHT: usize = 1;
pub const PUNCH: usize = 2;
pub const JUMP: usize = 3;
/// The optional bar above the arrows ("Add jump button to the left too").
pub const WIDE_JUMP: usize = 4;
pub const COUNT: usize = 5;

/// Artwork and its size in pixels, in button order.
pub const ART: [(&str, [f32; 2]); COUNT] = [
    ("interface/large/left_arrow.rttex", [135., 95.]),
    ("interface/large/right_arrow.rttex", [135., 95.]),
    ("interface/large/punch_icon.rttex", [100., 98.]),
    ("interface/large/jump_icon.rttex", [101., 98.]),
    ("interface/large/jump_wide_icon.rttex", [423., 74.]),
];
/// The controls fade to half opacity over half a second.
pub const ALPHA: f32 = 0.5;
pub const FADE_SECONDS: f32 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Controls {
    pub add_jump: bool,
    /// The drawing surface is more than 1600 physical pixels wide.
    pub wide_screen: bool,
    pub alpha: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Button {
    pub art: Rect,
    /// Artwork plus the native touch padding.
    pub touch: Rect,
    pub enabled: bool,
}

/// Native UpdateTouchControlPositions (Windows 1401fbe24, Android 009d32e8).
/// `bar` is the quick bar; everything is placed around it and moves with it.
pub fn layout(screen: [f32; 2], bar: Rect, controls: Controls) -> [Button; COUNT] {
    let [w, h] = screen;
    let margin = 30. * w / 1024.;
    let arrow_w = ((bar.x - margin) * 0.5 - margin).max(1.);
    let arrow_h = arrow_w * ART[LEFT].1[1] / ART[LEFT].1[0];

    let start = bar.x + bar.w;
    let region = (w - start) * if controls.wide_screen { 0.7 } else { 1. };
    let round_w = (region * 0.5 * 0.8).max(1.);
    let jump_h = round_w * ART[JUMP].1[1] / ART[JUMP].1[0];
    let punch_h = round_w * ART[PUNCH].1[1] / ART[PUNCH].1[0];

    let base = (bar.y + bar.h).min(h);
    let tallest = arrow_h.max(jump_h);
    let arrow_y = base - tallest + (tallest - arrow_h) * 0.5;
    let round_y = base - tallest + (tallest - jump_h) * 0.5;

    let right_x = bar.x - margin - arrow_w;
    let gap = (right_x - margin - arrow_w) * 0.5;
    let above = arrow_w * if controls.add_jump { 0.5 } else { 0.1 };
    let wide_w = arrow_w * 2.;
    let wide_h = wide_w * ART[WIDE_JUMP].1[1] / ART[WIDE_JUMP].1[0];

    // Padding is left, top, right, bottom.
    let button = |x, y, w, h, pad: [f32; 4], enabled| Button {
        art: Rect { x, y, w, h },
        touch: Rect {
            x: x - pad[0],
            y: y - pad[1],
            w: w + pad[0] + pad[2],
            h: h + pad[1] + pad[3],
        },
        enabled,
    };
    let half = arrow_w * 0.5;
    let round = [0., round_w * 0.25, 0., round_w * 0.5];
    [
        button(margin, arrow_y, arrow_w, arrow_h, [half, above, gap, half], true),
        button(right_x, arrow_y, arrow_w, arrow_h, [gap, above, half, half], true),
        button(start + region * 0.75 - round_w * 0.5, round_y, round_w, punch_h, round, true),
        button(start + region * 0.25 - round_w * 0.5, round_y, round_w, jump_h, round, true),
        button(
            bar.x * 0.5 - arrow_w,
            round_y - wide_h,
            wide_w,
            wide_h,
            [arrow_w / 3.5, arrow_w / 5., arrow_w / 3.5, 0.],
            controls.add_jump,
        ),
    ]
}

pub fn for_hud(screen: [f32; 2], hud: &Hud, controls: Controls) -> [Button; COUNT] {
    layout(screen, crate::world_hud::quick_bar(screen, hud), controls)
}

/// Which buttons contain a point. The edges belong to the button, as in the native test.
pub fn hits(buttons: &[Button; COUNT], p: [f32; 2]) -> [bool; COUNT] {
    buttons.map(|b| {
        b.enabled
            && p[0] >= b.touch.x
            && p[0] <= b.touch.x + b.touch.w
            && p[1] >= b.touch.y
            && p[1] <= b.touch.y + b.touch.h
    })
}

/// Drawn before the rest of the HUD, so panels cover the buttons. A held button looks the same.
pub fn draw(c: &mut Canvas, res: &Resources, hud: &Hud) {
    let Some(controls) = hud.touch else { return };
    let opacity = (controls.alpha.clamp(0., 1.) * 255.).round() as u8;
    if opacity == 0 {
        return;
    }
    for (button, (name, _)) in for_hud([c.width as f32, c.height as f32], hud, controls)
        .into_iter()
        .zip(ART)
    {
        if button.enabled {
            c.texture(res.tex(name), button.art, [255, 255, 255, opacity]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const BAR: Rect = Rect { x: 342., y: 668., w: 340., h: 100. };
    const ON: Controls = Controls { add_jump: true, wide_screen: false, alpha: ALPHA };

    fn close(r: Rect, e: [f32; 4]) {
        for (a, b) in [r.x, r.y, r.w, r.h].into_iter().zip(e) {
            assert!((a - b).abs() < 0.01, "{r:?} != {e:?}");
        }
    }

    /// Positions, sizes and padding read from the running 2.994 client at 1024x768.
    #[test]
    fn matches_the_measured_native_layout() {
        for (bar_y, shift) in [(668., 0.), (368., -300.)] {
            let b = layout([1024., 768.], Rect { y: bar_y, ..BAR }, ON);
            close(b[LEFT].art, [30., 657.2983 + shift, 126., 88.6667]);
            close(b[RIGHT].art, [186., 657.2983 + shift, 126., 88.6667]);
            close(b[JUMP].art, [767.5 - 68.4, 635.2634 + shift, 136.8, 132.7366]);
            close(b[PUNCH].art, [938.5 - 68.4, 635.2634 + shift, 136.8, 134.064]);
            close(b[WIDE_JUMP].art, [45., 635.2634 - 44.0851 + shift, 252., 44.0851]);
            close(b[LEFT].touch, [-33., 594.2983 + shift, 204., 214.6667]);
            close(b[RIGHT].touch, [171., 594.2983 + shift, 204., 214.6667]);
            close(b[JUMP].touch, [699.1, 601.0634 + shift, 136.8, 235.3366]);
            close(b[WIDE_JUMP].touch, [9., 565.9783 + shift, 324., 69.2851]);
        }
        let off = layout([1024., 768.], BAR, Controls { add_jump: false, ..ON });
        assert!(!off[WIDE_JUMP].enabled);
        close(off[LEFT].touch, [-33., 644.6983, 204., 164.2667]);
        assert!(!hits(&off, [171., 580.])[WIDE_JUMP]);
    }

    #[test]
    fn buttons_stay_clear_of_the_bar_on_phone_shapes() {
        for (w, wide_screen) in [(1177., true), (1024., true), (768., false), (1249., true)] {
            let hud = Hud::default();
            for closed in [false, true] {
                let hud = Hud { inventory_open: !closed, ..hud.clone() };
                let bar = crate::world_hud::quick_bar([w, 576.], &hud);
                let b = layout([w, 576.], bar, Controls { wide_screen, ..ON });
                for b in b {
                    assert!(b.art.x >= 0. && b.art.x + b.art.w <= w);
                    assert!(b.art.x + b.art.w <= bar.x || b.art.x >= bar.x + bar.w);
                    assert!(b.art.y > 0. && b.art.y + b.art.h <= 576. + 2.);
                }
                assert!(b[JUMP].art.x + b[JUMP].art.w < b[PUNCH].art.x);
            }
        }
    }

    /// Writes frames for comparison with the native screenshots.
    #[test]
    fn available_original_art_renders_under_the_hud() {
        let root = std::env::var_os("LOCALAPPDATA")
            .map(|v| std::path::PathBuf::from(v).join("Growtopia"))
            .filter(|v| v.join(ART[0].0).is_file())
            .unwrap_or_else(|| {
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../gameFiles/Growtopia v2-994")
            });
        if !root.join(ART[0].0).is_file() {
            return;
        }
        let res = Resources::load(&root).unwrap();
        for (name, size) in ART {
            let t = res.tex(name);
            assert_eq!([t.original_width as f32, t.original_height as f32], size, "{name}");
        }
        let (_, db, _) = crate::avatar::tests::scene();
        let mut inventory = crate::inventory::Inventory::default();
        inventory.ready = true;
        inventory.capacity = 16;
        for id in [18, 32] {
            inventory
                .stacks
                .insert(id, crate::inventory::Stack { amount: 1, flags: 0 });
        }
        let output = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("validation/touch-controls");
        std::fs::create_dir_all(&output).unwrap();
        for (name, [w, h], open, controls) in [
            ("native-size", [1024., 768.], false, ON),
            ("native-size-raised", [1024., 768.], true, ON),
            ("phone", [1177., 576.], false, Controls { add_jump: false, wide_screen: true, ..ON }),
            ("phone-raised", [1177., 576.], true, Controls { wide_screen: true, ..ON }),
        ] {
            let mut hud = Hud { inventory_open: open, ..Default::default() };
            let mut c = Canvas::new(w as u32, h as u32);
            c.rect(Rect { x: 0., y: 0., w, h }, [100, 160, 220, 255]);
            let draw = |c: &mut Canvas, hud: &Hud| {
                let textures = std::collections::HashMap::new();
                crate::world_hud::draw(c, &res, &inventory, &db, hud, "TEST", &[], &textures);
            };
            draw(&mut c, &hud);
            let plain = c.pixels.clone();
            hud.touch = Some(controls);
            c.hits.clear();
            c.rect(Rect { x: 0., y: 0., w, h }, [100, 160, 220, 255]);
            draw(&mut c, &hud);
            assert_ne!(plain, c.pixels);
            // The quick bar covers the controls, so its middle is unchanged.
            let bar = crate::world_hud::quick_bar([w, h], &hud);
            let at = ((bar.y + bar.h * 0.5) as usize * w as usize + (bar.x + bar.w * 0.5) as usize) * 4;
            assert_eq!(plain[at..at + 4], c.pixels[at..at + 4]);
            c.write_png(&output.join(format!("{name}.png"))).unwrap();
        }
    }
}
