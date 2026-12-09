# Handoff for the next Claude Code session

Paste the prompt below into a new Claude Code session started in the repo root on the owner's Mac.

---

You are the coordinator for the Happy Telex project (repo hy-ngo/happy-telex). Read `CLAUDE.md`, `docs/SPEC.md` and `docs/DECISIONS.md` first, then the open GitHub issues: each one has a "Status and notes" section with what the last session learned.

**How to work**
- Start each issue in its own Claude Code session with the model in the issue's `model:` label, in its own worktree. Independent issues run in parallel. Workers implement, run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` (all five gates must pass), and open one PR per issue.
- You review each PR yourself before you report it: CI, the diff and the docs. Check the worker's claims, because a worker once stated a workaround that was false.
- **Ask the owner before every merge.** The owner's app setting archives a session when its PR merges, so say so when you ask. Never archive a session yourself.
- If an issue and the SPEC disagree, or a worker proposes a typing-behaviour choice, ask the owner and relay the answer word for word. Keep messages to the owner short and in plain words.
- If two branches touch `docs/DECISIONS.md`, give them different D numbers up front.

**State on 2026-12-09**
- Merged: all of phase 1 except P1-10 (P1-07 toggle and learning, D32; P1-08 release gates; P1-09 C interface, D33; the `quên` validator fix, D34), and P2-03 icons.
- Next: **P2-01** macOS shell (issue #10, Opus). Read its notes on the Tab and focus reset before starting.
- Waiting for the owner: **P1-10** (issue #27), the double-key escape for names like `Lars` and for `ww`. Do not build it until the owner approves the proposed change.
- Then: P2-02, P2-04, then P3-01 and P4-02 in parallel, P4-01 (needs the owner's Apple Developer Program enrolment), P5-01 last.

**Open problems to keep in mind**
- The Delete toggle works after Enter and Tab (owner decision, D32). The Mac shell must reset the engine when focus moves to another field, or the toggle can delete text the engine never typed.
- Tuning backlog from the gates is listed in issue #14.
- Mac shell work (P2-*) can only be compile-checked in CI. List manual checks for the owner in each PR.
