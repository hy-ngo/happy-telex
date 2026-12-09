//! Command-line test runner: reads raw keys from stdin (one line per
//! sentence) and prints the resulting text.

use std::io::{self, BufRead, Write};

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = stdout.lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if writeln!(out, "{}", happy_telex_core::run_line(&line)).is_err() {
            break;
        }
    }
}
