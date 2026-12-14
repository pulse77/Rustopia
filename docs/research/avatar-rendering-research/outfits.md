# Ordinary outfits in the Rust 5.62 client

The target is the modern appearance in the supplied screenshots. The Windows 2.994 renderer supplies static evidence for common poses. REA reported no bound binary. The running Ghidra bridge listed both Windows versions, and the decompilations in [outfits](../../evidence/avatar-rendering-research/outfits/) used the explicit program /WindowsGame/Growtopia v2-994/Growtopia.exe at base 140000000. File stems are the suffixes of the static addresses after 1400 (after 140 for 27d68c). The bridge confirmed bookmark saves at 1400e24d6, 14027d68c and 1400ee2e7.

## Rendering evidence

* 1400da838 orders the passes. 1400e60c8 uses shirt presence as bit 0 and pants presence as bit 1 of the body column. 1400e9828 draws the shirt, 1400ea14c the lower garment and 1400e6dc8 the paired feet. The legacy function names in earlier notes can mislead here.
* 1400ebc04 and 1400eb55c place ordinary hats and hair 16 world units above the bottom anchor. Hair effects 12 and 17 cancel the shift, 47 and 48 restore ten units. 1400eaff4 and 1400ea728 apply a half-tile shift only to face and chest effects 23 and 24. Ordinary face items precede hair except for effects 15 through 17 on the hair. Special ordering flags remain incomplete.
* 1400e28a4 and the garment helpers select alternating columns at 200 ms intervals for effects 4 and 7. Rust uses the shared world visual clock for both shadow and visible draws. Native phase synchronization remains unmeasured.
* [1400ec798](../../evidence/avatar-rendering-research/layers/1400ec798.c) near 1400ee2e7 draws the held item from the front shoulder using top-center alignment and pivot (0,1). [1400e0e6c](../../evidence/avatar-rendering-research/layers/1400e0e6c.c) and [1400e4a9c](../../evidence/avatar-rendering-research/layers/1400e4a9c.c) use centered sleeves, a 32-pixel cell and the paired seed colors. The 128-pixel atlas has four columns. 14027d68c tests mask 455 hex for paired materials.

## Verification

The metadata source was GrowtopiaServer/GrowtopiaGame/items.dat, version 26, SHA-256 8002E037237735170EBC0D5B6210D8E4904CF9F460006DB38D9494B570CDCE3C. The outfit test used %LOCALAPPDATA%/Growtopia/game textures. From client run cargo test outfit to render target/outfits.png with the local files. The first pair wears Red Riding Hood (122), Pickaxe (98), Devil Wings (1206) and Ruby Necklace (1470). The other pair wears Tuxedo (38), Cargo Shorts (370), Brown Shoes (40), Shades (34), Angel Wings (362) and Red Hair (44).

Modern subtype 9 takes an early path before the world handler. A synthetic 5.62 test exposed that this path discarded equipment flags on refresh. Preserve snapshot flags until the first local OnSetClothing, then reconcile the nine managed clothing slots on appearance, snapshot and delta. Other stack bits and quantities survive. The existing subtype 10 request remains server-authoritative.

The patched legacy guest reached TEST with only fist and wrench. The temporary fixture was stopped. No equipped native measurement or live modern comparison was obtained. The supplied modern screenshot and Rust stills support visual inspection only. Item-specific rendering hooks, dyes, special poses, additional modern slots and animated exceptions remain unverified.
