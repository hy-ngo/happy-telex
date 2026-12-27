# Working instructions for Claude Code

Read `docs/STATUS.md` first: it says which branch holds the current work and what is waiting. Read `docs/SPEC.md` and `docs/DECISIONS.md` before any change. The spec is the source of truth for behaviour; the decision log explains why. If an issue conflicts with the spec, stop and ask the owner.

## Picking work

- Work from GitHub issues. Titles carry an ID such as `[P1-03]`; the phase number is the order. Do not start an issue whose "Depends on" items are still open.
- Each issue has one model label. Use that model for the issue:
  - `model:opus`: design-heavy or risky work (engine rules, Mac event tap).
  - `model:sonnet`: well-specified implementation, data, tests, CI, UI.
  - `model:haiku`: small mechanical tasks.
- One issue per branch and pull request. Reference the issue in the PR.

## Rules that must not be broken

1. The engine (`core/`) has no OS calls, no file access and no allocation on the typing path. All word lists are compiled in.
2. Never log, store or transmit typed text. Nothing typed is stored. The only persisted data is the learned-words list (SPEC, Learning) the excluded app ids (SPEC 6 rule 4, D37) and, on Android, the keyboard's sound and vibration switches (D58).
3. The platform safety rules in SPEC section 6 are mandatory. Buffer safety and boundary ordering protect the user's text.
4. Do not copy code from OpenKey, Vikey or any GPL project. This repo is MIT.
5. Check the license of any word list before committing it (see Open questions in DECISIONS.md).
6. Every behaviour change needs a test. The five gates in SPEC section 8 must pass before merging engine changes: `cargo test` in `core/`.
7. A change to typing behaviour needs a new entry in `docs/DECISIONS.md` and a matching edit to `docs/SPEC.md` in the same pull request.

## Owner

The owner is not a Rust or Swift reviewer. In pull requests, describe what the user will experience, how it was tested, and anything that could not be verified (for example behaviour in a real Mac app). The Mac shell cannot be tested in CI beyond compiling; list the manual checks the owner should do.
