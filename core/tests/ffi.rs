//! The C interface, called the way the Mac shell will call it.

use happy_telex_core::ffi::*;
use happy_telex_core::{MAX_ACTION_BYTES, MAX_LEARNED};
use std::ptr::{null, null_mut};

fn blank() -> HtAction {
    HtAction {
        kind: 99,
        backspaces: 99,
        text_len: 99,
        text: [0; MAX_ACTION_BYTES],
    }
}

/// Applies an action to a screen string like a shell would.
fn apply(screen: &mut String, a: &HtAction, key: char) {
    match a.kind {
        HT_ACTION_PASS_THROUGH => screen.push(key),
        k => {
            for _ in 0..a.backspaces {
                screen.pop();
            }
            screen.push_str(std::str::from_utf8(&a.text[..a.text_len as usize]).unwrap());
            if k == HT_ACTION_REPLACE_THEN_PASS {
                screen.push(key);
            }
        }
    }
}

fn type_line(e: *mut HtEngine, line: &str) -> String {
    let mut screen = String::new();
    for c in line.chars() {
        let mut a = blank();
        // SAFETY: `e` is a live handle and `a` is a valid output.
        let rc = unsafe {
            if c.is_alphanumeric() {
                ht_feed_key(e, c as u32, &mut a)
            } else {
                ht_feed_boundary(e, c as u32, &mut a)
            }
        };
        assert_eq!(rc, HT_OK);
        apply(&mut screen, &a, c);
    }
    screen
}

#[test]
fn types_toi_co_meeting() {
    let e = ht_engine_new();
    assert!(!e.is_null());
    assert_eq!(type_line(e, "tooi cos meeting "), "tôi có meeting ");
    // SAFETY: `e` is a live handle, freed once at the end.
    unsafe {
        assert_eq!(type_line(e, "ddoori "), "đổi ");
        assert_eq!(type_line(e, "reqyest "), "reqyest ");
        assert_eq!(ht_set_fix_typos(null_mut(), 1), HT_ERR_NULL);
        assert_eq!(ht_set_fix_typos(e, 1), HT_OK);
        assert_eq!(type_line(e, "reqyest "), "request ");
        ht_engine_free(e);
    }
}

#[test]
fn bad_arguments_return_codes_and_safe_output() {
    let e = ht_engine_new();
    let mut a = blank();
    // SAFETY: null and invalid values are exactly what is under test; every
    // non-null pointer is valid.
    unsafe {
        assert_eq!(ht_feed_key(null_mut(), 'a' as u32, &mut a), HT_ERR_NULL);
        assert_eq!(a.kind, HT_ACTION_PASS_THROUGH);
        a = blank();
        assert_eq!(ht_feed_key(e, 0xD800, &mut a), HT_ERR_BAD_CHAR);
        assert_eq!(a.kind, HT_ACTION_PASS_THROUGH);
        assert_eq!(ht_feed_boundary(e, 0x11_0000, &mut a), HT_ERR_BAD_CHAR);
        assert_eq!(ht_feed_key(e, 'a' as u32, null_mut()), HT_ERR_NULL);
        assert_eq!(ht_feed_delete(null_mut(), null_mut()), HT_ERR_NULL);
        assert_eq!(ht_reset(null_mut(), &mut a), HT_ERR_NULL);
        ht_engine_free(null_mut());
        // Learned words.
        let mut n = 7usize;
        let mut list = vec![blank_word(); MAX_LEARNED];
        assert_eq!(ht_learned_load(null_mut(), null(), 0, &mut n), HT_ERR_NULL);
        assert_eq!(ht_learned_load(e, null(), 1, &mut n), HT_ERR_NULL);
        assert_eq!(
            ht_learned_load(e, list.as_ptr(), MAX_LEARNED + 1, &mut n),
            HT_ERR_BAD_LENGTH
        );
        assert_eq!(
            ht_learned_changed(e, list.as_mut_ptr(), 3, &mut n),
            HT_ERR_BAD_LENGTH
        );
        assert_eq!(
            ht_learned_changed(e, null_mut(), MAX_LEARNED, &mut n),
            HT_ERR_NULL
        );
        assert_eq!(
            ht_learned_get(e, list.as_mut_ptr(), MAX_LEARNED, null_mut()),
            HT_ERR_NULL
        );
        // Garbage entries are skipped, not fatal.
        let mut bad = blank_word();
        bad.word_len = 200;
        bad.reading = 9;
        assert_eq!(ht_learned_load(e, &bad, 1, &mut n), HT_OK);
        assert_eq!(n, 0);
        ht_engine_free(e);
    }
}

fn blank_word() -> HtLearnedWord {
    HtLearnedWord {
        word: [0; HT_MAX_WORD_BYTES],
        word_len: 0,
        reading: HT_READING_ENGLISH,
    }
}

fn word(w: &str, reading: u8) -> HtLearnedWord {
    let mut c = blank_word();
    c.word[..w.len()].copy_from_slice(w.as_bytes());
    c.word_len = w.len() as u8;
    c.reading = reading;
    c
}

