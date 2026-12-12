//! The shell's own copy of the current word as shown on screen, built only
//! from keys it passed and text it sent. Used before a Backspace toggle to
//! check that the text before the caret is still what the engine typed (D36,
//! D40). In memory only, at most one word and its boundary; never logged.
//!
//! Same behaviour as `WordMirror` in `macos/Sources/HappyTelexKit`.

use happy_telex_core::Action;

const MAX_CHARS: usize = 40;

pub struct WordMirror {
    word: Vec<char>,
    /// True while `word` is a decided word with its boundary that the shell
    /// can vouch for.
    vouched: bool,
    /// False once the mirror lost track (a delete past its start, an
    /// overlong word), until the next boundary or reset.
    valid: bool,
    /// True while `word` ends with the boundary of a decided word.
    after_boundary: bool,
}

impl Default for WordMirror {
    fn default() -> Self {
        WordMirror {
            word: Vec::with_capacity(MAX_CHARS),
            vouched: false,
            valid: true,
            after_boundary: false,
        }
    }
}

impl WordMirror {
    pub fn reset(&mut self) {
        self.word.clear();
        self.vouched = false;
        self.valid = true;
        self.after_boundary = false;
    }

    /// The word as shown, or None once the mirror lost track.
    pub fn word(&self) -> Option<String> {
        self.valid.then(|| self.word.iter().collect())
    }

    /// Letters of an undecided word are on screen.
    pub fn in_word(&self) -> bool {
        !self.valid || (!self.word.is_empty() && !self.after_boundary)
    }

    /// Word and boundary as shown, right after a boundary or a toggle.
    pub fn last_word_and_boundary(&self) -> Option<String> {
        self.vouched.then(|| self.word.iter().collect())
    }

    /// A key was handled. `typed` is what the key itself types (None for
    /// Backspace).
    pub fn apply(&mut self, action: &Action, typed: Option<char>) {
        self.vouched = false;
        let was_after_boundary = std::mem::take(&mut self.after_boundary);
        if was_after_boundary && typed.is_some() {
            self.word.clear();
            self.valid = true;
        }
        self.edit(action);
        let replaced = matches!(action, Action::Replace { .. });
        match typed {
            Some(c) if !replaced => self.append(c),
            None if !replaced => {
                // With no word, the Backspace removed text the mirror never
                // claimed; the next word is still tracked.
                if !self.word.is_empty() {
                    self.delete(1);
                }
            }
            None if was_after_boundary && self.valid && !self.word.is_empty() => {
                // A toggle: word and boundary were deleted and the other
                // form and the boundary typed (D13, D38).
                self.vouched = true;
                self.after_boundary = true;
            }
            _ => {}
        }
    }

    /// A boundary was handled; the boundary key reaches the app.
    pub fn apply_boundary(&mut self, action: &Action, boundary: char) {
        self.vouched = false;
        if std::mem::take(&mut self.after_boundary) {
            self.word.clear();
            self.valid = true;
        }
        self.edit(action);
        if self.valid && !self.word.is_empty() {
            self.append(boundary);
        }
        if self.valid && self.word.len() > 1 {
            self.vouched = true;
            self.after_boundary = true;
        } else {
            self.word.clear();
            self.valid = true;
        }
    }

    fn edit(&mut self, action: &Action) {
        if let Action::Replace { backspaces, text } | Action::ReplaceThenPass { backspaces, text } =
            action
        {
            self.delete(*backspaces);
            for c in text.as_str().chars() {
                self.append(c);
            }
        }
    }

    fn append(&mut self, c: char) {
        if self.word.len() < MAX_CHARS {
            self.word.push(c);
        } else {
            self.valid = false;
        }
    }

    fn delete(&mut self, n: usize) {
        if n > self.word.len() {
            self.valid = false;
            self.word.clear();
        } else {
            self.word.truncate(self.word.len() - n);
        }
    }
}
