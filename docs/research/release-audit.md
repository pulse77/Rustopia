# Pre-publication audit: personal data, paths, credentials, artifacts

Static audit of the tracked tree **and the complete Git history** (all branches,
167 commits) before publishing. Nothing here is a runtime/behavior claim.

The audit deliberately does not repeat the identifying literals.

## Status of this remediation pass

Applied to the working tree (not yet committed):

- every home-directory absolute path was replaced with a repo-relative path,
  `%LOCALAPPDATA%`, `%USERPROFILE%`, or an environment-variable expression in
  executable scripts;
- the two account names were removed from
  `docs/research/login-flow/official-auth-divergence.md`;
- all tracked screenshots were deleted, and `*.png`/`*.jpg`/`*.jpeg`/`*.gif`/
  `*.bmp`/`*.webp` are now ignored;
- the local `references/` checkout is now fully ignored (the directory name is
  no longer listed);
- third-party reference names and the comparison notes that named them were
  removed from documentation and source comments;
- `client/crc_reference.obj` and `client/enet_reference_probe.obj`
  were unstaged and deleted, and `*.obj` was added to `.gitignore`;
- verified afterwards: the profile name, the account names, the reference
  project name, and absolute home paths no longer appear in the tree or in the
  rewritten history.

The history rewrite in section 7 was then performed locally: every branch was
rewritten, the removed files were dropped from all commits, and unreachable
objects were pruned. Nothing has been pushed. The copyright question in
section 6 is deferred.

## What the audit found before remediation

| Category | Result |
| --- | --- |
| Passwords / tokens / cookies / API keys committed | **None found** (only synthetic fixtures) |
| Native `save.dat` or decoded save committed | **None found** (no binary save blob exists in any commit) |
| Captured traffic logs containing credentials | **None found** (no hex-encoded `tankIDName`/`tankIDPass`/`ltoken`) |
| Windows home-directory absolute paths | Present in 90 tracked files; the same paths are in history |
| Real-looking account names | Two strings in `docs/research/login-flow/official-auth-divergence.md` |
| Screenshots with a legible absolute path | Two of the deleted PNGs |
| Personal name / e-mail / machine name / MAC / disk serial | **None** (author identity is a GitHub noreply address) |
| Committed build artifacts | Two `.obj` files (staged only) with an embedded absolute path |

The repository has already been pushed: `origin/main` == local `main`
(`0c537b7`) and contains the same absolute-path strings. Treat the current
GitHub history as affected.

## 1. Absolute home-directory paths

Every absolute path used the same Windows profile directory name; no other user
or machine name appears anywhere in history. Plain and JSON-escaped forms both
existed and were replaced as described in the status section.

## 2. Account names

`docs/research/login-flow/official-auth-divergence.md` contained two account strings used
during the token-flow investigation. Both are now withheld. The doc states the
token itself was never saved.

No account name appears in code, fixtures, or captured packet evidence. The
login fixtures use synthetic names (`RTguest`, `RTaccount`, `RTreject`,
`RT<digits>`, `RewriteProbe`, `DemoPlayer`) and synthetic passwords
(`Rt-test-0142`, `testpass`, `secret`, `test-secret`, `capture-fixture-only`,
`LocalDemo42`). Credential fields in the recorded login evidence are masked.

## 3. Screenshots (removed)

All tracked screenshots were deleted. Two of them rendered a console line
containing the absolute path to a patched reference executable; four more showed
the scrolled tail of the same line. The remaining images were clean, but the
whole set is removed because a game screenshot can always capture local paths,
account names or chat.

Images are now ignored. Generated images belong under the ignored build and
validation directories.

## 4. Git history findings

- 167 commits, 1570 distinct paths ever added, all branches (`main`,
  `auth-working`, `codex/login-review`, `codex/private-auth`, `more-research`).
- Every historical blob was scanned: one profile name only, no `save.dat`-shaped
  blob, no hex-encoded login credentials, no `Cookie`/`Authorization` headers,
  no non-placeholder `"token"` values, no MAC other than the constant
  `02:00:00:00:00:00`, no public IPs, no `DESKTOP-*` machine names, no volume
  serial value.
- Commit author/committer is a GitHub noreply address on all 167 commits; commit
  messages contain no paths or e-mail addresses.
- The two `.obj` files were never committed; their loose blobs exist only
  locally from staging.
- Largest historical blobs are evidence JSON/PNG (<=1.3 MB); no proprietary
  executable or asset blob was ever committed.

## 5. Evidence and reference material

Research evidence (decompiler output, assembly dumps, packet captures, decoder
inputs) is tracked again and reviewed for personal data before publication;
the earlier path and account scrubbing covered it. Screenshots are the only
evidence excluded, because a game screenshot can capture local paths, account
names or chat. The local reference checkout is excluded from the repository and
is not named anywhere.

## 6. Deferred: copyright

Decompiled `.c`/`.txt` listings and Ghidra JSON dumps that are **not** inside an
`evidence/` directory are still tracked. Publishing them is a separate
copyright/DMCA decision and is deliberately deferred.

## 7. History rewrite (done locally, not pushed)

1. The sanitized working tree was committed.
2. History was rewritten with `git filter-repo --replace-text` for the profile
   directory, the two account strings, and the reference project name, plus
   `--invert-paths` removal of the deleted screenshots and the reference
   comparison document.
3. `git gc --prune=now` dropped the old objects.
4. Remaining: force-push every branch, then ask the host to purge unreachable
   objects, or delete and recreate the repository and push the rewritten
   history.

## Reproduce

```powershell
git grep -I -l "<profile-name>"
git grep -I -n "<account-name>"
git grep -I -iE "<vendor-project>|reference client"
git log --all --name-only --pretty=format: | sort -u
git rev-list --objects --all | git cat-file --batch-check='%(objecttype) %(objectname) %(objectsize) %(rest)' |
  awk '$1=="blob"{print $3, $4}' | sort -rn | head
```
