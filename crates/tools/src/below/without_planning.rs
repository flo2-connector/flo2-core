//! What stands in place of `of_planning.rs` in a build without the module `planning`: nothing is asked of it.

/// What the tools ask of `planning`: nothing here.
pub trait Plans {}

impl<T> Plans for T {}
