//! Verified subset of Windows 2.994's GenericDialog records and return format.
//! Provenance: docs/dialog-research/static-records.md. Limits are rewrite policy.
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
}

#[derive(Debug, Clone, PartialEq)]
pub struct Checkbox {
    pub name: String,
    pub label: String,
    pub checked: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Input {
    pub name: String,
    pub label: String,
    pub value: String,
    pub max_length: usize,
}
impl Input {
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
    embedded: String,
}
impl Dialog {
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() > 65536 {
            return Err("dialog exceeds reconstruction size limit".into());
        }
        let text = std::str::from_utf8(bytes)
            .map_err(|_| "dialog text is not UTF-8")?
            .replace('\r', "");
        let mut dialog = Self {
            name: String::new(),
            records: Vec::new(),
            inputs: Vec::new(),
            checkboxes: Vec::new(),
            cancel: String::new(),
            ok: String::new(),
            quick_exit: false,
            embedded: String::new(),
        };
        let mut color = "`$";
        let mut ended = false;
        for (index, line) in text.split('\n').filter(|line| !line.is_empty()).enumerate() {
            if index >= 256 {
                return Err("dialog exceeds reconstruction record limit".into());
            }
            let fields: Vec<_> = line.split('|').collect();
            let colored = |value: &str| format!("{color}{value}``");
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
                "add_text_input" if fields.len() >= 5 => {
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
                "embed_data" if fields.len() >= 2 => {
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
                "add_spacer" if fields.len() >= 2 => {
                    dialog.records.push(Record::Spacer {
                        big: fields[1] == "big",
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
                    if matches!(
                        fields[1],
                        "give_ring" | "check_ring" | "crime_edit" | "prezgob" | "surgery"
                    ) {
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
    pub fn response(&self) -> String {
        self.response_with_button(None)
    }
    /// Windows1401e8c00 appends buttonClicked to embed_data before input rows.
    pub fn button_response(&self, record: usize) -> Option<String> {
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
