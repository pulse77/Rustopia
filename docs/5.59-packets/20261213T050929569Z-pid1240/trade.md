# Two-player trade foundation

Use two modern Rust guests in the same private fixture world. The fixture is a process-local mock. No account, billing, database, persistence or official server integration is involved.

1. Wrench a nearby player and select Trade. The local shortcut is `/trade <netID>`.
2. Click an inventory item during trading, press F6 for the currently selected item, or use `/offer 2` for Dirt, enter a positive quantity, then submit. The fixture supports a single stack per player. A later offer replaces that player's stack and clears both approvals.
3. Check the console for each side's item IDs, quantities and approval status. Either side may click Cancel, press F8 or send `/cancel` while editing. Click Accept or use F7 or `/accept` to approve the current proposal.
4. After both approvals the server shows a separate summary. Check what you give and receive. If you receive nothing the mock explicitly warns that the offer is a gift. Both parties must press the final acceptance button before inventory changes. Cancel dismisses the trade for both.

## Evidence

| Capture sequence | Observed behavior |
| --- | --- |
| TX1436, RX1438, TX1465 | Player wrench, popup, Trade button with duplicate embedded netID fields |
| RX1470, TX1471 | OnStartTrade carries partner name and network ID. Client acknowledges with trade_started. |
| TX1586, RX1587, TX1623 | mod_trade selects item 2, trade_item presents quantity, client offers 131. |
| RX1594–1597, RX1628–1629 | OnTradeStatus identifies an actor in slot 1 and supplies add_slot, locked, reset_locks and accepted records in slot 4. An overlay announces the change. |
| TX1664, RX1666, RX1740 | First approval uses trade_accept with status 1. Each side receives an accepted flag. |
| RX1741–1742, TX1765, RX1769 | OnForceTradeEnd closes the offer editor before the trade_confirm dialog. The user accepts and waits for the other player. |
| RX1806–1808 | The other party cancels. A console message, overlay and OnForceTradeEnd follow. |

The recording ends this trade in cancellation. Success, rejection on insufficient space, stale-confirmation protection and the mid-trade cancel binding are fixture decisions. The listener validates membership, rejects self-trades and busy peers, and releases both sides on departure. A fixture-only revision in the confirmation binds each approval to the current deal. Both inventory copies must pass removal and addition checks before the server commits either. Rust applies server inventory updates and never pre-credits the offered items.

## Tests and open work

- `modern_trade_capture_status_reset_and_cancel` covers a synthetic reconstruction of the callback records, including invalid status data.
- `modern_trade_loopback` requires the isolated listener and a free pair of local guest slots. Run from title-client with `cargo test --locked modern_trade_loopback -- --ignored --nocapture` and set GT_FIXTURE_PORT to the listener port. This tests a cancelled gift, then a successful three-Dirt gift with two separate clients and a headless media gate.
- A successful native trade with both players offering items would establish the actual inventory event order. The supplied trade screenshots guide the two four-slot panels, their inventory-relative placement, check marks and change banner. Check Prices is disabled. The final confirmation layout and price lookup response still need references. Additional open areas include native lock/unlock behavior, multi-slot editing, untradeable item rules and timeout handling.
