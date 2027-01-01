//! Generic-dialog presentation. Settled native geometry: dialog-research evidence.
use crate::{
    dialog::{Dialog, Record},
    render::{Action, Canvas, Hit, Rect, Resources, WHITE},
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opening_moves_checkbox_hits_with_panel_and_settles() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
        let res = Resources::load(&root).unwrap();
        let dialog = Dialog::parse(b"add_checkbox|public|Public|0\nend_dialog|edit|Cancel|Save").unwrap();
        let position = |opened_at, time| {
            let mut c = Canvas::new(1024, 768);
            let view = View { opened_at, ..Default::default() };
            draw(&mut c, &res, &dialog, &view, time, |_, _, _| {});
            c.hits.iter().find(|h| h.action == Action::DialogCheckbox(0)).unwrap().rect.y
        };
        let settled = position(None, 0.);
        assert!((position(Some(0.), 0.) - settled - 24.).abs() < 0.001);
        assert!((position(Some(0.), 0.08) - settled - 6.).abs() < 0.001);
        assert_eq!(position(Some(0.), 0.16), settled);
    }

    #[test]
    fn wrapping_keeps_the_line_breaks_of_the_text() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
        let res = Resources::load(&root).unwrap();
        assert_eq!(wrap(&res, "One.\n\nTwo", 0.48, 500.), "One.\n\nTwo");
        let long = wrap(&res, "One.\nTwo three four five six seven", 0.48, 120.);
        assert!(long.starts_with("One.\nTwo") && long.lines().count() > 2, "{long}");
    }

    #[test]
    fn smalltext_uses_27_lines_per_screen_and_forced_variants_keep_20() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
        if !root.is_dir() {
            return;
        }
        let res = Resources::load(&root).unwrap();
        let dialog = Dialog::parse_for_profile(
            b"add_smalltext|Small|left|\nadd_smalltext_forced|Forced|left|\nadd_smalltext_forced_alpha|Alpha|0.5|left|\nadd_textbox|Box|left|\nend_dialog|x||OK",
            crate::protocol::ProtocolVersion::Modern562,
        )
        .unwrap();
        let (rows, _) = layout(&dialog, &res);
        // 140734970 loads 27.0 lines per screen; 140734110 loads 20.0 (768 logical px).
        assert!((rows[0].height - 768. / 27.).abs() < 0.001);
        assert!((rows[0].height - 28.444445).abs() < 0.001);
        for row in &rows[1..] {
            assert_eq!(row.height, 38.4);
        }
    }
    #[test]
    fn new_563_controls_draw_with_reachable_hits() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
        if !root.is_dir() {
            return;
        }
        let res = Resources::load(&root).unwrap();
        let dialog = Dialog::parse_for_profile(
            b"add_label_with_icon_button|big|Dirt|left|2|pick|\nadd_rating_item|stars|maxRating:5;defaultRating:2|\nadd_checkicon|tool|Tool|staticBlueFrame|2||0|\nadd_text_box_input|note|Note|a<CR>b|50|3|\nend_dialog|x|Cancel|OK",
            crate::protocol::ProtocolVersion::Modern562,
        )
        .unwrap();
        let (rows, _) = layout(&dialog, &res);
        // The five rating icons share one row.
        let stars: Vec<_> = rows
            .iter()
            .filter(|row| matches!(dialog.records[row.record], Record::RatingStar { .. }))
            .collect();
        assert_eq!(stars.len(), 5);
        assert!(stars.iter().all(|row| row.y == stars[0].y));
        let note = rows.iter().find(|row| matches!(dialog.records[row.record], Record::Input(_))).unwrap();
        assert!((note.height - (49.92 + 2. * 38.4)).abs() < 0.001);
        let mut canvas = Canvas::new(1024, 768);
        let mut icons = Vec::new();
        draw(&mut canvas, &res, &dialog, &View::default(), 0., |_, id, _| icons.push(id));
        assert!(icons.contains(&2));
        for record in [0, 2, 6] {
            assert!(
                canvas.hits.iter().any(|hit| hit.action == Action::DialogButton(record)),
                "record {record}"
            );
        }
        assert!(canvas.hits.iter().any(|hit| hit.action == Action::DialogCheckbox(0)));
        assert!(canvas.hits.iter().any(|hit| hit.action == Action::DialogInput(0)));
    }

    #[test]
    fn captured_modern_dialog_gallery_with_original_assets() {
        let workspace = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = workspace.parent().unwrap().join("gameFiles/Growtopia v2-994");
        if !root.is_dir() {
            return;
        }
        let mut res = Resources::load(&root).unwrap();
        let items = crate::items::ItemDatabase::parse_network(
            &std::fs::read(root.join("items.dat")).unwrap(),
        )
        .unwrap();
        let output = workspace.join("validation/modern-dialog-gallery");
        std::fs::create_dir_all(&output).unwrap();
        let mut index = String::from(
            "# Captured modern dialog gallery\n\nGenerated from sanitized capture scripts using original supplied bitmap fonts and available original textures. Modern custom layouts use the reconstruction's scrollable-list presentation; missing modern banners use visible text. This gallery establishes rendering coverage, not native visual parity.\n\n",
        );
        for (name, script, store) in [
            (
                "gazette-96",
                include_str!("dialog_fixtures/modern-96.txt"),
                false,
            ),
            (
                "trash-294",
                include_str!("dialog_fixtures/modern-294.txt"),
                false,
            ),
            (
                "drop-302",
                include_str!("dialog_fixtures/modern-302.txt"),
                false,
            ),
            (
                "self-310",
                include_str!("dialog_fixtures/modern-310.txt"),
                false,
            ),
            (
                "sign-319",
                include_str!("dialog_fixtures/modern-319.txt"),
                false,
            ),
            (
                "lock-private-351",
                include_str!("dialog_fixtures/modern-351.txt"),
                false,
            ),
            (
                "lock-public-376",
                include_str!("dialog_fixtures/modern-376.txt"),
                false,
            ),
            (
                "store-home-465",
                include_str!("dialog_fixtures/modern-store-465.txt"),
                true,
            ),
            (
                "store-locks-468",
                include_str!("dialog_fixtures/modern-store-468.txt"),
                true,
            ),
        ] {
            let profile = crate::protocol::ProtocolVersion::Modern562;
            let dialog = if store {
                Dialog::parse_store_for_profile(script.as_bytes(), profile)
            } else {
                Dialog::parse_for_profile(script.as_bytes(), profile)
            }
            .unwrap();
            for record in &dialog.records {
                if let Record::Label { icon: Some(id), .. } = record {
                    if let Some(item) = items.records.get(*id as usize) {
                        let name = format!("game/{}", String::from_utf8_lossy(&item.texture));
                        if !res.textures.contains_key(&name) {
                            if let Ok(texture) = crate::assets::load_texture(root.join(&name)) {
                                res.textures.insert(name, texture);
                            }
                        }
                    }
                }
            }
            let limit = scroll_limit(&dialog, &res);
            let pages = (limit / 600.).ceil() as usize + 1;
            index.push_str(&format!(
                "## {name}\n\n{} records, {pages} pages.\n\n",
                dialog.records.len()
            ));
            for page in 0..pages {
                let mut canvas = Canvas::new(1024, 768);
                canvas.fill([88, 208, 230, 255]);
                let view = View {
                    scroll: (page as f32 * 600.).min(limit),
                    ..Default::default()
                };
                draw(&mut canvas, &res, &dialog, &view, 0., |canvas, id, rect| {
                    if let Some(item) = items.records.get(id as usize) {
                        crate::tile_visuals::draw_icon(canvas, &res.textures, item, rect);
                    }
                });
                let file = format!("{name}-{page:02}.png");
                canvas.write_png(&output.join(&file)).unwrap();
                index.push_str(&format!("![{name} page {page}]({file})\n\n"));
                assert!(canvas.hits.iter().all(|hit| hit.rect.x >= 0.
                    && hit.rect.y >= 0.
                    && hit.rect.x + hit.rect.w <= 1024.
                    && hit.rect.y + hit.rect.h <= 768.));
            }
        }
        std::fs::write(output.join("README.md"), index).unwrap();
    }
    #[test]
    fn captured_modern_action_rows_remain_reachable_when_scrolled() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("gameFiles/Growtopia v2-994");
        if !root.is_dir() {
            return;
        }
        let res = Resources::load(&root).unwrap();
        for (name, script) in [
            ("gazette", include_str!("dialog_fixtures/modern-96.txt")),
            ("self", include_str!("dialog_fixtures/modern-310.txt")),
            ("sign", include_str!("dialog_fixtures/modern-319.txt")),
            ("lock", include_str!("dialog_fixtures/modern-351.txt")),
        ] {
            let dialog = Dialog::parse_for_profile(
                script.as_bytes(),
                crate::protocol::ProtocolVersion::Modern562,
            )
            .unwrap();
            let (rows, _) = layout(&dialog, &res);
            for row in rows {
                let expected = match &dialog.records[row.record] {
                    Record::Button { .. } | Record::Link { .. } => Action::DialogButton(row.record),
                    Record::Input(index) => Action::DialogInput(*index),
                    Record::Checkbox(index) => Action::DialogCheckbox(*index),
                    _ => continue,
                };
                let mut canvas = Canvas::new(1024, 768);
                let view = View {
                    scroll: (row.y - 12.).clamp(0., scroll_limit(&dialog, &res)),
                    ..Default::default()
                };
                draw(&mut canvas, &res, &dialog, &view, 0., |_, _, _| {});
                assert!(
                    canvas.hits.iter().any(|hit| hit.action == expected),
                    "{name} row {}",
                    row.record
                );
                assert!(canvas.hits.iter().all(|hit| hit.rect.x >= 0.
                    && hit.rect.y >= 0.
                    && hit.rect.x + hit.rect.w <= 1024.
                    && hit.rect.y + hit.rect.h <= 768.));
            }
        }
    }
    #[test]
    fn recovered_spacers_and_custom_button_border_produce_clickable_confirm() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("gameFiles/Growtopia v2-994");
        let res = Resources::load(&root).unwrap();
        let dialog = Dialog::parse(b"add_spacer|small\nadd_button|confirm|Confirm|noflags\nadd_spacer|big\nend_dialog|probe_trash_confirm|Cancel|").unwrap();
        let (rows, _) = layout(&dialog, &res);
        assert_eq!(rows[0].height, 30.);
        assert_eq!(rows[2].height, 80.);
        assert!((rows[1].height - 67.23077).abs() < 0.001);
        for (w, h) in [(1024, 768), (1536, 1152), (400, 800), (800, 400)] {
            let mut canvas = Canvas::new(w, h);
            draw(
                &mut canvas,
                &res,
                &dialog,
                &Default::default(),
                0.,
                |_, _, _| {},
            );
            let hit = canvas
                .hits
                .iter()
                .find(|hit| hit.action == Action::DialogButton(1))
                .unwrap();
            assert!(
                hit.rect.x >= 0.
                    && hit.rect.y >= 0.
                    && hit.rect.x + hit.rect.w <= w as f32
                    && hit.rect.y + hit.rect.h <= h as f32
            );
            let output = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("validation/inventory-confirm-{w}x{h}.png"));
            std::fs::create_dir_all(output.parent().unwrap()).unwrap();
            canvas.write_png(&output).unwrap();
        }
    }
    #[test]
    fn checkbox_rows_have_stable_click_regions_and_distinct_checked_pixels() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("gameFiles/Growtopia v2-994");
        let res = Resources::load(&root).unwrap();
        let mut dialog = Dialog::parse(b"add_label|big|Door Access|left\nadd_checkbox|public|Public|0\nadd_checkbox|long|Allow access to this unusually long named entrance for every visitor|1\nend_dialog|door_edit|Cancel|Save").unwrap();
        for (w, h) in [(1024, 768), (1536, 1152), (400, 800), (800, 400)] {
            let mut off = Canvas::new(w, h);
            draw(
                &mut off,
                &res,
                &dialog,
                &Default::default(),
                0.,
                |_, _, _| {},
            );
            let check = off
                .hits
                .iter()
                .find(|hit| hit.action == Action::DialogCheckbox(0))
                .unwrap()
                .rect;
            assert!(check.contains(check.x + check.w / 2., check.y + check.h / 2.));
            for hit in &off.hits {
                assert!(
                    hit.rect.x >= 0.
                        && hit.rect.y >= 0.
                        && hit.rect.x + hit.rect.w <= w as f32
                        && hit.rect.y + hit.rect.h <= h as f32
                );
            }
            dialog.checkboxes[0].checked = true;
            let mut on = Canvas::new(w, h);
            draw(
                &mut on,
                &res,
                &dialog,
                &Default::default(),
                0.,
                |_, _, _| {},
            );
            assert_ne!(off.pixels, on.pixels);
            let check_on = on
                .hits
                .iter()
                .find(|hit| hit.action == Action::DialogCheckbox(0))
                .unwrap()
                .rect;
            assert_eq!(
                [check.x, check.y, check.w, check.h],
                [check_on.x, check_on.y, check_on.w, check_on.h]
            );
            dialog.checkboxes[0].checked = false;
        }
    }
    #[test]
    fn dialog_render_has_bounded_modal_controls_and_native_dirt_fixture_capture() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("gameFiles/Growtopia v2-994");
        if !root.is_dir() {
            return;
        }
        let res = Resources::load(&root).unwrap();
        let dialog=Dialog::parse(b"set_default_color|`o\nadd_label_with_icon|big|Dialog Probe: drop|left|2\nadd_textbox|Test fixture only. Item 2, inventory count 10. No items will be changed.|left|\nembed_data|itemID|2\nadd_text_input|count|How many?|1|3|\nadd_quick_exit|\nend_dialog|probe_drop|Cancel|Submit|\n").unwrap();
        println!(
            "big font line={} W={} Cancel={}",
            res.big.line_height,
            res.big.text_width("W", 0.48),
            width(&res, "Cancel", 0.61538464)
        );
        for (w, h) in [(1024, 768), (1536, 1152), (400, 800), (800, 400)] {
            let mut c = Canvas::new(w, h);
            c.fill([88, 208, 230, 255]);
            let before = c.pixels.clone();
            let db = crate::items::ItemDatabase::parse_network(
                &std::fs::read(root.join("items.dat")).unwrap(),
            )
            .unwrap();
            draw(
                &mut c,
                &res,
                &dialog,
                &View {
                    focus: Some(0),
                    ..Default::default()
                },
                0.,
                |canvas, id, r| {
                    crate::tile_visuals::draw_icon(
                        canvas,
                        &res.textures,
                        &db.records[id as usize],
                        r,
                    );
                },
            );
            assert_ne!(c.pixels, before);
            assert_eq!(
                c.hits
                    .iter()
                    .filter(|h| h.action == Action::DialogSubmit)
                    .count(),
                1
            );
            assert_eq!(
                c.hits
                    .iter()
                    .filter(|h| h.action == Action::DialogInput(0))
                    .count(),
                1
            );
            for hit in &c.hits {
                assert!(
                    hit.rect.x >= 0.
                        && hit.rect.y >= 0.
                        && hit.rect.x + hit.rect.w <= w as f32
                        && hit.rect.y + hit.rect.h <= h as f32
                );
            }
            let output = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("validation/dialog-{w}x{h}.png"));
            std::fs::create_dir_all(output.parent().unwrap()).unwrap();
            c.write_png(&output).unwrap();
        }
    }
}

