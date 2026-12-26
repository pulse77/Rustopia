//! The menu's features as commands, for `runtime/commands.rs`. They use the same routes, toggles
//! and tools as the panel.
use super::settings::{Flag, FarmMode, Knob, PathMode, Waypoint};
use super::{ModMenu, automation, netdebug, pathfind};
use crate::network::Connection;
use serde_json::{Map, Value, json};

fn named<T: serde::de::DeserializeOwned>(value: &Value, what: &str) -> Result<T, String> {
    serde_json::from_value(value.clone()).map_err(|_| format!("unknown {what} {value}"))
}

fn tiles_json(tiles: &[[i32; 2]], limit: usize) -> Value {
    json!(tiles.iter().take(limit).map(|t| json!({ "x": t[0], "y": t[1] })).collect::<Vec<_>>())
}

impl ModMenu {
    /// Runs a menu command. `None` means the name is not a menu command.
    pub fn command(&mut self, connection: Option<&mut Connection>, cmd: &str, request: &Value) -> Option<Result<Value, String>> {
        self.menu_command(connection, cmd, request).transpose()
    }

    fn menu_command(&mut self, connection: Option<&mut Connection>, cmd: &str, request: &Value) -> Result<Option<Value>, String> {
        let int = |key: &str| request[key].as_i64().ok_or(format!("{key} is required"));
        let text = |key: &str| request[key].as_str().ok_or(format!("{key} is required"));
        let done = Ok(Some(json!({ "ok": true })));
        // These need no connection.
        match cmd {
            "route_status" => {
                return Ok(Some(json!({
                    "ok": true, "id": self.route_id, "active": self.route.active(), "result": self.route_end,
                })));
            }
            "route_cancel" => {
                self.cancel_route();
                return done;
            }
            "mods" => return Ok(Some(self.mods_json())),
            "mod_set" => {
                let flag: Flag = named(&request["name"], "flag")?;
                let on = request["on"].as_bool().ok_or("on must be true or false")?;
                let previous = self.settings.on(flag);
                self.set_flag(flag, on);
                return Ok(Some(json!({ "ok": true, "previous": previous })));
            }
            "knob_set" => {
                let knob: Knob = named(&request["name"], "setting")?;
                let value = request["value"].as_f64().filter(|v| v.is_finite()).ok_or("value must be a number")?;
                let previous = self.settings.knob(knob);
                self.settings.set_knob(knob, value as f32);
                return Ok(Some(json!({ "ok": true, "previous": previous, "value": self.settings.knob(knob) })));
            }
            "waypoints" => {
                let key = self.world_key();
                let list: Vec<_> = self
                    .settings
                    .waypoints
                    .get(&key)
                    .into_iter()
                    .flatten()
                    .map(|w| {
                        let tile = pathfind::key(w.position, [20., 30.]);
                        json!({ "name": w.name, "tile_x": tile[0], "tile_y": tile[1] })
                    })
                    .collect();
                return Ok(Some(json!({ "ok": true, "waypoints": list })));
            }
            "waypoint_remove" => {
                let (key, name) = (self.world_key(), text("name")?);
                let list = self.settings.waypoints.entry(key).or_default();
                let before = list.len();
                list.retain(|w| w.name != name);
                if list.len() == before {
                    return Err(format!("no waypoint named {name}"));
                }
                return done;
            }
            "farm" => {
                let item = match &request["item"] {
                    Value::Null => None,
                    id => Some(id.as_u64().and_then(|id| u16::try_from(id).ok()).ok_or("item must be an item ID")?),
                };
                if request["clear"] == true {
                    self.auto.area = None;
                }
                if !request["x1"].is_null() {
                    self.auto.area =
                        Some([int("x1")? as i32, int("y1")? as i32, int("x2")? as i32, int("y2")? as i32]);
                }
                if !request["mode"].is_null() {
                    self.settings.farm_mode = named::<FarmMode>(&request["mode"], "farm mode")?;
                }
                if let Some(id) = item {
                    // A seed stands for its block.
                    self.settings.farm_crop = Some(id & !1);
                }
                self.stop_farm_route();
                self.auto.reset_farm();
                return done;
            }
            "find_tiles" | "ready_trees" | "waypoint_add" | "recorder" | "teleport" | "route_start" | "grab" | "net_inject" => {}
            _ => return Ok(None),
        }
        let c = connection.ok_or("not connected")?;
        match cmd {
            "find_tiles" => {
                let query = match &request["item"] {
                    Value::String(name) => name.clone(),
                    Value::Number(id) => id.to_string(),
                    _ => return Err("item must be a name or an ID".into()),
                };
                let (world, items) =
                    c.session.world.as_ref().zip(c.session.items.as_ref()).ok_or("no loaded world")?;
                let found = automation::search(world, items, &query)?;
                let limit = request["limit"].as_u64().unwrap_or(2000) as usize;
                Ok(Some(json!({ "ok": true, "tiles": tiles_json(&found, limit) })))
            }
            "ready_trees" => {
                let now = c.clock();
                let (world, items) =
                    c.session.world.as_ref().zip(c.session.items.as_ref()).ok_or("no loaded world")?;
                let trees = automation::ready_trees(world, items, now);
                Ok(Some(json!({ "ok": true, "tiles": tiles_json(&trees, usize::MAX) })))
            }
            "waypoint_add" => {
                let name = text("name")?.trim().to_string();
                if name.is_empty() {
                    return Err("name is required".into());
                }
                let position = c.session.avatars.local().map(|p| p.position).ok_or("no local avatar")?;
                let key = self.world_key();
                let list = self.settings.waypoints.entry(key).or_default();
                list.retain(|w| w.name != name);
                list.push(Waypoint { name, position });
                done
            }
            "recorder" => {
                match text("action")? {
                    "record" => {
                        self.recorder.stop();
                        if !self.recorder.recording() {
                            self.recorder.toggle_record(c);
                        }
                    }
                    "stop" => {
                        if self.recorder.recording() {
                            self.recorder.toggle_record(c);
                        }
                        self.recorder.stop();
                    }
                    "play" => {
                        if !self.recorder.playing() {
                            self.recorder.toggle_play(c);
                        }
                        if !self.recorder.playing() {
                            return Err(self.recorder.status.clone());
                        }
                    }
                    other => return Err(format!("unknown recorder action {other}")),
                }
                done
            }
            "teleport" => {
                let tile = Self::world_tile(c, [int("x")? as i32, int("y")? as i32])?;
                self.cancel_route();
                let player = c.session.avatars.local_mut().ok_or("no local avatar")?;
                player.correct(pathfind::place(tile, player.size))?;
                done
            }
            "route_start" => {
                let tile = Self::world_tile(c, [int("x")? as i32, int("y")? as i32])?;
                let mode = match request["mode"].as_str() {
                    Some("walk") => PathMode::Walk,
                    Some("fly") => PathMode::Fly,
                    _ => return Err("mode must be walk or fly".into()),
                };
                if c.session.avatars.local().is_none() || c.session.items.is_none() {
                    return Err("no local avatar".into());
                }
                self.follow = None;
                self.start_route_as(c, tile, mode);
                self.route.no_wait = request["no_wait"] == true;
                // An instant flight ends at once; only a planning failure leaves its reason here.
                if !self.route.active() && self.route_end != "arrived" {
                    return Err(self.status.clone());
                }
                Ok(Some(json!({ "ok": true, "id": self.route_id })))
            }
            "grab" => {
                let tile = Self::world_tile(c, [int("x")? as i32, int("y")? as i32])?;
                let (sent, returned) = self.grab(c, tile)?;
                Ok(Some(json!({ "ok": true, "sent": sent, "returned": returned })))
            }
            "hop" => {
                let tile = Self::world_tile(c, [int("x")? as i32, int("y")? as i32])?;
                self.hop(c, tile)?;
                done
            }
            "net_inject" => {
                let bytes = netdebug::fake_packet(text("text")?, c.session.avatars.local_id, c.session.profile)?;
                c.inject_incoming(&bytes)?;
                done
            }
            _ => Ok(None),
        }
    }

