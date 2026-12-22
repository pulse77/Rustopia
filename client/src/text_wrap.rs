//! Breaking text into rows the way the original's font does, and the console's wrapped rows.
//!
//! 5.63 `RTFont::DrawWrapped` 14079fed0 (5.43 140df04f0) and `RTFont::GetNextLine`
//! (5.43 140df1040). `LogDisplayComponent::AddLine` (5.43 1412241d0) breaks a console line the
//! same way before it is added, so the console scrolls by rows, not by messages.
use crate::{assets::BitmapFont, assets::TextStep, render::Resources};

fn code(font: &BitmapFont, chars: &[char]) -> bool {
    matches!(chars, ['`', c, ..] if *c == '`' || font.colors.contains_key(c))
}

/// Where the row that starts `chars` ends, and where the next one begins. The last space before
/// the edge is dropped; a word wider than the row is cut, never inside a colour code.
fn row_end(font: &BitmapFont, chars: &[char], scale: f32, max: f32) -> (usize, usize) {
    let (mut i, mut space) = (0, 0);
    while i < chars.len() {
        if code(font, &chars[i..]) {
            i += 2;
            continue;
        }
        i += 1;
        if font.text_width(&chars[..i].iter().collect::<String>(), scale) > max {
            if space > 0 {
                return (space, space + 1);
            }
            let mut end = i - 1;
            while end >= 2 && code(font, &chars[end - 2..]) {
                end -= 2;
            }
            // A single character wider than the row still has to go somewhere.
            let end = if end == 0 { i } else { end };
            return (end, end);
        }
        if chars.get(i) == Some(&' ') {
            space = i;
        }
    }
    (i, i)
}

/// The rows of `text`. Each row starts with the colour codes still open from the row before, so
/// rows can be drawn on their own.
pub(crate) fn rows(font: &BitmapFont, text: &str, scale: f32, max: f32) -> Vec<String> {
    let mut rows = Vec::new();
    let mut open = Vec::new();
    for part in text.strip_suffix('\n').unwrap_or(text).split('\n') {
        let mut push = |row: &str| {
            let mut line: String = open.iter().flat_map(|c| ['`', *c]).collect();
            line.push_str(row);
            font.walk(row, |step| match step {
                TextStep::Push(c) => open.push(c),
                TextStep::Pop => {
                    open.pop();
                }
                _ => {}
            });
            rows.push(line);
        };
        if font.text_width(part, scale) <= max {
            push(part);
            continue;
        }
        let chars: Vec<char> = part.chars().collect();
        let mut rest = &chars[..];
        while !rest.is_empty() {
            let (end, next) = row_end(font, rest, scale, max);
            push(&rest[..end].iter().collect::<String>());
            rest = &rest[next..];
        }
    }
    rows
}

/// The console's messages broken into rows, redone only when they or the window change.
#[derive(Default)]
pub(crate) struct ConsoleRows {
    pub rows: Vec<String>,
    source: Vec<String>,
    size: [u32; 2],
}

impl ConsoleRows {
    /// The console's text size and row width in `world_hud::draw`: 36 high from x 16, ending
    /// before the scroll bar at 1371 (both in the 1536 x 1152 layout).
    fn wrap(res: &Resources, [w, h]: [u32; 2], line: &str) -> Vec<String> {
        let (font, scale) = res.font(36. * h as f32 / 1152.);
        rows(font, line, scale, 1352. * w as f32 / 1536.)
    }
    pub fn resize(&mut self, res: &Resources, log: &[String], size: [u32; 2]) {
        if self.size != size || self.source != log {
            self.size = size;
            self.source = log.to_vec();
            self.rows = log.iter().flat_map(|line| Self::wrap(res, size, line)).collect();
        }
    }
    /// Takes the log after a message was added and returns how many rows that message has.
    pub fn added(&mut self, res: &Resources, log: &[String]) -> usize {
        if self.size[0] == 0 {
            return 1;
        }
        self.resize(res, log, self.size);
        log.last().map_or(0, |line| Self::wrap(res, self.size, line).len())
    }
}

#[cfg(test)]
#[path = "text_wrap_tests.rs"]
mod tests;
