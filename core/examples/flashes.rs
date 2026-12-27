//! How often the screen is wrong while a word is typed (D87). Reads lines of
//! keys (first column, as in core/tests/corpus.tsv) and counts words that show
//! something else than expected on the way:
//!   as typed    words that end as their keys: any letter shown with a mark;
//!   Vietnamese  the others: raw keys shown where Telex would give a mark.
//!
//!     cargo run --release -p happy_telex_core --example flashes < core/tests/corpus.tsv
use happy_telex_core::{apply_action, telex::Word, Engine};
use std::collections::BTreeMap;
use std::io::BufRead;

#[derive(Default)]
struct Count {
    words: u32,
    flash: u32,
    wrong_at_last_key: u32,
    seen: BTreeMap<String, u32>,
}

fn main() -> std::io::Result<()> {
    let mut counts = [Count::default(), Count::default()];
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        let typed = line.split('\t').next().unwrap_or("");
        if typed.is_empty() || typed.starts_with('#') || typed.contains('\\') {
            continue;
        }
        let (mut engine, mut screen) = (Engine::new(), String::new());
        let (mut keys, mut shown, mut start) = (String::new(), Vec::new(), 0);
        for c in typed.chars().chain(Some('\n')) {
            let letter = c.is_alphanumeric();
            let action = if letter {
                engine.feed_key(c)
            } else {
                engine.feed_boundary(c)
            };
            apply_action(&mut screen, action, Some(c));
            if letter {
                keys.push(c);
                shown.push(screen[start..].to_string());
                continue;
            }
            if let Some(last) = shown.last() {
                let word = &screen[start..screen.len() - c.len_utf8()];
                let count = &mut counts[usize::from(word != keys)];
                let wrong = shown.iter().enumerate().any(|(i, s)| {
                    let raw: String = keys.chars().take(i + 1).collect();
                    if word == keys {
                        return *s != raw;
                    }
                    let telex: String = Word::from_keys(&raw).output().as_chars().iter().collect();
                    *s == raw && *s != telex
                });
                count.words += 1;
                count.wrong_at_last_key += u32::from(last != word);
                if wrong {
                    count.flash += 1;
                    *count.seen.entry(keys.to_lowercase()).or_default() += 1;
                }
            }
            keys.clear();
            shown.clear();
            start = screen.len();
        }
    }
    for (name, count) in ["as typed", "Vietnamese"].iter().zip(&counts) {
        println!(
            "{name}: {} words, {} flash, {} wrong at the last key",
            count.words, count.flash, count.wrong_at_last_key
        );
        println!("  {:?}", count.seen);
    }
    Ok(())
}
