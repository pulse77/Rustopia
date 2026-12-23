use super::*;

// The pre-optimization sampler is the exact pixel oracle, including floating-point rounding.
fn reference(
    c: &mut Canvas,
    t: &TextureData,
    src: Rect,
    dst: Rect,
    tint: [u8; 4],
    linear: bool,
    flipped: bool,
) {
    if dst.w <= 0. || dst.h <= 0. || src.w <= 0. || src.h <= 0. {
        return;
    }
    let x0 = dst.x.max(0.).floor() as i32;
    let x1 = (dst.x + dst.w).min(c.width as f32).ceil() as i32;
    let y0 = dst.y.max(0.).floor() as i32;
    let y1 = (dst.y + dst.h).min(c.height as f32).ceil() as i32;
    let sample = |x: f32, y: f32| -> [u8; 4] {
        let x = x.clamp(src.x, (src.x + src.w - 1.).max(src.x));
        let y = y.clamp(src.y, (src.y + src.h - 1.).max(src.y));
        let at = |x: u32, y: u32| {
            let i =
                ((t.height - 1 - y.min(t.height - 1)) * t.width + x.min(t.width - 1)) as usize * 4;
            [t.rgba[i], t.rgba[i + 1], t.rgba[i + 2], t.rgba[i + 3]]
        };
        if !linear {
            return at(x.round() as u32, y.round() as u32);
        }
        let a = at(x.floor() as u32, y.floor() as u32);
        let b = at(x.ceil() as u32, y.floor() as u32);
        let c = at(x.floor() as u32, y.ceil() as u32);
        let d = at(x.ceil() as u32, y.ceil() as u32);
        let fx = x.fract();
        let fy = y.fract();
        let mut v = [0; 4];
        for i in 0..4 {
            v[i] = ((a[i] as f32 * (1. - fx) + b[i] as f32 * fx) * (1. - fy)
                + (c[i] as f32 * (1. - fx) + d[i] as f32 * fx) * fy)
                .round() as u8;
        }
        v
    };
    for y in y0..y1 {
        let sy = src.y + ((y as f32 + 0.5 - dst.y) / dst.h) * src.h - 0.5;
        for x in x0..x1 {
            let u = (x as f32 + 0.5 - dst.x) / dst.w;
            let sx = src.x + (if flipped { 1. - u } else { u }) * src.w - 0.5;
            let mut color = sample(sx, sy);
            for i in 0..4 {
                color[i] = ((color[i] as u32 * tint[i] as u32 + 127) / 255) as u8;
            }
            c.pixel(x, y, color);
        }
    }
}

