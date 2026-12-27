//! What a phone shows inside a word (D82): Vietnamese as it is typed, the raw
//! keys as soon as the word looks English.

mod common;
#[path = "../src/used_data.rs"]
#[rustfmt::skip]
mod used_data;

use common::gates::unescape;
use happy_telex_core::{apply_action, run_line, run_line_live, Action, Engine};

const CASES: &str = include_str!("cases.tsv");
const CORPUS: &str = include_str!("corpus.tsv");

fn live() -> Engine {
    let mut e = Engine::new();
    e.set_live(true);
    e
}

fn press(e: &mut Engine, out: &mut String, c: char) {
    if c == '\u{8}' {
        let a = e.feed_delete();
        apply_action(out, a, None);
        if a == Action::PassThrough {
            out.pop();
        }
    } else if c.is_alphanumeric() {
        let a = e.feed_key(c);
        apply_action(out, a, Some(c));
    } else {
        let a = e.feed_boundary(c);
        apply_action(out, a, Some(c));
    }
}

/// The screen after each key.
fn screens(keys: &str) -> Vec<String> {
    let (mut e, mut out) = (live(), String::new());
    keys.chars()
        .map(|c| {
            press(&mut e, &mut out, c);
            out.clone()
        })
        .collect()
}

fn screen(keys: &str) -> String {
    screens(keys).pop().unwrap_or_default()
}

#[test]
fn vietnamese_shows_while_typing() {
    assert_eq!(
        screens("chuyeern"),
        ["c", "ch", "chu", "chuy", "chuye", "chuyê", "chuyể", "chuyển"]
    );
    for (keys, want) in [
        ("ddoori", "đổi"),
        ("dduowcj", "được"),
        ("nhw", "như"),
        ("uwf", "ừ"),
        ("ddc", "đc"),
        ("meetj", "mệt"),
        ("tootso", "tootso"),
        ("toots", "tốt"),
        ("tooi cos", "tôi có"),
    ] {
        assert_eq!(screen(keys), want, "keys {keys:?}");
    }
}

/// Owner's examples: English as soon as it can be told.
#[test]
fn english_shows_as_typed_as_soon_as_possible() {
    // Never anything but the keys.
    for word in [
        "w", "what", "whatsapp", "with", "was", "win", "jeep", "zoom", "file", "Wilson",
    ] {
        for (i, s) in screens(word).iter().enumerate() {
            assert_eq!(s, &word[..=i], "{word}");
        }
    }
    assert_eq!(screens("coord")[2..], ["cô", "cổ", "coord"]);
    assert_eq!(screens("corp")[1..], ["co", "cỏ", "corp"]);
    for word in [
        "coordinate",
        "corporate",
        "test",
        "list",
        "post",
        "more",
        "data",
        "cars",
        "less",
        "office",
        "canada",
        "december",
        "good",
        "need",
        "text",
    ] {
        assert_eq!(screen(word), word);
    }
}

/// What a space would give, once nothing longer is ahead.
#[test]
fn finished_tie_words_follow_the_sentence() {
    assert_eq!(screen("last"), "last");
    assert_eq!(screen("ddi last"), "đi lát");
    assert_eq!(screen("last \u{8}"), "lát ");
}

/// Delete takes the last letter shown, not the last key.
#[test]
fn delete_removes_the_letter_shown() {
    for (keys, want) in [
        ("ddooir\u{8}", "đổ"),
        ("vieetj\u{8}", "việ"),
        ("vieetj\u{8}\u{8}\u{8}\u{8}", ""),
        ("vieetk\u{8}", "viêt"),
        ("vieetk\u{8}j", "việt"),
        ("coord\u{8}", "cổ"),
        ("meeting\u{8}\u{8}\u{8}", "mêt"),
        ("what\u{8}\u{8}\u{8}", "w"),
        ("lats\u{8}\u{8}am ", "lam "),
        ("file.d\u{8}ddi ", "file.ddi "),
    ] {
        assert_eq!(screen(keys), want, "keys {keys:?}");
    }
}

