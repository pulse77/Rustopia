# Growtopia Windows 2.994 multi-instance patch

The supplied executable uses the named Windows mutex `Growtopia` to reject a second client. A separate copy removes its rejection branch. This is a local binary patch, not the standalone C++ reconstruction described in the project plan.

## Output

Run `patched/Growtopia-v2.994-multi-instance/Growtopia.multi-instance.exe` twice. That folder contains independent copies of the original assets and DLLs, so keep the executable in that folder. The original `Growtopia v2-994` files are unchanged. The copied proprietary executable and assets are local artifacts and should remain separate from published source.

`tools/patch_multi_instance.py` reproduces the output using Python's standard library. It verifies the exact input hash, maps the virtual address through the PE section table, checks the original instruction and branch destination, refuses to overwrite an existing output folder, and verifies that exactly the intended six bytes changed. It also hashes every supplied file and verifies the copied assets.

## Static evidence

Analysis project: `GrowtopiaReversal-v2.994`. Explicit program: `/WindowsGame/Growtopia v2-994/Growtopia.exe`, x86-64 Windows, preferred image base `0x140000000`. No Android layout assumptions were used.

| Location | Finding |
| --- | --- |
| `0x140335EC0` | First copy of `An instance of Growtopia is already running!  Go play that one.`; xref `0x1400A34A9` |
| `0x140335F00` | Second copy of the same message; xref `0x1400A34DB` |
| `0x140332E58` | `Unable to load stuff` title |
| `0x140332E70` | `Error initializing the game.  Did you unzip everything right?`; xref `0x140099E7C` |
| `0x140335E90`, `0x140335EA0`, `0x140335EB0` | Separate copies of the mutex name `Growtopia` |

Startup function `FUN_1400a29fc` performs:

1. `OpenMutexA(0x1F0001, FALSE, "Growtopia")` at `0x1400A2B22`.
2. `TEST RAX,RAX` at `0x1400A2B28`.
3. `JNZ 0x1400A34D1` at `0x1400A2B2B`, which rejects an existing mutex, displays the already-running message, and returns `AL=0`.
4. Otherwise `CreateMutexA(NULL, FALSE, "Growtopia")` at `0x1400A2B5A`, followed by a second `OpenMutexA` at `0x1400A2B74`. Genuine mutex creation/open failures retain their existing error path at `0x1400A349F`.
5. Normal initialization begins at `0x1400A2B83` and calls `FUN_1400070a0`, then loads fonts and the remaining game state.

The WinMain-like function `FUN_140099bd4` calls the app's initializer through vtable offset `+8`. If it returns false, the caller displays the generic initialization error. This explains the two consecutive dialogs for mutex rejection; the second message does not establish missing assets.

Verified bookmarks were saved in the original Ghidra analysis program at the rejection branch and the generic error xref. Its code bytes were not modified. Full decompilations and assembly listings for the two functions are in the output folder's `evidence/` directory.

## Exact modification

| Property | Value |
| --- | --- |
| Original SHA-256 | `924df8d59c759f61233eb6ee7b154ecbe73cba6be65081a485a26bfe35a006df` |
| Patched SHA-256 | `65113ec85e931390553696b54db5a495ae738b50226dffa5ed03cf6d497739a1` |
| File size | 4,378,792 bytes, unchanged |
| Virtual address | `0x1400A2B2B` |
| File offset | `0xA1F2B` |
| Before | `0F 85 A0 09 00 00` (`JNZ 0x1400A34D1`) |
| After | `90 90 90 90 90 90` (six NOPs) |

The patch permits initialization to continue when the mutex exists. It preserves mutex creation, subsequent validation, font/asset loading, error reporting, and the normal success/failure return values. It does not simply hide a dialog or force initialization to succeed.

## Verification scope

Static checks verified exactly six changed bytes and preservation of all 1,416 source files. `tools/verify_multi_instance.py` performs a bounded Windows startup check, records window classes and child dialog text, and closes only its own two test processes. It explicitly holds and successfully opens a `Growtopia` sentinel mutex before launching, ensuring the original rejection condition is present.

The successful normal windowed run (`python tools/verify_multi_instance.py --visible`) held the sentinel mutex throughout, created two visible `AppClass` windows titled `Growtopia`, and kept both processes alive through the final snapshot with no message-box dialogs. PID 15280 ran for about 21 seconds; PID 5392 ran for about 13 seconds before deliberate cleanup. The game log also recorded the save path, gamepad initialization, locale, extension initialization, netobject manager initialization, and TextManager initialization. Both test processes were then closed, and all original files still matched their hashes.

The runtime evidence is saved as `evidence/runtime-validation.json`; source-file hashes and selected initialization log lines are saved alongside it. Earlier hidden-window probes were unreliable: some processes exited with status 1 and their windows remained hidden. The successful visible run is the acceptance check; the cause of the hidden-run exits was not established, and no additional patch was made for them.

Verification covers concurrent startup and absence of the reported dialogs. Login, gameplay, rendering quality, and long-term stability were not tested. The client still uses the shared `%LOCALAPPDATA%/Growtopia` save directory; this patch does not provide separate per-instance save/account storage.
