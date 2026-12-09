//! Shared code for the release gates (SPEC section 8, issue P1-08).
//!
//! Used by `tests/gates.rs` (runs under `cargo test`) and by the `ht` command
//! line tool (`ht --report`). Not part of the engine and never on the typing
//! path.
#![allow(dead_code)]

pub mod gates;
