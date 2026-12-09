# Happy Telex: solution spec

Single-mode Vietnamese Telex with English auto-correction.

Version 0.5, 2026-12-09. Status: design agreed, not yet built. The reasons behind each rule are in [DECISIONS.md](DECISIONS.md).

## 1. Goal

A Vietnamese Telex input app with exactly one behaviour: Telex is always on. When the user types an English word, the app detects it and puts the English spelling back (`mêting` becomes `meeting`). There is no Vietnamese/English mode, no switch hotkey, and nothing for the user to toggle while typing.

Non-goals for v1: VNI/VIQR input, macro/shortcut expansion, per-app language memory, spelling suggestions, any cloud component.

## 2. Terms

| Term | Meaning |
|---|---|
| Raw keys | The letters physically typed for the current word, e.g. `meeting` |
| Output | What Telex produced on screen, e.g. `mêting` |
| Valid syllable | Output that passes Vietnamese spelling rules (onset + rhyme + tone) |
| English word | Raw keys found in the built-in English dictionary |
| Tie word | Output is a valid syllable AND raw keys are an English word (`this`/thí, `car`/cả) |
| Certain Vietnamese | A previous word that was kept, has a Vietnamese mark, and is not a tie word |
| Certain English | A previous word whose raw keys are in the English dictionary and is not a tie word |
| Boundary | Space, Enter, Tab, or punctuation that ends a word |

### Telex details

Standard Telex, with these choices (D22 to D25):

- `dd` gives đ (only for a `d` that starts the word). `aa` `ee` `oo` give â ê ô; `aw` `ow` `uw` give ă ơ ư.
- Standalone `w` (no vowel before it) gives ư: `wf` gives ừ, `nhw` gives như, `ww` gives `w`.
- `uo` shorthand: `uow` gives ươ (`dduowcj` gives được). While the pair ends the word it stays uơ (`thuowr` gives thuở).
- Tone keys `s f r x j` work anywhere after a vowel (`last` and `lats` both give lát); `z` removes the tone.
- Doubled key cancels the mark and types the key (`ass` gives `as`, `off` gives `of`); the rest of that word is then typed literally.
- Tone placement is classic: hòa, thủy, khỏe; hoàn (final consonant); a marked vowel takes the tone (người).
- Case is kept per letter: `Vieetj` gives Việt, `VIEETJ` gives VIỆT.
- A **standard typing** has every doubled key (`dd aa ee oo aw ow uw`) right after the letter it changes; tone keys may be anywhere after the vowel. `reets` is standard, `reset` is a split double (rule 3a).

## 3. Built-in data (compiled into the app, no files read while typing)

1. **Vietnamese syllable validator.** Rule-based (valid onsets, rhymes, tone/final-consonant combinations; classic and modern tone placement both accepted), checked against a list of every spellable syllable generated from the rules (about 16,500) and a hand-written list of real syllables (D26).
2. **English dictionary.** About 40,000 words with frequency, plus about 250 developer terms (`var`, `git`, `null`). The word `ass` is deliberately not in it (rule 4b), and `ddc` is not English (rule 4c); see D27.
3. **Tie table.** Generated once from frequency data: every English word whose spelling is a valid Telex typing (adjacent doubles, tone key anywhere after the vowel) of a real Vietnamese syllable. Each entry is marked "Vietnamese rare" (English wins) or "both common" (context decides) and carries a default reading. Measured size: about 380 entries within the top 40,000 English words, of which about 150 are "both common". Those make up about 2% of English words in everyday text.

## 4. Decision rules

Evaluated when a boundary key arrives. First matching rule wins.

**Rule 0. Do not touch.** Skip the word entirely if any of these hold:
- The word was not typed continuously (see section 6, buffer safety).
- It contains a digit, or two or more capital letters (acronyms).
- It follows `.` `_` `-` `/` `@` `(` with no space (code, paths, URLs, emails).

**Rule 1. Telex changed nothing.** Output equals raw keys (`the`, `man`, `to`). Leave it.

