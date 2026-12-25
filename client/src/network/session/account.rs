//! The GrowID that the game server confirms.
use super::calls::variant_flag;
use super::*;

impl Session {
    /// Windows1401adbec /1401ade94, NetGame+0x1f4. Reads all arguments before changing
    /// state, so malformed callbacks cannot partially commit.
    pub(super) fn grow_id_changed(&mut self, name: &[u8], slots: &Slots) -> Result<(), String> {
        let enabled = variant_flag(&slots[1]).ok_or("GrowID callback needs an integer flag")?;
        let mut update = None;
        if enabled {
            let Some(Variant::String(id)) = &slots[2] else {
                return Err("GrowID callback needs an account name".into());
            };
            let id = String::from_utf8(id.clone()).map_err(|_| "invalid GrowID encoding")?;
            let password = match &slots[3] {
                _ if name != b"SetHasGrowID" => None,
                Some(Variant::String(password)) => {
                    Some(String::from_utf8(password.clone()).map_err(|_| "invalid password encoding")?)
                }
                // Modern 5.62 authenticates through the identity provider;
                // the game callback may confirm only the name and must not
                // overwrite the issued session with a legacy password field.
                None if self.profile.modern() => None,
                _ => return Err("SetHasGrowID needs a password string".into()),
            };
            update = Some((id, password));
        }
        self.has_grow_id = enabled;
        self.grow_id_deadline = None;
        self.confirmed_account = update.as_ref().map(|(id, _)| id.clone());
        if let Some((id, password)) = update {
            // A web sign-in learns its name here; transfers then send it.
            if let Some(session) = &mut self.options.auth_session {
                session.account.adopt_name(&id);
            }
            // A following rename in the same network poll must not discard
            // the password supplied by SetHasGrowID just before it.
            let password = password.or_else(|| self.account_update.take().and_then(|(_, p)| p));
            self.account_update = Some((id, password));
        }
        Ok(())
    }

    /// Asks for the form that creates a GrowID.
    pub(super) fn request_grow_id(&mut self) -> Result<(), String> {
        if self.has_grow_id {
            return Err("This player already has a GrowID.".into());
        }
        if self.grow_id_deadline.is_none() {
            // Rewrite feedback policy; the native client waits silently.
            self.grow_id_deadline = Some(self.clock + Duration::from_secs(10));
            self.outgoing.text("action|growid\n");
        }
        Ok(())
    }

    pub(super) fn expire_grow_id_request(&mut self, now: Duration) {
        if self.grow_id_deadline.take_if(|deadline| now >= *deadline).is_some() {
            self.interaction_hint =
                "The server did not send a GrowID form. This server may not support account creation.".into();
            self.push_console_line(self.interaction_hint.clone());
        }
    }
}
