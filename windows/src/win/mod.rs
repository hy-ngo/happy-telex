//! The Windows side: hooks, injection, UI Automation, tray.
//!
//! Three threads (docs/WINDOWS.md): the hook thread owns the typing session
//! and both hooks; a helper thread asks UI Automation, so a slow app can
//! never hold a key longer than the time limit; the main thread has the tray
//! icon and menu and writes the two settings files.

mod autostart;
mod field;
mod files;
mod front;
mod hook;
mod keyboard;
mod send;
mod shared;
mod tray;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS, LPARAM, WPARAM};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, IsWindow, PostMessageW, RegisterWindowMessageW, WM_CLOSE,
};

/// Class of the hidden main window; a second copy finds the first by it.
const WINDOW_CLASS: PCWSTR = w!("happyTelexMain");

/// Sent by a second copy: the user opened the app again, show where it is.
fn show_notice_message() -> u32 {
    // SAFETY: a constant, null-terminated string.
    unsafe { RegisterWindowMessageW(w!("happyTelexShowNotice")) }
}

pub fn run() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |flag: &str| args.iter().any(|a| a == flag);
    if has("--quit") {
        quit_running_copy();
        return;
    }
    // SAFETY: plain calls with constant strings. The mutex handle is kept
    // open on purpose until the process ends.
    unsafe {
        let mutex = CreateMutexW(None, false, w!("Local\\happyTelex"));
        if mutex.is_err() || GetLastError() == ERROR_ALREADY_EXISTS {
            if let Ok(window) = FindWindowW(WINDOW_CLASS, None) {
                let _ = PostMessageW(Some(window), show_notice_message(), WPARAM(0), LPARAM(0));
            }
            return;
        }
    }
    tray::run(has("--first-run"));
}

/// Used by the installer: ask the running copy to stop and wait for it.
fn quit_running_copy() {
    // SAFETY: plain calls; a window that is gone makes them fail harmlessly.
    unsafe {
        let Ok(window) = FindWindowW(WINDOW_CLASS, None) else {
            return;
        };
        let _ = PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0));
        for _ in 0..50 {
            if !IsWindow(Some(window)).as_bool() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
}