**Rule 2. Output is a valid syllable, raw keys are not an English word.** Keep Vietnamese (`trên`, `được`).

**Rule 3. Tie word.** Checked in this order:

- 3a. **Split doubles are English.** Vietnamese is accepted only when doubled keys are adjacent (`dd`, `aa`, `ee`, `oo`, `aw`, `ow`, `uw`). If the raw keys spell an English word and reach the syllable through a split double, restore English with no context check: `reset`, `there`, `these`, `did`, `theme`. Vietnamese is typed `reets`, `theer`, `thees`, `ddi`, `theem`. The position of the tone key is NOT restricted: `last` and `lats` are both valid typings of lát, so `last`, `list`, `lost` are ordinary tie words handled below.
- 3b. **Boundary.** If the boundary is not whitespace or sentence punctuation (for example `@` in `max@gmail.com`): restore raw keys.
- 3c. **Rare Vietnamese reading.** If the tie table marks the Vietnamese syllable as rare (`test`/tét, `post`/pót, `mix`/mĩ, `box`/bõ, `tax`/tã, `bus`/bú, `is`/í, `has`/há) and the user has not taught the app otherwise: restore English, even after a Vietnamese word.
- 3d. **Both readings common** (`last`/lát, `list`/lít, `lost`/lót, `max`/mã, `car`/cả, `gif`/gì, `been`/bên, `its`/ít): look back, within the current sentence, at the nearest certain words:

| Nearest certain words before it | Decision |
|---|---|
| Vietnamese | Keep Vietnamese |
| Two English in a row | Restore English |
| One English, or none (start of sentence) | The word's default |

Tie words never count as evidence for later words, so one wrong call cannot spread. Each word's default comes from the tie table (the more frequent reading; for example `last`, `this`, `as` default to English, `car`, `been`, `its` default to Vietnamese) unless the user has taught the app otherwise.

**Delete toggle.** After the app has decided a word at a boundary, pressing Delete (the Backspace key on a Mac keyboard) immediately switches that word to its other form and removes nothing: `l a s t <space>` shows "last ", Delete makes it "lát ". It works in both directions and for any word the app decided (tie words and restored words). Only the last word, only immediately after the boundary. A second Delete right after is a normal delete.

**Learning.** When the user toggles the same tie word twice, the app flips that word's default (and treats a "rare" word as "both common" from then on). Context in rule 3d still applies; learning only changes what happens when context does not decide. The app stores the word and its preferred form only, locally, editable and clearable from the menu. This is the only thing the app ever writes about typing.

**Rule 4. Output is not a valid syllable.**
- 4a. Raw keys are an English word (`meeting`, `for`, `with`, `off`): restore raw keys.
- 4b. Doubled-key escape: the raw keys contain a doubled tone key, the raw keys are not an English word, but the output is (`ass` gives `as`): keep the output.
- 4c. Output has a Vietnamese-only letter (đ ă â ê ô ơ ư) and at most one vowel group (`đc`, `đk`, a mistyped `người`): keep the output. This protects abbreviations and Vietnamese typos.
- 4d. Anything else (names and unknown foreign words such as `Wilson`, `Jeff`): restore raw keys.

**Early restore (mid-word).** While a word is being typed, as soon as the output can no longer grow into any valid syllable and rule 4c does not apply, restore the raw keys immediately and pass the rest of the word through untouched. This makes most English words correct before any boundary, which matters when a message is sent by mouse click or Cmd+Enter.

## 5. Known limits (accepted for v1)

All of these are fixed with one press of the Delete toggle.

- A "both common" tie word used as English inside a Vietnamese sentence stays Vietnamese ("xem list" gives "xem lít", "giá max" gives "giá mã").
- A "both common" tie word at the start of a sentence, or after only one English word, follows its default, which may be the wrong language.
- A real Vietnamese word with a rare syllable (`bú`, `tã`, `lơ`) comes out English until the user toggles it twice and the app learns it.
- Proper names that happen to be valid syllables stay Vietnamese.
- The toggle is not available after Enter in apps that send on Enter.

