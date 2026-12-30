//! Telex transformer for one word.
//!
//! Turns the keys typed for one word into Telex output while keeping the raw
//! keys, so the word can always be restored exactly (SPEC sections 2 and 4).
//!
//! This module only transforms. It does not decide whether a word is English
//! or Vietnamese; that is the job of the decision rules.
//!
//! Everything is stored in fixed-size arrays: no heap allocation, no OS calls.
//!
//! Behaviour summary (details in DECISIONS.md D22 to D25):
//! - `dd` gives đ (only for a `d` at the start of the word).
//! - `aa` `ee` `oo` give â ê ô; `aw` `ow` `uw` give ă ơ ư; `uow` gives ươ.
//!   A modifier key acts on the last vowel group, even with letters in
//!   between (`theme` gives thêm). Such a "split double" is remembered, see
//!   [`Word::is_standard_typing`].
//! - `w` with no vowel before it gives ư (`w` gives ư, `nhw` gives như).
//! - Tone keys `s f r x j` work anywhere after a vowel; `z` removes the tone.
//! - Pressing the same mark key again cancels the mark and types the key
//!   (`ass` gives `as`, `ddd` gives `dd`). After that, the rest of the word is
//!   typed literally.
//! - Tones are placed in the classic style (hòa, thủy, khỏe).

use core::fmt;

/// Maximum number of keys kept for one word. Longer input sets the overflow
/// flag and further keys are not stored.
pub const MAX_WORD_KEYS: usize = 32;

/// Vietnamese tone.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    /// No tone (thanh ngang).
    Level,
    /// Sắc, key `s`.
    Acute,
    /// Huyền, key `f`.
    Grave,
    /// Hỏi, key `r`.
    Hook,
    /// Ngã, key `x`.
    Tilde,
    /// Nặng, key `j`.
    Dot,
}

impl Tone {
    fn from_key(k: char) -> Option<Tone> {
        match k {
            's' => Some(Tone::Acute),
            'f' => Some(Tone::Grave),
            'r' => Some(Tone::Hook),
            'x' => Some(Tone::Tilde),
            'j' => Some(Tone::Dot),
            _ => None,
        }
    }

    fn column(self) -> usize {
        match self {
            Tone::Level => 0,
            Tone::Acute => 1,
            Tone::Grave => 2,
            Tone::Hook => 3,
            Tone::Tilde => 4,
            Tone::Dot => 5,
        }
    }
}

/// Letter modifier.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mark {
    None,
    /// â ê ô
    Circumflex,
    /// ă
    Breve,
    /// ơ ư
    Horn,
    /// đ
    Stroke,
}

/// One letter of the output.
#[derive(Clone, Copy, Debug)]
struct Letter {
    /// Lowercase base letter (`a`..`z`), or any other char typed literally.
    base: char,
    mark: Mark,
    upper: bool,
    /// Index in the raw keys of the key that produced this letter.
    key: u8,
    /// The mark on this letter came from a key that was not adjacent to it.
    split: bool,
    /// This ư was produced by a standalone `w`.
    from_w: bool,
}

const EMPTY_LETTER: Letter = Letter {
    base: '\0',
    mark: Mark::None,
    upper: false,
    key: 0,
    split: false,
    from_w: false,
};

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

/// Precomposed vowels, one row per vowel, one column per tone in the order
/// level, acute, grave, hook, tilde, dot.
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

/// The letter in lowercase, without its tone.
pub(crate) fn without_tone(c: char) -> char {
    let c = c.to_lowercase().next().unwrap_or(c);
    VOWELS
        .iter()
        .find(|row| row.contains(&c))
        .map_or(c, |row| row[0])
}

fn vowel_row(base: char, mark: Mark) -> Option<usize> {
    Some(match (base, mark) {
        ('a', Mark::None) => 0,
        ('a', Mark::Breve) => 1,
        ('a', Mark::Circumflex) => 2,
        ('e', Mark::None) => 3,
        ('e', Mark::Circumflex) => 4,
        ('i', _) => 5,
        ('o', Mark::None) => 6,
        ('o', Mark::Circumflex) => 7,
        ('o', Mark::Horn) => 8,
        ('u', Mark::None) => 9,
        ('u', Mark::Horn) => 10,
        ('y', _) => 11,
        _ => return None,
    })
}