#[derive(Default)]
pub struct View {
    pub revision: u64,
    pub opened_at: Option<f32>,
    pub picking: Option<usize>,
    pub focus: Option<usize>,
    pub selected: bool,
    pub scroll: f32,
}
struct Row {
    column: Option<usize>,
    record: usize,
    y: f32,
    height: f32,
    text: String,
}
fn width(res: &Resources, text: &str, scale: f32) -> f32 {
    res.big.text_width(text, scale)
}
/// Breaks lines wider than `max`; the line breaks of the text stay.
pub(crate) fn wrap(res: &Resources, text: &str, scale: f32, max: f32) -> String {
    text.split('\n').map(|line| wrap_line(res, line, scale, max)).collect::<Vec<_>>().join("\n")
}
fn wrap_line(res: &Resources, text: &str, scale: f32, max: f32) -> String {
    let mut output = String::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let candidate = if line.is_empty() {
            word.to_owned()
        } else {
            format!("{line} {word}")
        };
        if !line.is_empty() && width(res, &candidate, scale) > max {
            output.push_str(&line);
            output.push('\n');
            line.clear();
        } else {
            line = candidate;
            if width(res, &line, scale) <= max {
                continue;
            }
            line.clear();
        }
        let mut chars = word.chars();
        while let Some(c) = chars.next() {
            let mut unit = c.to_string();
            if c == '`' {
                if let Some(code) = chars.next() {
                    unit.push(code);
                }
            }
            if !line.is_empty() && width(res, &format!("{line}{unit}"), scale) > max {
                output.push_str(&line);
                output.push('\n');
                line.clear();
            }
            line.push_str(&unit);
        }
    }
    output.push_str(&line);
    output
}

