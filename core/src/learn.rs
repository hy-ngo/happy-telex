//! Learned word preferences (SPEC section 4, Learning; DECISIONS D14, D32).
//!
//! When the user toggles the same tie word twice towards the same form with
//! the Delete toggle, the engine remembers that form as the word's default.
//! The list of learned words is the only typing data the app ever stores; the
//! engine keeps it in fixed-size memory and hands it to the platform shell,
//! which saves it to disk. The engine itself does no I/O.
//!
//! Everything is fixed-size: no heap allocation.

use crate::english::MAX_WORD_LEN;
use crate::tie::{self, Reading, TieClass};

/// How many learned words the engine holds. There are about 450 English words
/// whose standard Telex typing is a valid syllable, so this is room for all
/// of them.
pub const MAX_LEARNED: usize = 512;

/// How many words with one toggle (not yet learned) the engine remembers.
/// When it is full, the oldest is forgotten.
const MAX_PENDING: usize = 8;

/// One learned word: the English word (lowercase raw keys) and the form the
/// user prefers when context does not decide.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LearnedWord {
    word: [u8; MAX_WORD_LEN],
    len: u8,
    reading: Reading,
}

impl LearnedWord {
    /// A learned word. `word` must be 1 to 32 ASCII letters; it is stored in
    /// lowercase. Returns `None` otherwise.
    pub fn new(word: &str, reading: Reading) -> Option<Self> {
        let key = Key::from_bytes(word.as_bytes())?;
        Some(LearnedWord {
            word: key.buf,
            len: key.len,
            reading,
        })
    }

    /// The word, lowercase.
    pub fn word(&self) -> &str {
        // Only ASCII letters are ever stored.
        std::str::from_utf8(&self.word[..usize::from(self.len)]).unwrap_or("")
    }

    /// The preferred form.
    pub fn reading(&self) -> Reading {
        self.reading
    }

    fn key(&self) -> &[u8] {
        &self.word[..usize::from(self.len)]
    }
}

/// A lowercase ASCII word used as a lookup key.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Key {
    buf: [u8; MAX_WORD_LEN],
    len: u8,
}

impl Key {
    pub(crate) fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.is_empty() || bytes.len() > MAX_WORD_LEN {
            return None;
        }
        let mut buf = [0u8; MAX_WORD_LEN];
        for (d, &s) in buf.iter_mut().zip(bytes) {
            if !s.is_ascii_alphabetic() {
                return None;
            }
            *d = s.to_ascii_lowercase();
        }
        Some(Key {
            buf,
            len: bytes.len() as u8,
        })
    }

    pub(crate) fn from_chars(chars: &[char]) -> Option<Self> {
        if chars.is_empty() || chars.len() > MAX_WORD_LEN {
            return None;
        }
        let mut buf = [0u8; MAX_WORD_LEN];
        for (d, &c) in buf.iter_mut().zip(chars) {
            if !c.is_ascii_alphabetic() {
                return None;
            }
            *d = c.to_ascii_lowercase() as u8;
        }
        Some(Key {
            buf,
            len: chars.len() as u8,
        })
    }

    fn as_bytes(&self) -> &[u8] {
        &self.buf[..usize::from(self.len)]
    }

    fn as_str(&self) -> &str {
        std::str::from_utf8(self.as_bytes()).unwrap_or("")
    }
}

/// A word toggled once, waiting for a second toggle in the same direction.
#[derive(Clone, Copy, Debug)]
struct Pending {
    key: Key,
    reading: Reading,
}

/// What [`Learning::undo`] needs to cancel one toggle: the state before it.
/// A toggle changes at most the pending slots and one entry, so that is all
/// it keeps (D38).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Undo {
    key: Key,
    pending: [Option<Pending>; MAX_PENDING],
    next_pending: usize,
    entry: Option<Reading>,
}