/// The text after the boundary never depends on what was shown before it.
#[test]
fn final_text_is_the_same_as_on_a_computer() {
    let mut checked = 0;
    let mut same = |keys: &str| {
        assert_eq!(run_line_live(keys), run_line(keys), "keys {keys:?}");
        checked += 1;
    };
    for line in CASES.lines().filter(|l| !l.starts_with('#')) {
        let cells: Vec<&str> = line.split('\t').collect();
        // `mid`: Delete inside a word differs on purpose.
        if cells.len() > 2 && cells[0] != "mid" {
            same(&unescape(cells[1]));
        }
    }
    for line in CORPUS.lines().filter(|l| !l.starts_with('#')) {
        same(&unescape(line.split('\t').next().unwrap_or("")));
    }
    for (i, w) in happy_telex_core::english::words().enumerate() {
        if i % 5 == 0 {
            same(w);
            same(&format!("ddi {w}"));
        }
    }
    const KEYS: &[u8] = b"aaeeoouwwddsfrxjzinthcmgpAW1 .";
    let mut seed: u32 = 0x5eed_1234;
    let mut next = || {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (seed >> 16) as usize
    };
    for _ in 0..20_000 {
        let n = 1 + next() % 12;
        let keys: String = (0..n).map(|_| KEYS[next() % KEYS.len()] as char).collect();
        same(&keys);
    }
    assert!(checked > 30_000);
}

/// A Vietnamese word in use never falls back to its raw keys halfway, and is
/// right on screen before the space. Typed with the tone last.
#[test]
fn vietnamese_words_do_not_flash() {
    let mut checked = 0;
    for (word, tones) in used_data::USED {
        for (bit, tone) in ["", "s", "f", "r", "x", "j"].iter().enumerate() {
            if tones & (1 << bit) == 0 {
                continue;
            }
            let keys = telex(word) + tone;
            let want = run_line(&keys);
            if want == keys {
                continue; // nothing to show, or a tie word that is English
            }
            let all = screens(&keys);
            let raw = |i: usize| all[i] == keys[..=i];
            for i in 1..all.len() {
                assert!(raw(i - 1) || !raw(i), "{keys}: {all:?}");
            }
            assert_eq!(all.last(), Some(&want), "{keys}");
            checked += 1;
        }
    }
    assert!(checked > 3500, "{checked}");
}

/// The keys of toneless letters.
fn telex(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'đ' => "dd".to_string(),
            'ă' => "aw".to_string(),
            'â' => "aa".to_string(),
            'ê' => "ee".to_string(),
            'ô' => "oo".to_string(),
            'ơ' => "ow".to_string(),
            'ư' => "uw".to_string(),
            c => c.to_string(),
        })
        .collect()
}

/// SPEC section 6 rule 1: random keys, Deletes and resets never remove text
/// from before the word.
#[test]
fn never_deletes_text_it_did_not_type() {
    const KEYS: &[u8] = b"aaeeoowwdsfrxjzuinthcmgAEODW1  .,@-\x08\x08\x08!";
    let mut seed: u32 = 0x1234_5678;
    for _ in 0..5000 {
        let mut e = live();
        let mut out: Vec<char> = "PREFIX ".chars().collect();
        let mut floor = out.len();
        let mut prev_floor = None;
        for _ in 0..40 {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            if (seed >> 8).is_multiple_of(97) {
                e.reset();
                floor = out.len();
                prev_floor = None;
                continue;
            }
            let k = KEYS[(seed >> 16) as usize % KEYS.len()] as char;
            let delete = k == '\u{8}';
            let boundary = !delete && !k.is_alphanumeric();
            let action = if delete {
                e.feed_delete()
            } else if boundary {
                e.feed_boundary(k)
            } else {
                e.feed_key(k)
            };
            let limit = if delete {
                prev_floor.unwrap_or(floor)
            } else {
                floor
            };
            if let Action::Replace { backspaces, text }
            | Action::ReplaceThenPass { backspaces, text } = action
            {
                assert!(out.len() - backspaces >= limit, "{action:?}");
                out.truncate(out.len() - backspaces);
                out.extend(text.as_str().chars());
            }
            if !matches!(action, Action::Replace { .. }) {
                if delete {
                    out.pop();
                } else {
                    out.push(k);
                }
            }
            prev_floor = boundary.then_some(floor);
            if boundary || out.len() < floor {
                floor = out.len();
            }
        }
    }
}