// The remote wrench menu in the 1024x768 reference is narrower than
// ordinary dialogs. The local player also uses the popup dialog name.
fn body_width(dialog: &Dialog) -> f32 {
    if dialog.name == "lock_edit" {
        return 688.;
    }
    if dialog.popup_name.as_deref() == Some("WrenchMenu") {
        return 880.;
    }
    if dialog.name == "popup"
        && dialog
            .records
            .iter()
            .any(|record| matches!(record, Record::Button { name, .. } if name == "trade"))
    {
        557.3333
    } else {
        778.2
    }
}

/// 5.63 `add_smalltext` (`140734970`) fits 27 lines per screen where `add_textbox`
/// (`140734110`) fits 20: 768/27 px per line, font scale 20/27 of the textbox scale.
const SMALL_TEXT_LINE: f32 = 768. / 27.;
const SMALL_TEXT_SCALE: f32 = 0.48 * 20. / 27.;
/// Width reserved for the item icon of an icon button (icon + gap).
const ICON_BUTTON: f32 = 64.;
/// Rating icon size and horizontal step (icon + 5.43 default `spacer` 15).
const RATING_ICON: f32 = 59.076923;
const RATING_STEP: f32 = RATING_ICON + 15.;

/// Text box height: one 49.92 row, plus 38.4 per extra `add_text_box_input` line.
fn input_height(dialog: &Dialog, index: usize) -> f32 {
    49.92 + dialog.input_lines(index).map_or(0., |lines| (lines.max(1) - 1) as f32 * 38.4)
}