fn render_letter(l: &Letter, tone: Tone) -> char {
    let c = if let Some(row) = vowel_row(l.base, l.mark) {
        VOWELS[row][tone.column()]
    } else if l.base == 'd' && l.mark == Mark::Stroke {
        'đ'
    } else {
        l.base
    };
    if l.upper {
        // Every char used here has a single-char uppercase form.
        c.to_uppercase().next().unwrap_or(c)
    } else {
        c
    }
}

/// The rendered output of a word. Fixed capacity, copyable, never allocates.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WordText {
    chars: [char; MAX_WORD_KEYS],
    len: usize,
}

impl WordText {
    /// The output as chars. Each char is one user-visible letter.
    pub fn as_chars(&self) -> &[char] {
        &self.chars[..self.len]
    }

    /// Number of user-visible letters.
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl fmt::Display for WordText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use fmt::Write;
        for &c in self.as_chars() {
            f.write_char(c)?;
        }
        Ok(())
    }
}

/// One word being typed: the raw keys and the Telex output.
#[derive(Clone, Copy, Debug)]
pub struct Word {
    raw: [char; MAX_WORD_KEYS],
    raw_len: usize,
    letters: [Letter; MAX_WORD_KEYS],
    len: usize,
    tone: Tone,
    escaped: bool,
    overflow: bool,
    tone_keys: u8,
}

impl Default for Word {
    fn default() -> Self {
        Self::new()
    }
}

impl Word {
    /// An empty word.
    pub const fn new() -> Self {
        Word {
            raw: ['\0'; MAX_WORD_KEYS],
            raw_len: 0,
            letters: [EMPTY_LETTER; MAX_WORD_KEYS],
            len: 0,
            tone: Tone::Level,
            escaped: false,
            overflow: false,
            tone_keys: 0,
        }
    }

    /// Forget the word.
    pub fn clear(&mut self) {
        *self = Self::new();
    }

    /// Builds a word from a string of keys. Convenience for tests and tools.
    pub fn from_keys(keys: &str) -> Self {
        let mut w = Self::new();
        for c in keys.chars() {
            w.push_key(c);
        }
        w
    }

    /// The keys typed so far.
    pub fn raw(&self) -> &[char] {
        &self.raw[..self.raw_len]
    }

    pub fn is_empty(&self) -> bool {
        self.raw_len == 0
    }

    /// More than [`MAX_WORD_KEYS`] keys were typed; the extra keys were dropped.
    pub fn is_overflow(&self) -> bool {
        self.overflow
    }

    /// A doubled key cancelled a mark (`ass`, `off`, `ddd`); from then on the
    /// word is typed literally.
    pub fn is_escaped(&self) -> bool {
        self.escaped
    }

    /// The current tone of the word.
    pub fn tone(&self) -> Tone {
        self.tone
    }

    /// True if the output has a tone or a Vietnamese letter (đ ă â ê ô ơ ư).
    pub fn has_vietnamese_mark(&self) -> bool {
        (self.tone != Tone::Level && self.tone_index().is_some())
            || self.letters[..self.len]
                .iter()
                .any(|l| l.mark != Mark::None)
    }

    /// True if every mark in the output was typed the standard way: each
    /// doubled key (`dd aa ee oo aw ow uw`) right after the letter it changes.
    /// Tone keys may be anywhere after the vowel, but at most one tone key may
    /// act (SPEC rule 3a, D6, D7, D28). `reets` is standard, `reset` is not
    /// (split double), `cars` is not (two tone keys: r then s); `last` and
    /// `lats` are both standard.
    pub fn is_standard_typing(&self) -> bool {
        !self.has_split_double() && self.tone_keys <= 1
    }

    /// How many tone keys (`s f r x j z`) set, changed, cancelled or removed
    /// the tone while this word was typed. `cars` is 2 (r gives cả, s changes
    /// it to cá). Two or more is not a standard typing (D28).
    pub fn tone_key_count(&self) -> usize {
        usize::from(self.tone_keys)
    }

