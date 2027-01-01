use super::*;

/// All words here are harmless and made up.
fn covered(text: &str, pattern: &str) -> String {
    SwearFilter::with(true, &[], &[pattern]).written(text, std::time::Duration::ZERO)
}

fn is_symbols(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|c| SYMBOLS.contains(&c))
}

#[test]
fn patterns_are_covered_inside_words_and_in_any_case() {
    assert_eq!(covered("a Turnip, turnips", "TURNIP"), "a @!#?@!, @!#?@!s");
    assert_eq!(covered("turni", "TURNIP"), "turni");
    // The next search starts behind the covered part.
    assert_eq!(covered("aaaaa", "AA"), "@!@!a");
}

#[test]
fn colour_codes_neither_hide_a_pattern_nor_change() {
    assert_eq!(covered("`2tu`4rnip``!", "TURNIP"), "`2@!`4#?@!``!");
    // The letter of a colour code is no part of a word.
    assert_eq!(covered("`turnip", "TURNIP"), "`turnip");
    assert_eq!(covered("turnip`", "TURNIP"), "@!#?@!`");
}

#[test]
fn a_dot_is_any_letter_and_a_space_also_the_end() {
    assert_eq!(covered("tur-nip turnip", "TUR.NIP"), "@!#?@!# turnip");
    assert_eq!(covered("big yam", "YAM "), "big @!#");
    assert_eq!(covered("yams yam pie", "YAM "), "yams @!#?pie");
    // The original compares the lengths first.
    assert_eq!(covered("yam", "YAM "), "yam");
    assert_eq!(covered("yam", "YAM."), "yam");
}

#[test]
fn a_covered_letter_of_several_bytes_leaves_valid_text() {
    assert_eq!(covered("tur\u{e9}nip", "TUR..NIP"), "@!#?@!#?");
    assert!(covered("tur\u{e9}", "TUR.").starts_with("@!#?"));
}

#[test]
fn listed_words_need_spaces_around_them_once() {
    let filter = SwearFilter::with(true, &["turnip"], &[]);
    let text = filter.received("`2Tur`4nip turnip turnips", true);
    // Found in the text without colours, but replaced in the coloured one.
    assert!(text.starts_with("`2Tur`4nip "));
    let (first, second) = (&text[11..17], &text[18..24]);
    assert!(is_symbols(first), "{text}");
    assert_eq!(first, second);
    assert!(text.ends_with('s'));
    for other in ["turnips", "turnip!", "<turnip>"] {
        assert_eq!(filter.received(other, true), other);
    }
    assert_eq!(filter.received("turnip", false), "turnip");
}

#[test]
fn numbers_are_never_looked_up() {
    let filter = SwearFilter::with(true, &["123", "", "1b"], &[]);
    assert_eq!(filter.sent("123  "), ("123  ".into(), false));
    assert!(filter.sent("1b").1);
}

#[test]
fn the_setting_counts_for_shown_but_not_for_sent_texts() {
    let off = SwearFilter::with(false, &["turnip"], &["YAM"]);
    assert_eq!(off.received("turnip yam", true), "turnip yam");
    assert_eq!(off.written("yam", std::time::Duration::ZERO), "yam");
    let (sent, found) = off.sent("a turnip yam");
    assert!(found && is_symbols(&sent[2..8]) && sent.ends_with(" yam"), "{sent}");
    let unset = SwearFilter::default();
    assert_eq!(unset.received("turnip yam", true), "turnip yam");
    assert_eq!(unset.sent("turnip"), ("turnip".into(), false));
}

#[test]
fn received_patterns_use_the_four_symbols_in_order() {
    let filter = SwearFilter::with(true, &[], &["YAM"]);
    for _ in 0..20 {
        let text = filter.received("yam", true);
        assert!("@!#?@!".contains(&text), "{text}");
    }
}

#[test]
fn only_tagged_channels_are_no_system_messages() {
    for text in ["CP:0_PL:0_OID:_CT:[W]_ <Ada> hi", "CT:[MSG]_x", "CT:[BC]_x", "CT:[GC]_x"] {
        assert!(!is_system(text.as_bytes()), "{text}");
    }
    for text in ["", "hello", "CT:", "CT:[S]_x", "CT:[NEW]_x", "CP:0_PL:0_OID:_player_chat=hi"] {
        assert!(is_system(text.as_bytes()), "{text}");
    }
}