#[test]
fn learning_through_the_interface() {
    let e = ht_engine_new();
    let mut list = vec![blank_word(); MAX_LEARNED];
    let mut n = 0usize;
    // SAFETY: `e` is live; `list` has MAX_LEARNED entries.
    unsafe {
        // Nothing changed yet.
        assert_eq!(
            ht_learned_changed(e, list.as_mut_ptr(), MAX_LEARNED, &mut n),
            0
        );
        // Load is not reported as a change.
        let w = word("last", HT_READING_VIETNAMESE);
        let mut loaded = 0;
        assert_eq!(ht_learned_load(e, &w, 1, &mut loaded), HT_OK);
        assert_eq!(loaded, 1);
        assert_eq!(
            ht_learned_changed(e, list.as_mut_ptr(), MAX_LEARNED, &mut n),
            0
        );
        assert_eq!(
            ht_learned_get(e, list.as_mut_ptr(), MAX_LEARNED, &mut n),
            HT_OK
        );
        assert_eq!(n, 1);
        assert_eq!(&list[0].word[..4], b"last");
        assert_eq!(list[0].reading, HT_READING_VIETNAMESE);
    }
    // Learning by toggling `bus` twice (as in the engine tests) is reported once.
    let mut a = blank();
    let mut changed = 0;
    for c in "bus \u{8}bus \u{8}bus".chars() {
        // SAFETY: `e` is live; outputs are valid.
        unsafe {
            match c {
                '\u{8}' => ht_feed_delete(e, &mut a),
                ' ' => ht_feed_boundary(e, c as u32, &mut a),
                c => ht_feed_key(e, c as u32, &mut a),
            };
            if ht_learned_changed(e, list.as_mut_ptr(), MAX_LEARNED, &mut n) == 1 {
                changed += 1;
                assert_eq!(n, 2);
            }
        }
    }
    assert_eq!(changed, 1);
    // SAFETY: freed once.
    unsafe { ht_engine_free(e) };
}

#[test]
fn choose_key_through_the_interface() {
    let e = ht_engine_new();
    assert_eq!(type_line(e, "nh"), "nh");
    let near = ['j' as u32, 'u' as u32];
    let many = ['a' as u32; HT_MAX_NEAR_KEYS + 1];
    let bad = ['j' as u32, 0xD800];
    let mut i = 9usize;
    // SAFETY: `e` is live until freed once at the end; arrays and `i` are
    // valid; null pointers are part of the contract.
    unsafe {
        assert_eq!(ht_choose_key(e, near.as_ptr(), 2, &mut i), HT_OK);
        assert_eq!(i, 1);
        for (rc, engine, keys, n) in [
            (HT_ERR_NULL, null(), near.as_ptr(), 2),
            (HT_ERR_NULL, e as *const HtEngine, null(), 2),
            (HT_ERR_BAD_LENGTH, e, near.as_ptr(), 0),
            (HT_ERR_BAD_LENGTH, e, many.as_ptr(), many.len()),
            (HT_ERR_BAD_CHAR, e, bad.as_ptr(), 2),
        ] {
            i = 9;
            assert_eq!(ht_choose_key(engine, keys, n, &mut i), rc);
            assert_eq!(i, 0);
        }
        assert_eq!(ht_choose_key(e, near.as_ptr(), 2, null_mut()), HT_ERR_NULL);
        ht_engine_free(e);
    }
}

#[test]
fn header_constants_match() {
    let h = include_str!("../include/happy_telex.h");
    let define = |name: &str, v: i64| {
        let want = if v < 0 {
            format!("(-{})", -v)
        } else {
            v.to_string()
        };
        assert!(
            h.lines().any(|l| {
                let mut it = l.split_whitespace();
                it.next() == Some("#define") && it.next() == Some(name) && it.next() == Some(&want)
            }),
            "header missing {name} {want}"
        );
    };
    define("HT_OK", HT_OK.into());
    define("HT_ERR_NULL", HT_ERR_NULL.into());
    define("HT_ERR_BAD_CHAR", HT_ERR_BAD_CHAR.into());
    define("HT_ERR_BAD_LENGTH", HT_ERR_BAD_LENGTH.into());
    define("HT_ERR_PANIC", HT_ERR_PANIC.into());
    define("HT_ACTION_PASS_THROUGH", HT_ACTION_PASS_THROUGH.into());
    define("HT_ACTION_REPLACE", HT_ACTION_REPLACE.into());
    define(
        "HT_ACTION_REPLACE_THEN_PASS",
        HT_ACTION_REPLACE_THEN_PASS.into(),
    );
    define("HT_READING_ENGLISH", HT_READING_ENGLISH.into());
    define("HT_READING_VIETNAMESE", HT_READING_VIETNAMESE.into());
    define("HT_MAX_ACTION_BYTES", MAX_ACTION_BYTES as i64);
    define("HT_MAX_WORD_BYTES", HT_MAX_WORD_BYTES as i64);
    define("HT_MAX_LEARNED", MAX_LEARNED as i64);
    define("HT_MAX_NEAR_KEYS", HT_MAX_NEAR_KEYS as i64);
}
