//! `kinds`: Everything particular to one kind of record or link, one unit per kind.
//!
//! See `docs/modules.md` and `docs/detailed-design/` for what this module does and may use.

pub mod decision;
pub mod requirement;

/// The definitions `kinds` hands to `views` when a design is put together (choice V1).
pub fn view_definitions() -> views::Definitions {
    views::Definitions {
        withdrawn: decision::withdrawn_definition(),
    }
}
