# App compatibility (macOS)

How Happy Telex behaves in each app. It edits text by sending Delete key presses and then
typing the corrected letters (SPEC section 7). Most apps handle this well. Some do not, and
those are listed here with the workaround or exclusion. The manual test script is in the P2-01
pull request (issue #10).

**Status: nothing on this page has been checked on a real Mac yet.** CI can only compile the
shell. The owner fills in the "Checked" column during the P2-01 manual tests and in daily use
(P3-01).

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
| TextEdit | | | | no | |
| Notes | | | | no | |
| Safari | | | | no | |
| Chrome, address bar | | | | no | Risk: inline autocomplete (see below) |
| Chrome, web form | | | | no | Risk: Tab moves focus (see below) |
| Zalo | | | | no | Electron-based: one Delete may not remove one letter |
| Slack | | | | no | Electron: sends on Enter |
| Messages | | | | no | Sends on Enter |
| VS Code | | | | no | Electron |
| Spotlight | | | | no | |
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
  highlighted suggestion, the first Delete removes the suggestion, not a letter. A correction
  then leaves an extra letter (`tooi` could show `toô`). Other Vietnamese input methods work
  around this; Happy Telex does not yet. Check by typing `tooi` and `vieetj` in the address bar.
- **Electron apps (Slack, Zalo, VS Code, Discord).** Happy Telex counts one Delete per letter
  and always types precomposed (NFC) letters, so one Delete should remove one letter. Check that
  `vieetj` gives `việt` and not `viêt` with a stray mark or a lost letter.
- **Fast typing.** Corrections are posted as separate key presses with no delay. An app that
  drops or reorders fast synthetic keys would show a scrambled word. None is known yet.
- **Shift+Tab** decides the word like Tab but offers no Delete toggle afterwards (owner
  decision, D36): Shift+Tab moves focus back and does not type a tab.
- **Focus notifications while typing.** The shell forgets the current word whenever an app
  reports a focus change through Accessibility. An app that reports focus changes while the
  user is only typing would make Happy Telex miss corrections (never damage text). Watch for
  words that stay as typed (`tooi` staying `tooi`) in one app only.
- **Accessibility cost in Chrome and Electron apps.** Happy Telex watches the front app for
  focus changes through Accessibility and asks it for the focused field on every Enter and Tab
  (D36). Chrome and Electron apps may react to these requests by switching on their full
  accessibility tree, which can make them slower: the same cost the owner rejected when turning
  down forcing Accessibility on (D36, rejected options). Not yet checked. With Happy Telex
  running, open `chrome://accessibility` and record whether "Native accessibility API support"
  is on, and note any slowdown in Chrome or Slack. If it does turn on, record it here plainly.
- **Synthetic letters use virtual key 0.** Corrected letters are posted as key presses with
  virtual key code 0 (the `A` key position) carrying the Unicode text. An app that reads the
  key code instead of the text would type `a` instead of the letter. Watch for stray `a`
  characters in every app.
