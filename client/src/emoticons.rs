//! Emoticon codes such as `(wl)` in chat, which become pictures of the game's fonts.
//!
//! 5.63: `OnEmoticonDataChanged` 140559e90, `SetEmoticonMappings` 140cfe210 and
//! `ConvertTextToEmoticon` 140cfc7a0. The table comes only from the server (its format is
//! confirmed by a live 5.59 capture); without it the codes stay text. The rules for reading
//! and replacing are from 5.43 (140281480, 14127fbe0).

/// More than the live table's entries, so that a broken one stays harmless.
const MAX_ENTRIES: usize = 512;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Emoticons {
    /// The code and its picture. One picture may have several codes, separated by commas.
    codes: Vec<(String, String, bool)>,
}

impl Emoticons {
    /// `code|picture|allowed` entries separated by `&`. "allowed" only limits what a player
    /// may type, not what is shown.
    pub fn set(&mut self, table: &str) {
        self.codes.clear();
        for entry in table.split('&').take(MAX_ENTRIES) {
            let mut fields = entry.split('|');
            let (Some(names), Some(picture), Some(allowed)) = (fields.next(), fields.next(), fields.next())
            else {
                continue;
            };
            if picture.is_empty() {
                continue;
            }
            let allowed = allowed.trim().parse::<i32>().is_ok_and(|n| n != 0);
            for name in names.split(',').filter(|name| !name.is_empty()) {
                self.codes.push((name.into(), picture.into(), allowed));
            }
        }
    }

    /// The text with every known code replaced by its picture.
    pub fn convert(&self, text: &str) -> String {
        self.replace(text, false)
    }
    /// What an input field shows of the text in it: only the pictures this player may use
    /// (`InputTextRenderComponent`, 5.43). The text itself keeps its codes.
    pub fn typed(&self, text: &str) -> String {
        self.replace(text, true)
    }
    fn replace(&self, text: &str, only_allowed: bool) -> String {
        // Every live code is in brackets, but nothing in the original requires it.
        let mut out = text.to_owned();
        for (code, picture, allowed) in &self.codes {
            if (*allowed || !only_allowed) && out.contains(code.as_str()) {
                out = out.replace(code.as_str(), picture);
            }
        }
        out
    }
}

#[cfg(test)]
#[path = "emoticons_tests.rs"]
mod tests;