    fn world_tile(c: &Connection, tile: [i32; 2]) -> Result<[i32; 2], String> {
        let world = c.session.world.as_ref().ok_or("no loaded world")?;
        crate::interaction::index(world, tile)?;
        Ok(tile)
    }

    fn set_flag(&mut self, flag: Flag, on: bool) {
        if self.settings.on(flag) != on {
            self.flip(flag);
        }
    }

    fn mods_json(&mut self) -> Value {
        // Debug names equal the saved (serde) names for these plain enums.
        let flags: Map<String, Value> =
            Flag::ALL.iter().map(|f| (format!("{f:?}"), json!(self.settings.on(*f)))).collect();
        let mut knobs = Map::new();
        for knob in Knob::PHYSICS.iter().chain(Knob::GENERAL) {
            knobs.insert(format!("{knob:?}"), json!(self.settings.knob(*knob)));
        }
        let counts = self.auto.cycle.counts();
        json!({
            "ok": true,
            "flags": flags,
            "settings": knobs,
            "farm": {
                "area": self.auto.area,
                "mode": self.settings.farm_mode,
                "status": self.auto.status,
                "crop": self.settings.farm_crop.or(self.auto.cycle.crop.map(|crop| crop.block)),
                "harvested": counts.harvested,
                "broken": counts.broken,
                "planted": counts.planted,
                "collected": counts.collected,
            },
            "recorder": {
                "recording": self.recorder.recording(),
                "playing": self.recorder.playing(),
                "actions": self.recorder.recording.actions.len(),
            },
        })
    }