    /// True if a mark in the output came from a split double (`reset`, `did`).
    pub fn has_split_double(&self) -> bool {
        self.letters[..self.len].iter().any(|l| l.split)
    }

    /// True if the output is exactly the raw keys (Telex changed nothing).
    pub fn output_equals_raw(&self) -> bool {
        let out = self.output();
        out.as_chars() == self.raw()
    }

    /// The current output.
    pub fn output(&self) -> WordText {
        let mut t = WordText {
            chars: ['\0'; MAX_WORD_KEYS],
            len: self.len,
        };
        let ti = self.tone_index();
        for (i, l) in self.letters[..self.len].iter().enumerate() {
            let tone = if Some(i) == ti {
                self.tone
            } else {
                Tone::Level
            };
            t.chars[i] = render_letter(l, tone);
        }
        t
    }

    /// Feeds one key. Returns `false` if the word is full and the key was
    /// dropped.
    pub fn push_key(&mut self, c: char) -> bool {
        if self.raw_len >= MAX_WORD_KEYS {
            self.overflow = true;
            return false;
        }
        let idx = self.raw_len;
        self.raw[idx] = c;
        self.raw_len += 1;

        if !c.is_ascii_alphabetic() {
            self.append(c, false, idx);
            return true;
        }
        let upper = c.is_ascii_uppercase();
        let k = c.to_ascii_lowercase();
        if self.escaped {
            self.append(k, upper, idx);
            return true;
        }
        let consumed = match k {
            'd' => self.key_d(idx, upper),
            'a' | 'e' | 'o' => self.key_circumflex(k, idx, upper),
            'w' => self.key_w(idx, upper),
            'z' => self.key_z(),
            _ => match Tone::from_key(k) {
                Some(t) => self.key_tone(t, k, idx, upper),
                None => false,
            },
        };
        if !consumed {
            self.append(k, upper, idx);
        }
        true
    }

    // ----- key handlers -------------------------------------------------

    fn key_d(&mut self, idx: usize, upper: bool) -> bool {
        if self.len == 0 || self.letters[0].base != 'd' {
            return false;
        }
        match self.letters[0].mark {
            Mark::None => {
                self.letters[0].mark = Mark::Stroke;
                self.letters[0].split = !self.adjacent(0, idx);
            }
            _ => self.cancel(0, 'd', idx, upper),
        }
        true
    }

    fn key_circumflex(&mut self, k: char, idx: usize, upper: bool) -> bool {
        let Some((s, e)) = self.vowel_group() else {
            return false;
        };
        let Some(t) = (s..e).rev().find(|&i| self.letters[i].base == k) else {
            return false;
        };
        match self.letters[t].mark {
            Mark::Circumflex => self.cancel(t, k, idx, upper),
            Mark::Horn if k == 'o' && t > s && self.is_horned_u(t - 1) => {
                // ươ + o gives uô
                self.letters[t - 1].mark = Mark::None;
                self.set_mark(t, Mark::Circumflex, idx);
            }
            _ => self.set_mark(t, Mark::Circumflex, idx),
        }
        true
    }

