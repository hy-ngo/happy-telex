//! Rule-tagged cases for the decision engine (SPEC section 4, issue P1-06).
//! Each line is raw keys; the end of the line acts as Enter.

use happy_telex_core::{apply_action, run_line, Action, Engine};

fn check(cases: &[(&str, &str)]) {
    let mut failures = Vec::new();
    for &(keys, want) in cases {
        let got = run_line(keys);
        if got != want {
            failures.push(format!("{keys:?}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

// ----- design review cases (issue P1-06 acceptance) ------------------------

#[test]
fn design_review_cases() {
    check(&[
        ("tooi cos meeting", "tôi có meeting"),
        ("ddc", "đc"),
        ("ass", "as"),
        ("off", "off"),
        ("max@gmail.com", "max@gmail.com"),
        ("Jeff Wilson car ngayf", "Jeff Wilson cả ngày"),
        ("nguwoif", "ngừoi"),
        (
            "neeus muoons reset ddieenj thoaij",
            "nếu muốn reset điện thoại",
        ),
        ("ddi bus", "đi bus"),
        ("xem test", "xem test"),
        ("last", "last"),
        ("Last time", "Last time"),
        ("ddi last", "đi lát"),
        ("with your last", "with your last"),
        ("it is there", "it is there"),
    ]);
}

// ----- rule 0: do not touch ------------------------------------------------

#[test]
fn rule0_digits() {
    // The word is shown exactly as typed once a digit arrives.
    check(&[
        ("test1", "test1"),
        ("mp3", "mp3"),
        ("base64", "base64"),
        ("2024", "2024"),
        ("h2o", "h2o"),
    ]);
}

#[test]
fn capitals_get_the_same_rules_as_lowercase() {
    // D50: capitals are no longer skipped by rule 0.
    check(&[
        ("VIEETJ NAM", "VIỆT NAM"),
        ("TOOI", "TÔI"),
        ("MEETING", "MEETING"),
        ("USA", "USA"),
    ]);
}

#[test]
fn rule0_after_glue_characters() {
    check(&[
        ("file.docx", "file.docx"),
        ("my_var", "my_var"),
        ("a-res", "a-res"),
        ("src/test", "src/test"),
        ("max@gmail.com", "max@gmail.com"),
        ("foo(bar)", "foo(bar)"),
        // A space after the glue character makes the next word normal.
        ("tooi. Ddi", "tôi. Đi"),
    ]);
}

// ----- rule 1 and 2 --------------------------------------------------------

#[test]
fn rule1_telex_changed_nothing() {
    check(&[
        ("the man to", "the man to"),
        ("xin chao", "xin chao"),
        ("hello, world!", "hello, world!"),
    ]);
}

#[test]
fn rule2_valid_syllable_not_english() {
    check(&[
        ("treen", "trên"),
        ("dduowcj", "được"),
        ("Vieetj Nam", "Việt Nam"),
        ("nguowif", "người"),
        ("thuowr", "thuở"),
        ("nhw", "như"),
    ]);
}

// ----- rule 3: tie words ---------------------------------------------------

#[test]
fn rule3a_split_doubles_and_two_tone_keys_are_english() {
    // Even right after a certain Vietnamese word.
    check(&[
        ("tooi reset", "tôi reset"),
        ("tooi there", "tôi there"),
        ("tooi these", "tôi these"),
        ("tooi did", "tôi did"),
        ("tooi theme", "tôi theme"),
        ("tooi cars", "tôi cars"),
        ("tooi hurts", "tôi hurts"),
        // The standard typings stay Vietnamese.
        ("reets", "rết"),
        ("theer", "thể"),
        ("ddi", "đi"),
        ("cas", "cá"),
    ]);
}

#[test]
fn rule3b_non_space_boundary_restores() {
    check(&[
        ("max@", "max@"),
        ("tooi car/", "tôi car/"),
        ("car's", "car's"),
        // Whitespace and sentence punctuation let context decide.
        ("tooi car.", "tôi cả."),
        ("tooi car, ok", "tôi cả, ok"),
    ]);
}

#[test]
fn rule3c_rare_vietnamese_reading_is_english_even_after_vietnamese() {
    check(&[
        ("xem test", "xem test"),
        ("xem post", "xem post"),
        ("xem mix", "xem mix"),
        ("xem list", "xem list"),
        ("xem box", "xem box"),
        ("ddi bus", "đi bus"),
        ("tooi is", "tôi is"),
        ("tooi has", "tôi has"),
    ]);
}

#[test]
fn rule3d_context_table() {
    check(&[
        // Nearest certain word Vietnamese: keep Vietnamese.
        ("ddi last", "đi lát"),
        ("tooi this", "tôi thí"),
        ("gias max", "giá mã"),
        // Two certain English words in a row: English.
        ("with you car", "with you car"),
        ("with your been", "with your been"),
        // One English word: the default.
        ("ddi with car", "đi with cả"),
        ("ddi with last", "đi with last"),
        // No context: the default.
        ("car", "cả"),
        ("been", "bên"),
        ("its", "ít"),
        ("last", "last"),
        ("this", "this"),
        ("as", "as"),
    ]);
}

#[test]
fn rule3d_tie_words_are_not_evidence() {
    // `car` (kept as cả) must not make `last` Vietnamese.
    check(&[("car last", "cả last")]);
    // `this` (restored) is no evidence: `is` alone leaves `car` to its default.
    check(&[("this is car", "this is cả")]);
}

#[test]
fn rule3d_english_determiner_makes_the_next_tie_word_english() {
    // D56: `this` is shown in English, and Vietnamese puts no English
    // determiner before a word.
    check(&[
        ("this car", "this car"),
        ("with this car", "with this car"),
        ("the car", "the car"),
        ("my max", "my max"),
        ("tooi this car", "tôi thí cả"),
        ("the, car", "the, cả"),
        ("a car ngayf", "a cả ngày"),
    ]);
}

#[test]
fn rule3d_unchanged_english_words_are_evidence() {
    // Owner decision (D31): `I` and `a` count as English, so `need` is not
    // alone. A single English noun still leaves `car` to its default (D9).
    check(&[
        ("I need a car", "I need a car"),
        ("give me the car", "give me the car"),
        ("meeting car ngayf", "meeting cả ngày"),
        ("tooi cos meeting car ngayf", "tôi có meeting cả ngày"),
    ]);
}

#[test]
fn rule3d_everyday_vietnamese_words_are_not_english_evidence() {
    // `con` and `hay` are English words too, but count for neither language.
    check(&[
        ("con hay car", "con hay cả"),
        ("em ddi to car", "em đi to cả"),
    ]);
}

#[test]
fn rule3d_names_are_not_evidence() {
    check(&[("Jeff Wilson car", "Jeff Wilson cả")]);
}

#[test]
fn context_resets_at_sentence_end_but_not_at_comma() {
    check(&[
        ("ddi. last", "đi. last"),
        ("ddi! last", "đi! last"),
        ("ddi, last", "đi, lát"),
    ]);
}

#[test]
fn context_resets_on_reset() {
    let mut e = Engine::new();
    let mut out = String::new();
    type_keys(&mut e, &mut out, "ddi ");
    e.reset();
    out.clear();
    type_keys(&mut e, &mut out, "last ");
    assert_eq!(out, "last ");
}

// ----- rule 4: not a valid syllable ----------------------------------------

#[test]
fn rule4a_english_words_restore() {
    check(&[
        ("meeting", "meeting"),
        ("for", "for"),
        ("with", "with"),
        ("off", "off"),
        ("tooi cos meeting car ngayf", "tôi có meeting cả ngày"),
    ]);
}

#[test]
fn rule4b_doubled_tone_key_escape() {
    check(&[("ass", "as"), ("Ass", "As"), ("tooi ass", "tôi as")]);
}

/// D35: a doubled tone key (or `ww`) that ends the word gives the keys
/// without the extra one, English word or not.
#[test]
fn rule4b_escape_at_the_end_of_the_word() {
    check(&[
        ("Larss", "Lars"),
        ("Hanss", "Hans"),
        ("Timss", "Tims"),
        ("Laxx", "Lax"),
        ("ww", "w"),
        // D82: w alone is the letter w.
        ("w", "w"),
        ("W", "W"),
        ("size w", "size w"),
        ("w \u{8}", "ư "),
        ("wf", "ừ"),
        ("wf \u{8}", "wf "),
        ("wngs \u{8}", "wngs "),
        ("aww", "aw"),
        // Rule 4a still runs first: English words with a double letter.
        ("boss", "boss"),
        ("class", "class"),
        ("pass", "pass"),
        ("miss", "miss"),
        ("Bass", "Bass"),
        ("Jeff", "Jeff"),
        // Cost (SPEC section 5): a name that ends in a doubled tone key and
        // is not an English word loses one letter. Delete fixes it.
        ("Voss", "Vos"),
        ("Ross", "Ros"),
        ("Hess", "Hes"),
    ]);
}

/// D35: rule 4b does not fire when the doubled key is inside the word, when
/// the escape came before the last key, or when the output has a
/// Vietnamese mark the keys would lose.
#[test]
fn rule4b_escape_guards() {
    check(&[
        ("Russell", "Russell"),
        ("Tiffany", "Tiffany"),
        ("Larry", "Larry"),
        ("Tonssa", "Tonssa"),
        ("www", "www"),
        ("ddass", "đas"),
        ("Vieetss", "Viêts"),
        // Rule 4c does not keep ư here: `Wei` is the start of an English
        // word (D78).
        ("Weiss", "Weiss"),
    ]);
}

#[test]
fn rule4c_vietnamese_fragments_are_kept() {
    check(&[("ddc", "đc"), ("ddk", "đk"), ("nguwoif", "ngừoi")]);
}

#[test]
fn rule4d_names_and_unknown_words_restore() {
    check(&[
        ("Jeff", "Jeff"),
        ("Wilson", "Wilson"),
        ("Nguyeenx", "Nguyễn"),
    ]);
}

// ----- the screen while typing (D80) ----------------------------------------

#[test]
fn a_word_shows_the_keys_typed_until_its_boundary() {
    let mut e = Engine::new();
    let mut out = String::new();
    type_keys(&mut e, &mut out, "chuyeern");
    assert_eq!(out, "chuyeern");
    type_keys(&mut e, &mut out, " ddoori");
    assert_eq!(out, "chuyển ddoori");
    type_keys(&mut e, &mut out, " meeting");
    assert_eq!(out, "chuyển đổi meeting");
    type_keys(&mut e, &mut out, ", ass");
    assert_eq!(out, "chuyển đổi meeting, ass");
    type_keys(&mut e, &mut out, "\n");
    assert_eq!(out, "chuyển đổi meeting, as\n");
}

/// A reset (mouse click, arrow key, Cmd+Enter) is not a boundary: the word
/// stays as typed.
#[test]
fn a_reset_leaves_the_word_as_typed() {
    let mut e = Engine::new();
    let mut out = String::new();
    type_keys(&mut e, &mut out, "ddoori");
    assert_eq!(e.reset(), Action::PassThrough);
    type_keys(&mut e, &mut out, " ");
    assert_eq!(out, "ddoori ");
}

/// Keys that can no longer be Vietnamese stay as typed at the boundary (D3,
/// D78, D79), except when a doubled key may still escape a mark (D30, D44).
#[test]
fn keys_settled_as_not_vietnamese() {
    check(&[
        ("coord", "coord"),
        ("wh", "wh"),
        ("Weiss", "Weiss"),
        ("cowbj", "cowbj"),
        ("artj", "artj"),
        ("ddwng", "đưng"),
        ("tefts", "tét"),
        ("vieefjt", "việt"),
        ("oesoo", "oéo"),
        ("boeoo", "boeo"),
        ("xem text", "xem text"),
    ]);
}

// ----- delete mid-word -----------------------------------------------------

#[test]
fn delete_mid_word_removes_the_last_key() {
    check(&[
        ("vieet\u{8}tj", "việt"),
        ("ddi\u{8}a", "đa"),
        ("vieetk\u{8}j", "việt"),
        ("meeting\u{8}\u{8}\u{8}", "meet"),
        // Each Delete takes one key off the screen, tone keys included.
        ("lats\u{8}\u{8}am", "lâm"),
        ("cas\u{8}f", "cà"),
        // A deleted digit is gone: the word is judged on what is left.
        ("tets1\u{8}", "tét"),
        // The word stays glued to the character before it (rule 0).
        ("file.d\u{8}ddi", "file.ddi"),
    ]);
}

/// Whatever is deleted, the result depends only on the keys left on screen.
#[test]
fn delete_mid_word_is_as_if_the_key_was_never_typed() {
    const KEYS: &[u8] = b"aeoudwsfrxjzinthcmgk1";
    let mut seed: u32 = 0x0bad_cafe;
    let mut next = |n: usize| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (seed >> 16) as usize % n
    };
    for _ in 0..20_000 {
        let mut typed = String::new();
        let mut left = String::new();
        for _ in 0..1 + next(12) {
            if next(4) == 0 && !left.is_empty() {
                typed.push('\u{8}');
                left.pop();
            } else {
                let k = KEYS[next(KEYS.len())] as char;
                typed.push(k);
                left.push(k);
            }
        }
        assert_eq!(run_line(&typed), run_line(&left), "keys {typed:?}");
    }
}

// ----- composed letters and backspace counts --------------------------------

#[test]
fn corrected_letters_are_precomposed() {
    // ư ơ and the tone are single letters on screen.
    let out = run_line("dduowcj");
    assert_eq!(out, "được");
    assert_eq!(out.chars().count(), 4);
}

#[test]
fn boundary_correction_comes_before_the_boundary_key() {
    let mut e = Engine::new();
    for c in "tooi".chars() {
        e.feed_key(c);
    }
    match e.feed_boundary('\n') {
        Action::ReplaceThenPass { backspaces, text } => {
            // "ooi" goes, "ôi" comes: the shared "t" stays.
            assert_eq!(backspaces, 3);
            assert_eq!(text.as_str(), "ôi");
        }
        other => panic!("{other:?}"),
    }
}

// ----- long words ----------------------------------------------------------

#[test]
fn long_words_never_corrupt_text() {
    let long = "abcdefghijklmnopqrstuvwxyzabcdefghijklmn";
    assert_eq!(run_line(long), long);
    let long_vi = "ddddaaaaeeeeoooouwuwuwowowawawddeeaaoooo";
    let got = run_line(long_vi);
    assert!(!got.is_empty());
    // 32 keys of the widest letters still fit in one action.
    let thirty_two = "aw".repeat(16);
    let _ = run_line(&thirty_two);
}

// ----- safety: never backspace into text the engine did not type ----------

#[test]
fn never_deletes_text_it_did_not_type() {
    // Deterministic pseudo-random key streams over letters that drive Telex,
    // spaces, punctuation, Delete and resets.
    const KEYS: &[u8] = b"aaeeoowwdsfrxjzuinthcmgAEODW  .,@-\x08\x08!";
    let mut seed: u32 = 0x1234_5678;
    for _ in 0..3000 {
        let mut e = Engine::new();
        let mut out: Vec<char> = "PREFIX ".chars().collect();
        // Characters at or after `floor` were typed by the engine for the
        // current word; nothing before it may be removed by an action. Right
        // after a boundary, a Delete toggle may also rewrite the word that
        // boundary ended (from `prev_floor`), and nothing before it.
        let mut floor = out.len();
        let mut prev_floor: Option<usize> = None;
        for _ in 0..40 {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            let k = KEYS[(seed >> 16) as usize % KEYS.len()] as char;
            if (seed >> 8).is_multiple_of(97) {
                e.reset();
                floor = out.len();
                prev_floor = None;
                continue;
            }
            let (action, key) = if k == '\u{8}' {
                (e.feed_delete(), None)
            } else if k.is_alphanumeric() {
                let action = e.feed_key(k);
                assert_eq!(action, Action::PassThrough, "corrected mid-word (D80)");
                (action, Some(k))
            } else {
                (e.feed_boundary(k), Some(k))
            };
            let limit = match (key, prev_floor) {
                (None, Some(p)) => p,
                _ => floor,
            };
            match action {
                Action::PassThrough => match key {
                    Some(c) => out.push(c),
                    // The user's own Delete may remove anything.
                    None => {
                        out.pop();
                    }
                },
                Action::Replace { backspaces, text }
                | Action::ReplaceThenPass { backspaces, text } => {
                    assert!(
                        out.len() - backspaces >= limit,
                        "action reaches before the word: {action:?}"
                    );
                    if key.is_none() && prev_floor.is_some() {
                        // A toggle keeps the boundary key last.
                        assert_eq!(text.as_str().chars().last(), out.last().copied());
                    }
                    out.truncate(out.len() - backspaces);
                    out.extend(text.as_str().chars());
                    if matches!(action, Action::ReplaceThenPass { .. }) {
                        out.extend(key);
                    }
                }
            }
            prev_floor = None;
            if key.is_some_and(|c| !c.is_alphanumeric()) {
                prev_floor = Some(floor);
                floor = out.len();
            }
            if key.is_none() && out.len() < floor {
                floor = out.len();
            }
        }
    }
}

fn type_keys(e: &mut Engine, out: &mut String, keys: &str) {
    for c in keys.chars() {
        let action = if c.is_alphanumeric() {
            e.feed_key(c)
        } else {
            e.feed_boundary(c)
        };
        apply_action(out, action, Some(c));
    }
}
