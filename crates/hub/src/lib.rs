//! `hub`: Working across designs.
//!
//! See `docs/modules.md` and `docs/detailed-design/09-hub.md` for what this module does and may use. Build 4 of 8
//! carries its first part, the two writes of intent handed between designs ([`flowdown`]), which read no other
//! design (decided 2026-12-08); where a call on a hub is aimed, the pins and a change's spread into other members
//! come in build 8.

pub mod flowdown;
