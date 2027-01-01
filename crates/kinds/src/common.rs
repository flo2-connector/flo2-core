//! The shared part of `kinds` (detailed design 6, section 2): what more than one unit reads. Build 3 of 8 carries
//! the definitions `views` and `search` are handed, the near-match check a constructor makes before it writes, and
//! how old a record's claim is; build 4 adds the type of the record an id names, the owner's word (the table of
//! which stored values settle intent, the gate on a settle, the signature), a record's fields and the
//! revise-or-create write, keeping a revised record's earlier content, the links drawn, and the writer's credit
//! and check, the prose a status move may have left behind, a bulk write's words, and the reference a design keeps for a
//! record another design holds; build 7 adds who acted, said where a reply shows who wrote something; build 8 adds
//! the pin a design keeps of another design it depends on.

pub mod bulk;
pub mod claim_age;
pub mod credit;
pub mod definitions;
pub mod described_source;
pub mod design_reference;
pub mod drawn;
pub mod fields;
pub mod held_elsewhere;
pub mod keep_prior;
pub mod last_written;
pub mod near_match;
pub mod owners_word;
pub mod pin;
pub mod prose;
pub mod resolve;
pub mod who_acted;
