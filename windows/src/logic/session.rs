//! One typing session: the engine, the word mirror and the safety checks of
//! SPEC 6, put together. Says what to do with each key; the Windows side
//! only reads keys and sends the result. Same flow as `Shell.handle` in
//! `macos/Sources/HappyTelex/Shell.swift`.

use super::focus::{self, ElementId, FocusSnapshot};
use super::injection::{self, Step};
use super::key_map::KeyInput;
use super::mirror::WordMirror;
use happy_telex_core::{Action, Engine, LearnedWord};
use std::panic::{catch_unwind, AssertUnwindSafe};

/// Questions about the focused field, answered by UI Automation. Each must
/// return within a short time limit; no answer is None or false.
pub trait Field {
    /// The focused element.
    fn focused(&mut self) -> Option<ElementId>;
    /// The focused element, its selection and the `tail` characters before
    /// the caret.
    fn snapshot(&mut self, tail: usize) -> Option<FocusSnapshot>;
    /// D52: is an autocomplete suggestion selected at the end of the field?
    /// False without asking in programs that have no inline autocomplete.
    fn suggestion_selected(&mut self) -> bool;
}

/// What to do with the user's key.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Outcome {
    /// Let it through untouched.
    Pass,
    /// Swallow it and send these, in order.
    Send(Vec<Step>),
}

#[derive(Default)]
pub struct Session {
    engine: Engine,
    mirror: WordMirror,
    /// Set by an Enter or Tab that ended a word: the next Backspace must
    /// pass the strict check (D36). Holds the field focused at that moment.
    strict_check: Option<Option<ElementId>>,
    /// Letters went past while happyTelex was passive: the rest of that word
    /// is not touched (SPEC 6, rule 1).
    skipping: bool,
}

impl Session {
    pub fn new(learned: &[LearnedWord]) -> Self {
        let mut s = Session::default();
        s.engine.load_learned(learned);
        s
    }

    /// Click, focus or app change: forget the word.
    pub fn reset(&mut self) {
        self.forget();
        self.skipping = false;
    }

    /// A key went past while happyTelex was passive (rules 3 to 5).
    pub fn passed_by(&mut self, input: KeyInput) {
        self.forget();
        match input {
            KeyInput::Key(_) => self.skipping = true,
            KeyInput::Delete | KeyInput::Ignore => {}
            _ => self.skipping = false,
        }
    }

    fn forget(&mut self) {
        self.run(Engine::reset);
        self.mirror.reset();
        self.strict_check = None;
    }

    /// Runs the engine. An engine bug lets the key through and forgets the
    /// word instead of stopping the app (D33).
    fn run(&mut self, f: impl FnOnce(&mut Engine) -> Action) -> Action {
        let engine = &mut self.engine;
        match catch_unwind(AssertUnwindSafe(|| f(engine))) {
            Ok(action) => action,
            Err(_) => {
                let _ = catch_unwind(AssertUnwindSafe(|| engine.reset()));
                Action::PassThrough
            }
        }
    }

    /// An undecided word is being typed.
    pub fn in_word(&self) -> bool {
        !self.skipping && self.mirror.in_word()
    }

    /// A letter typed while focus may or may not have left the field. It
    /// always passes: a correction could delete text in another field. If
    /// the word needed one here, the word is left as typed.
    pub fn letter_while_unsure(&mut self, c: char) {
        let input = KeyInput::Key(c);
        if self.skipping || self.mirror.last_word_and_boundary().is_some() {
            return self.passed_by(input);
        }
        match self.run(|e| e.feed_key(c)) {
            Action::PassThrough => self.mirror.apply(&Action::PassThrough, Some(c)),
            _ => self.passed_by(input),
        }
    }

    /// Handles one key-down.
    pub fn key(&mut self, input: KeyInput, field: &mut dyn Field) -> Outcome {
        if input == KeyInput::Ignore {
            return Outcome::Pass;
        }
        if self.skipping {
            self.passed_by(input);
            return Outcome::Pass;
        }
        let strict = self.strict_check.take();
        let action = match input {
            KeyInput::Ignore | KeyInput::Reset => {
                self.reset();
                return Outcome::Pass;
            }
            KeyInput::Key(c) => {
                let a = self.run(|e| e.feed_key(c));
                self.mirror.apply(&a, Some(c));
                a
            }
            KeyInput::Boundary(c) => {
                let a = self.run(|e| e.feed_boundary(c));
                self.mirror.apply_boundary(&a, c);
                if matches!(c, '\n' | '\t') && self.mirror.last_word_and_boundary().is_some() {
                    // D36: which field has focus, before the key moves it.
                    self.strict_check = Some(field.focused());
                } else if matches!(c, '\n' | '\t') {
                    self.strict_check = Some(None);
                }
                a
            }
            KeyInput::BoundaryThenReset(c) => {
                let a = self.run(|e| e.feed_boundary(c));
                let outcome = Self::outcome(&a, field);
                self.forget();
                return outcome;
            }
            KeyInput::Delete => {
                let expected = self.mirror.last_word_and_boundary();
                let snapshot = expected
                    .as_ref()
                    .and_then(|e| field.snapshot(e.chars().count()));
                if !Self::toggle_allowed(strict, expected.as_deref(), snapshot.as_ref()) {
                    self.forget();
                }
                // D71: a password never reaches the learned words.
                self.engine
                    .set_learning(focus::may_learn(snapshot.as_ref(), expected.as_deref()));
                let a = self.run(Engine::feed_delete);
                self.mirror.apply(&a, None);
                a
            }
        };
        Self::outcome(&action, field)
    }

