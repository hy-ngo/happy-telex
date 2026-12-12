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
    /// Whether it is a password field.
    pub password: Option<bool>,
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
/// A no-break space counts as a space (D70): editable areas of web pages
/// keep a space at the end of a line that way.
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
        Some(tail) => same_text(tail, expected),
    }
}

/// D70: a no-break space counts as a space.
fn same_text(a: &str, b: &str) -> bool {
    let plain = |c| if c == '\u{a0}' { ' ' } else { c };
    a.chars().map(plain).eq(b.chars().map(plain))
}

/// Whether a toggle here may teach a word, which is then saved (D71). Only
/// when the app says that this is not a password field and shows the word
/// itself; a password field shows dots. No answer: nothing is learned.
pub fn may_learn(snapshot: Option<&FocusSnapshot>, expected: Option<&str>) -> bool {
    let (Some(snapshot), Some(expected)) = (snapshot, expected) else {
        return false;
    };
    snapshot.password == Some(false)
        && snapshot
            .before_caret
            .as_deref()
            .is_some_and(|tail| !tail.is_empty() && same_text(tail, expected))
}

/// A focused element as Windows reports it: window, object id, child id.
pub type Reported = (isize, i32, i32);

/// What a focus report means for the word being typed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FocusChange {
    /// The field that already has focus, reported again (D39).
    Same,
    /// Focus is in another field: forget the word.
    Moved,
    /// Focus went somewhere else just now. It may come straight back, so
    /// what happens to the word is decided by the next key
    /// ([`FocusTracker::gone`]).
    Left,
    /// Focus came straight back: keep the word.
    Back,
}

/// How quickly focus must return to count as [`FocusChange::Back`].
const BACK_MS: u32 = 150;

/// Follows focus inside the app in front (SPEC 6, rule 1). Chromium repeats
/// the report for the focused field (D39), and Edge moves focus away and
/// back within 30 ms when the address bar first shows its suggestions (D69).
#[derive(Default)]
pub struct FocusTracker {
    field: Option<Reported>,
    /// Where focus went, and when it left `field`.
    away: Option<(Reported, u32)>,
}

impl FocusTracker {
    /// App switch: the next report counts.
    pub fn forget(&mut self) {
        *self = FocusTracker::default();
    }

    /// Focus has left the field the word was typed in.
    pub fn is_away(&self) -> bool {
        self.away.is_some()
    }

    /// Focus was reported on `element` at tick `now`. `may_return` is true in
    /// programs whose address bar sends focus away and back; elsewhere a
    /// field that focus returns to may hold other text by then.
    pub fn report(&mut self, element: Reported, now: u32, may_return: bool) -> FocusChange {
        match self.away {
            None if self.field == Some(element) => FocusChange::Same,
            None if self.field.is_none() => {
                self.field = Some(element);
                FocusChange::Moved
            }
            None => {
                self.away = Some((element, now));
                FocusChange::Left
            }
            Some((_, left)) if self.field == Some(element) => {
                self.away = None;
                if may_return && now.wrapping_sub(left) <= BACK_MS {
                    FocusChange::Back
                } else {
                    FocusChange::Moved
                }
            }
            Some((to, _)) if to == element => FocusChange::Same,
            Some((_, left)) => {
                self.away = Some((element, left));
                FocusChange::Left
            }
        }
    }

