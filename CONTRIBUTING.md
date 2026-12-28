# Contributing

Read [docs/SPEC.md](docs/SPEC.md) and [docs/DECISIONS.md](docs/DECISIONS.md) before changing anything. The spec says what the app does; the decision log says why. If an idea conflicts with the spec, open an issue first.

## Rules that must not be broken

1. The engine (`core/`) has no OS calls, no file access and no allocation on the typing path. All word lists are compiled in.
2. Never log, store or transmit typed text. The only saved data is the learned-words list (SPEC, Learning), the excluded app ids (SPEC 6 rule 4, D37) and, on Android, the keyboard's sound and vibration switches (D58).
3. The platform safety rules in SPEC section 6 are mandatory. Buffer safety and boundary ordering protect the user's text.
4. Do not copy code from OpenKey, Vikey or any GPL project. This repository is MIT.
5. Check the license of any word list before adding it, and record it in `NOTICE`.
6. Every behaviour change needs a test. The five gates in SPEC section 8 must pass.
7. A change to typing behaviour needs a new entry in `docs/DECISIONS.md` and a matching edit to `docs/SPEC.md` in the same pull request.

In a pull request, say what the user will notice, how it was tested, and what could not be tested, such as behaviour in a real Mac app.

## Checks

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

- **What the screen shows while typing:** `cargo run --release -p happy_telex_core --example flashes < core/tests/corpus.tsv`
- **Word lists:** regenerate in this order, each after the ones before it changed: `tools/english/build_english.py`, `tools/ties/build_ties.py`, `tools/syllables/build_used.py`, `tools/early/build_early.py`, `tools/typos/build_typos.py`. Setup is at the top of each file.
- **A correct word that gets "fixed" at the space:** add a rare Vietnamese word to `RARE` in `core/src/typo.rs`.

## Building and releasing

- Mac: [docs/INSTALL.md](docs/INSTALL.md). Android: [docs/ANDROID.md](docs/ANDROID.md). Windows: [docs/WINDOWS.md](docs/WINDOWS.md).
- The three apps share one version number (D93). Raise it in `scripts/build-mac.sh`, `android/app/build.gradle.kts` and `windows/Cargo.toml`.
- A tag `v<version>` on `main` builds the signed .dmg and a draft release. Only the Mac release may be marked "latest" (D64).
