# Release gates (SPEC section 8)

Run all gates: `cargo test` in `core/`. Print the pass rates: `cargo run --bin ht -- --report` (add `--all` to list every known-limit case).

| Gate | What | Where |
|---|---|---|
| 1 | Every Vietnamese syllable, in every standard key order | `data/vi_syllables.txt`, `common/gates.rs` |
| 2 | Every non-tie English word comes out as typed | built-in dictionary |
| 3 | Every tie-table entry, three contexts | built-in tie table |
| 4 | Rule-tagged cases | `cases.tsv` (edit by hand; columns explained at the top) |
| 5 | Mixed corpus snapshot | `corpus.tsv` (columns explained at the top) |

Mark a case `known` in column 3 or 4 only for a limit that SPEC section 4 or 5 accepts; the test fails when a `known` case starts passing, so the mark gets removed.
