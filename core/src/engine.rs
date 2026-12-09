//! Decision engine (SPEC section 4; DECISIONS D3, D4, D8 to D11, D15, D29,
//! D30).
//!
//! Feeds keys into a [`Word`], shows the Telex output while the word is being
//! typed, restores the raw keys early when the output can no longer become a
//! Vietnamese syllable, and applies rules 0 to 4 when a boundary key arrives.
//!
//! Safety invariant (SPEC section 6, rule 1): every backspace the engine asks
//! for removes a character the engine itself showed for the current word. The
//! engine never reaches into text it did not type since the last boundary,
//! reset or failed delete.
//!
//! Everything lives in fixed-size fields: no heap allocation, no OS calls.

use crate::english::{self, MAX_WORD_LEN};
use crate::syllable::{can_extend_to_syllable, is_valid_syllable, is_vietnamese_fragment};
use crate::telex::{Word, MAX_WORD_KEYS};
use crate::tie::{self, Reading, TieClass};
use crate::{Action, ActionText, MAX_ACTION_BYTES};

// A whole word, in the widest UTF-8 encoding, always fits in one action, so
// the "does not fit" fallback below is defensive only (D29).
const _: () = assert!(MAX_WORD_KEYS * 4 <= MAX_ACTION_BYTES);

/// What the screen shows for the current word and which rules still apply.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    /// The Telex output is shown; rules 1 to 4 run at the boundary.
    Telex,
    /// Two or more capitals (rule 0): Telex output is shown, but there is no
    /// early restore and no decision at the boundary.
    TelexNoDecide,
    /// The raw keys are shown and nothing is decided (rule 0: text right
    /// after `. _ - / @ (`, or a word containing a digit).
    Literal,
    /// Early restore happened: the raw keys are shown.
    Restored,
    /// The engine no longer knows what the screen shows for this word
    /// (more than 32 keys, or an edit that did not fit). Everything passes
    /// through until the next boundary or reset.
    Untracked,
}

/// Language of a certain word (SPEC section 2).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Lang {
    English,
    Vietnamese,
}

