# Happy Telex on Windows: design note

Issue #17 (P5-01). Status: **draft for the owner's approval. No Windows code exists yet.**

This note says how the Windows app will work, before any of it is built. The typing rules do
not change: the Windows app uses the same engine (`core/`) and the same five test gates
(SPEC section 8), unchanged. Only the platform layer is new, the Windows counterpart of the
Swift code in `macos/`.

The choices that need the owner's decision are collected in [section 12](#12-decisions-for-the-owner).
Everything marked **(verify)** cannot be confirmed without a real Windows machine; section 11
lists those checks.

## 1. What the user will get

- The same typing as on the Mac: Telex is always on, English words are put back, Delete
  (the Backspace key) right after a word switches it, learned words work the same way.
- An icon in the taskbar's notification area (the "tray", bottom right). Clicking it opens
  the same menu as on the Mac, in Vietnamese.
- No permission screen. Unlike macOS, Windows does not ask the user to allow keyboard
  access. The first-run hurdle is instead the "Windows protected your PC" (SmartScreen)
  warning when the download is not yet trusted (section 8).
- Windows 10 (version 1809 or later) and Windows 11, 64-bit Intel/AMD. Windows on ARM
  later, if anyone asks (the same code builds for it, but nobody can test it now).

## 2. How keys flow

```
keyboard → Windows → [Happy Telex low-level hook] → the app the user is typing in
                              │            ▲
                    ht_feed_* │            │ SendInput (backspaces, text, boundary key)
                              ▼            │
                        Rust core (unchanged)
```

1. **Low-level keyboard hook.** At start, Happy Telex installs a `WH_KEYBOARD_LL` hook
   (`SetWindowsHookExW`). Windows then calls it for every key press, in every app, before the
   app sees it. The hook either lets the key through or swallows it. This is the Windows
   counterpart of the Mac event tap. It needs no administrator rights and no permission.
   A `WH_MOUSE_LL` hook is installed next to it, only to notice mouse clicks (rule 1).
2. **What the key types.** The hook gets a key code, not a letter. The shell asks Windows
   what the key types in the current keyboard layout (`ToUnicodeEx` with the layout of the
   app in front and the current Shift and Caps Lock state). It uses the flag that leaves the
   keyboard state untouched; without it, asking would break dead keys (`'` then `e` on the
   US-International layout) in the user's app. A dead key, or a key that types nothing,
   resets the word and passes.
3. **Asking the engine.** The shell sorts the key exactly as the Mac `KeyMap` does and calls
   the C interface in `core/include/happy_telex.h`: `ht_feed_key` for a letter or digit,
   `ht_feed_boundary` for Space, punctuation, Enter and Tab, `ht_feed_delete` for Backspace,
   and `ht_reset` for anything that moves the cursor (rule 1). Each call fills an `HtAction`:
   pass the key through, or delete N characters and type some text (then, for a boundary,
   let the key through). After each call the shell asks `ht_learned_changed` and, if the
   learned list changed, hands it to a save thread.
4. **Typing the correction.** The shell swallows the user's key and sends, in **one**
   `SendInput` call: N Backspace presses, the new text as Unicode characters
   (`KEYEVENTF_UNICODE`, one press per character), then the boundary key. Windows inserts
   the events of one `SendInput` call into the input stream together, with no user key in
   between, so the app always gets the correction before the boundary key (rule 2).
5. **Recognising its own keys.** Every event Happy Telex sends carries a private marker in
   `dwExtraInfo`, like the Mac shell's `eventSourceUserData`. The hook lets its own events
   through untouched. Keys sent by other programs (marked "injected" by Windows but without
   our marker: AutoHotkey, password-manager auto-type, the On-Screen Keyboard) reset the
   word and pass untouched. Cost: the On-Screen Keyboard does not get Telex. **(verify)**

**Which key is Delete.** The toggle key is Backspace (`VK_BACK`). The forward Delete key
(`VK_DELETE`) does not toggle; it resets the word like an arrow key (D13). Ctrl+Backspace
deletes a whole word in most apps, so it resets like any Ctrl shortcut.

