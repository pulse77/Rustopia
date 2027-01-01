//! The swear filter over chat, the console, broadcasts and what players write on blocks.
//!
//! It has two steps (5.63 `SwearFilterIfEnabled` 14056d350 and the in-place 14056d510):
//! 1. `ChatFilterManager::CheckMessage` 14060fa90 (in place 1406105a0) looks up whole words in
//!    the database `GameData/Localization/file.db` of the installed game.
//! 2. `SwearFilter` 140682dc0 (in place 140683960) looks for patterns anywhere in the text. They
//!    come from the download `Profanity_Filter_Update.dat`, or else from a list inside the program.
//!
//! No words are kept in this repository. Those of the program can be put, one per line, in
//! `swear_words.txt` in this client's own folder.
use std::collections::{BTreeSet, HashSet};
use std::hash::{BuildHasher, Hasher, RandomState};
use std::sync::OnceLock;

const DATABASE: &str = "GameData/Localization/file.db";
const FLAGS: &str = "GameData/Configs/FeatureEnableFlags.yaml";
const DOWNLOADED_PATTERNS: &str = "Profanity_Filter_Update.dat";
const OWN_PATTERNS: &str = "swear_words.txt";
/// The last pattern inside the program: it keeps players from imitating the server's fields.
const BAR: &[u8] = b"|";
/// What a pattern is covered with, in this order from a random start (5.63 140681100).
const COVER: &[u8; 4] = b"@!#?";
/// A word of the database is covered with a random piece of a fixed row of these.
const SYMBOLS: &[u8; 5] = b"#*?@!";
/// The length of that row; longer words stay.
const SYMBOL_ROW: usize = 101;
/// Added to a sent chat text that had a word of the database in it (5.63 1416681d8).
pub const FOUND_FLAG: &str = "\n|[FT##]|1";

#[derive(Debug, Default, PartialEq)]
pub struct Words {
    /// Whole words in lower case.
    listed: HashSet<Vec<u8>>,
    /// In upper case. `.` stands for any letter, a space also for the end of the text.
    patterns: Vec<Vec<u8>>,
}

impl Words {
    /// Those of the installed game, read once.
    fn installed() -> &'static Self {
        static WORDS: OnceLock<Words> = OnceLock::new();
        WORDS.get_or_init(|| {
            let read = |name: &str| std::fs::read(crate::storage::game_files(name).next()?).ok();
            let mut words = Self::default();
            if read(FLAGS).is_some_and(|flags| database_enabled(&String::from_utf8_lossy(&flags))) {
                words.listed = read(DATABASE).and_then(|bytes| database_words(&bytes)).unwrap_or_default();
            }
            words.patterns = match read(DOWNLOADED_PATTERNS).filter(|file| !file.is_empty()) {
                Some(file) => patterns(&file),
                None => {
                    let own = std::fs::read(crate::storage::root().join(OWN_PATTERNS)).unwrap_or_default();
                    patterns(&own).into_iter().chain([BAR.to_vec()]).collect()
                }
            };
            words
        })
    }

    /// CheckMessage: covers every listed word, also where it is a part of others. A word counts
    /// only when it stands between spaces somewhere. Returns whether there was one.
    fn cover_listed(&self, text: &mut [u8]) -> bool {
        let plain = strip_colors(text).to_ascii_lowercase();
        let words: BTreeSet<&[u8]> = plain
            .split(|c| *c == b' ')
            .filter(|word| !word.iter().all(u8::is_ascii_digit) && self.listed.contains(*word))
            .collect();
        for word in &words {
            if word.len() <= SYMBOL_ROW {
                let symbols: Vec<u8> = word.iter().map(|_| SYMBOLS[random(SYMBOLS.len())]).collect();
                replace_insensitive(text, word, &symbols);
            }
        }
        !words.is_empty()
    }

    fn cover_patterns(&self, text: &mut [u8], start: impl Fn() -> usize) {
        for pattern in &self.patterns {
            cover_pattern(text, pattern, &start);
        }
    }
}

/// The filter of one connection. It does nothing until [`Self::set`] was called.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SwearFilter {
    enabled: bool,
    words: Option<&'static Words>,
}

impl SwearFilter {
    /// Follows the setting `swearFilter`. A change counts for texts that arrive from then on.
    pub fn set(&mut self, enabled: bool) {
        self.enabled = enabled;
        self.words.get_or_insert_with(Words::installed);
    }

    #[cfg(test)]
    pub fn with(enabled: bool, listed: &[&str], patterns: &[&str]) -> Self {
        let words = Words {
            listed: listed.iter().map(|word| word.as_bytes().to_vec()).collect(),
            patterns: patterns.iter().map(|word| word.as_bytes().to_vec()).collect(),
        };
        Self { enabled, words: Some(&*Box::leak(Box::new(words))) }
    }

