//! Procedural Copper Cove title art. All distances scale with the button height.
use super::*;

type Color = [u8; 4];

fn mix(a: Color, b: Color, t: f32) -> Color {
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t) as u8)
}

fn sky_color(y: usize, h: f32) -> Color {
    let t = (y as f32 / (h * 0.65)).min(1.);
    mix(
        [106, 199, 203, 255],
        [255, 231, 174, 255],
        t * t * (3. - 2. * t),
    )
}

/// The sun's glow at this distance from its centre, as a share of its radius squared.
fn sun_color(d: f32) -> Color {
    [255, 232, 146, (175. * (1. - d).powi(3)) as u8]
}

/// The glow as a picture, so that the GPU draws it in one quad. Built once per size.
fn sun(radius: f32) -> std::sync::Arc<crate::assets::TextureData> {
    static LAST: std::sync::Mutex<Option<std::sync::Arc<crate::assets::TextureData>>> = std::sync::Mutex::new(None);
    let side = (radius * 2.).ceil().max(1.) as u32;
    let mut last = LAST.lock().expect("sun cache");
    if let Some(sun) = last.as_ref().filter(|s| s.width == side) {
        return sun.clone();
    }
    // Rows are stored bottom first; the glow is the same either way up.
    let rgba = (0..side * side)
        .flat_map(|i| {
            let [x, y] = [i % side, i / side].map(|v| v as f32 + 0.5 - side as f32 * 0.5);
            let d = (x * x + y * y) / (radius * radius);
            if d < 1. { sun_color(d) } else { [0; 4] }
        })
        .collect();
    let built = std::sync::Arc::new(crate::assets::TextureData {
        key: Default::default(),
        width: side,
        height: side,
        original_width: side,
        original_height: side,
        rgba,
    });
    *last = Some(built.clone());
    built
}

pub(super) fn sky(c: &mut Canvas, show_sun: bool) {
    let w = c.width as f32;
    let h = c.height as f32;
    let radius = w * 0.14;
    let cx = w * 0.887;
    let cy = h * 0.1 + w * 0.049;
    if c.list.is_some() {
        for y in 0..c.height as usize {
            c.rect(Rect { x: 0., y: y as f32, w, h: 1. }, sky_color(y, h));
        }
        if show_sun {
            let sun = sun(radius);
            let side = sun.width as f32;
            let at = Rect { x: (cx - side * 0.5).round(), y: (cy - side * 0.5).round(), w: side, h: side };
            c.blit(&sun, Rect { x: 0., y: 0., w: side, h: side }, at, WHITE, false);
        }
        return;
    }
    for (y, row) in c.pixels.chunks_exact_mut(c.width as usize * 4).enumerate() {
        let color = sky_color(y, h);
        for p in row.chunks_exact_mut(4) {
            p.copy_from_slice(&color);
        }
    }
    if show_sun {
        for y in ((cy - radius).max(0.) as i32)..((cy + radius).min(h) as i32) {
            for x in ((cx - radius) as i32)..c.width as i32 {
                let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)) / (radius * radius);
                if d < 1. {
                    c.pixel(x, y, sun_color(d));
                }
            }
        }
    }
}

// Paint one rounded bevel as horizontal strips.
fn bevel(c: &mut Canvas, r: Rect, radius: f32, top: Color, bottom: Color) {
    let radius = radius.min(r.h * 0.5);
    for y in r.y.round() as i32..(r.y + r.h).round() as i32 {
        let dy = y as f32 + 0.5 - r.y;
        let edge = (radius - dy.min(r.h - dy)).max(0.);
        let inset = radius - (radius * radius - edge * edge).max(0.).sqrt();
        c.rect(
            Rect {
                x: (r.x + inset).round(),
                y: y as f32,
                w: (r.w - 2. * inset).round(),
                h: 1.,
            },
            mix(top, bottom, (dy / r.h).clamp(0., 1.)),
        );
    }
}

fn landscape_scale(w: f32, h: f32) -> f32 {
    // Fit the 316-unit stack and leave space between the logo and buttons.
    (h / 390.).min(w / 860.)
}

#[test]
fn landscape_title_stack_fits() {
    for w in [768., 1025., 1177., 1242.] {
        let u = landscape_scale(w, 576.);
        assert!(w * 0.79 - 160. * u > w * 0.58);
        assert!(w * 0.79 + 160. * u < w);
        assert!(316. * u < 576.);
    }
}

pub(super) fn button(
    c: &mut Canvas,
    res: &Resources,
    index: usize,
    label: &str,
    action: Action,
    cx: f32,
    hover: bool,
) {
    let h = c.height as f32;
    let u = (h / 768.).min(c.width as f32 / 430.);
    let split = cfg!(target_os = "ios") && c.width as f32 >= 1.2 * h;
    let u = if split { landscape_scale(c.width as f32, h) } else { u };
    let primary = index == 0;
    let width = if primary { 320. } else { 252. };
    let height = if primary { 80. } else { 66. };
    let top = (if split { (h - 316. * u) * 0.5 } else { h * 0.525 }) + [0., 94., 172., 250.][index] * u;
    let rect = Rect {
        x: cx - width * u / 2.,
        y: top,
        w: width * u,
        h: height * u,
    };
    c.hits.push(Hit { rect, action });
    let face = Rect {
        y: top - if hover { 2. * u } else { 0. },
        ..rect
    };
    let mut layer = |inset: f32, down: f32, a, b| {
        let pad = inset * u;
        bevel(
            c,
            Rect {
                x: face.x + pad,
                y: face.y + pad + down * u,
                w: face.w - 2. * pad,
                h: face.h - 2. * pad,
            },
            (17. - inset) * u,
            a,
            b,
        );
    };
    layer(0., 6., [27, 30, 27, 135], [19, 37, 38, 120]);
    layer(0., 3., [75, 39, 26, 255], [64, 31, 21, 255]);
    layer(0., 0., [110, 57, 33, 255], [81, 36, 22, 255]);
    layer(2., 0., [255, 234, 157, 255], [189, 96, 46, 255]);
    layer(4., 0., [219, 122, 55, 255], [255, 191, 97, 255]);
    layer(6., 0., [94, 48, 27, 255], [127, 65, 37, 255]);
    let (light, dark) = match (primary, hover) {
        (true, true) => ([255, 167, 62, 255], [199, 75, 21, 255]),
        (true, false) => ([241, 135, 43, 255], [170, 57, 19, 255]),
        (false, true) => ([69, 182, 168, 255], [21, 101, 100, 255]),
        (false, false) => ([47, 145, 139, 255], [14, 72, 78, 255]),
    };
    layer(8., 0., mix(light, WHITE, 0.5), dark);
    layer(10., 0., light, dark);
    for side in [-1., 1.] {
        let x = cx + side * (width / 2. - 24.) * u;
        let y = face.y + face.h / 2.;
        for (radius, a, b) in [
            (5., [68, 39, 24, 255], [92, 53, 33, 255]),
            (3.5, [255, 244, 175, 255], [198, 106, 42, 255]),
        ] {
            let r = radius * u;
            bevel(
                c,
                Rect {
                    x: x - r,
                    y: y - r,
                    w: 2. * r,
                    h: 2. * r,
                },
                r,
                a,
                b,
            );
        }
    }
    let size = if primary { 42. } else { 33. } * u;
    let (font, scale) = res.font(size);
    c.text_with_shadow(
        font,
        label,
        cx - font.text_width(label, scale) / 2.,
        face.y + (face.h - size) / 2. - u,
        scale,
        [255, 249, 222, 255],
        Some(([32, 26, 20, 200], [0., 2. * u])),
    );
}
