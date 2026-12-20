# 5.63 trade and tile-touch evidence (interaction-ui follow-up)

Static only (2026-12-19/20): capstone (`dis.py <image> <addr> a|f <len>`) and byte scans over the
5.63 mapped dump image `growtopia-mapped-image.bin` (file offset = RVA, base 0x140000000;
`find.py`/`strs.py` read it from `GT563_IMAGE`). No game, server or Ghidra run.

| File | Function (name inferred from the 5.43 PDB template) | Used for |
|---|---|---|
| trade-button-1407c2510.asm | TradeMenu::OnTradeMenuButtonPressed | CancelTrade, AcceptTrade (+ SetAccept toggle 1407c2930), CheckPrice (1407c29be, `action|trade_check_price\n` 0x14166c2f8, gated by 1405ebe90(10) <= app+0xdc0), LockTrade (1407c2b44, `action|trade_lock\nstatus|` + !(+0x12d)) |
| trade-update-item-data-1407c4910-and-status-1407c4cb0.asm | TradeWindow::UpdateItemData, TradeMenu::UpdateTradeStatus | atoi fields, key-only reset_locks, 4 boxes, own locked parsed into a discarded temporary, "Error occured.  Just cancel." for a third net ID |
| trade-set-accept-1407c34e0.head.asm | TradeMenu::SetAccept | writes only +0x12c |
| touch-14057c170-full.asm | LevelTouchComponent::HandleTouchAtWorldCoordinates | pet battle +0x36e4, adventure 1268/6a4 and 1f1a/1f18, music punch +0x1ac==18, supermod +0x182, 0xc54 background |
| set-character-state-140521790.head.asm | NetAvatar::SetCharacterState | packet 20 byte 1 -> +0x1ac punch type |
| 140550e30.asm | GameLogicComponent::HandleSpecialEvent (packet 35) | byte 3 = 0: net ID -1 Reset, else SetItem(slot=net ID, tile +0x2c/+0x30) |
| 14062bfc0 / 14062b8d0 / 14062b930 | PlayerAdventure::SetItem / HasItemID / IsAdventureItem | |
| 140568f20.asm | GameLogicComponent::RequestTileActivate | packet 7 with the tile |
| 1403bcf10.asm | AvatarRenderData::OnDamage | action +0x2620 = 7 unless 10 |
| 14050d630 / 1405226e0 | NetAvatar::OnDataConfig / SetSecurityStates (+0x181 mod, +0x182 supermod; caller in OnSpawn 14055fc30) | |

Byte scans: +0x12d (trade locked) is written only by the menu constructor (word store at
1407bf911); `LockTrade` (0x14166c330) is referenced only by the compare at 1407c2b44; +0x36e4 is
written only by pet-battle code (14082ad92) and resets (-1).
