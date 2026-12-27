//! `callpath` with nothing real below it: every step around a call, asked with stand-ins (since 2026-12-26;
//! `crates/host/tests/tested_alone.rs` reads from these files that they name nothing real).
//!
//! `stand_ins.rs` holds them: an open design over `graph`'s stand-in, tools of its own over that design, a finder, and
//! what the steps ask of the modules below, each noting what it was asked. The steps on the real modules are held where
//! they were: `crates/host/tests/the_stages.rs`, `reflow2_hub.rs` and the files beside them, which hold them to reflow2
//! 0.105.0's answers.

mod on_a_hub;
mod pinned;
mod session;
mod stages;
mod stand_ins;
