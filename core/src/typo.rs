//! Fixes a finished word with one wrong key: the key next to the one meant
//! (`reqyest`, request; DECISIONS D84).
//!
//! Only for words of five keys or more that are neither English, nor a
//! Vietnamese word, nor in the list of words to leave alone (names, brands).
//! A syllable that is spelled right but that nobody writes (`trỏe`, trở) is a
//! slip too, unless [`RARE`] has it (D90). And only when one candidate is far more frequent than all others
//! together and no candidate is in the other language (`frong`: front, trong).
//! No allocation, no OS calls.

use crate::english::{self, MAX_WORD_LEN};
use crate::syllable::is_valid_syllable;
use crate::telex::Word;
use crate::typo_data::{EN_ZIPF, KEEP, VI_ZIPF};
use crate::used;

/// Shortest word that is fixed, in keys.
const MIN_KEYS: usize = 5;
/// The best candidate must hold this share of the frequency, in percent.
const MIN_SHARE: u64 = 90;

/// Real words that the list of used syllables lacks and that would be changed
/// to a more frequent one (`ngác` in "ngơ ngác", ngắc). Left alone (D90).
/// Written by hand for this project. Lowercase, sorted.
#[rustfmt::skip]
const RARE: &[&str] = &[
    "buỳnh", "bạnh", "bấng", "bẩu", "bẫm", "bậm", "bậu", "bẵng", "bặng", "bển", "bọng", "bợp",
    "bợt", "bủng", "bứng", "bửng", "bựng", "choãng", "choèn", "choạt", "choẹt", "chành", "chám",
    "chèm", "chèng", "chõng", "chĩnh", "chũng", "chạnh", "chạo", "chầng", "chầy", "chẫm",
    "chẫu", "chậc", "chặp", "chẽm", "chẽn", "chễ", "chện", "chịp", "chỏm", "chồm", "chộc",
    "chộn", "chới", "chời", "chụt", "chủi", "chủn", "cưỡu", "cẩng", "cẫm", "cậm", "cắng",
    "cằng", "cồm", "cổn", "cộn", "cờn", "cức", "cừi", "cựng", "diếc", "diến", "doái", "dãnh",
    "dích", "dõng", "dướp", "dậc", "dắc", "dằng", "dẵm", "dặng", "dềm", "dọng", "dỏng", "dổm",
    "dộp", "dợn", "dợt", "dứu", "ghìn", "ghẹn", "ghệ", "ghịt", "giàm", "giái", "giãng", "giạn",
    "giấn", "giầng", "giẫy", "giậm", "giậy", "giằn", "giẵm", "giặn", "giềm", "giềnh", "giọi",
    "giọp", "giốc", "giồn", "giớn", "guộc", "gòng", "gậc", "gậm", "gằn", "gằng", "gặng", "gồng",
    "gộc", "gỡm", "gừa", "hoải", "hoẳng", "héng", "hẩu", "hẩy", "hẫng", "hậc", "hẳm", "hặc",
    "hềnh", "hịch", "hổm", "hợm", "hửi", "hửng", "khoáy", "khoảm", "khuỳu", "khài", "khào",
    "kháo", "kháy", "khòi", "khấc", "khấm", "khấp", "khẩm", "khẩy", "khằn", "khặp", "khệ",
    "khới", "khừ", "khự", "kiềng", "kiễng", "kển", "kểnh", "kện", "liếng", "liếp", "liểng",
    "loái", "loáy", "lèng", "lảnh", "lấc", "lẩng", "lậm", "lằm", "lẵm", "lẵng", "lặm", "lềnh",
    "lểu", "lồm", "lổn", "lổng", "lộm", "lờm", "lởi", "lợt", "lựi", "miều", "miểng", "miểu",
    "muốt", "mèng", "mõng", "mướm", "mấp", "mẩm", "mắp", "mằn", "mằng", "mẳn", "mặm", "mếu",
    "mềnh", "mứa", "mửng", "nghì", "nghẻo", "nghẽ", "nghể", "nghện", "ngoành", "ngoãm", "ngoạp",
    "ngoải", "ngoảng", "nguếch", "ngàu", "ngác", "ngáu", "ngãng", "ngòm", "ngóe", "ngóp",
    "ngõng", "ngúc", "ngún", "ngúng", "ngút", "ngảnh", "ngảy", "ngấp", "ngẩu", "ngẩy", "ngẫn",
    "ngật", "ngậu", "ngằng", "ngẳng", "ngọp", "ngồn", "ngộn", "ngớt", "ngợ", "ngợt", "ngụa",
    "ngụt", "ngứ", "ngừi", "ngửng", "nhoài", "nhoái", "nhoáy", "nhoèn", "nhoét", "nhoẹt",
    "nhày", "nhách", "nháng", "nhóng", "nhóp", "nhùi", "nhùng", "nhướng", "nhạnh", "nhảnh",
    "nhảu", "nhấy", "nhẩm", "nhẩn", "nhậy", "nhắp", "nhẳng", "nhẹm", "nhẹo", "nhịt", "nhọp",
    "nhỏm", "nhốn", "nhồn", "nhộp", "nhời", "nhờm", "nhởn", "nhợ", "nhụt", "nhủi", "nhừa",
    "niểng", "nuộc", "nánh", "nãng", "nõng", "nũng", "nướu", "nườn", "nẩu", "nẫng", "nậng",
    "nồm", "nột", "nớp", "nờm", "nợp", "oàng", "oành", "oách", "oạch", "oằn", "oẳng", "oặc",
    "oặt", "phiễu", "phành", "phèm", "phéo", "phìm", "phùi", "phẫy", "phắn", "phắt", "phằng",
    "phặt", "phỉnh", "phịt", "phổng", "phủng", "quành", "quánh", "quạng", "quạo", "quạu",
    "quẫy", "quắn", "quằm", "quặn", "quặt", "quờ", "riễu", "riệt", "rười", "rượi", "rấm", "rắt",
    "rằn", "rặc", "rặt", "rỉnh", "rốp", "rổn", "rộc", "rộm", "rờm", "rởn", "rủng", "rửng",
    "soài", "soãi", "suồng", "sước", "sượng", "sượt", "sặm", "sặp", "sặt", "sền", "sịch", "sồn",
    "sổi", "sộn", "sột", "sựng", "thiếm", "thiềm", "thài", "thàu", "tháu", "tháy", "thãi",
    "thèng", "thóa", "thót", "thùa", "thũng", "thườn", "thạp", "thẩu", "thẫn", "thẹo", "thọt",
    "thỏng", "thồ", "thồn", "thỗn", "thộc", "thủa", "thừ", "troẹt", "trành", "tràu", "tròm",
    "trùn", "trạnh", "trản", "trảu", "trẩu", "trẩy", "trằm", "trặt", "trẹp", "trịt", "trọe",
    "trồ", "trổi", "trổng", "tuẫn", "tướt", "tưởi", "tắng", "tặn", "tếu", "tểu", "tọng", "tỏng",
    "tồng", "tợm", "tửng", "vãnh", "vích", "vược", "vạnh", "vậm", "vập", "vằng", "vẳng", "vặc",
    "vền", "vịch", "vống", "vộp", "vởn", "vợi", "xiểm", "xiểng", "xiệc", "xoàn", "xoải", "xuề",
    "xuổng", "xành", "xình", "xính", "xòng", "xạch", "xấc", "xầm", "xập", "xậu", "xằm", "xịch",
    "xồm", "xồng", "xổng", "xớm", "xởi", "xợt", "đèm", "đét", "đìa", "đót", "đùm", "đũng",
    "đảnh", "đật", "đằm", "đằn", "đẵn", "đẹt", "đọi", "đọt", "đớ", "đởm", "đợ", "đụt", "đủng",
    "đứ", "đừ", "ườn", "ượt", "ằng", "ẳng", "ừng",
];

