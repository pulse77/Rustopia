//! Windows 2.994 GenericDialog records and opt-in captured modern 5.59 forms.
//! Provenance: docs/research/dialog-research/static-records.md and docs/archive/5.59/5.59-packets/
//! 20261014T225447848Z-pid24316/dialogs-and-locks.md. Limits are rewrite policy.
#[derive(Debug, Clone, PartialEq)]
pub enum Record {
    Label {
        big: bool,
        text: String,
        center: bool,
        icon: Option<u16>,
    },
    Textbox {
        text: String,
        center: bool,
    },
    /// 5.63 `add_smalltext` (`140734970`): the textbox builder fitted to 27 lines per screen
    /// instead of the 20 of `add_textbox` (`140734110`).
    SmallText {
        text: String,
        center: bool,
    },
    /// 5.63 `add_rating_item` entity (`rating_item|NAME`); index into `Dialog::ratings`.
    /// Draws nothing itself; submit serializes it at this position.
    Rating(usize),
    /// One rating icon button (5.43 `AddRatingItem` 140d84b40). Clicking selects `value`
    /// locally (`RatingComponent::OnButtonSelected`: selectedRating = index + 1).
    RatingStar {
        rating: usize,
        value: i32,
    },
    Input(usize),
    Checkbox(usize),
    Spacer {
        big: bool,
    },
    Button {
        name: String,
        text: String,
    },
    /// Explicitly dispatched by the caller; parsing/rendering never opens a URL.
    Link {
        name: String,
        text: String,
        action: LinkTarget,
        image: Option<String>,
    },
    Image {
        path: String,
        caption: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct LinkTarget {
    pub command: String,
    pub target: String,
    pub confirmation: String,
}

// Captured image-only controls carry identifiers rather than text. Use readable
// fallback captions without exposing protocol route strings as UI labels.
fn modern_caption(value: &str) -> String {
    let known = match value {
        "open_personlize_profile" => Some("Personalize Profile"),
        "set_online_status" => Some("Online Status"),
        "wardrobe_customization" => Some("Wardrobe"),
        "seed_diary_customization" => Some("Seed Diary"),
        "notebook_edit" => Some("Notebook"),
        "goals" => Some("Goals and Quests"),
        "bonus" => Some("Daily Bonus"),
        "my_worlds" => Some("My Worlds"),
        "alist" => Some("Achievements"),
        "emojis" => Some("Growmojis"),
        "title_edit" => Some("Title"),
        "trade_scan" => Some("Trade-Scan"),
        "pets" => Some("Battle Pets"),
        "wrench_customization" => Some("Wrench Customization"),
        "open_worldlock_storage" => Some("World Lock Bank"),
        "banner" => Some("News"),
        _ => None,
    };
    if let Some(label) = known {
        return label.into();
    }
    let value = value.strip_prefix("gazette_").unwrap_or(value);
    let value = value.rsplit('/').next().unwrap_or(value);
    let mut label = String::new();
    let mut uppercase = true;
    let mut previous_lowercase = false;
    for ch in value.chars() {
        if matches!(ch, '_' | '-') {
            label.push(' ');
            uppercase = true;
            previous_lowercase = false;
            continue;
        }
        if ch.is_uppercase() && previous_lowercase {
            label.push(' ');
        }
        if uppercase {
            label.extend(ch.to_uppercase());
        } else {
            label.push(ch);
        }
        uppercase = false;
        previous_lowercase = ch.is_lowercase();
    }
    label
}

/// 5.63 GenericDialogMenuAddScrollContent (`14073a2b0`) command vocabulary with the minimum
/// field count (command included) each branch checks before building its control. A short
/// record logs "Error with ... parms" and is skipped; a command outside this list matches
/// no branch and is skipped too. Commands that read field 1 without a count check get 2:
/// native reads past the record there, which the rewrite does not reproduce.
/// `add_checkbox` reads its initial-state field 3 without checking it, so it gets 4.
/// Provenance: docs/research/5.63-audit/ui.md.
fn modern_min_fields(command: &str) -> Option<usize> {
    Some(match command {
        "add_quick_exit" | "disable_resize" | "set_survey_enabled" | "add_custom_break"
        | "start_custom_tabs" | "end_custom_tabs" | "reset_placement_x" | "embed_data" => 1,
        "set_default_color" | "add_spacer" | "add_layout_spacer" | "set_border_color"
        | "set_bg_color" | "max_checks" | "min_checks" | "set_labelXMult" | "add_popup_name"
        | "add_seed_color_icons" | "text_scaling_string" | "add_custom_button"
        | "add_entity_animation" | "add_custom_image" | "add_custom_margin"
        | "set_custom_spacing" | "set_custom_start" | "add_custom_spacer" => 2,
        "add_searchable_item_list" | "add_rating_item" | "add_textbox" | "add_smalltext"
        | "add_custom_textbox" | "add_smalltext_forced" | "add_player_picker"
        | "add_adwatch_button" | "dud_checkbox" | "add_custom_label" => 3,
        "add_image" | "add_label" | "add_inline_label" | "add_label_with_counter"
        | "add_clock" | "add_smalltext_forced_alpha" | "add_item_picker"
        | "add_community_button" | "add_button" | "add_inner_image_label_button"
        | "add_small_font_button" | "end_dialog" | "add_checkbox" => 4,
        "add_label_with_icon" | "add_achieve" | "add_achieve_button" | "add_player_info"
        | "add_player_info_small" | "add_progress_bar" | "add_fish_info"
        | "add_confirm_item_picker" | "add_iap_button" | "add_text_input"
        | "add_text_input_password" => 5,
        "add_label_with_icon_button" | "add_label_with_ele_icon" | "add_cmmnty_toptoday_bttn"
        | "add_cmmnty_toptotal_bttn" | "add_cmmnty_toprated_bttn" | "add_url_button"
        | "add_image_button" | "add_embedded_url_button" | "add_text_box_input"
        | "add_button_with_icon" => 6,
        "add_label_with_icon_button_list" | "add_checkicon" => 7,
        "add_dual_layer_icon_label" | "add_achieve_custom" | "add_achieve_custom_btn" => 8,
        "add_friend_image_label_button" => 10,
        "add_textured_progress_bar" => 13,
        "add_textured_progress_bar_with_icon" => 15,
        _ => return None,
    })
}

/// 5.63 commands that only change layout or decoration and add no submitted value or click
/// action. The rewrite keeps them as presentation directives.
fn modern_presentation_only(command: &str) -> bool {
    matches!(
        command,
        "add_image"
            | "add_custom_image"
            | "add_progress_bar"
            | "add_textured_progress_bar"
            | "add_textured_progress_bar_with_icon"
            | "add_layout_spacer"
            | "add_custom_spacer"
            | "disable_resize"
            | "set_border_color"
            | "set_bg_color"
            | "set_labelXMult"
            | "text_scaling_string"
            | "start_custom_tabs"
            | "end_custom_tabs"
            | "set_custom_start"
            | "reset_placement_x"
            | "add_entity_animation"
            | "max_checks"
            | "min_checks"
            | "add_custom_margin"
            | "set_custom_spacing"
            | "add_custom_break"
            | "set_survey_enabled"
    )
}

/// End-dialog names the 5.63 button callback (`140742f30`) special-cases on OK
/// (`buttonClicked|button_ok`) and, for the first six, on Cancel
/// (`buttonClicked|button_cancel`). `login_page_rules_ui` instead stores
/// `user_accepted_rules` and calls `OnRulesAccepted`; `login_prompts.rs` lets only the player's
/// own click do that. The legacy profile refuses all of them.
const SPECIAL_RETURN_DIALOGS: [&str; 8] = [
    "give_ring",
    "check_ring",
    "crime_edit",
    "prezgob",
    "surgery",
    "mpsuperhero",
    "dialog_growpedia",
    "login_page_rules_ui",
];

/// 5.43 `RatingComponent`: `maxRating` (default 5) and `selectedRating` (from
/// `defaultRating`, default -1), plus the item IDs drawn for selected/unselected icons.
#[derive(Debug, Clone, PartialEq)]
pub struct Rating {
    pub name: String,
    pub max: i32,
    pub selected: i32,
    pub selected_icon: Option<u16>,
    pub unselected_icon: Option<u16>,
}

/// MSVC `atoi`/`StringToInt` as the native builders read numeric fields: optional leading
/// whitespace and sign, then digits; anything else yields 0.
fn native_int(value: &str) -> i64 {
    let value = value.trim_start();
    let (sign, digits) = match value.as_bytes().first() {
        Some(b'-') => (-1, &value[1..]),
        Some(b'+') => (1, &value[1..]),
        _ => (1, value),
    };
    let mut number: i64 = 0;
    for byte in digits.bytes().take_while(u8::is_ascii_digit) {
        number = number.saturating_mul(10).saturating_add(i64::from(byte - b'0'));
    }
    sign * number.min(i64::from(i32::MAX))
}

/// Item icon IDs: native looks the ID up with `GetItemByIDSafe` and draws nothing for 0 or
/// an out-of-range ID.
fn icon_id(value: &str) -> Option<u16> {
    u16::try_from(native_int(value)).ok().filter(|id| *id != 0)
}

/// NamedParameterMap(`;`, `:`) lookup used by the rating and searchable-list builders.
fn named_param<'a>(params: &'a str, key: &str) -> Option<&'a str> {
    params
        .split(';')
        .filter_map(|pair| pair.split_once(':'))
        .find(|(name, _)| *name == key)
        .map(|(_, value)| value)
}

