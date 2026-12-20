use super::*;

impl Canvas {
    pub(crate) fn talk_bubble(
        &mut self,
        res: &Resources,
        [x, y]: [f32; 2],
        text: &str,
        style: u32,
        alpha: f32,
    ) {
        let font = &res.normal;
        let scale = (self.height as f32 / 768.).min(1.);
        let line = font.line_height as f32 * scale;
        let limit = (self.width as f32 - 28.).clamp(1., 440.);
        let mut lines = Vec::new();
        for paragraph in text.split('\n') {
            let mut row = String::new();
            for word in paragraph.split_inclusive(' ') {
                if !row.is_empty() && font.text_width(&format!("{row}{word}"), scale) > limit {
                    lines.push(row.trim_end().to_owned());
                    row.clear();
                }
                for ch in word.chars() {
                    row.push(ch);
                    if row.len() > ch.len_utf8() && font.text_width(&row, scale) > limit {
                        row.pop();
                        lines.push(std::mem::take(&mut row));
                        row.push(ch);
                    }
                }
            }
            lines.push(row);
        }
        let rows = &lines[lines.len().saturating_sub(4)..];
        let w = rows
            .iter()
            .map(|s| font.text_width(s, scale))
            .fold(0., f32::max)
            .ceil()
            + 25.;
        let h = line * rows.len() as f32 + 19.;
        let left = (x - w / 2.)
            .round()
            .clamp(0., (self.width as f32 - w - 3.).max(0.));
        let top = (y - 54. * scale - h)
            .round()
            .clamp(0., (self.height as f32 - h - 3.).max(0.));
        let a = (alpha * 255.) as u8;
        // TextManager::AddText (5.43 140ab13d0) -> TextObject::SetRectColor: TEXT_RENDER_BOUNTIFUL
        // (2) uses 0x0f851eff / 0x5fe69aff, others 0x9f7d27ff / 0xfbe3a5ff, read as b, g, r, a
        // (the normal pair is the measured blue below, within one step per channel).
        let (fill, rim) = if style == 2 {
            ([30, 133, 15, a], [154, 230, 95, a])
        } else {
            ([40, 125, 158, a], [165, 226, 250, a])
        };
        // Draw disjoint spans so the interior fades with the border.
        for i in 0..h as i32 + 3 {
            let inset = |j: i32| match j.min(h as i32 - 1 - j) {
                0 => 4.,
                1 => 2.,
                2 | 3 => 1.,
                _ => 0.,
            };
            let mut span = |offset: f32, width: f32, color| {
                self.rect(
                    Rect {
                        x: left + offset,
                        y: top + i as f32,
                        w: width,
                        h: 1.,
                    },
                    color,
                )
            };
            if i < h as i32 {
                let pad = inset(i);
                if i < 5 || i >= h as i32 - 5 {
                    span(pad, w - 2. * pad, rim);
                } else {
                    span(0., 5., rim);
                    span(5., 2., [0, 0, 0, a]);
                    span(7., w - 12., if i < 7 { [0, 0, 0, a] } else { fill });
                    span(w - 5., 5., rim);
                }
                if i >= 3 {
                    span(w - pad, 3. + pad - inset(i - 3), [0, 0, 0, a]);
                }
            } else {
                let pad = inset(i - 3);
                span(3. + pad, w - 2. * pad, [0, 0, 0, a]);
            }
        }
        for (i, row) in rows.iter().enumerate() {
            self.text(
                font,
                row,
                left + 11.,
                top + 10. + line * i as f32,
                scale,
                [255, 255, 255, a],
                false,
            );
        }
    }
}

#[test]
#[ignore = "requires supplied game files"]
fn native_chat_sample() {
    let res = Resources::load(Path::new("../gameFiles/Growtopia v2-994")).unwrap();
    let mut canvas = Canvas::new(1024, 768);
    canvas.talk_bubble(&res, [512., 394.], "Hello bubble!", 0, 1.);
    println!(
        "width {} line {}",
        res.normal.text_width("Hello bubble!", 1.),
        res.normal.line_height
    );
    canvas
        .write_png(Path::new("target/talk-bubble.png"))
        .unwrap();
}
