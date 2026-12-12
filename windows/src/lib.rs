//! happyTelex for Windows: everything that decides something and needs no
//! Windows call. Counterpart of `HappyTelexKit` in `macos/`, with the same
//! tests. The app itself (hooks, tray) is in `main.rs` and `win/`.
//!
//! Nothing typed is logged, stored or sent (SPEC 6, rule 3).

pub mod logic;
