//! What stands in place of `of_sysml.rs` in a build without the module `sysml`: nothing is asked of it.

/// What the tools ask of `sysml`: nothing here.
pub trait Translates {}

impl<T> Translates for T {}
