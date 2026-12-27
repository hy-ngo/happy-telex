//! Vietnamese syllable validator (SPEC section 3 item 1, rule 4c;
//! DECISIONS D3, D4, D26).
//!
//! Answers, with no allocation and no OS calls:
//! - [`is_valid_syllable`]: is this output a valid Vietnamese syllable?
//! - [`can_extend_to_syllable`]: can more typing still turn this output into
//!   one? This settles words that cannot be Vietnamese before the boundary.
//! - [`has_vietnamese_only_letter`] and [`vowel_group_count`], the two parts of
//!   rule 4c, combined in [`is_vietnamese_fragment`].
//!
//! A syllable is an onset (possibly empty), a rhyme and a tone. The onsets and
//! rhymes are the tables below, written for this project from the standard
//! description of Vietnamese spelling. A combination is valid when the
//! spelling rules allow that onset before that rhyme (`k gh ngh` only before
//! `e ê i y`, `c g ng` never before them, `qu` and `gi` take the following
//! vowel as the rhyme, ...), when a rhyme ending in `c ch p t` carries sắc or
//! nặng only, and when the tone mark sits where either classic or modern
//! placement puts it (`hòa` and `hoà` are both accepted, D22).
//!
//! Input is the Telex output as chars (see `telex::WordText::as_chars`).
//! Upper and lower case are treated alike.

/// Longest syllable accepted, in letters (`nghiêng`, `khuếch` have 7).
pub const MAX_SYLLABLE_LETTERS: usize = 8;

/// Valid onsets. `qu` and `gi` are handled specially, see [`rhyme_display`].
/// `p` is included for common loanwords (`pin`).
const ONSETS: [&str; 28] = [
    "", "b", "c", "ch", "d", "đ", "g", "gh", "gi", "h", "k", "kh", "l", "m", "n", "ng", "ngh",
    "nh", "p", "ph", "qu", "r", "s", "t", "th", "tr", "v", "x",
];

/// Valid rhymes (medial + nucleus + final), written without tone.
/// A leading `o` before `a ă e`, or `u` before `â ê y ơ`, is the medial.
const RHYMES: &[&str] = &[
    // a
    "a", "ac", "ach", "ai", "am", "an", "ang", "anh", "ao", "ap", "at", "au", "ay", // ă
    "ăc", "ăm", "ăn", "ăng", "ăp", "ăt", // â
    "âc", "âm", "ân", "âng", "âp", "ât", "âu", "ây", // e
    "e", "ec", "em", "en", "eng", "eo", "ep", "et", // ê
    "ê", "êch", "êm", "ên", "ênh", "êp", "êt", "êu", // i
    "i", "ia", "ich", "im", "in", "inh", "ip", "it", "iu", // iê / yê
    "iêc", "iêm", "iên", "iêng", "iêp", "iêt", "iêu", "y", "yêm", "yên", "yêng", "yêt", "yêu",
    // o
    "o", "oc", "oi", "om", "on", "ong", "op", "ot", "ooc", "oong", // ô
    "ô", "ôc", "ôi", "ôm", "ôn", "ông", "ôp", "ôt", // ơ
    "ơ", "ơi", "ơm", "ơn", "ơp", "ơt", // u
    "u", "ua", "uc", "ui", "um", "un", "ung", "up", "ut", // uô
    "uôc", "uôi", "uôm", "uôn", "uông", "uôt", // ư
    "ư", "ưa", "ưc", "ưi", "ưm", "ưng", "ưt", "ưu", // ươ
    "ươc", "ươi", "ươm", "ươn", "ương", "ươp", "ươt", "ươu", // medial o
    "oa", "oac", "oach", "oai", "oam", "oan", "oang", "oanh", "oap", "oat", "oay", "oăc", "oăm",
    "oăn", "oăng", "oăt", "oe", "oen", "oeo", "oet", // medial u
    "uân", "uâng", "uât", "uây", "uê", "uêch", "uênh", "uêt", "uơ", "uy", "uya", "uych", "uyên",
    "uyêch", "uyêt", "uynh", "uyp", "uyt", "uyu",
];