**The Mac's held-key problem (D39) does not carry over.** On the Mac, corrected letters
had to borrow the key code of a real letter key, and a held `A` key lost letters in the
Claude app. On Windows, Unicode text is sent with the special `VK_PACKET` code, which belongs
to no key. Electron apps (Claude, Signal, Zalo, Slack) still need to be checked with fast,
overlapping keys. **(verify)**

### Talking to the core

The Windows shell links the core crate and calls the same `ht_*` functions the Swift shell
uses. If the shell is written in Rust (recommended, section 10), it calls
`happy_telex_core::ffi::ht_*` directly: no header translation, no C compiler, but the same
contract as the Mac, including the safety net in the C interface (a panic in the engine
becomes "let the key through", D33). Rules carried over unchanged:

- One engine, used from one thread only: the hook thread (D33). The menu's "remove a learned
  word" is sent to the hook thread as a message, never called from the menu thread.
- No allocation across the boundary; the shell owns the `HtAction` and the 512-entry
  learned-list buffer, allocated once at start.
- On any error the action is pass-through; after `HT_ERR_PANIC` the shell calls `ht_reset`.

Nothing in `core/` changes. The core already builds on Windows (it has no OS calls); CI adds a
Windows job that runs `cargo test` and the C smoke test there as well.

### Threads

| Thread | Does | Never does |
|---|---|---|
| Hook thread (high priority) | Both hooks, the engine, `SendInput`, the toggle check | File access, waiting on the menu |
| Menu thread | Tray icon, menu, reading which app is in front | Calling the engine |
| Save thread | Writes the two settings files | Anything on the typing path |

The hook thread must answer each key quickly. Windows gives a hook a time limit (a few
hundred milliseconds by default, never more than 1 second). If the hook is late, Windows
passes the key on without it, and after repeated timeouts Windows **silently removes the
hook** (see rule 6).

## 3. The seven safety rules on Windows

SPEC section 6 is written in Mac terms. Each rule keeps its meaning; this is how it is met.

### Rule 1. Buffer safety (reset on click, focus change, app change)

| Event | How Windows reports it |
|---|---|
| Mouse click (any button) | `WH_MOUSE_LL` hook, button-down messages |
| Arrows, Home, End, Page Up/Down, Esc, forward Delete, Insert, function keys | Keyboard hook, by key code |
| Any Ctrl, Alt or Windows-key combination (paste, undo, Alt+Tab, AltGr) | Keyboard hook, by modifier state |
| App switch | `SetWinEventHook(EVENT_SYSTEM_FOREGROUND)`, the foreground window changed |
| Focus change inside an app | `SetWinEventHook(EVENT_OBJECT_FOCUS)` |
| Keyboard layout or input method change | The layout of the app in front differs from the last key's |

Both window-event hooks run "out of context": Windows posts the notice to Happy Telex; no code
is placed inside other apps.

**Lesson from D39 (Chromium and Electron).** On the Mac, Signal reported focus again for the
field that already had focus, and the word was forgotten in mid-typing. Windows apps built on
Chromium may do the same. So a focus report counts as a change only when it names a different
element from the previous report (window handle plus object and child id). The first report
after an app switch always counts.

Touch and pen taps arrive as mouse clicks, so they reset as well. **(verify)**

### Rule 2. Holding back the boundary key

Covered in section 2, step 4: the boundary key is swallowed and sent again by the shell as the
last event of the same `SendInput` call, after the backspaces and the new text. Enter never
reaches the app before the correction.

- The boundary key is sent again as the same key (Return, Tab, or the Unicode character for
  punctuation). Modifiers the user is physically holding still apply, so Shift+Enter stays
  Shift+Enter, as on the Mac.
- **Timing guard (new on Windows).** If handling a key takes so long that Windows may already
  have passed it on (more than 150 ms spent in the hook for this key), the shell sends nothing,
  resets the engine and lets the key through. Otherwise the app could get both the user's key
  and the shell's correction, and a toggle could delete text twice.

### Rule 3. Password fields and secure input

macOS has a system switch, Secure Input, that password fields turn on. Windows has none, so
the shell must find out itself:

- **Windows sign-in, lock screen and "Run as administrator" prompts** run on a separate
  secure desktop. Hooks do not run there; nothing to do.