## 6. Safety rules for the platform layer

These prevent damage to the user's text and are mandatory.

1. **Buffer safety.** The word buffer is cleared on mouse click, arrow keys, any Cmd/Ctrl shortcut, paste, focus change and app switch. A word that was not typed continuously is never rewritten.
2. **Boundary ordering.** The boundary key is held back, the correction is injected, then the boundary key is re-sent. Enter must never reach the app before the correction.
3. **Secure input.** No processing in password fields. No typed text is ever written to disk or sent anywhere; the only stored data is the per-word preference list from the Learning rule.
4. **Excluded apps.** A user-editable list where the app is fully passive (terminals, password managers, games). A sensible default list ships with the app.
5. **Other layouts.** Active only when the system input source is a Latin layout (ABC, US). Fully passive under Japanese, Chinese, Korean input sources.
6. **Tap watchdog.** macOS can disable an event tap; re-enable it and check on a timer.

## 7. Architecture

```
core engine (portable, no OS calls)
    in:  key events, boundary events, reset events
    out: actions = [backspace N, type "text"] or pass-through
platform shell: macOS (v1)
    CGEventTap, Accessibility permission, menu bar item
platform shell: Windows (v2)
    low-level keyboard hook, SendInput, tray icon
```

- **Core engine:** Rust (crate `core/`) with a small C interface, so the same engine and the same tests serve both platforms. It is a pure state machine: no allocation, file access or system calls on the typing path.
- **macOS shell:** Swift. Requests Accessibility permission on first launch. Menu bar item (Happy mark as a single-colour template image) with only: Excluded apps, Learned words, Launch at login, Quit.
- **Windows shell:** separate thin layer, built after the Mac version is stable.

## 8. Testing (built before the platform shell)

The engine ships with a command-line test runner. Release gates:

1. **Every Vietnamese syllable survives.** All ~7,000 syllables, typed in every common Telex key order, must come out unchanged. Target: 100%.
2. **English restore rate.** The 40,000 dictionary words typed as-is. Target: 100% of non-tie words restored.
3. **Tie table cases.** Each tie word tested with Vietnamese context, English context and no context.
4. **Rule-tagged cases.** One or more tests per rule in section 4, including the failure cases found in review: `ddc`, `ass`, `off`, `max@gmail.com`, a name followed by a tie word, a Vietnamese typo, `reset` after a Vietnamese word, `last` at sentence start then Delete, `last` after two English words, `xem list`, `đi bus`, `giá max`, and a word learned after two toggles.
5. **Mixed corpus snapshot.** A few hundred real mixed Vietnamese/English sentences with expected output; any change in output must be reviewed.

## 9. Build phases

| Phase | Deliverable |
|---|---|
| 1 | Core engine, data tables, test runner passing gates 1 to 5 |
| 2 | macOS shell: event tap, corrections, undo, safety rules |
| 3 | Daily use by the author; tune the tie table from real misses |
| 4 | Signed and notarized Mac release |
| 5 | Windows shell on the same engine |

## 10. Distribution

- Direct download from GitHub Releases (a .dmg), the same way Vikey is installed. Not the Mac App Store: a global event tap cannot run in a sandboxed app.
- Author's own use (phase 3): built locally and signed with a self-created certificate, so the Accessibility permission survives rebuilds. No Apple account needed.
- Public release (phase 4): signed with an Apple Developer ID and notarized, so it opens without Gatekeeper warnings and keeps its Accessibility permission across updates.

## 11. Reference

- Vikey (github.com/tonyminibot/Vikey, GPL-3.0, fork of OpenKey): read its DECISIONS.md and test approach for edge cases. No code is copied from it.
- The tie counts in section 3 came from running the top 60,000 English words through an open-source Telex engine (`bogo`) and checking outputs against Vietnamese word frequencies (`wordfreq`). Treat them as approximate until regenerated with this project's own engine.