/// Vulgar words. Never the result of a fix (D90). Sorted.
const VULGAR: &[&str] = &[
    "buồi", "cặc", "cứt", "dái", "lồn", "đéo", "đít", "đù", "đĩ", "địt", "đụ",
];

/// The keys whose centre is next to each letter's on a QWERTY keyboard.
const NEAR: [&[u8]; 26] = [
    b"qswz",   // a
    b"ghnv",   // b
    b"dfvx",   // c
    b"cefrsx", // d
    b"drsw",   // e
    b"cdgrtv", // f
    b"bfhtvy", // g
    b"bgjnuy", // h
    b"jkou",   // i
    b"hikmnu", // j
    b"ijlmo",  // k
    b"kop",    // l
    b"jkn",    // m
    b"bhjm",   // n
    b"iklp",   // o
    b"lo",     // p
    b"aw",     // q
    b"deft",   // r
    b"adewxz", // s
    b"fgry",   // t
    b"hijy",   // u
    b"bcfg",   // v
    b"aeqs",   // w
    b"cdsz",   // x
    b"ghtu",   // y
    b"asx",    // z
];

/// What a mistyped word should have been.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Fix {
    word: Word,
    vietnamese: bool,
}

impl Fix {
    /// Writes the text into `buf`; returns its length.
    pub(crate) fn text(&self, buf: &mut [char; crate::telex::MAX_WORD_KEYS]) -> usize {
        let out = self.word.output();
        let text = if self.vietnamese {
            out.as_chars()
        } else {
            self.word.raw()
        };
        buf[..text.len()].copy_from_slice(text);
        text.len()
    }
}