- **Password fields in apps** are found through UI Automation, the Windows accessibility
  interface: when focus moves (rule 1), the shell asks once whether the focused element is a
  password field (`IsPassword`). Classic Windows password boxes (`ES_PASSWORD`) are also
  recognised from the window style, without UI Automation. While the answer is "password", the
  shell is passive.
- **The gap.** An app that answers nothing (some Electron apps, games, Java apps) is treated as
  "not a password field", so Telex could change a typed password (`passwoord` gives
  `passwôrd`). Nothing is stored or sent, but the login fails. The Mac does not have this gap.
  Browsers report password fields when UI Automation asks; Electron apps are uncertain.
  **(verify)** Password managers are on the excluded list (rule 4) for the same reason.
- Nothing typed is ever written to disk or sent anywhere, the same as on the Mac. The only
  files are the two lists in section 6.

**Possible cost.** Chromium-based apps (Chrome, Edge, Electron) build their accessibility data
only when some program asks for it, and that can make them slower. On the Mac this was a
reason to avoid forcing it on (D36). The shell asks only once per focus change and on the
Delete checks (rule 7), never on every key, but the effect on Chrome and Electron apps must be
measured. If it is noticeable, the fallback is to skip the password question in those apps and
rely on the browser's own password-field handling plus the excluded list. **(verify)**

### Rule 4. Excluded apps, by executable

- An app is identified by its program file name, for example `WindowsTerminal.exe`, read from
  the process behind the window in front (`QueryFullProcessImageNameW`, keeping only the file
  name, compared without regard to case). The full path is not used: it changes with every
  update for many apps (Slack, Discord, Zalo install into a folder named after the version).
- Store-style (UWP) apps all run inside `ApplicationFrameHost.exe`; for those the shell looks
  at the app's inner window to find the real program. **(verify)**
- Cost of file names: a few names are shared by many programs (`javaw.exe` for every Java app,
  `electron.exe` for some unpackaged Electron apps). Excluding one excludes all.
- Saved like the Mac list (D37): only the user's changes (added names, removed built-in
  names), never anything typed. The file accepts only names made of letters, digits, space,
  `.`, `-`, `_`, `(`, `)` and `+`, ending in `.exe`, at most 64 characters, so it cannot hold
  free text.

Built-in list (proposal):

| Kind | Programs |
|---|---|
| Terminals | Windows Terminal (`WindowsTerminal.exe`, `OpenConsole.exe`), classic console (`conhost.exe`), Git Bash (`mintty.exe`), WezTerm, Alacritty, PuTTY, MobaXterm, Tabby |
| Password managers | 1Password, Bitwarden, KeePass, KeePassXC, Enpass, Dashlane |
| Remote desktop and virtual machines (new on Windows) | Remote Desktop (`mstsc.exe`), Hyper-V (`vmconnect.exe`), VMware, VirtualBox, AnyDesk, TeamViewer |

Remote desktops are new here: the keys go to another computer, which may run its own
Vietnamese typing, and Telex applied twice garbles text.

**Apps running as administrator.** Windows does not let a normal program type into a program
running "as administrator" (User Interface Privilege Isolation). `SendInput` then fails
**without any error**. If the hook still saw and swallowed the key, the user's letter would be
lost. So the shell is passive whenever the app in front runs at a higher privilege level than
Happy Telex, or when it cannot tell. **(verify)** The way around it (a special signed build
installed under Program Files, `uiAccess`) is not proposed for the first version.

### Rule 5. Latin layouts only

Active only when the app in front uses a plain keyboard layout whose letter keys type `a` to
`z` (US, UK, US-International, French, German...). Passive under:

- Input methods: Japanese, Chinese, Korean, and the **Microsoft Vietnamese Telex and
  Number-key input methods** built into Windows 11.
- The plain **Vietnamese keyboard layout** of Windows (its number row types ă â ê ô...). It is
  a different way of typing Vietnamese, like another Vietnamese input method on the Mac.
- Non-Latin layouts (Russian, Greek, Thai...).

Windows keeps the layout per app window, so the shell checks the layout of the app in front
(`GetKeyboardLayout` of its thread) on each key; detecting a modern (TSF) input method in
another app needs a different call that must be tried on a real machine. **(verify)**

