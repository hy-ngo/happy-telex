//! What the screen shows inside a word (D82, D83): Vietnamese as it is typed, the raw
//! keys as soon as the word looks English.

mod common;
#[path = "../src/early_data.rs"]
#[rustfmt::skip]
#[allow(dead_code)]
mod early_data;
#[path = "../src/used_data.rs"]
#[rustfmt::skip]
#[allow(dead_code)]
mod used_data;

use common::gates::unescape;
use happy_telex_core::{apply_action, english, run_line, run_line_keys_shown, Action, Engine};

const CASES: &str = include_str!("cases.tsv");
const CORPUS: &str = include_str!("corpus.tsv");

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
    let (mut e, mut out) = (Engine::new(), String::new());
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

/// Examples: English as soon as it can be told.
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
        "is",
        "as",
        "this",
        "his",
        "has",
        "us",
        "or",
        "of",
        "see",
        "life",
        "good",
        "need",
        "text",
    ] {
        assert_eq!(screen(word), word);
    }
}

/// Common Vietnamese words are typed through these: Vietnamese until the space.
#[test]
fn words_on_the_way_to_vietnamese_wait() {
    assert_eq!(screens("tooi"), ["t", "to", "tô", "tôi"]);
    assert_eq!(screen("how"), "hơ");
    assert_eq!(screen("how "), "how ");
    // `is` is English, and ích still works.
    assert_eq!(screens("isch"), ["i", "is", "íc", "ích"]);
    assert_eq!(screen("ist"), "ít");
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
fn final_text_does_not_depend_on_what_was_shown() {
    let mut checked = 0;
    let mut same = |keys: &str| {
        assert_eq!(run_line(keys), run_line_keys_shown(keys), "keys {keys:?}");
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
    for (i, w) in english::words().enumerate() {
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

/// The start of an English word far more often than Vietnamese (D87).
#[test]
fn likely_english_beginnings_show_as_typed() {
    for word in ["left", "during", "power", "market", "respect"] {
        for (i, s) in screens(word).iter().enumerate() {
            assert_eq!(s, &word[..=i], "{word}");
        }
    }
    assert_eq!(screen("Lef"), "Lef");
    // The space still decides, and Vietnamese comes back when it is typed on.
    assert_eq!(screen("caus "), "cáu ");
    assert_eq!(screens("dowi")[2..], ["dow", "dơi"]);
    // The tone typed early: no `mows`, no `boso`.
    assert_eq!(screens("mowsi")[2..], ["mơ", "mớ", "mới"]);
    assert_eq!(screen("boso"), "bố");
    // Whole words typed often, two exceptions, and escapes stay.
    for (keys, want) in [
        ("af", "à"),
        ("ar", "ả"),
        ("lif", "lì"),
        ("dif", "dì"),
        ("ass", "as"),
        ("cas", "cá"),
    ] {
        assert_eq!(screen(keys), want, "keys {keys:?}");
    }
}

/// A doubled tone key never vanishes from a word shown as typed (D96).
#[test]
fn a_doubled_key_does_not_vanish() {
    for word in [
        "possible", "terrible", "marriage", "effort", "suffer", "Possible",
    ] {
        for (i, s) in screens(word).iter().enumerate() {
            assert_eq!(s, &word[..=i], "{word}");
        }
    }
    for (keys, want) in [
        // The space decides as before.
        ("poss ", "pos "),
        ("terr ", "ter "),
        // Escapes: after a common English word, and where a mark was shown.
        ("ass", "as"),
        ("hass", "has"),
        ("sess", "ses"),
        ("carr", "car"),
        // Delete takes one letter off.
        ("possi\u{8}", "poss"),
        ("poss\u{8}", "pos"),
    ] {
        assert_eq!(screen(keys), want, "keys {keys:?}");
    }
}

/// After an escape, each further press of the tone key adds one letter (D98).
#[test]
fn a_third_tone_key_adds_one_letter() {
    assert_eq!(screens("sessss"), ["s", "se", "sé", "ses", "sess", "sesss"]);
    assert_eq!(screens("asss")[1..], ["as", "as", "ass"]);
    // Shown as typed already (D96): the key does not vanish.
    assert_eq!(screens("posss")[2..], ["pos", "poss", "posss"]);
    for (keys, want) in [
        ("sesss ", "sess "),
        ("posss ", "poss "),
        ("sesss\u{8}", "ses"),
        ("sesssion", "session"),
        ("www ", "www "),
        ("ddasss", "đass"),
    ] {
        assert_eq!(screen(keys), want, "keys {keys:?}");
    }
}

/// Right after English, less is enough (D87).
#[test]
fn after_english_more_beginnings_show_as_typed() {
    for (before, word) in [
        ("we need ", "more"),
        ("I think ", "there"),
        ("the ", "service"),
        ("never ", "been"),
        ("look at the ", "car"),
    ] {
        let all = screens(&format!("{before}{word}"));
        for (i, s) in all[before.len()..].iter().enumerate() {
            assert_eq!(s, &format!("{before}{}", &word[..=i]));
        }
    }
    // One English word, or Vietnamese, is not enough.
    assert_eq!(screen("mor"), "mỏ");
    assert_eq!(screen("meeting mor"), "meeting mỏ");
    assert_eq!(screen("we need tooi mor"), "we need tôi mỏ");
    // Vietnamese after two English words is right at the space.
    assert_eq!(screen("team marketing sex"), "team marketing sẽ");
    assert_eq!(screen("team marketing cuar"), "team marketing của");
}

#[test]
fn beginnings_are_sorted_and_apart() {
    use early_data::{AFTER_ENGLISH, EARLY};
    for list in [&EARLY[..], &AFTER_ENGLISH[..]] {
        assert!(list.windows(2).all(|p| p[0] < p[1]));
    }
    assert!(EARLY.iter().all(|p| !AFTER_ENGLISH.contains(p)));
}

/// A Vietnamese word in use never falls back to its raw keys halfway, and is
/// right on screen before the space. Typed with the tone last. Except where
/// the keys are far more often English (D87): those show as typed.
#[test]
fn vietnamese_words_do_not_flash() {
    let mut checked = 0;
    let mut late = 0;
    let early = |keys: &str| early_data::EARLY.contains(&keys);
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
                // Only an English word (`is` in `isch`) may show in between.
                assert!(
                    raw(i - 1) || !raw(i) || english::is_english(&keys[..=i]) || early(&keys[..=i]),
                    "{keys}: {all:?}"
                );
            }
            if early(&keys) {
                late += 1;
                assert_eq!(all.last(), Some(&keys));
                continue;
            }
            assert_eq!(all.last(), Some(&want), "{keys}");
            checked += 1;
        }
    }
    assert!(checked > 3500, "{checked}");
    assert!(late < 60, "{late}");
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

/// D95: Delete goes back into the word, also through the boundary.
#[test]
fn a_word_corrected_with_delete_keeps_its_marks() {
    for (keys, want) in [
        ("nhieef\u{8}\u{8}ieefu", "nhiều"),
        ("nhieu \u{8}\u{8}\u{8}\u{8}ieefu", "nhiều"),
        ("nhiu, \u{8}\u{8}\u{8}\u{8}ieefu", "nhieefu"),
        ("nhiu,\u{8}\u{8}eefu", "nhiều"),
        ("phox\u{8}or", "phỏ"),
        ("viet \u{8}\u{8}etj ", "việt "),
        // A wrong key brought the keys back.
        ("nhieeyf \u{8}\u{8}\u{8}\u{8}uf ", "nhiều "),
        // The tone moves to the letter it belongs on.
        ("hoafn\u{8}", "hòa"),
        ("NHIEEF\u{8}\u{8}IEEFU", "NHIỀU"),
        // The mark typed after the space was deleted.
        ("nhieu \u{8}e", "nhiêu"),
        // Words Telex leaves alone are still left alone.
        ("file.d \u{8}dd ", "file.ddd "),
        ("test1 \u{8}s ", "test1s "),
        // The slip gives a word that Delete first switches to its keys (D94).
        ("nhieefi \u{8}\u{8}\u{8}u", "nhiều"),
        ("nhieefi \u{8}\u{8}\u{8}\u{8}eefu", "nhiều"),
        // An English word stays as it is, and so does a switched word until
        // a letter of it is deleted.
        ("meeting \u{8}\u{8}\u{8}\u{8}", "meet"),
        ("pos \u{8}\u{8}s", "poss"),
        // The word and its boundary count again for the words after it.
        ("cos \u{8} last ", "có lát "),
    ] {
        assert_eq!(screen(keys), want, "keys {keys:?}");
    }
    // A reset (click, focus change) forgets the word before the boundary.
    let (mut e, mut out) = (Engine::new(), String::new());
    "nhieu ".chars().for_each(|c| press(&mut e, &mut out, c));
    e.reset();
    "\u{8}\u{8}\u{8}\u{8}ieefu"
        .chars()
        .for_each(|c| press(&mut e, &mut out, c));
    assert_eq!(out, "nhieefu");
}

/// The keys for `letters`, each mark right after its letter, and the tone.
fn letter_keys(letters: &[char]) -> (String, Option<char>) {
    const MARKED: [(&str, &str); 13] = [
        ("aáàảãạ", "a"),
        ("ăắằẳẵặ", "aw"),
        ("âấầẩẫậ", "aa"),
        ("eéèẻẽẹ", "e"),
        ("êếềểễệ", "ee"),
        ("iíìỉĩị", "i"),
        ("oóòỏõọ", "o"),
        ("ôốồổỗộ", "oo"),
        ("ơớờởỡợ", "ow"),
        ("uúùủũụ", "u"),
        ("ưứừửữự", "uw"),
        ("yýỳỷỹỵ", "y"),
        ("đ", "dd"),
    ];
    let (mut keys, mut tone) = (String::new(), None);
    for &c in letters {
        let found = MARKED
            .iter()
            .find_map(|(row, k)| row.chars().position(|r| r == c).map(|i| (i, k)));
        match found {
            Some((i, k)) => {
                keys.push_str(k);
                tone = tone.or("sfrxj".chars().nth(i.wrapping_sub(1)));
            }
            None => keys.push(c),
        }
    }
    (keys, tone)
}

/// D95: after any number of Deletes inside a word, typing the letters that are
/// gone gives the word again, with its marks.
#[test]
fn letters_deleted_and_typed_again_keep_their_marks() {
    let list = include_str!("data/vi_syllables.txt");
    let (mut checked, mut wrong) = (0, Vec::new());
    // A debug build is slow: it checks one syllable in 13.
    let step = if cfg!(debug_assertions) { 13 } else { 1 };
    let words = list
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty());
    for word in words.step_by(step) {
        let letters: Vec<char> = word.chars().collect();
        let (plain, tone) = letter_keys(&letters);
        let last = format!("{plain}{}", tone.map_or(String::new(), String::from));
        // The tone right after its vowel.
        let mut early = String::new();
        for &c in &letters {
            let (k, t) = letter_keys(&[c]);
            early.push_str(&k);
            early.extend(t);
        }
        for (keys, space) in [(&last, ""), (&early, ""), (&last, " "), (&early, " ")] {
            if screen(keys) != word || screen(&format!("{keys} \u{8}")) != word {
                continue;
            }
            for n in 1..letters.len() {
                let start = format!("{keys}{space}{}", "\u{8}".repeat(n + space.len()));
                let left: Vec<char> = screen(&start).chars().collect();
                let (left_keys, left_tone) = letter_keys(&left);
                let had_tone = left_tone.is_some();
                // The screen went back to the keys (`hasn`): another word.
                if left_keys != letter_keys(&letters[..letters.len() - n]).0 {
                    continue;
                }
                let (mut rest, _) = letter_keys(&letters[letters.len() - n..]);
                rest.extend(tone.filter(|_| !had_tone));
                let got = screen(&format!("{start}{rest}"));
                checked += 1;
                // Typed in one go it may show as English too (`chats`).
                let one_go = format!(
                    "{left_keys}{}{rest}",
                    left_tone.map_or(String::new(), String::from)
                );
                if got != word && got != screen(&one_go) {
                    wrong.push(format!(
                        "{keys}{space} -{n} {:?} {rest} {got}",
                        left.iter().collect::<String>()
                    ));
                }
            }
        }
    }
    assert!(checked > 40_000 / step, "{checked}");
    assert!(
        wrong.is_empty(),
        "{} of {checked}: {:#?}",
        wrong.len(),
        wrong
            .iter()
            .step_by(wrong.len() / 60 + 1)
            .collect::<Vec<_>>()
    );
}
