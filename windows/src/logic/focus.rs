//! What UI Automation says about the focused field, and when a Backspace
//! toggle is allowed (D36, D39, D40). Same rules as `FocusGuard` and
//! `FocusTracker` in `macos/Sources/HappyTelexKit`.

/// Identity of a focused element: its UI Automation runtime id.
pub type ElementId = Vec<i32>;

/// The focused field at one moment. None means the app did not answer.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct FocusSnapshot {
    pub element: Option<ElementId>,
    /// Whether text is selected.
    pub selected: Option<bool>,
    /// The text right before the caret, as many characters as asked or all
    /// there is, with line ends as `\n`.
    pub before_caret: Option<String>,
}

/// The toggle after Enter and Tab (D36): only when the same field still has
/// focus, nothing is selected and the text before the caret is exactly what
/// the shell typed. Any missing answer means no toggle.
pub fn toggle_allowed(
    before: Option<&ElementId>,
    after: Option<&FocusSnapshot>,
    expected: Option<&str>,
) -> bool {
    let (Some(before), Some(after), Some(expected)) = (before, after, expected) else {
        return false;
    };
    !expected.is_empty()
        && after.element.as_ref() == Some(before)
        && after.selected == Some(false)
        && after.before_caret.as_deref() == Some(expected)
}

/// The toggle after any other boundary, and its repeat (D40): not when the
/// app answers with other text or a selection; no answer means toggle.
pub fn toggle_allowed_after_boundary(
    snapshot: Option<&FocusSnapshot>,
    expected: Option<&str>,
) -> bool {
    let (Some(snapshot), Some(expected)) = (snapshot, expected) else {
        return true;
    };
    if expected.is_empty() {
        return true;
    }
    if snapshot.selected == Some(true) {
        return false;
    }
    match snapshot.before_caret.as_deref() {
        None | Some("") => true,
        Some(tail) => tail == expected,
    }
}

/// Windows and Chromium report focus again for the field that already has
/// it. Only a report naming a different element is a focus change (D39).
#[derive(Default)]
pub struct FocusTracker {
    current: Option<(isize, i32, i32)>,
}

impl FocusTracker {
    /// App switch: the next report counts.
    pub fn forget(&mut self) {
        self.current = None;
    }

    /// Focus was reported on (window, object id, child id). True when it
    /// really moved.
    pub fn report(&mut self, element: (isize, i32, i32)) -> bool {
        if self.current == Some(element) {
            return false;
        }
        self.current = Some(element);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snap(el: Option<i32>, selected: Option<bool>, tail: Option<&str>) -> FocusSnapshot {
        FocusSnapshot {
            element: el.map(|e| vec![e]),
            selected,
            before_caret: tail.map(String::from),
        }
    }

    #[test]
    fn after_enter_only_the_same_field_with_the_same_text() {
        let field = vec![1];
        let ok = |s: FocusSnapshot, e: Option<&str>| toggle_allowed(Some(&field), Some(&s), e);
        let last = Some("last\t");
        assert!(ok(snap(Some(1), Some(false), last), last));
        // Tab moved to another field, even one with the same text.
        assert!(!ok(snap(Some(2), Some(false), last), last));
        // Enter sent the message: same field, now empty or different.
        assert!(!ok(snap(Some(1), Some(false), Some("")), last));
        assert!(!ok(snap(Some(1), Some(false), Some("list\t")), last));
        // A selection, or any missing answer.
        assert!(!ok(snap(Some(1), Some(true), last), last));
        assert!(!ok(snap(None, Some(false), last), last));
        assert!(!ok(snap(Some(1), None, last), last));
        assert!(!ok(snap(Some(1), Some(false), None), last));
        assert!(!ok(snap(Some(1), Some(false), last), None));
        assert!(!ok(snap(Some(1), Some(false), Some("")), Some("")));
        assert!(!toggle_allowed(
            None,
            Some(&snap(Some(1), Some(false), last)),
            last
        ));
        assert!(!toggle_allowed(Some(&field), None, last));
        // Decomposed accents are not what the engine typed.
        assert!(!ok(
            snap(Some(1), Some(false), Some("la\u{301}t\t")),
            Some("lát\t")
        ));
    }

    #[test]
    fn after_space_no_answer_toggles_and_other_text_does_not() {
        let ok = |s: FocusSnapshot| toggle_allowed_after_boundary(Some(&s), Some("bus "));
        assert!(ok(snap(Some(1), Some(false), Some("bus "))));
        assert!(!ok(snap(Some(1), Some(false), Some("bú "))));
        assert!(!ok(snap(Some(1), Some(true), Some("bus "))));
        assert!(ok(snap(None, None, None)));
        assert!(ok(snap(Some(1), Some(false), Some(""))));
        assert!(toggle_allowed_after_boundary(None, Some("bus ")));
        assert!(toggle_allowed_after_boundary(
            Some(&snap(Some(1), Some(false), Some("x"))),
            None
        ));
    }

    #[test]
    fn a_repeated_report_is_not_a_focus_change() {
        let mut t = FocusTracker::default();
        assert!(t.report((1, -4, 7)));
        assert!(!t.report((1, -4, 7)));
        assert!(t.report((1, -4, 8)));
        assert!(t.report((1, -4, 7)));
        t.forget();
        assert!(t.report((1, -4, 7)));
    }
}
