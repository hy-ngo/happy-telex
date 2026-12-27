//! Happy Telex core engine.
//!
//! Pure state machine: no OS calls, no file access and no allocation on the
//! typing path (SPEC section 7). For that reason [`Action`] carries its text in
//! a fixed-capacity inline buffer ([`ActionText`]) instead of a `String`.

#[rustfmt::skip]
mod early_data;
mod engine;
pub mod english;
mod english_data;
#[allow(unsafe_code)]
pub mod ffi;
mod learn;
pub mod syllable;
pub mod telex;
pub mod tie;
mod tie_data;
mod typo;
#[rustfmt::skip]
mod typo_data;
mod used;
#[rustfmt::skip]
mod used_data;

pub use engine::{is_acronym, Engine};
pub use learn::{LearnedWord, MAX_LEARNED};
pub use tie::Reading;

/// Maximum number of bytes of replacement text in one action. A word holds at
/// most 32 keys and one letter takes at most 4 bytes in UTF-8, so a whole word
/// always fits (D29).
pub const MAX_ACTION_BYTES: usize = 128;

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
    /// Delete `backspaces` characters, then type `text`. The key itself is
    /// swallowed (its effect is part of `text`).
    Replace { backspaces: usize, text: ActionText },
    /// Delete `backspaces` characters, type `text`, then let the key through.
    /// Used for boundary keys: the correction must reach the app before the
    /// boundary key (SPEC section 6, rule 2).
    ReplaceThenPass { backspaces: usize, text: ActionText },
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
        Action::ReplaceThenPass { backspaces, text } => {
            for _ in 0..backspaces {
                out.pop();
            }
            out.push_str(text.as_str());
            if let Some(c) = key {
                out.push(c);
            }
        }
    }
}

/// Runs one line of raw keys through a fresh engine and returns the text.
/// Letters and digits are keys; every other character is a boundary, except
/// U+0008 (backspace), which is fed as the Delete key. The end of the line
/// is fed as Enter (a boundary), so the last word is decided too.
/// Used by the `ht` command-line runner. Not part of the typing path.
pub fn run_line(line: &str) -> String {
    run_line_with(Engine::new(), line)
}

/// [`run_line`] with typing slips fixed (D84), as the apps do.
pub fn run_line_fixing(line: &str) -> String {
    let mut engine = Engine::new();
    engine.set_fix_typos(true);
    run_line_with(engine, line)
}

/// [`run_line`] with the raw keys on screen until each boundary (D80). For the
/// test that the final text does not depend on what is shown.
pub fn run_line_keys_shown(line: &str) -> String {
    let mut engine = Engine::new();
    engine.set_live(false);
    run_line_with(engine, line)
}

fn run_line_with(mut engine: Engine, line: &str) -> String {
    let mut out = String::new();
    for c in line.chars() {
        if c == '\u{8}' {
            let action = engine.feed_delete();
            apply_action(&mut out, action, None);
            if action == Action::PassThrough {
                out.pop();
            }
            continue;
        }
        let action = if c.is_alphanumeric() {
            engine.feed_key(c)
        } else {
            engine.feed_boundary(c)
        };
        apply_action(&mut out, action, Some(c));
    }
    let action = engine.feed_boundary('\n');
    apply_action(&mut out, action, None);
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