/// The fix for `word`, if it is a clear one.
pub(crate) fn fix(word: &Word) -> Option<Fix> {
    let raw = word.raw();
    // Capitals inside a word: a name, an acronym or a code.
    let out = word.output();
    let out = out.as_chars();
    let valid = is_valid_syllable(out);
    if raw.len() < MIN_KEYS
        || raw.len() > MAX_WORD_LEN
        || !raw[0].is_ascii_alphabetic()
        || !raw[1..].iter().all(char::is_ascii_lowercase)
        || (valid && !is_unused(word))
    {
        return None;
    }
    let mut buf = [0u8; MAX_WORD_LEN];
    for (d, &c) in buf.iter_mut().zip(raw) {
        *d = c.to_ascii_lowercase() as u8;
    }
    let keys = &mut buf[..raw.len()];
    if english::position(as_str(keys)).is_some() || english::find(KEEP[keys.len()], keys).is_some()
    {
        return None;
    }
    let (mut english_seen, mut vietnamese_seen) = (false, false);
    let (mut best, mut best_weight, mut total): (Option<Fix>, u64, u64) = (None, 0, 0);
    for i in 0..keys.len() {
        let typed = keys[i];
        for &k in NEAR[usize::from(typed - b'a')] {
            keys[i] = k;
            let mut w = Word::new();
            for (n, &c) in keys.iter().enumerate() {
                let c = char::from(c);
                w.push_key(if n == 0 && raw[0].is_ascii_uppercase() {
                    c.to_ascii_uppercase()
                } else {
                    c
                });
            }
            let en = english::position(as_str(keys)).map_or(0, |(n, i)| frequency(EN_ZIPF[n][i]));
            let vi = vietnamese(&w);
            english_seen |= en > 0;
            vietnamese_seen |= vi > 0;
            if english_seen && vietnamese_seen {
                return None;
            }
            for (weight, vietnamese) in [(en, false), (vi, true)] {
                total += weight;
                if weight > best_weight {
                    best_weight = weight;
                    best = Some(Fix {
                        word: w,
                        vietnamese,
                    });
                }
            }
        }
        keys[i] = typed;
    }
    // A syllable never becomes an English word.
    best.filter(|f| best_weight * 100 >= total * MIN_SHARE && (f.vietnamese || !valid))
        .filter(|f| !(f.vietnamese && listed(VULGAR, f.word.output().as_chars())))
}

