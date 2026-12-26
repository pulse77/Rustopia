//! What the code editor holds: the open script, its unsaved text and the questions it is
//! waiting on. `editor_view.rs` draws it.
use super::Scripts;

/// How often the open script is compared with its file.
const CHECK_SECONDS: f64 = 0.5;

pub struct Doc {
    pub file: String,
    pub text: String,
    /// What the file held when it was last read or written.
    saved: String,
    /// The file changed or disappeared under unsaved changes.
    pub conflict: bool,
}

impl Doc {
    pub fn dirty(&self) -> bool {
        self.text != self.saved
    }
}

#[derive(Default)]
pub struct Editor {
    pub open: bool,
    pub doc: Option<Doc>,
    /// A script asked for, not opened yet.
    wanted: Option<String>,
    /// The name being typed for a new script.
    pub new_name: Option<String>,
    pub confirm_delete: bool,
    pub error: String,
    next_check: f64,
}

impl Editor {
    pub fn show(&mut self) {
        self.open = true;
    }

    /// Opens `file` at the next [`Editor::update`].
    pub fn request(&mut self, file: String) {
        self.open = true;
        self.wanted = Some(file);
    }

    pub fn new_script(&mut self) {
        self.open = true;
        self.new_name = Some(String::new());
    }

    /// The script waiting for the unsaved one to be saved or discarded.
    pub fn waiting(&self) -> Option<&str> {
        let doc = self.doc.as_ref().filter(|doc| doc.dirty())?;
        self.wanted.as_deref().filter(|file| *file != doc.file)
    }

    /// Opens a requested script and follows changes to the open one.
    pub fn update(&mut self, scripts: &Scripts, now: f64) {
        if let Some(file) = self.wanted.clone()
            && self.waiting().is_none()
        {
            self.wanted = None;
            if self.doc.as_ref().is_none_or(|doc| doc.file != file) {
                self.load(scripts, &file);
            }
        }
        if now >= self.next_check {
            self.next_check = now + CHECK_SECONDS;
            self.check_disk(scripts);
        }
    }

    fn load(&mut self, scripts: &Scripts, file: &str) {
        self.confirm_delete = false;
        match scripts.read(file) {
            Ok(text) => {
                self.error.clear();
                self.doc = Some(Doc { file: file.into(), saved: text.clone(), text, conflict: false });
            }
            Err(error) => self.error = format!("{file}: {error}"),
        }
    }

    fn check_disk(&mut self, scripts: &Scripts) {
        let Some(doc) = &mut self.doc else { return };
        let disk = scripts.read(&doc.file);
        match disk {
            Ok(disk) if disk == doc.saved => {}
            Ok(disk) if !doc.dirty() || disk == doc.text => {
                doc.text.clone_from(&disk);
                doc.saved = disk;
                doc.conflict = false;
            }
            Ok(_) => doc.conflict = true,
            Err(_) if !scripts.exists(&doc.file) => {
                if doc.dirty() {
                    doc.conflict = true;
                } else {
                    self.doc = None;
                }
            }
            Err(error) => self.error = format!("{}: {error}", doc.file),
        }
    }

    /// Writes the open script. With `run`, the caller starts it, so the change is not also
    /// picked up as a reason to restart it.
    pub fn save(&mut self, scripts: &mut Scripts, run: bool) -> bool {
        let Some(doc) = &mut self.doc else { return false };
        // Running an unchanged script must not rewrite its file.
        let result = if run && !doc.dirty() && !doc.conflict {
            scripts.seen(&doc.file)
        } else {
            scripts.save(&doc.file, &doc.text, run)
        };
        match result {
            Ok(()) => {
                doc.saved.clone_from(&doc.text);
                doc.conflict = false;
                self.error.clear();
                true
            }
            Err(error) => {
                self.error = format!("cannot save {}: {error}", doc.file);
                false
            }
        }
    }

    /// Drops the unsaved changes; a waiting script opens at the next update.
    pub fn discard(&mut self) {
        if let Some(doc) = &mut self.doc {
            doc.text.clone_from(&doc.saved);
        }
    }

    /// Forgets the script that was asked for.
    pub fn cancel(&mut self) {
        self.wanted = None;
    }

    /// Takes the file's text over the unsaved one.
    pub fn reload(&mut self, scripts: &Scripts) {
        if let Some(file) = self.doc.as_ref().map(|doc| doc.file.clone()) {
            if scripts.exists(&file) {
                self.load(scripts, &file);
            } else {
                self.doc = None;
            }
        }
    }

    /// Keeps the unsaved text over the file's; the next save overwrites it.
    pub fn keep_mine(&mut self, scripts: &Scripts) {
        if let Some(doc) = &mut self.doc {
            // A deleted file leaves nothing to compare with, so the text stays unsaved.
            doc.saved = scripts.read(&doc.file).unwrap_or_default();
            doc.conflict = false;
        }
    }

    pub fn create(&mut self, scripts: &mut Scripts) {
        let Some(name) = self.new_name.as_deref() else { return };
        match scripts.create(name) {
            Ok(file) => {
                self.new_name = None;
                self.error.clear();
                self.request(file);
            }
            Err(error) => self.error = error,
        }
    }

    /// Deletes the open script, with whatever was unsaved in it.
    pub fn delete(&mut self, scripts: &mut Scripts) -> Option<String> {
        self.confirm_delete = false;
        let file = self.doc.as_ref()?.file.clone();
        match scripts.delete(&file) {
            Ok(()) => {
                self.doc = None;
                self.error.clear();
                Some(file)
            }
            Err(error) => {
                self.error = format!("cannot delete {file}: {error}");
                None
            }
        }
    }
}