/// Vowels with their tone forms: level, sắc, huyền, hỏi, ngã, nặng.
const VOWELS: [[char; 6]; 12] = [
    ['a', 'á', 'à', 'ả', 'ã', 'ạ'],
    ['ă', 'ắ', 'ằ', 'ẳ', 'ẵ', 'ặ'],
    ['â', 'ấ', 'ầ', 'ẩ', 'ẫ', 'ậ'],
    ['e', 'é', 'è', 'ẻ', 'ẽ', 'ẹ'],
    ['ê', 'ế', 'ề', 'ể', 'ễ', 'ệ'],
    ['i', 'í', 'ì', 'ỉ', 'ĩ', 'ị'],
    ['o', 'ó', 'ò', 'ỏ', 'õ', 'ọ'],
    ['ô', 'ố', 'ồ', 'ổ', 'ỗ', 'ộ'],
    ['ơ', 'ớ', 'ờ', 'ở', 'ỡ', 'ợ'],
    ['u', 'ú', 'ù', 'ủ', 'ũ', 'ụ'],
    ['ư', 'ứ', 'ừ', 'ử', 'ữ', 'ự'],
    ['y', 'ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ'],
];

const LEVEL: u8 = 0;
const ACUTE: u8 = 1;
const DOT: u8 = 5;

/// Splits a char into its lowercase toneless letter and its tone (0 = level).
/// Returns `None` for anything that is not a Vietnamese letter.
fn decompose(c: char) -> Option<(char, u8)> {
    let c = c.to_lowercase().next().unwrap_or(c);
    if c.is_ascii_lowercase() || c == 'đ' {
        return Some((c, LEVEL));
    }
    for row in VOWELS.iter() {
        for (tone, &v) in row.iter().enumerate() {
            if v == c {
                return Some((row[0], tone as u8));
            }
        }
    }
    None
}

fn is_vowel(c: char) -> bool {
    matches!(
        c,
        'a' | 'ă' | 'â' | 'e' | 'ê' | 'i' | 'o' | 'ô' | 'ơ' | 'u' | 'ư' | 'y'
    )
}

fn is_marked_vowel(c: char) -> bool {
    matches!(c, 'ă' | 'â' | 'ê' | 'ô' | 'ơ' | 'ư')
}

/// The output split into toneless letters plus the tone and its position.
pub(crate) struct Letters {
    buf: [char; MAX_SYLLABLE_LETTERS],
    len: usize,
    pub(crate) tone: u8,
    tone_pos: usize,
}

impl Letters {
    /// `None` if the input has a non-letter, is too long, or has two tones.
    pub(crate) fn parse(input: &[char]) -> Option<Letters> {
        if input.is_empty() || input.len() > MAX_SYLLABLE_LETTERS {
            return None;
        }
        let mut l = Letters {
            buf: ['\0'; MAX_SYLLABLE_LETTERS],
            len: input.len(),
            tone: LEVEL,
            tone_pos: 0,
        };
        for (i, &c) in input.iter().enumerate() {
            let (base, tone) = decompose(c)?;
            if tone != LEVEL {
                if l.tone != LEVEL {
                    return None;
                }
                l.tone = tone;
                l.tone_pos = i;
            }
            l.buf[i] = base;
        }
        Some(l)
    }

    pub(crate) fn as_slice(&self) -> &[char] {
        &self.buf[..self.len]
    }
}

/// Returns the second char of `s` (or `'\0'`).
fn second(s: &str) -> char {
    s.chars().nth(1).unwrap_or('\0')
}

/// True if the rhyme starts with a medial (`oa oă oe`, `uâ uê uy uơ`).
fn has_medial(rhyme: &str) -> bool {
    let first = rhyme.chars().next().unwrap_or('\0');
    let next = second(rhyme);
    (first == 'o' && matches!(next, 'a' | 'ă' | 'e'))
        || (first == 'u' && matches!(next, 'â' | 'ê' | 'y' | 'ơ'))
}

/// If `onset` may stand before `rhyme`, returns the letters the rhyme adds
/// after the onset. For `qu` the rhyme's leading `o`/`u` is the `u` already
/// written in the onset (`qu` + `oa` is `qua`, `qu` + `uyên` is `quyên`).
fn rhyme_display<'a>(onset: &str, rhyme: &'a str) -> Option<&'a str> {
    let first = rhyme.chars().next()?;
    let front = matches!(first, 'e' | 'ê' | 'i' | 'y');
    match onset {
        "qu" => {
            let ok = has_medial(rhyme) || rhyme == "uôc"; // quốc
            if ok {
                let skip = first.len_utf8();
                return Some(&rhyme[skip..]);
            }
            return None;
        }
        // gi + rhyme; a rhyme starting with i is written g + i (gì, giếng).
        "gi" => {
            if matches!(first, 'i' | 'y') || has_medial(rhyme) {
                return None;
            }
        }
        "c" | "ng" => {
            if front || (onset == "c" && has_medial(rhyme)) {
                return None;
            }
        }
        "k" => {
            if !front || has_medial(rhyme) {
                return None;
            }
        }
        "gh" | "ngh" => {
            if !matches!(first, 'e' | 'ê' | 'i') {
                return None;
            }
        }
        "g" => {
            if matches!(first, 'e' | 'ê' | 'y') {
                return None;
            }
        }
        _ => {}
    }
    if onset.is_empty() {
        if rhyme.starts_with("iê") {
            return None; // written yê: yên, not iên
        }
    } else if rhyme.starts_with("yê") {
        return None; // written iê after a consonant: tiên, not tyên
    }
    Some(rhyme)
}