**Other Vietnamese typing programs (new on Windows).** Most Vietnamese Windows users run
UniKey, EVKey or OpenKey. These are not input methods Windows knows about: they are hooks,
like Happy Telex. Two Telex programs at once garble every word, and their English mode
cannot be seen from outside. Proposal: when one of them is running, Happy Telex pauses, dims
its icon and says why in the menu, the same way the Mac menu says another input source is
selected (issue #36). Owner decision B.

### Rule 6. Hook watchdog

Windows never tells a program that its hook was removed (after timeouts, rule 2). The shell
checks every 3 seconds: if Windows has seen keyboard or mouse input (`GetLastInputInfo`) more
recently than the hook has been called, the hook is gone; the shell installs it again and
resets the word. It also reinstalls the hook after the computer wakes from sleep and after the
session is unlocked. **(verify: how often removal happens in practice.)**

### Rule 7. The Delete-toggle check

Before a Delete toggle, the shell reads the text before the caret through UI Automation and
compares it with the word and boundary it typed, like `FocusGuard` and `WordMirror` on the Mac.
The same two levels apply:

- **After Enter or Tab (D36):** toggle only when UI Automation says the same element still has
  focus, nothing is selected, and the text before the caret is exactly the word and boundary.
  Any missing answer means no toggle; Backspace is an ordinary delete. Shift+Tab never allows a
  toggle.
- **After Space, punctuation, and on a repeat (D38, D40):** different text means no toggle; no
  answer means toggle.

How: the focused element's text interface (`TextPattern`), its current selection (must be
empty), then a copy of that position moved back by the length of the word and boundary, and its
text. Element identity uses UI Automation's runtime id. Requests use a 100 ms timeout, the same
budget as the Mac; the timing guard in rule 2 covers anything slower.

**Why this matters on Windows too.** Microsoft Word and Outlook correct words after Space
(capital at the start of a sentence, their AutoCorrect list), like macOS autocorrect (D40).
With the check, Delete after such a word is an ordinary delete instead of deleting the wrong
letters.

Expected to answer: Notepad, WordPad, Word, Outlook, Edge and Chrome web pages (Chromium now
supports UI Automation natively). Uncertain: Electron apps (Slack, Zalo, Claude, Signal),
Java apps, Qt apps. **(verify, and record in a Windows table in `docs/COMPATIBILITY.md`.)**

The Swift `WordMirror` and `FocusGuard` are ported to the Windows shell with their unit tests.
They have no Mac-specific code, so the port is line by line.

## 4. Tray icon and menu

The menu matches the Mac menu (SPEC 7, D47) and uses the same Vietnamese text
(`docs/UI-WORDING.md`); left click and right click both open it.

```
[Tạm dừng: ... lines, only when paused]
Ứng dụng bỏ qua          ▸   (explanation, list with "Bỏ khỏi danh sách", Thêm “{name}”)
Từ đã học                ▸   (list, remove one, clear all)
─────────────
Mở khi đăng nhập         ✓
Hướng dẫn sử dụng
Thoát
─────────────
happyTelex 0.1.0 (bản 28)    (greyed out)
```

- **Thêm “{name}”** adds the app that was in front before the menu opened, never Happy Telex
  itself, as on the Mac (D37). The name shown is the program's display name from its version
  information, falling back to the file name.
- **Hướng dẫn sử dụng** opens `docs/HUONG-DAN.md` on GitHub in the default browser. The guide
  needs a short Windows section (Backspace instead of "delete", the tray icon).
- **Version line**: version and build number from the program's version information.
- **Icon**: the Happy mark, in a light and a dark variant, chosen from the taskbar's colour
  mode (Windows does not recolour tray icons by itself), dimmed while paused.
- **Windows 11 hides new tray icons** in the overflow area (the `^` arrow) by default. The
  first run shows a one-time notification pointing there, and the guide explains how to keep
  the icon visible. That is the only first-run message.

## 5. Mở khi đăng nhập (autostart)

- Stored in the user's own `Run` key in the registry
  (`HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`, value `Happy Telex`). No
  administrator rights. This is what most tray apps do.
- Windows also lets the user turn startup apps off in Task Manager or Settings. The menu tick
  reads that switch too, so it never shows "on" while Windows keeps the app from starting.
