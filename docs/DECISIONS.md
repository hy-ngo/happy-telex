# Happy Telex: decision log

Each entry records what was decided, why, and what was rejected. Rule numbers refer to [SPEC.md](SPEC.md). Add new entries at the end; do not rewrite old ones, supersede them.

## D1. One mode, nothing to switch
The app has no Vietnamese/English mode, no switch hotkey and no per-app language memory. Telex is always on; the only extra behaviour is detecting an English word and restoring it.
Rejected: automatic mode switching as in Vikey/OpenKey. No mode is wanted, visible or hidden.

## D2. Written from scratch, Vikey is reference only
Vikey (GPL-3.0, fork of OpenKey) is built around mode switching, which D1 removes. No code is copied from Vikey or OpenKey, so the project is free to use the MIT license. Vikey's DECISIONS.md and test approach are reading material for edge cases.

## D3. Decide per word at the boundary, plus early restore
A word is judged when a boundary key arrives (space, Enter, Tab, punctuation). In addition, as soon as the output can no longer become a valid Vietnamese syllable, the raw keys are restored mid-word. Reason: a chat message sent by mouse click or Cmd+Enter never produces a boundary, so the last word would stay wrong. *Note (D82, D83): the screen now goes back to the raw keys earlier than this.*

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
Rule: the correct typing of thể is `theer`, of đi is `ddi`. Vietnamese is accepted only when doubled keys are adjacent. `there`, `these`, `did`, `reset`, `theme` are always English with no context check. Effect: ties in the top 40,000 drop from about 555 to about 380.

## D7. Tone key position is NOT restricted (supersedes an earlier decision)
For a short time the design also required the tone key to be last, which made `last`, `list`, `test` always English. This was reversed: `last` should be English only when the words before it are English. Both `last` and `lats` are valid typings of lát, so these are ordinary tie words.

## D8. Context is used only for tie words
Option A (check the previous word for every word) was rejected: in "tôi có meeting" the previous word is Vietnamese, so "mêting" would never be corrected. Option B was chosen: the previous-word check applies only to tie words.

## D9. Context is asymmetric and uses only certain words
One certain Vietnamese word before a tie word keeps Vietnamese. Two certain English words in a row are required to force English, because Vietnamese sentences often contain a single English noun ("meeting cả ngày"). Only words found in the English dictionary count as English evidence (names and typos do not). Tie words never count as evidence, so one wrong call cannot spread.

## D10. Rare Vietnamese readings lose to English
Inside a Vietnamese sentence, borrowed words such as `test`, `post`, `mix`, `box`, `tax`, `bus` would otherwise become tét, pót, mĩ, bõ, tã, bú. When the tie table marks the Vietnamese syllable as rare, English wins even after a Vietnamese word (rule 3c).

## D11. Both-common ties follow context; the cost is accepted
About 70 words are common in both languages (`last`/lát, `max`/mã, `car`/cả, `gif`/gì; see D28 for the measured count), about 2% of English words in everyday text. "giá max" comes out as "giá mã" and is fixed with one Delete press. This is accepted.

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
A global event tap cannot run in a sandboxed app. Builds are direct downloads from GitHub Releases. Own builds: built locally and signed with a self-created certificate so the Accessibility permission survives rebuilds. Public release: Apple Developer ID plus notarization.

## D20. Open source, Mac first
MIT license. The app reads every keystroke, so readable source is the answer to "is this a keylogger". Windows follows after the Mac version is stable.

## D21. Name and identity
The app is named Happy Telex. The menu bar shows the Happy mark as a single-colour template image; the app icon uses the sky-blue favicon. Source artwork is in `assets/logo/`.

## D22. Classic tone placement
In an open two-vowel group the tone goes on the first vowel: `hoaf` gives hòa, `thuyr` gives thủy, `khoer` gives khỏe. With a final consonant it goes on the second (`hoanf` gives hoàn); a vowel with a mark always takes it (ươ takes it on ơ); three vowels take it in the middle (khoái). Reason: this is the default of the most widely used Vietnamese keyboard and what most people write in chat and news text. The placement lives in one function, so switching to modern placement (hoà, thuý) later is a small change. The syllable validator must accept both placements, since text written by others uses either.
Rejected: modern placement as the default.

## D23. Standalone `w` gives ư
A `w` with no vowel before it in the word types ư: `w` gives ư, `wf` gives ừ, `nhw` gives như. `ww` gives a plain `w`. A `w` after a vowel it cannot change (`new`) is a plain `w`. Reason: ừ and như are very common in chat, and the English words this turns into non-syllables (`with` gives ưith) are restored by rule 4a anyway; the validator issue (P1-03) already lists `ưith` as an expected output.
Rejected: `w` always literal unless it follows a, o or u.
*Note (D82): a `w` that is the whole word is now the letter w.*

## D24. `uo` shorthand for ươ
One `w` after `uo` gives ươ: `dduowcj` gives được, `nguowif` gives người, `truowngf` gives trường. `uwow` also works. While the pair ends the word it stays uơ, so `thuowr` gives thuở and `huow` gives huơ; as soon as any letter follows, it becomes ươ. After `qu` the u is part of the onset (`quow` gives quơ). This is a standard typing (the `w` is next to the `o`).
Rejected: requiring `uwow`, which nobody types.

## D25. Telex transformer details
- `dd` changes only a `d` at the start of the word (đ is only an onset), so `add` stays `add` while `did` gives đi through a split double.
- A mark key (`aa`, `ee`, `oo`, `w`, `dd`) acts on the last vowel group even with letters in between (`theme` gives thêm). Such a mark is a split double (D6) and the word is flagged as not a standard typing. A tone key between the vowel and its doubled key also splits it (`asa` gives ấ, split), because the doubled keys are not adjacent.
- Pressing a mark key again cancels the mark and types the key (`ass` gives `as`, `off` gives `of`, `aaa` gives `aa`, `ddd` gives `dd`). After such a cancel the rest of the word is typed literally, so the user's escape is never undone by a later key.
- `z` removes the tone; with no tone it is a plain `z`. Tone keys with no vowel before them are plain letters (`xin`, `tra`).
- Each output letter keeps the case of the key that created it; modifier and tone keys do not change case (`VIEETJ` gives VIỆT, `Vieetj` gives Việt).
- A word holds at most 32 keys; longer words are reported as overflow.

## D26. Syllable validator and its reference list
- A syllable is valid when it is a known onset plus a known rhyme that the spelling rules allow together (`k gh ngh` only before `e ê i y`; `c g ng` never before them; `qu` and `gi` take the next vowel; `iê` is written `yê` with no onset), with at most one tone, only sắc or nặng after a final `c ch p t`, and the tone where classic or modern placement puts it (both `hòa` and `hoà` are accepted, as D22 requires). `p` is accepted as an onset for loanwords (`pin`).
- "Can still become a syllable" (early restore) ignores tones and lets a plain letter match the marked letters Telex can still make from it (`a` to ă or â, `o` to ô or ơ, `e` to ê, `u` to ư, a starting `d` to đ), because those keys may still come later (`nguoi` can still become người). Every prefix of a valid syllable passes.
- Reference list: no Vietnamese syllable list with a clearly MIT-compatible license was found (the lists on GitHub carry no license; Hunspell vi_VN is GPL; `wordfreq` data is CC BY-SA). The list is therefore generated from the spelling rules by `tools/syllables/generate.py`, written for this project (MIT), and encoded differently from the Rust validator so the two cross-check each other. It holds every spellable syllable (about 16,500), more than the about 7,000 in real use. A hand-written list of about 1,400 real syllables in `core/tests/syllables.rs` checks the rules against real words independently.
- The widely written variants `khuyếch` (rhyme `uyêch`) and `qu` + `i` rhymes (`quít`, `quìn`, alongside `quýt`) are accepted, so early restore never undoes them.
Rejected: committing an unlicensed or share-alike list. Cost: the validator also accepts spellable syllables nobody uses (`uýa`, `gieng`); real-usage filtering, if needed, belongs to the tie table (P1-05).

## D27. English dictionary source and the `ass` / `ddc` cases
Source: SCOWL (Spell Checker Oriented Word Lists) by Kevin Atkinson, http://wordlist.aspell.net/, with the per-level files taken unchanged from the npm package `wordlist-english` 1.2.1 (MIT). License: SCOWL's own MIT-like permission notice ("permission to use, copy, modify, distribute and sell these word lists ... for any purpose ... without fee, provided that the copyright notice appears in all copies"). The levels used (10, 20, 35, 40) come from public-domain lists (Moby Words II, Brian Kelk's UK wordlist, 12Dicts) and the 1990 Census names are not included at these levels; attribution is required, so the notice is in `NOTICE`. Levels above 40 are not used because they add the UKACD list, which has an extra verbatim-notice condition.
The SCOWL level is the frequency bucket (1 most common to 4). About 45,000 words, lowercase a-z only, plus about 300 original developer terms (`tools/english/dev_terms.txt`, bucket 1; 16 added in D42).
Rejected sources: wordfreq data (CC BY-SA 4.0, share-alike conflicts with MIT), hermitdave FrequencyWords (CC BY-SA), Google 10,000 / Norvig counts (derived from the LDC Web 1T corpus, license not clearly open for redistribution). Cost of SCOWL: levels are coarse frequency classes, not counts.
Deliberate entries (rules 4b and 4c):
- `ass` is removed from the dictionary. SCOWL lists it, but the doubled-key escape (`ass` gives `as`) is far more common in Vietnamese chat than the word itself, and rule 4b only keeps the output when the raw keys are not an English word. Cost: someone who really means "ass" gets `as`; the Delete toggle restores it.
- `ddc` is not an English word and stays out, so it becomes `đc` by rule 4c.
- Single letters other than `a` and `i`, and a few abbreviation and plural fragments (`cs`, `ks`, `ts`, `mes`, `mys`, ...), are removed from SCOWL because they would wrongly count as English evidence (rules 3d, 4a). The list is in `tools/english/build_english.py`.
Lookup is allocation-free: one sorted blob per word length (binary search), the query is lowercased in a 32-byte stack buffer, and prefix lookup checks each longer length. Linked into a binary it adds about 404 KB.

## D28. Tie table: source, license split, thresholds
Generated by `tools/ties/build_ties.py` (one documented command) from this project's own engine: `core/examples/tie_candidates.rs` runs every English dictionary word through the Telex transformer and keeps those whose output is a valid syllable; the script keeps only standard typings (split doubles `there`, `reset`, `did`, `theme`, `these` are always English, D6).
Frequencies: `wordfreq` 3.1.1 (pip, build time only), English (`en`) and Vietnamese (`vi`) Zipf values. The Vietnamese reading is looked up with the tone on every plain vowel (the engine writes classic `hòa`, `thủy`; wordfreq text often has `hoà`, `thuỷ`), NFC-normalised, and the frequencies are summed. The SCOWL buckets are not used for classification (D27).
License split (decided 2026-12-09): wordfreq data is CC BY-SA 4.0, so `core/src/tie_data.rs` and `data/tie_table.csv` are CC BY-SA 4.0 with a header saying so; the generator and the engine stay MIT; `NOTICE` carries the attribution. The CSV is editable: change `class` or `default`, then run `python3 tools/ties/build_ties.py --from-csv` (no wordfreq or cargo needed) to rebuild the Rust file.
Result: 661 candidates (valid-syllable outputs of dictionary words), 89 split doubles excluded, 125 more excluded for two or more tone keys (see below), 447 standard typings, 226 of those dropped because the Vietnamese reading is absent from wordfreq `vi` (Zipf below 3.0, "zero frequency": `more`/mỏe, `of`/ò, `was`/ứa, `test`/tét, `post`/pót), leaving 221 entries: 69 "both common", 152 "Vietnamese rare". The "both common" ones cover about 2.0% of English tokens (`this` and `as` 1.3%), all entries about 5%. (Before the two-tone-key rule the table had 284 entries, 98 both common.)
Thresholds (Zipf): "both common" when the Vietnamese reading is at least 4.5, otherwise "rare". Default reading is English when English exceeds Vietnamese by at least 0.75, otherwise Vietnamese; rare entries default to English; `this` and `as` are fixed to English (D12, overrides list in the script). These were picked from the data so the spec examples land: `mix` (vi 4.27) is rare, `lost` (4.55) and `last` (4.78) are both common, so the class threshold has only a narrow gap; the margin 0.75 puts `been` (6.27 vs 5.93) and `its` (6.14 vs 5.66) on Vietnamese and `last`, `lost` on English as SPEC rule 3d states. `list`/lít (en 5.28, vi 3.91) lands "rare". Decision 2026-12-09: it stays rare, follow the data; "xem list" is therefore English (rule 3c) and is no longer a known limit.
Words not in the table: an English word whose output is a valid syllable but which is not in the table (dropped for zero Vietnamese frequency, or a split double or two tone keys) behaves like "Vietnamese rare": English wins, with no context check (for split doubles that is rule 3a anyway).
`max` was missing from the SCOWL levels in use and was added to `tools/english/dev_terms.txt` (it is a developer term) so that it is a tie word.
Decision 2026-12-09: a word reached with two or more tone keys is not a standard typing. A tone key counts when it sets, changes, cancels or removes the tone (`s f r x j`, and `z` when it removes a tone); `cars` is r (cả) then s (cá), so two. The engine counts these while the word is typed (`Word::tone_key_count`), not by counting letters. Like split doubles (D6) such words are always English with no context check (rule 3a) and are not in the table: `cars`, `bars`, `mars`, `hurts`, `sorts`, `cheers`, `burst`, `arms`, `dwarfs`. Reason: nobody types two tone keys to write cá (the Vietnamese typing is `cas`). Cost: a Vietnamese typist who corrects a tone by typing a second tone key, on a word whose raw keys are English, gets English; the Delete toggle fixes it.
Known limit: wordfreq `vi` is web text and contains some English-origin or name syllables (`lee`/lê); the table can be edited through the CSV.

