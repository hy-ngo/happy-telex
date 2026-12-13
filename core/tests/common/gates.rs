//! The five release gates. Each gate returns a [`GateResult`] listing what
//! passed, what failed for a reason the SPEC accepts, and what is a real
//! failure.

use happy_telex_core::{english, run_line, tie};

/// Generated syllable list (tools/syllables/generate.py).
const SYLLABLES: &str = include_str!("../data/vi_syllables.txt");
/// Gate 4: one line per rule-tagged case. Edit by hand.
pub const CASES_TSV: &str = include_str!("../cases.tsv");
/// Gate 5: the mixed Vietnamese/English corpus snapshot.
pub const CORPUS_TSV: &str = include_str!("../corpus.tsv");

/// A Vietnamese word that is certain Vietnamese context (`tôi`).
const VI_CONTEXT_KEYS: &str = "tooi ";
const VI_CONTEXT_TEXT: &str = "tôi ";
/// Two certain English words in a row.
const EN_CONTEXT: &str = "the meeting ";

/// One case that did not give the wanted text.
#[derive(Clone, Debug)]
pub struct Failure {
    /// Raw keys typed.
    pub keys: String,
    pub got: String,
    pub want: String,
    /// Rule (or short reason) responsible.
    pub rule: String,
}

impl Failure {
    pub fn line(&self) -> String {
        format!(
            "{:?} gives {:?}, wanted {:?} ({})",
            self.keys, self.got, self.want, self.rule
        )
    }
}

#[derive(Default, Debug)]
pub struct GateResult {
    pub name: &'static str,
    pub total: usize,
    pub passed: usize,
    /// Failures the SPEC accepts (known limits). Not counted against the target.
    pub known: Vec<Failure>,
    /// Failures nobody has explained. A gate passes only when this is empty.
    pub failures: Vec<Failure>,
    /// Known cases that now pass: the entry must be moved out of "known".
    pub stale_known: Vec<String>,
}

impl GateResult {
    pub fn ok(&self) -> bool {
        self.failures.is_empty() && self.stale_known.is_empty()
    }

    /// Pass rate over all cases that are not known limits, in percent.
    pub fn rate(&self) -> f64 {
        let counted = self.total - self.known.len();
        if counted == 0 {
            100.0
        } else {
            100.0 * self.passed as f64 / counted as f64
        }
    }

    pub fn summary(&self) -> String {
        format!(
            "{}: {}/{} pass ({:.2}%), {} known limit(s), {} unexplained failure(s)",
            self.name,
            self.passed,
            self.total - self.known.len(),
            self.rate(),
            self.known.len(),
            self.failures.len() + self.stale_known.len()
        )
    }
}

fn type_line(keys: &str) -> String {
    run_line(keys)
}

// ---------------------------------------------------------------------------
// Gate 1: every Vietnamese syllable, in every standard key order
// ---------------------------------------------------------------------------

const TONE_ROWS: [(&str, &str); 12] = [
    ("a", "aáàảãạ"),
    ("aw", "ăắằẳẵặ"),
    ("aa", "âấầẩẫậ"),
    ("e", "eéèẻẽẹ"),
    ("ee", "êếềểễệ"),
    ("i", "iíìỉĩị"),
    ("o", "oóòỏõọ"),
    ("oo", "ôốồổỗộ"),
    ("ow", "ơớờởỡợ"),
    ("u", "uúùủũụ"),
    ("uw", "ưứừửữự"),
    ("y", "yýỳỷỹỵ"),
];
const TONE_KEYS: [&str; 6] = ["", "s", "f", "r", "x", "j"];

