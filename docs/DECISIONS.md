# Happy Telex: decision log

Each entry records what was decided, why, and what was rejected. Rule numbers refer to [SPEC.md](SPEC.md). Add new entries at the end; do not rewrite old ones, supersede them.

## D1. One mode, nothing to switch
The app has no Vietnamese/English mode, no switch hotkey and no per-app language memory. Telex is always on; the only extra behaviour is detecting an English word and restoring it.
Rejected: automatic mode switching as in Vikey/OpenKey. The owner does not want any mode, visible or hidden.

## D2. Written from scratch, Vikey is reference only
Vikey (GPL-3.0, fork of OpenKey) is built around mode switching, which D1 removes. No code is copied from Vikey or OpenKey, so the project is free to use the MIT license. Vikey's DECISIONS.md and test approach are reading material for edge cases.

## D3. Decide per word at the boundary, plus early restore
A word is judged when a boundary key arrives (space, Enter, Tab, punctuation). In addition, as soon as the output can no longer become a valid Vietnamese syllable, the raw keys are restored mid-word. Reason: a chat message sent by mouse click or Cmd+Enter never produces a boundary, so the last word would stay wrong.

## D4. An English dictionary is required
The first design said "invalid syllable, always restore, no dictionary needed". Review showed three failures: Vietnamese abbreviations (`ddc` gives "đc"), doubled-key escapes (`ass` typed to mean "as"), and Vietnamese typos. Rule 4 therefore uses the dictionary (4a, 4b) and protects outputs with Vietnamese-only letters and one vowel group (4c).

## D5. Tie words: measured, not guessed
A tie word is an English word whose Telex output is a real Vietnamese syllable. Measured with an open-source Telex engine and word frequencies (see `tools/analysis/`):

| English words checked | Altered by Telex | Output is a real Vietnamese syllable |
|---|---|---|
| Top 1,000 | 565 | 38 |
| Top 10,000 | 6,683 | 179 |
| Top 40,000 | 27,866 | 555 |

About 95% of English words that Telex alters produce an invalid syllable and need no table. The numbers are approximate and must be regenerated with the project's own engine.

## D6. Split doubles are English
Owner's rule: the correct typing of thể is `theer`, of đi is `ddi`. Vietnamese is accepted only when doubled keys are adjacent. `there`, `these`, `did`, `reset`, `theme` are always English with no context check. Effect: ties in the top 40,000 drop from about 555 to about 380.

## D7. Tone key position is NOT restricted (supersedes an earlier decision)
For a short time the design also required the tone key to be last, which made `last`, `list`, `test` always English. The owner reversed this: `last` should be English only when the words before it are English. Both `last` and `lats` are valid typings of lát, so these are ordinary tie words.

## D8. Context is used only for tie words
Option A (check the previous word for every word) was rejected: in "tôi có meeting" the previous word is Vietnamese, so "mêting" would never be corrected. Option B was chosen: the previous-word check applies only to tie words.

## D9. Context is asymmetric and uses only certain words
One certain Vietnamese word before a tie word keeps Vietnamese. Two certain English words in a row are required to force English, because Vietnamese sentences often contain a single English noun ("meeting cả ngày"). Only words found in the English dictionary count as English evidence (names and typos do not). Tie words never count as evidence, so one wrong call cannot spread.

## D10. Rare Vietnamese readings lose to English
Inside a Vietnamese sentence, borrowed words such as `test`, `post`, `mix`, `box`, `tax`, `bus` would otherwise become tét, pót, mĩ, bõ, tã, bú. When the tie table marks the Vietnamese syllable as rare, English wins even after a Vietnamese word (rule 3c).

## D11. Both-common ties follow context; the cost is accepted
About 150 words are common in both languages (`last`/lát, `list`/lít, `max`/mã, `car`/cả, `gif`/gì), about 2% of English words in everyday text. "xem list" comes out as "xem lít" and is fixed with one Delete press. The owner accepted this explicitly.

## D12. `this` and `as` default to English
They are the two most frequent ties in English text (0.66% and 0.59% of words) and often start a sentence. After a Vietnamese word they still become thí and á.

## D13. Delete toggle
Pressing Delete (the Backspace key; labelled "delete" on Mac, "Backspace" on Windows) immediately after a decided word switches it to its other form and removes nothing. Both directions, last word only, a second press is a normal delete. The forward-delete key does not toggle. Known cost: a Delete meant to remove a mistaken space toggles the word first.

## D14. Learning from the toggle
Two toggles of the same tie word flip that word's default. Context still wins when there is context. Only the word and its preferred form are stored, locally. Nothing else about typing is ever written to disk or sent anywhere.

## D15. Tie word before a non-space boundary restores raw keys
`max@gmail.com` must not become "mã@gmail.com". A tie word ended by anything other than whitespace or sentence punctuation is restored.

## D16. Mandatory platform safety rules
From the design review: clear the buffer on any cursor movement or shortcut, hold back the boundary key until the correction is injected, no processing in password fields, an excluded-apps list, passive under non-Latin input sources, and an event-tap watchdog. Violating the first two damages the user's text.

## D17. Portable Rust core, thin platform shells
The typing rules are the hard part and are shared, so they live in a Rust crate with a C interface and no OS calls. macOS shell in Swift first; Windows shell later on the same core. Rust was chosen over C++ because the process handles every keystroke and memory-safety bugs there are costly.

## D18. Engine and tests before any Mac code
The engine ships with a command-line test runner and five release gates (SPEC section 8). The Mac shell starts only after the gates pass.

## D19. Distribution outside the Mac App Store
A global event tap cannot run in a sandboxed app. Builds are direct downloads from GitHub Releases. Owner's own use: built locally and signed with a self-created certificate so the Accessibility permission survives rebuilds. Public release: Apple Developer ID plus notarization.

## D20. Open source, Mac first
MIT license. The app reads every keystroke, so readable source is the answer to "is this a keylogger". Windows follows after the Mac version is stable.

## D21. Name and identity
The app is named Happy Telex. The menu bar shows the Happy mark as a single-colour template image; the app icon uses the sky-blue favicon. Source artwork is in `assets/logo/`.

## Open questions
- Licenses of the word lists (English frequency list, Vietnamese syllable list) must be compatible with MIT distribution. Some frequency datasets are CC BY-SA. Resolve before shipping data.
- Exact Telex details where engines differ (standalone `w`, `uo` shorthand for ươ, modern or classic tone placement).
