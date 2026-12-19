# Gaps found by comparing with Real GrowFarm

`references/Real GrowFarm` is a Growtopia-style sandbox that partly reuses this
project's code. An audit (2026-12-19) listed features it has that this client lacked.
GrowFarm was used only as a list of leads. Every behavior below was recovered from the
5.63 Windows runtime dump (`Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin`,
image base `0x140000000`) and, where it has symbols, Android 4.13 `libgrowtopia.so`.
No GrowFarm code was copied. Raw decompiles are in `docs/evidence/growfarm-gaps/`.

Static analysis only: the native client was not run for these items.

## Tooling

`docs/evidence/growfarm-gaps/ripref563.py` finds RIP-relative references in the
flat-mapped 5.63 image (file offset = RVA). Many 5.63 strings show no references in
Ghidra because analysis of the dump missed them. Run it with the numpy-equipped Python
in `tools/automation/.venv`. A hit is a disp32 field, so confirm it in the disassembly:
the `OnPlayerLeveledUp` hit at `1408792b4` was an `add rax, 0xd8` immediate.

## Busy icon (game packet 18)

| Fact | Evidence |
| --- | --- |
| Packet 18 stores the int at `+0x2c` as the avatar's eIconState | 5.63 `140565fe1` → avatar `+0x18c`; Android `NetAvatar::OnSetIconState` (`+0x134`) |
| The local player sends type 0x12, net ID `+4`, state `+0x2c`, only on change | Android `NetAvatar::SetAndBroadcastIconState` `011671f0` |
| State 1: chat text that is non-empty and starts with neither `/` nor `:` | Android `OnChatTextChanged` `00fd7128` |
| State 2: generic dialog, store, help and other menus open; 0 when they close | Android callers of `SetAndBroadcastIconState` (`GenericDialogMenuCreate`, `StoreMenuCreate`, `HelpMenuCreate`, their `Kill…` functions, `KillInputChatBar`) |
| Drawing: 1 = `game/busy_chatting.rttex` at `y + 2·SinPulseByMS(2000)`, 2 = `game/busy_brb.rttex`; BlitScaledAnim frame 0, camera scale, ALIGNMENT_UPPER_LEFT, rgba `0xffffff64` (white, alpha 100), top-left at the name label's centre | 5.63 `NetAvatar::DrawPlayerNameLabel` `140506950`, Android `011762a4` |
| `SinPulseByMS(ms) = sin(2π·(tick mod ms)/ms)` | 5.63 `140d0fa30`, Android `00e27a50` |

The inventory is not a caller, so it does not set state 2 (GrowFarm's "inventory → 2" was
its own choice). Code: `Session::set_icon_state`, `network::local_icon_state`,
`world_view.rs` name label. The old `dialog_state` now goes through the same
change-only path. Test: `packet_18_sets_icon_state_and_local_changes_are_broadcast_once`.

**Gap:** our name label position is still our own approximation, so the icon inherits it.

## Favourites

Newer than Android 4.13, so recovered from 5.63 only.

| Fact | Evidence |
| --- | --- |
| `OnSendFavItemsList(string csv, uint)` clears all favourite flags, sets one per known ID, stores the second argument at GameLogic `+0x520`, refreshes the inventory if the Favourites tab is open | registration `14055888b`, handler `14055a390` → `140688550` |
| `OnFavItemUpdated(int id, int flag)` sets the flag to `flag == 1` and clears the pending request | registration `14055892b`, handler `14055a240` → `140688a90` |
| Inventory button `FAV` (OnMenuButtonPressed `14076cb90`) sends `action|itemfavourite\n|itemID|<id>\n` for the selected item if it is in the bag, is known, and has no request under 1000 ms old; otherwise plays `audio/cant_place_tile.wav` | `140769110`, `140686a00`, `140686d10` |
| Button label `TEXT_FAV`: `FAV` (disabled) without a known selection, else `UNFAV` for a favourite, `FAV` otherwise | `140770560` |
| All of it is gated on `NetGame+0xdc0` (server proto) ≥ the minimum stored for feature 3 | `1405ebe90(3)` vs `140445340` |
| 5.63 inventory buttons: `DROP`, `TRASH`, `INFO`, `STORE`, `FAV`, `SearchSwitcher`, `DAILYREWARD` | `14076cb90`, strings at `14166a934`… |

Code: `Inventory::{set_favourites, set_favourite, request_favourite}`, callbacks in
`network/modern.rs`, the button in `world_hud.rs`. Test:
`favourites_follow_the_server_and_requests_are_rate_limited`.

**Gaps:** the feature-3 minimum protocol (a runtime table) was not read. The client
shows the button once the server has sent the list. The button and
`game/gui_fav_border.rttex` positions use our inventory layout, because the 5.63
inventory geometry (including its tabs and search bar) is not recovered. Whether
`PlayerItems::Serialize` clears the favourite map is unverified; the client keeps it
across snapshots.

## Trade menu actions

