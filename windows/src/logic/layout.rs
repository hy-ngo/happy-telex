//! Which keyboard layouts happyTelex works with (SPEC 6, rule 5).

const LANG_VIETNAMESE: u16 = 0x2A;
const LANG_JAPANESE: u16 = 0x11;
const LANG_KOREAN: u16 = 0x12;
const LANG_CHINESE: u16 = 0x04;

/// Whether to be active under a layout.
///
/// - `hkl`: the layout handle; its low word is the language, its high word
///   the layout itself.
/// - `letters`: what the 26 letter keys type.
/// - `vietnamese_method`: Windows says a Vietnamese input method (its own
///   Telex or number-key typing) is the active one.
pub fn is_supported(hkl: u32, letters: &[Option<char>; 26], vietnamese_method: bool) -> bool {
    let language = (hkl & 0x3FF) as u16;
    let device = (hkl >> 16) as u16;
    // Input methods for languages not written with Latin letters. Their
    // layout can look like a plain US keyboard.
    if matches!(language, LANG_JAPANESE | LANG_KOREAN | LANG_CHINESE) || device >> 12 == 0xE {
        return false;
    }
    // The Vietnamese layout types ă â ê ô on its number row: another way of
    // typing Vietnamese. A US layout listed under Vietnamese is fine.
    if device & 0x3FF == LANG_VIETNAMESE && device >> 12 != 0xF {
        return false;
    }
    if language == LANG_VIETNAMESE && vietnamese_method {
        return false;
    }
    letters
        .iter()
        .all(|c| c.is_some_and(|c| c.is_ascii_alphabetic()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn latin() -> [Option<char>; 26] {
        std::array::from_fn(|i| Some((b'A' + i as u8) as char))
    }

    #[test]
    fn plain_latin_layouts_are_supported() {
        for hkl in [
            0x0409_0409, // US
            0x0809_0809, // UK
            0x040C_040C, // French
            0xF001_0409, // US-International or Dvorak
            0x0409_042A, // US layout under the Vietnamese language
        ] {
            assert!(is_supported(hkl, &latin(), false), "{hkl:x}");
        }
    }

    #[test]
    fn other_ways_of_typing_vietnamese_pause() {
        assert!(!is_supported(0x042A_042A, &latin(), false));
        assert!(!is_supported(0x042A_0409, &latin(), false));
        assert!(!is_supported(0x0409_042A, &latin(), true));
        // The answer is about another language: ignore it.
        assert!(is_supported(0x0409_0409, &latin(), true));
    }

    #[test]
    fn input_methods_and_non_latin_layouts_pause() {
        for hkl in [
            0x0411_0411,
            0x0412_0412,
            0x0804_0804,
            0x0404_0404,
            0xE001_0411,
        ] {
            assert!(!is_supported(hkl, &latin(), false), "{hkl:x}");
        }
        let mut russian = latin();
        russian[0] = Some('Ф');
        assert!(!is_supported(0x0419_0419, &russian, false));
        let mut unknown = latin();
        unknown[25] = None;
        assert!(!is_supported(0x0409_0409, &unknown, false));
    }
}
