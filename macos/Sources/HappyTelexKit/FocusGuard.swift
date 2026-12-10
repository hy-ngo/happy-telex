/// What Accessibility says about the focused text field at one moment.
/// Every field is optional: many apps (browsers until their accessibility
/// tree is on, Electron apps) answer nothing or only part of it.
public struct FocusSnapshot: Equatable {
    /// Identity of the focused element (the AXUIElement, compared with
    /// CFEqual), if the app answers.
    public var element: AnyHashable?
    /// Length of the selection in UTF-16 units, if known.
    public var selectionLength: Int?
    /// The text right before the caret (as many UTF-16 units as asked), if
    /// the app answers.
    public var textBeforeCaret: String?

    public init(element: AnyHashable?, selectionLength: Int?, textBeforeCaret: String?) {
        self.element = element
        self.selectionLength = selectionLength
        self.textBeforeCaret = textBeforeCaret
    }
}

/// The Delete toggle after Enter and Tab (D36, owner decision 2026-12-10).
///
/// The toggle deletes the word and its boundary and types both again. After
/// Enter or Tab that is only safe if the caret is still right after the word
/// the engine typed, in the same field: Tab can move focus to another field
/// (browsers then select all its text), and Enter can send a chat message and
/// leave the same field empty. macOS gives no event for a focus move inside a
/// web page or an Electron app, so the shell asks Accessibility.
///
/// Rule: the toggle runs only if the field focused when Delete arrives is the
/// one focused when Enter or Tab arrived, nothing is selected, and the text
/// right before the caret is exactly the word and boundary the shell typed.
/// Any missing answer or doubt means no toggle: the shell calls `ht_reset`
/// and Delete is an ordinary delete. Nothing the engine did not type is ever
/// deleted.
public enum FocusGuard {
    /// - Parameters:
    ///   - before: the focused element when the Enter or Tab key arrived.
    ///   - after: what Accessibility says when Delete arrives.
    ///   - expected: the word and boundary as the shell typed them
    ///     (`WordMirror.lastWordAndBoundary`).
    public static func toggleAllowed(before: AnyHashable?, after: FocusSnapshot?, expected: String?) -> Bool {
        guard let before, let after, let element = after.element, element == before else { return false }
        guard let expected, !expected.isEmpty else { return false }
        // A selection means the first backspace would delete it, not the
        // boundary the engine typed.
        guard after.selectionLength == 0 else { return false }
        guard let tail = after.textBeforeCaret else { return false }
        // Compare as Unicode scalars: the engine typed NFC, and an app that
        // stored it differently is not one we can safely edit.
        return Array(tail.unicodeScalars) == Array(expected.unicodeScalars)
    }
}