- On by default after installation; the user can untick it.
- Rejected: Task Scheduler (more moving parts, harder to remove cleanly); the Startup folder
  (easy to break by moving files).

## 6. Where data is stored

| File | Contents |
|---|---|
| `%LOCALAPPDATA%\Happy Telex\learned-words.json` | Learned words, same format as the Mac file |
| `%LOCALAPPDATA%\Happy Telex\excluded-apps.json` | The user's changes to the excluded list (program names only) |

- `%LOCALAPPDATA%` (usually `C:\Users\<name>\AppData\Local`) and not `%APPDATA%`
  (`...\Roaming`): in company networks the Roaming folder is copied to a server. Local data
  stays on the computer, in line with "nothing is sent anywhere".
- The folder is readable only by the user by default (Windows permissions), the equivalent of
  the Mac's mode 0600.
- Files are written to a temporary file and then swapped in, so a crash never leaves half a
  file. A damaged file counts as empty, as on the Mac.
- The installer's uninstaller asks whether to keep these files.
- Nothing else is written: no log of keys, no crash dumps with key data. Error logging, if
  any, records state only (as `Shell.swift` does on the Mac).

## 7. Antivirus false positives

A program that hooks the keyboard, sends keystrokes, starts at login and is new and unsigned
looks exactly like a keylogger to antivirus heuristics. Expect Microsoft Defender or other
antivirus to flag early builds. What reduces it:

1. **Code signing** (section 8). The biggest single factor.
2. **No packers or obfuscation** (no UPX). A plain, normal-sized program.
3. **No network code at all.** The guide is opened by asking Windows to open a web address in
   the browser; Happy Telex itself never connects anywhere.
4. **Proper version information** in the program (product name, company, description,
   version) and a consistent publisher name across releases.
5. **Built by GitHub Actions** from the public source, so anyone can match a release to the
   code (the D20 answer to "is this a keylogger").
6. **Each release checked on VirusTotal before publishing**, and any detection reported to
   Microsoft (Defender's false-positive submission form) and to the vendor.
7. Not using the patterns real keyloggers use: no polling `GetAsyncKeyState` in a loop, no
   writing key data to files, no hidden window tricks.

None of this guarantees zero detections. Small open-source input tools (UniKey, EVKey,
OpenKey, AutoHotkey) all get flagged from time to time.

## 8. Code signing: options and cost

Without a signature, Windows shows "Windows protected your PC" on first run; the user must
click "More info", then "Run anyway". **No option gives instant trust for a new program**:
SmartScreen trust grows with the number of clean downloads under the same signature. Prices
below are what was published in 2025 and must be checked before buying.

| Option | Cost per year (approx.) | Who can get it | Notes |
|---|---|---|---|
| A. No signature | 0 | Anyone | Fine for the owner's own testing (like the Mac's phase 3). Not for public release: SmartScreen warning and more antivirus flags |
| B. SignPath Foundation (free signing for open-source projects) | 0 | Open-source projects with an approved license (MIT qualifies), after their review | Releases must be built by CI from the public repo (we do that anyway). The publisher shown is "SignPath Foundation", not the owner's name |
| C. Microsoft Trusted Signing (Azure) | about 120 USD (9.99 USD per month) | Companies, and individual developers in some countries only (USA and Canada when last checked) | Cheapest paid option, works well with GitHub Actions, publisher shows the owner's name. **Likely not available to an individual in Vietnam** |
| D. Certum open-source code signing certificate | about 50 to 100 EUR, plus a card reader the first year | Individual open-source developers, worldwide | Publisher shows the owner's name. The key lives on a smart card (or Certum's cloud service), which makes signing from GitHub Actions harder |
| E. Standard (OV) certificate from Sectigo, SSL.com, DigiCert... | about 200 to 500 USD, plus hardware token or cloud-signing fee | Individuals or companies, after identity checks | Since 2023 the key must be on a hardware token or cloud service |
| F. EV certificate | about 300 to 600 USD | Registered companies | Used to give instant SmartScreen trust; Microsoft says it no longer does. Not worth the extra |
| G. Microsoft Store | 0 to about 19 USD once | Individuals and companies | The Store signs the app. But a global keyboard hook needs a "full trust" package and an explanation for Store review; uncertain to pass. A later step, not the first |

