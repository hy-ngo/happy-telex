//! Smart touch (SPEC section 7, Android; D74): which key a tap near the edge
//! of a key means.

use happy_telex_core::Engine;

/// Types `before`, then taps `touched` near the edge of the `near` keys.
/// Returns the key the engine picks.
fn pick(before: &str, touched: char, near: &str) -> char {
    let mut e = Engine::new();
    for c in before.chars() {
        let _ = if c.is_alphanumeric() {
            e.feed_key(c)
        } else {
            e.feed_boundary(c)
        };
    }
    let keys: Vec<char> = std::iter::once(touched).chain(near.chars()).collect();
    keys[e.choose_key(&keys)]
}

#[test]
fn an_impossible_key_gives_way_to_the_neighbour() {
    assert_eq!(pick("ng", 'y', "u"), 'u');
    assert_eq!(pick("nh", 'j', "u"), 'u');
    assert_eq!(pick("xin nh", 'j', "u"), 'u');
    assert_eq!(pick("meet", 'k', "i"), 'i');
}

#[test]
fn a_possible_key_is_always_kept() {
    assert_eq!(pick("nh", 'u', "y"), 'u');
    assert_eq!(pick("nh", 'i', "u"), 'i');
    assert_eq!(pick("meet", 'i', "o"), 'i');
    // Telex keys count: `s` after a vowel is a tone, `w` makes ư.
    assert_eq!(pick("co", 's', "a"), 's');
    assert_eq!(pick("nh", 'w', "e"), 'w');
}

#[test]
fn the_nearest_possible_neighbour_wins() {
    assert_eq!(pick("nh", 'k', "jiu"), 'i');
}

#[test]
fn nothing_fits_so_the_tap_stands() {
    assert_eq!(pick("nh", 'j', "hk"), 'j');
    assert_eq!(pick("nh", 'j', ""), 'j');
}

#[test]
fn a_first_key_and_a_word_of_neither_language_are_left_alone() {
    assert_eq!(pick("", 'q', "a"), 'q');
    assert_eq!(pick("vkl", 'j', "u"), 'j');
}

#[test]
fn abbreviations_with_d_are_left_alone() {
    assert_eq!(pick("dd", 'c', "v"), 'c');
    assert_eq!(pick("dd", 'k', "i"), 'k');
}

#[test]
fn capitals_code_and_escapes_are_left_alone() {
    assert_eq!(pick("TP", 'H', "U"), 'H');
    assert_eq!(pick("file.nh", 'j', "u"), 'j'); // rule 0
    assert_eq!(pick("nh1", 'j', "u"), 'j'); // rule 0
    assert_eq!(pick("ass", 'k', "o"), 'k'); // doubled-key escape
}

#[test]
fn choosing_changes_nothing() {
    let mut e = Engine::new();
    for c in "nh".chars() {
        let _ = e.feed_key(c);
    }
    let before = format!("{e:?}");
    let _ = e.choose_key(&['j', 'u']);
    let _ = e.choose_key(&[]);
    assert_eq!(format!("{e:?}"), before);
}