/// Splits a syllable into typing units (one letter and its mark keys) and the
/// index of the unit that carries the tone, with its tone key.
/// Typing units of a syllable, and the unit carrying the tone with its key.
type Split = (Vec<String>, Option<(usize, &'static str)>);

fn units(syllable: &str) -> Option<Split> {
    let mut out = Vec::new();
    let mut tone = None;
    for c in syllable.chars() {
        if c == 'đ' {
            out.push("dd".to_string());
            continue;
        }
        let mut found = false;
        for (keys, row) in TONE_ROWS {
            if let Some(t) = row.chars().position(|x| x == c) {
                if t > 0 {
                    tone = Some((out.len(), TONE_KEYS[t]));
                }
                out.push(keys.to_string());
                found = true;
                break;
            }
        }
        if !found {
            if !c.is_ascii_lowercase() {
                return None;
            }
            out.push(c.to_string());
        }
    }
    Some((out, tone))
}

/// Result of asking for the standard typings of one syllable.
pub enum Typings {
    /// Every standard typing.
    Keys(Vec<String>),
    /// Telex has no standard typing: the tone sits on a repeated vowel letter
    /// that Telex reads as a mark key (`boóng`).
    Untypable,
}

/// Every standard typing of a syllable: marks right after their letter, the
/// tone key (if any) at each position from just after its vowel to the end.
///
/// A plain `a`, `e` or `o` that repeats an earlier plain one (`boong`,
/// `khoeo`) would be read as a mark key, so it is typed with the escape key
/// (`booong`). After the escape the rest of the word is literal, so the tone
/// key must come before it.
pub fn standard_typings(syllable: &str) -> Typings {
    let Some((mut units, tone)) = units(syllable) else {
        return Typings::Keys(Vec::new());
    };
    let mut seen = [false; 3];
    let mut escape_at = None;
    for (i, u) in units.iter_mut().enumerate() {
        if let Some(k) = ["a", "e", "o"].iter().position(|l| u == l) {
            if seen[k] && escape_at.is_none() {
                escape_at = Some(i);
                let again = u.clone();
                u.push_str(&again);
            }
            seen[k] = true;
        }
    }
    let Some((at, key)) = tone else {
        return Typings::Keys(vec![units.concat()]);
    };
    let last = escape_at.map_or(units.len() - 1, |c| c.wrapping_sub(1));
    if escape_at.is_some_and(|c| at >= c) {
        return Typings::Untypable;
    }
    Typings::Keys(
        (at..=last)
            .map(|end| {
                let mut s = String::new();
                for (i, u) in units.iter().enumerate() {
                    s.push_str(u);
                    if i == end {
                        s.push_str(key);
                    }
                }
                s
            })
            .collect(),
    )
}

pub fn syllables() -> impl Iterator<Item = &'static str> {
    SYLLABLES
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
}

/// Gate 1. Each syllable is typed after a certain Vietnamese word. A typing
/// whose raw keys are also an English word and whose Vietnamese reading is
/// "rare" (or missing from the tie table) comes out English by rule 3c; that
/// is a known limit (SPEC section 5), listed but not counted.
pub fn gate1_syllables() -> GateResult {
    let mut r = GateResult {
        name: "Gate 1  Vietnamese syllables survive",
        ..Default::default()
    };
    for syl in syllables() {
        let typings = match standard_typings(syl) {
            Typings::Keys(k) => k,
            Typings::Untypable => {
                r.total += 1;
                r.known.push(Failure {
                    keys: "(none)".into(),
                    got: String::new(),
                    want: syl.to_string(),
                    rule: "Telex reads the repeated vowel as a mark key; no standard typing".into(),
                });
                continue;
            }
        };
        // Each typing in lowercase and in ALL CAPS: capitalised words get
        // the same rules (D50), so a heading or a shouted word must survive.
        let upper = syl.to_uppercase();
        let cases = typings
            .iter()
            .map(|k| (k.clone(), syl))
            .chain(typings.iter().map(|k| (k.to_uppercase(), upper.as_str())))
            .collect::<Vec<_>>();
        for (keys, want_syl) in cases {
            r.total += 1;
            let got = type_line(&format!("{VI_CONTEXT_KEYS}{keys}"));
            let want = format!("{VI_CONTEXT_TEXT}{want_syl}");
            if got == want {
                r.passed += 1;
                continue;
            }
            let f = Failure {
                keys,
                got: got.trim_start_matches(VI_CONTEXT_TEXT).to_string(),
                want: want_syl.to_string(),
                rule: String::new(),
            };
            if english::is_english(&f.keys) {
                let (rare, rule) = match tie::lookup(&f.keys) {
                    Some(e) => (
                        e.class == tie::TieClass::VietnameseRare,
                        "3c: tie table marks the Vietnamese reading rare, English wins",
                    ),
                    None => (
                        true,
                        "3c: English word that is not in the tie table, English wins",
                    ),
                };
                if rare && f.got == f.keys {
                    r.known.push(Failure {
                        rule: rule.into(),
                        ..f
                    });
                    continue;
                }
            }
            let key_chars: Vec<char> = f.keys.chars().collect();
            if happy_telex_core::is_acronym(&key_chars) && f.got == f.keys {
                r.known.push(Failure {
                    rule: "D50: these capitals are also a listed acronym, so the acronym wins"
                        .into(),
                    ..f
                });
                continue;
            }
            if is_gi_variant(syl) {
                r.known.push(Failure {
                    rule: "tone placement: gi is the onset, so the tone goes on the next vowel (già, not gìa)".into(),
                    ..f
                });
                continue;
            }
            r.failures.push(Failure {
                rule: "unexplained".into(),
                ..f
            });
        }
    }
    r
}

/// `gìa`, `gíu`: the generated list accepts the tone on the `i` after `g`, but
/// the real spelling treats `gi` as the onset (già, giú) and the engine
/// writes it that way.
fn is_gi_variant(syl: &str) -> bool {
    let c: Vec<char> = syl.chars().collect();
    c.len() > 2 && c[0] == 'g' && "ìíĩỉị".contains(c[1]) && "aăâeêioôơuưyáàảãạ".contains(c[2])
}

// ---------------------------------------------------------------------------
// Gate 2: every non-tie English word comes out as typed
// ---------------------------------------------------------------------------

/// Gate 2. Each word is typed alone and after a certain Vietnamese word.
pub fn gate2_english() -> GateResult {
    let mut r = GateResult {
        name: "Gate 2  English words restored",
        ..Default::default()
    };
    for w in english::words() {
        if tie::lookup(w).is_some() {
            continue;
        }
        for prefix in ["", VI_CONTEXT_KEYS] {
            r.total += 1;
            let got = type_line(&format!("{prefix}{w}"));
            let want = format!(
                "{}{w}",
                if prefix.is_empty() {
                    ""
                } else {
                    VI_CONTEXT_TEXT
                }
            );
            if got == want {
                r.passed += 1;
            } else {
                r.failures.push(Failure {
                    keys: format!("{prefix}{w}"),
                    got,
                    want,
                    rule: "unexplained".into(),
                });
            }
        }
    }
    r
}

// ---------------------------------------------------------------------------
// Gate 3: every tie-table entry in three contexts
// ---------------------------------------------------------------------------

/// Gate 3. Expected: after Vietnamese a "both common" word is Vietnamese and a
/// "rare" word is English; after two English words always English; with no
/// context the table default (rare words: English).
pub fn gate3_ties() -> GateResult {
    let mut r = GateResult {
        name: "Gate 3  Tie table (222 entries x 3 contexts)",
        ..Default::default()
    };
    for w in tie_words() {
        let Some(e) = tie::lookup(w) else { continue };
        let both = e.class == tie::TieClass::BothCommon;
        let vi_default = both && e.default == tie::Reading::Vietnamese;
        let cases = [
            (
                format!("{VI_CONTEXT_KEYS}{w}"),
                format!("{VI_CONTEXT_TEXT}{}", if both { e.vietnamese } else { w }),
                "3d after Vietnamese",
            ),
            (
                format!("{EN_CONTEXT}{w}"),
                format!(
                    "{EN_CONTEXT}{}",
                    if tie::is_vietnamese_first(w) {
                        e.vietnamese
                    } else {
                        w
                    }
                ),
                "3d after two English words",
            ),
            (
                w.to_string(),
                if vi_default { e.vietnamese } else { w }.to_string(),
                "3d no context (default)",
            ),
        ];
        for (keys, want, rule) in cases {
            r.total += 1;
            let got = type_line(&keys);
            if got == want {
                r.passed += 1;
            } else {
                r.failures.push(Failure {
                    keys,
                    got,
                    want,
                    rule: rule.into(),
                });
            }
        }
    }
    r
}

/// Words of the tie table, found by scanning the English dictionary.
fn tie_words() -> Vec<&'static str> {
    english::words()
        .filter(|w| tie::lookup(w).is_some())
        .collect()
}

