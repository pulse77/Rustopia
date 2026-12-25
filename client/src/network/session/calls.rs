//! The server's calls, such as `OnSpawn`: some wait for their time, and each goes to the first
//! part of the session that knows its name.
use super::*;

impl Session {
    /// Game packet 1.
    pub(super) fn receive_call(&mut self, update: &Update, now: Duration) -> Result<(), String> {
        let modern = self.profile.modern();
        let slots = match wire::variants_for_profile(update.extension, self.profile) {
            Ok(slots) => slots,
            // 5.63 0x1405659fc: "Error reading function packet, ignoring".
            Err(error) if modern => {
                let size = update.extension.len();
                self.log.event(format_args!("ignored unreadable function packet bytes={size} error={error}"));
                return Ok(());
            }
            Err(error) => return Err(error),
        };
        self.note_admission_call(&slots[0]);
        // 5.63 packet 1 (0x1405659ca) calls at once only for delay -1; any other
        // delay, 0 included, goes through the message manager, which runs after
        // the received packets (here: tick after poll).
        let at_once = if modern { update.delay == -1 } else { update.delay <= 0 };
        if at_once {
            return self.callback_for(update.net_id, slots);
        }
        // Restored worlds can still send actor updates after quit_to_exit.
        // Keep global callbacks (including the selector and redirects).
        if modern
            && self.selector_exit_sent
            && self.state == State::AwaitWorldSelect
            && update.net_id > 0
            && matches!(&slots[0], Some(Variant::String(name))
                if matches!(name.as_slice(), b"OnSetPos" | b"OnSetClothing" | b"OnSetFreezeState"))
        {
            return Ok(());
        }
        self.queue_callback(now, update.delay.max(0), update.net_id, update.extension.len(), slots)
    }

    /// Schedule a callback `delay` ms from now. Multiple delayed events per player can
    /// arrive in one poll, so queue depth and retained strings are bounded independently.
    pub(super) fn queue_callback<const N: usize>(
        &mut self,
        now: Duration,
        delay: i32,
        net_id: i32,
        size: usize,
        slots: [Option<Variant>; N],
    ) -> Result<(), String> {
        let limit = if self.profile.modern() { 4096 } else { 64 };
        if self.pending_bytes_upper_bound + size > wire::MAX_PACKET {
            let values = self.pending.iter().flat_map(|(_, _, slots)| slots.iter().flatten());
            self.pending_bytes_upper_bound =
                values.map(|value| if let Variant::String(bytes) = value { bytes.capacity() } else { 0 }).sum();
        }
        let depth = self.pending.len();
        if depth >= limit || self.pending_bytes_upper_bound + size > wire::MAX_PACKET {
            self.log.event(format_args!("delayed callback limit depth={depth} incoming={size}"));
            return Err("delayed callback queue exceeded its resource limit".into());
        }
        if depth >= 64 && depth.is_power_of_two() {
            self.log.event(format_args!("delayed callback burst depth={depth} delay_ms={delay} actor={}", net_id > 0));
        }
        self.pending_bytes_upper_bound += size;
        self.pending.push((now + Duration::from_millis(delay as u64), net_id, padded(slots)));
        Ok(())
    }

    pub(super) fn call_pending(&self, wanted: &[u8]) -> bool {
        self.pending.iter().any(|(_, _, slots)| matches!(&slots[0], Some(Variant::String(name)) if name == wanted))
    }

    pub(super) fn run_pending_calls(&mut self, now: Duration) -> Result<(), String> {
        let mut i = 0;
        while i < self.pending.len() {
            if self.pending[i].0 <= now {
                let (_, net_id, slots) = self.pending.remove(i);
                self.call(net_id, &slots)?;
            } else {
                i += 1;
            }
        }
        Ok(())
    }

    #[cfg(test)]
    pub(super) fn callback(&mut self, slots: [Option<Variant>; 6]) -> Result<(), String> {
        self.callback_for(-1, slots)
    }

    /// Carries out a call at once, for the avatar `net_id` or for the game itself (-1).
    pub(super) fn callback_for<const N: usize>(
        &mut self,
        net_id: i32,
        slots: [Option<Variant>; N],
    ) -> Result<(), String> {
        self.call(net_id, &padded(slots))
    }

