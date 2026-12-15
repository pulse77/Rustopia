# Generalizing item support for live Growtopia 5.62

See the [implementation results and automation gap](item-coverage.md).

## Decision and baseline

Use the existing Rust ItemDatabase in client/src/items.rs. No items.db file was found in the workspace. If a persistent items.db becomes useful for research, generate it from the catalog and invalidate it on source hash, profile or decoder revision changes. Keep runtime lookup by numeric item ID. Translation keys and localized names belong in the UI. Renaming or translating an item must leave its behavior and packet bytes unchanged.

The planning audit decoded GrowtopiaServer/GrowtopiaGame/items.dat directly with the supplied modern decoder on 2026-12-14. Version 26, SHA-256 8002E037237735170EBC0D5B6210D8E4904CF9F460006DB38D9494B570CDCE3C. It contains 23,617 records across 137 action values. These counts describe this offline file only. The [follow-up audit](item-coverage.md) compared the installed v27 cache. Repeat the comparison if the session catalog hash changes.

Three identifiers serve different purposes. An item ID identifies the object, its catalog action suggests the interaction family, and the tile-extra discriminator selects the serialized state layout. Heart Monitor illustrates this distinction with item 1240, action 46 and extra 11. A shared action can have different effects, as Torch and Punch Jammer show. A successful placement does not establish complete support.

## Implementation sequence

### 1. Measure coverage before changing behavior

Add a reproducible catalog report using ItemDatabase::parse_offline. Group by action, then by collision type, flags and texture type. Record source path, version, hash, record count and protocol profile. Compare against the active network catalog by ID. Never substitute a similarly named item for a mismatch.

For every family track placement, full map decode, tile update, rendering, collision, activation, wrench editing, inventory reconciliation and removal separately. Mark each unknown, unsupported, fixture-tested, live-verified or inapplicable. Count both affected records and observed failures. Report new actions and changed mappings on each catalog upgrade.

### 2. Consolidate item behavior in the existing client

Introduce an item_behavior module with a pure resolver taking profile and ItemInfo. Return the target layer, use mode, permitted input gestures, collision rule and rendering strategy. Resolve dynamic access, reach, cooldown, inventory and current tile state separately at interaction time. Keep narrow, evidence-linked item overrides for exceptional behavior.

First migrate ordinary blocks, seeds, consumables, clothing, doors, portals, gates, signs and monitors without broadening permissions. Replace duplicate checks in interaction.rs, network/session.rs, network/doors.rs and world_view.rs. A placement preview and an outgoing request should agree on eligibility. Keep received server updates independent of local placement permission. Preserve the legacy profile with separate regression tests.

### 3. Make serialization explicit and lossless

- Keep offline catalog parsing, incoming world state and outgoing requests separate. Document widths, byte order, signedness, length units, optional flags and version boundaries for each supported layout.
- Extend world.rs around its shared read_tile path for full maps and subtype 5 updates. Dispatch by profile and extra kind, using foreground metadata only for confirmed conditional fields. Keep common parent, flags and trailing fields in one place.
- Preserve unknown bits and original byte strings. Use a typed payload when fields drive behavior. Retain opaque bytes only when their exact extent is established. Never guess a size or scan ahead for a plausible next tile.
- Parse into temporary state with checked arithmetic, bounded strings and counts, and exact consumption of the enclosing buffer. A malformed update must leave the old tile intact. An unsupported map should identify the tile, item ID, extra kind and byte offset and return to selection without installing a partial world.
- Add a test-only writer for verified layouts. Compare decoded and re-encoded bytes with independent 5.62 examples. Test each extra followed by a known tile and a populated object table. Validate single-tile replacement against the same tile in a full map. Round trips alone cannot detect a shared reader/writer mistake.
- Keep production writes limited to the actual client request. Reuse interaction::request and dialog response encoding. Preserve field order, repeated keys, separators and cancellation semantics. Never send a reconstructed world blob as a placement request. Apply server-confirmed inventory deltas and snapshots exactly once.

### 4. Expand in evidence-driven batches

| Candidate family | Action | Offline records | First acceptance check |
|---|---:|---:|---|
| Display Block | 61 | 1 | Read occupied and empty states, render contents, compare after rejoin |
| Bulletin Board | 34 | 8 | Read text, open editor, cancel and save with permission checks |
| Weather machines | 41 | 41 | Separate shared switching from individual weather effects |
| Mannequins | 49 | 12 | Decode clothing slots and reuse avatar layers |
| Donation boxes | 47 | 3 | Verify access and inventory reconciliation in a controlled fixture |
| Vending machines | 62 | 3 | Verify price, quantity, cancel, rejection and final confirmation |

Counts are candidate records sharing an action. Verify variants individually before inheriting specialized behavior. Prioritize any unknown extra blocking live world entry above the table. Start with read-only state for transactional families. Keep transfers and purchases user-confirmed.

### 5. Evidence and release criteria

For each family retain a sanitized Windows 5.62 example, catalog fingerprint, layout notes and expected state transitions under docs/evidence. Use existing session logs to locate failed actions. Extend them with numeric action, extra kind, byte offset and rejection category. Keep credentials, free text, private dialog data and raw packets out of session logs.

Run truncation, oversized-count, trailing-byte, duplicate-update and denied-access tests. Replay known maps and test two peers through placement, interaction, removal and rejoin. Compare matched 5.62 observations separately from synthetic fixtures. Use 2.994 only as a discovery aid for the live target. Publish remaining unsupported combinations with each coverage report.

## Follow-up after the first implementation

The catalog report, modern extra readers and empty Display Block fixture now
exist. See [measured coverage](item-coverage.md) for the exact scope. The
original sequence above remains a checklist for each family.

Next compare a populated Display Block on initial join, after a server update
and on rejoin. Verify the displayed item ID, owner and visitor dialog behavior,
and cancellation. Include a second variant before generalizing the rule.
[Live world entry failures](next-client-milestones.md) take precedence.