    fn key_w(&mut self, idx: usize, upper: bool) -> bool {
        let Some((s, e)) = self.vowel_group() else {
            // Standalone w: no vowel yet, so it types ư (D23).
            self.append('u', upper, idx);
            let l = &mut self.letters[self.len - 1];
            l.mark = Mark::Horn;
            l.from_w = true;
            return true;
        };

        // uo pair: w makes ươ (D24).
        if let Some(p) = (s..e.saturating_sub(1))
            .find(|&i| self.letters[i].base == 'u' && self.letters[i + 1].base == 'o')
        {
            let o = p + 1;
            if self.letters[o].mark == Mark::Horn {
                if self.letters[p].mark == Mark::Horn {
                    self.letters[p].mark = Mark::None;
                }
                self.cancel(o, 'w', idx, upper);
            } else {
                self.set_mark(o, Mark::Horn, idx);
                let open = o + 1 == self.len;
                if self.letters[p].mark == Mark::Horn || !open {
                    self.letters[p].mark = Mark::Horn;
                }
                // An open "uơ" stays as typed (thuở); it becomes ươ when a
                // letter follows, see `append`.
            }
            return true;
        }

        let target = if self.letters[s].base == 'u' {
            Some(s)
        } else {
            (s..e)
                .rev()
                .find(|&i| self.letters[i].base == 'a')
                .or_else(|| (s..e).rev().find(|&i| self.letters[i].base == 'o'))
        };
        let Some(t) = target else {
            return false;
        };
        match self.letters[t].mark {
            Mark::Breve | Mark::Horn => {
                if self.letters[t].from_w {
                    // `ww` gives w.
                    let l = &mut self.letters[t];
                    l.base = 'w';
                    l.mark = Mark::None;
                    l.from_w = false;
                    l.split = false;
                    self.escaped = true;
                    if self.vowel_group().is_none() {
                        self.tone = Tone::Level;
                    }
                } else {
                    self.cancel(t, 'w', idx, upper);
                }
            }
            _ => {
                let m = if self.letters[t].base == 'a' {
                    Mark::Breve
                } else {
                    Mark::Horn
                };
                self.set_mark(t, m, idx);
            }
        }
        true
    }

    fn key_tone(&mut self, t: Tone, k: char, idx: usize, upper: bool) -> bool {
        if self.vowel_group().is_none() {
            return false;
        }
        self.tone_keys = self.tone_keys.saturating_add(1);
        if self.tone == t {
            self.tone = Tone::Level;
            self.escaped = true;
            self.append(k, upper, idx);
        } else {
            self.tone = t;
        }
        true
    }

    fn key_z(&mut self) -> bool {
        if self.tone == Tone::Level || self.vowel_group().is_none() {
            return false;
        }
        self.tone = Tone::Level;
        self.tone_keys = self.tone_keys.saturating_add(1);
        true
    }

    // ----- helpers ------------------------------------------------------

    /// The key at raw index `idx` comes right after the key of letter `i`.
    fn adjacent(&self, i: usize, idx: usize) -> bool {
        self.letters[i].key as usize + 1 == idx
    }

    fn set_mark(&mut self, i: usize, m: Mark, idx: usize) {
        self.letters[i].mark = m;
        self.letters[i].split = !self.adjacent(i, idx);
    }

    /// Doubled key: remove the mark from letter `i` and type the key itself.
    fn cancel(&mut self, i: usize, k: char, idx: usize, upper: bool) {
        self.letters[i].mark = Mark::None;
        self.letters[i].split = false;
        self.escaped = true;
        self.append(k, upper, idx);
    }

    fn is_horned_u(&self, i: usize) -> bool {
        self.letters[i].base == 'u' && self.letters[i].mark == Mark::Horn
    }

    fn append(&mut self, base: char, upper: bool, idx: usize) {
        // "uơ" followed by anything becomes "ươ" (D24): dduowc gives được.
        if self.len >= 2 {
            let p = self.len - 2;
            let u = self.letters[p];
            let o = self.letters[p + 1];
            let q_onset = p == 1 && self.letters[0].base == 'q';
            if !q_onset
                && u.base == 'u'
                && u.mark == Mark::None
                && o.base == 'o'
                && o.mark == Mark::Horn
            {
                self.letters[p].mark = Mark::Horn;
            }
        }
        if self.len < MAX_WORD_KEYS {
            self.letters[self.len] = Letter {
                base,
                mark: Mark::None,
                upper,
                key: idx as u8,
                split: false,
                from_w: false,
            };
            self.len += 1;
        }
    }

    /// The last run of vowels, as `(start, end)`. The `u` of a `qu` onset and
    /// the `i` of a `gi` onset are not part of it when another vowel follows.
    fn vowel_group(&self) -> Option<(usize, usize)> {
        let l = &self.letters[..self.len];
        let mut e = l.len();
        while e > 0 && !is_vowel(l[e - 1].base) {
            e -= 1;
        }
        if e == 0 {
            return None;
        }
        let mut s = e - 1;
        while s > 0 && is_vowel(l[s - 1].base) {
            s -= 1;
        }
        if s == 1 && e - s > 1 {
            let onset = l[0].base;
            let first = l[1].base;
            if (onset == 'q' && first == 'u') || (onset == 'g' && first == 'i') {
                s = 2;
            }
        }
        Some((s, e))
    }