## D29. Action text capacity is 128 bytes
Decision 2026-12-09. `MAX_ACTION_BYTES` (the replacement text in one action) goes from 64 to 128 bytes. A word holds at most 32 keys and one letter takes at most 4 bytes in UTF-8 (Vietnamese letters take 2 or 3), so a whole word always fits; the code checks this at compile time. If text ever did not fit, the engine emits nothing partial: the key passes through and the engine stops touching that word until the next boundary. A word longer than 32 keys is handled the same way: the keys after the 32nd pass through and the word is not decided, because it can no longer be restored exactly.

## D30. Decision engine: how the rules are applied
Choices made while building the engine (P1-06), where SPEC section 4 leaves room:
- **Actions.** A boundary correction is "delete N, type text, then send the boundary key" (`Action::ReplaceThenPass`), so the correction always reaches the app before the boundary key (SPEC section 6, rule 2). N counts letters as the user sees them; every Vietnamese letter is one precomposed character.
- **Rule 0, three kinds of "do not touch".** A word typed right after `. _ - / @ (` with no space is shown exactly as typed: no Telex at all (`file.docx` must not become `file.dõc`). A word with a digit is shown exactly as typed from the digit on: if Telex had changed it, the raw keys come back (`test1`, not `tét1`). A word with two or more capitals keeps its Telex output (`VIEETJ` gives VIỆT) but gets no early restore and no decision. None of these words count as context.
- **Not typed continuously.** The engine only ever deletes letters it showed for the current word since the last boundary, reset or Delete it could not follow. A reset (click, arrow key, shortcut, focus change) forgets the word and the sentence context, and the next keys start a new word with Telex on. This is how "a word that was not typed continuously is never rewritten" is met: its earlier part is forgotten, so it cannot be touched. Skipping Telex after every click was rejected: the first word typed in a new chat box would lose its marks.
- **Escapes are exempt from early restore.** After a doubled key cancels a mark (`ass` gives `as`), early restore does not run for that word. Otherwise `ass` would be restored to `ass` mid-word and rule 4b could never apply. Rules 4a and 4b decide at the boundary (`off` is restored, `ass` stays `as`).
- **Words Telex did not change** count as context as described in D31.
- **Boundary classes.** Whitespace and sentence punctuation (`. , ; : ! ? ) ] } "` and closing quotes) let context decide (rule 3b); anything else, including `'` (`car's`) and `@`, restores a tie word. Context is cleared by `. ! ?`, `…` and Enter, not by a comma, and by a reset.
- **Delete inside a word** removes the last letter shown and rebuilds the word from the remaining keys, so Telex keeps working (`vieet`, Delete, `tj` gives việt). If an early restore was caused by a typo, Delete brings the Telex output back once the rest can still become a syllable (`vieetk`, Delete, gives viêt). If the engine cannot tell which key made the deleted letter, it forgets the word and starts afresh. Delete right after a boundary is the Delete toggle (D32).

## D31. Unchanged English words are English context, except everyday Vietnamese ones
Decision 2026-12-09. A word Telex did not change (rule 1) whose keys are in the English dictionary counts as certain English for rule 3d, even when it is also a valid Vietnamese syllable (`I`, `a`, `the`, `my`, `me`). So "I need a car" has three English words before `car` and comes out English. The exception is a hand-picked list of 53 words that are everyday Vietnamese written without marks and also English words (`con`, `hay`, `do`, `to`, `tin`, `nay`, `qua`, `bay`, ...; `COMMON_VIETNAMESE` in `core/src/engine.rs`). Those count for neither language, so "em đi to car" still gives cả. The list was picked from the 130 dictionary words that are unmarked valid syllables; it is original to this project (MIT).
D9 still holds: one English word is not enough, so "meeting car ngayf" at the start of a sentence gives "meeting cả ngày".
Rejected: looking back over a window of three words, where one English word would be enough. It would turn "meeting cả ngày" into "meeting car ngày", reversing D9.
Cost: an English sentence built only from words on the list (`so can do`) gives no English context; the list must be kept up to date as misses are found in daily use (P3-01).

## D32. Delete toggle and learning: how they are applied
Choices made while building the toggle and learning (P1-07), where SPEC section 4 leaves room. The toggle follows every boundary, Enter and Tab included, as SPEC section 4 says (decided 2026-12-09; issue P1-07 had asked for no toggle after Enter). "Which words toggle" was decided on 2026-12-09 (only the words the app chose between toggle); it corrects SPEC section 5 on proper names.
- **Which words toggle.** Tie words (rule 3, either way), restored words (rules 4a and 4d, and early restore), and doubled-key escapes (rule 4b: `ass` gives `as`, Delete gives `ass`, as D27 promises). Words the app did not choose between two forms do not toggle, and Delete removes the boundary as usual: rule 1 (Telex changed nothing), rule 2 (a real Vietnamese word such as `được`), rule 4c (`đc`) and rule 0. Making every Vietnamese word toggle would turn each Delete meant for a space into a surprise. Cost: a proper name that is a valid syllable (rule 2) is not fixed by the toggle, and doubling the tone key does not rescue it either (`Larss` stays "Larss", because rule 4b keeps the output only when it is an English word). This was accepted for v1 (2026-12-09); the only way today is to turn Vietnamese typing off for the name, and a fix for the doubled key is a separate issue (SPEC section 5 is corrected). *Note (D35): the doubled-key part of this cost is superseded. `Larss` now gives "Lars" and `Hanss` "Hans"; the toggle still does not switch `Lars`/"Lá".*
- **The other form** is the raw keys or the full Telex output of the keys. For an early-restored English word that can be odd (`Wilson`, Delete, gives `Ưilón`); a second Delete then works normally.
- **What closes the toggle window:** any key, any boundary, a reset, or the Delete itself. After a toggle, the word counts as context for neither language.
- **Learning counts only tie words that reach rule 3c**: standard typing and a whitespace or sentence-punctuation boundary. Words that are always English by rule 3a (`reset`, `cars`) or 3b (`max@`) and restored non-tie words are never learned. Two toggles in the same direction learn the word; a toggle the other way starts the count again. The engine remembers words toggled once for the 8 most recent words, in memory only, and forgets them on quit.
- **Unlearning.** Two toggles back to the form the word would have without learning remove its entry (`last` taught Vietnamese, then twice back to English). For a "rare" word, two toggles to English keep an English entry, so it stays "both common" and Vietnamese context can win.
- **Storage.** The engine holds up to 512 learned words (there are about 450 tie candidates) in fixed memory and does no I/O. The platform shell loads the list at start (`load_learned`), asks after each event whether it changed (`learned_changed` returns the whole list once after a change) and saves it. Editing or clearing from the menu is the shell loading an edited or empty list. Loading drops invalid entries, duplicates (the last wins) and entries that would change nothing.

## D33. C interface: shape and error handling
Choices made while building the C interface (P1-09, header `core/include/happy_telex.h`, code `core/src/ffi.rs`). No typing behaviour changes.
- **Hand-written header, not generated.** About 15 functions and 5 types; a generator would be one more build tool to trust. A test checks that the header's constants match the Rust side. Revisit if the interface grows.
- **No allocation across the boundary.** The shell passes a pointer to an `HtAction` (kind, backspace count, up to 128 UTF-8 bytes) which the call fills in. Only create and destroy allocate. Learned lists are copied into a shell-provided array with room for 512 entries (smaller is an error), so a change is never half-delivered.
- **Errors are return codes** (null pointer, invalid character, bad length, caught panic). On any error an action output is set to pass-through, so a failing engine never eats a key. A panic is caught at the boundary; the shell should then call reset. Misaligned or dangling pointers cannot be detected and are the caller's duty.
- **One thread at a time per engine.** The engine has no locks; the Mac event tap is single-threaded.
- **Static library** (`staticlib`) built next to the Rust library. CI compiles and runs a C smoke test that types `tooi cos meeting`.

## D34. `qu` + `ên` and `qu` + `ăp` were missing from the syllable rules
Found by the release gates (P1-08): `tooi queen` gave "tôi queen". Cause: after `qu` the validator only accepted a rhyme that starts with a medial vowel (`uê`, `uâ`, `uy`, `oa`...). `quên` is qu + ên, and the rhyme table had `uêch uênh uêt` but not `uên`; `quắp`/`quặp` (qu + ăp) were missing the same way. Fix: `ên` and `ăp` are accepted after `qu` only, like the existing `qu` + `i` rhymes (qui, quít). They are not added as general rhymes, because `tuên` or `xoắp` are not Vietnamese. Newly accepted: quên quến quền quển quễn quện quắp quặp. Both the Rust rules and `tools/syllables/generate.py` changed, so the two stay cross-checked.
Side effect, by the existing tie rules (D28): `queen` is now an English word whose Telex output is a valid syllable, so it entered the tie table as "both common" (English 4.9, Vietnamese 5.2), default Vietnamese. After Vietnamese words it gives `quên`; after two English words it stays `queen` ("God save the queen"); alone at the start of a sentence it gives `quên` and one Delete press brings back `queen`. The table now has 222 entries, 70 both common.

