//! Rule 4b check (P1-10, D35): prints what the engine gives for every word
//! that contains a doubled tone key (`ss ff rr xx jj`), so a change to rule
//! 4b can be compared before and after.
//!
//! Inputs: every English dictionary word with a doubled tone key, typed in
//! lowercase and Capitalised, plus a hand-written list of names that are not
//! dictionary words, and a few guard cases (`www`, `ddass`). Each word is
//! typed alone and ended with a space.
//!
//! Run before and after a change and compare the two outputs:
//!
//!     cargo run -q --example escape_check > before.tsv
//!     (change the engine)
//!     cargo run -q --example escape_check > after.tsv
//!     diff before.tsv after.tsv
//!
//! Columns: source <TAB> keys <TAB> result. Not part of the typing path.

use happy_telex_core::english;
use happy_telex_core::run_line;

/// Names and foreign words (not in the dictionary) that a user may type,
/// with a doubled tone key in them: names that Telex turns into a syllable
/// (`Lars`, `Hans`, `Tim`) typed with the tone key doubled, and names that
/// really contain a doubled `s f r x j`. Written for this check.
const NAMES: [&str; 47] = [
    "Larss", "Hanss", "Timss", "Tonss", "Laxx", "Voss", "Ross", "Hess", "Weiss", "Strauss",
    "Jessica", "Jesse", "Russell", "Vassar", "Tiffany", "Jeffrey", "Griffin", "Steffi", "Larry",
    "Harry", "Terry", "Kerry", "Ferrari", "Morris", "Harrison", "Murray", "Barry", "Sherry",
    "Jerry", "Torres", "Massimo", "Rossi", "Lassie", "Assam", "Essen", "Lissabon", "Hessen", "Bjj",
    "Fujji", "Maxx", "Jeff", "ww", "www", "aww", "ddass", "Vieetss", "LARSS",
];

fn has_doubled_tone_key(w: &str) -> bool {
    w.as_bytes().windows(2).any(|p| {
        let a = p[0].to_ascii_lowercase();
        a == p[1].to_ascii_lowercase() && matches!(a, b's' | b'f' | b'r' | b'x' | b'j')
    })
}

fn capitalised(w: &str) -> String {
    let mut c = w.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

fn main() {
    for w in english::words().filter(|w| has_doubled_tone_key(w)) {
        for keys in [w.to_string(), capitalised(w)] {
            let got = run_line(&format!("{keys} "));
            println!("dict\t{keys}\t{}", got.trim_end());
        }
    }
    for keys in NAMES {
        let got = run_line(&format!("{keys} "));
        println!("name\t{keys}\t{}", got.trim_end());
    }
}
