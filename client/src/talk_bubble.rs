use super::*;
use crate::network::Bubble;

/// `TextObject::m_fontScale` (5.63 14044bf6b): the small font at its own size, or smaller so
/// that 20.6 rows fit on the screen. Phones wider than 2300 and 3100 pixels enlarge it.
fn bubble_scale(font: &BitmapFont, [w, h]: [f32; 2]) -> f32 {
    if cfg!(any(target_os = "ios", target_os = "android")) && w > 2300. {
        return if w > 3100. { 1.8 } else { 1.6 };
    }
    (h / font.line_height as f32 / 20.6).min(1.)
}

/// The rows of a bubble. Every second message is grey ("`7"). A player's chat has at most four
/// rows (`TextObject::calculateBounds` 14044cbd0): the oldest messages go first, then the text
/// ends in "...".
fn bubble_rows(font: &BitmapFont, bubble: &Bubble, scale: f32, max: f32) -> Vec<String> {
    let mut items = &bubble.items[..];
    loop {
        let text: String = items
            .iter()
            .enumerate()
            .map(|(i, item)| format!("`{}{item}``\n", if i % 2 == 0 { 'w' } else { '7' }))
            .collect();
        let mut rows = crate::text_wrap::rows(font, &text, scale, max);
        if bubble.chat {
            rows.retain(|row| font.text_width(row, 1.) > 0.);
            if rows.len() > 4 && items.len() > 1 {
                items = &items[1..];
                continue;
            }
            if rows.len() > 4 {
                rows.truncate(4);
                let last = &mut rows[3];
                let mut chars: Vec<char> = last.trim_end_matches('`').chars().collect();
                chars.truncate(chars.len().saturating_sub(3));
                *last = chars.into_iter().chain("...".chars()).collect();
            }
        }
        return rows;
    }
}

/// `TextObject::OnUpdate` 14044b6e0: the text's box, [left, top, right, bottom], centred over
/// `x` and ending 15 pixels plus 43/768 of the screen above `y`. It is pushed back onto the
/// screen by at most its own size, so the bubble of somebody far away leaves with them; style 1
/// (important) always stays.
fn bubble_box([x, y]: [f32; 2], [w, h]: [f32; 2], screen: [f32; 2], style: u32) -> [f32; 4] {
    let size = [w.trunc() + 2., h.trunc() + 2.];
    let lift = 15. + (screen[1] * 43. / 768.).trunc();
    let mut at = [(x - (size[0] / 2.).trunc()).trunc(), (y - size[1] - lift).trunc()];
    for i in 0..2 {
        let limit = if style == 1 { 2e7 } else { size[i] };
        if at[i] < 0. {
            at[i] += (-at[i]).min(limit);
        } else if at[i] + size[i] > screen[i] {
            at[i] -= (at[i] + size[i] - screen[i]).trunc().min(limit);
        }
    }
    [at[0], at[1], at[0] + size[0], at[1] + size[1]]
}

impl Canvas {
    /// `opacity` is the option "Bubble Opacity": it fades the box and not the text
    /// (`TextObject::SetRectColor` 14044c660).
    pub(crate) fn talk_bubble(&mut self, res: &Resources, at: [f32; 2], bubble: &Bubble, opacity: f32) {
        // TextManager::AddText (5.43 140ab13d0): TEXT_RENDER_BOUNTIFUL (2) uses 0x0f851eff /
        // 0x5fe69aff, others 0x9f7d27ff / 0xfbe3a5ff, read as b, g, r, a.
        let colors = if bubble.style == 2 { (0x0f851eff, 0x5fe69aff) } else { (0x9f7d27ff, 0xfbe3a5ff) };
        self.text_object(res, at, bubble, opacity, colors);
    }

    /// Any `TextObject`: what people say, and the captions of blocks with their own colours
    /// (fill and edge, b, g, r, a).
    pub(crate) fn text_object(
        &mut self,
        res: &Resources,
        at: [f32; 2],
        bubble: &Bubble,
        opacity: f32,
        colors: (u32, u32),
    ) {
        let font = &res.normal;
        let screen = [self.width as f32, self.height as f32];
        let scale = bubble_scale(font, screen);
        let line = font.line_height as f32 * scale;
        // 400 pixels for chat, 400/1024 of the screen for everything else.
        let max = if bubble.chat { 400. } else { (screen[0] * 400. / 1024.).trunc() };
        let rows = bubble_rows(font, bubble, scale, max);
        let widths: Vec<f32> = rows.iter().map(|row| font.text_width(row, scale)).collect();
        let size = [widths.iter().copied().fold(0., f32::max), line * rows.len() as f32];
        let [left, top, right, bottom] = bubble_box(at, size, screen, bubble.style);
        // `TextObject::OnRender` 14044b570: 10 larger on each side and 3 more on the right.
        let [fill, rim] = [colors.0, colors.1].map(|color| {
            let [r, g, b, a] = crate::tile_visuals::item_color(color);
            [r, g, b, (f32::from(a) * bubble.alpha * opacity) as u8]
        });
        if fill[3] > 0 {
            let r = Rect { x: left - 10., y: top - 10., w: right - left + 23., h: bottom - top + 20. };
            crate::world_hud::nine_box(self, res, r, "game/gui_box_white.rttex", rim, fill);
        }
        // `RTFont::DrawWrapped` 14079fed0 centres every row.
        let color = [255, 255, 255, (255. * bubble.alpha) as u8];
        for (i, (row, width)) in rows.iter().zip(widths).enumerate() {
            let x = left + ((right - left - width.trunc()) / 2.).trunc();
            self.text(font, row, x, top + line.trunc() * i as f32, scale, color, false);
        }
    }
}

#[cfg(test)]
#[path = "talk_bubble_tests.rs"]
mod tests;