    /// Which letter carries the tone mark (classic placement, D22).
    fn tone_index(&self) -> Option<usize> {
        let (s, e) = self.vowel_group()?;
        // A vowel with a mark takes the tone; for ươ, the ơ.
        if let Some(i) = (s..e).rev().find(|&i| self.letters[i].mark != Mark::None) {
            return Some(i);
        }
        let has_final = e < self.len;
        Some(match e - s {
            1 => s,
            // oa oe uy ai ao ... : first vowel when open (hòa, thủy),
            // second when a final consonant follows (hoàn, thuýnh).
            2 if !has_final => s,
            _ => s + 1,
        })
    }
}

impl fmt::Display for Word {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.output().fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(keys: &str) -> String {
        Word::from_keys(keys).to_string()
    }

    fn standard(keys: &str) -> bool {
        Word::from_keys(keys).is_standard_typing()
    }

    // ----- spec examples (issue acceptance) -----

    #[test]
    fn spec_meeting() {
        assert_eq!(t("meeting"), "mêting");
    }

    #[test]
    fn spec_reset_is_split_double() {
        let w = Word::from_keys("reset");
        assert_eq!(w.to_string(), "rết");
        assert!(w.has_split_double());
        assert!(!w.is_standard_typing());
    }

    #[test]
    fn spec_reets_is_standard() {
        let w = Word::from_keys("reets");
        assert_eq!(w.to_string(), "rết");
        assert!(w.is_standard_typing());
    }

    #[test]
    fn spec_last_and_lats_are_standard() {
        for k in ["last", "lats"] {
            let w = Word::from_keys(k);
            assert_eq!(w.to_string(), "lát", "{k}");
            assert!(w.is_standard_typing(), "{k}");
        }
    }

    #[test]
    fn spec_ddc() {
        assert_eq!(t("ddc"), "đc");
        assert!(standard("ddc"));
    }

    #[test]
    fn spec_off() {
        let w = Word::from_keys("off");
        assert_eq!(w.to_string(), "of");
        assert!(w.is_escaped());
    }

    #[test]
    fn spec_split_doubles_from_rule_3a() {
        for (raw, split_out, std_raw) in [
            ("there", "thể", "theer"),
            ("these", "thế", "thees"),
            ("did", "đi", "ddi"),
            ("theme", "thêm", "theem"),
        ] {
            let w = Word::from_keys(raw);
            assert_eq!(w.to_string(), split_out, "{raw}");
            assert!(w.has_split_double(), "{raw}");
            let s = Word::from_keys(std_raw);
            assert_eq!(s.to_string(), split_out, "{std_raw}");
            assert!(s.is_standard_typing(), "{std_raw}");
        }
    }

    #[test]
    fn spec_tie_words_are_standard() {
        for (raw, out) in [
            ("list", "lít"),
            ("lost", "lót"),
            ("test", "tét"),
            ("mix", "mĩ"),
            ("box", "bõ"),
            ("tax", "tã"),
            ("bus", "bú"),
            ("this", "thí"),
            ("car", "cả"),
            ("gif", "gì"),
            ("max", "mã"),
            ("its", "ít"),
        ] {
            let w = Word::from_keys(raw);
            assert_eq!(w.to_string(), out, "{raw}");
            assert!(w.is_standard_typing(), "{raw}");
        }
    }

    #[test]
    fn spec_non_syllable_outputs() {
        assert_eq!(t("with"), "ưith");
        assert_eq!(t("for"), "fỏ");
        assert_eq!(t("good"), "gôd");
        assert_eq!(t("meet"), "mêt");
    }

    // ----- dd -----

    #[test]
    fn dd_gives_d_stroke() {
        assert_eq!(t("dd"), "đ");
        assert_eq!(t("ddi"), "đi");
        assert_eq!(t("ddoongf"), "đồng");
    }

