//! Reads one word per line and prints those a space would fix as typing slips,
//! with the fix. For tools/typos/build_typos.py (D84).
use happy_telex_core::{run_line, run_line_fixing};
use std::io::{BufRead, BufWriter, Write};

fn main() -> std::io::Result<()> {
    let mut out = BufWriter::new(std::io::stdout().lock());
    for line in std::io::stdin().lock().lines() {
        let word = line?;
        let (plain, fixed) = (
            run_line(&format!("{word} ")),
            run_line_fixing(&format!("{word} ")),
        );
        if plain != fixed {
            writeln!(out, "{word}\t{}", fixed.trim_end())?;
        }
    }
    Ok(())
}
