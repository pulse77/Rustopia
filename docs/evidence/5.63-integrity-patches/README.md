# 5.63 integrity-patch evidence

Static-analysis evidence collected 2026-12-28 from the running-memory image
`Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin` (59,916,288 bytes,
SHA-256 `54b5b6272c731fa28fb85d3f4d64256ee5e68d7817a74d2b4843bf1407571b9a`,
image base `0x140000000`). The image itself stays in
`%LOCALAPPDATA%\GrowtopiaRewrite\analysis\5.63-runtime\snapshot-20261217T153153340Z`
and is not committed. The installed executable is the 5.63 build with SHA-256
`a1cfae9542e76f3da536eaddd664a693f937c673b6129c74fd46bd75032d66b2`.

- `evidence.json`: structured summary of addresses, patch descriptors, report
  builder/callers, static server reference and verification results.
- `report-0x19-call-sites.txt`: raw 35-site audit table for direct calls to the
  subtype-`0x19` report builder `0x140553010`. Columns are enclosing function
  VA, call VA, reason loaded into `r9d`, and any immediate reason stored to
  `avatar+0x290`. The single `?` row (`0x140514910` → `0x14051512e`) is resolved
  to reason `1` by `0x1405150cc: mov $0x1,%ebx`, `0x14051511e: mov %ebx,%r9d`,
  followed by `0x14051512e: call 0x140553010`. The extraction window labels the
  final row's enclosing function as `0x1405318b0`; the disassembly shows a
  function boundary at `0x1405319c0` and `0x140531d1a` belongs to that latter
  function (the candidate `NetControllerLocal::OnUpdate`).
- `server-reason-dispatch.py` and `server-reason-dispatch.txt`: static,
  dispatcher-aware analysis of `references/Growtopia_RE_Report` (reason handling
  is mapped for reasons `0` through `0x1c`; reasons above `0x1f` are ignored by
  the separate ignore-list check). The server artifact's executable provenance
  and live behavior were not verified.

The exact patch bytes and profile are rechecked against the local snapshot and
`tools/packet-capture/logger.cpp` by:

```powershell
& .\scripts\capture\build.ps1
python .\tools\packet-capture\verify_patch_profile.py
```

That verifier checks the profile format, executable/snapshot hashes, image size,
packet-destructor and hook prefixes, all patch context/original/patched bytes,
and the corresponding logger source strings. Fixture and PowerShell checks are
documented in `docs/research/5.63-integrity-patches.md`.

No live 5.63 client was run for this evidence set. In particular, no runtime
trace of the error-49 branch, the tool detectors, a code-modified-flag writer or
a server response was captured here.
