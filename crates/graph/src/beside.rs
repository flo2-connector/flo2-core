//! What whoever holds a view or a batch puts beside it for the length of one call, for a module that reads through it.
//!
//! `graph` neither looks at it nor keeps it with the design: a view that has it is a copy the call holds, and the design's
//! own view of the same commit has none. `checks` finds there what a call read of other designs.

use std::any::Any;
use std::fmt;
use std::sync::Arc;

/// Something put beside a view or a batch. Cloned, it is the same thing.
#[derive(Clone)]
pub struct Beside(Arc<dyn Any + Send + Sync>);

impl Beside {
    /// `what`, to be put beside a view or a batch.
    pub fn of<T: Any + Send + Sync>(what: T) -> Self {
        Beside(Arc::new(what))
    }

    /// What was put there, when it is a `T`.
    pub fn get<T: Any + Send + Sync>(&self) -> Option<&T> {
        self.0.downcast_ref()
    }
}

impl fmt::Debug for Beside {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Beside")
    }
}
