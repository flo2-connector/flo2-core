//! `skills`: The fourteen kept skill texts and the opening instructions, as data.
//!
//! See `docs/modules.md` and `docs/detailed-design/` for what this module does and may use. The texts come in build
//! 6 of 8; the names are given now, because a finding's `steps` are checked against them (interface 16, section 7;
//! the owner's word of 2026-12-10).

/// The fourteen kept skills' names, in a fixed order (interface 16: "the names of the skills").
pub const NAMES: [&str; 14] = [
    "adopt",
    "brainstorm",
    "capture-intent",
    "capture-session",
    "detect-and-ask",
    "genesis",
    "hub",
    "jot",
    "link-artifacts",
    "optimize",
    "plan-increments",
    "revise-design",
    "root-cause",
    "where-am-i",
];

#[cfg(test)]
mod tests {
    #[test]
    fn the_fourteen_names_are_each_given_once_in_order() {
        let mut sorted = super::NAMES.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted, super::NAMES.to_vec());
    }
}