/// The learned list plus the words toggled once.
#[derive(Clone, Debug)]
pub(crate) struct Learning {
    /// Sorted by word, no duplicates.
    words: [LearnedWord; MAX_LEARNED],
    len: usize,
    changed: bool,
    pending: [Option<Pending>; MAX_PENDING],
    /// Next pending slot to overwrite when all are used.
    next_pending: usize,
}

const EMPTY: LearnedWord = LearnedWord {
    word: [0; MAX_WORD_LEN],
    len: 0,
    reading: Reading::English,
};

impl Learning {
    pub(crate) const fn new() -> Self {
        Learning {
            words: [EMPTY; MAX_LEARNED],
            len: 0,
            changed: false,
            pending: [None; MAX_PENDING],
            next_pending: 0,
        }
    }

    pub(crate) fn words(&self) -> &[LearnedWord] {
        &self.words[..self.len]
    }

    /// Replaces the list. Entries that would change nothing (the form is
    /// already the word's built-in default) are dropped, a later duplicate
    /// replaces an earlier one, and entries past [`MAX_LEARNED`] are dropped.
    /// Returns how many words are now learned. Does not count as a change.
    pub(crate) fn load(&mut self, words: &[LearnedWord]) -> usize {
        self.len = 0;
        self.pending = [None; MAX_PENDING];
        self.next_pending = 0;
        for w in words {
            let Some(key) = Key::from_bytes(w.key()) else {
                continue;
            };
            self.set(key, w.reading);
        }
        self.changed = false;
        self.len
    }

    /// The whole list, once after it changed through learning.
    pub(crate) fn take_changed(&mut self) -> Option<&[LearnedWord]> {
        if !self.changed {
            return None;
        }
        self.changed = false;
        Some(self.words())
    }

    /// The learned form of a word, if any.
    pub(crate) fn get(&self, key: &Key) -> Option<Reading> {
        self.find(key.as_bytes())
            .ok()
            .map(|i| self.words[i].reading)
    }

    /// The user toggled tie word `key` to `reading`. The second toggle in
    /// the same direction learns it. Returns what [`Learning::undo`] needs
    /// to cancel this toggle.
    pub(crate) fn toggled(&mut self, key: Key, reading: Reading) -> Undo {
        let undo = Undo {
            key,
            pending: self.pending,
            next_pending: self.next_pending,
            entry: self.get(&key),
        };
        self.count(key, reading);
        undo
    }

    /// Cancels a toggle, as if it never happened: the user toggled the word
    /// back to the form the app chose (D38). Must be called before any other
    /// toggle or load changes the learning.
    pub(crate) fn undo(&mut self, u: Undo) {
        self.pending = u.pending;
        self.next_pending = u.next_pending;
        if self.get(&u.key) == u.entry {
            return;
        }
        match (self.find(u.key.as_bytes()), u.entry) {
            (Ok(i), Some(r)) => self.words[i].reading = r,
            (Ok(i), None) => {
                self.words.copy_within(i + 1..self.len, i);
                self.len -= 1;
            }
            (Err(i), Some(r)) if self.len < MAX_LEARNED => self.insert(i, u.key, r),
            // Cannot happen: the toggle only ever removed an entry, which
            // freed a slot.
            (Err(_), _) => return,
        }
        self.changed = true;
    }

    fn count(&mut self, key: Key, reading: Reading) {
        let slot = self
            .pending
            .iter()
            .position(|p| p.is_some_and(|p| p.key == key));
        match slot {
            Some(i) if self.pending[i].is_some_and(|p| p.reading == reading) => {
                self.pending[i] = None;
                if self.set(key, reading) {
                    self.changed = true;
                }
            }
            Some(i) => self.pending[i] = Some(Pending { key, reading }),
            None => {
                let i = match self.pending.iter().position(Option::is_none) {
                    Some(i) => i,
                    None => {
                        let i = self.next_pending;
                        self.next_pending = (i + 1) % MAX_PENDING;
                        i
                    }
                };
                self.pending[i] = Some(Pending { key, reading });
            }
        }
    }