    #[test]
    fn d_only_changes_a_leading_d() {
        assert_eq!(t("add"), "add");
        assert_eq!(t("ddd"), "dd");
        assert_eq!(t("dddi"), "ddi");
    }

    // ----- circumflex -----

    #[test]
    fn aa_ee_oo() {
        assert_eq!(t("aa"), "â");
        assert_eq!(t("ee"), "ê");
        assert_eq!(t("oo"), "ô");
        assert_eq!(t("caan"), "cân");
        assert_eq!(t("tieengs"), "tiếng");
        assert_eq!(t("muoons"), "muốn");
        assert!(standard("tieengs"));
    }

    #[test]
    fn circumflex_doubled_cancels() {
        assert_eq!(t("aaa"), "aa");
        assert_eq!(t("eee"), "ee");
        assert_eq!(t("ooo"), "oo");
        // after an escape the rest is literal
        assert_eq!(t("aaaa"), "aaa");
    }

    #[test]
    fn circumflex_split_is_flagged() {
        let w = Word::from_keys("asa");
        assert_eq!(w.to_string(), "ấ");
        assert!(w.has_split_double());
        assert!(!Word::from_keys("aas").has_split_double());
    }

    // ----- w -----

    #[test]
    fn aw_ow_uw() {
        assert_eq!(t("aw"), "ă");
        assert_eq!(t("ow"), "ơ");
        assert_eq!(t("uw"), "ư");
        assert_eq!(t("awn"), "ăn");
        assert_eq!(t("mowis"), "mới");
        assert_eq!(t("tuw"), "tư");
    }

    #[test]
    fn w_doubled_cancels() {
        assert_eq!(t("aww"), "aw");
        assert_eq!(t("oww"), "ow");
        assert_eq!(t("uww"), "uw");
    }

    #[test]
    fn w_switches_circumflex_and_breve() {
        assert_eq!(t("aaw"), "ă");
        assert_eq!(t("awa"), "â");
        assert_eq!(t("oow"), "ơ");
        assert_eq!(t("owo"), "ô");
    }

    #[test]
    fn w_chooses_the_right_vowel() {
        assert_eq!(t("muaw"), "mưa");
        assert_eq!(t("cuwus"), "cứu");
        assert_eq!(t("hoawcj"), "hoặc");
        assert_eq!(t("quawng"), "quăng");
        assert_eq!(t("gioiw"), "giơi");
        assert_eq!(t("guiwr"), "gửi");
    }

    #[test]
    fn w_after_vowel_without_target_is_literal() {
        assert_eq!(t("new"), "new");
        assert_eq!(t("tiw"), "tiw");
    }

    #[test]
    fn split_w_is_flagged() {
        let w = Word::from_keys("anw");
        assert_eq!(w.to_string(), "ăn");
        assert!(w.has_split_double());
        assert!(Word::from_keys("awn").is_standard_typing());
    }

    // ----- standalone w (D23) -----

    #[test]
    fn standalone_w_gives_u_horn() {
        assert_eq!(t("w"), "ư");
        assert_eq!(t("wf"), "ừ");
        assert_eq!(t("nhw"), "như");
        assert_eq!(t("tw"), "tư");
        assert!(standard("nhw"));
    }

    #[test]
    fn standalone_ww_gives_w() {
        assert_eq!(t("ww"), "w");
        assert_eq!(t("www"), "ww");
        assert_eq!(t("WW"), "W");
    }

    // ----- uo shorthand (D24) -----

    #[test]
    fn uow_gives_uo_horn() {
        assert_eq!(t("dduowcj"), "được");
        assert_eq!(t("nguowif"), "người");
        assert_eq!(t("truwowngf"), "trường");
        assert_eq!(t("truowngf"), "trường");
        assert_eq!(t("dduocwj"), "được");
        assert!(standard("dduowcj"));
        assert!(standard("nguowif"));
        assert!(!standard("dduocwj"));
    }