    /// A text the server sent. `listed` is false where the original skips the database: for
    /// system messages, and for a moderator (5.63 140612790).
    pub fn received(&self, text: &str, listed: bool) -> String {
        self.cover(text, listed, || random(COVER.len()))
    }

    /// What a player wrote on a block. The symbols are new whenever the text is shown again, and
    /// stay while it is: `shown` is when it came up.
    pub fn written(&self, text: &str, shown: std::time::Duration) -> String {
        self.cover(text, false, || shown.as_millis() as usize % COVER.len())
    }

    fn cover(&self, text: &str, listed: bool, start: impl Fn() -> usize) -> String {
        let Some(words) = self.words.filter(|_| self.enabled) else { return text.into() };
        let mut bytes = text.as_bytes().to_vec();
        if listed {
            words.cover_listed(&mut bytes);
        }
        words.cover_patterns(&mut bytes, start);
        String::from_utf8_lossy(&bytes).into_owned()
    }

    /// Chat the player sends, and whether a word was found. Only the database is used here, and
    /// the setting does not matter (5.63 `OnGamePressEnter` 14070dbf0).
    pub fn sent(&self, text: &str) -> (String, bool) {
        let mut bytes = text.as_bytes().to_vec();
        let found = self.words.is_some_and(|words| words.cover_listed(&mut bytes));
        (String::from_utf8_lossy(&bytes).into_owned(), found)
    }
}

/// Whether a message is of the system channel: tagged `CT:[S]`, with no tag or an unknown one
/// (`GetChatSetting`, 5.63 14067cc40; the tags are from 5.43 140caec30).
pub fn is_system(message: &[u8]) -> bool {
    let Some(at) = message.windows(3).position(|tag| tag == b"CT:") else { return true };
    let tag = message.get(at + 4..).unwrap_or_default().split(|c| *c == b']').next().unwrap_or_default();
    !matches!(tag, b"BC" | b"CB" | b"SB" | b"W" | b"MSG" | b"FC" | b"GC")
}

fn random(below: usize) -> usize {
    // Every `RandomState` has other keys.
    (RandomState::new().build_hasher().finish() % below as u64) as usize
}

/// The text without colour codes (5.63 140d13130).
fn strip_colors(text: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    let mut bytes = text.iter();
    while let Some(c) = bytes.next() {
        if *c == b'`' {
            bytes.next();
        } else {
            out.push(*c);
        }
    }
    out
}

/// StringReplaceInsensitive (5.63 1404b7390) for a replacement of the same length.
fn replace_insensitive(text: &mut [u8], word: &[u8], with: &[u8]) {
    let mut at = 0;
    while let Some(part) = text.get_mut(at..at + word.len()).filter(|part| !part.is_empty()) {
        if part.eq_ignore_ascii_case(word) {
            part.copy_from_slice(with);
            at += word.len();
        } else {
            at += 1;
        }
    }
}

/// ReplaceSwear (5.63 140681100): covers the pattern wherever it is, over colour codes.
fn cover_pattern(text: &mut [u8], pattern: &[u8], start: impl Fn() -> usize) {
    if pattern.is_empty() || text.len() < pattern.len() {
        return;
    }
    let mut at = 0;
    while at < text.len() {
        if text[at] == b'`' {
            at += 2;
        } else if matches_at(text, at, pattern) {
            cover_at(text, at, pattern.len(), start());
            at += pattern.len();
        } else {
            at += 1;
        }
    }
}

/// The first place from `at` on that is no colour code.
fn skip_colors(text: &[u8], mut at: usize) -> usize {
    while text.get(at) == Some(&b'`') {
        at += 2;
    }
    at
}

fn matches_at(text: &[u8], mut at: usize, pattern: &[u8]) -> bool {
    pattern.iter().all(|wanted| {
        at = skip_colors(text, at) + 1;
        match text.get(at - 1) {
            Some(c) => *wanted == b'.' || c.to_ascii_uppercase() == *wanted,
            None => *wanted == b' ',
        }
    })
}

fn cover_at(text: &mut [u8], mut at: usize, count: usize, start: usize) {
    for n in start..start + count {
        at = skip_colors(text, at);
        if let Some(c) = text.get_mut(at) {
            *c = COVER[n % COVER.len()];
        }
        at += 1;
    }
}

/// One pattern per line.
fn patterns(file: &[u8]) -> Vec<Vec<u8>> {
    file.split(|c| *c == b'\n')
        .map(|line| line.strip_suffix(b"\r").unwrap_or(line).to_vec())
        .filter(|line| !line.is_empty())
        .collect()
}

