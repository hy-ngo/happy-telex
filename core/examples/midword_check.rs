//! Mid-word check (D78): types every English dictionary word key by key,
//! without a boundary, and prints each word whose screen at some point is
//! neither the keys typed so far nor the start of a Vietnamese syllable
//! (`coord` showing "cổd", `wh` showing "ưh"), or a huyền, hỏi or ngã
//! tone on a stop final (`text` showing "tẽt", D79).
//!
//!     cargo run -q --release --example midword_check > before.tsv
//!
//! Columns: word <TAB> first bad screen <TAB> keys typed when it appeared.
//! Not part of the typing path.

use happy_telex_core::syllable::{can_extend_to_syllable, has_tone_a_stop_final_forbids};
use happy_telex_core::{apply_action, english, Engine};

fn first_bad(word: &str) -> Option<(String, String)> {
    let mut engine = Engine::new();
    let mut out = String::new();
    let mut keys = String::new();
    for c in word.chars() {
        keys.push(c);
        let a = engine.feed_key(c);
        apply_action(&mut out, a, Some(c));
        let chars: Vec<char> = out.chars().collect();
        if out != keys && (!can_extend_to_syllable(&chars) || has_tone_a_stop_final_forbids(&chars))
        {
            return Some((out, keys));
        }
    }
    None
}

fn main() {
    let mut n = 0;
    for w in english::words() {
        if !w.chars().all(|c| c.is_ascii_lowercase()) {
            continue;
        }
        if let Some((screen, keys)) = first_bad(w) {
            n += 1;
            println!("{w}\t{screen}\t{keys}");
        }
    }
    eprintln!("{n} words show a wrong screen before the boundary");
}
