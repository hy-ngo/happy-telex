//! The five release gates (SPEC section 8). All must pass before any engine
//! merge. `cargo run --bin ht -- --report` prints the same numbers.

mod common;
use common::gates::{self, GateResult};

fn assert_gate(r: &GateResult) {
    println!("{}", r.summary());
    let mut msg = String::new();
    for f in r.failures.iter().take(60) {
        msg.push_str(&format!("\n  FAIL {}", f.line()));
    }
    if r.failures.len() > 60 {
        msg.push_str(&format!("\n  ... and {} more", r.failures.len() - 60));
    }
    for s in &r.stale_known {
        msg.push_str(&format!("\n  STALE {s}"));
    }
    assert!(r.ok(), "{}{msg}", r.summary());
}

#[test]
fn gate1_every_vietnamese_syllable_survives() {
    let r = gates::gate1_syllables();
    assert!(r.total > 30_000, "too few typings generated: {}", r.total);
    assert_gate(&r);
}

#[test]
fn gate2_every_non_tie_english_word_is_restored() {
    let r = gates::gate2_english();
    assert!(r.total > 80_000, "too few words: {}", r.total);
    assert_gate(&r);
}

#[test]
fn gate3_every_tie_entry_in_three_contexts() {
    let r = gates::gate3_ties();
    assert_eq!(r.total, 222 * 3);
    assert_gate(&r);
}

#[test]
fn gate4_rule_tagged_cases() {
    let r = gates::gate4_cases();
    assert!(r.total > 100, "too few cases: {}", r.total);
    assert_gate(&r);
}

#[test]
fn gate5_mixed_corpus_snapshot() {
    let r = gates::gate5_corpus();
    assert!(r.total >= 300, "corpus has only {} sentences", r.total);
    assert_gate(&r);
}
