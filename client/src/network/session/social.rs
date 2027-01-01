// SPDX-License-Identifier: MIT
//! Observed pid1240 message envelopes and actor-specific state.
use super::*;
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct Social {
    pub details: HashMap<i32, ActorDetails>,
    pub(super) notice: Option<(String, Duration)>,
}

#[derive(Default)]
pub(super) struct ActorDetails {
    pub(super) guild: [u32; 4],
    roles: [u32; 3],
    billboard: Option<(u32, String, u32, u32)>,
    transform: Option<u32>,
    last_equipped: Option<u32>,
    pub(super) owner_friend: bool,
    /// OnChangeRoleIcon 140b79860 (NetAvatar::roleIcon) and OnChangeRoleSkin 140b79950
    /// (AvatarData role skin type). Native also mirrors them into the app vars roleIcon and
    /// roleSkin and gives the skin to the render data; neither is drawn here.
    pub(super) role_icon: Option<i32>,
    pub(super) role_skin: Option<u32>,
    /// OnChangeAirBalloonStyle 140b794f0 (render m_pAirBalloonStyle).
    pub(super) air_balloon_style: Option<i32>,
    /// OnChangePlasmaGlobeHeartStyle 140b79660: (style, last style); slot 2 non-zero
    /// changes only the style.
    pub(super) plasma_globe_style: Option<(i32, i32)>,
    /// OnFlagMay2019 140b7a5b0 (m_flagsMay2019).
    pub(super) flags_may_2019: u32,
    /// OnFashionShowUpdate 140b7a4f0 (mIsInFashionShow).
    pub(super) in_fashion_show: bool,
    /// OnTeaSoakedUpdate 140b7eab0 (render m_teaSoakedMod, never cleared there).
    pub(super) tea_soaked: bool,
    /// OnAddRemoveItemTag 140b78c30: render m_itemTags, item -> tags; slot 3 zero removes.
    pub(super) item_tags: HashMap<i32, Vec<String>>,
    /// Cosmetic render-object variables, keyed by callback. Each NetAvatar handler forwards
    /// to a <Name>RenderObjectVars::Set (5.43 140af16e0..140af30f0) that keeps these values:
    /// BannerBandolier (item, pattern), CernuousMask (aura, particle), EqAura (item),
    /// MinokawaWings (state), MusicalMaestro (item), ScarfOfSeasons (color, punch), and the
    /// RiftCape/RiftWings option bit fields (slot 1 raw). Also the render-data items set
    /// directly by NetAvatar: BalloonBunny (bunnyHatID, 140b79120), MadHatter (madHatID,
    /// 140b7b820) and PineapplePizzaPaddle (m_handItemOverrideFrameIndex, 140b7beb0).
    pub(super) cosmetics: HashMap<&'static str, [i32; 2]>,
    /// OnPianoWingsUpdate 140b7be10: notes, volume, equipping (slot 3 == 1);
    /// the notes pointer restarts at 0.
    pub(super) piano_wings: Option<(String, i32, bool)>,
    /// OnDaylightDragon 140b79fc0: (index, slot 2 == 1, has extra, extra a, extra b, extra
    /// c); the extras (slots 4-6) are read only when slot 3 == 1, else 0, 0, -1. Native calls
    /// SetDaylightDragon only when the index changes.
    pub(super) daylight_dragon: Option<(i32, bool, bool, u32, u32, i32)>,
    /// OnInfinityAura/Crown/Weapon (5.43 140b7a970/980/990 -> RenderObjectVars::Set
    /// 140af18d0/140af1da0/140af2420): kept raw as (slot 1, slot 2 numbers, preset text);
    /// the comma-separated presets are not decoded.
    pub(super) infinity: HashMap<&'static str, (u32, u32, String)>,
    /// OnItemVariablesHasChanged 140b7a9e0: item -> the variables text handed to that item's
    /// ItemConfigRenderObject::OnUpdateVariablesFromServer.
    pub(super) item_variables: HashMap<u32, String>,
}

