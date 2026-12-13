/// What Accessibility says about the focused text field at one moment.
/// Every field is optional: many apps (browsers until their accessibility
/// tree is on, Electron apps) answer nothing or only part of it.
public struct FocusSnapshot: Equatable {
    /// Identity of the focused element (the AXUIElement, compared with
    /// CFEqual), if the app answers.
    public var element: AnyHashable?
    /// Length of the selection in UTF-16 units, if known.
    public var selectionLength: Int?
    /// The text right before the caret (as many UTF-16 units as asked, or
    /// all of it when there is less), if the app answers.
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
        return tail.unicodeScalars.elementsEqual(expected.unicodeScalars)
    }

    /// The Delete toggle after any other boundary, and its repeat after
    /// Space (D40, owner decision 2026-12-10: "check, and toggle when unsure").
    ///
    /// macOS autocorrect (TextEdit, Notes, Safari) can change a word right
    /// after Happy Telex typed it: `bus` restored at the Space became "bú".
    /// The toggle then deleted what it believed was on screen and took a
    /// letter it did not type. So before a toggle the shell asks
    /// Accessibility for the text before the caret:
    /// - the app answers and the text is exactly the word and boundary the
    ///   shell typed (a no-break space counts as a space, D72): toggle;
    /// - the app answers with other text, or something is selected: no
    ///   toggle, Delete is an ordinary delete;
    /// - the app gives no answer (many Chromium and Electron fields), or the
    ///   shell lost track of the word: toggle, as before D40.
    ///
    /// - Parameters:
    ///   - snapshot: what Accessibility says when Delete arrives, nil if
    ///     the app answered nothing.
    ///   - expected: `WordMirror.lastWordAndBoundary`.
    public static func toggleAllowedAfterBoundary(snapshot: FocusSnapshot?, expected: String?) -> Bool {
        guard let expected, !expected.isEmpty, let snapshot else { return true }
        if let selection = snapshot.selectionLength, selection != 0 { return false }
        // No text, or an empty one (some fields report the caret at 0 with
        // no text at all): no answer. Deleting in an empty field cannot
        // take anything the shell did not type.
        guard let tail = snapshot.textBeforeCaret, !tail.isEmpty else { return true }
        return tail.unicodeScalars.elementsEqual(expected.unicodeScalars) { plainSpace($0) == plainSpace($1) }
    }

    /// D72: editable areas of web pages keep a space at the end of a line as
    /// a no-break space. It looks the same and one Delete removes it.
    private static func plainSpace(_ c: Unicode.Scalar) -> Unicode.Scalar {
        c == "\u{A0}" ? " " : c
    }
}
