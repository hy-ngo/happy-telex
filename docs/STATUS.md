# Status and next steps

Updated 2026-12-27. Read this first when you continue the work, then `SPEC.md` (behaviour) and `DECISIONS.md` (reasons). Update or shorten this file whenever something below is done; it holds only what those two and git do not.

## Where the code is

| Branch | Holds |
|---|---|
| `main` | Version 0.1.8 (D80 to D88, merged from `claude/confident-goodall-17ds57`). Continue from here. The last public release is still 0.1.1 |
| `research/correct-on-space` | The other idea, parked for later study: raw keys on screen until the space (D80, D81). Do not merge it or develop on it unless the owner asks |

## Builds of 0.1.8

Built from `main` for the owner to try, not a public release: the latest runs of `release-mac.yml` and `build-android.yml` on `main` in GitHub Actions. GitHub keeps the files 30 days and asks for a login. **Not checked by anyone yet:** 0.1.8 on a real Mac or phone.

## Waiting for the owner

1. **Try 0.1.8.** What to look at:
   - Both: `despite`, Space, Delete only removes the space; `last`, Space, Delete still gives "lát" (D88).
   - Mac: `xin chaof` then Cmd+Enter in a draft chat sends "xin chào" with no letter lost (D81). The danger is an app that reads the Delete as Cmd+Delete and clears the line.
   - Mac: `never been` stays, `owr been` gives "ở bên" (D85).
   - Both: `reqyest` and a space gives "request", Delete brings `reqyest` back (D84). Correct words that get changed go on the list of words left alone.
   - Both: Vietnamese words shown as raw keys until the space, such as `caus` (cáu). Add those the owner names to `KEEP` in `tools/early/build_early.py`; "lì" and "dì" are there (D87).
   - Android: the new settings screen, the learned words list above all (D86). No one has looked at it yet.
2. **Then, only when the owner says so:** the public release, with a `v0.1.8` tag on `main`.

The owner decides when to build and when to merge. Reports are collected and fixed together in the next version.

## Known and open

- **Send without a space.** A click or tap on Send sends the word as shown. The last word may still be raw or marked wrongly.
- **Ambiguous beginnings.** `too`, `own`, `case`, `book` show Vietnamese at the start of a sentence or after Vietnamese (tôi, ơn, các, bộ). The word alone cannot tell.
- **One English word before is not enough** for a tie word: `not been` gives "not bên" (D85). On purpose, for "team bên em".
- **Spotlight.** An inline suggestion can eat the first Delete, so a Vietnamese word may keep a stray letter. The D52 guard (`AutocompleteGuard.swift`) covers browsers only. Unverified risk: the Spotlight panel may not count as the frontmost app. Needs a check on a real Mac.
- **Typing slips (D84) are a trial.** Only a wrong neighbour key, from 5 keys, at the space. Extra, missing and swapped keys were not tried. It stays off on Windows, where the keyboard also works in password fields.
- **Delete inside an unfinished word** still shows an odd word for 42 dictionary words (`disaffect`, Delete four times, "diaf"; D88).
- **Windows** gets the same engine changes, but no one has tried them there by hand, and no Windows app was built for 0.1.8.

## How to do the usual things

- **Regenerate the word lists,** in this order, each one after the ones before it changed: `tools/english/build_english.py`, `tools/ties/build_ties.py`, `tools/syllables/build_used.py`, `tools/early/build_early.py`, `tools/typos/build_typos.py`. Setup is at the top of each file.
- **Measure what the screen shows while typing:** `cargo run --release -p happy_telex_core --example flashes < core/tests/corpus.tsv`. Now: 33 of 1,017 words that end as typed flash a mark, 3 are wrong at the last key; 10 of 2,096 Vietnamese words flash, none wrong at the last key. By single word: `tools/analysis/english_while_typing.py`.
- **Build the apps:** run the workflows `release-mac.yml` and `build-android.yml` by hand on the branch. Raise the version in `scripts/build-mac.sh` and `android/app/build.gradle.kts` first. If the Mac job is cancelled with "not acquired by Runner", GitHub had no free Mac: run it again.