/// `EnableSQLChatFilter` of the feature flags (5.63 `ChatFilterManager::Init`, string 1415ffee0).
fn database_enabled(flags: &str) -> bool {
    flags
        .lines()
        .find_map(|line| line.strip_prefix("EnableSQLChatFilter:"))
        .is_some_and(|value| value.trim().trim_matches(['\'', '"']).eq_ignore_ascii_case("true"))
}

/// The words of the table `words`, whose second column holds them.
fn database_words(bytes: &[u8]) -> Option<HashSet<Vec<u8>>> {
    let database = Database::open(bytes)?;
    // The schema on page 1: type, name, table name, first page, SQL.
    let schema = database.rows(1);
    let table = schema.iter().find(|row| row.len() > 3 && row[0] == b"table" && row[1] == b"words")?;
    let rows = database.rows(number(table[3]));
    Some(rows.iter().filter_map(|row| row.get(1)).map(|word| word.to_ascii_lowercase()).collect())
}

/// Just enough of the SQLite file format (<https://sqlite.org/fileformat.html>) to read the
/// texts of a small table. Rows that do not fit in a page are left out.
struct Database<'a> {
    bytes: &'a [u8],
    page: usize,
    /// The bytes of a page that hold content.
    usable: usize,
}

type Row<'a> = Vec<&'a [u8]>;

impl<'a> Database<'a> {
    fn open(bytes: &'a [u8]) -> Option<Self> {
        if !bytes.starts_with(b"SQLite format 3\0") {
            return None;
        }
        let page = match number(bytes.get(16..18)?) {
            1 => 65536,
            page => page,
        };
        let usable = page.checked_sub(usize::from(*bytes.get(20)?))?;
        (usable >= 480).then_some(Self { bytes, page, usable })
    }

    /// The rows of the table whose tree starts at page `root`. Damaged pages are left out.
    fn rows(&self, root: usize) -> Vec<Row<'a>> {
        let mut rows = Vec::new();
        let mut pages = vec![root];
        // No page is used twice, so more visits than pages mean a damaged file.
        for _ in 0..self.bytes.len() / self.page {
            let Some(page) = pages.pop() else { break };
            self.read_page(page, &mut pages, &mut rows);
        }
        rows
    }

    fn read_page(&self, index: usize, pages: &mut Vec<usize>, rows: &mut Vec<Row<'a>>) -> Option<()> {
        let start = index.checked_sub(1)?.checked_mul(self.page)?;
        let page = self.bytes.get(start..start.checked_add(self.page)?)?;
        // The first page starts with the header of the file.
        let header = if index == 1 { 100 } else { 0 };
        let inner = match page[header] {
            5 => true,
            13 => false,
            _ => return None,
        };
        let cells = header + if inner { 12 } else { 8 };
        for cell in 0..number(&page[header + 3..header + 5]) {
            let at = number(page.get(cells + cell * 2..cells + cell * 2 + 2)?);
            if inner {
                pages.push(number(page.get(at..at + 4)?));
            } else {
                rows.extend(self.row(page, at));
            }
        }
        if inner {
            pages.push(number(&page[header + 8..header + 12]));
        }
        Some(())
    }

    fn row(&self, page: &'a [u8], mut at: usize) -> Option<Row<'a>> {
        let size = varint(page, &mut at)?;
        let _row_id = varint(page, &mut at)?;
        if size > self.usable - 35 {
            return None;
        }
        let record = page.get(at..at + size)?;
        let mut head = 0;
        let mut body = varint(record, &mut head)?;
        let end = body;
        let mut row = Vec::new();
        while head < end {
            let length = match varint(record, &mut head)? {
                kind @ 1..=4 => kind,
                5 => 6,
                6 | 7 => 8,
                kind => kind.saturating_sub(12) / 2,
            };
            let next = body.checked_add(length)?;
            row.push(record.get(body..next)?);
            body = next;
        }
        Some(row)
    }
}

/// A big-endian number.
fn number(bytes: &[u8]) -> usize {
    bytes.iter().fold(0, |n, byte| n << 8 | usize::from(*byte))
}

/// Seven bits per byte, the highest first; a ninth byte counts in full.
fn varint(bytes: &[u8], at: &mut usize) -> Option<usize> {
    let mut value = 0;
    for n in 0..9 {
        let byte = usize::from(*bytes.get(*at)?);
        *at += 1;
        if n == 8 {
            return Some(value << 8 | byte);
        }
        value = value << 7 | byte & 0x7f;
        if byte < 0x80 {
            break;
        }
    }
    Some(value)
}

#[cfg(test)]
#[path = "swear_filter_tests.rs"]
mod tests;
