# Publishing research safely

Install Python 3.10+, Git 2.43+ and Gitleaks 8.30.1. From the checkout root run
`git config --local core.hooksPath .githooks` once. Linked worktrees share this
setting. Check for existing custom hooks first.

The commit hook scans the staged files. The push hook checks outgoing history,
including intermediate commits. Both require Gitleaks. GitHub Actions scans the
reachable history on pushes and pull requests. CI reports issues after upload,
so run local checks before sharing anything.

For personal identifiers create `privacy-local.json` inside the directory printed
by `git rev-parse --git-common-dir`. Use a JSON object mapping private strings to
synthetic replacements. Matching is case insensitive. This file stays on your
machine and must never be committed. Example using synthetic values only

~~~json
{"sample-avatar-123": "DemoPlayer", "sample-world-123": "TESTWORLD"}
~~~

Run `python3 scripts/privacy/sanitize.py INPUT OUTPUT` to create a new text or
gzip copy. It replaces home paths, common device identifiers and local mappings.
Review the result for credentials, world names, chat, metadata and unrecognized
identifiers. Check lengths and hashes when modifying packet records. Keep raw
dumps private. Review screenshots manually. These checks cannot identify every
secret, encoded value or personal detail.

To check a branch run `python3 scripts/privacy/check.py history HEAD HEAD` and
`gitleaks git --log-opts=HEAD --redact`. The eight historical fingerprints in
`.gitleaksignore` cover three synthetic test responses, a build digest and four login
application parameter references. New findings require independent review.
