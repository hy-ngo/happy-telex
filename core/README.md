# happy_telex_core

The portable Telex engine. No OS calls, no file access, no allocation on the typing path.

## Tests

```bash
cargo test            # from the repository root
```

## C interface

Header: [`include/happy_telex.h`](include/happy_telex.h). Code: `src/ffi.rs`. The header documents every call.

Per key event the shell calls `ht_feed_key`, `ht_feed_boundary`, `ht_feed_delete` or `ht_reset` with a pointer to an `HtAction`, then does what it says (delete N characters, type the text, and for `HT_ACTION_REPLACE_THEN_PASS` let the key through afterwards). Learned words: `ht_learned_load` at start, `ht_learned_changed` after each event (returns 1 with the whole list when it must be saved).

### Build the static library

```bash
cargo build --release                                   # this machine
rustup target add aarch64-apple-darwin x86_64-apple-darwin
cargo build --release --target aarch64-apple-darwin
cargo build --release --target x86_64-apple-darwin
lipo -create -output libhappy_telex_core.a \
  target/aarch64-apple-darwin/release/libhappy_telex_core.a \
  target/x86_64-apple-darwin/release/libhappy_telex_core.a   # universal binary
```

Output is `target/<triple>/release/libhappy_telex_core.a` (run from the repository root).

### C smoke test

```bash
cargo build --release
cc -Icore/include core/tests/c/smoke.c target/release/libhappy_telex_core.a -o target/smoke && target/smoke
```
