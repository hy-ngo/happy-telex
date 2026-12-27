# App compatibility (macOS)

How Happy Telex behaves in each app. It edits text by sending Delete key presses and then
typing the corrected letters (SPEC section 7). Most apps handle this well. Some do not, and
those are listed here with the workaround or exclusion. The manual test script is in the P2-01
pull request (issue #10).

**Status: only TextEdit and Signal's search box have been checked on a real Mac (issue #42,
2026-12-10).** CI can only compile the shell. The owner fills in the "Checked" column during
the manual tests and in daily use (P3-01).

## Built-in exclusions

Happy Telex is fully passive in these apps (SPEC 6, rule 4). The list is in
`macos/Sources/HappyTelexKit/ExcludedApps.swift`; the user will be able to edit it from the
menu (P2-02).

| Kind | Apps (bundle id) |
|---|---|
| Terminals | Terminal, iTerm2, Warp, Alacritty, kitty, WezTerm, Ghostty, Hyper, Rio |
| Password managers | Keychain Access, Passwords, 1Password 7 and 8, Bitwarden, KeePassXC, LastPass, Enpass |

Password fields in any app turn on macOS Secure Input, and Happy Telex then does nothing
(rule 3). It is also passive under any input source that is not a Latin keyboard layout
(rule 5), including other Vietnamese input methods.

## Per app

