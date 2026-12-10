/// Decides whether an Accessibility "focused element changed" report is a
/// real focus change (SPEC 6, rule 1; D39).
///
/// Chromium and Electron apps (Signal, the Claude app, and likely Chrome,
/// Slack) send this notification again for the text field that already has
/// focus, for example when a search box shows new results while the user
/// types. Treating every report as a focus change made the shell forget the
/// word in the middle of typing: the Delete toggle and the English restore
/// stopped working there (issue #42).
///
/// Rule: a report counts as a focus change only when it names a different
/// element from the last report (compared with CFEqual through
/// `AnyHashable`). The first report after an app switch always counts.
/// Clicks, arrows, shortcuts and app switches still reset on their own.
public struct FocusTracker {
    private var current: AnyHashable?

    public init() {}

    /// Forget the last element (app switch): the next report counts.
    public mutating func forget() {
        current = nil
    }

    /// Accessibility reported `element` as focused. Returns true when focus
    /// really moved and the word must be forgotten.
    public mutating func report(_ element: AnyHashable) -> Bool {
        if let current, current == element { return false }
        current = element
        return true
    }
}