/// The engine: one word buffer plus sentence context.
#[derive(Clone, Copy, Debug)]
pub struct Engine {
    word: Word,
    mode: Mode,
    /// The current word started right after a gluing boundary.
    glued: bool,
    /// The last key was a boundary that glues the next word (`. _ - / @ (`).
    after_glue: bool,
    /// The nearest certain words in the current sentence, newest first.
    context: [Option<Lang>; 2],
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine {
    pub const fn new() -> Self {
        Engine {
            word: Word::new(),
            mode: Mode::Telex,
            glued: false,
            after_glue: false,
            context: [None, None],
        }
    }

    /// A non-boundary key (letter or digit) was typed.
    pub fn feed_key(&mut self, c: char) -> Action {
        if self.word.is_empty() {
            self.glued = self.after_glue;
            self.after_glue = false;
            self.mode = if self.glued {
                Mode::Literal
            } else {
                Mode::Telex
            };
        }
        match self.mode {
            Mode::Untracked => return Action::PassThrough,
            Mode::Literal | Mode::Restored => {
                if !self.word.push_key(c) {
                    self.mode = Mode::Untracked;
                }
                return Action::PassThrough;
            }
            Mode::Telex | Mode::TelexNoDecide => {}
        }

        let old = self.word.output();
        if !self.word.push_key(c) {
            // Over 32 keys: the word can no longer be restored exactly.
            self.mode = Mode::Untracked;
            return Action::PassThrough;
        }
        if c.is_numeric() {
            // Rule 0: a word with a digit is code or a number. Show exactly
            // what was typed and decide nothing.
            self.mode = Mode::Literal;
            let w = self.word;
            return self.show(old.as_chars(), w.raw(), c);
        }
        if self.mode == Mode::Telex && capitals(self.word.raw()) >= 2 {
            self.mode = Mode::TelexNoDecide;
        }
        let new = self.word.output();
        if self.mode == Mode::Telex && self.must_restore_early(new.as_chars()) {
            self.mode = Mode::Restored;
            let w = self.word;
            return self.show(old.as_chars(), w.raw(), c);
        }
        self.show(old.as_chars(), new.as_chars(), c)
    }

    /// A boundary key (space, Enter, Tab, punctuation) was typed. The shell
    /// holds the key back, applies the returned edit, then sends the key
    /// (SPEC section 6, rule 2).
    pub fn feed_boundary(&mut self, b: char) -> Action {
        let mut action = Action::PassThrough;
        let mut evidence = None;
        if !self.word.is_empty() {
            match self.mode {
                Mode::Telex => {
                    let (restore, ev) = self.decide(b);
                    evidence = ev;
                    if restore {
                        let out = self.word.output();
                        action = match edit(out.as_chars(), self.word.raw()) {
                            Some((0, text)) if text.is_empty() => Action::PassThrough,
                            Some((backspaces, text)) => {
                                Action::ReplaceThenPass { backspaces, text }
                            }
                            None => Action::PassThrough,
                        };
                    }
                }
                Mode::Restored => {
                    if is_english_chars(self.word.raw()) {
                        evidence = Some(Lang::English);
                    }
                }
                Mode::TelexNoDecide | Mode::Literal | Mode::Untracked => {}
            }
        }
        self.word.clear();
        self.mode = Mode::Telex;
        if let Some(lang) = evidence {
            self.context = [Some(lang), self.context[0]];
        }
        if ends_sentence(b) {
            self.context = [None, None];
        }
        self.after_glue = is_glue(b);
        action
    }

    /// The Delete (backspace) key was pressed. The returned action replaces
    /// the key: `PassThrough` lets the backspace delete one character.
    ///
    /// Mid-word, the word is rebuilt from its keys so Telex keeps working on
    /// what is left. Right after a boundary the key passes through (the
    /// Delete toggle is P1-07).
    pub fn feed_delete(&mut self) -> Action {
        if self.word.is_empty() {
            self.after_glue = false;
            return Action::PassThrough;
        }
        match self.mode {
            Mode::Untracked => Action::PassThrough,
            Mode::Literal => {
                let n = self.word.raw().len();
                self.word = word_from(self.word.raw(), n - 1, None);
                self.after_emptied();
                Action::PassThrough
            }
            Mode::Restored => self.delete_restored(),
            Mode::Telex | Mode::TelexNoDecide => self.delete_telex(),
        }
    }

    /// Forget the word and the sentence context (mouse click, arrow key,
    /// shortcut, paste, focus or app change; SPEC section 6, rule 1).
    pub fn reset(&mut self) -> Action {
        *self = Self::new();
        Action::PassThrough
    }

    // ----- typing -------------------------------------------------------

    /// Early restore (SPEC section 4, D3): the output can no longer become a
    /// syllable, rule 4c does not protect it, and the user did not escape a
    /// mark with a doubled key (an escape is kept for rule 4b, D30).
    fn must_restore_early(&self, out: &[char]) -> bool {
        !self.word.is_escaped() && !can_extend_to_syllable(out) && !is_vietnamese_fragment(out)
    }

    /// Changes the screen from `old` to `new` for typed key `key`.
    fn show(&mut self, old: &[char], new: &[char], key: char) -> Action {
        if new.len() == old.len() + 1 && new.starts_with(old) && new[old.len()] == key {
            return Action::PassThrough;
        }
        match edit(old, new) {
            Some((backspaces, text)) => Action::Replace { backspaces, text },
            None => {
                // Never emit partial text (D29). Let the key through and stop
                // touching this word.
                self.mode = Mode::Untracked;
                Action::PassThrough
            }
        }
    }

    // ----- delete -------------------------------------------------------

    /// Delete in a word that shows its Telex output: find the word whose
    /// output is the current output minus its last letter, by leaving out one
    /// key (the last such key). If none matches, forget the word: the engine
    /// then only touches keys typed after this point.
    fn delete_telex(&mut self) -> Action {
        let out = self.word.output();
        let out = out.as_chars();
        let raw = self.word.raw();
        if let Some((_, target)) = out.split_last() {
            for skip in (0..raw.len()).rev() {
                let w = word_from(raw, raw.len(), Some(skip));
                if w.output().as_chars() == target {
                    self.word = w;
                    self.after_emptied();
                    return Action::PassThrough;
                }
            }
        }
        self.word.clear();
        self.mode = Mode::Telex;
        self.after_glue = false;
        Action::PassThrough
    }

    /// Delete in an early-restored word: drop the last key. If what is left
    /// could still become a syllable, show its Telex output again, so a typo
    /// that caused the restore can be fixed with Delete (`vieetk`, Delete,
    /// gives viêt).
    fn delete_restored(&mut self) -> Action {
        let raw = self.word.raw();
        let n = raw.len();
        let w = word_from(raw, n - 1, None);
        let out = w.output();
        let back_to_telex = !w.is_empty()
            && !raw.iter().any(|c| c.is_numeric())
            && capitals(w.raw()) < 2
            && !w.is_escaped()
            && (can_extend_to_syllable(out.as_chars()) || is_vietnamese_fragment(out.as_chars()));
        if !back_to_telex {
            self.word = w;
            self.after_emptied();
            return Action::PassThrough;
        }
        // The screen shows all `n` raw keys; the Delete key is swallowed.
        match edit(raw, out.as_chars()) {
            Some((backspaces, text)) => {
                self.word = w;
                self.mode = Mode::Telex;
                Action::Replace { backspaces, text }
            }
            None => {
                self.word = w;
                self.after_emptied();
                Action::PassThrough
            }
        }
    }

    /// After a delete emptied the word, the next key starts a word in the
    /// same place, so it inherits the glue state.
    fn after_emptied(&mut self) {
        if self.word.is_empty() {
            self.after_glue = self.glued;
            self.mode = Mode::Telex;
        }
    }

    // ----- decision -----------------------------------------------------

    /// Rules 1 to 4 for a word ended by boundary `b`. Returns whether to
    /// restore the raw keys, and the word's evidence for later tie words.
    fn decide(&self, b: char) -> (bool, Option<Lang>) {
        let w = &self.word;
        let out = w.output();
        let out = out.as_chars();
        let raw = w.raw();
        let valid = is_valid_syllable(out);
        let raw_en = is_english_chars(raw);

        // Rule 1: Telex changed nothing. An English word counts as English
        // context, unless it is also an everyday Vietnamese word (`con`,
        // `hay`), which is no evidence for either language (D31).
        if w.output_equals_raw() {
            let ev = (raw_en && !(valid && is_common_vietnamese(raw))).then_some(Lang::English);
            return (false, ev);
        }
        // Rule 2: a valid syllable whose keys are not English.
        if valid && !raw_en {
            return (false, w.has_vietnamese_mark().then_some(Lang::Vietnamese));
        }
        // Rule 3: tie word. Never evidence.
        if valid {
            return (self.decide_tie(b) == Reading::English, None);
        }
        // Rule 4a: not a syllable, keys are English.
        if raw_en {
            return (true, Some(Lang::English));
        }
        // Rule 4b: doubled-key escape (`ass` gives `as`).
        if has_doubled_tone_key(raw) && is_english_chars(out) {
            return (false, None);
        }
        // Rule 4c: Vietnamese abbreviation or typo (`đc`).
        if is_vietnamese_fragment(out) {
            return (false, Some(Lang::Vietnamese));
        }
        // Rule 4d: names and unknown foreign words.
        (true, None)
    }

    /// Rule 3a to 3d for a tie word.
    fn decide_tie(&self, b: char) -> Reading {
        // 3a: split double or two tone keys.
        if !self.word.is_standard_typing() {
            return Reading::English;
        }
        // 3b: a boundary that is not whitespace or sentence punctuation.
        if !b.is_whitespace() && !is_sentence_punctuation(b) {
            return Reading::English;
        }
        // 3c: rare Vietnamese reading, or not in the table at all.
        let mut buf = [0u8; MAX_WORD_LEN];
        let entry = ascii_word(self.word.raw(), &mut buf).and_then(tie::lookup);
        let Some(entry) = entry else {
            return Reading::English;
        };
        if entry.class == TieClass::VietnameseRare {
            return Reading::English;
        }
        // 3d: both readings common; the nearest certain words decide.
        match self.context {
            [Some(Lang::Vietnamese), _] => Reading::Vietnamese,
            [Some(Lang::English), Some(Lang::English)] => Reading::English,
            _ => entry.default,
        }
    }
}

// ----- helpers ------------------------------------------------------------

/// The edit that turns `old` into `new`: backspaces for the differing tail of
/// `old`, then the tail of `new`. `None` if the text does not fit.
fn edit(old: &[char], new: &[char]) -> Option<(usize, ActionText)> {
    let common = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let mut text = ActionText::new();
    for &c in &new[common..] {
        if !text.push_char(c) {
            return None;
        }
    }
    Some((old.len() - common, text))
}

/// A word built from `raw[..len]`, leaving out the key at `skip`.
fn word_from(raw: &[char], len: usize, skip: Option<usize>) -> Word {
    let mut w = Word::new();
    for (i, &c) in raw[..len].iter().enumerate() {
        if Some(i) != skip {
            w.push_key(c);
        }
    }
    w
}

fn capitals(raw: &[char]) -> usize {
    raw.iter().filter(|c| c.is_uppercase()).count()
}

/// Writes `chars` into `buf` if they are all ASCII letters and fit.
fn ascii_word<'a>(chars: &[char], buf: &'a mut [u8; MAX_WORD_LEN]) -> Option<&'a str> {
    if chars.is_empty() || chars.len() > MAX_WORD_LEN {
        return None;
    }
    for (d, &c) in buf.iter_mut().zip(chars) {
        if !c.is_ascii_alphabetic() {
            return None;
        }
        *d = c as u8;
    }
    std::str::from_utf8(&buf[..chars.len()]).ok()
}

