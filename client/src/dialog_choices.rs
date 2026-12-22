// SPDX-License-Identifier: MIT
//! Dialog checkboxes of which only one stays on, and the settings the server is told about.
//! 5.63 looks at the open dialog on every update: `140562708` calls the groups (`14056ea30`,
//! rule `14056ded0`, item variables `14056fca0`) and `140562710` the online status
//! (`14054b7e0`). None of them sends anything: the dialog's own reply carries the boxes.
//! Settings: `140569f90`, `14056bb10`, `140569d70` and `14056a400`.
use crate::{dialog::Dialog, items::ItemDatabase, save::Save};
use std::{
    collections::HashMap,
    sync::{Mutex, OnceLock},
};

// ---- Groups --------------------------------------------------------------------------------

struct Group {
    dialog: &'static str,
    /// Part of the name under which the last choice is remembered.
    key: &'static str,
    boxes: &'static [&'static str],
    /// Each ending is a group of its own, added to every box name.
    endings: &'static [&'static str],
}

const PAIR: &[&str] = &["0", "1"];
const PLAIN: &[&str] = &[""];

/// In the game's order (5.63 `14056ea30`).
const GROUPS: [Group; 8] = [
    Group {
        dialog: "dialog_rift_cape",
        key: "",
        boxes: &["checkbox_aura_1st", "checkbox_aura_2nd", "checkbox_aura_3rd"],
        endings: PAIR,
    },
    Group {
        dialog: "dialog_cernuous_mask",
        key: "",
        boxes: &["checkbox_none", "checkbox_spring", "checkbox_summer", "checkbox_autumn", "checkbox_winter"],
        endings: PAIR,
    },
    Group {
        dialog: "dialog_rift_wings",
        key: "behaviour",
        boxes: &["checkbox_open_wings", "checkbox_closed_wings"],
        endings: PAIR,
    },
    Group {
        dialog: "dialog_rift_wings",
        key: "trail",
        boxes: &["checkbox_trail_1st", "checkbox_trail_2nd", "checkbox_trail_3rd"],
        endings: PAIR,
    },
    Group {
        dialog: "dialog_rift_wings",
        key: "material",
        boxes: &["checkbox_material_1st", "checkbox_material_2nd", "checkbox_material_3rd"],
        endings: PAIR,
    },
    Group {
        dialog: "dialog_scarf_of_seasons",
        key: "color",
        boxes: &["checkbox_color_0", "checkbox_color_1", "checkbox_color_2", "checkbox_color_3"],
        endings: PLAIN,
    },
    Group {
        dialog: "dialog_scarf_of_seasons",
        key: "punch",
        boxes: &["checkbox_punch_0", "checkbox_punch_1", "checkbox_punch_2", "checkbox_punch_3"],
        endings: PLAIN,
    },
    Group {
        dialog: "dialog_infinity_weapon",
        key: "projectile",
        boxes: &["checkbox_proj0_", "checkbox_proj1_", "checkbox_proj2_"],
        endings: PAIR,
    },
];

const ITEM_DIALOG: &str = "dialog_set_item_variables";
const STATUS_DIALOG: &str = "set_online_status";
/// Online, busy, away. The order decides which of several new choices wins.
const STATUS: [&str; 3] = ["checkbox_status_online", "checkbox_status_busy", "checkbox_status_away"];

/// The choices the game remembers. Like there, they outlive the dialog: keep this for the
/// whole connection.
#[derive(Debug, Default)]
pub struct DialogChoices {
    last: HashMap<String, usize>,
    /// Index into [`STATUS`]; online at first.
    status: usize,
}

impl DialogChoices {
    /// Call on every update while a dialog is open. `worn` gives the variable groups of the
    /// player's clothes, see [`worn_groups`]; it is only asked for the dialog that needs them.
    /// Returns whether a box was unchecked.
    ///
    /// A box is only ever unchecked, never checked: a click on the checked one leaves none.
    pub fn update(&mut self, dialog: &mut Dialog, worn: impl FnOnce() -> Vec<Radio>) -> bool {
        if dialog.name == STATUS_DIALOG {
            return self.online_status(dialog);
        }
        let mut changed = false;
        if dialog.name == ITEM_DIALOG {
            for item in worn() {
                let mut groups: Vec<i32> = item.iter().map(|(_, group)| *group).filter(|group| *group >= 0).collect();
                groups.sort_unstable();
                groups.dedup();
                for group in groups {
                    let names = item.iter().filter(|(_, g)| *g == group).map(|(name, _)| name.as_str());
                    let boxes = names.filter_map(|name| find(dialog, name)).collect::<Vec<_>>();
                    if !boxes.is_empty() {
                        changed |= self.settle(dialog, format!("{ITEM_DIALOG}{group}"), &boxes);
                    }
                }
            }
            return changed;
        }
        let name = dialog.name.clone();
        for group in GROUPS.iter().filter(|group| group.dialog == name) {
            for ending in group.endings {
                let boxes = group.boxes.iter().filter_map(|name| find(dialog, &format!("{name}{ending}")));
                let boxes = boxes.collect::<Vec<_>>();
                changed |= self.settle(dialog, format!("{}{}{ending}", group.dialog, group.key), &boxes);
            }
        }
        changed
    }

    /// The first checked box that is not the remembered one wins and is remembered.
    fn settle(&mut self, dialog: &mut Dialog, key: String, boxes: &[usize]) -> bool {
        let last = self.last.get(&key).copied();
        let chosen = (0..boxes.len()).find(|&i| dialog.checkboxes[boxes[i]].checked && Some(i) != last);
        let Some(chosen) = chosen else { return false };
        self.last.insert(key, chosen);
        keep_only(dialog, boxes, boxes[chosen])
    }

