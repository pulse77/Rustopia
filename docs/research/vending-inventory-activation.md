# Vending item selection and inventory activation

## Source evidence

The supplied 2.994 Android library in Ghidra identifies AddItemPicker at 009bf0b8 and 009bf754. The picker binds an OnButtonSelected callback and a named field. Windows 2.994 dialog parsing at 1401e51a4 and dispatch at 1401e8c00 distinguish item_picker_ buttons from ordinary buttonClicked responses. The dispatcher hides the dialog and hands the field to 140201968. The Windows exports are under docs/evidence/dialog-research/static. Android exports are local under docs/evidence/tile-prompts.

The live screenshot confirms the add_item_picker command, without the raw script. The Rust implementation uses the existing scrolling dialog list and restores the original dialog on Back. It sends the chosen item ID under the requested field with the parent dialog data. This serialization is inferred and needs a sanitized 5.62 comparison. It does not synthesize prices, purchases, coin withdrawals or stock changes. Confirmation pickers and presentation filters remain separate work.

In Ghidra, the Android RequestItemActivate thunk at 007b27f0 has an incoming call from InventoryComponent::OnTouchEnd at 009945a8 (invtouch.c). This checks the chosen item, action 20 or 107 and specific eligible item IDs. The timer is set to tick + 0x14d after activation. RequestItemActivate at 0098f168 sends update subtype 10 with ID at payload byte 20. Rust preserves single-click clothing from the existing live client. Repeat selection handles lock conversion and the additional recovered IDs, requests activation once per cooldown and returns to fist when present. The server supplies the resulting inventory. The historical ID list is not exhaustive for 5.62.

## Transfer and sign-in

Session logs for PID 22932 show a join followed by another connection, admission and world selector. They do not show an explicit authentication rejection at that point. A later sign-in recorded dashboard unavailable with HTTP 200, retried and confirmed the account. The existing transient sign-in retry covers this. Explicit joins now retain the requested name for one retry if a transfer lands on the selector. Normal login, explicit leave, entry denial and successful map load do not initiate a retry. This is a recovery policy, not a traced native retry rule.

Tests in modern_tests.rs exercise picker cancellation and response, inventory preservation, lock activation and the one-shot transfer fallback. No authenticated vending operation or live conversion was performed.
