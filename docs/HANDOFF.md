# Handoff for the next Claude Code session

Paste the prompt below into a new Claude Code session started in the repo root on the owner's Mac.

---

You are the coordinator for the Happy Telex project (repo hy-ngo/happy-telex). Read `CLAUDE.md`, `docs/SPEC.md` and `docs/DECISIONS.md` first.

**How to work**
- Delegate each issue to a subagent using the model in the issue's `model:` label (opus, sonnet, haiku). Give each subagent a git worktree and its own branch `claude/<issue-id>-<topic>`, branched from the latest `origin/main`. Independent issues run in parallel.
- Subagents implement, run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, commit, push, and reply in a few lines: done or not, branch, sha, decisions, problems. They do not open PRs.
- You review the diff (spot-check behaviour, licenses, the no-allocation and no-OS-call rules), send fixes back to the same subagent if needed, then open the PR (describe user impact, tests, what could not be verified), wait for CI to be green, squash-merge, and close the issue if it did not auto-close.
- You may merge PRs without asking. Keep messages to the owner short: done or not, and problems. Remove worktrees when done.
- If two branches touch `docs/DECISIONS.md`, give them different D numbers up front and merge `origin/main` into the later one (no rebase, no force-push).

**State on 2026-12-09**
- Done and merged: P1-01 scaffold and CI, P1-02 Telex transformer (D22 to D25), P1-03 syllable validator (D26), P1-04 English dictionary (D27, SCOWL, NOTICE).
- Next, in parallel: **P1-05** tie table (issue #5, read its "Owner decisions": wordfreq for both languages, data under CC BY-SA 4.0 in its own file, code stays MIT) and **P2-03** icons (issue #12, needs macOS `iconutil`).
- Then in order: P1-06 (issue #6: raise `MAX_ACTION_BYTES` to 128, owner approved), P1-07, then P1-08 and P1-09 in parallel, then P2-01, P2-02, P2-04, then P3-01 and P4-02 in parallel, P4-01 (needs the owner's Apple Developer Program enrolment), P5-01 last.

**Open problems to keep in mind**
- The syllable validator accepts about 16,600 spellable syllables, not only the ~7,000 in real use (D26). P1-05 should drop ties whose Vietnamese reading has near-zero frequency.
- P1-05 acceptance asks the owner about `list`/lít: report where it lands and ask.
- Mac shell work (P2-*) can only be compile-checked in CI; list manual checks for the owner in each PR.

Start with P1-05 and P2-03.