/// Unmarked Vietnamese syllables that are also English dictionary words and
/// are common in Vietnamese text. Typed as they are, they are no evidence for
/// either language (rule 3d, D31). Hand-picked for this project from the 130
/// dictionary words that are unmarked valid syllables. Sorted, lowercase.
const COMMON_VIETNAMESE: [&str; 53] = [
    "an", "ban", "bang", "bay", "bung", "cam", "can", "chi", "con", "do", "dung", "em", "gang",
    "gay", "ham", "hang", "hay", "hem", "hen", "ho", "hung", "in", "lay", "long", "lung", "ma",
    "may", "men", "mi", "nan", "nay", "no", "non", "pin", "qua", "quay", "rang", "ray", "run",
    "rung", "sang", "say", "so", "son", "song", "sum", "sung", "tan", "tang", "than", "tin", "to",
    "van",
];

fn is_common_vietnamese(raw: &[char]) -> bool {
    let mut buf = [0u8; MAX_WORD_LEN];
    let Some(word) = ascii_word(raw, &mut buf) else {
        return false;
    };
    let mut lower = [0u8; MAX_WORD_LEN];
    for (d, s) in lower.iter_mut().zip(word.bytes()) {
        *d = s.to_ascii_lowercase();
    }
    let key = &lower[..word.len()];
    COMMON_VIETNAMESE
        .binary_search_by(|w| w.as_bytes().cmp(key))
        .is_ok()
}