    /// Makes `reading` the word's default. If that is what the word does
    /// without learning, the entry is removed instead. Returns whether the
    /// list changed. A new word is not stored when the list is full.
    fn set(&mut self, key: Key, reading: Reading) -> bool {
        let builtin = builtin_default(key.as_str());
        match self.find(key.as_bytes()) {
            Ok(i) if builtin == Some(reading) => {
                self.words.copy_within(i + 1..self.len, i);
                self.len -= 1;
                true
            }
            Ok(i) if self.words[i].reading == reading => false,
            Ok(i) => {
                self.words[i].reading = reading;
                true
            }
            Err(_) if builtin == Some(reading) => false,
            Err(_) if self.len == MAX_LEARNED => false,
            Err(i) => {
                self.insert(i, key, reading);
                true
            }
        }
    }

    fn insert(&mut self, i: usize, key: Key, reading: Reading) {
        self.words.copy_within(i..self.len, i + 1);
        self.words[i] = LearnedWord {
            word: key.buf,
            len: key.len,
            reading,
        };
        self.len += 1;
    }

    fn find(&self, key: &[u8]) -> Result<usize, usize> {
        self.words[..self.len].binary_search_by(|w| w.key().cmp(key))
    }
}

/// What a word does at a sentence boundary with no context and nothing
/// learned, as far as learning is concerned: a "both common" word's default.
/// A "rare" word or a word not in the table has no default that an entry can
/// repeat: an English entry turns it into "both common" with an English
/// default, which lets Vietnamese context win (`None`).
fn builtin_default(word: &str) -> Option<Reading> {
    match tie::lookup(word) {
        Some(e) if e.class == TieClass::BothCommon => Some(e.default),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(s: &str) -> Key {
        Key::from_bytes(s.as_bytes()).unwrap()
    }

    #[test]
    fn learned_word_validates_and_lowercases() {
        let w = LearnedWord::new("Bus", Reading::Vietnamese).unwrap();
        assert_eq!(w.word(), "bus");
        assert_eq!(w.reading(), Reading::Vietnamese);
        assert!(LearnedWord::new("", Reading::English).is_none());
        assert!(LearnedWord::new("bú", Reading::English).is_none());
        assert!(LearnedWord::new("a b", Reading::English).is_none());
        assert!(LearnedWord::new(&"a".repeat(MAX_WORD_LEN + 1), Reading::English).is_none());
        assert!(LearnedWord::new(&"a".repeat(MAX_WORD_LEN), Reading::English).is_some());
    }

    #[test]
    fn two_toggles_in_the_same_direction_learn() {
        let mut l = Learning::new();
        l.toggled(key("bus"), Reading::Vietnamese);
        assert_eq!(l.get(&key("bus")), None);
        assert!(l.take_changed().is_none());
        l.toggled(key("bus"), Reading::Vietnamese);
        assert_eq!(l.get(&key("bus")), Some(Reading::Vietnamese));
        let changed = l.take_changed().unwrap();
        assert_eq!(changed.len(), 1);
        assert_eq!(changed[0].word(), "bus");
        assert!(l.take_changed().is_none());
    }

    #[test]
    fn opposite_toggles_do_not_learn() {
        let mut l = Learning::new();
        l.toggled(key("bus"), Reading::Vietnamese);
        l.toggled(key("bus"), Reading::English);
        assert_eq!(l.get(&key("bus")), None);
        l.toggled(key("bus"), Reading::English);
        // Two toggles to English do learn: a rare word with an English
        // entry is "both common", so Vietnamese context can now win.
        assert_eq!(l.get(&key("bus")), Some(Reading::English));
    }

    #[test]
    fn learning_the_builtin_default_removes_the_entry() {
        let mut l = Learning::new();
        // `last` is "both common" with an English default.
        l.toggled(key("last"), Reading::Vietnamese);
        l.toggled(key("last"), Reading::Vietnamese);
        assert_eq!(l.get(&key("last")), Some(Reading::Vietnamese));
        l.take_changed();
        l.toggled(key("last"), Reading::English);
        l.toggled(key("last"), Reading::English);
        assert_eq!(l.get(&key("last")), None);
        assert_eq!(l.take_changed().unwrap().len(), 0);
        // Learning the default of a word with no entry changes nothing.
        l.toggled(key("car"), Reading::Vietnamese);
        l.toggled(key("car"), Reading::Vietnamese);
        assert!(l.take_changed().is_none());
    }

    #[test]
    fn undo_cancels_a_count_and_a_learning() {
        let mut l = Learning::new();
        // A count only.
        let u = l.toggled(key("last"), Reading::Vietnamese);
        l.undo(u);
        l.toggled(key("last"), Reading::Vietnamese);
        assert_eq!(l.get(&key("last")), None, "the first count was undone");
        // A learning: the entry goes again and the change is reported.
        let u = l.toggled(key("last"), Reading::Vietnamese);
        assert_eq!(l.get(&key("last")), Some(Reading::Vietnamese));
        assert_eq!(l.take_changed().unwrap().len(), 1);
        l.undo(u);
        assert_eq!(l.get(&key("last")), None);
        assert_eq!(l.take_changed().unwrap().len(), 0);
        // The count before the learning is back: one more toggle learns.
        l.toggled(key("last"), Reading::Vietnamese);
        assert_eq!(l.get(&key("last")), Some(Reading::Vietnamese));
        l.take_changed();
        // An unlearning is undone too: the entry comes back.
        l.toggled(key("last"), Reading::English);
        let u = l.toggled(key("last"), Reading::English);
        assert_eq!(l.get(&key("last")), None);
        l.undo(u);
        assert_eq!(l.get(&key("last")), Some(Reading::Vietnamese));
        assert_eq!(l.take_changed().unwrap().len(), 1);
    }

    #[test]
    fn pending_toggles_are_bounded() {
        let mut l = Learning::new();
        let words = [
            "bus", "mix", "box", "tax", "has", "is", "list", "test", "post", "more",
        ];
        for w in words {
            l.toggled(key(w), Reading::Vietnamese);
        }
        // The two oldest were forgotten: one more toggle does not learn them.
        l.toggled(key("bus"), Reading::Vietnamese);
        assert_eq!(l.get(&key("bus")), None);
        l.toggled(key("more"), Reading::Vietnamese);
        assert_eq!(l.get(&key("more")), Some(Reading::Vietnamese));
    }

    #[test]
    fn load_sorts_dedupes_and_drops_noops() {
        let mut l = Learning::new();
        let list = [
            LearnedWord::new("tax", Reading::Vietnamese).unwrap(),
            LearnedWord::new("BUS", Reading::English).unwrap(),
            LearnedWord::new("bus", Reading::Vietnamese).unwrap(),
            // `car` defaults to Vietnamese already.
            LearnedWord::new("car", Reading::Vietnamese).unwrap(),
        ];
        assert_eq!(l.load(&list), 2);
        let got: Vec<_> = l.words().iter().map(|w| (w.word(), w.reading())).collect();
        assert_eq!(
            got,
            [("bus", Reading::Vietnamese), ("tax", Reading::Vietnamese)]
        );
        assert!(l.take_changed().is_none());
    }

    #[test]
    fn full_list_keeps_existing_words() {
        let mut l = Learning::new();
        // Distinct lowercase words that are not in the tie table.
        let mut n = 0;
        'outer: for a in b'a'..=b'z' {
            for b in b'a'..=b'z' {
                let w = [b'q', b'q', a, b];
                if l.set(Key::from_bytes(&w).unwrap(), Reading::Vietnamese) {
                    n += 1;
                }
                if n == MAX_LEARNED {
                    break 'outer;
                }
            }
        }
        assert_eq!(l.words().len(), MAX_LEARNED);
        assert!(!l.set(key("bus"), Reading::Vietnamese));
        assert!(l.words().windows(2).all(|p| p[0].key() < p[1].key()));
    }
}
