//! What stands in place of `on_sysml.rs` in a build without the module `sysml`: the same name, answering that this build
//! writes none.

use crate::answer::Answer;
use crate::below::Below;
use crate::served::GivenOf;

/// The refusal.
pub(crate) fn export<B: Below>(
    _given: &GivenOf<'_, B>,
    _view: &B::View,
    _path: Option<&str>,
) -> Answer {
    Answer::BadArguments(
        "this flo2-core is built without sysml, so it cannot write a design in SysML. Nothing was written. Leave \
         `format` out for the design's own JSON document."
            .into(),
    )
}