/// Positions (within `display`) where the tone may go: (classic, modern).
fn tone_positions(display: &[char]) -> (usize, usize) {
    let start = display.iter().position(|&c| is_vowel(c)).unwrap_or(0);
    let mut end = start;
    while end < display.len() && is_vowel(display[end]) {
        end += 1;
    }
    let group = &display[start..end];
    let has_final = end < display.len();
    if let Some(m) = group.iter().rposition(|&c| is_marked_vowel(c)) {
        return (start + m, start + m);
    }
    match group.len() {
        0 | 1 => (start, start),
        2 if has_final => (start + 1, start + 1),
        2 => {
            let modern_second = matches!(group, ['o', 'a'] | ['o', 'e'] | ['u', 'y']);
            (start, if modern_second { start + 1 } else { start })
        }
        _ => (start + 1, start + 1),
    }
}

/// Copies `s` into a fixed buffer. Returns the length used.
fn fill(s: &str, out: &mut [char; MAX_SYLLABLE_LETTERS], at: usize) -> Option<usize> {
    let mut n = at;
    for c in s.chars() {
        if n >= MAX_SYLLABLE_LETTERS {
            return None;
        }
        out[n] = c;
        n += 1;
    }
    Some(n)
}

/// Calls `f(onset_len, letters)` for every allowed onset + rhyme spelling.
/// Stops early and returns `true` as soon as `f` does.
/// Onsets that cannot start with `first` (even after Telex adds a mark) are
/// skipped.
fn any_candidate(first: char, mut f: impl FnMut(usize, &[char]) -> bool) -> bool {
    let mut buf = ['\0'; MAX_SYLLABLE_LETTERS];
    for onset in ONSETS {
        if let Some(o) = onset.chars().next() {
            if o != first && !(first == 'd' && o == 'đ') {
                continue;
            }
        }
        let Some(olen) = fill(onset, &mut buf, 0) else {
            continue;
        };
        for rhyme in RHYMES {
            let Some(display) = rhyme_display(onset, rhyme) else {
                continue;
            };
            let Some(len) = fill(display, &mut buf, olen) else {
                continue;
            };
            if f(olen, &buf[..len]) {
                return true;
            }
        }
    }
    // qu + i rhymes (quít, quìn) and the qu-only rhymes ên, ăp, ao, au
    // (quên, quắp, quào, quạu).
    if first == 'q' {
        buf[0] = 'q';
        buf[1] = 'u';
        for rhyme in QU_EXTRA_RHYMES {
            let Some(len) = fill(rhyme, &mut buf, 2) else {
                continue;
            };
            if f(2, &buf[..len]) {
                return true;
            }
        }
    }
    false
}

/// Rhymes written straight after `qu` that are not medial + rhyme: the `i`
/// variants of `qu` + `y` (qui, quít, quìn, quịch, quinh, quíp), plus `ên`
/// (quên), `ăp` (quắp, quặp), `ao` (quào) and `au` (quạu). `uên`, `oăp`,
/// `oao` and `oau` are not general rhymes: `tuên`, `xoắp`, `hoào` or `loạu`
/// are not Vietnamese, so they live here and not in RHYMES.
const QU_EXTRA_RHYMES: [&str; 10] = ["i", "it", "in", "ich", "inh", "ip", "ên", "ăp", "ao", "au"];

