//! Emits tie-word candidates as TSV for `tools/ties/build_ties.py`.
//!
//! Every English dictionary word is run through the Telex transformer. A row
//! is printed when Telex changed the word and the output is a valid Vietnamese
//! syllable (the word is then a tie candidate). Columns:
//!
//!     word <TAB> output <TAB> typing (standard, split = split double,
//!     tones = two or more tone keys, D28)
//!
//! Build-time tool only. Run: `cargo run -q --example tie_candidates`.

use happy_telex_core::english;
use happy_telex_core::syllable::is_valid_syllable;
use happy_telex_core::telex::Word;

fn main() {
    let mut rows = Vec::new();
    for w in english::words() {
        let word = Word::from_keys(w);
        if word.is_overflow() || word.output_equals_raw() {
            continue;
        }
        let out = word.output();
        if !is_valid_syllable(out.as_chars()) {
            continue;
        }
        let text: String = out.as_chars().iter().collect();
        rows.push(format!(
            "{}\t{}\t{}",
            w,
            text,
            if word.has_split_double() {
                "split"
            } else if word.tone_key_count() > 1 {
                "tones"
            } else {
                "standard"
            }
        ));
    }
    rows.sort();
    println!("{}", rows.join("\n"));
}