    fn call(&mut self, net_id: i32, slots: &Slots) -> Result<(), String> {
        let Some(Variant::String(name)) = &slots[0] else {
            return Err("callback name must be a string in slot zero".into());
        };
        self.observe_call(net_id, name, slots);
        if self.state == State::AwaitAcceptance && matches!(name.as_slice(), b"OnTextOverlay" | b"OnAddNotification") {
            self.receive_overlay_notice(&slots[1..]);
            return Ok(());
        }
        if self.state == State::WorldLoaded {
            self.note_activation_call(name, slots);
        }
        let modern = self.profile.modern();
        if self.common_call(net_id, name, slots)?
            || modern && self.social_callback(net_id, name, slots)?
            || modern && self.trade_callback(name, slots)?
            || modern && self.dungeon_start_call(name, slots)
            || self.modern_callback(net_id, slots)?
            || modern && self.window_call(name, slots)?
            || modern && self.server_call(net_id, slots)?
        {
            return Ok(());
        }
        if net_id == -1 { self.game_call(name, slots) } else { self.avatar_call(net_id, name, slots) }
    }

    /// Shows a call to scripts, unless it could carry credentials.
    fn observe_call(&mut self, net_id: i32, name: &[u8], slots: &Slots) {
        if self.events.is_none() || !self.observable() || diagnostics::private_callback(name) {
            return;
        }
        let given = slots.iter().rposition(Option::is_some).map_or(0, |i| i + 1);
        let slots = slots[..given].iter().map(|slot| slot.clone().unwrap_or(Variant::Int(0))).collect();
        if let Some(events) = &mut self.events {
            events.push(diagnostics::SessionEvent::Callback { net_id, slots });
        }
    }

    /// Calls that may be the answer to a used door.
    fn note_activation_call(&mut self, name: &[u8], slots: &Slots) {
        match name {
            b"OnSendToServer" => self.activation_reply("redirect"),
            b"OnRequestWorldSelectMenu" => self.activation_reply("selector"),
            b"OnFailedToEnterWorld" => self.activation_reply("entry denied"),
            b"OnDialogRequest" => self.activation_reply("dialog"),
            b"OnConsoleMessage" | b"OnTextOverlay" => {
                if let Some(Variant::String(text)) = &slots[1] {
                    self.activation_notice(text);
                }
            }
            _ => {}
        }
    }