#[test]
fn sampling_preserves_pixels_for_filtering_flip_tint_padding_and_fractional_clipping() {
    let t = TextureData {
        key: Default::default(),
        width: 16,
        height: 16,
        original_width: 13,
        original_height: 11,
        rgba: (0..16 * 16 * 4)
            .map(|i| ((i * 71 + i / 5) % 256) as u8)
            .collect(),
    };
    for linear in [false, true] {
        for flipped in [false, true] {
            for tint in [
                WHITE,
                [180, 180, 180, 255],
                [100, 71, 230, 128],
                [255, 255, 255, 0],
            ] {
                for clip in [
                    None,
                    Some(Rect {
                        x: 4.2,
                        y: 3.8,
                        w: 12.6,
                        h: 18.1,
                    }),
                    Some(Rect {
                        x: -5.,
                        y: -2.,
                        w: 7.,
                        h: 8.,
                    }),
                    Some(Rect {
                        x: 40.,
                        y: 40.,
                        w: 10.,
                        h: 10.,
                    }),
                ] {
                    for dst in [
                        Rect {
                            x: 0.,
                            y: 0.,
                            w: 32.,
                            h: 24.,
                        },
                        Rect {
                            x: -4.7,
                            y: -1.4,
                            w: 20.1,
                            h: 17.7,
                        },
                        Rect {
                            x: 15.9,
                            y: 8.1,
                            w: 24.4,
                            h: 22.8,
                        },
                        Rect {
                            x: -50.,
                            y: -50.,
                            w: 1.,
                            h: 1.,
                        },
                        Rect {
                            x: 60.,
                            y: 60.,
                            w: 10.,
                            h: 10.,
                        },
                    ] {
                        for src in [
                            Rect {
                                x: 2.,
                                y: 3.,
                                w: 9.,
                                h: 7.,
                            },
                            Rect {
                                x: 0.,
                                y: 0.,
                                w: 1.,
                                h: 1.,
                            },
                            Rect {
                                x: -1.2,
                                y: -2.3,
                                w: 21.8,
                                h: 20.1,
                            },
                        ] {
                            let mut expected = Canvas::new(32, 24);
                            expected.fill([17, 36, 55, 255]);
                            expected.clip = clip;
                            let mut actual = Canvas::new(32, 24);
                            actual.pixels.clone_from(&expected.pixels);
                            actual.clip = clip;
                            reference(&mut expected, &t, src, dst, tint, linear, flipped);
                            actual.blit_oriented(&t, src, dst, tint, linear, flipped);
                            assert_eq!(
                                actual.pixels, expected.pixels,
                                "linear={linear} flip={flipped} tint={tint:?} clip={clip:?} dst={dst:?} src={src:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn uniform_and_transparent_taps_match_the_reference() {
    let rect = Rect {
        x: 0.,
        y: 0.,
        w: 2.,
        h: 2.,
    };
    let dst = Rect {
        x: 0.,
        y: 0.,
        w: 17.,
        h: 23.,
    };
    for rgba in [
        [55, 240, 112, 127].repeat(4),
        [137, 49, 3, 255].repeat(4),
        vec![0, 20, 50, 0, 255, 0, 0, 0, 35, 90, 255, 0, 254, 99, 99, 0],
    ] {
        let t = TextureData {
            key: Default::default(),
            width: 2,
            height: 2,
            original_width: 2,
            original_height: 2,
            rgba,
        };
        for tint in [WHITE, [201, 81, 43, 178]] {
            let mut actual = Canvas::new(17, 23);
            let mut expected = Canvas::new(17, 23);
            actual.fill([11, 13, 17, 255]);
            expected.fill([11, 13, 17, 255]);
            reference(&mut expected, &t, rect, dst, tint, true, false);
            actual.blit(&t, rect, dst, tint, true);
            assert_eq!(actual.pixels, expected.pixels);
        }
    }
}

#[test]
fn presenter_keeps_buffer_and_refreshes_every_pixel() {
    let mut target = None;
    let mut canvas = Canvas::new(17, 23);
    canvas.copy_pixels_to(&mut target);
    let address = target.as_ref().unwrap().as_ptr();
    canvas.fill([1, 2, 3, 255]);
    canvas.copy_pixels_to(&mut target);
    let pixels = target.unwrap();
    assert_eq!(address, pixels.as_ptr());
    assert_eq!(canvas.pixels, pixels);
}

#[test]
fn cloud_tint_follows_cloud_init_and_detail_rule() {
    // Cloud::Init (5.63 140280915): blue tint below detail 0.8.
    assert_eq!(cloud_tint(0., 0.5), [96, 215, 242, 255]);
    assert_eq!(cloud_tint(1., 0.5), [255, 255, 255, 255]);
    assert_eq!(cloud_tint(0.5, 0.8), [96 + 79, 215 + 20, 242 + 6, 255]);
    // Above 0.8 the native render uses white with alpha (int)(255 * depth).
    assert_eq!(cloud_tint(0.5, 0.81), [255, 255, 255, 127]);
}

#[test]
fn confirmation_popups_use_native_text() {
    assert!(QUIT_MESSAGE.ends_with("Are you sure you want to exit Growtopia?"));
    assert!(LOGOUT_MESSAGE.ends_with("Are you sure you want to logout from current account?"));
    assert_ne!(CONFIRM_QUIT, CONFIRM_LOGOUT);
}
