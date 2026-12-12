//! happyTelex for Windows. Nothing typed is logged, stored or sent.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod win;

#[cfg(windows)]
fn main() {
    win::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("happyTelex.exe runs on Windows only.");
}
