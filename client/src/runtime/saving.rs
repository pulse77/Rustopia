//! Keeping the settings: our own save while playing, and the `--write-save` export.
use super::client::{Client, field};
use crate::save::Save;
use bevy::prelude::*;

/// The save records of `Client::toggles`.
pub(super) const TOGGLES: [&str; 5] = ["touch", "enter", "rememberZoom", "useSpacebarForPunch", "addJump"];

impl Client {
    /// The option "Remember zoom".
    pub fn remembers_zoom(&self) -> bool {
        self.toggles[2]
    }

    /// Space punches instead of jumping.
    pub fn space_punches(&self) -> bool {
        self.toggles[3]
    }

    /// The loaded records with this session's settings applied. A typed password
    /// is included only for an explicit export.
    pub fn collect(&self, with_password: bool) -> Result<Save, String> {
        let settings = &self.settings;
        let mut save = self.source.clone();
        if self.edited_fields[field::NAME] {
            save.set("name", 2, settings.name.as_bytes().to_vec());
        }
        if self.edited_fields[field::GROW_ID] {
            save.set("tankid_name", 2, settings.grow_id.as_bytes().to_vec());
        }
        save.set("tankid_checkbox", 5, u32::from(settings.use_grow_id).to_le_bytes().to_vec());
        for (key, value) in [
            ("music_vol", settings.music_volume),
            ("sfx_vol", settings.sfx_volume),
            ("graphic_detail", settings.graphic_detail),
            ("start_vol", settings.start_volume),
            ("speech_bubble_opacity", settings.bubble_opacity),
            ("zoomSave", self.zoom_save),
        ] {
            save.set(key, 1, value.to_le_bytes().to_vec());
        }
        for (key, value) in TOGGLES.iter().zip(self.toggles) {
            save.set(key, 5, u32::from(value).to_le_bytes().to_vec());
        }
        if with_password && self.edited_fields[field::PASSWORD] {
            save.set_password(&settings.password).map_err(|e| e.to_string())?;
        }
        Ok(save)
    }

    fn export(&mut self) -> Result<(), String> {
        let Some(path) = self.output.as_ref().filter(|_| !self.output_written) else { return Ok(()) };
        self.collect(true)?.write_new(path).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
        self.output_written = true;
        Ok(())
    }
}

/// Stores changed settings shortly after the edit, because iOS can end the app
/// without notice. `--write-save` still exports on exit.
pub(super) fn persist(
    mut exit: MessageReader<AppExit>,
    mut client: ResMut<Client>,
    time: Res<Time<Real>>,
    mut next: Local<f32>,
    #[cfg(feature = "mod-menu")] mods: Res<crate::mod_menu::ModMenu>,
) {
    let exiting = exit.read().next().is_some();
    #[cfg(feature = "mod-menu")]
    if exiting {
        mods.save();
    }
    if !exiting && time.elapsed_secs() < *next {
        return;
    }
    *next = time.elapsed_secs() + 0.5;
    if let Some(mut auto) = client.auto_save.take() {
        match client.collect(false) {
            Ok(save) => auto.tick(&save, exiting),
            Err(error) => eprintln!("{error}"),
        }
        client.auto_save = Some(auto);
    }
    if exiting && let Err(error) = client.export() {
        eprintln!("{error}");
    }
}