    /// Takes the panel's script requests and this frame's keys.
    #[cfg(feature = "lua")]
    pub fn take_lua_input(&mut self) -> super::lua::Input {
        super::lua::Input {
            requests: std::mem::take(&mut self.lua.requests),
            keys: std::mem::take(&mut self.lua.keys),
            autorun: self.settings.lua_autorun.clone(),
        }
    }

    /// Puts back what a stopped script had changed.
    #[cfg(feature = "lua")]
    pub fn undo(&mut self, undo: &super::lua::Undo) {
        if undo.moved {
            self.cancel_route();
        }
        for (name, on) in &undo.flags {
            if let Ok(flag) = named::<Flag>(&json!(name), "flag") {
                self.set_flag(flag, *on);
            }
        }
        for (name, value) in &undo.settings {
            if let Ok(knob) = named::<Knob>(&json!(name), "setting") {
                self.settings.set_knob(knob, *value);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_and_settings_change_by_name() {
        let mut menu = ModMenu::default();
        let reply = menu.command(None, "mod_set", &json!({ "name": "Fly", "on": true })).unwrap().unwrap();
        assert_eq!(reply["previous"], false);
        assert!(menu.settings.on(Flag::Fly));
        assert!(menu.command(None, "mod_set", &json!({ "name": "Nope", "on": true })).unwrap().is_err());
        let reply = menu.command(None, "knob_set", &json!({ "name": "FlySpeed", "value": 900 })).unwrap().unwrap();
        assert_eq!((reply["previous"].as_f64(), reply["value"].as_f64()), (Some(400.), Some(900.)));
        assert!(menu.command(None, "chat", &json!({})).is_none());
    }

    #[test]
    fn the_full_cycle_is_set_up_by_command() {
        let mut menu = ModMenu::default();
        let farm = json!({ "x1": 1, "y1": 3, "x2": 6, "y2": 3, "mode": "Cycle", "item": 3 });
        menu.command(None, "farm", &farm).unwrap().unwrap();
        assert_eq!((menu.settings.farm_mode, menu.settings.farm_crop), (FarmMode::Cycle, Some(2)));
        let mods = menu.command(None, "mods", &json!({})).unwrap().unwrap();
        assert_eq!(mods["farm"]["area"], json!([1, 3, 6, 3]));
        assert_eq!((&mods["farm"]["mode"], &mods["farm"]["crop"]), (&json!("Cycle"), &json!(2)));
        assert_eq!(mods["farm"]["harvested"], 0);
        assert!(menu.command(None, "farm", &json!({ "item": 70000 })).unwrap().is_err());
        // The choices are saved with the other settings, and older files still load.
        let saved = serde_json::to_vec(&menu.settings).unwrap();
        let back: super::super::settings::ModSettings = serde_json::from_slice(&saved).unwrap();
        assert_eq!((back.farm_mode, back.farm_crop), (FarmMode::Cycle, Some(2)));
        let old: super::super::settings::ModSettings = serde_json::from_str("{\"farm_mode\":\"Plant\"}").unwrap();
        assert_eq!((old.farm_mode, old.farm_crop, old.keep_seeds), (FarmMode::Plant, None, 0.));
    }

    #[test]
    fn every_listed_name_round_trips() {
        for flag in Flag::ALL {
            assert_eq!(named::<Flag>(&json!(format!("{flag:?}")), "flag").unwrap(), *flag);
        }
        for knob in Knob::PHYSICS.iter().chain(Knob::GENERAL) {
            assert_eq!(named::<Knob>(&json!(format!("{knob:?}")), "setting").unwrap(), *knob);
        }
    }
}
