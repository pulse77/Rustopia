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
            | "add_achieve"
            | "add_custom_margin"
            | "set_custom_spacing"
            | "add_custom_break"
            | "set_survey_enabled"
    )
}

/// End-dialog names the 5.63 button callback (`140742f30`) special-cases on OK
/// (`buttonClicked|button_ok`) and, for the first six, on Cancel. Their return flow is not
/// reconstructed, so these dialogs are refused rather than answered with a plain return.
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
    pub popup_name: Option<String>,
    /// Modern presentation directives retained alongside actionable records.
    pub presentation: Vec<String>,
    /// Modern records 5.63 skips: unknown commands and records below the branch's
    /// field minimum. Kept for diagnostics only.
    pub ignored: Vec<String>,
    embedded: String,
    picker_fields: Vec<(usize, String)>,
    picker: Option<usize>,
    optional_inputs: Vec<usize>,
    modern: bool,
}
impl Dialog {
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        Self::parse_for_profile(bytes, crate::protocol::ProtocolVersion::Legacy2994)
    }
    pub fn parse_for_profile(
        bytes: &[u8],
        profile: crate::protocol::ProtocolVersion,
    ) -> Result<Self, String> {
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
            popup_name: None,
            presentation: Vec::new(),
            ignored: Vec::new(),
            embedded: String::new(),
            picker_fields: Vec::new(),
            picker: None,
            optional_inputs: Vec::new(),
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
                    let icon = if fields[0] == "add_label_with_icon" {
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
                        text: colored(fields[2]),
                        center: fields[3] == "center",
                        icon,
                    });
                }
                "add_textbox" if fields.len() >= 3 => dialog.records.push(Record::Textbox {
                    text: colored(fields[1]),
                    center: fields[2] == "center",
                }),
                "add_text_input" | "add_text_input_password" if fields.len() >= 5 => {
                    let max_length = fields[4]
                        .parse::<usize>()
                        .map_err(|_| "invalid dialog input length")?;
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
                "add_quick_exit" => dialog.quick_exit = true,
                "add_dual_layer_icon_label" if modern => {
                    dialog.records.push(Record::Textbox {
                        text: colored(fields[2]),
                        center: false,
                    });
                    dialog.presentation.push(line.into());
                }
                "add_popup_name" if modern => {
                    dialog.popup_name = Some(fields[1].into());
                }
                // 5.63 add_smalltext (14073de97) and add_smalltext_forced (14073e210):
                // text 1, alignment 2 ("center" or left). The forced variant's
                // optional field 3 is kept as presentation.
                "add_smalltext" | "add_smalltext_forced" if modern => {
                    dialog.records.push(Record::Textbox {
                        text: colored(fields[1]),
                        center: fields[2] == "center",
                    });
                    if fields[0] == "add_smalltext_forced" {
                        dialog.presentation.push(line.into());
                    }
                }
                // 5.63 14073e368: text 1, alpha 2 (float), alignment 3.
                "add_smalltext_forced_alpha" if modern => {
                    dialog.records.push(Record::Textbox {
                        text: colored(fields[1]),
                        center: fields[3] == "center",
                    });
                    dialog.presentation.push(line.into());
                }
                // 5.63 14073af2e: add_label's size/text/alignment plus an integer field 4
                // whose meaning is open; it is kept as presentation.
                "add_inline_label" if modern => {
                    dialog.records.push(Record::Label {
                        big: fields[1] == "big",
                        text: colored(fields[2]),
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
                            text: colored(fields[1]),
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
                    if fields[1].contains("_button_") || fields[1].contains("_url_") {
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
                    let special = if modern {
                        &SPECIAL_RETURN_DIALOGS[..]
                    } else {
                        &SPECIAL_RETURN_DIALOGS[..5]
                    };
                    if special.contains(&fields[1]) {
                        return Err("special dialog return behavior is not implemented".into());
                    }
                    dialog.name = fields[1].into();
                    dialog.cancel = fields[2].into();
                    dialog.ok = fields[3].into();
                    ended = true;
                }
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
    /// Only these modern dismissal returns are observed in the retained capture.
    pub fn cancel_response(&self) -> Option<String> {
        (self.modern && matches!(self.name.as_str(), "gazette" | "popup")).then(|| self.response())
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
                    let price = fields[7]
                        .parse::<i64>()
                        .map_err(|_| "invalid store price")?;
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
                            } else if fields[1] == "door_pack" && price != 15 {
                                "UNKNOWN_PRICE"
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
                command => return Err(format!("unsupported or malformed store record: {command}")),
            }
            dialog.presentation.push(line.into());
        }
        Ok(dialog)
    }
    pub fn response(&self) -> String {
        self.response_with_button(None)
    }
    pub fn open_picker(&mut self, record: usize) -> bool {
        if self.picker_fields.iter().any(|(i, _)| *i == record) {
            self.picker = Some(record);
            return true;
        }
        false
    }
    pub fn picking_item(&self) -> bool {
        self.picker.is_some()
    }
    pub fn back_from_picker(&mut self) -> bool {
        self.picker.take().is_some()
    }
    pub fn picker_response(&self, id: u16) -> Option<String> {
        let record = self.picker?;
        let (_, field) = self.picker_fields.iter().find(|(i, _)| *i == record)?;
        let mut response = self.response_with_button(None);
        response.push_str(&format!("{field}|{id}\n"));
        Some(response)
    }
    /// Windows1401e8c00 appends buttonClicked to embed_data before input rows.
    pub fn button_response(&self, record: usize) -> Option<String> {
        if self.picking_item() { return None; }
        if self.picker_fields.iter().any(|(i, _)| *i == record) { return None; }
        let Record::Button { name, .. } = self.records.get(record)? else {
            return None;
        };
        Some(self.response_with_button(Some(name)))
    }
    fn response_with_button(&self, button: Option<&str>) -> String {
        let mut text = format!(
            "action|dialog_return\ndialog_name|{}\n{}",
            self.name, self.embedded
        );
        if let Some(name) = button {
            text.push_str("buttonClicked|");
            text.push_str(name);
            // 1401e8c00 supplies LF; 1401e34a4 appends a second LF.
            text.push_str("\n\n");
        }
        // Native submit traverses controls in record order, including mixed types.
        for record in &self.records {
            match record {
                Record::Input(index) => {
                    let input = &self.inputs[*index];
                    if self.optional_inputs.contains(index) && input.value.is_empty() {
                        continue;
                    }
                    text.push_str(&input.name);
                    text.push('|');
                    text.push_str(&input.value.replace('|', "["));
                    text.push('\n');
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
}
