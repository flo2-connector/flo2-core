//! `hub` with nothing real below it: every rule of its that reads another design, writes, or carries a walk on, asked with
//! stand-ins (since 2026-12-26; `crates/host/tests/tested_alone.rs` reads from these files that they name nothing real).
//!
//! `stand_ins.rs` holds them: a finder over designs a test makes, export files a test makes, and the functions of `kinds`
//! and `exchange` that `tools` hands in, each noting what it was asked. The designs are read through `graph`'s stand-in
//! reader. That the answers are reflow2 0.105.0's, word for word, on the real modules, is held where it was:
//! `crates/tools/tests/reflow2_pins.rs` and `crates/host/tests/reflow2_hub.rs`, `reflow2_hub_walk.rs`,
//! `reflow2_local_pins.rs` and `reflow2_premises_elsewhere.rs`.

mod handed_over;
mod picture;
mod pins;
mod places;
mod replies;
mod rests_on;
mod stand_ins;
mod tied;
mod twice;
mod walks;