// Strip only structured chat headers, never a prefix inside the user message.
pub(super) fn chat_text(text: &[u8]) -> &[u8] {
    let Some(body) = text.strip_prefix(b"CP:") else {
        return text;
    };
    let Some(pl) = body.windows(4).position(|w| w == b"_PL:") else {
        return text;
    };
    let rest = &body[pl + 4..];
    let Some(oid) = rest.windows(5).position(|w| w == b"_OID:") else {
        return text;
    };
    if !body[..pl]
        .iter()
        .chain(&rest[..oid])
        .all(u8::is_ascii_digit)
    {
        return text;
    }
    let rest = &rest[oid + 5..];
    let Some(end) = rest.iter().take(65).position(|b| *b == b'_') else {
        return text;
    };
    let msg = &rest[end + 1..];
    msg.strip_prefix(b"_CT:")
        .or_else(|| msg.strip_prefix(b"player_chat="))
        .or_else(|| msg.strip_prefix(b"CT:"))
        .unwrap_or(msg)
}

pub(super) fn entry_flags(text: &[u8], name: &[u8]) -> Option<Vec<String>> {
    let text = std::str::from_utf8(text)
        .ok()?
        .strip_prefix("World ")?
        .strip_prefix("`w")?
        .strip_prefix(std::str::from_utf8(name).ok()?)?;
    let (list, suffix) = text.strip_prefix(" `0[")?.split_once(']')?;
    if !suffix.starts_with("`` `` entered.") {
        return None;
    }
    let mut flags = Vec::new();
    for field in list.split(',') {
        let mut chars = field.chars();
        let mut plain = String::new();
        while let Some(c) = chars.next() {
            if c == '`' {
                chars.next();
            } else {
                plain.push(c);
            }
        }
        let key = plain.trim().to_ascii_uppercase();
        if matches!(
            key.as_str(),
            "TRADE" | "NOPUNCH" | "IMMUNE" | "NOWAR" | "ANTIGRAVITY"
        ) && !flags.contains(&key)
        {
            flags.push(key);
        }
    }
    Some(flags)
}

impl Session {
    pub fn trade_banner(&self) -> Option<&str> {
        self.social
            .notice
            .as_ref()
            .map(|(text, _)| text.as_str())
            .filter(|text| *text == self.interaction_hint)
    }

