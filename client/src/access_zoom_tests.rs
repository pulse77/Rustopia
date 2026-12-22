// SPDX-License-Identifier: MIT
use super::*;
use crate::balloon_warz::Faction;

fn known(kind: u8, bytes: Vec<u8>) -> TileExtra {
    TileExtra::Known { kind, bytes }
}
fn entrance(flags: u8, guild: u32) -> TileExtra {
    let mut bytes = vec![0, 0, 0, flags];
    for field in [guild, 6, 7, 8] {
        bytes.extend(field.to_le_bytes());
    }
    known(65, bytes)
}
fn local(guild: u32, role: u32) -> LocalAccess {
    LocalAccess::new(Some(9), [guild, 1, 2, role], true, &Faction { side: 2, war: true, ..Default::default() })
}

#[test]
fn only_the_local_player_gets_guild_friend_and_team() {
    let me = local(77, 1);
    let viewer = me.viewer(Some(9));
    assert_eq!((viewer.guild_id, viewer.guild_role, viewer.friend_of_owner), (77, 1, true));
    assert_eq!(me.war_side(Some(9)), Some(2));
    for other in [Some(8), Some(0), None] {
        let viewer = me.viewer(other);
        assert_eq!((viewer.user_id, viewer.guild_id, viewer.friend_of_owner), (other, -1, false));
        assert_eq!(me.war_side(other), None);
    }
    // Nobody is "the local player" before one is known, and guild 0 is no guild.
    assert!(!LocalAccess::default().viewer(None).friend_of_owner);
    assert_eq!(local(0, 3).viewer(Some(9)).guild_id, -1);
    assert_eq!(LocalAccess { war: false, ..me }.war_side(Some(9)), None);
}

#[test]
fn guild_entrance_asks_for_a_role_by_its_two_flags() {
    for (flags, lowest) in [(0xc0, 0), (0x80, 1), (0x40, 2), (0, 3)] {
        let door = entrance(flags, 77);
        for role in 0..4 {
            let solid = guild_entrance_solid(Some(&door), &local(77, role).viewer(Some(9)), false);
            assert_eq!(solid, (role as i32) < lowest, "{flags:#x} {role}");
        }
        assert!(guild_entrance_solid(Some(&door), &local(78, 3).viewer(Some(9)), false));
        assert!(guild_entrance_solid(Some(&door), &local(77, 3).viewer(Some(8)), false));
        assert!(!guild_entrance_solid(Some(&door), &local(78, 3).viewer(Some(9)), true));
    }
    // Without an extra it is solid even when public.
    assert!(guild_entrance_solid(None, &local(77, 3).viewer(Some(9)), true));
    assert!(guild_entrance_solid(Some(&entrance(0xc0, 0)), &local(0, 3).viewer(Some(9)), false));
}

#[test]
fn guild_trailer_is_read_parsed_or_raw() {
    assert_eq!(guild_trailer(&entrance(0x40, 123)), Some((0x40, 123)));
    assert_eq!(guild_trailer(&known(65, vec![0; 16])), None);
    let guild = Some(crate::world::GuildData { flags: 0x80, fields: [5, 0, 0, 0] });
    assert_eq!(guild_trailer(&TileExtra::Door { label: vec![], flags: 0, guild }), Some((0x80, 5)));
    assert_eq!(guild_trailer(&TileExtra::Door { label: vec![], flags: 0, guild: None }), None);
}

#[test]
fn team_entrance_needs_the_team_only_during_the_war() {
    assert!(team_entrance_solid(1, None, false) && !team_entrance_solid(1, None, true));
    assert!(!team_entrance_solid(2, Some(2), true) && team_entrance_solid(1, Some(2), true));
    // The right team without access stays out.
    assert!(team_entrance_solid(2, Some(2), false));
    assert_eq!([4834, 4836, 4838, 2].map(|id| entrance_team(id, None)), [1, 2, 3, 0]);
    assert_eq!(entrance_team(4834, Some(&known(60, vec![0, 0, 0, 0, 3]))), 3);
}

#[test]
fn remembered_zoom_replaces_only_the_best_zoom() {
    let off = ZoomMemory { remember: false, saved: 3. };
    let on = ZoomMemory { remember: true, saved: 3. };
    assert_eq!(off.target(10000., 2.), 2.);
    assert_eq!(on.target(10000., 2.), 3.);
    assert_eq!(on.target(10.5, 2.), 10.5);
    assert_eq!(ZoomMemory { saved: 0., ..on }.target(10000., 4.), 4.);
    assert_eq!(ZoomMemory { saved: 0.2, ..on }.target(10000., 4.), 2.);
    assert_eq!(ZoomMemory { saved: f32::NAN, ..on }.target(10000., 2.), 2.);
}

#[test]
fn doors_ignore_dialogs_and_the_tutorial_shuts_the_main_door() {
    assert!(uses_door(2, 12) && uses_door(26, 100) && uses_door(13, 6) && !uses_door(0, 2));
    assert!(tutorial_blocks(0x8000, 6) && !tutorial_blocks(0x8000, 12) && !tutorial_blocks(!0x8000, 6));
}