/// True if `output` is a valid Vietnamese syllable: a known onset and rhyme
/// that may go together, at most one tone, sắc or nặng (and no other tone,
/// not even level) after a final `c ch p t`, and the tone on the vowel where
/// classic or modern placement puts it. Case is ignored.
pub fn is_valid_syllable(output: &[char]) -> bool {
    let Some(l) = Letters::parse(output) else {
        return false;
    };
    let letters = l.as_slice();
    any_candidate(letters[0], |olen, cand| {
        if cand != letters {
            return false;
        }
        let rhyme = &cand[olen..];
        let stop_final =
            matches!(rhyme.last(), Some('c' | 'p' | 't' | 'h')) && !matches!(rhyme, [.., 'n', 'h']);
        if stop_final && l.tone != ACUTE && l.tone != DOT {
            return false;
        }
        if l.tone == LEVEL {
            return true;
        }
        if l.tone_pos < olen {
            return false;
        }
        let (classic, modern) = tone_positions(rhyme);
        let pos = l.tone_pos - olen;
        pos == classic || pos == modern
    })
}

/// True if letters typed later can still turn `prefix` into a valid
/// syllable. Telex can still add a tone or change it, and can still add a
/// mark to a plain vowel (`a` to ă or â, `e` to ê, `o` to ô or ơ, `u` to ư)
/// or to a starting `d` (đ), so tones are ignored and a plain letter matches
/// its marked forms (`nguoi` can still become người). Every prefix of a valid
/// syllable returns true; an empty prefix returns true.
pub fn can_extend_to_syllable(prefix: &[char]) -> bool {
    if prefix.is_empty() {
        return true;
    }
    let Some(l) = Letters::parse(prefix) else {
        return false;
    };
    let letters = l.as_slice();
    any_candidate(letters[0], |_, cand| {
        cand.len() >= letters.len()
            && letters
                .iter()
                .zip(cand)
                .enumerate()
                .all(|(i, (&p, &c))| p == c || can_gain_mark(p, c, i))
    })
}

/// True if `output` ends in a stop final (`c ch p t` after a vowel) and
/// carries huyền, hỏi or ngã: no syllable has that (`text` shows "tẽt"), and
/// no more letters can fix it, only another tone key. [`can_extend_to_syllable`]
/// ignores tones, so the engine checks this apart (D79).
pub fn has_tone_a_stop_final_forbids(output: &[char]) -> bool {
    let Some(l) = Letters::parse(output) else {
        return false;
    };
    if matches!(l.tone, LEVEL | ACUTE | DOT) {
        return false;
    }
    let letters = l.as_slice();
    let body = match letters {
        [rest @ .., 'c', 'h'] => rest,
        [rest @ .., 'c' | 'p' | 't'] => rest,
        _ => return false,
    };
    body.last().is_some_and(|&c| is_vowel(c))
}

/// True if plain letter `p` at position `i` can still become `c` by Telex.
pub(crate) fn can_gain_mark(p: char, c: char, i: usize) -> bool {
    matches!(
        (p, c),
        ('a', 'ă' | 'â') | ('e', 'ê') | ('o', 'ô' | 'ơ') | ('u', 'ư')
    ) || (i == 0 && p == 'd' && c == 'đ')
}

/// True if `output` contains a letter that only Vietnamese uses:
/// đ ă â ê ô ơ ư, with or without tone, either case (rule 4c).
pub fn has_vietnamese_only_letter(output: &[char]) -> bool {
    output.iter().any(|&c| match decompose(c) {
        Some((b, _)) => b == 'đ' || is_marked_vowel(b),
        None => false,
    })
}

/// Number of separate runs of vowels (a e i o u y and their Vietnamese
/// forms). `đc` has 0, `người` has 1, `mêting` has 2 (rule 4c).
pub fn vowel_group_count(output: &[char]) -> usize {
    let mut count = 0;
    let mut in_group = false;
    for &c in output {
        let v = matches!(decompose(c), Some((b, _)) if is_vowel(b));
        if v && !in_group {
            count += 1;
        }
        in_group = v;
    }
    count
}

