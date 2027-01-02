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
        // Rule 4d: chat spellings and names with one vowel group (D88).
        ("zif \u{8}", "zì "),
        ("kuar \u{8}", "kủa "),
        ("jowif \u{8}", "jời "),
        ("Buks \u{8}", "Búk "),
        // Rule 4b: the doubled-key escape can be undone (D27).
        ("ass \u{8}", "ass "),
        ("sesss \u{8}", "sesss "),
    ]);
    assert_eq!(typed("Wilson "), "Wilson ");
}

/// D88: when the Telex output is nothing anyone writes, Delete removes the
/// boundary as usual.
#[test]
fn no_toggle_to_impossible_vietnamese() {
    check(&[
        ("despite \u{8}", "despite"),
        ("text \u{8}", "text"),
        ("text.\u{8}", "text"),
        ("meeting \u{8}", "meeting"),
        ("beep \u{8}", "beep"),
        ("thanks \u{8}", "thanks"),
        ("Wilson \u{8}", "Wilson"),
        // Names the dictionary lacks (D89).
        ("Telex \u{8}", "Telex"),
        ("telex.\u{8}", "telex"),
        ("gox Telex \u{8}", "gõ Telex"),
        ("London \u{8}", "London"),
        ("York \u{8}", "York"),
        ("Texas \u{8}", "Texas"),
        ("wwe \u{8}", "wwe"),
        // No word reads like that, or a tone key between vowels (D91).
        ("Fuji \u{8}", "Fuji"),
        ("Jose \u{8}", "Jose"),
        ("Joji \u{8}", "Joji"),
        ("Kofi \u{8}", "Kofi"),
        ("fifa \u{8}", "fifa"),
        ("kura \u{8}", "kura"),
        ("Zorn \u{8}", "Zorn"),
        ("Saks \u{8}", "Saks"),
        // A doubled key: "clas" and "bets" are not what the keys were for.
        ("class \u{8}", "class"),
        ("bests \u{8}", "bests"),
        // Typing goes on after the space is gone.
        ("text \u{8} ddi ", "text đi "),
    ]);
}