#[test]
fn pattern_files_and_flags_are_read() {
    assert_eq!(patterns(b"YAM\r\n\nTURNIP \n"), [b"YAM".to_vec(), b"TURNIP ".to_vec()]);
    assert!(database_enabled("Other: 'false'\nEnableSQLChatFilter: 'true'\n"));
    assert!(!database_enabled("EnableSQLChatFilter: 'false'\nOther: 'true'\n"));
    assert!(!database_enabled(""));
}

/// A row with the kind and the bytes of every column.
fn cell(columns: &[(u8, &[u8])]) -> Vec<u8> {
    let kinds = columns.iter().map(|c| c.0);
    let record: Vec<u8> = [columns.len() as u8 + 1]
        .into_iter()
        .chain(kinds)
        .chain(columns.iter().flat_map(|c| c.1.iter().copied()))
        .collect();
    [vec![record.len() as u8, 1], record].concat()
}

fn raw(kind: u8, value: &[u8]) -> (u8, &[u8]) {
    (kind, value)
}

fn text(value: &str) -> (u8, &[u8]) {
    (13 + 2 * value.len() as u8, value.as_bytes())
}

/// A page of 512 bytes. `last` is the last child of an inner page.
fn page(header: usize, cells: &[Vec<u8>], last: Option<u32>) -> Vec<u8> {
    let mut page = vec![0; 512];
    page[header] = if last.is_some() { 5 } else { 13 };
    page[header + 4] = cells.len() as u8;
    let mut pointer = header + 8;
    if let Some(last) = last {
        page[pointer..pointer + 4].copy_from_slice(&last.to_be_bytes());
        pointer += 4;
    }
    let mut end = 512;
    for cell in cells {
        end -= cell.len();
        page[end..end + cell.len()].copy_from_slice(cell);
        page[pointer..pointer + 2].copy_from_slice(&(end as u16).to_be_bytes());
        pointer += 2;
    }
    page
}

fn database() -> Vec<u8> {
    let schema = [
        cell(&[text("index"), text("words"), text("words"), raw(1, &[4]), text("x")]),
        cell(&[text("table"), text("words"), text("words"), raw(1, &[2]), text("x")]),
    ];
    let word = |word| cell(&[raw(8, &[]), text(word), text("en")]);
    let mut first = page(100, &schema, None);
    first[..16].copy_from_slice(b"SQLite format 3\0");
    first[16..18].copy_from_slice(&512u16.to_be_bytes());
    // An inner cell: the child page and its largest row number.
    let inner = page(0, &[vec![0, 0, 0, 3, 1]], Some(4));
    [first, inner, page(0, &[word("Turnip"), word("yam")], None), page(0, &[word("leek")], None)].concat()
}

#[test]
fn words_are_read_from_every_page_of_the_table() {
    let words = database_words(&database()).unwrap();
    let expected = ["turnip", "yam", "leek"].map(|word| word.as_bytes().to_vec());
    assert_eq!(words, HashSet::from(expected));
}

#[test]
fn damaged_databases_do_no_harm() {
    let good = database();
    assert!(database_words(b"").is_none());
    assert!(database_words(&good[1..]).is_none());
    for length in (0..good.len()).step_by(7) {
        database_words(&good[..length]);
    }
    for at in 0..good.len() {
        let mut bad = good.clone();
        bad[at] = 0xff;
        database_words(&bad);
    }
    // An inner page that leads to itself ends.
    let mut round = good;
    round[512 + 8..512 + 12].copy_from_slice(&2u32.to_be_bytes());
    database_words(&round);
}

/// Prints no words; without the installed game there is nothing to check.
#[test]
fn the_installed_database_is_read_completely() {
    let Some(path) = crate::storage::game_files(DATABASE).next() else { return };
    let words = database_words(&std::fs::read(path).unwrap()).unwrap();
    assert!(words.len() > 1000, "{} words", words.len());
}

#[test]
fn a_sign_keeps_its_symbols_while_it_is_shown() {
    let filter = SwearFilter::with(true, &[], &["YAM"]);
    let at = |ms| filter.written("yam", std::time::Duration::from_millis(ms));
    assert_eq!(at(5), at(5));
    assert_ne!(at(0), at(1));
}
