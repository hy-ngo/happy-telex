//! Which Vietnamese syllables people really write (DECISIONS D82).
//!
//! Only decides what a phone shows inside a word, never the final text: the
//! rules in `syllable.rs` accept many spellable syllables nobody uses (`cỏp`,
//! `tét`), and showing those while an English word is typed is confusing.
//! No allocation, no OS calls.

use crate::syllable::{can_gain_mark, Letters};
use crate::used_data::{USED, WAIT};

/// True if some used syllable starts with `out`, or with `out` after Telex
/// adds marks. A tone already typed must be that syllable's tone.
pub(crate) fn can_become(out: &[char]) -> bool {
    any(out, |_, _, _| true)
}

/// True if a used syllable is still ahead of `out`: a longer one, or the same
/// letters with a tone when none is typed yet.
pub(crate) fn can_grow(out: &[char]) -> bool {
    any(out, |longer, toneless, tones| {
        longer || (toneless && tones & !1 != 0)
    })
}

/// Index of a used syllable in the list, and its tone.
pub(crate) fn position(out: &[char]) -> Option<(usize, usize)> {
    let l = Letters::parse(out)?;
    let i = USED
        .binary_search_by(|e| e.0.chars().cmp(l.as_slice().iter().copied()))
        .ok()?;
    (USED[i].1 & (1 << l.tone) != 0).then_some((i, usize::from(l.tone)))
}

/// True if common Vietnamese words are typed through this English word
/// (`too` in `tooi`), so it is shown only at the space (D83). Lowercase.
pub(crate) fn waits(word: &str) -> bool {
    WAIT.binary_search(&word).is_ok()
}

/// `f(longer, toneless, tones)` for each used syllable `out` can lead to.
fn any(out: &[char], f: impl Fn(bool, bool, u8) -> bool) -> bool {
    let Some(l) = Letters::parse(out) else {
        return false;
    };
    let letters = l.as_slice();
    USED.iter().any(|&(word, tones)| {
        if l.tone != 0 && tones & (1 << l.tone) == 0 {
            return false;
        }
        let mut rest = word.chars();
        let fits = letters.iter().enumerate().all(|(i, &p)| {
            rest.next()
                .is_some_and(|c| p == c || can_gain_mark(p, c, i))
        });
        fits && f(rest.next().is_some(), l.tone == 0, tones)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::syllable::is_valid_syllable;

    fn chars(s: &str) -> Vec<char> {
        s.chars().collect()
    }

    #[test]
    fn list_is_sorted_with_no_double() {
        assert!(USED.windows(2).all(|p| p[0].0 < p[1].0));
        assert!(USED.iter().all(|e| e.1 != 0 && e.1 < 64));
        let plain = USED.iter().filter(|e| e.1 & 1 != 0);
        assert!(plain.clone().count() > 500);
        assert!(plain.clone().all(|e| is_valid_syllable(&chars(e.0))));
    }

    #[test]
    fn waiting_words() {
        assert!(WAIT.windows(2).all(|p| p[0] < p[1]));
        assert!(WAIT.iter().all(|w| crate::english::is_english(w)));
        for w in ["too", "how", "meet", "car"] {
            assert!(waits(w), "{w}");
        }
        for w in ["is", "as", "this", "his", "has", "see", "life"] {
            assert!(!waits(w), "{w}");
        }
    }

    #[test]
    fn prefixes_of_used_syllables() {
        for s in [
            "t", "tô", "to", "nguoi", "ngươ", "việ", "mêt", "duo", "cổ", "TÔ",
        ] {
            assert!(can_become(&chars(s)), "{s}");
        }
        for s in ["cỏp", "tẽt", "ưh", "cổd", "w"] {
            assert!(!can_become(&chars(s)), "{s}");
        }
        assert!(can_grow(&chars("tô")) && can_grow(&chars("mêt")));
        assert!(!can_grow(&chars("lát")) && !can_grow(&chars("mệt")));
    }
}
