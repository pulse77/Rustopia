# Modern dialog fixtures

These seven UTF-8 scripts are the `OnDialogRequest` slot-1 strings from the user's modern 5.59 capture `20261014T225447848Z-pid24316`, sequences 96, 294, 302, 310, 319, 351, and 376. The original Gazette BOM is retained. Player display name and owned world name are replaced with `local_player` and `FIXTURE_WORLD`. No spawn, login or session records are included.

Source capture directory: `%LOCALAPPDATA%\GrowtopiaRewrite\analysis\5.59-packets\20261014T225447848Z-pid24316`.

Input SHA-256:

- `events.jsonl`: `c877b11fed76542fc9971bf1e9b1a2155a4ad7ba882049b00bee09d7f4c965cc`
- `packets.bin`: `d6f446c16854d8688959a5523f4eb91036a3ae96c1edabf0c308d95ca5aaa4ff`

These are parser/serialization acceptance fixtures. Rendering uses a scrollable list for modern custom layouts, fallback text when modern banner assets are unavailable, and a manually entered net-ID field for the unexercised access-list player picker. No original-runtime visual parity is claimed. URL and store routes are exposed to the caller only after explicit clicks; fixture parsing never navigates or purchases.

The two `modern-store-{465,468}.txt` fixtures preserve complete `OnStoreRequest` record grammar. External purchase URLs (including account-specific query parameters) are replaced with `https://example.invalid/store`; field structure and product identifiers are retained. The captured category interaction is `locks_menu` followed by `action|buy\nitem|locks\n`. Product purchase and other tab routes were not exercised in this capture.