    fn toggle_allowed(
        strict: Option<Option<ElementId>>,
        expected: Option<&str>,
        snapshot: Option<&FocusSnapshot>,
    ) -> bool {
        match strict {
            Some(before) => focus::toggle_allowed(before.as_ref(), snapshot, expected),
            None => focus::toggle_allowed_after_boundary(snapshot, expected),
        }
    }

    fn outcome(action: &Action, field: &mut dyn Field) -> Outcome {
        let deletes = matches!(
            action,
            Action::Replace { backspaces, .. } | Action::ReplaceThenPass { backspaces, .. }
                if *backspaces > 0
        );
        let clear = deletes && field.suggestion_selected();
        match action {
            Action::PassThrough => Outcome::Pass,
            _ => Outcome::Send(injection::plan(action, clear)),
        }
    }

    // Learned words (SPEC, Learning)

    pub fn learned(&self) -> &[LearnedWord] {
        self.engine.learned()
    }

    /// The whole list, once after learning changed it.
    pub fn learned_changed(&mut self) -> Option<Vec<LearnedWord>> {
        self.engine.learned_changed().map(<[_]>::to_vec)
    }

    /// Menu: forget one word.
    pub fn forget_learned(&mut self, word: &str) {
        let kept: Vec<LearnedWord> = self
            .learned()
            .iter()
            .filter(|w| w.word() != word)
            .copied()
            .collect();
        self.reset();
        self.engine.load_learned(&kept);
    }

    /// Menu: forget all words.
    pub fn clear_learned(&mut self) {
        self.reset();
        self.engine.load_learned(&[]);
    }
}

#[cfg(test)]
mod tests {
    use super::super::key_map::{classify, vk, Modifiers};
    use super::*;

    /// A fake text field that behaves like an app: one Backspace deletes one
    /// character, or the selection.
    #[derive(Default)]
    struct Screen {
        text: Vec<char>,
        selected: usize,
        id: i32,
        /// Answers UI Automation questions.
        answers: bool,
        /// Fills in and selects a suggestion after each typed letter (D52).
        suggests: bool,
        asks: usize,
        /// Is a password field.
        password: bool,
        /// Shows dots to UI Automation instead of its text.
        dots: bool,
    }

    impl Field for Screen {
        fn focused(&mut self) -> Option<ElementId> {
            self.asks += 1;
            self.answers.then(|| vec![self.id])
        }
        fn snapshot(&mut self, tail: usize) -> Option<FocusSnapshot> {
            self.asks += 1;
            self.answers.then(|| FocusSnapshot {
                element: Some(vec![self.id]),
                selected: Some(self.selected > 0),
                before_caret: Some(
                    self.text[self.text.len().saturating_sub(tail)..]
                        .iter()
                        .map(|c| if self.dots { '•' } else { *c })
                        .collect(),
                ),
                password: Some(self.password),
            })
        }
        fn suggestion_selected(&mut self) -> bool {
            self.suggests && self.selected > 0
        }
    }

    impl Screen {
        fn put(&mut self, c: char) {
            self.drop_selection();
            self.text.push(c);
        }
        fn drop_selection(&mut self) -> bool {
            let had = self.selected > 0;
            self.text.truncate(self.text.len() - self.selected);
            self.selected = 0;
            had
        }
        fn backspace(&mut self) {
            if !self.drop_selection() {
                self.text.pop();
            }
        }
        fn string(&self) -> String {
            self.text[..self.text.len() - self.selected]
                .iter()
                .collect()
        }
    }