/// The word is a syllable with marks that nobody writes (`trỏe`). Without
/// marks it may be an abbreviation or a name.
fn is_unused(w: &Word) -> bool {
    let out = w.output();
    let out = out.as_chars();
    !w.output_equals_raw() && w.is_standard_typing() && nobody_writes(out)
}

/// The syllable `out` is neither in use nor on the list of rare but real
/// words: it is spelled right, but nobody writes it (`trỏe`, `pó`).
pub(crate) fn nobody_writes(out: &[char]) -> bool {
    used::position(out).is_none() && !listed(RARE, out)
}

fn listed(list: &[&str], out: &[char]) -> bool {
    let lower = out.iter().flat_map(|c| c.to_lowercase());
    list.binary_search_by(|e| e.chars().cmp(lower.clone()))
        .is_ok()
}

/// The word is typed in standard order but for a last `w` after the tone key
/// (`trorw` for `trowr`), a common habit.
fn is_w_after_tone(w: &Word) -> bool {
    let [start @ .., tone @ ('s' | 'f' | 'r' | 'x' | 'j'), last @ 'w'] = w.raw() else {
        return false;
    };
    let mut swapped = Word::new();
    for &c in start.iter().chain([last, tone]) {
        swapped.push_key(c);
    }
    swapped.is_standard_typing() && swapped.output().as_chars() == w.output().as_chars()
}

fn as_str(keys: &[u8]) -> &str {
    std::str::from_utf8(keys).unwrap_or("")
}

/// How often the word's Vietnamese output is written; 0 if it is none.
fn vietnamese(w: &Word) -> u64 {
    let out = w.output();
    if !w.is_standard_typing() && !is_w_after_tone(w) {
        return 0;
    }
    match used::position(out.as_chars()) {
        Some((i, tone)) if is_valid_syllable(out.as_chars()) => frequency(VI_ZIPF[i][tone]),
        _ => 0,
    }
}

/// Occurrences per billion words, from ten times the Zipf value plus `'0'`.
/// 0 for a word too rare to be a candidate.
fn frequency(zipf: u8) -> u64 {
    const TENTH: [u64; 10] = [100, 126, 158, 200, 251, 316, 398, 501, 631, 794];
    let z = usize::from(zipf.saturating_sub(b'0'));
    if z < 20 {
        return 0;
    }
    (0..z / 10).fold(TENTH[z % 10], |f, _| f * 10) / 100
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hand_made_lists() {
        for list in [RARE, VULGAR] {
            assert!(list.windows(2).all(|p| p[0] < p[1]));
        }
        for w in RARE {
            let c: Vec<char> = w.chars().collect();
            assert!(is_valid_syllable(&c), "{w}");
            assert!(used::position(&c).is_none(), "{w} is in the used list");
        }
        let up: Vec<char> = "Ngác".chars().collect();
        assert!(listed(RARE, &up));
    }

    #[test]
    fn tables_line_up() {
        assert_eq!(VI_ZIPF.len(), crate::used_data::USED.len());
        for w in english::words() {
            let (n, i) = english::position(w).unwrap();
            assert!((b'0'..=b'~').contains(&EN_ZIPF[n][i]), "{w}");
        }
        for (n, near) in NEAR.iter().enumerate() {
            let c = b'a' + n as u8;
            for k in *near {
                assert!(NEAR[usize::from(k - b'a')].contains(&c), "{k} {c}");
            }
        }
        for (n, blob) in KEEP.iter().enumerate().skip(1) {
            assert_eq!(blob.len() % n, 0);
            let words: Vec<&[u8]> = blob.chunks(n).collect();
            assert!(words.windows(2).all(|p| p[0] < p[1]));
        }
        assert_eq!(frequency(b'0' + 65), 3_160_000);
    }
}