/// `sprintf(format, args...)` for the `%s`/`%d` conversions the label-button lists use.
fn native_format(format: &str, args: &[String]) -> String {
    let mut output = String::new();
    let mut args = args.iter();
    let mut chars = format.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '%' {
            output.push(ch);
            continue;
        }
        match chars.next() {
            Some('%') => output.push('%'),
            Some('s' | 'd' | 'i' | 'u') => {
                output.push_str(args.next().map(String::as_str).unwrap_or(""))
            }
            Some(other) => {
                output.push('%');
                output.push(other);
            }
            None => output.push('%'),
        }
    }
    output
}

/// Text packet a GenericDialog link route sends (5.63 OnSelect; 5.43 GenericDialogMenuOnSelect
/// 140d93ba0 :32560-32868). The target (`urlPrompt`) is StringTokenize'd on "/":
/// - OPENSTORE (140744bd6): 1 token -> `item|t0`; otherwise `item|t0` + `selection|t1`.
/// - OPENCOMMUNITY (140744ea0): 1 token -> `type|t0`; 2 tokens -> `category|t1[3..]` when t1
///   starts with "cat", else `selection|t1`; 3 tokens -> `category|t1[3..]` + `selection|t2`;
///   any other count sends nothing.
/// - OPENSURVEY (140744dee): `action|survey`.
pub fn link_packet(command: &str, target: &str) -> Option<String> {
    let tokens: Vec<&str> = target.split('/').collect();
    let clean = |value: &str| !value.contains(['\n', '\r', '|', '\0']);
    if !tokens.iter().all(|token| clean(token)) {
        return None;
    }
    let category = |token: &str| token.get(3..).unwrap_or("").to_owned();
    match (command, tokens.as_slice()) {
        ("OPENSURVEY", _) => Some("action|survey\n".into()),
        ("OPENSTORE", [item]) => Some(format!("action|storenavigate\nitem|{item}\n")),
        ("OPENSTORE", [item, selection, ..]) => Some(format!(
            "action|storenavigate\nitem|{item}\nselection|{selection}\n"
        )),
        ("OPENCOMMUNITY", [kind]) => Some(format!("action|communitytabs\ntype|{kind}\n")),
        ("OPENCOMMUNITY", [kind, second]) if second.starts_with("cat") => Some(format!(
            "action|communitytabs\ntype|{kind}\ncategory|{}\n",
            category(second)
        )),
        ("OPENCOMMUNITY", [kind, second]) => Some(format!(
            "action|communitytabs\ntype|{kind}\nselection|{second}\n"
        )),
        ("OPENCOMMUNITY", [kind, second, third]) => Some(format!(
            "action|communitytabs\ntype|{kind}\ncategory|{}\nselection|{third}\n",
            category(second)
        )),
        _ => None,
    }
}

/// Rewrite policy: bound the records a single list command may expand into.
const MAX_LIST_RECORDS: usize = 1024;

#[derive(Debug, Clone, PartialEq)]
pub struct Checkbox {
    pub name: String,
    pub label: String,
    pub checked: bool,
}

