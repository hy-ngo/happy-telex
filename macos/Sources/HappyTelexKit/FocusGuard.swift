/// What Accessibility says about the focused text field when Delete arrives.
/// Every field is optional: many apps (browsers until their accessibility
/// tree is on, Electron apps) answer nothing or only part of it.
public struct FocusSnapshot: Equatable {
    /// Length of the selection in UTF-16 units, if known.
    public var selectionLength: Int?
    /// The text right before the caret (as many UTF-16 units as asked), if
    /// the app answers.
    public var textBeforeCaret: String?

    public init(selectionLength: Int?, textBeforeCaret: String?) {
        self.selectionLength = selectionLength
        self.textBeforeCaret = textBeforeCaret
    }
}

/// Safety rule 1 for the Delete toggle after Enter and Tab (D32).
///
/// The toggle deletes the word and its boundary and retypes both. After
/// Enter or Tab that is only safe if the caret is still right after the
/// word the engine typed, in the same field: Tab can move focus to another
/// field (browsers then select all its text), and Enter can send a chat
/// message and leave an empty field. macOS gives no event for a focus move
/// inside a web page or an Electron app, so the shell asks Accessibility
/// when Delete arrives.
///
/// POLICY PENDING OWNER DECISION (see the PR): when Accessibility cannot
/// prove the caret is right after the word, the toggle is skipped
/// (`ht_reset`, then Delete is an ordinary delete). Nothing the engine did
/// not type is ever deleted.
public enum FocusGuard {
    /// True if the Delete toggle may run. `expected` is the word and its
    /// boundary as the shell typed them (`WordMirror`).
    public static func toggleAllowed(after: FocusSnapshot?, expected: String?) -> Bool {
        guard let after, let expected, !expected.isEmpty else { return false }
        // A selection means the first backspace would delete it, not the
        // boundary the engine typed.
        guard after.selectionLength == 0 else { return false }
        guard let tail = after.textBeforeCaret else { return false }
        // Compare as Unicode scalars: the engine typed NFC, and an app that
        // stored it differently is not one we can safely edit.
        return Array(tail.unicodeScalars) == Array(expected.unicodeScalars)
    }
}
