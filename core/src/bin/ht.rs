//! Command-line tool.
//!
//! - `ht` reads raw keys from stdin (one line per sentence) and prints the
//!   resulting text.
//! - `ht --report` runs the release gates (SPEC section 8) and prints the pass
//!   rates and every failing or known-limit case (`--all` lists every example). Exit code 1 if a gate fails.

use std::io::{self, BufRead, Write};

#[path = "../../tests/common/mod.rs"]
mod common;

fn report(all: bool) -> bool {
    let shown = if all { usize::MAX } else { 12 };
    let results = [
        common::gates::gate1_syllables(),
        common::gates::gate2_english(),
        common::gates::gate3_ties(),
        common::gates::gate4_cases(),
        common::gates::gate5_corpus(),
    ];
    let mut all_ok = true;
    for r in &results {
        println!("{}", r.summary());
        all_ok &= r.ok();
    }
    for r in &results {
        if r.known.is_empty() && r.failures.is_empty() && r.stale_known.is_empty() {
            continue;
        }
        println!("\n== {} ==", r.name);
        if !r.known.is_empty() {
            // Group by the rule responsible; show a few examples of each.
            let mut rules: Vec<&str> = r.known.iter().map(|f| f.rule.as_str()).collect();
            rules.sort_unstable();
            rules.dedup();
            println!("Known limits ({}):", r.known.len());
            for rule in rules {
                let group: Vec<_> = r.known.iter().filter(|f| f.rule == rule).collect();
                println!("  {} case(s): {rule}", group.len());
                for f in group.iter().take(shown) {
                    println!("      {:?} gives {:?}, wanted {:?}", f.keys, f.got, f.want);
                }
                if group.len() > shown {
                    println!("      ... and {} more", group.len() - shown);
                }
            }
        }
        if !r.failures.is_empty() {
            println!("FAILURES ({}):", r.failures.len());
            for f in r.failures.iter().take(100) {
                println!("  {}", f.line());
            }
            if r.failures.len() > 100 {
                println!("  ... and {} more", r.failures.len() - 100);
            }
        }
        for s in &r.stale_known {
            println!("STALE: {s}");
        }
    }
    println!(
        "\n{}",
        if all_ok {
            "ALL GATES PASS"
        } else {
            "GATES FAILED"
        }
    );
    all_ok
}

fn main() {
    if std::env::args().any(|a| a == "--report") {
        let all = std::env::args().any(|a| a == "--all");
        std::process::exit(if report(all) { 0 } else { 1 });
    }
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
