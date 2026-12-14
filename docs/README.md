# Documentation

Three tiers, so current findings are not mixed with raw captures or with
superseded work:

- `research/` — written findings and milestone notes, one file or directory per
  feature. Start here.
- `evidence/` — raw decompiler output, assembly listings, packet captures,
  decoder inputs and reports. Referenced by the research documents.
- `archive/5.59/` — superseded 5.59/5.62-era research and captures, kept for
  provenance only.

Paths inside documents are repository-relative. Screenshots are not published;
see the root `.gitignore` for the reason and for the build/validation directories
where generated images belong.

The client lives in `client/`, the server fixture material in `server/`, helper
tooling in `tools/`, and the runnable entry points in `scripts/`.