#[derive(Clone, PartialEq)]
pub struct Input {
    pub name: String,
    pub label: String,
    pub value: String,
    pub max_length: usize,
    pub password: bool,
}
impl std::fmt::Debug for Input {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Input")
            .field("name", &self.name)
            .field("label", &self.label)
            .field("value", &self.display_value())
            .field("max_length", &self.max_length)
            .field("password", &self.password)
            .finish()
    }
}
impl Input {
    pub fn display_value(&self) -> String {
        if self.password {
            "*".repeat(self.value.len())
        } else {
            self.value.clone()
        }
    }
    pub fn append(&mut self, text: &str) {
        for byte in text.bytes().filter(|b| (0x20..=0x7e).contains(b)) {
            if self.value.len() >= self.max_length {
                break;
            }
            self.value.push(char::from(byte));
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Dialog {
    pub name: String,
    pub records: Vec<Record>,
    pub inputs: Vec<Input>,
    pub checkboxes: Vec<Checkbox>,
    pub cancel: String,
    pub ok: String,
    pub quick_exit: bool,
    pub store: bool,
    /// The shop page itself; `records` keep only its routes.
    pub shop: Option<Box<crate::store::Store>>,
    pub popup_name: Option<String>,
    /// Set when this is the Daily Reward screen.
    pub daily: Option<Box<crate::daily_reward::DailyReward>>,
    /// Modern presentation directives retained alongside actionable records.
    pub presentation: Vec<String>,
    /// The pictures its input fields show.
    pub emoticons: crate::emoticons::Emoticons,
    /// Goes over what is typed here, except for moderators.
    pub swear: Option<crate::swear_filter::SwearFilter>,
    /// Modern records 5.63 skips: unknown commands and records below the branch's
    /// field minimum. Kept for diagnostics only.
    pub ignored: Vec<String>,
    /// 5.63 `add_rating_item` state, referenced by `Record::Rating`/`Record::RatingStar`.
    pub ratings: Vec<Rating>,
    embedded: String,
    picker_fields: Vec<(usize, String)>,
    picker: Option<usize>,
    optional_inputs: Vec<usize>,
    /// Item icons drawn on button records (record index, item ID).
    button_icons: Vec<(usize, u16)>,
    /// `add_checkicon` entries in `checkboxes` (checkbox index, item ID).
    checkbox_icons: Vec<(usize, u16)>,
    /// `add_text_box_input` entries in `inputs` (input index, visible lines).
    multiline_inputs: Vec<(usize, usize)>,
    /// `add_searchable_item_list` entries and their lists (filtered by typed text).
    search_entries: Vec<SearchEntry>,
    search_lists: Vec<SearchList>,
    /// `add_confirm_item_picker` buttons (record index, ConfirmMsg).
    confirm_pickers: Vec<(usize, String)>,
    /// An item picked through a confirmation picker, waiting for Yes!/No! (record, item).
    confirming: Option<(usize, u16)>,
    modern: bool,
}

/// One `add_searchable_item_list` button (5.43 SearchableItemListComponent::ListItem).
#[derive(Debug, Clone, PartialEq)]
struct SearchEntry {
    list: usize,
    record: usize,
    name: String,
}

/// 5.43 SearchableItemListComponent: the search input it reads, its `resultLimit` and the
/// "No item names match" record shown when nothing matches.
#[derive(Debug, Clone, PartialEq)]
struct SearchList {
    input: String,
    limit: usize,
    empty_record: usize,
}
impl Dialog {
    /// `add_smalltext_forced` shows its text with emoticons, then once more with the codes.
    pub fn show_emoticons(&mut self, emoticons: &crate::emoticons::Emoticons) {
        if !self.inputs.is_empty() {
            self.emoticons = emoticons.clone();
        }
        if !self.presentation.iter().any(|line| line.starts_with("add_smalltext_forced|")) {
            return;
        }
        for record in &mut self.records {
            if let Record::Textbox { text, .. } = record {
                let half = text.len() / 2;
                if let (Some(first), Some(rest)) = (text.get(..half), text.get(half..))
                    && rest.strip_prefix(' ') == Some(first)
                {
                    *text = format!("{} {first}", emoticons.convert(first));
                }
            }
        }
    }
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        Self::parse_for_profile(bytes, crate::protocol::ProtocolVersion::Legacy2994)
    }
    pub fn parse_for_profile(
        bytes: &[u8],
        profile: crate::protocol::ProtocolVersion,
    ) -> Result<Self, String> {
        Self::parse_with_items(bytes, profile, &|_| None)
    }
    /// Parse with an item-name lookup (the session's item database): label-button lists and
    /// searchable lists show `ItemInfo::GetBaseName`, approximated by the items.dat name
    /// (5.43 GetBaseName 140c8ffd0 also has a hard-coded table for flag-0x800 items that is
    /// not reproduced). Without a name the entry reads "Item N".
    pub fn parse_with_items(
        bytes: &[u8],
        profile: crate::protocol::ProtocolVersion,
        item_name: &dyn Fn(u16) -> Option<String>,
    ) -> Result<Self, String> {
        let name_of = |value: &str| {
            icon_id(value)
                .and_then(item_name)
                .unwrap_or_else(|| format!("Item {}", native_int(value)))
        };
        let modern = profile == crate::protocol::ProtocolVersion::Modern562;
        if bytes.len() > 65536 {
            return Err("dialog exceeds reconstruction size limit".into());
        }
        let text = std::str::from_utf8(bytes)
            .map_err(|_| "dialog text is not UTF-8")?
            .replace('\r', "");
        let text = if modern {
            text.trim_start_matches('\u{feff}')
        } else {
            &text
        };
        let mut dialog = Self {
            name: String::new(),
            records: Vec::new(),
            inputs: Vec::new(),
            checkboxes: Vec::new(),
            cancel: String::new(),
            ok: String::new(),
            quick_exit: false,
            store: false,
            shop: None,
            popup_name: None,
            presentation: Vec::new(),
            emoticons: Default::default(),
            swear: None,
            ignored: Vec::new(),
            ratings: Vec::new(),
            embedded: String::new(),
            picker_fields: Vec::new(),
            picker: None,
            optional_inputs: Vec::new(),
            button_icons: Vec::new(),
            checkbox_icons: Vec::new(),
            multiline_inputs: Vec::new(),
            search_entries: Vec::new(),
            search_lists: Vec::new(),
            confirm_pickers: Vec::new(),
            confirming: None,
            daily: None,
            modern,
        };
        let mut color = "`$";
        let mut ended = false;
        for (index, line) in text.split('\n').filter(|line| !line.is_empty()).enumerate() {
            if index >= 256 {
                return Err("dialog exceeds reconstruction record limit".into());
            }
            let fields: Vec<_> = line.split('|').collect();
            let colored = |value: &str| format!("{color}{value}``");
            // The builders of text boxes, small text, labels and achievements turn <CR> into a
            // new line (5.43 AddTextBox 140d866f0, AddTextBoxSmall 140d86ff0, AddLabel 140d7a430,
            // AddCustomTextBox 140d6f7a0, AddAchieve 140d68ac0 and others; 5.63 text box 140734110).
            let lines = |value: &str| colored(value).replace("<CR>", "\n");
            if modern {
                match modern_min_fields(fields[0]) {
                    Some(min) if fields.len() >= min => {}
                    _ => {
                        dialog.ignored.push(line.into());
                        continue;
                    }
                }
                if modern_presentation_only(fields[0]) {
                    dialog.presentation.push(line.into());
                    continue;
                }
            }
            match fields[0] {
                "set_default_color" if fields.len() >= 2 => color = fields[1],
                "add_label" | "add_label_with_icon" if fields.len() >= 4 => {
                    let icon = if fields[0] == "add_label_with_icon" && modern {
                        // 5.63 reads the ID with StringToInt; a bad ID draws no icon.
                        icon_id(fields[4])
                    } else if fields[0] == "add_label_with_icon" {
                        Some(
                            fields
                                .get(4)
                                .ok_or("icon label missing item ID")?
                                .parse::<u16>()
                                .map_err(|_| "invalid dialog icon ID")?,
                        )
                    } else {
                        None
                    };
                    dialog.records.push(Record::Label {
                        big: fields[1] == "big",
                        text: lines(fields[2]),
                        center: fields[3] == "center",
                        icon,
                    });
                }
                "add_textbox" if fields.len() >= 3 => dialog.records.push(Record::Textbox {
                    text: lines(fields[1]),
                    center: fields[2] == "center",
                }),
                "add_text_input" | "add_text_input_password" if fields.len() >= 5 => {
                    let max_length = if modern {
                        // 5.63 reads the length with StringToInt and never fails the dialog;
                        // the 4096 cap stays as rewrite policy.
                        native_int(fields[4]).clamp(0, 4096) as usize
                    } else {
                        fields[4]
                            .parse::<usize>()
                            .map_err(|_| "invalid dialog input length")?
                    };
                    if modern && dialog.inputs.len() >= 32 {
                        dialog.ignored.push(line.into());
                        continue;
                    }
                    if max_length > 4096 || dialog.inputs.len() >= 32 {
                        return Err("dialog input exceeds reconstruction limit".into());
                    }
                    let mut input = Input {
                        name: fields[1].into(),
                        label: colored(fields[2]),
                        value: String::new(),
                        max_length,
                        password: fields[0] == "add_text_input_password",
                    };
                    // Native paste truncates bytes before printable-ASCII filtering.
                    input.value.extend(
                        fields[3]
                            .bytes()
                            .take(max_length)
                            .filter(|b| (0x20..=0x7e).contains(b))
                            .map(char::from),
                    );
                    dialog.records.push(Record::Input(dialog.inputs.len()));
                    dialog.inputs.push(input);
                }
                "embed_data" if fields.len() >= 2 || modern => {
                    for field in &fields[1..] {
                        dialog.embedded.push_str(field);
                        dialog.embedded.push('|');
                    }
                    dialog.embedded.push('\n');
                }
                "add_checkbox" if fields.len() >= 4 => {
                    if dialog.checkboxes.len() >= 32 {
                        if modern {
                            dialog.ignored.push(line.into());
                            continue;
                        }
                        return Err("dialog checkbox exceeds reconstruction limit".into());
                    }
                    dialog
                        .records
                        .push(Record::Checkbox(dialog.checkboxes.len()));
                    dialog.checkboxes.push(Checkbox {
                        name: fields[1].into(),
                        label: colored(fields[2]),
                        // Windows1401f34a4 compares the initial string to literal "0".
                        checked: fields[3] != "0",
                    });
                }
                // 5.63 1407404e8 dud_checkbox: the add_checkbox builder with its last flag 0
                // (5.43 AddCheckbox 140d6c070 param_9, passed on to CreateCheckbox; its effect
                // is unrecovered). The entity is still `input_checkbox|NAME`, so it submits
                // NAME|0/1 like a checkbox. Field 3 is optional here (min 3): absent = off.
                "dud_checkbox" if modern => {
                    if dialog.checkboxes.len() >= 32 {
                        dialog.ignored.push(line.into());
                        continue;
                    }
                    dialog
                        .records
                        .push(Record::Checkbox(dialog.checkboxes.len()));
                    dialog.checkboxes.push(Checkbox {
                        name: fields[1].into(),
                        label: colored(fields[2]),
                        checked: fields.get(3).is_some_and(|value| *value != "0"),
                    });
                    dialog.presentation.push(line.into());
                }
                // 5.63 140740118 add_checkicon -> 5.43 AddButtonIcon 140d6a110 with checkicon=1:
                // name 1, text 2, frame flags 3, item 4, count 5, checked 6. The entity is
                // `input_checkicon|NAME`; OnCheckboxToggle flips it (alpha 1.0 / 0.3) and submit
                // sends NAME|0/1 (5.43 SendGenericDialogResultsToServer input_checkicon branch).
                "add_checkicon" if modern => {
                    if dialog.checkboxes.len() >= 32 {
                        dialog.ignored.push(line.into());
                        continue;
                    }
                    let index = dialog.checkboxes.len();
                    if let Some(id) = icon_id(fields[4]) {
                        dialog.checkbox_icons.push((index, id));
                    }
                    dialog.records.push(Record::Checkbox(index));
                    dialog.checkboxes.push(Checkbox {
                        name: fields[1].into(),
                        label: colored(fields[2]),
                        // AddButtonIcon takes a bool; the dispatcher's conversion is unread.
                        checked: native_int(fields[6]) != 0,
                    });
                    dialog.presentation.push(line.into());
                }
                // 5.63 14074107e add_button_with_icon -> AddButtonIcon with checkicon=0: entity
                // `_button_NAME`, so a click sends buttonClicked|NAME (OnSelect generic _button_
                // path, 5.43 :32351). Text containing END_LIST/END_ROW only closes the icon row.
                "add_button_with_icon" if modern => {
                    if fields[2].contains("END_LIST") || fields[2].contains("END_ROW") {
                        dialog.presentation.push(line.into());
                        continue;
                    }
                    let index = dialog.records.len();
                    if let Some(id) = icon_id(fields[4]) {
                        dialog.button_icons.push((index, id));
                    }
                    dialog.records.push(Record::Button {
                        name: fields[1].into(),
                        text: colored(fields[2]),
                    });
                    dialog.presentation.push(line.into());
                }
                // 5.63 14074089a add_text_box_input -> 5.43 AddTextBoxInput 140d86ba0:
                // name 1, label 2, text 3, max length 4, visible lines 5. Entity
                // `multi_input_string|NAME`; submit replaces | with [ and newlines with <CR>.
                "add_text_box_input" if modern => {
                    if dialog.inputs.len() >= 32 {
                        dialog.ignored.push(line.into());
                        continue;
                    }
                    let max_length = native_int(fields[4]).clamp(0, 4096) as usize;
                    let lines = native_int(fields[5]).clamp(1, 16) as usize;
                    let index = dialog.inputs.len();
                    let mut input = Input {
                        name: fields[1].into(),
                        label: colored(fields[2]),
                        value: String::new(),
                        max_length,
                        password: false,
                    };
                    input.value.extend(
                        fields[3]
                            .replace("<CR>", "\n")
                            .chars()
                            .filter(|c| *c == '\n' || (' '..='~').contains(c))
                            .take(max_length),
                    );
                    dialog.multiline_inputs.push((index, lines));
                    dialog.records.push(Record::Input(index));
                    dialog.inputs.push(input);
                }
                // 5.63 14073c3e3 add_label_with_ele_icon: add_label fields plus the item icon
                // (field 4); the element field 5 is kept as presentation.
                // 5.63 14073b1f9 add_label_with_counter -> 5.43 AddLabelWithCounter 140d80550:
                // a label whose counter tracks a `multi_input_string|` field; the counter
                // fields stay presentation.
                "add_label_with_ele_icon" | "add_label_with_counter" if modern => {
                    dialog.records.push(Record::Label {
                        big: fields[1] == "big",
                        text: colored(fields[2]),
                        center: fields[3] == "center",
                        icon: if fields[0] == "add_label_with_ele_icon" {
                            icon_id(fields[4])
                        } else {
                            None
                        },
                    });
                    dialog.presentation.push(line.into());
                }
                // 5.63 14073be29 -> 5.43 AddLabelButton 140d7b490: size 1, text 2, alignment 3,
                // item icon 4, button name 5. A click sends buttonClicked|NAME.
                "add_label_with_icon_button" if modern => {
                    let index = dialog.records.len();
                    if let Some(id) = icon_id(fields[4]) {
                        dialog.button_icons.push((index, id));
                    }
                    dialog.records.push(Record::Button {
                        name: fields[5].into(),
                        text: colored(fields[2]),
                    });
                    dialog.presentation.push(line.into());
                }
                // 5.63 14073c1da -> 5.43 AddLabelButtonList 140d7c240: size 1, format 2,
                // alignment 3, button-name prefix 4, list kind 5, comma list 6. Each group of
                // values becomes an AddLabelButton named prefix + first value, its text
                // sprintf(format, item name, rest...). Kinds name their group fields
                // (itemID_itemAmount, itemID_itemAmount_worldObj, mapIndex_vendPrice_wl_count).
                "add_label_with_icon_button_list" if modern => {
                    let kind = fields[5];
                    let group = kind.split('_').count().max(1);
                    let item_kind = kind.starts_with("itemID");
                    let values: Vec<_> = fields[6].split(',').collect();
                    for chunk in values.chunks(group) {
                        if chunk.len() < group || dialog.records.len() >= MAX_LIST_RECORDS {
                            break;
                        }
                        let id = icon_id(chunk[0]);
                        if item_kind && id.is_none() {
                            // GetItemByIDSafe failed: native skips the entry.
                            continue;
                        }
                        // The native first argument is ItemInfo::GetBaseName (see
                        // `parse_with_items`).
                        let mut args = vec![if item_kind {
                            name_of(chunk[0])
                        } else {
                            chunk[0].to_owned()
                        }];
                        args.extend(chunk[1..].iter().map(|value| (*value).to_owned()));
                        let index = dialog.records.len();
                        let icon = if kind == "itemID_iconID" {
                            icon_id(chunk[1])
                        } else if item_kind {
                            id
                        } else {
                            None
                        };
                        if let Some(icon) = icon {
                            dialog.button_icons.push((index, icon));
                        }
                        dialog.records.push(Record::Button {
                            name: format!("{}{}", fields[4], chunk[0]),
                            text: colored(&native_format(fields[2], &args)),
                        });
                    }
                    dialog.presentation.push(line.into());
                }
                // 5.63 14073b4be -> 5.43 AddSearchableItemList 140d85a40: item list 1
                // ("id,count,..."), parameters 2 (listType, resultLimit, ...), search input
                // name 3 (an existing `input_string|` field). Entries are buttons named
                // searchableItemListButton_ID_COUNT_INDEX; a click sends buttonClicked|that name
                // and closes the dialog (OnSelect SearchableListEntity, 5.43 :32440; 5.63
                // 1407454e2). 5.43 SearchableItemListComponent::UpdateFilteredList 140bf19f0
                // (userDefined source): case-insensitive substring of the item name in the
                // search text, at most `resultLimit` matches, else "No item names match this
                // criteria!" (string also in 5.63 at 1415fbfda). The filter itself is 5.43 only,
                // unverified in 5.63; the allItems source (whole catalog search) is not built.
                "add_searchable_item_list" if modern => {
                    let limit = named_param(fields[2], "resultLimit")
                        .map(native_int)
                        .filter(|limit| *limit > 0)
                        .map_or(usize::MAX, |limit| limit as usize);
                    let list = dialog.search_lists.len();
                    let values: Vec<_> = fields[1].split(',').collect();
                    for (index, pair) in values.chunks(2).enumerate() {
                        if pair.len() < 2 || dialog.records.len() >= MAX_LIST_RECORDS {
                            break;
                        }
                        let (id, count) = (native_int(pair[0]), native_int(pair[1]));
                        let record = dialog.records.len();
                        if let Some(icon) = icon_id(pair[0]) {
                            dialog.button_icons.push((record, icon));
                        }
                        let name = name_of(pair[0]);
                        let text = if count > 1 {
                            format!("{name} x{count}")
                        } else {
                            name.clone()
                        };
                        dialog.search_entries.push(SearchEntry { list, record, name });
                        dialog.records.push(Record::Button {
                            name: format!("searchableItemListButton_{id}_{count}_{index}"),
                            text: colored(&text),
                        });
                    }
                    dialog.search_lists.push(SearchList {
                        input: fields[3].into(),
                        limit,
                        empty_record: dialog.records.len(),
                    });
                    dialog.records.push(Record::Textbox {
                        text: "`4No item names match this criteria!``".into(),
                        center: false,
                    });
                    dialog.presentation.push(line.into());
                }
                // 5.63 14073b6b4 -> 5.43 AddRatingItem 140d84b40: name 1, parameters 2
                // (maxRating default 5, defaultRating default -1, selectedIcons,
                // unSelectedIcons). Submit sends rating_item|NAME|selected.
                "add_rating_item" if modern => {
                    let params = fields[2];
                    let max = named_param(params, "maxRating")
                        .map_or(5, native_int)
                        .clamp(0, 10) as i32;
                    let first_icon = |key| {
                        named_param(params, key)
                            .and_then(|list| list.split(',').next())
                            .and_then(icon_id)
                    };
                    let rating = dialog.ratings.len();
                    dialog.ratings.push(Rating {
                        name: fields[1].into(),
                        max,
                        selected: named_param(params, "defaultRating")
                            .map_or(-1, |value| native_int(value) as i32),
                        selected_icon: first_icon("selectedIcons"),
                        unselected_icon: first_icon("unSelectedIcons"),
                    });
                    dialog.records.push(Record::Rating(rating));
                    for value in 1..=max {
                        dialog.records.push(Record::RatingStar { rating, value });
                    }
                    dialog.presentation.push(line.into());
                }
                // 5.63 14073b742 -> 5.43 AddSeedColourIcons 140d85d40(item ID): the item's
                // seed colour icons, drawn here as the item icon.
                "add_seed_color_icons" if modern => {
                    dialog.records.push(Record::Label {
                        big: false,
                        text: String::new(),
                        center: false,
                        icon: icon_id(fields[1]),
                    });
                    dialog.presentation.push(line.into());
                }
                // 5.63 add_achieve 14073c58e / add_achieve_button 14073c78d -> builder 140716750
                // (5.43 AddAchieve 140d68ac0): title 1, description 2, alignment 3,
                // achievement ID 4 (atoi; icon from SetupEntityIconFromAchievementID), and for
                // the button form an optional field 5 stored as the entity's `params`. The
                // button entity is "_button_" + toString(ID) (140716f7b), and OnSelect appends
                // "|params_" + params when set (5.63 140745577), so a click sends
                // buttonClicked|ID or buttonClicked|ID|params_FIELD5. The achievement icon is
                // not drawn.
                "add_achieve" | "add_achieve_button" if modern => {
                    let center = fields[3] == "center";
                    if fields[0] == "add_achieve_button" {
                        let mut name = native_int(fields[4]).to_string();
                        if let Some(params) = fields.get(5).filter(|p| !p.is_empty()) {
                            name.push_str("|params_");
                            name.push_str(params);
                        }
                        dialog.records.push(Record::Button {
                            name,
                            text: lines(fields[1]),
                        });
                    } else {
                        dialog.records.push(Record::Label {
                            big: false,
                            text: lines(fields[1]),
                            center,
                            icon: None,
                        });
                    }
                    dialog.records.push(Record::Textbox {
                        text: lines(fields[2]),
                        center,
                    });
                    dialog.presentation.push(line.into());
                }
                // 5.63 add_achieve_custom 14073c9ef / add_achieve_custom_btn 14073cc0b -> builder
                // 140715a70 (5.43 AddAchieve 140d67f20): title 1, description 2, alignment 3,
                // ID 4, icon texture 5, icon frame (6, 7), optional params 8. The button form
                // names its entity "_button_" + ID like add_achieve_button (5.43 :2553); whether
                // 140715a70 also sets `params` was not traced. The texture icon is not drawn.
                "add_achieve_custom" | "add_achieve_custom_btn" if modern => {
                    let center = fields[3] == "center";
                    if fields[0] == "add_achieve_custom_btn" {
                        dialog.records.push(Record::Button {
                            name: native_int(fields[4]).to_string(),
                            text: lines(fields[1]),
                        });
                    } else {
                        dialog.records.push(Record::Label {
                            big: false,
                            text: lines(fields[1]),
                            center,
                            icon: None,
                        });
                    }
                    dialog.records.push(Record::Textbox {
                        text: lines(fields[2]),
                        center,
                    });
                    dialog.presentation.push(line.into());
                }
                // 5.63 14073cfb5/14073dbac -> 5.43 AddPlayerInfoSmall 140d81f20 and AddFishInfo
                // 140d72db0 (name, level, xp, xp max): "Level N (a/b)" like add_player_info.
                "add_player_info_small" | "add_fish_info" if modern => {
                    dialog.records.push(Record::Label {
                        big: false,
                        text: colored(fields[1]),
                        center: false,
                        icon: None,
                    });
                    dialog.records.push(Record::Textbox {
                        text: format!("Level {}   ({}/{})", fields[2], fields[3], fields[4]),
                        center: false,
                    });
                    dialog.presentation.push(line.into());
                }
                // 5.63 14073dff8 -> builder 14071d250 (5.43 AddCustomTextBox 140d6f7a0): text 1,
                // NamedParameterMap 2 (alignment, alpha, ...). Drawn as a textbox.
                "add_custom_textbox" if modern => {
                    dialog.records.push(Record::Textbox {
                        text: lines(fields[1]),
                        center: fields[2].contains("center"),
                    });
                    dialog.presentation.push(line.into());
                }
                // 5.63 add_clock 14073e099 -> builder 140734d90 (5.43 AddTextClock 140d87450):
                // text 1 (<CR> -> newline), font 2 (unused by the builder), alignment 3,
                // optional params 4. It is a 27-lines-per-screen text box (0x14158bbc4, like
                // add_smalltext) named `_clock_`; only the pet-battle code (5.63 140830a80, 5.43
                // ClientPvpCardBattle) rewrites `_clock_`, so in a generic dialog it is static.
                "add_clock" if modern => {
                    dialog.records.push(Record::SmallText {
                        text: colored(fields[1]).replace("<CR>", "\n"),
                        center: fields[3] == "center",
                    });
                    dialog.presentation.push(line.into());
                }
                // 5.63 14073e7a4 -> 5.43 AddItemPickerWithConfirmation 140d7a260: name 1,
                // text 2, title 3, confirmation (`ConfirmMsg`) 4. Picking an item opens the
                // confirmation (5.43 ItemPickWithConfirmOnPlayerClicked 140dced90; 5.63 near
                // 14077bf73 builds the "Yes!" button): Yes! appends `name|id` to embed_data and
                // submits (ConfirmOK), No! submits the dialog without it (ConfirmCancel, 5.63
                // 14077a5c0 -> 140748b70).
                "add_confirm_item_picker" if modern => {
                    if fields[1].is_empty() {
                        dialog.ignored.push(line.into());
                        continue;
                    }
                    dialog
                        .confirm_pickers
                        .push((dialog.records.len(), fields[4].into()));
                    dialog.picker_fields.push((dialog.records.len(), fields[1].into()));
                    dialog.records.push(Record::Button {
                        name: String::new(),
                        text: colored(fields[2]),
                    });
                    dialog.presentation.push(line.into());
                }
                // 5.63 14073f27c/14073ee6c/14073f05e -> 5.43 AddSmallFontButton 140d85f90,
                // AddInnerImageLabelButton 140d787f0, AddFriendImageLabelButton 140d73da0: each
                // names its entity "_button_" + field 1, so a click sends buttonClicked|NAME.
                // Their images and small-font layout are not reconstructed.
                "add_small_font_button"
                | "add_inner_image_label_button"
                | "add_friend_image_label_button"
                    if modern =>
                {
                    dialog.records.push(Record::Button {
                        name: fields[1].into(),
                        text: colored(fields[2]).replace("<CR>", "\n"),
                    });
                    dialog.presentation.push(line.into());
                }
                // Community, IAP and ad-watch buttons open features the rewrite does not
                // have (community tabs, the platform store, rewarded ads). 5.43 AddIapButton
                // 140d75270 names its entity `_button_iap_NAME`; AddADWatchButton 140d67b10
                // starts an ad. They are drawn as links whose command the runtime reports as
                // not recovered, so a click sends nothing (no-op).
                "add_community_button"
                | "add_cmmnty_toptoday_bttn"
                | "add_cmmnty_toptotal_bttn"
                | "add_cmmnty_toprated_bttn"
                | "add_iap_button"
                | "add_adwatch_button"
                    if modern =>
                {
                    let command = match fields[0] {
                        "add_iap_button" => "IAP",
                        "add_adwatch_button" => "ADWATCH",
                        _ => "COMMUNITY",
                    };
                    dialog.records.push(Record::Link {
                        name: fields[1].into(),
                        text: colored(fields[2]),
                        action: LinkTarget {
                            command: command.into(),
                            target: fields[1].into(),
                            confirmation: String::new(),
                        },
                        image: None,
                    });
                    dialog.presentation.push(line.into());
                }
                // 5.63 14073fea6 add_embedded_url_button: add_url_button's fields with the
                // `embedded_url` property (in-game web view). An http(s) target uses the same
                // confirmed URL route; anything else is a no-op link.
                "add_embedded_url_button" if modern => {
                    let url = fields[4];
                    let is_url = url.starts_with("https://") || url.starts_with("http://");
                    dialog.records.push(Record::Link {
                        name: fields[1].into(),
                        text: colored(fields[2]),
                        action: LinkTarget {
                            command: if is_url { "URL" } else { "EMBEDDED_URL" }.into(),
                            target: url.into(),
                            confirmation: fields[5].into(),
                        },
                        image: None,
                    });
                    dialog.presentation.push(line.into());
                }
                "add_quick_exit" => dialog.quick_exit = true,
                "add_dual_layer_icon_label" if modern => {
                    dialog.records.push(Record::Textbox {
                        text: lines(fields[2]),
                        center: false,
                    });
                    dialog.presentation.push(line.into());
                }
                "add_popup_name" if modern => {
                    dialog.popup_name = Some(fields[1].into());
                }
                // 5.63 add_smalltext (14073de97) and add_smalltext_forced (14073e210):
                // text 1, alignment 2 ("center" or left). The forced variant's
                // optional field 3 is kept as presentation. add_smalltext uses the
                // 27-lines-per-screen builder 140734970; add_smalltext_forced (14071e850)
                // calls the 20-line textbox builder 140734110.
                "add_smalltext" if modern => dialog.records.push(Record::SmallText {
                    text: lines(fields[1]),
                    center: fields[2] == "center",
                }),
                // 14071e850 then rewrites the coloured text as
                // EmoticonUtils::ConvertTextToEmoticon(text) + " " + text (GetInstance 14044a5b0,
                // convert 140cfc7a0, append 1401b3f20; same as 5.43 AddEmoticonText 140d70cb0).
                // `show_emoticons` converts the first half once the dialog opens.
                "add_smalltext_forced" if modern => {
                    let text = lines(fields[1]);
                    dialog.records.push(Record::Textbox {
                        text: format!("{text} {text}"),
                        center: fields[2] == "center",
                    });
                    dialog.presentation.push(line.into());
                }
                // 5.63 14073e368: text 1, alpha 2 (float), alignment 3.
                "add_smalltext_forced_alpha" if modern => {
                    dialog.records.push(Record::Textbox {
                        text: lines(fields[1]),
                        center: fields[3] == "center",
                    });
                    dialog.presentation.push(line.into());
                }
                // 5.63 14073af2e: add_label's size/text/alignment plus an integer field 4
                // whose meaning is open; it is kept as presentation.
                "add_inline_label" if modern => {
                    dialog.records.push(Record::Label {
                        big: fields[1] == "big",
                        text: lines(fields[2]),
                        center: fields[3] == "center",
                        icon: None,
                    });
                    dialog.presentation.push(line.into());
                }
                "add_player_info" if modern && fields.len() >= 5 => {
                    dialog.records.push(Record::Label {
                        big: true,
                        text: colored(fields[1]),
                        center: false,
                        icon: None,
                    });
                    dialog.records.push(Record::Textbox {
                        text: format!("Level {}   ({}/{})", fields[2], fields[3], fields[4]),
                        center: false,
                    });
                    dialog.presentation.push(line.into());
                }
                "add_player_picker" if modern && fields.len() >= 3 => {
                    if dialog.inputs.len() >= 32 {
                        return Err("dialog input exceeds reconstruction limit".into());
                    }
                    let index = dialog.inputs.len();
                    dialog.optional_inputs.push(index);
                    dialog.inputs.push(Input {
                        name: fields[1].into(),
                        label: colored(fields[2]),
                        value: String::new(),
                        max_length: 10,
                        password: false,
                    });
                    dialog.records.push(Record::Input(index));
                }
                "add_custom_label" if modern && fields.len() >= 3 => {
                    if fields[2].starts_with("target:alist;")
                        && let Some(Record::Button { name, text }) = dialog.records.last_mut()
                        && name == "alist"
                    {
                        text.push(' ');
                        text.push_str(fields[1]);
                    } else {
                        dialog.records.push(Record::Textbox {
                            text: lines(fields[1]),
                            center: false,
                        });
                    }
                    dialog.presentation.push(line.into());
                }
                "add_custom_button" if modern => {
                    let label = modern_caption(fields[1]);
                    dialog.records.push(Record::Button {
                        name: fields[1].into(),
                        text: colored(&label),
                    });
                    dialog.presentation.push(line.into());
                }
                "add_image_button" if modern && fields.len() >= 5 => {
                    let command = fields[4];
                    let target = fields.get(5).copied().unwrap_or("");
                    if command.is_empty() {
                        dialog.records.push(Record::Image {
                            path: fields[2].into(),
                            caption: modern_caption(fields[1]),
                        });
                    } else {
                        let (command, target, confirmation) =
                            if command.starts_with("https://") || command.starts_with("http://") {
                                ("URL", command, target)
                            } else {
                                (command, target, "")
                            };
                        let label = modern_caption(if command == "URL" || target.is_empty() {
                            fields[1]
                        } else {
                            target
                        });
                        dialog.records.push(Record::Link {
                            name: fields[1].into(),
                            text: colored(&label),
                            action: LinkTarget {
                                command: command.into(),
                                target: target.into(),
                                confirmation: confirmation.into(),
                            },
                            image: Some(fields[2].into()),
                        });
                    }
                }
                "add_url_button" if modern && fields.len() >= 6 => {
                    let command = fields[4];
                    let target = fields[5];
                    let (command, target, confirmation) =
                        if command.starts_with("https://") || command.starts_with("http://") {
                            ("URL", command, target)
                        } else {
                            (command, target, "")
                        };
                    dialog.records.push(Record::Link {
                        name: fields[1].into(),
                        text: colored(fields[2]),
                        action: LinkTarget {
                            command: command.into(),
                            target: target.into(),
                            confirmation: confirmation.into(),
                        },
                        image: None,
                    });
                }
                "add_spacer" if fields.len() >= 2 => {
                    dialog.records.push(Record::Spacer {
                        big: fields[1] == "big",
                    });
                }
                "add_item_picker" if fields.len() >= 3 && !fields[1].is_empty() => {
                    dialog.picker_fields.push((dialog.records.len(), fields[1].into()));
                    dialog.records.push(Record::Button {
                        name: String::new(),
                        text: colored(fields[2]),
                    });
                }
                "add_button" if fields.len() >= 4 => {
                    // Windows1401f0658 ignores the style/options token. URL buttons
                    // have a separate callback; only plain submit buttons are supported.
                    // 5.63 names have no special meaning at build time: the entity is
                    // "_button_" + name and OnSelect strips every "_button_" (see
                    // `button_response`). The legacy profile keeps its strict policy.
                    if !modern && (fields[1].contains("_button_") || fields[1].contains("_url_")) {
                        return Err("special dialog button name is not implemented".into());
                    }
                    dialog.records.push(Record::Button {
                        name: fields[1].into(),
                        text: colored(fields[2]).replace("<CR>", "\n"),
                    });
                }
                "end_dialog" if fields.len() >= 4 => {
                    if ended {
                        return Err("repeated end_dialog is not implemented".into());
                    }
                    // 2.994 1401e8c00 special-cases the first five; 5.63 140742f30 adds
                    // the last three.
                    let refused = !modern && SPECIAL_RETURN_DIALOGS[..5].contains(&fields[1]);
                    if refused {
                        return Err("special dialog return behavior is not implemented".into());
                    }
                    dialog.name = fields[1].into();
                    dialog.cancel = fields[2].into();
                    dialog.ok = fields[3].into();
                    ended = true;
                }
                // 5.63 14073a2b0 skips any record no branch builds (fall-through 140741893),
                // so a modern dialog is never rejected for one line. Legacy keeps the strict
                // 2.994-era rewrite policy.
                _ if modern => dialog.ignored.push(line.into()),
                command => {
                    return Err(format!("unsupported or malformed dialog record: {command}"));
                }
            }
        }
        if !ended {
            return Err("dialog without end_dialog is not implemented".into());
        }
        Ok(dialog)
    }
    pub fn link_target(&self, record: usize) -> Option<&LinkTarget> {
        match self.records.get(record)? {
            Record::Link { action, .. } => Some(action),
            _ => None,
        }
    }
    pub fn is_player_picker(&self, input: usize) -> bool {
        self.optional_inputs.contains(&input)
    }
    /// Item icon drawn on a button record (icon buttons, label-button lists, search lists).
    pub fn record_icon(&self, record: usize) -> Option<u16> {
        self.button_icons
            .iter()
            .find(|(index, _)| *index == record)
            .map(|(_, id)| *id)
    }
    /// Item icon of an `add_checkicon` entry in `checkboxes`.
    pub fn checkbox_icon(&self, checkbox: usize) -> Option<u16> {
        self.checkbox_icons
            .iter()
            .find(|(index, _)| *index == checkbox)
            .map(|(_, id)| *id)
    }
    /// Visible lines of an `add_text_box_input` field; `None` for single-line inputs.
    pub fn input_lines(&self, input: usize) -> Option<usize> {
        self.multiline_inputs
            .iter()
            .find(|(index, _)| *index == input)
            .map(|(_, lines)| *lines)
    }
    /// Every item ID the dialog draws as an icon, for texture preloading. Labels alone are
    /// not enough since icon buttons, check-icons and ratings exist. The runtime preload
    /// (runtime, outside the dialog files) still scans labels only and should switch here.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn icon_ids(&self) -> Vec<u16> {
        let mut ids: Vec<u16> = self
            .records
            .iter()
            .filter_map(|record| match record {
                Record::Label { icon, .. } => *icon,
                _ => None,
            })
            .chain(self.button_icons.iter().map(|(_, id)| *id))
            .chain(self.checkbox_icons.iter().map(|(_, id)| *id))
            .chain(
                self.ratings
                    .iter()
                    .flat_map(|rating| [rating.selected_icon, rating.unselected_icon])
                    .flatten(),
            )
            .collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    }
    /// 5.63 GenericDialogMenuAddScrollContent counts the text inputs it builds and calls
    /// ActivateTextInputEntity on the first (`140740883`, `140740a30`, `140740c14`), so the
    /// first text field has keyboard focus when the dialog opens. Player pickers are a
    /// separate control there (`1407309f0`) and are not counted.
    pub fn initial_focus(&self) -> Option<usize> {
        if !self.modern {
            return None;
        }
        (0..self.inputs.len()).find(|index| !self.optional_inputs.contains(index))
    }
    /// `gazette` and `popup` returns were seen in a retained capture. 5.63 KillGenericDialogMenu
    /// (140746e50) also sends the PvE dialogs, and the first six special dialogs name their
    /// cancel button.
    pub fn cancel_response(&self) -> Option<String> {
        if !self.modern {
            return None;
        }
        match self.name.as_str() {
            name if SPECIAL_RETURN_DIALOGS[..6].contains(&name) => {
                Some(self.response_with_button(Some("button_cancel")))
            }
            "gazette" | "popup" | "pve_respawn" | "pve_dungeon_reward_success"
            | "pve_dungeon_reward_fail" => Some(self.compose("")),
            _ => None,
        }
    }
    /// A value from an `embed_data` record, such as `tilex`/`tiley` on `password_reply`
    /// (see `compose`). `embedded` holds `key|value|\n` lines.
    pub fn embedded_value(&self, key: &str) -> Option<&str> {
        self.embedded.lines().find_map(|line| {
            let (found, value) = line.split_once('|')?;
            (found == key).then(|| value.trim_end_matches('|'))
        })
    }
    /// OnStoreRequest has its own grammar and no end_dialog. This adapter exposes
    /// explicit store routes; it must never submit a generic dialog_return.
    pub fn parse_store_for_profile(
        bytes: &[u8],
        profile: crate::protocol::ProtocolVersion,
    ) -> Result<Self, String> {
        if profile != crate::protocol::ProtocolVersion::Modern562 {
            return Err("store records require the modern protocol profile".into());
        }
        if bytes.len() > 65536 {
            return Err("store exceeds reconstruction size limit".into());
        }
        let text = std::str::from_utf8(bytes).map_err(|_| "store text is not UTF-8")?;
        let mut dialog = Self::parse_for_profile(b"end_dialog|modern_store|Close|", profile)?;
        dialog.store = true;
        dialog.shop = Some(Box::new(crate::store::Store::parse(text.trim_start_matches('\u{feff}'))));
        for (index, line) in text
            .trim_start_matches('\u{feff}')
            .lines()
            .filter(|line| !line.is_empty())
            .enumerate()
        {
            if index >= 256 {
                return Err("store exceeds reconstruction record limit".into());
            }
            let fields: Vec<_> = line.trim_end_matches('\r').split('|').collect();
            match fields[0] {
                "set_description_text" if fields.len() >= 2 => {
                    dialog.records.push(Record::Textbox {
                        text: fields[1].replace("<CR>", "\n"),
                        center: false,
                    })
                }
                // Preserve the selected bundle and overlay parameters in presentation.
                "enable_tabs" | "select_item" if fields.len() >= 2 => {}
                "add_custom_button"
                    if fields.len() >= 3 && fields[1].starts_with("limiterTimeBG_") => {}
                "add_label" if fields.len() >= 3 => dialog.records.push(Record::Textbox {
                    text: fields[1].into(),
                    center: false,
                }),
                "add_banner" if fields.len() >= 2 => dialog.records.push(Record::Image {
                    path: fields[1].into(),
                    caption: "Store".into(),
                }),
                "add_image_button" if fields.len() >= 5 => {
                    let image = Self::parse_for_profile(
                        format!("{line}\nend_dialog|store_image||").as_bytes(),
                        profile,
                    )?;
                    dialog.records.extend(image.records);
                }
                "add_tab_button" if fields.len() >= 4 => dialog.records.push(Record::Link {
                    name: fields[1].into(),
                    text: fields[2].into(),
                    image: Some(fields[3].into()),
                    action: LinkTarget {
                        command: "STORE_TAB".into(),
                        target: fields[1].into(),
                        confirmation: String::new(),
                    },
                }),
                "add_button" if fields.len() >= 8 => {
                    let is_url =
                        fields[4].starts_with("https://") || fields[4].starts_with("http://");
                    let price = native_int(fields[7]);
                    let mut label = fields[2].to_owned();
                    if !is_url && price > 0 {
                        label.push_str(&format!(" ({price} Gems)"));
                    } else if !is_url && price < 0 {
                        label.push_str(&format!(" ({} alternate currency)", price.unsigned_abs()));
                    }
                    dialog.records.push(Record::Link {
                        name: fields[1].into(),
                        text: label,
                        image: Some(fields[3].into()),
                        action: LinkTarget {
                            command: if is_url {
                                "URL"
                            } else {
                                "STORE_ITEM"
                            }
                            .into(),
                            target: if is_url { fields[4] } else { fields[1] }.into(),
                            confirmation: if is_url {
                                "Open the store purchase page?".into()
                            } else {
                                fields[4].replace("<CR>", "\n")
                            },
                        },
                    });
                    if !is_url && !fields[4].is_empty() {
                        dialog.records.push(Record::Textbox {
                            text: fields[4].replace("<CR>", "\n"),
                            center: false,
                        });
                    }
                }
                // 5.63 1407b3110 skips records it does not know and only logs malformed ones.
                _ => {
                    dialog.ignored.push(line.into());
                    continue;
                }
            }
            dialog.presentation.push(line.into());
        }
        Ok(dialog)
    }
    pub fn response(&self) -> String {
        let special = self.modern && SPECIAL_RETURN_DIALOGS[..7].contains(&self.name.as_str());
        self.response_with_button(special.then_some("button_ok"))
    }
    /// Local click handling before any reply: opens an item picker, or selects a rating
    /// icon (5.43 RatingComponent::OnButtonSelected sets selectedRating = index + 1 and
    /// sends nothing). Returns true when the click was consumed locally.
    pub fn open_picker(&mut self, record: usize) -> bool {
        if self.select_rating(record) {
            return true;
        }
        if self.picker_fields.iter().any(|(i, _)| *i == record) {
            self.picker = Some(record);
            return true;
        }
        false
    }
    /// Rating icon click: a purely local selection that leaves the dialog layout (and the
    /// view's scroll) as it is. Returns false when `record` is not a rating icon.
    pub fn select_rating(&mut self, record: usize) -> bool {
        let Some(&Record::RatingStar { rating, value }) = self.records.get(record) else {
            return false;
        };
        if let Some(rating) = self.ratings.get_mut(rating) {
            rating.selected = value;
        }
        true
    }
    pub fn picking_item(&self) -> bool {
        self.picker.is_some()
    }
    /// What the Enter key does: `Some(true)` presses the confirm button, `Some(false)` closes a
    /// dialog that only informs. `None` if the player has to choose a button.
    pub fn enter_submits(&self) -> Option<bool> {
        if self.confirming.is_some() {
            return Some(true);
        }
        if self.picking_item() || self.store || self.shop.is_some() || self.daily.is_some() {
            return None;
        }
        if !self.ok.is_empty() {
            return Some(true);
        }
        let choices = self.records.iter().any(|record| {
            matches!(
                record,
                Record::RatingStar { .. }
                    | Record::Input(_)
                    | Record::Checkbox(_)
                    | Record::Button { .. }
                    | Record::Link { .. }
            )
        });
        (!self.cancel.is_empty() && !choices).then_some(false)
    }
    /// After a pick through `add_confirm_item_picker`: the ConfirmMsg to show with Yes!/No!.
    pub fn confirmation(&self) -> Option<&str> {
        let (record, _) = self.confirming?;
        self.confirm_pickers
            .iter()
            .find(|(index, _)| *index == record)
            .map(|(_, message)| message.as_str())
    }
    /// Item picked while the picker is open. A confirmation picker keeps the dialog and
    /// waits for Yes!/No! (returns None); a plain picker returns its reply right away.
    pub fn pick_item(&mut self, id: u16) -> Option<String> {
        let record = self.picker?;
        if self.confirm_pickers.iter().any(|(index, _)| *index == record) {
            self.picker = None;
            self.confirming = Some((record, id));
            return None;
        }
        self.picker_response(id)
    }
    /// Yes! (ConfirmOK, 5.43 140dcde00) submits with `field|id` in embed_data; No!
    /// (ConfirmCancel, 5.63 14077a5c0) submits the dialog without it.
    pub fn confirm_response(&mut self, accept: bool) -> Option<String> {
        let (record, id) = self.confirming.take()?;
        if !accept {
            return Some(self.compose(""));
        }
        let (_, field) = self.picker_fields.iter().find(|(i, _)| *i == record)?;
        Some(self.compose(&format!("{field}|{id}\n")))
    }
    /// Whether layout shows `record`: searchable-list entries are filtered by the text of
    /// their search input (5.43 UpdateFilteredList 140bf19f0: lower-case substring, stop at
    /// `resultLimit` matches); the "no match" line shows only when nothing matches.
    pub fn record_visible(&self, record: usize) -> bool {
        if let Some((list, info)) = self
            .search_lists
            .iter()
            .enumerate()
            .find(|(_, list)| list.empty_record == record)
        {
            return self.search_matches(list, info).is_empty();
        }
        let Some(entry) = self.search_entries.iter().find(|entry| entry.record == record) else {
            return true;
        };
        self.search_matches(entry.list, &self.search_lists[entry.list])
            .contains(&record)
    }
    fn search_matches(&self, list: usize, info: &SearchList) -> Vec<usize> {
        let query = self
            .inputs
            .iter()
            .find(|input| input.name == info.input)
            .map(|input| input.value.to_lowercase())
            .unwrap_or_default();
        self.search_entries
            .iter()
            .filter(|entry| entry.list == list)
            .filter(|entry| query.is_empty() || entry.name.to_lowercase().contains(&query))
            .take(info.limit)
            .map(|entry| entry.record)
            .collect()
    }
    pub fn back_from_picker(&mut self) -> bool {
        self.picker.take().is_some()
    }
    pub fn picker_response(&self, id: u16) -> Option<String> {
        let record = self.picker?;
        let (_, field) = self.picker_fields.iter().find(|(i, _)| *i == record)?;
        // 5.63 14077a780 appends `field|id` to embed_data through 140739f30 (which adds
        // the "\n"), then 140748b70 -> 140749720 writes header, name, embed_data and only
        // then the inputs.
        Some(self.compose(&format!("{field}|{id}\n")))
    }
    /// Windows1401e8c00 appends buttonClicked to embed_data before input rows.
    pub fn button_response(&self, record: usize) -> Option<String> {
        if self.picking_item() { return None; }
        if self.picker_fields.iter().any(|(i, _)| *i == record) { return None; }
        if !self.record_visible(record) {
            return None;
        }
        let Record::Button { name, .. } = self.records.get(record)? else {
            return None;
        };
        if self.modern {
            // 5.63 OnSelect 140744a4e..: the entity name is "_button_" + name; StringReplace
            // (140d13050) removes every "_button_" before "buttonClicked|" is built.
            let name = format!("_button_{name}").replace("_button_", "");
            return Some(self.response_with_button(Some(&name)));
        }
        Some(self.response_with_button(Some(name)))
    }
    fn response_with_button(&self, button: Option<&str>) -> String {
        // 1401e8c00 supplies LF; 1401e34a4 appends a second LF.
        self.compose(&button.map_or(String::new(), |name| format!("buttonClicked|{name}\n\n")))
    }
    /// Header, dialog name, embed_data plus whatever the click appended to it (button or
    /// picked item), then the controls (5.63 140749720).
    fn compose(&self, appended: &str) -> String {
        let mut text = format!(
            "action|dialog_return\ndialog_name|{}\n{}{appended}",
            self.name, self.embedded
        );
        // Native submit traverses controls in record order, including mixed types.
        for record in &self.records {
            match record {
                Record::Input(index) => {
                    let input = &self.inputs[*index];
                    if self.optional_inputs.contains(index) && input.value.is_empty() {
                        continue;
                    }
                    let lines = self.input_lines(*index).is_some();
                    // 5.63 14074a77e, before "|" is replaced; the mark comes before the field.
                    // Passwords are left alone here on purpose.
                    let filter = self.swear.as_ref().filter(|_| !lines && !input.password);
                    let (value, found) =
                        filter.map_or_else(|| (input.value.clone(), false), |swear| swear.sent(&input.value));
                    if found {
                        text.push_str(crate::swear_filter::FOUND_FLAG);
                    }
                    text.push_str(&input.name);
                    text.push('|');
                    let value = value.replace('|', "[");
                    if lines {
                        // 5.43 multi_input_string branch: "|" -> "[", then "\n" -> "<CR>".
                        text.push_str(&value.replace('\n', "<CR>"));
                    } else {
                        text.push_str(&value);
                    }
                    text.push('\n');
                }
                // 5.43 rating_item branch: "rating_item|" + NAME + "|" + selectedRating.
                Record::Rating(index) => {
                    let rating = &self.ratings[*index];
                    text.push_str(&format!("rating_item|{}|{}\n", rating.name, rating.selected));
                }
                Record::Checkbox(index) => {
                    let checkbox = &self.checkboxes[*index];
                    text.push_str(&checkbox.name);
                    text.push('|');
                    text.push(if checkbox.checked { '1' } else { '0' });
                    text.push('\n');
                }
                _ => {}
            }
        }
        text
    }
}

#[cfg(test)]
#[path = "dialog_modern_tests.rs"]
mod modern_tests;

#[cfg(test)]
#[path = "dialog_builder_tests.rs"]
mod builder_tests;

#[cfg(test)]
#[path = "dialog_link_tests.rs"]
mod link_tests;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_submit_preserves_embedded_delimiters_and_input_order() {
        let mut dialog = Dialog::parse(b"embed_data|itemID|2\nembed_data|extra|x|\nadd_text_input|count|How many?|1|3\nadd_text_input|other||abc|5\nend_dialog|probe_drop|Cancel|Submit\n").unwrap();
        dialog.inputs[0].value = "2|3".into();
        assert_eq!(
            dialog.response(),
            "action|dialog_return\ndialog_name|probe_drop\nitemID|2|\nextra|x||\ncount|2[3\nother|abc\n"
        );
        assert!(!dialog.response().contains("buttonClicked"));
    }
    #[test]
    fn labels_color_icon_and_empty_fields_match_record_grammar() {
        let dialog = Dialog::parse(b"set_default_color|`o\r\nadd_label_with_icon|big|Dirt|center|2|\nadd_label|small||left\nadd_textbox|Text|center|\nadd_quick_exit|\nend_dialog|probe_info||OK|\n").unwrap();
        assert_eq!(
            dialog.records[0],
            Record::Label {
                big: true,
                text: "`oDirt``".into(),
                center: true,
                icon: Some(2)
            }
        );
        assert_eq!(dialog.cancel, "");
        assert!(dialog.quick_exit);
        assert_eq!(
            dialog.response(),
            "action|dialog_return\ndialog_name|probe_info\n"
        );
    }
    #[test]
    fn generic_input_accepts_printable_ascii_not_only_numbers() {
        let mut input = Input {
            name: "count".into(),
            label: String::new(),
            value: String::new(),
            max_length: 3,
            password: false,
        };
        input.append("a|\n2\u{e9}z");
        assert_eq!(input.value, "a|2");
        let dialog = Dialog::parse(b"add_text_input|x||a\x01bc|3\nend_dialog|test||OK").unwrap();
        assert_eq!(dialog.inputs[0].value, "ab");
    }
    #[test]
    fn unsupported_or_unsafe_dialogs_are_rejected_not_partially_submitted() {
        for text in [
            "add_checkbox|x|x\nend_dialog|test||OK",
            "add_label_with_icon|big|x|left\nend_dialog|x||OK",
            "add_text_input|x||1|999999\nend_dialog|x||OK",
            "end_dialog|surgery|Cancel|OK",
            "add_quick_exit",
            "end_dialog|x||OK\nend_dialog|y||OK",
        ] {
            assert!(Dialog::parse(text.as_bytes()).is_err(), "{text}");
        }
        assert!(Dialog::parse(&vec![b'x'; 65537]).is_err());
    }