/// Rule 4c test: a Vietnamese-only letter and at most one vowel group
/// (`đc`, `đk`, a mistyped `người`).
pub fn is_vietnamese_fragment(output: &[char]) -> bool {
    has_vietnamese_only_letter(output) && vowel_group_count(output) <= 1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chars(s: &str) -> Vec<char> {
        s.chars().collect()
    }

    fn valid(s: &str) -> bool {
        is_valid_syllable(&chars(s))
    }

    fn ext(s: &str) -> bool {
        can_extend_to_syllable(&chars(s))
    }

    #[test]
    fn common_syllables_are_valid() {
        for s in [
            "a",
            "ba",
            "trên",
            "được",
            "người",
            "nghiêng",
            "khuếch",
            "quốc",
            "gì",
            "giếng",
            "giữa",
            "khuyếch",
            "quít",
            "quìn",
            "yêu",
            "uyên",
            "khuya",
            "khuỷu",
            "ngoẻo",
            "rượu",
            "thuở",
            "huơ",
            "pin",
            "xoong",
            "Việt",
            "VIỆT",
            "đi",
            "kỹ",
            "kĩ",
            "quý",
            "quí",
            "gìn",
            "ừ",
            "như",
        ] {
            assert!(valid(s), "{s}");
        }
    }

    #[test]
    fn classic_and_modern_tone_placement_both_valid() {
        for s in [
            "hòa", "hoà", "thủy", "thuỷ", "khỏe", "khoẻ", "hoàn", "khoái", "mùa",
        ] {
            assert!(valid(s), "{s}");
        }
        // Wrong placements.
        for s in ["hòan", "muà", "khóai", "ngừơi", "tìên"] {
            assert!(!valid(s), "{s}");
        }
    }

    #[test]
    fn stop_finals_take_only_sac_or_nang() {
        for s in ["mết", "mệt", "các", "học", "thích", "lớp"] {
            assert!(valid(s), "{s}");
        }
        for s in ["mêt", "mềt", "cảc", "hõc", "thìch", "lơp"] {
            assert!(!valid(s), "{s}");
        }
        // nh is not a stop final.
        assert!(valid("anh") && valid("ảnh") && valid("bình"));
    }

    #[test]
    fn spelling_rules_for_onsets() {
        for s in [
            "ke", "ghi", "nghe", "ca", "ga", "nga", "qua", "quyên", "giá",
        ] {
            assert!(valid(s), "{s}");
        }
        for s in [
            "ka", "ce", "ge", "nge", "gha", "ngha", "qa", "q", "tyên", "iên", "fa",
        ] {
            assert!(!valid(s), "{s}");
        }
    }

    #[test]
    fn issue_non_syllables_rejected() {
        // `pêopl` is what the P1-02 transformer gives for `people`.
        for s in ["mêting", "fỏ", "ưith", "peôpl", "pêopl", "mêt", "gôd"] {
            assert!(!valid(s), "{s}");
        }
    }

    #[test]
    fn two_tones_or_junk_rejected() {
        for s in ["", "áá", "hóà", "a1", "ab c", "đc", "đk", "xyzxyzxyz"] {
            assert!(!valid(s), "{s}");
        }
    }

    #[test]
    fn prefixes() {
        for s in [
            "", "ng", "ngh", "nguoi", "nguơ", "đuo", "d", "mêt", "mềt", "tru", "kh",
        ] {
            assert!(ext(s), "{s}");
        }
        for s in [
            "mêti", "f", "pêo", "peô", "ưit", "gôd", "đc", "đk", "ka", "xyz",
        ] {
            assert!(!ext(s), "{s}");
        }
    }

    #[test]
    fn tone_on_stop_final() {
        let f = |s: &str| has_tone_a_stop_final_forbids(&chars(s));
        for s in ["tẽt", "ảt", "lèt", "mảch", "pĩp", "ùt", "TẼT", "chảt"] {
            assert!(f(s), "{s}");
        }
        for s in [
            "tét", "tệt", "tet", "tẽ", "lành", "tẽn", "tẽch", "ảnh", "ẽc",
        ] {
            assert_eq!(f(s), s == "tẽch" || s == "ẽc", "{s}");
        }
    }

    #[test]
    fn rule_4c_helpers() {
        for s in ["đc", "đk", "Đc", "người", "nguời"] {
            assert!(has_vietnamese_only_letter(&chars(s)), "{s}");
            assert!(vowel_group_count(&chars(s)) <= 1, "{s}");
            assert!(is_vietnamese_fragment(&chars(s)), "{s}");
        }
        assert!(!valid("đc") && !valid("đk"));
        assert_eq!(vowel_group_count(&chars("đc")), 0);
        assert_eq!(vowel_group_count(&chars("mêting")), 2);
        assert!(!is_vietnamese_fragment(&chars("mêting")));
        assert!(!has_vietnamese_only_letter(&chars("meeting")));
        assert!(!is_vietnamese_fragment(&chars("xyz")));
    }

    #[test]
    fn transformer_outputs_of_english_words_are_rejected() {
        use crate::telex::Word;
        for keys in ["meeting", "people", "with", "good"] {
            let out = Word::from_keys(keys).output();
            assert!(!is_valid_syllable(out.as_chars()), "{keys} -> {out}");
        }
        let out = Word::from_keys("dduowcj").output();
        assert!(is_valid_syllable(out.as_chars()), "{out}");
    }
}
