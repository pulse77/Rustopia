//! PvE NPCs in 5.63 are an unfinished feature that never runs, so there is little to draw.
//!
//! Every manager entry point checks CheckServerProtocol (`140445340`) against 999999 and does
//! nothing below it: Activate `1406295f0`, Deactivate `140629ea0`, ServerNPCUpdate `14062a5e0`,
//! Render `14062a510`, ToggleBossSwitch `14062ae70` and DoHitReaction `140625ba0`. Known
//! protocols are around 200, so OnActivatePVENPCManager, OnUpdatePVENPC,
//! OnDeactivatePVENPCManager and game packet 41 have no effect. The manager's per-frame update
//! (`14062aee0`), which would move NPCs, fire projectiles and send packet 44, has no caller,
//! and neither do the attack handlers that would send packet 41.
//!
//! What does apply on every server is that the NPCs' own tiles are invisible.

/// ITEM_TYPE_PVE_NPC (0x85).
const PVE_NPC: u8 = 133;

/// DrawTile (`14045db52`) returns at once for these items, in every pass, so neither their
/// sprite nor their shadow is drawn.
pub(crate) fn hides_tile(action: u8) -> bool {
    action == PVE_NPC
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_npc_tiles_are_hidden() {
        let hidden: Vec<u8> = (0..=u8::MAX).filter(|action| hides_tile(*action)).collect();
        assert_eq!(hidden, [133]);
    }
}
