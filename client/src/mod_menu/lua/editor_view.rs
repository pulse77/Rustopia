//! The code editor window, drawn with egui over the game.
use super::{DEFINITIONS, Request, Scripts};
use crate::mod_menu::ModMenu;
use bevy::prelude::*;
use bevy_egui::{
    EguiContexts, EguiPlugin, EguiPrimaryContextPass,
    egui::{self, Color32, Key, Modifiers, RichText},
};
use egui_code_editor::{CodeEditor, ColorTheme, Syntax};
use std::collections::BTreeSet;

const BAD: Color32 = Color32::from_rgb(255, 95, 95);
const ON: Color32 = Color32::from_rgb(95, 205, 120);

pub fn plugin(app: &mut App) {
    app.add_plugins(EguiPlugin::default()).add_systems(EguiPrimaryContextPass, draw);
}

/// Luau, with the names our definitions declare.
fn syntax() -> Syntax {
    let declared = DEFINITIONS.lines().filter_map(|line| {
        let name = line.strip_prefix("declare ")?;
        name.strip_prefix("function ").unwrap_or(name).split([':', '(']).next()
    });
    Syntax::new("Lua")
        .with_case_sensitive(true)
        .with_comment("--")
        .with_comment_multiline(["--[[", "]]"])
        .with_keywords(BTreeSet::from([
            "and", "break", "continue", "do", "else", "elseif", "end", "export", "for", "function", "if", "in",
            "local", "not", "or", "repeat", "return", "then", "type", "until", "while",
        ]))
        .with_types(BTreeSet::from(["false", "nil", "true"]))
        .with_special(declared.chain(["print"]).collect::<BTreeSet<_>>())
}

fn draw(mut contexts: EguiContexts, mut mods: ResMut<ModMenu>, mut scripts: NonSendMut<Scripts>, time: Res<Time>) {
    // Reading the menu without marking it changed keeps a closed editor free.
    if !mods.is_open() || !mods.lua.editor.open {
        return;
    }
    let Ok(ctx) = contexts.ctx_mut() else { return };
    let mods = &mut *mods;
    let scripts = &mut *scripts;
    mods.lua.editor.update(scripts, time.elapsed_secs_f64());

    let title = match &mods.lua.editor.doc {
        Some(doc) => format!("{}{}", doc.file, if doc.dirty() { " *" } else { "" }),
        None => "Lua editor".to_string(),
    };
    let screen = ctx.content_rect();
    let mut open = true;
    egui::Window::new(title)
        .id(egui::Id::new("lua-editor"))
        .open(&mut open)
        .default_pos(screen.center() - egui::vec2(360., 260.))
        .default_size([720.0f32.min(screen.width() - 40.), 520.0f32.min(screen.height() - 60.)])
        .min_size([420., 260.])
        .show(ctx, |ui| contents(ui, mods, scripts));
    mods.lua.editor.open &= open;
}

fn contents(ui: &mut egui::Ui, mods: &mut ModMenu, scripts: &mut Scripts) {
    egui::SidePanel::left("lua-files").resizable(true).default_width(170.).show_inside(ui, |ui| files(ui, mods, scripts));
    egui::TopBottomPanel::top("lua-tools").show_inside(ui, |ui| {
        toolbar(ui, mods, scripts);
        questions(ui, mods, scripts);
    });
    egui::TopBottomPanel::bottom("lua-output")
        .resizable(true)
        .default_height(110.)
        .min_height(50.)
        .show_inside(ui, |ui| output(ui, mods));
    egui::CentralPanel::default().show_inside(ui, |ui| {
        let Some(doc) = &mut mods.lua.editor.doc else {
            ui.weak("Pick a script on the left, or make a new one.");
            return;
        };
        // One id per file, so undo does not carry text from one script into another.
        CodeEditor::default()
            .id_source(format!("lua-code-{}", doc.file))
            .with_rows((ui.available_height() / 16.5) as usize)
            .with_fontsize(14.)
            .with_theme(ColorTheme::GRUVBOX)
            .with_syntax(syntax())
            .with_numlines(true)
            .show(ui, &mut doc.text);
    });
}

