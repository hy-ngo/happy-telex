//! Sends a correction (SPEC 6, rule 2). Everything goes in one `SendInput`
//! call, so no key of the user can come in between and the app gets the
//! correction before the boundary key.

use happy_telex_windows::logic::injection::Step;
use happy_telex_windows::logic::key_map::vk;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
    KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, VIRTUAL_KEY,
};

/// Put on every event happyTelex sends, so its hook lets them through.
pub const MARKER: usize = 0x4854_454C; // "HTEL"

/// A key as the user pressed it.
#[derive(Clone, Copy)]
pub struct PressedKey {
    pub key: u16,
    pub scan: u16,
    pub extended: bool,
    pub shift: bool,
    /// What it types, if one character.
    pub text: Option<char>,
}

const SHIFT_SCAN: u16 = 0x2A;
const BACKSPACE_SCAN: u16 = 0x0E;

fn event(key: u16, scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(key),
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: MARKER,
            },
        },
    }
}

fn press(out: &mut Vec<INPUT>, key: u16, scan: u16, flags: KEYBD_EVENT_FLAGS) {
    out.push(event(key, scan, flags));
    out.push(event(key, scan, flags | KEYEVENTF_KEYUP));
}

fn type_char(out: &mut Vec<INPUT>, c: char) {
    let mut units = [0u16; 2];
    for unit in c.encode_utf16(&mut units) {
        press(out, 0, *unit, KEYEVENTF_UNICODE);
    }
}

fn flags(key: &PressedKey) -> KEYBD_EVENT_FLAGS {
    if key.extended {
        KEYEVENTF_EXTENDEDKEY
    } else {
        KEYBD_EVENT_FLAGS(0)
    }
}

/// Sends the steps. False when Windows took none of them (the app in front
/// does not accept keys from us): the user's key must then go through.
pub fn send(steps: &[Step], original: &PressedKey, last_boundary: Option<&PressedKey>) -> bool {
    let mut events = Vec::with_capacity(64);
    for step in steps {
        match step {
            Step::Backspace => press(&mut events, vk::BACK, BACKSPACE_SCAN, KEYBD_EVENT_FLAGS(0)),
            Step::Text(text) => text.chars().for_each(|c| type_char(&mut events, c)),
            Step::LastBoundaryKey(c) => {
                let plain = PressedKey {
                    key: if *c == '\n' { vk::RETURN } else { vk::TAB },
                    scan: if *c == '\n' { 0x1C } else { 0x0F },
                    extended: false,
                    shift: false,
                    text: None,
                };
                let key = last_boundary.unwrap_or(&plain);
                // Shift+Enter stays Shift+Enter (a new line in chat apps).
                if key.shift {
                    events.push(event(vk::LSHIFT, SHIFT_SCAN, KEYBD_EVENT_FLAGS(0)));
                }
                press(&mut events, key.key, key.scan, flags(key));
                if key.shift {
                    events.push(event(vk::LSHIFT, SHIFT_SCAN, KEYEVENTF_KEYUP));
                }
            }
            // Enter, Tab and Space go as keys, because apps act on them;
            // the user's own key-up follows. Other characters go as text,
            // so it does not matter which modifier is down by then.
            Step::OriginalKey => match original.text {
                Some(c) if !matches!(original.key, vk::RETURN | vk::TAB | vk::SPACE) => {
                    type_char(&mut events, c);
                }
                _ => events.push(event(original.key, original.scan, flags(original))),
            },
        }
    }
    // SAFETY: a valid slice of keyboard events with the right item size.
    let sent = unsafe { SendInput(&events, size_of::<INPUT>() as i32) };
    sent > 0
}