Recommendation: A for the owner's own testing, then B for the public release; D if SignPath
does not accept the project or takes too long. Owner decision D.

### Before applying to SignPath Foundation

SignPath's conditions (signpath.org/terms, read December 2026; check again before applying)
mean the project **cannot apply until an unsigned Windows release exists**. The application
form is at signpath.org/apply. The owner fills it in; it asks for the owner's own details.
SignPath may refuse without giving a reason, and there is no appeal, so apply once, when
everything below is true.

Already met: the repository is public, the licence is MIT (OSI-approved), there is no
proprietary code, and the builds come from GitHub Actions using scripts in the repository.

To do first:

1. **Released.** Their words: the project "must already be released in the form that should
   be signed". Publish the unsigned installer and zip (option A) as a GitHub Release, and let
   people use it for a while. SignPath also asks for "a certain verifiable reputation" for
   programs people download, without giving a number.
2. **Documented.** The release page and README describe what the program does.
3. **Multi-factor authentication** on GitHub for everyone with write access, and later on
   SignPath.
4. **Team roles.** Name the authors (who can commit), the reviewers (every outside change goes
   through a reviewed pull request) and the approvers (who approves each signing). One person
   can hold all three, but each must be named.
5. **"Code signing policy" section** on the README and on every release page. It must contain
   "Free code signing provided by SignPath.io, certificate by SignPath Foundation", the team
   roles and members, and a privacy statement. Our rule that nothing typed is stored or sent
   fits SignPath's default wording: "This program will not transfer any information to other
   networked systems unless specifically requested by the user or the person installing or
   operating it".
6. **Uninstaller** (the Inno Setup installer in section 9 provides one).
7. **No system change without warning.** "Mở khi đăng nhập" (section 5) is shown and can be
   unticked in the installer.
8. **Each release approved by hand** for signing. Product name and version are set in the
   build and are the same in every file of one release.

Risk: their rules forbid "hacking tools" and software that "circumvent[s] security measures".
A global keyboard hook that sends keystrokes is what a reviewer will look at hardest, though
the rules do not name keyloggers or input methods. The application must say plainly what the
hook is for, that typed text never leaves the computer (section 6), that there is no network
code (section 7), and link the source. If SignPath refuses, fall back to D (Certum).

## 9. Installer

| Format | For | Against |
|---|---|---|
| **Per-user installer (Inno Setup)** | No administrator prompt; installs to `%LOCALAPPDATA%\Programs\Happy Telex`; appears in Settings > Apps with an uninstaller; can close the running app and update it in place; free and widely used | One more build tool (it runs in GitHub Actions) |
| Portable zip | Simplest; nothing to install | Autostart breaks if the folder is moved; no uninstaller; users in Vietnam expect a setup file |
| MSI (WiX) | Company deployment | More complex, usually wants administrator rights |
| MSIX | Clean install and removal, Store-ready | Must be signed to install at all; redirects some file access; full-trust packaging for the hook |

Recommendation: a per-user Inno Setup installer (`HappyTelex-Setup-0.1.0.exe`) on GitHub
Releases, both the installer and the program signed, plus the same program as a zip for people
who prefer it. `winget` (the Windows package manager) can list the installer later at no cost.
Owner decision E.

## 10. Language and toolkit for the shell

| Option | For | Against |
|---|---|---|
| **Rust, with Microsoft's `windows` crate, plain Win32 tray and menu (recommended)** | Same language and build tool as the core; calls the core directly; memory-safe in the one place that sees every key (the D17 reason for Rust); one small program, no runtime to install; Microsoft maintains the Windows bindings | Win32 tray and menu code is wordy (the menu is small, so this is a few hundred lines); UI Automation from Rust is more verbose than from C# |
| C# / .NET 8 | Easiest tray, menu and UI Automation | The garbage collector can pause the hook thread and break the time limit (rule 6); needs the .NET runtime or a 60+ MB program; would need the core built as a DLL, a change to `core/Cargo.toml` |
| C++ | Natural fit for Win32 and UI Automation | Loses memory safety in the hook (D17 chose Rust over C++ for this reason) |
| Swift on Windows (reuse the Mac shell) | Could share `WordMirror`, `FocusGuard` and `KeyMap` as-is | Young Windows toolchain, no tray or hook libraries, larger program; most of the Mac shell is AppKit code that cannot be reused anyway |