    /// Types keys; `⌫` is Backspace.
    fn type_keys(keys: &str, s: &mut Session, screen: &mut Screen) {
        for c in keys.chars() {
            let key = match c {
                '⌫' => vk::BACK,
                ' ' => vk::SPACE,
                '\n' => vk::RETURN,
                '\t' => vk::TAB,
                _ => 0,
            };
            let outcome = s.key(classify(key, Modifiers::default(), Some(c)), screen);
            let original = |screen: &mut Screen| match c {
                '⌫' => screen.backspace(),
                _ => screen.put(c),
            };
            match outcome {
                Outcome::Pass => original(screen),
                Outcome::Send(steps) => {
                    for step in steps {
                        match step {
                            Step::Backspace => screen.backspace(),
                            Step::Text(t) => t.chars().for_each(|c| screen.put(c)),
                            Step::LastBoundaryKey(c) => screen.put(c),
                            Step::OriginalKey => original(screen),
                        }
                    }
                }
            }
            if screen.suggests && c.is_alphabetic() {
                screen.text.extend("xample.com".chars());
                screen.selected = 10;
            }
        }
    }

    fn answering() -> Screen {
        Screen {
            answers: true,
            ..Screen::default()
        }
    }

    fn typed(keys: &str) -> String {
        let mut screen = answering();
        type_keys(keys, &mut Session::default(), &mut screen);
        screen.string()
    }

    #[test]
    fn types_vietnamese_and_english() {
        assert_eq!(typed("tooi cos meeting "), "tôi có meeting ");
        assert_eq!(typed("ddi hocj\n"), "đi học\n");
        assert_eq!(typed("max@gmail.com "), "max@gmail.com ");
    }

    #[test]
    fn same_result_as_the_engine_alone() {
        // Every line of the engine's own corpus comes out the same here.
        let corpus = include_str!("../../../core/tests/corpus.tsv");
        let mut lines = 0;
        for line in corpus.lines().filter(|l| !l.starts_with('#')) {
            let Some(keys) = line.split('\t').next().filter(|k| !k.is_empty()) else {
                continue;
            };
            let mut screen = answering();
            type_keys(keys, &mut Session::default(), &mut screen);
            let mut want = String::new();
            let mut engine = Engine::new();
            for c in keys.chars() {
                let a = if c.is_alphanumeric() {
                    engine.feed_key(c)
                } else {
                    engine.feed_boundary(c)
                };
                happy_telex_core::apply_action(&mut want, a, Some(c));
            }
            assert_eq!(screen.string(), want, "{keys}");
            lines += 1;
        }
        assert!(lines > 100, "only {lines} corpus lines read");
    }

    #[test]
    fn a_password_field_gets_telex_and_teaches_nothing() {
        // An app that shows the text, one that shows dots, and one that
        // answers nothing.
        for (answers, dots, want) in [
            (true, false, "lát lát lát tôi "),
            (true, true, "lastlastlast tôi "),
            (false, false, "lát lát lát tôi "),
        ] {
            let mut s = Session::default();
            let mut screen = Screen {
                answers,
                dots,
                password: true,
                ..Screen::default()
            };
            type_keys("last ⌫last ⌫last ⌫", &mut s, &mut screen);
            let space = if dots { " " } else { "" };
            type_keys(&format!("{space}tooi "), &mut s, &mut screen);
            assert_eq!(screen.string(), want);
            assert!(s.learned().is_empty());
            assert_eq!(s.learned_changed(), None);
            // The same in an ordinary field afterwards: two toggles, not one.
            s.reset();
            let mut screen = answering();
            type_keys("last ⌫", &mut s, &mut screen);
            assert!(s.learned().is_empty());
            type_keys("last ⌫", &mut s, &mut screen);
            assert_eq!(s.learned().len(), 1);
        }
    }

    #[test]
    fn backspace_toggles_and_repeats() {
        assert_eq!(typed("last ⌫"), "lát ");
        assert_eq!(typed("last ⌫⌫"), "lát");
        assert_eq!(typed("last ⌫⌫ ⌫"), "last ");
    }

    #[test]
    fn toggle_after_enter_needs_an_answer() {
        assert_eq!(typed("last\n⌫"), "lát\n");
        let mut silent = Screen::default();
        type_keys("last\n⌫", &mut Session::default(), &mut silent);
        assert_eq!(silent.string(), "last");
    }

    #[test]
    fn no_toggle_after_tab_to_another_field() {
        let mut s = Session::default();
        let mut screen = answering();
        type_keys("last\t", &mut s, &mut screen);
        screen.id = 2;
        type_keys("⌫", &mut s, &mut screen);
        assert_eq!(screen.string(), "last");
    }

    #[test]
    fn no_toggle_after_enter_sent_a_message() {
        let mut s = Session::default();
        let mut screen = answering();
        type_keys("last\n", &mut s, &mut screen);
        screen.text.clear();
        type_keys("⌫", &mut s, &mut screen);
        assert_eq!(screen.string(), "");
    }

