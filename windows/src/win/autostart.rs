//! "Mở khi đăng nhập": the user's own Run key, no administrator rights.

use windows::core::{w, Result, HSTRING, PCWSTR};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, WIN32_ERROR};
use windows::Win32::System::Registry::{
    RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ,
    RRF_RT_REG_BINARY, RRF_RT_REG_DWORD, RRF_RT_REG_SZ,
};

const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
/// Where Windows keeps the switch from Task Manager and Settings.
const APPROVED: PCWSTR =
    w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run");
const NAME: PCWSTR = w!("happyTelex");

fn command() -> Option<String> {
    let path = std::env::current_exe().ok()?;
    Some(format!("\"{}\"", path.display()))
}

fn ignore_missing(e: WIN32_ERROR) -> Result<()> {
    if e == ERROR_FILE_NOT_FOUND {
        Ok(())
    } else {
        e.ok()
    }
}

/// Whether this copy starts with Windows, counting the user's choice in
/// Task Manager.
pub fn is_on() -> bool {
    let mut value = [0u16; 1024];
    let mut size = size_of_val(&value) as u32;
    // SAFETY: the buffers are passed with their sizes.
    unsafe {
        let read = RegGetValueW(
            HKEY_CURRENT_USER,
            RUN,
            NAME,
            RRF_RT_REG_SZ,
            None,
            Some(value.as_mut_ptr().cast()),
            Some(&mut size),
        );
        if read.is_err() {
            return false;
        }
        let len = (size as usize / 2).saturating_sub(1);
        let saved = String::from_utf16_lossy(&value[..len]);
        if !command().is_some_and(|c| c.eq_ignore_ascii_case(&saved)) {
            return false;
        }
        let mut switch = [0u8; 12];
        let mut size = switch.len() as u32;
        let read = RegGetValueW(
            HKEY_CURRENT_USER,
            APPROVED,
            NAME,
            RRF_RT_REG_BINARY,
            None,
            Some(switch.as_mut_ptr().cast()),
            Some(&mut size),
        );
        // An odd first byte means the user turned it off there.
        read.is_err() || switch[0] & 1 == 0
    }
}

pub fn set(on: bool) -> Result<()> {
    // SAFETY: null-terminated strings; the data is passed with its size.
    unsafe {
        if !on {
            return ignore_missing(RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME));
        }
        let command = HSTRING::from(command().unwrap_or_default());
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            RUN,
            NAME,
            REG_SZ.0,
            Some(command.as_ptr().cast()),
            (command.len() as u32 + 1) * 2,
        )
        .ok()?;
        ignore_missing(RegDeleteKeyValueW(HKEY_CURRENT_USER, APPROVED, NAME))
    }
}

/// Whether the taskbar is light, so the icon must be dark.
pub fn taskbar_is_light() -> bool {
    let mut value = 0u32;
    let mut size = 4;
    // SAFETY: the buffer is passed with its size.
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("SystemUsesLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut value).cast()),
            Some(&mut size),
        )
    };
    read.is_ok() && value != 0
}