| App | Typing (`tôi có meeting`) | Delete toggle (`last`) | Enter / Tab toggle | Checked | Notes |
|---|---|---|---|---|---|
| TextEdit | ok, also fast with overlapping keys | ok; off for a word autocorrect changed (D40) | | yes (#42, #44) | macOS autocorrect can undo an English restore; Cmd+Z undoes macOS's correction |
| Notes | | | | no | |
| Safari | | | | no | Editable areas (chat, mail): the Delete toggle was off before D72 |
| Chrome, address bar | ok since D52 (before: `hoom` gave "hoôm") | | | typing only (#58) | Inline autocomplete (see below) |
| Chrome, web form | | | | no | Risk: Tab moves focus (see below) |
| Signal, search box | ok, also fast with overlapping keys | ok, and the repeat; checked (D40) | not tried (Enter not pressed) | yes (#42, #44) | Electron: repeats focus reports for the same field (D39) |
| Claude app | | | | no | Electron. Before #42: marked letters lost when typing fast, toggle off |
| Zalo | | | | no | Electron-based: one Delete may not remove one letter |
| Slack | | | | no | Electron: sends on Enter |
| Messages | | | | no | Sends on Enter |
| VS Code | | | | no | Electron |
| Spotlight | | | | no | Not covered by the D52 check: a Vietnamese word may go wrong at the space (D80) |
| Terminal | passive | passive | passive | no | Excluded |
| Password field | passive | passive | passive | no | Secure Input |

## Known risks to check

- **Delete toggle after Enter or Tab (D36).** The toggle deletes the word and its boundary and
  types them again, Enter and Tab included. After Tab moves to another field, or Enter sends a
  message, that would delete text the engine never typed, or send a stray message. So before a
  Delete that follows Enter or Tab, the shell asks Accessibility whether focus is still in the
  same field and the text right before the cursor is the word it typed. If the app cannot
  confirm it (likely in Chrome web pages, Slack, Zalo, VS Code), Delete is a normal delete.
  Record in the "Enter / Tab toggle" column whether the toggle works or is off in each app.
- **Chrome and other browsers, address bar autocomplete.** While the address bar shows a
  highlighted suggestion, the first Delete removes the suggestion, not a letter. Before D52 a
  correction then left an extra letter (`hoom` gave `hoôm`, `car` gave `caả`; seen in Chrome).
  Since D52 the shell asks the browser for the selection and sends one extra Delete when a
  selection reaches the end of the field. Corrections now come only at the boundary (D80).
  Check by typing `tooi `, `hoom ` and `vieetj ` (with the space) in the address bar, slowly
  and then fast; a lost letter (for example `ả` instead of `cả`) means the extra Delete fired
  with no suggestion showing.
- **Electron apps (Slack, Zalo, VS Code, Discord).** Happy Telex counts one Delete per letter
  and always types precomposed (NFC) letters, so one Delete should remove one letter. Check that
  `vieetj` and a space give `việt` and not `viêt` with a stray mark or a lost letter.
- **Fast typing.** Corrections are posted as separate key presses with no delay. An app that
  drops or reorders fast synthetic keys would show a scrambled word. None is known yet.
- **Cmd+Enter (D81)** corrects the last word, then reaches the app. The Delete presses are sent
  while the user holds Cmd; they carry no modifier, but an app that reads the keyboard itself
  could take them as Cmd+Delete (delete the line). Check in each app that sends with Cmd+Enter
  that `xin chaof` arrives as "xin chào" with nothing missing before it.
- **Shift+Tab** decides the word like Tab but offers no Delete toggle afterwards (owner
  decision, D36): Shift+Tab moves focus back and does not type a tab.
- **Focus notifications while typing (D39, fixed in #42).** The shell forgets the current word
  when an app reports a focus change through Accessibility. Signal (Electron) reports the
  search field that already has focus again while the user types, which turned the Delete
  toggle off and could stop an English restore. Now only a report that names a different
  element counts. If a word still stays as typed (`tooi` staying `tooi`) in one app only,
  that app reports a new element while the user types; record it here.
- **Accessibility cost in Chrome and Electron apps.** Happy Telex watches the front app for
  focus changes through Accessibility and asks it for the focused field on every Enter and Tab
  (D36). Chrome and Electron apps may react to these requests by switching on their full
  accessibility tree, which can make them slower: the same cost the owner rejected when turning
  down forcing Accessibility on (D36, rejected options). Not yet checked. With Happy Telex
  running, open `chrome://accessibility` and record whether "Native accessibility API support"
  is on, and note any slowdown in Chrome or Slack. If it does turn on, record it here plainly.
- **Synthetic letters carry a letter key code (D39).** Corrected letters are posted as key
  presses carrying the Unicode text, with the key code of `A`, or of `Q` or `Z` when the user
  is still holding `A` (fast typing). Before #42 it was always `A`, and in the Claude app a
  corrected letter was lost when the real `A` was still down (`vaf` gave "v"). An app that
  reads the key code instead of the text would type `a`, `q` or `z` instead of the letter.
  Watch for stray `a`, `q` or `z` characters in every app.
- **macOS autocorrect (TextEdit and other native text fields), D40, fixed in #44.** With
  Edit > Spelling and Grammar > Correct Spelling Automatically on, macOS can change a word
  right after Happy Telex typed it. It runs while the app handles the Space (measured in
  TextEdit: "bus " at 5 ms, "bú " by 15 ms) and depends on the text around it: in "xin chào
  các bạn đi bus" it turned the restored `bus` into "bú". Before #44 a Delete toggle then
  deleted one character too many (`bus`, Space, Delete gave "ú " instead of "bú "). Now, before
  each toggle, Happy Telex reads the text before the cursor through Accessibility; if it is
  not what Happy Telex typed, Delete is an ordinary delete. **Cmd+Z undoes macOS's
  correction** in one step (the word goes back to "bus"). A toggle can also be undone by
  autocorrect at once (the toggle types "bus " and autocorrect makes it "bú " again): Delete
  then does not toggle again either. Turning off Correct Spelling Automatically in the app
  avoids all of this.
- **Cost of the toggle check (D40).** One Accessibility request on a Delete right after a
  boundary or a toggle; other Deletes are untouched. Measured: 0.3 to 1.1 ms in TextEdit,
  0.3 to 0.8 ms in Signal's search box (the slowest of about 15 was 4.8 ms). Signal answers with
  the text, so its toggle is checked too. Apps that answer nothing get the toggle as before.

# App compatibility (Windows)

Checked by CI on Windows Server with real keys (`windows/src/bin/e2e.rs`): a classic text box
and Edge. The owner fills in the rest on a real computer.

| App | Typing (`tôi có meeting`) | Backspace toggle (`last`) | Enter toggle | Checked | Notes |
|---|---|---|---|---|---|
| Classic text box | ok | ok | ok | CI | |
| Edge, web page | ok | ok | | CI | |
| Edge, editable area (chat, mail) | ok | ok since D70 | | CI | The space at the end is a no-break space |
| Rich text box | ok | ok | | CI | |
| Edge, address bar | ok | | | CI | Inline autocomplete (D52) |
| Password field in Edge, classic password box | ok since D71 | teaches nothing | | CI | A password with Telex sequences can come out changed |
| Notepad | | | | no | |
| Word | | | | no | AutoCorrect can change a word after Space (D40) |
| Excel | | | | no | Risk: cell autocomplete selects a suggestion, as in D52, and Excel is not on that list |
| Chrome | | | | no | |
| Zalo | | | | no | Electron |
| Slack, Claude, Messenger | | | | no | Electron |
| Windows Terminal, cmd, PowerShell | passive | passive | passive | no | Excluded |
