//! Delete toggle and learning (SPEC section 4; DECISIONS D13, D14, D32;
//! issue P1-07). `\u{8}` is the Delete key.

use happy_telex_core::{apply_action, Action, Engine, LearnedWord, Reading};

/// Feeds keys to `e` and applies the actions to `out`, as a shell would.
fn feed(e: &mut Engine, out: &mut String, keys: &str) {
    for c in keys.chars() {
        if c == '\u{8}' {
            let action = e.feed_delete();
            apply_action(out, action, None);
            if action == Action::PassThrough {
                out.pop();
            }
            continue;
        }
        let action = if c.is_alphanumeric() {
            e.feed_key(c)
        } else {
            e.feed_boundary(c)
        };
        apply_action(out, action, Some(c));
    }
}

fn typed(keys: &str) -> String {
    let mut e = Engine::new();
    let mut out = String::new();
    feed(&mut e, &mut out, keys);
    out
}

fn check(cases: &[(&str, &str)]) {
    let mut failures = Vec::new();
    for &(keys, want) in cases {
        let got = typed(keys);
        if got != want {
            failures.push(format!("{keys:?}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

// ----- the toggle ----------------------------------------------------------

#[test]
fn issue_acceptance_last_then_delete() {
    let mut e = Engine::new();
    let mut out = String::new();
    feed(&mut e, &mut out, "last ");
    assert_eq!(out, "last ");
    feed(&mut e, &mut out, "\u{8}");
    assert_eq!(out, "lát ");
    // A second Delete is a normal delete: it removes the space.
    assert_eq!(e.feed_delete(), Action::PassThrough);
}

#[test]
fn toggle_works_both_ways() {
    check(&[
        // English to Vietnamese.
        ("last \u{8}", "lát "),
        ("xem list \u{8}", "xem lít "),
        ("ddi bus \u{8}", "đi bú "),
        // Vietnamese to English (rule 3d with Vietnamese context, and a
        // default-Vietnamese word at the start of a sentence).
        ("tooi car \u{8}", "tôi car "),
        ("car \u{8}", "car "),
        ("its \u{8}", "its "),
        // Sentence punctuation is kept.
        ("last.\u{8}", "lát."),
        ("last,\u{8}", "lát,"),
    ]);
    assert_eq!(typed("car "), "cả ");
    assert_eq!(typed("its "), "ít ");
}

#[test]
fn toggle_works_for_restored_words_and_escapes() {
    check(&[
        // Rule 3a (split double) and 3b (other boundary).
        ("reset \u{8}", "rết "),
        ("max@\u{8}", "mã@"),
        // Rule 4a and early restore.
        ("off \u{8}", "of "),
        ("meeting \u{8}", "mêting "),
        // Rule 4d: the other form is whatever Telex made of the keys.
        ("Wilson \u{8}", "Ưilón "),
        ("thanks \u{8}", "thánk "),
        // Rule 4b: the doubled-key escape can be undone (D27).
        ("ass \u{8}", "ass "),
    ]);
    assert_eq!(typed("Wilson "), "Wilson ");
}

#[test]
fn second_delete_is_a_normal_delete() {
    check(&[
        ("last \u{8}\u{8}", "lát"),
        ("last \u{8}\u{8}\u{8}", "lá"),
        ("off \u{8}\u{8}", "of"),
    ]);
}

#[test]
fn no_toggle_for_words_the_app_did_not_choose() {
    check(&[
        // Rule 1, rule 2 and rule 4c: Delete removes the space.
        ("the \u{8}", "the"),
        ("ddi \u{8}", "đi"),
        ("dduowcj \u{8}", "được"),
        ("ddc \u{8}", "đc"),
        // Rule 0: digits, acronyms, glued words.
        ("test1 \u{8}", "test1"),
        ("VIEETJ \u{8}", "VIỆT"),
        ("file.docx \u{8}", "file.docx"),
        // Restored early, but Telex never changed it: both forms are the same.
        ("think \u{8}", "think"),
    ]);
}

#[test]
fn toggle_only_right_after_the_boundary() {
    check(&[
        // A second boundary closes the window.
        ("last  \u{8}", "last "),
        ("last, \u{8}", "last,"),
        // A new word closes it.
        ("last a\u{8}\u{8}", "last"),
    ]);
    // A reset closes it.
    let mut e = Engine::new();
    let mut out = String::new();
    feed(&mut e, &mut out, "last ");
    e.reset();
    assert_eq!(e.feed_delete(), Action::PassThrough);
}

#[test]
fn toggle_works_after_enter_and_tab() {
    // SPEC section 4: the toggle follows any boundary. In an app that sends
    // on Enter the text may already be gone (SPEC section 5, known limit).
    check(&[
        ("last\n\u{8}", "lát\n"),
        ("last\t\u{8}", "lát\t"),
        ("xem list\r\u{8}", "xem lít\r"),
        ("tooi car\n\u{8}", "tôi car\n"),
        // A second Delete removes the Enter or Tab.
        ("last\n\u{8}\u{8}", "lát"),
        ("last\t\u{8}\u{8}", "lát"),
    ]);
    // The boundary key is typed again after the switched word.
    let mut e = Engine::new();
    let mut out = String::new();
    feed(&mut e, &mut out, "last");
    e.feed_boundary('\n');
    match e.feed_delete() {
        Action::Replace { backspaces, text } => {
            assert_eq!(backspaces, 4);
            assert_eq!(text.as_str(), "át\n");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn toggle_action_rewrites_only_the_last_word() {
    let mut e = Engine::new();
    let mut out = String::new();
    feed(&mut e, &mut out, "xem list ");
    match e.feed_delete() {
        Action::Replace { backspaces, text } => {
            // "ist " goes, "ít " comes: the shared "l" stays.
            assert_eq!(backspaces, 4);
            assert_eq!(text.as_str(), "ít ");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn toggled_word_is_not_context() {
    // `meeting` and `off` are English context, so `car` comes out English.
    assert_eq!(typed("meeting off car "), "meeting off car ");
    // After toggling `off` to `of`, it no longer counts: one English word
    // before `car` leaves its default (Vietnamese).
    assert_eq!(typed("meeting off \u{8}car "), "meeting of cả ");
}

// ----- learning --------------------------------------------------------------

/// Types `bus`, toggles it to `bú`, twice.
fn teach_bus(e: &mut Engine, out: &mut String) {
    feed(e, out, "bus \u{8}bus \u{8}");
}

#[test]
fn two_toggles_of_bus_make_it_vietnamese() {
    let mut e = Engine::new();
    let mut out = String::new();
    feed(&mut e, &mut out, "bus \u{8}");
    assert!(e.learned_changed().is_none());
    // One toggle is not enough.
    feed(&mut e, &mut out, "bus ");
    assert_eq!(out, "bú bus ");
    feed(&mut e, &mut out, "\u{8}");
    let saved = e
        .learned_changed()
        .expect("learned after the second toggle");
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].word(), "bus");
    assert_eq!(saved[0].reading(), Reading::Vietnamese);
    assert!(e.learned_changed().is_none(), "reported once");
    // From now on `bus` is Vietnamese when context does not decide.
    feed(&mut e, &mut out, "bus ");
    assert_eq!(out, "bú bú bú ");
}

#[test]
fn learned_default_does_not_override_two_english_words() {
    let mut e = Engine::new();
    let mut out = String::new();
    teach_bus(&mut e, &mut out);
    out.clear();
    feed(&mut e, &mut out, ". I need bus ");
    assert_eq!(out, ". I need bus ");
    out.clear();
    // One English word does not decide: the learned default wins.
    feed(&mut e, &mut out, ". need bus ");
    assert_eq!(out, ". need bú ");
}

#[test]
fn learned_english_default_loses_to_vietnamese_context() {
    // `car` defaults to Vietnamese. Teach it English.
    let mut e = Engine::new();
    let mut out = String::new();
    feed(&mut e, &mut out, "car \u{8}car \u{8}");
    assert_eq!(out, "car car ");
    out.clear();
    feed(&mut e, &mut out, ". car ");
    assert_eq!(out, ". car ");
    out.clear();
    feed(&mut e, &mut out, ". tooi car ");
    assert_eq!(out, ". tôi cả ");
}

#[test]
fn words_that_are_always_english_are_not_learned() {
    // `reset` is a split double (rule 3a): toggling it twice teaches nothing.
    let mut e = Engine::new();
    let mut out = String::new();
    feed(&mut e, &mut out, "reset \u{8}reset \u{8}");
    assert!(e.learned_changed().is_none());
    out.clear();
    feed(&mut e, &mut out, "reset ");
    assert_eq!(out, "reset ");
    // Nor a restored word that is not a tie word.
    feed(&mut e, &mut out, "off \u{8}off \u{8}");
    assert!(e.learned_changed().is_none());
    // Nor a tie word ended by `@` (rule 3b).
    feed(&mut e, &mut out, " bus@\u{8} bus@\u{8}");
    assert!(e.learned_changed().is_none());
}

#[test]
fn toggling_back_twice_unlearns() {
    let mut e = Engine::new();
    let mut out = String::new();
    feed(&mut e, &mut out, "last \u{8}last \u{8}");
    assert_eq!(e.learned_changed().unwrap().len(), 1);
    out.clear();
    feed(&mut e, &mut out, ". last ");
    assert_eq!(out, ". lát ");
    // Back to English twice: `last` already defaults to English, so the
    // entry goes away.
    feed(&mut e, &mut out, "\u{8}. last \u{8}");
    assert_eq!(e.learned_changed().unwrap().len(), 0);
    out.clear();
    feed(&mut e, &mut out, ". last ");
    assert_eq!(out, ". last ");
}

#[test]
fn reset_keeps_learned_words() {
    let mut e = Engine::new();
    let mut out = String::new();
    teach_bus(&mut e, &mut out);
    e.reset();
    out.clear();
    feed(&mut e, &mut out, "bus ");
    assert_eq!(out, "bú ");
}

#[test]
fn learned_list_round_trip() {
    // Learn two words, save the list the way a shell would (as text), load
    // it into a fresh engine and check it behaves the same.
    let mut e = Engine::new();
    let mut out = String::new();
    teach_bus(&mut e, &mut out);
    feed(&mut e, &mut out, "car \u{8}car \u{8}");
    let saved: Vec<(String, Reading)> = e
        .learned_changed()
        .unwrap()
        .iter()
        .map(|w| (w.word().to_string(), w.reading()))
        .collect();
    assert_eq!(
        saved,
        [
            ("bus".to_string(), Reading::Vietnamese),
            ("car".to_string(), Reading::English)
        ]
    );

    let loaded: Vec<LearnedWord> = saved
        .iter()
        .map(|(w, r)| LearnedWord::new(w, *r).unwrap())
        .collect();
    let mut fresh = Engine::new();
    assert_eq!(fresh.load_learned(&loaded), 2);
    assert_eq!(fresh.learned(), e.learned());
    assert!(fresh.learned_changed().is_none(), "loading is not a change");
    let mut out = String::new();
    feed(&mut fresh, &mut out, "bus car ");
    assert_eq!(out, "bú car ");

    // Loading an empty list clears it (the menu's "clear").
    assert_eq!(fresh.load_learned(&[]), 0);
    out.clear();
    feed(&mut fresh, &mut out, ". bus car ");
    assert_eq!(out, ". bus cả ");
}

#[test]
fn load_drops_bad_and_duplicate_entries() {
    let list = [
        LearnedWord::new("BUS", Reading::English).unwrap(),
        LearnedWord::new("bus", Reading::Vietnamese).unwrap(),
        // Already the built-in default: changes nothing, dropped.
        LearnedWord::new("car", Reading::Vietnamese).unwrap(),
    ];
    let mut e = Engine::new();
    assert_eq!(e.load_learned(&list), 1);
    assert_eq!(e.learned()[0].word(), "bus");
    assert_eq!(e.learned()[0].reading(), Reading::Vietnamese);
}

/// SPEC section 5, D32, D35: a proper name that Telex turns into a valid
/// syllable is kept Vietnamese and Delete removes the space. Doubling the
/// tone key at the end of the name gives the name (rule 4b), and Delete
/// after that brings the typed keys back.
#[test]
fn proper_names_that_are_syllables_escape_with_a_doubled_tone_key() {
    check(&[
        ("Lars ", "Lá "),
        ("Hans ", "Hán "),
        ("Lars \u{8}", "Lá"),
        ("Hans \u{8}", "Hán"),
        ("Larss ", "Lars "),
        ("Hanss ", "Hans "),
        ("Timss ", "Tims "),
        ("Tonss ", "Tons "),
        ("Larss \u{8}", "Larss "),
        ("Hanss \u{8}", "Hanss "),
        // A second Delete is a normal delete.
        ("Larss \u{8}\u{8}", "Larss"),
        // `ww` gives w (D23), and Delete gives ww.
        ("ww ", "w "),
        ("ww \u{8}", "ww "),
    ]);
}