    #[test]
    fn shift_tab_decides_but_never_toggles() {
        let mut s = Session::default();
        let mut screen = answering();
        type_keys("last", &mut s, &mut screen);
        let out = s.key(KeyInput::BoundaryThenReset('\t'), &mut screen);
        assert!(matches!(&out, Outcome::Send(v) if v.last() == Some(&Step::OriginalKey)));
        assert_eq!(s.key(KeyInput::Delete, &mut screen), Outcome::Pass);
    }

    #[test]
    fn a_word_the_app_changed_is_not_toggled() {
        let mut s = Session::default();
        let mut screen = answering();
        type_keys("ddi bus ", &mut s, &mut screen);
        assert_eq!(screen.string(), "đi bus ");
        screen.text = "đi Bus ".chars().collect(); // Word's AutoCorrect
        type_keys("⌫", &mut s, &mut screen);
        assert_eq!(screen.string(), "đi Bus");
    }

    #[test]
    fn toggle_after_space_works_without_an_answer() {
        let mut screen = Screen::default();
        type_keys("last ⌫", &mut Session::default(), &mut screen);
        assert_eq!(screen.string(), "lát ");
    }

    #[test]
    fn the_app_is_not_asked_while_typing_letters() {
        let mut screen = answering();
        type_keys("tooi ddi hocj\n\n\n", &mut Session::default(), &mut screen);
        // Once, for the Enter that ended a word; not for empty Enters.
        assert_eq!(screen.asks, 1);
    }

    #[test]
    fn reset_forgets_the_word() {
        let mut s = Session::default();
        let mut screen = answering();
        type_keys("vie", &mut s, &mut screen);
        s.reset();
        // "t" starts a new word: nothing typed before it is rewritten.
        type_keys("etj ", &mut s, &mut screen);
        assert_eq!(screen.string(), "vieẹt ");
        type_keys("last ", &mut s, &mut screen);
        s.reset();
        type_keys("⌫", &mut s, &mut screen);
        assert_eq!(screen.string(), "vieẹt lát");
    }

    #[test]
    fn letters_typed_while_focus_is_unsure() {
        // Focus came back: the word goes on as if nothing happened.
        let (mut s, mut screen) = (Session::default(), answering());
        type_keys("h", &mut s, &mut screen);
        assert!(s.in_word());
        s.letter_while_unsure('o');
        screen.put('o');
        type_keys("om ", &mut s, &mut screen);
        assert_eq!(screen.string(), "hôm ");
        assert!(!s.in_word());

        // A letter that needs a correction passes; that word stays as typed
        // and the next one is normal.
        let (mut s, mut screen) = (Session::default(), answering());
        type_keys("ho", &mut s, &mut screen);
        s.letter_while_unsure('o');
        screen.put('o');
        assert!(!s.in_word());
        type_keys("m tooi ", &mut s, &mut screen);
        assert_eq!(screen.string(), "hoom tôi ");
    }

    #[test]
    fn a_word_begun_while_passive_is_left_alone() {
        let mut s = Session::default();
        let mut screen = answering();
        for c in "tie".chars() {
            s.passed_by(KeyInput::Key(c));
            screen.put(c);
        }
        type_keys("engs ", &mut s, &mut screen);
        assert_eq!(screen.string(), "tieengs ");
        type_keys("Vieetj ", &mut s, &mut screen);
        assert_eq!(screen.string(), "tieengs Việt ");
        // A click ends it too.
        s.passed_by(KeyInput::Key('a'));
        s.reset();
        type_keys("Vieetj", &mut s, &mut screen);
        assert_eq!(screen.string(), "tieengs Việt Việt");
    }

    #[test]
    fn address_bar_suggestion_does_not_eat_the_backspace() {
        for (keys, want) in [("hoom", "hôm"), ("car", "cả"), ("vieetj", "việt")] {
            let mut screen = Screen {
                suggests: true,
                ..Screen::default()
            };
            type_keys(keys, &mut Session::default(), &mut screen);
            assert_eq!(screen.string(), want);
        }
    }

    #[test]
    fn learning_is_reported_once_and_can_be_edited() {
        let mut s = Session::default();
        let mut screen = answering();
        assert!(s.learned_changed().is_none());
        type_keys("last ⌫. last ⌫", &mut s, &mut screen);
        let list = s.learned_changed().unwrap();
        assert_eq!(list.len(), 1);
        assert!(s.learned_changed().is_none());

        let mut again = Session::new(&list);
        let mut screen = answering();
        type_keys("last ", &mut again, &mut screen);
        assert_eq!(screen.string(), "lát ");
        again.forget_learned("last");
        assert!(again.learned().is_empty());

        let mut cleared = Session::new(&list);
        cleared.clear_learned();
        assert!(cleared.learned().is_empty());
    }
}
