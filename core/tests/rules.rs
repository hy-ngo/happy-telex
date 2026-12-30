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

/// D85: `been` right after the words that come before it in English.
#[test]
fn rule3d_have_never_and_contractions_make_been_english() {
    for (keys, want) in [
        ("never been ", "never been "),
        ("Have been ", "Have been "),
        ("has been ", "has been "),
        ("had been ", "had been "),
        ("tooi have been ", "tôi have been "),
        ("i've been ", "i've been "),
        ("I\u{2019}ve been ", "I\u{2019}ve been "),
        ("it's been ", "it's been "),
        ("he'd been ", "he'd been "),
        ("haven't been ", "haven't been "),
        ("never been \u{8}", "never bên "),
        // Vietnamese, and one English noun, as before.
        ("been ", "bên "),
        ("owr been ", "ở bên "),
        ("hai been ", "hai bên "),
        ("been canhj ", "bên cạnh "),
        ("team been em ", "team bên em "),
        ("meeting been ddos ", "meeting bên đó "),
        ("never, been ", "never, bên "),
        // `ve` and `s` count only after an apostrophe that ends a word.
        ("ve been ", "ve bên "),
        ("i've ve been ", "i've ve bên "),
        ("'s been ", "'s bên "),
    ] {
        assert_eq!(run_line(keys), want, "keys {keys:?}");
    }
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
    // Decision (D31): `I` and `a` count as English, so `need` is not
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

// ----- the screen while typing (more in live.rs) ----------------------------------------

/// A reset (mouse click, arrow key, Cmd+Enter) is not a boundary: the word
/// stays as shown.
#[test]
fn a_reset_leaves_the_word_as_shown() {
    let mut e = Engine::new();
    let mut out = String::new();
    type_keys(&mut e, &mut out, "ddoori");
    assert_eq!(e.reset(), Action::PassThrough);
    type_keys(&mut e, &mut out, " ");
    assert_eq!(out, "đổi ");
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
fn delete_mid_word_keeps_telex_working() {
    check(&[
        ("vieet\u{8}tj", "việt"),
        ("ddi\u{8}a", "đa"),
        ("vieetk\u{8}j", "việt"),
        ("meeting\u{8}\u{8}\u{8}", "meet"),
        // Each Delete takes the last letter shown (D30, D82).
        ("lats\u{8}\u{8}am", "lam"),
        ("ddooir\u{8}", "đổ"),
        // A deleted digit is gone: the word is judged on what is left.
        ("tets1\u{8}", "tét"),
        // The word stays glued to the character before it (rule 0).
        ("file.d\u{8}ddi", "file.ddi"),
    ]);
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
    for c in "meet".chars() {
        e.feed_key(c);
    }
    match e.feed_boundary('\n') {
        Action::ReplaceThenPass { backspaces, text } => {
            // The screen shows "mêt": "êt" goes, "eet" comes, "m" stays.
            assert_eq!(backspaces, 2);
            assert_eq!(text.as_str(), "eet");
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
        // The start of that word, and how many Deletes from now the engine
        // may go back into it: 1 after the boundary, 2 after a toggle (D95).
        let mut back: Option<(usize, u8)> = None;
        for _ in 0..40 {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            let k = KEYS[(seed >> 16) as usize % KEYS.len()] as char;
            if (seed >> 8).is_multiple_of(97) {
                e.reset();
                floor = out.len();
                prev_floor = None;
                back = None;
                continue;
            }
            let (action, key) = if k == '\u{8}' {
                (e.feed_delete(), None)
            } else if k.is_alphanumeric() {
                (e.feed_key(k), Some(k))
            } else {
                (e.feed_boundary(k), Some(k))
            };
            let toggled = key.is_none() && matches!(action, Action::Replace { .. });
            back = match (key, back) {
                (None, Some((p, _))) if toggled && prev_floor.is_some() => Some((p, 2)),
                (None, Some((p, 1))) => {
                    floor = p;
                    None
                }
                (None, Some((p, n))) => Some((p, n - 1)),
                // Space offers the toggle of the same word again (D38).
                (Some(' '), Some((p, 1))) if prev_floor.is_none() => {
                    floor = p;
                    None
                }
                _ => None,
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
                back = Some((floor, 1));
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