    #[test]
    fn named_checkboxes_serialize_in_mixed_control_order_with_zero_and_one() {
        let mut dialog = Dialog::parse(b"embed_data|tilex|54\nadd_checkbox|public|Public|0\nadd_text_input|label||Door|20\nadd_checkbox|other|Other|1\nend_dialog|door_edit|Cancel|Save").unwrap();
        assert!(!dialog.checkboxes[0].checked);
        assert!(dialog.checkboxes[1].checked);
        dialog.checkboxes[0].checked = true;
        dialog.checkboxes[1].checked = false;
        assert_eq!(
            dialog.response(),
            "action|dialog_return\ndialog_name|door_edit\ntilex|54|\npublic|1\nlabel|Door\nother|0\n"
        );
        let source = format!("{}end_dialog|x||Save", "add_checkbox|x|X|0\n".repeat(33));
        assert!(Dialog::parse(source.as_bytes()).is_err());
    }

    #[test]
    fn custom_button_uses_native_embed_append_delimiters_before_controls() {
        let dialog = Dialog::parse(b"set_default_color|`o\nembed_data|itemID|2\nadd_spacer|small\nadd_button|confirm|Confirm<CR>removal|ignored_options\nadd_text_input|count||4|3\nend_dialog|probe_trash_confirm|Cancel||").unwrap();
        assert_eq!(dialog.records[0], Record::Spacer { big: false });
        assert_eq!(
            dialog.records[1],
            Record::Button {
                name: "confirm".into(),
                text: "`oConfirm\nremoval``".into()
            }
        );
        assert_eq!(
            dialog.button_response(1).unwrap(),
            "action|dialog_return\ndialog_name|probe_trash_confirm\nitemID|2|\nbuttonClicked|confirm\n\ncount|4\n"
        );
        assert!(dialog.button_response(0).is_none());
        assert!(dialog.button_response(99).is_none());
        assert!(!dialog.response().contains("buttonClicked"));
        assert!(
            Dialog::parse(b"add_url_button|open|Visit|https://example.com|\nend_dialog|info||OK")
                .is_err()
        );
    }

    #[test]
    fn embedded_value_reads_embed_data_by_key() {
        let dialog = Dialog::parse(
            b"add_textbox|The door requires a password.|left|\nadd_text_input|password|Password||24|\nembed_data|tilex|12\nembed_data|tiley|41\nend_dialog|password_reply|Cancel|OK|",
        )
        .unwrap();
        assert_eq!(dialog.embedded_value("tilex"), Some("12"));
        assert_eq!(dialog.embedded_value("tiley"), Some("41"));
        assert_eq!(dialog.embedded_value("missing"), None);
    }
}
