//! What the tools ask of `sysml`, as one trait ([`Translates`]), which [`Below`](super::Below) includes. A build without
//! `sysml` asks nothing of it.

use graph::Reader;
use sysml::{NotTranslated, Translated};
use views::Kept;

/// What the tools ask of `sysml`.
pub trait Translates {
    /// The design as `view` holds it, as SysML version 2 text with a report of what was left out. `named` is what the
    /// design is called, for one that holds no Project.
    fn in_sysml(
        view: &dyn Reader,
        kept: &dyn Kept,
        named: &str,
    ) -> Result<Translated, NotTranslated>;
}