/// D88 for the whole dictionary: Delete after a word and a space gives a
/// syllable, an English word, the keys typed, or only removes the space.
#[test]
fn no_dictionary_word_toggles_to_impossible_vietnamese() {
    use happy_telex_core::{english, syllable};
    let bad: Vec<String> = english::words()
        .filter_map(|w| {
            let got = typed(&format!("{w} \u{8}"));
            let word = got.trim_end();
            let chars: Vec<char> = word.chars().collect();
            let fine =
                word == w || syllable::is_valid_syllable(&chars) || english::is_english(word);
            // Without a toggle the word may be Vietnamese already (`car`, cả).
            (!fine).then(|| format!("{w}: {word}"))
        })
        .collect();
    assert!(
        bad.is_empty(),
        "{} words: {:?}",
        bad.len(),
        &bad[..bad.len().min(20)]
    );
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

/// D94: a syllable nobody writes, an acronym in small letters, or keys that
/// start with w switch back to the keys. Real Vietnamese does not.
#[test]
fn toggle_from_vietnamese_nobody_writes_to_the_keys() {
    check(&[
        ("pos \u{8}", "pos "),
        ("Pos \u{8}", "Pos "),
        ("pos, \u{8}", "pó,"),
        ("pos,\u{8}", "pos,"),
        ("masy pos \u{8}", "máy pos "),
        // The second Delete removes the space; Space offers the switch again.
        ("pos \u{8}\u{8}", "pos"),
        ("pos \u{8}\u{8} \u{8}", "pó "),
        // Split doubles and two tone keys too.
        ("paris \u{8}", "paris "),
        ("Lisa \u{8}", "Lisa "),
        ("isp \u{8}", "isp "),
        ("imf \u{8}", "imf "),
        // Acronyms whose syllable is in use.
        ("usa \u{8}", "usa "),
        ("os \u{8}", "os "),
        // Rule 4c, but not with a đ.
        ("wtf \u{8}", "wtf "),
        ("Howard \u{8}", "Howard "),
        ("aaron \u{8}", "aaron "),
        ("isaac \u{8}", "isaac "),
        ("leeds \u{8}", "leeds "),
        ("noob \u{8}", "noob "),
        ("ddk \u{8}", "đk"),
        ("DDC \u{8}", "ĐC"),
        // Vietnamese people write, and rare but real words (ngác).
        ("cos \u{8}", "có"),
        ("tooi \u{8}", "tôi"),
        ("nguwowif \u{8}", "người"),
        ("ngacs \u{8}", "ngác"),
        ("ddc \u{8}", "đc"),
    ]);
    // What the space gives is unchanged.
    assert_eq!(typed("pos "), "pó ");
    assert_eq!(typed("usa "), "úa ");
}

/// D97: acronyms that spell Vietnamese in use.
#[test]
fn acronyms_that_spell_vietnamese_in_use() {
    check(&[
        // English at once, in any case; Delete gives the Vietnamese.
        ("asr ", "asr "),
        ("Asr ", "Asr "),
        ("ASR ", "ASR "),
        ("irs isr ", "irs isr "),
        ("asr \u{8}", "ả "),
        // Vietnamese first; Delete gives the keys.
        ("sar ", "sả "),
        ("sar \u{8}", "sar "),
        ("SAR \u{8}", "SAR "),
        ("asp \u{8}", "asp "),
        ("mis \u{8}", "mis "),
        // One tone key replaced another.
        ("vars ", "vá "),
        ("vars \u{8}", "vars "),
        ("laxf ", "là "),
        ("laxf \u{8}", "laxf "),
        // z takes the tone away on purpose.
        ("cosz \u{8}", "co"),
        // Common words: Delete removes the space.
        ("las \u{8}", "lá"),
        ("ar \u{8}", "ar "),
        ("car nhaf ", "cả nhà "),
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

/// D73: `sex` is sẽ after two English words, until the user teaches English.
#[test]
fn sex_after_two_english_words_is_vietnamese_until_taught() {
    let (mut e, mut out) = (Engine::new(), String::new());
    feed(&mut e, &mut out, "team marketing sex \u{8}. ");
    feed(&mut e, &mut out, "team marketing sex \u{8}. ");
    out.clear();
    feed(&mut e, &mut out, "team marketing sex ");
    assert_eq!(out, "team marketing sex ");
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
/// syllable is kept Vietnamese. Delete removes the space (D32), or switches
/// a name with two tone keys (`Lars`, D97). Doubling the
/// tone key at the end of the name gives the name (rule 4b), and Delete
/// after that brings the typed keys back.
#[test]
fn proper_names_that_are_syllables_escape_with_a_doubled_tone_key() {
    check(&[
        ("Lars ", "Lá "),
        ("Hans ", "Hán "),
        ("Lars \u{8}", "Lars "),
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

// ----- repeating the toggle with Space then Delete (D38) -------------------

#[test]
fn space_then_delete_repeats_the_toggle() {
    check(&[
        // The usual case: Delete removes the space, Space, Delete switches.
        ("last \u{8}\u{8} \u{8}", "last "),
        // As many rounds as the user likes.
        ("last \u{8}\u{8} \u{8}\u{8} \u{8}", "lát "),
        ("last \u{8}\u{8} \u{8}\u{8} \u{8}\u{8} \u{8}", "last "),
        (
            "last \u{8}\u{8} \u{8}\u{8} \u{8}\u{8} \u{8}\u{8} \u{8}",
            "lát ",
        ),
        // Vietnamese first.
        ("tooi car \u{8}\u{8} \u{8}", "tôi cả "),
        // After a sentence, and with words before it.
        ("xem list \u{8}\u{8} \u{8}", "xem list "),
        // Restored words, escapes and early restore switch back too.
        ("off \u{8}\u{8} \u{8}", "off "),
        ("Larss \u{8}\u{8} \u{8}", "Lars "),
        ("Larss \u{8}\u{8} \u{8}\u{8} \u{8}", "Larss "),
        ("zif \u{8}\u{8} \u{8}", "zif "),
        ("ww \u{8}\u{8} \u{8}", "w "),
        // Typing goes on normally after a repeat.
        ("last \u{8}\u{8} \u{8}tooi ", "last tôi "),
    ]);
}

#[test]
fn repeat_action_rewrites_only_the_word_and_the_space() {
    let mut e = Engine::new();
    let mut out = String::new();
    feed(&mut e, &mut out, "xem list \u{8}\u{8}");
    assert_eq!(out, "xem lít");
    assert_eq!(e.feed_boundary(' '), Action::PassThrough);
    match e.feed_delete() {
        Action::Replace { backspaces, text } => {
            assert_eq!(backspaces, 3);
            assert_eq!(text.as_str(), "ist ");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn delete_delete_is_still_a_normal_delete() {
    check(&[
        ("last \u{8}\u{8}\u{8}", "lá"),
        ("last \u{8}\u{8} \u{8}\u{8}", "last"),
        ("last \u{8}\u{8} \u{8}\u{8}\u{8}", "las"),
        // Deleting a letter ends the repeat: Space then Delete is normal.
        ("last \u{8}\u{8}\u{8} \u{8}", "lá"),
    ]);
}

#[test]
fn only_space_repeats_the_toggle() {
    // Decision: after the boundary is deleted, only Space offers the
    // toggle again. Punctuation, Enter and Tab type normally and Delete
    // removes them.
    check(&[
        ("last \u{8}\u{8}.\u{8}", "lát"),
        ("last \u{8}\u{8},\u{8}", "lát"),
        ("last \u{8}\u{8}\n\u{8}", "lát"),
        ("last \u{8}\u{8}\t\u{8}", "lát"),
        // Two spaces: only right after the first one.
        ("last \u{8}\u{8}  \u{8}", "lát "),
        // A letter instead of a boundary starts a new word, as before; the
        // old word is never rewritten.
        ("last \u{8}\u{8}a \u{8}", "láta"),
        // Space without a toggle before does nothing new.
        ("the \u{8} \u{8}", "the"),
        ("ddi \u{8} \u{8}", "đi"),
    ]);
    // A reset in between ends the repeat.
    let mut e = Engine::new();
    let mut out = String::new();
    feed(&mut e, &mut out, "last \u{8}\u{8}");
    e.reset();
    assert_eq!(e.feed_boundary(' '), Action::PassThrough);
    assert_eq!(e.feed_delete(), Action::PassThrough);
}

#[test]
fn first_toggle_after_any_boundary_is_unchanged_and_space_repeats_it() {
    check(&[
        // The first toggle still follows punctuation, Enter and Tab.
        ("last.\u{8}", "lát."),
        ("last\n\u{8}", "lát\n"),
        ("last\t\u{8}", "lát\t"),
        // The repeat after them uses Space.
        ("last.\u{8}\u{8} \u{8}", "last "),
        ("last\n\u{8}\u{8} \u{8}", "last "),
        ("last,\u{8}\u{8} \u{8}", "last "),
    ]);
}

#[test]
fn repeated_toggle_counts_only_where_the_word_ends_up() {
    // One `last` toggled to Vietnamese and back: nothing counts, so a
    // single toggle later does not learn.
    let mut e = Engine::new();
    let mut out = String::new();
    feed(&mut e, &mut out, "last \u{8}\u{8} \u{8}");
    assert_eq!(out, "last ");
    feed(&mut e, &mut out, "last \u{8}");
    assert!(e.learned_changed().is_none());
    assert_eq!(out, "last lát ");
    // That one did count: the next toggle to Vietnamese learns.
    feed(&mut e, &mut out, "last \u{8}");
    assert_eq!(e.learned_changed().unwrap()[0].word(), "last");

    // Ending Vietnamese after three toggles counts once, like one toggle.
    let mut e = Engine::new();
    let mut out = String::new();
    feed(&mut e, &mut out, "bus \u{8}\u{8} \u{8}\u{8} \u{8}");
    assert_eq!(out, "bú ");
    assert!(e.learned_changed().is_none());
    feed(&mut e, &mut out, "bus \u{8}");
    assert_eq!(e.learned_changed().unwrap()[0].word(), "bus");
}

#[test]
fn toggling_back_undoes_a_learning_it_just_caused() {
    let mut e = Engine::new();
    let mut out = String::new();
    feed(&mut e, &mut out, "bus \u{8}");
    // The second toggle to Vietnamese learns `bus`...
    feed(&mut e, &mut out, "bus \u{8}");
    assert_eq!(e.learned_changed().unwrap().len(), 1);
    // ...but the user switches it back: the learning is undone and the
    // shell is told to save the empty list.
    feed(&mut e, &mut out, "\u{8} \u{8}");
    assert_eq!(out, "bú bus ");
    assert_eq!(e.learned_changed().unwrap().len(), 0);
    out.clear();
    feed(&mut e, &mut out, ". bus ");
    assert_eq!(out, ". bus ");
    // The first toggle's count is still there: one more toggle learns.
    feed(&mut e, &mut out, "\u{8}");
    assert_eq!(e.learned_changed().unwrap().len(), 1);
}

#[test]
fn toggling_back_undoes_an_unlearning_it_just_caused() {
    let mut e = Engine::new();
    let mut out = String::new();
    feed(&mut e, &mut out, "last \u{8}last \u{8}");
    assert_eq!(e.learned_changed().unwrap().len(), 1);
    // Two toggles back to English would unlearn; the second is undone.
    feed(&mut e, &mut out, ". last \u{8}. last \u{8}");
    assert_eq!(e.learned_changed().unwrap().len(), 0);
    feed(&mut e, &mut out, "\u{8} \u{8}");
    assert_eq!(e.learned_changed().unwrap().len(), 1);
    out.clear();
    feed(&mut e, &mut out, ". last ");
    assert_eq!(out, ". lát ");
}

#[test]
fn toggles_teach_nothing_while_learning_is_off() {
    let mut e = Engine::new();
    let mut out = String::new();
    e.set_learning(false);
    feed(&mut e, &mut out, "bus \u{8}bus \u{8}bus \u{8}");
    assert_eq!(out, "bú bú bú ");
    assert!(e.learned_changed().is_none());
    assert!(e.learned().is_empty());
    // Nothing was counted: learning still takes two toggles.
    e.set_learning(true);
    out.clear();
    feed(&mut e, &mut out, ". bus \u{8}");
    assert!(e.learned_changed().is_none());
    feed(&mut e, &mut out, ". bus \u{8}");
    assert_eq!(e.learned_changed().unwrap()[0].word(), "bus");
}

#[test]
fn toggling_back_a_word_that_was_not_counted_counts_nothing() {
    let mut e = Engine::new();
    let mut out = String::new();
    feed(&mut e, &mut out, "bus \u{8}. bus \u{8}");
    assert_eq!(e.learned_changed().unwrap().len(), 1);
    // Twice away from the learned form and back, the way there not counted:
    // the word stays learned.
    for _ in 0..2 {
        out.clear();
        e.set_learning(false);
        feed(&mut e, &mut out, ". bus \u{8}");
        assert_eq!(out, ". bus ");
        e.set_learning(true);
        feed(&mut e, &mut out, "\u{8} \u{8}");
        assert_eq!(out, ". bú ");
    }
    assert!(e.learned_changed().is_none());
    assert_eq!(e.learned().len(), 1);
}

/// The Mac menu shows a learned word by teaching it to a spare engine and
/// typing it with a space (LearnedEditing.swift). That must give the
/// Telex output for every word that can be learned.
#[test]
fn a_word_taught_vietnamese_and_typed_alone_gives_its_output() {
    use happy_telex_core::{english, syllable::is_valid_syllable, telex::Word};
    let mut checked = 0;
    for w in english::words() {
        let word = Word::from_keys(w);
        let output = word.output();
        if !word.is_standard_typing()
            || word.output_equals_raw()
            || !is_valid_syllable(output.as_chars())
        {
            continue;
        }
        let mut e = Engine::new();
        e.load_learned(&[LearnedWord::new(w, Reading::Vietnamese).unwrap()]);
        let mut out = String::new();
        feed(&mut e, &mut out, &format!("{w} "));
        let want: String = output.as_chars().iter().collect();
        assert_eq!(out, want + " ", "{w}");
        checked += 1;
    }
    assert!(checked > 200, "only {checked} words checked");
}