    /// A key arrived at tick `now`. True when focus is no longer where the
    /// word was typed: the word must be forgotten. With `may_return`, focus
    /// that left a moment ago may still come straight back; the answer is
    /// then false and [`FocusTracker::is_away`] stays true.
    pub fn gone(&mut self, now: u32, may_return: bool) -> bool {
        match self.away {
            Some((_, left)) if may_return && now.wrapping_sub(left) <= BACK_MS => false,
            Some((element, _)) => {
                self.field = Some(element);
                self.away = None;
                true
            }
            None => false,
        }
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
            password: Some(false),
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
    fn a_no_break_space_after_the_word_is_a_space() {
        let ok = |tail: &str| {
            toggle_allowed_after_boundary(
                Some(&snap(Some(1), Some(false), Some(tail))),
                Some("bus "),
            )
        };
        assert!(ok("bus\u{a0}"));
        assert!(!ok("bú\u{a0}"));
        assert!(!ok("us\u{a0}\u{a0}"));
        assert!(!ok("bus\u{2003}"));
    }

    #[test]
    fn only_a_field_known_not_to_be_a_password_teaches() {
        let known = snap(Some(1), Some(false), Some("bus "));
        let ok = |s: &FocusSnapshot| may_learn(Some(s), Some("bus "));
        assert!(ok(&known));
        assert!(ok(&snap(Some(1), Some(false), Some("bus\u{a0}"))));
        for password in [Some(true), None] {
            assert!(!ok(&FocusSnapshot {
                password,
                ..known.clone()
            }));
        }
        assert!(!ok(&snap(Some(1), Some(false), Some("••••"))));
        assert!(!ok(&snap(Some(1), Some(false), Some(""))));
        assert!(!ok(&snap(Some(1), Some(false), None)));
        assert!(!may_learn(None, Some("bus ")));
        assert!(!may_learn(Some(&known), None));
    }

    const A: Reported = (1, -4, 7);
    const B: Reported = (1, -4, 8);
    const C: Reported = (1, -4, 9);

    #[test]
    fn a_repeated_report_is_not_a_focus_change() {
        let mut t = FocusTracker::default();
        assert_eq!(t.report(A, 0, true), FocusChange::Moved);
        assert_eq!(t.report(A, 10, true), FocusChange::Same);
        assert!(!t.gone(600, false));
        t.forget();
        assert_eq!(t.report(A, 20, true), FocusChange::Moved);
    }

    #[test]
    fn a_key_after_focus_moved_forgets_the_word() {
        let mut t = FocusTracker::default();
        t.report(A, 0, true);
        assert_eq!(t.report(B, 10, true), FocusChange::Left);
        assert_eq!(t.report(B, 12, true), FocusChange::Same);
        assert!(t.is_away());
        assert!(t.gone(600, false));
        assert!(!t.is_away());
        assert!(!t.gone(600, false));
        assert_eq!(t.report(B, 500, true), FocusChange::Same);
        // Typed elsewhere in between: coming back is a move like any other.
        assert_eq!(t.report(A, 510, true), FocusChange::Left);
        assert!(t.gone(600, false));
    }

    #[test]
    fn focus_that_comes_straight_back_keeps_the_word() {
        let mut t = FocusTracker::default();
        t.report(A, 1000, true);
        assert_eq!(t.report(B, 2000, true), FocusChange::Left);
        assert_eq!(t.report(C, 2010, true), FocusChange::Left);
        assert_eq!(t.report(A, 2031, true), FocusChange::Back);
        assert!(!t.gone(600, false));
        // Not straight back.
        t.report(B, 3000, true);
        assert_eq!(t.report(A, 3151, true), FocusChange::Moved);
    }

    #[test]
    fn a_key_while_focus_may_still_return_decides_nothing() {
        let mut t = FocusTracker::default();
        t.report(A, 1000, true);
        t.report(B, 2000, true);
        assert!(!t.gone(2024, true));
        assert!(t.is_away());
        assert_eq!(t.report(A, 2031, true), FocusChange::Back);
        // It did not return.
        t.report(B, 3000, true);
        assert!(!t.gone(3150, true));
        assert!(t.gone(3151, true));
        assert_eq!(t.report(B, 3160, true), FocusChange::Same);
    }

    #[test]
    fn elsewhere_a_quick_return_is_a_new_field() {
        let mut t = FocusTracker::default();
        t.report(A, 1000, false);
        assert_eq!(t.report(B, 2000, false), FocusChange::Left);
        assert_eq!(t.report(A, 2050, false), FocusChange::Moved);
        assert!(!t.is_away());
    }
}
