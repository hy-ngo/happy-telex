//! What keys type under the layout of the app in front (SPEC 6, rule 5).

use happy_telex_windows::logic::key_map::{vk, Modifiers};
use happy_telex_windows::logic::layout;
use windows::core::PCWSTR;
use windows::Win32::Globalization::{
    GetLocaleInfoEx, LCIDToLocaleName, LOCALE_SLOCALIZEDDISPLAYNAME,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyState, MapVirtualKeyExW, ToUnicodeEx, HKL, MAPVK_VK_TO_CHAR,
    VIRTUAL_KEY, VK_CAPITAL, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};

/// What a key press types.
pub enum Typed {
    Char(char),
    /// An accent waiting for the next letter (US-International, French).
    DeadKey,
    /// Nothing, or more than one character.
    Other,
}

impl Typed {
    pub fn char(&self) -> Option<char> {
        match self {
            Typed::Char(c) => Some(*c),
            _ => None,
        }
    }
}

fn down(key: VIRTUAL_KEY) -> bool {
    // SAFETY: no preconditions.
    unsafe { GetAsyncKeyState(i32::from(key.0)) < 0 }
}

pub fn modifiers() -> Modifiers {
    Modifiers {
        shift: down(VK_SHIFT),
        control: down(VK_CONTROL),
        alt: down(VK_MENU),
        windows: down(VK_LWIN) || down(VK_RWIN),
    }
}

/// Asks the layout what a key types, without disturbing a pending accent in
/// the user's app.
pub fn typed(key: u16, scan: u16, shift: bool, layout: HKL) -> Typed {
    const KEEP_STATE: u32 = 1 << 2;
    let mut state = [0u8; 256];
    if shift {
        state[usize::from(vk::SHIFT)] = 0x80;
    }
    // SAFETY: no preconditions; the buffers outlive the call.
    let (n, buffer) = unsafe {
        if GetKeyState(i32::from(VK_CAPITAL.0)) & 1 != 0 {
            state[usize::from(vk::CAPITAL)] = 1;
        }
        let mut buffer = [0u16; 8];
        let n = ToUnicodeEx(
            u32::from(key),
            u32::from(scan),
            &state,
            &mut buffer,
            KEEP_STATE,
            Some(layout),
        );
        (n, buffer)
    };
    match n {
        1 => char::from_u32(u32::from(buffer[0])).map_or(Typed::Other, Typed::Char),
        n if n < 0 => Typed::DeadKey,
        _ => Typed::Other,
    }
}

pub fn is_supported(layout: HKL, vietnamese_method: bool) -> bool {
    let letters = std::array::from_fn(|i| {
        // SAFETY: no preconditions.
        let c =
            unsafe { MapVirtualKeyExW(u32::from(b'A') + i as u32, MAPVK_VK_TO_CHAR, Some(layout)) };
        // The top bit marks a dead key.
        char::from_u32(c).filter(|c| *c != '\0')
    });
    layout::is_supported(layout.0 as usize as u32, &letters, vietnamese_method)
}

/// The language of a layout in the user's language, for the menu.
pub fn language_name(layout: HKL) -> String {
    let language = layout.0 as usize as u32 & 0xFFFF;
    let mut locale = [0u16; 85];
    let mut name = [0u16; 128];
    // SAFETY: the buffers are passed with their sizes, and `locale` is
    // null-terminated when the first call succeeds.
    let n = unsafe {
        if LCIDToLocaleName(language, Some(&mut locale), 0) == 0 {
            0
        } else {
            GetLocaleInfoEx(
                PCWSTR(locale.as_ptr()),
                LOCALE_SLOCALIZEDDISPLAYNAME,
                Some(&mut name),
            )
        }
    };
    String::from_utf16_lossy(&name[..(n.max(1) - 1) as usize])
}