fn layout(dialog: &Dialog, res: &Resources) -> (Vec<Row>, f32) {
    let body_width = body_width(dialog);
    let mut y = 5.;
    let mut rows = Vec::new();
    let mut column = 0;
    let mut star_y = y;
    for (index, record) in dialog.records.iter().enumerate() {
        if dialog.popup_name.as_deref() == Some("WrenchMenu")
            && let Record::Button { name, text } = record
            && dialog.presentation.iter().any(|line| {
                line.strip_prefix("add_custom_button|")
                    .and_then(|s| s.split('|').next())
                    == Some(name.as_str())
            })
        {
            rows.push(Row {
                column: Some(column),
                record: index,
                y,
                height: 104.,
                text: text.clone(),
            });
            column += 1;
            if column == 5 {
                column = 0;
                y += 116.;
            }
            continue;
        }
        if column != 0 {
            column = 0;
            y += 116.;
        }
        // Searchable-list entries hidden by the search text take no space.
        if !dialog.record_visible(index) {
            continue;
        }
        // The rating entity itself only carries the submitted value.
        if matches!(record, Record::Rating(_)) {
            continue;
        }
        // 5.43 AddRatingItem places the icons in one row, `spacer` (default 15) apart.
        if let Record::RatingStar { value, .. } = record {
            if *value == 1 {
                star_y = y;
                y += RATING_ICON + 5.;
            }
            rows.push(Row {
                column: Some((*value - 1).max(0) as usize),
                record: index,
                y: star_y,
                height: RATING_ICON,
                text: String::new(),
            });
            continue;
        }
        let (text, height) = match record {
            Record::Spacer { big } => (
                String::new(),
                if *big {
                    f32::from(res.big.line_height)
                } else {
                    f32::from(res.normal.line_height)
                },
            ),
            Record::Button { text, .. } | Record::Link { text, .. } => {
                y += 5.;
                let icon = if dialog.record_icon(index).is_some() { ICON_BUTTON } else { 0. };
                let text = wrap(res, text, 0.61538464, body_width - 60. - icon);
                let height = text.lines().count().max(1) as f32 * 49.23077 + 18.;
                (text, height)
            }
            Record::Label { big, text, .. } => {
                let h = if *big { 59.076923 } else { 38.4 };
                (wrap(res, text, h / 80., body_width - 100.), h)
            }
            Record::Textbox { text, .. } => {
                let text = wrap(res, text, 0.48, body_width - 17.);
                let height = text.lines().count().max(1) as f32 * 38.4;
                (text, height)
            }
            Record::SmallText { text, .. } => {
                let text = wrap(res, text, SMALL_TEXT_SCALE, body_width - 17.);
                let height = text.lines().count().max(1) as f32 * SMALL_TEXT_LINE;
                (text, height)
            }
            Record::Rating(_) | Record::RatingStar { .. } => unreachable!("handled above"),
            Record::Image { caption, .. } => (wrap(res, caption, 0.48, body_width - 17.), 115.),
            Record::Input(index) => {
                y += 5.;
                let text = wrap(res, &dialog.inputs[*index].label, 0.48, body_width * 0.5);
                let box_height = input_height(dialog, *index);
                let height = (text.lines().count().max(1) as f32 * 38.4 + 10.).max(box_height);
                (text, height)
            }
            Record::Checkbox(index) => {
                y += 5.;
                let text = wrap(
                    res,
                    &dialog.checkboxes[*index].label,
                    0.48,
                    body_width - 90.,
                );
                let height = (text.lines().count().max(1) as f32 * 38.4 + 10.).max(49.92);
                (text, height)
            }
        };
        let height = if matches!(record, Record::Label { .. }) {
            height * text.lines().count().max(1) as f32
        } else {
            height
        };
        rows.push(Row {
            column: None,
            record: index,
            y,
            height,
            text,
        });
        y += height;
        if matches!(record, Record::Textbox { .. } | Record::SmallText { .. }) {
            y += 5.;
        }
        if matches!(record, Record::Checkbox(_)) {
            y += 5.;
        }
    }
    let button_y = y + 9. + if column != 0 { 116. } else { 0. };
    (rows, button_y)
}
pub fn scroll_limit(dialog: &Dialog, res: &Resources) -> f32 {
    (layout(dialog, res).1 + 67.23079 + 7. - 690.).max(0.)
}
impl View {
    // Local presentation choice. Static previews use the settled position.
    pub(crate) fn entry_offset(&self, time: f32) -> f32 {
        let Some(start) = self.opened_at else { return 0. };
        let remaining = 1. - ((time - start) / 0.16).clamp(0., 1.);
        24. * remaining * remaining
    }
}

