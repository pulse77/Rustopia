# Windows 2.994 network item database recovery

This milestone implements a checked reader for the **network/cache** layout in
`client/src/items.rs`. It does not load modern offline item databases,
reconstruct item gameplay, or prove the fixture contains authentic 2.994 values.

## Sources and confidence

The live Ghidra MCP instance identified project `GrowtopiaReversal-v2.994` and
program `/WindowsGame/gameFiles/Growtopia v2-994/Growtopia.exe`. Every Windows analysis call
specified `Growtopia.exe`. Raw decompilation is retained in
`docs/evidence/items/`:

| Source | Confirmed static finding |
| --- | --- |
| `windows-1402795a4.c` | Database header is little-endian u16 version + u32 count; cursor begins at byte 6; initializes a vector and reads each record through 1402753f4. Windows in-memory record stride is 0x378. |
| `windows-1402753f4.c` | Exact field widths/order and version gates; sixth argument selects offline versus network layout. |
| `windows-140093cbc.c` | Strings use a u16 byte length and exact byte copy, without UTF-8 validation. |
| `windows-140093eb8.c` | Repeating-key XOR begins at signed item-ID remainder modulo key length and advances per byte. |
| `windows-14008c084.c` | Database hash uses initial 0x55555555, five-bit left rotation, then unsigned byte addition for each byte. |
| `android-arm64-009197bc.c` | Named `ItemInfo::Serialize(unsigned char*, int&, bool, unsigned short, bool)` independently corroborates key, serialized widths/order, network/offline branch, and the same version gates. Android offsets were not used in Rust. |

Verified Windows functions were renamed `SerializeItemInfoRecord` (1402753f4)
and `LoadItemInfoDatabaseFromMemory` (1402795a4), and the program was saved.
The names are analysis annotations, not recovered Windows symbols.

The wire schema and XOR/hash algorithms are confirmed by static Windows
decompilation. Familiar primary-field names in the Rust model follow the fixture
server's vocabulary; their meanings are not all independently recovered from
Windows consumers yet. The raw values remain exact. Unknown extension fields are
named by version and retained without gameplay interpretation.

## Network record schema

All integers are little-endian. `str16` means u16 byte count followed by that many
bytes. This is serialization order, not a Windows object memory layout.

| Segment | Serialized fields |
| --- | --- |
| Identity | u32 ID, u16 flags, u8 action, u8 material |
| Strings | str16 name, str16 texture |
| Primary | u32 texture hash, u8 visual effect, u32 cooking time, u8 texture X, u8 texture Y, u8 texture type, u8 wallpaper, u8 collision, u8 break hits, u32 reset time, u8 clothing type, u16 rarity, u8 max amount |
| Extra | str16 extra filename, u32 extra hash, u32 audio volume |
| v4+ | Three str16 values (Windows object offsets 0x140, 0x160, 0x180) |
| v5+ | Fourth str16 value (Windows offset 0x1a0) |
| Seed | Four u8 values, two u32 colors |
| Network branch | Two u16 ingredient slots |
| Growth | u32 grow time |
| v7+ | u32, str16 |
| v8+ | str16, str16, u64 |
| v9+ | Sixteen u32 values (64 bytes total) |
| v10+ | Two u32 values |
| v11+ | str16 |

Versions below 3 copy the name bytes directly; v3+ XORs each name byte with
`PBG892FXX982ABC*`, starting at ID modulo 16. Both encoded and decoded byte
strings remain available. Embedded zero and non-UTF8 bytes are preserved.

Network mode skips the offline section containing extra ingredient-related
fields, pet data, further strings, and the v6 additions. Version **6 introduces
no network-layout change**. In the native network read branch, the second u16
ingredient slot advances the cursor without assigning its value to the object;
Rust retains both wire values so information is not discarded.

The final recovered format gate is `version > 10`; **the native reader does not
reject newer header versions** or verify consumed length. It would still use its
v11 schema for a v26 input, which is insufficient evidence of compatibility.
Rust intentionally accepts only **1–11 network headers** and rejects unknown
versions. Version 0 is excluded as an unestablished legacy format.

## Validation policy

The reader checks every byte range, requires nonempty tables and sequential IDs,
checks a 65-byte minimum-record count against the payload before allocation,
caps item count at 65,536 and database bytes at 64 MiB, and requires exact
whole-payload consumption. These count/resource/ID/trailing-byte restrictions
are defensive reconstruction policy; they were **not observed as native
validation checks**. They also prevent negative signed item-ID input to the
native XOR algorithm.

The database hash is over the **original encoded whole database**, including its
header, not decoded names or rebuilt records. Hash equality alone is not format
validation or cryptographic authentication.
The native helper's zero-length argument selects a separate NUL-terminated
string mode; valid databases always use a positive explicit byte length. Rust's
empty-slice hash returns the initial seed as an empty binary-hash convention.

## Supplied files inspected read-only

| File | Bytes | Header version/count | Native byte hash | Reader result |
| --- | ---: | --- | --- | --- |
| `GrowtopiaServer/GrowtopiaGame/items-legacy-avatar.dat` | 81,127 | 3 / 834 | 0x67bebfbc | Exactly 834 network records, full consumption |
| `GrowtopiaServer/GrowtopiaGame/items-legacy-test.dat` | 3,121 | 3 / 34 | 0xb13ce7e3 | Exactly 34 network records, full consumption |
| `gameFiles/Growtopia v2-994/vanilla-modern-items.dat` | 5,713,975 | 26 / 16,434 | 0x42b89694 | Rejected unsupported version |
| `gameFiles/Growtopia v2-994/items.dat` | 5,713,975 | 26 / 16,434 | 0x42b89694 | Rejected unsupported version |
| `GrowtopiaServer/GrowtopiaGame/items.dat` | 6,685,188 | 26 / 23,617 | 0xe666215d | Rejected unsupported version |

The avatar fixture contains IDs 0 Blank, 2 Dirt, 18 Fist, 32 Wrench and 832 Coral.
Its v3 network layout agrees with the recovered 2.994 Windows reader. This is
**format compatibility with a converted test fixture**, not authenticity of
2.994 item definitions, asset availability, render parity or gameplay parity.
No supplied file was modified; no proprietary file is embedded in source/tests.

## Verification and remaining work

Four standalone Rust tests pass: all eleven recovered network version headers,
non-UTF8/NUL names, every truncated prefix of v3/v6/v11 synthetic payloads,
trailing bytes, invalid sequential IDs, zero/impossible allocation counts,
unsupported versions, and hash vectors. Synthetic records cover all version
boundaries, including v6's unchanged network schema. An independent temporary
Rust probe parsed the supplied fixtures with the production reader and printed
the results above. The probe and compiled test executable are generated under
`client/target/`.

These observations are static analysis and reconstructed-reader execution.
They do not claim original-client runtime observation. Remaining work includes
media validation/download behavior, original runtime comparison, offline schema
recovery if needed, and evidence for the primary/extension fields' gameplay
meaning. The parent networking milestone integrates this parser into cache and
subtype-16 transfer validation; it deliberately stops before world entry.
