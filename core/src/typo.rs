//! Fixes a finished word with one wrong key: the key next to the one meant
//! (`reqyest`, request; DECISIONS D84).
//!
//! Only for words of five keys or more that are neither English, nor a
//! Vietnamese syllable, nor in the list of words to leave alone (names,
//! brands), and only when one candidate is far more frequent than all others
//! together and no candidate is in the other language (`frong`: front, trong).
//! No allocation, no OS calls.

use crate::english::{self, MAX_WORD_LEN};
use crate::syllable::is_valid_syllable;
use crate::telex::Word;
use crate::typo_data::{EN_ZIPF, KEEP, VI_ZIPF};
use crate::used;

/// Shortest word that is fixed, in keys.
const MIN_KEYS: usize = 5;
/// The best candidate must hold this share of the frequency, in percent.
const MIN_SHARE: u64 = 90;

/// The keys whose centre is next to each letter's on a QWERTY keyboard.
const NEAR: [&[u8]; 26] = [
    b"qswz",   // a
    b"ghnv",   // b
    b"dfvx",   // c
    b"cefrsx", // d
    b"drsw",   // e
    b"cdgrtv", // f
    b"bfhtvy", // g
    b"bgjnuy", // h
    b"jkou",   // i
    b"hikmnu", // j
    b"ijlmo",  // k
    b"kop",    // l
    b"jkn",    // m
    b"bhjm",   // n
    b"iklp",   // o
    b"lo",     // p
    b"aw",     // q
    b"deft",   // r
    b"adewxz", // s
    b"fgry",   // t
    b"hijy",   // u
    b"bcfg",   // v
    b"aeqs",   // w
    b"cdsz",   // x
    b"ghtu",   // y
    b"asx",    // z
];

/// What a mistyped word should have been.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Fix {
    word: Word,
    vietnamese: bool,
}

impl Fix {
    /// Writes the text into `buf`; returns its length.
    pub(crate) fn text(&self, buf: &mut [char; crate::telex::MAX_WORD_KEYS]) -> usize {
        let out = self.word.output();
        let text = if self.vietnamese {
            out.as_chars()
        } else {
            self.word.raw()
        };
        buf[..text.len()].copy_from_slice(text);
        text.len()
    }
}

/// The fix for `word`, if it is a clear one.
pub(crate) fn fix(word: &Word) -> Option<Fix> {
    let raw = word.raw();
    // Capitals inside a word: a name, an acronym or a code.
    if raw.len() < MIN_KEYS
        || raw.len() > MAX_WORD_LEN
        || !raw[0].is_ascii_alphabetic()
        || !raw[1..].iter().all(char::is_ascii_lowercase)
        || is_valid_syllable(word.output().as_chars())
    {
        return None;
    }
    let mut buf = [0u8; MAX_WORD_LEN];
    for (d, &c) in buf.iter_mut().zip(raw) {
        *d = c.to_ascii_lowercase() as u8;
    }
    let keys = &mut buf[..raw.len()];
    if english::position(as_str(keys)).is_some() || english::find(KEEP[keys.len()], keys).is_some()
    {
        return None;
    }
    let (mut english_seen, mut vietnamese_seen) = (false, false);
    let (mut best, mut best_weight, mut total): (Option<Fix>, u64, u64) = (None, 0, 0);
    for i in 0..keys.len() {
        let typed = keys[i];
        for &k in NEAR[usize::from(typed - b'a')] {
            keys[i] = k;
            let mut w = Word::new();
            for (n, &c) in keys.iter().enumerate() {
                let c = char::from(c);
                w.push_key(if n == 0 && raw[0].is_ascii_uppercase() {
                    c.to_ascii_uppercase()
                } else {
                    c
                });
            }
            let en = english::position(as_str(keys)).map_or(0, |(n, i)| frequency(EN_ZIPF[n][i]));
            let vi = vietnamese(&w);
            english_seen |= en > 0;
            vietnamese_seen |= vi > 0;
            if english_seen && vietnamese_seen {
                return None;
            }
            for (weight, vietnamese) in [(en, false), (vi, true)] {
                total += weight;
                if weight > best_weight {
                    best_weight = weight;
                    best = Some(Fix {
                        word: w,
                        vietnamese,
                    });
                }
            }
        }
        keys[i] = typed;
    }
    best.filter(|_| best_weight * 100 >= total * MIN_SHARE)
}

fn as_str(keys: &[u8]) -> &str {
    std::str::from_utf8(keys).unwrap_or("")
}

/// How often the word's Vietnamese output is written; 0 if it is none.
fn vietnamese(w: &Word) -> u64 {
    let out = w.output();
    if !w.is_standard_typing() {
        return 0;
    }
    match used::position(out.as_chars()) {
        Some((i, tone)) if is_valid_syllable(out.as_chars()) => frequency(VI_ZIPF[i][tone]),
        _ => 0,
    }
}

/// Occurrences per billion words, from ten times the Zipf value plus `'0'`.
/// 0 for a word too rare to be a candidate.
fn frequency(zipf: u8) -> u64 {
    const TENTH: [u64; 10] = [100, 126, 158, 200, 251, 316, 398, 501, 631, 794];
    let z = usize::from(zipf.saturating_sub(b'0'));
    if z < 20 {
        return 0;
    }
    (0..z / 10).fold(TENTH[z % 10], |f, _| f * 10) / 100
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_line_up() {
        assert_eq!(VI_ZIPF.len(), crate::used_data::USED.len());
        for w in english::words() {
            let (n, i) = english::position(w).unwrap();
            assert!((b'0'..=b'~').contains(&EN_ZIPF[n][i]), "{w}");
        }
        for (n, near) in NEAR.iter().enumerate() {
            let c = b'a' + n as u8;
            for k in *near {
                assert!(NEAR[usize::from(k - b'a')].contains(&c), "{k} {c}");
            }
        }
        for (n, blob) in KEEP.iter().enumerate().skip(1) {
            assert_eq!(blob.len() % n, 0);
            let words: Vec<&[u8]> = blob.chunks(n).collect();
            assert!(words.windows(2).all(|p| p[0] < p[1]));
        }
        assert_eq!(frequency(b'0' + 65), 3_160_000);
    }
}