    #[test]
    fn open_uow_keeps_u() {
        assert_eq!(t("thuowr"), "thuở");
        assert_eq!(t("huow"), "huơ");
        assert_eq!(t("quow"), "quơ");
        assert_eq!(t("uwow"), "ươ");
    }

    #[test]
    fn uow_doubled_cancels() {
        assert_eq!(t("uoww"), "uow");
        assert_eq!(t("duowcww"), "duocww");
    }

    #[test]
    fn uo_horn_then_o_gives_uo_circumflex() {
        assert_eq!(t("muowo"), "muô");
    }

    // ----- tones -----

    #[test]
    fn tone_keys() {
        assert_eq!(t("as"), "á");
        assert_eq!(t("af"), "à");
        assert_eq!(t("ar"), "ả");
        assert_eq!(t("ax"), "ã");
        assert_eq!(t("aj"), "ạ");
    }

    #[test]
    fn tone_key_without_vowel_is_literal() {
        assert_eq!(t("s"), "s");
        assert_eq!(t("xin"), "xin");
        assert_eq!(t("tra"), "tra");
        assert_eq!(t("rf"), "rf");
    }

    #[test]
    fn tone_key_replaces_tone() {
        assert_eq!(t("asf"), "à");
        assert_eq!(t("tieesngf"), "tiềng");
    }

    #[test]
    fn tone_key_anywhere_after_vowel() {
        for k in ["vieetj", "viejet", "vieejt", "vietej"] {
            let w = Word::from_keys(k);
            assert_eq!(w.to_string(), "việt", "{k}");
        }
        assert!(standard("vieetj"));
        assert!(standard("vieejt"));
        assert!(!standard("vietej"));
        assert!(!standard("viejet"));
    }

    #[test]
    fn doubled_tone_key_cancels() {
        assert_eq!(t("ass"), "as");
        assert_eq!(t("aff"), "af");
        assert_eq!(t("arr"), "ar");
        assert_eq!(t("axx"), "ax");
        assert_eq!(t("ajj"), "aj");
        assert_eq!(t("asss"), "ass");
    }

    #[test]
    fn tone_key_count_and_standard_typing() {
        assert_eq!(Word::from_keys("car").tone_key_count(), 1);
        assert_eq!(Word::from_keys("last").tone_key_count(), 1);
        assert_eq!(Word::from_keys("cars").tone_key_count(), 2);
        assert_eq!(Word::from_keys("hurts").tone_key_count(), 2);
        assert_eq!(Word::from_keys("caz").tone_key_count(), 0);
        assert_eq!(Word::from_keys("casz").tone_key_count(), 2);
        assert_eq!(Word::from_keys("sa").tone_key_count(), 0);
        assert!(Word::from_keys("car").is_standard_typing());
        assert!(Word::from_keys("last").is_standard_typing());
        for k in ["cars", "bars", "hurts", "casz"] {
            assert!(!Word::from_keys(k).is_standard_typing(), "{k}");
        }
    }

    #[test]
    fn z_removes_tone() {
        assert_eq!(t("asz"), "a");
        assert_eq!(t("vieetjz"), "viêt");
        assert_eq!(t("az"), "az");
        assert_eq!(t("z"), "z");
    }

    // ----- tone placement (classic, D22) -----

    #[test]
    fn tone_on_single_vowel_and_marked_vowel() {
        assert_eq!(t("tooir"), "tổi");
        assert_eq!(t("muwaf"), "mừa");
        assert_eq!(t("khuyeens"), "khuyến");
        assert_eq!(t("nguowif"), "người");
    }

    #[test]
    fn tone_classic_open_two_vowels() {
        assert_eq!(t("hoaf"), "hòa");
        assert_eq!(t("khoer"), "khỏe");
        assert_eq!(t("thuyr"), "thủy");
        assert_eq!(t("mais"), "mái");
        assert_eq!(t("mias"), "mía");
        assert_eq!(t("muas"), "múa");
    }

    #[test]
    fn tone_two_vowels_with_final() {
        assert_eq!(t("hoanf"), "hoàn");
        assert_eq!(t("toans"), "toán");
        assert_eq!(t("huyts"), "huýt");
    }

