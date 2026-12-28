// SPDX-License-Identifier: MIT
//! Live connection console. See docs/research/login-flow/login-chat.md.
use crate::render::{self, Action, Canvas, Rect, Resources};
use std::collections::VecDeque;

pub(super) const RETRIES: u32 = 2;
/// The official login page throttles closely spaced requests for up to a
/// minute. Waits grow like an MSVC vector: 1, 2, 3, 4 and 6 seconds.
pub(super) const WEB_RETRIES: u32 = 5;

#[derive(Default)]
pub(super) struct Screen {
    lines: VecDeque<String>,
    retries: u32,
    retry_at: Option<f32>,
    pub(super) scroll: usize,
    pub(super) progress: Option<String>,
}

fn stamp() -> String {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    format!(
        "{:02}:{:02}:{:02}",
        (seconds / 3600) % 24,
        (seconds / 60) % 60,
        seconds % 60
    )
}

impl Screen {
    pub(super) fn log(&mut self, line: &str) {
        if self.lines.len() == 64 {
            self.lines.pop_front();
        }
        self.lines
            .push_back(format!("[`!i``]`6[{}] {}", stamp(), line));
        self.scroll = 0;
    }

    pub(super) fn retry(&mut self, now: f32, reason: &str, limit: u32) -> bool {
        self.progress = None;
        if self.retries >= limit { return false; }
        // old + old / 2, but always at least one more.
        let delay = (0..self.retries).fold(1u32, |old, _| (old + old / 2).max(old + 1).min(30));
        self.retries = self.retries.saturating_add(1);
        self.log(&format!("{reason} Retrying in {delay}s..."));
        self.retry_at = Some(now + delay as f32);
        true
    }

    /// Schedules an immediate attempt that does not count toward `RETRIES`.
    pub(super) fn retry_now(&mut self, now: f32) {
        self.progress = None;
        self.retry_at = Some(now);
    }

    pub(super) fn due(&mut self, now: f32) -> bool {
        if self.retry_at.is_some_and(|at| now >= at) {
            self.retry_at = None;
            true
        } else {
            false
        }
    }

    pub(super) fn draw(&self, c: &mut Canvas, res: &Resources) {
        let (w, h) = (c.width as f32, c.height as f32);
        let (sx, sy) = (w / 1024., h / 768.);
        let unit = sx.min(sy);
        let full = Rect { x: 0., y: 0., w, h };
        c.texture(res.tex("interface/large/generic_menu.rttex"), full, render::WHITE);
        c.rect(full, [0, 35, 48, 160]);
        let panel = Rect {
            x: 42. * sx,
            y: 0.,
            w: 890. * sx,
            h: 352. * sy,
        };
        crate::world_hud::frame(
            c,
            res.tex("game/gui_box_white.rttex"),
            panel,
            [134, 183, 202, 255],
            sx,
        );
        let inner = Rect {
            x: panel.x + 6. * sx,
            y: 6. * sy,
            w: panel.w - 14. * sx,
            h: panel.h - 14. * sy,
        };
        c.rect(inner, [33, 110, 139, 255]);
        c.clip = Some(inner);
        let line_h = 26. * unit;
        let rows = ((inner.h - 5. * unit) / line_h).floor().max(1.) as usize;
        let (font, scale) = res.font(25. * unit);
        let mut lines = Vec::new();
        for entry in self.lines.iter().rev() {
            for line in entry.lines().rev() {
                let mut row = String::new();
                let mut wrapped = Vec::new();
                for word in line.split_whitespace() {
                    if !row.is_empty() {
                        if font.text_width(&format!("{row} {word}"), scale) > inner.w - 24. * sx {
                            wrapped.push(std::mem::take(&mut row));
                        } else {
                            row.push(' ');
                        }
                    }
                    row.push_str(word);
                }
                lines.push(row);
                lines.extend(wrapped.into_iter().rev());
            }
        }
        let offset = self.scroll.min(lines.len().saturating_sub(rows));
        for (i, line) in lines.iter().skip(offset).take(rows).rev().enumerate() {
            c.text(
                font,
                line,
                inner.x + 4. * sx,
                inner.y + 2. * unit + i as f32 * line_h,
                scale,
                [252, 230, 186, 255],
                false,
            );
        }
        let thumb = inner.h * rows as f32 / lines.len().max(rows) as f32;
        c.rect(
            Rect {
                x: inner.x + inner.w - 10. * sx,
                y: inner.y + inner.h
                    - thumb
                    - inner.h * offset as f32 / lines.len().max(rows) as f32,
                w: 9. * sx,
                h: thumb,
            },
            [76, 146, 173, 255],
        );
        c.clip = None;
        c.texture(
            res.tex("interface/handle_horizontal.rttex"),
            Rect {
                x: 488. * sx,
                y: panel.h,
                w: 52. * sx,
                h: 34. * sy,
            },
            render::WHITE,
        );
        if let Some(progress) = &self.progress {
            for (i, line) in progress.lines().take(3).enumerate() {
                let (font, scale) = res.font(27. * unit);
                let fit = (0.9 * w / font.text_width(line, scale).max(1.)).min(1.);
                c.text(font, line, 45. * sx, (415. + 38. * i as f32) * sy,
                    scale * fit, render::WHITE, true);
            }
        }
        c.button(
            res,
            "Cancel",
            225. * sx,
            648. * sy,
            78. * unit,
            21. * unit,
            true,
            [134, 183, 202, 255],
            Action::AuthCancel,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retry_schedule_is_bounded_and_single_shot() {
        let mut s = Screen::default();
        for (limit, waits) in [(RETRIES, &[1., 2.][..]), (WEB_RETRIES, &[1., 2., 3., 4., 6.])] {
            s = Screen::default();
            for &wait in waits {
                assert!(s.retry(0., "Network unavailable.", limit));
                assert!(!s.due(wait - 0.01));
                assert!(s.due(wait));
                assert!(!s.due(wait + 1.));
            }
            assert!(!s.retry(0., "Network unavailable.", limit));
            assert!(!s.due(120.));
        }
    }
    #[test]
    fn login_chat_renders_cancel() {
        let root = std::path::Path::new("../gameFiles/Growtopia v2-994");
        if !root.is_dir() {
            return;
        }
        let res = Resources::load(root).unwrap();
        let mut c = Canvas::new(1024, 768);
        let mut s = Screen::default();
        s.log("Getting `wserver address``...");
        s.log("Located server, connecting...");
        s.log("Logging on `wPlayer``...");
        s.retry(0., "The server did not respond.", RETRIES);
        s.draw(&mut c, &res);
        assert_eq!(c.hits.len(), 1);
        assert_eq!(c.hits[0].action, Action::AuthCancel);
        c.write_png(std::path::Path::new("target/login-chat.png"))
            .unwrap();
    }
}
