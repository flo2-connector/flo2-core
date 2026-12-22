//! `hub`: Working across designs.
//!
//! See `docs/modules.md` and `docs/detailed-design/09-hub.md` for what this module does and may use. Build 4 of 8
//! carries its first part, the two writes of intent handed between designs ([`flowdown`]), which read no other
//! design (decided 2026-12-08). Build 8 of 8, step 1, adds the shape of the finder ([`finder`]), by which another
//! design is reached; the pins, where a call on a hub is aimed and a change's spread into other members come with
//! its later steps.

pub mod finder;
pub mod flowdown;