    #[test]
    fn tone_three_vowels() {
        assert_eq!(t("khoais"), "khoái");
        assert_eq!(t("xoays"), "xoáy");
        assert_eq!(t("khuyur"), "khuỷu");
    }

    #[test]
    fn tone_with_qu_and_gi_onsets() {
        assert_eq!(t("quas"), "quá");
        assert_eq!(t("quys"), "quý");
        assert_eq!(t("gias"), "giá");
        assert_eq!(t("gif"), "gì");
        assert_eq!(t("giuwax"), "giữa");
        assert_eq!(t("gieengs"), "giếng");
    }

    #[test]
    fn tone_moves_as_letters_arrive() {
        assert_eq!(t("thies"), "thíe");
        assert_eq!(t("thiesu"), "thiéu");
        assert_eq!(t("thiesue"), "thiếu");
        assert_eq!(t("hoaf"), "hòa");
        assert_eq!(t("hoafn"), "hoàn");
    }

    // ----- case -----

    #[test]
    fn capitalised_words() {
        assert_eq!(t("Vieetj"), "Việt");
        assert_eq!(t("DDaf"), "Đà");
        assert_eq!(t("Ddaf"), "Đà");
        assert_eq!(t("Nguowif"), "Người");
        assert_eq!(t("Uw"), "Ư");
        assert_eq!(t("W"), "Ư");
        assert_eq!(t("Meeting"), "Mêting");
    }

    #[test]
    fn all_caps_words() {
        assert_eq!(t("VIEETJ"), "VIỆT");
        assert_eq!(t("DDUOWCJ"), "ĐƯỢC");
        assert_eq!(t("NGUOWIF"), "NGƯỜI");
        assert_eq!(t("HOAF"), "HÒA");
        assert_eq!(t("OFF"), "OF");
        assert_eq!(t("ASS"), "AS");
        assert_eq!(t("WF"), "Ừ");
    }

    #[test]
    fn mixed_case_modifier_keeps_target_case() {
        // The modifier key's case does not change the letter it modifies.
        assert_eq!(t("vIEEtj"), "vIỆt");
        assert_eq!(t("aA"), "â");
        assert_eq!(t("Aa"), "Â");
        assert_eq!(t("aS"), "á");
        assert_eq!(t("aSS"), "aS");
    }

    // ----- buffers and queries -----

    #[test]
    fn raw_keys_are_kept_exactly() {
        let w = Word::from_keys("Nguowif");
        let raw: String = w.raw().iter().collect();
        assert_eq!(raw, "Nguowif");
        assert_eq!(w.output().len(), 5);
    }

    #[test]
    fn output_equals_raw_when_telex_changes_nothing() {
        assert!(Word::from_keys("the").output_equals_raw());
        assert!(Word::from_keys("man").output_equals_raw());
        assert!(!Word::from_keys("meeting").output_equals_raw());
        assert!(!Word::from_keys("off").output_equals_raw());
    }

    #[test]
    fn vietnamese_mark_query() {
        assert!(Word::from_keys("ddi").has_vietnamese_mark());
        assert!(Word::from_keys("as").has_vietnamese_mark());
        assert!(!Word::from_keys("ass").has_vietnamese_mark());
        assert!(!Word::from_keys("the").has_vietnamese_mark());
    }

    #[test]
    fn non_letters_are_literal() {
        assert_eq!(t("a1s"), "á1");
        assert_eq!(t("v2"), "v2");
    }

    #[test]
    fn overflow_is_reported() {
        let mut w = Word::new();
        for _ in 0..MAX_WORD_KEYS {
            assert!(w.push_key('b'));
        }
        assert!(!w.is_overflow());
        assert!(!w.push_key('b'));
        assert!(w.is_overflow());
        assert_eq!(w.raw().len(), MAX_WORD_KEYS);
    }

    #[test]
    fn clear_resets_everything() {
        let mut w = Word::from_keys("ass");
        w.clear();
        assert!(w.is_empty());
        assert!(!w.is_escaped());
        w.push_key('a');
        w.push_key('s');
        assert_eq!(w.to_string(), "á");
    }
}