    /// Calls handled alike in every version, whoever they are for.
    fn common_call(&mut self, net_id: i32, name: &[u8], slots: &Slots) -> Result<bool, String> {
        match name {
            b"SetHasGrowID" | b"GrowIDChanged" => self.grow_id_changed(name, slots)?,
            b"OnReceivedTodaysDate" => {
                let field = |i: usize| match slots[i] {
                    Some(Variant::Float(v)) => v as i32,
                    Some(Variant::UInt(v)) => f32::from_bits(v) as i32,
                    Some(Variant::Int(v)) => f32::from_bits(v as u32) as i32,
                    _ => 0,
                };
                // totalPlayedTime is stored as uint32 natively; the i32 keeps the same truncation
                // for the values the server sends.
                self.todays_date = Some([field(1), field(2), field(3), field(4)]);
            }
            b"OnUpdateRespawnTimeout" => {
                // 5.43 GameLogicComponent::OnUpdateRespawnTimeout 140bc59e0 (5.63 140563320?):
                // a positive int32 sets isHaveRespawnTimeout, which Tile::IsCollidable reads.
                self.respawn_timeout = variant_u32(&slots[1]) as i32 > 0;
                if let Some(world) = &mut self.world {
                    world.respawn_timeout = self.respawn_timeout;
                }
                bump(&mut self.scene_revision);
            }
            b"OnSetCurrentWeather" | b"OnSetBaseWeather" if self.state == State::WorldLoaded => {
                self.weather_changed(name == b"OnSetCurrentWeather", &slots[1]);
            }
            b"OnRequestPlasmaGlobeHeartLocalHour" => {
                // 5.43 NetAvatar::OnRequestPlasmaGlobeHeartLocalHour 140b7d390 (5.63 140510f20 ->
                // 14056aa30): reply with the local hour from GetDateAndTime.
                self.outgoing.text(&format!("action|PlasmaGlobeHeartLocalHour\nlocalHour|{}\n", local_hour()));
            }
            b"OnItemEffect" => self.item_effect(slots)?,
            b"OnParticleEffect" => self.particle_effect(slots)?,
            b"OnParticleEffectV2" => {
                self.particle_effect_v2(slots);
                // Kept with the other server calls as well.
                return Ok(false);
            }
            b"BombDetonated" => self.bomb_detonated(net_id, slots),
            b"OnAvatarBePaintBalled" => self.paintballed(net_id, slots),
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Windows 1401b1350 (current) and 1401b11dc (base).
    fn weather_changed(&mut self, current: bool, value: &Option<Variant>) {
        let value = match *value {
            Some(Variant::Int(v)) => u16::try_from(v).ok(),
            Some(Variant::UInt(v)) => u16::try_from(v).ok(),
            _ => None,
        };
        let map = self.world.as_mut().and_then(|world| world.serialization.as_mut());
        let (Some(value), Some(map)) = (value, map) else { return };
        let previous = map.active_weather();
        if current {
            map.current_weather = value;
        } else {
            map.base_weather = value;
        }
        let active = map.active_weather();
        let refreshed = previous == active && current && crate::weather::refreshes(active);
        if previous == active && !refreshed {
            return;
        }
        bump(&mut self.scene_revision);
        // 0 and 4 share one background when the base is ordinary.
        let silent = !current || map.base_weather == 0 && matches!((previous, active), (0, 4) | (4, 0));
        if !silent {
            // A full queue only loses the effect, never the weather change.
            let _ = self.queue_sound(b"audio/terraform.wav", self.clock);
        }
    }

    /// Calls for the game itself that nothing before has handled.
    fn game_call(&mut self, name: &[u8], slots: &Slots) -> Result<(), String> {
        let in_world = self.state == State::WorldLoaded;
        match name {
            ACCEPT if self.state == State::AwaitAcceptance => self.accept_logon(slots)?,
            b"OnRequestWorldSelectMenu" => self.open_world_menu(slots)?,
            b"OnFailedToEnterWorld" => self.world_denied(),
            b"OnDialogRequest" => self.open_dialog(slots, false)?,
            b"OnCardBattleDialogRequest" => self.open_dialog(slots, true)?,
            b"OnConsoleMessage" => self.receive_console_message(slots),
            b"OnSpawn" if in_world => self.avatar_entered(slots)?,
            b"OnRemove" if in_world => self.avatar_left(slots)?,
            b"FTUESetInventoryUIHeightPercent" => {
                let percent = if let Some(Variant::Float(v)) = slots[1] { v } else { 0. };
                self.touch.inventory_percent = Some(percent);
            }
            // 5.63 14055a130 (registered at 1405557f4): GameLogic +0x3d4 = variant 0 != 0.
            b"OnFTUEWorldSwitchSetActive" => self.touch.ftue_switch = variant_flag(&slots[1]).unwrap_or(false),
            b"OnZoomCamera" if in_world => {
                if let Some(Variant::Float(scale)) = slots[1] {
                    if !scale.is_finite() || scale <= 0. {
                        return Err("invalid zoom scale".into());
                    }
                    // Native sentinel chooses device-dependent best zoom; current logical viewport default.
                    self.avatars.zoom = if scale == 10000. { 2. } else { scale.clamp(0.01, 64.) };
                }
            }
            b"OnSendToServer" => self.fail("server redirect requires an unimplemented transfer flow"),
            _ => {}
        }
        Ok(())
    }
}

/// A call given with fewer arguments than it could have.
fn padded<const N: usize>(slots: [Option<Variant>; N]) -> Slots {
    let mut slots = slots.into_iter();
    std::array::from_fn(|_| slots.next().flatten())
}

/// A numeric callback argument as the native `m_as_uint32s[0]` read; a missing slot is 0
/// (Variant::Set(0) on TYPE_UNUSED). Floats convert by value.
pub(super) fn variant_u32(slot: &Option<Variant>) -> u32 {
    match *slot {
        Some(Variant::UInt(v)) => v,
        Some(Variant::Int(v)) => v as u32,
        Some(Variant::Float(v)) => v as i64 as u32,
        Some(Variant::UInt64(v)) => v as u32,
        _ => 0,
    }
}

/// Whether an integer argument is set, or None when it is no integer.
pub(super) fn variant_flag(slot: &Option<Variant>) -> Option<bool> {
    match *slot {
        Some(Variant::Int(v)) => Some(v != 0),
        Some(Variant::UInt(v)) => Some(v != 0),
        _ => None,
    }
}

/// The local wall-clock hour (0-23), as Proton GetDateAndTime gives it.
fn local_hour() -> u32 {
    #[cfg(windows)]
    {
        // SAFETY: SYSTEMTIME is plain data; GetLocalTime only writes the struct it is given.
        let mut time: windows_sys::Win32::Foundation::SYSTEMTIME = unsafe { std::mem::zeroed() };
        unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut time) };
        u32::from(time.wHour)
    }
    #[cfg(not(windows))]
    {
        // No time-zone database here: fall back to UTC.
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        ((secs / 3600) % 24) as u32
    }
}