| Button / event | 5.63 text | Evidence |
| --- | --- | --- |
| Click own empty box | `action|mod_trade\nitemID|<selected>\n` (no leading `|`; GrowFarm's form was wrong) | `TradeMenu::OnOwnTradeBoxClicked` `1407c1fa0` |
| Click own filled box | `action|rem_trade\nitemID|<id>\n` | same |
| CancelTrade | `action|trade_cancel\n`, then KillTradeMenu | `OnTradeMenuButtonPressed` `1407c2510` |
| AcceptTrade | `action|trade_accept\nstatus|<!accepted>\n` plus `item|<id>|<count>\n` for each filled partner box | same, `GetRemoteTradeDataAsString` `1407c07d0` (Android name) |
| LockTrade | `action|trade_lock\nstatus|<!locked>\n` | same (not wired: our view has no lock button) |
| CheckPrice | `action|trade_check_price\n` (proto-gated, feature 10) | same (not wired) |

Code: `network/trade.rs` (`/remove`, `/accept`, `/cancel`), `runtime.rs`. The fixture
`server/support/modern_trade.hpp` now accepts `trade_cancel` and `rem_trade`.

## OnPlayerLeveledUp

Registered at `1405587eb` with handler `14055c3e0`, which is a single `RET` (function
created and named `GameLogic_OnPlayerLeveledUp` in Ghidra). The Windows client ignores
it, so the client does too. GrowFarm's level-up banner has no native counterpart.

## Tile visual effects

From 5.63 `DrawTile` (`14045da90`, saved as `docs/evidence/growfarm-gaps/14045da90-DrawTile.c`)
and `PickVisualOnTheFly` (`14046f970`, saved alongside). Item `+0x58` is the visual effect,
`+0x64` the texture type, `+0x164` the frame interval (our `audio_volume`). DrawTile
parameter 5 is the explicit colour (0 = none), parameter 7 the background flag and
parameter 8 the front pass.

| Effect | 5.63 behavior | Client |
| --- | --- | --- |
| Tile `+0x56` | `Tile::SetPos` (`1406943d0`) stores `y * width + x` as a u16 | `tile_visuals::tile_seed` |
| Texture type 6 | Frame column + `((seed * -0xbc03 - 0x1613d) >> 16) & 3` | `random_variant` |
| 25 rainbow | Without an explicit colour: hue = x·5 + y·8 + renderer hue clock (`+0x3678`, advanced 20°/s and wrapped at 360 in OnUpdate `14046ef10`); HSV→RGB (`14046c1a0`) with s = v = 1; alpha 0xff | `rainbow_color` |
| 29 spin | Angle = (tick mod interval)·360/interval; 360 − angle when mirrored (also effect 37 with tile flag `0x20`); drawn centred on the tile, ALIGNMENT_CENTER, camera scale | `world_view::tile_spin` |
| 40 / 41 tilt | Angle = `((seed * 0x343fd + 0x269ec3) >> 16 & 0x7fff) % 10 - 5`; scale × 1.07; centred | `random_tilt`, `tile_spin` |
| 19 / 45 pulse | After the tile: frame + texture columns (texture types 3, 7, 8) else frame + 1; upper-left; white with alpha `(SinPulseByMS(interval) + 1) · 127.5`, phase `tick + x·(interval/10) + y·(interval/13)` (`140d0fa00`) | `world_view::pulse_layer` |
| 36 seed tint | With no explicit colour (either layer): colour = item `id + 1` `+0xcc` (seed overlay colour); paint `0xe000` overrides | world draw |
| 26 front | Foreground with param 8 clear (before avatars) draws frame + texture columns; DrawTiles(1) (`140467fb0`) draws it again at its base frame after the avatars | world draw, front loop after `avatar_render::draw_pass` |
| Display shelf (action 83) | RenderGUIItem at camera scale × 0.35, upper-left (5,4), (17,4), (5,19), (17,19) for extra `+0xc`, `+0x7c`, `+0x70`, `1406ac710`; with detail > 0.5 a shadow first at +1,+1 in `0x00000064` | `draw_contents`, `tile_visuals::draw_icon_tinted` |

Tests: `tile_visuals::tests::tile_index_hashes_and_rainbow_follow_563`.

**Gaps:**
- Effect 37: it spins only while `140694e60(tile) ≥ 1`, and that function is not identified. It is not implemented.
- Item 10220: its pulse frame depends on a local-player check (`14065a2e0`). Not implemented.
- Item 10202: its extra pulse block (`14045d…` lines 3963-4012) is not implemented.
- Background 1606: its flickering grey level (renderer `+0x3674`, random walk in OnUpdate) is not implemented.
- The second shadow draw of effect-26 tiles in the shadow pass is not implemented.
- The flag-`0x2000` front pass is not implemented: the assembly of DrawTiles was not finished, so whether that flag is an item flag or a tile flag is still open.
- Shelf slot order: the client assumes the network order of the four IDs is top-left, top-right, bottom-left, bottom-right. The type-43 extra deserializer was not read.
- Mannequins are drawn natively through the avatar renderer. The client keeps its approximate static outfit.
- Which catalog items use each effect was not cross-checked against the atlases, and nothing here was compared with the running 5.63 client.
- Ghidra stopped responding after the `create_function` call timed out. The rest of this section came from the saved decompiles plus `objdump` on the flat image.