Recommendation: Rust. The parts of the Mac shell that contain logic but no Mac calls
(`KeyMap`, `Injection`, `WordMirror`, `FocusGuard`, the excluded-list file format) are ported
with their tests. Moving them into a shared crate so both shells use one copy is possible
later, but it would change the Mac shell and is not part of this work.

Where the code lives: a new `windows/` folder, a Rust crate in the same Cargo workspace,
compiled only on Windows. CI gains a `windows-latest` job: core tests, the C smoke test, the
shell's unit tests, and building the installer. As on the Mac, CI can only build and run unit
tests; the hook itself needs a real Windows session.

## 11. What cannot be verified without a real Windows machine

CI can compile and run unit tests. Everything below needs the owner (or a tester) on a real
Windows 10 or 11 computer, ideally both, with a Vietnamese user's usual apps:

1. Typing and toggle in Notepad, Word, Chrome, Edge, and the Electron apps (Zalo, Slack,
   Claude, Signal, Messenger), also with fast overlapping keys (D39).
2. The Delete toggle after Enter and Tab in each app (which apps answer UI Automation, D36).
3. Password fields in Chrome, Edge and the Electron apps: does Happy Telex go passive?
4. Whether asking UI Automation slows down Chrome or Electron apps noticeably.
5. An app run as administrator (for example Task Manager): Happy Telex must not swallow keys.
6. Switching to the Microsoft Vietnamese Telex input method, Japanese, and the Vietnamese
   keyboard layout: Happy Telex must go passive in each.
7. UniKey or EVKey running at the same time: Happy Telex must pause.
8. Hook removal: leave the computer busy (heavy load), sleep and wake, lock and unlock; typing
   must keep working.
9. Windows 11 tray overflow, light and dark taskbar icons.
10. SmartScreen and Defender behaviour for an unsigned build, then for a signed one.
11. Touch-screen taps and pen input resetting the word.
12. Remote Desktop to a machine that also runs Happy Telex.

## 12. Decisions for the owner

| | Question | Recommendation |
|---|---|---|
| A | Language for the Windows shell | Rust (section 10) |
| B | When UniKey, EVKey or OpenKey is running | Pause and say so in the menu (rule 5) |
| C | Excluded apps saved as program file names (`Zalo.exe`), extending D37's "bundle ids only" | Yes |
| D | Code signing | Unsigned for own testing; SignPath Foundation (free) for public; Certum (about 50–100 EUR/yr) as fallback |
| E | Installer | Per-user Inno Setup installer plus a zip |
| F | Remote desktop and virtual machine programs on the built-in excluded list | Yes |
| G | Minimum Windows version | Windows 10 version 1809 and Windows 11, 64-bit |

After approval: a decision entry (D48) records these choices, SPEC section 6 is reworded so
each rule names both platforms (it now says "bundle ids", "event tap"), and follow-up issues
are opened for the build, each with a model label. Proposed split:

| Issue | Model | Content |
|---|---|---|
| P5-02 | sonnet | `windows/` crate, Windows CI job (core tests and C smoke test on Windows), empty tray app with the menu, version line, guide link, autostart |
| P5-03 | opus | Keyboard and mouse hooks, key classification, `SendInput`, boundary ordering, own-event marker, timing guard, watchdog (rules 1, 2, 6) |
| P5-04 | opus | UI Automation: focus tracking, password fields, the Delete-toggle check; port of `WordMirror` and `FocusGuard` (rules 1, 3, 7) |
| P5-05 | sonnet | Excluded apps by program name, administrator apps, layout and input-method detection, other Vietnamese typing programs (rules 4, 5) |
| P5-06 | sonnet | Learned-words and excluded-apps files, menu lists |
| P5-07 | sonnet | Installer, unsigned release workflow, Windows section in the guide and in `COMPATIBILITY.md` |
| P5-09 | sonnet | After P5-07 has been released and used: meet the SignPath conditions in section 8 (MFA, team roles, "Code signing policy" section), owner applies, then signing in CI with manual approval per release |
| P5-08 | haiku | Windows icons (light, dark, dimmed) from the existing Happy mark |
