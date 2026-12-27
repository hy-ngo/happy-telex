//! Reads one run of keys per line and prints the keys, what the screen shows
//! after them, the plain Telex output, and the text after a space. For
//! tools/early/build_early.py (D87).
use happy_telex_core::{apply_action, run_line, telex::Word, Engine};
use std::io::{BufRead, BufWriter, Write};

fn main() -> std::io::Result<()> {
    let mut out = BufWriter::new(std::io::stdout().lock());
    for line in std::io::stdin().lock().lines() {
        let keys = line?;
        let (mut engine, mut screen) = (Engine::new(), String::new());
        for c in keys.chars() {
            let action = engine.feed_key(c);
            apply_action(&mut screen, action, Some(c));
        }
        let telex: String = Word::from_keys(&keys).output().as_chars().iter().collect();
        let after = run_line(&format!("{keys} "));
        writeln!(out, "{keys}\t{screen}\t{telex}\t{}", after.trim_end())?;
    }
    Ok(())
}
