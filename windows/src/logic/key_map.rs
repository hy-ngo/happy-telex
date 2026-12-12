//! How one key-down is handed to the engine (SPEC 6, rule 1).

/// What the engine is told about a key-down.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeyInput {
    /// A letter or digit.
    Key(char),
    /// Space, punctuation, Enter (`\n`), Tab (`\t`).
    Boundary(char),
    /// A boundary that also moves the cursor away (Shift+Tab): decide the
    /// word, then reset, so no Delete toggle can follow (D36).
    BoundaryThenReset(char),
    /// The Backspace key, the toggle key (D13).
    Delete,
    /// Cursor movement, shortcut, unknown key: forget the word, key passes.
    Reset,
    /// Shift or a lock key on its own: changes nothing.
    Ignore,
}

/// Modifier keys held with a key.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Modifiers {
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
    pub windows: bool,
}

/// Windows virtual key codes used here (winuser.h).
pub mod vk {
    pub const BACK: u16 = 0x08;
    pub const TAB: u16 = 0x09;
    pub const RETURN: u16 = 0x0D;
    pub const SHIFT: u16 = 0x10;
    pub const CAPITAL: u16 = 0x14;
    pub const ESCAPE: u16 = 0x1B;
    pub const SPACE: u16 = 0x20;
    pub const PRIOR: u16 = 0x21;
    pub const DOWN: u16 = 0x28;
    pub const INSERT: u16 = 0x2D;
    pub const DELETE: u16 = 0x2E;
    pub const F1: u16 = 0x70;
    pub const F24: u16 = 0x87;
    pub const NUMLOCK: u16 = 0x90;
    pub const SCROLL: u16 = 0x91;
    pub const LSHIFT: u16 = 0xA0;
    pub const RSHIFT: u16 = 0xA1;
}

/// Classifies a key-down. `text` is what the key types under the layout of
/// the app in front, or None when it types nothing, a dead key, or more than
/// one character.
pub fn classify(key: u16, mods: Modifiers, text: Option<char>) -> KeyInput {
    if matches!(
        key,
        vk::SHIFT | vk::LSHIFT | vk::RSHIFT | vk::CAPITAL | vk::NUMLOCK | vk::SCROLL
    ) {
        return KeyInput::Ignore;
    }
    // Any Ctrl, Alt or Windows combination is a shortcut (paste, undo,
    // Ctrl+Backspace) or an AltGr character: forget the word.
    if mods.control || mods.alt || mods.windows {
        return KeyInput::Reset;
    }
    match key {
        vk::BACK => return KeyInput::Delete,
        vk::RETURN => return KeyInput::Boundary('\n'),
        vk::TAB if mods.shift => return KeyInput::BoundaryThenReset('\t'),
        vk::TAB => return KeyInput::Boundary('\t'),
        vk::SPACE => return KeyInput::Boundary(' '),
        vk::ESCAPE | vk::INSERT | vk::DELETE => return KeyInput::Reset,
        vk::PRIOR..=vk::DOWN | vk::F1..=vk::F24 => return KeyInput::Reset,
        _ => {}
    }
    match text {
        Some(c) if c.is_alphanumeric() => KeyInput::Key(c),
        Some(c) if !c.is_control() => KeyInput::Boundary(c),
        _ => KeyInput::Reset,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: Modifiers = Modifiers {
        shift: false,
        control: false,
        alt: false,
        windows: false,
    };
    const SHIFT: Modifiers = Modifiers {
        shift: true,
        ..NONE
    };

    #[test]
    fn letters_digits_and_boundaries() {
        assert_eq!(classify(0x41, NONE, Some('a')), KeyInput::Key('a'));
        assert_eq!(classify(0x41, SHIFT, Some('A')), KeyInput::Key('A'));
        assert_eq!(classify(0x31, NONE, Some('1')), KeyInput::Key('1'));
        assert_eq!(classify(0x60, NONE, Some('0')), KeyInput::Key('0'));
        assert_eq!(classify(0xBE, NONE, Some('.')), KeyInput::Boundary('.'));
        assert_eq!(classify(0x32, SHIFT, Some('@')), KeyInput::Boundary('@'));
        assert_eq!(
            classify(vk::SPACE, NONE, Some(' ')),
            KeyInput::Boundary(' ')
        );
        assert_eq!(
            classify(vk::RETURN, NONE, Some('\r')),
            KeyInput::Boundary('\n')
        );
        assert_eq!(
            classify(vk::RETURN, SHIFT, Some('\r')),
            KeyInput::Boundary('\n')
        );
        assert_eq!(
            classify(vk::TAB, NONE, Some('\t')),
            KeyInput::Boundary('\t')
        );
        assert_eq!(
            classify(vk::TAB, SHIFT, Some('\t')),
            KeyInput::BoundaryThenReset('\t')
        );
    }

    #[test]
    fn backspace_toggles_and_forward_delete_does_not() {
        assert_eq!(classify(vk::BACK, NONE, Some('\u{8}')), KeyInput::Delete);
        assert_eq!(classify(vk::DELETE, NONE, None), KeyInput::Reset);
    }

    #[test]
    fn shortcuts_and_cursor_keys_reset() {
        for m in [
            Modifiers {
                control: true,
                ..NONE
            },
            Modifiers { alt: true, ..NONE },
            Modifiers {
                windows: true,
                ..NONE
            },
            // AltGr arrives as Ctrl and Alt together.
            Modifiers {
                control: true,
                alt: true,
                ..NONE
            },
        ] {
            assert_eq!(classify(0x56, m, Some('v')), KeyInput::Reset);
            assert_eq!(classify(vk::BACK, m, Some('\u{8}')), KeyInput::Reset);
            assert_eq!(classify(vk::RETURN, m, Some('\r')), KeyInput::Reset);
        }
        for key in vk::PRIOR..=vk::DOWN {
            assert_eq!(classify(key, NONE, None), KeyInput::Reset);
        }
        assert_eq!(classify(vk::F1, NONE, None), KeyInput::Reset);
        assert_eq!(classify(vk::ESCAPE, NONE, Some('\u{1b}')), KeyInput::Reset);
        // A dead key or an unknown key types nothing we can follow.
        assert_eq!(classify(0xDE, NONE, None), KeyInput::Reset);
    }

    #[test]
    fn shift_and_locks_alone_change_nothing() {
        for key in [vk::SHIFT, vk::LSHIFT, vk::RSHIFT, vk::CAPITAL, vk::NUMLOCK] {
            assert_eq!(classify(key, SHIFT, None), KeyInput::Ignore);
        }
    }
}