fn files(ui: &mut egui::Ui, mods: &mut ModMenu, scripts: &mut Scripts) {
    ui.horizontal(|ui| {
        ui.strong("Scripts");
        if ui.button("New").clicked() {
            mods.lua.editor.new_script();
        }
    });
    if let Some(name) = &mut mods.lua.editor.new_name {
        let field = ui.add(egui::TextEdit::singleline(name).hint_text("name").desired_width(f32::INFINITY));
        let entered = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        if !field.has_focus() && !field.lost_focus() {
            field.request_focus();
        }
        let (create, cancel) =
            ui.horizontal(|ui| (ui.button("Create").clicked(), ui.button("Cancel").clicked())).inner;
        if create || entered {
            mods.lua.editor.create(scripts);
        } else if cancel || ui.input(|i| i.key_pressed(Key::Escape)) {
            mods.lua.editor.new_name = None;
        }
    }
    ui.separator();
    egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        let current = mods.lua.editor.doc.as_ref().map(|doc| doc.file.clone());
        let mut picked = None;
        for row in &mods.lua.rows {
            let mut text = RichText::new(&row.file);
            if row.running {
                text = text.color(ON);
            } else if row.failed {
                text = text.color(BAD);
            }
            if ui.selectable_label(current.as_ref() == Some(&row.file), text).clicked() {
                picked = Some(row.file.clone());
            }
        }
        if let Some(file) = picked {
            mods.lua.editor.request(file);
        }
    });
}

fn toolbar(ui: &mut egui::Ui, mods: &mut ModMenu, scripts: &mut Scripts) {
    // Taken before the code area sees them, or Ctrl+Enter would also add a line.
    let save_key = ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::S));
    let run_key = ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Enter));
    let file = mods.lua.editor.doc.as_ref().map(|doc| doc.file.clone());
    let running = mods.lua.rows.iter().any(|row| Some(&row.file) == file.as_ref() && row.running);
    let dirty = mods.lua.editor.doc.as_ref().is_some_and(|doc| doc.dirty());
    let loaded = file.is_some();
    ui.horizontal_wrapped(|ui| {
        let save = ui.add_enabled(loaded, egui::Button::new("Save")).on_hover_text("Ctrl+S").clicked();
        let run = ui.add_enabled(loaded, egui::Button::new("Run")).on_hover_text("Saves, then runs. Ctrl+Enter").clicked();
        let stop = ui.add_enabled(running, egui::Button::new("Stop")).clicked();
        let reload = ui.add_enabled(dirty, egui::Button::new("Revert")).clicked();
        if ui.add_enabled(loaded, egui::Button::new("Delete")).clicked() {
            mods.lua.editor.confirm_delete = true;
        }
        #[cfg(windows)]
        if ui.add_enabled(loaded, egui::Button::new("Open externally")).clicked()
            && let Some(file) = &file
        {
            mods.lua.requests.push(Request::Edit(file.clone()));
        }
        if (save || save_key) && loaded {
            mods.lua.editor.save(scripts, false);
        }
        if (run || run_key) && mods.lua.editor.save(scripts, true)
            && let Some(file) = &file
        {
            mods.lua.requests.push(Request::Run(file.clone()));
        }
        if stop && let Some(file) = &file {
            mods.lua.requests.push(Request::Stop(file.clone()));
        }
        if reload {
            mods.lua.editor.reload(scripts);
        }
    });
}

/// Errors and the choices that hold something back until answered.
fn questions(ui: &mut egui::Ui, mods: &mut ModMenu, scripts: &mut Scripts) {
    if !mods.lua.editor.error.is_empty() {
        ui.colored_label(BAD, &mods.lua.editor.error);
    }
    if let Some(next) = mods.lua.editor.waiting().map(str::to_string) {
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("Save the changes before opening {next}?"));
            if ui.button("Save").clicked() {
                mods.lua.editor.save(scripts, false);
            }
            if ui.button("Discard").clicked() {
                mods.lua.editor.discard();
            }
            if ui.button("Cancel").clicked() {
                mods.lua.editor.cancel();
            }
        });
    }
    if mods.lua.editor.doc.as_ref().is_some_and(|doc| doc.conflict) {
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(BAD, "The file changed on disk.");
            if ui.button("Reload it").clicked() {
                mods.lua.editor.reload(scripts);
            }
            if ui.button("Keep mine").clicked() {
                mods.lua.editor.keep_mine(scripts);
            }
        });
    }
    if mods.lua.editor.confirm_delete
        && let Some(file) = mods.lua.editor.doc.as_ref().map(|doc| doc.file.clone())
    {
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("Delete {file} for good?"));
            if ui.button("Delete").clicked()
                && let Some(deleted) = mods.lua.editor.delete(scripts)
            {
                mods.forget_script(&deleted);
            }
            if ui.button("Keep").clicked() {
                mods.lua.editor.confirm_delete = false;
            }
        });
    }
}

/// The open script's lines from the log.
fn output(ui: &mut egui::Ui, mods: &ModMenu) {
    let Some(doc) = &mods.lua.editor.doc else { return };
    let source = format!("[{}] ", doc.file);
    egui::ScrollArea::vertical().auto_shrink(false).stick_to_bottom(true).show(ui, |ui| {
        for line in &mods.lua.log {
            if let Some(text) = line.text.strip_prefix(&source) {
                let text = RichText::new(text).monospace();
                ui.label(if line.error { text.color(BAD) } else { text });
            }
        }
    });
}