pub fn draw(
    c: &mut Canvas,
    res: &Resources,
    dialog: &Dialog,
    view: &View,
    time: f32,
    mut icon: impl FnMut(&mut Canvas, u16, Rect),
) {
    // Use the captured 1024x768 logical space; responsive fitting is rewrite policy.
    let s = (c.width as f32 / 1024.).min(c.height as f32 / 768.);
    if view.picking.is_some() {
        c.hits.clear();
        for (text, y, w, color) in [
            ("Select a player", 142., 342., [33, 102, 130, 210]),
            ("Cancel", 608., 166., [225, 0, 0, 255]),
        ] {
            let r = Rect {
                x: (c.width as f32 - w * s) * 0.5,
                y: y * s,
                w: w * s,
                h: 66. * s,
            };
            c.rect(r, color);
            c.text(
                &res.big,
                text,
                r.x + 12. * s,
                r.y + 6. * s,
                0.59 * s,
                WHITE,
                false,
            );
            if text == "Cancel" {
                c.hits.push(Hit {
                    rect: r,
                    action: Action::DialogCancel,
                });
            }
        }
        return;
    }
    // 5.43 ItemPickWithConfirmOnPlayerClicked 140dced90: the ConfirmMsg label (FONT_LARGE,
    // upper centre at 0.1 of the screen height, box 0x9f7d27a0/0xccb887ff) with "Yes!" right
    // and "No!" left of the centre, 15 px apart. Sizes here are the rewrite's button metrics.
    if let Some(message) = dialog.confirmation() {
        c.hits.clear();
        let text = wrap(res, message, 0.61538464, 700.);
        let lines = text.lines().count().max(1) as f32;
        let label = Rect {
            x: (c.width as f32 - 740. * s) * 0.5,
            y: 76.8 * s,
            w: 740. * s,
            h: (lines * 49.23077 + 20.) * s,
        };
        c.rect(label, [39, 125, 159, 160]);
        for (index, line) in text.lines().enumerate() {
            let w = width(res, line, 0.61538464) * s;
            c.text(
                &res.big,
                line,
                label.x + (label.w - w) * 0.5,
                label.y + (10. + index as f32 * 49.23077) * s,
                0.61538464 * s,
                WHITE,
                false,
            );
        }
        let y = label.y + label.h + 50. * s;
        for (caption, right, action) in [
            ("Yes!", true, Action::DialogSubmit),
            ("No!", false, Action::DialogCancel),
        ] {
            let w = (width(res, caption, 0.61538464) + 40.) * s;
            let x = if right {
                c.width as f32 * 0.5 + 15. * s
            } else {
                c.width as f32 * 0.5 - 15. * s - w
            };
            let r = Rect { x, y, w, h: 66. * s };
            c.rect(r, [135, 184, 204, 255]);
            c.text(&res.big, caption, r.x + 20. * s, r.y + 8. * s, 0.61538464 * s, WHITE, false);
            c.hits.push(Hit { rect: r, action });
        }
        return;
    }
    let body_width = body_width(dialog);
    let (rows, button_y) = layout(dialog, res);
    let total = button_y + 67.23079 + 7.;
    let visible = total.min(690.);
    let panel = Rect {
        x: (c.width as f32 - (body_width + 30.6666) * s) * 0.5,
        y: (c.height as f32 - (visible + 22.) * s) * 0.5 + view.entry_offset(time) * s,
        w: (body_width + 30.6666) * s,
        h: (visible + 22.) * s,
    };
    c.hits.clear();
    c.rect(panel, [39, 125, 159, 210]);
    crate::world_hud::frame(
        c,
        res.tex("game/gui_box_white.rttex"),
        panel,
        [135, 184, 204, 255],
        s * 0.6666667,
    );
    let body = Rect {
        x: panel.x + 10.666667 * s,
        y: panel.y + 12. * s,
        w: body_width * s,
        h: visible * s,
    };
    c.clip = Some(body);
    let scroll = view.scroll.clamp(0., (total - visible).max(0.));
    for row in &rows {
        let x = body.x + 15. * s;
        let top = body.y + (row.y - scroll) * s;
        match &dialog.records[row.record] {
            Record::Spacer { .. } => {}
            Record::Button { .. } | Record::Link { .. } => {
                if let Some(col) = row.column {
                    let r = Rect {
                        x: x + col as f32 * 169. * s,
                        y: top,
                        w: 158. * s,
                        h: 104. * s,
                    };
                    c.rect(r, WHITE);
                    c.rect(
                        Rect {
                            x: r.x + 3. * s,
                            y: r.y + 3. * s,
                            w: r.w - 6. * s,
                            h: r.h - 6. * s,
                        },
                        [33, 181, 213, 255],
                    );
                    let scale = 0.32_f32.min(143. / width(res, &row.text, 1.).max(1.));
                    c.text(
                        &res.big,
                        &row.text,
                        r.x + (r.w - width(res, &row.text, scale) * s) * 0.5,
                        r.y + 40. * s,
                        scale * s,
                        WHITE,
                        true,
                    );
                    if r.y >= body.y && r.y + r.h <= body.y + body.h {
                        c.hits.push(Hit {
                            rect: r,
                            action: Action::DialogButton(row.record),
                        });
                    }
                    continue;
                }
                let item = dialog.record_icon(row.record);
                let icon_width = if item.is_some() { ICON_BUTTON } else { 0. };
                let budget = body_width - 40. - icon_width;
                let scale = 0.61538464
                    * ((budget - 20.) / width(res, &row.text, 0.61538464).max(1.)).min(1.);
                let r = Rect {
                    // Text starts at cursor+(20,5); border subtracts(10,6).
                    x: body.x + 10. * s,
                    y: top - 6. * s,
                    w: (width(res, &row.text, scale) + 20. + icon_width) * s,
                    h: row.height * s,
                };
                let greyed = dialog.daily.as_ref().is_some_and(|daily| daily.greyed(row.record));
                let alpha = if greyed { 128 } else { 255 };
                c.nine_slice(
                    res.tex("game/gui_box_upwhite.rttex"),
                    r,
                    [135, 184, 204, alpha],
                    6. * s,
                );
                if let Some(id) = item {
                    let size = (row.height - 12.).min(ICON_BUTTON - 8.);
                    icon(
                        c,
                        id,
                        Rect {
                            x: r.x + 8. * s,
                            y: r.y + (row.height - size) * 0.5 * s,
                            w: size * s,
                            h: size * s,
                        },
                    );
                }
                c.text(
                    &res.big,
                    &row.text,
                    r.x + (10. + icon_width) * s,
                    r.y + 6. * s,
                    scale * s,
                    [255, 255, 255, alpha],
                    true,
                );
                if !greyed && r.y >= body.y && r.y + r.h <= body.y + body.h {
                    c.hits.push(Hit {
                        rect: r,
                        action: Action::DialogButton(row.record),
                    });
                }
            }
            Record::Label {
                big,
                center,
                icon: id,
                ..
            } => {
                let scale = if *big { 0.73846155 } else { 0.48 };
                let group_width =
                    width(res, &row.text, scale) + if id.is_some() { 75.07692 } else { 0. };
                let mut left = if *center {
                    body.x + (body.w - group_width * s) * 0.5
                } else {
                    x
                };
                if let Some(id) = id {
                    icon(
                        c,
                        *id,
                        Rect {
                            x: left,
                            y: top,
                            w: row.height.min(59.076923) * s,
                            h: row.height.min(59.076923) * s,
                        },
                    );
                    left += 75.07692 * s;
                }
                c.text(&res.big, &row.text, left, top, scale * s, WHITE, false);
            }
            Record::Textbox { center, .. } => {
                if row.text.starts_with("Level ")
                    && let Some(info) = dialog
                        .presentation
                        .iter()
                        .find(|s| s.starts_with("add_player_info|"))
                    && let [_, _, level, xp, total, ..] =
                        info.split('|').collect::<Vec<_>>().as_slice()
                    && let (Ok(value), Ok(max)) = (xp.parse::<u32>(), total.parse::<u32>())
                {
                    let bar = Rect {
                        x: x + 92. * s,
                        y: top + 6. * s,
                        w: 204. * s,
                        h: 18. * s,
                    };
                    c.rect(bar, [0, 0, 0, 255]);
                    c.rect(
                        Rect {
                            x: bar.x + 2. * s,
                            y: bar.y + 2. * s,
                            w: 200. * s * value.min(max) as f32 / max.max(1) as f32,
                            h: 14. * s,
                        },
                        WHITE,
                    );
                    c.text(
                        &res.big,
                        &format!("Level {level}"),
                        x,
                        top,
                        0.35 * s,
                        WHITE,
                        false,
                    );
                    c.text(
                        &res.big,
                        &format!("({value}/{max})"),
                        x + 304. * s,
                        top,
                        0.35 * s,
                        WHITE,
                        false,
                    );
                    continue;
                }
                let left = if *center {
                    body.x + (body.w - width(res, &row.text, 0.48) * s) * 0.5
                } else {
                    x
                };
                c.text(&res.big, &row.text, left, top, 0.48 * s, WHITE, false);
            }
            Record::SmallText { center, .. } => {
                let left = if *center {
                    body.x + (body.w - width(res, &row.text, SMALL_TEXT_SCALE) * s) * 0.5
                } else {
                    x
                };
                c.text(&res.big, &row.text, left, top, SMALL_TEXT_SCALE * s, WHITE, false);
            }
            Record::Rating(_) => {}
            Record::RatingStar { rating, value } => {
                let Some(state) = dialog.ratings.get(*rating) else { continue };
                // RatingComponent::GetIconByIndex: index < selectedRating uses the
                // selected icon.
                let selected = *value <= state.selected;
                let r = Rect {
                    x: x + row.column.unwrap_or(0) as f32 * RATING_STEP * s,
                    y: top,
                    w: RATING_ICON * s,
                    h: RATING_ICON * s,
                };
                match if selected { state.selected_icon } else { state.unselected_icon } {
                    Some(id) => icon(c, id, r),
                    None => {
                        // No icon IDs supplied: a plain marker in place of the item icon.
                        c.rect(r, WHITE);
                        c.rect(
                            Rect {
                                x: r.x + 3. * s,
                                y: r.y + 3. * s,
                                w: r.w - 6. * s,
                                h: r.h - 6. * s,
                            },
                            if selected { [253, 204, 4, 255] } else { [39, 125, 159, 255] },
                        );
                    }
                }
                if r.y >= body.y && r.y + r.h <= body.y + body.h {
                    c.hits.push(Hit {
                        rect: r,
                        action: Action::DialogButton(row.record),
                    });
                }
            }
            Record::Image { path, .. } => {
                if let Some(texture) = res.textures.get(path) {
                    c.texture(
                        texture,
                        Rect {
                            x,
                            y: top,
                            w: (body_width - 30.) * s,
                            h: 110. * s,
                        },
                        WHITE,
                    );
                } else {
                    // Modern server banners may not exist in the supplied legacy
                    // media pack. Keep the content visible instead of panicking.
                    c.text(&res.big, &row.text, x, top, 0.48 * s, WHITE, false);
                }
                if let Some(daily) = dialog.daily.as_ref().filter(|daily| daily.banner() == Some(row.record)) {
                    let banner = Rect { x, y: top, w: (body_width - 30.) * s, h: 110. * s };
                    daily.draw(c, res, banner, s);
                }
            }
            Record::Input(index) => {
                let input = &dialog.inputs[*index];
                if dialog.is_player_picker(*index) {
                    let r = Rect {
                        x,
                        y: top,
                        w: 105. * s,
                        h: 49. * s,
                    };
                    c.rect(r, [135, 184, 204, 255]);
                    c.text(&res.big, &row.text, x + 8. * s, top, 0.55 * s, WHITE, true);
                    if !input.value.is_empty() {
                        c.text(
                            &res.big,
                            "Player selected",
                            x + 120. * s,
                            top,
                            0.48 * s,
                            WHITE,
                            false,
                        );
                    }
                    if body.contains(r.x, r.y) && r.y + r.h <= body.y + body.h {
                        c.hits.push(Hit {
                            rect: r,
                            action: Action::DialogInput(*index),
                        });
                    }
                    continue;
                }
                let mut displayed = input.display_value();
                if !input.password {
                    displayed = dialog.emoticons.typed(&displayed);
                }
                let label = width(res, &row.text, 0.48);
                c.text(&res.big, &row.text, x, top + 5. * s, 0.48 * s, WHITE, false);
                let left = (label + 25.).min(body_width - 50.);
                // Windows 1401ef618 measures literal 'w' at14035382c, not 'W'.
                let lines = dialog.input_lines(*index);
                let w = if lines.is_some() {
                    // add_text_box_input wraps inside the remaining width.
                    body_width - left - 10.
                } else {
                    res.big.text_width("w", 0.48) * input.max_length as f32 + 10.
                }
                .min(body_width - left - 10.)
                .max(30.);
                let r = Rect {
                    x: body.x + left * s,
                    y: top,
                    w: w * s,
                    h: input_height(dialog, *index) * s,
                };
                c.rect(r, [39, 125, 159, 210]);
                crate::world_hud::frame(
                    c,
                    res.tex("game/gui_box_white.rttex"),
                    r,
                    [135, 184, 204, 255],
                    s * 0.6666667,
                );
                let old = c.clip;
                c.clip = Some(Rect {
                    x: r.x + 8. * s,
                    y: r.y + 3. * s,
                    w: (r.w - 16. * s).max(1.),
                    h: r.h - 6. * s,
                });
                if view.focus == Some(*index) && view.selected {
                    c.rect(
                        Rect {
                            x: r.x + 8. * s,
                            y: r.y + 3. * s,
                            w: width(res, &displayed, 0.48) * s,
                            h: 38.4 * s,
                        },
                        [45, 123, 175, 200],
                    );
                }
                let mut last = displayed.as_str();
                let mut line_y = r.y + 3. * s;
                for (number, text) in displayed.split('\n').enumerate() {
                    line_y = r.y + (3. + number as f32 * 38.4) * s;
                    c.text(&res.big, text, r.x + 8. * s, line_y, 0.48 * s, WHITE, false);
                    last = text;
                }
                if view.focus == Some(*index) && (time * 2.).fract() < 0.5 {
                    c.rect(
                        Rect {
                            x: r.x + (8. + width(res, last, 0.48)) * s,
                            y: line_y + s,
                            w: s,
                            h: 40. * s,
                        },
                        WHITE,
                    );
                }
                c.clip = old;
                if body.contains(r.x, r.y) && r.y + r.h <= body.y + body.h {
                    c.hits.push(Hit {
                        rect: r,
                        action: Action::DialogInput(*index),
                    });
                }
            }
            Record::Checkbox(index) => {
                let checkbox = &dialog.checkboxes[*index];
                let r = Rect {
                    x,
                    y: top,
                    w: (body_width - 30.) * s,
                    h: row.height * s,
                };
                if let Some(id) = dialog.checkbox_icon(*index) {
                    // add_checkicon: the item icon itself toggles; 5.43 AddButtonIcon sets
                    // alpha 1.0 when checked and 0.3 when not (approximated by a dim veil).
                    let r = Rect {
                        x,
                        y: top + 2. * s,
                        w: 44. * s,
                        h: 44. * s,
                    };
                    icon(c, id, r);
                    if !checkbox.checked {
                        c.rect(r, [39, 125, 159, 180]);
                    }
                } else {
                    crate::render::checkbox(
                        c,
                        res,
                        Rect {
                            x,
                            y: top + 5. * s,
                            w: 38.4 * s,
                            h: 38.4 * s,
                        },
                        checkbox.checked,
                        true,
                    );
                }
                c.text(
                    &res.big,
                    &row.text,
                    x + 50. * s,
                    top + 5. * s,
                    0.48 * s,
                    WHITE,
                    false,
                );
                let top = r.y.max(body.y);
                let bottom = (r.y + r.h).min(body.y + body.h);
                if bottom > top {
                    c.hits.push(Hit {
                        rect: Rect { y: top, h: bottom - top, ..r },
                        action: Action::DialogCheckbox(*index),
                    });
                }
            }
        }
    }
    let mut left = 15.;
    let buttons = usize::from(!dialog.cancel.is_empty()) + usize::from(!dialog.ok.is_empty());
    let budget =
        (body_width - 30. - 40. * buttons.saturating_sub(1) as f32) / buttons.max(1) as f32;
    for (text, color, action) in [
        (&dialog.cancel, [253, 204, 4, 255], Action::DialogCancel),
        (&dialog.ok, [135, 184, 204, 255], Action::DialogSubmit),
    ] {
        if text.is_empty() {
            continue;
        }
        let text_width = width(res, text, 0.61538464);
        let scale = 0.61538464 * ((budget - 20.) / text_width.max(1.)).min(1.);
        let w = width(res, text, scale) + 20.;
        let r = Rect {
            x: body.x + left * s,
            y: body.y + (button_y - scroll) * s,
            w: w * s,
            h: 67.23079 * s,
        };
        c.nine_slice(res.tex("game/gui_box_upwhite.rttex"), r, color, 6. * s);
        c.text(
            &res.big,
            text,
            r.x + 10. * s,
            r.y + 6. * s,
            scale * s,
            WHITE,
            true,
        );
        if r.y >= body.y && r.y + r.h <= body.y + body.h {
            c.hits.push(Hit { rect: r, action });
        }
        left += w + 40.;
    }
    c.clip = None;
    if dialog.quick_exit {
        let r = Rect {
            x: panel.x + panel.w - 32. * s,
            y: panel.y - 12. * s,
            w: 45. * s,
            h: 45. * s,
        };
        c.texture(res.tex("interface/cross.rttex"), r, WHITE);
        c.hits.push(Hit {
            rect: r,
            action: Action::DialogCancel,
        });
    }
}