## D35. A doubled tone key at the end of a word types what you typed, minus the extra key
Decisions 2026-12-10 on P1-10 (issue #27). Before, rule 4b kept a doubled-key escape only when the output was an English word (`ass` gave `as`, `Tonss` "Tons"); anything else went to rule 4d and came back as the raw keys, doubled letter included (`Larss` gave "Larss"). So a proper name that Telex turns into a valid syllable (`Lars` gives "Lá", `Hans` "Hán") had no way out except turning Vietnamese typing off.
- **The rule.** When the last two keys of the word are the same tone key (`s f r x j`) or `ww`, the last key cancelled a mark, and the raw keys are not an English word (rule 4a runs first, so `boss`, `class`, `pass`, `miss`, `Bass`, `Jeff` are unchanged): the screen shows the raw keys without the last key, English word or not. `Larss` gives "Lars", `Hanss` "Hans", `Timss` "Tims", `ww` "w" (as D23 always said), `ass` "as" (unchanged).
- **Raw keys, not the Telex output.** The first approved wording was "keep the output". It does not work for `Larss`: the `r` in `Lars` is itself a tone key (L a r gives Lả, s changes it to Lá), so the second `s` only cancels the tone and the output is "Las". So the raw keys without the extra key are typed instead. While the word is typed the screen still shows the Telex output ("Las"); it becomes "Lars" at the boundary.
- **End of the word only.** A doubled tone key inside the word works as before (kept only when the output is an English word, else rules 4c and 4d), so names with a double letter inside stay correct: `Russell`, `Tiffany`, `Larry`, `Morris`, `Harrison`, `Torres`, `Rossi`. Applying the rule everywhere would have given "Rusell", "Tifany", "Lary".
- **Guards.** Not when the output has a Vietnamese mark (đ ă â ê ô ơ ư or a tone) that the raw keys would lose: `ddass` stays "đas" and `Vieetss` "Viêts" (rule 4c, as before). Not when the escape came before the last key: `www` (w gives ư, the second w gives w, the third is typed as is) is restored to "www" by rule 4d, so `www.` is safe.
- **Delete toggle.** Unchanged in kind (D27, D32): the other form is the raw keys. `Larss`, space, Delete gives "Larss "; `ww`, space, Delete gives "ww ". Such a word is no evidence for either language and is never learned. Early restore is unchanged: an escaped word is not restored early (D30), and a word restored early before the doubled key stays restored.
- **Cost, accepted.** A name that really ends in a doubled tone key and is not an English word loses one letter: `Voss` gives "Vos", `Ross` "Ros", `Hess` "Hes" (before, `Hess` already gave "Hes" by the old rule, because "hes" is an English word). Delete right after the word fixes it. No English dictionary word and no line of the mixed-corpus snapshot changed (checked with `core/examples/escape_check.rs`: every dictionary word with a doubled tone key, lowercase and Capitalised, plus 40 names).
- **Not changed.** A word with two or more capitals is still not decided (rule 0), so `LARSS` gives "LAS".

## D36. Delete toggle after Enter and Tab: only when the platform can confirm it is safe
Decision 2026-12-10 (P2-01). Supersedes D32 for Enter and Tab only; the toggle after space and punctuation is unchanged.
The toggle deletes the word and its boundary and types both again (`make_toggle`: backspaces + 1, then the other form plus the boundary). After Enter or Tab the caret may no longer be after the word: Tab can move focus to another field, where browsers select all its text, so the backspaces would wipe that field and the retyped Tab would move focus again; Enter can send a chat message and leave the same field empty, so the retyped Return would send a stray second message. macOS gives no event for a focus move inside a web page or an Electron app, and Accessibility, the only source, is often silent there or late.
- **Rule.** The Mac shell remembers the focused field when Enter or Tab arrives. When Delete comes next, it toggles only if Accessibility reports the same field, no selection, and the text right before the caret is exactly the word and boundary the shell typed. Any missing answer, error or doubt means no toggle: the shell resets the engine and Delete is a normal delete. Nothing the engine did not type is ever deleted.
- **Effect.** Expected to work in TextEdit, Notes and Safari; probably off in Chrome web pages, Slack, Zalo and VS Code. To be confirmed by the manual tests and recorded in `docs/COMPATIBILITY.md`.
- **Engine unchanged.** The decision lives in the shell (`FocusGuard` in `macos/`), with unit tests; the engine still offers the toggle after every boundary.
- **Cost.** One Accessibility call on each Enter and Tab (timeout 0.1 s), and a few on a Delete right after them. The shell holds the last word and its boundary in memory for the check, never on disk.
- **Shift+Tab.** Decision 2026-12-10: Shift+Tab (which moves focus back and does not type a tab) decides the word like Tab, but never allows the Delete toggle afterwards; the shell resets the engine right after it.
- Rejected: always allow the toggle (can wipe a field or send a message); never toggle after Enter or Tab (loses the toggle in apps where it is safe); forcing Accessibility on in Chrome and Electron apps (slows them, known window-animation side effects, still racy).

## D37. Excluded apps are saved too (bundle ids only)
Decision 2026-12-10 (P2-02). The SPEC said the learned-words list was the only stored data, but the excluded-apps list (SPEC 6, rule 4) must be editable from the menu and remembered across restarts. It is now saved as well.
- **What is saved.** App bundle ids only (for example `com.tinyspeck.slackmacgap`), never anything typed. The file accepts only ids made of letters, digits, `.`, `-` and `_`, so it cannot hold free text.
- **Where.** `~/Library/Application Support/Happy Telex/excluded-apps.json`, next to `learned-words.json`, readable by the user only (mode 0600).
- **Shape.** The file keeps the user's changes, not the whole list: the ids the user added and the built-in ids the user removed. The list in effect is the built-in list plus added minus removed. Reason: a later version can ship new built-in entries (a new terminal) and users who changed the list still get them; a built-in app the user removed stays removed. A damaged file counts as no changes.
- **Adding from the menu** uses the app that was in front before the menu was opened, never Happy Telex itself.
- Rejected: keeping the list in memory only (lost at every restart); storing the whole list (new built-in entries would never reach users who changed it).
- SPEC section 6 rule 3 and the Learning paragraph now say: nothing typed is stored; stored data is the learned words plus the excluded app ids.

## D38. Repeat the Delete toggle with Space then Delete
Decisions 2026-12-10 on P1-11 (issue #39). Request: "tổ hợp space + delete nên dùng được nhiều lần"; chosen meaning: "Space rồi Delete lại đổi". Before, once a word had been toggled, Delete removed the boundary and a new Space then Delete was a normal delete, so a word could be switched only once. Extends D13 and D32; D36 is unchanged.
- **Rule.** After a toggle, a Delete with nothing typed in between removes the boundary (a normal delete, unchanged). If the next key is Space, the word is decided again: Delete right after that Space switches it to its other form and types the Space again. This repeats as often as the user likes: `last `, Delete "lát ", Delete "lát", Space "lát ", Delete "last ", Delete "last", Space "last ", Delete "lát ".
- **Space only.** Punctuation, Enter or Tab after the deleted boundary are typed normally and do not reopen the toggle. The first toggle still follows any boundary (D32, D36): `last.` Delete gives "lát.", and Delete, Space, Delete after it gives "last ".
- **What ends the repeat:** a letter or digit (it starts a new word as before; the toggled word is never rewritten), a second Delete (Delete Delete stays a normal delete), any boundary other than that one Space, a second Space, and a reset (click, arrow, shortcut, focus or app change).
- **Learning: only where the word ends up counts.** The first toggle away from the form the app chose counts as in D32. A toggle back to that form cancels it exactly: the count of the earlier toggle returns, and a learning or unlearning that toggle just caused is undone (the shell is told the list changed and saves it again). Toggling away again counts again. So `bus` Delete, Delete, Space, Delete leaves "bus " and counts nothing; going round three times and ending on "bú " counts one toggle to Vietnamese. Rejected: counting every toggle (a word that ends English could stay learned as Vietnamese), counting only the first toggle of each word (same flaw).
- **Enter and Tab** (no change). The Mac shell is unchanged. Because only Space reopens the toggle, the D36 focus check is never needed for a repeat. The first toggle after Enter or Tab still needs that check.
- **Engine.** The engine keeps the last toggled word (its keys, the form shown, and the undo record for learning) in fixed memory until any other key arrives. No allocation; nothing is stored. Loading the learned list drops a pending toggle and repeat, since their undo record belongs to the old list.
- **Context.** A repeated word is no evidence for either language, like any toggled word (D32).

## D39. Chromium and Electron apps: what counts as a focus change, and the key code of typed letters
Issue #42 (P2-06), 2026-12-10. Two shell-only fixes; the engine and its rules are unchanged.
- **Focus reports for the same field.** Signal (Electron) sends the Accessibility "focused element changed" notification again for the search field that already has focus, right after a key is typed (seen with a debug build: the notification named the same element that was focused before). The shell treated every report as a focus change (SPEC 6 rule 1) and forgot the word. Effect: `as`, Space, Delete in Signal's search gave "as" instead of "á "; a word could also lose its English restore when the report came in the middle of it (likely the reported "meeting" giving "mêting" in the Claude app). **Rule:** a report is a focus change only when it names a different element from the previous report (compared with CFEqual). The first report after an app switch always counts. Clicks, arrows, shortcuts and app switches still reset as before.
- **Why this is safe.** Focus that really moves to another field is reported with that other element, and still resets the word. The check costs nothing on the typing path: it uses the element the notification already carries, with no new Accessibility call. Remaining gap, accepted: an app that moves focus to another field and back without the user clicking or typing a boundary, and reports only the return, would keep the word; no app is known to do this.
- **Key code of typed letters.** Corrected letters are posted as key presses that carry the letter as Unicode text. The key code was always 0, the `A` key. When typing fast the user often still holds the real `A` key when the next key triggers a correction, so the app received a second key-down for a key it believed was already down. In the Claude app the corrected letter was then lost: `vaf` gave "v", `nawng` "nng", `car` "c", `ngayf` "ngy". Every lost letter replaced an `a` the user had just typed, while the same shape with another vowel came out right (`gõ`: o then x; `chưa`: u then w). **Rule:** the shell uses the first of the letter keys A, Q, Z that is not held down at that moment (from the system key state).
- **Not verified.** The lost letters could not be reproduced in the fields approved for testing (Signal's search box and TextEdit), even with overlapping keys 12 ms apart; the Claude app was not touched. The cause above is inferred from reported examples.
- Rejected: a key code that belongs to no key (some apps may read it as another key, for example Return); watching key-up events to track held keys (more events through the tap, same answer as asking the system key state).

## D40. Delete toggle after any boundary: check the text before the caret when the app can tell
Decision 2026-12-10 on P2-07 (issue #44): "Kiểm tra, không rõ thì đổi" (check; when unsure, toggle). Extends D36 from Enter and Tab to every boundary and to the D38 repeat, with a softer rule for the case where the app gives no answer. Shell only; the engine and its rules are unchanged.
- **Problem.** macOS autocorrect (Edit > Spelling and Grammar > Correct Spelling Automatically, on by default in TextEdit, Notes, Mail and Safari fields) can change a word right after Happy Telex typed it. Measured in TextEdit with real keys: Happy Telex restored `bus` at the Space; the field showed "bus " 5 ms later and "bú " by 15 ms, so autocorrect runs while the app handles the Space, not after a delay. It depends on the text around it (after "xin chào các bạn đi" yes, after "xin chào đi" no). The toggle then deletes the letters it believes are on screen: it kept the shared "b", deleted three characters ("us ") and typed "ú ", which on the real screen "bú " also took the "b": "đi ú ". A larger change by autocorrect would delete text before the word. In the other direction, a toggle that types "bus " is turned back into "bú " by autocorrect at once, and Happy Telex's count of the screen is wrong from then on.
- **Rule.** On a Delete right after any boundary other than Enter or Tab, and on every Delete that may repeat a toggle (D38), the shell asks Accessibility for the text right before the caret and compares it, Unicode scalar by scalar, with the word and boundary it typed:
  - the same: toggle as before;
  - different, shorter, or a selection: no toggle; the shell resets the engine and Delete is an ordinary delete;
  - no answer (no focused element, no caret position, no text, or an empty field), or the shell lost track of the word (over 40 letters): toggle as before D40. Many Chromium and Electron fields give no answer, and macOS autocorrect does not run in them.
  After Enter and Tab the stricter D36 rule is unchanged: any missing answer means no toggle.
- **Tracking the word through a toggle.** The shell's copy of the screen (`WordMirror`) now keeps the word with its boundary after a boundary and follows the toggle (deleted and retyped), the plain Delete after it and the Space that reopens it, so the repeat is checked too. The next letter starts a new word, as in the engine.
- **Cost.** One Accessibility request (focused element, caret, text before it) on a Delete right after a boundary or a toggle; other Deletes are untouched. Measured with real keys: 0.3 to 1.1 ms in TextEdit (once 4.8 ms) and 0.3 to 0.8 ms in Signal's search box (once 3.4 ms); Signal answered with the text each time, so the toggle is checked there too. The timeout is 0.1 s, so an app that never answers could delay such a Delete by up to that. In an app where autocorrect changed the word, the toggle is off for that word; Cmd+Z undoes macOS's correction in one step.
- Rejected: no toggle when the app gives no answer (the toggle after Space would stop in Chrome web pages and Electron apps, where autocorrect does not run); reading the field after every boundary to catch autocorrect (an Accessibility request on every word, and a race with autocorrect); documentation only (leaves a toggle that deletes text Happy Telex did not type).

## D41. `sếp` is a "both common" word with a Vietnamese default
Issue #14 (P3-01), backlog found by the release gates. `seeps` was in the tie table as "Vietnamese rare" because wordfreq (web text) puts `sếp` at Zipf 4.30, under the 4.5 line for "both common" (D28). In office chat `sếp` (boss) is far more common than that, so `seeps` always came out English ("báo seeps", "Seeps muốn xem"). It is now "both common" with default Vietnamese: alone, at the start of a sentence, after one English word or after a Vietnamese word it gives `sếp`; after two English words in a row it stays `seeps` ("please send seeps"); one Delete press switches either way (D32).
- **Where.** The row in `data/tie_table.csv` was edited and `tools/ties/build_ties.py` got `FORCE_BOTH_VIETNAMESE = {"seeps"}`, so a regeneration from wordfreq keeps it. Table: 222 entries, 71 both common, 151 rare.
- **Cost.** Someone writing the English word "seeps" (water seeps through) gets `sếp` unless two English words come before it; Delete fixes it. Judged much rarer in chat than the Vietnamese word.
- **Not changed.** Other "rare" entries are untouched. Words like `seeps` that are common in Vietnamese chat but low in wordfreq should be found from real misses.

## D42. Developer and everyday tech words added to the dictionary
Issue #14 (P3-01). Words found by typing about 600 candidate chat and developer words alone through the engine: only the ones that were mangled are added. Added to `tools/english/dev_terms.txt` (original list, MIT, bucket 1), 16 words: `wifi` (was "ừii"), `docs` ("dóc"), `ux` ("ũ"), `aws` ("ắ"), `wfh` ("ừh"), `wip` ("ưip"), `asap` ("ấp"), `saas` ("sấ"), `bots` ("bót"), `gifs` ("gí"), `meme` ("mêm"), `memes` ("mếm"), `wireframe` ("ưiểam"), `workflow` ("ườkl"), `workflows` ("ướkl"), `pwa` ("pưa").
- **Tie behaviour.** Of these, `docs`, `ux`, `aws`, `bots`, `gifs`, `memes` have Telex outputs that are valid syllables (dóc, ũ, ắ, bót, gí, mếm). They are not in the tie table, so they behave like "Vietnamese rare": English wins (SPEC 4 rule 3c). Gate 1 lists them as known limits. A later regeneration of the table from wordfreq may add some of them; review the new rows then (a "rare" class is the intended result for all of them).
- **`rust` left out on purpose.** `rust` gives `rút` (a very common Vietnamese word, typed `rust` as well as `ruts`). Making it English would break `rút` typed with a late tone key; making it a tie word needs a real frequency check. Left open (see D45).
- **Regeneration.** `tools/english/build_english.py` needs the SCOWL files from npm (`wordlist-english`), which were not downloaded for this change. `core/src/english_data.rs` was updated from its own contents plus the 16 words, in the generator's exact format (45,290 to 45,306 words).
- **Not changed.** `queen` (D34), `gif`/`tar` (tie words, Vietnamese default), proper names.

## D43. `qu` + `ao` and `qu` + `au` are valid syllables
Issue #14 (P3-01). Same kind of gap as D34. `quào` (to scratch) and `quạu` (grumpy, also `quạo` in the south) came out as the raw keys: after `qu` the validator accepted only a medial rhyme, and `ao`/`au` are not medial rhymes (`oao`, `oau` do not exist). Fix: `ao` and `au` are accepted after `qu` only, with every tone, like `ên` and `ăp` (D34). They are not general rhymes: `hoào` and `loạu` stay invalid. Newly accepted: quao quáo quào quảo quão quạo quau quáu quàu quảu quãu quạu. Both `core/src/syllable.rs` and `tools/syllables/generate.py` changed (16,608 to 16,620 syllables); the cross-check in the syllable test data stays in step.
- **Checked.** About 70 other real `qu` words were typed (quào, quẹo, quên, quắp, quạch, quánh, quặng, quậy, quở, quỹ, ...); only these two rhymes were missing.
- **Side effect.** No English dictionary word turns into one of the new syllables (gates 2 and 3 unchanged).

## D44. Rule 4c does not protect a word with a split double (`Sarah`)
Issue #14 (P3-01). `Sarah` gave "Sẩh": S a r a h, the `r` is a tone key (hỏi), the second `a` is a split double for `â`, the output has a Vietnamese-only letter and one vowel group, so rule 4c kept it as a Vietnamese typo.
- **Rule.** At the boundary, rule 4c (keep the output, SPEC 4) no longer applies when a mark came from a split double (a doubled key that is not right after its letter; `w` typed after the letters it changes counts too). Such typing is already treated as English for tie words (rule 3a); the same reasoning now applies here, so the word falls to rule 4d and the raw keys come back: `Sarah` gives "Sarah". Delete right after gives the Telex output "Sẩh" (D32).
- **What still works.** `đc`, `đk` and other abbreviations (adjacent `dd`), a mistyped `người` (`nguwoif`) and every Vietnamese syllable (rule 2 is before 4c; gate 1 passes 100%).
- **Early restore is unchanged.** A first attempt also changed the mid-word check and broke 132 typings in gate 1 such as `boeoo` (split double, then the same key again to escape it, rule 4b). So only the boundary decision changed.
- **Cost.** A Vietnamese typo that uses a split double and ends up with a Vietnamese-only letter and one vowel group is no longer kept (it comes back as the raw keys); Delete brings the Telex output back. No such case is in the 300-line corpus or in the gates.
- **Not changed.** Names that are valid syllables (`Lars`, `Hans`, #27) and the `(` rule.

## D45. `rust` defaults to English
Decision 2026-12-10 ("make rust English"), following the question left open in D42. `rust` was already a "both common" tie word (English Zipf 3.74, `rút` 5.19), so by the frequency rule (D28) it defaulted to Vietnamese: `learn rust` and `the rust compiler` gave "rút". It now defaults to English (`OVERRIDES` in `tools/ties/build_ties.py`, like `this` and `as` in D12), and stays "both common", so context still decides (SPEC 4 rule 3d).
- **What the user sees.** Alone, after English words, or after one English word: `rust`. After a Vietnamese word: `rút` (`tooi muoons rust tieenf` gives "tôi muốn rút tiền", `ddi rust` gives "đi rút"). Typed with the tone key last, `ruts` always gives `rút`. One Delete switches either way.
- **Cost.** At the start of a sentence nothing decides, so `rust tieenf` gives "rust tiền"; Delete or typing `ruts` gives `rút`. The engine only looks back, never ahead.
- Rejected: making `rust` always English (rule 3a style). `rút` is very common and would then need `ruts` in every context, even after Vietnamese words.
- Correction to D42: it said making `rust` a tie word needed a frequency check; it was already one.

## D46. Brackets in prose, and words that are always English count as context
Decisions on P3-01 (2026-12-10).
- `(` glued the next word like `.` and `/` (rule 0), so "Anh Tâm (trưởng phòng)" came out as "(truwowrng phòng)". Now `(` glues only when it was typed right after a word, which is how code is written (`foo(bar)`, `print(ddi)`). After a space or at the start, the word after `(` gets Telex.
- Tie words never counted as evidence (D9), so in "It has been" only `It` was English and `been` took its default, bên. "it has" is English. A tie word made English by rule 3a (split double, two tone keys) or rule 3c (rare Vietnamese reading or not in the tie table: `has`, `is`, `test`) is decided without looking at context, so it cannot spread a wrong context call; it now counts as English evidence. Words decided by rule 3d, rule 3b and learned words still count for nothing. A word the user toggles counts for nothing (as before, D32).
Cost: two such words in a row before a "both common" tie word now make it English, also inside a Vietnamese sentence ("đi test post car" gives "car"). The 304-sentence corpus has no such case; only the two known limits above changed.
Rejected: a list of English phrases ("it has", "has been"), which would fix one sentence and not the pattern.

## D47. The menu shows the version and opens the user guide
Decision (2026-12-10). Two items join the menu (SPEC 7):
- **Hướng dẫn sử dụng** opens `docs/HUONG-DAN.md` on GitHub in the default browser. The guide explains things users cannot guess (Delete to switch a word, `Larss` for a name); before, nothing in the app led to it. Opening the page sends only the page request; the app itself still sends nothing (SPEC 6 rule 3).
- A greyed-out last line, "happyTelex 0.1.0 (bản 28)": the version and build number from Info.plist (the build number is the commit count, `scripts/build-mac.sh`). A miss report (P3-01) is only useful if we know which build it came from; P4-01 also asks for the version in the menu.
Rejected: a pause or Vietnamese/English switch (D1; Excluded apps covers per-app pausing) and a permission status line (the welcome window already appears when the permission is missing).

## D49. English negative contractions before an apostrophe
User report (2026-12-11): `isn't` gave "ín't", `doesn't` "doén't", `wouldn't` "ưouldn't". The apostrophe ends the word, and `isn`, `doesn`, `wasn`, `didn`, `hasn`, `needn`, `wouldn` are not dictionary words, so rule 2 or 4c kept the Telex output.
Fix: a compiled list of the 22 first parts of English negative contractions (`ain` to `wouldn`; those that are dictionary words such as `can`, `won`, `don` are included so all behave alike). When an apostrophe ends one of them, the raw keys are restored, the word counts as English evidence, and Delete right after switches it as for any decided word. Checked over 60 common contractions: all now come out as typed. The others (`I'm`, `it's`, `you're`, `we'll`) were already right because their first part is an English word or unchanged by Telex.
Not covered: all-caps `DOESN'T` still gives "DOÉN'T", because rule 0 makes no decision on words with two or more capitals (the same cost as `MEETING`).
Rejected: treating the apostrophe as part of the word, which would change every boundary rule (3b's `car's`) for a problem that a short list solves.

## D50. Capitals get the same rules, plus a short acronym list
Decision (2026-12-11). Rule 0 used to skip every word with two or more capitals: the Telex output stayed and nothing was decided (D30). In office chat that broke common words: `MEETING` gave "MÊTING", `DOESN'T` "DOÉN'T", `URL` "ỦL", `OKR` "ỎK", `ASAP` "ẤP", `AWS` "Ắ", `NASA` "NẤ", `USA` "ÚA", `PowerPoint` "PôePỉnt".
- Words in capitals or mixed case now get the same rules as lowercase words. The dictionary, tie table and learned words were already case-insensitive. Vietnamese in capitals is safe: gate 1 now types every syllable in every standard key order in ALL CAPS too (62,683 typings, all pass), and `TÔI CÓ`, `THÔNG BÁO`, `ĐC`, `UBND` are rule cases. This alone fixed all the examples above except `USA`.
- Some acronyms in capitals are also the standard typing of a Vietnamese syllable (`USA` úa, `POS` pó, `OS` ó). A compiled list of 21 such acronyms (`AR`, `AWB`, `DDP`, `EOS`, `EOW`, `ER`, `GAAP`, `IAS`, `IFRS`, `OOS`, `OS`, `POS`, `POSIX`, `POW`, `ROAS`, `ROS`, `SAS`, `SOS`, `SOW`, `SOX`, `USA`) is restored when typed in all capitals, counts as English context, and switches with Delete. Chosen from about 250 common business and tech acronyms run through the engine: only those whose Vietnamese reading is rare in capitals. Acronyms that spell common Vietnamese words in capitals (`COS` CÓ, `LAS` LÁ, `NOS` NÓ, `MAS` MÁ, `CAS` CÁ, `BOS` BÓ, `TOR` TỎ) are left out on purpose: a Vietnamese heading must not break.
Cost: the 15 capital typings of rare syllables that match a listed acronym (`OS` for "Ó", `AR` for "Ả") come out as the acronym; Delete switches them. Gate 1 lists them as known limits. An unlisted acronym that spells a valid syllable stays Vietnamese (`SAR` gives "SẢ"); doubling the last tone key types it (`SARR` gives "SAR").
Supersedes the capitals part of rule 0 in D30 and the `LARSS` note in D35 (`LARSS` now gives "LARS").
Rejected: restoring every all-caps word that is not in the dictionary (breaks all Vietnamese headings), and putting acronyms in the English dictionary (`usa` would then break the lowercase typing of úa).

## D51. An on/off switch in the menu, with no hotkey
Decision (2026-12-11). The only way to stop Happy Telex for a while was Quit, and Excluded apps works per app. A first menu item, **Bật happyTelex**, with a checkmark while on, turns it off and on: while off, every key passes untouched, the icon dims, the tooltip and the menu's first line say "đang tắt".
- **No hotkey.** D1 keeps the app free of any mode to switch while typing; a hotkey would bring that back and is easy to press by accident. The menu is a deliberate choice.
- **Not saved.** Happy Telex is on at every start, so a forgotten switch never looks like a broken app after a restart, and nothing new is written to disk (SPEC 6 rule 3).
- **Same dimmed icon as "paused by another input source"** (issue #36). The menu's first line tells the two apart; when both apply, "off" is shown, because changing the input source would not help.
Turning it off or on forgets the current word, like any other reset (SPEC 6 rule 1).
Rejected: a keyboard shortcut (D1), remembering the state across restarts, and a different icon for "off" (one dimmed state is enough; the menu explains it).

## D52. Browser address bars: clear the autocomplete suggestion before a correction
User report (2026-12-11): in Chrome's address bar, `hoom nay meeting car ngayf` came out as "hoôm nay meeting caả ngày". The engine's output was right ("hôm nay meeting cả ngày"). Chrome fills in the rest of a suggestion after each letter and selects it (`ho` shows `ho` plus a selected `w to add admin to a fb page`); the first Delete of a correction removed that selection instead of the letter, so the corrected letter was typed next to the old one.
- **Fix.** In a browser (a fixed list of bundle ids: Chrome and its channels, Chromium, Edge, Brave, Arc, Vivaldi, Opera, Safari, Firefox), before a correction that deletes, the shell asks Accessibility for the focused field's selection. If a selection reaches the end of the field, one more Delete goes first, to remove the suggestion. Corrections that only type (no Delete) need nothing: typing replaces the selection.
- **Checked on a real Mac** with `scripts/probe-focus.swift`: Chrome reported caret 2, selection 27, field 29 for the example above. Chrome answers only when asked through its own application element, not the system-wide one, so the shell asks the front app's element.
- **Safety.** A selection that does not reach the end of the field (the user's own), no answer, or part of an answer changes nothing. Only browsers are asked, with a 50 ms limit, so other apps do not pay for the call on every correction.
Remaining risk: if Chrome's Accessibility answer lags behind fast typing, the shell could miss a suggestion (the old behaviour) or, much less likely, send the extra Delete when the suggestion has just gone and remove one real letter. The fix was tried in Chrome's address bar (2026-12-11) and typing was right; the other browsers on the list have not been tried.
Rejected: always sending an extra key before corrections in browsers (deletes a letter whenever there is no suggestion); excluding browsers (loses Vietnamese typing in every web page).

## D53. Android: a keyboard app with its own keys, first version kept small
Request (2026-12-11): an .apk of happyTelex for Android.
- **A keyboard app.** Android has no global key tap like macOS: only the active keyboard (an InputMethodService) sees keys and changes text. So the Android shell is a keyboard with its own on-screen keys, and the user turns it on in Android's settings.
- **Same engine.** The Rust crate builds for Android with no change. A small C file calls the existing C interface from Kotlin (JNI). No new Rust dependency and no generated bindings (uniffi), so the C interface stays the one contract for every shell.
- **Same logic as the Mac shell where it applies.** The word mirror and the toggle check (D36, D40) are ported from the Swift shell. Buffer safety uses Android's cursor reports: any move the keyboard did not cause forgets the word (SPEC 6 rule 1).
- **No on/off key.** D1 and D51 keep a mode switch out of typing. On Android the keyboard switcher (globe key, or a long press on space) already gives a way to type without Telex.
- **A way back from other keyboards.** User report (2026-12-11): Samsung Keyboard has no key to switch keyboards, so after switching away there was no way back. A keyboard cannot add keys to another keyboard, so happyTelex adds a Quick Settings tile, "Đổi bàn phím", that opens Android's keyboard list from anywhere (Android shows that list only for the app in front, so the tile opens an invisible screen that asks for it). The settings screen can add the tile in one tap on Android 13 and later. Samsung's own "keyboard button on the navigation bar" setting is documented as the option with no app involved. A notification that stays on screen was rejected: it would need the notification permission and is noise for the many users who never switch.
- **Digits on top.** Request (2026-12-11), like Samsung's and Google's keyboards: a row of digits above the letters on both pages, so both pages have the same height.
- **First version only** (SPEC section 7 lists the scope). Tested by JVM tests of the typing logic, by the engine's rule cases and corpus run through the real engine and a real text field on an emulator, and by a test that taps the on-screen keys. Built as a debug .apk in GitHub Actions; not yet tried on a phone.
Rejected for now: a toggle key on the keyboard (D1, D51), a Play Store release and a release signing key, Kotlin bindings generated with uniffi (a second interface to keep in step).

## D54. Android: look, sound and the symbols page like Google's keyboard
Request (2026-12-11), after trying the first build on a Samsung phone.
- **Colours and sizes like Google's keyboard (Gboard).** Light and dark follow the phone. Letter keys on a background one shade off, Shift, Delete, !#1 and the globe in a second shade, Enter alone in the accent colour (blue). Keys 44 dp tall with 6 dp between keys in a row and 10 dp between rows, corners 8 dp, letters 22 sp. The colours are picked by eye, not taken from Gboard's files.
- **Drawn icons, one colour.** The globe, Delete and Enter are drawn icons in the key colour. The 🌐 emoji was blue on Samsung phones and looked like an advert; the ⏎ character looked different on every phone. Enter shows an icon for the field's action (return, send, search, go/next, done); the screen reader still says the action's name.
- **"!#1" in place of "?123"**, as on Samsung's keyboard, in small type so it no longer outweighs the letters.
- **Key sounds.** Each key plays the phone's own key click (Android's standard, Delete, space and Enter clicks), with a short vibration. There is no setting: the sound follows the phone's volume and stays off when the phone is on silent or vibrate. A sound setting was rejected for now: it would be a second stored setting (CONTRIBUTING.md rule 2) for something the volume keys already control.
- **Back to the letters after a symbol and space.** On the symbols page, a symbol (or digit) then space returns to the letters, as on Gboard and Samsung's keyboard. Space alone on the symbols page does not switch. Number, phone and date fields open on the symbols page and stay there.
- **Smaller launcher icon.** The H takes about 44 of the icon's 108 dp, down from 60, so it sits in white like other app icons.

## D55. Android: quieter key click, and a settings screen that says each thing once
User report (2026-12-11), after trying the D54 build.
- **Key click too loud, keys slow.** The click used Android's default volume, which was loud on a Samsung phone; it now plays at 0.1 of it (about a fifth). Each key also asked Android whether the phone was on silent, a call to another process on every tap; the keyboard now reads it once and listens for changes. The letter is sent before the click is played.
- **Settings screen.** The old screen repeated itself (the title and the intro, a "✓ in use" line above the two setup buttons, "Đổi bàn phím" in a title, a paragraph and a button). Now: a one-line tagline; one setup card showing only the next step (1/2 turn on, 2/2 pick), gone once happyTelex is the keyboard in use; then cards for trying it, coming back from another keyboard, and the learned words (count in the title, the Clear button only when there is something to clear). Android's warning about keyboards is explained only in step 1, where the user sees it. Buttons are rounded and not in capitals.

## D56. An English determiner before a tie word makes it English
User report (2026-12-11): `this car` gave "this cả". "this" is not Vietnamese, "thí" is. The engine had shown `this` in English (its default, D12) but counted it for nothing (D9), and one English word is not enough anyway, so `car` took its default, cả. `the car` and `my car` gave "the cả" and "my cả" the same way.
- **Rule.** When the word before a "both common" tie word is an English determiner shown in English and followed by a space, the tie word is English, before the context table of rule 3d: `this car`, `the car`, `my max`, `with this car`. Vietnamese does not put an English determiner before a word, so this is not the single-English-noun case D9 protects ("meeting cả ngày" is unchanged).
- **The list:** each, every, her, his, its, my, our, that, the, their, these, this, those, your. `a` is left out: in chat it is short for "anh" (`a car ngayf` stays "a cả ngày"). `an` is an everyday Vietnamese word.
- **Only when shown in English.** After a Vietnamese word, `this` is thí, and thí is no determiner: `tooi this car` stays "tôi thí cả". After a comma or other punctuation the rule does not apply (`the, car` gives "the, cả"). Once the user switches the determiner with Delete, it no longer counts. The determiner itself is still no evidence for words further on: `this is car` gives "this is cả" (D9, D46).
- Delete right after switches the word as before, and learning counts it as for any rule 3d word.
Rejected: counting every tie word shown in English as English evidence (D9: one wrong call would spread), and making one English word enough (it would turn "meeting cả ngày" into "meeting car ngày").

## D57. Android: key feedback when the finger lands
User report (2026-12-12): keys still felt slow after D55. Each letter's typing path was already quick (the engine, and an edit sent to the app without waiting), so the delay was in the keys themselves.
- **Feedback on touch, letter on lift.** Android's standard click ran everything when the finger lifted: highlight, vibration, sound and the letter. Now the key lights up, vibrates and clicks the moment the finger lands, and types when it lifts, as on Google's keyboard.
- **A finger that slides a little off the key still types it.** Android's click drops a tap that ends outside the key, which in fast typing feels like a missed key.
- **The click sound on its own thread.** On some phones the sound call waits for Android's sound service; the keyboard no longer waits with it.
- Long press on space and the globe (the keyboard list) and Delete's repeat work as before. Screen readers still use the standard click.

## D58. Android: taps in the gaps count, and switches for sound and vibration
User report (2026-12-12): still slow when typing fast, after D57. Request: an option to turn sound and vibration off.
- **Taps in the gaps were lost.** D54 widened the gaps between keys (6 dp in a row, 10 dp between rows) as empty space between the key views. A tap there reached no key and was dropped, and fast typing lands in the gaps often. Now each key's touch area fills its whole cell and the gap is only drawn inside it, so a tap in a gap types the nearest key, as on Google's keyboard. The half-key space at each end of the a to l row types a or l.
- **Two fingers on one key.** A second finger landing on a key that is still held (a fast double letter with two thumbs) is now a tap of its own; before, it was ignored.
- **Switches.** "Âm thanh khi gõ" and "Rung khi gõ" on the settings screen, both on by default, read on every key so a change shows at once. This adds a stored setting, which rule 2 did not allow (D54 rejected a sound setting for that reason); users asked for it, and the switches say nothing about what is typed. Rule 2 now lists them.
- Tested on an emulator by rolling taps (each key down before the previous one is up, 15 ms steps) and taps in a gap and beside a. How it feels on a real phone can only be checked by hand.

## D59. Android: the bar under the keys matches the keyboard
User report (2026-12-12): the hide-keyboard and switch-keyboard buttons under the keys were hard to see. They are Android's own navigation bar buttons; Android drew them light grey on a light strip because the keyboard did not say its background was light. Now the strip has the keyboard's colour and the buttons are dark on the light keyboard and light on the dark one. Checked only on an emulator; the look on Samsung phones needs a manual check.

## D60. Android: phones get a release build
Decision (2026-12-12). The APK built for phones was a debug build: Android runs debug apps more slowly on purpose, it carried the whole Kotlin library, and it held an engine copy for the x86_64 emulator that no phone uses. CI now builds the phone APK as a release build: not debuggable, trimmed by R8 (unused code and resources removed), ARM processors only (arm64-v8a, armeabi-v7a). It is still signed with the build machine's throwaway debug key, so installing works as before; a real release key and the Play Store stay the owner's decision (D53).
- The device tests on the emulator run against `emulatorTest`, a build trimmed with the same rules plus the Kotlin library the tests call into (the shipped app does not need it all) and the emulator's x86_64 engine. The tests cannot follow R8's renaming, so that build keeps the app's own classes as they are; it still checks the trimmed resources, the non-debuggable build and that the engine library loads. Renaming of the class the C layer calls is prevented in both builds by the same keep rule. CI checks that the phone APK is not debuggable and holds no x86_64 library.
- The C layer finds the engine's Kotlin functions by name; a keep rule (`android/app/proguard-rules.pro`) stops R8 renaming them.
- Tests were never in the phone APK: they build into a separate test APK.

## D61. Android: a number pad for number, phone and date fields
Request (2026-12-12): when the field takes only numbers, show only number keys. Apps declare the kind of each field; until now such fields opened the full keyboard on its symbols page.
- **Number fields** get 1 to 9 in a 3 by 3 grid with 0 below, as on a phone dial and on Google's keyboard, plus `-` `,` `.`, Delete and Enter. **Phone fields** get `+` `*` `#` in place of the three signs; **date and time fields** get `/` `:` `-`.
- **ABC** on the pad opens the full keyboard, for an app that marks a field as numbers when it takes more; **123** on the letters page goes back to the pad. The pad's four rows are as tall as the full keyboard's five, so the keyboard does not change height.
- Nothing else changes in those fields: they already got no Telex (SPEC 6 rule 3). The rule "a symbol then space returns to the letters" (D54) now applies on the symbols page in every field, since number fields no longer use that page.
- Tested on the emulator by turning the try-it field into a number field and a phone field, as an app would.

## D62. `rasp` and `raps` are "both common" words with a Vietnamese default
Request (2026-12-12): `tooi muoons rasp` should give "tôi muốn ráp". Both typings of `ráp`, `rasp` and `raps`, were "Vietnamese rare" because wordfreq puts `ráp` (to assemble) at Zipf 4.14, under the 4.5 line (D28), so `ráp` could not be typed without Delete, even after Vietnamese words. The English words are rarer (`rasp` 2.40, `raps` 3.10). Same fix as `seeps` (D41): the rows in `data/tie_table.csv` and `FORCE_BOTH_VIETNAMESE` in `tools/ties/build_ties.py`. Table: 222 entries, 73 both common, 149 rare.
- **What the user sees.** Alone, after a Vietnamese word or after one English word: `ráp`. After two English words in a row, or right after a determiner such as `the` (D56): `rasp` or `raps` as typed. One Delete switches either way.
- **Cost.** The English words "rasp" and "raps" at the start of a sentence or after one English word ("he raps") give `ráp`; Delete fixes it. This is accepted for `raps`, the commoner English word of the two.

## D63. Android: phone builds are signed with the project's release key
Decision (2026-12-12): a real key instead of the build machine's debug key (D60), without a Play Store release for now. The debug key could differ between builds, so a new APK might not install over the old one.
- **Where the key is.** It was made with `keytool` (alias `happytelex`) and the file and its password are kept offline. GitHub Actions gets both from the secrets `ANDROID_KEYSTORE_BASE64` and `ANDROID_KEYSTORE_PASSWORD`, only in the steps that need them, and deletes the file after the build. Nothing of it is in the repository, which is public.
- **Without the key.** A pull request from a fork gets no secrets and a computer without the two variables has no key: the release build is then signed with a debug key, with a warning in CI. A build of `main` without the key fails. CI also fails if the key was available and the APK still has a debug signature.
- **What the user sees.** The build with the new key cannot install over an older one: that one must be removed once, which loses its learned words. After that, newer builds install over older ones and keep the list. Android refuses a build with a lower build number (the commit count), so an APK from a branch can be "newer" than one built from `main` after a squash merge.
- **Cost.** If the key is lost, installed apps can no longer be updated; if it leaks, someone else can sign an update. Play Protect may still warn, because the app does not come from the Play Store.

## D64. The public Mac release is free: one self-created certificate, no notarization
Decision (2026-12-12, issue #15): "Làm bản miễn phí", no paid Apple Developer account (99 USD a year) for now. Supersedes the public-release part of D19.
- **What the user sees.** A stable download link (`releases/latest/download/happyTelex.dmg`). macOS blocks the first opening of each download, because Apple has not checked the app; the user allows it in System Settings with "Open Anyway". The Accessibility permission is granted once and stays after updates.
- **Why a certificate at all.** Without one (ad hoc), macOS ties the permission to the exact build and every update loses it. With one, it ties the permission to the bundle id plus the certificate.
- **The certificate need not be trusted on the user's Mac.** Tested on GitHub's macOS 15.8 and 26.7 machines with a small test app and a throwaway certificate that the machine did not trust: macOS recorded `identifier … and certificate leaf = …`, the app got the permission and could watch keys, and a second, different build signed with the same certificate kept both. The ad hoc control lost them at the update. The real app, installed from the .dmg on macOS 15, gave the same result: an update from 0.1.0 to a test 0.1.1 went on watching keys, an ad hoc update did not. An old ad hoc entry also blocks a signed build until it is removed. Limits of the test: the switch was turned on in macOS's permission database, not by hand, and System Integrity Protection is off on those machines. Issue #37 had blamed missing trust for a refused permission (-67050) on one Mac; a leftover entry from an older build gives the same symptom and is the likelier cause. `make-dev-cert.sh` still adds the trust; that does no harm.
- **One certificate for good.** `scripts/make-release-cert.sh` creates "happyTelex Release" (20 years), writes a password-locked backup and sets the GitHub secrets. It refuses to replace an existing one: a new certificate makes every user grant the permission again. Whoever has the key can sign an app that macOS treats as happyTelex, so it is separate from the "happyTelex" development certificate, and only `release-mac.yml` uses it, never for pull requests.
- **Publishing is done by hand.** A tag `v<version>` on `main` builds the .dmg and a draft release; a maintainer publishes it.
- **"Latest" belongs to the Mac.** The stable link follows the release GitHub marks as latest. If Android files are ever published as releases in this repository, mark those "not latest".
Cost: people who do not trust the warning will not install. If the project later gets a Developer ID, the certificate changes, so users grant the permission once more.
Rejected: ad hoc releases (permission lost at every update); signing with a personal development certificate (its key would leave the Mac where it is trusted).

## D65. The .dmg window shows how to install; logo kit v1.4
Decision (2026-12-12): the first draft opened as a plain white Finder window with Applications on the left, and people double-clicked the app inside it instead of dragging it.
- **The window.** happyTelex on the left, an arrow, Applications on the right, "Kéo happyTelex vào Applications", and below it how to get past macOS's block ("Open Anyway"). One mid-tone blue behind everything, because Finder may write the icon names in black or white.
- **The layout is committed, not made by the release build.** Finder saves it in a `.DS_Store`; `tools/dmg/build_layout.sh` makes that file once on a Mac and blanks the disk ids in it, and `scripts/make-dmg.sh` copies it. Driving Finder on GitHub's machines would be one more thing that can fail in a release.
- **The disk is called "happyTelex Installer".** Finder finds the picture by the disk name, so the two scripts must use the same one.
- **Icon.** `Mark_WhiteSky_OnSky` from the logo kit v1.4 is used: a thin white H on blue, replacing the blue H on white. The menu bar icon uses the kit's favicon shape, whose thicker strokes stay sharp at 18 px. The Android icon keeps its own drawing (2026-12-11).
Rejected: `create-dmg` or `dmgbuild` (a new dependency in the job that holds the signing key).

## D66. White .dmg window, smaller icons, blue H on white as the app icon
Decision (2026-12-12), after installing the 0.1.0 draft: the icons in the blue window were too big. Supersedes the colours and the app icon of D65; how the layout is made does not change.
- **The window.** White, icons 80 wide instead of 112, a thin blue arrow, and the steps to get past macOS's block as a numbered list.
- **App icon.** `Mark_SkyNavy` from logo kit v1.4, the blue H, on a white rounded tile with a thin grey edge. The tile follows Apple's grid (824 of 1024 with an empty margin); the old icon filled the whole square and looked bigger than its neighbours in the Dock. The menu bar and Android icons do not change.
- **Dark mode.** D65 used a mid-tone blue in case Finder wrote the icon names in white. Checked on macOS 15.5: with this picture Finder writes them in black in dark mode too, so they are readable on white.

## D67. Windows: first version
Decision (2026-12-12, issue #17): approved the design note `docs/WINDOWS.md` with the recommended choices, built in one pull request instead of the follow-up issues the note had proposed.
- **What it is.** The same engine and the same menu in the tray. Windows 10 version 1809 or later and Windows 11, 64-bit Intel/AMD. Written in Rust, so the part that sees every key is memory-safe (D17) and no runtime has to be installed.
- **Password fields.** SPEC 6 rule 3 says no processing there. Windows has no system-wide sign of a password field, so the shell asks the app. For an app that does not answer: go on with Telex. Cost: a password typed in such an app can be changed (`passwoord`) and the login fails. Nothing is stored or sent. Rejected: passive whenever the app is silent, because Vietnamese typing would stop in those apps with no visible reason.
- **Not signed, free.** Windows shows "Windows protected your PC" on the first start, and antivirus programs are more likely to raise a false alarm. Free signing through SignPath needs a release that people already use, so it can only come later (docs/WINDOWS.md, section 8).
- **Download.** An installer for the current user, with "start at sign-in" ticked, and a zip with the program alone. Built by GitHub Actions from the public source. A maintainer publishes a release, and it must not be marked "latest" (D64).
- **Other Vietnamese typing programs.** happyTelex pauses while UniKey, EVKey or OpenKey runs: two of them at once garble every word, and whether the other one is switched off cannot be seen from outside.
- **Built-in excluded apps.** Terminals, password managers, remote desktops and virtual machines (the other computer may have its own Vietnamese typing).

## D68. Windows: excluded apps are saved as program file names
Decision (2026-12-12), extends D37. Windows has no bundle ids. The file `%LOCALAPPDATA%\Happy Telex\excluded-apps.json` keeps names such as `Zalo.exe`: at most 64 characters, letters, digits, space and `.-_()+`, ending in `.exe`, so it cannot hold free text. Same shape as on the Mac (added and removed). Not the full path: many apps move to a new folder at each update.
Cost: programs that share a file name (`javaw.exe`) are excluded together. Every program in a classic console window counts as `conhost.exe`, because Windows names the program inside the console, not the terminal.

## D69. Windows: how the shell differs from the design note
Choices made while building (2026-12-12), no typing rule changes.
- **UI Automation runs on its own thread.** The note had the hook thread ask. Windows does not allow such calls from inside a keyboard hook, and an app that hangs would hold the user's key. The hook thread waits at most 100 ms (50 ms for an address bar) and goes on without an answer.
- **The engine is called through its Rust interface**, not the C one: same engine, no unsafe code in between. An engine bug is caught the same way: the key passes and the word is forgotten (D33).
- **A word that began while passive is left alone.** Right after focus moves, the shell does not know yet whether the field hides a password. Letters typed before the answer pass, and the rest of that word is not touched, so a half-seen word is never rewritten (SPEC 6 rule 1).
- **Focus that comes straight back.** While the first word is typed in Edge's address bar, Edge reports focus on its list of suggestions and 30 ms later on the address bar again (measured in CI). Forgetting the word there lost that word. So in programs with such an address bar (the D52 list) a return within 150 ms keeps it. Letters typed in between pass and still count; none of them is corrected, because a correction could delete text in another field, and a word that needed one stays as typed. In all other programs every focus change forgets the word: a field that focus returns to may hold other text by then (a first version kept the word everywhere, and CI caught it). Clicks, arrows, shortcuts and app switches reset at once.
- **Dead keys.** On US-International, `'` then `e` gives é in the app, which the shell cannot follow; that word is left alone.
- **No first-run flag on disk.** The installer starts the program with an option that shows where the icon is, and so does opening the program a second time. Nothing new is saved (SPEC 6 rule 3).
- **Real keys in CI.** A test program types into a text box and Edge on GitHub's Windows machine. The app ignores keys from other programs, so a separate build with the `test-input` feature accepts them; the build users get does not contain it.

## D70. Windows: a no-break space counts as a space in the toggle check
User report 2026-12-12 from the first try on a real Windows computer: typing works, but Space then Backspace does not switch the word. Reproduced in CI in an editable area of a web page in Edge (the kind chat and mail pages use).
- **Cause.** Such an area keeps a space at the end of the line as a no-break space (U+00A0). The check of D40 compared it with the plain space the shell typed, found "other text", and made Backspace an ordinary delete. Plain text fields, the only ones CI tried before, keep the plain space.
- **Rule.** In the check after any boundary other than Enter or Tab, a no-break space and a space are the same. It looks the same and one Backspace deletes it. Any other difference still means no toggle. The check after Enter and Tab (D36) is unchanged.
- **Windows only.** The Mac check has the same comparison and may have the same fault; not tried.
- **Tests.** The CI test now types in an editable web area and in a rich text box, and types from a thread of its own: before, its own text boxes could not answer the check in time, so the check was not really tried there.

## D71. Windows: Telex works in password fields, and nothing is learned there
Decision 2026-12-12 on PR 63: "vẫn cho gõ Telex vào ô password cho cả mac và windows". Replaces "no processing in password fields" of SPEC 6 rule 3, and the password part of D67, for the Windows app.
- **Rule.** A password field is typed in like any other field. happyTelex no longer asks about the field when focus moves, and no longer holds Telex back for up to 300 ms while it waits. Focus changes still forget the word (rule 1). Of D69, the wait for the password answer is gone; focus that comes straight back is handled as before.
- **Cost.** A password that contains Telex sequences can come out changed (`meoo` becomes `meô`, `Minhs` becomes `Mính`). The user sees only dots, and the login fails. An English word, or a word with a digit in it, mostly comes out as typed, but not always. Ways round it: switch off **Bật happyTelex** while typing the password, or add the app to the excluded apps. Password managers stay on the built-in excluded list.
- **Nothing from a password is saved.** The only way typed text reaches the disk is a word learned from two toggles. So a toggle teaches only when the app says that the field is not a password field, and shows the very word before the cursor (password fields show dots). Asked at the toggle itself, in the question of rule 7. No answer: the toggle may work, nothing is learned. Cost: in apps that do not answer, happyTelex learns no words.
- **Engine.** One switch, `set_learning`, on by default; off, a toggle changes the text but counts for nothing. No rule of section 4 changes, and the Mac and Android apps do not use it.
- **The Mac cannot follow.** While a password field has Secure Input on, macOS does not deliver key presses to event taps, so the Mac app never sees those keys. Its code does not change. Android was not part of the decision and still does nothing in password fields.

## D72. Mac and Android: a no-break space counts as a space in the toggle check
Request 2026-12-12, after D70 fixed the fault on Windows: check the Mac and Android apps too. Extends D70's rule to them; the check after Enter and Tab (D36) is unchanged.
- **Mac: the fault is real in Safari's engine.** Measured on GitHub's macOS 15 with a small test page: after `last ` in an editable area, Accessibility gives the last character as U+00A0. The check of D40 found "other text", so Delete only removed the space. Version 0.1.0 has this fault. Plain text fields do not.
- **Android: not found.** In an editable area of a web page (Android's built-in web view, which uses Chrome's engine, Android 14 emulator) the toggle worked before any change, and that is now a device test. The Android check gets the same rule anyway, so that all three apps follow one rule; other browsers, such as Firefox, were not tried.

## D73. `sex` is sẽ even after two English words
Request 2026-12-13: typing `sex` should prefer "sẽ". It was already "both common" with a Vietnamese default, so it failed in one place: after two English words in a row (D9), as in "team marketing sex gửi" or "Product Manager sex duyệt". `sẽ` (Zipf 6.60) is among the most common Vietnamese words and comes right after the subject, which in office chat is often two English words.
- **Rule.** Two English words in a row no longer make `sex` English; it takes its default. A short list in `core/src/tie.rs` (`VIETNAMESE_FIRST`), with this one word. Right after an English determiner (D56) it is still English: `the sex`.
- **Learning.** If the user switches it to English twice, the learned default is English and the normal context table applies again.
- **Cost.** English sentences: `i have sex` now gives "i have sẽ". One Delete fixes it.
Rejected: removing `sex` from the English dictionary. Delete could then never switch it, and `the sex` would break.

## D74. Android: smart touch near the edge of a key (trial)
User report (2026-12-13): often hits the key next to the one they mean. Correcting the finished word was measured first and dropped: fixing only swapped keys helped little, and fixing neighbouring, extra and missing keys also changed correctly typed chat slang (17%), brands (6%) and names (9%).
- **The keyboard knows where the finger landed; a word correction does not.** A tap within 4 dp of another letter's area types that letter when, and only when, the key under the finger leads to no Vietnamese syllable and no dictionary word and the neighbour still does. The letter is right from the start; nothing on screen changes later.
- **Chosen when the finger lifts**, from where it landed: in fast typing the next finger lands before the last letter is typed (D57, D58). The key that lights up is the one under the finger, even when its neighbour is typed.
- **Left alone:** first letters, capitals, `đc` and `đk`, rule 0 words, password, number, phone and date fields. After Delete, every tap types exactly the key it hits until the word ends: that is the way to type a word the engine does not know. After the cursor moves, the first word is left alone unless it starts the field, because it may go on a word already there and asking the app for the text would delay the key (D55).
- **The engine decides, the keyboard only measures.** `Engine::choose_key` (C: `ht_choose_key`) changes nothing and does not allocate. Nothing about taps is stored.
- **Simulated, not yet tried by hand.** With random taps around each key's centre, wrong words in the corpus sentences fell from 6.5% to 4.7% (few stray taps), 22.2% to 17.8% (some) and 43.0% to 37.2% (many), and almost no word tapped correctly was broken. Chat slang gains nothing overall: some words are saved, but 1 to 2% of slang words that were right become wrong. Real fingers may differ, so this is a trial: the owner types with it for some days and then keeps it or removes it.
- **Rejected:** weighing every tap by how likely the next letter is. It saved about twice as many words but broke about 1% of ordinary words tapped correctly. A wider edge (6 to 10 dp) broke more slang and names than it was worth.

## D75. Android: a search box marked as a "visible password" gets Telex
User report (2026-12-13): no Telex in Shopee's search box; the space bar said "Không gõ Telex ở ô này".
- **Likely cause.** Apps mark ordinary fields as `TYPE_TEXT_VARIATION_VISIBLE_PASSWORD` to turn off a keyboard's suggestions, and the keyboard took that for a password (SPEC 6 rule 3). The type Shopee really sends was not read; its Enter key shows Search and its text is not hidden.
- **Rule.** A visible-password field whose Enter key is Search gets Telex, and learns as any other field. Every other visible-password field (a password shown with the eye button) and every hidden password field stays without Telex.
- **Rejected:** Telex in all visible-password fields, which would change passwords while they are shown. A list of app names: it would need upkeep for every such app.
- **Cost.** An app that marks a chat or note field this way, with another Enter key, still gets no Telex.

## D76. Android: a field that does not say it is text counts as text
User report (2026-12-13): after D75, still no Telex in Shopee's search box.
- **Cause.** React Native, when an app asks for its `visible-password` keyboard, sends the variation without the text class (read in its source, 0.76: `setKeyboardType`). The keyboard took every class but text for a number-like field, so D75's rule was never reached. That Shopee sends exactly this is inferred: the letters page and the Search key it shows leave little else.
- **Rule.** A field with no class follows the rules of a text field: passwords get no Telex, a visible password gets it only when Enter is Search (D75), anything else gets it. React Native's `url` keyboard leaves the class out too, so those fields now get Telex, as web address fields in other apps already do.

## D77. Android: the key vibration asks the vibrator directly
User report (2026-12-13): no vibration although "Rung khi gõ" is on.
- **Cause.** The keyboard used Android's touch feedback call, which does nothing when the phone's own "vibrate on touch" setting is off. Seen on an emulator: with that setting off, Android recorded each key's vibration as ignored for settings.
- **Rule.** The keyboard's switch alone decides, on Android 13 and later. A phone with all vibration turned off still does not vibrate. The vibration is declared as imitating a physical key: with no purpose given, Android files one this short under "touch" and the same setting blocks it (seen on the emulator). Before Android 13 an app cannot declare that purpose, so the phone's setting may still win there.
- **Permission.** This needs Android's `VIBRATE` permission, the app's first. Android grants it without asking, and it gives no access to text or the network.
- **Cost.** The switch is on by default, so someone who turned off the phone's touch vibration now feels the keys until they turn the switch off.

## D78. Mid-word, the start of an English word beats rule 4c
User report 2026-12-16: while typing an English word the screen shows impossible Vietnamese until the boundary: `coord` (coordinator) shows "cổd", `wh` shows "ưh", `with` "ưit", `good` "gôd", `need` "nêd". Typing while looking at the screen is unpleasant. The boundary already gave the right word; the screen before it did not.
- **Cause.** Early restore (D3, D30) skipped any output that rule 4c protects: a letter only Vietnamese has (đ ă â ê ô ơ ư) and at most one vowel group. That kept `đc` and Vietnamese typos, but also every English word whose Telex output has one of those letters.
- **Rule.** Mid-word, when the output can no longer become a syllable and rule 4c would keep it, the raw keys are restored at once if they are the start of an English dictionary word. `ddc`, `ddwng`, `nguwoi` are not, and keep their output. Not on the key that just made a split double (`oeso` shows "ốe"), because the next key may be the same one to escape it (`oesoo` gives oéo, `boeoo` boeo; D44). Delete right after brings the Telex output back, as for any early restore (`coord`, Delete, gives "cổ").
- **Measured** with `core/examples/midword_check.rs` (every dictionary word typed key by key, no boundary): words that show a screen that is neither the keys typed nor the start of a syllable fell from 4,896 to 1,635. No word got worse. Of the rest, 1,469 show no Vietnamese-only letter, so this rule does not reach them, for example `less` shows "les" (a doubled key cancelled a mark, D30) and `text` shows "tẽt" (a tone on a stop final). 166 still show one, almost all because a second tone key cancelled the first, which keeps a word out of early restore (D30): `express` shows "êps", `senses` "sêns".
- **Boundary output unchanged.** The five gates pass with no new known limits. The only final output that changed in the tests is `Weiss`: "Weiss" now, "Ưeis" before.
- **Cost.** A Vietnamese typo whose keys happen to start an English word is now shown as its keys, not as garbled Vietnamese: `cowbj` gives "cowbj" (before "cợb"), `seekn` "seekn" (before "sêkn"). Checked on 1.58 million simulated typos of every Vietnamese syllable typing (one key dropped, swapped, added or replaced by a neighbour): 4,470 (0.3%) changed, and in none of them was the old output a real Vietnamese syllable except four `oeo` typings such as `booeo`. Delete inside the word gives the Telex output back.

## D79. Mid-word, a huyền, hỏi or ngã tone on a stop final is restored for English words
User report 2026-12-14, fix approved 2026-12-16: `text` must always stay "text"; Vietnamese has no "tẽt". With a boundary the word was already right; before it the screen showed "tẽt" (and `left` "lèt", `next` "nẽt", `part` "pảt", `soft` "sòt", `march` "mảch", `gift` "gìt", 62 dictionary words in all).
- **Cause.** "Can still become a syllable" ignores tones (D3, D4), because a later tone key can change the tone. So "tẽt" passed as "could become tét" and was never restored early.
- **Rule.** Mid-word, output that ends in a stop final (`c ch p t` after a vowel) with huyền, hỏi or ngã counts as unable to grow, but only when the keys so far are the start of an English dictionary word. Then the raw keys come back at once, as for any early restore (rule 4c as changed by D78 still applies). Delete right after gives the Telex output back (`text`, Delete, gives "tẽ").
- **Why only for English starts.** A Vietnamese typist who puts the wrong tone before the final and fixes it with the next tone key keeps that way of typing when the keys are not English: `tefts` still gives tét, `vieefjt` việt.
- **Measured.** No dictionary word now shows such a screen before the boundary (`core/examples/midword_check.rs`, which now counts it). The five gates pass unchanged.
- **Cost.** A tone fixed this way on keys that do start an English word is now restored: of 1.58 million simulated Vietnamese typos (see D78), 152 more changed, such as `artj` (meant ạt) giving "artj" and `catfs` (meant cát) giving "catfs". Delete inside the word brings Telex back.

## D80. The screen shows the keys as typed until the word ends
Decision 2026-12-27, a change of product direction: while typing, `chuyeern ddoori` shows exactly that; only when the word is finished (Space) is it corrected to Vietnamese or English. *Note (D83): withdrawn. The screen shows Vietnamese while typing again, on every platform; this version is kept on the branch `research/correct-on-space`.*
- **Rule.** No key inside a word changes the screen. The boundary decides the word with the same rules as before and makes one correction. This replaces the display part of D3 (Telex output while typing, early restore on screen), D78 and D79: impossible screens such as "cổd", "tẽt" or "ưh" can no longer appear.
- **Every boundary, not only Space.** Enter, Tab and punctuation correct the word too, as they always did. With Space alone, "đổi." and a message sent with Enter would keep raw keys.
- **Final text unchanged.** The point at which keys can no longer be Vietnamese is still computed as in D3, D78 and D79, because it decides the final text of some typos. Checked against the engine before this change on 937,782 lines (every dictionary word in three cases, every syllable, typos of both, mixed sentences, random keys): identical. The five gates pass.
- **Delete inside a word** now removes the last key typed, not the last letter shown (this replaces the "Delete inside a word" part of D30). The word is judged as if the deleted key was never typed. So `lats`, Delete, Delete, `am` gives "lâm" (keys `laam`; before, "lam"), and `tets1`, Delete gives "tét" (before, "tets").
- **Gain.** No correction can go wrong in the middle of a word: in address bars, Spotlight and Electron apps, English words are now never touched. `whatsapp` in Spotlight gave "ưwhatsapp" because a suggestion ate a Delete mid-word (D52); nothing is sent there any more.
- **Cost 1: a word with no boundary stays raw.** D3 had chosen the opposite for this reason: a chat message sent by mouse click, by the Send button on a phone, or by Cmd+Enter has no boundary after its last word. That word is now sent as "ddoori". Before, a Vietnamese last word was already right on screen.
- **Cost 2: search as you type.** Boxes that search on every letter (contacts, Spotlight, Google suggestions) see `nguyeenx` until the space.
- **Cost 3: more work at the boundary.** Every Vietnamese word with a mark is now corrected at the boundary, right before Enter included; before, most needed nothing there. Spotlight is still not covered by the D52 check, so a Vietnamese word there can now go wrong at the space.
- **Learned words menu.** The Mac and Windows menus showed the Vietnamese form (`last → lát`) by typing the word into a spare engine without a boundary. Windows now asks the Telex transformer; the Mac teaches the word to the spare engine and types it with a space.
- `core/examples/midword_check.rs` (D78, D79) is removed: it measured wrong screens before the boundary, and there are none.

## D81. Mac: Cmd+Enter corrects the last word before it sends
Decision 2026-12-27, to take back part of cost 1 of D80. On the Mac, Cmd+Enter (Return or keypad Enter, with or without Shift) is a boundary like Enter: the last word is corrected, then the key reaches the app. As after Shift+Tab (D36), the word is then forgotten and Delete never toggles, because the message may be gone.
- **Only Cmd.** Ctrl+Enter, Option+Enter and every other shortcut still forget the word and change nothing. Windows (Ctrl+Enter) is not changed.
- **Not checked on a real Mac.** The Delete presses go out while the user holds Cmd. They carry no modifier, as the shell's keys always have, so an app should see plain Deletes; one that reads the keyboard state itself could see Cmd+Delete and delete the line (COMPATIBILITY.md).
- Still raw: a message sent with a mouse click or by touching a Send button.

## D82. Phones show Vietnamese while typing, and English as early as possible
User report 2026-12-27 after trying 0.1.2: on a computer D80 is good, because typing is fast and the word is corrected almost at once. On a phone typing is slow, and reading raw keys to check them is tiring. Also: `w` could only be typed as `ww`, and Backspace did not switch the "ư" it gave.
- **Phone.** Android goes back to showing the Telex output inside a word (D3, D78, D79), and leaves it for the raw keys sooner than before. The conditions are in SPEC section 4. The engine has a switch, `set_live`; Mac and Windows leave it off (D80).
- **Only the screen.** The boundary's text is the same in both modes (`core/tests/live.rs` compares them). Delete inside a word is the exception on purpose: on a phone it removes the letter the user sees, as before D80 (D30).
- **Syllables in use.** D3 asked "can this be spelled?", which let `corp` show "cỏp" and `test` "tét". The phone now asks "does anyone write this?": `core/src/used_data.rs`, 4,643 syllables, made by `tools/syllables/build_used.py` from our syllable list and wordfreq (CC BY-SA 4.0, handled like the tie table, D28). A missing syllable costs little: only words whose keys also start an English word are affected, and the space still gives the right text.
- **Measured** on the 30,000 most common English words weighted by frequency, one key at a time: letters shown wrong fell from 10.5% (0.1.1) to 5.1%, and words still wrong before the space from 14.1% to 8.8%. All syllables in use, typed with the tone last or right after the vowel: none falls back to raw keys halfway and returns.
- **What stays.** `is`, `this`, `how`, `see`, `meet` look Vietnamese until the space, because "í", "thí", "hơ", "sê", "mêt" can still become ích, thích, hơn, sên, mệt. `coordinate` turns English at the `d`, not earlier: `coor` is "cổ".
- **`w` alone is the letter w**, on every platform (changes D23). Delete right after gives "ư". `wf`, `nhw`, `uw` still give ừ, như, ư.
- **Words typed with a first `w` toggle** (`wf`, "ừ", Delete gives "wf"). Other plain Vietnamese words still do not (D32): Delete after "được " removes the space. Switching there would turn every "delete the space to add a comma" into a surprise.

## D83. One behaviour on every platform; English words show at once
Decision 2026-12-27, after 0.1.3: "`is` is `is`; in Vietnamese only `ý` is common", and the display of D82 for the Mac too.
- **D80 is withdrawn.** Mac, Android and Windows all show Vietnamese while typing (D82). "Correct on space", the D80 behaviour for computers, is kept on the branch `research/correct-on-space` (version 0.1.3) for later study. The engine keeps the switch `set_live` for the test that the final text does not depend on the screen; no app uses it. Windows follows because it shares the engine, and because D80 was never released there.
- **English words show at their last key** when a space would make them English anyway: `is`, `this`, `as`, `has`, `his`, `of`, `see`, `life`. D82 waited because "í" can still become ích. Now `isch` goes "i", "is", "íc", "ích": the mark appears one key later.
- **Except where Vietnamese is common.** `too` is on the way to tôi, `how` to hơn, `now` to nơi. 116 such words wait for the space. `tools/syllables/build_used.py` picks them: an English word is shown at once only if it is at least 4 times as frequent (wordfreq) as all Vietnamese words typed through it, with the tone last or right after the vowel.
- **Context still counts.** After Vietnamese, a word that is common in both languages shows its Vietnamese reading (`ddi last`, "đi lát").
- **Measured** as in D82: words still wrong before the space fell from 14.1% (0.1.1) and 8.8% (0.1.3 on a phone) to 1.4%; letters shown wrong from 10.5% and 5.1% to 3.0%. What is left is mostly `how`, `now`, `too`, and words whose default is Vietnamese (`been`, `its`, `car`).
- **Mac.** Corrections inside a word are back, so a field with inline suggestions outside the D52 list (Spotlight) can again show a stray letter in a Vietnamese word. Words that start with `w`, such as the reported `whatsapp`, are no longer touched.
- Cmd+Enter (D81) stays: it still turns "hơ" into "how" before sending.

## D84. A space fixes one wrong key (trial)
Request 2026-12-27: `reqyest` should become "request", in English and Vietnamese. D74 had dropped correcting finished words, because it changed correct slang (17%), brands (6%) and names (9%). That attempt also fixed extra, missing and swapped keys and had no list of words to leave alone.
- **Rule.** SPEC section 4, rule 5: only at a space, five keys or more, exactly one key replaced by its neighbour, one clear candidate.
- **Words to leave alone.** `tools/typos/build_typos.py` runs the engine on the 250,000 words of five letters or more that wordfreq knows in English or Vietnamese, and lists the 10,121 it would change. Vietnamese syllables typed without marks are left out of the list (the app encourages typing marks), so `khach` gives "khạc".
- **Measured** with the engine: of simulated slips in words of five keys or more, 91.2% of English and 78.0% of Vietnamese ones are fixed, and 0.03% and 0.17% become another word. Correct words changed: under 0.01 in 1,000 in web text (partly because the list was made from the same source); of American names from another source, 0.1% of people or fewer. No Vietnamese syllable and no line of our test sentences changes. All slips were assumed equally likely; real fingers may differ.
- **Candidates in both languages: left alone** (since 0.1.6). `frong` is one key from both "front" and "trong"; 0.1.5 chose the more frequent "trong". This halves the wrong fixes in English and costs about 1 point of the Vietnamese fixes.
- **Any valid syllable is left alone**, also one nobody uses, so a rare word typed right is never changed.
- **Rejected:** never changing the first letter. It lost 13 to 14 points of the fixes and stopped only a third of the wrong ones.
- **Short words** are left alone: `sdt`, `cty`, `ck` are abbreviations, and new ones appear all the time.
- **Not kept.** Taking a fix back teaches nothing: remembering it would mean storing any typed word, which rule 2 of CONTRIBUTING.md forbids. The same word is fixed again next time.
- **Data.** Frequencies and the list are from wordfreq (CC BY-SA 4.0, as in D28), 140 KB. About 15 microseconds per unknown word at the space.
- **Windows** leaves it off: its password fields get Telex too, and a password must never be "fixed".

## D85. `been` after have, has, had, never and contractions is English
Request 2026-12-27: `been` and "bên" are both common, so the words before should decide. They did, but only after two certain English words: `never been`, `has been` and `i've been` at the start of a sentence, or after Vietnamese, gave "bên".
- **Rule.** The words `have`, `has`, `had`, `having`, `never`, and what follows an apostrophe that ends a word (`ve`, `s`, `d`, `ll`, `re`, `m`, `t`), work like the determiners of D56: the "both common" word right after them, past a space, is English.
- **Why not one English word of any kind:** "team bên em" and "meeting bên đó" are everyday office Vietnamese (D9). The listed words are grammar, not nouns people borrow. This is not the phrase list D46 rejected: it holds for every tie word (`have car`, `team's car`).
- **D73 changes in one place:** `i have sex` is now English without a Delete. "team marketing sẽ gửi" is unchanged.
- **Left out:** `always`, `already`, `not`, `you`, which do appear inside Vietnamese chat ("you bên đó sao rồi"). With another English word before them, the two-word rule already applies ("I have always been").
- **Not solved:** `Been there` at the start of a sentence gives "Bên there": nothing comes before it. Delete switches it.
- While typing, `been` still shows "bên" until the space, as it is one of the words that wait (D83).

## D86. Android settings screen: forget one word; the Quick Settings tile is gone
Request 2026-12-27.
- **Tagline:** "Gõ tiếng Anh tự nhiên với Telex, không cần chuyển chế độ gõ."
- **"Quay lại từ bàn phím khác" removed**, with its Quick Settings tile (D53) and the invisible screen behind it. A tile someone already added disappears with the update. From a keyboard with no switch key (Samsung Keyboard), the way back is to open the happyTelex app and press "Chọn happyTelex", which it shows whenever another keyboard is in use. The phone's own keyboard button on the navigation bar works too; both are in `docs/ANDROID.md`.
- **Learned words open and close.** Closed at first: the count and how learning works. Open: each word with its preferred form, as in the Mac menu (`last → lát`), a button that forgets that word at once, and "Xóa tất cả". No question before forgetting one word: switching it twice teaches it again. "Xóa tất cả" still asks. The list follows words learned in the try-it field while the screen is open.

## D87. While typing: compare how often the keys start English and Vietnamese words
Request 2026-12-27: find the English words that still show Vietnamese marks while they are typed, and show them as typed. Of 42,846 dictionary words with a frequency, plain Telex marks 33,095; 0.1.6 showed 7,905 of them (10.6% of English text) with a mark for at least one letter (`left`: "lè").
- **Rule 1.** Keys that start English words at least 10 times as often as Vietnamese ones show as typed: 333 beginnings. **Rule 2.** After two certain English words, or a word that makes the next tie word English (D56, D85), a fifth of the Vietnamese frequency is enough: 250 more. SPEC section 4 has the conditions; `tools/early/build_early.py` makes both lists from wordfreq (CC BY-SA 4.0, as D28).
- **Only the screen.** The space decides as before.
- **Kept Vietnamese in rule 1:** whole words typed 20 times per million or more (à, ả, mỏ, thẻ), because the Send button sends what is on screen; and "lì" and "dì" as exceptions. More can be added to `KEEP` in the generator. Keeping every whole word was measured: it loses more than half of what rule 1 gains.
- **Cost.** Some rarer whole words show as typed until the space: `caus` (cáu), `dow` before "dơi". After two English words, more Vietnamese words flash (`roof` in `roofi`).
- **Repair of D83:** `mowsi` (mới, tone before the last letter) flashed `mows`, because the list of waiting words knew only two ways to type a tone. It now has 139 words.
- **Measured** on the 306 test sentences, which mix both languages: English words that flash fell from 65 to 33 of 1,017, still wrong at the last key from 9 to 3; Vietnamese words that flash went from 9 to 10 of 2,096, none wrong at the last key. Single words with nothing before them (rule 1 only): 10.6% to 8.3%.
- **Not solved:** `too`, `own`, `case`, `book` at the start of a sentence or after Vietnamese: they are on the way to tôi, ơn, các, bộ.

## D88. Delete never switches an English word to impossible Vietnamese
User report 2026-12-27: `despite`, Space, Delete gave "depité", "completely wrong in Vietnamese". Changes D32, which took any Telex output as the other form (`Wilson`, "Ưilón").
- **Measured before:** of 45,306 dictionary words, Delete switched 35,348, and only 604 of them to a valid syllable. 27,172 got wrong marks (`text`, "tẽt"; `meeting`, "mêting") and 7,505 lost a letter (`class`, "clas"). A Delete meant for the space damaged a correct word.
- **Rule.** A word shown as its keys switches only to a valid syllable, to an English word when the last key was doubled (`off`, of), or, when the keys are not a dictionary word, to an output with one vowel group. Otherwise Delete is a normal delete.
- **Why the third case:** chat spellings and place names that no syllable list has (`zif` zì, `kura` kủa, `Buks` Búk) can only be typed this way.
- **Unchanged:** tie words, switching Vietnamese back to the keys, `Voss`, `w`, and taking back a typing fix (D84).
- **After:** 684 dictionary words switch, none to wrong marks (`core/tests/toggle.rs` checks them all).
- **Cost.** Two Vietnamese words typed with no space between them (`xinchaof`) come out as keys and Delete no longer gives "xinchào". A foreign name of one vowel group that is not in the dictionary can still switch to odd letters. Rare but valid syllables stay (`dorm`, "dỏm").
- **Not solved:** Delete inside an unfinished word can still show an odd word for 42 dictionary words (`disaffect`, Delete four times, "diaf").

## D89. Delete never switches a name to impossible Vietnamese
User report 2026-12-28: `Telex`, Space, Delete gave "Tễl". D88 checked dictionary words only; for all others one vowel group was enough, so `London` gave "Lôndn", `York` "Yỏk", `Texas` "Téa".
- **Rule.** Keys that are no dictionary word switch only when the output is a syllable, or becomes one when a foreign first or last consonant is read the Vietnamese way (`zif` zì, `kura` kủa, `Buks` Búk). Marks typed out of order (`Telex`: e, l, e) and cancelled marks do not count in the second case.
- **Measured** on 271,594 words of wordfreq: Delete switches about 1,650, before 34,035.
- **Replaces** the third case of D88. `Sarah` no longer switches to "Sẩh".
- **Not solved:** short names that read as chat Vietnamese (`Fuji` fụi, `Jose` jóe).
- **Rejected:** adding "Telex" to the dictionary. It fixes one name.

## D90. A space also fixes a syllable that nobody writes
User report 2026-12-28: `trore` (w missed, e typed) gave "trỏe" instead of "trở". Changes D84, which left every valid syllable alone.
- **Rule.** SPEC section 4, rule 5. A syllable with a mark that is not in the used list counts as a slip. It only becomes a Vietnamese word. Syllables without a mark stay: they may be abbreviations or names.
- **`w` after the tone key** (`trorw` for `trowr`) now counts as a way to type the word meant.
- **Rare words.** The used list lacks many real words (ngác, đùm, mếu, đằm, thãi). About 480 are listed by hand in `RARE` and left alone. A real word missing there can be changed; Delete brings it back, and the word should be added.
- **Vulgar words** are never the result of a fix, also for the fixes of D84. Without this, `ddotj` (đọt) became one.
- **Measured** on simulated slips (one key replaced by its neighbour) in Vietnamese words with marks, weighted by frequency: right 39.0% before, 41.4% after; another word 0.26% both times. Real fingers may differ.
- **Rejected for now:** words of four keys (`moer`, mở). It would reach about 53%, but changes short names (`nasa`, "nứa"; `lisa`, "lúa") and needs a list of names to leave alone.
- **Not solved:** a slip that gives another word in use (`baf` for `vaf`).
- **Android** (same report): the space bar of a field without Telex says "Đã tắt Telex", shorter than "Không gõ Telex ở ô này".

## D91. Delete leaves Fuji and Jose alone
Request 2026-12-28: "Fụi" and "Jóe" mean nothing. Narrows the second case of D89 (a foreign consonant read the Vietnamese way).
- **Rule.** The word it reads as must be in use, not only well spelled (`Fuji`: phụi is not). No tone key between two vowels: names alternate consonants and vowels (`Joji`, `Kofi`), chat Vietnamese has the tone key after the vowels (`jowif`, jời). A last k is no longer read as c (`Saks`, "Sák"); only Búk stays, for Krông Búk.
- **Measured** on the 271,594 words of D89: Delete switches 1,387, before 1,660.
- **Cost.** `kura` no longer gives "kủa"; type `kuar`. Chat spellings of words outside the used list do not switch.
- **Not solved:** short names spelled exactly like chat Vietnamese (`Jos` jó, `Kar` kả, `Jens` jén). The keys cannot tell.
- Four-key slips (`moer`, D90) are put off: they affect too much.

## D92. Android settings screen: a short guide
Decision 2026-12-28.
- **Tagline:** "Gõ tiếng Việt và tiếng Anh cùng lúc, không cần chuyển chế độ." The old one could be read as an app for English only.
- **"Cách dùng"**, a card of four lines under the field to try it: type as usual, switch a word with Delete, slips are fixed at a space, end the last word before sending. A space and punctuation both end a word; only a space fixes a slip (D84).
- **Each thing said once (D55):** the example left the hint of the field, and the learned-words card no longer explains Delete.
- **Last line:** "happyTelex không truy cập mạng. Từ đã học được lưu lại chỉ trên máy này."

## D93. One version number for the three apps
From 0.1.9 the Mac, Android and Windows apps carry the same number; Windows goes from 0.1.0 to 0.1.9. They share the engine, so one number says which rules an app has. 0.1.8 was only a test build.

## D94. Delete switches Vietnamese that nobody writes back to the keys
User report 2026-12-30: `pos`, Space gives "pó", and Delete only removed the space. `pos` is not a dictionary word, so rule 2 took "pó" as certain Vietnamese, and such words did not toggle (D32, D82).
- **Rule 2.** The word switches when nobody writes the syllable (the test of D90: not in the used list, not in `RARE`), or when the keys are a listed acronym (D50) in small letters (`usa`, `os`). Any order of the marks counts (`paris`, "pái").
- **Rule 4c.** The word switches (`Howard`, "Hởad"; `wtf`, "ừt"; `noob`, "nôb") unless the output has a đ, the letter of Vietnamese abbreviations (`đc`, `đk`).
- **Unchanged:** what the space gives, and learning (these toggles teach nothing). Delete after Vietnamese in use (`có `, `được `) still removes the space.
- **Measured** on the 183,124 English words of two or more letters a-z among wordfreq's top 200,000: words changed by Telex that Delete could not switch back fell from 4,268 to 1,442. Of those, 1,424 are valid syllables, nearly all in use (`las` lá, `mary` mảy, `congo` công).
- **Cost.** After a slip that gives such a word, the first Delete switches it instead of removing the space.
- **Rejected:** adding `pos` to the dictionary (user decision: "pó" stays the result of the space), and switching syllables in use (Delete after "có " would give "cos ").
- **Released** in 0.1.10.

## D95. A word corrected with Delete keeps its marks
User report 2026-12-30: "sometimes, after a typing mistake is corrected, the marks do not work", with `nhieefu` left on screen. Three causes, all in the engine; extends D30.
- **A letter with marks.** Delete looked for one key to leave out, but `ề` is made by three (`e`, `e`, `f`). It found none, forgot the word, and the next letters started a new word: `nhieef`, Delete twice, `ieefu` gave "nhieefu". Even `phox`, Delete, `or` gave "phor". Delete now leaves out the fewest keys that made the letter, up to four, in words of up to 14 keys. If the tone then belongs on another letter, it moves there (`hoafn`, Delete, gives "hòa").
- **Through the boundary.** After `nhieu`, Space, the word was finished, so deleting back into it and typing the end again gave no marks. Delete right after a boundary that offers no toggle now removes the boundary and goes back into the word, with the sentence context from before it.
- **After a toggle.** A slip such as `nhieefi` ("nhiềi") is a word Delete first switches to its keys. The next Delete still removes only the boundary, and typing goes on after the form the user chose (`pos`, D38). A third Delete, which takes a letter off the word, goes back into it: `nhieefi`, Space, Delete three times, `u` gives "nhiều" (before, "nhieefu").
- **Not for** an English word shown as typed (`meeting `, Delete four times, stays "meet", not "mêt"), a fixed word (D84), or after a second boundary (`nhiu, `).
- **Safety.** Same as for the toggle: on that Delete each shell already compares the text before the cursor with what it typed and resets the engine if it differs (D36, D40). The engine still only deletes letters it showed.
- **Measured** on all valid syllables, typed with the tone last or after its vowel, with 1 to n-1 letters deleted and typed again: before, 8,228 of 88,696 lost their marks. Now none does, except where the same keys typed in one go also show as English (`chats`). `core/tests/live.rs` checks this.
- **Released** in 0.1.10.

## D96. A doubled key does not vanish from a word shown as typed
Found 2026-12-31 while looking at a report on `ses` ("sé" while typing `session`). `pos` shows as typed (D87), but `poss` still showed "pos", the result of the escape: the key seemed dead until the next letter (`possi`).
- **Rule.** Only the screen. When the keys before the doubled one were already shown as typed, and the keys start an English word, the doubled key shows too (`poss`, `terr`, `marr`, `eff`). The space decides as before (`poss `, "pos").
- **Except** after one of the most common English words (first frequency bucket: `as`, `is`, `has`, `if`, `her`, `yes`): people type `ass` to get "as", and a Send button sends what is on screen.
- **Unchanged** where a mark was shown (`sess`: "sé", then "ses"): there the key does something.
- **Measured** on the 762 beginnings of dictionary words that end in a doubled tone key or `ww`: those where the key changes nothing on screen fell from 27 to 6, all of them the exception above (`ass`, `hass`, `herr`, `iff`, `iss`, `yess`).
- **Put off** (user decision): showing `ses`, `sur`, `thos` as typed, and what a space gives for syllables nobody writes (`pos`, "pó").
- **Released** in 0.1.10.

## D97. Acronyms that spell Vietnamese in use
User report 2027-01-01: `asr` gives "ả", and Delete does not bring it back. "ả" is in use, so D94 left it alone. Decision: all three parts below. Extends D50 and D94.
- **`asr`, `irs`, `isr`** are the keys at the boundary, in any case; Delete gives "ả", "í", "ỉ". These syllables are typed `ar`, `is`, `ir`; two tone keys only correct a tone.
- **One tone key replaced another** (`vars`, `lars`, `mers`): the space still gives Vietnamese, since people correct a tone this way, but Delete switches to the keys. Not with `z`, which takes a tone away on purpose (`cosz`, co).
- **Ten more acronyms** (`asp dex eps mis mos nas nes sar usp vas`), in any case: the space gives Vietnamese, Delete the keys.
- **Cost.** After a corrected tone, or after `asp` typed for "áp" (and the other nine), the first Delete switches the word instead of removing the space.
- **Measured** on 531 acronyms and short words listed by hand: those that neither the space nor Delete gives fell from 29 to 10. The list is not complete.
- **Not solved:** acronyms that spell common words (`cos` có, `las` lá, `nos` nó, `bos` bó, `cas` cá, `hans` hán): Delete after those must remove the space. Doubling the tone key types most of them (`noss`), but not `las` and `bos`, because `lass` and `boss` are English. `ddp` in small letters stays "đp" (D94). While typed, `asr` shows "ả" until the space.

## D98. A tone key typed a third time adds one letter
User report 2027-01-02: `s e s s`, going on with `s`, gives "sesss". The screen showed "sé", "ses", then "sesss": one key added two letters, and "sess" could not be typed. Rule 4b knew the escape only when its key was the last one, so the next key sent the word to rule 4d. Extends D35.
- **Rule.** When a tone key cancelled its own mark and is typed again right after, the output is kept: `sesss` gives "sess", `Vosss` "Voss", `asss` "ass". Each further key adds one letter. Delete gives the keys back.
- **Screen.** Where the keys were already shown as typed (`poss`, D96), the third key shows too, and the space gives "poss".
- **Unchanged:** `www` (D35), and an output with a Vietnamese mark (rule 4c).
- **Cost.** A word drawn out on purpose (`yesss`) loses one letter; Delete brings it back.

## Open questions
- Licenses of the word lists must be compatible with MIT distribution. English list: resolved in D27. Vietnamese syllable list: resolved in D26. Tie table frequency source (wordfreq, CC BY-SA 4.0): resolved in D28.