    pub(super) fn expire_notice(&mut self) {
        if self
            .social
            .notice
            .as_ref()
            .is_some_and(|(_, end)| self.clock >= *end)
        {
            if let Some((text, _)) = self.social.notice.take() {
                if self.interaction_hint == text {
                    self.interaction_hint.clear();
                }
            }
        }
    }
    pub(super) fn social_callback(
        &mut self,
        id: i32,
        name: &[u8],
        slots: &[Option<Variant>; 7],
    ) -> Result<bool, String> {
        let text = |i: usize| match &slots[i] {
            Some(Variant::String(s)) => Ok(s.as_slice()),
            _ => Err("missing social text"),
        };
        // Many 5.63 handlers copy the variant's 32 bits without looking at its type or
        // converting them (for example 14050cef0 and 14050d920). An unused slot is 0.
        let raw = |i: usize| match slots[i] {
            Some(Variant::Int(v)) => v,
            Some(Variant::UInt(v)) => v as i32,
            Some(Variant::Float(v)) => v.to_bits() as i32,
            _ => 0,
        };
        let number = |i: usize| match slots[i] {
            Some(Variant::Int(v)) => Ok(v as u32),
            Some(Variant::UInt(v)) => Ok(v),
            _ => Err("missing social number"),
        };
        match name {
            b"SetRespawnPos" => self.receive_checkpoint(id, &slots[1])?,
            b"OnZoomCamera" => {
                if let Some(Variant::Float(v)) = slots[1] {
                    self.start_zoom(v, &slots[2])?
                }
            }
            b"OnTextOverlay" | b"OnAddNotification" => {
                let notification = name == b"OnAddNotification";
                let msg = String::from_utf8_lossy(text(if notification { 2 } else { 1 })?)
                    .chars()
                    .take(256)
                    .collect::<String>();
                self.interaction_hint = msg.clone();
                self.social.notice = Some((msg, self.clock + Duration::from_secs(4)));
                if notification
                    && let Ok(file) = text(3)
                    && !file.is_empty()
                {
                    self.queue_sound(file, self.clock)?;
                }
            }
            b"OnAction" => {
                // 14024fde8. Unknown words do nothing.
                let action = text(1)?;
                let Some(player) = self.avatars.actors.get_mut(&id) else {
                    return Ok(false);
                };
                return Ok(player.pose.act_for(action, self.profile.number()));
            }
            b"OnCountryState" => {
                if let Some(player) = self.avatars.actors.get_mut(&id) {
                    player.set_country(text(1)?);
                }
            }
            _ if !self.avatars.actors.contains_key(&id) => return Ok(false),
            b"OnSetRoleSkinsAndIcons"
            | b"OnChangeAirBalloonStyle"
            | b"OnChangePlasmaGlobeHeartStyle"
            | b"OnFlagMay2019"
            | b"OnFashionShowUpdate"
            | b"OnTeaSoakedUpdate"
            | b"OnFactionDataChanged"
            | b"OnAddRemoveItemTag"
            | b"OnBannerBandolier"
            | b"OnCernuousMask"
            | b"OnEqAura"
            | b"OnMinokawaWings"
            | b"OnMusicalMaestro"
            | b"OnScarfOfSeasons"
            | b"OnRiftCape"
            | b"OnRiftWings"
            | b"OnBalloonBunnyUpdate"
            | b"OnMadHatterUpdate"
            | b"OnPineapplePizzaPaddleUpdate"
            | b"OnPianoWingsUpdate"
            | b"OnDaylightDragon"
            | b"OnInfinityAura"
            | b"OnInfinityCrown"
            | b"OnInfinityWeapon"
            | b"OnItemVariablesHasChanged"
            | b"OnChangeRoleIcon"
            | b"OnChangeRoleSkin"
            | b"OnGuildDataChanged"
            | b"OnSetFriendOfWorldOwner"
            | b"OnBillboardChange"
            | b"OnEquipNewItem"
            | b"OnTransmutateLinkDataModified" => {
                if let Some(player) = self.avatars.actors.get_mut(&id) {
                    match name {
                        b"OnMusicalMaestro" => player.custom.maestro = raw(1),
                        b"OnPianoWingsUpdate" => {
                            let notes = text(1).unwrap_or_default().to_vec();
                            player.piano.set(notes, f32::from_bits(raw(2) as u32), number(3).unwrap_or(0) == 1);
                        }
                        _ => {}
                    }
                }
                if let Some(player) = self.avatars.actors.get_mut(&id)
                    && (player.custom.receive(name, slots) || receive_style(&mut player.styles, name, raw))
                {
                    // A banner shows an item whose picture may not be loaded yet.
                    bump(&mut self.scene_revision);
                }
                if name == b"OnBillboardChange"
                    && let (Ok(item), Ok(flags)) = (number(2), text(3))
                    && let Some(player) = self.avatars.actors.get_mut(&id)
                {
                    let (price, each) = (number(4).unwrap_or(0) as i32, number(5).unwrap_or(0) != 0);
                    player.styles.billboard.set(item, &String::from_utf8_lossy(flags), price, each);
                    bump(&mut self.scene_revision);
                }
                let detail = self.social.details.entry(id).or_default();
                match name {
                    b"OnSetRoleSkinsAndIcons" => {
                        detail.roles = [number(1)?, number(2)?, number(3)?]
                    }
                    b"OnChangeRoleIcon" => detail.role_icon = Some(raw(1)),
                    b"OnChangeAirBalloonStyle" => detail.air_balloon_style = Some(raw(1)),
                    b"OnChangePlasmaGlobeHeartStyle" => {
                        let style = raw(1);
                        let last = match (number(2).unwrap_or(0), detail.plasma_globe_style) {
                            (0, _) | (_, None) => style,
                            (_, Some((_, last))) => last,
                        };
                        detail.plasma_globe_style = Some((style, last));
                    }
                    b"OnFlagMay2019" => detail.flags_may_2019 = raw(1) as u32,
                    b"OnFashionShowUpdate" => detail.in_fashion_show = number(1).unwrap_or(0) != 0,
                    b"OnTeaSoakedUpdate" => detail.tea_soaked = true,
                    b"OnFactionDataChanged" => {
                        let text = String::from_utf8_lossy(text(4).unwrap_or_default()).into_owned();
                        let field = |key: &str| {
                            text.split('\n')
                                .find_map(|line| line.strip_prefix(key))
                                .map_or(0, |v| v.trim().parse::<i32>().unwrap_or(0))
                        };
                        let faction = crate::balloon_warz::Faction {
                            side: raw(1),
                            hit: raw(2),
                            wet: raw(3),
                            bounty_level: field("bountyLevel|"),
                            bounty_score: field("bountyScore|"),
                            war: raw(5) != 0,
                        };
                        if let Some(player) = self.avatars.actors.get_mut(&id) {
                            player.extra.balloon = faction;
                            bump(&mut self.scene_revision);
                        }
                    }
                    b"OnBannerBandolier" | b"OnScarfOfSeasons" => {
                        let key = if name == b"OnBannerBandolier" { "BannerBandolier" } else { "ScarfOfSeasons" };
                        let pair = [raw(1), raw(2)];
                        detail.cosmetics.insert(key, pair);
                    }
                    b"OnEqAura"
                    | b"OnMinokawaWings"
                    | b"OnMusicalMaestro"
                    | b"OnBalloonBunnyUpdate"
                    | b"OnMadHatterUpdate"
                    | b"OnPineapplePizzaPaddleUpdate" => {
                        let key = match name {
                            b"OnEqAura" => "EqAura",
                            b"OnMinokawaWings" => "MinokawaWings",
                            b"OnMusicalMaestro" => "MusicalMaestro",
                            b"OnBalloonBunnyUpdate" => "BalloonBunny",
                            b"OnMadHatterUpdate" => "MadHatter",
                            _ => "PineapplePizzaPaddle",
                        };
                        detail.cosmetics.insert(key, [raw(1), 0]);
                    }
                    b"OnCernuousMask" => {
                        // CernuousMaskRenderObjectVars::Set 140af1770: Type NONE..WINTER = 0..4;
                        // either value past WINTER makes the aura SUMMER, the particle stays raw.
                        let (aura, particle) = (number(1).unwrap_or(0), number(2).unwrap_or(0));
                        let aura = if aura > 4 || particle > 4 { 2 } else { aura };
                        detail.cosmetics.insert("CernuousMask", [aura as i32, particle as i32]);
                    }
                    b"OnDaylightDragon" => {
                        let index = number(1).unwrap_or(0) as i32;
                        if detail.daylight_dragon.map(|d| d.0) != Some(index) {
                            let extra = number(3).unwrap_or(0) == 1;
                            let (a, b, c) = if extra {
                                (number(4).unwrap_or(0), number(5).unwrap_or(0), number(6).unwrap_or(0) as i32)
                            } else {
                                (0, 0, -1)
                            };
                            detail.daylight_dragon =
                                Some((index, number(2).unwrap_or(0) == 1, extra, a, b, c));
                        }
                    }
                    b"OnInfinityAura" | b"OnInfinityCrown" | b"OnInfinityWeapon" => {
                        let key = match name {
                            b"OnInfinityAura" => "InfinityAura",
                            b"OnInfinityCrown" => "InfinityCrown",
                            _ => "InfinityWeapon",
                        };
                        let preset = (1..7)
                            .find_map(|i| text(i).ok())
                            .map(|t| String::from_utf8_lossy(t).into_owned())
                            .unwrap_or_default();
                        detail.infinity.insert(key, (raw(1) as u32, raw(2) as u32, preset));
                    }
                    b"OnItemVariablesHasChanged" => {
                        let values = String::from_utf8_lossy(text(2).unwrap_or_default()).into_owned();
                        if detail.item_variables.len() < 256 || detail.item_variables.contains_key(&number(1).unwrap_or(0)) {
                            detail.item_variables.insert(number(1).unwrap_or(0), values);
                        }
                    }
                    b"OnPianoWingsUpdate" => {
                        let notes = String::from_utf8_lossy(text(1).unwrap_or_default()).into_owned();
                        detail.piano_wings = Some((
                            notes,
                            raw(2),
                            number(3).unwrap_or(0) == 1,
                        ));
                    }
                    b"OnRiftCape" | b"OnRiftWings" => {
                        let key = if name == b"OnRiftCape" { "RiftCape" } else { "RiftWings" };
                        detail.cosmetics.insert(key, [number(1).unwrap_or(0) as i32, 0]);
                    }
                    b"OnAddRemoveItemTag" => {
                        let item = raw(1);
                        let tag = String::from_utf8_lossy(text(2).unwrap_or_default()).chars().take(128).collect::<String>();
                        let tags = detail.item_tags.entry(item).or_default();
                        if number(3).unwrap_or(0) == 0 {
                            tags.retain(|t| *t != tag);
                        } else if tags.len() < 64 {
                            tags.push(tag);
                        }
                    }
                    b"OnChangeRoleSkin" => detail.role_skin = Some(number(1)?),
                    b"OnGuildDataChanged" => {
                        detail.guild = [number(1)?, number(2)?, number(3)?, number(4)?];
                        if let Some(player) = self.avatars.actors.get_mut(&id) {
                            player.extra.guild = detail.guild;
                        }
                    }
                    b"OnSetFriendOfWorldOwner" => detail.owner_friend = number(1)? == 1,
                    b"OnBillboardChange" => {
                        detail.billboard = Some((
                            number(2)?,
                            String::from_utf8_lossy(text(3)?)
                                .chars()
                                .take(128)
                                .collect(),
                            number(4)?,
                            number(5)?,
                        ))
                    }
                    b"OnEquipNewItem" => detail.last_equipped = Some(number(1)?),
                    b"OnSetItemTransform" => detail.transform = Some(number(1)?),
                    b"OnClearItemTransforms" => {
                        detail.transform = None;
                        if let Some(player) = self.avatars.actors.get_mut(&id) {
                            player.extra.links.clear();
                        }
                    }
                    _ => {
                        // OnTransmutateLinkDataModified joins its five strings.
                        let joined = (1..6).filter_map(|i| text(i).ok()).collect::<Vec<_>>().concat();
                        if let Some(player) = self.avatars.actors.get_mut(&id) {
                            player.extra.links = crate::avatar::parse_links(&String::from_utf8_lossy(&joined));
                            bump(&mut self.scene_revision);
                        }
                    }
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}
#[test]
fn envelope_and_modifiers() {
    assert_eq!(chat_text(b"CP:_PL:2_OID:__CT:hello"), b"hello");
    assert_eq!(chat_text(b"CP:0_PL:4_OID:_player_chat=test"), b"test");
    assert_eq!(chat_text(b"CP:other"), b"CP:other");
    assert_eq!(
        entry_flags(
            b"World `wTEST `0[```9Trade``, `2NOPUNCH``, `2ANTIGRAVITY```0]`` `` entered.",
            b"TEST"
        )
        .unwrap(),
        ["TRADE", "NOPUNCH", "ANTIGRAVITY"]
    );
}

/// The looks of `avatar_styles.rs`; returns whether `name` was one of them.
fn receive_style(styles: &mut crate::avatar_styles::State, name: &[u8], raw: impl Fn(usize) -> i32) -> bool {
    match name {
        b"OnChangeRoleSkin" => styles.role_skin = Some(raw(1) as u32),
        b"OnChangeRoleIcon" => styles.role_icon = Some(raw(1)),
        b"OnMadHatterUpdate" => styles.mad_hat = raw(1),
        b"OnBalloonBunnyUpdate" => styles.bunny_hat = raw(1),
        b"OnChangeAirBalloonStyle" => styles.balloon_style = raw(1),
        b"OnChangePlasmaGlobeHeartStyle" => styles.set_plasma(raw(1), raw(2) != 0),
        b"OnPineapplePizzaPaddleUpdate" => styles.paddle = raw(1),
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(s: &mut Session, name: &[u8], args: Vec<Variant>) {
        let mut slots = [const { None }; 7];
        slots[0] = Some(Variant::String(name.to_vec()));
        for (slot, value) in slots[1..].iter_mut().zip(args) {
            *slot = Some(value);
        }
        assert!(s.social_callback(1, name, &slots).unwrap());
    }

    #[test]
    fn faction_data_and_style_callbacks_keep_plain_integers() {
        let (_, _, player) = crate::avatar::tests::scene();
        let mut s = Session::new("Probe").unwrap();
        s.avatars.actors.insert(1, player);
        call(&mut s, b"OnFactionDataChanged", vec![
            Variant::Int(3),
            Variant::Int(1),
            Variant::Int(1),
            Variant::String(b"bountyLevel|2\nbountyScore|40\n".to_vec()),
            Variant::Int(1),
        ]);
        let expected = crate::balloon_warz::Faction {
            side: 3,
            hit: 1,
            wet: 1,
            bounty_level: 2,
            bounty_score: 40,
            war: true,
        };
        assert_eq!(s.avatars.actors[&1].extra.balloon, expected);
        call(&mut s, b"OnChangeAirBalloonStyle", vec![Variant::Int(2)]);
        call(&mut s, b"OnChangeRoleIcon", vec![Variant::UInt(3)]);
        call(&mut s, b"OnScarfOfSeasons", vec![Variant::Int(4), Variant::UInt(5)]);
        let detail = &s.social.details[&1];
        assert_eq!((detail.air_balloon_style, detail.role_icon), (Some(2), Some(3)));
        assert_eq!(detail.cosmetics["ScarfOfSeasons"], [4, 5]);
        // The next message replaces everything, so a dry avatar loses its colour.
        call(&mut s, b"OnFactionDataChanged", vec![Variant::Int(3)]);
        let dry = crate::balloon_warz::Faction { side: 3, ..Default::default() };
        assert_eq!(s.avatars.actors[&1].extra.balloon, dry);
    }
}
