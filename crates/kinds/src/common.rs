//! The shared part of `kinds` (detailed design 6, section 2): what more than one unit reads. Build 3 of 8 carries
//! the definitions `views` and `search` are handed, the near-match check a constructor makes before it writes, and
//! how old a record's claim is; build 4 adds the type of the record an id names and the table of which stored values
//! settle intent; the rest of it comes with the units that need it.

pub mod claim_age;
pub mod definitions;
pub mod near_match;
pub mod owners_word;
pub mod resolve;
