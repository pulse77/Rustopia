# Migration: Growtopia 5.59 → 5.62

This is a retrospective of the packet-capture retarget, not a deployment guide. The 5.62 label identifies the exact executable tested; it does not imply compatibility with every 5.62 build.

## What changed, in order

1. **Identified the new executable.** Recorded its SHA-256 (`04b009110c620db5e935744ddb7b94834bd0683f1a2630d8f6fee71817771321`) and image size (72,552,448 bytes). Kept the older 5.59 evidence separate rather than overwriting it.
2. **Re-established correspondence with the old build.** Compared instruction fingerprints and surrounding code at the ENet send and receive boundaries. Each checked fingerprint had one match. The relevant functions moved, so this was an address retarget, not a protocol rewrite. Unique matches established correspondence; they did not establish that capture worked.
3. **Checked the data layouts independently.** Compared the current instructions that populate and consume packet, event, and selected peer fields against `capture_abi.h`. The observed sizes and offsets agreed, so the header did not change.
4. **Updated the version-dependent configuration.** Synchronized the executable identity and target metadata in the logger, build manifest generator, and controller checks. Rebuilt all six existing build directories and regenerated their manifests. Independently hashed the selected DLL to identify the exact artifact tested.
5. **Validated in stages.** The native fixture and PowerShell controller smoke checks passed. The recorded live session then showed 67 packets (55 RX, 12 TX) and five connection events with zero reported drops, invalid records, or write errors. After Stop, all three original hook fingerprints were independently rechecked. This was one session on one build, not full protocol coverage.
6. **Corrected the version label.** Updated current-build documentation to 5.62. Historical 5.59 references and filenames such as `gt559_logger.dll` were retained; the documentation correction did not change the binary.

## Limits and provenance

- No live integrity-report packet was observed. The session validates RX/TX capture and Stop, not live suppression or the absence of other reporting paths.
- The retarget and validation were recorded in `826b10c`; the 5.62 label correction was recorded in `9111c6b`.
- See [current-build validation](../docs/5.59-exe/networking/current-build-validation.md) for the evidence and [older 5.59 research](../docs/5.59-exe/networking/README.md) for the comparison baseline.
