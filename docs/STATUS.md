# Status and next steps

Updated 2026-12-27. Read this first when you continue the work, then `SPEC.md` (behaviour) and `DECISIONS.md` (reasons). Update or shorten this file whenever something below is done; it holds only what those two and git do not.

## Where the code is

| Branch | Holds |
|---|---|
| `main` | Version 0.1.1, the last public release |
| `claude/confident-goodall-17ds57` | Versions 0.1.2 to 0.1.7 (D80 to D87), **not merged**. The main solution: marks show while typing, English as early as it can be told. Continue here |
| `research/correct-on-space` | The other idea, parked for later study: raw keys on screen until the space (D80, D81). Do not merge it or develop on it unless the owner asks |

There was no commit on `main` that the working branch lacks on the date above.

## Builds of 0.1.7

Built from commit `e039205`; for the owner to try, not a public release. GitHub keeps the files 30 days and asks for a login: [Mac](https://github.com/hy-ngo/happy-telex/actions/runs/52091762654), [Android](https://github.com/hy-ngo/happy-telex/actions/runs/52090034434).

Passed: all engine tests, 71 Mac tests, 23 tests on the Android emulator. **Not checked by anyone yet, as far as reported:** 0.1.7 on a real Mac or phone.

## Waiting for the owner

1. **Try 0.1.7.** What to look at:
   - Mac: `xin chaof` then Cmd+Enter in a draft chat sends "xin chào" with no letter lost (D81). The danger is an app that reads the Delete as Cmd+Delete and clears the line.
   - Mac: `never been` stays, `owr been` gives "ở bên" (D85).
   - Both: `reqyest` and a space gives "request", Delete brings `reqyest` back (D84). Correct words that get changed go on the list of words left alone.
   - Both: Vietnamese words shown as raw keys until the space, such as `caus` (cáu). Add those the owner names to `KEEP` in `tools/early/build_early.py`; "lì" and "dì" are there (D87).
   - Android: the new settings screen, the learned words list above all (D86). No one has looked at it yet.
2. **Then, only when the owner says so:** a pull request from the working branch into `main`, and after it release 0.1.7 with a `v0.1.7` tag.

The owner decides when to build and when to merge. Reports are collected and fixed together in the next version.

## Known and open

- **Send without a space.** A click or tap on Send sends the word as shown. The last word may still be raw or marked wrongly.
- **Ambiguous beginnings.** `too`, `own`, `case`, `book` show Vietnamese at the start of a sentence or after Vietnamese (tôi, ơn, các, bộ). The word alone cannot tell.
- **One English word before is not enough** for a tie word: `not been` gives "not bên" (D85). On purpose, for "team bên em".
- **Spotlight.** An inline suggestion can eat the first Delete, so a Vietnamese word may keep a stray letter. The D52 guard (`AutocompleteGuard.swift`) covers browsers only. Unverified risk: the Spotlight panel may not count as the frontmost app. Needs a check on a real Mac.
- **Typing slips (D84) are a trial.** Only a wrong neighbour key, from 5 keys, at the space. Extra, missing and swapped keys were not tried. It stays off on Windows, where the keyboard also works in password fields.
- **Windows** gets the same engine changes, but no one has tried them there by hand, and no Windows app was built for 0.1.7.

## How to do the usual things

- **Regenerate the word lists,** in this order, each one after the ones before it changed: `tools/english/build_english.py`, `tools/ties/build_ties.py`, `tools/syllables/build_used.py`, `tools/early/build_early.py`, `tools/typos/build_typos.py`. Setup is at the top of each file.
- **Measure what the screen shows while typing:** `cargo run --release -p happy_telex_core --example flashes < core/tests/corpus.tsv`. Now: 33 of 1,017 words that end as typed flash a mark, 3 are wrong at the last key; 10 of 2,096 Vietnamese words flash, none wrong at the last key. By single word: `tools/analysis/english_while_typing.py`.
- **Build the apps:** run the workflows `release-mac.yml` and `build-android.yml` by hand on the branch. Raise the version in `scripts/build-mac.sh` and `android/app/build.gradle.kts` first. If the Mac job is cancelled with "not acquired by Runner", GitHub had no free Mac: run it again.
