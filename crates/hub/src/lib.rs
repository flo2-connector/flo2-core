//! `hub`: Working across designs.
//!
//! See `docs/modules.md` and `docs/detailed-design/09-hub.md` for what this module does and may use. Build 4 of 8
//! carries its first part, the two writes of intent handed between designs ([`flowdown`]), which read no other
//! design (decided 2026-12-08). Build 8 of 8 adds the shape of the finder ([`finder`]), by which another design is
//! reached (step 1); the pins: a design declared as one this depends on, whether it has moved, and which pinned
//! designs a search did not look in ([`pins`]; step 2); and where a call on a hub is aimed ([`aim`]), its one clock
//! ([`clock`]) and its replies put together ([`together`]; step 3); and a change's spread carried from one design into
//! the others ([`walk`]; step 4). What a design's reasoning rests on in other designs is read there ([`far`]), and so is
//! which designs name one as a part or as used ([`place`]), what a page of a hub is drawn from ([`picture`]), which
//! designs the records tie together ([`tied`], from what each names of others, [`names_others`]), and which designs hold already what a write made ([`twice`]).

pub mod aim;
pub mod clock;
pub mod far;
pub mod finder;
pub mod flowdown;
pub mod names_others;
pub mod picture;
pub mod pins;
pub mod place;
pub mod tied;
pub mod together;
pub mod twice;
pub mod walk;
