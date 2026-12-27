//! `tools` with nothing real below it: a design put together and taken apart, and what the tools make of the answers of
//! `graph`, `views`, `search`, `exchange`, `hub` and `reconcile`, on stand-ins for them (`stand_ins.rs`), and of `kinds`
//! (`stand_in_for_kinds.rs`).
//!
//! What the tools ask of `checks` is still asked of the real one here (detailed design 11, section 3, "What the tools ask of
//! the modules below").

mod asks_of_kinds;
mod files;
mod put_together;
mod replies_from_kinds;
mod stand_in_for_kinds;
mod stand_ins;
mod the_asks;
