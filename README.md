# happyTelex

Vietnamese Telex typing for Mac, Windows and Android, with one mode and nothing to switch. Type Vietnamese and English freely; when a word is English, happyTelex keeps the English spelling.

```
tooi cos meeting   becomes   tôi có meeting
```

## Download

| | Where | Guide (Vietnamese) |
|---|---|---|
| **Mac** (macOS 12 or later) | [happyTelex.dmg](https://github.com/hy-ngo/happy-telex/releases/latest/download/happyTelex.dmg) | [docs/HUONG-DAN.md](docs/HUONG-DAN.md) |
| **Windows** 10 (1809 or later) and 11, being tested | "cho Windows" on the [Releases](https://github.com/hy-ngo/happy-telex/releases) page | [docs/HUONG-DAN.md](docs/HUONG-DAN.md#windows) |
| **Android** 8 or later, being tested | "cho Android" on the [Releases](https://github.com/hy-ngo/happy-telex/releases) page | [docs/ANDROID.md](docs/ANDROID.md) |

The apps are free and not checked by Apple, Microsoft or Google, so the first opening takes one extra step; the guides explain it.

## How it behaves

- Telex is always on. There is no Vietnamese/English mode and no switch hotkey.
- Vietnamese appears as you type. As soon as a word can be told to be English, the screen shows the keys you typed; when the word is finished (space, Enter or punctuation), the app checks it once more.
- A short list of words is valid in both languages (`last`/lát, `max`/mã). The words before them decide.
- If the app picks the wrong one, press Delete (Backspace) once right after the word and it switches. Do it twice for the same word and the app remembers your choice.
- On Mac and Android, a space fixes a word of five keys or more with one wrong neighbouring key (`reqyest`, request).
- Nothing you type is stored or sent anywhere. The apps save only your learned words, your excluded apps and, on Android, two keyboard switches.

## Tiếng Việt

happyTelex là bộ gõ tiếng Việt kiểu Telex cho máy Mac, Windows và Android. Gõ tiếng Việt và tiếng Anh cùng lúc, không cần chuyển chế độ. Cách cài đặt và sử dụng: [Mac và Windows](docs/HUONG-DAN.md), [Android](docs/ANDROID.md).

## For developers

- [CONTRIBUTING.md](CONTRIBUTING.md): rules, checks and releases.
- [docs/SPEC.md](docs/SPEC.md): the full behaviour, safety requirements, architecture and test gates.
- [docs/DECISIONS.md](docs/DECISIONS.md): why each rule exists and what was rejected.

```
core/            Rust engine: Telex, syllable validator, rules. No OS calls.
macos/           Swift menu bar app: event tap and text injection.
windows/         Rust tray app for Windows.
android/         Kotlin keyboard app for Android.
data/            The table of words valid in both languages.
tools/           Data generators and analysis scripts.
scripts/         Mac and Android build scripts.
assets/logo/     Source artwork.
docs/            Guides, spec and decision log.
```

## License

MIT. Word frequency data is CC BY-SA 4.0; see [NOTICE](NOTICE). No code is taken from OpenKey or Vikey.
