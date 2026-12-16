# Title screen save compatibility (Windows 2.994)

All addresses below refer explicitly to `Growtopia.exe` in Ghidra project `GrowtopiaReversal-v2.994`. Findings come from its decompiler and data references; no Android ABI assumptions are used.

## Location and records

`FUN_1400a46a4` loads `save.dat` through `FUN_14006ab4c` with the prepend-save-path flag set. `FUN_14009fbf0` obtains CSIDL_LOCAL_APPDATA (0x1c) through SHGetFolderPathA, adds a backslash, `FUN_1400a6e28`'s string `Growtopia`, and another backslash. Thus the ordinary Windows location is `%LOCALAPPDATA%\Growtopia\save.dat`, rather than the executable directory. When the shell-folder call fails, the native helper returns an empty prefix. The Rust client reads that file only to import settings on its first launch. Its own save is `%LOCALAPPDATA%\GrowtopiaRewrite\save.dat`; an explicit `--save` path is recommended for fixture comparisons and stays read-only.

`FUN_14006ab4c` confirms a little-endian u32 version 1, then u32 variant type, length-prefixed key bytes, variant value, ending at type 0. Supported types: 1 float32; 2 length-prefixed byte string; 3 two float32 values; 4 three float32 values; 5 uint32; 8 four float32 values; 9 int32. The Rust reader retains opaque value/key bytes, record order, duplicate keys and trailing data. Unrecognized types fail with an error because their sizes cannot safely be inferred. The native reader can also stop at EOF; the reconstructed reader requires the terminator and rejects truncated records.

## Settings

Startup `FUN_1400a29fc` creates float defaults of 1.0 for `graphic_detail`, `sfx_vol`, and `music_vol`. Login construction `FUN_14020d42c` reads `tankid_checkbox` with a uint32 default of 0, the text `tankid_name`, and the password via `FUN_1400a4e10`. Password input length is capped at 18. Guest display name is the `name` record. Rust title settings additionally expose `fullscreen` uint32 and clamp finite volume/detail settings to the slider range 0..1; malformed float values use defaults.

The label `UbiServices Profile ID: ` in Options (`FUN_140216720`, string xref at 0x140216964) concatenates the result of `FUN_1400a164c`. This helper tries GetVolumeInformationA on C:\, D:\, E:\, F:\, G:\ in order and formats the first successful uint32 volume serial in decimal. It is not a save record or fetched account profile. `profile_id()` follows this observed local behavior.

## Credentials

The supplied Python decoder's modulo-255 password candidate heuristic is **not** the native algorithm. `FUN_14008b894` adds index + 2 + the low byte of the key, wrapping in an 8-bit byte. `FUN_14008b8cc` reverses that operation and simultaneously computes a wrapping 32-bit sum of encrypted byte + index + key. No plaintext or candidate secrets were printed during this investigation.

`FUN_1400a4e10` checks platform support, then prioritizes `tankid_password_chk` over `_chk2`. The former key is the volume serial converted through decimal text/atoi (`FUN_1400a4b24`); the latter is the hash of the decimal volume serial (`FUN_1400a4b90` -> `FUN_14008c084`), starting at 0x55555555, rotating left five bits and adding each byte. A checksum mismatch returns an empty string. If neither checksum record exists, `FUN_1400a49b4` decodes with fixed key 0x16062. `pass_update == 0` is an earlier plaintext save migration condition in startup `FUN_1400a29fc`; the reconstruction exposes that plaintext in memory without modifying the supplied save. Credentials bound to another disk naturally fail checksum verification, matching native behavior.

The Rust module deliberately lacks Debug for saves/settings. Exports requested with `--write-save` go through `write_new`, which refuses any existing output path. Existing proprietary saves are never overwritten. Save::set_password follows the recovered Windows secure-string encoder at 0x1400a4c10: it writes encrypted password bytes plus the machine-bound _chk2 checksum, removes all old _chk records, and marks pass_update=1. It accepts the native one-byte character representation and enforces the 18-byte input limit. This module preserves unknown records. `storage.rs` stores changed settings in the client's own save, without password records. The native automatic save lifecycle itself is not reproduced.

## Verification

Standalone `rustc --edition 2024 --test client/src/save.rs` passes four tests covering edited-password reload and legacy-checksum migration, available original fixture byte round trips, every native variant's binary round trip, truncated input rejection, and a synthetic fixed-key password reversal. A temporary Rust harness also read and byte-for-byte round-tripped both the supplied 10-record save fixture and the current 70-record LocalAppData save. It printed only record counts and booleans; no secrets. No original save or executable was modified. Runtime comparison of populated GrowID/password fields is still required to verify native checksum branch selection and Windows character display end to end.
