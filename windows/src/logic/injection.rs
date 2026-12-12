//! Turns an engine action into the key events to send (SPEC 6, rule 2).

use happy_telex_core::Action;

/// One thing the shell sends, in order.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Step {
    /// One Backspace press.
    Backspace,
    /// This text as Unicode characters, one press per character.
    Text(String),
    /// The Enter or Tab key that ended the previous word, with its Shift
    /// state (a typed `\n` is not the same as the Enter key).
    LastBoundaryKey(char),
    /// The key the user just pressed, after everything above.
    OriginalKey,
}

/// The events for an action; empty for pass-through.
///
/// `clear_selection_first` (D52) adds one Backspace before a correction that
/// deletes, to remove an autocomplete suggestion the app has selected.
pub fn plan(action: &Action, clear_selection_first: bool) -> Vec<Step> {
    let (backspaces, text, pass) = match action {
        Action::PassThrough => return Vec::new(),
        Action::Replace { backspaces, text } => (*backspaces, text, false),
        Action::ReplaceThenPass { backspaces, text } => (*backspaces, text, true),
    };
    let extra = usize::from(clear_selection_first && backspaces > 0);
    let mut steps = vec![Step::Backspace; backspaces + extra];
    let mut run = String::new();
    for c in text.as_str().chars() {
        if c == '\n' || c == '\t' {
            if !run.is_empty() {
                steps.push(Step::Text(std::mem::take(&mut run)));
            }
            steps.push(Step::LastBoundaryKey(c));
        } else {
            run.push(c);
        }
    }
    if !run.is_empty() {
        steps.push(Step::Text(run));
    }
    if pass {
        steps.push(Step::OriginalKey);
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;
    use happy_telex_core::ActionText;

    fn text(s: &str) -> ActionText {
        ActionText::from_str_checked(s).unwrap()
    }

    #[test]
    fn order_is_backspaces_text_then_the_key() {
        let a = Action::ReplaceThenPass {
            backspaces: 2,
            text: text("ab"),
        };
        assert_eq!(
            plan(&a, false),
            [
                Step::Backspace,
                Step::Backspace,
                Step::Text("ab".into()),
                Step::OriginalKey
            ]
        );
        assert_eq!(plan(&Action::PassThrough, true), []);
        let r = Action::Replace {
            backspaces: 1,
            text: text("ô"),
        };
        assert_eq!(plan(&r, false), [Step::Backspace, Step::Text("ô".into())]);
    }

    #[test]
    fn enter_and_tab_inside_text_become_real_keys() {
        let a = Action::Replace {
            backspaces: 1,
            text: text("át\n"),
        };
        assert_eq!(
            plan(&a, false),
            [
                Step::Backspace,
                Step::Text("át".into()),
                Step::LastBoundaryKey('\n')
            ]
        );
    }

    #[test]
    fn a_suggestion_costs_one_more_backspace_only_when_deleting() {
        let a = Action::Replace {
            backspaces: 1,
            text: text("ô"),
        };
        assert_eq!(plan(&a, true).len(), 3);
        let types_only = Action::Replace {
            backspaces: 0,
            text: text("ư"),
        };
        assert_eq!(plan(&types_only, true), [Step::Text("ư".into())]);
    }
}
