/// Inline autocomplete in browser address bars (D52).
///
/// While the user types in Chrome's address bar, Chrome fills in the rest of
/// a suggestion and selects it: typing `ho` shows `ho` followed by a selected
/// `w to add admin to a fb page`. A Delete then removes the selection, not
/// the letter before it, so a correction (one Delete, then `ô`) left an extra
/// letter: `hoo` gave "hoô", `car` gave "caả".
///
/// Fix: before a correction that deletes, the shell asks Accessibility for
/// the selection in the focused field. If a selection reaches the end of the
/// field, one more Delete goes first, to remove the suggestion. A selection
/// that does not reach the end, no answer, or any doubt changes nothing, so
/// a wrong answer can never make the shell delete a letter the user typed.
public enum AutocompleteGuard {
    /// Apps that show inline autocomplete in their address bar. Only for
    /// these does the shell ask Accessibility before a correction: the call
    /// costs time on every correction, and an app that does not answer would
    /// make every correction wait for the timeout.
    public static let browsers: Set<String> = [
        "com.google.Chrome",
        "com.google.Chrome.beta",
        "com.google.Chrome.dev",
        "com.google.Chrome.canary",
        "org.chromium.Chromium",
        "com.microsoft.edgemac",
        "com.brave.Browser",
        "company.thebrowser.Browser", // Arc
        "com.vivaldi.Vivaldi",
        "com.operasoftware.Opera",
        "com.apple.Safari",
        "org.mozilla.firefox",
    ]

    /// Whether to send one extra Delete before a correction.
    /// - Parameters:
    ///   - selectionStart: start of the selection, in UTF-16 units.
    ///   - selectionLength: length of the selection, in UTF-16 units.
    ///   - fieldLength: length of the whole field, in UTF-16 units.
    ///   Nil when the app does not answer.
    public static func clearSelectionFirst(selectionStart: Int?, selectionLength: Int?, fieldLength: Int?) -> Bool {
        guard let start = selectionStart, let length = selectionLength, let total = fieldLength,
              start >= 0, length > 0
        else { return false }
        return start + length == total
    }
}
