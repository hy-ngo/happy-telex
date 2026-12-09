//! Happy Telex core engine.
//!
//! Pure state machine: no OS calls, no file access and no allocation on the
//! typing path (SPEC section 7). For that reason [`Action`] carries its text in
//! a fixed-capacity inline buffer ([`ActionText`]) instead of a `String`.

pub mod english;
mod english_data;
pub mod syllable;
pub mod telex;
pub mod tie;
mod tie_data;

/// Maximum number of bytes of replacement text in one action.
pub const MAX_ACTION_BYTES: usize = 64;

/// Fixed-capacity inline UTF-8 text. Copyable, never allocates.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ActionText {
    buf: [u8; MAX_ACTION_BYTES],
    len: usize,
}

impl ActionText {
    /// Empty text.
    pub const fn new() -> Self {
        ActionText {
            buf: [0; MAX_ACTION_BYTES],
            len: 0,
        }
    }

    /// Builds text from a string. Returns `None` if it does not fit.
    pub fn from_str_checked(s: &str) -> Option<Self> {
        let mut t = Self::new();
        if t.push_str(s) {
            Some(t)
        } else {
            None
        }
    }

    /// Appends a string. Returns `false` (and changes nothing) if it does not fit.
    pub fn push_str(&mut self, s: &str) -> bool {
        let b = s.as_bytes();
        if self.len + b.len() > MAX_ACTION_BYTES {
            return false;
        }
        self.buf[self.len..self.len + b.len()].copy_from_slice(b);
        self.len += b.len();
        true
    }

    /// Appends one char. Returns `false` if it does not fit.
    pub fn push_char(&mut self, c: char) -> bool {
        let mut tmp = [0u8; 4];
        self.push_str(c.encode_utf8(&mut tmp))
    }

    pub fn as_str(&self) -> &str {
        // Only whole UTF-8 strings are ever copied in, so this cannot fail.
        std::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl Default for ActionText {
    fn default() -> Self {
        Self::new()
    }
}

/// What the platform shell must do for one input event.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    /// Let the key through unchanged.
    PassThrough,
    /// Delete `backspaces` characters, then type `text`.
    Replace { backspaces: usize, text: ActionText },
}

/// The engine. No logic yet: every event passes through.
#[derive(Default, Debug)]
pub struct Engine {}

impl Engine {
    pub fn new() -> Self {
        Engine {}
    }

    /// A non-boundary key was typed.
    pub fn feed_key(&mut self, _c: char) -> Action {
        Action::PassThrough
    }

    /// A boundary key (space, punctuation, Enter) was typed.
    pub fn feed_boundary(&mut self, _c: char) -> Action {
        Action::PassThrough
    }

    /// The Delete (backspace) key was pressed.
    pub fn feed_delete(&mut self) -> Action {
        Action::PassThrough
    }

    /// Clear the word buffer (mouse click, shortcut, focus change, ...).
    pub fn reset(&mut self) -> Action {
        Action::PassThrough
    }
}

/// Applies an action to an output buffer, as a platform shell would.
/// `key` is the original key, used for pass-through.
pub fn apply_action(out: &mut String, action: Action, key: Option<char>) {
    match action {
        Action::PassThrough => {
            if let Some(c) = key {
                out.push(c);
            }
        }
        Action::Replace { backspaces, text } => {
            for _ in 0..backspaces {
                out.pop();
            }
            out.push_str(text.as_str());
        }
    }
}

/// Runs one line of raw keys through a fresh engine and returns the text.
/// Boundary keys are space and ASCII punctuation (other than letters/digits).
/// Used by the `ht` command-line runner. Not part of the typing path.
pub fn run_line(line: &str) -> String {
    let mut engine = Engine::new();
    let mut out = String::new();
    for c in line.chars() {
        let action = if c.is_alphanumeric() {
            engine.feed_key(c)
        } else {
            engine.feed_boundary(c)
        };
        apply_action(&mut out, action, Some(c));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_passes_through() {
        assert_eq!(Engine::new().feed_key('a'), Action::PassThrough);
    }

    #[test]
    fn boundary_and_delete_pass_through() {
        let mut e = Engine::new();
        assert_eq!(e.feed_boundary(' '), Action::PassThrough);
        assert_eq!(e.feed_delete(), Action::PassThrough);
    }

    #[test]
    fn reset_passes_through() {
        let mut e = Engine::new();
        e.feed_key('a');
        assert_eq!(e.reset(), Action::PassThrough);
        assert_eq!(e.feed_key('b'), Action::PassThrough);
    }

    #[test]
    fn action_text_roundtrip_and_capacity() {
        let t = ActionText::from_str_checked("đi").unwrap();
        assert_eq!(t.as_str(), "đi");
        assert!(ActionText::from_str_checked(&"a".repeat(MAX_ACTION_BYTES + 1)).is_none());
    }

    #[test]
    fn replace_applies_backspaces_then_text() {
        let mut out = String::from("abc");
        let text = ActionText::from_str_checked("xy").unwrap();
        apply_action(
            &mut out,
            Action::Replace {
                backspaces: 2,
                text,
            },
            None,
        );
        assert_eq!(out, "axy");
    }
}