    fn online_status(&mut self, dialog: &mut Dialog) -> bool {
        let boxes = STATUS.map(|name| find(dialog, name));
        let on = |i: usize| boxes[i].is_some_and(|at| dialog.checkboxes[at].checked);
        let Some(chosen) = (0..STATUS.len()).find(|&i| on(i) && i != self.status) else { return false };
        self.status = chosen;
        let boxes: Vec<usize> = boxes.iter().flatten().copied().collect();
        let winner = find(dialog, STATUS[chosen]).unwrap_or(usize::MAX);
        keep_only(dialog, &boxes, winner)
    }
}

fn find(dialog: &Dialog, name: &str) -> Option<usize> {
    dialog.checkboxes.iter().position(|checkbox| checkbox.name == name)
}

fn keep_only(dialog: &mut Dialog, boxes: &[usize], winner: usize) -> bool {
    let mut changed = false;
    for &index in boxes.iter().filter(|&&index| index != winner) {
        changed |= std::mem::take(&mut dialog.checkboxes[index].checked);
    }
    changed
}

// ---- Variables of worn items ---------------------------------------------------------------

/// The variables of one item file with their `RadioGroup`.
pub type Radio = &'static [(String, i32)];

/// The groups of what the player wears. The game takes the nine items as they look, so a
/// transmuted item counts as the other one (5.43 `GetClothingItems(true)`).
pub fn worn_groups(clothing: &[u16], items: &ItemDatabase) -> Vec<Radio> {
    let files = clothing.iter().filter_map(|&id| items.records.get(usize::from(id)));
    files.map(|item| installed(&item.item_renderer)).filter(|groups| !groups.is_empty()).collect()
}

/// The groups in the installed game's file of this name, read once.
fn installed(name: &[u8]) -> Radio {
    static FILES: OnceLock<Mutex<HashMap<String, Radio>>> = OnceLock::new();
    const LIMIT: u64 = 1 << 20;
    let name = std::str::from_utf8(name).ok().filter(|n| n.ends_with(".xml") && !n.contains(['/', '\\', ':']));
    let Some(name) = name else { return &[] };
    let mut files = FILES.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    if let Some(known) = files.get(name) {
        return *known;
    }
    let path = crate::storage::game_files(&format!("GameData/ItemRenderers/{name}")).next();
    let path = path.filter(|path| std::fs::metadata(path).is_ok_and(|file| file.len() <= LIMIT));
    let text = path.and_then(|path| std::fs::read_to_string(path).ok()).unwrap_or_default();
    let groups: Radio = Vec::leak(read_groups(&text));
    files.insert(name.to_owned(), groups);
    groups
}

/// Every `<Set name=".." RadioGroup="..">`; a variable without a group is left out.
fn read_groups(xml: &str) -> Vec<(String, i32)> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(at) = rest.find('<') {
        rest = &rest[at + 1..];
        if rest.starts_with("!--") {
            rest = rest.split_once("-->").map_or("", |(_, after)| after);
        } else if let Some(mut tag) = rest.strip_prefix("Set").filter(|tag| tag.starts_with(char::is_whitespace)) {
            let (mut name, mut group) = (None, None);
            // Quoted values may hold any character, so read them one by one.
            while let Some((key, after)) = tag.split_once('=').filter(|(key, _)| !key.contains(['>', '<'])) {
                let after = after.trim_start();
                let Some(quote) = after.chars().next().filter(|c| matches!(c, '"' | '\'')) else { break };
                let Some((value, after)) = after[1..].split_once(quote) else { break };
                match key.trim() {
                    "name" => name = Some(value.trim()),
                    "RadioGroup" => group = value.trim().parse().ok(),
                    _ => {}
                }
                tag = after;
            }
            rest = tag;
            if let (Some(name), Some(group)) = (name, group) {
                out.push((name.to_owned(), group));
            }
        }
    }
    out
}

// ---- Settings the server is told -----------------------------------------------------------

/// The two type-2 texts sent, in this order, when Personal Settings is closed with OK while
/// logged on (5.63 `140b2cc3c` and `140b2cc49`). Nothing sends them at login or world entry.
pub fn personal_settings(save: &Save) -> [String; 2] {
    [
        format!(
            "action|setFilter\nfiltering|{}\ncbits|{}\n",
            save.integer("swearFilter", 0),
            save.integer("Client", 0)
        ),
        format!("action|setOnlyFriendsChat\nshow|{}\n", save.integer("onlyFriendsChat", 0)),
    ]
}

/// Sent when the menu that picks the kinds of chat lines is closed with OK and a box was
/// changed, while logged on (5.63 `1407a6756`). This client has no such menu.
#[allow(dead_code)]
pub fn chat_filter(save: &Save) -> String {
    format!("action|setchatFilter\nfiltering|{}\n", save.integer("ClientChat", u32::MAX))
}

/// Sent from the original's page about personal data: 2 after refusing, only while logged on,
/// or the current choice from its button in the game (5.63 `140af77ed`, `140af79cf`). This
/// client has no such page.
#[allow(dead_code)]
pub fn personal_data(choice: i32) -> String {
    format!("action|setGDPR\nGDPR|{choice}\n")
}

#[cfg(test)]
#[path = "dialog_choices_tests.rs"]
mod tests;
