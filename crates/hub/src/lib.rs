//! `hub`: Working across designs.
//!
//! See `docs/modules.md` and `docs/detailed-design/09-hub.md` for what this module does and may use. Build 4 of 8
//! carries its first part, the two writes of intent handed between designs ([`flowdown`]), which read no other
//! design (decided 2026-12-08). Build 8 of 8 adds the shape of the finder ([`finder`]), by which another design is
//! reached (step 1), and the pins: a design declared as one this depends on, whether it has moved, and which pinned
//! designs a search did not look in ([`pins`]; step 2). Where a call on a hub is aimed and a change's spread into
//! other members come with its later steps.

pub mod finder;
pub mod flowdown;
pub mod pins;
