//! A space fixes a word with one wrong key (D84).

mod common;

use common::gates::unescape;
use happy_telex_core::{run_line, run_line_fixing, Engine};

#[test]
fn one_wrong_key_is_fixed_at_the_space() {
    for (keys, want) in [
        ("reqyest ", "request "),
        ("Reqyest ", "Request "),
        ("neeting ", "meeting "),
        ("messafe ", "message "),
        ("khpong ", "không "),
        ("ngayg ", "ngày "),
        ("chuyeemr ", "chuyển "),
        ("tooi cos meetinf ", "tôi có meeting "),
    ] {
        assert_eq!(run_line_fixing(keys), want, "keys {keys:?}");
    }
}

/// D90: a syllable that is spelled right but that nobody writes.
#[test]
fn unused_syllable_is_fixed() {
    for (keys, want) in [
        ("trore ", "trở "),
        ("Trore ", "Trở "),
        ("troer ", "trở "),
        ("ddang trore veef ", "đang trở về "),
        ("trore \u{8}", "trỏe "),
        ("trore \u{8}\u{8} \u{8}", "trở "),
        // Only at a space.
        ("trore.", "trỏe."),
    ] {
        assert_eq!(run_line_fixing(keys), want, "keys {keys:?}");
    }
    assert_eq!(run_line("trore "), "trỏe ", "off on Windows");
}

/// D90: rare but real words stay, and no fix gives a vulgar word.
#[test]
fn rare_words_are_left_alone() {
    for (keys, want) in [
        ("ngow ngacs ", "ngơ ngác "),
        ("ddumf boc ", "đùm boc "),
        ("choenf ", "choèn "),
        ("ddotj ", "đọt "),
        ("ddutj ", "đụt "),
        ("lomof ", "lồm "),
        ("vawcj ", "vặc "),
        ("guoofi ", "guồi "),
    ] {
        assert_eq!(run_line_fixing(keys), want, "keys {keys:?}");
    }
}

#[test]
fn delete_brings_back_the_keys_typed() {
    for (keys, want) in [
        ("reqyest \u{8}", "reqyest "),
        ("reqyest \u{8}\u{8}", "reqyest"),
        ("reqyest \u{8}\u{8} \u{8}", "request "),
        ("khpong \u{8}", "khpong "),
    ] {
        assert_eq!(run_line_fixing(keys), want, "keys {keys:?}");
    }
    let mut e = Engine::new();
    e.set_fix_typos(true);
    for _ in 0..3 {
        for c in "reqyest".chars() {
            e.feed_key(c);
        }
        e.feed_boundary(' ');
        e.feed_delete();
    }
    assert!(e.learned_changed().is_none(), "nothing typed is kept");
}

#[test]
fn left_alone() {
    for keys in [
        // Other boundaries, codes, capitals.
        "reqyest",
        "reqyest.",
        "reqyest@",
        "file.reqyest ",
        "reqyest1 ",
        "REQYEST ",
        "reQyest ",
        // Under five keys.
        "sdt ",
        "cty ",
        "momo ",
        "teh ",
        // Names and brands.
        "james ",
        "paris ",
        "linda ",
        "claude ",
        "British ",
        "boeing ",
        "shopee ",
        // Escapes, and slips that are words themselves.
        "Larss ",
        "Voss ",
        "tooj ",
        // Right, or one key from a word in each language (front, trong).
        "front ",
        "trong ",
        "frong ",
        "tront ",
    ] {
        assert_eq!(run_line_fixing(keys), run_line(keys), "keys {keys:?}");
    }
    // Off unless the app turns it on.
    assert_eq!(run_line("reqyest "), "reqyest ");
}

/// Nothing in the hand-made cases and sentences is a slip.
#[test]
fn correct_text_is_never_changed() {
    let cases = include_str!("cases.tsv").lines().map(|l| (l, 1));
    let corpus = include_str!("corpus.tsv").lines().map(|l| (l, 0));
    let mut checked = 0;
    for (line, column) in cases.chain(corpus) {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        let keys = unescape(line.split('\t').nth(column).unwrap_or("")) + " ";
        assert_eq!(run_line_fixing(&keys), run_line(&keys), "keys {keys:?}");
        checked += 1;
    }
    assert!(checked > 500);
}