fn is_english_chars(chars: &[char]) -> bool {
    let mut buf = [0u8; MAX_WORD_LEN];
    ascii_word(chars, &mut buf).is_some_and(english::is_english)
}

/// Two identical tone keys in a row (`ss`, `ff`, `rr`, `xx`, `jj`), rule 4b.
fn has_doubled_tone_key(raw: &[char]) -> bool {
    raw.windows(2).any(|p| {
        let a = p[0].to_ascii_lowercase();
        a == p[1].to_ascii_lowercase() && matches!(a, 's' | 'f' | 'r' | 'x' | 'j')
    })
}

/// Punctuation that may end a clause or sentence (rule 3b, D30).
fn is_sentence_punctuation(b: char) -> bool {
    matches!(
        b,
        '.' | ',' | ';' | ':' | '!' | '?' | ')' | ']' | '}' | '"' | '”' | '…'
    )
}

/// Boundaries that end a sentence and clear the context (D30).
fn ends_sentence(b: char) -> bool {
    matches!(b, '.' | '!' | '?' | '…' | '\n' | '\r')
}

/// Boundaries after which a word typed with no space is code, a path, a URL
/// or an email (rule 0).
fn is_glue(b: char) -> bool {
    matches!(b, '.' | '_' | '-' | '/' | '@' | '(')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edit_never_emits_partial_text() {
        let old: [char; 0] = [];
        let long = ['ệ'; MAX_ACTION_BYTES / 3 + 1];
        assert!(edit(&old, &long).is_none());
        let fits = ['ệ'; MAX_ACTION_BYTES / 3];
        assert_eq!(edit(&old, &fits).unwrap().0, 0);
    }

    #[test]
    fn edit_keeps_the_common_prefix() {
        let old: Vec<char> = "mêti".chars().collect();
        let new: Vec<char> = "meeti".chars().collect();
        let (n, t) = edit(&old, &new).unwrap();
        assert_eq!(n, 3);
        assert_eq!(t.as_str(), "eeti");
    }

    #[test]
    fn common_vietnamese_list_is_sorted_english_and_unmarked_syllables() {
        assert!(COMMON_VIETNAMESE.windows(2).all(|p| p[0] < p[1]));
        for w in COMMON_VIETNAMESE {
            let c: Vec<char> = w.chars().collect();
            assert!(english::is_english(w), "{w}");
            assert!(is_valid_syllable(&c), "{w}");
            assert!(crate::telex::Word::from_keys(w).output_equals_raw(), "{w}");
        }
        let k = |s: &str| is_common_vietnamese(&s.chars().collect::<Vec<_>>());
        assert!(k("Con") && k("HAY") && !k("a") && !k("I") && !k("need"));
    }

    #[test]
    fn doubled_tone_key() {
        let k = |s: &str| has_doubled_tone_key(&s.chars().collect::<Vec<_>>());
        assert!(k("ass"));
        assert!(k("oFf"));
        assert!(!k("aaa"));
        assert!(!k("asas"));
    }
}
