/// How one key-down event is handed to the engine (SPEC 6, rule 1).
public enum KeyInput: Equatable {
    /// A letter or digit: `ht_feed_key`.
    case key(Unicode.Scalar)
    /// Space, punctuation, Enter (`\n`), Tab (`\t`): `ht_feed_boundary`.
    case boundary(Unicode.Scalar)
    /// A boundary after which the text may be gone or the cursor elsewhere:
    /// Shift+Tab (D36) and Cmd+Enter, which sends in many apps (D81). Decide
    /// the word, then reset so nothing after it can touch it (no Delete
    /// toggle; owner decisions).
    case boundaryThenReset(Unicode.Scalar)
    /// The Delete (backspace) key: `ht_feed_delete`.
    case delete
    /// Cursor movement, shortcut, unknown key: `ht_reset`, key passes.
    case reset
}

/// Modifier keys held with a key, independent of CoreGraphics.
public struct Modifiers: OptionSet, Equatable {
    public let rawValue: UInt8
    public init(rawValue: UInt8) { self.rawValue = rawValue }
    public static let shift = Modifiers(rawValue: 1 << 0)
    public static let control = Modifiers(rawValue: 1 << 1)
    public static let option = Modifiers(rawValue: 1 << 2)
    public static let command = Modifiers(rawValue: 1 << 3)
}

/// Virtual key codes (ANSI layout positions; the same on every layout).
public enum KeyCode {
    public static let returnKey: UInt16 = 36
    public static let tab: UInt16 = 48
    public static let space: UInt16 = 49
    public static let delete: UInt16 = 51
    public static let escape: UInt16 = 53
    public static let keypadEnter: UInt16 = 76
    public static let help: UInt16 = 114
    public static let home: UInt16 = 115
    public static let pageUp: UInt16 = 116
    public static let forwardDelete: UInt16 = 117
    public static let end: UInt16 = 119
    public static let pageDown: UInt16 = 121
    public static let left: UInt16 = 123
    public static let right: UInt16 = 124
    public static let down: UInt16 = 125
    public static let up: UInt16 = 126
}

/// The virtual key code put on each synthetic letter (D39).
///
/// The letter itself travels as the event's Unicode text; the key code only
/// has to look like an ordinary letter key. It used to be always 0, the `A`
/// key. When the user was still holding the real `A` key (fast typing: `a`
/// then `f` pressed before `a` is released), the app received a second
/// key-down for a key it believed was already down, and in the Claude app
/// (Electron) the corrected letter was lost: `vaf` gave "v", `nawng` "nng"
/// (issue #42). So the shell picks a letter key that is not held down now.
public enum InjectedKey {
    /// Letter keys used for synthetic text, in order of preference:
    /// A, Q, Z (ANSI positions).
    public static let candidates: [UInt16] = [0, 12, 6]

    /// The first candidate that is not held down. If all are held (unlikely),
    /// the last one.
    public static func code(isDown: (UInt16) -> Bool) -> UInt16 {
        for c in candidates where !isDown(c) { return c }
        return candidates[candidates.count - 1]
    }
}

public enum KeyMap {
    /// Keys that move the cursor or edit outside the word.
    static let cursorKeys: Set<UInt16> = [
        KeyCode.escape, KeyCode.help, KeyCode.home, KeyCode.pageUp,
        KeyCode.forwardDelete, KeyCode.end, KeyCode.pageDown,
        KeyCode.left, KeyCode.right, KeyCode.down, KeyCode.up,
    ]

    /// Classifies a key-down. `text` is what the key types under the current
    /// layout and Shift state (`CGEvent.keyboardGetUnicodeString`).
    public static func classify(keyCode: UInt16, modifiers: Modifiers, text: String) -> KeyInput {
        // Cmd+Enter sends the message in many apps: correct the last word
        // first (D81). With Shift too; not with Ctrl or Option.
        if keyCode == KeyCode.returnKey || keyCode == KeyCode.keypadEnter,
           modifiers.contains(.command), modifiers.isDisjoint(with: [.control, .option]) {
            return .boundaryThenReset("\n")
        }
        // Any other Cmd, Ctrl or Option combination is a shortcut (paste, undo,
        // word jump, Option+Delete) or a special character: forget the word.
        if !modifiers.isDisjoint(with: [.command, .control, .option]) {
            return .reset
        }
        switch keyCode {
        case KeyCode.delete:
            return .delete
        case KeyCode.returnKey, KeyCode.keypadEnter:
            return .boundary("\n")
        case KeyCode.tab:
            return modifiers.contains(.shift) ? .boundaryThenReset("\t") : .boundary("\t")
        case KeyCode.space:
            return .boundary(" ")
        case _ where cursorKeys.contains(keyCode):
            return .reset
        default:
            break
        }
        // Exactly one Unicode scalar, or we do not know what the key does.
        var it = text.unicodeScalars.makeIterator()
        guard let s = it.next(), it.next() == nil else { return .reset }
        if s.properties.isAlphabetic || s.properties.numericType != nil {
            return .key(s)
        }
        // Control characters (function keys, odd keypads) are not text.
        if s.value < 0x20 || s.value == 0x7F || (0x80..<0xA0).contains(s.value) {
            return .reset
        }
        // Private-use scalars are what AppKit reports for function keys.
        if (0xF700...0xF8FF).contains(s.value) {
            return .reset
        }
        return .boundary(s)
    }
}
