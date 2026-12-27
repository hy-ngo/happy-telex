# Happy Telex

Vietnamese Telex typing for Mac with one mode and nothing to switch. Type Vietnamese and English freely; when a word is English, Happy Telex puts the English spelling back.

```
tooi cos meeting   becomes   tôi có meeting
```

Status: the engine and the macOS app work and are in daily use. Download for Mac: [happyTelex.dmg](https://github.com/hy-ngo/happy-telex/releases/latest/download/happyTelex.dmg), free and not notarized by Apple, so the first opening takes one extra step: [how to install, in Vietnamese](docs/HUONG-DAN.md). To build it yourself: [docs/INSTALL.md](docs/INSTALL.md).

## How it behaves

- Telex is always on. There is no Vietnamese/English mode and no switch hotkey.
- Vietnamese appears as you type. As soon as a word can be told to be English, the screen shows the keys you typed; when the word is finished (space, Enter or punctuation), the app checks it once more.
- A short list of words is valid in both languages (`last`/lát, `max`/mã). The words before them decide.
- If the app picks the wrong one, press Delete (Backspace) once right after the word and it switches. Do it twice for the same word and the app remembers your choice.
- Nothing you type is stored or sent anywhere. The only saved data is your list of learned words and your list of excluded apps.

## Hướng dẫn tiếng Việt

happyTelex là bộ gõ tiếng Việt kiểu Telex cho máy Mac. Gõ tiếng Việt và tiếng Anh tự nhiên, không cần chuyển chế độ. Cách cài đặt, cấp quyền Trợ năng, dùng phím Delete để sửa, và các giới hạn hiện tại được viết trong [docs/HUONG-DAN.md](docs/HUONG-DAN.md).

Bản Windows (đang thử nghiệm, chưa phát hành): xem mục Windows trong [docs/HUONG-DAN.md](docs/HUONG-DAN.md#windows).

Bản Android (bàn phím, bản thử đầu tiên): cách tải file .apk, cài và bật bàn phím được viết trong [docs/ANDROID.md](docs/ANDROID.md).

## Documents

- [docs/SPEC.md](docs/SPEC.md): the full behaviour, rules, safety requirements, architecture and test gates.
- [docs/DECISIONS.md](docs/DECISIONS.md): why each rule exists and what was rejected.
- [CLAUDE.md](CLAUDE.md): working instructions for Claude Code.

## Layout

```
core/            Rust engine: Telex, syllable validator, rules. No OS calls.
macos/           Swift menu bar app: event tap and text injection.
windows/         Rust tray app for Windows (first version, docs/WINDOWS.md).
android/         Kotlin keyboard app for Android (first version, docs/ANDROID.md).
tools/           Data generators and analysis scripts.
assets/logo/     Source artwork.
docs/            Spec and decision log.
```

## License

MIT. No code is taken from OpenKey or Vikey.