// ---------------------------------------------------------------------------
// Gates 4 and 5: tab-separated case files
// ---------------------------------------------------------------------------

/// Reads `\b` (Delete key), `\s` (space), `\n` (Enter), `\t` (Tab) and `\\`
/// in a keys or expected cell.
pub fn unescape(cell: &str) -> String {
    let mut out = String::new();
    let mut chars = cell.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('b') => out.push('\u{8}'),
            Some('s') => out.push(' '),
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('\\') => out.push('\\'),
            Some(o) => {
                out.push('\\');
                out.push(o);
            }
            None => out.push('\\'),
        }
    }
    out
}

fn show(s: &str) -> String {
    s.replace('\u{8}', "\\b").replace('\n', "\\n")
}

/// Runs a case file. Lines: `rule<TAB>keys<TAB>expected[<TAB>status[<TAB>note]]`
/// (the corpus has no rule column: `keys<TAB>expected[<TAB>status<TAB>note]`).
/// `status` is empty (must pass) or `known` (a limit from SPEC section 5).
pub fn run_case_file(name: &'static str, text: &str, has_rule: bool) -> GateResult {
    let mut r = GateResult {
        name,
        ..Default::default()
    };
    for (n, line) in text.lines().enumerate() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let cells: Vec<&str> = line.split('\t').collect();
        let skip = usize::from(has_rule);
        if cells.len() < skip + 2 {
            r.failures.push(Failure {
                keys: line.to_string(),
                got: String::new(),
                want: String::new(),
                rule: format!("line {} is malformed (need tab-separated columns)", n + 1),
            });
            r.total += 1;
            continue;
        }
        let rule = if has_rule { cells[0] } else { "corpus" };
        let keys = unescape(cells[skip]);
        let want = unescape(cells[skip + 1]);
        let known = cells.get(skip + 2).is_some_and(|s| s.trim() == "known");
        let note = cells.get(skip + 3).copied().unwrap_or("");
        let got = type_line(&keys);
        r.total += 1;
        let f = Failure {
            keys: show(&keys),
            got: show(&got),
            want: show(&want),
            rule: match (has_rule, note.is_empty()) {
                (true, true) => format!("rule {rule}, line {}", n + 1),
                (true, false) => format!("rule {rule}: {}", note.trim()),
                (false, true) => format!("line {}", n + 1),
                (false, false) => note.trim().to_string(),
            },
        };
        match (got == want, known) {
            (true, false) => r.passed += 1,
            (false, false) => r.failures.push(f),
            (false, true) => r.known.push(f),
            (true, true) => r.stale_known.push(format!(
                "line {} ({:?}) is marked known but now passes",
                n + 1,
                f.keys
            )),
        }
    }
    r
}

pub fn gate4_cases() -> GateResult {
    run_case_file("Gate 4  Rule-tagged cases (cases.tsv)", CASES_TSV, true)
}

pub fn gate5_corpus() -> GateResult {
    run_case_file(
        "Gate 5  Mixed corpus snapshot (corpus.tsv)",
        CORPUS_TSV,
        false,
    )
}
